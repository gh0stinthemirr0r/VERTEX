//! Error type hierarchy for PA-TACENG
//! All errors are serializable for Tauri IPC

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Main error type for PA-TACENG operations
#[derive(Error, Debug, Clone, Serialize, Deserialize)]
pub enum Error {
    /// SSH connection and communication errors
    #[error("SSH error: {message}")]
    Ssh { message: String, code: Option<i32> },

    /// Session lifecycle errors
    #[error("Session error: {message}")]
    Session { message: String, session_id: Option<String> },

    /// Command execution errors
    #[error("Command error: {message}")]
    Command { message: String, command: Option<String> },

    /// Output parsing errors
    #[error("Parse error: {message}")]
    Parse { message: String, parser: Option<String> },

    /// Report generation errors
    #[error("Report error: {message}")]
    Report { message: String, format: Option<String> },

    /// Scenario execution errors
    #[error("Scenario error: {message}")]
    Scenario { message: String, scenario_id: Option<String> },

    /// Configuration errors
    #[error("Config error: {message}")]
    Config { message: String },

    /// Authentication errors
    #[error("Authentication failed: {message}")]
    Auth { message: String },

    /// Timeout errors
    #[error("Operation timed out: {message}")]
    Timeout { message: String, duration_ms: u64 },

    /// Connection state errors
    #[error("Invalid state: {message}")]
    InvalidState { message: String, current_state: String },

    /// Resource not found errors
    #[error("Not found: {message}")]
    NotFound { message: String, resource_type: String },

    /// Internal errors
    #[error("Internal error: {message}")]
    Internal { message: String },
}

impl Error {
    /// Create an SSH error
    pub fn ssh(message: impl Into<String>) -> Self {
        Self::Ssh {
            message: message.into(),
            code: None,
        }
    }

    /// Create an SSH error with code
    pub fn ssh_with_code(message: impl Into<String>, code: i32) -> Self {
        Self::Ssh {
            message: message.into(),
            code: Some(code),
        }
    }

    /// Create a session error
    pub fn session(message: impl Into<String>) -> Self {
        Self::Session {
            message: message.into(),
            session_id: None,
        }
    }

    /// Create a session error with ID
    pub fn session_with_id(message: impl Into<String>, session_id: impl Into<String>) -> Self {
        Self::Session {
            message: message.into(),
            session_id: Some(session_id.into()),
        }
    }

    /// Create a command error
    pub fn command(message: impl Into<String>) -> Self {
        Self::Command {
            message: message.into(),
            command: None,
        }
    }

    /// Create a command error with command text
    pub fn command_with_text(message: impl Into<String>, command: impl Into<String>) -> Self {
        Self::Command {
            message: message.into(),
            command: Some(command.into()),
        }
    }

    /// Create a parse error
    pub fn parse(message: impl Into<String>) -> Self {
        Self::Parse {
            message: message.into(),
            parser: None,
        }
    }

    /// Create a report error
    pub fn report(message: impl Into<String>) -> Self {
        Self::Report {
            message: message.into(),
            format: None,
        }
    }

    /// Create a scenario error
    pub fn scenario(message: impl Into<String>) -> Self {
        Self::Scenario {
            message: message.into(),
            scenario_id: None,
        }
    }

    /// Create a config error
    pub fn config(message: impl Into<String>) -> Self {
        Self::Config {
            message: message.into(),
        }
    }

    /// Create an auth error
    pub fn auth(message: impl Into<String>) -> Self {
        Self::Auth {
            message: message.into(),
        }
    }

    /// Create a timeout error
    pub fn timeout(message: impl Into<String>, duration_ms: u64) -> Self {
        Self::Timeout {
            message: message.into(),
            duration_ms,
        }
    }

    /// Create an invalid state error
    pub fn invalid_state(message: impl Into<String>, current_state: impl Into<String>) -> Self {
        Self::InvalidState {
            message: message.into(),
            current_state: current_state.into(),
        }
    }

    /// Create a not found error
    pub fn not_found(message: impl Into<String>, resource_type: impl Into<String>) -> Self {
        Self::NotFound {
            message: message.into(),
            resource_type: resource_type.into(),
        }
    }

    /// Create an internal error
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }

    /// Check if error is recoverable
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            Error::Timeout { .. } | Error::Command { .. } | Error::Parse { .. }
        )
    }

    /// Get error code for IPC
    pub fn error_code(&self) -> &'static str {
        match self {
            Error::Ssh { .. } => "SSH_ERROR",
            Error::Session { .. } => "SESSION_ERROR",
            Error::Command { .. } => "COMMAND_ERROR",
            Error::Parse { .. } => "PARSE_ERROR",
            Error::Report { .. } => "REPORT_ERROR",
            Error::Scenario { .. } => "SCENARIO_ERROR",
            Error::Config { .. } => "CONFIG_ERROR",
            Error::Auth { .. } => "AUTH_ERROR",
            Error::Timeout { .. } => "TIMEOUT_ERROR",
            Error::InvalidState { .. } => "INVALID_STATE_ERROR",
            Error::NotFound { .. } => "NOT_FOUND_ERROR",
            Error::Internal { .. } => "INTERNAL_ERROR",
        }
    }
}

/// Result type alias for PA-TACENG operations
pub type Result<T> = std::result::Result<T, Error>;

/// Convert from russh errors
impl From<russh::Error> for Error {
    fn from(err: russh::Error) -> Self {
        Error::ssh(err.to_string())
    }
}

/// Convert from russh-keys errors
impl From<russh_keys::Error> for Error {
    fn from(err: russh_keys::Error) -> Self {
        Error::ssh(format!("Key error: {}", err))
    }
}

/// Convert from IO errors
impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::internal(format!("IO error: {}", err))
    }
}

/// Convert from serde_json errors
impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Error::parse(format!("JSON error: {}", err))
    }
}
