//! Connections to devices, and everything else a configuration can come from.

use crate::app::App;
use crate::events::AppEvent;
use crate::fault::{Fault, FaultKind, Result};
use crate::models::{LISTS, OUTSIDE};
use crate::rpc::audit::Exception;
use crate::rpc::device::Keepsake;
use parking_lot::{Mutex, RwLock};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ts_rs::TS;
use vertex_panos::read::{ManagedDevice, SystemInfo};
use vertex_panos::{Access, Client, Endpoint, Options, Trust};
use vertex_store::{Snapshot, Store, now};

const TIMEOUT: Duration = Duration::from_secs(45);

/// Documents that name the connections to a lab, which are not stored. So
/// nothing stays of them, however the application ends.
const LAB: &str = "lab";

/// What a device is called where nothing else tells a simulated one from a real
/// one, such as in files and in the activity log.
fn marked(name: &str, lab: bool) -> String {
    if lab { format!("{name} (LAB)") } else { name.to_owned() }
}

/// Which certificates of a device to accept.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TrustChoice {
    /// Whatever this computer trusts.
    #[default]
    System,
    /// Exactly the one with this fingerprint.
    Pinned { fingerprint: String },
    /// Those issued by an authority, given in PEM.
    Authority { pem: String },
}

impl TrustChoice {
    fn trust(&self) -> Result<Trust> {
        Ok(match self {
            Self::System => Trust::System,
            Self::Pinned { fingerprint } => Trust::Pinned(fingerprint.parse()?),
            Self::Authority { pem } => Trust::Authority(pem.clone()),
        })
    }
}

/// A saved connection to one management interface. Secrets are in the vault.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub address: String,
    pub trust: TrustChoice,
    pub access: Access,
    /// The administrator the key belongs to, if it was made here.
    pub user: String,
    pub panorama: bool,
    /// Simulated devices are never mixed up with real ones.
    pub lab: bool,
    /// What the device said about itself last.
    pub info: SystemInfo,
    /// Firewalls Panorama manages.
    pub devices: Vec<ManagedDevice>,
    pub checked_at: i64,
}

impl Connection {
    /// The name with a mark if it is simulated.
    pub fn label(&self) -> String {
        marked(&self.name, self.lab)
    }
}

/// How to sign in. The secret never leaves the core again.
#[derive(Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Login {
    Password { user: String, password: String, remember: bool },
    Key { key: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    Firewall,
    Panorama,
    /// An exported configuration or a tech-support file.
    File,
}

/// Whether a device answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "SourceState")]
pub struct LinkState {
    pub reachable: Option<bool>,
    pub problem: String,
    pub at: i64,
}

/// Anything with a configuration to look at.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub name: String,
    pub kind: SourceKind,
    /// The Panorama that manages it.
    pub parent: Option<String>,
    pub lab: bool,
    pub access: Access,
    pub address: String,
    pub model: String,
    pub version: String,
    pub serial: String,
    /// `active` or `passive`, and the other half of the pair.
    pub role: Option<String>,
    pub peer: Option<String>,
    pub groups: Vec<String>,
    /// Whether settings from Panorama have arrived, such as `In Sync`.
    pub template_status: Option<String>,
    /// Whether policy from Panorama has arrived.
    pub policy_status: Option<String>,
    pub applications: Option<String>,
    pub state: LinkState,
    pub watched: bool,
    /// The newest configuration that is stored.
    pub snapshot: Option<Snapshot>,
    /// It is a tech-support file, which has more to read than a configuration.
    pub support: bool,
    /// A change from here that is on the device but not committed.
    pub waiting: Option<Waiting>,
}

impl Source {
    /// The name with a mark if it is simulated.
    pub fn label(&self) -> String {
        marked(&self.name, self.lab)
    }
}

/// A change in the candidate configuration that was put there from here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Waiting {
    pub title: String,
    pub at: i64,
    /// It may not be all of it: VERTEX ended while it was being put there, or
    /// it failed and could not be put back.
    #[serde(default)]
    pub partial: bool,
}

/// An imported file.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportedFile {
    pub id: String,
    pub name: String,
    pub added_at: i64,
    /// It is a tech-support file, which was kept to look into it again.
    pub bundle: bool,
    /// It came from a simulated device.
    #[serde(default)]
    pub lab: bool,
    pub model: String,
    pub version: String,
    pub serial: String,
    pub hostname: String,
}

impl ImportedFile {
    /// Where its tech-support file is kept. Made from the identifier each time,
    /// so that a restored database cannot point at anything else.
    pub(crate) fn place(&self, folder: &Path) -> Option<PathBuf> {
        let plain = !self.id.is_empty() && self.id.bytes().all(|b| b.is_ascii_alphanumeric());
        plain.then(|| folder.join("files").join(format!("{}.tgz", self.id)))
    }
}

#[derive(Default)]
pub struct Links {
    saved: RwLock<Vec<Connection>>,
    states: RwLock<HashMap<String, LinkState>>,
    clients: Mutex<HashMap<String, Client>>,
    /// Keys of simulated devices, which are not worth keeping.
    lab_keys: Mutex<HashMap<String, SecretString>>,
}

/// `connection` or `connection/serial`.
pub fn split(source: &str) -> (&str, Option<&str>) {
    source.split_once('/').map_or((source, None), |(c, s)| (c, Some(s)))
}

/// Whether something is about a connection, a firewall behind it, or a place in
/// the configuration of either.
fn belongs(name: &str, connection: &str) -> bool {
    name.strip_prefix(connection).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '|']))
}

/// A short identifier that is not used yet.
pub fn new_id(prefix: &str) -> String {
    let mut random = [0u8; 5];
    // Without random numbers the time still makes it unique.
    let _ = aws_lc_rs::rand::fill(&mut random);
    format!("{prefix}{:x}{}", now() & 0xff_ffff, hex::encode(random))
}

fn gone() -> Fault {
    Fault::missing("This connection does not exist any more")
}

impl Links {
    pub(crate) fn load(store: &Store) -> Result<Self> {
        let mut saved: Vec<Connection> = store.all("connection")?;
        saved.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Self { saved: RwLock::new(saved), ..Self::default() })
    }

    pub fn all(&self) -> Vec<Connection> {
        self.saved.read().clone()
    }

    pub fn get(&self, id: &str) -> Result<Connection> {
        let id = split(id).0;
        let found = self.saved.read().iter().find(|c| c.id == id).cloned();
        found.ok_or_else(gone)
    }

    pub(crate) fn forget_clients(&self, id: &str) {
        self.clients.lock().remove(split(id).0);
    }
}

impl App {
    fn open_client(&self, c: &Connection, key: SecretString) -> Result<Client> {
        let options = Options { timeout: TIMEOUT, access: c.access, ..Options::default() };
        Ok(Client::open(c.address.parse()?, c.trust.trust()?, key, options)?)
    }

    /// The client for a device, passed on by Panorama where it manages it.
    pub fn client(&self, source: &str) -> Result<Client> {
        let lab = self.links.get(source).is_ok_and(|c| c.lab);
        if !lab && self.vault.status().state == vertex_vault::VaultState::Locked {
            return Err(Fault::new(FaultKind::Locked, "The vault is locked"));
        }
        self.open_already(source)
    }

    /// The same for watching, which goes on while the vault is locked.
    pub(crate) fn open_already(&self, source: &str) -> Result<Client> {
        let (id, serial) = split(source);
        let open = self.links.clients.lock().get(id).cloned();
        let client = match open {
            Some(c) => c,
            None => {
                let c = self
                    .links
                    .get(id)
                    .map_err(|_| Fault::input("This is a file. Only a connected device can answer that."))?;
                let key = match self.links.lab_keys.lock().get(id).cloned() {
                    Some(k) => k,
                    None => self.vault.get(&format!("key:{id}"))?,
                };
                let client = self.open_client(&c, key)?;
                self.links.clients.lock().insert(id.to_owned(), client.clone());
                client
            }
        };
        Ok(serial.map_or(client.clone(), |s| client.via(s)))
    }

    /// Runs one conversation with a device and remembers whether it answered.
    pub async fn ask<R>(
        &self,
        source: &str,
        work: impl AsyncFnOnce(Client) -> Result<R, vertex_panos::Error>,
    ) -> Result<R> {
        let client = self.client(source)?;
        let out = work(client).await.map_err(Fault::from);
        self.note_state(source, out.as_ref().err());
        out
    }

    pub(crate) fn note_state(&self, source: &str, fault: Option<&Fault>) {
        // Only these say something about the connection.
        let lost = matches!(
            fault.map(|f| f.kind),
            Some(FaultKind::Unreachable | FaultKind::Credentials | FaultKind::Changed | FaultKind::Untrusted)
        );
        let problem = fault.filter(|_| lost).map(|f| f.message.clone()).unwrap_or_default();
        let new = LinkState { reachable: Some(!lost), problem, at: now() };
        let old = self.links.states.write().insert(source.to_owned(), new.clone());
        if old.is_none_or(|o| (o.reachable, o.problem) != (new.reachable, new.problem)) {
            self.tell(AppEvent::Sources);
        }
    }

    /// Remembers a change that is on a device but not committed, and whether
    /// only a part of it may be there, or that there is none any more.
    pub(crate) fn set_waiting(&self, source: &str, change: Option<(&str, bool)>) -> Result<()> {
        match change {
            Some(_) if self.links.get(source).is_err() => {}
            Some((title, partial)) => {
                let waiting = Waiting { title: title.to_owned(), at: now(), partial };
                self.store.put("waiting", source, &waiting)?;
            }
            None => {
                self.store.remove("waiting", source)?;
            }
        }
        self.tell(AppEvent::Sources);
        Ok(())
    }

    /// Whether a device has changes that are not committed. A change from here
    /// is forgotten once somebody has committed or discarded it elsewhere.
    pub(crate) async fn uncommitted(&self, source: &str) -> Result<bool> {
        let any = self.ask(source, async |c| c.pending_changes().await).await?;
        if !any && self.store.get::<Waiting>("waiting", source)?.is_some() {
            self.set_waiting(source, None)?;
        }
        Ok(any)
    }

    /// Everything a configuration can be read from.
    pub fn sources(&self) -> Result<Vec<Source>> {
        let mut newest: HashMap<String, Snapshot> = HashMap::new();
        for s in self.store.snapshots(None)? {
            newest.entry(s.source.clone()).or_insert(s);
        }
        let states = self.links.states.read().clone();
        let finish = |mut s: Source| {
            s.snapshot = newest.get(&s.id).cloned();
            s.state = states.get(&s.id).cloned().unwrap_or_default();
            s.watched = self.watches.has(&s.id);
            // What cannot be read is no reason to show nothing at all.
            s.waiting = self.store.get("waiting", &s.id).ok().flatten();
            s
        };
        let mut out = Vec::new();
        for c in self.links.all() {
            let i = &c.info;
            out.push(finish(Source {
                id: c.id.clone(),
                name: c.name.clone(),
                kind: if c.panorama { SourceKind::Panorama } else { SourceKind::Firewall },
                parent: None,
                lab: c.lab,
                access: c.access,
                address: c.address.clone(),
                model: i.model.clone(),
                version: i.version.clone(),
                serial: i.serial.clone(),
                role: None,
                peer: None,
                groups: Vec::new(),
                template_status: None,
                policy_status: None,
                applications: i.applications.clone(),
                state: LinkState::default(),
                watched: false,
                snapshot: None,
                support: false,
                waiting: None,
            }));
            let id = |serial: &str| format!("{}/{serial}", c.id);
            for d in &c.devices {
                let mut s = finish(Source {
                    id: id(&d.serial),
                    name: if d.hostname.is_empty() { d.serial.clone() } else { d.hostname.clone() },
                    kind: SourceKind::Firewall,
                    parent: Some(c.id.clone()),
                    lab: c.lab,
                    access: c.access,
                    address: d.address.clone(),
                    model: d.model.clone(),
                    version: d.version.clone(),
                    serial: d.serial.clone(),
                    role: d.ha_state.clone(),
                    peer: d.ha_peer.as_deref().map(id),
                    groups: d.systems.iter().filter_map(|v| v.device_group.clone()).collect(),
                    template_status: d.template_status.clone(),
                    policy_status: d
                        .systems
                        .iter()
                        .find_map(|v| v.policy.clone().filter(|p| p != "In Sync"))
                        .or_else(|| d.systems.iter().find_map(|v| v.policy.clone())),
                    applications: d.applications.clone(),
                    state: LinkState::default(),
                    watched: false,
                    snapshot: None,
                    support: false,
                    waiting: None,
                });
                if s.state.reachable.is_none() {
                    s.state.reachable = Some(d.connected);
                    s.state.at = c.checked_at;
                }
                out.push(s);
            }
        }
        for f in self.store.all::<ImportedFile>("file")? {
            out.push(finish(Source {
                id: f.id,
                name: f.name,
                kind: SourceKind::File,
                parent: None,
                lab: f.lab,
                access: Access::ReadOnly,
                address: String::new(),
                model: f.model,
                version: f.version,
                serial: f.serial,
                role: None,
                peer: None,
                groups: Vec::new(),
                template_status: None,
                policy_status: None,
                applications: None,
                state: LinkState::default(),
                watched: false,
                snapshot: None,
                support: f.bundle,
                waiting: None,
            }));
        }
        Ok(out)
    }

    pub fn source(&self, id: &str) -> Result<Source> {
        let found = self.sources()?.into_iter().find(|s| s.id == id);
        found.ok_or_else(|| Fault::missing("This source does not exist any more"))
    }

    /// What a source is called in files and in the activity log.
    pub fn label_of(&self, id: &str) -> String {
        self.source(id).map_or_else(|_| id.to_owned(), |s| s.label())
    }

    /// Signs in to a device and saves the connection.
    pub async fn connect(
        &self,
        name: &str,
        address: &str,
        trust: TrustChoice,
        login: Login,
        access: Access,
        lab: bool,
    ) -> Result<Connection> {
        let endpoint: Endpoint = address.parse()?;
        let address = endpoint.to_string();
        let twice = || Fault::input("There is already a connection to this address");
        if self.links.all().iter().any(|c| c.address == address) {
            return Err(twice());
        }
        // Nothing can be kept without a vault, so make sure of it first.
        if !lab && self.vault.status().state == vertex_vault::VaultState::New {
            self.vault.use_system().map_err(|_| {
                Fault::new(
                    FaultKind::Locked,
                    "Choose a password for the vault first, so that credentials can be kept",
                )
            })?;
            self.tell(AppEvent::Vault { status: self.vault.status() });
        }
        if !lab && self.vault.status().state != vertex_vault::VaultState::Open {
            return Err(Fault::new(FaultKind::Locked, "The vault is locked"));
        }
        let (key, user, console) = match login {
            Login::Password { user, password, remember } => {
                let password = SecretString::from(password);
                let key = Client::keygen(endpoint, trust.trust()?, &user, &password, TIMEOUT).await?;
                (key, user, remember.then_some(password))
            }
            Login::Key { key } => (SecretString::from(key.trim().to_owned()), String::new(), None),
        };
        let mut c = Connection {
            id: new_id("c"),
            name: name.trim().to_owned(),
            address,
            trust,
            access,
            user: user.clone(),
            panorama: false,
            lab,
            info: SystemInfo::default(),
            devices: Vec::new(),
            checked_at: now(),
        };
        let client = self.open_client(&c, key.clone())?;
        c.info = client.system_info().await?;
        // Also when somebody connects to a lab that runs elsewhere.
        let lab = lab || c.info.simulated;
        c.lab = lab;
        c.panorama = c.info.is_panorama;
        if c.panorama {
            c.devices = client.managed_devices().await?;
        }
        if c.name.is_empty() {
            c.name = c.info.hostname.clone();
        }
        {
            // Somebody else may have added it while the device was asked.
            let mut saved = self.links.saved.write();
            if saved.iter().any(|x| x.address == c.address) {
                return Err(twice());
            }
            saved.push(c.clone());
        }
        let keep = || -> Result<()> {
            if lab {
                self.store.put(LAB, &c.id, &c.id)?;
            }
            if let Some(p) = &console {
                self.save_console(&c.id, &user, None, p)?;
            }
            if !lab {
                self.vault.put(&format!("key:{}", c.id), &key)?;
                self.store.put("connection", &c.id, &c)?;
            }
            Ok(())
        };
        if let Err(e) = keep() {
            self.links.saved.write().retain(|x| x.id != c.id);
            return Err(e);
        }
        if lab {
            self.links.lab_keys.lock().insert(c.id.clone(), key);
        } else {
            self.record("connection.add", &c.name, &c.address, "ok");
        }
        self.links.clients.lock().insert(c.id.clone(), client);
        self.note_state(&c.id, None);
        self.tell(AppEvent::Sources);
        Ok(c)
    }

    /// Asks a device about itself again.
    pub async fn refresh(&self, id: &str) -> Result<Connection> {
        let c = self.links.get(id)?;
        let panorama = c.panorama;
        let (info, devices) = self
            .ask(&c.id, async |client| {
                let info = client.system_info().await?;
                let devices = if panorama { client.managed_devices().await? } else { Vec::new() };
                Ok((info, devices))
            })
            .await?;
        let called = |all: &[ManagedDevice]| -> BTreeSet<(String, String)> {
            all.iter().map(|d| (d.serial.clone(), d.hostname.clone())).collect()
        };
        let renamed = called(&c.devices) != called(&devices);
        // Somebody may have made it read-only or removed it in the meantime.
        let changed =
            self.change_connection(id, |c| (c.info, c.devices, c.checked_at) = (info, devices, now()))?;
        if renamed {
            self.forget_models(&changed.id)?;
        }
        Ok(changed)
    }

    /// What firewalls are called, by serial number, as far as somebody told.
    pub(crate) fn names_of_firewalls(&self) -> HashMap<String, String> {
        let all = self.links.all();
        let below = all.iter().flat_map(|c| c.devices.iter().map(|d| (&d.serial, &d.hostname)));
        let own = all.iter().filter(|c| !c.panorama).map(|c| (&c.info.serial, &c.info.hostname));
        let known = below.chain(own).filter(|(_, name)| !name.is_empty());
        known.map(|(serial, name)| (serial.clone(), name.clone())).collect()
    }

    /// Changes what is saved about a connection, starting from what is there now.
    pub(crate) fn change_connection(
        &self,
        id: &str,
        change: impl FnOnce(&mut Connection),
    ) -> Result<Connection> {
        let changed = {
            let mut saved = self.links.saved.write();
            let id = split(id).0;
            let c = saved.iter_mut().find(|c| c.id == id).ok_or_else(gone)?;
            let mut new = c.clone();
            change(&mut new);
            if !new.lab {
                self.store.put("connection", &new.id, &new)?;
            }
            c.clone_from(&new);
            new
        };
        self.links.forget_clients(&changed.id);
        self.tell(AppEvent::Sources);
        Ok(changed)
    }

    /// Forgets a connection with everything that was stored for it.
    pub fn disconnect(&self, id: &str) -> Result<()> {
        let c = self.links.get(id)?;
        let devices = c.devices.iter().map(|d| d.serial.as_str());
        self.no_turn(&c.name, devices.chain([c.id.as_str(), c.info.serial.as_str()]))?;
        for w in self.watches.all().iter().filter(|w| belongs(&w.source, &c.id)) {
            self.watches.stop(self, &w.source);
        }
        // From here on, nothing new is stored for it.
        self.links.saved.write().retain(|o| o.id != c.id);
        let forgotten = self.forget(&c.id).and_then(|()| {
            self.store.remove(LAB, &c.id)?;
            Ok(self.store.remove("connection", &c.id)?)
        });
        if let Err(e) = forgotten {
            // So that somebody can try again.
            self.links.saved.write().push(c);
            return Err(e);
        }
        self.links.lab_keys.lock().remove(&c.id);
        self.links.forget_clients(&c.id);
        if !c.lab {
            self.record("connection.remove", &c.name, &c.address, "ok");
        }
        self.tell(AppEvent::Sources);
        Ok(())
    }

    /// Forgets an imported file with everything that was stored for it.
    pub(crate) fn remove_file(&self, f: &ImportedFile) -> Result<()> {
        if f.bundle
            && let Some(place) = f.place(&self.folder)
        {
            let _ = std::fs::remove_file(place);
        }
        self.desk.bundles.lock().remove(&f.id);
        self.forget(&f.id)?;
        self.store.remove("file", &f.id)?;
        self.tell(AppEvent::Sources);
        Ok(())
    }

    /// Forgets everything that was stored for a file, or for a connection with
    /// the firewalls behind it, also those that have left it since.
    fn forget(&self, id: &str) -> Result<()> {
        self.vault.remove_all(|name| name.split_once(':').is_some_and(|(_, of)| belongs(of, id)))?;
        for s in self.store.snapshots(None)?.iter().filter(|s| belongs(&s.source, id)) {
            self.models.forget(s.id);
        }
        self.models.hits.lock().retain(|place, _| !belongs(place, id));
        self.store.remove_snapshots_of(id)?;
        self.store.drop_notes_without_snapshot(LISTS)?;
        self.store.remove_series_of(id)?;
        for kind in ["alert", "baseline", "console", "score", "waiting", "watch", OUTSIDE] {
            self.store.remove_of(kind, id)?;
        }
        for x in self.store.all::<Exception>("exception")?.iter().filter(|x| belongs(&x.source, id)) {
            self.store.remove("exception", &x.id)?;
        }
        for k in self.store.all::<Keepsake>("facts")?.iter().filter(|k| belongs(&k.source, id)) {
            self.store.remove("facts", &k.id)?;
        }
        Ok(())
    }

    /// Removes what a lab has left behind: when it is stopped, when the
    /// application ends, and at the next start if that did not go as usual.
    pub(crate) fn clear_lab(&self) -> Result<()> {
        for id in self.store.all::<String>(LAB)? {
            // Something is still going on there.
            if self.links.get(&id).is_ok() {
                continue;
            }
            self.forget(&id)?;
            self.store.remove(LAB, &id)?;
        }
        for f in self.store.all::<ImportedFile>("file")?.iter().filter(|f| f.lab) {
            self.remove_file(f)?;
        }
        self.forget_applications_of_lab();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_file_is_never_outside_its_folder() {
        let mut f = ImportedFile {
            id: new_id("f"),
            name: "support.tgz".into(),
            added_at: 0,
            bundle: true,
            lab: false,
            model: String::new(),
            version: String::new(),
            serial: String::new(),
            hostname: String::new(),
        };
        let folder = Path::new("data");
        assert_eq!(f.place(folder), Some(folder.join("files").join(format!("{}.tgz", f.id))));
        // As it could stand in the database of a backup from somebody else.
        for id in ["", "..", "../../x", "a/b", "a\\b", "C:x", "f1.tgz"] {
            id.clone_into(&mut f.id);
            assert_eq!(f.place(folder), None, "{id}");
        }
    }
}
