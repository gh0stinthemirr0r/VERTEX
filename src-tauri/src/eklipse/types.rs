//! EKLIPSE Type Definitions
//!
//! Data structures for telemetry, metrics, alerts, and system state.
//! Phase 2: Enhanced with MetricPoint, Scenarios, Predictions, and real-time streaming support.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

// ═══════════════════════════════════════════════════════════════════════════════
// CORE METRIC TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Data source for metrics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataSource {
    Api,
    Ssh,
    Computed,
}

/// Metric categories for organization and filtering
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricCategory {
    Cpu,
    Memory,
    Sessions,
    Buffers,
    Throughput,
    Drops,
    Threats,
    Ha,
    GlobalProtect,
    Routing,
    Interfaces,
    Logging,
    Certificates,
    System,
}

/// Units for metric values
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricUnit {
    Percent,
    Count,
    BytesPerSec,
    PacketsPerSec,
    Milliseconds,
    Seconds,
    Bytes,
    Boolean,
    Text,
}

/// Core metric data point - the fundamental unit of telemetry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricPoint {
    pub timestamp: DateTime<Utc>,
    pub source: DataSource,
    pub category: MetricCategory,
    pub key: String,
    pub value: f64,
    pub unit: MetricUnit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
}

impl MetricPoint {
    pub fn new(
        source: DataSource,
        category: MetricCategory,
        key: impl Into<String>,
        value: f64,
        unit: MetricUnit,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            source,
            category,
            key: key.into(),
            value,
            unit,
            metadata: None,
        }
    }

    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ALERT TYPES (Enhanced)
// ═══════════════════════════════════════════════════════════════════════════════

/// Alert category for filtering
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertCategory {
    Threshold,
    RateOfChange,
    Anomaly,
    Prediction,
    Pattern,
    Correlation,
    HaDrift,
    System,
}

/// System information from the firewall
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub model: String,
    pub serial: String,
    pub sw_version: String,
    pub uptime: String,
    pub mgmt_ip: Option<String>,
    pub ha_mode: Option<String>,
}

/// Resource metrics from the firewall
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceMetrics {
    pub cpu_management: f64,
    pub cpu_dataplane: f64,
    pub memory_management: f64,
    pub memory_dataplane: f64,
    pub packet_buffer_usage: f64,
    pub session_utilization: f64,
    pub active_sessions: u64,
    pub max_sessions: u64,
    pub throughput_in: u64,
    pub throughput_out: u64,
    pub timestamp: DateTime<Utc>,
}

impl Default for ResourceMetrics {
    fn default() -> Self {
        Self {
            cpu_management: 0.0,
            cpu_dataplane: 0.0,
            memory_management: 0.0,
            memory_dataplane: 0.0,
            packet_buffer_usage: 0.0,
            session_utilization: 0.0,
            active_sessions: 0,
            max_sessions: 0,
            throughput_in: 0,
            throughput_out: 0,
            timestamp: Utc::now(),
        }
    }
}

/// High Availability state information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaState {
    pub enabled: bool,
    pub local_state: String,
    pub peer_state: Option<String>,
    pub config_sync: Option<String>,
    pub running_sync: Option<String>,
    pub preemptive: bool,
}

/// Session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub active: u64,
    pub max: u64,
    pub tcp: u64,
    pub udp: u64,
    pub icmp: u64,
    pub other: u64,
    pub setup_rate: f64,
    pub teardown_rate: f64,
}

/// Packet Buffer Protection state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PbpState {
    pub activated: bool,
    pub buffer_usage: f64,
    pub blocked_ips: Vec<String>,
    pub zones: Vec<PbpZoneState>,
}

/// PBP state per zone
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PbpZoneState {
    pub zone_name: String,
    pub usage_percent: f64,
    pub threshold_alert: f64,
    pub threshold_activate: f64,
    pub activated: bool,
}

/// Counter data from show counter global
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CounterData {
    pub name: String,
    pub value: u64,
    pub delta: i64,
    pub rate: f64,
    pub severity: String,
    pub category: String,
    pub aspect: String,
    pub description: String,
}

/// Interface statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceStats {
    pub name: String,
    pub state: String,
    pub speed: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
}

/// Alert severity levels
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    Info,
    Advisory,
    Warning,
    Critical,
    Emergency,
    Resolved,
}

impl AlertSeverity {
    pub fn icon(&self) -> &'static str {
        match self {
            AlertSeverity::Info => "ℹ",
            AlertSeverity::Advisory => "⚡",
            AlertSeverity::Warning => "⚠",
            AlertSeverity::Critical => "🔴",
            AlertSeverity::Emergency => "💀",
            AlertSeverity::Resolved => "✓",
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            AlertSeverity::Info => "#00f0ff",      // cyan
            AlertSeverity::Advisory => "#ffaa00",  // amber
            AlertSeverity::Warning => "#ff8800",   // orange
            AlertSeverity::Critical => "#ff3333",  // red
            AlertSeverity::Emergency => "#ff0000", // bright red
            AlertSeverity::Resolved => "#00ff88", // green
        }
    }
}

/// Alert from the prediction/detection engine (Phase 2 Enhanced)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub severity: AlertSeverity,
    pub category: AlertCategory,
    pub title: String,
    pub message: String,
    pub metric: String,
    pub current_value: Option<f64>,
    pub threshold: Option<f64>,
    pub trend: Option<String>,
    pub projected_breach: Option<String>,
    pub recommended_action: Option<String>,
    pub related_metrics: Vec<String>,
    pub predicted_outcome: Option<PredictedOutcome>,
    pub timestamp: DateTime<Utc>,
    pub acknowledged: bool,
    pub taceng_handoff: Option<String>,
}

impl Default for Alert {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            severity: AlertSeverity::Info,
            category: AlertCategory::System,
            title: String::new(),
            message: String::new(),
            metric: String::new(),
            current_value: None,
            threshold: None,
            trend: None,
            projected_breach: None,
            recommended_action: None,
            related_metrics: Vec::new(),
            predicted_outcome: None,
            timestamp: Utc::now(),
            acknowledged: false,
            taceng_handoff: None,
        }
    }
}

/// Predicted outcome from the prediction engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictedOutcome {
    pub scenario_id: String,
    pub scenario_name: String,
    pub description: String,
    pub confidence: f64,
    pub estimated_time_to_impact: Option<String>,
    pub lead_time_minutes: Option<u32>,
    pub trigger_conditions: Vec<String>,
    pub mitigation_steps: Vec<String>,
}

/// Monitoring scenario ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioId {
    Overview,
    PacketBufferCrisis,
    SessionCapacity,
    HaHealth,
    ThreatInvestigation,
    InterfaceDiagnostics,
    GlobalProtect,
    PerformanceBaseline,
    RoutingStability,
    ComplianceAudit,
    Custom,
}

impl Default for ScenarioId {
    fn default() -> Self {
        Self::Overview
    }
}

/// Scenario configuration (Phase 2)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub id: ScenarioId,
    pub name: String,
    pub description: String,
    pub dashboard_layout: DashboardLayout,
    pub chart_config: Vec<ChartSeries>,
    pub log_filters: Vec<LogFilter>,
    pub alert_thresholds: HashMap<String, ThresholdConfig>,
    pub focus_metrics: Vec<MetricCategory>,
    pub polling_overrides: Option<PollingProfile>,
}

/// Dashboard layout configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardLayout {
    pub primary_tiles: Vec<String>,
    pub secondary_tiles: Vec<String>,
    pub hidden_tiles: Vec<String>,
    pub enlarged_tiles: Vec<String>,
}

impl Default for DashboardLayout {
    fn default() -> Self {
        Self {
            primary_tiles: vec![
                "cpu".into(), "memory".into(), "sessions".into(),
                "buffers".into(), "throughput".into(), "ha_state".into(),
            ],
            secondary_tiles: vec![
                "threats".into(), "drops".into(), "gp_users".into(),
                "disk".into(), "uptime".into(), "ha_sync".into(),
            ],
            hidden_tiles: Vec::new(),
            enlarged_tiles: Vec::new(),
        }
    }
}

/// Chart series configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartSeries {
    pub metric_key: String,
    pub label: String,
    pub color: String,
    pub y_axis: String,
    pub enabled: bool,
}

/// Log filter configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogFilter {
    pub source: Option<DataSource>,
    pub severity_min: Option<AlertSeverity>,
    pub categories: Vec<MetricCategory>,
    pub pattern: Option<String>,
}

/// Threshold configuration for alerting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThresholdConfig {
    pub warning: Option<f64>,
    pub critical: Option<f64>,
    pub emergency: Option<f64>,
    pub rate_of_change_threshold: Option<f64>,
    pub baseline_deviation_sigma: Option<f64>,
}

/// Polling profile configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PollingProfile {
    pub name: String,
    pub identity_interval_secs: u64,
    pub fast_interval_secs: u64,
    pub medium_interval_secs: u64,
    pub slow_interval_secs: u64,
}

impl Default for PollingProfile {
    fn default() -> Self {
        Self {
            name: "Standard".to_string(),
            identity_interval_secs: 1800, // 30 min
            fast_interval_secs: 30,
            medium_interval_secs: 300, // 5 min
            slow_interval_secs: 900,   // 15 min
        }
    }
}

/// Telemetry snapshot containing all current metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub system_info: Option<SystemInfo>,
    pub resources: ResourceMetrics,
    pub ha_state: Option<HaState>,
    pub session_info: Option<SessionInfo>,
    pub pbp_state: Option<PbpState>,
    pub interfaces: Vec<InterfaceStats>,
    pub top_counters: Vec<CounterData>,
    pub alerts: Vec<Alert>,
    pub timestamp: DateTime<Utc>,
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self {
            system_info: None,
            resources: ResourceMetrics::default(),
            ha_state: None,
            session_info: None,
            pbp_state: None,
            interfaces: Vec::new(),
            top_counters: Vec::new(),
            alerts: Vec::new(),
            timestamp: Utc::now(),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG ENTRY TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Log entry source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogSource {
    Api,
    Ssh,
    Prediction,
    System,
    Ha,
    Threat,
}

/// Unified log entry for the log stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub severity: AlertSeverity,
    pub source: LogSource,
    pub message: String,
    pub details: Option<String>,
    pub raw_output: Option<String>,
    pub related_metric: Option<String>,
}

impl LogEntry {
    pub fn info(source: LogSource, message: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            severity: AlertSeverity::Info,
            source,
            message: message.into(),
            details: None,
            raw_output: None,
            related_metric: None,
        }
    }

    pub fn warning(source: LogSource, message: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            severity: AlertSeverity::Warning,
            source,
            message: message.into(),
            details: None,
            raw_output: None,
            related_metric: None,
        }
    }

    pub fn critical(source: LogSource, message: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            severity: AlertSeverity::Critical,
            source,
            message: message.into(),
            details: None,
            raw_output: None,
            related_metric: None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// REAL-TIME STREAMING MESSAGE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// WebSocket message types for real-time streaming
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
#[serde(rename_all = "snake_case")]
pub enum MonitorMessage {
    /// Metric data point
    Metric(MetricPoint),
    /// Alert generated
    Alert(Alert),
    /// Console output from SSH
    Console(ConsoleOutput),
    /// Log entry
    Log(LogEntry),
    /// Prediction from analysis engine
    Prediction(PredictedOutcome),
    /// Channel health status
    Health(ChannelHealth),
    /// Full snapshot (periodic)
    Snapshot(TelemetrySnapshot),
    /// Scenario changed
    ScenarioChanged(ScenarioId),
}

/// Console output from SSH channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsoleOutput {
    pub command: String,
    pub output: String,
    pub highlighted: String,
    pub timestamp: DateTime<Utc>,
    pub is_automated: bool,
}

/// Channel health status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelHealth {
    pub api_connected: bool,
    pub api_last_poll: Option<DateTime<Utc>>,
    pub api_latency_ms: Option<u64>,
    pub api_errors: u32,
    pub ssh_connected: bool,
    pub ssh_last_command: Option<DateTime<Utc>>,
    pub ssh_latency_ms: Option<u64>,
    pub ssh_errors: u32,
}

impl Default for ChannelHealth {
    fn default() -> Self {
        Self {
            api_connected: false,
            api_last_poll: None,
            api_latency_ms: None,
            api_errors: 0,
            ssh_connected: false,
            ssh_last_command: None,
            ssh_latency_ms: None,
            ssh_errors: 0,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// CLIENT COMMAND TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Commands from client to server
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
#[serde(rename_all = "snake_case")]
pub enum ClientCommand {
    /// Execute SSH command
    Command { command: String },
    /// Change scenario
    Scenario { scenario_id: ScenarioId },
    /// Change metric focus
    Focus { category: MetricCategory },
    /// Pause/resume monitoring
    Pause { paused: bool },
    /// Update configuration
    Config(MonitorConfig),
    /// Acknowledge alert
    AcknowledgeAlert { alert_id: String },
}

/// Monitor configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorConfig {
    pub polling_profile: PollingProfile,
    pub log_buffer_size: usize,
    pub metric_buffer_size: usize,
    pub enable_predictions: bool,
    pub enable_sound_alerts: bool,
    pub auto_acknowledge_resolved: bool,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            polling_profile: PollingProfile::default(),
            log_buffer_size: 500,
            metric_buffer_size: 1000,
            enable_predictions: true,
            enable_sound_alerts: true,
            auto_acknowledge_resolved: true,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// MONITOR SESSION STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// Monitor session state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorSessionInfo {
    pub id: String,
    pub device_id: String,
    pub device_name: String,
    pub active_scenario: ScenarioId,
    pub started_at: DateTime<Utc>,
    pub is_paused: bool,
    pub channel_health: ChannelHealth,
    pub alert_count: AlertCounts,
}

/// Alert counts by severity
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlertCounts {
    pub info: u32,
    pub advisory: u32,
    pub warning: u32,
    pub critical: u32,
    pub emergency: u32,
}

// ═══════════════════════════════════════════════════════════════════════════════
// PREDICTION SCENARIO DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// Known prediction scenarios
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PredictionScenarioId {
    /// PBP-001: Packet Buffer Exhaustion
    PacketBufferExhaustion,
    /// DP-001: Dataplane CPU Saturation
    DataplaneCpuSaturation,
    /// HA-001: HA Split-Brain Approaching
    HaSplitBrain,
    /// MEM-001: Management Plane OOM
    ManagementPlaneOom,
    /// SESS-001: Session Table Exhaustion
    SessionTableExhaustion,
    /// IF-001: Interface Degradation
    InterfaceDegradation,
    /// SSL-001: SSL/TLS Proxy Overload
    SslProxyOverload,
    /// GP-001: GlobalProtect Tunnel Storm
    GlobalProtectTunnelStorm,
    /// THREAT-001: Threat Storm
    ThreatStorm,
    /// LOG-001: Log Ingestion Failure
    LogIngestionFailure,
    /// ROUTE-001: Routing Instability
    RoutingInstability,
    /// CERT-001: Certificate Expiration
    CertificateExpiration,
}

impl PredictionScenarioId {
    pub fn code(&self) -> &'static str {
        match self {
            Self::PacketBufferExhaustion => "PBP-001",
            Self::DataplaneCpuSaturation => "DP-001",
            Self::HaSplitBrain => "HA-001",
            Self::ManagementPlaneOom => "MEM-001",
            Self::SessionTableExhaustion => "SESS-001",
            Self::InterfaceDegradation => "IF-001",
            Self::SslProxyOverload => "SSL-001",
            Self::GlobalProtectTunnelStorm => "GP-001",
            Self::ThreatStorm => "THREAT-001",
            Self::LogIngestionFailure => "LOG-001",
            Self::RoutingInstability => "ROUTE-001",
            Self::CertificateExpiration => "CERT-001",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::PacketBufferExhaustion => "Packet Buffer Exhaustion",
            Self::DataplaneCpuSaturation => "Dataplane CPU Saturation",
            Self::HaSplitBrain => "HA Split-Brain Approaching",
            Self::ManagementPlaneOom => "Management Plane OOM",
            Self::SessionTableExhaustion => "Session Table Exhaustion",
            Self::InterfaceDegradation => "Interface Degradation",
            Self::SslProxyOverload => "SSL/TLS Proxy Overload",
            Self::GlobalProtectTunnelStorm => "GlobalProtect Tunnel Storm",
            Self::ThreatStorm => "Threat Storm",
            Self::LogIngestionFailure => "Log Ingestion Failure",
            Self::RoutingInstability => "Routing Instability",
            Self::CertificateExpiration => "Certificate Expiration",
        }
    }

    pub fn lead_time_range(&self) -> &'static str {
        match self {
            Self::PacketBufferExhaustion => "5-15 min",
            Self::DataplaneCpuSaturation => "2-10 min",
            Self::HaSplitBrain => "1-5 min",
            Self::ManagementPlaneOom => "10-30 min",
            Self::SessionTableExhaustion => "15-60 min",
            Self::InterfaceDegradation => "Variable",
            Self::SslProxyOverload => "5-20 min",
            Self::GlobalProtectTunnelStorm => "2-10 min",
            Self::ThreatStorm => "Immediate",
            Self::LogIngestionFailure => "5-30 min",
            Self::RoutingInstability => "1-5 min",
            Self::CertificateExpiration => "Days",
        }
    }
}
