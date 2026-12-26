//! What the tests of the application share.
#![allow(dead_code)]

pub mod config;

use serde_json::{Value, json};
use std::sync::Arc;
use vertex_core::{App, Fault, Keys};
use vertex_lab::{ACCOUNTS, Lab};
use vertex_vault::{KeyStore, VaultError};
use zeroize::Zeroizing;

/// Keeps the key of the vault in memory.
#[derive(Default)]
pub struct Pocket(parking_lot::Mutex<Option<Vec<u8>>>);

impl KeyStore for Pocket {
    fn save(&self, key: &[u8]) -> Result<(), VaultError> {
        *self.0.lock() = Some(key.to_vec());
        Ok(())
    }
    fn load(&self) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        self.0.lock().clone().map(Zeroizing::new).ok_or_else(|| VaultError::System("empty".into()))
    }
    fn forget(&self) -> Result<(), VaultError> {
        self.0.lock().take();
        Ok(())
    }
}

/// An application of its own, with nothing in it or with the lab.
pub struct Bench {
    pub app: Arc<App>,
    pub folder: tempfile::TempDir,
}

impl Bench {
    pub async fn new(lab: bool) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let app = App::open(folder.path(), Keys::Other(Box::<Pocket>::default())).unwrap();
        let b = Self { app, folder };
        if lab {
            let s = b.ok("lab.start", json!({})).await;
            assert_eq!(s["running"], true);
        }
        b
    }

    pub async fn send(&self, method: &str, params: Value) -> Result<Value, Fault> {
        let text = self.app.call(method, params, Some(method.to_owned())).await?;
        Ok(serde_json::from_str(&text).unwrap())
    }

    pub async fn ok(&self, method: &str, params: Value) -> Value {
        match self.send(method, params).await {
            Ok(v) => v,
            Err(e) => panic!("{method}: {:?} {}", e.kind, e.message),
        }
    }

    pub async fn no(&self, method: &str, params: Value) -> Fault {
        match self.send(method, params).await {
            Ok(v) => panic!("{method} should have failed: {v}"),
            Err(e) => e,
        }
    }

    /// The id of a source by its name.
    pub async fn source(&self, name: &str) -> String {
        let all = self.ok("sources.list", json!({})).await;
        let found = all.as_array().unwrap().iter().find(|s| s["name"] == name);
        found.unwrap_or_else(|| panic!("no source {name} in {all}"))["id"].as_str().unwrap().to_owned()
    }

    /// Connects a device of a lab the way a real one is.
    pub async fn connect(&self, lab: &Lab, name: &str) -> String {
        let address = lab.endpoint(name).unwrap().address.to_string();
        let seen = self.ok("connections.inspect", json!(address)).await;
        let (user, password, _) = ACCOUNTS[0];
        let c = json!({
            "name": name, "address": address, "access": "full",
            "trust": { "type": "pinned", "fingerprint": seen["fingerprint"] },
            "login": { "type": "password", "user": user, "password": password, "remember": false },
        });
        self.ok("connections.add", c).await["id"].as_str().unwrap().to_owned()
    }

    /// The title of a change that is on a device but not committed.
    pub async fn waiting(&self, source: &str) -> Value {
        let all = self.ok("sources.list", json!({})).await;
        let found = all.as_array().unwrap().iter().find(|s| s["id"] == source).unwrap();
        found["waiting"]["title"].clone()
    }
}

pub fn len(v: &Value) -> usize {
    v.as_array().unwrap_or_else(|| panic!("not a list: {v}")).len()
}

pub fn dg(source: &str, name: &str) -> Value {
    json!({ "source": source, "target": { "type": "scope", "name": name } })
}
