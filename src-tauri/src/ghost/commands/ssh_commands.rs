//! GHOST SSH Commands
//!
//! Tauri commands for SSH session management.

use crate::ghost::crypto::GhostVault;
use crate::ghost::get_ghost_state;
use crate::ghost::logging::{LogConfig, SessionLogger};
use crate::ghost::ssh::{AuthMethod, CompatProfile, CompatSettings, SshConnectionConfig};
use super::settings_commands::ghost_get_app_settings;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{Emitter, AppHandle};
use tokio::sync::RwLock;

/// Active session info for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostSessionInfo {
    pub id: String,
    pub connection_id: String,
    pub connection_name: String,
    pub host: String,
    pub connected_at: String,
    pub is_connected: bool,
    pub log_path: Option<String>,
}

/// Session tracking data
struct SessionTrackingInfo {
    connection_id: String,
    connection_name: String,
    logger: Arc<SessionLogger>,
}

/// Session tracking (session_id -> tracking info)
static GHOST_SESSION_MAP: once_cell::sync::Lazy<Arc<RwLock<HashMap<String, SessionTrackingInfo>>>> =
    once_cell::sync::Lazy::new(|| Arc::new(RwLock::new(HashMap::new())));

/// Connect to SSH server
#[tauri::command]
pub async fn ghost_connect_ssh(
    app: AppHandle,
    connection_id: String,
) -> Result<String, String> {
    let state = get_ghost_state().read().await;
    let vault = GhostVault::default();

    // Get connection details
    let connection = state
        .db
        .get_ghost_connection(&connection_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Connection not found".to_string())?;

    // Build SSH config
    let auth = match connection.auth_type.as_str() {
        "password" => {
            let password = connection
                .encrypted_password
                .as_ref()
                .map(|p| vault.decrypt(p))
                .transpose()
                .map_err(|e| e.to_string())?
                .unwrap_or_default();
            AuthMethod::Password(password)
        }
        "key" => {
            let passphrase = connection
                .passphrase_encrypted
                .as_ref()
                .map(|p| vault.decrypt(p))
                .transpose()
                .map_err(|e| e.to_string())?;
            AuthMethod::PublicKey {
                private_key_path: connection
                    .private_key_path
                    .ok_or_else(|| "No private key path specified".to_string())?,
                passphrase,
            }
        }
        "agent" => AuthMethod::Agent,
        _ => return Err("Invalid auth type".to_string()),
    };

    // Parse algorithm preferences
    let algorithm_preferences = connection
        .algorithm_preferences
        .as_ref()
        .and_then(|p| serde_json::from_str(p).ok())
        .unwrap_or_default();

    // Parse environment variables
    let environment_vars = connection
        .environment_vars
        .as_ref()
        .and_then(|v| serde_json::from_str(v).ok())
        .unwrap_or_default();

    // Parse compat settings from database
    let compat_profile = connection
        .compat_profile
        .as_ref()
        .map(|s| match s.as_str() {
            "modern_strict" => CompatProfile::ModernStrict,
            "mixed" => CompatProfile::Mixed,
            "legacy_nxos_rsa_sha1" => CompatProfile::LegacyNxosRsaSha1,
            _ => CompatProfile::ModernStrict,
        })
        .unwrap_or(CompatProfile::ModernStrict);

    let compat_settings = CompatSettings {
        preferred_profile: compat_profile,
        legacy_nxos_tagged: connection.legacy_nxos_tagged.map(|v| v != 0).unwrap_or(false),
        allow_legacy_fallback: connection.allow_legacy_fallback.map(|v| v != 0).unwrap_or(false),
        refuse_legacy_crypto: connection.refuse_legacy_crypto.map(|v| v != 0).unwrap_or(false),
        max_retries: 3,
    };

    tracing::info!(
        "GHOST connection {} compat settings: profile={:?}, legacy_tagged={}, allow_fallback={}, refuse_legacy={}",
        connection.name,
        compat_settings.preferred_profile,
        compat_settings.legacy_nxos_tagged,
        compat_settings.allow_legacy_fallback,
        compat_settings.refuse_legacy_crypto
    );

    let config = SshConnectionConfig {
        host: connection.host.clone(),
        port: connection.port as u16,
        username: connection.username.clone(),
        auth,
        jump_host: None,
        startup_command: connection.startup_command.clone(),
        environment_vars,
        algorithm_preferences,
        connection_timeout_secs: 30,
        keepalive_interval_secs: 60,
        compat_settings,
    };

    // Get logging settings and create session logger
    let log_settings = ghost_get_app_settings().await.map(|s| s.logging).unwrap_or_default();
    let log_config: LogConfig = log_settings.into();

    // Generate a preliminary session ID for the logger
    let preliminary_session_id = uuid::Uuid::new_v4().to_string();

    let logger = if log_config.enabled {
        match SessionLogger::new(
            preliminary_session_id.clone(),
            connection.name.clone(),
            &connection.host,
            &connection.username,
            log_config,
        ) {
            Ok(logger) => Arc::new(logger),
            Err(e) => {
                tracing::warn!("Failed to create session logger: {}, logging disabled for this session", e);
                Arc::new(SessionLogger::disabled(preliminary_session_id.clone(), connection.name.clone()))
            }
        }
    } else {
        Arc::new(SessionLogger::disabled(preliminary_session_id.clone(), connection.name.clone()))
    };

    // Create output handler with logger
    let app_clone = app.clone();
    let conn_id_for_output = connection_id.clone();
    let logger_for_output = logger.clone();
    let on_output: Box<dyn Fn(String) + Send + Sync> = Box::new(move |data: String| {
        let _ = app_clone.emit("ghost-ssh-output", (&conn_id_for_output, &data));
        // Write to session log
        let logger = logger_for_output.clone();
        let data_clone = data.clone();
        tokio::spawn(async move {
            if let Err(e) = logger.write_output(&data_clone).await {
                tracing::warn!("Failed to write to session log: {}", e);
            }
        });
    });

    // Create disconnect handler
    let conn_id_clone = connection_id.clone();
    let app_clone2 = app.clone();
    let session_map_clone = GHOST_SESSION_MAP.clone();
    let logger_for_disconnect = logger.clone();
    let on_disconnect: Box<dyn Fn(String) + Send + Sync> = Box::new(move |session_id: String| {
        let app = app_clone2.clone();
        let session_map = session_map_clone.clone();
        let conn_id = conn_id_clone.clone();
        let logger = logger_for_disconnect.clone();
        tokio::spawn(async move {
            // Close the logger
            if let Err(e) = logger.close().await {
                tracing::warn!("Failed to close session log: {}", e);
            }
            let _ = app.emit("ghost-ssh-disconnected", (&conn_id, &session_id));
            session_map.write().await.remove(&session_id);
        });
    });

    // Connect
    let session_id = state
        .ssh_manager
        .create_session(config, on_output, on_disconnect)
        .await
        .map_err(|e| e.to_string())?;

    // Track session with logger
    GHOST_SESSION_MAP
        .write()
        .await
        .insert(session_id.clone(), SessionTrackingInfo {
            connection_id: connection_id.clone(),
            connection_name: connection.name.clone(),
            logger: logger.clone(),
        });

    // Update connection stats
    let _ = state.db.update_ghost_connection_stats(&connection_id).await;

    // Record history
    let _ = state.db.record_ghost_connection_start(&connection_id).await;

    tracing::info!(
        "GHOST SSH session {} connected to {}",
        session_id,
        connection.host
    );

    Ok(session_id)
}

/// Disconnect SSH session
#[tauri::command]
pub async fn ghost_disconnect_ssh(session_id: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    state
        .ssh_manager
        .remove_session(&session_id)
        .await
        .map_err(|e| e.to_string())?;

    GHOST_SESSION_MAP.write().await.remove(&session_id);

    tracing::info!("GHOST SSH session {} disconnected", session_id);
    Ok(())
}

/// Send input to SSH session
#[tauri::command]
pub async fn ghost_send_input(session_id: String, data: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .ssh_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.send_input(&data).await.map_err(|e| e.to_string())
}

/// Resize terminal
#[tauri::command]
pub async fn ghost_resize_terminal(session_id: String, cols: u32, rows: u32) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .ssh_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.resize(cols, rows).await.map_err(|e| e.to_string())
}

/// Get all active sessions
#[tauri::command]
pub async fn ghost_get_active_sessions() -> Result<Vec<GhostSessionInfo>, String> {
    let state = get_ghost_state().read().await;
    let session_ids = state.ssh_manager.get_active_session_ids().await;

    let session_map = GHOST_SESSION_MAP.read().await;

    let mut sessions = Vec::new();

    for session_id in session_ids {
        if let Some(session) = state.ssh_manager.get_session(&session_id).await {
            if let Some(tracking_info) = session_map.get(&session_id) {
                let log_path = {
                    let path = tracking_info.logger.log_path();
                    if path.as_os_str().is_empty() {
                        None
                    } else {
                        Some(path.to_string_lossy().to_string())
                    }
                };

                sessions.push(GhostSessionInfo {
                    id: session_id,
                    connection_id: tracking_info.connection_id.clone(),
                    connection_name: tracking_info.connection_name.clone(),
                    host: String::new(),
                    connected_at: chrono::Utc::now().to_rfc3339(),
                    is_connected: session.is_connected().await,
                    log_path,
                });
            }
        }
    }

    Ok(sessions)
}

/// Direct SSH connection input (for quick connect without saving)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectSshConnectInput {
    pub host: String,
    pub port: Option<u16>,
    pub username: String,
    pub auth_type: String,
    pub password: Option<String>,
    pub private_key_path: Option<String>,
    pub passphrase: Option<String>,
    pub compat_profile: Option<String>,
}

/// Connect to SSH server directly (without saving connection)
#[tauri::command]
pub async fn ghost_connect_ssh_direct(
    app: AppHandle,
    input: DirectSshConnectInput,
) -> Result<String, String> {
    let state = get_ghost_state().read().await;

    // Build auth method
    let auth = match input.auth_type.as_str() {
        "password" => AuthMethod::Password(input.password.unwrap_or_default()),
        "publickey" | "key" => AuthMethod::PublicKey {
            private_key_path: input
                .private_key_path
                .ok_or_else(|| "No private key path specified".to_string())?,
            passphrase: input.passphrase,
        },
        "agent" => AuthMethod::Agent,
        _ => return Err("Invalid auth type".to_string()),
    };

    // Parse compat profile
    let compat_profile = input
        .compat_profile
        .as_ref()
        .map(|s| match s.as_str() {
            "modern" | "modern_strict" => CompatProfile::ModernStrict,
            "mixed" => CompatProfile::Mixed,
            "legacy" | "legacy_nxos_rsa_sha1" => CompatProfile::LegacyNxosRsaSha1,
            _ => CompatProfile::ModernStrict,
        })
        .unwrap_or(CompatProfile::ModernStrict);

    let compat_settings = CompatSettings {
        preferred_profile: compat_profile,
        legacy_nxos_tagged: false,
        allow_legacy_fallback: matches!(compat_profile, CompatProfile::Mixed | CompatProfile::LegacyNxosRsaSha1),
        refuse_legacy_crypto: matches!(compat_profile, CompatProfile::ModernStrict),
        max_retries: 3,
    };

    let host_for_display = input.host.clone();
    let host_for_logger = input.host.clone();
    let username_for_logger = input.username.clone();
    let session_name = format!("{}@{}", input.username, input.host);

    let config = SshConnectionConfig {
        host: input.host,
        port: input.port.unwrap_or(22),
        username: input.username,
        auth,
        jump_host: None,
        startup_command: None,
        environment_vars: Vec::new(),
        algorithm_preferences: Default::default(),
        connection_timeout_secs: 30,
        keepalive_interval_secs: 60,
        compat_settings,
    };

    // Get logging settings and create session logger
    let log_settings = ghost_get_app_settings().await.map(|s| s.logging).unwrap_or_default();
    let log_config: LogConfig = log_settings.into();

    // Generate a preliminary session ID for the logger
    let preliminary_session_id = uuid::Uuid::new_v4().to_string();

    let logger = if log_config.enabled {
        match SessionLogger::new(
            preliminary_session_id.clone(),
            session_name.clone(),
            &host_for_logger,
            &username_for_logger,
            log_config,
        ) {
            Ok(logger) => Arc::new(logger),
            Err(e) => {
                tracing::warn!("Failed to create session logger: {}, logging disabled for this session", e);
                Arc::new(SessionLogger::disabled(preliminary_session_id.clone(), session_name.clone()))
            }
        }
    } else {
        Arc::new(SessionLogger::disabled(preliminary_session_id.clone(), session_name.clone()))
    };

    // Create output handler with logger
    let session_name_clone = session_name.clone();
    let app_clone = app.clone();
    let logger_for_output = logger.clone();
    let on_output: Box<dyn Fn(String) + Send + Sync> = Box::new(move |data: String| {
        let _ = app_clone.emit("ghost-ssh-output", (&session_name_clone, &data));
        // Write to session log
        let logger = logger_for_output.clone();
        let data_clone = data.clone();
        tokio::spawn(async move {
            if let Err(e) = logger.write_output(&data_clone).await {
                tracing::warn!("Failed to write to session log: {}", e);
            }
        });
    });

    // Create disconnect handler
    let session_name_clone2 = session_name.clone();
    let app_clone2 = app.clone();
    let session_map_clone = GHOST_SESSION_MAP.clone();
    let logger_for_disconnect = logger.clone();
    let on_disconnect: Box<dyn Fn(String) + Send + Sync> = Box::new(move |session_id: String| {
        let app = app_clone2.clone();
        let session_map = session_map_clone.clone();
        let name = session_name_clone2.clone();
        let logger = logger_for_disconnect.clone();
        tokio::spawn(async move {
            // Close the logger
            if let Err(e) = logger.close().await {
                tracing::warn!("Failed to close session log: {}", e);
            }
            let _ = app.emit("ghost-ssh-disconnected", (&name, &session_id));
            session_map.write().await.remove(&session_id);
        });
    });

    // Connect
    let session_id = state
        .ssh_manager
        .create_session(config, on_output, on_disconnect)
        .await
        .map_err(|e| e.to_string())?;

    // Track session with logger (use session_id as connection_id for direct connections)
    GHOST_SESSION_MAP
        .write()
        .await
        .insert(session_id.clone(), SessionTrackingInfo {
            connection_id: session_id.clone(),
            connection_name: session_name.clone(),
            logger: logger.clone(),
        });

    tracing::info!(
        "GHOST SSH direct session {} connected to {}",
        session_id,
        host_for_display
    );

    Ok(session_id)
}

/// Get the log file path for a session
#[tauri::command]
pub async fn ghost_get_session_log_path(session_id: String) -> Result<Option<String>, String> {
    let session_map = GHOST_SESSION_MAP.read().await;

    if let Some(tracking_info) = session_map.get(&session_id) {
        let path = tracking_info.logger.log_path();
        if path.as_os_str().is_empty() {
            Ok(None)
        } else {
            Ok(Some(path.to_string_lossy().to_string()))
        }
    } else {
        Ok(None)
    }
}

/// Write user input to the session log (for logging typed commands)
#[tauri::command]
pub async fn ghost_log_input(session_id: String, input: String) -> Result<(), String> {
    let session_map = GHOST_SESSION_MAP.read().await;

    if let Some(tracking_info) = session_map.get(&session_id) {
        tracking_info
            .logger
            .write_input(&input)
            .await
            .map_err(|e| e.to_string())
    } else {
        Ok(()) // Silently succeed if session not found
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// FOCUS SESSION COMMANDS (for OMNIS integration)
// ═══════════════════════════════════════════════════════════════════════════

use crate::ghost::ssh::{
    set_focused_session, clear_focused_session, get_focused_session_info,
    is_session_focused, set_omnis_active, FocusedSessionInfo,
};

/// Focus a session for OMNIS to use
#[tauri::command]
pub async fn ghost_focus_session(session_id: String) -> Result<FocusedSessionInfo, String> {
    let state = get_ghost_state().read().await;

    // Verify session exists
    let _session = state
        .ssh_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    // Get session name from tracking
    let session_map = GHOST_SESSION_MAP.read().await;
    let name = session_map
        .get(&session_id)
        .map(|info| info.connection_name.clone())
        .unwrap_or_else(|| session_id.clone());
    drop(session_map);

    // Set as focused
    set_focused_session(&session_id, &name);

    tracing::info!("GHOST SSH session {} focused for OMNIS: {}", session_id, name);

    get_focused_session_info()
        .ok_or_else(|| "Failed to get focused session info".to_string())
}

/// Unfocus the current session
#[tauri::command]
pub async fn ghost_unfocus_session() -> Result<(), String> {
    clear_focused_session();
    tracing::info!("GHOST SSH focused session cleared");
    Ok(())
}

/// Get the currently focused session info
#[tauri::command]
pub async fn ghost_get_focused_session() -> Result<Option<FocusedSessionInfo>, String> {
    Ok(get_focused_session_info())
}

/// Check if a specific session is focused
#[tauri::command]
pub async fn ghost_is_session_focused(session_id: String) -> Result<bool, String> {
    Ok(is_session_focused(&session_id))
}

/// Execute a command through the focused session (for OMNIS)
#[tauri::command]
pub async fn ghost_execute_on_focused(command: String) -> Result<String, String> {
    let focused = get_focused_session_info()
        .ok_or_else(|| "No focused session. Focus a GHOST SSH session first.".to_string())?;

    let state = get_ghost_state().read().await;

    let session = state
        .ssh_manager
        .get_session(&focused.session_id)
        .await
        .ok_or_else(|| "Focused session no longer exists".to_string())?;

    // Mark OMNIS as active
    set_omnis_active(true);

    // Execute command
    let result = session
        .execute_command(&command)
        .await
        .map_err(|e| e.to_string());

    // Mark OMNIS as inactive
    set_omnis_active(false);

    result
}
