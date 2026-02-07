pub mod manager;
pub mod base;
pub mod core;
pub mod pa_cntrl;
pub mod cisco_cntrl;
pub mod mist_cntrl;
pub mod catalyst_cntrl;
pub mod omni;
pub mod analysis;
pub mod infrastructure;
pub mod automation;
pub mod monitoring;
pub mod config;

pub use manager::DatabaseManager;
pub use core::CoreDatabase;

use sqlx::SqlitePool;
use std::sync::Arc;
use std::path::PathBuf;

/// Database health status information
#[derive(Debug, Clone)]
pub struct DatabaseHealth {
    pub db_exists: bool,
    pub db_size: u64,
    pub wal_exists: bool,
    pub wal_size: u64,
    pub shm_exists: bool,
    pub shm_size: u64,
    pub integrity_ok: bool,
    pub path: PathBuf,
}

/// Pyxis device record (for compatibility - used in infrastructure management)
#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct PyxisDevice {
    pub id: i64,
    pub mac_address: String,
    pub ip_address: String,
    pub unit_name: String,
    pub port: String,
    pub switch_hostname: Option<String>,
    pub switch_ip: Option<String>,
    pub location: Option<String>,
    pub replacing_unit: Option<String>,
    pub contact: Option<String>,
    pub engineer: Option<String>,
    pub other: Option<String>,
    pub panorama_object: Option<String>,
    pub address_group: Option<String>,
    pub ise_group: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct CreatePyxisDeviceRequest {
    pub mac_address: String,
    pub ip_address: String,
    pub unit_name: String,
    pub port: String,
    pub switch_hostname: Option<String>,
    pub switch_ip: Option<String>,
    pub location: Option<String>,
    pub replacing_unit: Option<String>,
    pub contact: Option<String>,
    pub engineer: Option<String>,
    pub other: Option<String>,
    pub panorama_object: Option<String>,
    pub address_group: Option<String>,
    pub ise_group: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct UpdatePyxisDeviceRequest {
    pub mac_address: Option<String>,
    pub ip_address: Option<String>,
    pub unit_name: Option<String>,
    pub port: Option<String>,
    pub switch_hostname: Option<String>,
    pub switch_ip: Option<String>,
    pub location: Option<String>,
    pub replacing_unit: Option<String>,
    pub contact: Option<String>,
    pub engineer: Option<String>,
    pub other: Option<String>,
    pub panorama_object: Option<String>,
    pub address_group: Option<String>,
    pub ise_group: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SshCredential {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Legacy Database struct for backward compatibility
/// This wraps DatabaseManager and provides the same interface as the old Database struct
#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
    manager: Arc<DatabaseManager>,
}

impl std::fmt::Debug for Database {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Database")
            .field("pool", &"SqlitePool")
            .finish()
    }
}

impl Database {
    /// Create a new Database instance (backward compatibility)
    /// This creates a DatabaseManager and returns a Database that uses the core database
    pub async fn new() -> anyhow::Result<Self> {
        let manager = Arc::new(DatabaseManager::new().await?);
        let pool = manager.core.pool().clone();

        Ok(Self {
            pool,
            manager,
        })
    }

    /// Get the database manager
    pub fn manager(&self) -> &Arc<DatabaseManager> {
        &self.manager
    }

    /// Get the core database pool (for backward compatibility)
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Get the database path (backward compatibility - returns core db path)
    pub fn get_db_path_public(&self) -> anyhow::Result<std::path::PathBuf> {
        self.manager.core.get_db_path()
    }

    /// Health check (backward compatibility)
    pub async fn health_check(&self) -> anyhow::Result<DatabaseHealth> {
        self.manager.core.health_check().await
    }

    // ============================================================================
    // Settings Management
    // ============================================================================

    pub async fn get_setting(&self, key: &str) -> anyhow::Result<Option<String>> {
        use sqlx::Row;
        let row = sqlx::query("SELECT value FROM app_settings WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.get("value")))
    }

    pub async fn set_setting(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT OR REPLACE INTO app_settings (key, value, updated_at) VALUES (?, ?, ?)",
        )
        .bind(key)
        .bind(value)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // ============================================================================
    // Connection Management
    // ============================================================================

    pub async fn get_active_connection_id(&self, platform: Option<&str>) -> anyhow::Result<Option<String>> {
        let key = if let Some(platform) = platform {
            format!("active_connection_id_{}", platform)
        } else {
            "active_connection_id".to_string()
        };
        self.get_setting(&key).await
    }

    pub async fn set_active_connection_id(&self, connection_id: Option<String>, platform: Option<&str>) -> anyhow::Result<()> {
        let key = if let Some(platform) = platform {
            format!("active_connection_id_{}", platform)
        } else {
            "active_connection_id".to_string()
        };

        match connection_id {
            Some(id) => self.set_setting(&key, &id).await,
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = ?")
                    .bind(&key)
                    .execute(&self.pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn get_primary_panorama_connection_id(&self) -> anyhow::Result<Option<String>> {
        self.get_setting("primary_panorama_connection_id").await
    }

    pub async fn set_primary_panorama_connection_id(&self, connection_id: Option<String>) -> anyhow::Result<()> {
        match connection_id {
            Some(id) => self.set_setting("primary_panorama_connection_id", &id).await,
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = 'primary_panorama_connection_id'")
                    .execute(&self.pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn get_secondary_panorama_connection_id(&self) -> anyhow::Result<Option<String>> {
        self.get_setting("secondary_panorama_connection_id").await
    }

    pub async fn set_secondary_panorama_connection_id(&self, connection_id: Option<String>) -> anyhow::Result<()> {
        match connection_id {
            Some(id) => self.set_setting("secondary_panorama_connection_id", &id).await,
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = 'secondary_panorama_connection_id'")
                    .execute(&self.pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn get_secondary_panorama_connection_ids(&self) -> anyhow::Result<Vec<String>> {
        // For backward compatibility, check if there's a single secondary_panorama_connection_id
        if let Some(single_id) = self.get_setting("secondary_panorama_connection_id").await? {
            Ok(vec![single_id])
        } else if let Some(ids_str) = self.get_setting("secondary_panorama_connection_ids").await? {
            Ok(ids_str.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        } else {
            Ok(Vec::new())
        }
    }

    pub async fn get_primary_mist_connection_id(&self) -> anyhow::Result<Option<String>> {
        self.get_setting("primary_mist_connection_id").await
    }

    pub async fn set_primary_mist_connection_id(&self, connection_id: Option<String>) -> anyhow::Result<()> {
        match connection_id {
            Some(id) => self.set_setting("primary_mist_connection_id", &id).await,
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = 'primary_mist_connection_id'")
                    .execute(&self.pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn get_primary_ise_connection_id(&self) -> anyhow::Result<Option<String>> {
        self.get_setting("primary_ise_connection_id").await
    }

    pub async fn set_primary_ise_connection_id(&self, connection_id: Option<String>) -> anyhow::Result<()> {
        match connection_id {
            Some(id) => self.set_setting("primary_ise_connection_id", &id).await,
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = 'primary_ise_connection_id'")
                    .execute(&self.pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn get_primary_catalyst_connection_id(&self) -> anyhow::Result<Option<String>> {
        self.get_setting("primary_catalyst_connection_id").await
    }

    pub async fn set_primary_catalyst_connection_id(&self, connection_id: Option<String>) -> anyhow::Result<()> {
        match connection_id {
            Some(id) => self.set_setting("primary_catalyst_connection_id", &id).await,
            None => {
                sqlx::query("DELETE FROM app_settings WHERE key = 'primary_catalyst_connection_id'")
                    .execute(&self.pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn list_connections(
        &self,
        platform: Option<&str>,
        user_id: Option<&str>,
        is_global: Option<bool>,
    ) -> anyhow::Result<Vec<crate::shared::models::ConnectionProfile>> {
        use crate::shared::models::{ConnectionProfile, DeviceKind, TlsMode};
        use chrono::DateTime;
        use sqlx::Row;

        // Build query with proper parameterization
        let rows = match (platform, user_id, is_global) {
            (Some(p), Some(u), Some(g)) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE platform = ? AND user_id = ? AND is_global = ? ORDER BY created_at DESC"
                )
                .bind(p)
                .bind(u)
                .bind(if g { 1 } else { 0 })
                .fetch_all(&self.pool).await?
            }
            (Some(p), Some(u), None) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE platform = ? AND user_id = ? ORDER BY created_at DESC"
                )
                .bind(p)
                .bind(u)
                .fetch_all(&self.pool).await?
            }
            (Some(p), None, Some(g)) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE platform = ? AND is_global = ? ORDER BY created_at DESC"
                )
                .bind(p)
                .bind(if g { 1 } else { 0 })
                .fetch_all(&self.pool).await?
            }
            (Some(p), None, None) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE platform = ? ORDER BY created_at DESC"
                )
                .bind(p)
                .fetch_all(&self.pool).await?
            }
            (None, Some(u), Some(g)) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE user_id = ? AND is_global = ? ORDER BY created_at DESC"
                )
                .bind(u)
                .bind(if g { 1 } else { 0 })
                .fetch_all(&self.pool).await?
            }
            (None, Some(u), None) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE user_id = ? ORDER BY created_at DESC"
                )
                .bind(u)
                .fetch_all(&self.pool).await?
            }
            (None, None, Some(g)) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections WHERE is_global = ? ORDER BY created_at DESC"
                )
                .bind(if g { 1 } else { 0 })
                .fetch_all(&self.pool).await?
            }
            (None, None, None) => {
                sqlx::query(
                    "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active FROM connections ORDER BY created_at DESC"
                )
                .fetch_all(&self.pool).await?
            }
        };

        let mut connections = Vec::new();
        for row in rows {
            let kind_str: String = row.get("kind");
            let kind: DeviceKind = serde_json::from_str(&kind_str)
                .map_err(|e| anyhow::anyhow!("Failed to parse device kind: {}", e))?;

            let tls_str: String = row.get("tls_mode");
            let tls: TlsMode = serde_json::from_str(&tls_str)
                .map_err(|e| anyhow::anyhow!("Failed to parse TLS mode: {}", e))?;

            let created_at_str: String = row.get("created_at");
            let created_at = DateTime::parse_from_rfc3339(&created_at_str)?
                .with_timezone(&chrono::Utc);

            let updated_at_str: String = row.get("updated_at");
            let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?
                .with_timezone(&chrono::Utc);

            let org_id: Option<String> = row.try_get("org_id").ok();
            let region: Option<String> = row.try_get("region").ok();

            connections.push(ConnectionProfile {
                id: row.get("id"),
                kind,
                host: row.get("host"),
                port: row.get::<i64, _>("port") as u16,
                username: row.get("username"),
                tls,
                created_at,
                updated_at,
                org_id,
                region,
            });
        }

        Ok(connections)
    }

    pub async fn save_connection(
        &self,
        connection: &crate::shared::models::ConnectionProfile,
        platform: &str,
        user_id: Option<&str>,
        is_global: Option<bool>,
    ) -> anyhow::Result<()> {
        let is_global_val = is_global.unwrap_or(false);
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO connections
            (id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active, user_id, is_global)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&connection.id)
        .bind(platform)
        .bind(serde_json::to_string(&connection.kind)?)
        .bind(&connection.host)
        .bind(connection.port as i64)
        .bind(&connection.username)
        .bind(serde_json::to_string(&connection.tls)?)
        .bind(connection.created_at.to_rfc3339())
        .bind(connection.updated_at.to_rfc3339())
        .bind(true)
        .bind(user_id)
        .bind(is_global_val)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_connection(&self, connection_id: &str) -> anyhow::Result<bool> {
        let result = sqlx::query("DELETE FROM connections WHERE id = ?")
            .bind(connection_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn get_connection(&self, connection_id: &str) -> anyhow::Result<Option<crate::shared::models::ConnectionProfile>> {
        use crate::shared::models::{ConnectionProfile, DeviceKind, TlsMode};
        use chrono::DateTime;
        use sqlx::Row;

        let row = sqlx::query(
            "SELECT id, platform, kind, host, port, username, tls_mode, created_at, updated_at, is_active, org_id, region FROM connections WHERE id = ?"
        )
        .bind(connection_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let kind_str: String = row.get("kind");
            let kind: DeviceKind = serde_json::from_str(&kind_str)
                .map_err(|e| anyhow::anyhow!("Failed to parse device kind: {}", e))?;

            let tls_str: String = row.get("tls_mode");
            let tls: TlsMode = serde_json::from_str(&tls_str)
                .map_err(|e| anyhow::anyhow!("Failed to parse TLS mode: {}", e))?;

            let created_at_str: String = row.get("created_at");
            let created_at = DateTime::parse_from_rfc3339(&created_at_str)?
                .with_timezone(&chrono::Utc);

            let updated_at_str: String = row.get("updated_at");
            let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?
                .with_timezone(&chrono::Utc);

            let org_id: Option<String> = row.try_get("org_id").ok();
            let region: Option<String> = row.try_get("region").ok();

            Ok(Some(ConnectionProfile {
                id: row.get("id"),
                kind,
                host: row.get("host"),
                port: row.get::<i64, _>("port") as u16,
                username: row.get("username"),
                tls,
                created_at,
                updated_at,
                org_id,
                region,
            }))
        } else {
            Ok(None)
        }
    }

    // ============================================================================
    // Password Management
    // ============================================================================

    pub async fn store_connection_password(&self, connection_id: &str, password: &str) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT OR REPLACE INTO connection_passwords (connection_id, password) VALUES (?, ?)"
        )
        .bind(connection_id)
        .bind(password)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_connection_password(&self, connection_id: &str) -> anyhow::Result<Option<String>> {
        use sqlx::Row;
        let row = sqlx::query("SELECT password FROM connection_passwords WHERE connection_id = ?")
            .bind(connection_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.get("password")))
    }

    pub async fn delete_connection_password(&self, connection_id: &str) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM connection_passwords WHERE connection_id = ?")
            .bind(connection_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    // ============================================================================
    // A-Account Credential Management
    // ============================================================================

    pub async fn get_a_account_credential(
        &self,
        user_id: &str,
    ) -> anyhow::Result<Option<(String, String, String, String)>> {
        use sqlx::Row;
        // Returns: (id, username, password, expires_at)
        let row = sqlx::query(
            r#"
            SELECT id, username, password, expires_at
            FROM a_account_credentials
            WHERE user_id = ? AND validation_status = 'valid'
            ORDER BY updated_at DESC
            LIMIT 1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| (
            r.get("id"),
            r.get("username"),
            r.get("password"),
            r.get("expires_at"),
        )))
    }

    pub async fn is_a_account_credential_expired(&self, credential_id: &str) -> anyhow::Result<bool> {
        use sqlx::Row;
        let row = sqlx::query("SELECT expires_at FROM a_account_credentials WHERE id = ?")
            .bind(credential_id)
            .fetch_optional(&self.pool)
            .await?;

        if let Some(row) = row {
            let expires_at_str: String = row.get("expires_at");
            let expires_at = chrono::DateTime::parse_from_rfc3339(&expires_at_str)
                .map(|dt| dt.with_timezone(&chrono::Utc))
                .unwrap_or_else(|_| chrono::Utc::now() - chrono::Duration::days(1));

            Ok(chrono::Utc::now() >= expires_at)
        } else {
            Ok(true) // Not found, consider expired
        }
    }

    pub async fn delete_a_account_credential(&self, credential_id: &str) -> anyhow::Result<()> {
        // Clear references first
        sqlx::query("UPDATE connections SET a_account_credential_id = NULL WHERE a_account_credential_id = ?")
            .bind(credential_id)
            .execute(&self.pool)
            .await?;

        // Delete the credential
        sqlx::query("DELETE FROM a_account_credentials WHERE id = ?")
            .bind(credential_id)
            .execute(&self.pool)
            .await?;

        tracing::info!("[delete_a_account_credential] Credential deleted: {}", credential_id);
        Ok(())
    }
}
