//! What was done, by whom and to what. Every entry carries a keyed hash of
//! itself and its predecessor, so that later edits and gaps show.

use crate::{Result, Store, now};
use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub at: i64,
    pub actor: String,
    /// Such as `config.commit`.
    pub action: String,
    /// The device or object concerned.
    pub target: String,
    pub detail: String,
    /// `ok`, or why it failed.
    pub outcome: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct ActivityQuery {
    /// Any part of the action, target, actor or detail.
    pub text: String,
    /// Only entries before this one, for the next page.
    #[ts(type = "number | null")]
    pub before: Option<i64>,
    #[ts(type = "number")]
    pub limit: u32,
}

/// The result of checking the whole chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivityCheck {
    #[ts(type = "number")]
    pub entries: i64,
    /// The first entry that does not fit what comes before it.
    #[ts(type = "number | null")]
    pub broken_at: Option<i64>,
}

fn read(r: &Row<'_>) -> rusqlite::Result<Activity> {
    Ok(Activity {
        id: r.get(0)?,
        at: r.get(1)?,
        actor: r.get(2)?,
        action: r.get(3)?,
        target: r.get(4)?,
        detail: r.get(5)?,
        outcome: r.get(6)?,
    })
}

fn sign(key: &[u8; 32], before: &[u8], a: &Activity) -> [u8; 32] {
    let mut h = blake3::Hasher::new_keyed(key);
    h.update(before);
    h.update(&a.id.to_le_bytes()).update(&a.at.to_le_bytes());
    for part in [&a.actor, &a.action, &a.target, &a.detail, &a.outcome] {
        // The length keeps neighbouring fields from running into each other.
        h.update(&(part.len() as u64).to_le_bytes()).update(part.as_bytes());
    }
    *h.finalize().as_bytes()
}

impl Store {
    pub fn record(
        &self,
        actor: &str,
        action: &str,
        target: &str,
        detail: &str,
        outcome: &str,
    ) -> Result<Activity> {
        let mut db = self.db();
        let change = db.transaction()?;
        let last: Option<(i64, Vec<u8>)> = change
            .query_row("SELECT id, hash FROM activity ORDER BY id DESC LIMIT 1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let (id, before) = last.unwrap_or_default();
        let a = Activity {
            id: id + 1,
            at: now(),
            actor: actor.to_owned(),
            action: action.to_owned(),
            target: target.to_owned(),
            detail: detail.to_owned(),
            outcome: outcome.to_owned(),
        };
        let hash = sign(&self.signature, &before, &a);
        change.execute(
            "INSERT INTO activity (id, at, actor, action, target, detail, outcome, hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![a.id, a.at, a.actor, a.action, a.target, a.detail, a.outcome, hash.as_slice()],
        )?;
        change.commit()?;
        Ok(a)
    }

    pub fn activity(&self, q: &ActivityQuery) -> Result<Vec<Activity>> {
        let db = self.db();
        let mut query = db.prepare_cached(
            "SELECT id, at, actor, action, target, detail, outcome FROM activity
             WHERE (?1 IS NULL OR id < ?1)
               AND (?2 = '' OR instr(lower(action || ' ' || target || ' ' || actor || ' ' || detail), lower(?2)) > 0)
             ORDER BY id DESC LIMIT ?3",
        )?;
        let limit = if q.limit == 0 { 200 } else { q.limit.min(5000) };
        let rows = query.query_map(params![q.before, q.text, limit], read)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Takes over a log that another computer has signed, as after a restore,
    /// so that later edits show here as well. How many entries that were. A
    /// log of this computer that was edited stays as it is.
    pub fn sign_activity_again(&self) -> Result<i64> {
        let found = self.check_activity()?;
        if found.broken_at.is_none() || found.entries > 1 {
            return Ok(0);
        }
        let mut db = self.db();
        let change = db.transaction()?;
        let all: Vec<Activity> = change
            .prepare("SELECT id, at, actor, action, target, detail, outcome FROM activity ORDER BY id")?
            .query_map([], read)?
            .collect::<rusqlite::Result<_>>()?;
        let mut before = Vec::new();
        for a in &all {
            before = sign(&self.signature, &before, a).to_vec();
            change.execute("UPDATE activity SET hash = ?2 WHERE id = ?1", params![a.id, before])?;
        }
        change.commit()?;
        Ok(all.len() as i64)
    }

    pub fn check_activity(&self) -> Result<ActivityCheck> {
        let db = self.db();
        let mut query = db.prepare(
            "SELECT id, at, actor, action, target, detail, outcome, hash FROM activity ORDER BY id",
        )?;
        let mut rows = query.query([])?;
        let (mut before, mut entries) = (Vec::new(), 0);
        while let Some(r) = rows.next()? {
            let a = read(r)?;
            let hash: Vec<u8> = r.get(7)?;
            entries += 1;
            if a.id != entries || sign(&self.signature, &before, &a).as_slice() != hash {
                return Ok(ActivityCheck { entries, broken_at: Some(a.id) });
            }
            before = hash;
        }
        Ok(ActivityCheck { entries, broken_at: None })
    }
}
