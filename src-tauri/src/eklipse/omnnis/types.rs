//! OMNNIS Type Definitions
//!
//! Core types for the OMNNIS predictive monitoring platform.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════
// Channel Types
// ═══════════════════════════════════════════════════════════════════════════

/// Channel connection status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelStatus {
    Connected,
    Connecting,
    Disconnected,
    Error,
}

impl Default for ChannelStatus {
    fn default() -> Self {
        Self::Disconnected
    }
}

/// Data source channel
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataSource {
    Api,
    Ssh,
}

// ═══════════════════════════════════════════════════════════════════════════
// Metric Types
// ═══════════════════════════════════════════════════════════════════════════

/// Metric categories for classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MetricCategory {
    System,
    Session,
    Network,
    Security,
    Ha,
    GlobalProtect,
    Vpn,
    Routing,
    Performance,
    Licensing,
    Content,
}

/// Trend direction for metrics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrendDirection {
    Rising,
    Falling,
    Stable,
    Volatile,
}

/// Delta direction for counter changes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeltaDirection {
    Increased,
    Decreased,
    Unchanged,
}

/// Result of delta calculation between metric readings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaResult {
    pub metric_name: String,
    pub previous_value: f64,
    pub current_value: f64,
    pub delta: f64,
    pub delta_percent: f64,
    pub direction: DeltaDirection,
    pub is_drift: bool,
    pub timestamp: DateTime<Utc>,
}

/// Metric value with type variants
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MetricValue {
    Number(f64),
    Integer(i64),
    Text(String),
    Boolean(bool),
}

impl From<f64> for MetricValue {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}

impl From<i64> for MetricValue {
    fn from(v: i64) -> Self {
        Self::Integer(v)
    }
}

impl From<String> for MetricValue {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}

impl From<bool> for MetricValue {
    fn from(v: bool) -> Self {
        Self::Boolean(v)
    }
}

/// Warning level for metric status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WarningLevel {
    Normal,
    Warning,
    Critical,
}

/// A snapshot of a single metric at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSnapshot {
    pub name: String,
    pub category: MetricCategory,
    pub value: MetricValue,
    pub unit: String,
    pub timestamp: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trend: Option<TrendDirection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<DeltaResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning_level: Option<WarningLevel>,
}

/// A time-series data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    #[serde(default)]
    pub predicted: bool,
}

// ═══════════════════════════════════════════════════════════════════════════
// Warning Types
// ═══════════════════════════════════════════════════════════════════════════

/// Warning tier levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WarningTier {
    Advisory = 1,
    Warning = 2,
    Critical = 3,
    Emergency = 4,
}

impl WarningTier {
    pub fn color(&self) -> &'static str {
        match self {
            Self::Advisory => "#00E5FF",
            Self::Warning => "#FFD740",
            Self::Critical => "#FF6E40",
            Self::Emergency => "#FF1744",
        }
    }
}

/// Early warning alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EarlyWarning {
    pub id: String,
    pub tier: WarningTier,
    pub title: String,
    pub description: String,
    pub category: MetricCategory,
    pub trigger_metric: MetricSnapshot,
    #[serde(default)]
    pub correlated_metrics: Vec<MetricSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_to_impact: Option<u64>,
    #[serde(default)]
    pub recommended_actions: Vec<String>,
    #[serde(default)]
    pub diagnostic_commands: Vec<String>,
    #[serde(default)]
    pub references: Vec<String>,
    pub raised_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub acknowledged: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acknowledged_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acknowledged_at: Option<DateTime<Utc>>,
}

// ═══════════════════════════════════════════════════════════════════════════
// Session Types
// ═══════════════════════════════════════════════════════════════════════════

/// Firewall target configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallTarget {
    pub connection_id: String,
    pub host: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pan_os_version: Option<String>,
}

/// OMNNIS session state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisSessionInfo {
    pub id: String,
    pub firewall_target: FirewallTarget,
    pub active_scenario: String,
    pub api_channel_status: ChannelStatus,
    pub ssh_channel_status: ChannelStatus,
    pub started_at: DateTime<Utc>,
    pub uptime_seconds: u64,
    #[serde(default)]
    pub warnings: Vec<EarlyWarning>,
    #[serde(default)]
    pub active_loops: Vec<String>,
}

// ═══════════════════════════════════════════════════════════════════════════
// Console Types
// ═══════════════════════════════════════════════════════════════════════════

/// Console entry severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntrySeverity {
    Normal,
    Warning,
    Error,
}

/// A single console/terminal output entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsoleEntry {
    pub timestamp: DateTime<Utc>,
    pub command: String,
    pub alias: String,
    pub raw_output: String,
    pub duration_ms: u64,
    #[serde(default)]
    pub parsed_metrics: Vec<ParsedMetric>,
    #[serde(default)]
    pub deltas: Vec<DeltaResult>,
    pub severity: EntrySeverity,
}

/// Parsed metric from command output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedMetric {
    pub name: String,
    pub value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

// ═══════════════════════════════════════════════════════════════════════════
// Loop Types
// ═══════════════════════════════════════════════════════════════════════════

/// Loop execution state
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum LoopState {
    Stopped,
    Running {
        iteration: u64,
        started_at: DateTime<Utc>,
    },
    Paused {
        iteration: u64,
        paused_at: DateTime<Utc>,
    },
    Error {
        iteration: u64,
        error: String,
    },
}

/// Log loop configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogLoopConfig {
    pub id: String,
    pub name: String,
    pub commands: Vec<SshCommandConfig>,
    /// Interval in milliseconds
    pub interval_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_iterations: Option<u64>,
    #[serde(default)]
    pub delta_tracking: bool,
    #[serde(default)]
    pub drift_detection: bool,
    #[serde(default = "default_drift_threshold")]
    pub drift_threshold: f64,
    #[serde(default)]
    pub persist_raw_output: bool,
    #[serde(default = "default_buffer_size")]
    pub buffer_size: usize,
}

fn default_drift_threshold() -> f64 {
    0.1 // 10%
}

fn default_buffer_size() -> usize {
    1000
}

/// SSH command configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshCommandConfig {
    pub command: String,
    pub alias: String,
    /// Timeout in milliseconds
    pub timeout_ms: u64,
    pub parser: SshOutputParserType,
    pub category: MetricCategory,
    #[serde(default)]
    pub expected_patterns: Vec<String>,
    #[serde(default)]
    pub delta_tracking: bool,
}

/// SSH output parser types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SshOutputParserType {
    Table {
        delimiter: String,
        headers: bool,
    },
    KeyValue {
        separator: String,
    },
    Counters,
    ResourceMonitor,
    LogText {
        severity_patterns: Vec<String>,
    },
    Raw,
    Regex {
        patterns: Vec<NamedPattern>,
    },
}

/// Named regex pattern for parsing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedPattern {
    pub name: String,
    pub regex: String,
    pub data_type: ParsedDataType,
}

/// Data type for parsed values
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParsedDataType {
    String,
    Number,
    Boolean,
}

// ═══════════════════════════════════════════════════════════════════════════
// Scenario Types
// ═══════════════════════════════════════════════════════════════════════════

/// Scenario configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisScenario {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub active_buckets: Vec<u8>,
    pub dashboard_metrics: Vec<DashboardMetricConfig>,
    pub charts: Vec<ChartConfig>,
    pub default_layout: String,
    #[serde(default)]
    pub counter_filters: Vec<String>,
    #[serde(default)]
    pub quick_commands: Vec<String>,
}

/// Dashboard metric configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardMetricConfig {
    pub name: String,
    pub label: String,
    pub icon: String,
    pub source: DataSource,
    pub format: MetricFormat,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_threshold: Option<f64>,
    #[serde(default)]
    pub trend_enabled: bool,
}

/// Metric display format
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum MetricFormat {
    Number {
        #[serde(default = "default_decimals")]
        decimals: u8,
    },
    Percent {
        #[serde(default = "default_decimals")]
        decimals: u8,
    },
    Bytes {
        unit: ByteUnit,
    },
    Duration {
        unit: DurationUnit,
    },
    Rate {
        unit: String,
    },
    String,
    Boolean,
}

fn default_decimals() -> u8 {
    2
}

/// Byte display units
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ByteUnit {
    B,
    KB,
    MB,
    GB,
}

/// Duration display units
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DurationUnit {
    S,
    Ms,
    Us,
}

/// Chart configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartConfig {
    pub id: String,
    pub title: String,
    pub chart_type: ChartType,
    pub series: Vec<ChartSeries>,
    pub time_range: TimeRange,
    #[serde(default = "default_true")]
    pub auto_scale: bool,
    #[serde(default)]
    pub show_predictions: bool,
    /// Refresh interval in milliseconds
    #[serde(default = "default_refresh_interval_ms")]
    pub refresh_interval_ms: u64,
}

fn default_true() -> bool {
    true
}

fn default_refresh_interval_ms() -> u64 {
    5000 // 5 seconds
}

/// Chart type variants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartType {
    Line,
    Area,
    StackedArea,
    Bar,
    StackedBar,
    Gauge,
    Heatmap,
    Sparkline,
    Scatter,
}

/// Chart series configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartSeries {
    pub id: String,
    pub metric_name: String,
    pub label: String,
    pub color: String,
    #[serde(default)]
    pub fill: bool,
    #[serde(default)]
    pub show_points: bool,
}

/// Time range configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<DateTime<Utc>>,
    /// Duration in seconds for relative ranges
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u64>,
}

// ═══════════════════════════════════════════════════════════════════════════
// WebSocket Message Types
// ═══════════════════════════════════════════════════════════════════════════

/// WebSocket message variants
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OmnnisWsMessage {
    MetricUpdate {
        name: String,
        data: MetricSnapshot,
    },
    ConsoleEntry {
        entry: ConsoleEntry,
    },
    WarningRaised {
        warning: EarlyWarning,
    },
    WarningEscalated {
        warning_id: String,
        new_tier: WarningTier,
    },
    WarningResolved {
        warning_id: String,
    },
    WarningAcknowledged {
        warning_id: String,
        by: String,
    },
    LoopIteration {
        loop_id: String,
        iteration: u64,
    },
    LoopStateChanged {
        loop_id: String,
        state: LoopState,
    },
    ChannelStatus {
        channel: DataSource,
        status: ChannelStatus,
    },
    PatternMatched {
        pattern: String,
        severity: String,
        details: String,
    },
    Prediction {
        metric: String,
        time_to_threshold: u64,
        confidence: f64,
    },
    AnomalyDetected {
        metric: String,
        score: f64,
        description: String,
    },
    SessionUpdate {
        session: OmnnisSessionInfo,
    },
}

// ═══════════════════════════════════════════════════════════════════════════
// API Polling Types
// ═══════════════════════════════════════════════════════════════════════════

/// API poll priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PollPriority {
    /// Critical path metrics — never skip
    Realtime,
    /// Standard monitoring interval
    Standard,
    /// Background/infrequent polls
    Background,
}

/// Retry policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_retries: u32,
    /// Base delay in milliseconds
    pub base_delay_ms: u64,
    pub exponential_backoff: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay_ms: 1000, // 1 second
            exponential_backoff: true,
        }
    }
}

/// API polling configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiPollConfig {
    pub name: String,
    pub category: MetricCategory,
    pub xml_cmd: String,
    /// Interval in milliseconds
    pub interval_ms: u64,
    /// Timeout in milliseconds
    pub timeout_ms: u64,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub priority: PollPriority,
    #[serde(default)]
    pub retry_policy: RetryPolicy,
}

// ═══════════════════════════════════════════════════════════════════════════
// Predefined Scenarios
// ═══════════════════════════════════════════════════════════════════════════

/// Built-in scenario identifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinScenarioId {
    GeneralHealth,
    PbpCrisis,
    PerformanceTriage,
    HaFailover,
    SecurityIncident,
    SessionAnalysis,
    VpnDiagnostics,
    GlobalProtectAnalysis,
    NetworkTriage,
    CapacityPlanning,
    Custom,
}

impl BuiltinScenarioId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::GeneralHealth => "general_health",
            Self::PbpCrisis => "pbp_crisis",
            Self::PerformanceTriage => "performance_triage",
            Self::HaFailover => "ha_failover",
            Self::SecurityIncident => "security_incident",
            Self::SessionAnalysis => "session_analysis",
            Self::VpnDiagnostics => "vpn_diagnostics",
            Self::GlobalProtectAnalysis => "globalprotect_analysis",
            Self::NetworkTriage => "network_triage",
            Self::CapacityPlanning => "capacity_planning",
            Self::Custom => "custom",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Quick Commands
// ═══════════════════════════════════════════════════════════════════════════

/// Quick command definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickCommand {
    pub label: String,
    pub icon: String,
    pub cmd: String,
    pub category: String,
}

/// Get default quick commands
pub fn get_quick_commands() -> Vec<QuickCommand> {
    vec![
        // System
        QuickCommand { label: "SysInfo".into(), icon: "Cpu".into(), cmd: "show system info".into(), category: "system".into() },
        QuickCommand { label: "Resources".into(), icon: "Activity".into(), cmd: "show system resources".into(), category: "system".into() },
        QuickCommand { label: "Disk".into(), icon: "HardDrive".into(), cmd: "show system disk-space".into(), category: "system".into() },
        QuickCommand { label: "Clock".into(), icon: "Clock".into(), cmd: "show clock".into(), category: "system".into() },

        // Sessions
        QuickCommand { label: "Sessions".into(), icon: "Network".into(), cmd: "show session info".into(), category: "session".into() },
        QuickCommand { label: "PBP".into(), icon: "Shield".into(), cmd: "show session packet-buffer-protection".into(), category: "session".into() },
        QuickCommand { label: "Meter".into(), icon: "Gauge".into(), cmd: "show session meter".into(), category: "session".into() },

        // Counters
        QuickCommand { label: "Drops".into(), icon: "AlertTriangle".into(), cmd: "show counter global filter delta yes | match \"drop|discard|error\"".into(), category: "counters".into() },
        QuickCommand { label: "All Counters".into(), icon: "BarChart".into(), cmd: "show counter global filter delta yes".into(), category: "counters".into() },

        // Resources
        QuickCommand { label: "ResM 10s".into(), icon: "Zap".into(), cmd: "show running resource-monitor second last 10".into(), category: "resources".into() },
        QuickCommand { label: "ResM 60m".into(), icon: "TrendingUp".into(), cmd: "show running resource-monitor minute last 60".into(), category: "resources".into() },

        // Network
        QuickCommand { label: "Interfaces".into(), icon: "Wifi".into(), cmd: "show interface all".into(), category: "network".into() },
        QuickCommand { label: "Routes".into(), icon: "GitBranch".into(), cmd: "show routing route".into(), category: "network".into() },
        QuickCommand { label: "VPN".into(), icon: "Lock".into(), cmd: "show vpn ipsec-sa".into(), category: "network".into() },

        // HA
        QuickCommand { label: "HA State".into(), icon: "RefreshCw".into(), cmd: "show high-availability state".into(), category: "ha".into() },
    ]
}
