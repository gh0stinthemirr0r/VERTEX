//! GHOST Database Module
//!
//! SQLite database for storing SSH connections, groups, keys, snippets, and history.

mod connections;
mod history;
mod snippets;

pub use connections::*;
pub use history::*;
pub use snippets::*;

use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Database wrapper for GHOST
#[derive(Debug)]
pub struct GhostDatabase {
    pool: SqlitePool,
}

impl GhostDatabase {
    /// Create a new database connection
    pub async fn new(app: &AppHandle) -> Result<Self, sqlx::Error> {
        let db_path = Self::get_db_path(app)?;

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }

        let db_url = format!("sqlite:{}?mode=rwc", db_path.display());

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&db_url)
            .await?;

        // Run migrations
        Self::run_migrations(&pool).await?;

        Ok(Self { pool })
    }

    /// Get the database file path
    fn get_db_path(app: &AppHandle) -> Result<PathBuf, sqlx::Error> {
        let app_data_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| sqlx::Error::Configuration(format!("Failed to get app data dir: {}", e).into()))?;

        Ok(app_data_dir.join("ghost.db"))
    }

    /// Run database migrations
    async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
        // Create tables
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS ghost_connection_groups (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                parent_id TEXT,
                icon TEXT,
                color TEXT,
                sort_order INTEGER DEFAULT 0,
                created_at TEXT DEFAULT (datetime('now')),
                FOREIGN KEY (parent_id) REFERENCES ghost_connection_groups(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS ghost_connections (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER DEFAULT 22,
                username TEXT NOT NULL,
                auth_type TEXT NOT NULL,
                encrypted_password TEXT,
                private_key_path TEXT,
                passphrase_encrypted TEXT,
                group_id TEXT,
                jump_host_id TEXT,
                startup_command TEXT,
                environment_vars TEXT,
                color_tag TEXT,
                notes TEXT,
                algorithm_preferences TEXT,
                -- SSH Compatibility Ladder settings
                compat_profile TEXT DEFAULT 'modern_strict',
                legacy_nxos_tagged INTEGER DEFAULT 0,
                allow_legacy_fallback INTEGER DEFAULT 0,
                refuse_legacy_crypto INTEGER DEFAULT 0,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now')),
                last_connected_at TEXT,
                connection_count INTEGER DEFAULT 0,
                FOREIGN KEY (group_id) REFERENCES ghost_connection_groups(id) ON DELETE SET NULL,
                FOREIGN KEY (jump_host_id) REFERENCES ghost_connections(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS ghost_ssh_keys (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                public_key TEXT NOT NULL,
                private_key_path TEXT NOT NULL,
                key_type TEXT NOT NULL,
                fingerprint TEXT NOT NULL,
                created_at TEXT DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS ghost_snippets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                command TEXT NOT NULL,
                description TEXT,
                tags TEXT,
                created_at TEXT DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS ghost_connection_history (
                id TEXT PRIMARY KEY,
                connection_id TEXT NOT NULL,
                connected_at TEXT DEFAULT (datetime('now')),
                disconnected_at TEXT,
                duration_seconds INTEGER,
                status TEXT,
                FOREIGN KEY (connection_id) REFERENCES ghost_connections(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS ghost_app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#,
        )
        .execute(pool)
        .await?;

        // Add missing columns to existing connections table if they don't exist
        Self::add_column_if_not_exists(
            pool,
            "ghost_connections",
            "compat_profile",
            "TEXT DEFAULT 'modern_strict'",
        )
        .await?;
        Self::add_column_if_not_exists(
            pool,
            "ghost_connections",
            "legacy_nxos_tagged",
            "INTEGER DEFAULT 0",
        )
        .await?;
        Self::add_column_if_not_exists(
            pool,
            "ghost_connections",
            "allow_legacy_fallback",
            "INTEGER DEFAULT 0",
        )
        .await?;
        Self::add_column_if_not_exists(
            pool,
            "ghost_connections",
            "refuse_legacy_crypto",
            "INTEGER DEFAULT 0",
        )
        .await?;

        tracing::info!("GHOST database migrations completed");
        Ok(())
    }

    /// Add a column to a table if it doesn't already exist
    async fn add_column_if_not_exists(
        pool: &SqlitePool,
        table: &str,
        column: &str,
        column_def: &str,
    ) -> Result<(), sqlx::Error> {
        // Check if column exists by querying pragma_table_info
        let column_exists: Option<i32> = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info(?) WHERE name = ?",
        )
        .bind(table)
        .bind(column)
        .fetch_optional(pool)
        .await?
        .flatten();

        if column_exists == Some(0) {
            // Column doesn't exist, add it
            sqlx::query(&format!(
                "ALTER TABLE {} ADD COLUMN {} {}",
                table, column, column_def
            ))
            .execute(pool)
            .await?;
            tracing::info!("Added column {} to table {}", column, table);
        }

        Ok(())
    }

    /// Get the connection pool
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}
