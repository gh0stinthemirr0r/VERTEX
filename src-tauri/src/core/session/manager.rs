//! Session manager for handling concurrent diagnostic sessions

use chrono::Utc;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::ssh::{ConnectionConfig, RusshConnection, SshConnection};
use super::models::{BucketType, DiagnosticSession, SessionStatus, SystemIdentity};
use super::state::SessionStateMachine;
use crate::core::findings::Finding;
use crate::core::scoring::HealthScore;

/// Event types emitted during session execution
#[derive(Debug, Clone)]
pub enum SessionEvent {
    Connected { host: String },
    BucketStarted { bucket: BucketType },
    BucketCompleted { bucket: BucketType, findings_count: usize },
    CommandExecuted { command: String, success: bool },
    FindingDetected { finding: Finding },
    HealthScoreUpdated { score: HealthScore },
    SessionCompleted { health_score: HealthScore },
    SessionFailed { error: String },
    SessionCancelled,
}

/// A single diagnostic session
pub struct Session {
    pub session_id: String,
    config: ConnectionConfig,
    connection: parking_lot::RwLock<Option<Arc<dyn SshConnection>>>,
    state: Arc<SessionStateMachine>,
    event_tx: mpsc::Sender<SessionEvent>,
    findings: parking_lot::RwLock<Vec<Finding>>,
    system_identity: parking_lot::RwLock<Option<SystemIdentity>>,
}

impl Session {
    /// Create a new session
    pub fn new(config: ConnectionConfig, event_tx: mpsc::Sender<SessionEvent>) -> Self {
        Self {
            session_id: Uuid::new_v4().to_string(),
            config,
            connection: parking_lot::RwLock::new(None),
            state: Arc::new(SessionStateMachine::new()),
            event_tx,
            findings: parking_lot::RwLock::new(Vec::new()),
            system_identity: parking_lot::RwLock::new(None),
        }
    }

    /// Connect to the firewall
    pub async fn connect(&self) -> Result<()> {
        if !self.state.transition_to_connecting() {
            return Err(Error::invalid_state(
                "Cannot connect",
                format!("{:?}", self.state.status())
            ));
        }

        match RusshConnection::connect(self.config.clone()).await {
            Ok(conn) => {
                let host = self.config.host.clone();
                *self.connection.write() = Some(Arc::new(conn));
                self.state.transition_to_running();
                let _ = self.event_tx.send(SessionEvent::Connected { host }).await;
                Ok(())
            }
            Err(e) => {
                self.state.transition_to_failed(e.to_string());
                let _ = self.event_tx.send(SessionEvent::SessionFailed {
                    error: e.to_string()
                }).await;
                Err(e)
            }
        }
    }

    /// Execute a command
    pub async fn execute_command(&self, command: &str) -> Result<String> {
        if !self.state.can_execute() {
            return Err(Error::invalid_state(
                "Cannot execute command",
                format!("{:?}", self.state.status())
            ));
        }

        let conn: Arc<dyn SshConnection> = self.connection.read().clone()
            .ok_or_else(|| Error::session("Not connected"))?;

        let output = conn.execute(command).await?;
        self.state.increment_commands();

        let _ = self.event_tx.send(SessionEvent::CommandExecuted {
            command: command.to_string(),
            success: output.success()
        }).await;

        if output.success() {
            Ok(output.stdout)
        } else {
            Err(Error::command_with_text(
                output.stderr,
                command
            ))
        }
    }

    /// Get system identity
    pub async fn get_system_identity(&self) -> Result<SystemIdentity> {
        let output = self.execute_command("show system info").await?;

        let mut identity = SystemIdentity::default();

        for line in output.lines() {
            let parts: Vec<&str> = line.splitn(2, ':').collect();
            if parts.len() == 2 {
                let key = parts[0].trim().to_lowercase();
                let value = parts[1].trim().to_string();

                match key.as_str() {
                    "hostname" => identity.hostname = Some(value),
                    "serial" => identity.serial = Some(value),
                    "model" => identity.model = Some(value),
                    "sw-version" => identity.version = Some(value),
                    "uptime" => identity.uptime = Some(value),
                    _ => {}
                }
            }
        }

        *self.system_identity.write() = Some(identity.clone());
        Ok(identity)
    }

    /// Add a finding and emit both `FindingDetected` and an updated health score.
    pub fn add_finding(&self, finding: Finding) {
        let score = {
            let mut guard = self.findings.write();
            guard.push(finding.clone());
            HealthScore::calculate(&guard)
        };
        self.state.add_findings(1);

        let event_tx = self.event_tx.clone();
        tokio::spawn(async move {
            let _ = event_tx.send(SessionEvent::FindingDetected { finding }).await;
            let _ = event_tx.send(SessionEvent::HealthScoreUpdated { score }).await;
        });
    }

    /// Notify listeners that a diagnostic bucket has started executing.
    pub async fn start_bucket(&self, bucket: BucketType) {
        let _ = self.event_tx.send(SessionEvent::BucketStarted { bucket }).await;
    }

    /// Notify listeners that a diagnostic bucket finished and emit the refreshed score.
    pub async fn complete_bucket(&self, bucket: BucketType, findings_count: usize) {
        let score = HealthScore::calculate(&self.findings.read());
        let _ = self
            .event_tx
            .send(SessionEvent::BucketCompleted {
                bucket,
                findings_count,
            })
            .await;
        let _ = self
            .event_tx
            .send(SessionEvent::HealthScoreUpdated { score })
            .await;
    }

    /// Emit an explicit health score update event.
    pub async fn update_health_score(&self, score: HealthScore) {
        let _ = self
            .event_tx
            .send(SessionEvent::HealthScoreUpdated { score })
            .await;
    }

    /// Get all findings
    pub fn get_findings(&self) -> Vec<Finding> {
        self.findings.read().clone()
    }

    /// Get session status
    pub fn status(&self) -> SessionStatus {
        self.state.status()
    }

    /// Cancel the session
    pub async fn cancel(&self) -> Result<()> {
        if self.state.transition_to_cancelled() {
            let _ = self.event_tx.send(SessionEvent::SessionCancelled).await;
            Ok(())
        } else {
            Err(Error::invalid_state(
                "Cannot cancel",
                format!("{:?}", self.state.status())
            ))
        }
    }

    /// Complete the session
    pub async fn complete(&self, health_score: HealthScore) -> Result<()> {
        if self.state.transition_to_completed() {
            let _ = self.event_tx.send(SessionEvent::SessionCompleted {
                health_score: health_score.clone()
            }).await;
            Ok(())
        } else {
            Err(Error::invalid_state(
                "Cannot complete",
                format!("{:?}", self.state.status())
            ))
        }
    }

    /// Export as DiagnosticSession
    pub fn to_diagnostic_session(&self) -> DiagnosticSession {
        DiagnosticSession {
            id: self.session_id.clone(),
            firewall_host: self.config.host.clone(),
            firewall_name: self.system_identity.read().as_ref()
                .and_then(|i| i.hostname.clone()),
            started_at: Utc::now(),
            ended_at: None,
            status: self.state.status(),
            buckets_executed: Vec::new(),
            findings: self.get_findings(),
            health_score: None,
            system_identity: self.system_identity.read().clone(),
        }
    }
}

/// Manager for multiple concurrent sessions
pub struct SessionManager {
    sessions: DashMap<String, Arc<Session>>,
}

impl SessionManager {
    /// Create a new session manager
    pub fn new() -> Self {
        Self {
            sessions: DashMap::new(),
        }
    }

    /// Create and store a new session
    pub fn create_session(
        &self,
        config: ConnectionConfig,
        event_tx: mpsc::Sender<SessionEvent>
    ) -> Arc<Session> {
        let session = Arc::new(Session::new(config, event_tx));
        self.sessions.insert(session.session_id.clone(), session.clone());
        session
    }

    /// Get a session by ID
    pub fn get_session(&self, session_id: &str) -> Option<Arc<Session>> {
        self.sessions.get(session_id).map(|r| r.value().clone())
    }

    /// List all session IDs
    pub fn list_sessions(&self) -> Vec<String> {
        self.sessions.iter().map(|r| r.key().clone()).collect()
    }

    /// Remove a session
    pub fn remove_session(&self, session_id: &str) -> Option<Arc<Session>> {
        self.sessions.remove(session_id).map(|(_, v)| v)
    }

    /// Get session count
    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
