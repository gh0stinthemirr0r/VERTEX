//! GHOST SSH Compatibility Profiles
//!
//! Deterministic SSH compatibility ladder with three crypto profiles:
//! - MODERN_STRICT: Modern algorithms only (default)
//! - MIXED: Modern preferred, some older algorithms as fallback
//! - LEGACY_NXOS_RSA_SHA1: For legacy datacenter devices (Nexus/NX-OS)

use serde::{Deserialize, Serialize};

/// SSH Compatibility Profile
/// Determines which algorithms are offered during SSH negotiation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CompatProfile {
    /// Modern algorithms only - highest security, default for all connections
    #[default]
    ModernStrict,
    /// Modern preferred with some older algorithms as fallback
    /// Includes diffie-hellman-group14-sha256, rsa-sha2-*, aes-ctr
    Mixed,
    /// Legacy profile for datacenter devices (Cisco Nexus/NX-OS)
    /// Enables ssh-rsa + diffie-hellman-group14-sha1
    /// WARNING: Only use for explicitly tagged legacy devices
    LegacyNxosRsaSha1,
}

impl CompatProfile {
    /// Get display name for the profile
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::ModernStrict => "Modern Strict",
            Self::Mixed => "Mixed Compatibility",
            Self::LegacyNxosRsaSha1 => "Legacy NX-OS (RSA/SHA1)",
        }
    }

    /// Get security level description
    pub fn security_level(&self) -> &'static str {
        match self {
            Self::ModernStrict => "High",
            Self::Mixed => "Medium",
            Self::LegacyNxosRsaSha1 => "Low (Legacy Crypto)",
        }
    }

    /// Check if this profile uses legacy cryptography
    pub fn uses_legacy_crypto(&self) -> bool {
        matches!(self, Self::LegacyNxosRsaSha1)
    }

    /// Get the next profile to try in the fallback ladder
    pub fn next_fallback(&self) -> Option<Self> {
        match self {
            Self::ModernStrict => Some(Self::Mixed),
            Self::Mixed => None, // Don't auto-fallback to legacy without explicit permission
            Self::LegacyNxosRsaSha1 => None,
        }
    }

    /// Get KEX algorithms for this profile
    pub fn kex_algorithms(&self) -> Vec<&'static str> {
        match self {
            Self::ModernStrict => vec![
                "curve25519-sha256",
                "curve25519-sha256@libssh.org",
                "ecdh-sha2-nistp256",
                "ecdh-sha2-nistp384",
                "ecdh-sha2-nistp521",
            ],
            Self::Mixed => vec![
                "curve25519-sha256",
                "curve25519-sha256@libssh.org",
                "ecdh-sha2-nistp256",
                "ecdh-sha2-nistp384",
                "ecdh-sha2-nistp521",
                "diffie-hellman-group-exchange-sha256",
                "diffie-hellman-group16-sha512",
                "diffie-hellman-group14-sha256",
            ],
            Self::LegacyNxosRsaSha1 => vec![
                "diffie-hellman-group14-sha1",
                "diffie-hellman-group14-sha256",
                "curve25519-sha256",
            ],
        }
    }

    /// Get host key algorithms for this profile
    pub fn host_key_algorithms(&self) -> Vec<&'static str> {
        match self {
            Self::ModernStrict => vec![
                "ssh-ed25519",
                "ecdsa-sha2-nistp256",
                "ecdsa-sha2-nistp384",
                "ecdsa-sha2-nistp521",
            ],
            Self::Mixed => vec![
                "ssh-ed25519",
                "ecdsa-sha2-nistp256",
                "ecdsa-sha2-nistp384",
                "ecdsa-sha2-nistp521",
                "rsa-sha2-512",
                "rsa-sha2-256",
            ],
            Self::LegacyNxosRsaSha1 => vec![
                "ssh-rsa",
                "rsa-sha2-512",
                "rsa-sha2-256",
                "ssh-ed25519",
            ],
        }
    }

    /// Get cipher algorithms for this profile
    pub fn cipher_algorithms(&self) -> Vec<&'static str> {
        match self {
            Self::ModernStrict => vec![
                "chacha20-poly1305@openssh.com",
                "aes128-gcm@openssh.com",
                "aes256-gcm@openssh.com",
            ],
            Self::Mixed => vec![
                "chacha20-poly1305@openssh.com",
                "aes128-gcm@openssh.com",
                "aes256-gcm@openssh.com",
                "aes256-ctr",
                "aes192-ctr",
                "aes128-ctr",
            ],
            Self::LegacyNxosRsaSha1 => vec![
                "aes128-ctr",
                "aes256-ctr",
                "aes128-cbc",
                "aes256-cbc",
            ],
        }
    }

    /// Get MAC algorithms for this profile
    pub fn mac_algorithms(&self) -> Vec<&'static str> {
        match self {
            Self::ModernStrict => vec![
                "hmac-sha2-256-etm@openssh.com",
                "hmac-sha2-512-etm@openssh.com",
                "hmac-sha2-256",
                "hmac-sha2-512",
            ],
            Self::Mixed => vec![
                "hmac-sha2-256-etm@openssh.com",
                "hmac-sha2-512-etm@openssh.com",
                "hmac-sha2-256",
                "hmac-sha2-512",
            ],
            Self::LegacyNxosRsaSha1 => vec![
                "hmac-sha1",
                "hmac-sha1-96",
                "hmac-sha2-256",
            ],
        }
    }

    /// Get pubkey accepted algorithms for this profile
    pub fn pubkey_accepted_algorithms(&self) -> Vec<&'static str> {
        match self {
            Self::ModernStrict => vec![
                "ssh-ed25519",
                "ecdsa-sha2-nistp256",
                "ecdsa-sha2-nistp384",
                "ecdsa-sha2-nistp521",
                "rsa-sha2-512",
                "rsa-sha2-256",
            ],
            Self::Mixed => vec![
                "ssh-ed25519",
                "ecdsa-sha2-nistp256",
                "ecdsa-sha2-nistp384",
                "ecdsa-sha2-nistp521",
                "rsa-sha2-512",
                "rsa-sha2-256",
            ],
            Self::LegacyNxosRsaSha1 => vec![
                "ssh-rsa",
                "ssh-ed25519",
                "rsa-sha2-512",
                "rsa-sha2-256",
            ],
        }
    }

    /// Generate warning message if legacy crypto is enabled
    pub fn legacy_crypto_warning(&self) -> Option<String> {
        match self {
            Self::LegacyNxosRsaSha1 => Some(
                "WARNING: Legacy cryptography enabled for this connection.\n\
                 This connection uses ssh-rsa (SHA1) and diffie-hellman-group14-sha1.\n\
                 These algorithms are deprecated and considered weak.\n\
                 \n\
                 REMEDIATION:\n\
                 - Upgrade the target device firmware to support modern algorithms\n\
                 - For Cisco NX-OS: Upgrade to version 9.3(3) or later\n\
                 - Configure the device to prefer rsa-sha2-256/512 and curve25519\n\
                 \n\
                 This warning is logged for security audit purposes."
                    .to_string(),
            ),
            _ => None,
        }
    }
}

/// Compatibility settings for a connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatSettings {
    /// The preferred/starting profile for this connection
    #[serde(default)]
    pub preferred_profile: CompatProfile,

    /// Whether this target is explicitly tagged as a legacy NX-OS device
    #[serde(default)]
    pub legacy_nxos_tagged: bool,

    /// Allow automatic fallback to legacy crypto if negotiation fails
    #[serde(default)]
    pub allow_legacy_fallback: bool,

    /// Refuse to connect if legacy crypto would be required
    #[serde(default)]
    pub refuse_legacy_crypto: bool,

    /// Maximum number of ladder retries (0 = unlimited within profile chain)
    #[serde(default = "default_max_retries")]
    pub max_retries: u8,
}

fn default_max_retries() -> u8 {
    3
}

impl Default for CompatSettings {
    fn default() -> Self {
        Self {
            preferred_profile: CompatProfile::ModernStrict,
            legacy_nxos_tagged: false,
            allow_legacy_fallback: false,
            refuse_legacy_crypto: false,
            max_retries: default_max_retries(),
        }
    }
}

impl CompatSettings {
    /// Create settings for a modern target (default)
    pub fn modern() -> Self {
        Self::default()
    }

    /// Create settings for a known legacy NX-OS device
    pub fn legacy_nxos() -> Self {
        Self {
            preferred_profile: CompatProfile::LegacyNxosRsaSha1,
            legacy_nxos_tagged: true,
            allow_legacy_fallback: true,
            refuse_legacy_crypto: false,
            max_retries: 1,
        }
    }

    /// Create settings that allow mixed compatibility with fallback
    pub fn mixed_with_fallback() -> Self {
        Self {
            preferred_profile: CompatProfile::Mixed,
            legacy_nxos_tagged: false,
            allow_legacy_fallback: false,
            refuse_legacy_crypto: false,
            max_retries: 3,
        }
    }

    /// Check if legacy fallback to LEGACY_NXOS_RSA_SHA1 is permitted
    pub fn can_use_legacy_profile(&self) -> bool {
        if self.refuse_legacy_crypto {
            return false;
        }
        self.legacy_nxos_tagged || self.allow_legacy_fallback
    }

    /// Get the next profile to try after a failure
    pub fn get_fallback_profile(&self, current: CompatProfile) -> Option<CompatProfile> {
        match current.next_fallback() {
            Some(CompatProfile::LegacyNxosRsaSha1) => {
                if self.can_use_legacy_profile() {
                    Some(CompatProfile::LegacyNxosRsaSha1)
                } else {
                    None
                }
            }
            Some(next) => Some(next),
            None => {
                if current == CompatProfile::Mixed && self.can_use_legacy_profile() {
                    Some(CompatProfile::LegacyNxosRsaSha1)
                } else {
                    None
                }
            }
        }
    }
}
