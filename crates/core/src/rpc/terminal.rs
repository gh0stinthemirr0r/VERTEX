//! Consoles, files on other machines, and receiving files.

use super::{FileIn, Nothing, existing_folder};
use crate::app::{App, Call};
use crate::events::AppEvent;
use crate::fault::{Fault, Result};
use crate::links::{SourceKind, new_id};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::mpsc;
use ts_rs::TS;
use vertex_term::dropbox::{Delivery, DeliveryState, Dropbox, USER};
use vertex_term::files::{Files, RemoteFile};
use vertex_term::serial::SerialPort;
use vertex_term::ssh::{Connection as Ssh, Login, Target};
use vertex_term::{Output, Terminal};

/// How to reach the console of a device. The password is in the vault.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleLogin {
    pub user: String,
    pub port: u16,
    /// The host key somebody has accepted.
    pub known: Option<String>,
    /// Also use algorithms only old devices still need.
    pub old_algorithms: bool,
}

/// How to prove who one is.
#[derive(Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Proof {
    Password { password: String },
    Key { text: String, passphrase: Option<String> },
}

impl From<Proof> for Login {
    fn from(p: Proof) -> Self {
        match p {
            Proof::Password { password } => Self::Password(SecretString::from(password)),
            Proof::Key { text, passphrase } => Self::Key {
                text: SecretString::from(text),
                passphrase: passphrase.filter(|p| !p.is_empty()).map(SecretString::from),
            },
        }
    }
}

/// Where a terminal leads.
#[derive(Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(rename = "TerminalPlace")]
pub enum Place {
    /// A connected device, with the login that was kept for it.
    Device {
        source: String,
    },
    Host {
        host: String,
        port: u16,
        user: String,
        proof: Proof,
        known: Option<String>,
        old_algorithms: bool,
    },
    Serial {
        port: String,
        speed: u32,
    },
}

impl App {
    pub(crate) fn save_console(
        &self,
        source: &str,
        user: &str,
        port: Option<u16>,
        password: &SecretString,
    ) -> Result<()> {
        let old: Option<ConsoleLogin> = self.store.get("console", source)?;
        let login = ConsoleLogin {
            user: user.to_owned(),
            port: port.or(old.as_ref().map(|o| o.port)).unwrap_or(22),
            known: old.as_ref().and_then(|o| o.known.clone()),
            old_algorithms: old.is_some_and(|o| o.old_algorithms),
        };
        self.vault.put(&format!("console:{source}"), password)?;
        self.store.put("console", source, &login)?;
        Ok(())
    }

    async fn target(&self, place: Place) -> Result<Target> {
        match place {
            Place::Serial { .. } => Err(Fault::input("A serial line has no files")),
            Place::Host { host, port, user, proof, known, old_algorithms } => {
                Ok(Target { host, port, user, login: proof.into(), known, old_algorithms })
            }
            Place::Device { source } => {
                let s = self.source(&source)?;
                if s.kind == SourceKind::File {
                    return Err(Fault::input("A file has no console"));
                }
                if let Some(place) = self.lab_console(&s).await {
                    let (user, password, _) = vertex_lab::ACCOUNTS[0];
                    let mut t = Target {
                        host: place.ip().to_string(),
                        port: place.port(),
                        user: user.to_owned(),
                        login: Login::Password(SecretString::from(password.to_owned())),
                        known: None,
                        old_algorithms: false,
                    };
                    // The lab makes its own keys, so the first look decides.
                    if let Err(vertex_term::TermError::UnknownHost { fingerprint, .. }) = Ssh::open(&t).await
                    {
                        t.known = Some(fingerprint);
                    }
                    return Ok(t);
                }
                let login: Option<ConsoleLogin> = self.store.get("console", &source)?;
                let login = login.ok_or_else(|| {
                    Fault::missing(
                        "No login is kept for this console. Enter one in the connection's settings.",
                    )
                })?;
                let host = s.address.rsplit_once(':').map_or(s.address.clone(), |(h, p)| {
                    if p.parse::<u16>().is_ok() && !h.is_empty() {
                        h.trim_matches(['[', ']']).to_owned()
                    } else {
                        s.address.clone()
                    }
                });
                Ok(Target {
                    host,
                    port: login.port,
                    user: login.user,
                    login: Login::Password(self.vault.get(&format!("console:{source}"))?),
                    known: login.known,
                    old_algorithms: login.old_algorithms,
                })
            }
        }
    }
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleSettings {
    pub source: String,
    pub user: String,
    pub port: u16,
    /// Kept as it is when empty.
    pub password: String,
    pub known: Option<String>,
    pub old_algorithms: bool,
}

pub async fn console(call: &Call, source: String) -> Result<Option<ConsoleLogin>> {
    Ok(call.store.get("console", &source)?)
}

pub async fn set_console(call: &Call, q: ConsoleSettings) -> Result<ConsoleLogin> {
    if !q.password.is_empty() {
        call.vault.put(&format!("console:{}", q.source), &SecretString::from(q.password))?;
    } else if !call.vault.contains(&format!("console:{}", q.source)) {
        return Err(Fault::input("A password is needed"));
    }
    let login = ConsoleLogin { user: q.user, port: q.port, known: q.known, old_algorithms: q.old_algorithms };
    call.store.put("console", &q.source, &login)?;
    Ok(login)
}

// --------------------------------------------------------------- terminals ---

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenTerminal {
    pub place: Place,
    pub columns: u32,
    pub rows: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenedTerminal {
    pub id: String,
    pub title: String,
}

/// Passes on what a console prints, a little at a time gathered together.
fn follow(app: &Arc<App>, id: String, mut out: mpsc::Receiver<Output>) {
    let app = Arc::downgrade(app);
    tokio::spawn(async move {
        while let Some(first) = out.recv().await {
            let mut data = Vec::new();
            let mut end = None;
            let mut next = Some(first);
            while let Some(o) = next {
                match o {
                    Output::Data(d) => data.extend(d),
                    Output::Closed(why) => end = Some(why),
                }
                next = if data.len() < 65_536 && end.is_none() { out.try_recv().ok() } else { None };
            }
            let Some(app) = app.upgrade() else { return };
            if !data.is_empty() {
                app.tell(AppEvent::Terminal { id: id.clone(), data: STANDARD.encode(&data) });
            }
            if let Some(reason) = end {
                app.desk.terminals.lock().remove(&id);
                app.tell(AppEvent::TerminalClosed { id, reason });
                return;
            }
        }
        if let Some(app) = app.upgrade() {
            app.desk.terminals.lock().remove(&id);
            app.tell(AppEvent::TerminalClosed { id, reason: "The connection has ended".into() });
        }
    });
}

pub async fn open(call: &Call, q: OpenTerminal) -> Result<OpenedTerminal> {
    let (terminal, out, title) = match q.place {
        Place::Serial { port, speed } => {
            let (t, out) = vertex_term::serial::open(&port, speed)?;
            (t, out, format!("{port} at {speed}"))
        }
        place => {
            let (name, noted) = match &place {
                Place::Device { source } => {
                    let s = call.source(source)?;
                    (s.name.clone(), s.label())
                }
                Place::Host { host, user, .. } => (format!("{user}@{host}"), format!("{user}@{host}")),
                Place::Serial { .. } => <(String, String)>::default(),
            };
            let target = call.target(place).await?;
            let (t, out) = Ssh::open(&target).await?.shell(q.columns, q.rows).await?;
            call.record(
                "terminal.open",
                &noted,
                &format!("{}@{}:{}", target.user, target.host, target.port),
                "ok",
            );
            (t, out, name)
        }
    };
    let id = new_id("t");
    call.desk.terminals.lock().insert(id.clone(), terminal);
    follow(&call.app, id.clone(), out);
    Ok(OpenedTerminal { id, title })
}

fn terminal(call: &Call, id: &str) -> Result<Terminal> {
    let found = call.desk.terminals.lock().get(id).cloned();
    found.ok_or_else(|| Fault::missing("This terminal is closed"))
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Keys {
    pub id: String,
    pub text: String,
}

pub async fn write(call: &Call, q: Keys) -> Result<Nothing> {
    terminal(call, &q.id)?.write(q.text).await?;
    Ok(Nothing {})
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Resize {
    pub id: String,
    pub columns: u32,
    pub rows: u32,
}

pub async fn resize(call: &Call, q: Resize) -> Result<Nothing> {
    terminal(call, &q.id)?.resize(q.columns, q.rows).await?;
    Ok(Nothing {})
}

pub async fn close(call: &Call, id: String) -> Result<Nothing> {
    call.desk.terminals.lock().remove(&id);
    Ok(Nothing {})
}

pub async fn serial_ports(_: &Call, _: Nothing) -> Result<Vec<SerialPort>> {
    Ok(vertex_term::serial::ports())
}

// ------------------------------------------------------------------- files ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenedFiles {
    pub id: String,
    pub home: String,
}

pub async fn open_files(call: &Call, place: Place) -> Result<OpenedFiles> {
    let device = match &place {
        Place::Device { source } => Some(call.label_of(source)),
        _ => None,
    };
    let target = call.target(place).await?;
    let files = Files::open(&target).await?;
    let home = files.home().await?;
    let id = new_id("s");
    let place = format!("{}@{}", target.user, device.as_ref().unwrap_or(&target.host));
    call.desk.files.lock().await.insert(id.clone(), (place, Arc::new(files)));
    Ok(OpenedFiles { id, home })
}

async fn files(call: &Call, id: &str) -> Result<(String, Arc<Files>)> {
    let found = call.desk.files.lock().await.get(id).cloned();
    found.ok_or_else(|| Fault::missing("This connection is closed"))
}

/// Something to do with files on the other side.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FileStep {
    List {
        folder: String,
    },
    /// Into a folder of this computer, under a name that is still free.
    Fetch {
        path: String,
        to: String,
    },
    Send {
        file: FileIn,
        path: String,
    },
    Remove {
        path: String,
        folder: bool,
    },
    Rename {
        from: String,
        to: String,
    },
    MakeFolder {
        path: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FileRequest {
    pub id: String,
    pub step: FileStep,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FilesNow {
    /// What is in the folder that the step was about.
    pub files: Vec<RemoteFile>,
    /// Where a fetched file is on this computer.
    pub saved: Option<String>,
}

/// Does it, and lists the folder it concerns.
pub async fn file_step(call: &Call, q: FileRequest) -> Result<FilesNow> {
    let (place, f) = files(call, &q.id).await?;
    let noted = |what: String, done: Result<(), vertex_term::TermError>| {
        let outcome = done.as_ref().map_or_else(ToString::to_string, |()| "ok".to_owned());
        call.record("files.change", &place, &what, &outcome);
        done
    };
    let parent = |p: &str| {
        p.rsplit_once('/')
            .map_or_else(|| "/".to_owned(), |(d, _)| if d.is_empty() { "/".into() } else { d.to_owned() })
    };
    let progress = |done: u64, size: u64| call.progress(done as usize, Some(size as usize), "bytes");
    let mut saved = None;
    let folder = match q.step {
        FileStep::List { folder } => folder,
        FileStep::Fetch { path, to } => {
            let _busy = call.app.busy(format!("{path} is being fetched"));
            let to = f.fetch(&path, &existing_folder(&to)?, progress).await?;
            saved = Some(to.display().to_string());
            parent(&path)
        }
        FileStep::Send { file, path } => {
            let _busy = call.app.busy(format!("{path} is being sent"));
            let sent = match &file {
                FileIn::Path { path: from } => f.send(Path::new(from), &path, progress).await,
                FileIn::Data { .. } => {
                    let data = file.read()?;
                    f.send_from(data.as_slice(), data.len() as u64, &path, progress).await
                }
            };
            noted(format!("sent {path}"), sent.map(|_| ()))?;
            parent(&path)
        }
        FileStep::Remove { path, folder } => {
            noted(format!("deleted {path}"), f.remove(&path, folder).await)?;
            parent(&path)
        }
        FileStep::Rename { from, to } => {
            noted(format!("renamed {from} to {to}"), f.rename(&from, &to).await)?;
            parent(&to)
        }
        FileStep::MakeFolder { path } => {
            noted(format!("made the folder {path}"), f.make_folder(&path).await)?;
            parent(&path)
        }
    };
    Ok(FilesNow { files: f.list(&folder).await?, saved })
}

pub async fn close_files(call: &Call, id: String) -> Result<Nothing> {
    call.desk.files.lock().await.remove(&id);
    Ok(Nothing {})
}

// ---------------------------------------------------------------- drop box ---

/// A place devices can send files to and fetch files from.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DropboxInfo {
    pub address: String,
    pub user: String,
    pub password: String,
    pub fingerprint: String,
    pub folder: String,
    /// Commands for a firewall to send its files here.
    pub commands: Vec<String>,
}

impl DropboxInfo {
    fn of(d: &Dropbox) -> Self {
        let (ip, port) = (d.address.ip(), d.address.port());
        let to = format!("{USER}@{ip}:/");
        // Older releases do not know the word, so it is left out where it is not needed.
        let other = if port == 22 { String::new() } else { format!(" remote-port {port}") };
        Self {
            address: d.address.to_string(),
            user: USER.to_owned(),
            password: d.password.clone(),
            fingerprint: d.fingerprint.clone(),
            folder: d.folder.display().to_string(),
            commands: vec![
                format!("scp export tech-support{other} to {to}"),
                format!("scp export configuration{other} from running-config.xml to {to}"),
                format!("scp export filter-pcap{other} from <file> to {to}"),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DropboxStart {
    pub folder: String,
    /// The address of this computer that devices can reach.
    pub address: String,
    pub port: u16,
}

pub async fn dropbox_start(call: &Call, q: DropboxStart) -> Result<DropboxInfo> {
    let folder = existing_folder(&q.folder)?;
    let ip: IpAddr = q.address.trim().parse().map_err(|_| Fault::input("Write the address as 192.0.2.10"))?;
    let mut slot = call.desk.dropbox.lock().await;
    slot.take();
    let app = Arc::downgrade(&call.app);
    let tell = move |d: &Delivery| {
        if let Some(app) = app.upgrade() {
            delivered(&app, d);
        }
    };
    let d = Dropbox::start(folder, ip, q.port, tell).await?;
    let info = DropboxInfo::of(&d);
    call.record("dropbox.start", &info.address, &info.folder, "ok");
    *slot = Some(d);
    Ok(info)
}

/// Remembers what became of a file, for windows that are opened later as well.
fn delivered(app: &App, d: &Delivery) {
    {
        let mut all = app.desk.deliveries.lock();
        match all.iter_mut().find(|known| known.id == d.id) {
            Some(known) => *known = d.clone(),
            None => {
                all.push_front(d.clone());
                all.truncate(200);
            }
        }
    }
    if d.state != DeliveryState::Running {
        let action = if d.fetched { "dropbox.give" } else { "dropbox.receive" };
        app.record(action, &d.from, &d.file, d.problem.as_deref().unwrap_or("ok"));
    }
    app.tell(AppEvent::Dropbox { delivery: d.clone() });
}

/// Files that were sent to the drop box or fetched from it, the newest first.
pub async fn deliveries(call: &Call, _: Nothing) -> Result<Vec<Delivery>> {
    Ok(call.desk.deliveries.lock().iter().cloned().collect())
}

pub async fn dropbox_stop(call: &Call, _: Nothing) -> Result<Nothing> {
    call.desk.dropbox.lock().await.take();
    Ok(Nothing {})
}

pub async fn dropbox_status(call: &Call, _: Nothing) -> Result<Option<DropboxInfo>> {
    Ok(call.desk.dropbox.lock().await.as_ref().map(DropboxInfo::of))
}

/// Addresses of this computer that others could reach it at.
pub async fn own_addresses(_: &Call, _: Nothing) -> Result<Vec<String>> {
    // Nothing is sent. The system only picks the address it would use.
    let towards = ["192.0.2.1:9", "10.0.0.1:9", "172.16.0.1:9", "192.168.0.1:9"];
    let mut out: Vec<String> = Vec::new();
    for t in towards {
        let found = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| {
            s.connect(t)?;
            s.local_addr()
        });
        if let Ok(a) = found.map(|a| a.ip().to_string())
            && !out.contains(&a)
            && a != "0.0.0.0"
        {
            out.push(a);
        }
    }
    Ok(out)
}
