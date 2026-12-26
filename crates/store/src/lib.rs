//! The local database: configuration snapshots, the activity log, documents
//! with full-text search, and metric history. One SQLite file, no server.

mod activity;
mod documents;
mod schema;
mod series;
mod snapshots;

pub use activity::{Activity, ActivityCheck, ActivityQuery};
pub use documents::Hit;
pub use series::Chunk;
pub use snapshots::Snapshot;

use parking_lot::{Mutex, MutexGuard};
use rusqlite::Connection;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub type Result<T, E = StoreError> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("The database failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("The database is damaged: {0}")]
    Damaged(String),
    #[error("The database was written by a newer version")]
    TooNew,
    #[error("Stored data cannot be read: {0}")]
    Format(#[from] serde_json::Error),
    #[error("The database file cannot be used: {0}")]
    File(#[from] std::io::Error),
    #[error("{0} was not found")]
    Missing(String),
}

/// Milliseconds since 1970, the unit of every time in the database.
pub fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// The rows of a source (`c1`) and of what stands below it (`c1/0017`), said in
/// a way that an index helps with. `0` is the character after `/`.
const OF: &str = "(source = ?1 OR (source > ?1 || '/' AND source < ?1 || '0'))";

/// Databases up to this size are proven at every start, which takes no time.
const SMALL: u64 = 64 << 20;

pub struct Store {
    db: Mutex<Connection>,
    /// Signs the activity log, so that whoever edits the file cannot also
    /// forge the chain.
    signature: [u8; 32],
    /// Set when the application ends.
    ending: AtomicBool,
}

/// A number SQLite knows about its file.
fn count(db: &Connection, what: &str) -> Result<u64> {
    Ok(db.query_row(&format!("PRAGMA {what}"), [], |r| r.get::<_, i64>(0))?.max(0) as u64)
}

fn prove(db: &Connection) -> Result<()> {
    let state: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if state == "ok" { Ok(()) } else { Err(StoreError::Damaged(state)) }
}

impl Store {
    pub fn open(path: &Path, signature: [u8; 32]) -> Result<Self> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        // To read all of a large one takes seconds, and after a clean end there
        // is no reason to doubt it. What was not settled is in a file next to it.
        let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
        let mut beside = path.as_os_str().to_owned();
        beside.push("-wal");
        let doubtful = size(Path::new(&beside)) > 0 || size(path) <= SMALL;
        Self::prepare(Connection::open(path)?, signature, doubtful)
    }

    /// Kept in memory only, for tests and for looking at a file once.
    pub fn in_memory() -> Result<Self> {
        Self::prepare(Connection::open_in_memory()?, [0; 32], false)
    }

    fn prepare(mut db: Connection, signature: [u8; 32], doubtful: bool) -> Result<Self> {
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        if count(&db, "page_count")? == 0 {
            // Only an empty database can be told to give space back later.
            db.pragma_update(None, "auto_vacuum", "INCREMENTAL")?;
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        db.pragma_update(None, "secure_delete", true)?;
        if doubtful || !schema::is_current(&db)? {
            prove(&db)?;
        }
        schema::upgrade(&mut db)?;
        Ok(Self { db: Mutex::new(db), signature, ending: AtomicBool::new(false) })
    }

    /// Reads everything and says whether it is damaged.
    pub fn prove(&self) -> Result<()> {
        prove(&self.db())
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock()
    }

    /// Repeats what does a part of some work until nothing is left of it. All
    /// of it at once would let everybody else wait.
    fn in_steps(&self, step: impl Fn(&Connection) -> Result<usize>) -> Result<usize> {
        let mut done = 0;
        loop {
            let db = self.db();
            let n = step(&db)?;
            MutexGuard::unlock_fair(db);
            if n == 0 {
                return Ok(done);
            }
            done += n;
        }
    }

    /// Lets clearing up end at its next step, because the application ends.
    /// The rest is done another time.
    pub fn hurry(&self) {
        self.ending.store(true, Ordering::Relaxed);
    }

    /// Gives back the space of what was removed. A little of it stays, because
    /// something new comes soon.
    pub fn shrink(&self) -> Result<()> {
        self.in_steps(|db| {
            let free = count(db, "freelist_count")?;
            if self.ending.load(Ordering::Relaxed) || free <= count(db, "page_count")? / 10 {
                return Ok(0);
            }
            let mut give = db.prepare_cached("PRAGMA incremental_vacuum(256)")?;
            let mut pages = give.query([])?;
            while pages.next()?.is_some() {}
            Ok(free.saturating_sub(count(db, "freelist_count")?) as usize)
        })?;
        Ok(())
    }

    /// Writes a consistent copy, also while the database is in use.
    pub fn back_up(&self, to: &Path) -> Result<()> {
        const COPY: &str = "VACUUM INTO ?1";
        if to.exists() {
            return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists).into());
        }
        let target = to.to_string_lossy();
        let db = self.db();
        match db.path().filter(|p| !p.is_empty()).map(str::to_owned) {
            // A second look at the same file, so that nobody waits for the copy.
            Some(own) => {
                drop(db);
                Connection::open(own)?.execute(COPY, [target.as_ref()])?;
            }
            None => _ = db.execute(COPY, [target.as_ref()])?,
        }
        Ok(())
    }

    /// Puts everything into the one file, so that nothing is lost when only
    /// that is copied. Called when the application ends.
    pub fn settle(&self) -> Result<()> {
        let db = self.db();
        db.execute_batch("PRAGMA optimize")?;
        db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        Ok(())
    }

    /// Bytes that are stored.
    pub fn size(&self) -> Result<u64> {
        let db = self.db();
        let pages = count(&db, "page_count")?.saturating_sub(count(&db, "freelist_count")?);
        Ok(pages * count(&db, "page_size")?)
    }
}
