//! Everything small: connections, cases, exceptions, plans and preferences,
//! each stored as one JSON document, some of them searchable by their words.

use crate::{Result, Store, now};
use rusqlite::{OptionalExtension, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A document found by its words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub kind: String,
    pub id: String,
    pub title: String,
    /// The surroundings of the match, which stands between U+0002 and U+0003.
    pub excerpt: String,
}

/// The documents of a kind about a source or what stands below it. Their
/// identifier is that of the source, alone or before a `/` or `|`.
const OF: &str = "WHERE kind = ?1 AND substr(id, 1, length(?2)) = ?2
                  AND substr(id, length(?2) + 1, 1) IN ('', '/', '|')";

impl Store {
    pub fn put<T: Serialize>(&self, kind: &str, id: &str, value: &T) -> Result<()> {
        self.db().execute(
            "INSERT INTO documents (kind, id, changed_at, body) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (kind, id) DO UPDATE SET changed_at = excluded.changed_at, body = excluded.body",
            params![kind, id, now(), serde_json::to_string(value)?],
        )?;
        Ok(())
    }

    /// Stores a document and makes it findable.
    pub fn put_searchable<T: Serialize>(
        &self,
        kind: &str,
        id: &str,
        value: &T,
        title: &str,
        text: &str,
    ) -> Result<()> {
        self.put(kind, id, value)?;
        let mut db = self.db();
        let change = db.transaction()?;
        change.execute("DELETE FROM words WHERE kind = ?1 AND id = ?2", [kind, id])?;
        change.execute(
            "INSERT INTO words (kind, id, title, text) VALUES (?1, ?2, ?3, ?4)",
            [kind, id, title, text],
        )?;
        change.commit()?;
        Ok(())
    }

    pub fn get<T: DeserializeOwned>(&self, kind: &str, id: &str) -> Result<Option<T>> {
        let body: Option<String> = self
            .db()
            .query_row("SELECT body FROM documents WHERE kind = ?1 AND id = ?2", [kind, id], |r| r.get(0))
            .optional()?;
        Ok(body.map(|b| serde_json::from_str(&b)).transpose()?)
    }

    /// All documents of a kind, the ones changed last first.
    pub fn all<T: DeserializeOwned>(&self, kind: &str) -> Result<Vec<T>> {
        let db = self.db();
        let mut query =
            db.prepare_cached("SELECT body FROM documents WHERE kind = ?1 ORDER BY changed_at DESC, id")?;
        let rows = query.query_map([kind], |r| r.get::<_, String>(0))?;
        rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
    }

    /// The documents of a kind about a source or what stands below it.
    pub fn all_of<T: DeserializeOwned>(&self, kind: &str, source: &str) -> Result<Vec<T>> {
        let db = self.db();
        let mut query = db.prepare_cached(&format!("SELECT body FROM documents {OF} ORDER BY id"))?;
        let rows = query.query_map([kind, source], |r| r.get::<_, String>(0))?;
        rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
    }

    /// Whether there was one.
    pub fn remove(&self, kind: &str, id: &str) -> Result<bool> {
        let db = self.db();
        db.execute("DELETE FROM words WHERE kind = ?1 AND id = ?2", [kind, id])?;
        Ok(db.execute("DELETE FROM documents WHERE kind = ?1 AND id = ?2", [kind, id])? > 0)
    }

    /// Removes the documents of a kind about a source or what stands below it.
    pub fn remove_of(&self, kind: &str, source: &str) -> Result<usize> {
        let db = self.db();
        db.execute(&format!("DELETE FROM words {OF}"), [kind, source])?;
        Ok(db.execute(&format!("DELETE FROM documents {OF}"), [kind, source])?)
    }

    /// Documents that contain every word, the last one also as a beginning.
    pub fn search(&self, text: &str, limit: u32) -> Result<Vec<Hit>> {
        let quoted: Vec<String> =
            text.split_whitespace().map(|w| format!("\"{}\"", w.replace('"', "\"\""))).collect();
        if quoted.is_empty() {
            return Ok(Vec::new());
        }
        let expression = format!("{}*", quoted.join(" "));
        let db = self.db();
        let mut query = db.prepare_cached(
            "SELECT kind, id, title, snippet(words, -1, char(2), char(3), '…', 16) FROM words
             WHERE words MATCH ?1 ORDER BY bm25(words, 0, 0, 5.0, 1.0) LIMIT ?2",
        )?;
        let rows = query.query_map(params![expression, limit], |r| {
            Ok(Hit { kind: r.get(0)?, id: r.get(1)?, title: r.get(2)?, excerpt: r.get(3)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}
