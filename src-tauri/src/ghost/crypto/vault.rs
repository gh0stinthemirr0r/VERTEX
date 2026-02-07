//! GHOST Vault - AES-256-GCM Encryption
//!
//! Secure vault for encrypting/decrypting sensitive data like passwords and keys.

use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use argon2::{password_hash::SaltString, Argon2, PasswordHasher};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::RngCore;
use thiserror::Error;

/// Vault for encrypting/decrypting sensitive data
pub struct GhostVault {
    cipher: Aes256Gcm,
}

#[derive(Debug, Error)]
pub enum GhostVaultError {
    #[error("Encryption error: {0}")]
    Encryption(String),

    #[error("Decryption error: {0}")]
    Decryption(String),

    #[error("Key derivation error: {0}")]
    KeyDerivation(String),

    #[error("Invalid data format")]
    InvalidFormat,
}

impl GhostVault {
    /// Create a new vault with a derived key
    pub fn new(master_password: &str) -> Result<Self, GhostVaultError> {
        let key = Self::derive_key(master_password)?;
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| GhostVaultError::Encryption(e.to_string()))?;

        Ok(Self { cipher })
    }

    /// Create a vault with a default key derived from machine-specific data
    pub fn with_machine_key() -> Result<Self, GhostVaultError> {
        // Use machine-specific data for key derivation
        let machine_id = Self::get_machine_id();
        Self::new(&machine_id)
    }

    /// Get a machine-specific identifier
    fn get_machine_id() -> String {
        // Combine various machine identifiers
        let hostname = whoami::fallible::hostname().unwrap_or_else(|_| "unknown".into());
        let username = whoami::username();
        let platform = whoami::platform().to_string();

        format!("{}:{}:{}", hostname, username, platform)
    }

    /// Derive an encryption key from a password
    fn derive_key(password: &str) -> Result<[u8; 32], GhostVaultError> {
        // Use a fixed salt for consistency (in production, consider stored salt)
        let salt = SaltString::encode_b64(b"GHOSTVault")
            .map_err(|e| GhostVaultError::KeyDerivation(e.to_string()))?;

        let argon2 = Argon2::default();

        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| GhostVaultError::KeyDerivation(e.to_string()))?;

        let hash_bytes = hash.hash.ok_or(GhostVaultError::KeyDerivation(
            "Failed to get hash output".into(),
        ))?;

        let mut key = [0u8; 32];
        key.copy_from_slice(&hash_bytes.as_bytes()[..32]);

        Ok(key)
    }

    /// Encrypt a string
    pub fn encrypt(&self, plaintext: &str) -> Result<String, GhostVaultError> {
        // Generate random nonce
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Encrypt
        let ciphertext = self
            .cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|e| GhostVaultError::Encryption(e.to_string()))?;

        // Combine nonce + ciphertext and encode as base64
        let mut combined = Vec::with_capacity(nonce_bytes.len() + ciphertext.len());
        combined.extend_from_slice(&nonce_bytes);
        combined.extend_from_slice(&ciphertext);

        Ok(BASE64.encode(&combined))
    }

    /// Decrypt a string
    pub fn decrypt(&self, encrypted: &str) -> Result<String, GhostVaultError> {
        // Decode from base64
        let combined = BASE64
            .decode(encrypted)
            .map_err(|_| GhostVaultError::InvalidFormat)?;

        if combined.len() < 12 {
            return Err(GhostVaultError::InvalidFormat);
        }

        // Extract nonce and ciphertext
        let (nonce_bytes, ciphertext) = combined.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);

        // Decrypt
        let plaintext = self
            .cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| GhostVaultError::Decryption(e.to_string()))?;

        String::from_utf8(plaintext).map_err(|_| GhostVaultError::Decryption("Invalid UTF-8".into()))
    }
}

impl Default for GhostVault {
    fn default() -> Self {
        // NOTE: Prefer using GhostVault::with_machine_key() directly and handling
        // the Result, rather than using default() which may panic.
        Self::with_machine_key().unwrap_or_else(|e| {
            tracing::error!("Failed to create vault with machine key: {}. Falling back to fixed key.", e);
            // Fallback to a fixed key if machine key fails
            // This is less secure but prevents panics
            Self::new("GHOST_FALLBACK_KEY").expect("Fallback vault creation should never fail")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let vault = GhostVault::new("test_password").unwrap();
        let original = "Hello, World! This is a secret message.";

        let encrypted = vault.encrypt(original).unwrap();
        let decrypted = vault.decrypt(&encrypted).unwrap();

        assert_eq!(original, decrypted);
        assert_ne!(original, encrypted);
    }

    #[test]
    fn test_different_encryptions() {
        let vault = GhostVault::new("test_password").unwrap();
        let original = "Same message";

        let encrypted1 = vault.encrypt(original).unwrap();
        let encrypted2 = vault.encrypt(original).unwrap();

        // Same plaintext should produce different ciphertexts (due to random nonce)
        assert_ne!(encrypted1, encrypted2);

        // Both should decrypt to the same value
        assert_eq!(vault.decrypt(&encrypted1).unwrap(), original);
        assert_eq!(vault.decrypt(&encrypted2).unwrap(), original);
    }
}
