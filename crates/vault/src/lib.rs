//! Encrypted storage for device credentials.
//!
//! A random key encrypts every secret. That key is itself stored encrypted: by
//! a password through Argon2id, by the operating system's credential store, or
//! by both. Each ciphertext is bound to what it is for, so entries cannot be
//! swapped for one another in the file.

mod seal;

use parking_lot::Mutex;
use seal::{Key, Sealed};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use ts_rs::TS;
use zeroize::Zeroizing;

const FORMAT: u32 = 1;
/// Failures before each further attempt has to wait.
const FREE_ATTEMPTS: u32 = 5;
const LONGEST_WAIT: u64 = 300;
pub const SHORTEST_PASSWORD: usize = 10;

pub type Result<T, E = VaultError> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("The vault is locked")]
    Locked,
    #[error("The password is wrong")]
    WrongPassword,
    #[error("Too many attempts. Try again in {seconds} seconds")]
    Wait { seconds: u64 },
    #[error("Use at least {SHORTEST_PASSWORD} characters")]
    TooShort,
    #[error("The vault has no password")]
    NoPassword,
    #[error("At least one way to open the vault must remain")]
    LastProtection,
    #[error("The credential store of this computer is not available: {0}")]
    System(String),
    #[error("Nothing is stored under ‘{0}’")]
    Missing(String),
    #[error("The vault file is damaged or was changed by something else")]
    Damaged,
    #[error("The vault was written by a newer version")]
    TooNew,
    #[error("The vault cannot be read or written: {0}")]
    File(#[from] std::io::Error),
}

/// Holds the vault's key on behalf of the signed-in user.
pub trait KeyStore: Send + Sync {
    fn save(&self, key: &[u8]) -> Result<()>;
    fn load(&self) -> Result<Zeroizing<Vec<u8>>>;
    fn forget(&self) -> Result<()>;
}

/// Windows Credential Manager, macOS Keychain or the Linux secret service.
pub struct SystemKeys {
    account: String,
}

impl SystemKeys {
    /// Keys are kept apart per file they belong to.
    pub fn named(path: &Path) -> Self {
        let digest =
            aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, path.as_os_str().as_encoded_bytes());
        Self { account: format!("vault-{}", hex::encode(&digest.as_ref()[..8])) }
    }

    fn entry(&self) -> Result<keyring::Entry> {
        keyring::Entry::new("VERTEX", &self.account).map_err(|e| VaultError::System(e.to_string()))
    }
}

impl KeyStore for SystemKeys {
    fn save(&self, key: &[u8]) -> Result<()> {
        self.entry()?.set_secret(key).map_err(|e| VaultError::System(e.to_string()))
    }

    fn load(&self) -> Result<Zeroizing<Vec<u8>>> {
        self.entry()?.get_secret().map(Zeroizing::new).map_err(|e| VaultError::System(e.to_string()))
    }

    fn forget(&self) -> Result<()> {
        self.entry()?.delete_credential().map_err(|e| VaultError::System(e.to_string()))
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct PasswordLock {
    salt: String,
    /// Kibibytes, passes and lanes of Argon2id.
    memory: u32,
    passes: u32,
    lanes: u32,
    key: Sealed,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Contents {
    format: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<PasswordLock>,
    /// The key, sealed with one the credential store holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<Sealed>,
    items: BTreeMap<String, Sealed>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VaultState {
    /// Nothing has been stored yet and no protection chosen.
    New,
    Locked,
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub state: VaultState,
    pub has_password: bool,
    /// Opens with the user's sign-in to this computer.
    pub has_system: bool,
    pub items: u32,
}

struct Inner {
    contents: Contents,
    key: Option<Key>,
    failures: u32,
    blocked_until: Option<Instant>,
}

pub struct Vault {
    path: PathBuf,
    system: Box<dyn KeyStore>,
    inner: Mutex<Inner>,
}

impl Vault {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let keys = SystemKeys::named(&path);
        Self::open_with(path, Box::new(keys))
    }

    pub fn open_with(path: PathBuf, system: Box<dyn KeyStore>) -> Result<Self> {
        let contents = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Contents>(&bytes).map_err(|_| VaultError::Damaged)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Contents { format: FORMAT, ..Contents::default() }
            }
            Err(e) => return Err(e.into()),
        };
        if contents.format > FORMAT {
            return Err(VaultError::TooNew);
        }
        let inner = Inner { contents, key: None, failures: 0, blocked_until: None };
        Ok(Self { path, system, inner: Mutex::new(inner) })
    }

    pub fn status(&self) -> VaultStatus {
        let inner = self.inner.lock();
        let c = &inner.contents;
        VaultStatus {
            state: match (&inner.key, c.password.is_some() || c.system.is_some()) {
                (Some(_), _) => VaultState::Open,
                (None, true) => VaultState::Locked,
                (None, false) => VaultState::New,
            },
            has_password: c.password.is_some(),
            has_system: c.system.is_some(),
            items: c.items.len() as u32,
        }
    }

    // ---------------------------------------------------------- protection ---

    /// Sets up a new vault, or replaces the password of an open one.
    pub fn set_password(&self, password: &SecretString) -> Result<()> {
        if password.expose_secret().chars().count() < SHORTEST_PASSWORD {
            return Err(VaultError::TooShort);
        }
        let mut inner = self.inner.lock();
        let key = Self::key_for_setup(&mut inner)?;
        let mut contents = inner.contents.clone();
        contents.password = Some(PasswordLock::new(password, &key)?);
        self.write(&contents)?;
        inner.contents = contents;
        Ok(())
    }

    /// Lets the user's sign-in to this computer open the vault.
    pub fn use_system(&self) -> Result<()> {
        let mut inner = self.inner.lock();
        let key = Self::key_for_setup(&mut inner)?;
        let wrapper = Key::random()?;
        self.system.save(wrapper.bytes())?;
        let mut contents = inner.contents.clone();
        contents.system = Some(wrapper.seal(key.bytes(), "key/system")?);
        self.write(&contents)?;
        inner.contents = contents;
        Ok(())
    }

    pub fn remove_password(&self) -> Result<()> {
        self.drop_protection(|c| c.password = None)
    }

    pub fn stop_using_system(&self) -> Result<()> {
        self.drop_protection(|c| c.system = None)?;
        // The stored key opens nothing any more, so failing to remove it is harmless.
        let _ = self.system.forget();
        Ok(())
    }

    fn drop_protection(&self, change: impl FnOnce(&mut Contents)) -> Result<()> {
        let mut inner = self.inner.lock();
        if inner.key.is_none() {
            return Err(VaultError::Locked);
        }
        let mut contents = inner.contents.clone();
        change(&mut contents);
        if contents.password.is_none() && contents.system.is_none() {
            return Err(VaultError::LastProtection);
        }
        self.write(&contents)?;
        inner.contents = contents;
        Ok(())
    }

    /// The key of an open vault, or a fresh one for a vault without any.
    fn key_for_setup(inner: &mut Inner) -> Result<Key> {
        if let Some(key) = &inner.key {
            return Ok(key.clone());
        }
        if inner.contents.password.is_some() || inner.contents.system.is_some() {
            return Err(VaultError::Locked);
        }
        let key = Key::random()?;
        inner.key = Some(key.clone());
        Ok(key)
    }

    // ------------------------------------------------------------- opening ---

    pub fn unlock(&self, password: &SecretString) -> Result<()> {
        let mut inner = self.inner.lock();
        if let Some(until) = inner.blocked_until.filter(|u| *u > Instant::now()) {
            return Err(VaultError::Wait { seconds: until.duration_since(Instant::now()).as_secs() + 1 });
        }
        let lock = inner.contents.password.clone().ok_or(VaultError::NoPassword)?;
        match lock.open(password) {
            Ok(key) => {
                inner.key = Some(key);
                inner.failures = 0;
                inner.blocked_until = None;
                Ok(())
            }
            Err(VaultError::WrongPassword) => {
                inner.failures += 1;
                if inner.failures >= FREE_ATTEMPTS {
                    let wait = (5u64 << (inner.failures - FREE_ATTEMPTS).min(8)).min(LONGEST_WAIT);
                    inner.blocked_until = Some(Instant::now() + Duration::from_secs(wait));
                }
                Err(VaultError::WrongPassword)
            }
            Err(e) => Err(e),
        }
    }

    pub fn unlock_with_system(&self) -> Result<()> {
        let mut inner = self.inner.lock();
        let sealed = inner.contents.system.clone().ok_or(VaultError::Locked)?;
        let wrapper = Key::from_bytes(&self.system.load()?).ok_or(VaultError::Damaged)?;
        let bytes = wrapper.open(&sealed, "key/system").ok_or(VaultError::Damaged)?;
        inner.key = Some(Key::from_bytes(&bytes).ok_or(VaultError::Damaged)?);
        Ok(())
    }

    /// Forgets the key. Memory that held it is overwritten.
    pub fn lock(&self) {
        self.inner.lock().key = None;
    }

    // --------------------------------------------------------------- items ---

    pub fn put(&self, id: &str, secret: &SecretString) -> Result<()> {
        let mut inner = self.inner.lock();
        let key = inner.key.clone().ok_or(VaultError::Locked)?;
        let sealed = key.seal(secret.expose_secret().as_bytes(), &format!("item/{id}"))?;
        let mut contents = inner.contents.clone();
        contents.items.insert(id.to_owned(), sealed);
        self.write(&contents)?;
        inner.contents = contents;
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<SecretString> {
        let inner = self.inner.lock();
        let key = inner.key.as_ref().ok_or(VaultError::Locked)?;
        let sealed = inner.contents.items.get(id).ok_or_else(|| VaultError::Missing(id.to_owned()))?;
        let bytes = key.open(sealed, &format!("item/{id}")).ok_or(VaultError::Damaged)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| VaultError::Damaged)?;
        Ok(SecretString::from(text.to_owned()))
    }

    pub fn contains(&self, id: &str) -> bool {
        self.inner.lock().contents.items.contains_key(id)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        self.remove_all(|i| i == id)
    }

    /// Removing needs no key: what cannot be read may still be thrown away.
    pub fn remove_all(&self, which: impl Fn(&str) -> bool) -> Result<()> {
        let mut inner = self.inner.lock();
        let mut contents = inner.contents.clone();
        contents.items.retain(|id, _| !which(id));
        if contents.items.len() < inner.contents.items.len() {
            self.write(&contents)?;
            inner.contents = contents;
        }
        Ok(())
    }

    /// Replaces the file in one step, so that a crash leaves the old or the new.
    fn write(&self, contents: &Contents) -> Result<()> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let text = serde_json::to_vec_pretty(contents).map_err(std::io::Error::other)?;
        let next = self.path.with_extension("new");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&next)?;
        file.write_all(&text)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&next, &self.path)?;
        Ok(())
    }
}

impl PasswordLock {
    fn new(password: &SecretString, key: &Key) -> Result<Self> {
        let salt = seal::random::<16>()?;
        // Above the OWASP recommendation, still well under a second.
        let mut lock =
            Self { salt: hex::encode(salt), memory: 65_536, passes: 3, lanes: 1, key: Sealed::default() };
        lock.key = lock.derive(password)?.seal(key.bytes(), "key/password")?;
        Ok(lock)
    }

    fn derive(&self, password: &SecretString) -> Result<Key> {
        let salt = hex::decode(&self.salt).map_err(|_| VaultError::Damaged)?;
        // Bounded, because the file could ask for anything.
        if self.memory > 1 << 20 || self.passes > 32 || self.lanes > 16 {
            return Err(VaultError::Damaged);
        }
        let params = argon2::Params::new(self.memory, self.passes, self.lanes, Some(32))
            .map_err(|_| VaultError::Damaged)?;
        let argon = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
        let mut out = Zeroizing::new([0u8; 32]);
        argon
            .hash_password_into(password.expose_secret().as_bytes(), &salt, &mut *out)
            .map_err(|_| VaultError::Damaged)?;
        Key::from_bytes(&*out).ok_or(VaultError::Damaged)
    }

    fn open(&self, password: &SecretString) -> Result<Key> {
        let bytes =
            self.derive(password)?.open(&self.key, "key/password").ok_or(VaultError::WrongPassword)?;
        Key::from_bytes(&bytes).ok_or(VaultError::Damaged)
    }
}
