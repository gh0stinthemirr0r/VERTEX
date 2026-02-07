//! Authentication Commands
//!
//! Tauri IPC commands for app-level authentication including
//! password hashing (Argon2id) and verification.
//! Includes rate limiting per Software Security Standards Section 12.

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2, Algorithm, Params, Version,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::security::{RateLimitState, RateLimitTier, LockoutState};

/// Authentication method type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AuthMethod {
    Pin,
    Password,
}

/// Result of password hashing operation
#[derive(Debug, Serialize)]
pub struct HashResult {
    pub hash: String,
    pub method: AuthMethod,
}

/// Hash a password using Argon2id with secure parameters
///
/// Per NIST SP 800-63B and security standards:
/// - Uses Argon2id (hybrid of Argon2i and Argon2d)
/// - Memory: 64 MiB
/// - Iterations: 3
/// - Parallelism: 4
#[tauri::command]
pub async fn auth_hash_password(password: String) -> Result<HashResult, String> {
    // Validate password meets minimum requirements
    if password.len() < 8 {
        return Err("Password must be at least 8 characters".to_string());
    }

    if password.len() > 128 {
        return Err("Password must be at most 128 characters".to_string());
    }

    // Create Argon2id hasher with secure parameters per security standards
    // Memory: 64 MiB, Iterations: 3, Parallelism: 4
    let params = Params::new(
        65536,  // 64 MiB memory cost
        3,      // 3 iterations (time cost)
        4,      // 4 lanes (parallelism)
        None,   // Default output length (32 bytes)
    ).map_err(|e| format!("Failed to create Argon2 params: {}", e))?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    // Generate a random salt
    let salt = SaltString::generate(&mut OsRng);

    // Hash the password
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| format!("Failed to hash password: {}", e))?
        .to_string();

    Ok(HashResult {
        hash: password_hash,
        method: AuthMethod::Password,
    })
}

/// Verify a password against a stored Argon2id hash
/// Rate limited and lockout protected to prevent brute force attacks
/// - Rate limit: 5 attempts per minute
/// - Lockout: 15 minutes after 5 consecutive failures
#[tauri::command]
pub async fn auth_verify_password(
    rate_limit: tauri::State<'_, Arc<RateLimitState>>,
    lockout: tauri::State<'_, Arc<LockoutState>>,
    password: String,
    hash: String,
) -> Result<bool, String> {
    const OP: &str = "auth_verify_password";

    // Check lockout first (before rate limiting to preserve rate limit budget)
    lockout.check_lockout(OP)?;

    // Apply rate limiting for authentication
    rate_limit.check(OP, RateLimitTier::Authentication)?;

    // Verify password
    let result = verify_password_internal(&password, &hash)?;

    if result {
        // Success - reset failure count
        lockout.record_success(OP);
        Ok(true)
    } else {
        // Failure - record it (may trigger lockout)
        let _ = lockout.record_failure(OP);
        Ok(false)
    }
}

/// Internal password verification logic (for testing)
fn verify_password_internal(password: &str, hash: &str) -> Result<bool, String> {
    // Parse the stored hash
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| format!("Invalid hash format: {}", e))?;

    // Verify using default Argon2 (parameters are stored in the hash)
    let argon2 = Argon2::default();

    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(e) => Err(format!("Verification error: {}", e)),
    }
}

/// Hash a PIN using SHA-256 (faster for short PINs, called from frontend)
/// Note: This is for PINs only. Passwords should use auth_hash_password.
#[tauri::command]
pub async fn auth_hash_pin(pin: String) -> Result<HashResult, String> {
    use sha2::{Sha256, Digest};

    // Validate PIN
    if pin.len() < 4 || pin.len() > 8 {
        return Err("PIN must be 4-8 characters".to_string());
    }

    // Hash with application-specific salt
    let mut hasher = Sha256::new();
    hasher.update(pin.as_bytes());
    hasher.update(b"vertex-pin-salt-2024");
    let result = hasher.finalize();

    Ok(HashResult {
        hash: hex::encode(result),
        method: AuthMethod::Pin,
    })
}

/// Verify a PIN against a stored SHA-256 hash
/// Rate limited and lockout protected to prevent brute force attacks
/// - Rate limit: 5 attempts per minute
/// - Lockout: 15 minutes after 5 consecutive failures
#[tauri::command]
pub async fn auth_verify_pin(
    rate_limit: tauri::State<'_, Arc<RateLimitState>>,
    lockout: tauri::State<'_, Arc<LockoutState>>,
    pin: String,
    hash: String,
) -> Result<bool, String> {
    const OP: &str = "auth_verify_pin";

    // Check lockout first (before rate limiting to preserve rate limit budget)
    lockout.check_lockout(OP)?;

    // Apply rate limiting for authentication
    rate_limit.check(OP, RateLimitTier::Authentication)?;

    // Verify PIN
    let result = verify_pin_internal(&pin, &hash);

    if result {
        // Success - reset failure count
        lockout.record_success(OP);
        Ok(true)
    } else {
        // Failure - record it (may trigger lockout)
        let _ = lockout.record_failure(OP);
        Ok(false)
    }
}

/// Internal PIN verification logic (for testing)
fn verify_pin_internal(pin: &str, hash: &str) -> bool {
    use sha2::{Sha256, Digest};

    // Hash the provided PIN
    let mut hasher = Sha256::new();
    hasher.update(pin.as_bytes());
    hasher.update(b"vertex-pin-salt-2024");
    let result = hasher.finalize();
    let computed_hash = hex::encode(result);

    // Constant-time comparison to prevent timing attacks
    constant_time_eq(computed_hash.as_bytes(), hash.as_bytes())
}

/// Constant-time string comparison to prevent timing attacks
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut result = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }
    result == 0
}

/// Validate password complexity requirements
#[tauri::command]
pub fn auth_validate_password_strength(password: String) -> Result<PasswordStrength, String> {
    let mut score: u8 = 0;
    let mut feedback = Vec::new();

    // Length check
    if password.len() >= 8 {
        score += 1;
    } else {
        feedback.push("Password must be at least 8 characters".to_string());
    }

    if password.len() >= 12 {
        score += 1;
    }

    if password.len() >= 16 {
        score += 1;
    }

    // Character class checks
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password.chars().any(|c| !c.is_alphanumeric());

    if has_lowercase {
        score += 1;
    } else {
        feedback.push("Add lowercase letters".to_string());
    }

    if has_uppercase {
        score += 1;
    } else {
        feedback.push("Add uppercase letters".to_string());
    }

    if has_digit {
        score += 1;
    } else {
        feedback.push("Add numbers".to_string());
    }

    if has_special {
        score += 1;
    } else {
        feedback.push("Add special characters".to_string());
    }

    // Check for common patterns
    let lowercase = password.to_lowercase();
    let common_patterns = ["password", "123456", "qwerty", "admin", "vertex"];
    for pattern in common_patterns {
        if lowercase.contains(pattern) {
            score = score.saturating_sub(2);
            feedback.push(format!("Avoid common patterns like '{}'", pattern));
            break;
        }
    }

    let strength = match score {
        0..=2 => PasswordStrengthLevel::Weak,
        3..=4 => PasswordStrengthLevel::Fair,
        5..=6 => PasswordStrengthLevel::Good,
        _ => PasswordStrengthLevel::Strong,
    };

    let meets_requirements = password.len() >= 8
        && has_lowercase
        && has_uppercase
        && (has_digit || has_special);

    Ok(PasswordStrength {
        score,
        strength,
        meets_requirements,
        feedback,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PasswordStrengthLevel {
    Weak,
    Fair,
    Good,
    Strong,
}

#[derive(Debug, Serialize)]
pub struct PasswordStrength {
    pub score: u8,
    pub strength: PasswordStrengthLevel,
    pub meets_requirements: bool,
    pub feedback: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_password_hash_and_verify() {
        let password = "SecureP@ss123!";

        let result = auth_hash_password(password.to_string()).await.unwrap();
        assert!(result.hash.starts_with("$argon2id$"));

        // Verify correct password (using internal function to bypass rate limiting)
        let valid = verify_password_internal(password, &result.hash).unwrap();
        assert!(valid);

        // Verify incorrect password
        let invalid = verify_password_internal("wrong", &result.hash).unwrap();
        assert!(!invalid);
    }

    #[tokio::test]
    async fn test_pin_hash_and_verify() {
        let pin = "1234";

        let result = auth_hash_pin(pin.to_string()).await.unwrap();
        assert_eq!(result.hash.len(), 64); // SHA-256 hex = 64 chars

        // Verify correct PIN (using internal function to bypass rate limiting)
        let valid = verify_pin_internal(pin, &result.hash);
        assert!(valid);

        // Verify incorrect PIN
        let invalid = verify_pin_internal("9999", &result.hash);
        assert!(!invalid);
    }

    #[test]
    fn test_password_strength() {
        // Weak password
        let weak = auth_validate_password_strength("abc".to_string()).unwrap();
        assert!(!weak.meets_requirements);

        // Strong password
        let strong = auth_validate_password_strength("SecureP@ss123!".to_string()).unwrap();
        assert!(strong.meets_requirements);
        assert!(matches!(strong.strength, PasswordStrengthLevel::Good | PasswordStrengthLevel::Strong));
    }
}
