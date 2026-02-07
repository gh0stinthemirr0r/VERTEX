//! GHOST Connection History
//!
//! Tracks connection history entries for auditing and analytics.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::GhostDatabase;

/// Connection history entry
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GhostHistoryEntry {
    pub id: String,
    pub connection_id: String,
    pub connected_at: String,
    pub disconnected_at: Option<String>,
    pub duration_seconds: Option<i32>,
    pub status: Option<String>,
}

/// Connection history status
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GhostHistoryStatus {
    Connected,
    Disconnected,
    Error,
    Timeout,
}

impl GhostHistoryStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Disconnected => "disconnected",
            Self::Error => "error",
            Self::Timeout => "timeout",
        }
    }
}

impl GhostDatabase {
    /// Record a new connection history entry
    pub async fn record_ghost_connection_start(
        &self,
        connection_id: &str,
    ) -> Result<String, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO ghost_connection_history (id, connection_id, connected_at, status)
            VALUES (?, ?, ?, ?)
            "#,
        )
        .bind(&id)
        .bind(connection_id)
        .bind(&now)
        .bind(GhostHistoryStatus::Connected.as_str())
        .execute(self.pool())
        .await?;

        Ok(id)
    }

    /// Update connection history entry on disconnect
    pub async fn record_ghost_connection_end(
        &self,
        history_id: &str,
        status: GhostHistoryStatus,
    ) -> Result<(), sqlx::Error> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            UPDATE ghost_connection_history
            SET disconnected_at = ?,
                status = ?,
                duration_seconds = CAST(
                    (julianday(?) - julianday(connected_at)) * 86400 AS INTEGER
                )
            WHERE id = ?
            "#,
        )
        .bind(&now)
        .bind(status.as_str())
        .bind(&now)
        .bind(history_id)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    /// Get connection history for a specific connection
    pub async fn get_ghost_connection_history(
        &self,
        connection_id: &str,
        limit: i32,
    ) -> Result<Vec<GhostHistoryEntry>, sqlx::Error> {
        sqlx::query_as::<_, GhostHistoryEntry>(
            r#"
            SELECT * FROM ghost_connection_history
            WHERE connection_id = ?
            ORDER BY connected_at DESC
            LIMIT ?
            "#,
        )
        .bind(connection_id)
        .bind(limit)
        .fetch_all(self.pool())
        .await
    }

    /// Get recent connection history across all connections
    pub async fn get_ghost_recent_history(
        &self,
        limit: i32,
    ) -> Result<Vec<GhostHistoryEntry>, sqlx::Error> {
        sqlx::query_as::<_, GhostHistoryEntry>(
            r#"
            SELECT * FROM ghost_connection_history
            ORDER BY connected_at DESC
            LIMIT ?
            "#,
        )
        .bind(limit)
        .fetch_all(self.pool())
        .await
    }

    /// Delete old history entries
    pub async fn cleanup_ghost_old_history(&self, days_to_keep: i32) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM ghost_connection_history
            WHERE connected_at < datetime('now', '-' || ? || ' days')
            "#,
        )
        .bind(days_to_keep)
        .execute(self.pool())
        .await?;

        Ok(result.rows_affected())
    }
}
