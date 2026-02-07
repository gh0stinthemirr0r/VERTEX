use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::base::BaseDatabase;
use crate::database::DatabaseHealth;

/// Analysis database (Healthwatch, LOGR, Port Analysis, Client Pulse)
#[derive(Debug, Clone)]
pub struct AnalysisDatabase {
    base: BaseDatabase,
}

impl AnalysisDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "analysis").await?;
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
            "CREATE TABLE IF NOT EXISTS analysis_runs (
                id TEXT PRIMARY KEY,
                module TEXT NOT NULL,
                status TEXT NOT NULL,
                summary_json TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )"
        ).execute(pool).await?;
        sqlx::query(
            "INSERT OR IGNORE INTO schema_migrations (version, name) VALUES (1, 'initial_analysis')"
        ).execute(pool).await?;
        tracing::info!("Analysis database migrations completed");
        Ok(())
    }
}
