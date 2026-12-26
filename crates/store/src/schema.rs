//! Tables, created and upgraded step by step.

use crate::{Result, StoreError};
use rusqlite::Connection;

/// Each step brings the database from one version to the next. Steps that have
/// been released are never edited, only followed by new ones.
///
/// None of the tables is WITHOUT ROWID. SQLite would read the whole row for
/// every key it compares then, and a row may hold a configuration of megabytes.
const STEPS: &[&str] = &["
CREATE TABLE blobs (
    hash BLOB PRIMARY KEY NOT NULL,
    size INTEGER NOT NULL,
    data BLOB NOT NULL
);

-- What is remembered about a snapshot elsewhere must never meet another one
-- with its number, so none is given twice.
CREATE TABLE snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source TEXT NOT NULL,
    taken_at INTEGER NOT NULL,
    seen_at INTEGER NOT NULL,
    hash BLOB NOT NULL REFERENCES blobs(hash),
    reason TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    pinned INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX snapshots_by_source ON snapshots(source, taken_at DESC);
CREATE INDEX snapshots_by_hash ON snapshots(hash);

CREATE TABLE activity (
    id INTEGER PRIMARY KEY,
    at INTEGER NOT NULL,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    target TEXT NOT NULL,
    detail TEXT NOT NULL,
    outcome TEXT NOT NULL,
    hash BLOB NOT NULL
);
CREATE INDEX activity_by_time ON activity(at);

CREATE TABLE documents (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    changed_at INTEGER NOT NULL,
    body TEXT NOT NULL,
    PRIMARY KEY (kind, id)
);

CREATE VIRTUAL TABLE words USING fts5(
    kind UNINDEXED, id UNINDEXED, title, text, tokenize = \"unicode61 tokenchars '.-_/:'\", prefix = '2 3'
);

CREATE TABLE series (
    source TEXT NOT NULL,
    metric TEXT NOT NULL,
    first INTEGER NOT NULL,
    last INTEGER NOT NULL,
    points INTEGER NOT NULL,
    data BLOB NOT NULL,
    PRIMARY KEY (source, metric, first)
);
CREATE INDEX series_by_end ON series(last);
"];

fn version(db: &Connection) -> Result<usize> {
    Ok(db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?.max(0) as usize)
}

/// Whether there is nothing to upgrade.
pub fn is_current(db: &Connection) -> Result<bool> {
    Ok(version(db)? == STEPS.len())
}

pub fn upgrade(db: &mut Connection) -> Result<()> {
    let have = version(db)?;
    if have > STEPS.len() {
        return Err(StoreError::TooNew);
    }
    for (i, step) in STEPS.iter().enumerate().skip(have) {
        let change = db.transaction()?;
        change.execute_batch(step)?;
        change.pragma_update(None, "user_version", i as i64 + 1)?;
        change.commit()?;
    }
    Ok(())
}
