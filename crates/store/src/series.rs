//! Metric history in compressed pieces. What is inside a piece is up to the
//! caller; the database only knows its time span.

use crate::{OF, Result, Store};
use rusqlite::{ToSql, params};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub first: i64,
    pub last: i64,
    pub points: u32,
    pub data: Vec<u8>,
}

impl Store {
    /// Adds pieces for one source. A piece that starts at the same time as an
    /// existing one replaces it, so an unfinished piece can be saved again.
    pub fn add_series<'a>(
        &self,
        source: &str,
        pieces: impl IntoIterator<Item = (&'a str, &'a Chunk)>,
    ) -> Result<()> {
        let mut db = self.db();
        let change = db.transaction()?;
        {
            let mut insert = change.prepare_cached(
                "INSERT OR REPLACE INTO series (source, metric, first, last, points, data) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for (metric, c) in pieces {
                insert.execute(params![source, metric, c.first, c.last, c.points, c.data])?;
            }
        }
        change.commit()?;
        Ok(())
    }

    /// Pieces that touch the time span, in order.
    pub fn series(&self, source: &str, metric: &str, from: i64, to: i64) -> Result<Vec<Chunk>> {
        let db = self.db();
        let mut query = db.prepare_cached(
            "SELECT first, last, points, data FROM series
             WHERE source = ?1 AND metric = ?2 AND first <= ?4 AND last >= ?3 ORDER BY first",
        )?;
        let rows = query.query_map(params![source, metric, from, to], |r| {
            Ok(Chunk { first: r.get(0)?, last: r.get(1)?, points: r.get(2)?, data: r.get(3)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn metrics(&self, source: &str) -> Result<Vec<String>> {
        let db = self.db();
        let mut query =
            db.prepare_cached("SELECT DISTINCT metric FROM series WHERE source = ?1 ORDER BY metric")?;
        let rows = query.query_map([source], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Clears pieces that ended before the given time.
    pub fn clear_series(&self, before: i64) -> Result<usize> {
        self.remove_series("last < ?1", before)
    }

    /// Of a source, and of what stands below it.
    pub fn remove_series_of(&self, source: &str) -> Result<()> {
        self.remove_series(OF, source).map(|_| ())
    }

    fn remove_series(&self, which: &str, value: impl ToSql) -> Result<usize> {
        let sql =
            format!("DELETE FROM series WHERE rowid IN (SELECT rowid FROM series WHERE {which} LIMIT 500)");
        self.in_steps(|db| Ok(db.prepare_cached(&sql)?.execute([&value])?))
    }
}
