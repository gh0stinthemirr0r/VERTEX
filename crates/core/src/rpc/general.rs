//! The application itself, the vault, the activity log and the search field.

use super::{FileIn, Nothing};
use crate::app::Call;
use crate::backup::{self, Backup};
use crate::events::AppEvent;
use crate::fault::{Fault, Result};
use crate::links::SourceKind;
use crate::models::On;
use crate::watch::Settings;
use flate2::read::GzDecoder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::PathBuf;
use ts_rs::TS;
use vertex_engine::{Packet, RuleLink};
use vertex_estate::ScopeId;
use vertex_net::IpSet;
use vertex_store::{Activity, ActivityCheck, ActivityQuery};
use vertex_term::dropbox::DeliveryState;
use vertex_vault::VaultStatus;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub folder: String,
    /// Where files from elsewhere usually go on this computer.
    pub downloads: String,
    pub user: String,
    pub system: String,
    /// Whether somebody who can change the database could also forge the log.
    pub sealed_log: bool,
    /// Everything a backup holds.
    pub data_bytes: f64,
    /// The backup that takes the place of the data with the next start.
    pub restoring: Option<Backup>,
    /// Folders with data that a restore has replaced.
    pub replaced: Vec<String>,
    pub checks: u32,
    pub signatures: u32,
    pub runbooks: u32,
    pub commands: u32,
}

fn downloads() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let usual = home.join("Downloads");
    Some(if usual.is_dir() { usual } else { home })
}

pub async fn info(call: &Call, _: Nothing) -> Result<AppInfo> {
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        folder: call.folder.display().to_string(),
        downloads: downloads().unwrap_or_default().display().to_string(),
        user: call.user.clone(),
        system: std::env::consts::OS.to_owned(),
        sealed_log: call.sealed_log,
        data_bytes: backup::size(&call.app)? as f64,
        restoring: backup::prepared(&call.folder),
        replaced: backup::replaced(&call.folder),
        checks: vertex_engine::audit::catalogue().len() as u32,
        signatures: vertex_diag::signatures().len() as u32,
        runbooks: vertex_diag::runbooks().len() as u32,
        commands: vertex_diag::command_reference().len() as u32,
    })
}

pub async fn settings(call: &Call, _: Nothing) -> Result<Settings> {
    Ok(call.settings())
}

pub async fn set_settings(call: &Call, s: Settings) -> Result<Settings> {
    call.store.put("settings", "app", &s)?;
    Ok(call.settings())
}

/// Preferences of the window, which the core does not need to understand.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Preference {
    pub name: String,
    /// JSON text. Empty when nothing was stored.
    pub value: String,
}

pub async fn preference(call: &Call, name: String) -> Result<Preference> {
    let value = call.store.get("preference", &name)?.unwrap_or_default();
    Ok(Preference { name, value })
}

pub async fn set_preference(call: &Call, p: Preference) -> Result<Nothing> {
    call.store.put("preference", &p.name, &p.value)?;
    Ok(Nothing {})
}

/// Puts off the moment at which the vault locks itself.
pub async fn used(call: &Call, _: Nothing) -> Result<Nothing> {
    call.app.in_use();
    Ok(Nothing {})
}

/// Stops the request with this number.
pub async fn cancel(call: &Call, id: String) -> Result<bool> {
    Ok(call.app.cancel(&id))
}

pub async fn back_up(call: &Call, path: String) -> Result<Nothing> {
    // No case loses or gains a file while they are copied.
    let _still = call.desk.cases.lock().await;
    let (watched, _waiting) = backup::Watched::new(call);
    let _busy = call.app.busy("A backup is being written");
    let to = path.clone();
    call.work(move || backup::write(&watched, std::path::Path::new(&to))).await?;
    call.record("app.backup", &path, "", "ok");
    Ok(Nothing {})
}

/// What VERTEX is made of, and under which terms.
pub fn all_licences() -> Result<String> {
    let packed: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/licences.gz"));
    let mut text = String::new();
    GzDecoder::new(packed).read_to_string(&mut text).map_err(|e| Fault::internal(e.to_string()))?;
    if text.is_empty() {
        let own = include_str!("../../../../LICENSE");
        text = format!("{own}\nThis program was built without the licences of the components of others.\n");
    }
    Ok(text)
}

pub async fn licences(_: &Call, _: Nothing) -> Result<String> {
    all_licences()
}

/// In words, what would be cut off if the application ended now.
pub async fn unfinished(call: &Call, _: Nothing) -> Result<Vec<String>> {
    let mut all: Vec<String> = call.app.busy.lock().values().cloned().collect();
    let arriving = call.desk.deliveries.lock().iter().filter(|d| d.state == DeliveryState::Running).count();
    let count = |n: usize, one: &str, more: &str| match n {
        0 => None,
        1 => Some(one.to_owned()),
        n => Some(format!("{n} {more}")),
    };
    all.extend(count(
        arriving,
        "A file is on its way through the drop box",
        "files are on their way through the drop box",
    ));
    let consoles = call.desk.terminals.lock().len();
    all.extend(count(consoles, "A console is open", "consoles are open"));
    Ok(all)
}

pub async fn restore(call: &Call, file: FileIn) -> Result<Backup> {
    let (watched, _waiting) = backup::Watched::new(call);
    call.work(move || backup::prepare(&watched, &file)).await
}

pub async fn keep_data(call: &Call, _: Nothing) -> Result<Nothing> {
    let app = call.app.clone();
    call.work(move || backup::withdraw(&app.folder)).await?;
    Ok(Nothing {})
}

// ------------------------------------------------------------------- vault ---

#[derive(Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum VaultStep {
    Unlock {
        password: String,
    },
    /// Opens it with the user's sign-in to this computer.
    UnlockWithSystem,
    Lock,
    SetPassword {
        password: String,
    },
    RemovePassword,
    UseSystem,
    StopUsingSystem,
}

pub async fn vault_status(call: &Call, _: Nothing) -> Result<VaultStatus> {
    Ok(call.vault.status())
}

pub async fn vault_change(call: &Call, step: VaultStep) -> Result<VaultStatus> {
    let app = call.app.clone();
    app.in_use();
    // Turning a password into a key takes a moment on purpose.
    let (what, done) = call
        .work(move || {
            let v = &app.vault;
            Ok(match step {
                VaultStep::Unlock { password } => ("vault.unlock", v.unlock(&SecretString::from(password))),
                VaultStep::UnlockWithSystem => ("vault.unlock", v.unlock_with_system()),
                VaultStep::Lock => {
                    app.lock_vault();
                    ("vault.lock", Ok(()))
                }
                VaultStep::SetPassword { password } => {
                    ("vault.password", v.set_password(&SecretString::from(password)))
                }
                VaultStep::RemovePassword => ("vault.password", v.remove_password()),
                VaultStep::UseSystem => ("vault.system", v.use_system()),
                VaultStep::StopUsingSystem => ("vault.system", v.stop_using_system()),
            })
        })
        .await?;
    let outcome = done.as_ref().map_or_else(ToString::to_string, |()| "ok".to_owned());
    call.record(what, "", "", &outcome);
    done?;
    let status = call.vault.status();
    call.tell(AppEvent::Vault { status: status.clone() });
    if what == "vault.unlock" {
        call.watches.hurry();
    }
    Ok(status)
}

// ---------------------------------------------------------------- activity ---

pub async fn activity(call: &Call, q: ActivityQuery) -> Result<Vec<Activity>> {
    Ok(call.store.activity(&q)?)
}

pub async fn check_activity(call: &Call, _: Nothing) -> Result<ActivityCheck> {
    let app = call.app.clone();
    call.work(move || Ok(app.store.check_activity()?)).await
}

// ------------------------------------------------------------------ search ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct SearchFor {
    pub text: String,
    /// The configuration that is open.
    #[serde(default)]
    pub on: Option<On>,
}

/// Something the text in the search field could mean.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Suggestion {
    /// A session to trace.
    Flow {
        packet: Packet,
        text: String,
    },
    Address {
        text: String,
    },
    Rule {
        rule: RuleLink,
        position: u32,
        note: String,
    },
    Object {
        kind: String,
        scope: ScopeId,
        scope_name: String,
        name: String,
        value: String,
    },
    Device {
        source: String,
        name: String,
        note: String,
    },
    Command {
        command: String,
        text: String,
    },
    Runbook {
        id: String,
        title: String,
        area: String,
    },
    Document {
        kind: String,
        id: String,
        title: String,
        excerpt: String,
    },
}

/// How well a name fits what was typed. Smaller is better.
fn fit(name: &str, typed: &str) -> Option<usize> {
    let name = name.to_lowercase();
    if name == typed {
        return Some(0);
    }
    if name.starts_with(typed) {
        return Some(1);
    }
    let at = name.find(typed)?;
    let whole = name[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
    Some(if whole { 2 } else { 3 })
}

pub async fn search(call: &Call, q: SearchFor) -> Result<Vec<Suggestion>> {
    let text = q.text.trim().to_owned();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let typed = text.to_lowercase();
    let mut out: Vec<Suggestion> = Vec::new();
    if let Ok(packet) = text.parse::<Packet>() {
        out.push(Suggestion::Flow { packet, text: text.clone() });
    } else if IpSet::parse(&text).is_ok() {
        out.push(Suggestion::Address { text: text.clone() });
    }
    let mut devices: Vec<(usize, Suggestion)> = Vec::new();
    for s in call.sources()? {
        let best = [&s.name, &s.address, &s.serial].into_iter().filter_map(|n| fit(n, &typed)).min();
        if let Some(n) = best {
            let kind = match s.kind {
                SourceKind::Panorama => "Panorama",
                SourceKind::Firewall => "Firewall",
                SourceKind::File => "File",
            };
            let note = [kind, &s.model, &s.version]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            devices.push((n, Suggestion::Device { source: s.id, name: s.name, note }));
        }
    }
    devices.sort_by_key(|d| d.0);
    out.extend(devices.into_iter().take(6).map(|d| d.1));

    // Only a configuration that is stored already, so that typing never waits
    // for a device.
    let stored = match &q.on {
        Some(on) if on.snapshot.is_some() => true,
        Some(on) => !call.store.snapshots(Some(&on.source))?.is_empty(),
        None => false,
    };
    if let Some(on) = q.on.filter(|_| stored) {
        let typed = typed.clone();
        let found = call.look(&on, move |l| {
            let mut rules: Vec<(usize, Suggestion)> = Vec::new();
            for (i, r) in l.view.rules.iter().enumerate() {
                if let (Some(n), Some(rule)) = (fit(r.name(), &typed), l.link(i)) {
                    let note =
                        format!("{} in {}", r.rule.action.as_str(), l.view.estate.scope(rule.at.scope).name);
                    rules.push((n, Suggestion::Rule { rule, position: i as u32, note }));
                }
            }
            rules.sort_by_key(|r| r.0);
            let mut objects: Vec<(usize, Suggestion)> = Vec::new();
            for scope in l.view.estate.lineage(l.view.scope) {
                for o in l.view.estate.objects(scope) {
                    let by_value = || o.value.to_lowercase().contains(&typed).then_some(4);
                    if let Some(n) = fit(&o.key.name, &typed).or_else(by_value) {
                        objects.push((
                            n,
                            Suggestion::Object {
                                kind: o.key.kind.slug().to_owned(),
                                scope,
                                scope_name: l.view.estate.scope(scope).name.to_string(),
                                name: o.key.name.to_string(),
                                value: o.value,
                            },
                        ));
                    }
                }
            }
            objects.sort_by_key(|o| o.0);
            let rules = rules.into_iter().take(8).map(|r| r.1);
            Ok(rules.chain(objects.into_iter().take(8).map(|o| o.1)).collect::<Vec<_>>())
        });
        out.extend(found.await?);
    }

    let mut commands: Vec<(usize, Suggestion)> = Vec::new();
    for c in vertex_diag::command_reference() {
        let by_text = || c.text.to_lowercase().contains(&typed).then_some(4);
        if let Some(n) = fit(&c.command, &typed).or_else(by_text) {
            commands.push((n, Suggestion::Command { command: c.command.clone(), text: c.text.clone() }));
        }
    }
    commands.sort_by_key(|c| c.0);
    out.extend(commands.into_iter().take(5).map(|c| c.1));
    let fits = |r: &&vertex_diag::Runbook| {
        r.title.to_lowercase().contains(&typed)
            || r.symptoms.iter().any(|s| s.to_lowercase().contains(&typed))
    };
    out.extend(vertex_diag::runbooks().iter().filter(fits).take(4).map(|r| Suggestion::Runbook {
        id: r.id.clone(),
        title: r.title.clone(),
        area: r.area.clone(),
    }));
    out.extend(call.store.search(&text, 5)?.into_iter().map(|h| Suggestion::Document {
        kind: h.kind,
        id: h.id,
        title: h.title,
        excerpt: h.excerpt,
    }));
    Ok(out)
}
