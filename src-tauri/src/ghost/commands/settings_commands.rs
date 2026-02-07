//! GHOST Settings Commands
//!
//! Tauri commands for SSH key management, snippets, and app settings.

use crate::ghost::db::{GhostSnippet, GhostSnippetInput};
use crate::ghost::get_ghost_state;
use crate::ghost::logging::{LogConfig, LogNameFormat};
use crate::ghost::ssh::{KeyManager, KeyType, SshKeyInfo, AlgorithmPreferences};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Session logging settings (serializable for frontend)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostLogSettings {
    pub enabled: bool,
    pub log_directory: String,
    pub name_format: String, // "device_datetime", "datetime_device", or custom template
    pub include_timestamps: bool,
    pub include_ansi_codes: bool,
    pub include_input: bool,
    pub max_file_size_mb: u32,
    pub max_rotated_files: u32,
}

impl Default for GhostLogSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            log_directory: LogConfig::default_log_directory()
                .to_string_lossy()
                .to_string(),
            name_format: "device_datetime".to_string(),
            include_timestamps: true,
            include_ansi_codes: false,
            include_input: true,
            max_file_size_mb: 0,
            max_rotated_files: 0,
        }
    }
}

impl From<GhostLogSettings> for LogConfig {
    fn from(settings: GhostLogSettings) -> Self {
        let name_format = match settings.name_format.as_str() {
            "device_datetime" => LogNameFormat::DeviceDatetime,
            "datetime_device" => LogNameFormat::DatetimeDevice,
            template => LogNameFormat::Custom(template.to_string()),
        };

        LogConfig {
            enabled: settings.enabled,
            log_directory: PathBuf::from(settings.log_directory),
            name_format,
            include_timestamps: settings.include_timestamps,
            include_ansi_codes: settings.include_ansi_codes,
            include_input: settings.include_input,
            max_file_size_mb: settings.max_file_size_mb,
            max_rotated_files: settings.max_rotated_files,
        }
    }
}

impl From<LogConfig> for GhostLogSettings {
    fn from(config: LogConfig) -> Self {
        let name_format = match config.name_format {
            LogNameFormat::DeviceDatetime => "device_datetime".to_string(),
            LogNameFormat::DatetimeDevice => "datetime_device".to_string(),
            LogNameFormat::Custom(template) => template,
        };

        GhostLogSettings {
            enabled: config.enabled,
            log_directory: config.log_directory.to_string_lossy().to_string(),
            name_format,
            include_timestamps: config.include_timestamps,
            include_ansi_codes: config.include_ansi_codes,
            include_input: config.include_input,
            max_file_size_mb: config.max_file_size_mb,
            max_rotated_files: config.max_rotated_files,
        }
    }
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostAppSettings {
    pub theme: String,
    pub font_size: u32,
    pub font_family: String,
    pub cursor_style: String,
    pub cursor_blink: bool,
    pub enable_crt: bool,
    pub enable_scanlines: bool,
    pub default_shell: Option<String>,
    pub default_algorithms: Option<AlgorithmPreferences>,
    #[serde(default)]
    pub logging: GhostLogSettings,
}

impl Default for GhostAppSettings {
    fn default() -> Self {
        Self {
            theme: "cyberpunk".to_string(),
            font_size: 14,
            font_family: "JetBrains Mono".to_string(),
            cursor_style: "block".to_string(),
            cursor_blink: true,
            enable_crt: false,
            enable_scanlines: false,
            default_shell: None,
            default_algorithms: Some(AlgorithmPreferences::default()),
            logging: GhostLogSettings::default(),
        }
    }
}

// SSH Key Commands

/// Get all SSH keys
#[tauri::command]
pub async fn ghost_get_ssh_keys() -> Result<Vec<SshKeyInfo>, String> {
    let keys_dir = KeyManager::default_keys_dir()
        .ok_or_else(|| "Could not find SSH keys directory".to_string())?;

    KeyManager::list_keys(&keys_dir).map_err(|e| e.to_string())
}

/// Generate a new SSH key
#[tauri::command]
pub async fn ghost_generate_ssh_key(
    name: String,
    key_type: String,
    passphrase: Option<String>,
) -> Result<SshKeyInfo, String> {
    let key_type = match key_type.to_lowercase().as_str() {
        "ed25519" => KeyType::Ed25519,
        "rsa2048" | "rsa-2048" => KeyType::Rsa2048,
        "rsa4096" | "rsa-4096" => KeyType::Rsa4096,
        "ecdsa256" | "ecdsa-256" => KeyType::Ecdsa256,
        "ecdsa384" | "ecdsa-384" => KeyType::Ecdsa384,
        "ecdsa521" | "ecdsa-521" => KeyType::Ecdsa521,
        _ => return Err("Invalid key type".to_string()),
    };

    let keys_dir = KeyManager::default_keys_dir()
        .ok_or_else(|| "Could not find SSH keys directory".to_string())?;

    // Ensure directory exists
    std::fs::create_dir_all(&keys_dir).map_err(|e| e.to_string())?;

    let key_path = keys_dir.join(&name);

    KeyManager::generate_key(key_type, passphrase.as_deref(), &key_path)
        .map_err(|e| e.to_string())
}

/// Import an existing SSH key
#[tauri::command]
pub async fn ghost_import_ssh_key(
    path: String,
    passphrase: Option<String>,
) -> Result<SshKeyInfo, String> {
    let path = PathBuf::from(path);
    KeyManager::load_key(&path, passphrase.as_deref()).map_err(|e| e.to_string())
}

/// Delete an SSH key
#[tauri::command]
pub async fn ghost_delete_ssh_key(private_key_path: String) -> Result<(), String> {
    let path = PathBuf::from(&private_key_path);

    // Delete private key
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }

    // Delete public key
    let pub_path = path.with_extension("pub");
    if pub_path.exists() {
        std::fs::remove_file(&pub_path).map_err(|e| e.to_string())?;
    }

    Ok(())
}

// Snippet Commands

/// Get all snippets
#[tauri::command]
pub async fn ghost_get_snippets() -> Result<Vec<GhostSnippet>, String> {
    if !crate::ghost::is_ghost_initialized() {
        return Ok(vec![]);
    }
    let state = get_ghost_state().read().await;
    state.db.get_ghost_snippets().await.map_err(|e| e.to_string())
}

/// Save a snippet
#[tauri::command]
pub async fn ghost_save_snippet(snippet: GhostSnippetInput) -> Result<GhostSnippet, String> {
    if !crate::ghost::is_ghost_initialized() {
        return Err("Ghost is not initialized yet".to_string());
    }
    let state = get_ghost_state().read().await;
    state
        .db
        .save_ghost_snippet(snippet)
        .await
        .map_err(|e| e.to_string())
}

/// Delete a snippet
#[tauri::command]
pub async fn ghost_delete_snippet(id: String) -> Result<(), String> {
    if !crate::ghost::is_ghost_initialized() {
        return Err("Ghost is not initialized yet".to_string());
    }
    let state = get_ghost_state().read().await;
    state.db.delete_ghost_snippet(&id).await.map_err(|e| e.to_string())
}

// App Settings Commands

/// Get application settings
#[tauri::command]
pub async fn ghost_get_app_settings() -> Result<GhostAppSettings, String> {
    // Check if Ghost is initialized before accessing state
    if !crate::ghost::is_ghost_initialized() {
        // Return default settings if Ghost isn't initialized yet
        return Ok(GhostAppSettings::default());
    }

    let state = get_ghost_state().read().await;

    let result = sqlx::query_scalar::<_, String>("SELECT value FROM ghost_app_settings WHERE key = 'settings'")
        .fetch_optional(state.db.pool())
        .await
        .map_err(|e| e.to_string())?;

    match result {
        Some(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
        None => Ok(GhostAppSettings::default()),
    }
}

/// Save application settings
#[tauri::command]
pub async fn ghost_save_app_settings(settings: GhostAppSettings) -> Result<(), String> {
    // Check if Ghost is initialized before accessing state
    if !crate::ghost::is_ghost_initialized() {
        return Err("Ghost is not initialized yet".to_string());
    }

    let state = get_ghost_state().read().await;
    let json = serde_json::to_string(&settings).map_err(|e| e.to_string())?;

    sqlx::query(
        r#"
        INSERT INTO ghost_app_settings (key, value)
        VALUES ('settings', ?)
        ON CONFLICT(key) DO UPDATE SET value = excluded.value
        "#,
    )
    .bind(&json)
    .execute(state.db.pool())
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

/// Initialize GHOST module
#[tauri::command]
pub async fn ghost_initialize(app: tauri::AppHandle) -> Result<(), String> {
    if crate::ghost::is_ghost_initialized() {
        return Ok(());
    }

    crate::ghost::initialize_ghost(&app).await
}

/// Check if GHOST is initialized
#[tauri::command]
pub async fn ghost_is_initialized() -> Result<bool, String> {
    Ok(crate::ghost::is_ghost_initialized())
}

// Session Logging Commands

/// Get session logging settings
#[tauri::command]
pub async fn ghost_get_log_settings() -> Result<GhostLogSettings, String> {
    let settings = ghost_get_app_settings().await?;
    let mut logging = settings.logging;

    // Ensure log_directory has a valid default if empty
    if logging.log_directory.is_empty() {
        logging.log_directory = LogConfig::default_log_directory()
            .to_string_lossy()
            .to_string();
    }

    Ok(logging)
}

/// Save session logging settings
#[tauri::command]
pub async fn ghost_save_log_settings(settings: GhostLogSettings) -> Result<(), String> {
    let mut app_settings = ghost_get_app_settings().await?;
    app_settings.logging = settings;
    ghost_save_app_settings(app_settings).await
}

/// Get the default log directory path
#[tauri::command]
pub async fn ghost_get_default_log_directory() -> Result<String, String> {
    Ok(LogConfig::default_log_directory()
        .to_string_lossy()
        .to_string())
}

/// Open the log directory in file explorer
#[tauri::command]
pub async fn ghost_open_log_directory() -> Result<(), String> {
    let settings = ghost_get_app_settings().await?;
    let log_dir = PathBuf::from(&settings.logging.log_directory);

    // Ensure directory exists
    std::fs::create_dir_all(&log_dir).map_err(|e| e.to_string())?;

    // Open in file explorer
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&log_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&log_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&log_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}
