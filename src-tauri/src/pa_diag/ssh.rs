//! ═══════════════════════════════════════════════════════════════════════════════════════════════
//! PA-DIAGNOSTICS - Enterprise SSH Client for Palo Alto Networks Firewalls
//! ═══════════════════════════════════════════════════════════════════════════════════════════════
//!
//! Production-grade async SSH implementation using `russh` with:
//!
//! ## Features
//! - Lazy-compiled regex patterns for performance
//! - Complete CLI initialization (pager, scripting mode, confirmation prompts)
//! - Robust pager detection and handling
//! - HA-aware prompt detection
//! - Secure credential handling with secrecy crate
//! - Automatic reconnection with exponential backoff
//! - Firewall info caching

use async_trait::async_trait;
use futures::future::join_all;
use log::{debug, info, warn};
use once_cell::sync::Lazy;
use regex::Regex;
use russh::client::{self, Config, Handle, Handler};
use russh::keys::key::PublicKey;
use russh::{Channel, ChannelMsg, Disconnect};
use secrecy::{ExposeSecret, Secret};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::{Mutex, Semaphore};
use tokio::time::{timeout, Instant};

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// LAZY-COMPILED REGEX PATTERNS
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// ANSI escape sequence patterns - compiled once at startup
static ANSI_ESCAPE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\x1b\[[0-9;]*[a-zA-Z]|\x1b\][^\x07]*\x07|\x1b[PX^_].*?\x1b\\|\x1b[\(\)].|\x1b[NOc]")
        .expect("Invalid ANSI regex")
});

/// Terminal control sequence patterns
static TERMINAL_CONTROL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\[K|\[H|\[\d+;\d+H|\[\??\d+[hl]|\x07|\x08")
        .expect("Invalid terminal control regex")
});

/// SGR (Select Graphic Rendition) sequence patterns
static SGR_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\[\d*m|\[4m|\[0m|\[1m|\[7m")
        .expect("Invalid SGR regex")
});

/// Backspace sequence pattern
static BACKSPACE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r".\x08")
        .expect("Invalid backspace regex")
});

/// General prompt detection (combines all PAN-OS patterns)
static GENERAL_PROMPT_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"[\w\-\.@]+(?:\((?:active|passive|active-primary|active-secondary|tentative|non-functional|suspended|initializing|edit[^)]*)\))?[>#]\s*$")
        .expect("Invalid general prompt regex")
});

/// HA-aware prompt patterns
static HA_PROMPT_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"[\w\-\.]+@[\w\-\.]+\((?:active|passive|active-primary|active-secondary|tentative|non-functional|suspended|initializing)\)[>#]\s*$")
        .expect("Invalid HA prompt regex")
});

/// Pager percentage indicator (e.g., "50%", "lines 1-50")
static PAGER_PERCENT_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^\d+%$|^lines\s+\d+-\d+")
        .expect("Invalid pager percent regex")
});

/// Hostname extraction from system info
static HOSTNAME_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"hostname:\s*(\S+)")
        .expect("Invalid hostname regex")
});

/// PAN-OS version extraction
static PANOS_VERSION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"sw-version:\s*(\S+)")
        .expect("Invalid PAN-OS version regex")
});

/// Model extraction
static MODEL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"model:\s*(\S+)")
        .expect("Invalid model regex")
});

/// Serial number extraction
static SERIAL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"serial:\s*(\S+)")
        .expect("Invalid serial regex")
});

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// CONSTANTS
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Default PTY dimensions (width x height) - wide for PAN-OS output
pub const DEFAULT_PTY_WIDTH: u32 = 500;
pub const DEFAULT_PTY_HEIGHT: u32 = 100;

/// Output buffer initial capacity
pub const OUTPUT_BUFFER_CAPACITY: usize = 65536;

/// Read poll interval
pub const READ_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Post-command delay for output settling
pub const POST_COMMAND_DELAY: Duration = Duration::from_millis(100);

/// Maximum empty reads before assuming output complete
pub const MAX_EMPTY_READS: u32 = 50;

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// ERROR TYPES
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// SSH Connection Errors
#[derive(Error, Debug)]
pub enum SshError {
    #[error("Connection failed to {host}:{port}: {reason}")]
    ConnectionFailed {
        host: String,
        port: u16,
        reason: String,
    },

    #[error("Connection timeout after {0:?}")]
    ConnectionTimeout(Duration),

    #[error("Authentication failed for user '{username}': {reason}")]
    AuthenticationFailed { username: String, reason: String },

    #[error("Invalid credentials for user '{0}'")]
    InvalidCredentials(String),

    #[error("Session disconnected unexpectedly: {0}")]
    SessionDisconnected(String),

    #[error("Channel operation failed: {0}")]
    ChannelError(String),

    #[error("Shell initialization failed: {0}")]
    ShellInitFailed(String),

    #[error("Command execution failed: {0}")]
    CommandFailed(String),

    #[error("Command timeout after {0:?}")]
    CommandTimeout(Duration),

    #[error("PAN-OS CLI initialization failed: {0}")]
    PanosInitFailed(String),

    #[error("Not connected to firewall")]
    NotConnected,

    #[error("Already connected to {0}")]
    AlreadyConnected(String),
}

impl SshError {
    /// Check if this error is recoverable via retry
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            SshError::ConnectionTimeout(_)
                | SshError::SessionDisconnected(_)
                | SshError::CommandTimeout(_)
                | SshError::ChannelError(_)
        )
    }

    /// Check if this error indicates authentication issues
    #[allow(dead_code)]
    pub fn is_auth_error(&self) -> bool {
        matches!(
            self,
            SshError::AuthenticationFailed { .. } | SshError::InvalidCredentials(_)
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// CREDENTIALS & SECURITY
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Secure credentials container with automatic memory protection
#[derive(Clone)]
pub struct Credentials {
    /// Username for authentication
    pub username: String,
    /// Password wrapped in Secret for automatic zeroing
    password: Secret<String>,
}

impl Credentials {
    /// Create new password-based credentials
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: Secret::new(password.into()),
        }
    }

    /// Securely access password
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }
}

// Never log credentials
impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// SSH CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Configuration for SSH connections
#[derive(Clone, Debug)]
pub struct SshConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub connection_timeout: Duration,
    #[allow(dead_code)]
    pub command_timeout: Duration,
    pub max_retries: u32,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            username: String::new(),
            password: String::new(),
            connection_timeout: Duration::from_secs(30),
            command_timeout: Duration::from_secs(120),
            max_retries: 3,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// CONNECTION STATE
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Connection state machine
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Handshaking,
    Authenticating,
    Initializing,
    Connected,
    Reconnecting { attempt: u32 },
    Error { message: String, recoverable: bool },
}

impl ConnectionState {
    /// Check if state represents an active connection
    pub fn is_connected(&self) -> bool {
        matches!(self, ConnectionState::Connected)
    }

    /// Check if state represents a connecting phase
    #[allow(dead_code)]
    pub fn is_connecting(&self) -> bool {
        matches!(
            self,
            ConnectionState::Connecting
                | ConnectionState::Handshaking
                | ConnectionState::Authenticating
                | ConnectionState::Initializing
                | ConnectionState::Reconnecting { .. }
        )
    }
}

impl std::fmt::Display for ConnectionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectionState::Disconnected => write!(f, "Disconnected"),
            ConnectionState::Connecting => write!(f, "Connecting"),
            ConnectionState::Handshaking => write!(f, "Handshaking"),
            ConnectionState::Authenticating => write!(f, "Authenticating"),
            ConnectionState::Initializing => write!(f, "Initializing"),
            ConnectionState::Connected => write!(f, "Connected"),
            ConnectionState::Reconnecting { attempt } => {
                write!(f, "Reconnecting (attempt {})", attempt)
            }
            ConnectionState::Error { message, .. } => write!(f, "Error: {}", message),
        }
    }
}

/// PAN-OS CLI prompt types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PromptType {
    /// Operational mode: user@hostname>
    Operational,
    /// Configure mode: user@hostname#
    Configure,
    /// Nested configure mode: user@hostname(edit xxx)#
    ConfigureNested { context: String },
    /// HA-aware prompt with state indicator
    HighAvailability { state: String, is_config: bool },
    /// Unknown/unrecognized prompt
    Unknown,
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// FIREWALL INFO
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Cached firewall information
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirewallInfo {
    /// Hostname from system info
    pub hostname: Option<String>,
    /// PAN-OS version
    pub panos_version: Option<String>,
    /// Hardware model
    pub model: Option<String>,
    /// Serial number
    pub serial: Option<String>,
}

impl FirewallInfo {
    /// Parse system info output to extract firewall details
    pub fn from_system_info(output: &str) -> Self {
        let mut info = Self::default();

        if let Some(caps) = HOSTNAME_RE.captures(output) {
            info.hostname = caps.get(1).map(|m| m.as_str().to_string());
        }
        if let Some(caps) = PANOS_VERSION_RE.captures(output) {
            info.panos_version = caps.get(1).map(|m| m.as_str().to_string());
        }
        if let Some(caps) = MODEL_RE.captures(output) {
            info.model = caps.get(1).map(|m| m.as_str().to_string());
        }
        if let Some(caps) = SERIAL_RE.captures(output) {
            info.serial = caps.get(1).map(|m| m.as_str().to_string());
        }

        info
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// SSH HANDLER
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Russh client handler
#[derive(Clone)]
struct SshClientHandler {
    host: String,
}

impl SshClientHandler {
    fn new(host: String) -> Self {
        Self { host }
    }
}

#[async_trait]
impl Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKey,
    ) -> Result<bool, Self::Error> {
        // Trust on first use - accept any key
        debug!("Accepting host key for {} (TOFU policy)", self.host);
        Ok(true)
    }

    async fn data(
        &mut self,
        _channel: russh::ChannelId,
        _data: &[u8],
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// COMMAND OUTPUT
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Command execution output
#[derive(Debug, Clone)]
pub struct CommandOutput {
    #[allow(dead_code)]
    pub command: String,
    pub output: String,
    pub duration: Duration,
    #[allow(dead_code)]
    pub success: bool,
    #[allow(dead_code)]
    pub pager_handled: bool,
}

impl CommandOutput {
    /// Check if output contains PAN-OS error indicators
    #[allow(dead_code)]
    pub fn has_panos_error(&self) -> bool {
        let error_patterns = [
            "Invalid syntax",
            "Unknown command",
            "Incomplete command",
            "Server error",
            "Permission denied",
            "Access denied",
            "not found",
            "does not exist",
        ];

        error_patterns.iter().any(|p| self.output.contains(p))
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// MAIN SSH CLIENT
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Palo Alto SSH Client - Native Async
pub struct PaloAltoSshClient {
    config: SshConfig,
    credentials: Credentials,
    session: Option<Handle<SshClientHandler>>,
    channel: Option<Channel<client::Msg>>,
    state: ConnectionState,
    firewall_info: FirewallInfo,
    current_prompt: PromptType,
}

impl PaloAltoSshClient {
    // ═══════════════════════════════════════════════════════════════════════════════════════════
    // CONSTRUCTION
    // ═══════════════════════════════════════════════════════════════════════════════════════════

    /// Create a new SSH client instance
    pub fn new(config: SshConfig) -> Self {
        let credentials = Credentials::new(config.username.clone(), config.password.clone());
        Self {
            config,
            credentials,
            session: None,
            channel: None,
            state: ConnectionState::Disconnected,
            firewall_info: FirewallInfo::default(),
            current_prompt: PromptType::Unknown,
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════════════════════
    // TEXT PROCESSING
    // ═══════════════════════════════════════════════════════════════════════════════════════════

    /// Strip ANSI escape sequences and terminal artifacts from output
    pub fn strip_ansi(text: &str) -> String {
        let mut result = ANSI_ESCAPE_RE.replace_all(text, "").to_string();
        result = TERMINAL_CONTROL_RE.replace_all(&result, "").to_string();
        result = SGR_RE.replace_all(&result, "").to_string();

        // Handle carriage returns
        result = result.replace("\r\n", "\n");
        result = result.replace('\r', "");

        // Remove backspace sequences iteratively
        while result.contains('\x08') {
            result = BACKSPACE_RE.replace_all(&result, "").to_string();
        }

        result
    }

    /// Detect prompt type from output
    pub fn detect_prompt(output: &str) -> PromptType {
        let clean = Self::strip_ansi(output);
        let trimmed = clean.trim_end();

        // Check for HA-aware prompts first
        if HA_PROMPT_RE.is_match(trimmed) {
            if let Some(start) = trimmed.rfind('(') {
                if let Some(end) = trimmed.rfind(')') {
                    let state = &trimmed[start + 1..end];
                    let is_config = trimmed.ends_with('#');
                    return PromptType::HighAvailability {
                        state: state.to_string(),
                        is_config,
                    };
                }
            }
        }

        // Check for nested configure mode
        if trimmed.contains("(edit") && trimmed.ends_with('#') {
            if let Some(start) = trimmed.rfind('(') {
                if let Some(end) = trimmed.rfind(')') {
                    let context = &trimmed[start + 1..end];
                    return PromptType::ConfigureNested {
                        context: context.to_string(),
                    };
                }
            }
        }

        // Check for configure mode
        if trimmed.ends_with('#') && trimmed.contains('@') {
            return PromptType::Configure;
        }

        // Check for operational mode
        if trimmed.ends_with('>') && trimmed.contains('@') {
            return PromptType::Operational;
        }

        PromptType::Unknown
    }

    /// Check if output contains a valid prompt
    pub fn has_prompt(output: &str) -> bool {
        let clean = Self::strip_ansi(output);
        GENERAL_PROMPT_RE.is_match(&clean)
    }

    /// Check if output indicates a pager is waiting for input
    pub fn is_pager_prompt(output: &str) -> bool {
        let clean = Self::strip_ansi(output);

        // Get the last non-empty line
        let last_line = clean
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim()
            .to_lowercase();

        // Pager detection - various patterns
        last_line == ":"
            || last_line == "(end)"
            || last_line.ends_with(" (end)")
            || last_line == "--more--"
            || last_line.ends_with("--more--")
            || last_line == "more"
            || last_line.ends_with("more")
            || last_line.contains("--more--")
            || PAGER_PERCENT_RE.is_match(&last_line)
    }

    // ═══════════════════════════════════════════════════════════════════════════════════════════
    // CONNECTION MANAGEMENT
    // ═══════════════════════════════════════════════════════════════════════════════════════════

    /// Connect to the firewall with retry logic
    pub async fn connect(&mut self) -> Result<(), SshError> {
        // Check current state
        if self.state.is_connected() {
            return Err(SshError::AlreadyConnected(self.config.host.clone()));
        }

        let mut last_error: Option<SshError> = None;

        for attempt in 1..=self.config.max_retries {
            info!(
                "Connection attempt {}/{} to {}:{}",
                attempt, self.config.max_retries, self.config.host, self.config.port
            );

            self.state = if attempt == 1 {
                ConnectionState::Connecting
            } else {
                ConnectionState::Reconnecting { attempt }
            };

            match self.try_connect().await {
                Ok(()) => {
                    self.state = ConnectionState::Connected;
                    info!(
                        "Successfully connected to {} ({})",
                        self.config.host,
                        self.firewall_info.hostname.as_deref().unwrap_or("unknown")
                    );
                    return Ok(());
                }
                Err(e) => {
                    warn!("Connection attempt {} failed: {}", attempt, e);
                    last_error = Some(e);

                    // Clean up partial connection state
                    self.cleanup_connection().await;

                    if attempt < self.config.max_retries {
                        // Exponential backoff
                        let delay = Duration::from_secs(2u64.pow(attempt));
                        debug!("Waiting {:?} before retry", delay);
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        let error = last_error.unwrap_or_else(|| SshError::ConnectionFailed {
            host: self.config.host.clone(),
            port: self.config.port,
            reason: "Unknown error".into(),
        });

        self.state = ConnectionState::Error {
            message: error.to_string(),
            recoverable: error.is_recoverable(),
        };

        Err(error)
    }

    /// Internal connection attempt
    async fn try_connect(&mut self) -> Result<(), SshError> {
        // Create russh configuration
        let ssh_config = Config {
            inactivity_timeout: Some(Duration::from_secs(600)),
            keepalive_interval: Some(Duration::from_secs(30)),
            keepalive_max: 3,
            ..Default::default()
        };

        let config = Arc::new(ssh_config);
        let handler = SshClientHandler::new(self.config.host.clone());

        // Connect with timeout
        self.state = ConnectionState::Handshaking;
        let addr = format!("{}:{}", self.config.host, self.config.port);

        debug!("Establishing TCP connection to {}", addr);

        let mut session = match timeout(
            self.config.connection_timeout,
            client::connect(config, &addr, handler),
        )
        .await
        {
            Ok(Ok(session)) => {
                debug!("TCP connection established");
                session
            }
            Ok(Err(e)) => {
                return Err(SshError::ConnectionFailed {
                    host: self.config.host.clone(),
                    port: self.config.port,
                    reason: e.to_string(),
                });
            }
            Err(_) => {
                return Err(SshError::ConnectionTimeout(self.config.connection_timeout));
            }
        };

        // Authenticate
        self.state = ConnectionState::Authenticating;
        info!("Authenticating as user: {}", self.credentials.username);

        let auth_result = session
            .authenticate_password(&self.credentials.username, self.credentials.password())
            .await
            .map_err(|e| SshError::AuthenticationFailed {
                username: self.credentials.username.clone(),
                reason: e.to_string(),
            })?;

        if !auth_result {
            return Err(SshError::InvalidCredentials(
                self.credentials.username.clone(),
            ));
        }

        info!("Authentication successful");
        self.session = Some(session);

        // Open shell channel
        self.state = ConnectionState::Initializing;
        self.open_shell_channel().await?;

        // Initialize PAN-OS session
        self.initialize_panos_session().await?;

        // Fetch firewall info
        self.refresh_firewall_info().await?;

        Ok(())
    }

    /// Open an interactive shell channel with PTY
    async fn open_shell_channel(&mut self) -> Result<(), SshError> {
        let session = self.session.as_ref().ok_or(SshError::NotConnected)?;

        debug!("Opening session channel");
        let channel = session
            .channel_open_session()
            .await
            .map_err(|e| SshError::ChannelError(format!("Failed to open channel: {}", e)))?;

        // Request PTY with wide dimensions for PAN-OS output
        debug!(
            "Requesting PTY ({}x{})",
            DEFAULT_PTY_WIDTH, DEFAULT_PTY_HEIGHT
        );
        channel
            .request_pty(
                false,
                "xterm-256color",
                DEFAULT_PTY_WIDTH,
                DEFAULT_PTY_HEIGHT,
                0,
                0,
                &[],
            )
            .await
            .map_err(|e| SshError::ChannelError(format!("PTY request failed: {}", e)))?;

        // Start shell
        debug!("Starting shell");
        channel
            .request_shell(false)
            .await
            .map_err(|e| SshError::ShellInitFailed(format!("Shell request failed: {}", e)))?;

        self.channel = Some(channel);

        // Wait for initial prompt
        debug!("Waiting for initial prompt");
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ = self.read_until_prompt(Duration::from_secs(10)).await;

        Ok(())
    }

    /// Initialize PAN-OS session with required CLI settings
    async fn initialize_panos_session(&mut self) -> Result<(), SshError> {
        info!("Initializing PAN-OS CLI for automation...");

        // Critical: Disable pagination FIRST
        self.execute_raw("set cli pager off", Duration::from_secs(10))
            .await
            .map_err(|e| SshError::PanosInitFailed(format!("Failed to disable pager: {}", e)))?;

        // Enable scripting mode to suppress interactive prompts
        self.execute_raw("set cli scripting-mode on", Duration::from_secs(10))
            .await
            .map_err(|e| {
                SshError::PanosInitFailed(format!("Failed to enable scripting mode: {}", e))
            })?;

        // Disable confirmation prompts (may fail on older PAN-OS)
        if let Err(e) = self
            .execute_raw("set cli confirmation-prompt off", Duration::from_secs(10))
            .await
        {
            warn!("Failed to disable confirmation prompts (may be older PAN-OS): {}", e);
        }

        // Set terminal type to dumb for cleaner output
        let _ = self
            .execute_raw("set cli terminal type dumb", Duration::from_secs(10))
            .await;

        info!("PAN-OS CLI initialized successfully");
        Ok(())
    }

    /// Refresh firewall information
    async fn refresh_firewall_info(&mut self) -> Result<(), SshError> {
        debug!("Fetching firewall system info");

        let output = self
            .execute_raw("show system info", Duration::from_secs(30))
            .await?;

        self.firewall_info = FirewallInfo::from_system_info(&output);

        if let Some(ref hostname) = self.firewall_info.hostname {
            info!("Connected to firewall: {}", hostname);
        }
        if let Some(ref version) = self.firewall_info.panos_version {
            info!("PAN-OS version: {}", version);
        }
        if let Some(ref model) = self.firewall_info.model {
            info!("Model: {}", model);
        }

        Ok(())
    }

    /// Clean up connection resources
    async fn cleanup_connection(&mut self) {
        if let Some(channel) = self.channel.take() {
            let _ = channel.eof().await;
            let _ = channel.close().await;
        }

        if let Some(session) = self.session.take() {
            let _ = session
                .disconnect(Disconnect::ByApplication, "Cleanup", "en")
                .await;
        }

        self.current_prompt = PromptType::Unknown;
    }

    /// Disconnect from the firewall
    pub async fn disconnect(&mut self) {
        info!("Disconnecting from firewall");

        if let Some(channel) = self.channel.take() {
            debug!("Closing channel");
            let _ = channel.eof().await;
            tokio::time::sleep(Duration::from_millis(100)).await;
            let _ = channel.close().await;
        }

        if let Some(session) = self.session.take() {
            debug!("Disconnecting session");
            let _ = session
                .disconnect(Disconnect::ByApplication, "Client disconnecting", "en")
                .await;
        }

        self.state = ConnectionState::Disconnected;
        self.current_prompt = PromptType::Unknown;

        info!("Disconnected");
    }

    // ═══════════════════════════════════════════════════════════════════════════════════════════
    // OUTPUT READING
    // ═══════════════════════════════════════════════════════════════════════════════════════════

    /// Read output until a prompt is detected, handling pagers automatically
    async fn read_until_prompt(&mut self, timeout_duration: Duration) -> Result<String, SshError> {
        let channel = self.channel.as_mut().ok_or(SshError::NotConnected)?;
        let start = Instant::now();
        let mut output = String::with_capacity(OUTPUT_BUFFER_CAPACITY);
        let _pager_handled = false;
        let mut consecutive_empty_reads = 0u32;

        while start.elapsed() < timeout_duration {
            match timeout(READ_POLL_INTERVAL, channel.wait()).await {
                Ok(Some(msg)) => {
                    consecutive_empty_reads = 0;

                    match msg {
                        ChannelMsg::Data { data } => {
                            let chunk = String::from_utf8_lossy(&data);
                            output.push_str(&chunk);

                            let clean = Self::strip_ansi(&output);

                            // Check for shell prompt
                            if Self::has_prompt(&clean) {
                                self.current_prompt = Self::detect_prompt(&clean);
                                debug!("Prompt detected: {:?}", self.current_prompt);
                                break;
                            }

                            // Check for pager and handle it
                            if Self::is_pager_prompt(&clean) {
                                debug!("Pager detected, sending 'q' to exit");
                                // Send 'q' to quit pager immediately - avoids input bleeding to next command
                                let _ = channel.data(&b"q"[..]).await;
                                tokio::time::sleep(Duration::from_millis(50)).await;
                            }
                        }
                        ChannelMsg::ExtendedData { data, .. } => {
                            let chunk = String::from_utf8_lossy(&data);
                            output.push_str(&chunk);
                            warn!("Stderr: {}", chunk.trim());
                        }
                        ChannelMsg::Eof => {
                            debug!("Channel EOF received");
                            break;
                        }
                        ChannelMsg::Close => {
                            warn!("Channel closed unexpectedly");
                            return Err(SshError::SessionDisconnected(
                                "Channel closed by remote".into(),
                            ));
                        }
                        ChannelMsg::ExitStatus { exit_status } => {
                            debug!("Exit status: {}", exit_status);
                        }
                        _ => {}
                    }
                }
                Ok(None) => {
                    debug!("Channel returned None");
                    break;
                }
                Err(_) => {
                    consecutive_empty_reads += 1;

                    // If we have output and haven't seen data recently, check for prompt
                    if !output.is_empty() && consecutive_empty_reads > 5 {
                        let clean = Self::strip_ansi(&output);
                        if Self::has_prompt(&clean) {
                            self.current_prompt = Self::detect_prompt(&clean);
                            break;
                        }
                    }

                    if consecutive_empty_reads > MAX_EMPTY_READS {
                        debug!("Too many empty reads, assuming output complete");
                        break;
                    }
                }
            }
        }

        if start.elapsed() >= timeout_duration && output.is_empty() {
            return Err(SshError::CommandTimeout(timeout_duration));
        }

        Ok(Self::strip_ansi(&output))
    }

    // ═══════════════════════════════════════════════════════════════════════════════════════════
    // COMMAND EXECUTION
    // ═══════════════════════════════════════════════════════════════════════════════════════════

    /// Clear any pending output from the channel
    async fn clear_buffer(&mut self) -> Result<(), SshError> {
        let channel = self.channel.as_mut().ok_or(SshError::NotConnected)?;

        // Send Ctrl+C to cancel any pending input, then a newline to get fresh prompt
        let _ = channel.data(&b"\x03"[..]).await;
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Drain any pending output
        loop {
            match timeout(Duration::from_millis(100), channel.wait()).await {
                Ok(Some(ChannelMsg::Data { .. })) => continue,
                Ok(Some(ChannelMsg::ExtendedData { .. })) => continue,
                _ => break,
            }
        }

        Ok(())
    }

    /// Execute a raw command without output processing
    async fn execute_raw(
        &mut self,
        command: &str,
        timeout_duration: Duration,
    ) -> Result<String, SshError> {
        // Verify channel exists before clearing buffer
        let _channel = self.channel.as_mut().ok_or(SshError::NotConnected)?;

        // Clear any pending garbage from previous pager handling
        self.clear_buffer().await?;

        // Re-acquire channel after clear_buffer borrowed self
        let channel = self.channel.as_mut().ok_or(SshError::NotConnected)?;

        // Send command with newline
        let cmd_bytes = format!("{}\n", command);
        channel
            .data(cmd_bytes.as_bytes())
            .await
            .map_err(|e| SshError::CommandFailed(format!("Failed to send command: {}", e)))?;

        // Small delay for command processing
        tokio::time::sleep(POST_COMMAND_DELAY).await;

        // Read response
        self.read_until_prompt(timeout_duration).await
    }

    /// Execute a command with full output processing
    #[allow(dead_code)]
    pub async fn execute(&mut self, command: &str) -> Result<CommandOutput, SshError> {
        self.execute_with_timeout(command, self.config.command_timeout)
            .await
    }

    /// Execute a command with custom timeout
    pub async fn execute_with_timeout(
        &mut self,
        command: &str,
        timeout_duration: Duration,
    ) -> Result<CommandOutput, SshError> {
        // Verify connection
        if !self.state.is_connected() {
            return Err(SshError::NotConnected);
        }

        let start = Instant::now();
        debug!("Executing command: {}", command);

        // Execute and capture output
        let raw_output = self.execute_raw(command, timeout_duration).await?;
        let duration = start.elapsed();

        // Process output - remove command echo and trailing prompt
        let processed_output = self.process_command_output(command, &raw_output);
        let pager_handled = raw_output.contains("(END)") || raw_output.contains("--More--");

        Ok(CommandOutput {
            command: command.to_string(),
            output: processed_output,
            duration,
            success: true,
            pager_handled,
        })
    }

    /// Process command output to remove echo and prompts
    fn process_command_output(&self, command: &str, raw_output: &str) -> String {
        let lines: Vec<&str> = raw_output.lines().collect();
        let mut result_lines: Vec<&str> = Vec::with_capacity(lines.len());

        // Get first word of command for echo detection
        let cmd_prefix = command.split_whitespace().next().unwrap_or("");

        for (i, line) in lines.iter().enumerate() {
            // Skip command echo (usually first line)
            if i == 0 && !cmd_prefix.is_empty() && line.contains(cmd_prefix) {
                continue;
            }

            // Skip prompt lines
            if GENERAL_PROMPT_RE.is_match(line) {
                continue;
            }

            // Skip pager artifacts
            if line.trim() == ":" || line.trim() == "(END)" || line.trim() == "--More--" {
                continue;
            }

            result_lines.push(line);
        }

        // Trim leading/trailing empty lines
        while result_lines.first().map_or(false, |l| l.trim().is_empty()) {
            result_lines.remove(0);
        }
        while result_lines.last().map_or(false, |l| l.trim().is_empty()) {
            result_lines.pop();
        }

        result_lines.join("\n")
    }

    // ═══════════════════════════════════════════════════════════════════════════════════════════
    // STATUS & INFORMATION
    // ═══════════════════════════════════════════════════════════════════════════════════════════

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.state.is_connected()
    }

    /// Get current connection state
    #[allow(dead_code)]
    pub fn state(&self) -> &ConnectionState {
        &self.state
    }

    /// Get firewall information
    #[allow(dead_code)]
    pub fn firewall_info(&self) -> &FirewallInfo {
        &self.firewall_info
    }

    /// Get firewall hostname
    pub fn hostname(&self) -> Option<&str> {
        self.firewall_info.hostname.as_deref()
    }

    /// Get PAN-OS version
    #[allow(dead_code)]
    pub fn panos_version(&self) -> Option<&str> {
        self.firewall_info.panos_version.as_deref()
    }

    /// Get current prompt type
    #[allow(dead_code)]
    pub fn current_prompt(&self) -> &PromptType {
        &self.current_prompt
    }

    /// Get firewall hostname (legacy method for compatibility)
    pub async fn get_firewall_hostname(&self) -> Option<String> {
        self.firewall_info.hostname.clone()
    }

    /// Execute a command (legacy method for compatibility)
    pub async fn execute_command(
        &mut self,
        command: &str,
        timeout_duration: Duration,
    ) -> Result<CommandOutput, SshError> {
        self.execute_with_timeout(command, timeout_duration).await
    }
}

impl Drop for PaloAltoSshClient {
    fn drop(&mut self) {
        if self.state.is_connected() {
            warn!(
                "PaloAltoSshClient dropped while connected to {}. Call disconnect() explicitly.",
                self.config.host
            );
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// CONCURRENT COMMAND EXECUTION
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Result from a concurrent command execution
#[derive(Debug, Clone)]
pub struct ConcurrentCommandResult {
    pub index: usize,
    pub command: String,
    pub output: CommandOutput,
    pub success: bool,
    pub error: Option<String>,
}

/// Execute a single command using a dedicated SSH connection
/// This is used for concurrent execution where each task gets its own connection
async fn execute_with_dedicated_connection(
    config: SshConfig,
    command: String,
    timeout_duration: Duration,
) -> Result<CommandOutput, SshError> {
    let start = Instant::now();

    // Create SSH configuration
    let ssh_config = Config {
        inactivity_timeout: Some(Duration::from_secs(300)),
        keepalive_interval: Some(Duration::from_secs(30)),
        keepalive_max: 3,
        ..Default::default()
    };

    let arc_config = Arc::new(ssh_config);
    let handler = SshClientHandler::new(config.host.clone());
    let addr = format!("{}:{}", config.host, config.port);

    // Connect with timeout
    let mut session = match timeout(
        config.connection_timeout,
        client::connect(arc_config, &addr, handler),
    )
    .await
    {
        Ok(Ok(session)) => session,
        Ok(Err(e)) => {
            return Err(SshError::ConnectionFailed {
                host: config.host.clone(),
                port: config.port,
                reason: e.to_string(),
            });
        }
        Err(_) => {
            return Err(SshError::ConnectionTimeout(config.connection_timeout));
        }
    };

    // Authenticate
    let credentials = Credentials::new(config.username.clone(), config.password.clone());
    let auth_result = session
        .authenticate_password(&credentials.username, credentials.password())
        .await
        .map_err(|e| SshError::AuthenticationFailed {
            username: credentials.username.clone(),
            reason: e.to_string(),
        })?;

    if !auth_result {
        return Err(SshError::InvalidCredentials(credentials.username.clone()));
    }

    // Open channel
    let mut channel = session
        .channel_open_session()
        .await
        .map_err(|e| SshError::ChannelError(format!("Failed to open channel: {}", e)))?;

    // Request PTY
    channel
        .request_pty(
            false,
            "xterm-256color",
            DEFAULT_PTY_WIDTH,
            DEFAULT_PTY_HEIGHT,
            0,
            0,
            &[],
        )
        .await
        .map_err(|e| SshError::ChannelError(format!("PTY request failed: {}", e)))?;

    // Start shell
    channel
        .request_shell(false)
        .await
        .map_err(|e| SshError::ShellInitFailed(format!("Shell request failed: {}", e)))?;

    // Wait for initial prompt
    tokio::time::sleep(Duration::from_millis(500)).await;
    let _ = read_channel_output(&mut channel, Duration::from_secs(5)).await;

    // Initialize PAN-OS session
    send_to_channel(&channel, "set cli pager off").await?;
    let _ = read_channel_output(&mut channel, Duration::from_secs(5)).await;

    send_to_channel(&channel, "set cli scripting-mode on").await?;
    let _ = read_channel_output(&mut channel, Duration::from_secs(5)).await;

    // Execute the actual command
    send_to_channel(&channel, &command).await?;
    let raw_output = read_channel_output(&mut channel, timeout_duration).await?;

    // Close channel and disconnect
    let _ = channel.eof().await;
    let _ = channel.close().await;
    let _ = session
        .disconnect(Disconnect::ByApplication, "Command complete", "en")
        .await;

    let duration = start.elapsed();
    let processed = process_concurrent_output(&command, &raw_output);

    Ok(CommandOutput {
        command: command.to_string(),
        output: processed,
        duration,
        success: true,
        pager_handled: false,
    })
}

/// Send a command to a channel
async fn send_to_channel(
    channel: &Channel<client::Msg>,
    command: &str,
) -> Result<(), SshError> {
    let cmd_bytes = format!("{}\n", command);
    channel
        .data(cmd_bytes.as_bytes())
        .await
        .map_err(|e| SshError::CommandFailed(format!("Failed to send command: {}", e)))?;
    tokio::time::sleep(Duration::from_millis(100)).await;
    Ok(())
}

/// Read output from a channel until prompt detected
async fn read_channel_output(
    channel: &mut Channel<client::Msg>,
    timeout_duration: Duration,
) -> Result<String, SshError> {
    let start = Instant::now();
    let mut output = String::with_capacity(OUTPUT_BUFFER_CAPACITY);
    let mut consecutive_empty_reads = 0u32;

    while start.elapsed() < timeout_duration {
        match timeout(READ_POLL_INTERVAL, channel.wait()).await {
            Ok(Some(msg)) => {
                consecutive_empty_reads = 0;

                match msg {
                    ChannelMsg::Data { data } => {
                        let chunk = String::from_utf8_lossy(&data);
                        output.push_str(&chunk);

                        let clean = PaloAltoSshClient::strip_ansi(&output);

                        if PaloAltoSshClient::has_prompt(&clean) {
                            break;
                        }

                        if PaloAltoSshClient::is_pager_prompt(&clean) {
                            let _ = channel.data(&b"q"[..]).await;
                            tokio::time::sleep(Duration::from_millis(50)).await;
                        }
                    }
                    ChannelMsg::ExtendedData { data, .. } => {
                        let chunk = String::from_utf8_lossy(&data);
                        output.push_str(&chunk);
                    }
                    ChannelMsg::Eof | ChannelMsg::Close => break,
                    _ => {}
                }
            }
            Ok(None) => break,
            Err(_) => {
                consecutive_empty_reads += 1;
                if !output.is_empty() && consecutive_empty_reads > 5 {
                    let clean = PaloAltoSshClient::strip_ansi(&output);
                    if PaloAltoSshClient::has_prompt(&clean) {
                        break;
                    }
                }
                if consecutive_empty_reads > MAX_EMPTY_READS {
                    break;
                }
            }
        }
    }

    Ok(PaloAltoSshClient::strip_ansi(&output))
}

/// Process command output to remove echo and prompts
fn process_concurrent_output(command: &str, raw_output: &str) -> String {
    let lines: Vec<&str> = raw_output.lines().collect();
    let mut result_lines: Vec<&str> = Vec::with_capacity(lines.len());
    let cmd_prefix = command.split_whitespace().next().unwrap_or("");

    for (i, line) in lines.iter().enumerate() {
        if i == 0 && !cmd_prefix.is_empty() && line.contains(cmd_prefix) {
            continue;
        }
        if GENERAL_PROMPT_RE.is_match(line) {
            continue;
        }
        if line.trim() == ":" || line.trim() == "(END)" || line.trim() == "--More--" {
            continue;
        }
        result_lines.push(line);
    }

    while result_lines.first().map_or(false, |l| l.trim().is_empty()) {
        result_lines.remove(0);
    }
    while result_lines.last().map_or(false, |l| l.trim().is_empty()) {
        result_lines.pop();
    }

    result_lines.join("\n")
}

/// Execute multiple commands concurrently with semaphore-controlled parallelism
/// Each command gets its own dedicated SSH connection for isolation
pub async fn execute_commands_concurrent(
    config: SshConfig,
    commands: Vec<(usize, String, Duration)>,
    max_concurrent: usize,
) -> Vec<ConcurrentCommandResult> {
    let semaphore = Arc::new(Semaphore::new(max_concurrent));
    let config = Arc::new(config);

    let tasks: Vec<_> = commands
        .into_iter()
        .map(|(index, command, timeout_duration)| {
            let semaphore = semaphore.clone();
            let config = config.clone();
            let cmd = command.clone();

            async move {
                // Acquire semaphore permit - this limits concurrency
                let _permit = semaphore.acquire().await.unwrap();

                debug!("Executing concurrent command [{}]: {}", index, cmd);

                // Create a new config for this connection
                let task_config = SshConfig {
                    host: config.host.clone(),
                    port: config.port,
                    username: config.username.clone(),
                    password: config.password.clone(),
                    connection_timeout: config.connection_timeout,
                    command_timeout: config.command_timeout,
                    max_retries: 1, // Don't retry for concurrent commands
                };

                match execute_with_dedicated_connection(task_config, cmd.clone(), timeout_duration).await {
                    Ok(output) => ConcurrentCommandResult {
                        index,
                        command: cmd,
                        output,
                        success: true,
                        error: None,
                    },
                    Err(e) => ConcurrentCommandResult {
                        index,
                        command: cmd.clone(),
                        output: CommandOutput {
                            command: cmd,
                            output: String::new(),
                            duration: Duration::ZERO,
                            success: false,
                            pager_handled: false,
                        },
                        success: false,
                        error: Some(e.to_string()),
                    },
                }
            }
        })
        .collect();

    join_all(tasks).await
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════
// SHARED CLIENT WRAPPER
// ═══════════════════════════════════════════════════════════════════════════════════════════════

/// Thread-safe wrapper for the async SSH client
#[allow(dead_code)]
pub type SharedSshClient = Arc<Mutex<Option<PaloAltoSshClient>>>;

/// Create a new shared client container
#[allow(dead_code)]
pub fn create_shared_client() -> SharedSshClient {
    Arc::new(Mutex::new(None))
}
