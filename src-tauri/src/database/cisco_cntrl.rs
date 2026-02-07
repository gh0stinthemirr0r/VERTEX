use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::base::BaseDatabase;
use crate::database::DatabaseHealth;

/// Cisco CNTRL database (ISE and Catalyst)
#[derive(Debug, Clone)]
pub struct CiscoCntrlDatabase {
    base: BaseDatabase,
}

impl CiscoCntrlDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "cisco_cntrl").await?;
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
            "CREATE TABLE IF NOT EXISTS cisco_baselines (
                id TEXT PRIMARY KEY,
                device_id TEXT NOT NULL,
                platform TEXT NOT NULL,
                snapshot_json TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )"
        ).execute(pool).await?;
        sqlx::query(
            "INSERT OR IGNORE INTO schema_migrations (version, name) VALUES (1, 'initial_cisco_cntrl')"
        ).execute(pool).await?;
        tracing::info!("Cisco CNTRL database migrations completed");
        Ok(())
    }
}
