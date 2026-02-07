//! GHOST SSH Client
//!
//! Low-level SSH client implementation using russh.

use async_trait::async_trait;
use russh::client::{self, Handler};
use russh::keys::key::PublicKey;
use russh::{ChannelId, Disconnect};
use std::sync::Arc;
use tokio::sync::mpsc;

use super::{SshConnectionConfig, GhostSshError, TerminalSize};
use super::known_hosts::get_known_hosts;

/// SSH client handler for russh
pub struct GhostSshClientHandler {
    output_tx: mpsc::UnboundedSender<Vec<u8>>,
    session_id: String,
    hostname: String,
    port: u16,
}

impl GhostSshClientHandler {
    pub fn new(
        session_id: String,
        hostname: String,
        port: u16,
        output_tx: mpsc::UnboundedSender<Vec<u8>>,
    ) -> Self {
        Self {
            output_tx,
            session_id,
            hostname,
            port,
        }
    }
}

#[async_trait]
impl Handler for GhostSshClientHandler {
    type Error = GhostSshError;

    async fn check_server_key(&mut self, key: &PublicKey) -> Result<bool, Self::Error> {
        // Use the known hosts manager if available
        if let Some(known_hosts) = get_known_hosts() {
            match known_hosts.should_accept(&self.hostname, self.port, key) {
                Ok(accepted) => {
                    if accepted {
                        tracing::info!(
                            "Host key verified for {}:{} (session {})",
                            self.hostname,
                            self.port,
                            self.session_id
                        );
                    }
                    Ok(accepted)
                }
                Err(error_msg) => {
                    tracing::error!(
                        "Host key verification failed for {}:{}: {}",
                        self.hostname,
                        self.port,
                        error_msg
                    );
                    Err(GhostSshError::HostKeyVerification(error_msg))
                }
            }
        } else {
            // Fallback: warn and accept if known_hosts not initialized
            // This maintains backwards compatibility but logs a warning
            tracing::warn!(
                "Known hosts manager not initialized - accepting key for {}:{} (session {}). \
                 Initialize known_hosts for secure host key verification.",
                self.hostname,
                self.port,
                self.session_id
            );
            Ok(true)
        }
    }

    async fn data(
        &mut self,
        _channel: ChannelId,
        data: &[u8],
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        // Forward received data to the output channel
        let _ = self.output_tx.send(data.to_vec());
        Ok(())
    }

    async fn extended_data(
        &mut self,
        _channel: ChannelId,
        _ext: u32,
        data: &[u8],
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        // Forward stderr data
        let _ = self.output_tx.send(data.to_vec());
        Ok(())
    }

    async fn channel_eof(
        &mut self,
        channel: ChannelId,
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        tracing::debug!(
            "Channel {:?} EOF for session {}",
            channel,
            self.session_id
        );
        Ok(())
    }

    async fn channel_close(
        &mut self,
        channel: ChannelId,
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        tracing::debug!(
            "Channel {:?} closed for session {}",
            channel,
            self.session_id
        );
        Ok(())
    }
}

/// SSH connection manager for a single connection
pub struct GhostSshConnection {
    session_id: String,
    config: SshConnectionConfig,
    handle: Option<client::Handle<GhostSshClientHandler>>,
    channel: Option<Arc<tokio::sync::Mutex<Option<russh::Channel<russh::client::Msg>>>>>,
    channel_id: Option<ChannelId>,
    output_tx: mpsc::UnboundedSender<Vec<u8>>,
    output_rx: Option<mpsc::UnboundedReceiver<Vec<u8>>>,
}

impl std::fmt::Debug for GhostSshConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GhostSshConnection")
            .field("session_id", &self.session_id)
            .field("config", &self.config)
            .field("handle", &if self.handle.is_some() { "Some(Handle)" } else { "None" })
            .field("channel_id", &self.channel_id)
            .finish()
    }
}

impl GhostSshConnection {
    pub fn new(session_id: String, config: SshConnectionConfig) -> Self {
        let (output_tx, output_rx) = mpsc::unbounded_channel();

        Self {
            session_id,
            config,
            handle: None,
            channel: None,
            channel_id: None,
            output_tx,
            output_rx: Some(output_rx),
        }
    }

    /// Connect to the SSH server
    pub async fn connect(&mut self) -> Result<(), GhostSshError> {
        let russh_config = Arc::new(super::algorithms::build_algorithm_config(
            &self.config.algorithm_preferences,
        ));

        let addr = format!("{}:{}", self.config.host, self.config.port);

        tracing::info!("Connecting to {} as {} (session: {})", addr, self.config.username, self.session_id);

        let handler = GhostSshClientHandler::new(
            self.session_id.clone(),
            self.config.host.clone(),
            self.config.port,
            self.output_tx.clone(),
        );

        tracing::debug!("Establishing TCP connection to {}", addr);
        let handle = russh::client::connect(russh_config, &addr, handler)
            .await
            .map_err(|e| {
                tracing::error!("Failed to connect to {}: {}", addr, e);
                GhostSshError::Connection(e.to_string())
            })?;

        tracing::info!("TCP connection established, starting SSH handshake");
        self.handle = Some(handle);

        // Authenticate
        tracing::debug!("Starting authentication");
        self.authenticate().await?;
        tracing::info!("Authentication successful");

        // Request PTY and shell
        tracing::debug!("Requesting PTY and shell");
        self.request_shell(TerminalSize::default()).await?;

        tracing::info!("SSH connection fully established for session {}", self.session_id);
        Ok(())
    }

    /// Authenticate with the server
    async fn authenticate(&mut self) -> Result<(), GhostSshError> {
        let handle = self
            .handle
            .as_mut()
            .ok_or(GhostSshError::NotConnected)?;

        match &self.config.auth {
            super::AuthMethod::Password(password) => {
                let auth_result = handle
                    .authenticate_password(&self.config.username, password)
                    .await
                    .map_err(|e| GhostSshError::Authentication(e.to_string()))?;

                if !auth_result {
                    return Err(GhostSshError::Authentication("Password authentication failed".into()));
                }
            }
            super::AuthMethod::PublicKey {
                private_key_path,
                passphrase,
            } => {
                let key_pair = if let Some(pass) = passphrase {
                    russh_keys::load_secret_key(private_key_path, Some(pass))
                        .map_err(|e| GhostSshError::KeyLoad(e.to_string()))?
                } else {
                    russh_keys::load_secret_key(private_key_path, None)
                        .map_err(|e| GhostSshError::KeyLoad(e.to_string()))?
                };

                let auth_result = handle
                    .authenticate_publickey(&self.config.username, Arc::new(key_pair))
                    .await
                    .map_err(|e| GhostSshError::Authentication(e.to_string()))?;

                if !auth_result {
                    return Err(GhostSshError::Authentication("Public key authentication failed".into()));
                }
            }
            super::AuthMethod::Agent => {
                // TODO: Implement SSH agent authentication
                return Err(GhostSshError::Authentication(
                    "SSH agent authentication not yet implemented".into(),
                ));
            }
        }

        tracing::info!("Successfully authenticated to {}", self.config.host);
        Ok(())
    }

    /// Request a PTY and shell
    async fn request_shell(&mut self, size: TerminalSize) -> Result<(), GhostSshError> {
        let handle = self
            .handle
            .as_mut()
            .ok_or(GhostSshError::NotConnected)?;

        let channel = handle
            .channel_open_session()
            .await
            .map_err(|e| GhostSshError::Channel(e.to_string()))?;

        let channel_id = channel.id();

        // Request PTY
        channel
            .request_pty(
                false,
                "xterm-256color",
                size.cols,
                size.rows,
                size.width_px,
                size.height_px,
                &[],
            )
            .await
            .map_err(|e| GhostSshError::Channel(e.to_string()))?;

        // Set environment variables
        for (key, value) in &self.config.environment_vars {
            let _ = channel.set_env(false, key, value).await;
        }

        // Request shell
        channel
            .request_shell(false)
            .await
            .map_err(|e| GhostSshError::Channel(e.to_string()))?;

        self.channel_id = Some(channel_id);

        // Store the channel reference for later use
        self.channel = Some(Arc::new(tokio::sync::Mutex::new(Some(channel))));

        // Execute startup command if specified
        if let Some(cmd) = &self.config.startup_command {
            if !cmd.is_empty() {
                let cmd_bytes = format!("{}\n", cmd);
                if let Some(channel_arc) = &self.channel {
                    let mut channel_guard = channel_arc.lock().await;
                    if let Some(ref mut ch) = *channel_guard {
                        ch.data(cmd_bytes.as_bytes())
                            .await
                            .map_err(|e| GhostSshError::Channel(e.to_string()))?;
                    }
                }
            }
        }

        tracing::info!("Shell session established for {}", self.session_id);
        Ok(())
    }

    /// Send data to the remote shell
    pub async fn send_data(&mut self, data: &[u8]) -> Result<(), GhostSshError> {
        let channel_arc = self
            .channel
            .as_ref()
            .ok_or(GhostSshError::NoChannel)?;

        // Get the channel from the Arc
        let mut channel_guard = channel_arc.lock().await;
        let channel = channel_guard
            .as_mut()
            .ok_or_else(|| GhostSshError::Channel("Channel not available".to_string()))?;

        // Send data using a cursor
        use std::io::Cursor;
        let cursor = Cursor::new(data);
        channel
            .data(cursor)
            .await
            .map_err(|e| GhostSshError::Channel(e.to_string()))?;

        Ok(())
    }

    /// Resize the PTY
    pub async fn resize(&mut self, _size: TerminalSize) -> Result<(), GhostSshError> {
        let _handle = self
            .handle
            .as_mut()
            .ok_or(GhostSshError::NotConnected)?;

        let _channel_id = self.channel_id.ok_or(GhostSshError::NoChannel)?;

        // Resize using the channel's window_change method
        // Note: This requires getting the channel from the handle
        // For now, we'll use a workaround by sending a resize command
        // TODO: Implement proper PTY resize when russh API supports it
        tracing::warn!("PTY resize requested but not fully implemented");
        Ok(())
    }

    /// Disconnect from the server
    pub async fn disconnect(&mut self) -> Result<(), GhostSshError> {
        if let Some(handle) = self.handle.take() {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "User disconnected", "en")
                .await;
        }
        self.channel = None;
        self.channel_id = None;
        tracing::info!("Disconnected session {}", self.session_id);
        Ok(())
    }

    /// Take the output receiver
    pub fn take_output_receiver(&mut self) -> Option<mpsc::UnboundedReceiver<Vec<u8>>> {
        self.output_rx.take()
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.handle.is_some() && self.channel.is_some() && self.channel_id.is_some()
    }
}
