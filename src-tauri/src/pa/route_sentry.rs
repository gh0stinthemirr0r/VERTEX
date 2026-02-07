//! Route Sentry - Enterprise-Grade Routing Analytics Engine
//!
//! Provides comprehensive routing analysis, drift detection, BGP/OSPF monitoring,
//! historical tracking, alerting, and topology visualization for Palo Alto Networks firewalls.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use chrono::{DateTime, Duration, Utc};
use thiserror::Error;
use uuid;

// ============================================================================
// ERROR HANDLING
// ============================================================================

#[derive(Error, Debug)]
pub enum RouteSentryError {
    #[error("XML parsing error: {0}")]
    XmlParseError(String),
    #[error("Device communication error: {0}")]
    DeviceError(String),
    #[error("Configuration error: {0}")]
    ConfigError(String),
    #[error("Analysis error: {0}")]
    AnalysisError(String),
    #[error("Validation error: {0}")]
    ValidationError(String),
    #[error("Threshold exceeded: {0}")]
    ThresholdExceeded(String),
}

pub type Result<T> = std::result::Result<T, RouteSentryError>;

// ============================================================================
// CORE DATA STRUCTURES
// ============================================================================

/// Represents a single route entry in the routing table
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RouteEntry {
    pub destination: String,
    pub nexthop: String,
    pub interface: String,
    pub metric: i32,
    pub protocol: RouteProtocol,
    pub age: Option<String>,
    pub flags: Option<String>,
    pub virtual_router: Option<String>,
    pub route_table: Option<String>,
    pub admin_distance: Option<i32>,
    pub preference: Option<i32>,
    #[serde(default)]
    pub ecmp_paths: Vec<EcmpPath>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// ECMP (Equal-Cost Multi-Path) route information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EcmpPath {
    pub nexthop: String,
    pub interface: String,
    pub weight: Option<i32>,
    pub active: bool,
}

/// Route protocol enumeration with proper typing
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum RouteProtocol {
    Static,
    Connected,
    Bgp,
    Ospf,
    OspfV3,
    Rip,
    Eigrp,
    IsIs,
    Local,
    Aggregate,
    Host,
    Unknown(String),
}

impl From<&str> for RouteProtocol {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "static" | "s" => RouteProtocol::Static,
            "connected" | "c" | "connect" => RouteProtocol::Connected,
            "bgp" | "b" => RouteProtocol::Bgp,
            "ospf" | "o" | "ospf intra" | "ospf inter" | "ospf ext" => RouteProtocol::Ospf,
            "ospfv3" | "o3" => RouteProtocol::OspfV3,
            "rip" | "r" => RouteProtocol::Rip,
            "eigrp" | "e" => RouteProtocol::Eigrp,
            "isis" | "i" | "is-is" => RouteProtocol::IsIs,
            "local" | "l" => RouteProtocol::Local,
            "aggregate" | "a" => RouteProtocol::Aggregate,
            "host" | "h" => RouteProtocol::Host,
            other => RouteProtocol::Unknown(other.to_string()),
        }
    }
}

impl std::fmt::Display for RouteProtocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RouteProtocol::Static => write!(f, "Static"),
            RouteProtocol::Connected => write!(f, "Connected"),
            RouteProtocol::Bgp => write!(f, "BGP"),
            RouteProtocol::Ospf => write!(f, "OSPF"),
            RouteProtocol::OspfV3 => write!(f, "OSPFv3"),
            RouteProtocol::Rip => write!(f, "RIP"),
            RouteProtocol::Eigrp => write!(f, "EIGRP"),
            RouteProtocol::IsIs => write!(f, "IS-IS"),
            RouteProtocol::Local => write!(f, "Local"),
            RouteProtocol::Aggregate => write!(f, "Aggregate"),
            RouteProtocol::Host => write!(f, "Host"),
            RouteProtocol::Unknown(s) => write!(f, "{}", s),
        }
    }
}

// ============================================================================
// BGP STRUCTURES
// ============================================================================

/// BGP neighbor with comprehensive state tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpNeighbor {
    pub peer: String,
    pub peer_group: Option<String>,
    pub asn: u32,
    pub local_asn: Option<u32>,
    pub state: BgpState,
    pub uptime: Option<String>,
    pub uptime_seconds: Option<i64>,
    pub prefixes_received: Option<i32>,
    pub prefixes_advertised: Option<i32>,
    pub prefixes_suppressed: Option<i32>,
    pub local_address: Option<String>,
    pub remote_address: Option<String>,
    pub virtual_router: Option<String>,
    pub description: Option<String>,
    pub hold_time: Option<i32>,
    pub keepalive_interval: Option<i32>,
    pub messages_received: Option<i64>,
    pub messages_sent: Option<i64>,
    pub last_error: Option<String>,
    pub last_state_change: Option<DateTime<Utc>>,
    pub connection_drops: Option<i32>,
    #[serde(default)]
    pub address_families: Vec<BgpAddressFamily>,
    #[serde(default)]
    pub capabilities: Vec<String>,
}

/// BGP session state enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum BgpState {
    Idle,
    Connect,
    Active,
    OpenSent,
    OpenConfirm,
    Established,
    Deleted,
    Unknown(String),
}

impl From<&str> for BgpState {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "idle" => BgpState::Idle,
            "connect" => BgpState::Connect,
            "active" => BgpState::Active,
            "opensent" | "open sent" => BgpState::OpenSent,
            "openconfirm" | "open confirm" => BgpState::OpenConfirm,
            "established" => BgpState::Established,
            "deleted" => BgpState::Deleted,
            other => BgpState::Unknown(other.to_string()),
        }
    }
}

impl BgpState {
    pub fn is_healthy(&self) -> bool {
        matches!(self, BgpState::Established)
    }

    pub fn severity(&self) -> AlertSeverity {
        match self {
            BgpState::Established => AlertSeverity::Info,
            BgpState::Active | BgpState::Connect | BgpState::OpenSent | BgpState::OpenConfirm => {
                AlertSeverity::Warning
            }
            BgpState::Idle | BgpState::Deleted | BgpState::Unknown(_) => AlertSeverity::Critical,
        }
    }
}

impl std::fmt::Display for BgpState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BgpState::Idle => write!(f, "Idle"),
            BgpState::Connect => write!(f, "Connect"),
            BgpState::Active => write!(f, "Active"),
            BgpState::OpenSent => write!(f, "OpenSent"),
            BgpState::OpenConfirm => write!(f, "OpenConfirm"),
            BgpState::Established => write!(f, "Established"),
            BgpState::Deleted => write!(f, "Deleted"),
            BgpState::Unknown(s) => write!(f, "{}", s),
        }
    }
}

/// BGP address family information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpAddressFamily {
    pub afi: String,
    pub safi: String,
    pub prefixes_received: i32,
    pub prefixes_advertised: i32,
    pub active: bool,
}

// ============================================================================
// OSPF STRUCTURES
// ============================================================================

/// OSPF neighbor with comprehensive state tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfNeighbor {
    pub neighbor_id: String,
    pub interface: String,
    pub area: Option<String>,
    pub state: OspfState,
    pub priority: Option<i32>,
    pub dead_time: Option<String>,
    pub dead_time_seconds: Option<i32>,
    pub virtual_router: Option<String>,
    pub address: Option<String>,
    pub dr: Option<String>,
    pub bdr: Option<String>,
    pub options: Option<String>,
    pub uptime: Option<String>,
    pub last_state_change: Option<DateTime<Utc>>,
    pub retransmit_count: Option<i32>,
    pub request_count: Option<i32>,
    pub dbsummary_count: Option<i32>,
}

/// OSPF neighbor state enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum OspfState {
    Down,
    Attempt,
    Init,
    TwoWay,
    ExStart,
    Exchange,
    Loading,
    Full,
    Unknown(String),
}

impl From<&str> for OspfState {
    fn from(s: &str) -> Self {
        match s.to_lowercase().replace("-", "").replace(" ", "").as_str() {
            "down" => OspfState::Down,
            "attempt" => OspfState::Attempt,
            "init" => OspfState::Init,
            "twoway" | "2way" | "2-way" => OspfState::TwoWay,
            "exstart" => OspfState::ExStart,
            "exchange" => OspfState::Exchange,
            "loading" => OspfState::Loading,
            "full" => OspfState::Full,
            other => OspfState::Unknown(other.to_string()),
        }
    }
}

impl OspfState {
    pub fn is_healthy(&self) -> bool {
        matches!(self, OspfState::Full | OspfState::TwoWay)
    }

    pub fn severity(&self) -> AlertSeverity {
        match self {
            OspfState::Full => AlertSeverity::Info,
            OspfState::TwoWay | OspfState::Exchange | OspfState::Loading => AlertSeverity::Warning,
            OspfState::Down | OspfState::Init | OspfState::Attempt | 
            OspfState::ExStart | OspfState::Unknown(_) => AlertSeverity::Critical,
        }
    }
}

impl std::fmt::Display for OspfState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OspfState::Down => write!(f, "Down"),
            OspfState::Attempt => write!(f, "Attempt"),
            OspfState::Init => write!(f, "Init"),
            OspfState::TwoWay => write!(f, "2-Way"),
            OspfState::ExStart => write!(f, "ExStart"),
            OspfState::Exchange => write!(f, "Exchange"),
            OspfState::Loading => write!(f, "Loading"),
            OspfState::Full => write!(f, "Full"),
            OspfState::Unknown(s) => write!(f, "{}", s),
        }
    }
}

// ============================================================================
// SNAPSHOT & ANALYSIS STRUCTURES
// ============================================================================

/// Complete routing snapshot for a device at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingSnapshot {
    pub id: String,
    pub device_serial: String,
    pub device_hostname: String,
    pub device_model: Option<String>,
    pub sw_version: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub collection_duration_ms: Option<i64>,
    pub routes: Vec<RouteEntry>,
    pub bgp_neighbors: Vec<BgpNeighbor>,
    pub ospf_neighbors: Vec<OspfNeighbor>,
    pub virtual_routers: Vec<VirtualRouter>,
    pub health_score: f64,
    pub issues: Vec<HealthIssue>,
}

/// Virtual router information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualRouter {
    pub name: String,
    pub route_count: i32,
    pub bgp_enabled: bool,
    pub ospf_enabled: bool,
    pub ecmp_enabled: bool,
    pub static_route_count: i32,
    pub connected_route_count: i32,
}

/// Health issue detected during analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthIssue {
    pub id: String,
    pub category: IssueCategory,
    pub severity: AlertSeverity,
    pub title: String,
    pub description: String,
    pub affected_resource: String,
    pub recommendation: Option<String>,
    pub detected_at: DateTime<Utc>,
    pub auto_resolved: bool,
}

/// Issue category enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum IssueCategory {
    BgpSession,
    OspfAdjacency,
    RouteMissing,
    RouteFlapping,
    ConfigDrift,
    Convergence,
    Asymmetry,
    BlackHole,
    RoutingLoop,
    SuboptimalPath,
    HighLatency,
    PrefixLimit,
    Unknown,
}

// ============================================================================
// ROUTE FLAP DETECTION
// ============================================================================

/// Route flap detection with comprehensive tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteFlap {
    pub id: String,
    pub destination: String,
    pub device_serial: String,
    pub device_hostname: Option<String>,
    pub virtual_router: Option<String>,
    pub changes: Vec<RouteChange>,
    pub flap_count: i32,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub duration_seconds: i64,
    pub severity: AlertSeverity,
    pub status: FlapStatus,
    pub damping_applied: bool,
    pub suppression_time: Option<DateTime<Utc>>,
}

/// Individual route change event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteChange {
    pub timestamp: DateTime<Utc>,
    pub change_type: RouteChangeType,
    pub old_nexthop: Option<String>,
    pub new_nexthop: Option<String>,
    pub old_metric: Option<i32>,
    pub new_metric: Option<i32>,
    pub old_protocol: Option<RouteProtocol>,
    pub new_protocol: Option<RouteProtocol>,
    pub reason: String,
    pub correlation_id: Option<String>,
}

/// Route change type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RouteChangeType {
    Added,
    Removed,
    NexthopChanged,
    MetricChanged,
    ProtocolChanged,
    InterfaceChanged,
    PathChanged,
    AttributeChanged,
}

/// Flap status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FlapStatus {
    Active,
    Stabilizing,
    Resolved,
    Suppressed,
}

// ============================================================================
// DRIFT DETECTION
// ============================================================================

/// Configuration drift detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteDrift {
    pub id: String,
    pub device_serial: String,
    pub device_hostname: Option<String>,
    pub drift_type: DriftType,
    pub destination: String,
    pub virtual_router: Option<String>,
    pub expected_value: Option<String>,
    pub actual_value: Option<String>,
    pub expected_nexthop: Option<String>,
    pub actual_nexthop: Option<String>,
    pub expected_metric: Option<i32>,
    pub actual_metric: Option<i32>,
    pub expected_protocol: Option<RouteProtocol>,
    pub actual_protocol: Option<RouteProtocol>,
    pub severity: AlertSeverity,
    pub message: String,
    pub detected_at: DateTime<Utc>,
    pub baseline_snapshot_id: Option<String>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
}

/// Drift type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DriftType {
    RouteMissing,
    RouteAdded,
    NexthopChanged,
    MetricChanged,
    ProtocolChanged,
    InterfaceChanged,
    VirtualRouterMismatch,
    ConfigurationDeviation,
}

// ============================================================================
// ALERT SEVERITY
// ============================================================================

/// Alert severity levels
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    Info = 0,
    Warning = 1,
    Critical = 2,
    Emergency = 3,
}

impl AlertSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlertSeverity::Info => "info",
            AlertSeverity::Warning => "warning",
            AlertSeverity::Critical => "critical",
            AlertSeverity::Emergency => "emergency",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "info" | "low" => AlertSeverity::Info,
            "warning" | "medium" | "warn" => AlertSeverity::Warning,
            "critical" | "high" | "error" => AlertSeverity::Critical,
            "emergency" | "urgent" => AlertSeverity::Emergency,
            _ => AlertSeverity::Info,
        }
    }
}

// ============================================================================
// TOPOLOGY STRUCTURES
// ============================================================================

/// Network topology representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingTopology {
    pub nodes: Vec<TopologyNode>,
    pub edges: Vec<TopologyEdge>,
    pub clusters: Vec<TopologyCluster>,
    pub generated_at: DateTime<Utc>,
    pub layout_hint: Option<String>,
}

/// Topology node representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyNode {
    pub id: String,
    pub label: String,
    pub node_type: NodeType,
    pub device_serial: Option<String>,
    pub virtual_router: Option<String>,
    pub ip_address: Option<String>,
    pub asn: Option<u32>,
    pub health_status: HealthStatus,
    pub route_count: Option<i32>,
    pub position_x: Option<f64>,
    pub position_y: Option<f64>,
    pub metadata: HashMap<String, String>,
}

/// Node type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Firewall,
    BgpPeer,
    OspfNeighbor,
    Router,
    VirtualRouter,
    Network,
    Internet,
    DataCenter,
    Unknown,
}

/// Topology edge/link representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub protocol: EdgeProtocol,
    pub state: String,
    pub weight: Option<i32>,
    pub bandwidth: Option<i64>,
    pub latency_ms: Option<f64>,
    pub packet_loss: Option<f64>,
    pub bidirectional: bool,
    pub metadata: HashMap<String, String>,
}

/// Edge protocol enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EdgeProtocol {
    Bgp,
    Ospf,
    Static,
    Connected,
    Tunnel,
    Aggregate,
    Unknown,
}

/// Topology cluster for grouping related nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyCluster {
    pub id: String,
    pub name: String,
    pub node_ids: Vec<String>,
    pub cluster_type: String,
}

/// Health status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Critical,
    Unknown,
}

// ============================================================================
// ANALYSIS RESULT STRUCTURES
// ============================================================================

/// Complete Route Sentry analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteSentryAnalysis {
    pub id: String,
    pub analysis_timestamp: DateTime<Utc>,
    pub analysis_duration_ms: i64,
    pub snapshots: Vec<RoutingSnapshot>,
    pub flaps: Vec<RouteFlap>,
    pub drifts: Vec<RouteDrift>,
    pub alerts: Vec<RoutingAlert>,
    pub topology: RoutingTopology,
    pub summary: RouteSentrySummary,
    pub trends: Option<RoutingTrends>,
    pub recommendations: Vec<Recommendation>,
}

/// Summary statistics for the analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteSentrySummary {
    pub total_devices: i32,
    pub healthy_devices: i32,
    pub degraded_devices: i32,
    pub critical_devices: i32,
    pub total_routes: i32,
    pub routes_by_protocol: HashMap<String, i32>,
    pub total_bgp_neighbors: i32,
    pub bgp_established: i32,
    pub bgp_down: i32,
    pub total_ospf_neighbors: i32,
    pub ospf_full: i32,
    pub ospf_down: i32,
    pub critical_drifts: i32,
    pub warning_drifts: i32,
    pub active_flaps: i32,
    pub route_flaps_24h: i32,
    pub overall_health_score: f64,
    pub convergence_time_avg_ms: Option<f64>,
    pub convergence_time_max_ms: Option<f64>,
    pub last_topology_change: Option<DateTime<Utc>>,
    pub virtual_router_count: i32,
    pub ecmp_route_count: i32,
}

/// Routing alert for notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingAlert {
    pub id: String,
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub title: String,
    pub message: String,
    pub device_serial: Option<String>,
    pub device_hostname: Option<String>,
    pub affected_routes: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub auto_resolved: bool,
    pub resolved_at: Option<DateTime<Utc>>,
    pub correlation_id: Option<String>,
    pub tags: Vec<String>,
}

/// Alert type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    BgpSessionDown,
    BgpSessionFlapping,
    BgpPrefixThreshold,
    OspfAdjacencyDown,
    OspfAdjacencyFlapping,
    RouteFlapping,
    RouteMissing,
    DefaultRouteMissing,
    ConfigDrift,
    ConvergenceDelay,
    AsymmetricRouting,
    RoutingLoop,
    BlackHole,
    HighRouteChurn,
    PrefixLimitExceeded,
    UnexpectedRouteChange,
}

/// Routing trends for historical analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingTrends {
    pub route_count_history: Vec<TrendDataPoint>,
    pub bgp_session_history: Vec<TrendDataPoint>,
    pub ospf_adjacency_history: Vec<TrendDataPoint>,
    pub flap_count_history: Vec<TrendDataPoint>,
    pub health_score_history: Vec<TrendDataPoint>,
    pub convergence_time_history: Vec<TrendDataPoint>,
}

/// Single trend data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendDataPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    pub label: Option<String>,
}

/// Actionable recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: String,
    pub priority: AlertSeverity,
    pub category: String,
    pub title: String,
    pub description: String,
    pub impact: String,
    pub action: String,
    pub affected_devices: Vec<String>,
    pub auto_remediation_available: bool,
}

// ============================================================================
// CONFIGURATION STRUCTURES
// ============================================================================

/// Alert threshold configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertThresholds {
    pub route_flap_threshold: i32,
    pub route_flap_window_minutes: i32,
    pub bgp_prefix_warning_percent: f64,
    pub bgp_prefix_critical_percent: f64,
    pub convergence_warning_ms: i64,
    pub convergence_critical_ms: i64,
    pub health_score_warning: f64,
    pub health_score_critical: f64,
    pub drift_auto_acknowledge_hours: Option<i32>,
    pub flap_damping_enabled: bool,
    pub flap_suppress_threshold: i32,
    pub flap_reuse_threshold: i32,
}

impl Default for AlertThresholds {
    fn default() -> Self {
        Self {
            route_flap_threshold: 5,
            route_flap_window_minutes: 15,
            bgp_prefix_warning_percent: 80.0,
            bgp_prefix_critical_percent: 95.0,
            convergence_warning_ms: 5000,
            convergence_critical_ms: 30000,
            health_score_warning: 70.0,
            health_score_critical: 50.0,
            drift_auto_acknowledge_hours: None,
            flap_damping_enabled: true,
            flap_suppress_threshold: 10,
            flap_reuse_threshold: 2,
        }
    }
}

/// Golden configuration baseline for drift detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoldenConfig {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<String>,
    pub device_serial: Option<String>,
    pub routes: HashMap<String, RouteEntry>,
    pub required_bgp_peers: Vec<String>,
    pub required_ospf_neighbors: Vec<String>,
    pub required_default_routes: bool,
    pub allowed_protocols: Vec<RouteProtocol>,
    pub version: i32,
}

// ============================================================================
// ANALYZER IMPLEMENTATION
// ============================================================================

/// Main Route Sentry analyzer engine
pub struct RouteSentryAnalyzer {
    thresholds: AlertThresholds,
    golden_configs: HashMap<String, GoldenConfig>,
    historical_snapshots: Vec<RoutingSnapshot>,
}

impl Default for RouteSentryAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl RouteSentryAnalyzer {
    /// Create a new analyzer instance with default configuration
    pub fn new() -> Self {
        Self {
            thresholds: AlertThresholds::default(),
            golden_configs: HashMap::new(),
            historical_snapshots: Vec::new(),
        }
    }

    /// Create analyzer with custom thresholds
    pub fn with_thresholds(thresholds: AlertThresholds) -> Self {
        Self {
            thresholds,
            golden_configs: HashMap::new(),
            historical_snapshots: Vec::new(),
        }
    }

    /// Set golden configuration for drift detection
    pub fn set_golden_config(&mut self, config: GoldenConfig) {
        let key = config.device_serial.clone().unwrap_or_else(|| "global".to_string());
        self.golden_configs.insert(key, config);
    }

    /// Add historical snapshot for trend analysis
    pub fn add_historical_snapshot(&mut self, snapshot: RoutingSnapshot) {
        self.historical_snapshots.push(snapshot);
        // Keep last 1000 snapshots
        if self.historical_snapshots.len() > 1000 {
            self.historical_snapshots.remove(0);
        }
    }

    // ========================================================================
    // XML PARSING
    // ========================================================================

    /// Parse routing table from XML response with robust error handling
    pub fn parse_routing_table(xml_response: &str) -> Result<Vec<RouteEntry>> {
        let mut routes = Vec::new();
        
        if xml_response.trim().is_empty() {
            return Ok(routes);
        }

        let lines: Vec<&str> = xml_response.lines().collect();
        let mut current_route: Option<RouteEntry> = None;
        let mut in_entry = false;
        let mut in_ecmp = false;
        let mut ecmp_paths: Vec<EcmpPath> = Vec::new();

        for line in lines {
            let trimmed = line.trim();
            
            // Entry start detection
            if trimmed.contains("<entry") || trimmed.starts_with("<rt>") {
                in_entry = true;
                current_route = Some(RouteEntry {
                    destination: String::new(),
                    nexthop: String::new(),
                    interface: String::new(),
                    metric: 0,
                    protocol: RouteProtocol::Unknown("".to_string()),
                    age: None,
                    flags: None,
                    virtual_router: None,
                    route_table: None,
                    admin_distance: None,
                    preference: None,
                    ecmp_paths: Vec::new(),
                    tags: Vec::new(),
                });
                ecmp_paths.clear();
            }
            
            // ECMP handling
            if trimmed.contains("<ecmp>") || trimmed.contains("<nexthop-list>") {
                in_ecmp = true;
            }
            if trimmed.contains("</ecmp>") || trimmed.contains("</nexthop-list>") {
                in_ecmp = false;
            }

            if let Some(ref mut route) = current_route {
                // Parse route fields
                if trimmed.contains("<destination>") || trimmed.contains("<dst>") {
                    let tag = if trimmed.contains("<destination>") { "destination" } else { "dst" };
                    route.destination = Self::extract_xml_value(trimmed, tag);
                } else if trimmed.contains("<nexthop>") && !in_ecmp {
                    route.nexthop = Self::extract_xml_value(trimmed, "nexthop");
                } else if trimmed.contains("<interface>") && !in_ecmp {
                    route.interface = Self::extract_xml_value(trimmed, "interface");
                } else if trimmed.contains("<metric>") {
                    route.metric = Self::extract_xml_value(trimmed, "metric")
                        .parse()
                        .unwrap_or(0);
                } else if trimmed.contains("<protocol>") || trimmed.contains("<type>") {
                    let tag = if trimmed.contains("<protocol>") { "protocol" } else { "type" };
                    route.protocol = RouteProtocol::from(Self::extract_xml_value(trimmed, tag).as_str());
                } else if trimmed.contains("<age>") {
                    route.age = Some(Self::extract_xml_value(trimmed, "age"));
                } else if trimmed.contains("<flags>") {
                    route.flags = Some(Self::extract_xml_value(trimmed, "flags"));
                } else if trimmed.contains("<virtual-router>") {
                    route.virtual_router = Some(Self::extract_xml_value(trimmed, "virtual-router"));
                } else if trimmed.contains("<admin-dist>") || trimmed.contains("<admin-distance>") {
                    let tag = if trimmed.contains("<admin-dist>") { "admin-dist" } else { "admin-distance" };
                    route.admin_distance = Self::extract_xml_value(trimmed, tag).parse().ok();
                } else if trimmed.contains("<preference>") {
                    route.preference = Self::extract_xml_value(trimmed, "preference").parse().ok();
                }

                // ECMP path parsing
                if in_ecmp && trimmed.contains("<nexthop>") {
                    let nh = Self::extract_xml_value(trimmed, "nexthop");
                    if !nh.is_empty() {
                        ecmp_paths.push(EcmpPath {
                            nexthop: nh,
                            interface: String::new(),
                            weight: None,
                            active: true,
                        });
                    }
                }
            }

            // Entry end detection
            if in_entry && (trimmed.contains("</entry>") || trimmed.starts_with("</rt>")) {
                if let Some(mut route) = current_route.take() {
                    if !route.destination.is_empty() {
                        route.ecmp_paths = ecmp_paths.clone();
                        routes.push(route);
                    }
                }
                in_entry = false;
            }
        }

        Ok(routes)
    }

    /// Parse BGP summary from XML with comprehensive field extraction
    pub fn parse_bgp_summary(xml_response: &str) -> Result<Vec<BgpNeighbor>> {
        let mut neighbors = Vec::new();
        
        if xml_response.trim().is_empty() {
            return Ok(neighbors);
        }

        let lines: Vec<&str> = xml_response.lines().collect();
        let mut current_neighbor: Option<BgpNeighbor> = None;
        let mut in_entry = false;

        for line in lines {
            let trimmed = line.trim();
            
            if trimmed.contains("<entry") || trimmed.contains("<neighbor>") || trimmed.contains("<peer>") {
                in_entry = true;
                current_neighbor = Some(BgpNeighbor {
                    peer: String::new(),
                    peer_group: None,
                    asn: 0,
                    local_asn: None,
                    state: BgpState::Unknown("".to_string()),
                    uptime: None,
                    uptime_seconds: None,
                    prefixes_received: None,
                    prefixes_advertised: None,
                    prefixes_suppressed: None,
                    local_address: None,
                    remote_address: None,
                    virtual_router: None,
                    description: None,
                    hold_time: None,
                    keepalive_interval: None,
                    messages_received: None,
                    messages_sent: None,
                    last_error: None,
                    last_state_change: None,
                    connection_drops: None,
                    address_families: Vec::new(),
                    capabilities: Vec::new(),
                });
            }

            if let Some(ref mut neighbor) = current_neighbor {
                if trimmed.contains("<peer>") || trimmed.contains("<peer-address>") {
                    let tag = if trimmed.contains("<peer-address>") { "peer-address" } else { "peer" };
                    let val = Self::extract_xml_value(trimmed, tag);
                    if !val.is_empty() && neighbor.peer.is_empty() {
                        neighbor.peer = val;
                    }
                } else if trimmed.contains("<peer-as>") || trimmed.contains("<remote-as>") {
                    let tag = if trimmed.contains("<peer-as>") { "peer-as" } else { "remote-as" };
                    neighbor.asn = Self::extract_xml_value(trimmed, tag).parse().unwrap_or(0);
                } else if trimmed.contains("<local-as>") {
                    neighbor.local_asn = Self::extract_xml_value(trimmed, "local-as").parse().ok();
                } else if trimmed.contains("<state>") || trimmed.contains("<status>") {
                    let tag = if trimmed.contains("<state>") { "state" } else { "status" };
                    neighbor.state = BgpState::from(Self::extract_xml_value(trimmed, tag).as_str());
                } else if trimmed.contains("<uptime>") || trimmed.contains("<established-time>") {
                    let tag = if trimmed.contains("<uptime>") { "uptime" } else { "established-time" };
                    neighbor.uptime = Some(Self::extract_xml_value(trimmed, tag));
                } else if trimmed.contains("<prefixes-received>") || trimmed.contains("<prefix-counter>") {
                    let tag = if trimmed.contains("<prefixes-received>") { "prefixes-received" } else { "prefix-counter" };
                    neighbor.prefixes_received = Self::extract_xml_value(trimmed, tag).parse().ok();
                } else if trimmed.contains("<prefixes-advertised>") {
                    neighbor.prefixes_advertised = Self::extract_xml_value(trimmed, "prefixes-advertised").parse().ok();
                } else if trimmed.contains("<local-address>") {
                    neighbor.local_address = Some(Self::extract_xml_value(trimmed, "local-address"));
                } else if trimmed.contains("<remote-address>") {
                    neighbor.remote_address = Some(Self::extract_xml_value(trimmed, "remote-address"));
                } else if trimmed.contains("<peer-group>") {
                    neighbor.peer_group = Some(Self::extract_xml_value(trimmed, "peer-group"));
                } else if trimmed.contains("<description>") {
                    neighbor.description = Some(Self::extract_xml_value(trimmed, "description"));
                } else if trimmed.contains("<hold-time>") {
                    neighbor.hold_time = Self::extract_xml_value(trimmed, "hold-time").parse().ok();
                } else if trimmed.contains("<keepalive-interval>") {
                    neighbor.keepalive_interval = Self::extract_xml_value(trimmed, "keepalive-interval").parse().ok();
                } else if trimmed.contains("<messages-received>") {
                    neighbor.messages_received = Self::extract_xml_value(trimmed, "messages-received").parse().ok();
                } else if trimmed.contains("<messages-sent>") {
                    neighbor.messages_sent = Self::extract_xml_value(trimmed, "messages-sent").parse().ok();
                } else if trimmed.contains("<last-error>") {
                    neighbor.last_error = Some(Self::extract_xml_value(trimmed, "last-error"));
                }
            }

            // Entry end
            if in_entry && (trimmed.contains("</entry>") || trimmed.contains("</neighbor>") || trimmed.ends_with("</peer>")) {
                if let Some(neighbor) = current_neighbor.take() {
                    if !neighbor.peer.is_empty() {
                        neighbors.push(neighbor);
                    }
                }
                in_entry = false;
            }
        }

        Ok(neighbors)
    }

    /// Parse OSPF neighbors from XML
    pub fn parse_ospf_neighbors(xml_response: &str) -> Result<Vec<OspfNeighbor>> {
        let mut neighbors = Vec::new();
        
        if xml_response.trim().is_empty() {
            return Ok(neighbors);
        }

        let lines: Vec<&str> = xml_response.lines().collect();
        let mut current_neighbor: Option<OspfNeighbor> = None;
        let mut in_entry = false;

        for line in lines {
            let trimmed = line.trim();
            
            if trimmed.contains("<entry") || trimmed.contains("<neighbor>") {
                in_entry = true;
                current_neighbor = Some(OspfNeighbor {
                    neighbor_id: String::new(),
                    interface: String::new(),
                    area: None,
                    state: OspfState::Unknown("".to_string()),
                    priority: None,
                    dead_time: None,
                    dead_time_seconds: None,
                    virtual_router: None,
                    address: None,
                    dr: None,
                    bdr: None,
                    options: None,
                    uptime: None,
                    last_state_change: None,
                    retransmit_count: None,
                    request_count: None,
                    dbsummary_count: None,
                });
            }

            if let Some(ref mut neighbor) = current_neighbor {
                if trimmed.contains("<neighbor-id>") || trimmed.contains("<router-id>") {
                    let tag = if trimmed.contains("<neighbor-id>") { "neighbor-id" } else { "router-id" };
                    neighbor.neighbor_id = Self::extract_xml_value(trimmed, tag);
                } else if trimmed.contains("<interface>") {
                    neighbor.interface = Self::extract_xml_value(trimmed, "interface");
                } else if trimmed.contains("<area>") || trimmed.contains("<area-id>") {
                    let tag = if trimmed.contains("<area-id>") { "area-id" } else { "area" };
                    neighbor.area = Some(Self::extract_xml_value(trimmed, tag));
                } else if trimmed.contains("<state>") || trimmed.contains("<status>") {
                    let tag = if trimmed.contains("<state>") { "state" } else { "status" };
                    neighbor.state = OspfState::from(Self::extract_xml_value(trimmed, tag).as_str());
                } else if trimmed.contains("<priority>") {
                    neighbor.priority = Self::extract_xml_value(trimmed, "priority").parse().ok();
                } else if trimmed.contains("<dead-time>") {
                    neighbor.dead_time = Some(Self::extract_xml_value(trimmed, "dead-time"));
                } else if trimmed.contains("<address>") {
                    neighbor.address = Some(Self::extract_xml_value(trimmed, "address"));
                } else if trimmed.contains("<dr>") {
                    neighbor.dr = Some(Self::extract_xml_value(trimmed, "dr"));
                } else if trimmed.contains("<bdr>") {
                    neighbor.bdr = Some(Self::extract_xml_value(trimmed, "bdr"));
                } else if trimmed.contains("<options>") {
                    neighbor.options = Some(Self::extract_xml_value(trimmed, "options"));
                }
            }

            if in_entry && (trimmed.contains("</entry>") || trimmed.contains("</neighbor>")) {
                if let Some(neighbor) = current_neighbor.take() {
                    if !neighbor.neighbor_id.is_empty() {
                        neighbors.push(neighbor);
                    }
                }
                in_entry = false;
            }
        }

        Ok(neighbors)
    }

    // ========================================================================
    // FLAP DETECTION
    // ========================================================================

    /// Detect route flaps with configurable thresholds and damping
    pub fn detect_flaps(&self, snapshots: &[RoutingSnapshot]) -> Vec<RouteFlap> {
        let mut flaps: HashMap<String, RouteFlap> = HashMap::new();
        let mut route_history: HashMap<(String, String), Vec<(DateTime<Utc>, RouteEntry)>> = HashMap::new();

        // Build route history
        for snapshot in snapshots {
            for route in &snapshot.routes {
                let key = (route.destination.clone(), snapshot.device_serial.clone());
                route_history
                    .entry(key)
                    .or_default()
                    .push((snapshot.timestamp, route.clone()));
            }
        }

        let now = Utc::now();
        let window = Duration::minutes(self.thresholds.route_flap_window_minutes as i64);

        // Analyze each route for flapping
        for ((destination, device_serial), history) in route_history {
            if history.len() < 2 {
                continue;
            }

            let mut changes = Vec::new();
            let mut prev_route: Option<&RouteEntry> = None;

            for (timestamp, route) in &history {
                if let Some(prev) = prev_route {
                    let change_type = if prev.nexthop != route.nexthop {
                        Some(RouteChangeType::NexthopChanged)
                    } else if prev.metric != route.metric {
                        Some(RouteChangeType::MetricChanged)
                    } else if prev.protocol != route.protocol {
                        Some(RouteChangeType::ProtocolChanged)
                    } else if prev.interface != route.interface {
                        Some(RouteChangeType::InterfaceChanged)
                    } else {
                        None
                    };

                    if let Some(ct) = change_type {
                        changes.push(RouteChange {
                            timestamp: *timestamp,
                            change_type: ct,
                            old_nexthop: Some(prev.nexthop.clone()),
                            new_nexthop: Some(route.nexthop.clone()),
                            old_metric: Some(prev.metric),
                            new_metric: Some(route.metric),
                            old_protocol: Some(prev.protocol.clone()),
                            new_protocol: Some(route.protocol.clone()),
                            reason: format!(
                                "Route changed: {} -> {} (metric: {} -> {})",
                                prev.nexthop, route.nexthop, prev.metric, route.metric
                            ),
                            correlation_id: None,
                        });
                    }
                }
                prev_route = Some(route);
            }

            // Filter changes within the time window
            let recent_changes: Vec<_> = changes
                .iter()
                .filter(|c| now - c.timestamp < window)
                .cloned()
                .collect();

            if recent_changes.len() >= self.thresholds.route_flap_threshold as usize {
                let flap_key = format!("{}:{}", destination, device_serial);
                let severity = if recent_changes.len() >= (self.thresholds.route_flap_threshold * 3) as usize {
                    AlertSeverity::Critical
                } else if recent_changes.len() >= (self.thresholds.route_flap_threshold * 2) as usize {
                    AlertSeverity::Warning
                } else {
                    AlertSeverity::Info
                };

                let first_seen = changes.first().map(|c| c.timestamp).unwrap_or(now);
                let last_seen = changes.last().map(|c| c.timestamp).unwrap_or(now);
                let duration = (last_seen - first_seen).num_seconds();

                let damping_applied = self.thresholds.flap_damping_enabled
                    && changes.len() >= self.thresholds.flap_suppress_threshold as usize;

                flaps.insert(
                    flap_key.clone(),
                    RouteFlap {
                        id: uuid::Uuid::new_v4().to_string(),
                        destination,
                        device_serial,
                        device_hostname: snapshots.first().map(|s| s.device_hostname.clone()),
                        virtual_router: history.first().and_then(|(_, r)| r.virtual_router.clone()),
                        changes,
                        flap_count: recent_changes.len() as i32,
                        first_seen,
                        last_seen,
                        duration_seconds: duration,
                        severity,
                        status: if damping_applied {
                            FlapStatus::Suppressed
                        } else {
                            FlapStatus::Active
                        },
                        damping_applied,
                        suppression_time: if damping_applied {
                            Some(now + Duration::minutes(30))
                        } else {
                            None
                        },
                    },
                );
            }
        }

        flaps.into_values().collect()
    }

    // ========================================================================
    // DRIFT DETECTION
    // ========================================================================

    /// Detect configuration drift against golden configuration
    pub fn detect_drift(
        &self,
        current_snapshot: &RoutingSnapshot,
        golden_config: Option<&GoldenConfig>,
    ) -> Vec<RouteDrift> {
        let mut drifts = Vec::new();
        let now = Utc::now();

        // Get device-specific or global golden config
        let config = golden_config.or_else(|| {
            self.golden_configs
                .get(&current_snapshot.device_serial)
                .or_else(|| self.golden_configs.get("global"))
        });

        if let Some(golden) = config {
            // Check for missing required routes
            for (dest, expected) in &golden.routes {
                let actual = current_snapshot.routes.iter().find(|r| &r.destination == dest);

                match actual {
                    None => {
                        drifts.push(RouteDrift {
                            id: uuid::Uuid::new_v4().to_string(),
                            device_serial: current_snapshot.device_serial.clone(),
                            device_hostname: Some(current_snapshot.device_hostname.clone()),
                            drift_type: DriftType::RouteMissing,
                            destination: dest.clone(),
                            virtual_router: expected.virtual_router.clone(),
                            expected_value: Some(format!("Route to {}", dest)),
                            actual_value: Some("Missing".to_string()),
                            expected_nexthop: Some(expected.nexthop.clone()),
                            actual_nexthop: None,
                            expected_metric: Some(expected.metric),
                            actual_metric: None,
                            expected_protocol: Some(expected.protocol.clone()),
                            actual_protocol: None,
                            severity: AlertSeverity::Critical,
                            message: format!("Required route {} is missing", dest),
                            detected_at: now,
                            baseline_snapshot_id: Some(golden.id.clone()),
                            acknowledged: false,
                            acknowledged_by: None,
                            acknowledged_at: None,
                        });
                    }
                    Some(route) => {
                        // Check nexthop drift
                        if expected.nexthop != route.nexthop {
                            drifts.push(RouteDrift {
                                id: uuid::Uuid::new_v4().to_string(),
                                device_serial: current_snapshot.device_serial.clone(),
                                device_hostname: Some(current_snapshot.device_hostname.clone()),
                                drift_type: DriftType::NexthopChanged,
                                destination: dest.clone(),
                                virtual_router: route.virtual_router.clone(),
                                expected_value: Some(expected.nexthop.clone()),
                                actual_value: Some(route.nexthop.clone()),
                                expected_nexthop: Some(expected.nexthop.clone()),
                                actual_nexthop: Some(route.nexthop.clone()),
                                expected_metric: Some(expected.metric),
                                actual_metric: Some(route.metric),
                                expected_protocol: Some(expected.protocol.clone()),
                                actual_protocol: Some(route.protocol.clone()),
                                severity: AlertSeverity::Warning,
                                message: format!(
                                    "Nexthop drift for {}: expected {}, got {}",
                                    dest, expected.nexthop, route.nexthop
                                ),
                                detected_at: now,
                                baseline_snapshot_id: Some(golden.id.clone()),
                                acknowledged: false,
                                acknowledged_by: None,
                                acknowledged_at: None,
                            });
                        }

                        // Check metric drift
                        if expected.metric != route.metric {
                            drifts.push(RouteDrift {
                                id: uuid::Uuid::new_v4().to_string(),
                                device_serial: current_snapshot.device_serial.clone(),
                                device_hostname: Some(current_snapshot.device_hostname.clone()),
                                drift_type: DriftType::MetricChanged,
                                destination: dest.clone(),
                                virtual_router: route.virtual_router.clone(),
                                expected_value: Some(expected.metric.to_string()),
                                actual_value: Some(route.metric.to_string()),
                                expected_nexthop: Some(expected.nexthop.clone()),
                                actual_nexthop: Some(route.nexthop.clone()),
                                expected_metric: Some(expected.metric),
                                actual_metric: Some(route.metric),
                                expected_protocol: Some(expected.protocol.clone()),
                                actual_protocol: Some(route.protocol.clone()),
                                severity: AlertSeverity::Info,
                                message: format!(
                                    "Metric drift for {}: expected {}, got {}",
                                    dest, expected.metric, route.metric
                                ),
                                detected_at: now,
                                baseline_snapshot_id: Some(golden.id.clone()),
                                acknowledged: false,
                                acknowledged_by: None,
                                acknowledged_at: None,
                            });
                        }
                    }
                }
            }

            // Check for unexpected routes (routes not in golden config)
            for route in &current_snapshot.routes {
                if !golden.routes.contains_key(&route.destination) {
                    // Skip checking for connected/local routes as they're expected
                    if matches!(route.protocol, RouteProtocol::Connected | RouteProtocol::Local) {
                        continue;
                    }

                    drifts.push(RouteDrift {
                        id: uuid::Uuid::new_v4().to_string(),
                        device_serial: current_snapshot.device_serial.clone(),
                        device_hostname: Some(current_snapshot.device_hostname.clone()),
                        drift_type: DriftType::RouteAdded,
                        destination: route.destination.clone(),
                        virtual_router: route.virtual_router.clone(),
                        expected_value: Some("Not in baseline".to_string()),
                        actual_value: Some(format!("via {} ({})", route.nexthop, route.protocol)),
                        expected_nexthop: None,
                        actual_nexthop: Some(route.nexthop.clone()),
                        expected_metric: None,
                        actual_metric: Some(route.metric),
                        expected_protocol: None,
                        actual_protocol: Some(route.protocol.clone()),
                        severity: AlertSeverity::Info,
                        message: format!(
                            "Unexpected route {} via {} not in baseline",
                            route.destination, route.nexthop
                        ),
                        detected_at: now,
                        baseline_snapshot_id: Some(golden.id.clone()),
                        acknowledged: false,
                        acknowledged_by: None,
                        acknowledged_at: None,
                    });
                }
            }

            // Check required default routes
            if golden.required_default_routes {
                let has_ipv4_default = current_snapshot
                    .routes
                    .iter()
                    .any(|r| r.destination == "0.0.0.0/0" || r.destination == "default");
                let has_ipv6_default = current_snapshot
                    .routes
                    .iter()
                    .any(|r| r.destination == "::/0" || r.destination == "default6");

                if !has_ipv4_default {
                    drifts.push(RouteDrift {
                        id: uuid::Uuid::new_v4().to_string(),
                        device_serial: current_snapshot.device_serial.clone(),
                        device_hostname: Some(current_snapshot.device_hostname.clone()),
                        drift_type: DriftType::RouteMissing,
                        destination: "0.0.0.0/0".to_string(),
                        virtual_router: None,
                        expected_value: Some("IPv4 default route".to_string()),
                        actual_value: Some("Missing".to_string()),
                        expected_nexthop: None,
                        actual_nexthop: None,
                        expected_metric: None,
                        actual_metric: None,
                        expected_protocol: None,
                        actual_protocol: None,
                        severity: AlertSeverity::Critical,
                        message: "Required IPv4 default route is missing".to_string(),
                        detected_at: now,
                        baseline_snapshot_id: Some(golden.id.clone()),
                        acknowledged: false,
                        acknowledged_by: None,
                        acknowledged_at: None,
                    });
                }
            }
        } else {
            // No golden config - still check for missing default route
            let has_default = current_snapshot
                .routes
                .iter()
                .any(|r| r.destination == "0.0.0.0/0" || r.destination == "default");

            if !has_default {
                drifts.push(RouteDrift {
                    id: uuid::Uuid::new_v4().to_string(),
                    device_serial: current_snapshot.device_serial.clone(),
                    device_hostname: Some(current_snapshot.device_hostname.clone()),
                    drift_type: DriftType::RouteMissing,
                    destination: "0.0.0.0/0".to_string(),
                    virtual_router: None,
                    expected_value: Some("Default route".to_string()),
                    actual_value: Some("Missing".to_string()),
                    expected_nexthop: None,
                    actual_nexthop: None,
                    expected_metric: None,
                    actual_metric: None,
                    expected_protocol: None,
                    actual_protocol: None,
                    severity: AlertSeverity::Critical,
                    message: "Default route (0.0.0.0/0) is missing".to_string(),
                    detected_at: now,
                    baseline_snapshot_id: None,
                    acknowledged: false,
                    acknowledged_by: None,
                    acknowledged_at: None,
                });
            }
        }

        drifts
    }

    // ========================================================================
    // TOPOLOGY GENERATION
    // ========================================================================

    /// Build comprehensive routing topology graph
    pub fn build_topology(snapshots: &[RoutingSnapshot]) -> RoutingTopology {
        let mut nodes: HashMap<String, TopologyNode> = HashMap::new();
        let mut edges: Vec<TopologyEdge> = Vec::new();
        let mut clusters: Vec<TopologyCluster> = Vec::new();

        for snapshot in snapshots {
            // Add firewall node
            let firewall_id = format!("fw_{}", snapshot.device_serial);
            
            let health_status = if snapshot.health_score >= 90.0 {
                HealthStatus::Healthy
            } else if snapshot.health_score >= 70.0 {
                HealthStatus::Degraded
            } else {
                HealthStatus::Critical
            };

            nodes.insert(
                firewall_id.clone(),
                TopologyNode {
                    id: firewall_id.clone(),
                    label: snapshot.device_hostname.clone(),
                    node_type: NodeType::Firewall,
                    device_serial: Some(snapshot.device_serial.clone()),
                    virtual_router: None,
                    ip_address: None,
                    asn: None,
                    health_status,
                    route_count: Some(snapshot.routes.len() as i32),
                    position_x: None,
                    position_y: None,
                    metadata: HashMap::new(),
                },
            );

            // Add virtual routers as nodes
            for vr in &snapshot.virtual_routers {
                let vr_id = format!("vr_{}_{}", snapshot.device_serial, vr.name);
                nodes.insert(
                    vr_id.clone(),
                    TopologyNode {
                        id: vr_id.clone(),
                        label: vr.name.clone(),
                        node_type: NodeType::VirtualRouter,
                        device_serial: Some(snapshot.device_serial.clone()),
                        virtual_router: Some(vr.name.clone()),
                        ip_address: None,
                        asn: None,
                        health_status: HealthStatus::Healthy,
                        route_count: Some(vr.route_count),
                        position_x: None,
                        position_y: None,
                        metadata: HashMap::new(),
                    },
                );

                // Edge from firewall to VR
                edges.push(TopologyEdge {
                    id: uuid::Uuid::new_v4().to_string(),
                    source: firewall_id.clone(),
                    target: vr_id,
                    protocol: EdgeProtocol::Connected,
                    state: "active".to_string(),
                    weight: None,
                    bandwidth: None,
                    latency_ms: None,
                    packet_loss: None,
                    bidirectional: true,
                    metadata: HashMap::new(),
                });
            }

            // Add BGP peers
            for bgp in &snapshot.bgp_neighbors {
                let peer_id = format!("bgp_{}_{}", bgp.peer.replace('.', "_"), bgp.asn);
                
                let health = if bgp.state.is_healthy() {
                    HealthStatus::Healthy
                } else {
                    HealthStatus::Critical
                };

                nodes.entry(peer_id.clone()).or_insert(TopologyNode {
                    id: peer_id.clone(),
                    label: format!("AS{} ({})", bgp.asn, bgp.peer),
                    node_type: NodeType::BgpPeer,
                    device_serial: None,
                    virtual_router: bgp.virtual_router.clone(),
                    ip_address: Some(bgp.peer.clone()),
                    asn: Some(bgp.asn),
                    health_status: health,
                    route_count: bgp.prefixes_received,
                    position_x: None,
                    position_y: None,
                    metadata: HashMap::new(),
                });

                edges.push(TopologyEdge {
                    id: uuid::Uuid::new_v4().to_string(),
                    source: firewall_id.clone(),
                    target: peer_id,
                    protocol: EdgeProtocol::Bgp,
                    state: bgp.state.to_string(),
                    weight: bgp.prefixes_received,
                    bandwidth: None,
                    latency_ms: None,
                    packet_loss: None,
                    bidirectional: true,
                    metadata: {
                        let mut m = HashMap::new();
                        m.insert("asn".to_string(), bgp.asn.to_string());
                        if let Some(ref uptime) = bgp.uptime {
                            m.insert("uptime".to_string(), uptime.clone());
                        }
                        m
                    },
                });
            }

            // Add OSPF neighbors
            for ospf in &snapshot.ospf_neighbors {
                let neighbor_id = format!("ospf_{}", ospf.neighbor_id.replace('.', "_"));
                
                let health = if ospf.state.is_healthy() {
                    HealthStatus::Healthy
                } else {
                    HealthStatus::Critical
                };

                nodes.entry(neighbor_id.clone()).or_insert(TopologyNode {
                    id: neighbor_id.clone(),
                    label: ospf.neighbor_id.clone(),
                    node_type: NodeType::OspfNeighbor,
                    device_serial: None,
                    virtual_router: ospf.virtual_router.clone(),
                    ip_address: ospf.address.clone(),
                    asn: None,
                    health_status: health,
                    route_count: None,
                    position_x: None,
                    position_y: None,
                    metadata: HashMap::new(),
                });

                edges.push(TopologyEdge {
                    id: uuid::Uuid::new_v4().to_string(),
                    source: firewall_id.clone(),
                    target: neighbor_id,
                    protocol: EdgeProtocol::Ospf,
                    state: ospf.state.to_string(),
                    weight: None,
                    bandwidth: None,
                    latency_ms: None,
                    packet_loss: None,
                    bidirectional: true,
                    metadata: {
                        let mut m = HashMap::new();
                        if let Some(ref area) = ospf.area {
                            m.insert("area".to_string(), area.clone());
                        }
                        m.insert("interface".to_string(), ospf.interface.clone());
                        m
                    },
                });
            }
        }

        // Create clusters for BGP peers by ASN
        let mut asn_clusters: HashMap<u32, Vec<String>> = HashMap::new();
        for node in nodes.values() {
            if node.node_type == NodeType::BgpPeer {
                if let Some(asn) = node.asn {
                    asn_clusters.entry(asn).or_default().push(node.id.clone());
                }
            }
        }

        for (asn, node_ids) in asn_clusters {
            if node_ids.len() > 1 {
                clusters.push(TopologyCluster {
                    id: format!("cluster_as{}", asn),
                    name: format!("AS {}", asn),
                    node_ids,
                    cluster_type: "bgp_as".to_string(),
                });
            }
        }

        RoutingTopology {
            nodes: nodes.into_values().collect(),
            edges,
            clusters,
            generated_at: Utc::now(),
            layout_hint: Some("hierarchical".to_string()),
        }
    }

    // ========================================================================
    // HEALTH SCORING
    // ========================================================================

    /// Calculate health score for a device snapshot
    pub fn calculate_health_score(&self, snapshot: &RoutingSnapshot) -> (f64, Vec<HealthIssue>) {
        let mut score = 100.0;
        let mut issues = Vec::new();
        let now = Utc::now();

        // Check BGP sessions
        let bgp_total = snapshot.bgp_neighbors.len() as f64;
        if bgp_total > 0.0 {
            let bgp_established = snapshot
                .bgp_neighbors
                .iter()
                .filter(|n| n.state.is_healthy())
                .count() as f64;
            let bgp_health = (bgp_established / bgp_total) * 100.0;
            
            if bgp_health < 100.0 {
                let penalty = (100.0 - bgp_health) * 0.3;
                score -= penalty;
                
                for neighbor in &snapshot.bgp_neighbors {
                    if !neighbor.state.is_healthy() {
                        issues.push(HealthIssue {
                            id: uuid::Uuid::new_v4().to_string(),
                            category: IssueCategory::BgpSession,
                            severity: neighbor.state.severity(),
                            title: format!("BGP session {} is {}", neighbor.peer, neighbor.state),
                            description: format!(
                                "BGP neighbor {} (AS{}) is in {} state",
                                neighbor.peer, neighbor.asn, neighbor.state
                            ),
                            affected_resource: neighbor.peer.clone(),
                            recommendation: Some("Check BGP configuration and peer connectivity".to_string()),
                            detected_at: now,
                            auto_resolved: false,
                        });
                    }
                }
            }
        }

        // Check OSPF adjacencies
        let ospf_total = snapshot.ospf_neighbors.len() as f64;
        if ospf_total > 0.0 {
            let ospf_full = snapshot
                .ospf_neighbors
                .iter()
                .filter(|n| n.state.is_healthy())
                .count() as f64;
            let ospf_health = (ospf_full / ospf_total) * 100.0;
            
            if ospf_health < 100.0 {
                let penalty = (100.0 - ospf_health) * 0.25;
                score -= penalty;
                
                for neighbor in &snapshot.ospf_neighbors {
                    if !neighbor.state.is_healthy() {
                        issues.push(HealthIssue {
                            id: uuid::Uuid::new_v4().to_string(),
                            category: IssueCategory::OspfAdjacency,
                            severity: neighbor.state.severity(),
                            title: format!("OSPF neighbor {} is {}", neighbor.neighbor_id, neighbor.state),
                            description: format!(
                                "OSPF neighbor {} on {} is in {} state",
                                neighbor.neighbor_id, neighbor.interface, neighbor.state
                            ),
                            affected_resource: neighbor.neighbor_id.clone(),
                            recommendation: Some("Verify OSPF configuration and interface status".to_string()),
                            detected_at: now,
                            auto_resolved: false,
                        });
                    }
                }
            }
        }

        // Check for default route
        let has_default = snapshot
            .routes
            .iter()
            .any(|r| r.destination == "0.0.0.0/0" || r.destination == "default");
        
        if !has_default {
            score -= 20.0;
            issues.push(HealthIssue {
                id: uuid::Uuid::new_v4().to_string(),
                category: IssueCategory::RouteMissing,
                severity: AlertSeverity::Critical,
                title: "Missing default route".to_string(),
                description: "No IPv4 default route (0.0.0.0/0) found in routing table".to_string(),
                affected_resource: "routing_table".to_string(),
                recommendation: Some("Add or verify default route configuration".to_string()),
                detected_at: now,
                auto_resolved: false,
            });
        }

        // Ensure score stays within bounds
        score = score.max(0.0).min(100.0);

        (score, issues)
    }

    // ========================================================================
    // SUMMARY GENERATION
    // ========================================================================

    /// Generate comprehensive summary statistics
    pub fn generate_summary(
        snapshots: &[RoutingSnapshot],
        flaps: &[RouteFlap],
        drifts: &[RouteDrift],
    ) -> RouteSentrySummary {
        let total_devices = snapshots.len() as i32;
        
        let mut healthy_devices = 0;
        let mut degraded_devices = 0;
        let mut critical_devices = 0;
        
        for snapshot in snapshots {
            if snapshot.health_score >= 90.0 {
                healthy_devices += 1;
            } else if snapshot.health_score >= 70.0 {
                degraded_devices += 1;
            } else {
                critical_devices += 1;
            }
        }

        let total_routes: i32 = snapshots.iter().map(|s| s.routes.len() as i32).sum();
        
        // Routes by protocol
        let mut routes_by_protocol: HashMap<String, i32> = HashMap::new();
        for snapshot in snapshots {
            for route in &snapshot.routes {
                *routes_by_protocol.entry(route.protocol.to_string()).or_insert(0) += 1;
            }
        }

        let total_bgp_neighbors: i32 = snapshots.iter().map(|s| s.bgp_neighbors.len() as i32).sum();
        let bgp_established: i32 = snapshots
            .iter()
            .flat_map(|s| s.bgp_neighbors.iter())
            .filter(|n| n.state.is_healthy())
            .count() as i32;
        let bgp_down = total_bgp_neighbors - bgp_established;

        let total_ospf_neighbors: i32 = snapshots.iter().map(|s| s.ospf_neighbors.len() as i32).sum();
        let ospf_full: i32 = snapshots
            .iter()
            .flat_map(|s| s.ospf_neighbors.iter())
            .filter(|n| n.state.is_healthy())
            .count() as i32;
        let ospf_down = total_ospf_neighbors - ospf_full;

        let critical_drifts = drifts
            .iter()
            .filter(|d| d.severity == AlertSeverity::Critical)
            .count() as i32;
        let warning_drifts = drifts
            .iter()
            .filter(|d| d.severity == AlertSeverity::Warning)
            .count() as i32;

        let active_flaps = flaps
            .iter()
            .filter(|f| f.status == FlapStatus::Active)
            .count() as i32;

        let overall_health_score = if snapshots.is_empty() {
            0.0
        } else {
            snapshots.iter().map(|s| s.health_score).sum::<f64>() / snapshots.len() as f64
        };

        let virtual_router_count: i32 = snapshots.iter().map(|s| s.virtual_routers.len() as i32).sum();
        
        let ecmp_route_count: i32 = snapshots
            .iter()
            .flat_map(|s| s.routes.iter())
            .filter(|r| !r.ecmp_paths.is_empty())
            .count() as i32;

        RouteSentrySummary {
            total_devices,
            healthy_devices,
            degraded_devices,
            critical_devices,
            total_routes,
            routes_by_protocol,
            total_bgp_neighbors,
            bgp_established,
            bgp_down,
            total_ospf_neighbors,
            ospf_full,
            ospf_down,
            critical_drifts,
            warning_drifts,
            active_flaps,
            route_flaps_24h: flaps.len() as i32,
            overall_health_score,
            convergence_time_avg_ms: None,
            convergence_time_max_ms: None,
            last_topology_change: None,
            virtual_router_count,
            ecmp_route_count,
        }
    }

    // ========================================================================
    // HELPER FUNCTIONS
    // ========================================================================

    /// Extract value from XML tag (robust implementation)
    fn extract_xml_value(line: &str, tag: &str) -> String {
        // Try multiple formats
        let patterns = [
            (format!("<{}>", tag), format!("</{}>", tag)),
            (format!("<{}/>", tag), String::new()),
            (format!("<{} ", tag), format!("</{}>", tag)),
        ];

        for (start_tag, end_tag) in &patterns {
            if let Some(start) = line.find(start_tag) {
                let content_start = start + start_tag.len();
                
                // Handle self-closing tags
                if end_tag.is_empty() {
                    return String::new();
                }
                
                // Find closing tag
                if let Some(end_pos) = line[content_start..].find(end_tag) {
                    let content = &line[content_start..content_start + end_pos];
                    // Strip any nested tags or CDATA
                    return content
                        .trim()
                        .replace("<![CDATA[", "")
                        .replace("]]>", "")
                        .trim()
                        .to_string();
                }
            }
        }

        // Try extracting from attribute format: tag="value"
        let attr_pattern = format!(r#"{}="([^"]*)""#, tag);
        if let Some(start) = line.find(&format!(r#"{}=""#, tag)) {
            let value_start = start + tag.len() + 2;
            if let Some(end) = line[value_start..].find('"') {
                return line[value_start..value_start + end].to_string();
            }
        }

        String::new()
    }

    /// Generate unique correlation ID for related events
    pub fn generate_correlation_id() -> String {
        format!("corr_{}", uuid::Uuid::new_v4().to_string().split('-').next().unwrap_or("unknown"))
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_protocol_from_str() {
        assert_eq!(RouteProtocol::from("bgp"), RouteProtocol::Bgp);
        assert_eq!(RouteProtocol::from("B"), RouteProtocol::Bgp);
        assert_eq!(RouteProtocol::from("static"), RouteProtocol::Static);
        assert_eq!(RouteProtocol::from("connected"), RouteProtocol::Connected);
        assert!(matches!(RouteProtocol::from("custom"), RouteProtocol::Unknown(_)));
    }

    #[test]
    fn test_bgp_state_health() {
        assert!(BgpState::Established.is_healthy());
        assert!(!BgpState::Idle.is_healthy());
        assert!(!BgpState::Active.is_healthy());
    }

    #[test]
    fn test_ospf_state_health() {
        assert!(OspfState::Full.is_healthy());
        assert!(OspfState::TwoWay.is_healthy());
        assert!(!OspfState::Down.is_healthy());
    }

    #[test]
    fn test_xml_value_extraction() {
        assert_eq!(
            RouteSentryAnalyzer::extract_xml_value("<destination>10.0.0.0/8</destination>", "destination"),
            "10.0.0.0/8"
        );
        assert_eq!(
            RouteSentryAnalyzer::extract_xml_value("  <nexthop>192.168.1.1</nexthop>  ", "nexthop"),
            "192.168.1.1"
        );
    }

    #[test]
    fn test_alert_severity_ordering() {
        assert!(AlertSeverity::Critical > AlertSeverity::Warning);
        assert!(AlertSeverity::Warning > AlertSeverity::Info);
        assert!(AlertSeverity::Emergency > AlertSeverity::Critical);
    }

    #[test]
    fn test_health_score_bounds() {
        let analyzer = RouteSentryAnalyzer::new();
        let snapshot = RoutingSnapshot {
            id: "test".to_string(),
            device_serial: "test".to_string(),
            device_hostname: "test".to_string(),
            device_model: None,
            sw_version: None,
            timestamp: Utc::now(),
            collection_duration_ms: None,
            routes: vec![],
            bgp_neighbors: vec![],
            ospf_neighbors: vec![],
            virtual_routers: vec![],
            health_score: 0.0,
            issues: vec![],
        };
        
        let (score, _) = analyzer.calculate_health_score(&snapshot);
        assert!(score >= 0.0 && score <= 100.0);
    }
}
