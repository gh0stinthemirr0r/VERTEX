//! SSH connection trait and russh implementation

use async_trait::async_trait;
use russh::client;
use russh_keys::key;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::error::{Error, Result};
use crate::ssh::credentials::{AuthMethod, ConnectionConfig};

/// Trait for SSH connections (for testability)
#[async_trait]
pub trait SshConnection: Send + Sync {
    /// Execute a command and return the output
    async fn execute(&self, command: &str) -> Result<CommandOutput>;

    /// Execute a command with custom timeout
    async fn execute_with_timeout(&self, command: &str, timeout_secs: u64) -> Result<CommandOutput>;

    /// Check if connection is still alive
    async fn is_connected(&self) -> bool;

    /// Close the connection
    async fn close(&self) -> Result<()>;

    /// Get connection info
    fn info(&self) -> ConnectionInfo;
}

/// Output from a command execution
#[derive(Debug, Clone)]
pub struct CommandOutput {
    /// Standard output
    pub stdout: String,
    /// Standard error
    pub stderr: String,
    /// Exit code (0 = success)
    pub exit_code: i32,
    /// Execution duration in milliseconds
    pub duration_ms: u64,
}

impl CommandOutput {
    /// Check if command succeeded
    pub fn success(&self) -> bool {
        self.exit_code == 0
    }

    /// Get combined output
    pub fn combined(&self) -> String {
        if self.stderr.is_empty() {
            self.stdout.clone()
        } else {
            format!("{}\n{}", self.stdout, self.stderr)
        }
    }
}

/// Connection information
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub connected_at: chrono::DateTime<chrono::Utc>,
}

/// Russh-based SSH connection implementation
pub struct RusshConnection {
    config: ConnectionConfig,
    session: Arc<Mutex<Option<client::Handle<ClientHandler>>>>,
    info: ConnectionInfo,
}

impl RusshConnection {
    /// Connect to an SSH server
    pub async fn connect(config: ConnectionConfig) -> Result<Self> {
        let russh_config = Arc::new(client::Config {
            inactivity_timeout: Some(std::time::Duration::from_secs(config.keepalive_interval_secs)),
            keepalive_interval: Some(std::time::Duration::from_secs(config.keepalive_interval_secs)),
            keepalive_max: 3,
            ..Default::default()
        });

        let addr = format!("{}:{}", config.host, config.port);

        // Connect with timeout
        let connect_future = client::connect(
            russh_config,
            &addr,
            ClientHandler,
        );

        let mut session = tokio::time::timeout(
            std::time::Duration::from_secs(config.connection_timeout_secs),
            connect_future,
        )
        .await
        .map_err(|_| Error::timeout("Connection timeout", config.connection_timeout_secs * 1000))?
        .map_err(|e| Error::ssh(format!("Connection failed: {}", e)))?;

        // Authenticate
        let authenticated = match &config.auth_method {
            AuthMethod::Password { password } => {
                session.authenticate_password(&config.username, password.expose()).await
                    .map_err(|e| Error::auth(format!("Password auth failed: {}", e)))?
            }
            AuthMethod::Key { private_key, passphrase } => {
                let key_pair = if let Some(pass) = passphrase {
                    russh_keys::decode_secret_key(private_key.expose(), Some(pass.expose()))
                        .map_err(|e| Error::auth(format!("Key decode failed: {}", e)))?
                } else {
                    russh_keys::decode_secret_key(private_key.expose(), None)
                        .map_err(|e| Error::auth(format!("Key decode failed: {}", e)))?
                };
                session.authenticate_publickey(&config.username, Arc::new(key_pair)).await
                    .map_err(|e| Error::auth(format!("Key auth failed: {}", e)))?
            }
            AuthMethod::KeyboardInteractive => {
                return Err(Error::auth("Keyboard-interactive not implemented"));
            }
        };

        if !authenticated {
            return Err(Error::auth("Authentication failed"));
        }

        let info = ConnectionInfo {
            host: config.host.clone(),
            port: config.port,
            username: config.username.clone(),
            connected_at: chrono::Utc::now(),
        };

        Ok(Self {
            config,
            session: Arc::new(Mutex::new(Some(session))),
            info,
        })
    }
}

#[async_trait]
impl SshConnection for RusshConnection {
    async fn execute(&self, command: &str) -> Result<CommandOutput> {
        self.execute_with_timeout(command, self.config.command_timeout_secs).await
    }

    async fn execute_with_timeout(&self, command: &str, timeout_secs: u64) -> Result<CommandOutput> {
        let start = std::time::Instant::now();

        let session_guard = self.session.lock().await;
        let session = session_guard.as_ref()
            .ok_or_else(|| Error::session("Connection closed"))?;

        // Open channel
        let mut channel = session.channel_open_session().await
            .map_err(|e| Error::ssh(format!("Channel open failed: {}", e)))?;

        // Execute command
        channel.exec(true, command).await
            .map_err(|e| Error::command_with_text(format!("Exec failed: {}", e), command))?;

        // Collect output with timeout
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut exit_code = 0i32;

        let collect_output = async {
            loop {
                match channel.wait().await {
                    Some(russh::ChannelMsg::Data { data }) => {
                        stdout.extend_from_slice(&data);
                    }
                    Some(russh::ChannelMsg::ExtendedData { data, ext }) => {
                        if ext == 1 {
                            stderr.extend_from_slice(&data);
                        }
                    }
                    Some(russh::ChannelMsg::ExitStatus { exit_status }) => {
                        exit_code = exit_status as i32;
                    }
                    Some(russh::ChannelMsg::Eof) | None => break,
                    _ => {}
                }
            }
        };

        tokio::time::timeout(
            std::time::Duration::from_secs(timeout_secs),
            collect_output,
        )
        .await
        .map_err(|_| Error::timeout("Command timeout", timeout_secs * 1000))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(CommandOutput {
            stdout: String::from_utf8_lossy(&stdout).to_string(),
            stderr: String::from_utf8_lossy(&stderr).to_string(),
            exit_code,
            duration_ms,
        })
    }

    async fn is_connected(&self) -> bool {
        let session_guard = self.session.lock().await;
        session_guard.is_some()
    }

    async fn close(&self) -> Result<()> {
        let mut session_guard = self.session.lock().await;
        if let Some(session) = session_guard.take() {
            session.disconnect(russh::Disconnect::ByApplication, "", "en-US").await
                .map_err(|e| Error::ssh(format!("Disconnect failed: {}", e)))?;
        }
        Ok(())
    }

    fn info(&self) -> ConnectionInfo {
        self.info.clone()
    }
}

/// Client handler for russh
struct ClientHandler;

#[async_trait]
impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &key::PublicKey
    ) -> std::result::Result<bool, Self::Error> {
        // Accept all keys (in production, implement proper key verification)
        Ok(true)
    }
}
