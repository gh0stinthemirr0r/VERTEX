//! GHOSTSUITE State - State management for network tools

use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

use super::types::*;

/// GHOSTSUITE state management
#[derive(Debug, Default)]
pub struct GhostSuiteState {
    /// DNS query log
    pub dns_query_log: RwLock<Vec<DnsQueryLogEntry>>,
    /// SNMP target cache
    pub snmp_targets: RwLock<HashMap<String, SnmpTarget>>,
    /// Active probe sessions
    pub probe_sessions: RwLock<HashMap<String, ProbeSession>>,
}

impl GhostSuiteState {
    pub fn new() -> Self {
        Self::default()
    }
}

/// DNS query log entry
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DnsQueryLogEntry {
    pub id: String,
    pub domain: String,
    pub record_type: RecordType,
    pub resolver: String,
    pub response_time_ms: f64,
    pub record_count: usize,
    pub success: bool,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Active probe session tracking
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProbeSession {
    pub id: String,
    pub probe_type: String,
    pub target: String,
    pub status: ProbeStatus,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub last_update: chrono::DateTime<chrono::Utc>,
}
