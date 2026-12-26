#![allow(clippy::unwrap_used, clippy::panic)]

use secrecy::{ExposeSecret, SecretString};
use std::path::Path;
use std::sync::{Arc, Mutex};
use vertex_vault::{KeyStore, Result, Vault, VaultError, VaultState};
use zeroize::Zeroizing;

/// Stands in for the operating system.
#[derive(Clone, Default)]
struct Memory(Arc<Mutex<Option<Vec<u8>>>>);

impl KeyStore for Memory {
    fn save(&self, key: &[u8]) -> Result<()> {
        *self.0.lock().unwrap() = Some(key.to_vec());
        Ok(())
    }
    fn load(&self) -> Result<Zeroizing<Vec<u8>>> {
        self.0.lock().unwrap().clone().map(Zeroizing::new).ok_or_else(|| VaultError::System("empty".into()))
    }
    fn forget(&self) -> Result<()> {
        self.0.lock().unwrap().take();
        Ok(())
    }
}

fn secret(s: &str) -> SecretString {
    SecretString::from(s)
}

fn open(path: &Path, keys: &Memory) -> Vault {
    Vault::open_with(path.to_path_buf(), Box::new(keys.clone())).unwrap()
}

#[test]
fn keeps_secrets_between_sessions() {
    let folder = tempfile::tempdir().unwrap();
    let (path, keys) = (folder.path().join("deep/vault.json"), Memory::default());
    let v = open(&path, &keys);
    assert_eq!(v.status().state, VaultState::New);
    assert!(matches!(v.put("a", &secret("x")), Err(VaultError::Locked)));
    assert!(matches!(v.set_password(&secret("short")), Err(VaultError::TooShort)));
    v.set_password(&secret("correct horse battery")).unwrap();
    v.put("fw-1", &secret("LUFRPT1-key")).unwrap();
    drop(v);

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("LUFRPT1") && !text.contains("horse"));
    let v = open(&path, &keys);
    assert_eq!(v.status().state, VaultState::Locked);
    assert!(matches!(v.get("fw-1"), Err(VaultError::Locked)));
    assert!(matches!(v.unlock(&secret("wrong password")), Err(VaultError::WrongPassword)));
    v.unlock(&secret("correct horse battery")).unwrap();
    assert_eq!(v.get("fw-1").unwrap().expose_secret(), "LUFRPT1-key");
    assert!(matches!(v.get("other"), Err(VaultError::Missing(_))));
    v.lock();
    assert!(matches!(v.get("fw-1"), Err(VaultError::Locked)));
}

#[test]
fn opens_with_the_computer_or_the_password() {
    let folder = tempfile::tempdir().unwrap();
    let (path, keys) = (folder.path().join("vault.json"), Memory::default());
    let v = open(&path, &keys);
    v.use_system().unwrap();
    v.put("a", &secret("one")).unwrap();
    assert!(matches!(v.stop_using_system(), Err(VaultError::LastProtection)));
    v.set_password(&secret("a long password")).unwrap();
    let again = open(&path, &keys);
    again.unlock_with_system().unwrap();
    assert_eq!(again.get("a").unwrap().expose_secret(), "one");
    again.stop_using_system().unwrap();
    again.lock();
    assert!(again.unlock_with_system().is_err());
    assert!(keys.load().is_err());
    // Changing the password keeps the contents and ends the old one.
    again.unlock(&secret("a long password")).unwrap();
    again.set_password(&secret("another password")).unwrap();
    again.lock();
    assert!(again.unlock(&secret("a long password")).is_err());
    again.unlock(&secret("another password")).unwrap();
    assert_eq!(again.get("a").unwrap().expose_secret(), "one");
}

#[test]
fn notices_tampering() {
    let folder = tempfile::tempdir().unwrap();
    let (path, keys) = (folder.path().join("vault.json"), Memory::default());
    let v = open(&path, &keys);
    v.use_system().unwrap();
    v.put("cheap", &secret("harmless")).unwrap();
    v.put("precious", &secret("root password")).unwrap();
    // Somebody with access to the file swaps two entries.
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replace("cheap", "x").replace("precious", "cheap").replace("\"x\"", "\"precious\""),
    )
    .unwrap();
    let v = open(&path, &keys);
    v.unlock_with_system().unwrap();
    assert!(matches!(v.get("cheap"), Err(VaultError::Damaged)));
    std::fs::write(&path, "{ not json").unwrap();
    let again = || Vault::open_with(folder.path().join("vault.json"), Box::new(keys.clone()));
    assert!(matches!(again(), Err(VaultError::Damaged)));
    std::fs::write(&path, r#"{"format": 99, "items": {}}"#).unwrap();
    assert!(matches!(again(), Err(VaultError::TooNew)));
}

#[test]
fn guessing_becomes_slow() {
    let folder = tempfile::tempdir().unwrap();
    let v = open(&folder.path().join("vault.json"), &Memory::default());
    v.set_password(&secret("a long password")).unwrap();
    v.lock();
    for _ in 0..5 {
        assert!(matches!(v.unlock(&secret("a wrong password")), Err(VaultError::WrongPassword)));
    }
    // Even the right one has to wait now.
    assert!(matches!(v.unlock(&secret("a long password")), Err(VaultError::Wait { seconds: 1..=6 })));
}
