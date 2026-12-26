//! Configurations over time. Equal contents are stored once.

use crate::{OF, Result, Store, StoreError, now};
use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    #[ts(type = "number")]
    pub id: i64,
    pub source: String,
    #[ts(type = "number")]
    pub taken_at: i64,
    /// When the device was last seen with exactly this configuration.
    #[ts(type = "number")]
    pub seen_at: i64,
    /// BLAKE3 of the contents.
    pub hash: String,
    #[ts(type = "number")]
    pub size: i64,
    pub reason: String,
    pub note: String,
    /// Kept when old snapshots are cleared.
    pub pinned: bool,
}

const COLUMNS: &str =
    "s.id, s.source, s.taken_at, s.seen_at, lower(hex(s.hash)), b.size, s.reason, s.note, s.pinned";

fn read(r: &Row<'_>) -> rusqlite::Result<Snapshot> {
    Ok(Snapshot {
        id: r.get(0)?,
        source: r.get(1)?,
        taken_at: r.get(2)?,
        seen_at: r.get(3)?,
        hash: r.get(4)?,
        size: r.get(5)?,
        reason: r.get(6)?,
        note: r.get(7)?,
        pinned: r.get(8)?,
    })
}

impl Store {
    /// Records a configuration. When nothing changed since the last one, that
    /// one is returned with a new `seen_at`, and `true` says it is not new.
    pub fn add_snapshot(&self, source: &str, contents: &[u8], reason: &str) -> Result<(Snapshot, bool)> {
        let hash = blake3::hash(contents);
        let hash = hash.as_bytes().as_slice();
        let mut db = self.db();
        let change = db.transaction()?;
        let latest: Option<(i64, Vec<u8>)> = change
            .query_row(
                "SELECT id, hash FROM snapshots WHERE source = ?1 ORDER BY taken_at DESC, id DESC LIMIT 1",
                [source],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (id, known) = match latest {
            Some((id, last)) if last == hash => {
                change.execute("UPDATE snapshots SET seen_at = ?1 WHERE id = ?2", params![now(), id])?;
                (id, true)
            }
            _ => {
                let stored: bool =
                    change.query_row("SELECT EXISTS (SELECT 1 FROM blobs WHERE hash = ?1)", [hash], |r| {
                        r.get(0)
                    })?;
                if !stored {
                    let data = zstd::encode_all(contents, 9)?;
                    change.execute(
                        "INSERT INTO blobs (hash, size, data) VALUES (?1, ?2, ?3)",
                        params![hash, contents.len() as i64, data],
                    )?;
                }
                let t = now();
                change.execute(
                    "INSERT INTO snapshots (source, taken_at, seen_at, hash, reason) VALUES (?1, ?2, ?2, ?3, ?4)",
                    params![source, t, hash, reason],
                )?;
                (change.last_insert_rowid(), false)
            }
        };
        change.commit()?;
        drop(db);
        Ok((self.snapshot(id)?, known))
    }

    pub fn snapshot(&self, id: i64) -> Result<Snapshot> {
        let sql = format!("SELECT {COLUMNS} FROM snapshots s JOIN blobs b USING (hash) WHERE s.id = ?1");
        let found = self.db().query_row(&sql, [id], read).optional()?;
        found.ok_or_else(|| StoreError::Missing(format!("snapshot {id}")))
    }

    /// Snapshots of one source, or of all, newest first.
    pub fn snapshots(&self, source: Option<&str>) -> Result<Vec<Snapshot>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM snapshots s JOIN blobs b USING (hash)
             WHERE ?1 IS NULL OR s.source = ?1 ORDER BY s.taken_at DESC, s.id DESC"
        );
        let db = self.db();
        let mut query = db.prepare_cached(&sql)?;
        let rows = query.query_map([source], read)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The configuration itself, checked against its hash.
    pub fn snapshot_contents(&self, id: i64) -> Result<Vec<u8>> {
        let found: Option<(Vec<u8>, Vec<u8>)> = self
            .db()
            .query_row(
                "SELECT b.hash, b.data FROM snapshots s JOIN blobs b USING (hash) WHERE s.id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (hash, data) = found.ok_or_else(|| StoreError::Missing(format!("snapshot {id}")))?;
        let contents = zstd::decode_all(data.as_slice())?;
        if blake3::hash(&contents).as_bytes().as_slice() != hash {
            return Err(StoreError::Damaged(format!("snapshot {id} does not match its hash")));
        }
        Ok(contents)
    }

    pub fn describe_snapshot(&self, id: i64, note: &str, pinned: bool) -> Result<Snapshot> {
        self.db().execute(
            "UPDATE snapshots SET note = ?1, pinned = ?2 WHERE id = ?3",
            params![note, pinned, id],
        )?;
        self.snapshot(id)
    }

    pub fn remove_snapshot(&self, id: i64) -> Result<()> {
        self.db().execute("DELETE FROM snapshots WHERE id = ?1", [id])?;
        self.drop_unused_blobs()
    }

    /// Of a source, and of what stands below it.
    pub fn remove_snapshots_of(&self, source: &str) -> Result<()> {
        self.db().execute(&format!("DELETE FROM snapshots WHERE {OF}"), [source])?;
        self.drop_unused_blobs()
    }

    /// Clears old snapshots, but keeps the newest `keep` of each source and
    /// those that were pinned. Returns how many went.
    pub fn clear_snapshots(&self, before: i64, keep: u32) -> Result<usize> {
        let gone = self.db().execute(
            "DELETE FROM snapshots WHERE pinned = 0 AND seen_at < ?1 AND id NOT IN (
                 SELECT id FROM (SELECT id, row_number() OVER (PARTITION BY source ORDER BY taken_at DESC, id DESC) AS n
                                 FROM snapshots) WHERE n <= ?2)",
            params![before, keep],
        )?;
        self.drop_unused_blobs()?;
        Ok(gone)
    }

    /// Removes documents of a kind that belong to snapshots which are gone.
    pub fn drop_notes_without_snapshot(&self, kind: &str) -> Result<usize> {
        let sql =
            "DELETE FROM documents WHERE kind = ?1 AND id NOT IN (SELECT CAST(id AS TEXT) FROM snapshots)";
        Ok(self.db().execute(sql, [kind])?)
    }

    fn drop_unused_blobs(&self) -> Result<()> {
        // Each of them may have megabytes.
        const FEW: &str = "DELETE FROM blobs WHERE hash IN
             (SELECT hash FROM blobs WHERE hash NOT IN (SELECT hash FROM snapshots) LIMIT 2)";
        self.in_steps(|db| match self.ending.load(Ordering::Relaxed) {
            true => Ok(0),
            false => Ok(db.prepare_cached(FEW)?.execute([])?),
        })?;
        Ok(())
    }
}
