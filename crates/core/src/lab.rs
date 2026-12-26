//! The simulated network, connected like real devices but kept apart.

use crate::app::App;
use crate::fault::{Fault, Result};
use crate::links::{Login, Source, TrustChoice};
use parking_lot::Mutex;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use ts_rs::TS;
use vertex_lab::{ACCOUNTS, Lab, Runner, Trouble};
use vertex_panos::{Access, Client, Endpoint, Options, Trust};

pub struct Running {
    lab: Lab,
    consoles: Vec<(&'static str, SocketAddr)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LabDevice {
    pub name: String,
    pub model: String,
    pub serial: String,
    pub api: String,
    pub console: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LabTrouble {
    pub trouble: Trouble,
    pub title: String,
    pub about: String,
    pub device: String,
    /// For how long it has been going on, if it is.
    pub minutes: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LabStatus {
    pub running: bool,
    pub devices: Vec<LabDevice>,
    pub troubles: Vec<LabTrouble>,
    pub user: String,
    pub password: String,
}

/// Answers a console the way the XML API answers.
fn runner(apis: HashMap<&'static str, SocketAddr>) -> Runner {
    let open: Arc<Mutex<HashMap<(&'static str, String), Client>>> = Arc::default();
    let apis = Arc::new(apis);
    Arc::new(move |device, user, line| {
        let (open, apis) = (open.clone(), apis.clone());
        Box::pin(async move {
            let known = open.lock().get(&(device, user.clone())).cloned();
            let client = match known {
                Some(c) => c,
                None => match sign_in(&apis, device, &user).await {
                    Ok(c) => {
                        open.lock().insert((device, user), c.clone());
                        c
                    }
                    Err(e) => return format!("Server error : {}", e.message),
                },
            };
            let out = vertex_diag::run_command(&client, &line).await;
            match out.error {
                Some(_) if out.console => "This command is not simulated.".to_owned(),
                Some(e) => format!("Server error : {e}"),
                None => out.text,
            }
        })
    })
}

async fn sign_in(apis: &HashMap<&'static str, SocketAddr>, device: &str, user: &str) -> Result<Client> {
    let account = ACCOUNTS.iter().find(|a| a.0 == user);
    let (Some(address), Some(account)) = (apis.get(device), account) else {
        return Err(Fault::missing("no such device"));
    };
    let endpoint: Endpoint = address.to_string().parse()?;
    let seen = vertex_panos::inspect_certificate(&endpoint, Duration::from_secs(5)).await?;
    let trust = Trust::Pinned(seen.fingerprint.parse()?);
    let password = SecretString::from(account.1.to_owned());
    let key =
        Client::keygen(endpoint.clone(), trust.clone(), user, &password, Duration::from_secs(10)).await?;
    let access = if account.2 { Access::Full } else { Access::ReadOnly };
    Ok(Client::open(endpoint, trust, key, Options { access, ..Options::default() })?)
}

impl App {
    /// Starts the simulated network and connects to it.
    pub async fn start_lab(self: &Arc<Self>) -> Result<LabStatus> {
        let mut slot = self.lab.lock().await;
        if slot.is_none() {
            let lab = Lab::start(None).await.map_err(Fault::internal)?;
            lab.declare();
            let apis = lab.endpoints().iter().map(|e| (e.name, e.address)).collect();
            let consoles = lab.open_consoles(None, runner(apis)).await.map_err(Fault::internal)?;
            // Panorama first: it says which firewalls it manages.
            let mut managed: Vec<String> = Vec::new();
            let mut ends: Vec<_> = lab.endpoints().to_vec();
            ends.sort_by_key(|e| e.model != "Panorama");
            for e in ends {
                if managed.iter().any(|m| m == e.serial) {
                    continue;
                }
                let endpoint: Endpoint = e.address.to_string().parse()?;
                let seen = vertex_panos::inspect_certificate(&endpoint, Duration::from_secs(5)).await?;
                let trust = TrustChoice::Pinned { fingerprint: seen.fingerprint };
                let (user, password, _) = ACCOUNTS[0];
                let login = Login::Password { user: user.into(), password: password.into(), remember: false };
                let c =
                    self.connect(e.name, &e.address.to_string(), trust, login, Access::Full, true).await?;
                managed.extend(c.devices.iter().map(|d| d.serial.clone()));
            }
            *slot = Some(Running { lab, consoles });
        }
        drop(slot);
        self.lab_status().await
    }

    pub async fn stop_lab(self: &Arc<Self>) -> Result<LabStatus> {
        for c in self.links.all().into_iter().filter(|c| c.lab) {
            self.disconnect(&c.id)?;
        }
        self.clear_lab()?;
        self.lab.lock().await.take();
        self.lab_status().await
    }

    pub async fn lab_status(&self) -> Result<LabStatus> {
        let slot = self.lab.lock().await;
        let run = slot.as_ref();
        let going = run.map(|r| r.lab.troubles()).unwrap_or_default();
        let console = |name: &str| {
            let found = run.and_then(|r| r.consoles.iter().find(|c| c.0 == name));
            found.map(|c| c.1.to_string()).unwrap_or_default()
        };
        let devices = run.iter().flat_map(|r| r.lab.endpoints()).map(|e| LabDevice {
            name: e.name.to_owned(),
            model: e.model.to_owned(),
            serial: e.serial.to_owned(),
            api: e.address.to_string(),
            console: console(e.name),
        });
        let troubles = Trouble::ALL.into_iter().map(|t| LabTrouble {
            trouble: t,
            title: t.title().to_owned(),
            about: t.about().to_owned(),
            device: t.device().to_owned(),
            minutes: going.iter().find(|g| g.0 == t).map(|g| g.1 / 60.0),
        });
        Ok(LabStatus {
            running: run.is_some(),
            devices: devices.collect(),
            troubles: troubles.collect(),
            user: ACCOUNTS[0].0.to_owned(),
            password: ACCOUNTS[0].1.to_owned(),
        })
    }

    /// Lets something go wrong in the lab, or ends it.
    pub async fn set_trouble(&self, trouble: Trouble, on: bool, minutes_ago: f64) -> Result<LabStatus> {
        {
            let slot = self.lab.lock().await;
            let run = slot.as_ref().ok_or_else(|| Fault::input("The lab is not running"))?;
            if on { run.lab.begin(trouble, minutes_ago * 60.0) } else { run.lab.end(trouble) }
        }
        self.lab_status().await
    }

    /// Where the console of a device of this lab listens. One that runs
    /// elsewhere is reached like any other device.
    pub(crate) async fn lab_console(&self, s: &Source) -> Option<SocketAddr> {
        let at = self.links.get(&s.id).ok()?.address;
        let slot = self.lab.lock().await;
        let run = slot.as_ref()?;
        let ends = run.lab.endpoints();
        let to = ends.iter().find(|e| e.address.to_string() == at)?;
        // A firewall behind the Panorama is known by its serial number.
        let name = ends.iter().find(|e| e.serial == s.serial).unwrap_or(to).name;
        run.consoles.iter().find(|c| c.0 == name).map(|c| c.1)
    }
}
