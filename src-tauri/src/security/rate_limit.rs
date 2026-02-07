//! Rate Limiting for IPC Commands
//!
//! Per Software Security Standards Section 12, implements rate limiting
//! to prevent abuse of sensitive operations.

use governor::{Quota, RateLimiter};
use governor::clock::DefaultClock;
use governor::state::{InMemoryState, NotKeyed};
use std::num::NonZeroU32;
use std::sync::Arc;
use parking_lot::RwLock;
use std::collections::HashMap;

/// Rate limiter type alias
type Limiter = RateLimiter<NotKeyed, InMemoryState, DefaultClock>;

/// Rate limit configuration for different operation types
#[derive(Debug, Clone, Copy)]
pub enum RateLimitTier {
    /// Authentication operations: 5 per minute
    Authentication,
    /// Sensitive write operations: 30 per minute
    SensitiveWrite,
    /// Standard API calls: 100 per minute
    Standard,
    /// High-frequency operations: 300 per minute
    HighFrequency,
}

impl RateLimitTier {
    /// Get the quota for this tier
    fn quota(&self) -> Quota {
        match self {
            RateLimitTier::Authentication => {
                // 5 requests per minute (strict for auth)
                Quota::per_minute(NonZeroU32::new(5).expect("non-zero"))
            }
            RateLimitTier::SensitiveWrite => {
                // 30 requests per minute
                Quota::per_minute(NonZeroU32::new(30).expect("non-zero"))
            }
            RateLimitTier::Standard => {
                // 100 requests per minute
                Quota::per_minute(NonZeroU32::new(100).expect("non-zero"))
            }
            RateLimitTier::HighFrequency => {
                // 300 requests per minute (for polling/status checks)
                Quota::per_minute(NonZeroU32::new(300).expect("non-zero"))
            }
        }
    }
}

/// Global rate limiter state
pub struct RateLimitState {
    /// Rate limiters by operation name
    limiters: RwLock<HashMap<String, Arc<Limiter>>>,
}

impl Default for RateLimitState {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimitState {
    /// Create a new rate limit state
    pub fn new() -> Self {
        Self {
            limiters: RwLock::new(HashMap::new()),
        }
    }

    /// Get or create a rate limiter for an operation
    fn get_or_create_limiter(&self, operation: &str, tier: RateLimitTier) -> Arc<Limiter> {
        // Check if limiter exists
        {
            let limiters = self.limiters.read();
            if let Some(limiter) = limiters.get(operation) {
                return limiter.clone();
            }
        }

        // Create new limiter
        let limiter = Arc::new(RateLimiter::direct(tier.quota()));

        {
            let mut limiters = self.limiters.write();
            limiters.insert(operation.to_string(), limiter.clone());
        }

        limiter
    }

    /// Check if an operation is allowed under rate limiting
    /// Returns Ok(()) if allowed, Err with message if rate limited
    pub fn check(&self, operation: &str, tier: RateLimitTier) -> Result<(), String> {
        let limiter = self.get_or_create_limiter(operation, tier);

        match limiter.check() {
            Ok(_) => Ok(()),
            Err(_) => {
                tracing::warn!(
                    operation = %operation,
                    tier = ?tier,
                    "Rate limit exceeded"
                );
                Err(format!(
                    "Rate limit exceeded for operation '{}'. Please try again later.",
                    operation
                ))
            }
        }
    }

    /// Check rate limit for authentication operations (stricter limits)
    pub fn check_auth(&self, operation: &str) -> Result<(), String> {
        self.check(operation, RateLimitTier::Authentication)
    }

    /// Check rate limit for sensitive write operations
    pub fn check_sensitive(&self, operation: &str) -> Result<(), String> {
        self.check(operation, RateLimitTier::SensitiveWrite)
    }

    /// Check rate limit for standard operations
    pub fn check_standard(&self, operation: &str) -> Result<(), String> {
        self.check(operation, RateLimitTier::Standard)
    }
}

/// Macro to add rate limiting to a Tauri command
/// Usage: rate_limit!(state, "operation_name", RateLimitTier::Standard)?;
#[macro_export]
macro_rules! rate_limit {
    ($state:expr, $operation:expr, $tier:expr) => {
        $state.check($operation, $tier)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limit_allows_under_limit() {
        let state = RateLimitState::new();

        // Should allow 5 auth attempts
        for _ in 0..5 {
            assert!(state.check_auth("test_auth").is_ok());
        }
    }

    #[test]
    fn test_rate_limit_blocks_over_limit() {
        let state = RateLimitState::new();

        // Use up the quota
        for _ in 0..5 {
            let _ = state.check_auth("test_auth_block");
        }

        // 6th attempt should be blocked
        assert!(state.check_auth("test_auth_block").is_err());
    }

    #[test]
    fn test_different_operations_have_separate_limits() {
        let state = RateLimitState::new();

        // Use up quota for operation A
        for _ in 0..5 {
            let _ = state.check_auth("operation_a");
        }

        // Operation B should still work
        assert!(state.check_auth("operation_b").is_ok());
    }
}
