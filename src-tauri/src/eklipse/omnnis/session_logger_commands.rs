//! OMNNIS Session Logger Tauri Commands
//!
//! Tauri command handlers for OMNNIS session logging functionality.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::session_logger::{omnnis_session_logger, OmnnisLoggerConfig, OmnnisSessionStats};

/// Session logger settings response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisLoggerSettings {
    pub enabled: bool,
    pub log_directory: String,
    pub generate_html: bool,
    pub generate_log: bool,
    pub log_metrics: bool,
    pub log_commands: bool,
    pub log_warnings: bool,
    pub log_console: bool,
    pub log_baseline: bool,
    pub log_patterns: bool,
    pub max_log_size_mb: u32,
}

impl From<OmnnisLoggerConfig> for OmnnisLoggerSettings {
    fn from(config: OmnnisLoggerConfig) -> Self {
        Self {
            enabled: config.enabled,
            log_directory: config.log_directory.to_string_lossy().to_string(),
            generate_html: config.generate_html,
            generate_log: config.generate_log,
            log_metrics: config.log_metrics,
            log_commands: config.log_commands,
            log_warnings: config.log_warnings,
            log_console: config.log_console,
            log_baseline: config.log_baseline,
            log_patterns: config.log_patterns,
            max_log_size_mb: config.max_log_size_mb,
        }
    }
}

impl From<OmnnisLoggerSettings> for OmnnisLoggerConfig {
    fn from(settings: OmnnisLoggerSettings) -> Self {
        Self {
            enabled: settings.enabled,
            log_directory: PathBuf::from(settings.log_directory),
            generate_html: settings.generate_html,
            generate_log: settings.generate_log,
            log_metrics: settings.log_metrics,
            log_commands: settings.log_commands,
            log_warnings: settings.log_warnings,
            log_console: settings.log_console,
            log_baseline: settings.log_baseline,
            log_patterns: settings.log_patterns,
            max_log_size_mb: settings.max_log_size_mb,
        }
    }
}

/// Session start request
#[derive(Debug, Clone, Deserialize)]
pub struct OmnnisStartSessionRequest {
    pub session_id: String,
    pub firewall_host: String,
    pub display_name: String,
    pub scenario: String,
    pub panos_version: Option<String>,
    pub model: Option<String>,
}

/// Session end response
#[derive(Debug, Clone, Serialize)]
pub struct OmnnisEndSessionResponse {
    pub success: bool,
    pub log_path: Option<String>,
    pub html_path: Option<String>,
    pub error: Option<String>,
}

/// Get session logger settings
#[tauri::command]
pub async fn omnnis_get_session_logger_settings() -> Result<OmnnisLoggerSettings, String> {
    let config = omnnis_session_logger().get_config().await;
    let mut settings = OmnnisLoggerSettings::from(config);

    // Ensure log_directory has a valid default if empty
    if settings.log_directory.is_empty() {
        settings.log_directory = OmnnisLoggerConfig::default_log_directory()
            .to_string_lossy()
            .to_string();
    }

    Ok(settings)
}

/// Save session logger settings
#[tauri::command]
pub async fn omnnis_save_session_logger_settings(
    settings: OmnnisLoggerSettings,
) -> Result<(), String> {
    omnnis_session_logger().set_config(settings.into()).await;
    Ok(())
}

/// Get default log directory
#[tauri::command]
pub async fn omnnis_get_default_session_log_directory() -> Result<String, String> {
    Ok(OmnnisLoggerConfig::default_log_directory()
        .to_string_lossy()
        .to_string())
}

/// Start a session log
#[tauri::command]
pub async fn omnnis_start_session_log(
    request: OmnnisStartSessionRequest,
) -> Result<String, String> {
    omnnis_session_logger()
        .start_session(
            &request.session_id,
            &request.firewall_host,
            &request.display_name,
            &request.scenario,
            request.panos_version,
            request.model,
        )
        .await
}

/// End a session log
#[tauri::command]
pub async fn omnnis_end_session_log(session_id: String) -> Result<OmnnisEndSessionResponse, String> {
    match omnnis_session_logger().end_session(&session_id).await {
        Ok((log_path, html_path)) => Ok(OmnnisEndSessionResponse {
            success: true,
            log_path: Some(log_path.to_string_lossy().to_string()),
            html_path: Some(html_path.to_string_lossy().to_string()),
            error: None,
        }),
        Err(e) => Ok(OmnnisEndSessionResponse {
            success: false,
            log_path: None,
            html_path: None,
            error: Some(e),
        }),
    }
}

/// Check if a session is being logged
#[tauri::command]
pub async fn omnnis_is_session_logging(session_id: String) -> Result<bool, String> {
    Ok(omnnis_session_logger().is_logging(&session_id).await)
}

/// Get session log statistics
#[tauri::command]
pub async fn omnnis_get_session_log_stats(session_id: String) -> Result<Option<OmnnisSessionStats>, String> {
    Ok(omnnis_session_logger().get_stats(&session_id).await)
}

/// Get list of active log sessions
#[tauri::command]
pub async fn omnnis_get_active_log_sessions() -> Result<Vec<String>, String> {
    Ok(omnnis_session_logger().get_active_sessions().await)
}

/// Open the session logs directory in file explorer
#[tauri::command]
pub async fn omnnis_open_session_logs_directory() -> Result<(), String> {
    let config = omnnis_session_logger().get_config().await;
    let path = if config.log_directory.to_string_lossy().is_empty() {
        OmnnisLoggerConfig::default_log_directory()
    } else {
        config.log_directory
    };

    // Ensure directory exists
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Get all session logger command handlers for registration
pub fn get_omnnis_session_logger_handlers() -> Vec<&'static str> {
    vec![
        "omnnis_get_session_logger_settings",
        "omnnis_save_session_logger_settings",
        "omnnis_get_default_session_log_directory",
        "omnnis_start_session_log",
        "omnnis_end_session_log",
        "omnnis_is_session_logging",
        "omnnis_get_session_log_stats",
        "omnnis_get_active_log_sessions",
        "omnnis_open_session_logs_directory",
    ]
}
