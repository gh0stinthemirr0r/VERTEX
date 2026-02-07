// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Models - Data Structures for Tech Support File Analysis
// ═══════════════════════════════════════════════════════════════════════════════

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─────────────────────────────────────────────────────────────────────────────
// Core Types (defined locally for PA-TACENG)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthGrade {
    A,
    B,
    C,
    D,
    F,
}

impl HealthGrade {
    pub fn from_score(score: u8) -> Self {
        match score {
            90..=100 => HealthGrade::A,
            80..=89 => HealthGrade::B,
            70..=79 => HealthGrade::C,
            60..=69 => HealthGrade::D,
            _ => HealthGrade::F,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MetricStatus {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

// ─────────────────────────────────────────────────────────────────────────────
// Input Types
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TechSupportInput {
    /// Path to a .tgz tech support file
    TgzFile(String),
    /// Path to an extracted tech support directory
    Directory(String),
}

impl TechSupportInput {
    pub fn path(&self) -> &str {
        match self {
            Self::TgzFile(p) | Self::Directory(p) => p,
        }
    }

    pub fn is_tgz(&self) -> bool {
        matches!(self, Self::TgzFile(_))
    }
}

/// Wrapper that tracks whether the input should be deleted after analysis
#[derive(Debug, Clone)]
pub struct TechSupportInputWithCleanup {
    pub input: TechSupportInput,
    /// If true, delete the source file after analysis completes
    pub cleanup_source: bool,
    /// If true, delete the extracted directory after analysis completes
    pub cleanup_extracted: bool,
}

impl TechSupportInputWithCleanup {
    /// Create input for uploaded file (will be cleaned up)
    pub fn uploaded(path: String) -> Self {
        Self {
            input: TechSupportInput::TgzFile(path),
            cleanup_source: true,
            cleanup_extracted: true,
        }
    }

    /// Create input for server-side path (will NOT be cleaned up)
    pub fn from_path(input: TechSupportInput) -> Self {
        Self {
            input,
            cleanup_source: false,
            cleanup_extracted: true, // Still cleanup extracted files
        }
    }

    pub fn path(&self) -> &str {
        self.input.path()
    }

    pub fn is_tgz(&self) -> bool {
        self.input.is_tgz()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tech Support File Metadata
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSupportFile {
    pub id: String,
    pub filename: String,
    pub file_path: String,
    pub extracted_path: Option<String>,
    pub file_size_bytes: u64,
    pub extracted_size_bytes: u64,
    pub file_count: usize,
    pub capture_timestamp: Option<DateTime<Utc>>,
    pub firewall_info: Option<FirewallInfo>,
    pub extraction_status: ExtractionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallInfo {
    pub hostname: String,
    pub serial: String,
    pub model: String,
    pub sw_version: String,
    pub app_version: Option<String>,
    pub threat_version: Option<String>,
    pub wildfire_version: Option<String>,
    pub url_filtering_version: Option<String>,
    pub uptime: String,
    pub system_mode: String,
    pub multi_vsys: bool,
    pub ha_enabled: bool,
    pub ha_state: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionStatus {
    Pending,
    Extracting,
    Scanning,
    Completed,
    Failed,
}

// ─────────────────────────────────────────────────────────────────────────────
// Analysis Categories
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisCategory {
    // Configuration Analysis
    SystemConfiguration,
    SecurityPolicies,
    NatPolicies,
    ZoneConfiguration,
    InterfaceConfiguration,
    RoutingConfiguration,

    // Security Analysis
    ThreatPrevention,
    UrlFiltering,
    WildfireStatus,
    SslDecryption,
    Certificates,

    // Performance Analysis
    ResourceUtilization,
    SessionStatistics,
    PacketBuffers,
    DataplaneHealth,
    PerformanceMonitoring,

    // Log Analysis
    SystemLogs,
    ControlPlaneLogs,
    DataPlaneLogs,
    AuditLogs,

    // HA Analysis
    HaConfiguration,
    HaSynchronization,
    HaStatus,

    // VPN Analysis
    GlobalProtect,
    IpsecVpn,
    IkeGateways,

    // Identity Analysis
    UserIdMapping,
    AuthenticationServers,

    // Content Updates
    ContentVersions,
    LicenseStatus,
}

impl AnalysisCategory {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::SystemConfiguration => "System Configuration",
            Self::SecurityPolicies => "Security Policies",
            Self::NatPolicies => "NAT Policies",
            Self::ZoneConfiguration => "Zone Configuration",
            Self::InterfaceConfiguration => "Interface Configuration",
            Self::RoutingConfiguration => "Routing Configuration",
            Self::ThreatPrevention => "Threat Prevention",
            Self::UrlFiltering => "URL Filtering",
            Self::WildfireStatus => "WildFire Status",
            Self::SslDecryption => "SSL Decryption",
            Self::Certificates => "Certificates",
            Self::ResourceUtilization => "Resource Utilization",
            Self::SessionStatistics => "Session Statistics",
            Self::PacketBuffers => "Packet Buffers",
            Self::DataplaneHealth => "Dataplane Health",
            Self::PerformanceMonitoring => "Performance Monitoring",
            Self::SystemLogs => "System Logs",
            Self::ControlPlaneLogs => "Control Plane Logs",
            Self::DataPlaneLogs => "Data Plane Logs",
            Self::AuditLogs => "Audit Logs",
            Self::HaConfiguration => "HA Configuration",
            Self::HaSynchronization => "HA Synchronization",
            Self::HaStatus => "HA Status",
            Self::GlobalProtect => "GlobalProtect",
            Self::IpsecVpn => "IPSec VPN",
            Self::IkeGateways => "IKE Gateways",
            Self::UserIdMapping => "User-ID Mapping",
            Self::AuthenticationServers => "Authentication Servers",
            Self::ContentVersions => "Content Versions",
            Self::LicenseStatus => "License Status",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::SystemConfiguration => "settings",
            Self::SecurityPolicies => "shield",
            Self::NatPolicies => "shuffle",
            Self::ZoneConfiguration => "layers",
            Self::InterfaceConfiguration => "network",
            Self::RoutingConfiguration => "git-branch",
            Self::ThreatPrevention => "alert-triangle",
            Self::UrlFiltering => "link",
            Self::WildfireStatus => "flame",
            Self::SslDecryption => "lock",
            Self::Certificates => "file-check",
            Self::ResourceUtilization => "activity",
            Self::SessionStatistics => "bar-chart-2",
            Self::PacketBuffers => "database",
            Self::DataplaneHealth => "cpu",
            Self::PerformanceMonitoring => "trending-up",
            Self::SystemLogs => "file-text",
            Self::ControlPlaneLogs => "terminal",
            Self::DataPlaneLogs => "hard-drive",
            Self::AuditLogs => "clipboard-list",
            Self::HaConfiguration => "copy",
            Self::HaSynchronization => "refresh-cw",
            Self::HaStatus => "check-circle",
            Self::GlobalProtect => "globe",
            Self::IpsecVpn => "key",
            Self::IkeGateways => "unlock",
            Self::UserIdMapping => "user",
            Self::AuthenticationServers => "users",
            Self::ContentVersions => "download",
            Self::LicenseStatus => "award",
        }
    }

    pub fn all() -> Vec<Self> {
        vec![
            Self::SystemConfiguration,
            Self::SecurityPolicies,
            Self::NatPolicies,
            Self::ZoneConfiguration,
            Self::InterfaceConfiguration,
            Self::RoutingConfiguration,
            Self::ThreatPrevention,
            Self::UrlFiltering,
            Self::WildfireStatus,
            Self::SslDecryption,
            Self::Certificates,
            Self::ResourceUtilization,
            Self::SessionStatistics,
            Self::PacketBuffers,
            Self::DataplaneHealth,
            Self::PerformanceMonitoring,
            Self::SystemLogs,
            Self::ControlPlaneLogs,
            Self::DataPlaneLogs,
            Self::AuditLogs,
            Self::HaConfiguration,
            Self::HaSynchronization,
            Self::HaStatus,
            Self::GlobalProtect,
            Self::IpsecVpn,
            Self::IkeGateways,
            Self::UserIdMapping,
            Self::AuthenticationServers,
            Self::ContentVersions,
            Self::LicenseStatus,
        ]
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Analysis Status
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisStatus {
    Pending,
    Extracting,
    Parsing,
    Analyzing,
    Scoring,
    Completed,
    Failed,
}

impl AnalysisStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Category Analysis Result
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryAnalysis {
    pub category: AnalysisCategory,
    pub status: AnalysisStatus,
    pub files_analyzed: Vec<String>,
    pub findings: Vec<TechFinding>,
    pub metrics: Vec<AnalysisMetric>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetric {
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub status: MetricStatus,
    pub threshold_warning: Option<f64>,
    pub threshold_critical: Option<f64>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Findings
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechFinding {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub category: AnalysisCategory,
    pub severity: Severity,
    pub finding_type: FindingType,
    pub title: String,
    pub description: String,
    pub evidence: Option<String>,
    pub source_file: Option<String>,
    pub recommendation: Option<String>,
    pub kb_articles: Vec<String>,
    pub impact: Option<String>,
    // Additional fields used by analyzer
    pub rule_id: Option<String>,
    pub affected_objects: Vec<String>,
    pub remediation_effort: Option<String>,
    pub detected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FindingType {
    // Configuration Issues
    ConfigurationAnomaly,
    MissingConfiguration,
    SuboptimalConfiguration,
    SecurityWeakness,

    // Policy Issues
    OverlyPermissiveRule,
    ShadowedRule,
    UnusedRule,
    LoggingDisabled,
    MissingThreatProfile,

    // Performance Issues
    HighCpuUtilization,
    HighMemoryUtilization,
    SessionTablePressure,
    PacketBufferPressure,
    DescriptorExhaustion,

    // Hardware Issues
    HardwareFault,

    // Log Anomalies
    CrashDetected,
    ErrorPattern,
    WarningPattern,
    AuthenticationFailure,
    CommitFailure,

    // Certificate Issues
    ExpiredCertificate,
    ExpiringCertificate,
    WeakCertificate,
    SelfSignedCertificate,

    // HA Issues
    HaSyncFailure,
    HaStateAnomaly,
    HaConfigMismatch,

    // VPN Issues
    TunnelDown,
    AuthenticationIssue,
    CryptoFailure,

    // License Issues
    LicenseExpiring,
    LicenseExpired,
    FeatureUnlicensed,

    // Content Issues
    OutdatedContent,
    UpdateFailure,

    // Generic
    InformationalNote,
}

impl FindingType {
    pub fn default_severity(&self) -> Severity {
        match self {
            // Critical
            Self::CrashDetected | Self::ExpiredCertificate | Self::LicenseExpired => Severity::Critical,

            // High
            Self::HighCpuUtilization | Self::HighMemoryUtilization |
            Self::SessionTablePressure | Self::PacketBufferPressure |
            Self::ExpiringCertificate | Self::HaSyncFailure |
            Self::TunnelDown | Self::SecurityWeakness |
            Self::OverlyPermissiveRule | Self::LicenseExpiring |
            Self::HardwareFault => Severity::High,

            // Medium
            Self::ErrorPattern | Self::AuthenticationFailure |
            Self::CommitFailure | Self::WeakCertificate |
            Self::HaConfigMismatch | Self::ConfigurationAnomaly |
            Self::LoggingDisabled | Self::MissingThreatProfile |
            Self::OutdatedContent => Severity::Medium,

            // Low
            Self::WarningPattern | Self::ShadowedRule | Self::UnusedRule |
            Self::SelfSignedCertificate | Self::HaStateAnomaly |
            Self::SuboptimalConfiguration | Self::MissingConfiguration => Severity::Low,

            // Info
            Self::InformationalNote | Self::DescriptorExhaustion |
            Self::CryptoFailure | Self::AuthenticationIssue |
            Self::UpdateFailure | Self::FeatureUnlicensed => Severity::Info,
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Multi-Dimensional Scoring
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechAnalysisScore {
    pub overall: u8,
    pub grade: HealthGrade,
    pub health_score: u8,
    pub security_score: u8,
    pub compliance_score: u8,
    pub utilization_score: u8,
    pub category_breakdown: HashMap<AnalysisCategory, u8>,
    pub contributing_factors: Vec<ScoreFactor>,
    pub calculated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreFactor {
    pub factor: String,
    pub impact: i8, // Negative = deduction, Positive = bonus
    pub description: String,
    pub category: AnalysisCategory,
}

// ─────────────────────────────────────────────────────────────────────────────
// Analysis Results
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResults {
    pub session_id: String,
    pub tech_file: TechSupportFile,
    pub firewall_info: Option<FirewallInfo>,
    pub status: AnalysisStatus,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub category_results: HashMap<AnalysisCategory, CategoryAnalysis>,
    pub findings: Vec<TechFinding>,
    pub score: Option<TechAnalysisScore>,
    pub parsed_data: ParsedTechData,
    pub cli_data: super::cli_parser::CliParsedData,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedTechData {
    pub running_config: Option<ParsedRunningConfig>,
    pub platform_info: Option<PlatformInfo>,
    pub security_policies: Vec<ParsedSecurityRule>,
    pub nat_policies: Vec<ParsedNatRule>,
    pub interfaces: Vec<ParsedInterface>,
    pub zones: Vec<ParsedZone>,
    pub routes: Vec<ParsedRoute>,
    pub certificates: Vec<ParsedCertificate>,
    pub log_entries: Vec<ParsedLogEntry>,
    pub resource_metrics: Option<ResourceMetrics>,
    pub ha_state: Option<ParsedHaState>,
    pub vpn_tunnels: Vec<ParsedVpnTunnel>,
    pub content_versions: Option<ContentVersions>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Parsed Configuration Data
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedRunningConfig {
    pub version: String,
    pub hostname: String,
    pub domain: Option<String>,
    pub timezone: Option<String>,
    pub dns_servers: Vec<String>,
    pub ntp_servers: Vec<String>,
    pub management_interface: Option<String>,
    pub vsys_list: Vec<String>,
    pub device_groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub model: String,
    pub serial: String,
    pub max_sessions: u64,
    pub max_policies: u64,
    pub max_zones: u32,
    pub max_interfaces: u32,
    pub max_ike_peers: u32,
    pub dataplane_count: u8,
    pub is_chassis: bool,
    pub is_vm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedSecurityRule {
    pub name: String,
    pub uuid: Option<String>,
    pub position: u32,
    pub device_group: Option<String>,
    pub vsys: String,
    pub rule_type: String,
    pub source_zones: Vec<String>,
    pub source_addresses: Vec<String>,
    pub source_users: Vec<String>,
    pub destination_zones: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub applications: Vec<String>,
    pub services: Vec<String>,
    pub action: String,
    pub log_start: bool,
    pub log_end: bool,
    pub log_setting: Option<String>,
    pub profile_setting: Option<String>,
    pub disabled: bool,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub hit_count: Option<u64>,
    pub last_hit_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedNatRule {
    pub name: String,
    pub position: u32,
    pub vsys: String,
    pub nat_type: String,
    pub source_zones: Vec<String>,
    pub destination_zone: String,
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub service: String,
    pub source_translation: Option<NatTranslation>,
    pub destination_translation: Option<NatTranslation>,
    pub disabled: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatTranslation {
    pub translation_type: String,
    pub translated_addresses: Vec<String>,
    pub translated_port: Option<u16>,
    pub interface: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedInterface {
    pub name: String,
    pub interface_type: String,
    pub zone: Option<String>,
    pub vsys: Option<String>,
    pub ip_addresses: Vec<String>,
    pub management_profile: Option<String>,
    pub link_status: Option<String>,
    pub link_speed: Option<String>,
    pub link_duplex: Option<String>,
    pub mac_address: Option<String>,
    pub mtu: Option<u32>,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedZone {
    pub name: String,
    pub vsys: String,
    pub zone_type: String,
    pub interfaces: Vec<String>,
    pub protection_profile: Option<String>,
    pub log_setting: Option<String>,
    pub enable_user_id: bool,
    pub enable_packet_buffer_protection: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedRoute {
    pub destination: String,
    pub nexthop: String,
    pub nexthop_type: String,
    pub interface: Option<String>,
    pub metric: u32,
    pub virtual_router: String,
    pub route_table: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedCertificate {
    pub name: String,
    pub cert_type: String,
    pub common_name: String,
    pub issuer: String,
    pub subject: String,
    pub not_before: Option<DateTime<Utc>>,
    pub not_after: Option<DateTime<Utc>>,
    pub days_until_expiry: i32,
    pub key_size: Option<u32>,
    pub algorithm: Option<String>,
    pub usage: Vec<String>,
    pub is_ca: bool,
    pub is_self_signed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedLogEntry {
    pub timestamp: DateTime<Utc>,
    pub log_type: LogType,
    pub severity: LogSeverity,
    pub component: String,
    pub message: String,
    pub source_file: String,
    pub line_number: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LogType {
    System,
    Config,
    Traffic,
    Threat,
    Audit,
    Auth,
    HA,
    Crash,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum LogSeverity {
    Emergency,
    Alert,
    Critical,
    Error,
    Warning,
    Notice,
    Info,
    Debug,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceMetrics {
    pub cpu_mp_percent: f64,
    pub cpu_dp_percent: Vec<f64>,
    pub memory_used_percent: f64,
    pub memory_total_mb: u64,
    pub memory_used_mb: u64,
    pub sessions_active: u64,
    pub sessions_max: u64,
    pub sessions_utilization: f64,
    pub packet_buffers_used: u64,
    pub packet_buffers_max: u64,
    pub packet_buffers_utilization: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedHaState {
    pub enabled: bool,
    pub mode: String,
    pub local_state: String,
    pub peer_state: String,
    pub peer_ip: Option<String>,
    pub running_sync: bool,
    pub config_sync: bool,
    pub last_failover: Option<DateTime<Utc>>,
    pub failover_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedVpnTunnel {
    pub name: String,
    pub tunnel_type: String,
    pub status: String,
    pub local_address: Option<String>,
    pub remote_address: Option<String>,
    pub local_network: Option<String>,
    pub remote_network: Option<String>,
    pub ike_gateway: Option<String>,
    pub encryption: Option<String>,
    pub authentication: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentVersions {
    pub app_version: Option<String>,
    pub app_release_date: Option<String>,
    pub threat_version: Option<String>,
    pub threat_release_date: Option<String>,
    pub antivirus_version: Option<String>,
    pub antivirus_release_date: Option<String>,
    pub wildfire_version: Option<String>,
    pub wildfire_release_date: Option<String>,
    pub url_filtering_version: Option<String>,
    pub global_protect_version: Option<String>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Events
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AnalysisEvent {
    StateChanged {
        from: AnalysisStatus,
        to: AnalysisStatus,
    },
    ExtractionProgress {
        percent: f32,
        files_extracted: usize,
        current_file: String,
    },
    ExtractionCompleted {
        file_count: usize,
        total_size: u64,
    },
    ParsingProgress {
        percent: f32,
        current_category: AnalysisCategory,
    },
    CategoryAnalysisStarted {
        category: AnalysisCategory,
    },
    CategoryAnalysisCompleted {
        category: AnalysisCategory,
        findings_count: usize,
    },
    FindingDetected {
        finding: TechFinding,
    },
    ScoringStarted,
    AnalysisCompleted {
        score: TechAnalysisScore,
    },
    Error {
        message: String,
        recoverable: bool,
    },
}

// ─────────────────────────────────────────────────────────────────────────────
// Comparison Types
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub baseline_id: String,
    pub comparison_id: String,
    pub baseline_hostname: Option<String>,
    pub comparison_hostname: Option<String>,
    pub baseline_timestamp: DateTime<Utc>,
    pub comparison_timestamp: DateTime<Utc>,
    pub config_differences: Vec<ConfigDifference>,
    pub policy_changes: Vec<PolicyChange>,
    pub new_findings: Vec<TechFinding>,
    pub resolved_findings: Vec<TechFinding>,
    pub score_delta: ScoreDelta,
    pub summary: ComparisonSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigDifference {
    pub path: String,
    pub diff_type: DiffType,
    pub category: AnalysisCategory,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DiffType {
    Added,
    Removed,
    Modified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyChange {
    pub change_type: DiffType,
    pub policy_type: String,
    pub policy_name: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreDelta {
    pub overall_delta: i8,
    pub health_delta: i8,
    pub security_delta: i8,
    pub compliance_delta: i8,
    pub utilization_delta: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonSummary {
    pub total_differences: usize,
    pub critical_changes: usize,
    pub new_issues_count: usize,
    pub resolved_issues_count: usize,
    pub recommendation: String,
    pub risk_assessment: String,
}

// ─────────────────────────────────────────────────────────────────────────────
// Report Types
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ReportFormat {
    Html,
    Csv,
    Xlsx,
    Pdf,
}

// ─────────────────────────────────────────────────────────────────────────────
// Session Summary (for listing)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub filename: String,
    pub status: AnalysisStatus,
    pub firewall_hostname: Option<String>,
    pub created_at: DateTime<Utc>,
    pub score: Option<u8>,
}

// ─────────────────────────────────────────────────────────────────────────────
// File Discovery Types
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredFiles {
    pub root_path: String,
    pub running_config: Option<String>,
    pub sp_config_shared: Option<String>,
    pub sp_config_vsys: Vec<String>,
    pub platform_xml: Option<String>,
    pub system_logs: Vec<String>,
    pub mp_logs: Vec<String>,
    pub dp_logs: Vec<Vec<String>>,
    pub audit_logs: Vec<String>,
    pub certificate_files: Vec<String>,
    pub frr_config: Option<String>,
    pub ha_config: Option<String>,
    pub edl_files: Vec<String>,
    pub rule_hit_count: Option<String>,
    /// Primary CLI output file (techsupport_*.txt)
    pub cli_output_file: Option<String>,
    /// CLI log files directory
    pub cli_log_files: Vec<String>,
    /// Reboot history log
    pub reboot_log: Option<String>,
    /// System syslog files
    pub syslog_files: Vec<String>,
    /// Enhanced health monitoring log
    pub ehmon_log: Option<String>,
    /// Panrepo logs (swm, history, etc.)
    pub panrepo_logs: Vec<String>,
    pub total_files: usize,
    pub total_size_bytes: u64,
}

/// Key file paths within a tech support archive
pub struct TechSupportPaths;

impl TechSupportPaths {
    pub const RUNNING_CONFIG: &'static str = "opt/pancfg/mgmt/saved-configs/running-config.xml";
    pub const SP_CONFIG_SHARED: &'static str = "opt/pancfg/mgmt/sp/shared/sp-config.xml";
    pub const PLATFORM_XML: &'static str = "opt/pancfg/mgmt/devices/localhost.localdomain/platform.xml";
    pub const SYSTEM_LOGS: &'static str = "var/log/pan";
    pub const MP_LOGS: &'static str = "opt/var.cp/log/pan";
    pub const DP0_LOGS: &'static str = "opt/var.dp0/log/pan";
    pub const DP1_LOGS: &'static str = "opt/var.dp1/log/pan";
    pub const DP2_LOGS: &'static str = "opt/var.dp2/log/pan";
    pub const AUDIT_LOGS: &'static str = "var/log/audit";
    pub const FRR_CONFIG: &'static str = "etc/frr/frr.conf";
    pub const RULE_HIT_COUNT: &'static str = "opt/pancfg/mgmt/devices/localhost.localdomain/rule-hit-count-db.txt";
    pub const GLOBAL_INFO: &'static str = "opt/pancfg/mgmt/global";
    pub const CONTENT_INFO: &'static str = "opt/pancfg/mgmt/global/contentinfo.xml";
    pub const AV_INFO: &'static str = "opt/pancfg/mgmt/global/avinfo.xml";
    /// CLI output directory containing techsupport_*.txt
    pub const CLI_OUTPUT_DIR: &'static str = "tmp/cli";
    /// CLI logs subdirectory
    pub const CLI_LOG_DIR: &'static str = "tmp/cli/logs";
    /// Reboot history log
    pub const REBOOT_LOG: &'static str = "opt/panrepo/logs/reboot.log";
    /// System syslog
    pub const SYSLOG_SYSTEM: &'static str = "var/log/syslog-system.log";
    /// Panrepo logs directory
    pub const PANREPO_LOGS: &'static str = "opt/panrepo/logs";
    /// Enhanced health monitoring log
    pub const EHMON_LOG: &'static str = "opt/var.cp/log/pan/ehmon.log";
}
