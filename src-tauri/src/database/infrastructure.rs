use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::base::BaseDatabase;
use crate::database::DatabaseHealth;

/// Infrastructure database (Fabric Atlas, Pathscope, Site Foundry, SWIM Constellation)
#[derive(Debug, Clone)]
pub struct InfrastructureDatabase {
    base: BaseDatabase,
}

impl InfrastructureDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "infrastructure").await?;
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
            "CREATE TABLE IF NOT EXISTS infrastructure_nodes (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                node_type TEXT NOT NULL,
                properties_json TEXT,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )"
        ).execute(pool).await?;
        sqlx::query(
            "INSERT OR IGNORE INTO schema_migrations (version, name) VALUES (1, 'initial_infrastructure')"
        ).execute(pool).await?;
        tracing::info!("Infrastructure database migrations completed");
        Ok(())
    }
}
