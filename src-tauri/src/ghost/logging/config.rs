//! GHOST Session Log Configuration
//!
//! Configuration types for session logging including path, naming format, and options.

use chrono::TimeZone;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Log filename format options
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LogNameFormat {
    /// devicename_date_time.log (default)
    /// Example: DEVICENAME_20260202_0906.log
    DeviceDatetime,
    /// date_time_devicename.log
    /// Example: 20260202_0906_DEVICENAME.log
    DatetimeDevice,
    /// Custom format with placeholders: {device}, {date}, {time}, {host}, {user}
    /// Example: "{device}_{date}_{time}" -> ACP-DC-EDGE-PAF1_20260202_0906.log
    Custom(String),
}

impl Default for LogNameFormat {
    fn default() -> Self {
        Self::DeviceDatetime
    }
}

impl LogNameFormat {
    /// Format a log filename based on the configuration
    pub fn format_filename(
        &self,
        device_name: &str,
        host: &str,
        username: &str,
        timestamp: &chrono::DateTime<chrono::Local>,
    ) -> String {
        // Sanitize device name for filesystem (replace invalid chars)
        let safe_device = sanitize_filename(device_name);
        let safe_host = sanitize_filename(host);
        let safe_user = sanitize_filename(username);

        let date = timestamp.format("%Y%m%d").to_string();
        let time = timestamp.format("%H%M").to_string();

        let base_name = match self {
            LogNameFormat::DeviceDatetime => {
                format!("{}_{}_{}", safe_device, date, time)
            }
            LogNameFormat::DatetimeDevice => {
                format!("{}_{}_{}", date, time, safe_device)
            }
            LogNameFormat::Custom(template) => {
                template
                    .replace("{device}", &safe_device)
                    .replace("{date}", &date)
                    .replace("{time}", &time)
                    .replace("{host}", &safe_host)
                    .replace("{user}", &safe_user)
            }
        };

        format!("{}.log", base_name)
    }
}

/// Sanitize a string for use as a filename
fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect()
}

/// Session logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    /// Whether session logging is enabled
    pub enabled: bool,

    /// Directory to save log files
    /// Default: Documents/VERTEX/Ghost/Session Logs/
    pub log_directory: PathBuf,

    /// Log filename format
    pub name_format: LogNameFormat,

    /// Include timestamps in log entries
    pub include_timestamps: bool,

    /// Include ANSI escape codes (terminal formatting) in logs
    pub include_ansi_codes: bool,

    /// Include user input (commands typed) in logs
    pub include_input: bool,

    /// Maximum log file size in MB before rotation (0 = no limit)
    pub max_file_size_mb: u32,

    /// Number of rotated log files to keep (0 = keep all)
    pub max_rotated_files: u32,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            log_directory: Self::default_log_directory(),
            name_format: LogNameFormat::default(),
            include_timestamps: true,
            include_ansi_codes: false,
            include_input: true,
            max_file_size_mb: 0,
            max_rotated_files: 0,
        }
    }
}

impl LogConfig {
    /// Get the default log directory path
    pub fn default_log_directory() -> PathBuf {
        if let Some(docs_dir) = dirs::document_dir() {
            docs_dir.join("VERTEX").join("Ghost").join("Session Logs")
        } else if let Some(home_dir) = dirs::home_dir() {
            home_dir.join("VERTEX").join("Ghost").join("Session Logs")
        } else {
            PathBuf::from("VERTEX/Ghost/Session Logs")
        }
    }

    /// Ensure the log directory exists
    pub fn ensure_directory(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.log_directory)
    }

    /// Generate the full log file path for a session
    pub fn get_log_path(
        &self,
        device_name: &str,
        host: &str,
        username: &str,
    ) -> PathBuf {
        let timestamp = chrono::Local::now();
        let filename = self.name_format.format_filename(device_name, host, username, &timestamp);
        self.log_directory.join(filename)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_format() {
        let format = LogNameFormat::default();
        let timestamp = chrono::Local::now();
        let filename = format.format_filename(
            "firewall1.example.com",
            "192.168.1.1",
            "admin",
            &timestamp,
        );
        assert!(filename.starts_with("firewall1.example.com_"));
        assert!(filename.ends_with(".log"));
    }

    #[test]
    fn test_custom_format() {
        let format = LogNameFormat::Custom("{user}@{device}_{date}".to_string());
        let timestamp = chrono::Local.with_ymd_and_hms(2026, 2, 2, 9, 6, 0).unwrap();
        let filename = format.format_filename(
            "firewall1",
            "192.168.1.1",
            "admin",
            &timestamp,
        );
        assert_eq!(filename, "admin@firewall1_20260202.log");
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test:file"), "test_file");
        assert_eq!(sanitize_filename("path/to\\file"), "path_to_file");
    }
}
