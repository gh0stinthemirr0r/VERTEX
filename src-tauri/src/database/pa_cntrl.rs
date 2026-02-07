use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::base::BaseDatabase;
use crate::database::DatabaseHealth;

/// Palo Alto CNTRL database
#[derive(Debug, Clone)]
pub struct PaCntrlDatabase {
    base: BaseDatabase,
}

impl PaCntrlDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "pa_cntrl").await?;
        let db = Self { base };
        db.run_migrations().await?;
        Ok(db)
    }

    pub fn pool(&self) -> &SqlitePool {
        self.base.pool()
    }

    pub async fn health_check(&self) -> Result<DatabaseHealth> {
        self.base.health_check().await
    }

    async fn run_migrations(&self) -> Result<()> {
        let pool = self.base.pool();
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            )"
        ).execute(pool).await?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS pa_snapshots (
                id TEXT PRIMARY KEY,
                connection_id TEXT NOT NULL,
                device_group TEXT,
                payload_json TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )"
        ).execute(pool).await?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS pa_analysis_cache (
                id TEXT PRIMARY KEY,
                tool TEXT NOT NULL,
                scope TEXT NOT NULL,
                result_json TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )"
        ).execute(pool).await?;
        sqlx::query(
            "INSERT OR IGNORE INTO schema_migrations (version, name) VALUES (1, 'initial_pa_cntrl')"
        ).execute(pool).await?;
        tracing::info!("PA-CNTRL database migrations completed");
        Ok(())
    }
}
