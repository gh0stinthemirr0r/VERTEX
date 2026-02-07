//! GHOST Serial Module
//!
//! Serial console connection management with comprehensive port configuration,
//! modem signal control, and real-time data handling.

mod client;
pub mod config;
pub mod session;

pub use client::GhostSerialConnection;
pub use config::*;
pub use session::{GhostSerialSession, ModemSignals};

use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Serial error types
#[derive(Debug, Error)]
pub enum GhostSerialError {
    /// Connection error
    #[error("Connection error: {0}")]
    Connection(String),

    /// Port already connected
    #[error("Serial port already connected")]
    AlreadyConnected,

    /// Not connected
    #[error("Not connected")]
    NotConnected,

    /// Channel error
    #[error("Channel error: {0}")]
    Channel(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Configuration(String),

    /// I/O error
    #[error("IO error: {0}")]
    Io(String),

    /// Port not found
    #[error("Serial port not found: {0}")]
    PortNotFound(String),

    /// Permission denied
    #[error("Permission denied for port: {0}")]
    PermissionDenied(String),

    /// Port busy
    #[error("Serial port busy: {0}")]
    PortBusy(String),
}

impl serde::Serialize for GhostSerialError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// Result of a serial connection
#[derive(Debug, serde::Serialize)]
pub struct SerialConnectionResult {
    /// The session ID
    pub session_id: String,
    /// Port name
    pub port_name: String,
    /// Baud rate
    pub baud_rate: u32,
}

/// Manages all serial sessions
#[derive(Debug)]
pub struct SerialManager {
    /// Active sessions
    sessions: Arc<RwLock<HashMap<String, Arc<GhostSerialSession>>>>,
}

impl SerialManager {
    /// Create a new serial manager
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new serial session
    pub async fn create_session(
        &self,
        config: SerialConnectionConfig,
        on_output: impl Fn(String) + Send + Sync + 'static,
        on_disconnect: impl Fn(String) + Send + Sync + 'static,
    ) -> Result<SerialConnectionResult, GhostSerialError> {
        let session_id = Uuid::new_v4().to_string();
        let port_name = config.port.clone();
        let baud_rate = config.baud_rate;

        tracing::info!(
            "Creating serial session {} for port {} at {} baud",
            session_id,
            port_name,
            baud_rate
        );

        let session = GhostSerialSession::connect(
            session_id.clone(),
            config,
            Box::new(on_output),
            Box::new(on_disconnect),
        )
        .await?;

        let session = Arc::new(session);
        self.sessions
            .write()
            .await
            .insert(session_id.clone(), session);

        tracing::info!(
            "Serial session {} created successfully for port {}",
            session_id,
            port_name
        );

        Ok(SerialConnectionResult {
            session_id,
            port_name,
            baud_rate,
        })
    }

    /// Get a session by ID
    pub async fn get_session(&self, session_id: &str) -> Option<Arc<GhostSerialSession>> {
        self.sessions.read().await.get(session_id).cloned()
    }

    /// Remove a session
    pub async fn remove_session(&self, session_id: &str) -> Result<(), GhostSerialError> {
        let session = self.sessions.write().await.remove(session_id);
        if let Some(session) = session {
            session.disconnect().await?;
        }
        Ok(())
    }

    /// Get all active session IDs
    pub async fn get_active_session_ids(&self) -> Vec<String> {
        self.sessions.read().await.keys().cloned().collect()
    }

    /// Check if a session exists
    pub async fn has_session(&self, session_id: &str) -> bool {
        self.sessions.read().await.contains_key(session_id)
    }

    /// Get session count
    pub async fn session_count(&self) -> usize {
        self.sessions.read().await.len()
    }
}

impl Default for SerialManager {
    fn default() -> Self {
        Self::new()
    }
}

/// List available serial ports on the system
pub fn list_serial_ports() -> Result<Vec<SerialPortInfo>, GhostSerialError> {
    let ports = serialport::available_ports()
        .map_err(|e| GhostSerialError::Io(format!("Failed to list ports: {}", e)))?;

    Ok(ports.into_iter().map(SerialPortInfo::from).collect())
}

/// Check if a serial port exists
pub fn port_exists(port_name: &str) -> bool {
    if let Ok(ports) = serialport::available_ports() {
        ports.iter().any(|p| p.port_name == port_name)
    } else {
        false
    }
}

/// Get information about a specific port
pub fn get_port_info(port_name: &str) -> Result<SerialPortInfo, GhostSerialError> {
    let ports = serialport::available_ports()
        .map_err(|e| GhostSerialError::Io(format!("Failed to list ports: {}", e)))?;

    ports
        .into_iter()
        .find(|p| p.port_name == port_name)
        .map(SerialPortInfo::from)
        .ok_or_else(|| GhostSerialError::PortNotFound(port_name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_ports() {
        // This test just verifies the function doesn't panic
        let result = list_serial_ports();
        assert!(result.is_ok());
    }

    #[test]
    fn test_default_config() {
        let config = SerialConnectionConfig::default();
        assert_eq!(config.baud_rate, 9600);
        assert_eq!(config.data_bits, SerialDataBits::Eight);
        assert_eq!(config.stop_bits, SerialStopBits::One);
        assert_eq!(config.parity, SerialParity::None);
    }
}
