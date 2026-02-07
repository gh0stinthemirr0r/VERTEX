use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::base::BaseDatabase;
use crate::database::DatabaseHealth;

/// Configuration database (Config Snapshots, Config Analysis, HTTP Redirects)
#[derive(Debug, Clone)]
pub struct ConfigDatabase {
    base: BaseDatabase,
}

impl ConfigDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "config").await?;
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
        let pool = self.pool();
        
        // Create config_snapshots table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS config_snapshots (
                id TEXT PRIMARY KEY,
                connection_id TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                snapshot_type TEXT NOT NULL,
                device_group TEXT,
                config_data TEXT NOT NULL,
                health_metrics TEXT,
                metadata TEXT NOT NULL,
                created_by TEXT,
                size_bytes INTEGER NOT NULL DEFAULT 0,
                compressed BOOLEAN NOT NULL DEFAULT 0
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create health_trends table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS health_trends (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                connection_id TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                health_score REAL NOT NULL,
                critical_issues INTEGER NOT NULL DEFAULT 0,
                warning_issues INTEGER NOT NULL DEFAULT 0
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create http_redirects table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS http_redirects (
                id TEXT PRIMARY KEY,
                source_protocol TEXT NOT NULL DEFAULT 'http',
                source_address TEXT NOT NULL,
                source_port INTEGER,
                destination_protocol TEXT NOT NULL DEFAULT 'https',
                destination_address TEXT NOT NULL,
                destination_port INTEGER,
                is_enabled BOOLEAN NOT NULL DEFAULT 1,
                redirect_type TEXT NOT NULL DEFAULT 'permanent',
                description TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                created_by TEXT,
                UNIQUE(source_protocol, source_address, source_port, destination_protocol, destination_address, destination_port)
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create indexes
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_config_snapshots_timestamp ON config_snapshots(timestamp)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_config_snapshots_connection ON config_snapshots(connection_id)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_health_trends_timestamp ON health_trends(timestamp)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_http_redirects_source ON http_redirects(source_protocol, source_address, source_port)")
            .execute(pool)
            .await?;

        tracing::info!("Config database migrations completed");
        Ok(())
    }
}
