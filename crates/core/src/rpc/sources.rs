//! Connections, imported files, the lab, and stored configurations.

use super::{FileIn, FileOut, Nothing, moment};
use crate::app::Call;
use crate::events::AppEvent;
use crate::fault::{Fault, FaultKind, Result};
use crate::lab::LabStatus;
use crate::links::{Connection, ImportedFile, Login, Source, TrustChoice, new_id};
use crate::models::LISTS;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use ts_rs::TS;
use vertex_diag::Bundle;
use vertex_estate::Estate;
use vertex_lab::Trouble;
use vertex_panos::{Access, Certificate, Endpoint};
use vertex_store::{Snapshot, now};

pub async fn list(call: &Call, _: Nothing) -> Result<Vec<Source>> {
    call.sources()
}

pub async fn connections(call: &Call, _: Nothing) -> Result<Vec<Connection>> {
    Ok(call.links.all())
}

/// Reads the certificate at an address, before anything is sent there.
pub async fn inspect(_: &Call, address: String) -> Result<Certificate> {
    let endpoint: Endpoint = address.parse()?;
    Ok(vertex_panos::inspect_certificate(&endpoint, Duration::from_secs(10)).await?)
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewConnection {
    pub name: String,
    pub address: String,
    pub trust: TrustChoice,
    pub login: Login,
    pub access: Access,
}

pub async fn add(call: &Call, n: NewConnection) -> Result<Connection> {
    let done = call.connect(&n.name, &n.address, n.trust, n.login, n.access, false).await;
    match done {
        // Shows what to compare, without another round trip.
        Err(mut f) if matches!(f.kind, FaultKind::Untrusted | FaultKind::Changed) => {
            if let Ok(endpoint) = n.address.parse() {
                let found = vertex_panos::inspect_certificate(&endpoint, Duration::from_secs(10)).await;
                f.certificate = found.ok().map(Box::new);
            }
            Err(f)
        }
        done => done,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct ConnectionChange {
    pub id: String,
    pub name: Option<String>,
    pub access: Option<Access>,
    pub trust: Option<TrustChoice>,
}

pub async fn update(call: &Call, change: ConnectionChange) -> Result<Connection> {
    let mut what = Vec::new();
    let c = call.change_connection(&change.id, |c| {
        if let Some(name) = change.name.filter(|n| !n.trim().is_empty()) {
            c.name = name.trim().to_owned();
        }
        if let Some(access) = change.access.filter(|a| *a != c.access) {
            c.access = access;
            what.push(if access == Access::Full { "may now make changes" } else { "is now read-only" });
        }
        if let Some(trust) = change.trust {
            c.trust = trust;
            what.push("trusts another certificate");
        }
    })?;
    if !what.is_empty() && !c.lab {
        call.record("connection.change", &c.name, &what.join(", "), "ok");
    }
    Ok(c)
}

pub async fn remove(call: &Call, id: String) -> Result<Nothing> {
    let app = call.app.clone();
    let done = move || {
        if let Some(f) = app.store.get::<ImportedFile>("file", &id)? {
            app.remove_file(&f)?;
        } else {
            app.disconnect(&id)?;
        }
        Ok(())
    };
    call.work(done).await?;
    // Nobody has to wait for this.
    let app = call.app.clone();
    tokio::task::spawn_blocking(move || {
        if let Err(e) = app.store.shrink() {
            tracing::warn!(error = %e, "the database keeps its size");
        }
    });
    Ok(Nothing {})
}

pub async fn refresh(call: &Call, id: String) -> Result<Connection> {
    call.app.refresh(&id).await
}

// ------------------------------------------------------------------- files ---

/// Whether this is a compressed archive rather than text.
fn is_archive(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x1f, 0x8b])
}

pub async fn import(call: &Call, file: FileIn) -> Result<Source> {
    add_file(call, file.name(), false, move || file.read()).await
}

/// Keeps a configuration or tech-support file as a source. `lab` when it came
/// from a simulated device.
pub(super) async fn add_file(
    call: &Call,
    name: String,
    lab: bool,
    file: impl FnOnce() -> Result<Vec<u8>> + Send + 'static,
) -> Result<Source> {
    let app = call.app.clone();
    let id = call
        .work(move || {
            let bytes = file()?;
            let mut read = None;
            let id = new_id("f");
            let mut info = ImportedFile {
                id: id.clone(),
                name,
                added_at: now(),
                bundle: false,
                lab,
                model: String::new(),
                version: String::new(),
                serial: String::new(),
                hostname: String::new(),
            };
            let xml = if is_archive(&bytes) {
                let bundle = Bundle::read(bytes.as_slice())
                    .map_err(|e| Fault::input(e.to_string()).about(&info.name))?;
                let get = |n: &str| bundle.info(n).unwrap_or_default().to_owned();
                info.lab |= get("vertex-lab") == "yes";
                (info.model, info.version) = (get("model"), get("sw-version"));
                (info.serial, info.hostname) = (get("serial"), get("hostname"));
                info.bundle = true;
                let xml = bundle.configuration().map(|c| c.as_bytes().to_vec());
                read = Some((bytes, bundle));
                xml
            } else {
                Some(bytes)
            };
            if let Some(xml) = xml {
                let estate = Estate::from_xml(&xml).map_err(|e| {
                    Fault::input(format!(
                        "{} is neither a PAN-OS configuration nor a tech-support file: {e}",
                        info.name
                    ))
                })?;
                if info.version.is_empty() {
                    info.version =
                        estate.config_version.as_ref().map(ToString::to_string).unwrap_or_default();
                }
                if info.hostname.is_empty() {
                    info.hostname = estate.hostname.as_ref().map(ToString::to_string).unwrap_or_default();
                }
                app.store.add_snapshot(&id, &xml, "imported")?;
            }
            if let (Some((bytes, bundle)), Some(place)) = (read, info.place(&app.folder)) {
                std::fs::create_dir_all(app.folder.join("files"))?;
                std::fs::write(place, bytes)?;
                app.desk.bundles.lock().insert(id.clone(), Arc::new(bundle));
            }
            app.store.put("file", &id, &info)?;
            Ok(id)
        })
        .await?;
    call.tell(AppEvent::Sources);
    call.source(&id)
}

// --------------------------------------------------------------------- lab ---

pub async fn lab_status(call: &Call, _: Nothing) -> Result<LabStatus> {
    call.app.lab_status().await
}

pub async fn lab_start(call: &Call, _: Nothing) -> Result<LabStatus> {
    call.app.start_lab().await
}

pub async fn lab_stop(call: &Call, _: Nothing) -> Result<LabStatus> {
    call.app.stop_lab().await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TroubleSwitch {
    pub trouble: Trouble,
    pub on: bool,
    pub minutes_ago: f64,
}

pub async fn lab_trouble(call: &Call, t: TroubleSwitch) -> Result<LabStatus> {
    call.set_trouble(t.trouble, t.on, t.minutes_ago).await
}

// --------------------------------------------------------------- snapshots ---

/// A configuration read from a device, and whether it was already known.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Fetched {
    pub snapshot: Snapshot,
    pub new: bool,
}

pub async fn fetch(call: &Call, source: String) -> Result<Fetched> {
    let (snapshot, new) = call.app.fetch(&source, "by hand").await?;
    Ok(Fetched { snapshot, new })
}

pub async fn snapshots(call: &Call, source: Option<String>) -> Result<Vec<Snapshot>> {
    Ok(call.store.snapshots(source.as_deref())?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotNote {
    pub id: i64,
    pub note: String,
    pub pinned: bool,
}

pub async fn describe_snapshot(call: &Call, n: SnapshotNote) -> Result<Snapshot> {
    Ok(call.store.describe_snapshot(n.id, &n.note, n.pinned)?)
}

pub async fn remove_snapshot(call: &Call, id: i64) -> Result<Nothing> {
    let s = call.store.snapshot(id)?;
    call.store.remove_snapshot(id)?;
    call.models.forget(id);
    call.store.remove(LISTS, &id.to_string())?;
    let taken = format!("taken {}", moment(s.taken_at));
    call.record("snapshot.remove", &call.label_of(&s.source), &taken, "ok");
    call.tell(AppEvent::Sources);
    Ok(Nothing {})
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct SnapshotExport {
    pub id: i64,
    /// Where to write it. Without it, the contents come back.
    pub path: Option<String>,
}

pub async fn export_snapshot(call: &Call, e: SnapshotExport) -> Result<FileOut> {
    let s = call.store.snapshot(e.id)?;
    let bytes = call.store.snapshot_contents(e.id)?;
    let name = call.source(&s.source).map_or_else(
        |_| "configuration".to_owned(),
        |s| if s.lab { format!("{}-lab", s.name) } else { s.name },
    );
    let stamp = moment(s.taken_at).replace([' ', ':'], "-");
    let taken = format!("taken {}", moment(s.taken_at));
    call.record("snapshot.export", &call.label_of(&s.source), &taken, "ok");
    FileOut::give(format!("{name}-{stamp}.xml"), &bytes, e.path.as_deref())
}
