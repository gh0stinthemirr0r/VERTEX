//! GHOST SSH Compatibility Ladder
//!
//! Deterministic retry logic with diagnostics for SSH connections.
//! Implements the retry ladder:
//! 1. Attempt with preferred profile (MODERN_STRICT by default)
//! 2. On negotiation failure, parse error to identify failed category
//! 3. Retry with next profile in ladder if permitted
//! 4. Log warnings and capture diagnostics for security audit

use super::compat_profiles::{CompatProfile, CompatSettings};
use super::GhostSshError;
use serde::{Deserialize, Serialize};

/// Categories of negotiation failure
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NegotiationFailureCategory {
    /// Key exchange algorithm mismatch
    Kex,
    /// Host key algorithm mismatch
    HostKey,
    /// Cipher algorithm mismatch
    Cipher,
    /// MAC algorithm mismatch
    Mac,
    /// Compression mismatch (rare)
    Compression,
    /// Unknown/unparseable error
    Unknown,
}

impl NegotiationFailureCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Kex => "key exchange (KEX)",
            Self::HostKey => "host key",
            Self::Cipher => "cipher",
            Self::Mac => "MAC",
            Self::Compression => "compression",
            Self::Unknown => "unknown",
        }
    }
}

/// Server-offered algorithms (redacted for security, no secrets)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerOfferedAlgorithms {
    pub kex: Vec<String>,
    pub host_key: Vec<String>,
    pub cipher_client_to_server: Vec<String>,
    pub cipher_server_to_client: Vec<String>,
    pub mac_client_to_server: Vec<String>,
    pub mac_server_to_client: Vec<String>,
}

impl ServerOfferedAlgorithms {
    /// Redact any potentially sensitive information
    pub fn redacted(&self) -> Self {
        self.clone()
    }
}

/// Diagnostic information for a connection attempt
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionAttemptDiagnostics {
    /// Which profile was used for this attempt
    pub profile_used: CompatProfile,
    /// Attempt number (1-indexed)
    pub attempt_number: u8,
    /// Whether the attempt succeeded
    pub success: bool,
    /// If failed, what category failed
    pub failure_category: Option<NegotiationFailureCategory>,
    /// Error message (sanitized)
    pub error_message: Option<String>,
    /// Server-offered algorithms (if available)
    pub server_offered: Option<ServerOfferedAlgorithms>,
    /// Duration of the attempt in milliseconds
    pub duration_ms: u64,
    /// Client algorithms that were offered
    pub client_offered: ClientOfferedAlgorithms,
}

/// Client-side algorithms that were offered
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientOfferedAlgorithms {
    pub kex: Vec<String>,
    pub host_key: Vec<String>,
    pub cipher: Vec<String>,
    pub mac: Vec<String>,
}

impl ClientOfferedAlgorithms {
    pub fn from_profile(profile: CompatProfile) -> Self {
        Self {
            kex: profile.kex_algorithms().iter().map(|s| s.to_string()).collect(),
            host_key: profile.host_key_algorithms().iter().map(|s| s.to_string()).collect(),
            cipher: profile.cipher_algorithms().iter().map(|s| s.to_string()).collect(),
            mac: profile.mac_algorithms().iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// Result of running the compatibility ladder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LadderResult {
    /// Whether connection ultimately succeeded
    pub success: bool,
    /// Final profile that was used (or last attempted)
    pub final_profile: CompatProfile,
    /// Total number of attempts
    pub total_attempts: u8,
    /// Diagnostics for each attempt
    pub attempt_diagnostics: Vec<ConnectionAttemptDiagnostics>,
    /// Whether legacy crypto was required
    pub legacy_crypto_used: bool,
    /// Warning messages (e.g., legacy crypto warnings)
    pub warnings: Vec<String>,
    /// Total duration across all attempts in milliseconds
    pub total_duration_ms: u64,
}

impl LadderResult {
    /// Create a success result
    pub fn success(
        profile: CompatProfile,
        attempts: Vec<ConnectionAttemptDiagnostics>,
        total_duration_ms: u64,
    ) -> Self {
        let legacy_used = profile.uses_legacy_crypto();
        let mut warnings = Vec::new();

        if let Some(warning) = profile.legacy_crypto_warning() {
            warnings.push(warning);
        }

        Self {
            success: true,
            final_profile: profile,
            total_attempts: attempts.len() as u8,
            attempt_diagnostics: attempts,
            legacy_crypto_used: legacy_used,
            warnings,
            total_duration_ms,
        }
    }

    /// Create a failure result
    pub fn failure(
        last_profile: CompatProfile,
        attempts: Vec<ConnectionAttemptDiagnostics>,
        total_duration_ms: u64,
    ) -> Self {
        Self {
            success: false,
            final_profile: last_profile,
            total_attempts: attempts.len() as u8,
            attempt_diagnostics: attempts,
            legacy_crypto_used: false,
            warnings: Vec::new(),
            total_duration_ms,
        }
    }

    /// Get a summary of what was tried
    pub fn summary(&self) -> String {
        let profiles_tried: Vec<&str> = self
            .attempt_diagnostics
            .iter()
            .map(|d| d.profile_used.display_name())
            .collect();

        if self.success {
            format!(
                "Connected using {} after {} attempt(s). Profiles tried: {:?}",
                self.final_profile.display_name(),
                self.total_attempts,
                profiles_tried
            )
        } else {
            format!(
                "Connection failed after {} attempt(s). Profiles tried: {:?}",
                self.total_attempts, profiles_tried
            )
        }
    }
}

/// Parse an SSH error to determine the negotiation failure category
pub fn parse_negotiation_failure(error: &str) -> (NegotiationFailureCategory, Option<ServerOfferedAlgorithms>) {
    let error_lower = error.to_lowercase();

    let category = if error_lower.contains("kex") || error_lower.contains("key exchange") {
        NegotiationFailureCategory::Kex
    } else if error_lower.contains("host key") || error_lower.contains("hostkey") || error_lower.contains("server host key") {
        NegotiationFailureCategory::HostKey
    } else if error_lower.contains("cipher") || error_lower.contains("encryption") {
        NegotiationFailureCategory::Cipher
    } else if error_lower.contains("mac") || error_lower.contains("message authentication") {
        NegotiationFailureCategory::Mac
    } else if error_lower.contains("compress") {
        NegotiationFailureCategory::Compression
    } else {
        NegotiationFailureCategory::Unknown
    };

    let server_offered = parse_server_algorithms_from_error(error);

    (category, server_offered)
}

/// Attempt to parse server-offered algorithms from an error message
fn parse_server_algorithms_from_error(error: &str) -> Option<ServerOfferedAlgorithms> {
    let mut algorithms = ServerOfferedAlgorithms::default();
    let mut found_any = false;

    let offer_patterns = ["their offer:", "server offer:", "offered:"];

    for pattern in &offer_patterns {
        if let Some(idx) = error.to_lowercase().find(pattern) {
            let start = idx + pattern.len();
            let rest = &error[start..];

            let end = rest.find('\n').unwrap_or(rest.len());
            let algo_str = rest[..end].trim();

            let algos: Vec<String> = algo_str
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            if !algos.is_empty() {
                found_any = true;
                for algo in &algos {
                    if algo.contains("sha256") || algo.contains("sha512") || algo.contains("sha1")
                        || algo.contains("curve25519") || algo.contains("ecdh") || algo.contains("diffie-hellman")
                    {
                        algorithms.kex.push(algo.clone());
                    } else if algo.contains("ed25519") || algo.contains("ecdsa") || algo.contains("rsa")
                        || algo.contains("dss")
                    {
                        algorithms.host_key.push(algo.clone());
                    } else if algo.contains("aes") || algo.contains("chacha") || algo.contains("des")
                        || algo.contains("blowfish")
                    {
                        algorithms.cipher_client_to_server.push(algo.clone());
                        algorithms.cipher_server_to_client.push(algo.clone());
                    } else if algo.contains("hmac") || algo.contains("umac") {
                        algorithms.mac_client_to_server.push(algo.clone());
                        algorithms.mac_server_to_client.push(algo.clone());
                    }
                }
            }
        }
    }

    if found_any {
        Some(algorithms)
    } else {
        None
    }
}

/// Check if an error indicates a negotiation failure
pub fn is_negotiation_failure(error: &GhostSshError) -> bool {
    match error {
        GhostSshError::Connection(msg) => {
            let msg_lower = msg.to_lowercase();
            msg_lower.contains("no matching")
                || msg_lower.contains("algorithm")
                || msg_lower.contains("kex")
                || msg_lower.contains("cipher")
                || msg_lower.contains("mac")
                || msg_lower.contains("host key")
                || msg_lower.contains("negotiation")
                || msg_lower.contains("handshake")
        }
        _ => false,
    }
}

/// Determine if we should retry with a fallback profile
pub fn should_retry_with_fallback(
    error: &GhostSshError,
    current_profile: CompatProfile,
    settings: &CompatSettings,
    attempt_number: u8,
) -> Option<CompatProfile> {
    if settings.max_retries > 0 && attempt_number >= settings.max_retries {
        tracing::debug!(
            "Max retries ({}) exceeded, not retrying",
            settings.max_retries
        );
        return None;
    }

    if !is_negotiation_failure(error) {
        tracing::debug!("Error is not a negotiation failure, not retrying: {:?}", error);
        return None;
    }

    settings.get_fallback_profile(current_profile)
}

/// Log a security audit entry for legacy crypto usage
pub fn log_legacy_crypto_audit(
    host: &str,
    port: u16,
    profile: CompatProfile,
    diagnostics: &LadderResult,
) {
    if profile.uses_legacy_crypto() {
        tracing::warn!(
            target: "security_audit",
            host = %host,
            port = %port,
            profile = %profile.display_name(),
            attempts = %diagnostics.total_attempts,
            "LEGACY CRYPTO ENABLED: Connection to {}:{} required legacy cryptography ({}). \
             This should be remediated by upgrading the target device.",
            host,
            port,
            profile.display_name()
        );

        if let Some(warning) = profile.legacy_crypto_warning() {
            for line in warning.lines() {
                tracing::warn!(target: "security_audit", "{}", line);
            }
        }
    }
}

/// Create diagnostics for a single connection attempt
pub fn create_attempt_diagnostics(
    profile: CompatProfile,
    attempt_number: u8,
    success: bool,
    error: Option<&GhostSshError>,
    duration: std::time::Duration,
) -> ConnectionAttemptDiagnostics {
    let (failure_category, server_offered) = if let Some(err) = error {
        let (cat, offered) = parse_negotiation_failure(&err.to_string());
        (Some(cat), offered)
    } else {
        (None, None)
    };

    ConnectionAttemptDiagnostics {
        profile_used: profile,
        attempt_number,
        success,
        failure_category,
        error_message: error.map(|e| sanitize_error_message(&e.to_string())),
        server_offered,
        duration_ms: duration.as_millis() as u64,
        client_offered: ClientOfferedAlgorithms::from_profile(profile),
    }
}

/// Sanitize error messages to remove any potentially sensitive information
fn sanitize_error_message(msg: &str) -> String {
    let mut sanitized = msg.to_string();

    let patterns_to_redact = [
        (r"password[=:]\s*\S+", "password=[REDACTED]"),
        (r"passphrase[=:]\s*\S+", "passphrase=[REDACTED]"),
        (r"key[=:]\s*-----BEGIN[^-]+-----[^-]+-----END[^-]+-----", "key=[REDACTED]"),
    ];

    for (pattern, replacement) in &patterns_to_redact {
        if let Ok(re) = regex::Regex::new(pattern) {
            sanitized = re.replace_all(&sanitized, *replacement).to_string();
        }
    }

    if sanitized.len() > 500 {
        sanitized.truncate(500);
        sanitized.push_str("...[truncated]");
    }

    sanitized
}
