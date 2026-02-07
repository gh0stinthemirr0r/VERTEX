//! Serial Port Client
//!
//! Low-level serial port connection handling using the serialport crate.
//! Uses a dedicated thread for serial I/O to ensure thread safety since
//! SerialPort trait objects are not Send+Sync.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

use super::config::SerialConnectionConfig;
use super::GhostSerialError;

/// Commands sent to the serial I/O thread
enum SerialCommand {
    /// Send data to the serial port
    Send(Vec<u8>),
    /// Set DTR signal
    SetDtr(bool, oneshot::Sender<Result<(), String>>),
    /// Set RTS signal
    SetRts(bool, oneshot::Sender<Result<(), String>>),
    /// Get CTS signal
    GetCts(oneshot::Sender<Result<bool, String>>),
    /// Get DSR signal
    GetDsr(oneshot::Sender<Result<bool, String>>),
    /// Get CD signal
    GetCd(oneshot::Sender<Result<bool, String>>),
    /// Send break signal
    SendBreak(oneshot::Sender<Result<(), String>>),
    /// Set baud rate
    SetBaudRate(u32, oneshot::Sender<Result<(), String>>),
    /// Clear buffers
    ClearBuffers(oneshot::Sender<Result<(), String>>),
    /// Close the connection
    Close,
}

/// Serial port connection manager
/// Thread-safe wrapper that communicates with a dedicated I/O thread
pub struct GhostSerialConnection {
    /// Session ID
    session_id: String,
    /// Connection configuration
    config: SerialConnectionConfig,
    /// Command sender to the I/O thread
    command_tx: Option<UnboundedSender<SerialCommand>>,
    /// Output transmitter for received data
    output_tx: UnboundedSender<Vec<u8>>,
    /// Output receiver (taken once by session)
    output_rx: Option<UnboundedReceiver<Vec<u8>>>,
    /// Connected state
    connected: Arc<AtomicBool>,
    /// Handle to the I/O thread
    io_thread: Option<thread::JoinHandle<()>>,
}

impl std::fmt::Debug for GhostSerialConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GhostSerialConnection")
            .field("session_id", &self.session_id)
            .field("config", &self.config)
            .field("connected", &self.connected.load(Ordering::SeqCst))
            .finish()
    }
}

// Implement Send for GhostSerialConnection
// Safety: The SerialPort is owned by a dedicated thread and accessed via channels
unsafe impl Send for GhostSerialConnection {}
unsafe impl Sync for GhostSerialConnection {}

impl GhostSerialConnection {
    /// Create a new serial connection
    pub fn new(session_id: String, config: SerialConnectionConfig) -> Self {
        let (output_tx, output_rx) = mpsc::unbounded_channel();

        Self {
            session_id,
            config,
            command_tx: None,
            output_tx,
            output_rx: Some(output_rx),
            connected: Arc::new(AtomicBool::new(false)),
            io_thread: None,
        }
    }

    /// Open the serial port connection
    pub fn connect(&mut self) -> Result<(), GhostSerialError> {
        if self.connected.load(Ordering::SeqCst) {
            return Err(GhostSerialError::AlreadyConnected);
        }

        tracing::info!(
            "Opening serial port {} at {} baud for session {}",
            self.config.port,
            self.config.baud_rate,
            self.session_id
        );

        // Create channels for communication with I/O thread
        let (command_tx, command_rx) = mpsc::unbounded_channel::<SerialCommand>();
        let output_tx = self.output_tx.clone();
        let connected = self.connected.clone();
        let config = self.config.clone();
        let session_id = self.session_id.clone();

        // Spawn dedicated I/O thread
        let io_thread = thread::spawn(move || {
            serial_io_thread(session_id, config, command_rx, output_tx, connected);
        });

        self.command_tx = Some(command_tx);
        self.io_thread = Some(io_thread);

        // Wait a bit for the thread to establish connection
        thread::sleep(Duration::from_millis(100));

        if self.connected.load(Ordering::SeqCst) {
            Ok(())
        } else {
            // Connection failed, clean up
            self.disconnect()?;
            Err(GhostSerialError::Connection("Failed to open serial port".to_string()))
        }
    }

    /// Send data to the serial port
    pub fn send_data(&self, data: &[u8]) -> Result<(), GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        tx.send(SerialCommand::Send(data.to_vec()))
            .map_err(|_| GhostSerialError::Channel("Failed to send data command".to_string()))
    }

    /// Set DTR signal
    pub fn set_dtr(&self, level: bool) -> Result<(), GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::SetDtr(level, resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send DTR command".to_string()))?;

        // Block waiting for response
        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive DTR response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Set RTS signal
    pub fn set_rts(&self, level: bool) -> Result<(), GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::SetRts(level, resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send RTS command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive RTS response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Get CTS signal state
    pub fn get_cts(&self) -> Result<bool, GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::GetCts(resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send CTS command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive CTS response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Get DSR signal state
    pub fn get_dsr(&self) -> Result<bool, GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::GetDsr(resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send DSR command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive DSR response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Get CD (Carrier Detect) signal state
    pub fn get_cd(&self) -> Result<bool, GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::GetCd(resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send CD command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive CD response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Send a break signal
    pub fn send_break(&self) -> Result<(), GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::SendBreak(resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send break command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive break response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Update baud rate on the fly
    pub fn set_baud_rate(&mut self, baud_rate: u32) -> Result<(), GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::SetBaudRate(baud_rate, resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send baud rate command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive baud rate response".to_string()))?
            .map_err(GhostSerialError::Io)?;

        self.config.baud_rate = baud_rate;
        Ok(())
    }

    /// Clear input and output buffers
    pub fn clear_buffers(&self) -> Result<(), GhostSerialError> {
        let tx = self.command_tx.as_ref().ok_or(GhostSerialError::NotConnected)?;
        let (resp_tx, resp_rx) = oneshot::channel();
        tx.send(SerialCommand::ClearBuffers(resp_tx))
            .map_err(|_| GhostSerialError::Channel("Failed to send clear command".to_string()))?;

        resp_rx
            .blocking_recv()
            .map_err(|_| GhostSerialError::Channel("Failed to receive clear response".to_string()))?
            .map_err(GhostSerialError::Io)
    }

    /// Close the serial port connection
    pub fn disconnect(&mut self) -> Result<(), GhostSerialError> {
        if let Some(tx) = self.command_tx.take() {
            let _ = tx.send(SerialCommand::Close);
        }

        self.connected.store(false, Ordering::SeqCst);

        if let Some(handle) = self.io_thread.take() {
            let _ = handle.join();
        }

        tracing::info!(
            "Serial port {} closed for session {}",
            self.config.port,
            self.session_id
        );

        Ok(())
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    /// Check if reading should stop
    pub fn should_stop_reading(&self) -> bool {
        !self.connected.load(Ordering::SeqCst)
    }

    /// Take the output receiver (can only be called once)
    pub fn take_output_receiver(&mut self) -> Option<UnboundedReceiver<Vec<u8>>> {
        self.output_rx.take()
    }

    /// Get the output transmitter
    pub fn output_tx(&self) -> UnboundedSender<Vec<u8>> {
        self.output_tx.clone()
    }

    /// Get the port name
    pub fn port_name(&self) -> &str {
        &self.config.port
    }

    /// Get the configuration
    pub fn config(&self) -> &SerialConnectionConfig {
        &self.config
    }
}

impl Drop for GhostSerialConnection {
    fn drop(&mut self) {
        let _ = self.disconnect();
    }
}

/// Dedicated I/O thread for serial port operations
fn serial_io_thread(
    session_id: String,
    config: SerialConnectionConfig,
    mut command_rx: UnboundedReceiver<SerialCommand>,
    output_tx: UnboundedSender<Vec<u8>>,
    connected: Arc<AtomicBool>,
) {
    use serialport::SerialPort;
    use std::io::{Read, Write};

    tracing::debug!("Serial I/O thread starting for session {}", session_id);

    // Open the serial port
    let port_result = serialport::new(&config.port, config.baud_rate)
        .data_bits(config.data_bits.into())
        .stop_bits(config.stop_bits.into())
        .parity(config.parity.into())
        .flow_control(config.flow_control.into())
        .timeout(Duration::from_millis(50)) // Short timeout for responsive reading
        .open();

    let mut port: Box<dyn SerialPort> = match port_result {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("Failed to open serial port {}: {}", config.port, e);
            return;
        }
    };

    // Set initial DTR/RTS
    if config.dtr_on_open {
        let _ = port.write_data_terminal_ready(true);
    }
    if config.rts_on_open {
        let _ = port.write_request_to_send(true);
    }

    connected.store(true, Ordering::SeqCst);
    tracing::info!("Serial port {} opened for session {}", config.port, session_id);

    let mut read_buffer = [0u8; 4096];

    loop {
        // Check for commands (non-blocking)
        match command_rx.try_recv() {
            Ok(cmd) => match cmd {
                SerialCommand::Send(data) => {
                    if let Err(e) = port.write_all(&data) {
                        tracing::warn!("Serial write error: {}", e);
                    }
                    let _ = port.flush();
                }
                SerialCommand::SetDtr(level, resp) => {
                    let result = port
                        .write_data_terminal_ready(level)
                        .map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::SetRts(level, resp) => {
                    let result = port
                        .write_request_to_send(level)
                        .map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::GetCts(resp) => {
                    let result = port.read_clear_to_send().map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::GetDsr(resp) => {
                    let result = port.read_data_set_ready().map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::GetCd(resp) => {
                    let result = port.read_carrier_detect().map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::SendBreak(resp) => {
                    let result = port
                        .set_break()
                        .and_then(|_| {
                            thread::sleep(Duration::from_millis(250));
                            port.clear_break()
                        })
                        .map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::SetBaudRate(baud, resp) => {
                    let result = port.set_baud_rate(baud).map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::ClearBuffers(resp) => {
                    let result = port
                        .clear(serialport::ClearBuffer::All)
                        .map_err(|e| e.to_string());
                    let _ = resp.send(result);
                }
                SerialCommand::Close => {
                    tracing::debug!("Serial I/O thread received close command");
                    break;
                }
            },
            Err(mpsc::error::TryRecvError::Empty) => {
                // No commands, continue to read
            }
            Err(mpsc::error::TryRecvError::Disconnected) => {
                tracing::debug!("Command channel disconnected");
                break;
            }
        }

        // Try to read data from serial port
        match port.read(&mut read_buffer) {
            Ok(0) => {
                // No data, small sleep
                thread::sleep(Duration::from_millis(1));
            }
            Ok(n) => {
                let data = read_buffer[..n].to_vec();
                if output_tx.send(data).is_err() {
                    tracing::debug!("Output channel closed");
                    break;
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
                // Timeout is normal, continue
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // Would block is normal, continue
            }
            Err(e) => {
                tracing::error!("Serial read error: {}", e);
                break;
            }
        }
    }

    // Clean up
    let _ = port.write_data_terminal_ready(false);
    let _ = port.write_request_to_send(false);
    connected.store(false, Ordering::SeqCst);

    tracing::info!("Serial I/O thread ended for session {}", session_id);
}
