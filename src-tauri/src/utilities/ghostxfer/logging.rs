// GHOSTXFER - Structured Logging Module
// Provides configurable logging with file output support

use log::{LevelFilter, Log, Metadata, Record, SetLoggerError};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

/// Simple file logger that writes to both stdout and a log file
struct GhostLogger {
    level: LevelFilter,
    file: Option<Mutex<File>>,
}

impl GhostLogger {
    fn new(level: LevelFilter, log_path: Option<PathBuf>) -> Self {
        let file = log_path.and_then(|path| {
            // Ensure parent directory exists
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }

            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .ok()
                .map(Mutex::new)
        });

        Self { level, file }
    }
}

impl Log for GhostLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let level = record.level();
        let target = record.target();
        let message = record.args();

        // Format the log line
        let log_line = format!(
            "[{}] {} {} - {}\n",
            timestamp, level, target, message
        );

        // Write to file if configured
        if let Some(ref file_mutex) = self.file {
            if let Ok(mut file) = file_mutex.lock() {
                let _ = file.write_all(log_line.as_bytes());
            }
        }

        // Also print to console in debug builds
        #[cfg(debug_assertions)]
        {
            eprint!("{}", log_line);
        }
    }

    fn flush(&self) {
        if let Some(ref file_mutex) = self.file {
            if let Ok(mut file) = file_mutex.lock() {
                let _ = file.flush();
            }
        }
    }
}

/// Parse log level from string
fn parse_level(level_str: &str) -> LevelFilter {
    match level_str.to_lowercase().as_str() {
        "error" => LevelFilter::Error,
        "warn" | "warning" => LevelFilter::Warn,
        "info" => LevelFilter::Info,
        "debug" => LevelFilter::Debug,
        "trace" => LevelFilter::Trace,
        _ => LevelFilter::Info,
    }
}

/// Initialize the logging system with configuration
pub fn init_logging(
    level: &str,
    file_enabled: bool,
    log_path: Option<String>,
) -> Result<(), SetLoggerError> {
    let level_filter = parse_level(level);

    let log_file_path = if file_enabled {
        // Use provided path or default to app data directory
        let path = match log_path {
            Some(p) if !p.is_empty() => PathBuf::from(p).join("ghostxfer.log"),
            _ => {
                // Default log location
                dirs::data_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("com.ghostxfer.app")
                    .join("logs")
                    .join("ghostxfer.log")
            }
        };
        Some(path)
    } else {
        None
    };

    let logger = Box::new(GhostLogger::new(level_filter, log_file_path));

    log::set_boxed_logger(logger)?;
    log::set_max_level(level_filter);

    log::info!("GHOSTXFER logging initialized at level: {}", level);

    Ok(())
}

/// Initialize logging with default configuration
pub fn init_default_logging() -> Result<(), SetLoggerError> {
    init_logging("info", true, None)
}

/// Macro for structured logging with context
#[macro_export]
macro_rules! log_operation {
    ($level:ident, $operation:expr, $($arg:tt)*) => {
        log::$level!(target: "ghostxfer::ops", "[{}] {}", $operation, format!($($arg)*))
    };
}

/// Macro for logging transfer operations
#[macro_export]
macro_rules! log_transfer {
    ($level:ident, $direction:expr, $path:expr, $($arg:tt)*) => {
        log::$level!(
            target: "ghostxfer::transfer",
            "[{}] {} - {}",
            $direction,
            $path,
            format!($($arg)*)
        )
    };
}

/// Macro for logging connection events
#[macro_export]
macro_rules! log_connection {
    ($level:ident, $event:expr, $($arg:tt)*) => {
        log::$level!(
            target: "ghostxfer::connection",
            "[{}] {}",
            $event,
            format!($($arg)*)
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_level() {
        assert_eq!(parse_level("error"), LevelFilter::Error);
        assert_eq!(parse_level("WARN"), LevelFilter::Warn);
        assert_eq!(parse_level("Info"), LevelFilter::Info);
        assert_eq!(parse_level("debug"), LevelFilter::Debug);
        assert_eq!(parse_level("trace"), LevelFilter::Trace);
        assert_eq!(parse_level("invalid"), LevelFilter::Info);
    }
}
