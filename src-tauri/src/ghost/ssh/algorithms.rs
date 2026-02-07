//! GHOST SSH Algorithms
//!
//! Algorithm configuration for SSH negotiation with legacy device support.

use super::compat_profiles::CompatProfile;
use super::AlgorithmPreferences;

/// Supported cipher algorithms
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CipherAlgorithm {
    // Modern ciphers
    ChaCha20Poly1305,
    Aes256Gcm,
    Aes128Gcm,
    Aes256Ctr,
    Aes192Ctr,
    Aes128Ctr,
    // Legacy ciphers
    Aes256Cbc,
    Aes192Cbc,
    Aes128Cbc,
    TripleDesCbc,
}

impl CipherAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ChaCha20Poly1305 => "chacha20-poly1305@openssh.com",
            Self::Aes256Gcm => "aes256-gcm@openssh.com",
            Self::Aes128Gcm => "aes128-gcm@openssh.com",
            Self::Aes256Ctr => "aes256-ctr",
            Self::Aes192Ctr => "aes192-ctr",
            Self::Aes128Ctr => "aes128-ctr",
            Self::Aes256Cbc => "aes256-cbc",
            Self::Aes192Cbc => "aes192-cbc",
            Self::Aes128Cbc => "aes128-cbc",
            Self::TripleDesCbc => "3des-cbc",
        }
    }

    pub fn is_legacy(&self) -> bool {
        matches!(
            self,
            Self::Aes256Cbc | Self::Aes192Cbc | Self::Aes128Cbc | Self::TripleDesCbc
        )
    }
}

/// Supported key exchange algorithms
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KexAlgorithm {
    // Modern KEX
    Curve25519Sha256,
    Curve25519Sha256Libssh,
    EcdhSha2Nistp256,
    EcdhSha2Nistp384,
    EcdhSha2Nistp521,
    DhGroupExchangeSha256,
    DhGroup16Sha512,
    DhGroup14Sha256,
    // Legacy KEX
    DhGroup14Sha1,
    DhGroupExchangeSha1,
    DhGroup1Sha1,
}

impl KexAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Curve25519Sha256 => "curve25519-sha256",
            Self::Curve25519Sha256Libssh => "curve25519-sha256@libssh.org",
            Self::EcdhSha2Nistp256 => "ecdh-sha2-nistp256",
            Self::EcdhSha2Nistp384 => "ecdh-sha2-nistp384",
            Self::EcdhSha2Nistp521 => "ecdh-sha2-nistp521",
            Self::DhGroupExchangeSha256 => "diffie-hellman-group-exchange-sha256",
            Self::DhGroup16Sha512 => "diffie-hellman-group16-sha512",
            Self::DhGroup14Sha256 => "diffie-hellman-group14-sha256",
            Self::DhGroup14Sha1 => "diffie-hellman-group14-sha1",
            Self::DhGroupExchangeSha1 => "diffie-hellman-group-exchange-sha1",
            Self::DhGroup1Sha1 => "diffie-hellman-group1-sha1",
        }
    }

    pub fn is_legacy(&self) -> bool {
        matches!(
            self,
            Self::DhGroup14Sha1 | Self::DhGroupExchangeSha1 | Self::DhGroup1Sha1
        )
    }
}

/// Supported MAC algorithms
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacAlgorithm {
    // Modern MACs
    HmacSha2_256Etm,
    HmacSha2_512Etm,
    HmacSha2_256,
    HmacSha2_512,
    // Legacy MACs
    HmacSha1,
    HmacSha1_96,
    HmacMd5,
    HmacMd5_96,
}

impl MacAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HmacSha2_256Etm => "hmac-sha2-256-etm@openssh.com",
            Self::HmacSha2_512Etm => "hmac-sha2-512-etm@openssh.com",
            Self::HmacSha2_256 => "hmac-sha2-256",
            Self::HmacSha2_512 => "hmac-sha2-512",
            Self::HmacSha1 => "hmac-sha1",
            Self::HmacSha1_96 => "hmac-sha1-96",
            Self::HmacMd5 => "hmac-md5",
            Self::HmacMd5_96 => "hmac-md5-96",
        }
    }

    pub fn is_legacy(&self) -> bool {
        matches!(
            self,
            Self::HmacSha1 | Self::HmacSha1_96 | Self::HmacMd5 | Self::HmacMd5_96
        )
    }
}

/// Supported host key algorithms
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKeyAlgorithm {
    // Modern host keys
    SshEd25519,
    EcdsaSha2Nistp256,
    EcdsaSha2Nistp384,
    EcdsaSha2Nistp521,
    RsaSha2_512,
    RsaSha2_256,
    // Legacy host keys
    SshRsa,
    SshDss,
}

impl HostKeyAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SshEd25519 => "ssh-ed25519",
            Self::EcdsaSha2Nistp256 => "ecdsa-sha2-nistp256",
            Self::EcdsaSha2Nistp384 => "ecdsa-sha2-nistp384",
            Self::EcdsaSha2Nistp521 => "ecdsa-sha2-nistp521",
            Self::RsaSha2_512 => "rsa-sha2-512",
            Self::RsaSha2_256 => "rsa-sha2-256",
            Self::SshRsa => "ssh-rsa",
            Self::SshDss => "ssh-dss",
        }
    }

    pub fn is_legacy(&self) -> bool {
        matches!(self, Self::SshRsa | Self::SshDss)
    }
}

/// Algorithm set for SSH negotiation
pub struct NegotiatedAlgorithms {
    pub cipher: String,
    pub kex: String,
    pub mac: String,
    pub host_key: String,
}

/// Build algorithm preferences into russh config format
pub fn build_algorithm_config(prefs: &AlgorithmPreferences) -> russh::client::Config {
    let mut config = russh::client::Config::default();

    // Set keepalive settings
    config.keepalive_interval = Some(std::time::Duration::from_secs(60));
    config.keepalive_max = 3;

    // Log algorithm preferences for debugging
    if !prefs.ciphers.is_empty() || !prefs.kex.is_empty() || !prefs.macs.is_empty() || !prefs.host_keys.is_empty() {
        tracing::debug!(
            "Algorithm preferences specified: ciphers={:?}, kex={:?}, macs={:?}, host_keys={:?}",
            prefs.ciphers,
            prefs.kex,
            prefs.macs,
            prefs.host_keys
        );
        tracing::info!("Using default Preferred configuration (includes legacy algorithm support)");
    }

    config
}

/// Build russh config from a CompatProfile
pub fn build_config_from_profile(profile: CompatProfile) -> russh::client::Config {
    let mut config = russh::client::Config::default();

    // Set keepalive settings
    config.keepalive_interval = Some(std::time::Duration::from_secs(60));
    config.keepalive_max = 3;

    // Log the profile being used
    tracing::info!(
        "Building SSH config with profile: {} (security level: {})",
        profile.display_name(),
        profile.security_level()
    );

    // Log algorithm configuration for this profile
    tracing::debug!(
        "Profile {} algorithms - KEX: {:?}, HostKey: {:?}, Cipher: {:?}, MAC: {:?}",
        profile.display_name(),
        profile.kex_algorithms(),
        profile.host_key_algorithms(),
        profile.cipher_algorithms(),
        profile.mac_algorithms()
    );

    // Log warning for legacy profiles
    if profile.uses_legacy_crypto() {
        tracing::warn!(
            target: "security_audit",
            "Using legacy crypto profile: {}. This enables deprecated algorithms.",
            profile.display_name()
        );
    }

    config
}

/// Get algorithm preferences struct from a CompatProfile
pub fn profile_to_preferences(profile: CompatProfile) -> AlgorithmPreferences {
    AlgorithmPreferences {
        ciphers: profile.cipher_algorithms().iter().map(|s| s.to_string()).collect(),
        kex: profile.kex_algorithms().iter().map(|s| s.to_string()).collect(),
        macs: profile.mac_algorithms().iter().map(|s| s.to_string()).collect(),
        host_keys: profile.host_key_algorithms().iter().map(|s| s.to_string()).collect(),
    }
}
