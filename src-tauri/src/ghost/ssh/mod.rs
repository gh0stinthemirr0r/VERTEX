//! GHOST SSH Module
//!
//! SSH connection management with compatibility ladder for legacy devices.

mod algorithms;
mod client;
pub mod compat_ladder;
pub mod compat_profiles;
mod config;
mod key_manager;
pub mod known_hosts;
mod session;

pub use algorithms::*;
pub use client::*;
pub use known_hosts::{HostKeyPolicy, HostKeyStatus, KnownHostsManager, init_known_hosts, get_known_hosts};
pub use compat_ladder::{
    ConnectionAttemptDiagnostics, LadderResult, NegotiationFailureCategory,
    ServerOfferedAlgorithms,
};
pub use compat_profiles::{CompatProfile, CompatSettings};
pub use config::*;
pub use key_manager::*;
pub use session::{GhostSshSession, CommandResult};

use thiserror::Error;

/// SSH error types
#[derive(Debug, Error)]
pub enum GhostSshError {
    #[error("Connection error: {0}")]
    Connection(String),

    #[error("Authentication error: {0}")]
    Authentication(String),

    #[error("Channel error: {0}")]
    Channel(String),

    #[error("Not connected")]
    NotConnected,

    #[error("No active channel")]
    NoChannel,

    #[error("Key generation error: {0}")]
    KeyGeneration(String),

    #[error("Key load error: {0}")]
    KeyLoad(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Encryption error: {0}")]
    Encryption(String),

    #[error("IO error: {0}")]
    Io(String),

    #[error("Negotiation failed: {0}")]
    Negotiation(String),

    #[error("Legacy crypto required but not permitted for target {0}")]
    LegacyCryptoRefused(String),

    #[error("Host key verification failed: {0}")]
    HostKeyVerification(String),

    #[error("Host key mismatch for {host}: expected {expected}, got {actual}")]
    HostKeyMismatch {
        host: String,
        expected: String,
        actual: String,
    },
}

impl serde::Serialize for GhostSshError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<russh::Error> for GhostSshError {
    fn from(err: russh::Error) -> Self {
        GhostSshError::Connection(err.to_string())
    }
}

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;
use uuid::Uuid;
use parking_lot::RwLock as ParkingRwLock;
use once_cell::sync::Lazy;

// ═══════════════════════════════════════════════════════════════════════════
// FOCUSED SESSION SUPPORT (for OMNIS integration)
// ═══════════════════════════════════════════════════════════════════════════

/// Information about the focused session
#[derive(Debug, Clone, serde::Serialize)]
pub struct FocusedSessionInfo {
    /// The session ID
    pub session_id: String,
    /// The connection name/host
    pub name: String,
    /// Whether OMNIS is actively using this session
    pub omnis_active: bool,
    /// Timestamp when focused
    pub focused_at: chrono::DateTime<chrono::Utc>,
}

/// Global state for focused session
static FOCUSED_SESSION: Lazy<ParkingRwLock<Option<FocusedSessionInfo>>> =
    Lazy::new(|| ParkingRwLock::new(None));

/// Set the focused session for OMNIS to use
pub fn set_focused_session(session_id: &str, name: &str) {
    let info = FocusedSessionInfo {
        session_id: session_id.to_string(),
        name: name.to_string(),
        omnis_active: false,
        focused_at: chrono::Utc::now(),
    };
    *FOCUSED_SESSION.write() = Some(info);
    tracing::info!("GHOST SSH session {} focused for OMNIS", session_id);
}

/// Clear the focused session
pub fn clear_focused_session() {
    *FOCUSED_SESSION.write() = None;
    tracing::info!("GHOST SSH focused session cleared");
}

/// Get information about the focused session
pub fn get_focused_session_info() -> Option<FocusedSessionInfo> {
    FOCUSED_SESSION.read().clone()
}

/// Check if a session is the focused session
pub fn is_session_focused(session_id: &str) -> bool {
    FOCUSED_SESSION.read()
        .as_ref()
        .map(|f| f.session_id == session_id)
        .unwrap_or(false)
}

/// Mark OMNIS as actively using the focused session
pub fn set_omnis_active(active: bool) {
    if let Some(ref mut info) = *FOCUSED_SESSION.write() {
        info.omnis_active = active;
    }
}

/// Result of a connection with ladder diagnostics
#[derive(Debug)]
pub struct ConnectionResult {
    /// The session ID if successful
    pub session_id: String,
    /// Full ladder diagnostics
    pub diagnostics: LadderResult,
}

/// Manages all SSH sessions
#[derive(Debug)]
pub struct SshManager {
    sessions: Arc<RwLock<HashMap<String, Arc<GhostSshSession>>>>,
}

impl SshManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new SSH session (legacy method, uses default ladder)
    pub async fn create_session(
        &self,
        config: SshConnectionConfig,
        on_output: impl Fn(String) + Send + Sync + 'static,
        on_disconnect: impl Fn(String) + Send + Sync + 'static,
    ) -> Result<String, GhostSshError> {
        let result = self
            .create_session_with_ladder(config, on_output, on_disconnect)
            .await?;
        Ok(result.session_id)
    }

    /// Create a new SSH session using the compatibility ladder
    /// This method attempts connection with increasingly permissive profiles
    /// based on the compat_settings in the config
    pub async fn create_session_with_ladder(
        &self,
        config: SshConnectionConfig,
        on_output: impl Fn(String) + Send + Sync + 'static,
        on_disconnect: impl Fn(String) + Send + Sync + 'static,
    ) -> Result<ConnectionResult, GhostSshError> {
        let session_id = Uuid::new_v4().to_string();
        let start_time = Instant::now();

        let compat_settings = config.compat_settings.clone();
        let mut current_profile = compat_settings.preferred_profile;
        let mut attempts: Vec<ConnectionAttemptDiagnostics> = Vec::new();
        let mut attempt_number: u8 = 0;

        let on_output = Arc::new(on_output);
        let on_disconnect = Arc::new(on_disconnect);

        loop {
            attempt_number += 1;
            let attempt_start = Instant::now();

            tracing::info!(
                "Connection attempt {} for session {} using profile: {}",
                attempt_number,
                session_id,
                current_profile.display_name()
            );

            // Clone config for this attempt
            let mut attempt_config = config.clone();
            // Update algorithm preferences based on current profile
            attempt_config.algorithm_preferences =
                algorithms::profile_to_preferences(current_profile);

            // Attempt connection
            let on_output_clone = on_output.clone();
            let on_disconnect_clone = on_disconnect.clone();
            let result = GhostSshSession::connect(
                session_id.clone(),
                attempt_config,
                Box::new(move |data| on_output_clone(data)),
                Box::new(move |id| on_disconnect_clone(id)),
            )
            .await;

            let attempt_duration = attempt_start.elapsed();

            match result {
                Ok(session) => {
                    // Success!
                    let diagnostics = compat_ladder::create_attempt_diagnostics(
                        current_profile,
                        attempt_number,
                        true,
                        None,
                        attempt_duration,
                    );
                    attempts.push(diagnostics);

                    // Log legacy crypto audit if needed
                    compat_ladder::log_legacy_crypto_audit(
                        &config.host,
                        config.port,
                        current_profile,
                        &LadderResult::success(
                            current_profile,
                            attempts.clone(),
                            start_time.elapsed().as_millis() as u64,
                        ),
                    );

                    let session = Arc::new(session);
                    self.sessions
                        .write()
                        .await
                        .insert(session_id.clone(), session);

                    let ladder_result = LadderResult::success(
                        current_profile,
                        attempts,
                        start_time.elapsed().as_millis() as u64,
                    );

                    // Log warnings
                    for warning in &ladder_result.warnings {
                        tracing::warn!("{}", warning);
                    }

                    return Ok(ConnectionResult {
                        session_id,
                        diagnostics: ladder_result,
                    });
                }
                Err(error) => {
                    // Record this attempt's failure
                    let diagnostics = compat_ladder::create_attempt_diagnostics(
                        current_profile,
                        attempt_number,
                        false,
                        Some(&error),
                        attempt_duration,
                    );
                    attempts.push(diagnostics);

                    tracing::warn!(
                        "Connection attempt {} failed with profile {}: {}",
                        attempt_number,
                        current_profile.display_name(),
                        error
                    );

                    // Check if we should retry with a fallback profile
                    if let Some(next_profile) = compat_ladder::should_retry_with_fallback(
                        &error,
                        current_profile,
                        &compat_settings,
                        attempt_number,
                    ) {
                        tracing::info!(
                            "Falling back from {} to {} for session {}",
                            current_profile.display_name(),
                            next_profile.display_name(),
                            session_id
                        );

                        // Check if fallback to legacy is permitted
                        if next_profile.uses_legacy_crypto() && !compat_settings.can_use_legacy_profile()
                        {
                            tracing::error!(
                                "Legacy crypto required but not permitted for target {}:{}",
                                config.host,
                                config.port
                            );
                            return Err(GhostSshError::LegacyCryptoRefused(format!(
                                "{}:{}",
                                config.host, config.port
                            )));
                        }

                        current_profile = next_profile;
                        continue;
                    }

                    // No more fallbacks available
                    let ladder_result = LadderResult::failure(
                        current_profile,
                        attempts,
                        start_time.elapsed().as_millis() as u64,
                    );

                    tracing::error!(
                        "All connection attempts exhausted for session {}: {}",
                        session_id,
                        ladder_result.summary()
                    );

                    return Err(error);
                }
            }
        }
    }

    /// Get a session by ID
    pub async fn get_session(&self, session_id: &str) -> Option<Arc<GhostSshSession>> {
        self.sessions.read().await.get(session_id).cloned()
    }

    /// Remove a session
    pub async fn remove_session(&self, session_id: &str) -> Result<(), GhostSshError> {
        let session = self.sessions.write().await.remove(session_id);
        if let Some(session) = session {
            session.disconnect().await?;
        }
        Ok(())
    }

    /// Get all active session IDs
    pub async fn get_active_session_ids(&self) -> Vec<String> {
        self.sessions.read().await.keys().cloned().collect()
    }

    /// Check if a session exists
    pub async fn has_session(&self, session_id: &str) -> bool {
        self.sessions.read().await.contains_key(session_id)
    }
}

impl Default for SshManager {
    fn default() -> Self {
        Self::new()
    }
}
