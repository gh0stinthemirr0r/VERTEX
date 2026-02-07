//! EKLIPSE Session Logger Tauri Commands
//!
//! Tauri command handlers for session logging functionality.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::session_logger::{session_logger, SessionLoggerConfig, SessionStats};

/// Session logger settings response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLoggerSettings {
    pub enabled: bool,
    pub log_directory: String,
    pub generate_html: bool,
    pub generate_log: bool,
    pub log_metrics: bool,
    pub log_commands: bool,
    pub log_firewall_logs: bool,
    pub log_console: bool,
    pub max_log_size_mb: u32,
}

impl From<SessionLoggerConfig> for SessionLoggerSettings {
    fn from(config: SessionLoggerConfig) -> Self {
        Self {
            enabled: config.enabled,
            log_directory: config.log_directory.to_string_lossy().to_string(),
            generate_html: config.generate_html,
            generate_log: config.generate_log,
            log_metrics: config.log_metrics,
            log_commands: config.log_commands,
            log_firewall_logs: config.log_firewall_logs,
            log_console: config.log_console,
            max_log_size_mb: config.max_log_size_mb,
        }
    }
}

impl From<SessionLoggerSettings> for SessionLoggerConfig {
    fn from(settings: SessionLoggerSettings) -> Self {
        Self {
            enabled: settings.enabled,
            log_directory: PathBuf::from(settings.log_directory),
            generate_html: settings.generate_html,
            generate_log: settings.generate_log,
            log_metrics: settings.log_metrics,
            log_commands: settings.log_commands,
            log_firewall_logs: settings.log_firewall_logs,
            log_console: settings.log_console,
            max_log_size_mb: settings.max_log_size_mb,
        }
    }
}

/// Session start request
#[derive(Debug, Clone, Deserialize)]
pub struct StartSessionRequest {
    pub device_id: String,
    pub hostname: String,
    pub ip_address: String,
    pub scenario: String,
    pub panos_version: Option<String>,
    pub model: Option<String>,
}

/// Session end response
#[derive(Debug, Clone, Serialize)]
pub struct EndSessionResponse {
    pub success: bool,
    pub log_path: Option<String>,
    pub html_path: Option<String>,
    pub error: Option<String>,
}

/// Get session logger settings
#[tauri::command]
pub async fn eklipse_get_session_logger_settings() -> Result<SessionLoggerSettings, String> {
    let config = session_logger().get_config().await;
    let mut settings = SessionLoggerSettings::from(config);

    // Ensure log_directory has a valid default if empty
    if settings.log_directory.is_empty() {
        settings.log_directory = SessionLoggerConfig::default_log_directory()
            .to_string_lossy()
            .to_string();
    }

    Ok(settings)
}

/// Save session logger settings
#[tauri::command]
pub async fn eklipse_save_session_logger_settings(
    settings: SessionLoggerSettings,
) -> Result<(), String> {
    session_logger().set_config(settings.into()).await;
    Ok(())
}

/// Get default log directory
#[tauri::command]
pub async fn eklipse_get_default_session_log_directory() -> Result<String, String> {
    Ok(SessionLoggerConfig::default_log_directory()
        .to_string_lossy()
        .to_string())
}

/// Start a session log
#[tauri::command]
pub async fn eklipse_start_session_log(request: StartSessionRequest) -> Result<String, String> {
    session_logger()
        .start_session(
            &request.device_id,
            &request.hostname,
            &request.ip_address,
            &request.scenario,
            request.panos_version,
            request.model,
        )
        .await
}

/// End a session log and generate reports
#[tauri::command]
pub async fn eklipse_end_session_log(device_id: String) -> Result<EndSessionResponse, String> {
    match session_logger().end_session(&device_id).await {
        Ok((log_path, html_path)) => Ok(EndSessionResponse {
            success: true,
            log_path: Some(log_path.to_string_lossy().to_string()),
            html_path: Some(html_path.to_string_lossy().to_string()),
            error: None,
        }),
        Err(e) => Ok(EndSessionResponse {
            success: false,
            log_path: None,
            html_path: None,
            error: Some(e),
        }),
    }
}

/// Check if a session is active
#[tauri::command]
pub async fn eklipse_is_session_logging(device_id: String) -> Result<bool, String> {
    Ok(session_logger().is_session_active(&device_id).await)
}

/// Get session stats
#[tauri::command]
pub async fn eklipse_get_session_log_stats(device_id: String) -> Result<Option<SessionStats>, String> {
    Ok(session_logger().get_session_stats(&device_id).await)
}

/// Get list of active logging sessions
#[tauri::command]
pub async fn eklipse_get_active_log_sessions() -> Result<Vec<String>, String> {
    Ok(session_logger().get_active_sessions().await)
}

/// Open the session logs directory
#[tauri::command]
pub async fn eklipse_open_session_logs_directory() -> Result<(), String> {
    let config = session_logger().get_config().await;
    let path = config.log_directory;

    // Ensure directory exists
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;

    // Open in file explorer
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
pub fn get_session_logger_handlers() -> Vec<&'static str> {
    vec![
        "eklipse_get_session_logger_settings",
        "eklipse_save_session_logger_settings",
        "eklipse_get_default_session_log_directory",
        "eklipse_start_session_log",
        "eklipse_end_session_log",
        "eklipse_is_session_logging",
        "eklipse_get_session_log_stats",
        "eklipse_get_active_log_sessions",
        "eklipse_open_session_logs_directory",
    ]
}
