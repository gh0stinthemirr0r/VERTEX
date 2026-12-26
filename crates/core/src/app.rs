//! The state everything shares, and how requests run.

use crate::backup;
use crate::events::AppEvent;
use crate::fault::{Fault, FaultKind, Result};
use crate::links::Links;
use crate::models::Models;
use crate::rpc;
use crate::watch::Watches;
use crate::{contract, lab};
use futures::FutureExt;
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::Write;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use vertex_store::{Store, now};
use vertex_vault::{KeyStore, SystemKeys, Vault, VaultState};

/// Where secrets and keys are kept.
pub enum Keys {
    /// The credential store of the operating system.
    System,
    /// Somewhere else, for tests and unattended use.
    Other(Box<dyn KeyStore>),
}

pub struct App {
    pub folder: PathBuf,
    /// Held as long as the application is open, so that a second one keeps out.
    _hold: std::fs::File,
    pub store: Store,
    pub vault: Vault,
    /// Whether the key of the activity log is out of reach of whoever can
    /// change the database.
    pub sealed_log: bool,
    pub(crate) links: Links,
    pub(crate) models: Models,
    pub(crate) watches: Watches,
    pub(crate) lab: tokio::sync::Mutex<Option<lab::Running>>,
    pub(crate) desk: rpc::Desk,
    events: broadcast::Sender<AppEvent>,
    running: Mutex<HashMap<Arc<str>, CancellationToken>>,
    /// In words, what would be cut off if the application ended now.
    pub(crate) busy: Mutex<BTreeMap<String, String>>,
    /// Devices that are being changed right now.
    pub(crate) turns: Mutex<BTreeSet<String>>,
    /// Who is using this computer, for the activity log.
    pub user: String,
    /// When somebody last asked for something.
    used: AtomicI64,
}

/// Where the application keeps its data on this computer.
pub fn data_folder() -> Result<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    let base = base.ok_or_else(|| Fault::internal("this computer does not say where data belongs"))?;
    // The first generation of VERTEX kept its data one level up.
    Ok(base.join("com.vertex.app").join("v2"))
}

/// Makes a folder that nobody else on this computer can look into. On Windows
/// and macOS, data is in a private place anyway. On Linux it may not be.
pub fn private_folder(folder: &Path) -> std::io::Result<()> {
    let mut new = DirBuilder::new();
    new.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut new, 0o700);
    new.create(folder)
}

/// Begins a file of that kind.
pub(crate) fn private_file(path: &Path) -> std::io::Result<File> {
    let mut new = OpenOptions::new();
    new.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut new, 0o600);
    new.open(path)
}

/// The key that signs the activity log. `false` when it had to be kept in a
/// file next to the database.
fn log_key(folder: &Path) -> Result<([u8; 32], bool)> {
    let keys = SystemKeys::named(&folder.join("activity-log"));
    if let Ok(found) = keys.load()
        && let Ok(key) = <[u8; 32]>::try_from(found.as_slice())
    {
        return Ok((key, true));
    }
    let file = folder.join("activity.key");
    if let Ok(found) = std::fs::read(&file)
        && let Ok(key) = <[u8; 32]>::try_from(found.as_slice())
    {
        return Ok((key, false));
    }
    let mut key = [0; 32];
    aws_lc_rs::rand::fill(&mut key).map_err(|_| Fault::internal("no random numbers"))?;
    if keys.save(&key).is_ok() {
        return Ok((key, true));
    }
    private_file(&file)?.write_all(&key)?;
    Ok((key, false))
}

impl App {
    /// Opens the application's data in `folder`, which is created if needed.
    pub fn open(folder: &Path, keys: Keys) -> Result<Arc<Self>> {
        Self::open_within(folder, keys, Duration::ZERO)
    }

    /// The same, but gives another application that is just closing some time
    /// to let go of the folder.
    pub fn open_within(folder: &Path, keys: Keys, patience: Duration) -> Result<Arc<Self>> {
        private_folder(folder)?;
        let hold = File::create(folder.join("in-use"))?;
        let start = Instant::now();
        while hold.try_lock().is_err() {
            if start.elapsed() >= patience {
                return Err(Fault::new(
                    FaultKind::Refused,
                    format!("VERTEX is already open with the data in {}", folder.display()),
                ));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let restored = backup::take_effect(folder).map_err(|e| e.about("Restoring the backup"))?;
        let vault_file = folder.join("vault.json");
        let (vault, (key, sealed_log)) = match keys {
            Keys::System => (Vault::open(vault_file)?, log_key(folder)?),
            Keys::Other(store) => (Vault::open_with(vault_file, store)?, ([7; 32], false)),
        };
        let store = Store::open(&folder.join("vertex.db"), key)?;
        // Opens without asking when the user's sign-in protects it.
        if vault.status().has_system {
            let _ = vault.unlock_with_system();
        }
        let user =
            std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| "local".into());
        if let Some((b, aside)) = restored {
            let again = store.sign_activity_again()?;
            let mut text = format!(
                "written {} by VERTEX {}; what was here before is in {}",
                jiff::Timestamp::from_millisecond(b.at).unwrap_or_default().strftime("%Y-%m-%d %H:%M UTC"),
                b.version,
                aside.display()
            );
            if again > 0 {
                let entries = vertex_net::plural(again as usize, "entry was", "entries were");
                text += &format!("; {entries} signed by another computer and taken over unchanged");
            }
            store.record(&user, "app.restore", "", &text, "ok")?;
        }
        crate::deeds::settle(&store, &user)?;
        let links = Links::load(&store)?;
        let app = Arc::new(Self {
            folder: folder.to_owned(),
            _hold: hold,
            store,
            vault,
            sealed_log,
            links,
            models: Models::default(),
            watches: Watches::default(),
            lab: tokio::sync::Mutex::default(),
            desk: rpc::Desk::default(),
            events: broadcast::channel(4096).0,
            running: Mutex::default(),
            busy: Mutex::default(),
            turns: Mutex::default(),
            user,
            used: AtomicI64::new(now()),
        });
        // Nobody is kept from their data because of this.
        if let Err(e) = app.clear_lab() {
            tracing::warn!(error = %e, "what the lab has left cannot be removed");
        }
        Ok(app)
    }

    /// Starts what runs on its own: watching devices and tidying up.
    pub fn start(self: &Arc<Self>) {
        crate::watch::resume(self);
        crate::watch::tidy(self);
        let app = Arc::downgrade(self);
        tokio::spawn(async move {
            let mut every = tokio::time::interval(Duration::from_secs(20));
            loop {
                every.tick().await;
                let Some(app) = app.upgrade() else { return };
                app.lock_when_idle();
            }
        });
    }

    /// Somebody is there. Requests alone do not say so, as an open window
    /// goes on asking for news by itself.
    pub(crate) fn in_use(&self) {
        self.used.store(now(), Ordering::Relaxed);
    }

    fn lock_when_idle(&self) {
        let after = i64::from(self.settings().lock_after_minutes) * 60_000;
        let idle = now() - self.used.load(Ordering::Relaxed);
        if after > 0 && idle >= after && self.vault.status().state == VaultState::Open {
            self.lock_vault();
            self.record("vault.lock", "", "after a while without use", "ok");
            self.tell(AppEvent::Vault { status: self.vault.status() });
        }
    }

    /// Locks the vault. Devices that are watched go on being watched, but
    /// nothing else can be asked of them.
    pub(crate) fn lock_vault(&self) {
        self.vault.lock();
        for c in self.links.all().iter().filter(|c| !c.lab && !self.watches.any_of(&c.id)) {
            self.links.forget_clients(&c.id);
        }
    }

    pub fn events(&self) -> broadcast::Receiver<AppEvent> {
        self.events.subscribe()
    }

    pub fn tell(&self, event: AppEvent) {
        // Fails only when no window is open.
        let _ = self.events.send(event);
    }

    /// Notes something that was done to a device or to stored data.
    pub fn record(&self, action: &str, target: &str, detail: &str, outcome: &str) {
        if let Err(e) = self.store.record(&self.user, action, target, detail, outcome) {
            tracing::error!(error = %e, action, "the activity log cannot be written");
        }
    }

    /// Runs one request and returns its result as JSON.
    pub async fn call(
        self: &Arc<Self>,
        method: &str,
        params: serde_json::Value,
        id: Option<String>,
    ) -> Result<String> {
        let id: Option<Arc<str>> = id.map(Into::into);
        let call = Call { app: self.clone(), id: id.clone() };
        let stop = CancellationToken::new();
        if let Some(id) = &id {
            self.running.lock().insert(id.clone(), stop.clone());
        }
        let work = async {
            let work = contract::route(&call, method, params);
            let Some(work) = work else {
                return Err(Fault::input(format!("There is no request called ‘{method}’")));
            };
            // A mistake in one request must not end the others.
            AssertUnwindSafe(work).catch_unwind().await.unwrap_or_else(|_| {
                tracing::error!(method, "a request failed unexpectedly");
                Err(Fault::internal("Something unexpected went wrong. The log has the details."))
            })
        };
        let out = tokio::select! {
            out = work => out,
            () = stop.cancelled() => Err(Fault::cancelled()),
        };
        if let Some(id) = &id {
            self.running.lock().remove(id);
        }
        out
    }

    /// Stops a request. Whether it was still running.
    pub fn cancel(&self, id: &str) -> bool {
        self.running.lock().get(id).map(CancellationToken::cancel).is_some()
    }
}

/// One request while it runs.
#[derive(Clone)]
pub struct Call {
    pub app: Arc<App>,
    id: Option<Arc<str>>,
}

impl std::ops::Deref for Call {
    type Target = Arc<App>;
    fn deref(&self) -> &Arc<App> {
        &self.app
    }
}

impl Call {
    /// A request of the application to itself.
    pub fn own(app: &Arc<App>) -> Self {
        Self { app: app.clone(), id: None }
    }

    pub fn progress(&self, done: usize, total: Option<usize>, note: impl Into<String>) {
        if let Some(id) = &self.id {
            let total = total.map(|t| t as f64);
            self.tell(AppEvent::Progress {
                call: id.to_string(),
                done: done as f64,
                total,
                note: note.into(),
            });
        }
    }

    /// Delivers one result ahead of the others.
    pub fn item(&self, item: &impl Serialize) {
        if let Some(id) = &self.id
            && let Ok(item) = serde_json::to_value(item)
        {
            self.tell(AppEvent::Item { call: id.to_string(), item });
        }
    }

    /// Runs something that keeps a processor busy.
    pub async fn work<R: Send + 'static>(&self, f: impl FnOnce() -> Result<R> + Send + 'static) -> Result<R> {
        match tokio::task::spawn_blocking(f).await {
            Ok(done) => done,
            Err(e) if e.is_cancelled() => Err(Fault::cancelled()),
            Err(e) => {
                tracing::error!(error = %e, "a calculation failed unexpectedly");
                Err(Fault::internal("Something unexpected went wrong. The log has the details."))
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use vertex_vault::VaultError;

    #[derive(Default)]
    struct Pocket(Mutex<Option<Vec<u8>>>);

    impl KeyStore for Pocket {
        fn save(&self, key: &[u8]) -> Result<(), VaultError> {
            *self.0.lock() = Some(key.to_vec());
            Ok(())
        }
        fn load(&self) -> Result<zeroize::Zeroizing<Vec<u8>>, VaultError> {
            self.0.lock().clone().map(Into::into).ok_or_else(|| VaultError::System("empty".into()))
        }
        fn forget(&self) -> Result<(), VaultError> {
            self.0.lock().take();
            Ok(())
        }
    }

    fn keys() -> Keys {
        Keys::Other(Box::<Pocket>::default())
    }

    #[test]
    fn one_folder_belongs_to_one_application() {
        let folder = tempfile::tempdir().unwrap();
        let first = App::open(folder.path(), keys()).unwrap();
        let second = App::open(folder.path(), keys()).err().unwrap();
        assert_eq!(second.kind, FaultKind::Refused);
        assert!(second.message.contains("already open"), "{}", second.message);
        drop(first);
        assert!(App::open(folder.path(), keys()).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn nobody_else_can_look_into_the_data() {
        use std::os::unix::fs::PermissionsExt;
        let rights = |p: &Path| p.metadata().unwrap().permissions().mode() & 0o777;
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("com.vertex.app").join("v2");
        drop(App::open(&folder, keys()).unwrap());
        assert_eq!((rights(&folder), rights(folder.parent().unwrap())), (0o700, 0o700));
        let file = home.path().join("backup");
        private_file(&file).unwrap();
        assert_eq!(rights(&file), 0o600);
    }

    #[tokio::test]
    async fn the_vault_closes_when_nobody_is_there() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::open(folder.path(), keys()).unwrap();
        app.vault.set_password(&"a long enough one".to_owned().into()).unwrap();
        let mut settings: serde_json::Value =
            serde_json::from_str(&app.call("app.settings", serde_json::json!({}), None).await.unwrap())
                .unwrap();
        settings["lockAfterMinutes"] = 1.into();
        app.call("app.setSettings", settings, None).await.unwrap();
        app.lock_when_idle();
        assert_eq!(app.vault.status().state, VaultState::Open, "somebody was here a moment ago");
        let ask = async |method: &str| app.call(method, serde_json::json!({}), None).await.unwrap();
        app.used.store(now() - 61_000, Ordering::Relaxed);
        ask("app.used").await;
        app.lock_when_idle();
        assert_eq!(app.vault.status().state, VaultState::Open, "somebody moved the pointer");
        app.used.store(now() - 61_000, Ordering::Relaxed);
        ask("vault.status").await;
        app.lock_when_idle();
        assert_eq!(app.vault.status().state, VaultState::Locked, "an open window alone is nobody");
    }
}
