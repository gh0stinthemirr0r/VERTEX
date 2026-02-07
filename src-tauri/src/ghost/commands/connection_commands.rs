//! GHOST Connection Commands
//!
//! Tauri commands for connection management.

use crate::ghost::crypto::GhostVault;
use crate::ghost::db::{GhostConnection, GhostConnectionGroup, GhostConnectionInput, GhostGroupInput, GhostHistoryEntry};
use crate::ghost::get_ghost_state;
use serde::{Deserialize, Serialize};

/// Export format for connections
#[derive(Debug, Serialize, Deserialize)]
pub struct GhostExportData {
    pub version: String,
    pub connections: Vec<GhostConnection>,
    pub groups: Vec<GhostConnectionGroup>,
}

/// Get all connections
#[tauri::command]
pub async fn ghost_get_connections() -> Result<Vec<GhostConnection>, String> {
    let state = get_ghost_state().read().await;
    state
        .db
        .get_ghost_connections()
        .await
        .map_err(|e| e.to_string())
}

/// Get a single connection by ID
#[tauri::command]
pub async fn ghost_get_connection(id: String) -> Result<Option<GhostConnection>, String> {
    let state = get_ghost_state().read().await;
    state
        .db
        .get_ghost_connection(&id)
        .await
        .map_err(|e| e.to_string())
}

/// Save a connection (create or update)
#[tauri::command]
pub async fn ghost_save_connection(connection: GhostConnectionInput) -> Result<GhostConnection, String> {
    let state = get_ghost_state().read().await;
    let vault = GhostVault::default();
    state
        .db
        .save_ghost_connection(connection, &vault)
        .await
        .map_err(|e| e.to_string())
}

/// Delete a connection
#[tauri::command]
pub async fn ghost_delete_connection(id: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;
    state
        .db
        .delete_ghost_connection(&id)
        .await
        .map_err(|e| e.to_string())
}

/// Get all connection groups
#[tauri::command]
pub async fn ghost_get_connection_groups() -> Result<Vec<GhostConnectionGroup>, String> {
    let state = get_ghost_state().read().await;
    state
        .db
        .get_ghost_connection_groups()
        .await
        .map_err(|e| e.to_string())
}

/// Save a connection group
#[tauri::command]
pub async fn ghost_save_connection_group(group: GhostGroupInput) -> Result<GhostConnectionGroup, String> {
    let state = get_ghost_state().read().await;
    state
        .db
        .save_ghost_connection_group(group)
        .await
        .map_err(|e| e.to_string())
}

/// Delete a connection group
#[tauri::command]
pub async fn ghost_delete_connection_group(id: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;
    state
        .db
        .delete_ghost_connection_group(&id)
        .await
        .map_err(|e| e.to_string())
}

/// Get connection history
#[tauri::command]
pub async fn ghost_get_connection_history(
    connection_id: Option<String>,
    limit: Option<i32>,
) -> Result<Vec<GhostHistoryEntry>, String> {
    let state = get_ghost_state().read().await;
    let limit = limit.unwrap_or(50);

    if let Some(id) = connection_id {
        state
            .db
            .get_ghost_connection_history(&id, limit)
            .await
            .map_err(|e| e.to_string())
    } else {
        state
            .db
            .get_ghost_recent_history(limit)
            .await
            .map_err(|e| e.to_string())
    }
}

/// Export connections to encrypted JSON
#[tauri::command]
pub async fn ghost_export_connections(password: String) -> Result<String, String> {
    let state = get_ghost_state().read().await;

    let connections = state.db.get_ghost_connections().await.map_err(|e| e.to_string())?;
    let groups = state
        .db
        .get_ghost_connection_groups()
        .await
        .map_err(|e| e.to_string())?;

    let export_data = GhostExportData {
        version: "1.0".to_string(),
        connections,
        groups,
    };

    let json = serde_json::to_string_pretty(&export_data).map_err(|e| e.to_string())?;

    // Encrypt with the provided password
    let vault = GhostVault::new(&password).map_err(|e| e.to_string())?;
    vault.encrypt(&json).map_err(|e| e.to_string())
}

/// Import connections from encrypted JSON
#[tauri::command]
pub async fn ghost_import_connections(encrypted_data: String, password: String) -> Result<u32, String> {
    let state = get_ghost_state().read().await;

    // Decrypt with the provided password
    let vault = GhostVault::new(&password).map_err(|e| e.to_string())?;
    let json = vault.decrypt(&encrypted_data).map_err(|e| e.to_string())?;

    let export_data: GhostExportData = serde_json::from_str(&json).map_err(|e| e.to_string())?;

    let mut imported_count = 0u32;

    // Import groups first
    for group in export_data.groups {
        let input = GhostGroupInput {
            id: Some(group.id),
            name: group.name,
            parent_id: group.parent_id,
            icon: group.icon,
            color: group.color,
            sort_order: Some(group.sort_order),
        };

        if state.db.save_ghost_connection_group(input).await.is_ok() {
            imported_count += 1;
        }
    }

    // Import connections
    let default_vault = GhostVault::default();
    for conn in export_data.connections {
        let input = GhostConnectionInput {
            id: Some(conn.id),
            name: conn.name,
            host: conn.host,
            port: Some(conn.port),
            username: conn.username,
            auth_type: conn.auth_type,
            password: None,
            private_key_path: conn.private_key_path,
            passphrase: None,
            group_id: conn.group_id,
            jump_host_id: conn.jump_host_id,
            startup_command: conn.startup_command,
            environment_vars: conn
                .environment_vars
                .and_then(|v| serde_json::from_str(&v).ok()),
            color_tag: conn.color_tag,
            notes: conn.notes,
            algorithm_preferences: conn
                .algorithm_preferences
                .and_then(|v| serde_json::from_str(&v).ok()),
            compat_profile: conn.compat_profile,
            legacy_nxos_tagged: conn.legacy_nxos_tagged.map(|v| v != 0),
            allow_legacy_fallback: conn.allow_legacy_fallback.map(|v| v != 0),
            refuse_legacy_crypto: conn.refuse_legacy_crypto.map(|v| v != 0),
        };

        if state.db.save_ghost_connection(input, &default_vault).await.is_ok() {
            imported_count += 1;
        }
    }

    Ok(imported_count)
}
