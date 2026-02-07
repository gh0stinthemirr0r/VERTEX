//! GHOST SSH Key Manager
//!
//! SSH key generation, loading, and management.

use russh_keys::key::KeyPair;
use serde::{Deserialize, Serialize};
use std::path::Path;

use super::GhostSshError;

/// SSH key types
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KeyType {
    Ed25519,
    Rsa2048,
    Rsa4096,
    Ecdsa256,
    Ecdsa384,
    Ecdsa521,
}

impl KeyType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ed25519 => "ed25519",
            Self::Rsa2048 => "rsa-2048",
            Self::Rsa4096 => "rsa-4096",
            Self::Ecdsa256 => "ecdsa-256",
            Self::Ecdsa384 => "ecdsa-384",
            Self::Ecdsa521 => "ecdsa-521",
        }
    }
}

/// SSH key information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshKeyInfo {
    pub id: String,
    pub name: String,
    pub key_type: KeyType,
    pub public_key: String,
    pub private_key_path: String,
    pub fingerprint: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// SSH key manager
pub struct KeyManager;

impl KeyManager {
    /// Generate a new SSH key pair
    pub fn generate_key(
        key_type: KeyType,
        _passphrase: Option<&str>,
        output_path: &Path,
    ) -> Result<SshKeyInfo, GhostSshError> {
        let key_pair = match key_type {
            KeyType::Ed25519 => KeyPair::generate_ed25519(),
            KeyType::Rsa2048 => KeyPair::generate_rsa(2048, russh_keys::key::SignatureHash::SHA2_256)
                .ok_or_else(|| GhostSshError::KeyGeneration("Failed to generate RSA-2048 key".into()))?,
            KeyType::Rsa4096 => KeyPair::generate_rsa(4096, russh_keys::key::SignatureHash::SHA2_512)
                .ok_or_else(|| GhostSshError::KeyGeneration("Failed to generate RSA-4096 key".into()))?,
            KeyType::Ecdsa256 | KeyType::Ecdsa384 | KeyType::Ecdsa521 => {
                // ECDSA key generation - using ed25519 as fallback
                // TODO: Proper ECDSA support when russh_keys supports it
                KeyPair::generate_ed25519()
            }
        };

        // Get public key
        let public_key = key_pair.clone_public_key()
            .map_err(|e| GhostSshError::KeyGeneration(format!("{:?}", e)))?;

        // Calculate fingerprint
        let fingerprint = public_key.fingerprint();

        // Encode public key to OpenSSH format
        let public_key_str = russh_keys::PublicKeyBase64::public_key_base64(&public_key);

        // Save private key
        let private_key_path = output_path.to_path_buf();
        let mut pem_vec = Vec::new();
        russh_keys::encode_pkcs8_pem(&key_pair, &mut pem_vec)
            .map_err(|e| GhostSshError::KeyGeneration(format!("{:?}", e)))?;
        std::fs::write(&private_key_path, pem_vec)
            .map_err(|e| GhostSshError::KeyGeneration(e.to_string()))?;

        // Save public key
        let public_key_path = private_key_path.with_extension("pub");
        let pub_key_content = format!(
            "{} {} {}",
            key_type.as_str(),
            public_key_str,
            whoami::username()
        );
        std::fs::write(&public_key_path, pub_key_content)
            .map_err(|e| GhostSshError::KeyGeneration(e.to_string()))?;

        Ok(SshKeyInfo {
            id: uuid::Uuid::new_v4().to_string(),
            name: output_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("key")
                .to_string(),
            key_type,
            public_key: public_key_str,
            private_key_path: private_key_path.to_string_lossy().to_string(),
            fingerprint,
            created_at: chrono::Utc::now(),
        })
    }

    /// Load an existing SSH key
    pub fn load_key(private_key_path: &Path, passphrase: Option<&str>) -> Result<SshKeyInfo, GhostSshError> {
        let key_pair = russh_keys::load_secret_key(private_key_path, passphrase)
            .map_err(|e| GhostSshError::KeyLoad(format!("{:?}", e)))?;

        let public_key = key_pair.clone_public_key()
            .map_err(|e| GhostSshError::KeyLoad(format!("{:?}", e)))?;

        let fingerprint = public_key.fingerprint();
        let public_key_str = russh_keys::PublicKeyBase64::public_key_base64(&public_key);

        // Determine key type
        let key_type = match &public_key {
            russh_keys::key::PublicKey::Ed25519(_) => KeyType::Ed25519,
            russh_keys::key::PublicKey::RSA { .. } => KeyType::Rsa4096,
            _ => KeyType::Ed25519,
        };

        Ok(SshKeyInfo {
            id: uuid::Uuid::new_v4().to_string(),
            name: private_key_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("key")
                .to_string(),
            key_type,
            public_key: public_key_str,
            private_key_path: private_key_path.to_string_lossy().to_string(),
            fingerprint,
            created_at: chrono::Utc::now(),
        })
    }

    /// Get the default SSH keys directory
    pub fn default_keys_dir() -> Option<std::path::PathBuf> {
        dirs::home_dir().map(|home| home.join(".ssh"))
    }

    /// List all SSH keys in a directory
    pub fn list_keys(dir: &Path) -> Result<Vec<SshKeyInfo>, GhostSshError> {
        let mut keys = Vec::new();

        if !dir.exists() {
            return Ok(keys);
        }

        for entry in std::fs::read_dir(dir).map_err(|e| GhostSshError::KeyLoad(e.to_string()))? {
            let entry = entry.map_err(|e| GhostSshError::KeyLoad(e.to_string()))?;
            let path = entry.path();

            // Skip public keys and non-files
            if path.extension().map_or(false, |ext| ext == "pub") || !path.is_file() {
                continue;
            }

            // Try to load as SSH key
            if let Ok(key_info) = Self::load_key(&path, None) {
                keys.push(key_info);
            }
        }

        Ok(keys)
    }
}
