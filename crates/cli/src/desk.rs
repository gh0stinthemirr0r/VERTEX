//! The application without a window, with everything in a folder that is
//! thrown away afterwards.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tempfile::TempDir;
use vertex_core::{App, Fault, Keys, Result};
use vertex_vault::{KeyStore, VaultError};
use zeroize::Zeroizing;

/// Keeps the vault's key in memory, so that nothing outlives the program.
#[derive(Default)]
struct Memory(parking_lot::Mutex<Option<Zeroizing<Vec<u8>>>>);

impl KeyStore for Memory {
    fn save(&self, key: &[u8]) -> Result<(), VaultError> {
        *self.0.lock() = Some(Zeroizing::new(key.to_vec()));
        Ok(())
    }
    fn load(&self) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        self.0.lock().clone().ok_or_else(|| VaultError::System("nothing is kept".into()))
    }
    fn forget(&self) -> Result<(), VaultError> {
        self.0.lock().take();
        Ok(())
    }
}

/// Folders for one run are called this, and more.
const SPARE: &str = "vertex-temporary-";
/// A younger folder may be about to be used.
const YOUNG: Duration = Duration::from_secs(60);

/// A folder that is gone after this run. Before that, those of earlier runs go
/// that were ended from outside and could not do it themselves.
pub fn spare() -> Result<TempDir> {
    clear_spares(&std::env::temp_dir(), YOUNG);
    let mut new = tempfile::Builder::new();
    new.prefix(SPARE);
    // Everybody can look into the place for temporary files on Linux.
    #[cfg(unix)]
    new.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    Ok(new.tempdir()?)
}

fn clear_spares(within: &Path, young: Duration) {
    for old in std::fs::read_dir(within).into_iter().flatten().flatten() {
        let ours = old.file_name().to_string_lossy().starts_with(SPARE)
            && old.file_type().is_ok_and(|t| t.is_dir())
            && old.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e >= young));
        // Whoever still uses it holds this file.
        let hold = old.path().join("in-use");
        let free = || {
            hold.symlink_metadata().is_ok_and(|m| m.is_file())
                && File::open(&hold).is_ok_and(|f| f.try_lock().is_ok())
        };
        if ours && free() {
            let _ = std::fs::remove_dir_all(old.path());
        }
    }
}

/// Keys that are gone when the program ends.
pub fn in_memory() -> Keys {
    Keys::Other(Box::<Memory>::default())
}

pub struct Desk {
    app: Arc<App>,
    /// Something that was asked is only simulated.
    simulated: AtomicBool,
    _folder: TempDir,
}

/// The variable a key for the XML API is taken from. It never belongs on the
/// command line, where other users of a computer can read it.
pub const KEY: &str = "VERTEX_API_KEY";

impl Desk {
    pub fn open() -> Result<Self> {
        let folder = spare()?;
        let app = App::open(folder.path(), in_memory())?;
        Ok(Self { app, simulated: AtomicBool::new(false), _folder: folder })
    }

    pub async fn call<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<T> {
        let text = self.app.call(method, params, None).await?;
        Ok(serde_json::from_str(&text)?)
    }

    /// An answer with a mark, if it is about something simulated.
    pub fn marked(&self, mut answer: Value) -> Value {
        if self.simulated.load(Ordering::Relaxed) {
            let all = match &mut answer {
                Value::Array(all) => all.as_mut_slice(),
                one => std::slice::from_mut(one),
            };
            for a in all.iter_mut().filter_map(Value::as_object_mut) {
                a.insert("simulated".into(), true.into());
            }
        }
        answer
    }

    /// Opens an exported file, or reads the configuration of a device given
    /// as `https://` and its address.
    pub async fn source(&self, config: &str, fingerprint: Option<&str>) -> Result<String> {
        if let Some(address) = config.strip_prefix("https://") {
            let key = std::env::var(KEY)
                .map_err(|_| Fault::input(format!("Put the API key of {address} into the variable {KEY}")))?;
            let trust = match fingerprint {
                Some(f) => json!({ "type": "pinned", "fingerprint": f }),
                None => json!({ "type": "system" }),
            };
            let new = json!({
                "name": address,
                "address": address.trim_end_matches('/'),
                "trust": trust,
                "login": { "type": "key", "key": key },
                "access": "readOnly",
            });
            let made: Value = self.call("connections.add", new).await?;
            if made["lab"] == true {
                self.simulated.store(true, Ordering::Relaxed);
                eprintln!("{address} is simulated. Nothing here is real.");
            }
            let id = made["id"].as_str().unwrap_or_default().to_owned();
            let _: Value = self.call("config.fetch", json!(id)).await?;
            return Ok(id);
        }
        if !Path::new(config).is_file() {
            return Err(Fault::input(format!("There is no file {config}")));
        }
        let made: Value = self.call("files.import", json!({ "type": "path", "path": config })).await?;
        Ok(made["id"].as_str().unwrap_or_default().to_owned())
    }

    /// The configuration a question is about, with the device group, virtual
    /// system or firewall that was asked for by name.
    pub async fn on(&self, source: &str, target: Option<&str>) -> Result<Value> {
        let Some(wanted) = target else { return Ok(json!({ "source": source })) };
        let outline: Value = self.call("policy.outline", json!({ "source": source })).await?;
        let of = |list: &str| outline[list].as_array().cloned().unwrap_or_default();
        let same = |v: &Value| v.as_str().is_some_and(|n| n.eq_ignore_ascii_case(wanted));
        if let Some(s) = of("scopes").iter().find(|s| same(&s["name"]) || same(&s["label"])) {
            return Ok(json!({ "source": source, "target": s["target"] }));
        }
        // As reports call a virtual system.
        if let Some(p) = of("places").iter().find(|p| same(&p[0])) {
            return Ok(json!({ "source": source, "target": p[1] }));
        }
        let (name, vsys) = wanted.split_once('/').map_or((wanted, None), |(n, v)| (n, Some(v)));
        let same = |v: &Value| v.as_str().is_some_and(|n| n.eq_ignore_ascii_case(name));
        if let Some(d) = of("devices").iter().find(|d| same(&d["name"]) || same(&d["serial"])) {
            let first = d["systems"][0][0].as_str().unwrap_or("vsys1");
            let target = json!({ "type": "device", "serial": d["serial"], "vsys": vsys.unwrap_or(first) });
            return Ok(json!({ "source": source, "target": target }));
        }
        let mut known: Vec<String> =
            of("scopes").iter().chain(&of("devices")).map(|s| s["name"].to_string()).collect();
        let more = known.len().saturating_sub(20);
        known.truncate(20);
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        Err(Fault::input(format!(
            "There is no ‘{wanted}’ in this configuration. It has {}{more}",
            known.join(", ")
        )))
    }

    /// Every place in a configuration that has a policy of its own.
    pub async fn places(&self, source: &str) -> Result<Vec<(String, Value)>> {
        let outline: Value = self.call("policy.outline", json!({ "source": source })).await?;
        let all: Vec<(String, Value)> = serde_json::from_value(outline["places"].clone())?;
        Ok(all.into_iter().map(|(n, t)| (n, json!({ "source": source, "target": t }))).collect())
    }

    /// Every rule that fits a filter, with the verdict on it and every name.
    pub async fn rules(&self, on: Value, filter: &str) -> Result<Value> {
        let _: Value = self.call("policy.assess", on.clone()).await?;
        let mut all: Vec<Value> = Vec::new();
        loop {
            let q = json!({
                "on": on, "filter": filter, "offset": all.len(), "limit": 1000, "whole": true,
            });
            let mut page: Value = self.call("policy.rules", q).await?;
            let rows = page["rows"].as_array_mut().map(std::mem::take).unwrap_or_default();
            let done = rows.is_empty();
            all.extend(rows);
            if done || all.len() as u64 >= page["matched"].as_u64().unwrap_or(0) {
                page["rows"] = Value::Array(all);
                return Ok(page);
            }
        }
    }

    /// Contents of a result that was not written to a file.
    pub fn contents(file: &Value) -> Result<Vec<u8>> {
        let data = file["data"].as_str().unwrap_or_default();
        STANDARD.decode(data).map_err(Fault::internal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn nobody_else_can_look_into_a_spare_folder() {
        use std::os::unix::fs::PermissionsExt;
        let folder = spare().unwrap();
        assert_eq!(folder.path().metadata().unwrap().permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn only_folders_nobody_uses_are_cleared() {
        let within = tempfile::tempdir().unwrap();
        let folder = |name: &str, hold: bool| {
            let f = within.path().join(name);
            std::fs::create_dir(&f).unwrap();
            hold.then(|| File::create(f.join("in-use")).unwrap())
        };
        let used = folder("vertex-temporary-used", true).unwrap();
        used.lock().unwrap();
        drop(folder("vertex-temporary-left", true));
        folder("vertex-temporary-strange", false);
        drop(folder("vertex-other", true));
        let left = |young| {
            clear_spares(within.path(), young);
            let all = std::fs::read_dir(within.path()).unwrap().flatten();
            let mut all: Vec<_> = all.map(|e| e.file_name().into_string().unwrap()).collect();
            all.sort();
            all
        };
        assert_eq!(left(YOUNG).len(), 4);
        assert_eq!(
            left(Duration::ZERO),
            ["vertex-other", "vertex-temporary-strange", "vertex-temporary-used"]
        );
    }
}
