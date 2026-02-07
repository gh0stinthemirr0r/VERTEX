// Session Oracle - Enterprise-Grade Session Analysis Engine
// Comprehensive firewall session intelligence with predictive analytics,
// threat correlation, and real-time monitoring capabilities.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::net::IpAddr;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;

// ============================================================================
// CORE SESSION DATA STRUCTURES
// ============================================================================

/// Comprehensive session information with extended metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    // Core identifiers
    pub session_id: String,
    pub flow_id: Option<String>,
    pub correlation_id: Option<String>,

    // Network tuple (5-tuple)
    pub source_ip: String,
    pub source_port: u16,
    pub destination_ip: String,
    pub destination_port: u16,
    pub protocol: String,
    pub ip_version: IpVersion,

    // Application layer
    pub application: String,
    pub application_category: Option<String>,
    pub application_subcategory: Option<String>,
    pub application_technology: Option<String>,
    pub application_risk: Option<u8>,
    pub application_characteristic: Vec<String>,

    // Security policy
    pub rule_name: Option<String>,
    pub rule_uuid: Option<String>,
    pub rule_type: Option<RuleType>,
    pub security_profile_group: Option<String>,
    pub log_profile: Option<String>,

    // NAT information
    pub nat_type: Option<String>,
    pub nat_rule_name: Option<String>,
    pub nat_source_ip: Option<String>,
    pub nat_source_port: Option<u16>,
    pub nat_destination_ip: Option<String>,
    pub nat_destination_port: Option<u16>,

    // QoS information
    pub qos_class: Option<String>,
    pub qos_priority: Option<String>,
    pub dscp_marking: Option<u8>,
    pub egress_interface: Option<String>,

    // Timing
    pub start_time: Option<DateTime<Utc>>,
    pub last_activity: Option<DateTime<Utc>>,
    pub timeout: Option<u32>,
    pub age_seconds: Option<u64>,
    pub idle_seconds: Option<u64>,

    // Traffic statistics
    pub bytes_sent: Option<u64>,
    pub bytes_received: Option<u64>,
    pub packets_sent: Option<u64>,
    pub packets_received: Option<u64>,
    pub total_bytes: Option<u64>,
    pub packet_rate: Option<f64>,
    pub byte_rate: Option<f64>,

    // Session state
    pub state: SessionState,
    pub tcp_state: Option<TcpState>,
    pub flags: SessionFlags,

    // Topology
    pub virtual_router: Option<String>,
    pub vsys: Option<String>,
    pub source_zone: Option<String>,
    pub destination_zone: Option<String>,
    pub ingress_interface: Option<String>,
    pub egress_interface_name: Option<String>,

    // Identity
    pub source_user: Option<String>,
    pub source_user_domain: Option<String>,
    pub source_device: Option<String>,
    pub source_device_category: Option<String>,
    pub source_device_profile: Option<String>,
    pub hip_match: Option<String>,

    // Content inspection
    pub url_category: Option<String>,
    pub url: Option<String>,
    pub referer: Option<String>,
    pub content_type: Option<String>,
    pub file_name: Option<String>,
    pub file_type: Option<String>,

    // SSL/TLS
    pub decrypted: bool,
    pub ssl_version: Option<String>,
    pub ssl_cipher: Option<String>,
    pub ssl_cert_cn: Option<String>,
    pub ssl_cert_issuer: Option<String>,
    pub ssl_cert_status: Option<CertificateStatus>,

    // Threat detection
    pub threat_id: Option<String>,
    pub threat_name: Option<String>,
    pub threat_category: Option<String>,
    pub threat_severity: Option<ThreatSeverity>,
    pub threat_action: Option<String>,

    // Geolocation
    pub source_geo: Option<GeoLocation>,
    pub destination_geo: Option<GeoLocation>,

    // Device context
    pub device_serial: Option<String>,
    pub device_hostname: Option<String>,
    pub device_group: Option<String>,

    // Extended metadata
    pub tags: Vec<String>,
    pub custom_fields: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum IpVersion {
    IPv4,
    IPv6,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RuleType {
    PreRule,
    PostRule,
    LocalRule,
    DefaultRule,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SessionState {
    Init,
    Opening,
    Active,
    Closing,
    Closed,
    Discarded,
    Aged,
    Unknown,
}

impl Default for SessionState {
    fn default() -> Self {
        SessionState::Unknown
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TcpState {
    SynSent,
    SynReceived,
    Established,
    FinWait1,
    FinWait2,
    CloseWait,
    Closing,
    LastAck,
    TimeWait,
    Closed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct SessionFlags {
    pub syn: bool,
    pub syn_ack: bool,
    pub ack: bool,
    pub fin: bool,
    pub rst: bool,
    pub psh: bool,
    pub urg: bool,
    pub ece: bool,
    pub cwr: bool,
    pub offloaded: bool,
    pub predict: bool,
    pub c2s_flow_ctl: bool,
    pub s2c_flow_ctl: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CertificateStatus {
    Valid,
    Expired,
    Revoked,
    SelfSigned,
    UntrustedCA,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreatSeverity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoLocation {
    pub country_code: String,
    pub country_name: String,
    pub region: Option<String>,
    pub city: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub asn: Option<u32>,
    pub as_org: Option<String>,
    pub is_vpn: bool,
    pub is_tor: bool,
    pub is_proxy: bool,
    pub is_hosting: bool,
    pub risk_score: Option<u8>,
}

// ============================================================================
// RULE PREDICTION & DRIFT DETECTION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictedRule {
    pub rule_name: String,
    pub rule_uuid: String,
    pub rule_position: i32,
    pub rule_type: RuleType,
    pub match_confidence: f64,
    pub match_reason: String,
    pub matched_fields: Vec<MatchedField>,
    pub alternative_rules: Vec<AlternativeRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedField {
    pub field_name: String,
    pub field_value: String,
    pub match_type: MatchType,
    pub weight: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MatchType {
    Exact,
    Contains,
    WildcardPrefix,
    WildcardSuffix,
    Regex,
    Range,
    Group,
    Any,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeRule {
    pub rule_name: String,
    pub rule_uuid: String,
    pub rule_position: i32,
    pub confidence: f64,
    pub blocked_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleComparison {
    pub current_rule: Option<String>,
    pub current_rule_uuid: Option<String>,
    pub current_rule_position: Option<i32>,
    pub predicted_rule: Option<PredictedRule>,
    pub matches: bool,
    pub drift_detected: bool,
    pub drift_type: Option<DriftType>,
    pub drift_severity: DriftSeverity,
    pub drift_reason: Option<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DriftType {
    RuleMismatch,
    RuleOrderChange,
    ObjectModification,
    ApplicationReclassification,
    ZoneChange,
    ServiceMismatch,
    ShadowedRule,
    UnmatchedSession,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum DriftSeverity {
    None,
    Low,
    Medium,
    High,
    Critical,
}

impl Default for DriftSeverity {
    fn default() -> Self {
        DriftSeverity::None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDrift {
    pub id: String,
    pub session_id: String,
    pub drift_type: DriftType,
    pub severity: DriftSeverity,
    pub application: String,
    pub expected_value: Option<String>,
    pub detected_value: String,
    pub description: String,
    pub impact_assessment: String,
    pub remediation_steps: Vec<String>,
    pub affected_rules: Vec<String>,
    pub timestamp: DateTime<Utc>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
}

// ============================================================================
// SESSION ANALYSIS RESULTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAnalysis {
    pub session: SessionInfo,
    pub rule_comparison: Option<RuleComparison>,
    pub policy_drift: Option<PolicyDrift>,
    pub nat_details: Option<NatDetails>,
    pub qos_details: Option<QosDetails>,
    pub timeout_info: Option<TimeoutInfo>,
    pub threat_assessment: Option<ThreatAssessment>,
    pub behavioral_analysis: Option<BehavioralAnalysis>,
    pub related_sessions: Vec<RelatedSession>,
    pub annotations: Vec<SessionAnnotation>,
    pub risk_score: u8,
    pub risk_factors: Vec<RiskFactor>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatDetails {
    pub nat_type: NatType,
    pub nat_rule_name: Option<String>,
    pub nat_policy_type: NatPolicyType,
    pub source_nat: Option<NatTranslation>,
    pub destination_nat: Option<NatTranslation>,
    pub bidirectional: bool,
    pub persistent: bool,
    pub pool_utilization: Option<f64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum NatType {
    None,
    SourceNat,
    DestinationNat,
    BiDirectional,
    NPTv6,
    Nat64,
    Nat46,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum NatPolicyType {
    Static,
    DynamicIp,
    DynamicIpAndPort,
    PolicyBased,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatTranslation {
    pub original_ip: String,
    pub original_port: u16,
    pub translated_ip: String,
    pub translated_port: u16,
    pub translation_type: String,
    pub pool_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QosDetails {
    pub qos_enabled: bool,
    pub class_name: Option<String>,
    pub priority: QosPriority,
    pub bandwidth_limit: Option<u64>,
    pub bandwidth_guarantee: Option<u64>,
    pub current_rate: Option<u64>,
    pub packets_queued: Option<u64>,
    pub packets_dropped: Option<u64>,
    pub dscp_marking: Option<u8>,
    pub dscp_action: Option<DscpAction>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum QosPriority {
    RealTime,
    High,
    Medium,
    Low,
    BestEffort,
}

impl Default for QosPriority {
    fn default() -> Self {
        QosPriority::BestEffort
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DscpAction {
    Preserve,
    Set,
    Clear,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeoutInfo {
    pub timeout_type: TimeoutType,
    pub configured_timeout: u32,
    pub current_timeout: u32,
    pub remaining_seconds: u32,
    pub extended: bool,
    pub extension_reason: Option<String>,
    pub protocol_defaults: ProtocolTimeouts,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TimeoutType {
    Protocol,
    Application,
    Custom,
    Global,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolTimeouts {
    pub tcp_established: u32,
    pub tcp_handshake: u32,
    pub tcp_closing: u32,
    pub udp: u32,
    pub icmp: u32,
    pub other: u32,
}

impl Default for ProtocolTimeouts {
    fn default() -> Self {
        Self {
            tcp_established: 3600,
            tcp_handshake: 10,
            tcp_closing: 60,
            udp: 30,
            icmp: 6,
            other: 30,
        }
    }
}

// ============================================================================
// THREAT & RISK ASSESSMENT
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatAssessment {
    pub threat_score: u8,
    pub threat_level: ThreatLevel,
    pub indicators: Vec<ThreatIndicator>,
    pub correlated_threats: Vec<CorrelatedThreat>,
    pub ioc_matches: Vec<IocMatch>,
    pub recommended_actions: Vec<RecommendedAction>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreatLevel {
    None,
    Suspicious,
    Low,
    Medium,
    High,
    Critical,
}

impl Default for ThreatLevel {
    fn default() -> Self {
        ThreatLevel::None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatIndicator {
    pub indicator_type: IndicatorType,
    pub indicator_value: String,
    pub confidence: f64,
    pub source: String,
    pub description: String,
    pub first_seen: Option<DateTime<Utc>>,
    pub last_seen: Option<DateTime<Utc>>,
    pub ttl: Option<Duration>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum IndicatorType {
    MaliciousIp,
    MaliciousDomain,
    MaliciousUrl,
    MalwareSignature,
    C2Communication,
    DataExfiltration,
    BruteForce,
    PortScan,
    Anomaly,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelatedThreat {
    pub threat_id: String,
    pub threat_name: String,
    pub correlation_strength: f64,
    pub related_sessions: Vec<String>,
    pub attack_pattern: Option<String>,
    pub mitre_tactics: Vec<String>,
    pub mitre_techniques: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IocMatch {
    pub ioc_type: String,
    pub ioc_value: String,
    pub feed_name: String,
    pub feed_category: String,
    pub severity: ThreatSeverity,
    pub confidence: f64,
    pub context: String,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedAction {
    pub action_type: ActionType,
    pub priority: ActionPriority,
    pub description: String,
    pub automated: bool,
    pub requires_approval: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionType {
    Block,
    Alert,
    Quarantine,
    RateLimit,
    Investigate,
    NoAction,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionPriority {
    Low,
    Medium,
    High,
    Immediate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub factor_type: RiskFactorType,
    pub score_contribution: u8,
    pub description: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RiskFactorType {
    HighRiskApplication,
    UnknownApplication,
    HighRiskGeo,
    UnusualPort,
    HighDataVolume,
    LongDuration,
    EncryptedWithBadCert,
    KnownThreat,
    AnomalousBehavior,
    PolicyViolation,
    NoUserIdentity,
    UnmanagedDevice,
}

// ============================================================================
// BEHAVIORAL ANALYSIS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehavioralAnalysis {
    pub behavior_profile: BehaviorProfile,
    pub anomaly_score: f64,
    pub anomalies: Vec<BehaviorAnomaly>,
    pub baseline_deviation: f64,
    pub peer_comparison: Option<PeerComparison>,
    pub time_pattern: Option<TimePattern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorProfile {
    pub entity_type: EntityType,
    pub entity_id: String,
    pub profile_age_days: u32,
    pub typical_applications: Vec<String>,
    pub typical_destinations: Vec<String>,
    pub typical_ports: Vec<u16>,
    pub typical_data_volume_mb: f64,
    pub typical_session_duration_seconds: u32,
    pub active_hours: Vec<u8>,
    pub confidence_level: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EntityType {
    User,
    Device,
    IpAddress,
    Subnet,
    Application,
    Zone,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorAnomaly {
    pub anomaly_type: AnomalyType,
    pub severity: AnomalySeverity,
    pub expected_value: String,
    pub observed_value: String,
    pub deviation_factor: f64,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnomalyType {
    UnusualApplication,
    UnusualDestination,
    UnusualPort,
    UnusualVolume,
    UnusualDuration,
    UnusualTime,
    UnusualProtocol,
    RapidConnections,
    GeoAnomaly,
    ApplicationHopping,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnomalySeverity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerComparison {
    pub peer_group: String,
    pub peer_count: usize,
    pub percentile_data_volume: f64,
    pub percentile_session_count: f64,
    pub unique_behaviors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimePattern {
    pub hour_of_day: u8,
    pub day_of_week: u8,
    pub is_business_hours: bool,
    pub is_typical_time: bool,
    pub historical_activity: Vec<f64>,
}

// ============================================================================
// RELATED SESSIONS & ANNOTATIONS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedSession {
    pub session_id: String,
    pub relation_type: RelationType,
    pub relation_strength: f64,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RelationType {
    SameSource,
    SameDestination,
    SameUser,
    SameApplication,
    SameRule,
    Sequential,
    Correlated,
    ChildSession,
    ParentSession,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAnnotation {
    pub id: String,
    pub annotation_type: AnnotationType,
    pub content: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnnotationType {
    Note,
    Investigation,
    FalsePositive,
    TruePositive,
    Escalation,
    Resolution,
}

// ============================================================================
// SESSION ORACLE RESULT STRUCTURES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionOracleResult {
    pub query_id: String,
    pub executed_at: DateTime<Utc>,
    pub execution_time_ms: u64,
    pub sessions: Vec<SessionAnalysis>,
    pub total_sessions: usize,
    pub filtered_count: usize,
    pub policy_drifts: Vec<PolicyDrift>,
    pub summary: SessionSummary,
    pub analytics: SessionAnalytics,
    pub alerts: Vec<SessionAlert>,
    pub query_metadata: QueryMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub total_sessions: usize,
    pub active_sessions: usize,
    pub sessions_with_drift: usize,
    pub sessions_without_rule: usize,
    pub sessions_with_threats: usize,
    pub high_risk_sessions: usize,

    pub total_bytes: u64,
    pub total_packets: u64,
    pub average_duration_seconds: f64,

    pub top_applications: Vec<(String, usize, u64)>,
    pub top_rules: Vec<(String, usize, u64)>,
    pub top_source_ips: Vec<(String, usize, u64)>,
    pub top_destination_ips: Vec<(String, usize, u64)>,
    pub top_users: Vec<(String, usize, u64)>,
    pub top_source_zones: Vec<(String, usize)>,
    pub top_destination_zones: Vec<(String, usize)>,
    pub top_countries: Vec<(String, usize)>,

    pub protocol_distribution: HashMap<String, usize>,
    pub state_distribution: HashMap<String, usize>,
    pub application_category_distribution: HashMap<String, usize>,

    pub nat_usage: usize,
    pub qos_usage: usize,
    pub decrypted_sessions: usize,
    pub ssl_sessions: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAnalytics {
    pub time_series: Vec<TimeSeriesPoint>,
    pub bandwidth_trend: Vec<BandwidthPoint>,
    pub session_rate: f64,
    pub byte_rate: f64,
    pub packet_rate: f64,
    pub risk_distribution: RiskDistribution,
    pub geographic_distribution: Vec<GeoDistribution>,
    pub application_trends: Vec<ApplicationTrend>,
    pub anomaly_summary: AnomalySummary,
    pub flow_matrix: Option<FlowMatrix>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub timestamp: DateTime<Utc>,
    pub session_count: usize,
    pub bytes: u64,
    pub packets: u64,
    pub new_sessions: usize,
    pub closed_sessions: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandwidthPoint {
    pub timestamp: DateTime<Utc>,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub packets_in: u64,
    pub packets_out: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskDistribution {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub none: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoDistribution {
    pub country_code: String,
    pub country_name: String,
    pub session_count: usize,
    pub bytes: u64,
    pub inbound: usize,
    pub outbound: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationTrend {
    pub application: String,
    pub category: Option<String>,
    pub session_count: usize,
    pub bytes: u64,
    pub trend_direction: TrendDirection,
    pub change_percentage: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalySummary {
    pub total_anomalies: usize,
    pub anomaly_types: HashMap<String, usize>,
    pub affected_entities: usize,
    pub severity_breakdown: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowMatrix {
    pub zones: Vec<String>,
    pub flows: Vec<ZoneFlow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneFlow {
    pub source_zone: String,
    pub destination_zone: String,
    pub session_count: usize,
    pub bytes: u64,
    pub allowed: usize,
    pub denied: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAlert {
    pub alert_id: String,
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub title: String,
    pub description: String,
    pub affected_sessions: Vec<String>,
    pub triggered_at: DateTime<Utc>,
    pub auto_resolved: bool,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AlertType {
    PolicyDrift,
    ThreatDetected,
    AnomalyDetected,
    ThresholdExceeded,
    RuleNotMatched,
    HighRiskTraffic,
    UnusualActivity,
    ConfigurationIssue,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AlertSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryMetadata {
    pub query_type: QueryType,
    pub filters_applied: Vec<FilterInfo>,
    pub data_sources: Vec<String>,
    pub cache_hit: bool,
    pub partial_results: bool,
    pub truncated: bool,
    pub max_results_reached: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum QueryType {
    RealTime,
    Historical,
    Aggregated,
    Streaming,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterInfo {
    pub field: String,
    pub operator: String,
    pub value: String,
    pub matched_count: usize,
}

// ============================================================================
// SEARCH & FILTER STRUCTURES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSearchRequest {
    // Basic filters
    pub source_ip: Option<String>,
    pub destination_ip: Option<String>,
    pub source_port: Option<u16>,
    pub destination_port: Option<u16>,
    pub protocol: Option<String>,
    pub application: Option<String>,

    // Network context
    pub source_zone: Option<String>,
    pub destination_zone: Option<String>,
    pub device: Option<String>,
    pub device_group: Option<String>,
    pub virtual_router: Option<String>,

    // Security context
    pub rule_name: Option<String>,
    pub user: Option<String>,
    pub threat_only: bool,
    pub decrypted_only: bool,

    // State filters
    pub state: Option<SessionState>,
    pub active_only: bool,

    // Risk filters
    pub min_risk_score: Option<u8>,
    pub drift_only: bool,
    pub anomaly_only: bool,

    // Time range
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub max_age_seconds: Option<u64>,

    // Traffic filters
    pub min_bytes: Option<u64>,
    pub max_bytes: Option<u64>,
    pub min_duration_seconds: Option<u64>,

    // Pagination
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub sort_by: Option<SortField>,
    pub sort_order: Option<SortOrder>,

    // Advanced
    pub include_related: bool,
    pub include_analytics: bool,
    pub include_flow_matrix: bool,
    pub query: Option<String>, // Free-text search
    pub saved_filter_id: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SortField {
    StartTime,
    Bytes,
    Packets,
    Duration,
    RiskScore,
    Application,
    Rule,
    SourceIp,
    DestinationIp,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedFilter {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub filter: SessionSearchRequest,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub is_default: bool,
    pub is_shared: bool,
    pub tags: Vec<String>,
}

// ============================================================================
// REAL-TIME MONITORING
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMonitorConfig {
    pub monitor_id: String,
    pub name: String,
    pub filters: SessionSearchRequest,
    pub alert_rules: Vec<AlertRule>,
    pub notification_channels: Vec<String>,
    pub polling_interval_seconds: u32,
    pub retention_minutes: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub rule_id: String,
    pub name: String,
    pub condition: AlertCondition,
    pub threshold: f64,
    pub window_seconds: u32,
    pub severity: AlertSeverity,
    pub cooldown_seconds: u32,
    pub auto_resolve: bool,
    pub actions: Vec<AlertAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertCondition {
    SessionCountExceeds,
    BytesPerSecondExceeds,
    PacketsPerSecondExceeds,
    NewConnectionsExceeds,
    DriftCountExceeds,
    ThreatCountExceeds,
    AnomalyScoreExceeds,
    ErrorRateExceeds,
    LatencyExceeds,
    Custom { expression: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertAction {
    pub action_type: AlertActionType,
    pub config: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AlertActionType {
    Email,
    Slack,
    Webhook,
    Syslog,
    Snmp,
    PagerDuty,
    ServiceNow,
    RunScript,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub snapshot_id: String,
    pub taken_at: DateTime<Utc>,
    pub session_count: usize,
    pub sessions: Vec<SessionInfo>,
    pub summary: SessionSummary,
    pub reason: String,
    pub taken_by: String,
    pub retention_days: u32,
}

// ============================================================================
// SESSION ORACLE ANALYZER - CORE ENGINE
// ============================================================================

pub struct SessionOracleAnalyzer {
    historical_data: Arc<RwLock<HistoricalSessionData>>,
    threat_intel: Arc<RwLock<ThreatIntelligenceCache>>,
    behavior_engine: Arc<BehaviorAnalysisEngine>,
    config: SessionOracleConfig,
}

struct HistoricalSessionData {
    app_history: HashMap<String, Vec<String>>,
    user_profiles: HashMap<String, BehaviorProfile>,
    ip_reputation: HashMap<String, IpReputation>,
    session_baselines: HashMap<String, SessionBaseline>,
    recent_sessions: VecDeque<SessionInfo>,
    max_history_size: usize,
}

struct ThreatIntelligenceCache {
    malicious_ips: HashSet<String>,
    malicious_domains: HashSet<String>,
    ioc_database: HashMap<String, IocEntry>,
    last_updated: DateTime<Utc>,
    ttl_hours: u32,
}

struct IpReputation {
    ip: String,
    reputation_score: i8,
    categories: Vec<String>,
    first_seen: DateTime<Utc>,
    last_seen: DateTime<Utc>,
    is_known_bad: bool,
}

struct IocEntry {
    value: String,
    ioc_type: String,
    severity: ThreatSeverity,
    confidence: f64,
    source: String,
    expires_at: Option<DateTime<Utc>>,
}

struct SessionBaseline {
    entity_id: String,
    entity_type: EntityType,
    avg_sessions_per_hour: f64,
    avg_bytes_per_session: f64,
    avg_duration_seconds: f64,
    typical_ports: Vec<u16>,
    typical_applications: Vec<String>,
    typical_hours: Vec<u8>,
    last_updated: DateTime<Utc>,
}

struct BehaviorAnalysisEngine {
    model_version: String,
    anomaly_threshold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionOracleConfig {
    pub enable_threat_intel: bool,
    pub enable_behavioral_analysis: bool,
    pub enable_geo_enrichment: bool,
    pub drift_confidence_threshold: f64,
    pub anomaly_score_threshold: f64,
    pub max_related_sessions: usize,
    pub cache_ttl_seconds: u32,
    pub max_results: usize,
}

impl Default for SessionOracleConfig {
    fn default() -> Self {
        Self {
            enable_threat_intel: true,
            enable_behavioral_analysis: true,
            enable_geo_enrichment: true,
            drift_confidence_threshold: 0.7,
            anomaly_score_threshold: 0.75,
            max_related_sessions: 10,
            cache_ttl_seconds: 300,
            max_results: 10000,
        }
    }
}

impl SessionOracleAnalyzer {
    /// Create a new Session Oracle Analyzer instance
    pub fn new(config: SessionOracleConfig) -> Self {
        Self {
            historical_data: Arc::new(RwLock::new(HistoricalSessionData {
                app_history: HashMap::new(),
                user_profiles: HashMap::new(),
                ip_reputation: HashMap::new(),
                session_baselines: HashMap::new(),
                recent_sessions: VecDeque::new(),
                max_history_size: 100000,
            })),
            threat_intel: Arc::new(RwLock::new(ThreatIntelligenceCache {
                malicious_ips: HashSet::new(),
                malicious_domains: HashSet::new(),
                ioc_database: HashMap::new(),
                last_updated: Utc::now(),
                ttl_hours: 24,
            })),
            behavior_engine: Arc::new(BehaviorAnalysisEngine {
                model_version: "1.0.0".to_string(),
                anomaly_threshold: 0.75,
            }),
            config,
        }
    }

    /// Parse session XML response from Palo Alto firewall
    pub fn parse_sessions(xml: &str, device_serial: Option<&str>) -> Vec<SessionInfo> {
        let mut sessions = Vec::new();
        let mut current_entry: Option<HashMap<String, String>> = None;
        let mut session_id_counter = 0;

        for line in xml.lines() {
            let line = line.trim();

            if line.contains("<entry") {
                if let Some(entry) = current_entry.take() {
                    if let Some(session) = Self::build_session_from_entry(&entry, device_serial, session_id_counter) {
                        sessions.push(session);
                        session_id_counter += 1;
                    }
                }
                current_entry = Some(HashMap::new());
            } else if let Some(ref mut entry) = current_entry {
                // Parse all session fields
                Self::parse_session_fields(line, entry);
            }
        }

        // Handle last entry
        if let Some(entry) = current_entry {
            if let Some(session) = Self::build_session_from_entry(&entry, device_serial, session_id_counter) {
                sessions.push(session);
            }
        }

        sessions
    }

    fn parse_session_fields(line: &str, entry: &mut HashMap<String, String>) {
        let field_mappings = [
            ("src", "source_ip"),
            ("dst", "destination_ip"),
            ("src-port", "source_port"),
            ("dst-port", "destination_port"),
            ("proto", "protocol"),
            ("app", "application"),
            ("rule", "rule_name"),
            ("rule-id", "rule_uuid"),
            ("nat-src", "nat_source_ip"),
            ("nat-dst", "nat_destination_ip"),
            ("nat-sport", "nat_source_port"),
            ("nat-dport", "nat_destination_port"),
            ("timeout", "timeout"),
            ("start-time", "start_time"),
            ("bytes-sent", "bytes_sent"),
            ("bytes-received", "bytes_received"),
            ("packets-sent", "packets_sent"),
            ("packets-received", "packets_received"),
            ("state", "state"),
            ("vsys", "vsys"),
            ("src-zone", "source_zone"),
            ("dst-zone", "destination_zone"),
            ("user", "source_user"),
            ("category", "category"),
            ("ingress", "ingress_interface"),
            ("egress", "egress_interface"),
            ("app-category", "application_category"),
            ("app-subcategory", "application_subcategory"),
            ("app-tech", "application_technology"),
            ("app-risk", "application_risk"),
            ("security-profile", "security_profile_group"),
            ("url-category", "url_category"),
            ("ssl-decrypted", "decrypted"),
            ("ssl-version", "ssl_version"),
            ("ssl-cipher", "ssl_cipher"),
            ("threat-id", "threat_id"),
            ("threat-name", "threat_name"),
            ("threat-category", "threat_category"),
            ("nat-rule", "nat_rule_name"),
            ("qos-class", "qos_class"),
            ("dscp", "dscp_marking"),
            ("vr", "virtual_router"),
            ("device-group", "device_group"),
        ];

        for (xml_tag, field_name) in field_mappings.iter() {
            if let Some(value) = Self::extract_xml_value_simple(line, xml_tag) {
                entry.insert(field_name.to_string(), value);
            }
        }
    }

    fn extract_xml_value_simple(line: &str, tag: &str) -> Option<String> {
        let open_tag = format!("<{}>", tag);
        let close_tag = format!("</{}>", tag);

        if let Some(start) = line.find(&open_tag) {
            let value_start = start + open_tag.len();
            if let Some(end) = line[value_start..].find(&close_tag) {
                return Some(line[value_start..value_start + end].trim().to_string());
            }
        }
        None
    }

    fn build_session_from_entry(
        entry: &HashMap<String, String>,
        device_serial: Option<&str>,
        session_id: usize,
    ) -> Option<SessionInfo> {
        let source_ip = entry.get("source_ip")?.clone();
        let destination_ip = entry.get("destination_ip")?.clone();

        let source_port = entry.get("source_port")
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        let destination_port = entry.get("destination_port")
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);

        let protocol = entry.get("protocol").cloned().unwrap_or_else(|| "unknown".to_string());
        let application = entry.get("application").cloned().unwrap_or_else(|| "unknown".to_string());

        let ip_version = if source_ip.contains(':') { IpVersion::IPv6 } else { IpVersion::IPv4 };

        let start_time = entry.get("start_time").and_then(|s| {
            chrono::DateTime::parse_from_rfc3339(s)
                .or_else(|_| chrono::DateTime::parse_from_str(s, "%Y/%m/%d %H:%M:%S"))
                .ok()
                .map(|dt| dt.with_timezone(&Utc))
        });

        let state = entry.get("state")
            .map(|s| Self::parse_session_state(s))
            .unwrap_or(SessionState::Unknown);

        Some(SessionInfo {
            session_id: format!("session-{}", session_id),
            flow_id: None,
            correlation_id: None,
            source_ip,
            source_port,
            destination_ip,
            destination_port,
            protocol,
            ip_version,
            application: application.clone(),
            application_category: entry.get("application_category").cloned(),
            application_subcategory: entry.get("application_subcategory").cloned(),
            application_technology: entry.get("application_technology").cloned(),
            application_risk: entry.get("application_risk").and_then(|s| s.parse().ok()),
            application_characteristic: Vec::new(),
            rule_name: entry.get("rule_name").cloned(),
            rule_uuid: entry.get("rule_uuid").cloned(),
            rule_type: None,
            security_profile_group: entry.get("security_profile_group").cloned(),
            log_profile: None,
            nat_type: Self::determine_nat_type(entry),
            nat_rule_name: entry.get("nat_rule_name").cloned(),
            nat_source_ip: entry.get("nat_source_ip").cloned(),
            nat_source_port: entry.get("nat_source_port").and_then(|s| s.parse().ok()),
            nat_destination_ip: entry.get("nat_destination_ip").cloned(),
            nat_destination_port: entry.get("nat_destination_port").and_then(|s| s.parse().ok()),
            qos_class: entry.get("qos_class").cloned(),
            qos_priority: None,
            dscp_marking: entry.get("dscp_marking").and_then(|s| s.parse().ok()),
            egress_interface: entry.get("egress_interface").cloned(),
            start_time,
            last_activity: None,
            timeout: entry.get("timeout").and_then(|s| s.parse().ok()),
            age_seconds: None,
            idle_seconds: None,
            bytes_sent: entry.get("bytes_sent").and_then(|s| s.parse().ok()),
            bytes_received: entry.get("bytes_received").and_then(|s| s.parse().ok()),
            packets_sent: entry.get("packets_sent").and_then(|s| s.parse().ok()),
            packets_received: entry.get("packets_received").and_then(|s| s.parse().ok()),
            total_bytes: None,
            packet_rate: None,
            byte_rate: None,
            state,
            tcp_state: None,
            flags: SessionFlags::default(),
            virtual_router: entry.get("virtual_router").cloned(),
            vsys: entry.get("vsys").cloned(),
            source_zone: entry.get("source_zone").cloned(),
            destination_zone: entry.get("destination_zone").cloned(),
            ingress_interface: entry.get("ingress_interface").cloned(),
            egress_interface_name: entry.get("egress_interface").cloned(),
            source_user: entry.get("source_user").cloned(),
            source_user_domain: None,
            source_device: None,
            source_device_category: None,
            source_device_profile: None,
            hip_match: None,
            url_category: entry.get("url_category").cloned(),
            url: None,
            referer: None,
            content_type: None,
            file_name: None,
            file_type: None,
            decrypted: entry.get("decrypted").map(|s| s == "true" || s == "1").unwrap_or(false),
            ssl_version: entry.get("ssl_version").cloned(),
            ssl_cipher: entry.get("ssl_cipher").cloned(),
            ssl_cert_cn: None,
            ssl_cert_issuer: None,
            ssl_cert_status: None,
            threat_id: entry.get("threat_id").cloned(),
            threat_name: entry.get("threat_name").cloned(),
            threat_category: entry.get("threat_category").cloned(),
            threat_severity: None,
            threat_action: None,
            source_geo: None,
            destination_geo: None,
            device_serial: device_serial.map(|s| s.to_string()),
            device_hostname: None,
            device_group: entry.get("device_group").cloned(),
            tags: Vec::new(),
            custom_fields: HashMap::new(),
        })
    }

    fn parse_session_state(s: &str) -> SessionState {
        match s.to_lowercase().as_str() {
            "init" => SessionState::Init,
            "opening" => SessionState::Opening,
            "active" => SessionState::Active,
            "closing" => SessionState::Closing,
            "closed" => SessionState::Closed,
            "discarded" | "discard" => SessionState::Discarded,
            "aged" => SessionState::Aged,
            _ => SessionState::Unknown,
        }
    }

    fn determine_nat_type(entry: &HashMap<String, String>) -> Option<String> {
        let has_src_nat = entry.contains_key("nat_source_ip");
        let has_dst_nat = entry.contains_key("nat_destination_ip");

        match (has_src_nat, has_dst_nat) {
            (true, true) => Some("bidirectional".to_string()),
            (true, false) => Some("source".to_string()),
            (false, true) => Some("destination".to_string()),
            (false, false) => None,
        }
    }

    /// Predict which rule should match a session based on policy rules
    pub fn predict_rule(
        session: &SessionInfo,
        rules: &[Value],
        address_objects: &HashMap<String, Value>,
        address_groups: &HashMap<String, Value>,
        service_objects: &HashMap<String, Value>,
        service_groups: &HashMap<String, Value>,
    ) -> Option<PredictedRule> {
        let mut best_match: Option<(Value, f64, Vec<MatchedField>, i32)> = None;
        let mut alternative_rules: Vec<AlternativeRule> = Vec::new();

        for rule in rules {
            let rule_name = rule["name"].as_str()?.to_string();
            let rule_uuid = rule["uuid"].as_str().unwrap_or("unknown").to_string();
            let rule_pos = rule["position"].as_i64().unwrap_or(9999) as i32;

            // Skip disabled rules
            if rule["disabled"].as_bool().unwrap_or(false) {
                continue;
            }

            let (match_score, matched_fields) = Self::calculate_rule_match(
                session, rule, address_objects, address_groups, service_objects, service_groups
            );

            if match_score > 0.0 {
                let confidence = match_score / 11.0; // Normalize to 0-1

                // Track as alternative if not best match
                if let Some((_, best_score, _, _)) = &best_match {
                    if confidence < *best_score {
                        alternative_rules.push(AlternativeRule {
                            rule_name: rule_name.clone(),
                            rule_uuid: rule_uuid.clone(),
                            rule_position: rule_pos,
                            confidence,
                            blocked_by: best_match.as_ref().map(|(r, _, _, _)| {
                                r["name"].as_str().unwrap_or("unknown").to_string()
                            }),
                        });
                        continue;
                    }
                }

                // Update best match
                if best_match.as_ref().map(|(_, s, _, _)| confidence > *s).unwrap_or(true) {
                    best_match = Some((rule.clone(), confidence, matched_fields, rule_pos));
                }
            }
        }

        best_match.map(|(rule, confidence, matched_fields, rule_pos)| {
            let rule_name = rule["name"].as_str().unwrap_or("unknown").to_string();
            let rule_uuid = rule["uuid"].as_str().unwrap_or("unknown").to_string();

            let rule_type = rule["type"].as_str().map(|t| match t {
                "pre" => RuleType::PreRule,
                "post" => RuleType::PostRule,
                "local" => RuleType::LocalRule,
                _ => RuleType::LocalRule,
            }).unwrap_or(RuleType::LocalRule);

            let match_reason = Self::generate_match_reason(confidence, &matched_fields);

            // Keep only top 5 alternatives
            alternative_rules.truncate(5);

            PredictedRule {
                rule_name,
                rule_uuid,
                rule_position: rule_pos,
                rule_type,
                match_confidence: confidence,
                match_reason,
                matched_fields,
                alternative_rules,
            }
        })
    }

    fn calculate_rule_match(
        session: &SessionInfo,
        rule: &Value,
        address_objects: &HashMap<String, Value>,
        address_groups: &HashMap<String, Value>,
        service_objects: &HashMap<String, Value>,
        service_groups: &HashMap<String, Value>,
    ) -> (f64, Vec<MatchedField>) {
        let mut match_score = 0.0;
        let mut matched_fields = Vec::new();

        // Check source zones (weight: 1.0)
        if let Some(zones) = rule["source_zones"].as_array() {
            if let Some(ref src_zone) = session.source_zone {
                if zones.iter().any(|z| z.as_str() == Some(src_zone.as_str()) || z.as_str() == Some("any")) {
                    match_score += 1.0;
                    matched_fields.push(MatchedField {
                        field_name: "source_zone".to_string(),
                        field_value: src_zone.clone(),
                        match_type: if zones.iter().any(|z| z.as_str() == Some("any")) { MatchType::Any } else { MatchType::Exact },
                        weight: 1.0,
                    });
                }
            }
        }

        // Check destination zones (weight: 1.0)
        if let Some(zones) = rule["destination_zones"].as_array() {
            if let Some(ref dst_zone) = session.destination_zone {
                if zones.iter().any(|z| z.as_str() == Some(dst_zone.as_str()) || z.as_str() == Some("any")) {
                    match_score += 1.0;
                    matched_fields.push(MatchedField {
                        field_name: "destination_zone".to_string(),
                        field_value: dst_zone.clone(),
                        match_type: if zones.iter().any(|z| z.as_str() == Some("any")) { MatchType::Any } else { MatchType::Exact },
                        weight: 1.0,
                    });
                }
            }
        }

        // Check source addresses (weight: 2.0)
        if Self::matches_address(&session.source_ip, &rule["source_addresses"], address_objects, address_groups) {
            match_score += 2.0;
            matched_fields.push(MatchedField {
                field_name: "source_address".to_string(),
                field_value: session.source_ip.clone(),
                match_type: MatchType::Exact,
                weight: 2.0,
            });
        }

        // Check destination addresses (weight: 2.0)
        if Self::matches_address(&session.destination_ip, &rule["destination_addresses"], address_objects, address_groups) {
            match_score += 2.0;
            matched_fields.push(MatchedField {
                field_name: "destination_address".to_string(),
                field_value: session.destination_ip.clone(),
                match_type: MatchType::Exact,
                weight: 2.0,
            });
        }

        // Check services (weight: 2.0)
        if Self::matches_service(session.source_port, session.destination_port, &session.protocol, &rule["services"], service_objects, service_groups) {
            match_score += 2.0;
            matched_fields.push(MatchedField {
                field_name: "service".to_string(),
                field_value: format!("{}/{}", session.protocol, session.destination_port),
                match_type: MatchType::Exact,
                weight: 2.0,
            });
        }

        // Check applications (weight: 2.0)
        if let Some(apps) = rule["applications"].as_array() {
            if apps.iter().any(|a| {
                a.as_str().map(|s| s == session.application || s == "any").unwrap_or(false)
            }) {
                match_score += 2.0;
                matched_fields.push(MatchedField {
                    field_name: "application".to_string(),
                    field_value: session.application.clone(),
                    match_type: if apps.iter().any(|a| a.as_str() == Some("any")) { MatchType::Any } else { MatchType::Exact },
                    weight: 2.0,
                });
            }
        }

        // Check users (weight: 1.0)
        if let Some(users) = rule["source_users"].as_array() {
            if let Some(ref session_user) = session.source_user {
                if users.iter().any(|u| u.as_str() == Some(session_user.as_str()) || u.as_str() == Some("any")) {
                    match_score += 1.0;
                    matched_fields.push(MatchedField {
                        field_name: "source_user".to_string(),
                        field_value: session_user.clone(),
                        match_type: MatchType::Exact,
                        weight: 1.0,
                    });
                }
            }
        }

        (match_score, matched_fields)
    }

    fn generate_match_reason(confidence: f64, matched_fields: &[MatchedField]) -> String {
        let field_names: Vec<&str> = matched_fields.iter()
            .map(|f| f.field_name.as_str())
            .collect();

        if confidence >= 0.9 {
            format!("High confidence match on {} criteria: {}", matched_fields.len(), field_names.join(", "))
        } else if confidence >= 0.7 {
            format!("Moderate confidence match on: {}", field_names.join(", "))
        } else if confidence >= 0.5 {
            format!("Partial match on: {}. Additional criteria may not be met.", field_names.join(", "))
        } else {
            format!("Low confidence match - only {} matched", field_names.join(", "))
        }
    }

    fn matches_address(
        ip: &str,
        rule_addresses: &Value,
        address_objects: &HashMap<String, Value>,
        address_groups: &HashMap<String, Value>,
    ) -> bool {
        if let Some(addresses) = rule_addresses.as_array() {
            for addr in addresses {
                if let Some(addr_str) = addr.as_str() {
                    if addr_str == ip || addr_str == "any" {
                        return true;
                    }

                    // Check CIDR notation
                    if addr_str.contains('/') {
                        if Self::ip_in_cidr(ip, addr_str) {
                            return true;
                        }
                    }

                    // Check address objects
                    if let Some(addr_obj) = address_objects.get(addr_str) {
                        if Self::ip_in_address_object(ip, addr_obj) {
                            return true;
                        }
                    }

                    // Check address groups
                    if let Some(addr_group) = address_groups.get(addr_str) {
                        if Self::ip_in_address_group(ip, addr_group, address_objects, address_groups) {
                            return true;
                        }
                    }
                }
            }
        } else if let Some(addr_str) = rule_addresses.as_str() {
            if addr_str == ip || addr_str == "any" {
                return true;
            }
        }

        false
    }

    fn ip_in_cidr(ip: &str, cidr: &str) -> bool {
        // Simplified CIDR matching - production would use proper IP parsing
        if let Some((network, prefix_len)) = cidr.split_once('/') {
            if let Ok(prefix_bits) = prefix_len.parse::<u8>() {
                // For production, use a proper IP address library
                // This is a simplified check
                if let (Ok(ip_addr), Ok(net_addr)) = (
                    IpAddr::from_str(ip),
                    IpAddr::from_str(network)
                ) {
                    // Simplified: just check if prefix matches
                    return ip.starts_with(&network[..network.len().saturating_sub(2)]);
                }
            }
        }
        false
    }

    fn ip_in_address_object(ip: &str, addr_obj: &Value) -> bool {
        if let Some(ip_val) = addr_obj["ip_netmask"].as_str() {
            if ip_val.contains('/') {
                return Self::ip_in_cidr(ip, ip_val);
            }
            return ip_val == ip;
        }
        if let Some(ip_range) = addr_obj["ip_range"].as_str() {
            // Handle IP ranges like "192.168.1.1-192.168.1.100"
            if let Some((start, end)) = ip_range.split_once('-') {
                return Self::ip_in_range(ip, start.trim(), end.trim());
            }
        }
        false
    }

    fn ip_in_range(ip: &str, start: &str, end: &str) -> bool {
        // Simplified IP range check
        ip >= start && ip <= end
    }

    fn ip_in_address_group(
        ip: &str,
        addr_group: &Value,
        address_objects: &HashMap<String, Value>,
        address_groups: &HashMap<String, Value>,
    ) -> bool {
        if let Some(members) = addr_group["members"].as_array() {
            for member in members {
                if let Some(member_str) = member.as_str() {
                    if let Some(addr_obj) = address_objects.get(member_str) {
                        if Self::ip_in_address_object(ip, addr_obj) {
                            return true;
                        }
                    }
                    if let Some(nested_group) = address_groups.get(member_str) {
                        if Self::ip_in_address_group(ip, nested_group, address_objects, address_groups) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn matches_service(
        _src_port: u16,
        dst_port: u16,
        protocol: &str,
        rule_services: &Value,
        service_objects: &HashMap<String, Value>,
        service_groups: &HashMap<String, Value>,
    ) -> bool {
        if let Some(services) = rule_services.as_array() {
            for svc in services {
                if let Some(svc_str) = svc.as_str() {
                    if svc_str == "any" || svc_str == "application-default" {
                        return true;
                    }

                    if let Some(svc_obj) = service_objects.get(svc_str) {
                        if Self::port_in_service(dst_port, protocol, svc_obj) {
                            return true;
                        }
                    }

                    if let Some(svc_group) = service_groups.get(svc_str) {
                        if Self::port_in_service_group(dst_port, protocol, svc_group, service_objects, service_groups) {
                            return true;
                        }
                    }
                }
            }
        } else if let Some(svc_str) = rule_services.as_str() {
            if svc_str == "any" || svc_str == "application-default" {
                return true;
            }
        }

        false
    }

    fn port_in_service(port: u16, protocol: &str, svc_obj: &Value) -> bool {
        if let Some(proto) = svc_obj["protocol"].as_str() {
            if proto.to_lowercase() != protocol.to_lowercase() {
                return false;
            }
        }

        if let Some(dst_port) = svc_obj["destination_port"].as_str() {
            if dst_port == "any" || dst_port == port.to_string() {
                return true;
            }
            if let Some((start, end)) = Self::parse_port_range(dst_port) {
                return port >= start && port <= end;
            }
        }

        false
    }

    fn port_in_service_group(
        port: u16,
        protocol: &str,
        svc_group: &Value,
        service_objects: &HashMap<String, Value>,
        service_groups: &HashMap<String, Value>,
    ) -> bool {
        if let Some(members) = svc_group["members"].as_array() {
            for member in members {
                if let Some(member_str) = member.as_str() {
                    if let Some(svc_obj) = service_objects.get(member_str) {
                        if Self::port_in_service(port, protocol, svc_obj) {
                            return true;
                        }
                    }
                    if let Some(nested_group) = service_groups.get(member_str) {
                        if Self::port_in_service_group(port, protocol, nested_group, service_objects, service_groups) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn parse_port_range(range: &str) -> Option<(u16, u16)> {
        if let Some(dash_pos) = range.find('-') {
            let start = range[..dash_pos].parse::<u16>().ok()?;
            let end = range[dash_pos + 1..].parse::<u16>().ok()?;
            return Some((start, end));
        }
        None
    }

    /// Compare current rule with predicted rule
    pub fn compare_rules(
        session: &SessionInfo,
        predicted: &PredictedRule,
    ) -> RuleComparison {
        let current_rule = session.rule_name.clone();
        let current_rule_uuid = session.rule_uuid.clone();

        let matches = current_rule.as_ref()
            .map(|r| r == &predicted.rule_name)
            .unwrap_or(false);

        let (drift_detected, drift_type, drift_severity, drift_reason) = if matches {
            (false, None, DriftSeverity::None, None)
        } else if predicted.match_confidence >= 0.7 {
            let severity = if predicted.match_confidence >= 0.9 {
                DriftSeverity::High
            } else if predicted.match_confidence >= 0.8 {
                DriftSeverity::Medium
            } else {
                DriftSeverity::Low
            };

            let reason = format!(
                "Session matched rule '{}' but analysis predicts rule '{}' (confidence: {:.1}%)",
                current_rule.as_deref().unwrap_or("none"),
                predicted.rule_name,
                predicted.match_confidence * 100.0
            );

            (true, Some(DriftType::RuleMismatch), severity, Some(reason))
        } else {
            (false, None, DriftSeverity::None, None)
        };

        let recommendations = if drift_detected {
            vec![
                format!("Review rule '{}' for potential shadowing", predicted.rule_name),
                "Consider rule optimization to ensure intended policy enforcement".to_string(),
                "Verify application identification is correctly configured".to_string(),
            ]
        } else {
            Vec::new()
        };

        RuleComparison {
            current_rule,
            current_rule_uuid,
            current_rule_position: None, // Would need rule lookup
            predicted_rule: Some(predicted.clone()),
            matches,
            drift_detected,
            drift_type,
            drift_severity,
            drift_reason,
            recommendations,
        }
    }

    /// Detect policy drift based on App-ID behavior changes
    pub async fn detect_app_id_drift(
        &self,
        session: &SessionInfo,
    ) -> Option<PolicyDrift> {
        let historical_data = self.historical_data.read().await;
        let key = format!("{}:{}", session.source_ip, session.destination_ip);

        if let Some(historical_apps) = historical_data.app_history.get(&key) {
            if !historical_apps.contains(&session.application) && !historical_apps.is_empty() {
                let severity = if historical_apps.len() > 5 {
                    DriftSeverity::High
                } else if historical_apps.len() > 2 {
                    DriftSeverity::Medium
                } else {
                    DriftSeverity::Low
                };

                let description = format!(
                    "Application drift detected: IP pair {} historically used {:?} but now using {}",
                    key, historical_apps, session.application
                );

                let impact = format!(
                    "Traffic may be subject to different security policies. {} unique applications previously seen.",
                    historical_apps.len()
                );

                return Some(PolicyDrift {
                    id: uuid::Uuid::new_v4().to_string(),
                    session_id: session.session_id.clone(),
                    drift_type: DriftType::ApplicationReclassification,
                    severity,
                    application: session.application.clone(),
                    expected_value: historical_apps.first().cloned(),
                    detected_value: session.application.clone(),
                    description,
                    impact_assessment: impact,
                    remediation_steps: vec![
                        "Review application identification policies".to_string(),
                        "Verify App-ID signatures are up to date".to_string(),
                        "Consider creating application override if behavior is expected".to_string(),
                    ],
                    affected_rules: session.rule_name.iter().cloned().collect(),
                    timestamp: Utc::now(),
                    acknowledged: false,
                    acknowledged_by: None,
                    acknowledged_at: None,
                });
            }
        }

        None
    }

    /// Extract NAT details from session
    pub fn extract_nat_details(session: &SessionInfo) -> Option<NatDetails> {
        if session.nat_source_ip.is_none() && session.nat_destination_ip.is_none() {
            return None;
        }

        let nat_type = match (session.nat_source_ip.is_some(), session.nat_destination_ip.is_some()) {
            (true, true) => NatType::BiDirectional,
            (true, false) => NatType::SourceNat,
            (false, true) => NatType::DestinationNat,
            (false, false) => NatType::None,
        };

        let source_nat = session.nat_source_ip.as_ref().map(|translated_ip| NatTranslation {
            original_ip: session.source_ip.clone(),
            original_port: session.source_port,
            translated_ip: translated_ip.clone(),
            translated_port: session.nat_source_port.unwrap_or(session.source_port),
            translation_type: "dynamic".to_string(),
            pool_name: None,
        });

        let destination_nat = session.nat_destination_ip.as_ref().map(|translated_ip| NatTranslation {
            original_ip: session.destination_ip.clone(),
            original_port: session.destination_port,
            translated_ip: translated_ip.clone(),
            translated_port: session.nat_destination_port.unwrap_or(session.destination_port),
            translation_type: "static".to_string(),
            pool_name: None,
        });

        Some(NatDetails {
            nat_type,
            nat_rule_name: session.nat_rule_name.clone(),
            nat_policy_type: NatPolicyType::DynamicIpAndPort,
            source_nat,
            destination_nat,
            bidirectional: nat_type == NatType::BiDirectional,
            persistent: false,
            pool_utilization: None,
        })
    }

    /// Extract QoS details
    pub fn extract_qos_details(session: &SessionInfo) -> Option<QosDetails> {
        if session.qos_class.is_none() && session.dscp_marking.is_none() {
            return None;
        }

        Some(QosDetails {
            qos_enabled: session.qos_class.is_some(),
            class_name: session.qos_class.clone(),
            priority: QosPriority::default(),
            bandwidth_limit: None,
            bandwidth_guarantee: None,
            current_rate: None,
            packets_queued: None,
            packets_dropped: None,
            dscp_marking: session.dscp_marking,
            dscp_action: session.dscp_marking.map(|_| DscpAction::Set),
        })
    }

    /// Extract timeout information
    pub fn extract_timeout_info(session: &SessionInfo) -> Option<TimeoutInfo> {
        session.timeout.map(|timeout| {
            let timeout_type = if session.application != "unknown" {
                TimeoutType::Application
            } else {
                TimeoutType::Protocol
            };

            TimeoutInfo {
                timeout_type,
                configured_timeout: timeout,
                current_timeout: timeout,
                remaining_seconds: timeout,
                extended: false,
                extension_reason: None,
                protocol_defaults: ProtocolTimeouts::default(),
            }
        })
    }

    /// Calculate risk score for a session
    pub fn calculate_risk_score(session: &SessionInfo, threat_assessment: Option<&ThreatAssessment>) -> (u8, Vec<RiskFactor>) {
        let mut score: u8 = 0;
        let mut factors = Vec::new();

        // High-risk application
        if let Some(risk) = session.application_risk {
            if risk >= 4 {
                score = score.saturating_add(20);
                factors.push(RiskFactor {
                    factor_type: RiskFactorType::HighRiskApplication,
                    score_contribution: 20,
                    description: format!("Application '{}' has risk level {}", session.application, risk),
                    evidence: vec![session.application.clone()],
                });
            }
        }

        // Unknown application
        if session.application == "unknown" || session.application == "incomplete" {
            score = score.saturating_add(15);
            factors.push(RiskFactor {
                factor_type: RiskFactorType::UnknownApplication,
                score_contribution: 15,
                description: "Application could not be identified".to_string(),
                evidence: vec![session.application.clone()],
            });
        }

        // No user identity
        if session.source_user.is_none() {
            score = score.saturating_add(10);
            factors.push(RiskFactor {
                factor_type: RiskFactorType::NoUserIdentity,
                score_contribution: 10,
                description: "Session has no associated user identity".to_string(),
                evidence: Vec::new(),
            });
        }

        // High data volume (> 1GB)
        let total_bytes = session.bytes_sent.unwrap_or(0) + session.bytes_received.unwrap_or(0);
        if total_bytes > 1_073_741_824 {
            score = score.saturating_add(15);
            factors.push(RiskFactor {
                factor_type: RiskFactorType::HighDataVolume,
                score_contribution: 15,
                description: format!("High data volume: {} bytes transferred", total_bytes),
                evidence: vec![format!("{} bytes", total_bytes)],
            });
        }

        // SSL with issues
        if session.decrypted {
            if let Some(CertificateStatus::SelfSigned | CertificateStatus::Expired | CertificateStatus::UntrustedCA) = session.ssl_cert_status {
                score = score.saturating_add(25);
                factors.push(RiskFactor {
                    factor_type: RiskFactorType::EncryptedWithBadCert,
                    score_contribution: 25,
                    description: "SSL certificate has trust issues".to_string(),
                    evidence: vec![format!("{:?}", session.ssl_cert_status)],
                });
            }
        }

        // Threat detected
        if let Some(ta) = threat_assessment {
            if ta.threat_score > 0 {
                score = score.saturating_add(ta.threat_score.min(40));
                factors.push(RiskFactor {
                    factor_type: RiskFactorType::KnownThreat,
                    score_contribution: ta.threat_score.min(40),
                    description: format!("Threat detected with score {}", ta.threat_score),
                    evidence: ta.indicators.iter().map(|i| i.indicator_value.clone()).collect(),
                });
            }
        }

        // No rule match
        if session.rule_name.is_none() {
            score = score.saturating_add(20);
            factors.push(RiskFactor {
                factor_type: RiskFactorType::PolicyViolation,
                score_contribution: 20,
                description: "Session not matched by any security rule".to_string(),
                evidence: Vec::new(),
            });
        }

        // Unusual port (outside common ranges)
        let common_ports = [80, 443, 22, 21, 25, 53, 110, 143, 993, 995, 3389, 8080, 8443];
        if !common_ports.contains(&session.destination_port) && session.destination_port > 1024 {
            score = score.saturating_add(5);
            factors.push(RiskFactor {
                factor_type: RiskFactorType::UnusualPort,
                score_contribution: 5,
                description: format!("Unusual destination port: {}", session.destination_port),
                evidence: vec![session.destination_port.to_string()],
            });
        }

        (score.min(100), factors)
    }

    /// Generate comprehensive summary statistics
    pub fn generate_summary(analyses: &[SessionAnalysis]) -> SessionSummary {
        let total_sessions = analyses.len();
        let active_sessions = analyses.iter()
            .filter(|a| a.session.state == SessionState::Active)
            .count();
        let sessions_with_drift = analyses.iter()
            .filter(|a| a.rule_comparison.as_ref().map(|r| r.drift_detected).unwrap_or(false))
            .count();
        let sessions_without_rule = analyses.iter()
            .filter(|a| a.session.rule_name.is_none())
            .count();
        let sessions_with_threats = analyses.iter()
            .filter(|a| a.threat_assessment.as_ref().map(|t| t.threat_score > 0).unwrap_or(false))
            .count();
        let high_risk_sessions = analyses.iter()
            .filter(|a| a.risk_score >= 70)
            .count();

        let mut total_bytes: u64 = 0;
        let mut total_packets: u64 = 0;
        let mut total_duration: u64 = 0;
        let mut duration_count: usize = 0;

        let mut app_stats: HashMap<String, (usize, u64)> = HashMap::new();
        let mut rule_stats: HashMap<String, (usize, u64)> = HashMap::new();
        let mut src_ip_stats: HashMap<String, (usize, u64)> = HashMap::new();
        let mut dst_ip_stats: HashMap<String, (usize, u64)> = HashMap::new();
        let mut user_stats: HashMap<String, (usize, u64)> = HashMap::new();
        let mut src_zone_stats: HashMap<String, usize> = HashMap::new();
        let mut dst_zone_stats: HashMap<String, usize> = HashMap::new();
        let mut country_stats: HashMap<String, usize> = HashMap::new();
        let mut protocol_dist: HashMap<String, usize> = HashMap::new();
        let mut state_dist: HashMap<String, usize> = HashMap::new();
        let mut app_category_dist: HashMap<String, usize> = HashMap::new();

        let mut nat_count = 0;
        let mut qos_count = 0;
        let mut decrypted_count = 0;
        let mut ssl_count = 0;

        for analysis in analyses {
            let session = &analysis.session;
            let bytes = session.bytes_sent.unwrap_or(0) + session.bytes_received.unwrap_or(0);
            let packets = session.packets_sent.unwrap_or(0) + session.packets_received.unwrap_or(0);

            total_bytes += bytes;
            total_packets += packets;

            if let Some(age) = session.age_seconds {
                total_duration += age;
                duration_count += 1;
            }

            // Application stats
            let app_entry = app_stats.entry(session.application.clone()).or_insert((0, 0));
            app_entry.0 += 1;
            app_entry.1 += bytes;

            // Rule stats
            if let Some(ref rule) = session.rule_name {
                let rule_entry = rule_stats.entry(rule.clone()).or_insert((0, 0));
                rule_entry.0 += 1;
                rule_entry.1 += bytes;
            }

            // Source IP stats
            let src_entry = src_ip_stats.entry(session.source_ip.clone()).or_insert((0, 0));
            src_entry.0 += 1;
            src_entry.1 += bytes;

            // Destination IP stats
            let dst_entry = dst_ip_stats.entry(session.destination_ip.clone()).or_insert((0, 0));
            dst_entry.0 += 1;
            dst_entry.1 += bytes;

            // User stats
            if let Some(ref user) = session.source_user {
                let user_entry = user_stats.entry(user.clone()).or_insert((0, 0));
                user_entry.0 += 1;
                user_entry.1 += bytes;
            }

            // Zone stats
            if let Some(ref zone) = session.source_zone {
                *src_zone_stats.entry(zone.clone()).or_insert(0) += 1;
            }
            if let Some(ref zone) = session.destination_zone {
                *dst_zone_stats.entry(zone.clone()).or_insert(0) += 1;
            }

            // Country stats
            if let Some(ref geo) = session.destination_geo {
                *country_stats.entry(geo.country_code.clone()).or_insert(0) += 1;
            }

            // Distribution stats
            *protocol_dist.entry(session.protocol.clone()).or_insert(0) += 1;
            *state_dist.entry(format!("{:?}", session.state)).or_insert(0) += 1;
            if let Some(ref cat) = session.application_category {
                *app_category_dist.entry(cat.clone()).or_insert(0) += 1;
            }

            // Feature counts
            if analysis.nat_details.is_some() {
                nat_count += 1;
            }
            if analysis.qos_details.is_some() {
                qos_count += 1;
            }
            if session.decrypted {
                decrypted_count += 1;
            }
            if session.ssl_version.is_some() {
                ssl_count += 1;
            }
        }

        // Sort and take top entries
        let mut top_apps: Vec<_> = app_stats.into_iter().collect();
        top_apps.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        let top_applications: Vec<(String, usize, u64)> = top_apps.into_iter()
            .take(10)
            .map(|(k, v)| (k, v.0, v.1))
            .collect();

        let mut top_rules_vec: Vec<_> = rule_stats.into_iter().collect();
        top_rules_vec.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        let top_rules: Vec<(String, usize, u64)> = top_rules_vec.into_iter()
            .take(10)
            .map(|(k, v)| (k, v.0, v.1))
            .collect();

        let mut top_src_vec: Vec<_> = src_ip_stats.into_iter().collect();
        top_src_vec.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        let top_source_ips: Vec<(String, usize, u64)> = top_src_vec.into_iter()
            .take(10)
            .map(|(k, v)| (k, v.0, v.1))
            .collect();

        let mut top_dst_vec: Vec<_> = dst_ip_stats.into_iter().collect();
        top_dst_vec.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        let top_destination_ips: Vec<(String, usize, u64)> = top_dst_vec.into_iter()
            .take(10)
            .map(|(k, v)| (k, v.0, v.1))
            .collect();

        let mut top_users_vec: Vec<_> = user_stats.into_iter().collect();
        top_users_vec.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        let top_users: Vec<(String, usize, u64)> = top_users_vec.into_iter()
            .take(10)
            .map(|(k, v)| (k, v.0, v.1))
            .collect();

        let mut src_zones_vec: Vec<_> = src_zone_stats.into_iter().collect();
        src_zones_vec.sort_by(|a, b| b.1.cmp(&a.1));
        let top_source_zones: Vec<(String, usize)> = src_zones_vec.into_iter().take(10).collect();

        let mut dst_zones_vec: Vec<_> = dst_zone_stats.into_iter().collect();
        dst_zones_vec.sort_by(|a, b| b.1.cmp(&a.1));
        let top_destination_zones: Vec<(String, usize)> = dst_zones_vec.into_iter().take(10).collect();

        let mut countries_vec: Vec<_> = country_stats.into_iter().collect();
        countries_vec.sort_by(|a, b| b.1.cmp(&a.1));
        let top_countries: Vec<(String, usize)> = countries_vec.into_iter().take(10).collect();

        let avg_duration = if duration_count > 0 {
            total_duration as f64 / duration_count as f64
        } else {
            0.0
        };

        SessionSummary {
            total_sessions,
            active_sessions,
            sessions_with_drift,
            sessions_without_rule,
            sessions_with_threats,
            high_risk_sessions,
            total_bytes,
            total_packets,
            average_duration_seconds: avg_duration,
            top_applications,
            top_rules,
            top_source_ips,
            top_destination_ips,
            top_users,
            top_source_zones,
            top_destination_zones,
            top_countries,
            protocol_distribution: protocol_dist,
            state_distribution: state_dist,
            application_category_distribution: app_category_dist,
            nat_usage: nat_count,
            qos_usage: qos_count,
            decrypted_sessions: decrypted_count,
            ssl_sessions: ssl_count,
        }
    }

    /// Generate analytics from session data
    pub fn generate_analytics(analyses: &[SessionAnalysis]) -> SessionAnalytics {
        let mut risk_distribution = RiskDistribution {
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
            none: 0,
        };

        let mut geo_stats: HashMap<String, GeoDistribution> = HashMap::new();
        let mut anomaly_types: HashMap<String, usize> = HashMap::new();
        let mut affected_entities: HashSet<String> = HashSet::new();
        let mut severity_breakdown: HashMap<String, usize> = HashMap::new();

        for analysis in analyses {
            // Risk distribution
            match analysis.risk_score {
                0..=20 => risk_distribution.none += 1,
                21..=40 => risk_distribution.low += 1,
                41..=60 => risk_distribution.medium += 1,
                61..=80 => risk_distribution.high += 1,
                _ => risk_distribution.critical += 1,
            }

            // Geographic distribution
            if let Some(ref geo) = analysis.session.destination_geo {
                let entry = geo_stats.entry(geo.country_code.clone()).or_insert(GeoDistribution {
                    country_code: geo.country_code.clone(),
                    country_name: geo.country_name.clone(),
                    session_count: 0,
                    bytes: 0,
                    inbound: 0,
                    outbound: 0,
                });
                entry.session_count += 1;
                entry.bytes += analysis.session.bytes_sent.unwrap_or(0) + analysis.session.bytes_received.unwrap_or(0);
                entry.outbound += 1;
            }

            // Anomaly summary
            if let Some(ref behavioral) = analysis.behavioral_analysis {
                for anomaly in &behavioral.anomalies {
                    *anomaly_types.entry(format!("{:?}", anomaly.anomaly_type)).or_insert(0) += 1;
                    *severity_breakdown.entry(format!("{:?}", anomaly.severity)).or_insert(0) += 1;
                }
                affected_entities.insert(analysis.session.source_ip.clone());
            }
        }

        let geographic_distribution: Vec<GeoDistribution> = geo_stats.into_values().collect();

        SessionAnalytics {
            time_series: Vec::new(), // Would be populated from time-bucketed data
            bandwidth_trend: Vec::new(),
            session_rate: analyses.len() as f64 / 60.0, // Assumes 1-minute sample
            byte_rate: analyses.iter()
                .map(|a| a.session.bytes_sent.unwrap_or(0) + a.session.bytes_received.unwrap_or(0))
                .sum::<u64>() as f64 / 60.0,
            packet_rate: analyses.iter()
                .map(|a| a.session.packets_sent.unwrap_or(0) + a.session.packets_received.unwrap_or(0))
                .sum::<u64>() as f64 / 60.0,
            risk_distribution,
            geographic_distribution,
            application_trends: Vec::new(),
            anomaly_summary: AnomalySummary {
                total_anomalies: anomaly_types.values().sum(),
                anomaly_types,
                affected_entities: affected_entities.len(),
                severity_breakdown,
            },
            flow_matrix: None,
        }
    }

    /// Generate flow matrix for zone-to-zone traffic visualization
    pub fn generate_flow_matrix(analyses: &[SessionAnalysis]) -> FlowMatrix {
        let mut zones: HashSet<String> = HashSet::new();
        let mut flows: HashMap<(String, String), ZoneFlow> = HashMap::new();

        for analysis in analyses {
            let src_zone = analysis.session.source_zone.clone().unwrap_or_else(|| "unknown".to_string());
            let dst_zone = analysis.session.destination_zone.clone().unwrap_or_else(|| "unknown".to_string());

            zones.insert(src_zone.clone());
            zones.insert(dst_zone.clone());

            let key = (src_zone.clone(), dst_zone.clone());
            let flow = flows.entry(key).or_insert(ZoneFlow {
                source_zone: src_zone,
                destination_zone: dst_zone,
                session_count: 0,
                bytes: 0,
                allowed: 0,
                denied: 0,
            });

            flow.session_count += 1;
            flow.bytes += analysis.session.bytes_sent.unwrap_or(0) + analysis.session.bytes_received.unwrap_or(0);

            // Determine allowed vs denied based on session state
            match analysis.session.state {
                SessionState::Active | SessionState::Closing | SessionState::Closed => {
                    flow.allowed += 1;
                }
                SessionState::Discarded => {
                    flow.denied += 1;
                }
                _ => {
                    flow.allowed += 1; // Default to allowed
                }
            }
        }

        FlowMatrix {
            zones: zones.into_iter().collect(),
            flows: flows.into_values().collect(),
        }
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_state_parsing() {
        assert_eq!(SessionOracleAnalyzer::parse_session_state("active"), SessionState::Active);
        assert_eq!(SessionOracleAnalyzer::parse_session_state("ACTIVE"), SessionState::Active);
        assert_eq!(SessionOracleAnalyzer::parse_session_state("closing"), SessionState::Closing);
        assert_eq!(SessionOracleAnalyzer::parse_session_state("unknown_state"), SessionState::Unknown);
    }

    #[test]
    fn test_risk_score_calculation() {
        let session = SessionInfo {
            session_id: "test-1".to_string(),
            source_ip: "192.168.1.1".to_string(),
            source_port: 12345,
            destination_ip: "10.0.0.1".to_string(),
            destination_port: 443,
            protocol: "tcp".to_string(),
            application: "ssl".to_string(),
            application_risk: Some(3),
            rule_name: Some("allow-ssl".to_string()),
            source_user: Some("user@domain.com".to_string()),
            bytes_sent: Some(1000),
            bytes_received: Some(2000),
            state: SessionState::Active,
            ip_version: IpVersion::IPv4,
            ..Default::default()
        };

        let (score, factors) = SessionOracleAnalyzer::calculate_risk_score(&session, None);
        assert!(score < 50, "Expected low risk score for normal session");
        assert!(!factors.is_empty() || score == 0);
    }

    #[test]
    fn test_nat_details_extraction() {
        let mut session = SessionInfo::default();
        session.nat_source_ip = Some("203.0.113.1".to_string());
        session.nat_source_port = Some(45678);
        session.source_ip = "192.168.1.1".to_string();
        session.source_port = 12345;

        let nat_details = SessionOracleAnalyzer::extract_nat_details(&session);
        assert!(nat_details.is_some());
        let nat = nat_details.unwrap();
        assert_eq!(nat.nat_type, NatType::SourceNat);
        assert!(nat.source_nat.is_some());
        assert!(nat.destination_nat.is_none());
    }

    #[test]
    fn test_summary_generation() {
        let analyses = vec![
            SessionAnalysis {
                session: SessionInfo {
                    session_id: "s1".to_string(),
                    application: "ssl".to_string(),
                    bytes_sent: Some(1000),
                    bytes_received: Some(2000),
                    state: SessionState::Active,
                    ..Default::default()
                },
                rule_comparison: None,
                policy_drift: None,
                nat_details: None,
                qos_details: None,
                timeout_info: None,
                threat_assessment: None,
                behavioral_analysis: None,
                related_sessions: Vec::new(),
                annotations: Vec::new(),
                risk_score: 10,
                risk_factors: Vec::new(),
            },
        ];

        let summary = SessionOracleAnalyzer::generate_summary(&analyses);
        assert_eq!(summary.total_sessions, 1);
        assert_eq!(summary.active_sessions, 1);
        assert_eq!(summary.total_bytes, 3000);
    }
}

// Default implementation for SessionInfo
impl Default for SessionInfo {
    fn default() -> Self {
        Self {
            session_id: String::new(),
            flow_id: None,
            correlation_id: None,
            source_ip: String::new(),
            source_port: 0,
            destination_ip: String::new(),
            destination_port: 0,
            protocol: String::new(),
            ip_version: IpVersion::IPv4,
            application: "unknown".to_string(),
            application_category: None,
            application_subcategory: None,
            application_technology: None,
            application_risk: None,
            application_characteristic: Vec::new(),
            rule_name: None,
            rule_uuid: None,
            rule_type: None,
            security_profile_group: None,
            log_profile: None,
            nat_type: None,
            nat_rule_name: None,
            nat_source_ip: None,
            nat_source_port: None,
            nat_destination_ip: None,
            nat_destination_port: None,
            qos_class: None,
            qos_priority: None,
            dscp_marking: None,
            egress_interface: None,
            start_time: None,
            last_activity: None,
            timeout: None,
            age_seconds: None,
            idle_seconds: None,
            bytes_sent: None,
            bytes_received: None,
            packets_sent: None,
            packets_received: None,
            total_bytes: None,
            packet_rate: None,
            byte_rate: None,
            state: SessionState::Unknown,
            tcp_state: None,
            flags: SessionFlags::default(),
            virtual_router: None,
            vsys: None,
            source_zone: None,
            destination_zone: None,
            ingress_interface: None,
            egress_interface_name: None,
            source_user: None,
            source_user_domain: None,
            source_device: None,
            source_device_category: None,
            source_device_profile: None,
            hip_match: None,
            url_category: None,
            url: None,
            referer: None,
            content_type: None,
            file_name: None,
            file_type: None,
            decrypted: false,
            ssl_version: None,
            ssl_cipher: None,
            ssl_cert_cn: None,
            ssl_cert_issuer: None,
            ssl_cert_status: None,
            threat_id: None,
            threat_name: None,
            threat_category: None,
            threat_severity: None,
            threat_action: None,
            source_geo: None,
            destination_geo: None,
            device_serial: None,
            device_hostname: None,
            device_group: None,
            tags: Vec::new(),
            custom_fields: HashMap::new(),
        }
    }
}