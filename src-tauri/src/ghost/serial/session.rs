//! GHOST Serial Session
//!
//! Active serial session wrapper with output handling.

use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

use super::client::GhostSerialConnection;
use super::config::SerialConnectionConfig;
use super::GhostSerialError;

/// Represents an active serial session with output handling
pub struct GhostSerialSession {
    /// Session ID
    id: String,
    /// Serial connection
    connection: Arc<RwLock<GhostSerialConnection>>,
    /// Connected state (mirrors the connection state)
    connected: Arc<std::sync::atomic::AtomicBool>,
}

impl std::fmt::Debug for GhostSerialSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GhostSerialSession")
            .field("id", &self.id)
            .field("connected", &self.connected.load(std::sync::atomic::Ordering::SeqCst))
            .finish()
    }
}

// Implement Send/Sync for GhostSerialSession
// Safety: GhostSerialConnection implements Send+Sync via channel-based I/O
unsafe impl Send for GhostSerialSession {}
unsafe impl Sync for GhostSerialSession {}

impl GhostSerialSession {
    /// Connect to serial port and start output handling
    pub async fn connect(
        id: String,
        config: SerialConnectionConfig,
        on_output: Box<dyn Fn(String) + Send + Sync>,
        on_disconnect: Box<dyn Fn(String) + Send + Sync>,
    ) -> Result<Self, GhostSerialError> {
        let mut connection = GhostSerialConnection::new(id.clone(), config);

        // Open the serial port (this spawns the I/O thread)
        connection.connect()?;

        // Take the output receiver
        let output_rx = connection
            .take_output_receiver()
            .ok_or(GhostSerialError::Channel("Failed to get output receiver".into()))?;

        let connected = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let connection = Arc::new(RwLock::new(connection));

        // Spawn output handler task (forwards to callback)
        let session_id = id.clone();
        let connected_clone = connected.clone();
        let connection_clone = connection.clone();
        tokio::spawn(async move {
            Self::output_handler(
                session_id,
                output_rx,
                on_output,
                on_disconnect,
                connected_clone,
                connection_clone,
            )
            .await;
        });

        Ok(Self {
            id,
            connection,
            connected,
        })
    }

    /// Handle output from the serial connection
    async fn output_handler(
        session_id: String,
        mut output_rx: mpsc::UnboundedReceiver<Vec<u8>>,
        on_output: Box<dyn Fn(String) + Send + Sync>,
        on_disconnect: Box<dyn Fn(String) + Send + Sync>,
        connected: Arc<std::sync::atomic::AtomicBool>,
        connection: Arc<RwLock<GhostSerialConnection>>,
    ) {
        tracing::debug!("Starting output handler for serial session {}", session_id);

        while let Some(data) = output_rx.recv().await {
            // Convert bytes to string, handling potential encoding issues
            let text = String::from_utf8_lossy(&data).to_string();
            on_output(text);
        }

        // Channel closed, mark as disconnected
        connected.store(false, std::sync::atomic::Ordering::SeqCst);

        // Check if connection is still marked as connected in the underlying client
        let conn = connection.read().await;
        if !conn.is_connected() {
            tracing::info!("Serial session {} disconnected", session_id);
            on_disconnect(session_id);
        }
    }

    /// Get session ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Send input to the session
    pub async fn send_input(&self, data: &str) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        conn.send_data(data.as_bytes())
    }

    /// Send raw bytes to the session
    pub async fn send_raw(&self, data: &[u8]) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        conn.send_data(data)
    }

    /// Send a break signal
    pub async fn send_break(&self) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        conn.send_break()
    }

    /// Set DTR signal
    pub async fn set_dtr(&self, level: bool) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        conn.set_dtr(level)
    }

    /// Set RTS signal
    pub async fn set_rts(&self, level: bool) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        conn.set_rts(level)
    }

    /// Get modem control signals (CTS, DSR, CD)
    pub async fn get_modem_signals(&self) -> Result<ModemSignals, GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        Ok(ModemSignals {
            cts: conn.get_cts()?,
            dsr: conn.get_dsr()?,
            cd: conn.get_cd()?,
        })
    }

    /// Change baud rate on the fly
    pub async fn set_baud_rate(&self, baud_rate: u32) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let mut conn = self.connection.write().await;
        conn.set_baud_rate(baud_rate)
    }

    /// Clear input/output buffers
    pub async fn clear_buffers(&self) -> Result<(), GhostSerialError> {
        if !self.connected.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(GhostSerialError::NotConnected);
        }

        let conn = self.connection.read().await;
        conn.clear_buffers()
    }

    /// Disconnect the session
    pub async fn disconnect(&self) -> Result<(), GhostSerialError> {
        self.connected.store(false, std::sync::atomic::Ordering::SeqCst);

        let mut conn = self.connection.write().await;
        conn.disconnect()
    }

    /// Check if session is connected
    pub async fn is_connected(&self) -> bool {
        self.connected.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Get port information
    pub async fn port_name(&self) -> String {
        self.connection.read().await.port_name().to_string()
    }
}

/// Modem control signal states
#[derive(Debug, Clone, serde::Serialize)]
pub struct ModemSignals {
    /// Clear To Send
    pub cts: bool,
    /// Data Set Ready
    pub dsr: bool,
    /// Carrier Detect
    pub cd: bool,
}
