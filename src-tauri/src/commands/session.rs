//! Session-related Tauri commands

use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};
use tokio::sync::mpsc;

use crate::core::session::{DiagnosticSession, SessionEvent, SessionManager, SessionStatus};
use crate::ssh::{AuthMethod, ConnectionConfig, SecureString};

/// Application state
pub struct AppState {
    pub session_manager: SessionManager,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            session_manager: SessionManager::new(),
        }
    }
}

/// Request to start a new session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartSessionRequest {
    pub host: String,
    pub port: Option<u16>,
    pub username: String,
    pub password: Option<String>,
    pub mode: Option<String>,
}

/// Response with session info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResponse {
    pub session_id: String,
    pub status: SessionStatus,
    pub message: String,
}

/// Map a `SessionEvent` to the `(event name, payload)` pair the frontend listens
/// for in `src/lib/api/events.ts`.
///
/// The enum and the TypeScript contract were designed together and match 1:1,
/// but nothing ever forwarded the events to the webview — the mpsc consumer in
/// `connect` only logged them, so every live UI (progress bars, findings feed,
/// health score) was inert. See docs/06 A2.3.
///
/// `session_id` is added to every payload so multi-session frontends can
/// attribute events. It is additive — the declared TS interfaces don't name it,
/// and structural typing ignores the extra field.
fn session_event_to_ipc(
    session_id: &str,
    event: &SessionEvent,
) -> (&'static str, serde_json::Value) {
    use serde_json::json;
    match event {
        SessionEvent::Connected { host } => (
            "session:connected",
            json!({ "session_id": session_id, "host": host }),
        ),
        SessionEvent::BucketStarted { bucket } => (
            "session:bucket_started",
            json!({ "session_id": session_id, "bucket": bucket }),
        ),
        SessionEvent::BucketCompleted { bucket, findings_count } => (
            "session:bucket_completed",
            json!({ "session_id": session_id, "bucket": bucket, "findings_count": findings_count }),
        ),
        SessionEvent::CommandExecuted { command, success } => (
            "session:command_executed",
            json!({ "session_id": session_id, "command": command, "success": success }),
        ),
        SessionEvent::FindingDetected { finding } => (
            "session:finding_detected",
            json!({ "session_id": session_id, "finding": finding }),
        ),
        // NOTE: the TS payload key here is `score`, while `session:completed`
        // uses `health_score`. That asymmetry is part of the existing contract.
        SessionEvent::HealthScoreUpdated { score } => (
            "session:health_score_updated",
            json!({ "session_id": session_id, "score": score }),
        ),
        SessionEvent::SessionCompleted { health_score } => (
            "session:completed",
            json!({ "session_id": session_id, "health_score": health_score }),
        ),
        SessionEvent::SessionFailed { error } => (
            "session:failed",
            json!({ "session_id": session_id, "error": error }),
        ),
        SessionEvent::SessionCancelled => (
            "session:cancelled",
            json!({ "session_id": session_id }),
        ),
    }
}

/// Connect to a firewall and start a diagnostic session
#[tauri::command]
pub async fn connect(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: StartSessionRequest,
) -> std::result::Result<SessionResponse, String> {
    let host = request.host.clone();

    let config = ConnectionConfig {
        host: request.host.clone(),
        port: request.port.unwrap_or(22),
        username: request.username,
        auth_method: match request.password {
            Some(pwd) => AuthMethod::Password { password: SecureString::new(pwd) },
            None => return Err("Password is required".to_string()),
        },
        connection_timeout_secs: 30,
        command_timeout_secs: 60,
        max_retries: 3,
        retry_delay_ms: 1000,
        keepalive_interval_secs: 30,
    };

    let (event_tx, mut event_rx) = mpsc::channel(100);

    // Create session
    let session = state.session_manager.create_session(config, event_tx);
    let session_id = session.session_id.clone();

    // Spawn event consumer: forward every session event to the webview.
    let session_id_for_events = session_id.clone();
    tokio::spawn(async move {
        while let Some(event) = event_rx.recv().await {
            tracing::debug!("Session {} event: {:?}", session_id_for_events, event);
            let (name, payload) = session_event_to_ipc(&session_id_for_events, &event);
            if let Err(e) = app.emit(name, payload) {
                tracing::warn!("Failed to emit {}: {}", name, e);
            }
        }
    });

    // Actually attempt the SSH connection
    match session.connect().await {
        Ok(()) => {
            Ok(SessionResponse {
                session_id,
                status: SessionStatus::Running,
                message: format!("Connected to {}", host),
            })
        }
        Err(e) => {
            // Remove the failed session
            state.session_manager.remove_session(&session_id);
            Err(format!("Connection failed: {}", e))
        }
    }
}

/// Disconnect from a firewall session (or active GhostXfer session when
/// `session_id` is omitted).
#[tauri::command]
pub async fn disconnect(
    state: State<'_, AppState>,
    session_id: Option<String>,
    connection_id: Option<String>,
) -> std::result::Result<SessionResponse, String> {
    if let Some(sid) = session_id.as_deref() {
        if let Some(session) = state.session_manager.get_session(sid) {
            session.cancel().await.map_err(|e| e.to_string())?;
            state.session_manager.remove_session(sid);

            return Ok(SessionResponse {
                session_id: sid.to_string(),
                status: SessionStatus::Cancelled,
                message: "Session disconnected".to_string(),
            });
        }
        return Err(format!("Session {} not found", sid));
    }

    // GhostXfer views invoke `disconnect` with no `session_id` (or `connectionId`).
    crate::utilities::ghostxfer::commands::gx_disconnect()?;
    Ok(SessionResponse {
        session_id: connection_id.unwrap_or_else(|| "ghostxfer".to_string()),
        status: SessionStatus::Cancelled,
        message: "Disconnected".to_string(),
    })
}

/// List all active sessions
#[tauri::command]
pub async fn list_sessions(
    state: State<'_, AppState>,
) -> std::result::Result<Vec<DiagnosticSession>, String> {
    let session_ids = state.session_manager.list_sessions();
    let mut sessions = Vec::new();

    for session_id in session_ids {
        if let Some(session) = state.session_manager.get_session(&session_id) {
            sessions.push(session.to_diagnostic_session());
        }
    }

    Ok(sessions)
}

/// Get a specific session
#[tauri::command]
pub async fn get_session(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<DiagnosticSession, String> {
    state.session_manager.get_session(&session_id)
        .map(|s| s.to_diagnostic_session())
        .ok_or_else(|| format!("Session {} not found", session_id))
}
