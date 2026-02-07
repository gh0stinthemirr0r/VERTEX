// GHOSTXFER - Configuration Management Module
// Provides user-configurable settings with persistence

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

lazy_static::lazy_static! {
    static ref APP_CONFIG: Mutex<Option<AppConfig>> = Mutex::new(None);
}

/// Application-wide configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Version for migration support
    pub version: u32,

    /// Connection settings
    pub connection: ConnectionConfig,

    /// Transfer settings
    pub transfer: TransferConfig,

    /// Sync/Compare settings
    pub sync: SyncConfig,

    /// UI preferences
    pub ui: UiConfig,

    /// Logging settings
    pub logging: LogConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    /// SSH connection timeout in seconds (default: 10)
    pub ssh_connect_timeout_secs: u64,

    /// TCP read/write timeout in seconds (default: 30)
    pub tcp_timeout_secs: u64,

    /// Number of connection retry attempts (default: 3)
    pub max_retries: u32,

    /// Delay between retries in milliseconds (default: 1000)
    pub retry_delay_ms: u64,

    /// Keep-alive interval in seconds (default: 60)
    pub keepalive_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferConfig {
    /// Buffer size for file transfers in bytes (default: 65536)
    pub buffer_size: usize,

    /// Maximum concurrent transfers (default: 4)
    pub max_concurrent: usize,

    /// Enable bandwidth throttling (default: false)
    pub throttle_enabled: bool,

    /// Maximum bandwidth in KB/s (0 = unlimited, default: 0)
    pub max_bandwidth_kbps: u64,

    /// Resume incomplete transfers if possible (default: true)
    pub resume_enabled: bool,

    /// Verify file integrity after transfer (default: true)
    pub verify_after_transfer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    /// Maximum file size for content hashing in bytes (default: 1GB)
    pub max_hash_size_bytes: u64,

    /// Timestamp tolerance in seconds for "same time" comparison (default: 2)
    pub timestamp_tolerance_secs: i64,

    /// Maximum retry attempts for file operations (default: 3)
    pub max_retries: u32,

    /// Preserve file permissions during sync (default: true)
    pub preserve_permissions: bool,

    /// Preserve timestamps during sync (default: true)
    pub preserve_timestamps: bool,

    /// Follow symbolic links (default: false)
    pub follow_symlinks: bool,

    /// Include hidden files in operations (default: true)
    pub include_hidden: bool,

    /// Maximum directory depth (0 = unlimited, default: 0)
    pub max_depth: u32,

    /// Delete files in target that don't exist in source during mirror (default: true)
    pub delete_orphans: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    /// Theme: "dark" or "light" (default: "dark")
    pub theme: String,

    /// Show hidden files in browser (default: false)
    pub show_hidden_files: bool,

    /// File size display format: "auto", "bytes", "kb", "mb" (default: "auto")
    pub size_format: String,

    /// Date format string (default: "%Y-%m-%d %H:%M")
    pub date_format: String,

    /// Confirm before delete operations (default: true)
    pub confirm_delete: bool,

    /// Confirm before overwrite operations (default: true)
    pub confirm_overwrite: bool,

    /// Remember window size and position (default: true)
    pub remember_window: bool,

    /// Window width (default: 1400)
    pub window_width: u32,

    /// Window height (default: 900)
    pub window_height: u32,

    /// Recent paths to remember (default: 10)
    pub recent_paths_count: usize,

    /// Recent local paths
    #[serde(default)]
    pub recent_local_paths: Vec<String>,

    /// Recent remote paths
    #[serde(default)]
    pub recent_remote_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    /// Log level: "error", "warn", "info", "debug", "trace" (default: "info")
    pub level: String,

    /// Enable file logging (default: true)
    pub file_enabled: bool,

    /// Custom log file path (default: app data directory)
    #[serde(default)]
    pub log_path: Option<String>,

    /// Maximum log file size in MB (default: 10)
    pub max_file_size_mb: u64,

    /// Number of log files to keep (default: 5)
    pub max_files: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            connection: ConnectionConfig::default(),
            transfer: TransferConfig::default(),
            sync: SyncConfig::default(),
            ui: UiConfig::default(),
            logging: LogConfig::default(),
        }
    }
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            ssh_connect_timeout_secs: 10,
            tcp_timeout_secs: 30,
            max_retries: 3,
            retry_delay_ms: 1000,
            keepalive_secs: 60,
        }
    }
}

impl Default for TransferConfig {
    fn default() -> Self {
        Self {
            buffer_size: 65536,
            max_concurrent: 4,
            throttle_enabled: false,
            max_bandwidth_kbps: 0,
            resume_enabled: true,
            verify_after_transfer: true,
        }
    }
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            max_hash_size_bytes: 1024 * 1024 * 1024, // 1GB
            timestamp_tolerance_secs: 2,
            max_retries: 3,
            preserve_permissions: true,
            preserve_timestamps: true,
            follow_symlinks: false,
            include_hidden: true,
            max_depth: 0,
            delete_orphans: true,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            show_hidden_files: false,
            size_format: "auto".to_string(),
            date_format: "%Y-%m-%d %H:%M".to_string(),
            confirm_delete: true,
            confirm_overwrite: true,
            remember_window: true,
            window_width: 1400,
            window_height: 900,
            recent_paths_count: 10,
            recent_local_paths: Vec::new(),
            recent_remote_paths: Vec::new(),
        }
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file_enabled: true,
            log_path: None,
            max_file_size_mb: 10,
            max_files: 5,
        }
    }
}

impl AppConfig {
    /// Get the config file path
    fn get_config_path() -> Result<PathBuf, String> {
        let data_dir = dirs::data_dir()
            .ok_or_else(|| "Could not determine application data directory".to_string())?;
        Ok(data_dir.join("com.ghostxfer.app").join("config.json"))
    }

    /// Load configuration from file, or create default if not exists
    pub fn load() -> Result<Self, String> {
        let config_path = Self::get_config_path()?;

        if config_path.exists() {
            let content = fs::read_to_string(&config_path)
                .map_err(|e| format!("Failed to read config file: {}", e))?;

            let config: AppConfig = serde_json::from_str(&content)
                .map_err(|e| format!("Failed to parse config file: {}", e))?;

            Ok(config)
        } else {
            // Create default config and save it
            let config = AppConfig::default();
            config.save()?;
            Ok(config)
        }
    }

    /// Save configuration to file
    pub fn save(&self) -> Result<(), String> {
        let config_path = Self::get_config_path()?;

        // Ensure parent directory exists
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {}", e))?;
        }

        let content = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;

        fs::write(&config_path, content)
            .map_err(|e| format!("Failed to write config file: {}", e))?;

        Ok(())
    }

    /// Add a recent local path
    pub fn add_recent_local_path(&mut self, path: &str) {
        // Remove if already exists
        self.ui.recent_local_paths.retain(|p| p != path);
        // Add to front
        self.ui.recent_local_paths.insert(0, path.to_string());
        // Trim to max count
        self.ui.recent_local_paths.truncate(self.ui.recent_paths_count);
    }

    /// Add a recent remote path
    pub fn add_recent_remote_path(&mut self, path: &str) {
        self.ui.recent_remote_paths.retain(|p| p != path);
        self.ui.recent_remote_paths.insert(0, path.to_string());
        self.ui.recent_remote_paths.truncate(self.ui.recent_paths_count);
    }
}

/// Initialize the global config
pub fn init_config() -> Result<(), String> {
    let config = AppConfig::load()?;
    let mut global = APP_CONFIG.lock().unwrap();
    *global = Some(config);
    Ok(())
}

/// Get a clone of the current config
pub fn get_config() -> Result<AppConfig, String> {
    let global = APP_CONFIG.lock().unwrap();
    global.clone().ok_or_else(|| "Config not initialized".to_string())
}

/// Update and save the config
pub fn save_config(config: AppConfig) -> Result<(), String> {
    config.save()?;
    let mut global = APP_CONFIG.lock().unwrap();
    *global = Some(config);
    Ok(())
}

/// Update a specific section of the config
pub fn update_config<F>(updater: F) -> Result<(), String>
where
    F: FnOnce(&mut AppConfig),
{
    let mut global = APP_CONFIG.lock().unwrap();
    if let Some(ref mut config) = *global {
        updater(config);
        config.save()?;
    }
    Ok(())
}
