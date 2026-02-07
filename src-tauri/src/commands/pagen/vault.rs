//! API Key Vault - AES-256-GCM Encryption for API Keys
//!
//! Provides secure encryption and decryption of API keys using AES-256-GCM.
//! The encryption key is derived from machine-specific identifiers to ensure
//! keys are tied to the specific machine.
//!
//! Optionally supports PIN/password-derived keys for additional protection,
//! combining user authentication with machine identifiers.

use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::sync::{OnceLock, RwLock};
use tracing::info;

/// Length of the nonce for AES-GCM (96 bits = 12 bytes)
const NONCE_LENGTH: usize = 12;

/// Cached encryption key derived from machine identifiers (base key)
static VAULT_KEY: OnceLock<[u8; 32]> = OnceLock::new();

/// Optional auth hash for PIN/password-protected vault
/// When set, keys are derived from both machine identifiers AND the auth hash
static AUTH_HASH: RwLock<Option<String>> = RwLock::new(None);

/// Flag indicating if vault protection is enabled
static PROTECTION_ENABLED: RwLock<bool> = RwLock::new(false);

/// Get or derive the vault encryption key (machine-only, base key)
fn get_vault_key() -> &'static [u8; 32] {
    VAULT_KEY.get_or_init(|| {
        derive_machine_key()
    })
}

/// Get the current active encryption key
/// Returns auth-protected key if protection is enabled, otherwise returns base key
fn get_active_vault_key() -> [u8; 32] {
    let protection_enabled = *PROTECTION_ENABLED.read().unwrap();
    if protection_enabled {
        if let Some(ref auth_hash) = *AUTH_HASH.read().unwrap() {
            return derive_protected_key(auth_hash);
        }
    }
    *get_vault_key()
}

/// Derive a key combining machine identifiers with auth hash
fn derive_protected_key(auth_hash: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();

    // Start with machine-specific entropy
    let machine_key = get_vault_key();
    hasher.update(machine_key);

    // Add the auth hash (PIN or password hash)
    hasher.update(auth_hash.as_bytes());

    // Add additional salt for protection mode
    hasher.update(b"VERTEX_VAULT_PROTECTED_v1_2024");

    let result = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&result);
    key
}

/// Set the auth hash for vault protection
pub fn set_auth_hash(hash: Option<String>) {
    let mut auth = AUTH_HASH.write().unwrap();
    *auth = hash;
}

/// Enable vault protection mode
pub fn enable_protection(auth_hash: &str) {
    set_auth_hash(Some(auth_hash.to_string()));
    let mut enabled = PROTECTION_ENABLED.write().unwrap();
    *enabled = true;
    info!("Vault protection enabled");
}

/// Disable vault protection mode
pub fn disable_protection() {
    set_auth_hash(None);
    let mut enabled = PROTECTION_ENABLED.write().unwrap();
    *enabled = false;
    info!("Vault protection disabled");
}

/// Check if vault protection is enabled
pub fn is_protection_enabled() -> bool {
    *PROTECTION_ENABLED.read().unwrap()
}

/// Derive a 256-bit key from machine-specific identifiers
fn derive_machine_key() -> [u8; 32] {
    let mut hasher = Sha256::new();

    // Add machine-specific entropy sources
    // 1. Machine hostname
    if let Ok(hostname) = hostname::get() {
        hasher.update(hostname.to_string_lossy().as_bytes());
    }

    // 2. User name
    let username = whoami::username();
    hasher.update(username.as_bytes());

    // 3. Platform identifier
    hasher.update(whoami::platform().to_string().as_bytes());

    // 4. Application-specific salt
    hasher.update(b"VERTEX_API_VAULT_v1_SALT_2024");

    // 5. Device name for additional entropy
    let devicename = whoami::devicename();
    hasher.update(devicename.as_bytes());

    let result = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&result);

    info!("Vault encryption key derived successfully");
    key
}

/// Encrypted API key with nonce prepended
#[derive(Debug, Clone)]
pub struct EncryptedKey {
    /// Base64-encoded ciphertext with prepended nonce
    pub ciphertext: String,
}

impl EncryptedKey {
    /// Create from base64 encoded string
    pub fn from_base64(s: &str) -> Option<Self> {
        // Verify it looks like valid base64
        if base64::Engine::decode(&base64::engine::general_purpose::STANDARD, s).is_ok() {
            Some(Self { ciphertext: s.to_string() })
        } else {
            None
        }
    }

    /// Get the base64 representation
    pub fn to_base64(&self) -> &str {
        &self.ciphertext
    }
}

/// Encrypt an API key using AES-256-GCM with the active vault key
pub fn encrypt_api_key(plaintext: &str) -> Result<EncryptedKey, String> {
    let key = get_active_vault_key();
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_LENGTH];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // Encrypt
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {}", e))?;

    // Prepend nonce to ciphertext
    let mut combined = Vec::with_capacity(NONCE_LENGTH + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    // Base64 encode
    use base64::Engine;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&combined);

    Ok(EncryptedKey { ciphertext: encoded })
}

/// Decrypt an API key using AES-256-GCM with the active vault key
pub fn decrypt_api_key(encrypted: &EncryptedKey) -> Result<String, String> {
    let key = get_active_vault_key();
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Base64 decode
    use base64::Engine;
    let combined = base64::engine::general_purpose::STANDARD
        .decode(&encrypted.ciphertext)
        .map_err(|e| format!("Base64 decode failed: {}", e))?;

    // Check minimum length (nonce + at least 1 byte + auth tag)
    if combined.len() < NONCE_LENGTH + 17 {
        return Err("Invalid encrypted data: too short".to_string());
    }

    // Split nonce and ciphertext
    let (nonce_bytes, ciphertext) = combined.split_at(NONCE_LENGTH);
    let nonce = Nonce::from_slice(nonce_bytes);

    // Decrypt
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;

    String::from_utf8(plaintext)
        .map_err(|e| format!("Invalid UTF-8 in decrypted data: {}", e))
}

/// Check if a string looks like an encrypted API key (base64 encoded)
pub fn is_encrypted(s: &str) -> bool {
    // Encrypted keys are base64 encoded and should be longer than typical API keys
    // due to the nonce and auth tag overhead
    if s.len() < 50 {
        return false;
    }

    use base64::Engine;
    if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(s) {
        // Must have at least nonce + auth tag + 1 byte
        decoded.len() >= NONCE_LENGTH + 17
    } else {
        false
    }
}

/// Migrate a plaintext API key to encrypted format
pub fn migrate_to_encrypted(plaintext: &str) -> Result<String, String> {
    if is_encrypted(plaintext) {
        // Already encrypted, return as-is
        Ok(plaintext.to_string())
    } else {
        // Encrypt the plaintext key
        let encrypted = encrypt_api_key(plaintext)?;
        Ok(encrypted.to_base64().to_string())
    }
}

/// Get a decrypted API key, handling both encrypted and legacy plaintext formats
pub fn get_decrypted_key(stored: &str) -> Result<String, String> {
    if is_encrypted(stored) {
        let encrypted = EncryptedKey { ciphertext: stored.to_string() };
        decrypt_api_key(&encrypted)
    } else {
        // Legacy plaintext key - return as-is
        Ok(stored.to_string())
    }
}

/// Encrypt with a specific key (used for re-encryption during protection changes)
pub fn encrypt_with_key(plaintext: &str, key: &[u8; 32]) -> Result<EncryptedKey, String> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_LENGTH];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // Encrypt
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {}", e))?;

    // Prepend nonce to ciphertext
    let mut combined = Vec::with_capacity(NONCE_LENGTH + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    // Base64 encode
    use base64::Engine;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&combined);

    Ok(EncryptedKey { ciphertext: encoded })
}

/// Decrypt with a specific key (used for re-encryption during protection changes)
pub fn decrypt_with_key(encrypted: &EncryptedKey, key: &[u8; 32]) -> Result<String, String> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Base64 decode
    use base64::Engine;
    let combined = base64::engine::general_purpose::STANDARD
        .decode(&encrypted.ciphertext)
        .map_err(|e| format!("Base64 decode failed: {}", e))?;

    // Check minimum length (nonce + at least 1 byte + auth tag)
    if combined.len() < NONCE_LENGTH + 17 {
        return Err("Invalid encrypted data: too short".to_string());
    }

    // Split nonce and ciphertext
    let (nonce_bytes, ciphertext) = combined.split_at(NONCE_LENGTH);
    let nonce = Nonce::from_slice(nonce_bytes);

    // Decrypt
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;

    String::from_utf8(plaintext)
        .map_err(|e| format!("Invalid UTF-8 in decrypted data: {}", e))
}

/// Re-encrypt a key from one key to another
/// Used when enabling/disabling vault protection
pub fn reencrypt_key(encrypted_data: &str, from_key: &[u8; 32], to_key: &[u8; 32]) -> Result<String, String> {
    if !is_encrypted(encrypted_data) {
        // Not encrypted, just encrypt with target key
        let encrypted = encrypt_with_key(encrypted_data, to_key)?;
        return Ok(encrypted.to_base64().to_string());
    }

    // Decrypt with source key
    let encrypted = EncryptedKey { ciphertext: encrypted_data.to_string() };
    let plaintext = decrypt_with_key(&encrypted, from_key)?;

    // Re-encrypt with target key
    let reencrypted = encrypt_with_key(&plaintext, to_key)?;
    Ok(reencrypted.to_base64().to_string())
}

/// Get the machine-only key (for disabling protection)
pub fn get_machine_key() -> [u8; 32] {
    *get_vault_key()
}

/// Get the protected key derived from an auth hash
pub fn get_protected_key(auth_hash: &str) -> [u8; 32] {
    derive_protected_key(auth_hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let original = "LUFRPT1234567890abcdefghijklmnopqrstuvwxyz";

        let encrypted = encrypt_api_key(original).unwrap();
        let decrypted = decrypt_api_key(&encrypted).unwrap();

        assert_eq!(original, decrypted);
    }

    #[test]
    fn test_is_encrypted_detection() {
        let plaintext = "LUFRPT1234567890";
        assert!(!is_encrypted(plaintext));

        let encrypted = encrypt_api_key(plaintext).unwrap();
        assert!(is_encrypted(encrypted.to_base64()));
    }

    #[test]
    fn test_migration() {
        let plaintext = "LUFRPT1234567890";

        // First migration should encrypt
        let migrated = migrate_to_encrypted(plaintext).unwrap();
        assert!(is_encrypted(&migrated));

        // Second migration should return the same (already encrypted)
        let migrated2 = migrate_to_encrypted(&migrated).unwrap();
        assert_eq!(migrated, migrated2);

        // Should decrypt back to original
        let decrypted = get_decrypted_key(&migrated).unwrap();
        assert_eq!(plaintext, decrypted);
    }
}
