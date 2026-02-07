//! Account Lockout for Authentication
//!
//! Per Software Security Standards Section 4.1, implements account lockout
//! after 5 consecutive failed authentication attempts. Lockout duration is 15 minutes.

use parking_lot::RwLock;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Maximum consecutive failures before lockout
const MAX_FAILURES: u32 = 5;

/// Lockout duration in minutes
const LOCKOUT_DURATION_MINS: u64 = 15;

/// Tracks authentication failure state for an operation
#[derive(Debug, Clone)]
struct FailureState {
    /// Number of consecutive failures
    consecutive_failures: u32,
    /// When the lockout expires (if locked out)
    lockout_until: Option<Instant>,
    /// Last failure timestamp
    last_failure: Option<Instant>,
}

impl Default for FailureState {
    fn default() -> Self {
        Self {
            consecutive_failures: 0,
            lockout_until: None,
            last_failure: None,
        }
    }
}

/// Account lockout state manager
pub struct LockoutState {
    /// Failure tracking by operation name
    failures: RwLock<HashMap<String, FailureState>>,
}

impl Default for LockoutState {
    fn default() -> Self {
        Self::new()
    }
}

impl LockoutState {
    /// Create a new lockout state manager
    pub fn new() -> Self {
        Self {
            failures: RwLock::new(HashMap::new()),
        }
    }

    /// Check if an operation is currently locked out
    /// Returns Ok(()) if not locked out, Err with message and remaining time if locked
    pub fn check_lockout(&self, operation: &str) -> Result<(), String> {
        let failures = self.failures.read();

        if let Some(state) = failures.get(operation) {
            if let Some(lockout_until) = state.lockout_until {
                if Instant::now() < lockout_until {
                    let remaining = lockout_until.duration_since(Instant::now());
                    let remaining_mins = remaining.as_secs() / 60;
                    let remaining_secs = remaining.as_secs() % 60;

                    tracing::warn!(
                        operation = %operation,
                        remaining_mins = remaining_mins,
                        remaining_secs = remaining_secs,
                        "Account locked out due to too many failed attempts"
                    );

                    return Err(format!(
                        "Account locked due to too many failed attempts. Try again in {} min {} sec.",
                        remaining_mins, remaining_secs
                    ));
                }
            }
        }

        Ok(())
    }

    /// Record a failed authentication attempt
    /// Returns Err if this failure triggers a lockout
    pub fn record_failure(&self, operation: &str) -> Result<(), String> {
        let mut failures = self.failures.write();
        let state = failures.entry(operation.to_string()).or_default();

        // Check if lockout has expired
        if let Some(lockout_until) = state.lockout_until {
            if Instant::now() >= lockout_until {
                // Lockout expired, reset state
                state.consecutive_failures = 0;
                state.lockout_until = None;
            }
        }

        state.consecutive_failures += 1;
        state.last_failure = Some(Instant::now());

        let failures_count = state.consecutive_failures;
        let remaining_attempts = MAX_FAILURES.saturating_sub(failures_count);

        tracing::warn!(
            operation = %operation,
            consecutive_failures = failures_count,
            remaining_attempts = remaining_attempts,
            "Authentication failure recorded"
        );

        // Check if we need to trigger lockout
        if state.consecutive_failures >= MAX_FAILURES {
            state.lockout_until = Some(Instant::now() + Duration::from_secs(LOCKOUT_DURATION_MINS * 60));

            tracing::error!(
                operation = %operation,
                lockout_duration_mins = LOCKOUT_DURATION_MINS,
                "Account locked out after {} consecutive failures",
                MAX_FAILURES
            );

            return Err(format!(
                "Account locked for {} minutes due to {} consecutive failed attempts.",
                LOCKOUT_DURATION_MINS, MAX_FAILURES
            ));
        }

        Ok(())
    }

    /// Record a successful authentication (resets failure count)
    pub fn record_success(&self, operation: &str) {
        let mut failures = self.failures.write();

        if let Some(state) = failures.get_mut(operation) {
            if state.consecutive_failures > 0 {
                tracing::info!(
                    operation = %operation,
                    previous_failures = state.consecutive_failures,
                    "Authentication successful, resetting failure count"
                );
            }
            state.consecutive_failures = 0;
            state.lockout_until = None;
            state.last_failure = None;
        }
    }

    /// Get the number of consecutive failures for an operation
    pub fn get_failure_count(&self, operation: &str) -> u32 {
        let failures = self.failures.read();
        failures.get(operation).map(|s| s.consecutive_failures).unwrap_or(0)
    }

    /// Check if an operation is currently locked out
    pub fn is_locked_out(&self, operation: &str) -> bool {
        self.check_lockout(operation).is_err()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allows_attempts_under_limit() {
        let state = LockoutState::new();

        // Should allow up to MAX_FAILURES - 1 attempts
        for _ in 0..(MAX_FAILURES - 1) {
            assert!(state.check_lockout("test_op").is_ok());
            assert!(state.record_failure("test_op").is_ok());
        }

        // Should still not be locked out
        assert!(state.check_lockout("test_op").is_ok());
    }

    #[test]
    fn test_locks_out_after_max_failures() {
        let state = LockoutState::new();

        // Record MAX_FAILURES failures
        for i in 0..MAX_FAILURES {
            assert!(state.check_lockout("test_lockout").is_ok());
            if i < MAX_FAILURES - 1 {
                assert!(state.record_failure("test_lockout").is_ok());
            } else {
                // Last failure should trigger lockout
                assert!(state.record_failure("test_lockout").is_err());
            }
        }

        // Should now be locked out
        assert!(state.check_lockout("test_lockout").is_err());
    }

    #[test]
    fn test_success_resets_failure_count() {
        let state = LockoutState::new();

        // Record some failures
        for _ in 0..3 {
            let _ = state.record_failure("test_reset");
        }

        assert_eq!(state.get_failure_count("test_reset"), 3);

        // Record success
        state.record_success("test_reset");

        // Failure count should be reset
        assert_eq!(state.get_failure_count("test_reset"), 0);
    }

    #[test]
    fn test_different_operations_tracked_separately() {
        let state = LockoutState::new();

        // Lock out operation A
        for _ in 0..MAX_FAILURES {
            let _ = state.record_failure("op_a");
        }

        assert!(state.is_locked_out("op_a"));
        assert!(!state.is_locked_out("op_b"));
    }
}
