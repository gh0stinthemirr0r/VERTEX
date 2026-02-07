// GHOSTXFER - Custom Error Types Module
// Provides structured error handling with categorized errors

use serde::{Deserialize, Serialize};
use std::fmt;

/// Error category for categorizing errors
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ErrorCategory {
    /// Connection-related errors (network, authentication)
    Connection,
    /// File system errors (permissions, not found, etc.)
    FileSystem,
    /// Transfer errors (upload/download failures)
    Transfer,
    /// Validation errors (invalid input, path issues)
    Validation,
    /// Configuration errors
    Configuration,
    /// Internal errors (bugs, unexpected states)
    Internal,
    /// User cancelled operation
    Cancelled,
    /// Timeout errors
    Timeout,
    /// Permission denied errors
    Permission,
    /// Not found errors
    NotFound,
}

impl fmt::Display for ErrorCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorCategory::Connection => write!(f, "Connection Error"),
            ErrorCategory::FileSystem => write!(f, "File System Error"),
            ErrorCategory::Transfer => write!(f, "Transfer Error"),
            ErrorCategory::Validation => write!(f, "Validation Error"),
            ErrorCategory::Configuration => write!(f, "Configuration Error"),
            ErrorCategory::Internal => write!(f, "Internal Error"),
            ErrorCategory::Cancelled => write!(f, "Operation Cancelled"),
            ErrorCategory::Timeout => write!(f, "Timeout"),
            ErrorCategory::Permission => write!(f, "Permission Denied"),
            ErrorCategory::NotFound => write!(f, "Not Found"),
        }
    }
}

/// Structured application error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppError {
    /// Error category
    pub category: ErrorCategory,
    /// Human-readable error message
    pub message: String,
    /// Technical details (for debugging)
    pub details: Option<String>,
    /// Suggested action for the user
    pub suggestion: Option<String>,
    /// Whether the error is recoverable
    pub recoverable: bool,
    /// Error code for programmatic handling
    pub code: Option<String>,
}

impl AppError {
    /// Create a new application error
    pub fn new(category: ErrorCategory, message: impl Into<String>) -> Self {
        Self {
            category,
            message: message.into(),
            details: None,
            suggestion: None,
            recoverable: true,
            code: None,
        }
    }

    /// Add technical details
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// Add suggestion for user
    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }

    /// Mark as non-recoverable
    pub fn non_recoverable(mut self) -> Self {
        self.recoverable = false;
        self
    }

    /// Add error code
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    // Convenience constructors

    /// Connection error
    pub fn connection(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Connection, message)
            .with_suggestion("Check your network connection and server address")
    }

    /// Authentication error
    pub fn auth(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Connection, message)
            .with_code("AUTH_FAILED")
            .with_suggestion("Verify your username and password/key")
    }

    /// File not found error
    pub fn not_found(path: impl Into<String>) -> Self {
        let path_str = path.into();
        Self::new(ErrorCategory::NotFound, format!("Path not found: {}", path_str))
            .with_details(path_str)
    }

    /// Permission denied error
    pub fn permission(path: impl Into<String>) -> Self {
        let path_str = path.into();
        Self::new(ErrorCategory::Permission, format!("Permission denied: {}", path_str))
            .with_suggestion("Check file permissions or run with appropriate privileges")
    }

    /// Validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Validation, message)
    }

    /// Transfer error
    pub fn transfer(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Transfer, message)
            .with_suggestion("Try again or check available disk space")
    }

    /// Timeout error
    pub fn timeout(operation: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Timeout, format!("Operation timed out: {}", operation.into()))
            .with_suggestion("Try again or increase timeout settings")
    }

    /// Cancelled by user
    pub fn cancelled() -> Self {
        Self::new(ErrorCategory::Cancelled, "Operation cancelled by user")
            .non_recoverable()
    }

    /// Internal error
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Internal, message)
            .non_recoverable()
            .with_suggestion("Please report this issue")
    }

    /// Configuration error
    pub fn config(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Configuration, message)
            .with_suggestion("Check your settings or reset to defaults")
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.category, self.message)
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        use std::io::ErrorKind;

        match err.kind() {
            ErrorKind::NotFound => AppError::not_found(err.to_string()),
            ErrorKind::PermissionDenied => AppError::permission(err.to_string()),
            ErrorKind::ConnectionRefused | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted => {
                AppError::connection(err.to_string())
            }
            ErrorKind::TimedOut => AppError::timeout(err.to_string()),
            _ => AppError::new(ErrorCategory::FileSystem, err.to_string()),
        }
    }
}

impl From<String> for AppError {
    fn from(s: String) -> Self {
        // Try to categorize based on common error patterns
        let lower = s.to_lowercase();

        if lower.contains("connection") || lower.contains("network") || lower.contains("refused") {
            AppError::connection(s)
        } else if lower.contains("permission") || lower.contains("access denied") {
            AppError::permission(s)
        } else if lower.contains("not found") || lower.contains("does not exist") {
            AppError::not_found(s)
        } else if lower.contains("timeout") || lower.contains("timed out") {
            AppError::timeout(s)
        } else if lower.contains("cancel") {
            AppError::cancelled()
        } else if lower.contains("auth") || lower.contains("password") || lower.contains("credential") {
            AppError::auth(s)
        } else {
            AppError::new(ErrorCategory::Internal, s)
        }
    }
}

impl From<&str> for AppError {
    fn from(s: &str) -> Self {
        AppError::from(s.to_string())
    }
}

/// Result type alias using AppError
pub type AppResult<T> = Result<T, AppError>;

/// Convert AppError to a string for Tauri commands
impl Into<String> for AppError {
    fn into(self) -> String {
        serde_json::to_string(&self).unwrap_or_else(|_| self.message)
    }
}

/// Helper trait for converting Results to AppResult
pub trait IntoAppResult<T> {
    fn into_app_result(self) -> AppResult<T>;
}

impl<T, E: Into<AppError>> IntoAppResult<T> for Result<T, E> {
    fn into_app_result(self) -> AppResult<T> {
        self.map_err(|e| e.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = AppError::connection("Failed to connect")
            .with_details("TCP connection refused on port 22")
            .with_code("CONN_REFUSED");

        assert_eq!(err.category, ErrorCategory::Connection);
        assert!(err.details.is_some());
        assert!(err.code.is_some());
        assert!(err.recoverable);
    }

    #[test]
    fn test_error_from_string() {
        let err: AppError = "Connection refused".into();
        assert_eq!(err.category, ErrorCategory::Connection);

        let err: AppError = "Permission denied: /etc/passwd".into();
        assert_eq!(err.category, ErrorCategory::Permission);
    }
}
