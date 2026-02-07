//! OMNNIS Session Management
//!
//! Manages the lifecycle of OMNNIS monitoring sessions including
//! dual-channel (API + SSH) connection management and session state.

use crate::eklipse::omnnis::types::*;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

/// OMNNIS Session
///
/// Represents an active monitoring session for a single firewall target.
/// Manages both API and SSH channels, metric storage, and warning state.
#[derive(Debug)]
pub struct OmnnisSession {
    /// Unique session identifier
    pub id: String,
    /// Target firewall information
    pub target: FirewallTarget,
    /// Currently active scenario
    pub active_scenario: String,
    /// API channel connection status
    pub api_status: ChannelStatus,
    /// SSH channel connection status
    pub ssh_status: ChannelStatus,
    /// Session start time
    pub started_at: DateTime<Utc>,
    /// Active warnings
    pub warnings: Vec<EarlyWarning>,
    /// Active log loops
    pub active_loops: Vec<String>,
    /// Broadcast sender for WebSocket messages
    pub ws_tx: broadcast::Sender<OmnnisWsMessage>,
}

impl OmnnisSession {
    /// Create a new OMNNIS session
    pub fn new(target: FirewallTarget, scenario: Option<String>) -> Self {
        let (ws_tx, _) = broadcast::channel(1024);

        Self {
            id: Uuid::new_v4().to_string(),
            target,
            active_scenario: scenario.unwrap_or_else(|| BuiltinScenarioId::GeneralHealth.as_str().to_string()),
            api_status: ChannelStatus::Disconnected,
            ssh_status: ChannelStatus::Disconnected,
            started_at: Utc::now(),
            warnings: Vec::new(),
            active_loops: Vec::new(),
            ws_tx,
        }
    }

    /// Get session info for serialization
    pub fn info(&self) -> OmnnisSessionInfo {
        OmnnisSessionInfo {
            id: self.id.clone(),
            firewall_target: self.target.clone(),
            active_scenario: self.active_scenario.clone(),
            api_channel_status: self.api_status,
            ssh_channel_status: self.ssh_status,
            started_at: self.started_at,
            uptime_seconds: (Utc::now() - self.started_at).num_seconds() as u64,
            warnings: self.warnings.clone(),
            active_loops: self.active_loops.clone(),
        }
    }

    /// Update API channel status
    pub fn set_api_status(&mut self, status: ChannelStatus) {
        self.api_status = status;
        let _ = self.ws_tx.send(OmnnisWsMessage::ChannelStatus {
            channel: DataSource::Api,
            status,
        });
    }

    /// Update SSH channel status
    pub fn set_ssh_status(&mut self, status: ChannelStatus) {
        self.ssh_status = status;
        let _ = self.ws_tx.send(OmnnisWsMessage::ChannelStatus {
            channel: DataSource::Ssh,
            status,
        });
    }

    /// Add a warning
    pub fn add_warning(&mut self, warning: EarlyWarning) {
        let _ = self.ws_tx.send(OmnnisWsMessage::WarningRaised {
            warning: warning.clone(),
        });
        self.warnings.push(warning);
    }

    /// Acknowledge a warning
    pub fn acknowledge_warning(&mut self, warning_id: &str, by: &str) -> bool {
        if let Some(warning) = self.warnings.iter_mut().find(|w| w.id == warning_id) {
            warning.acknowledged = true;
            warning.acknowledged_by = Some(by.to_string());
            warning.acknowledged_at = Some(Utc::now());
            let _ = self.ws_tx.send(OmnnisWsMessage::WarningAcknowledged {
                warning_id: warning_id.to_string(),
                by: by.to_string(),
            });
            true
        } else {
            false
        }
    }

    /// Resolve a warning
    pub fn resolve_warning(&mut self, warning_id: &str) -> bool {
        if let Some(pos) = self.warnings.iter().position(|w| w.id == warning_id) {
            self.warnings.remove(pos);
            let _ = self.ws_tx.send(OmnnisWsMessage::WarningResolved {
                warning_id: warning_id.to_string(),
            });
            true
        } else {
            false
        }
    }

    /// Escalate a warning to a higher tier
    pub fn escalate_warning(&mut self, warning_id: &str, new_tier: WarningTier) -> bool {
        if let Some(warning) = self.warnings.iter_mut().find(|w| w.id == warning_id) {
            if new_tier > warning.tier {
                warning.tier = new_tier;
                warning.updated_at = Utc::now();
                let _ = self.ws_tx.send(OmnnisWsMessage::WarningEscalated {
                    warning_id: warning_id.to_string(),
                    new_tier,
                });
                return true;
            }
        }
        false
    }

    /// Switch to a different scenario
    pub fn switch_scenario(&mut self, scenario_id: String) {
        self.active_scenario = scenario_id;
        let _ = self.ws_tx.send(OmnnisWsMessage::SessionUpdate {
            session: self.info(),
        });
    }

    /// Subscribe to WebSocket updates
    pub fn subscribe(&self) -> broadcast::Receiver<OmnnisWsMessage> {
        self.ws_tx.subscribe()
    }
}

/// Session Manager
///
/// Manages multiple OMNNIS sessions across different firewall targets.
#[derive(Debug, Default)]
pub struct SessionManager {
    sessions: RwLock<HashMap<String, Arc<RwLock<OmnnisSession>>>>,
}

impl SessionManager {
    /// Create a new session manager
    pub fn new() -> Self {
        Self {
            sessions: RwLock::new(HashMap::new()),
        }
    }

    /// Create a new session
    pub async fn create_session(
        &self,
        target: FirewallTarget,
        scenario: Option<String>,
    ) -> Arc<RwLock<OmnnisSession>> {
        let session = OmnnisSession::new(target, scenario);
        let id = session.id.clone();
        let session = Arc::new(RwLock::new(session));

        self.sessions.write().await.insert(id, session.clone());
        session
    }

    /// Get a session by ID
    pub async fn get_session(&self, id: &str) -> Option<Arc<RwLock<OmnnisSession>>> {
        self.sessions.read().await.get(id).cloned()
    }

    /// Remove a session
    pub async fn remove_session(&self, id: &str) -> Option<Arc<RwLock<OmnnisSession>>> {
        self.sessions.write().await.remove(id)
    }

    /// List all sessions
    pub async fn list_sessions(&self) -> Vec<OmnnisSessionInfo> {
        let sessions = self.sessions.read().await;
        let mut result = Vec::with_capacity(sessions.len());

        for session in sessions.values() {
            result.push(session.read().await.info());
        }

        result
    }

    /// Get session count
    pub async fn session_count(&self) -> usize {
        self.sessions.read().await.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation() {
        let target = FirewallTarget {
            connection_id: "test-conn".to_string(),
            host: "192.168.1.1".to_string(),
            display_name: "Test Firewall".to_string(),
            model: Some("PA-5260".to_string()),
            serial_number: None,
            pan_os_version: None,
        };

        let session = OmnnisSession::new(target, None);

        assert!(!session.id.is_empty());
        assert_eq!(session.active_scenario, "general_health");
        assert_eq!(session.api_status, ChannelStatus::Disconnected);
        assert_eq!(session.ssh_status, ChannelStatus::Disconnected);
    }

    #[test]
    fn test_warning_lifecycle() {
        let target = FirewallTarget {
            connection_id: "test".to_string(),
            host: "test".to_string(),
            display_name: "Test".to_string(),
            model: None,
            serial_number: None,
            pan_os_version: None,
        };

        let mut session = OmnnisSession::new(target, None);

        // Create a test warning
        let warning = EarlyWarning {
            id: "warn-1".to_string(),
            tier: WarningTier::Warning,
            title: "Test Warning".to_string(),
            description: "Test description".to_string(),
            category: MetricCategory::System,
            trigger_metric: MetricSnapshot {
                name: "cpu".to_string(),
                category: MetricCategory::System,
                value: MetricValue::Number(85.0),
                unit: "%".to_string(),
                timestamp: Utc::now(),
                trend: None,
                delta: None,
                warning_level: Some(WarningLevel::Warning),
            },
            correlated_metrics: vec![],
            matched_pattern: None,
            time_to_impact: None,
            recommended_actions: vec![],
            diagnostic_commands: vec![],
            references: vec![],
            raised_at: Utc::now(),
            updated_at: Utc::now(),
            acknowledged: false,
            acknowledged_by: None,
            acknowledged_at: None,
        };

        session.add_warning(warning);
        assert_eq!(session.warnings.len(), 1);

        // Acknowledge
        assert!(session.acknowledge_warning("warn-1", "admin"));
        assert!(session.warnings[0].acknowledged);

        // Escalate
        assert!(session.escalate_warning("warn-1", WarningTier::Critical));
        assert_eq!(session.warnings[0].tier, WarningTier::Critical);

        // Resolve
        assert!(session.resolve_warning("warn-1"));
        assert!(session.warnings.is_empty());
    }
}
