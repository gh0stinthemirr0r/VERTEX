//! GHOST Session Logger
//!
//! Per-session log writer with automatic file creation and buffered writing.

use super::config::LogConfig;
use std::io::{BufWriter, Write};
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::Local;

/// Strip ANSI escape codes from text
fn strip_ansi_codes(text: &str) -> String {
    // Simple regex-free ANSI stripping
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Skip ESC and look for CSI sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                // Skip until we find a letter (end of CSI sequence)
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            result.push(c);
        }
    }

    result
}

/// Session logger that writes SSH session output to a file
#[derive(Debug)]
pub struct SessionLogger {
    session_id: String,
    device_name: String,
    log_path: PathBuf,
    config: LogConfig,
    writer: Arc<Mutex<Option<BufWriter<File>>>>,
    started_at: chrono::DateTime<Local>,
}

impl SessionLogger {
    /// Create a new session logger
    pub fn new(
        session_id: String,
        device_name: String,
        host: &str,
        username: &str,
        config: LogConfig,
    ) -> Result<Self, std::io::Error> {
        // Ensure directory exists
        config.ensure_directory()?;

        // Generate log path
        let log_path = config.get_log_path(&device_name, host, username);

        // Create log file
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .append(true)
            .open(&log_path)?;

        let mut writer = BufWriter::new(file);

        // Write session header
        let started_at = Local::now();
        let header = format!(
            r#"
================================================================================
 GHOST SSH Session Log
================================================================================

 Device:     {}
 Host:       {}
 User:       {}
 Session ID: {}
 Started:    {}

================================================================================

"#,
            device_name,
            host,
            username,
            session_id,
            started_at.format("%Y-%m-%d %H:%M:%S %Z")
        );

        writer.write_all(header.as_bytes())?;
        writer.flush()?;

        tracing::info!("Session logger created for {} at {:?}", device_name, log_path);

        Ok(Self {
            session_id,
            device_name,
            log_path,
            config,
            writer: Arc::new(Mutex::new(Some(writer))),
            started_at,
        })
    }

    /// Create a disabled/no-op logger
    pub fn disabled(session_id: String, device_name: String) -> Self {
        Self {
            session_id,
            device_name,
            log_path: PathBuf::new(),
            config: LogConfig {
                enabled: false,
                ..Default::default()
            },
            writer: Arc::new(Mutex::new(None)),
            started_at: Local::now(),
        }
    }

    /// Get the log file path
    pub fn log_path(&self) -> &PathBuf {
        &self.log_path
    }

    /// Write output data to the log
    pub async fn write_output(&self, data: &str) -> Result<(), std::io::Error> {
        if !self.config.enabled {
            return Ok(());
        }

        let mut guard = self.writer.lock().await;
        if let Some(writer) = guard.as_mut() {
            let text = if self.config.include_ansi_codes {
                data.to_string()
            } else {
                strip_ansi_codes(data)
            };

            if self.config.include_timestamps {
                let timestamp = Local::now().format("%H:%M:%S");
                // Only add timestamp at the start of new lines
                for line in text.lines() {
                    writeln!(writer, "[{}] {}", timestamp, line)?;
                }
            } else {
                writer.write_all(text.as_bytes())?;
            }
            writer.flush()?;
        }
        Ok(())
    }

    /// Write user input to the log (if enabled)
    pub async fn write_input(&self, data: &str) -> Result<(), std::io::Error> {
        if !self.config.enabled || !self.config.include_input {
            return Ok(());
        }

        let mut guard = self.writer.lock().await;
        if let Some(writer) = guard.as_mut() {
            if self.config.include_timestamps {
                let timestamp = Local::now().format("%H:%M:%S");
                // Mark input with >>> prefix
                write!(writer, "[{}] >>> {}", timestamp, data)?;
            } else {
                write!(writer, ">>> {}", data)?;
            }
            writer.flush()?;
        }
        Ok(())
    }

    /// Write a log entry/message
    pub async fn write_entry(&self, message: &str) -> Result<(), std::io::Error> {
        if !self.config.enabled {
            return Ok(());
        }

        let mut guard = self.writer.lock().await;
        if let Some(writer) = guard.as_mut() {
            let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
            writeln!(writer, "\n--- [{}] {} ---\n", timestamp, message)?;
            writer.flush()?;
        }
        Ok(())
    }

    /// Close the session log and write footer
    pub async fn close(&self) -> Result<(), std::io::Error> {
        if !self.config.enabled {
            return Ok(());
        }

        let mut guard = self.writer.lock().await;
        if let Some(writer) = guard.as_mut() {
            let ended_at = Local::now();
            let duration = ended_at.signed_duration_since(self.started_at);
            let duration_str = format!(
                "{}h {}m {}s",
                duration.num_hours(),
                duration.num_minutes() % 60,
                duration.num_seconds() % 60
            );

            let footer = format!(
                r#"

================================================================================
 Session Ended
================================================================================

 Device:     {}
 Session ID: {}
 Started:    {}
 Ended:      {}
 Duration:   {}

================================================================================
"#,
                self.device_name,
                self.session_id,
                self.started_at.format("%Y-%m-%d %H:%M:%S %Z"),
                ended_at.format("%Y-%m-%d %H:%M:%S %Z"),
                duration_str
            );

            writer.write_all(footer.as_bytes())?;
            writer.flush()?;
        }

        // Close the writer
        *guard = None;

        tracing::info!(
            "Session logger closed for {} at {:?}",
            self.device_name,
            self.log_path
        );

        Ok(())
    }
}

impl Drop for SessionLogger {
    fn drop(&mut self) {
        // Note: Can't do async cleanup in Drop, but writer will flush on drop anyway
        tracing::debug!("SessionLogger dropped for session {}", self.session_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_ansi() {
        let input = "\x1b[32mGreen\x1b[0m text";
        let output = strip_ansi_codes(input);
        assert_eq!(output, "Green text");
    }

    #[test]
    fn test_strip_ansi_complex() {
        let input = "\x1b[1;31;40mBold Red on Black\x1b[0m";
        let output = strip_ansi_codes(input);
        assert_eq!(output, "Bold Red on Black");
    }
}
