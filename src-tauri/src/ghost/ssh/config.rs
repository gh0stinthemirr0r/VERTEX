//! GHOST SSH Configuration
//!
//! Connection configuration with algorithm preferences and compatibility settings.

use serde::{Deserialize, Serialize};
use super::compat_profiles::CompatSettings;

/// SSH connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConnectionConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: AuthMethod,
    #[serde(default)]
    pub jump_host: Option<Box<SshConnectionConfig>>,
    #[serde(default)]
    pub startup_command: Option<String>,
    #[serde(default)]
    pub environment_vars: Vec<(String, String)>,
    #[serde(default)]
    pub algorithm_preferences: AlgorithmPreferences,
    #[serde(default)]
    pub connection_timeout_secs: u64,
    #[serde(default)]
    pub keepalive_interval_secs: u64,
    /// Compatibility settings for the SSH compatibility ladder
    #[serde(default)]
    pub compat_settings: CompatSettings,
}

impl Default for SshConnectionConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            username: String::new(),
            auth: AuthMethod::Password(String::new()),
            jump_host: None,
            startup_command: None,
            environment_vars: Vec::new(),
            algorithm_preferences: AlgorithmPreferences::default(),
            connection_timeout_secs: 30,
            keepalive_interval_secs: 60,
            compat_settings: CompatSettings::default(),
        }
    }
}

/// Authentication method for SSH
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum AuthMethod {
    Password(String),
    PublicKey {
        private_key_path: String,
        passphrase: Option<String>,
    },
    Agent,
}

/// Algorithm preferences for legacy device support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlgorithmPreferences {
    #[serde(default = "default_ciphers")]
    pub ciphers: Vec<String>,
    #[serde(default = "default_kex")]
    pub kex: Vec<String>,
    #[serde(default = "default_macs")]
    pub macs: Vec<String>,
    #[serde(default = "default_host_keys")]
    pub host_keys: Vec<String>,
}

fn default_ciphers() -> Vec<String> {
    vec![
        "chacha20-poly1305@openssh.com".into(),
        "aes256-gcm@openssh.com".into(),
        "aes128-gcm@openssh.com".into(),
        "aes256-ctr".into(),
        "aes192-ctr".into(),
        "aes128-ctr".into(),
        // Legacy ciphers for old devices
        "aes256-cbc".into(),
        "aes192-cbc".into(),
        "aes128-cbc".into(),
        "3des-cbc".into(),
    ]
}

fn default_kex() -> Vec<String> {
    vec![
        "curve25519-sha256".into(),
        "curve25519-sha256@libssh.org".into(),
        "ecdh-sha2-nistp256".into(),
        "ecdh-sha2-nistp384".into(),
        "ecdh-sha2-nistp521".into(),
        "diffie-hellman-group-exchange-sha256".into(),
        "diffie-hellman-group16-sha512".into(),
        "diffie-hellman-group14-sha256".into(),
        // Legacy KEX for old devices
        "diffie-hellman-group14-sha1".into(),
        "diffie-hellman-group-exchange-sha1".into(),
        "diffie-hellman-group1-sha1".into(),
    ]
}

fn default_macs() -> Vec<String> {
    vec![
        "hmac-sha2-256-etm@openssh.com".into(),
        "hmac-sha2-512-etm@openssh.com".into(),
        "hmac-sha2-256".into(),
        "hmac-sha2-512".into(),
        // Legacy MACs for old devices
        "hmac-sha1".into(),
        "hmac-sha1-96".into(),
        "hmac-md5".into(),
        "hmac-md5-96".into(),
    ]
}

fn default_host_keys() -> Vec<String> {
    vec![
        "ssh-ed25519".into(),
        "ecdsa-sha2-nistp256".into(),
        "ecdsa-sha2-nistp384".into(),
        "ecdsa-sha2-nistp521".into(),
        "rsa-sha2-512".into(),
        "rsa-sha2-256".into(),
        // Legacy host keys for old devices
        "ssh-rsa".into(),
        "ssh-dss".into(),
    ]
}

impl Default for AlgorithmPreferences {
    fn default() -> Self {
        Self {
            ciphers: default_ciphers(),
            kex: default_kex(),
            macs: default_macs(),
            host_keys: default_host_keys(),
        }
    }
}

/// Terminal size configuration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TerminalSize {
    pub cols: u32,
    pub rows: u32,
    pub width_px: u32,
    pub height_px: u32,
}

impl Default for TerminalSize {
    fn default() -> Self {
        Self {
            cols: 80,
            rows: 24,
            width_px: 800,
            height_px: 600,
        }
    }
}
