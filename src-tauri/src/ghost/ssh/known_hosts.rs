//! GHOST SSH Known Hosts Management
//!
//! Provides secure host key verification with known_hosts support.

use russh::keys::key::PublicKey;
use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::RwLock;
use tokio::fs;

/// Result of host key verification
#[derive(Debug, Clone, PartialEq)]
pub enum HostKeyStatus {
    /// Key matches a known host
    Trusted,
    /// Host not in known_hosts (first connection)
    Unknown,
    /// Key doesn't match known host (potential MITM)
    Mismatch {
        expected_fingerprint: String,
        actual_fingerprint: String,
    },
}

/// Host key verification policy
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HostKeyPolicy {
    /// Reject unknown hosts (most secure)
    RejectUnknown,
    /// Accept unknown hosts but warn (default)
    WarnUnknown,
    /// Accept all hosts without verification (NOT RECOMMENDED)
    AcceptAll,
}

impl Default for HostKeyPolicy {
    fn default() -> Self {
        HostKeyPolicy::WarnUnknown
    }
}

/// Known hosts entry
#[derive(Debug, Clone)]
pub struct KnownHost {
    pub hostname: String,
    pub port: u16,
    pub key_type: String,
    pub fingerprint: String,
    pub added_at: chrono::DateTime<chrono::Utc>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

/// Known hosts manager
pub struct KnownHostsManager {
    /// In-memory cache of known hosts
    hosts: RwLock<HashMap<String, KnownHost>>,
    /// Path to known_hosts file
    file_path: PathBuf,
    /// Verification policy
    policy: HostKeyPolicy,
}

impl KnownHostsManager {
    /// Create a new known hosts manager
    pub fn new(data_dir: PathBuf, policy: HostKeyPolicy) -> Self {
        let file_path = data_dir.join("known_hosts");
        Self {
            hosts: RwLock::new(HashMap::new()),
            file_path,
            policy,
        }
    }

    /// Load known hosts from file
    pub async fn load(&self) -> Result<(), std::io::Error> {
        if !self.file_path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&self.file_path).await?;
        let mut hosts = self.hosts.write().unwrap();

        for line in content.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some(host) = Self::parse_line(line) {
                let key = format!("{}:{}", host.hostname, host.port);
                hosts.insert(key, host);
            }
        }

        tracing::info!("Loaded {} known hosts", hosts.len());
        Ok(())
    }

    /// Save known hosts to file
    pub async fn save(&self) -> Result<(), std::io::Error> {
        let hosts = self.hosts.read().unwrap();
        let mut lines = vec![
            "# VERTEX Known Hosts".to_string(),
            "# Format: hostname:port key_type fingerprint added_at last_seen".to_string(),
            String::new(),
        ];

        for host in hosts.values() {
            lines.push(format!(
                "{}:{} {} {} {} {}",
                host.hostname,
                host.port,
                host.key_type,
                host.fingerprint,
                host.added_at.to_rfc3339(),
                host.last_seen.to_rfc3339(),
            ));
        }

        // Ensure parent directory exists
        if let Some(parent) = self.file_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        fs::write(&self.file_path, lines.join("\n")).await?;
        tracing::debug!("Saved {} known hosts", hosts.len());
        Ok(())
    }

    /// Parse a line from the known_hosts file
    fn parse_line(line: &str) -> Option<KnownHost> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            return None;
        }

        let host_port: Vec<&str> = parts[0].split(':').collect();
        if host_port.len() != 2 {
            return None;
        }

        let port = host_port[1].parse().ok()?;
        let added_at = parts.get(3)
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .unwrap_or_else(chrono::Utc::now);
        let last_seen = parts.get(4)
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .unwrap_or_else(chrono::Utc::now);

        Some(KnownHost {
            hostname: host_port[0].to_string(),
            port,
            key_type: parts[1].to_string(),
            fingerprint: parts[2].to_string(),
            added_at,
            last_seen,
        })
    }

    /// Calculate fingerprint of a public key
    pub fn fingerprint(key: &PublicKey) -> String {
        use russh_keys::PublicKeyBase64;

        // Get the base64 representation of the public key
        let key_base64 = key.public_key_base64();

        // Decode and hash
        if let Ok(key_bytes) = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            &key_base64
        ) {
            let mut hasher = Sha256::new();
            hasher.update(&key_bytes);
            let result = hasher.finalize();

            // Format as SHA256 fingerprint (base64)
            return format!("SHA256:{}", base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                &result
            ));
        }

        // Fallback: just hash the base64 string itself
        let mut hasher = Sha256::new();
        hasher.update(key_base64.as_bytes());
        let result = hasher.finalize();
        format!("SHA256:{}", base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            &result
        ))
    }

    /// Get key type as string
    pub fn key_type(key: &PublicKey) -> String {
        match key {
            PublicKey::Ed25519(_) => "ssh-ed25519".to_string(),
            PublicKey::RSA { .. } => "ssh-rsa".to_string(),
            _ => "unknown".to_string(),
        }
    }

    /// Verify a host key
    pub fn verify(&self, hostname: &str, port: u16, key: &PublicKey) -> HostKeyStatus {
        let lookup_key = format!("{}:{}", hostname, port);
        let fingerprint = Self::fingerprint(key);
        let hosts = self.hosts.read().unwrap();

        if let Some(known) = hosts.get(&lookup_key) {
            if known.fingerprint == fingerprint {
                HostKeyStatus::Trusted
            } else {
                HostKeyStatus::Mismatch {
                    expected_fingerprint: known.fingerprint.clone(),
                    actual_fingerprint: fingerprint,
                }
            }
        } else {
            HostKeyStatus::Unknown
        }
    }

    /// Add a host key to known hosts
    pub fn add_host(&self, hostname: &str, port: u16, key: &PublicKey) {
        let lookup_key = format!("{}:{}", hostname, port);
        let now = chrono::Utc::now();

        let host = KnownHost {
            hostname: hostname.to_string(),
            port,
            key_type: Self::key_type(key),
            fingerprint: Self::fingerprint(key),
            added_at: now,
            last_seen: now,
        };

        let mut hosts = self.hosts.write().unwrap();
        hosts.insert(lookup_key, host);

        tracing::info!(
            "Added host key for {}:{} ({})",
            hostname,
            port,
            Self::key_type(key)
        );
    }

    /// Update last seen time for a host
    pub fn update_last_seen(&self, hostname: &str, port: u16) {
        let lookup_key = format!("{}:{}", hostname, port);
        let mut hosts = self.hosts.write().unwrap();

        if let Some(host) = hosts.get_mut(&lookup_key) {
            host.last_seen = chrono::Utc::now();
        }
    }

    /// Remove a host from known hosts
    pub fn remove_host(&self, hostname: &str, port: u16) {
        let lookup_key = format!("{}:{}", hostname, port);
        let mut hosts = self.hosts.write().unwrap();
        hosts.remove(&lookup_key);
        tracing::info!("Removed host key for {}:{}", hostname, port);
    }

    /// Get all known hosts
    pub fn list_hosts(&self) -> Vec<KnownHost> {
        let hosts = self.hosts.read().unwrap();
        hosts.values().cloned().collect()
    }

    /// Get the verification policy
    pub fn policy(&self) -> HostKeyPolicy {
        self.policy
    }

    /// Set the verification policy
    pub fn set_policy(&mut self, policy: HostKeyPolicy) {
        self.policy = policy;
    }

    /// Check if a host key should be accepted based on policy
    pub fn should_accept(&self, hostname: &str, port: u16, key: &PublicKey) -> Result<bool, String> {
        let status = self.verify(hostname, port, key);

        match (status, self.policy) {
            // Always accept trusted keys
            (HostKeyStatus::Trusted, _) => {
                self.update_last_seen(hostname, port);
                Ok(true)
            }

            // Never accept mismatched keys (potential MITM attack)
            (HostKeyStatus::Mismatch { expected_fingerprint, actual_fingerprint }, _) => {
                tracing::error!(
                    "HOST KEY MISMATCH for {}:{} - Expected: {}, Got: {}",
                    hostname,
                    port,
                    expected_fingerprint,
                    actual_fingerprint
                );
                Err(format!(
                    "Host key verification failed for {}:{}. The host key has changed! \
                     This could indicate a man-in-the-middle attack. \
                     Expected fingerprint: {}, Received: {}",
                    hostname, port, expected_fingerprint, actual_fingerprint
                ))
            }

            // Handle unknown hosts based on policy
            (HostKeyStatus::Unknown, HostKeyPolicy::AcceptAll) => {
                tracing::warn!(
                    "Accepting unknown host key for {}:{} (policy: AcceptAll)",
                    hostname,
                    port
                );
                self.add_host(hostname, port, key);
                Ok(true)
            }

            (HostKeyStatus::Unknown, HostKeyPolicy::WarnUnknown) => {
                tracing::warn!(
                    "Unknown host key for {}:{}, fingerprint: {} - Adding to known hosts",
                    hostname,
                    port,
                    Self::fingerprint(key)
                );
                self.add_host(hostname, port, key);
                Ok(true)
            }

            (HostKeyStatus::Unknown, HostKeyPolicy::RejectUnknown) => {
                let fingerprint = Self::fingerprint(key);
                tracing::warn!(
                    "Rejecting unknown host key for {}:{}, fingerprint: {}",
                    hostname,
                    port,
                    fingerprint
                );
                Err(format!(
                    "Unknown host key for {}:{}. Fingerprint: {}. \
                     Add this host to known hosts to connect.",
                    hostname, port, fingerprint
                ))
            }
        }
    }
}

/// Global known hosts manager instance
static KNOWN_HOSTS: std::sync::OnceLock<KnownHostsManager> = std::sync::OnceLock::new();

/// Initialize the global known hosts manager
pub fn init_known_hosts(data_dir: PathBuf, policy: HostKeyPolicy) -> &'static KnownHostsManager {
    KNOWN_HOSTS.get_or_init(|| KnownHostsManager::new(data_dir, policy))
}

/// Get the global known hosts manager
pub fn get_known_hosts() -> Option<&'static KnownHostsManager> {
    KNOWN_HOSTS.get()
}
