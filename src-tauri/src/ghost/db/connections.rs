//! GHOST Connection Management
//!
//! Stored SSH connections with encrypted credentials and compatibility settings.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::GhostDatabase;

/// Stored SSH connection
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GhostConnection {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: i32,
    pub username: String,
    pub auth_type: String,
    pub encrypted_password: Option<String>,
    pub private_key_path: Option<String>,
    pub passphrase_encrypted: Option<String>,
    pub group_id: Option<String>,
    pub jump_host_id: Option<String>,
    pub startup_command: Option<String>,
    pub environment_vars: Option<String>,
    pub color_tag: Option<String>,
    pub notes: Option<String>,
    pub algorithm_preferences: Option<String>,
    // SSH Compatibility Ladder settings
    pub compat_profile: Option<String>,
    pub legacy_nxos_tagged: Option<i32>,
    pub allow_legacy_fallback: Option<i32>,
    pub refuse_legacy_crypto: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
    pub last_connected_at: Option<String>,
    pub connection_count: i32,
}

/// Connection group
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GhostConnectionGroup {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub sort_order: i32,
    pub created_at: String,
}

/// Input for creating/updating a connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostConnectionInput {
    pub id: Option<String>,
    pub name: String,
    pub host: String,
    pub port: Option<i32>,
    pub username: String,
    pub auth_type: String,
    pub password: Option<String>,
    pub private_key_path: Option<String>,
    pub passphrase: Option<String>,
    pub group_id: Option<String>,
    pub jump_host_id: Option<String>,
    pub startup_command: Option<String>,
    pub environment_vars: Option<Vec<(String, String)>>,
    pub color_tag: Option<String>,
    pub notes: Option<String>,
    pub algorithm_preferences: Option<crate::ghost::ssh::AlgorithmPreferences>,
    // SSH Compatibility Ladder settings
    pub compat_profile: Option<String>,
    pub legacy_nxos_tagged: Option<bool>,
    pub allow_legacy_fallback: Option<bool>,
    pub refuse_legacy_crypto: Option<bool>,
}

/// Input for creating/updating a group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostGroupInput {
    pub id: Option<String>,
    pub name: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub sort_order: Option<i32>,
}

impl GhostDatabase {
    /// Get all connections
    pub async fn get_ghost_connections(&self) -> Result<Vec<GhostConnection>, sqlx::Error> {
        sqlx::query_as::<_, GhostConnection>(
            "SELECT * FROM ghost_connections ORDER BY name ASC",
        )
        .fetch_all(self.pool())
        .await
    }

    /// Get a single connection by ID
    pub async fn get_ghost_connection(&self, id: &str) -> Result<Option<GhostConnection>, sqlx::Error> {
        sqlx::query_as::<_, GhostConnection>(
            "SELECT * FROM ghost_connections WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool())
        .await
    }

    /// Save a connection (insert or update)
    pub async fn save_ghost_connection(
        &self,
        input: GhostConnectionInput,
        vault: &crate::ghost::crypto::GhostVault,
    ) -> Result<GhostConnection, sqlx::Error> {
        let id = input.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let port = input.port.unwrap_or(22);
        let now = Utc::now().to_rfc3339();

        // Encrypt sensitive data
        let encrypted_password = input
            .password
            .as_ref()
            .map(|p| vault.encrypt(p))
            .transpose()
            .map_err(|e| sqlx::Error::Protocol(e.to_string()))?;

        let passphrase_encrypted = input
            .passphrase
            .as_ref()
            .map(|p| vault.encrypt(p))
            .transpose()
            .map_err(|e| sqlx::Error::Protocol(e.to_string()))?;

        let env_vars_json = input
            .environment_vars
            .map(|vars| serde_json::to_string(&vars).unwrap_or_default());

        let algo_prefs_json = input
            .algorithm_preferences
            .map(|prefs| serde_json::to_string(&prefs).unwrap_or_default());

        // Convert compat settings
        let compat_profile = input.compat_profile.unwrap_or_else(|| "modern_strict".to_string());
        let legacy_nxos_tagged = input.legacy_nxos_tagged.map(|b| if b { 1 } else { 0 }).unwrap_or(0);
        let allow_legacy_fallback = input.allow_legacy_fallback.map(|b| if b { 1 } else { 0 }).unwrap_or(0);
        let refuse_legacy_crypto = input.refuse_legacy_crypto.map(|b| if b { 1 } else { 0 }).unwrap_or(0);

        sqlx::query(
            r#"
            INSERT INTO ghost_connections (
                id, name, host, port, username, auth_type,
                encrypted_password, private_key_path, passphrase_encrypted,
                group_id, jump_host_id, startup_command, environment_vars,
                color_tag, notes, algorithm_preferences,
                compat_profile, legacy_nxos_tagged, allow_legacy_fallback, refuse_legacy_crypto,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                host = excluded.host,
                port = excluded.port,
                username = excluded.username,
                auth_type = excluded.auth_type,
                encrypted_password = excluded.encrypted_password,
                private_key_path = excluded.private_key_path,
                passphrase_encrypted = excluded.passphrase_encrypted,
                group_id = excluded.group_id,
                jump_host_id = excluded.jump_host_id,
                startup_command = excluded.startup_command,
                environment_vars = excluded.environment_vars,
                color_tag = excluded.color_tag,
                notes = excluded.notes,
                algorithm_preferences = excluded.algorithm_preferences,
                compat_profile = excluded.compat_profile,
                legacy_nxos_tagged = excluded.legacy_nxos_tagged,
                allow_legacy_fallback = excluded.allow_legacy_fallback,
                refuse_legacy_crypto = excluded.refuse_legacy_crypto,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&id)
        .bind(&input.name)
        .bind(&input.host)
        .bind(port)
        .bind(&input.username)
        .bind(&input.auth_type)
        .bind(&encrypted_password)
        .bind(&input.private_key_path)
        .bind(&passphrase_encrypted)
        .bind(&input.group_id)
        .bind(&input.jump_host_id)
        .bind(&input.startup_command)
        .bind(&env_vars_json)
        .bind(&input.color_tag)
        .bind(&input.notes)
        .bind(&algo_prefs_json)
        .bind(&compat_profile)
        .bind(legacy_nxos_tagged)
        .bind(allow_legacy_fallback)
        .bind(refuse_legacy_crypto)
        .bind(&now)
        .bind(&now)
        .execute(self.pool())
        .await?;

        self.get_ghost_connection(&id)
            .await?
            .ok_or_else(|| sqlx::Error::RowNotFound)
    }

    /// Delete a connection
    pub async fn delete_ghost_connection(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM ghost_connections WHERE id = ?")
            .bind(id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Update connection stats (last connected, count)
    pub async fn update_ghost_connection_stats(&self, id: &str) -> Result<(), sqlx::Error> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            UPDATE ghost_connections
            SET last_connected_at = ?,
                connection_count = connection_count + 1,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&now)
        .bind(&now)
        .bind(id)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    /// Get all connection groups
    pub async fn get_ghost_connection_groups(&self) -> Result<Vec<GhostConnectionGroup>, sqlx::Error> {
        sqlx::query_as::<_, GhostConnectionGroup>(
            "SELECT * FROM ghost_connection_groups ORDER BY sort_order ASC, name ASC",
        )
        .fetch_all(self.pool())
        .await
    }

    /// Save a connection group
    pub async fn save_ghost_connection_group(
        &self,
        input: GhostGroupInput,
    ) -> Result<GhostConnectionGroup, sqlx::Error> {
        let id = input.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let now = Utc::now().to_rfc3339();
        let sort_order = input.sort_order.unwrap_or(0);

        sqlx::query(
            r#"
            INSERT INTO ghost_connection_groups (id, name, parent_id, icon, color, sort_order, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                parent_id = excluded.parent_id,
                icon = excluded.icon,
                color = excluded.color,
                sort_order = excluded.sort_order
            "#,
        )
        .bind(&id)
        .bind(&input.name)
        .bind(&input.parent_id)
        .bind(&input.icon)
        .bind(&input.color)
        .bind(sort_order)
        .bind(&now)
        .execute(self.pool())
        .await?;

        sqlx::query_as::<_, GhostConnectionGroup>(
            "SELECT * FROM ghost_connection_groups WHERE id = ?",
        )
        .bind(&id)
        .fetch_one(self.pool())
        .await
    }

    /// Delete a connection group
    pub async fn delete_ghost_connection_group(&self, id: &str) -> Result<(), sqlx::Error> {
        // First, unassign connections from this group
        sqlx::query("UPDATE ghost_connections SET group_id = NULL WHERE group_id = ?")
            .bind(id)
            .execute(self.pool())
            .await?;

        // Then delete the group
        sqlx::query("DELETE FROM ghost_connection_groups WHERE id = ?")
            .bind(id)
            .execute(self.pool())
            .await?;

        Ok(())
    }
}
