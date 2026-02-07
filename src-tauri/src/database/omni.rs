use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::base::BaseDatabase;
use super::manager::DatabaseManager;
use crate::database::DatabaseHealth;

/// CNTRL-OMNI unified operations database
#[derive(Debug, Clone)]
pub struct OmniDatabase {
    base: BaseDatabase,
}

impl OmniDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "omni").await?;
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
        
        // Create infoblox_records table (matching the structure from database.rs)
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS infoblox_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                network TEXT NOT NULL,
                comment TEXT NOT NULL,
                ipam_utilization TEXT,
                discover_now TEXT,
                discovery_engine TEXT,
                discovered_vlan_id TEXT,
                discovered_vlan_name TEXT,
                assigned_vlan_id TEXT,
                assigned_vlan_name TEXT,
                vrf_name TEXT,
                vrf_description TEXT,
                vrf_rd TEXT,
                bgp_as TEXT,
                network_addr INTEGER NOT NULL,
                broadcast_addr INTEGER NOT NULL,
                prefix_len INTEGER NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create indexes for fast lookups
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_infoblox_network ON infoblox_records(network)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_infoblox_network_addr ON infoblox_records(network_addr)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_infoblox_broadcast_addr ON infoblox_records(broadcast_addr)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_infoblox_prefix_len ON infoblox_records(prefix_len)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_infoblox_comment ON infoblox_records(comment)")
            .execute(pool)
            .await?;

        // Migrate data from app.db/core.db if it exists
        self.migrate_infoblox_data().await?;

        tracing::info!("OMNI database migrations completed");
        Ok(())
    }

    /// Migrate Infoblox data from app.db/core.db to omni.db
    async fn migrate_infoblox_data(&self) -> Result<()> {
        use std::path::PathBuf;
        use sqlx::{Sqlite, SqlitePool, migrate::MigrateDatabase};
        
        // Use the database's own path to determine the databases directory
        let db_path = self.base.get_db_path()?;
        let databases_dir = db_path.parent()
            .ok_or_else(|| anyhow::anyhow!("Could not get parent directory of database"))?
            .to_path_buf();
        
        // Check if app.db exists (old database)
        let app_db_path = databases_dir.join("app.db");
        let core_db_path = databases_dir.join("core.db");
        
        // Try app.db first, then core.db
        let source_db_path = if app_db_path.exists() {
            app_db_path
        } else if core_db_path.exists() {
            core_db_path
        } else {
            // No source database, nothing to migrate
            return Ok(());
        };

        // Check if infoblox_records table exists in source database
        let source_url = format!("sqlite:{}", source_db_path.display());
        if !Sqlite::database_exists(&source_url).await.unwrap_or(false) {
            return Ok(());
        }

        let source_pool = SqlitePool::connect(&format!("{}?mode=ro", source_url)).await?;
        
        // Check if table exists in source
        let table_exists: bool = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='infoblox_records'"
        )
        .fetch_one(&source_pool)
        .await
        .unwrap_or(0) > 0;

        if !table_exists {
            tracing::debug!("No infoblox_records table found in source database, skipping migration");
            return Ok(());
        }

        // Check if we already have data in omni.db
        let record_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM infoblox_records")
            .fetch_one(self.pool())
            .await
            .unwrap_or(0);

        if record_count > 0 {
            tracing::info!("Infoblox data already exists in omni.db ({} records), skipping migration", record_count);
            return Ok(());
        }

        // Copy all records from source to destination
        tracing::info!("Migrating Infoblox data from {} to omni.db...", source_db_path.display());
        
        let rows = sqlx::query(
            r#"
            SELECT network, comment, ipam_utilization, discover_now, discovery_engine,
                   discovered_vlan_id, discovered_vlan_name, assigned_vlan_id, assigned_vlan_name,
                   vrf_name, vrf_description, vrf_rd, bgp_as,
                   network_addr, broadcast_addr, prefix_len, created_at, updated_at
            FROM infoblox_records
            "#
        )
        .fetch_all(&source_pool)
        .await?;

        use sqlx::Row;
        
        let count = rows.len();
        if count == 0 {
            tracing::info!("No Infoblox records found in source database");
            return Ok(());
        }

        // Insert into omni.db
        for row in rows {
            sqlx::query(
                r#"
                INSERT INTO infoblox_records (
                    network, comment, ipam_utilization, discover_now, discovery_engine,
                    discovered_vlan_id, discovered_vlan_name, assigned_vlan_id, assigned_vlan_name,
                    vrf_name, vrf_description, vrf_rd, bgp_as,
                    network_addr, broadcast_addr, prefix_len, created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(row.try_get::<String, _>("network").ok())
            .bind(row.try_get::<String, _>("comment").ok())
            .bind(row.try_get::<Option<String>, _>("ipam_utilization").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("discover_now").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("discovery_engine").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("discovered_vlan_id").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("discovered_vlan_name").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("assigned_vlan_id").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("assigned_vlan_name").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("vrf_name").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("vrf_description").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("vrf_rd").ok().flatten())
            .bind(row.try_get::<Option<String>, _>("bgp_as").ok().flatten())
            .bind(row.try_get::<i64, _>("network_addr").ok())
            .bind(row.try_get::<i64, _>("broadcast_addr").ok())
            .bind(row.try_get::<i32, _>("prefix_len").ok())
            .bind(row.try_get::<String, _>("created_at").ok())
            .bind(row.try_get::<String, _>("updated_at").ok())
            .execute(self.pool())
            .await?;
        }

        tracing::info!("Successfully migrated {} Infoblox records to omni.db", count);
        Ok(())
    }
}
