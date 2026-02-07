//! GHOST SSH Session
//!
//! Active SSH session wrapper with output handling.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, RwLock, broadcast};
use tokio::time::timeout;

use super::{GhostSshConnection, SshConnectionConfig, GhostSshError, TerminalSize};

/// Command execution result
#[derive(Debug, Clone)]
pub struct CommandResult {
    /// The command that was executed
    pub command: String,
    /// The collected output
    pub output: String,
    /// Whether the command completed (prompt detected)
    pub completed: bool,
    /// Duration of execution
    pub duration_ms: u64,
}

/// Represents an active SSH session with output handling
#[derive(Debug)]
pub struct GhostSshSession {
    id: String,
    connection: Arc<RwLock<GhostSshConnection>>,
    connected: Arc<RwLock<bool>>,
    /// Broadcast channel for output (allows multiple listeners like OMNIS)
    output_broadcast: broadcast::Sender<String>,
    /// Connection name for display
    name: Arc<RwLock<String>>,
}

impl GhostSshSession {
    /// Connect to SSH server and start output handling
    pub async fn connect(
        id: String,
        config: SshConnectionConfig,
        on_output: Box<dyn Fn(String) + Send + Sync>,
        on_disconnect: Box<dyn Fn(String) + Send + Sync>,
    ) -> Result<Self, GhostSshError> {
        let mut connection = GhostSshConnection::new(id.clone(), config.clone());

        // Connect to the server
        connection.connect().await?;

        // Take the output receiver
        let output_rx = connection
            .take_output_receiver()
            .ok_or(GhostSshError::Channel("Failed to get output receiver".into()))?;

        let connection = Arc::new(RwLock::new(connection));
        let connected = Arc::new(RwLock::new(true));

        // Create broadcast channel for multiple listeners (OMNIS, etc.)
        let (output_broadcast, _) = broadcast::channel(1024);
        let output_broadcast_clone = output_broadcast.clone();

        // Connection name for display
        let name = Arc::new(RwLock::new(config.host.clone()));

        // Spawn output handler task
        let session_id = id.clone();
        let connected_clone = connected.clone();
        tokio::spawn(async move {
            Self::output_handler(
                session_id,
                output_rx,
                on_output,
                on_disconnect,
                connected_clone,
                output_broadcast_clone,
            )
            .await;
        });

        Ok(Self {
            id,
            connection,
            connected,
            output_broadcast,
            name,
        })
    }

    /// Handle output from the SSH connection
    async fn output_handler(
        session_id: String,
        mut output_rx: mpsc::UnboundedReceiver<Vec<u8>>,
        on_output: Box<dyn Fn(String) + Send + Sync>,
        on_disconnect: Box<dyn Fn(String) + Send + Sync>,
        connected: Arc<RwLock<bool>>,
        output_broadcast: broadcast::Sender<String>,
    ) {
        tracing::debug!("Starting output handler for session {}", session_id);

        while let Some(data) = output_rx.recv().await {
            // Convert bytes to string, handling potential encoding issues
            let text = String::from_utf8_lossy(&data).to_string();

            // Send to primary callback (GHOST terminal)
            on_output(text.clone());

            // Broadcast to any listeners (OMNIS, etc.)
            // Ignore errors if no listeners
            let _ = output_broadcast.send(text);
        }

        // Channel closed, mark as disconnected
        *connected.write().await = false;
        tracing::info!("Session {} disconnected", session_id);
        on_disconnect(session_id);
    }

    /// Get session ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Send input to the session
    pub async fn send_input(&self, data: &str) -> Result<(), GhostSshError> {
        if !*self.connected.read().await {
            return Err(GhostSshError::NotConnected);
        }

        let mut conn = self.connection.write().await;
        conn.send_data(data.as_bytes()).await
    }

    /// Resize the terminal
    pub async fn resize(&self, cols: u32, rows: u32) -> Result<(), GhostSshError> {
        if !*self.connected.read().await {
            return Err(GhostSshError::NotConnected);
        }

        let size = TerminalSize {
            cols,
            rows,
            width_px: cols * 10, // Approximate pixel width
            height_px: rows * 20, // Approximate pixel height
        };

        let mut conn = self.connection.write().await;
        conn.resize(size).await
    }

    /// Disconnect the session
    pub async fn disconnect(&self) -> Result<(), GhostSshError> {
        *self.connected.write().await = false;
        let mut conn = self.connection.write().await;
        conn.disconnect().await
    }

    /// Check if session is connected
    pub async fn is_connected(&self) -> bool {
        *self.connected.read().await
    }

    /// Get the connection name
    pub async fn get_name(&self) -> String {
        self.name.read().await.clone()
    }

    /// Set the connection name
    pub async fn set_name(&self, name: &str) {
        *self.name.write().await = name.to_string();
    }

    /// Subscribe to output broadcasts (for OMNIS and other listeners)
    pub fn subscribe_output(&self) -> broadcast::Receiver<String> {
        self.output_broadcast.subscribe()
    }

    /// Execute a command and collect output (for OMNIS)
    ///
    /// This sends the command to the shell and collects output for a specified duration
    /// or until a prompt pattern is detected. Output also appears in the GHOST terminal.
    pub async fn execute_command(&self, command: &str) -> Result<String, GhostSshError> {
        if !*self.connected.read().await {
            return Err(GhostSshError::NotConnected);
        }

        // Subscribe to output before sending command
        let mut output_rx = self.output_broadcast.subscribe();

        // Send command with newline
        let cmd_with_newline = format!("{}\n", command);
        {
            let mut conn = self.connection.write().await;
            conn.send_data(cmd_with_newline.as_bytes()).await?;
        }

        // Collect output with timeout
        let mut collected_output = String::new();
        let start = std::time::Instant::now();
        let max_duration = Duration::from_secs(60); // 60 second timeout

        // Common prompt patterns to detect command completion
        let prompt_patterns = [
            "> ", "# ", "$ ", "% ",
            // PAN-OS specific
            "> \r\n", ">\r\n", "> \n", ">\n",
        ];

        loop {
            // Check timeout
            if start.elapsed() > max_duration {
                tracing::warn!("Command execution timeout for: {}", command);
                break;
            }

            // Try to receive output with a short timeout
            match timeout(Duration::from_millis(500), output_rx.recv()).await {
                Ok(Ok(text)) => {
                    collected_output.push_str(&text);

                    // Check for prompt patterns indicating command completion
                    // We check if the output ends with a prompt after some initial output
                    if collected_output.len() > command.len() + 10 {
                        for pattern in &prompt_patterns {
                            if collected_output.ends_with(pattern) {
                                // Found prompt, command complete
                                return Ok(collected_output);
                            }
                        }
                    }
                }
                Ok(Err(_)) => {
                    // Broadcast channel lagged, continue
                    continue;
                }
                Err(_) => {
                    // Timeout on recv, check if we have enough output
                    if collected_output.len() > command.len() + 50 {
                        // We have some output, check if it looks complete
                        for pattern in &prompt_patterns {
                            if collected_output.ends_with(pattern) {
                                return Ok(collected_output);
                            }
                        }
                    }
                }
            }
        }

        Ok(collected_output)
    }
}
