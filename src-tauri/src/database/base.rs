use anyhow::{Context, Result};
use sqlx::SqlitePool;
use std::path::PathBuf;
use super::manager::create_database_connection;
use crate::database::DatabaseHealth;

/// Base database structure with common functionality
#[derive(Clone)]
pub struct BaseDatabase {
    pool: SqlitePool,
    db_path: PathBuf,
    db_name: String,
}

impl std::fmt::Debug for BaseDatabase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseDatabase")
            .field("db_path", &self.db_path)
            .field("db_name", &self.db_name)
            .finish_non_exhaustive()
    }
}

impl BaseDatabase {
    /// Create a new database instance
    pub async fn new(databases_dir: &PathBuf, db_name: &str) -> Result<Self> {
        tracing::debug!("[BaseDatabase] Creating {} database instance...", db_name);
        let db_path = databases_dir.join(format!("{}.db", db_name));
        tracing::debug!("[BaseDatabase] {} database path: {}", db_name, db_path.display());
        
        let pool = create_database_connection(&db_path, db_name).await
            .context(format!("Failed to create connection for {} database", db_name))?;
        tracing::debug!("[BaseDatabase] {} database connection pool created", db_name);

        tracing::debug!("[BaseDatabase] Creating BaseDatabase struct for {}...", db_name);
        let base = Self {
            pool,
            db_path,
            db_name: db_name.to_string(),
        };
        tracing::debug!("[BaseDatabase] {} BaseDatabase struct created successfully", db_name);
        Ok(base)
    }

    /// Get the database pool
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Get the database path
    pub fn get_db_path(&self) -> Result<PathBuf> {
        Ok(self.db_path.clone())
    }

    /// Perform a health check
    pub async fn health_check(&self) -> Result<DatabaseHealth> {
        let wal_path = self.db_path.with_extension("db-wal");
        let shm_path = self.db_path.with_extension("db-shm");

        let db_exists = self.db_path.exists();
        let wal_exists = wal_path.exists();
        let shm_exists = shm_path.exists();

        let db_size = if db_exists {
            std::fs::metadata(&self.db_path).ok().map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        let wal_size = if wal_exists {
            std::fs::metadata(&wal_path).ok().map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        let shm_size = if shm_exists {
            std::fs::metadata(&shm_path).ok().map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        // Run integrity check
        let integrity_ok = match sqlx::query_scalar::<_, String>("PRAGMA quick_check")
            .fetch_one(&self.pool)
            .await
        {
            Ok(result) => result == "ok",
            Err(e) => {
                tracing::error!("Database integrity check failed for {}: {}", self.db_name, e);
                false
            }
        };

        Ok(DatabaseHealth {
            db_exists,
            db_size,
            wal_exists,
            wal_size,
            shm_exists,
            shm_size,
            integrity_ok,
            path: self.db_path.clone(),
        })
    }
}
