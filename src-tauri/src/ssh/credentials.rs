//! Secure credential handling with zeroize

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Authentication method for SSH connections
#[derive(Clone, Serialize, Deserialize)]
pub enum AuthMethod {
    /// Password authentication
    Password { password: SecureString },
    /// SSH key authentication
    Key {
        private_key: SecureString,
        passphrase: Option<SecureString>
    },
    /// Keyboard-interactive authentication
    KeyboardInteractive,
}

/// A string that is zeroed on drop for security
#[derive(Clone, Default)]
pub struct SecureString {
    inner: String,
}

impl SecureString {
    /// Create a new secure string
    pub fn new(value: impl Into<String>) -> Self {
        Self { inner: value.into() }
    }

    /// Get the inner value (use sparingly)
    pub fn expose(&self) -> &str {
        &self.inner
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

impl Zeroize for SecureString {
    fn zeroize(&mut self) {
        self.inner.zeroize();
    }
}

impl Drop for SecureString {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecureString {}

impl Serialize for SecureString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Never serialize the actual password
        serializer.serialize_str("***")
    }
}

impl<'de> Deserialize<'de> for SecureString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(SecureString::new(s))
    }
}

impl std::fmt::Debug for SecureString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SecureString(***)")
    }
}

/// Connection configuration
#[derive(Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    /// Target hostname or IP
    pub host: String,
    /// SSH port (default 22)
    pub port: u16,
    /// Username for authentication
    pub username: String,
    /// Authentication method
    pub auth_method: AuthMethod,
    /// Connection timeout in seconds
    pub connection_timeout_secs: u64,
    /// Command execution timeout in seconds
    pub command_timeout_secs: u64,
    /// Maximum retry attempts
    pub max_retries: u32,
    /// Delay between retries in milliseconds
    pub retry_delay_ms: u64,
    /// Keepalive interval in seconds
    pub keepalive_interval_secs: u64,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            username: String::new(),
            auth_method: AuthMethod::Password {
                password: SecureString::default()
            },
            connection_timeout_secs: 30,
            command_timeout_secs: 60,
            max_retries: 3,
            retry_delay_ms: 1000,
            keepalive_interval_secs: 30,
        }
    }
}

impl ConnectionConfig {
    /// Create a new config with password authentication
    pub fn with_password(host: String, username: String, password: String) -> Self {
        Self {
            host,
            username,
            auth_method: AuthMethod::Password {
                password: SecureString::new(password)
            },
            ..Default::default()
        }
    }
}
