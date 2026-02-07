//! FIRESIGHT Type Definitions
//!
//! Phase 4: Predictive Firewall Intelligence Monitor
//! Data models for firewall identity, resource snapshots, counters, PBP status,
//! sessions, HA state, alerts, scenarios, and predictions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

// ═══════════════════════════════════════════════════════════════════════════════
// FIREWALL IDENTITY
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete firewall identity information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallIdentity {
    pub hostname: String,
    pub model: String,              // "PA-5260"
    pub serial: String,
    pub panos_version: String,      // "11.1.4-h7"
    pub uptime: String,
    pub ha_role: Option<HaRole>,
    pub management_ip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threat_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wildfire_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_version: Option<String>,
}

/// High Availability role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HaRole {
    Active,
    Passive,
    ActivePrimary,
    ActiveSecondary,
    Tentative,
    NonFunctional,
    Suspended,
    Standalone,
    Initial,
    Unknown,
}

impl Default for HaRole {
    fn default() -> Self {
        Self::Unknown
    }
}

impl HaRole {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "active" => Self::Active,
            "passive" => Self::Passive,
            "active-primary" => Self::ActivePrimary,
            "active-secondary" => Self::ActiveSecondary,
            "tentative" => Self::Tentative,
            "non-functional" => Self::NonFunctional,
            "suspended" => Self::Suspended,
            "standalone" | "disabled" => Self::Standalone,
            "initial" => Self::Initial,
            _ => Self::Unknown,
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Active | Self::ActivePrimary | Self::ActiveSecondary)
    }

    pub fn is_healthy(&self) -> bool {
        matches!(self, Self::Active | Self::Passive | Self::ActivePrimary | Self::ActiveSecondary | Self::Standalone)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// METRIC TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Generic metric point for FIRESIGHT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightMetricPoint {
    pub timestamp: DateTime<Utc>,
    pub name: String,
    pub value: f64,
    pub unit: FiresightMetricUnit,
    pub source: DataChannel,
    #[serde(default)]
    pub tags: HashMap<String, String>,
}

/// Metric unit types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FiresightMetricUnit {
    Percent,
    Count,
    BytesPerSec,
    PacketsPerSec,
    Milliseconds,
    Seconds,
    Boolean,
    Raw,
    Kbps,
    Mbps,
    Gbps,
}

/// Data channel source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataChannel {
    Api,
    Ssh,
    Derived,
}

// ═══════════════════════════════════════════════════════════════════════════════
// RESOURCE SNAPSHOT
// ═══════════════════════════════════════════════════════════════════════════════

/// Comprehensive resource snapshot from the firewall
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSnapshot {
    pub timestamp: DateTime<Utc>,
    pub dp_cpu: Vec<DataplaneCpu>,
    pub mp_cpu: f64,
    pub memory_used_pct: f64,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub packet_buffer_pct: f64,
    pub packet_descriptor_pct: f64,
    pub session_count: u64,
    pub session_max: u64,
    pub session_utilization_pct: f64,
    pub cps: f64,
    pub throughput_kbps: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_used_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_used_pct: Option<f64>,
}

impl Default for ResourceSnapshot {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            dp_cpu: Vec::new(),
            mp_cpu: 0.0,
            memory_used_pct: 0.0,
            memory_used_mb: 0,
            memory_total_mb: 0,
            packet_buffer_pct: 0.0,
            packet_descriptor_pct: 0.0,
            session_count: 0,
            session_max: 0,
            session_utilization_pct: 0.0,
            cps: 0.0,
            throughput_kbps: 0,
            swap_used_pct: None,
            disk_used_pct: None,
        }
    }
}

/// Per-dataplane CPU utilization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataplaneCpu {
    pub dp_id: u8,
    pub core_id: u8,
    pub utilization_pct: f64,
}

// ═══════════════════════════════════════════════════════════════════════════════
// COUNTER METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/// Counter metric from `show counter global`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CounterMetric {
    pub timestamp: DateTime<Utc>,
    pub category: String,
    pub name: String,
    pub value: i64,
    pub severity: CounterSeverity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect: Option<String>,
}

/// Counter severity classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CounterSeverity {
    Drop,
    Discard,
    Warning,
    Info,
    Error,
}

impl CounterSeverity {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "drop" => Self::Drop,
            "discard" => Self::Discard,
            "warn" | "warning" => Self::Warning,
            "error" | "err" => Self::Error,
            _ => Self::Info,
        }
    }

    pub fn is_concerning(&self) -> bool {
        matches!(self, Self::Drop | Self::Discard | Self::Error)
    }

    pub fn color(&self) -> &'static str {
        match self {
            Self::Drop => "#ff3366",
            Self::Discard => "#ff6b35",
            Self::Warning => "#ffb800",
            Self::Error => "#ff0000",
            Self::Info => "#00f0ff",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PACKET BUFFER PROTECTION
// ═══════════════════════════════════════════════════════════════════════════════

/// Packet Buffer Protection status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PbpStatus {
    pub timestamp: DateTime<Utc>,
    pub globally_activated: bool,
    pub activated_zones: Vec<PbpZone>,
    pub blocked_ips: Vec<PbpBlockedIp>,
    pub total_sessions_discarded: u64,
    pub total_packets_dropped: u64,
}

impl Default for PbpStatus {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            globally_activated: false,
            activated_zones: Vec::new(),
            blocked_ips: Vec::new(),
            total_sessions_discarded: 0,
            total_packets_dropped: 0,
        }
    }
}

/// PBP zone status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PbpZone {
    pub zone_name: String,
    pub utilization_pct: f64,
    pub activation_threshold: f64,
    pub activated: bool,
}

/// Blocked IP from PBP
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PbpBlockedIp {
    pub ip: String,
    pub zone: String,
    pub blocked_since: DateTime<Utc>,
    pub reason: String,
    pub threat_id: u32,
}

// ═══════════════════════════════════════════════════════════════════════════════
// SESSION METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/// Detailed session metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMetrics {
    pub timestamp: DateTime<Utc>,
    pub active_sessions: u64,
    pub max_sessions: u64,
    pub utilization_pct: f64,
    pub cps: f64,
    pub tcp_active: u64,
    pub udp_active: u64,
    pub icmp_active: u64,
    pub tcp_halfopen: u64,
    pub aged_out: u64,
    pub discard: u64,
    pub num_predict: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssl_proxy_sessions: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gp_sessions: Option<u64>,
}

impl Default for SessionMetrics {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            active_sessions: 0,
            max_sessions: 0,
            utilization_pct: 0.0,
            cps: 0.0,
            tcp_active: 0,
            udp_active: 0,
            icmp_active: 0,
            tcp_halfopen: 0,
            aged_out: 0,
            discard: 0,
            num_predict: 0,
            ssl_proxy_sessions: None,
            gp_sessions: None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// HIGH AVAILABILITY STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// Detailed HA state information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightHaState {
    pub timestamp: DateTime<Utc>,
    pub enabled: bool,
    pub local_state: HaRole,
    pub peer_state: HaRole,
    pub peer_ip: String,
    pub config_synced: bool,
    pub running_sync: String,
    pub running_sync_enabled: bool,
    pub preemptive: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_failover: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failover_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link1_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link2_status: Option<String>,
}

impl Default for FiresightHaState {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            enabled: false,
            local_state: HaRole::Standalone,
            peer_state: HaRole::Unknown,
            peer_ip: String::new(),
            config_synced: false,
            running_sync: "unknown".to_string(),
            running_sync_enabled: false,
            preemptive: false,
            last_failover: None,
            failover_reason: None,
            link1_status: None,
            link2_status: None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// INTERFACE METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/// Interface statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceMetric {
    pub name: String,
    pub state: InterfaceState,
    pub speed: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
    pub rx_drops: u64,
    pub tx_drops: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crc_errors: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runts: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub giants: Option<u64>,
}

/// Interface operational state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterfaceState {
    Up,
    Down,
    AdminDown,
    Unknown,
}

impl InterfaceState {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "up" => Self::Up,
            "down" => Self::Down,
            "admin down" | "admindown" | "disabled" => Self::AdminDown,
            _ => Self::Unknown,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ROUTING METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/// BGP peer information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpPeer {
    pub peer_name: String,
    pub peer_ip: String,
    pub peer_as: u32,
    pub state: BgpPeerState,
    pub prefixes_received: u32,
    pub uptime: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// BGP peer state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BgpPeerState {
    Established,
    Active,
    Connect,
    Idle,
    OpenSent,
    OpenConfirm,
    Unknown,
}

impl BgpPeerState {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "established" => Self::Established,
            "active" => Self::Active,
            "connect" => Self::Connect,
            "idle" => Self::Idle,
            "opensent" => Self::OpenSent,
            "openconfirm" => Self::OpenConfirm,
            _ => Self::Unknown,
        }
    }

    pub fn is_healthy(&self) -> bool {
        matches!(self, Self::Established)
    }
}

/// IPSec tunnel information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpsecTunnel {
    pub tunnel_name: String,
    pub peer_ip: String,
    pub local_spi: String,
    pub remote_spi: String,
    pub state: IpsecTunnelState,
    pub encap: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_in: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_out: Option<u64>,
}

/// IPSec tunnel state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpsecTunnelState {
    Active,
    Inactive,
    Init,
    Unknown,
}

impl IpsecTunnelState {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "active" => Self::Active,
            "inactive" => Self::Inactive,
            "init" => Self::Init,
            _ => Self::Unknown,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// GLOBALPROTECT METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/// GlobalProtect gateway statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpGatewayStats {
    pub timestamp: DateTime<Utc>,
    pub active_tunnels: u64,
    pub max_tunnels: u64,
    pub total_users: u64,
    pub bandwidth_in_kbps: u64,
    pub bandwidth_out_kbps: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tunnel_failures_1h: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_failures_1h: Option<u64>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// FIRESIGHT ALERTS
// ═══════════════════════════════════════════════════════════════════════════════

/// FIRESIGHT-specific alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightAlert {
    pub id: Uuid,
    pub firewall_id: String,
    pub severity: FiresightAlertSeverity,
    pub signal_name: String,
    pub metric_name: String,
    pub metric_value: f64,
    pub threshold: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prediction_eta_secs: Option<u64>,
    pub scenario: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_action: Option<String>,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acknowledged_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl FiresightAlert {
    pub fn new(
        firewall_id: impl Into<String>,
        severity: FiresightAlertSeverity,
        signal_name: impl Into<String>,
        metric_name: impl Into<String>,
        metric_value: f64,
        threshold: f64,
        message: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            firewall_id: firewall_id.into(),
            severity,
            signal_name: signal_name.into(),
            metric_name: metric_name.into(),
            metric_value,
            threshold,
            prediction_eta_secs: None,
            scenario: "general_health".to_string(),
            message: message.into(),
            recommended_action: None,
            created_at: Utc::now(),
            acknowledged_at: None,
            resolved_at: None,
            notes: None,
        }
    }

    pub fn with_prediction_eta(mut self, eta_secs: u64) -> Self {
        self.prediction_eta_secs = Some(eta_secs);
        self
    }

    pub fn with_recommendation(mut self, action: impl Into<String>) -> Self {
        self.recommended_action = Some(action.into());
        self
    }

    pub fn is_active(&self) -> bool {
        self.resolved_at.is_none() && self.acknowledged_at.is_none()
    }
}

/// FIRESIGHT alert severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FiresightAlertSeverity {
    Info,
    Warning,
    Critical,
    Prediction,
}

impl FiresightAlertSeverity {
    pub fn color(&self) -> &'static str {
        match self {
            Self::Info => "#00f0ff",
            Self::Warning => "#ffb800",
            Self::Critical => "#ff3366",
            Self::Prediction => "#a855f7",
        }
    }

    pub fn border_effect(&self) -> &'static str {
        match self {
            Self::Info => "subtle cyan flash",
            Self::Warning => "steady amber border",
            Self::Critical => "pulsing red glow + racing light",
            Self::Prediction => "gradient violet shimmer",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SCENARIO DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// FIRESIGHT scenario definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightScenario {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub metrics: Vec<String>,
    pub ssh_commands: Vec<LoopCommand>,
    #[serde(default)]
    pub alert_overrides: HashMap<String, f64>,
    #[serde(default)]
    pub log_keywords: Vec<String>,
    pub is_builtin: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<FiresightDashboardLayout>,
}

/// Command configuration for the loop engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopCommand {
    pub command: String,
    pub tier: LoopTier,
    pub timeout_secs: u64,
    pub parser: String,
    pub enabled: bool,
}

/// Loop tier for command scheduling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopTier {
    Fast,       // 15-20s
    Medium,     // 30-60s
    Slow,       // 120-300s
    OnDemand,   // User triggered only
}

impl LoopTier {
    pub fn default_interval_secs(&self) -> u64 {
        match self {
            Self::Fast => 20,
            Self::Medium => 60,
            Self::Slow => 180,
            Self::OnDemand => 0,
        }
    }
}

/// Dashboard layout configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightDashboardLayout {
    pub widgets: Vec<DashboardWidget>,
}

/// Dashboard widget configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardWidget {
    pub id: String,
    #[serde(rename = "type")]
    pub widget_type: WidgetType,
    pub title: String,
    pub grid_position: GridPosition,
    pub metric_bindings: Vec<String>,
    #[serde(default)]
    pub config: HashMap<String, serde_json::Value>,
}

/// Widget grid position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridPosition {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Widget types available in FIRESIGHT
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WidgetType {
    AreaChart,
    LineChart,
    Gauge,
    BarChart,
    Heatmap,
    Donut,
    Sparkline,
    Sankey,
    Treemap,
    Timeline,
    Table,
    StatCard,
    LogStream,
    Console,
}

// ═══════════════════════════════════════════════════════════════════════════════
// PREDICTION ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// Prediction from the analytics engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightPrediction {
    pub metric_name: String,
    pub current_value: f64,
    pub projected_value: f64,
    pub threshold: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta_seconds: Option<i64>,
    pub confidence: f64,
    pub trend: TrendDirection,
    pub method: PredictionMethod,
    pub updated_at: DateTime<Utc>,
}

impl FiresightPrediction {
    pub fn is_concerning(&self) -> bool {
        match self.trend {
            TrendDirection::Rising => self.projected_value > self.threshold,
            TrendDirection::Falling => self.projected_value < self.threshold * 0.1, // 10% of threshold for falling metrics
            _ => false,
        }
    }

    pub fn time_to_threshold_display(&self) -> String {
        match self.eta_seconds {
            Some(secs) if secs > 0 => {
                if secs < 60 {
                    format!("{}s", secs)
                } else if secs < 3600 {
                    format!("{}m", secs / 60)
                } else {
                    format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
                }
            }
            Some(_) => "Imminent".to_string(),
            None => "N/A".to_string(),
        }
    }
}

/// Trend direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrendDirection {
    Rising,
    Falling,
    Stable,
    Volatile,
}

impl TrendDirection {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Rising => "↑",
            Self::Falling => "↓",
            Self::Stable => "─",
            Self::Volatile => "↕",
        }
    }
}

/// Prediction method used
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredictionMethod {
    LinearRegression,
    ExponentialMovingAverage,
    RateOfChange,
    StandardDeviationBand,
    SeasonalDecomposition,
}

impl PredictionMethod {
    pub fn description(&self) -> &'static str {
        match self {
            Self::LinearRegression => "Linear trend projection (OLS)",
            Self::ExponentialMovingAverage => "Exponential moving average smoothing",
            Self::RateOfChange => "Rate of change acceleration analysis",
            Self::StandardDeviationBand => "Statistical deviation bands (σ)",
            Self::SeasonalDecomposition => "Seasonal pattern decomposition",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG ENTRIES
// ═══════════════════════════════════════════════════════════════════════════════

/// FIRESIGHT log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightLogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub source: LogSourceType,
    pub severity: LogSeverity,
    pub message: String,
    #[serde(default)]
    pub fields: HashMap<String, String>,
    pub highlighted: bool,
    pub pinned: bool,
}

/// Log source types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogSourceType {
    System,
    Threat,
    Traffic,
    Config,
    Console,
    Ha,
}

/// Log severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogSeverity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOOP STATUS
// ═══════════════════════════════════════════════════════════════════════════════

/// Loop engine status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopStatus {
    pub running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_poll_at: Option<DateTime<Utc>>,
    pub next_poll_in_secs: u64,
    pub command_queue_depth: usize,
    pub errors_last_cycle: u32,
    pub current_tier: LoopTier,
}

impl Default for LoopStatus {
    fn default() -> Self {
        Self {
            running: false,
            last_poll_at: None,
            next_poll_in_secs: 0,
            command_queue_depth: 0,
            errors_last_cycle: 0,
            current_tier: LoopTier::Fast,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONNECTION STATUS
// ═══════════════════════════════════════════════════════════════════════════════

/// Connection status for a firewall
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightConnectionStatus {
    pub firewall_id: String,
    pub api_healthy: bool,
    pub ssh_healthy: bool,
    pub api_latency_ms: u64,
    pub ssh_latency_ms: u64,
    pub circuit_breaker_open: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_api_call: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_ssh_command: Option<DateTime<Utc>>,
}

impl Default for FiresightConnectionStatus {
    fn default() -> Self {
        Self {
            firewall_id: String::new(),
            api_healthy: false,
            ssh_healthy: false,
            api_latency_ms: 0,
            ssh_latency_ms: 0,
            circuit_breaker_open: false,
            last_api_call: None,
            last_ssh_command: None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// EARLY WARNING SIGNALS
// ═══════════════════════════════════════════════════════════════════════════════

/// Early warning signal definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EarlyWarningSignal {
    pub id: String,
    pub name: String,
    pub description: String,
    pub condition: SignalCondition,
    pub severity: FiresightAlertSeverity,
    pub recommended_action: String,
}

/// Signal condition configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalCondition {
    pub metric: String,
    pub operator: ConditionOperator,
    pub threshold: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_of_change: Option<f64>,
    #[serde(default)]
    pub additional_conditions: Vec<SignalCondition>,
}

/// Condition operators
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOperator {
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    Equals,
    NotEquals,
    RocPositive,
    RocNegative,
    DeviationAbove,
    DeviationBelow,
}

// ═══════════════════════════════════════════════════════════════════════════════
// PROCESS TABLE (for show system resources)
// ═══════════════════════════════════════════════════════════════════════════════

/// Process information from show system resources
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub user: String,
    pub cpu_pct: f64,
    pub mem_pct: f64,
    pub vsz: u64,
    pub rss: u64,
    pub command: String,
}

/// Process table snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessTable {
    pub timestamp: DateTime<Utc>,
    pub processes: Vec<ProcessInfo>,
    pub total_cpu: f64,
    pub total_memory_pct: f64,
}

// ═══════════════════════════════════════════════════════════════════════════════
// BUILTIN SCENARIOS
// ═══════════════════════════════════════════════════════════════════════════════

/// Builtin scenario identifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinScenario {
    GeneralHealth,
    PacketBufferCrisis,
    SessionExhaustion,
    ThreatStorm,
    HaFailover,
    GlobalProtect,
    RoutingVpn,
    ThroughputAnalysis,
    CommitJobs,
    ResourceDeepDive,
}

impl BuiltinScenario {
    pub fn id(&self) -> &'static str {
        match self {
            Self::GeneralHealth => "general_health",
            Self::PacketBufferCrisis => "packet_buffer_crisis",
            Self::SessionExhaustion => "session_exhaustion",
            Self::ThreatStorm => "threat_storm",
            Self::HaFailover => "ha_failover",
            Self::GlobalProtect => "global_protect",
            Self::RoutingVpn => "routing_vpn",
            Self::ThroughputAnalysis => "throughput_analysis",
            Self::CommitJobs => "commit_jobs",
            Self::ResourceDeepDive => "resource_deep_dive",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::GeneralHealth => "General Health",
            Self::PacketBufferCrisis => "Packet Buffer Crisis",
            Self::SessionExhaustion => "Session Exhaustion",
            Self::ThreatStorm => "Threat Storm",
            Self::HaFailover => "HA Failover",
            Self::GlobalProtect => "GlobalProtect",
            Self::RoutingVpn => "Routing & VPN",
            Self::ThroughputAnalysis => "Throughput Analysis",
            Self::CommitJobs => "Commit & Jobs",
            Self::ResourceDeepDive => "Resource Deep Dive",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::GeneralHealth => "🔍",
            Self::PacketBufferCrisis => "🔥",
            Self::SessionExhaustion => "⚡",
            Self::ThreatStorm => "🛡️",
            Self::HaFailover => "🔄",
            Self::GlobalProtect => "📡",
            Self::RoutingVpn => "🌐",
            Self::ThroughputAnalysis => "📊",
            Self::CommitJobs => "🔧",
            Self::ResourceDeepDive => "🧠",
        }
    }

    pub fn all() -> &'static [BuiltinScenario] {
        &[
            Self::GeneralHealth,
            Self::PacketBufferCrisis,
            Self::SessionExhaustion,
            Self::ThreatStorm,
            Self::HaFailover,
            Self::GlobalProtect,
            Self::RoutingVpn,
            Self::ThroughputAnalysis,
            Self::CommitJobs,
            Self::ResourceDeepDive,
        ]
    }
}
