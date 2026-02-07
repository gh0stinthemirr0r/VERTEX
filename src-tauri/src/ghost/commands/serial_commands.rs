//! GHOST Serial Commands
//!
//! Tauri commands for serial console session management.

use crate::ghost::get_ghost_state;
use crate::ghost::serial::{
    list_serial_ports, SerialConnectionConfig, SerialConnectionResult, SerialPortInfo,
    SerialDataBits, SerialFlowControl, SerialParity, SerialStopBits, LineEnding,
    COMMON_BAUD_RATES,
};
use crate::ghost::serial::session::ModemSignals;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::RwLock;

/// Active serial session info for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostSerialSessionInfo {
    /// Session ID
    pub id: String,
    /// Port name
    pub port_name: String,
    /// Baud rate
    pub baud_rate: u32,
    /// Connection name
    pub name: String,
    /// Connected timestamp
    pub connected_at: String,
    /// Is still connected
    pub is_connected: bool,
}

/// Serial session tracking data
struct SerialSessionTrackingInfo {
    port_name: String,
    baud_rate: u32,
    name: String,
    connected_at: chrono::DateTime<chrono::Utc>,
}

/// Serial session tracking (session_id -> tracking info)
static SERIAL_SESSION_MAP: once_cell::sync::Lazy<Arc<RwLock<HashMap<String, SerialSessionTrackingInfo>>>> =
    once_cell::sync::Lazy::new(|| Arc::new(RwLock::new(HashMap::new())));

/// Input for direct serial connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectSerialConnectInput {
    /// Serial port name (e.g., "COM1", "/dev/ttyUSB0")
    pub port: String,
    /// Baud rate
    pub baud_rate: u32,
    /// Data bits (5-8)
    #[serde(default = "default_data_bits")]
    pub data_bits: u8,
    /// Stop bits (1-2)
    #[serde(default = "default_stop_bits")]
    pub stop_bits: u8,
    /// Parity ("none", "odd", "even")
    #[serde(default)]
    pub parity: String,
    /// Flow control ("none", "hardware", "software")
    #[serde(default)]
    pub flow_control: String,
    /// Connection name for display
    #[serde(default)]
    pub name: String,
    /// Enable DTR on open
    #[serde(default = "default_true")]
    pub dtr_on_open: bool,
    /// Enable RTS on open
    #[serde(default = "default_true")]
    pub rts_on_open: bool,
    /// Line ending ("none", "cr", "lf", "crlf")
    #[serde(default)]
    pub line_ending: String,
}

fn default_data_bits() -> u8 { 8 }
fn default_stop_bits() -> u8 { 1 }
fn default_true() -> bool { true }

impl DirectSerialConnectInput {
    fn to_config(&self) -> SerialConnectionConfig {
        let data_bits = match self.data_bits {
            5 => SerialDataBits::Five,
            6 => SerialDataBits::Six,
            7 => SerialDataBits::Seven,
            _ => SerialDataBits::Eight,
        };

        let stop_bits = match self.stop_bits {
            2 => SerialStopBits::Two,
            _ => SerialStopBits::One,
        };

        let parity = match self.parity.to_lowercase().as_str() {
            "odd" => SerialParity::Odd,
            "even" => SerialParity::Even,
            _ => SerialParity::None,
        };

        let flow_control = match self.flow_control.to_lowercase().as_str() {
            "hardware" | "hw" | "rts/cts" => SerialFlowControl::Hardware,
            "software" | "sw" | "xon/xoff" => SerialFlowControl::Software,
            _ => SerialFlowControl::None,
        };

        let line_ending = match self.line_ending.to_lowercase().as_str() {
            "cr" => LineEnding::Cr,
            "lf" => LineEnding::Lf,
            "crlf" => LineEnding::CrLf,
            _ => LineEnding::None,
        };

        let name = if self.name.is_empty() {
            format!("{}@{}", self.port, self.baud_rate)
        } else {
            self.name.clone()
        };

        SerialConnectionConfig {
            port: self.port.clone(),
            baud_rate: self.baud_rate,
            data_bits,
            stop_bits,
            parity,
            flow_control,
            timeout_ms: 1000,
            dtr_on_open: self.dtr_on_open,
            rts_on_open: self.rts_on_open,
            line_ending,
            name,
        }
    }
}

/// List available serial ports on the system
#[tauri::command]
pub fn ghost_list_serial_ports() -> Result<Vec<SerialPortInfo>, String> {
    list_serial_ports().map_err(|e| e.to_string())
}

/// Get common baud rates
#[tauri::command]
pub fn ghost_get_common_baud_rates() -> Vec<u32> {
    COMMON_BAUD_RATES.to_vec()
}

/// Connect to a serial port
#[tauri::command]
pub async fn ghost_connect_serial(
    app: AppHandle,
    input: DirectSerialConnectInput,
) -> Result<SerialConnectionResult, String> {
    let state = get_ghost_state().read().await;

    let config = input.to_config();
    let port_name = config.port.clone();
    let baud_rate = config.baud_rate;
    let name = config.name.clone();

    tracing::info!(
        "Connecting to serial port {} at {} baud",
        port_name,
        baud_rate
    );

    // Create output handler
    let app_clone = app.clone();
    let port_for_output = port_name.clone();
    let on_output: Box<dyn Fn(String) + Send + Sync> = Box::new(move |data: String| {
        let _ = app_clone.emit("ghost-serial-output", (&port_for_output, &data));
    });

    // Create disconnect handler
    let app_clone2 = app.clone();
    let port_for_disconnect = port_name.clone();
    let session_map_clone = SERIAL_SESSION_MAP.clone();
    let on_disconnect: Box<dyn Fn(String) + Send + Sync> = Box::new(move |session_id: String| {
        let app = app_clone2.clone();
        let port = port_for_disconnect.clone();
        let session_map = session_map_clone.clone();
        tokio::spawn(async move {
            let _ = app.emit("ghost-serial-disconnected", (&port, &session_id));
            session_map.write().await.remove(&session_id);
        });
    });

    // Connect
    let result = state
        .serial_manager
        .create_session(config, on_output, on_disconnect)
        .await
        .map_err(|e| e.to_string())?;

    // Track session
    SERIAL_SESSION_MAP
        .write()
        .await
        .insert(result.session_id.clone(), SerialSessionTrackingInfo {
            port_name: port_name.clone(),
            baud_rate,
            name,
            connected_at: chrono::Utc::now(),
        });

    tracing::info!(
        "Serial session {} connected to port {}",
        result.session_id,
        port_name
    );

    Ok(result)
}

/// Disconnect a serial session
#[tauri::command]
pub async fn ghost_disconnect_serial(session_id: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    state
        .serial_manager
        .remove_session(&session_id)
        .await
        .map_err(|e| e.to_string())?;

    SERIAL_SESSION_MAP.write().await.remove(&session_id);

    tracing::info!("Serial session {} disconnected", session_id);
    Ok(())
}

/// Send input to a serial session
#[tauri::command]
pub async fn ghost_serial_send_input(session_id: String, data: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.send_input(&data).await.map_err(|e| e.to_string())
}

/// Send raw bytes to a serial session
#[tauri::command]
pub async fn ghost_serial_send_raw(session_id: String, data: Vec<u8>) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.send_raw(&data).await.map_err(|e| e.to_string())
}

/// Send a break signal
#[tauri::command]
pub async fn ghost_serial_send_break(session_id: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.send_break().await.map_err(|e| e.to_string())
}

/// Set DTR signal
#[tauri::command]
pub async fn ghost_serial_set_dtr(session_id: String, level: bool) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.set_dtr(level).await.map_err(|e| e.to_string())
}

/// Set RTS signal
#[tauri::command]
pub async fn ghost_serial_set_rts(session_id: String, level: bool) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.set_rts(level).await.map_err(|e| e.to_string())
}

/// Get modem control signals (CTS, DSR, CD)
#[tauri::command]
pub async fn ghost_serial_get_modem_signals(session_id: String) -> Result<ModemSignals, String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.get_modem_signals().await.map_err(|e| e.to_string())
}

/// Change baud rate on the fly
#[tauri::command]
pub async fn ghost_serial_set_baud_rate(session_id: String, baud_rate: u32) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.set_baud_rate(baud_rate).await.map_err(|e| e.to_string())?;

    // Update tracking info
    if let Some(info) = SERIAL_SESSION_MAP.write().await.get_mut(&session_id) {
        info.baud_rate = baud_rate;
    }

    Ok(())
}

/// Clear input/output buffers
#[tauri::command]
pub async fn ghost_serial_clear_buffers(session_id: String) -> Result<(), String> {
    let state = get_ghost_state().read().await;

    let session = state
        .serial_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| "Session not found".to_string())?;

    session.clear_buffers().await.map_err(|e| e.to_string())
}

/// Get all active serial sessions
#[tauri::command]
pub async fn ghost_get_active_serial_sessions() -> Result<Vec<GhostSerialSessionInfo>, String> {
    let state = get_ghost_state().read().await;
    let session_ids = state.serial_manager.get_active_session_ids().await;

    let session_map = SERIAL_SESSION_MAP.read().await;

    let mut sessions = Vec::new();

    for session_id in session_ids {
        if let Some(session) = state.serial_manager.get_session(&session_id).await {
            if let Some(tracking_info) = session_map.get(&session_id) {
                sessions.push(GhostSerialSessionInfo {
                    id: session_id,
                    port_name: tracking_info.port_name.clone(),
                    baud_rate: tracking_info.baud_rate,
                    name: tracking_info.name.clone(),
                    connected_at: tracking_info.connected_at.to_rfc3339(),
                    is_connected: session.is_connected().await,
                });
            }
        }
    }

    Ok(sessions)
}

/// Check if a serial port is available (not busy)
#[tauri::command]
pub fn ghost_check_serial_port_available(port_name: String) -> Result<bool, String> {
    // Try to open the port briefly to check availability
    match serialport::new(&port_name, 9600)
        .timeout(std::time::Duration::from_millis(100))
        .open()
    {
        Ok(_) => Ok(true), // Port opened successfully, it's available
        Err(e) => {
            if e.kind() == serialport::ErrorKind::Io(std::io::ErrorKind::PermissionDenied) {
                Ok(false) // Port is busy or permission denied
            } else if e.kind() == serialport::ErrorKind::NoDevice {
                Err("Port not found".to_string())
            } else {
                Err(e.to_string())
            }
        }
    }
}
