//! Session state machine with atomic transitions

use parking_lot::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use super::models::SessionStatus;

/// Thread-safe session state with atomic transitions
pub struct SessionStateMachine {
    status: RwLock<SessionStatus>,
    error_message: RwLock<Option<String>>,
    commands_executed: AtomicU64,
    buckets_executed: AtomicU64,
    findings_count: AtomicU64,
}

impl SessionStateMachine {
    /// Create a new state machine
    pub fn new() -> Self {
        Self {
            status: RwLock::new(SessionStatus::Initializing),
            error_message: RwLock::new(None),
            commands_executed: AtomicU64::new(0),
            buckets_executed: AtomicU64::new(0),
            findings_count: AtomicU64::new(0),
        }
    }

    /// Get current status
    pub fn status(&self) -> SessionStatus {
        *self.status.read()
    }

    /// Check if session can accept commands
    pub fn can_execute(&self) -> bool {
        matches!(
            self.status(),
            SessionStatus::Running | SessionStatus::Paused
        )
    }

    /// Check if session is terminal
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.status(),
            SessionStatus::Completed | SessionStatus::Failed | SessionStatus::Cancelled
        )
    }

    /// Transition to connecting state
    pub fn transition_to_connecting(&self) -> bool {
        let mut status = self.status.write();
        if *status == SessionStatus::Initializing {
            *status = SessionStatus::Connecting;
            true
        } else {
            false
        }
    }

    /// Transition to running state
    pub fn transition_to_running(&self) -> bool {
        let mut status = self.status.write();
        if *status == SessionStatus::Connecting {
            *status = SessionStatus::Running;
            true
        } else {
            false
        }
    }

    /// Transition to paused state
    pub fn transition_to_paused(&self) -> bool {
        let mut status = self.status.write();
        if *status == SessionStatus::Running {
            *status = SessionStatus::Paused;
            true
        } else {
            false
        }
    }

    /// Resume from paused state
    pub fn transition_to_resumed(&self) -> bool {
        let mut status = self.status.write();
        if *status == SessionStatus::Paused {
            *status = SessionStatus::Running;
            true
        } else {
            false
        }
    }

    /// Transition to completed state
    pub fn transition_to_completed(&self) -> bool {
        let mut status = self.status.write();
        if *status == SessionStatus::Running || *status == SessionStatus::Paused {
            *status = SessionStatus::Completed;
            true
        } else {
            false
        }
    }

    /// Transition to failed state
    pub fn transition_to_failed(&self, error: impl Into<String>) -> bool {
        let mut status = self.status.write();
        if !matches!(*status, SessionStatus::Completed | SessionStatus::Cancelled) {
            *status = SessionStatus::Failed;
            *self.error_message.write() = Some(error.into());
            true
        } else {
            false
        }
    }

    /// Transition to cancelled state
    pub fn transition_to_cancelled(&self) -> bool {
        let mut status = self.status.write();
        if !matches!(*status, SessionStatus::Completed | SessionStatus::Failed) {
            *status = SessionStatus::Cancelled;
            true
        } else {
            false
        }
    }

    /// Get error message if failed
    pub fn error_message(&self) -> Option<String> {
        self.error_message.read().clone()
    }

    /// Increment command counter
    pub fn increment_commands(&self) {
        self.commands_executed.fetch_add(1, Ordering::SeqCst);
    }

    /// Get commands executed count
    pub fn commands_executed(&self) -> u64 {
        self.commands_executed.load(Ordering::SeqCst)
    }

    /// Increment bucket counter
    pub fn increment_buckets(&self) {
        self.buckets_executed.fetch_add(1, Ordering::SeqCst);
    }

    /// Get buckets executed count
    pub fn buckets_executed(&self) -> u64 {
        self.buckets_executed.load(Ordering::SeqCst)
    }

    /// Add to findings count
    pub fn add_findings(&self, count: u64) {
        self.findings_count.fetch_add(count, Ordering::SeqCst);
    }

    /// Get findings count
    pub fn findings_count(&self) -> u64 {
        self.findings_count.load(Ordering::SeqCst)
    }
}

impl Default for SessionStateMachine {
    fn default() -> Self {
        Self::new()
    }
}
