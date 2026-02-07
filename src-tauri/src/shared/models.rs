use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpRedirect {
    pub id: String,
    pub source_protocol: String, // "http" or "https"
    pub source_address: String,
    pub source_port: Option<u16>,
    pub destination_protocol: String, // "http" or "https"
    pub destination_address: String,
    pub destination_port: Option<u16>,
    pub is_enabled: bool,
    pub redirect_type: String, // "permanent" or "temporary"
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewHttpRedirect {
    pub source_protocol: String, // "http" or "https"
    pub source_address: String,
    pub source_port: Option<u16>,
    pub destination_protocol: String, // "http" or "https"
    pub destination_address: String,
    pub destination_port: Option<u16>,
    pub is_enabled: bool,
    pub redirect_type: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateHttpRedirect {
    pub source_protocol: Option<String>,
    pub source_address: Option<String>,
    pub source_port: Option<u16>,
    pub destination_protocol: Option<String>,
    pub destination_address: Option<String>,
    pub destination_port: Option<u16>,
    pub is_enabled: Option<bool>,
    pub redirect_type: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub id: String,
    pub kind: DeviceKind,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub tls: TlsMode,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_id: Option<String>, // For Mist connections
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>, // For Mist connections (Global, Europe, AsiaPacific)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewConnection {
    pub kind: DeviceKind,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub tls: TlsMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum DeviceKind {
    Panorama,
    Firewall,
    Mist, // Mist Cloud API connection
    ISE,  // Cisco ISE connection
    CatalystCenter, // Cisco Catalyst Center connection
    Strata, // Strata Cloud Manager connection
}

impl std::fmt::Display for DeviceKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceKind::Panorama => write!(f, "Panorama"),
            DeviceKind::Firewall => write!(f, "Firewall"),
            DeviceKind::Mist => write!(f, "Mist"),
            DeviceKind::ISE => write!(f, "ISE"),
            DeviceKind::CatalystCenter => write!(f, "Catalyst Center"),
            DeviceKind::Strata => write!(f, "Strata"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum TlsMode {
    Strict,
    #[serde(rename = "TOFU")]
    Tofu {
        fp_sha256: Option<String>,
    },
    Pinned {
        fp_sha256: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub model: String,
    pub serial: String,
    pub sw_version: String,
    pub uptime: String,
    pub panorama: bool,
    pub device_group: Option<String>,
    pub template: Option<String>,
    pub licensed_device_capacity: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ha_state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub connection_id: String,
    pub status: Status,
    pub last_seen: Option<DateTime<Utc>>,
    pub latency_ms: Option<u64>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Status {
    Connected,
    Connecting,
    Disconnected,
    Error,
}

// Phase 1: Inventory models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: i64,
    pub connection_id: String,
    pub hostname: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub version: Option<String>,
    pub uptime: Option<String>,
    pub panorama: bool,
    pub pulled_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub interfaces: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interface {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub ip_cidrs: Vec<String>,
    pub zone: Option<String>,
    pub vr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualRouter {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub id: i64,
    pub device_id: i64,
    pub vr: String,
    pub dest: String,
    pub next_hop: Option<String>,
    pub iface: Option<String>,
    pub metric: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub address_type: String, // ip-netmask|ip-range|fqdn
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressGroup {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub members: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Service {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub proto: String,
    pub port: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceGroup {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub members: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityRule {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub from_zones: Vec<String>,
    pub to_zones: Vec<String>,
    pub src: Vec<String>,
    pub dst: Vec<String>,
    pub apps: Vec<String>,
    pub services: Vec<String>,
    pub action: String,
    pub position: Option<i32>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default)]
    pub src_negate: bool,
    #[serde(default)]
    pub dst_negate: bool,
    #[serde(default)]
    pub log_start: bool,
    #[serde(default)]
    pub log_end: bool,
    #[serde(default)]
    pub src_users: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub schedule: Option<String>,
    #[serde(default)]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default)]
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatRule {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub from_zones: Vec<String>,
    pub to_zones: Vec<String>,
    pub src: Vec<String>,
    pub dst: Vec<String>,
    pub snat: Option<serde_json::Value>,
    pub dnat: Option<serde_json::Value>,
    pub svc_xlate: Option<serde_json::Value>,
    pub position: Option<i32>,
}

// Pull status and progress tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullStatus {
    pub connection_id: String,
    pub status: PullState,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub error_message: Option<String>,
    pub progress: PullProgress,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum PullState {
    Idle,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullProgress {
    pub current_step: String,
    pub completed_steps: Vec<String>,
    pub total_steps: usize,
    pub percentage: f32,
    pub items_processed: usize,
    pub total_items: Option<usize>,
}

impl ConnectionProfile {
    pub fn new(new_conn: NewConnection) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            kind: new_conn.kind,
            host: new_conn.host,
            port: new_conn.port,
            username: new_conn.username,
            tls: new_conn.tls,
            created_at: now,
            updated_at: now,
            org_id: None, // Will be set when Mist connection is created with org_id
            region: None, // Will be set when Mist connection is created with region
        }
    }

    pub fn display_name(&self) -> String {
        format!("{} ({})", self.host, self.kind)
    }

    pub fn base_url(&self) -> url::Url {
        let scheme = "https";
        url::Url::parse(&format!("{}://{}:{}", scheme, self.host, self.port)).expect("Invalid URL")
    }
}

// Phase 2: Hygiene analysis models - Enterprise Grade v2.0
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleHit {
    pub id: i64,
    pub device_id: i64,
    pub scope: String,
    pub rule_name: String,
    pub ts_hour: chrono::DateTime<chrono::Utc>,
    pub count: i32,
}

// =============================================================================
// Core Analysis Configuration
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneConfig {
    pub cold_policy: ColdPolicy,
    pub lint_config: LintConfig,
    pub overlap_config: OverlapConfig,
    pub lifecycle_config: LifecycleConfig,
    pub compliance_config: ComplianceConfig,
    pub performance_config: PerformanceConfig,
}

impl Default for HygieneConfig {
    fn default() -> Self {
        Self {
            cold_policy: ColdPolicy::default(),
            lint_config: LintConfig::default(),
            overlap_config: OverlapConfig::default(),
            lifecycle_config: LifecycleConfig::default(),
            compliance_config: ComplianceConfig::default(),
            performance_config: PerformanceConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColdPolicy {
    pub disable_days: u32,
    pub delete_days: u32,
    pub warning_days: u32,
    pub exclude_tags: Vec<String>,
    pub exclude_name_re: String,
    pub exclude_actions: Vec<String>,
    pub min_rule_age_days: u32,
    pub low_hit_threshold: u64,
    pub detect_zero_day_rules: bool,
}

impl Default for ColdPolicy {
    fn default() -> Self {
        Self {
            disable_days: 45,
            delete_days: 90,
            warning_days: 30,
            exclude_tags: vec![
                "permanent".to_string(),
                "never-delete".to_string(),
                "compliance".to_string(),
                "baseline".to_string(),
            ],
            exclude_name_re: "^(GLOBAL|BASELINE|EMERGENCY|COMPLIANCE)-.*".to_string(),
            exclude_actions: vec![],
            min_rule_age_days: 14,
            low_hit_threshold: 10,
            detect_zero_day_rules: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintConfig {
    pub name_regex: String,
    pub require_owner_tag: bool,
    pub require_intent_tag: bool,
    pub require_expiration_on_temp: bool,
    pub require_ticket_reference: bool,
    pub allow_any_service_tags: Vec<String>,
    pub forbid_any_app_on_allow: bool,
    pub forbid_any_service_on_allow: bool,
    pub forbid_any_src_on_allow: bool,
    pub forbid_any_dst_on_allow: bool,
    pub max_sources_per_rule: Option<usize>,
    pub max_destinations_per_rule: Option<usize>,
    pub detect_duplicates: bool,
    pub detect_contradictions: bool,
    pub warn_disabled_rules: bool,
    pub warn_no_logging_on_allow: bool,
    pub custom_rules: HashMap<String, CustomLintRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomLintRule {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub condition: LintCondition,
    pub fix_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum LintCondition {
    NameMatches { pattern: String },
    TagMissing { tag_pattern: String },
    TagPresent { tag_pattern: String },
    FieldContains { field: String, value: String },
    And { conditions: Vec<LintCondition> },
    Or { conditions: Vec<LintCondition> },
    Not { condition: Box<LintCondition> },
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            name_regex: "^(ALLOW|DENY|BLOCK|DROP)-[A-Z0-9][A-Z0-9\\-_]{2,}$".to_string(),
            require_owner_tag: true,
            require_intent_tag: true,
            require_expiration_on_temp: true,
            require_ticket_reference: false,
            allow_any_service_tags: vec!["any-service-approved".to_string()],
            forbid_any_app_on_allow: true,
            forbid_any_service_on_allow: true,
            forbid_any_src_on_allow: true,
            forbid_any_dst_on_allow: true,
            max_sources_per_rule: Some(100),
            max_destinations_per_rule: Some(100),
            detect_duplicates: true,
            detect_contradictions: true,
            warn_disabled_rules: true,
            warn_no_logging_on_allow: true,
            custom_rules: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlapConfig {
    pub detect_partial_overlap: bool,
    pub min_overlap_threshold: f64,
    pub detect_redundancy: bool,
    pub detect_conflicts: bool,
    pub max_rule_pairs: usize,
    pub skip_disabled_rules: bool,
    pub use_hit_data_for_impact: bool,
    pub recency_weight: f64,
    pub volume_weight: f64,
}

impl Default for OverlapConfig {
    fn default() -> Self {
        Self {
            detect_partial_overlap: true,
            min_overlap_threshold: 0.25,
            detect_redundancy: true,
            detect_conflicts: true,
            max_rule_pairs: 500_000,
            skip_disabled_rules: true,
            use_hit_data_for_impact: true,
            recency_weight: 0.4,
            volume_weight: 0.6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleConfig {
    pub temp_tag_patterns: Vec<String>,
    pub test_tag_patterns: Vec<String>,
    pub protected_tag_patterns: Vec<String>,
    pub temp_rule_stale_days: u32,
    pub test_rule_stale_days: u32,
    pub enable_age_priority: bool,
    pub enable_hit_priority: bool,
    pub age_priority_thresholds: AgePriorityThresholds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgePriorityThresholds {
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
}

impl Default for AgePriorityThresholds {
    fn default() -> Self {
        Self {
            critical: 180,
            high: 90,
            medium: 45,
        }
    }
}

impl Default for LifecycleConfig {
    fn default() -> Self {
        Self {
            temp_tag_patterns: vec![
                r"(?i)^temp[-_]?".to_string(),
                r"(?i)[-_]temp$".to_string(),
                r"(?i)^temporary".to_string(),
                r"(?i)^tmp[-_]?".to_string(),
            ],
            test_tag_patterns: vec![
                r"(?i)^test[-_]?".to_string(),
                r"(?i)[-_]test$".to_string(),
                r"(?i)^testing".to_string(),
                r"(?i)^debug[-_]?".to_string(),
                r"(?i)^poc[-_]?".to_string(),
            ],
            protected_tag_patterns: vec![
                r"(?i)^do[-_]?not[-_]?delete".to_string(),
                r"(?i)^permanent".to_string(),
                r"(?i)^baseline".to_string(),
                r"(?i)^compliance".to_string(),
            ],
            temp_rule_stale_days: 30,
            test_rule_stale_days: 14,
            enable_age_priority: true,
            enable_hit_priority: true,
            age_priority_thresholds: AgePriorityThresholds::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceConfig {
    pub enable_pci_dss: bool,
    pub enable_hipaa: bool,
    pub enable_sox: bool,
    pub enable_nist: bool,
    pub enable_cis: bool,
    pub custom_frameworks: Vec<ComplianceFramework>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceFramework {
    pub id: String,
    pub name: String,
    pub version: String,
    pub rules: Vec<ComplianceRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRule {
    pub id: String,
    pub control_id: String,
    pub description: String,
    pub severity: Severity,
    pub check_type: ComplianceCheckType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ComplianceCheckType {
    NoAnySource,
    NoAnyDestination,
    NoAnyService,
    RequireLogging,
    RequireTag { pattern: String },
    ForbidZonePair { from: String, to: String },
    RequireEncryption,
    MaxRuleAge { days: u32 },
    Custom { expression: String },
}

impl Default for ComplianceConfig {
    fn default() -> Self {
        Self {
            enable_pci_dss: false,
            enable_hipaa: false,
            enable_sox: false,
            enable_nist: false,
            enable_cis: false,
            custom_frameworks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    pub max_threads: usize,
    pub batch_size: usize,
    pub incremental_analysis: bool,
    pub group_cache_ttl_secs: u64,
    pub max_rules_per_run: usize,
    pub stream_progress: bool,
    pub progress_interval_ms: u64,
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            max_threads: 4,
            batch_size: 100,
            incremental_analysis: true,
            group_cache_ttl_secs: 300,
            max_rules_per_run: 50_000,
            stream_progress: true,
            progress_interval_ms: 250,
        }
    }
}

// =============================================================================
// Severity and Priority Types
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Critical => "critical",
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
            Severity::Info => "info",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "critical" => Severity::Critical,
            "high" => Severity::High,
            "medium" | "med" => Severity::Medium,
            "low" => Severity::Low,
            _ => Severity::Info,
        }
    }

    pub fn score(&self) -> u32 {
        match self {
            Severity::Critical => 100,
            Severity::High => 75,
            Severity::Medium => 50,
            Severity::Low => 25,
            Severity::Info => 10,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Recommendation {
    Delete,
    Disable,
    Review,
    Merge,
    Refactor,
    Monitor,
    Approve,
}

impl Recommendation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Recommendation::Delete => "delete",
            Recommendation::Disable => "disable",
            Recommendation::Review => "review",
            Recommendation::Merge => "merge",
            Recommendation::Refactor => "refactor",
            Recommendation::Monitor => "monitor",
            Recommendation::Approve => "approve",
        }
    }
}

// =============================================================================
// Analysis Report Models (Enhanced)
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlapReport {
    pub id: i64,
    pub device_id: i64,
    pub scope: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub shadowed_rule: String,
    pub shadowed_pos: i32,
    pub shadowed_uuid: Option<String>,
    pub shadowed_action: String,
    pub by_rule: String,
    pub by_pos: i32,
    pub by_uuid: Option<String>,
    pub by_action: String,
    pub overlap_type: OverlapType,
    pub dims: Vec<OverlapDimension>,
    pub overlap_percentage: f64,
    pub impact_score: f64,
    pub estimated_affected_traffic: Option<u64>,
    pub why: String,
    pub details: OverlapDetails,
    pub recommendation: Recommendation,
    pub auto_fix_available: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlapType {
    FullShadow,
    PartialOverlap,
    Redundant,
    Conflict,
    Subset,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlapDimension {
    pub dimension: String,
    pub overlap_type: DimensionOverlapType,
    pub self_values: Vec<String>,
    pub other_values: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionOverlapType {
    Identical,
    SelfContainsOther,
    OtherContainsSelf,
    Overlapping,
    Disjoint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlapDetails {
    pub zones_overlap: bool,
    pub src_overlap: bool,
    pub dst_overlap: bool,
    pub services_overlap: bool,
    pub apps_overlap: bool,
    pub users_overlap: bool,
    pub categories_overlap: bool,
    pub schedule_conflict: bool,
    pub action_differs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnusedReport {
    pub id: i64,
    pub device_id: i64,
    pub scope: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub rule_name: String,
    pub rule_uuid: Option<String>,
    pub rule_pos: Option<i32>,
    pub last_hit: Option<chrono::DateTime<chrono::Utc>>,
    pub days_cold: i32,
    pub hit_count: u64,
    pub avg_daily_hits: Option<f64>,
    pub action: String,
    pub disabled: bool,
    pub tags: Vec<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub rule_age_days: Option<i32>,
    pub cold_classification: ColdClassification,
    pub suggest: Recommendation,
    pub confidence: f64,
    pub reason: String,
    pub related_rules: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColdClassification {
    ZeroDay,
    DeadRule,
    Stale,
    LowActivity,
    NewlyCold,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintReport {
    pub id: i64,
    pub device_id: i64,
    pub scope: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub rule_name: String,
    pub rule_uuid: Option<String>,
    pub rule_pos: Option<i32>,
    pub code: String,
    pub category: LintCategory,
    pub severity: Severity,
    pub message: String,
    pub fix_hint: Option<String>,
    pub affected_fields: Vec<String>,
    pub current_values: Vec<String>,
    pub suggested_values: Vec<String>,
    pub auto_fix_available: bool,
    pub compliance_violations: Vec<String>,
    pub remediation_effort_minutes: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LintCategory {
    Naming,
    Security,
    BestPractice,
    Compliance,
    Performance,
    Documentation,
    Duplicate,
    Contradiction,
    Configuration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleReport {
    pub id: i64,
    pub device_id: i64,
    pub scope: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub rule_name: String,
    pub rule_uuid: Option<String>,
    pub rule_pos: i32,
    pub tags: Vec<String>,
    pub reason: LifecycleReason,
    pub priority: Severity,
    pub message: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub days_old: Option<i32>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub days_to_expiration: Option<i32>,
    pub hit_count: Option<u64>,
    pub last_hit: Option<chrono::DateTime<chrono::Utc>>,
    pub owner: Option<String>,
    pub ticket_ref: Option<String>,
    pub recommendation: Recommendation,
    pub related_rules: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleReason {
    TempTagStale,
    TestTagStale,
    ExpiredRule,
    ExpiringRule,
    RecentCreation,
    NoOwner,
    NoTicketRef,
    AgedRule,
    ZeroHits,
    Orphaned,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub id: i64,
    pub device_id: i64,
    pub scope: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub rule_name: String,
    pub rule_uuid: Option<String>,
    pub rule_pos: Option<i32>,
    pub framework_id: String,
    pub control_id: String,
    pub severity: Severity,
    pub message: String,
    pub remediation: String,
    pub evidence: Vec<String>,
    pub affected_fields: Vec<String>,
}

// =============================================================================
// Summary and Statistics Models
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneSummary {
    pub device_id: i64,
    pub scope: String,
    pub device_group: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub analysis_duration_ms: u64,
    pub overlap_count: usize,
    pub unused_count: usize,
    pub lint_count: usize,
    pub lifecycle_count: usize,
    pub compliance_count: usize,
    pub total_rule_count: usize,
    pub enabled_rule_count: usize,
    pub disabled_rule_count: usize,
    pub severity_breakdown: SeverityBreakdown,
    pub health_scores: HealthScores,
    pub trend: Option<TrendData>,
    pub top_issues: Vec<TopIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SeverityBreakdown {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub info: usize,
}

impl SeverityBreakdown {
    pub fn increment(&mut self, severity: Severity) {
        match severity {
            Severity::Critical => self.critical += 1,
            Severity::High => self.high += 1,
            Severity::Medium => self.medium += 1,
            Severity::Low => self.low += 1,
            Severity::Info => self.info += 1,
        }
    }
    
    pub fn total(&self) -> usize {
        self.critical + self.high + self.medium + self.low + self.info
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthScores {
    pub overall: f64,
    pub shadow_health: f64,
    pub usage_health: f64,
    pub lint_health: f64,
    pub lifecycle_health: f64,
    pub compliance_health: f64,
    pub security_health: f64,
}

impl Default for HealthScores {
    fn default() -> Self {
        Self {
            overall: 100.0,
            shadow_health: 100.0,
            usage_health: 100.0,
            lint_health: 100.0,
            lifecycle_health: 100.0,
            compliance_health: 100.0,
            security_health: 100.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendData {
    pub previous_run: chrono::DateTime<chrono::Utc>,
    pub overlap_delta: i32,
    pub unused_delta: i32,
    pub lint_delta: i32,
    pub lifecycle_delta: i32,
    pub overall_health_delta: f64,
    pub trend_direction: TrendDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrendDirection {
    Improving,
    Stable,
    Degrading,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopIssue {
    pub category: String,
    pub severity: Severity,
    pub count: usize,
    pub message: String,
    pub example_rule: Option<String>,
}

// =============================================================================
// Tag Engine Models
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagCatalogEntry {
    pub tag_name: String,
    pub frequency: usize,
    pub usage_locations: Vec<TagUsage>,
    pub classification: TagClassification,
    pub first_seen: Option<chrono::DateTime<chrono::Utc>>,
    pub last_seen: Option<chrono::DateTime<chrono::Utc>>,
    pub color: Option<String>,
    pub comment: Option<String>,
    pub suggested_action: Option<TagAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagUsage {
    pub object_type: String,
    pub object_name: String,
    pub scope: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TagClassification {
    Standard,
    Temp,
    Test,
    Owner,
    Ticket,
    Expiration,
    Compliance,
    Custom,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagAction {
    pub action: String,
    pub reason: String,
    pub target: Option<String>,
}

// =============================================================================
// Analysis Request/Response Models
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneRequest {
    pub device_id: i64,
    pub device_group: String,
    pub scope: String,
    pub config: Option<HygieneConfig>,
    pub analysis_types: Option<Vec<AnalysisType>>,
    pub incremental: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisType {
    Overlap,
    Unused,
    Lint,
    Lifecycle,
    Compliance,
    Tags,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneResponse {
    pub summary: HygieneSummary,
    pub reports: HygieneReports,
    pub unique_tags: Vec<TagCatalogEntry>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneReports {
    pub overlap: Vec<OverlapReport>,
    pub unused: Vec<UnusedReport>,
    pub lint: Vec<LintReport>,
    pub lifecycle: Vec<LifecycleReport>,
    pub compliance: Vec<ComplianceReport>,
}

impl Default for HygieneReports {
    fn default() -> Self {
        Self {
            overlap: Vec::new(),
            unused: Vec::new(),
            lint: Vec::new(),
            lifecycle: Vec::new(),
            compliance: Vec::new(),
        }
    }
}

// =============================================================================
// Progress Tracking
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneProgress {
    pub device_group: String,
    pub scope: String,
    pub phase: AnalysisPhase,
    pub step: String,
    pub pct: f32,
    pub rules_processed: usize,
    pub total_rules: usize,
    pub current_analysis: Option<AnalysisType>,
    pub elapsed_ms: u64,
    pub estimated_remaining_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisPhase {
    Initializing,
    LoadingRules,
    ResolvingGroups,
    AnalyzingOverlap,
    AnalyzingUnused,
    AnalyzingLint,
    AnalyzingLifecycle,
    AnalyzingCompliance,
    GeneratingReports,
    Finalizing,
    Complete,
    Failed,
}

// =============================================================================
// Export/Remediation Models  
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationPlan {
    pub id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub device_group: String,
    pub scope: String,
    pub actions: Vec<RemediationAction>,
    pub status: RemediationStatus,
    pub estimated_impact: RemediationImpact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationAction {
    pub id: String,
    pub rule_name: String,
    pub action_type: RemediationActionType,
    pub reason: String,
    pub priority: u32,
    pub dependencies: Vec<String>,
    pub rollback_available: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemediationActionType {
    DisableRule,
    DeleteRule,
    ModifyRule,
    MergeRules,
    ReorderRule,
    AddTag,
    RemoveTag,
    UpdateDescription,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemediationStatus {
    Draft,
    Pending,
    Approved,
    InProgress,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationImpact {
    pub rules_affected: usize,
    pub estimated_risk_reduction: f64,
    pub estimated_time_minutes: u32,
    pub requires_commit: bool,
    pub requires_push: bool,
}

// =============================================================================
// Policy Density Analysis (Security Debt)
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDensityResult {
    pub device_group: String,
    pub scope: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub total_rules: usize,
    pub enabled_rules: usize,
    pub disabled_rules: usize,
    pub unique_address_objects: usize,
    pub total_address_references: usize,
    pub unique_service_objects: usize,
    pub total_service_references: usize,
    pub object_reuse_ratio: f64,
    pub unused_ratio: f64,
    pub overlap_density: f64,
    pub lint_violation_rate: f64,
    pub avg_conditions_per_rule: f64,
    pub max_conditions_per_rule: usize,
    pub avg_objects_per_rule: f64,
    pub complexity_index: f64,
    pub security_debt_score: f64,
    pub security_debt_grade: SecurityDebtGrade,
    pub top_recommendations: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecurityDebtGrade {
    A,
    B,
    C,
    D,
    F,
}

impl SecurityDebtGrade {
    pub fn from_score(score: f64) -> Self {
        match score as u32 {
            0..=10 => SecurityDebtGrade::A,
            11..=25 => SecurityDebtGrade::B,
            26..=50 => SecurityDebtGrade::C,
            51..=75 => SecurityDebtGrade::D,
            _ => SecurityDebtGrade::F,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDensitySummary {
    pub results: Vec<PolicyDensityResult>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HygieneRun {
    pub device_id: i64,
    pub scope: String,
}

// Phase 3: NAT Enumeration models
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Proto {
    Tcp,
    Udp,
    Icmp,
    Other(u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketHint {
    pub device_id: i64,
    pub scope: String,
    pub from_zone: String,
    pub to_zone: Option<String>,
    pub vr_hint: Option<String>,
    pub src_ip: String, // Using String for easier serialization
    pub dst_ip: String, // Using String for easier serialization
    pub proto: Proto,
    pub dport: Option<u16>,
    pub app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatDecision {
    pub matched: bool,
    pub rule_name: Option<String>,
    pub rule_pos: Option<i32>,
    pub rule_scope: String,
    pub device_group: Option<String>,
    pub snat: Option<String>,
    pub dnat: Option<String>,
    pub svc_xlate: Option<u16>,
    pub to_interface: Option<String>,
    pub why: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostNatPacket {
    pub vr: String,
    pub from_zone: String,
    pub to_zone: String,
    pub egress_iface: String,
    pub src_ip: String,
    pub dst_ip: String,
    pub proto: Proto,
    pub dport: Option<u16>,
    pub device_group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecDecision {
    pub matched: bool,
    pub rule_name: Option<String>,
    pub rule_pos: Option<i32>,
    pub device_group: Option<String>,
    pub action: Option<String>,
    pub why: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatEnumerationResult {
    pub nat: NatDecision,
    pub post: Option<PostNatPacket>,
    pub sec: SecDecision,
    pub notes: Vec<String>,
    pub duration_ms: u32,
}

// Phase 4: Pre-Change Simulator & Semantic Diff models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: Option<i64>,
    pub device_id: i64,
    pub name: String,
    pub source: String, // "xml"|"json"|"delta"
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub raw: Vec<u8>, // gzipped original
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateSnapshot {
    pub id: Option<i64>,
    pub proposal_id: i64,
    pub device_id: i64,
    pub scope: String,    // "pre"|"post"|"vsys:<name>"
    pub kind: String,     // "security"|"nat"|"objects"|"topology"
    pub rev: String,      // sha256 of canonical JSON
    pub payload: Vec<u8>, // gzipped canonical JSON
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleSpec {
    pub lookback_hours: u32,
    pub max_flows: usize,
    pub filters: Option<serde_json::Value>,
}

impl Default for SampleSpec {
    fn default() -> Self {
        Self {
            lookback_hours: 24,
            max_flows: 25000,
            filters: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimRun {
    pub id: Option<i64>,
    pub device_id: i64,
    pub proposal_id: i64,
    pub sample_spec: String, // JSON
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,
    pub flows_total: i64,
    pub flows_evaluated: i64,
    pub newly_permitted: i64,
    pub newly_denied: i64,
    pub shifted_rules: i64,
    pub unchanged: i64,
    pub risk_score: f64,
    pub report_json: Option<Vec<u8>>, // gzipped summary
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimFlowDelta {
    pub id: Option<i64>,
    pub sim_run_id: i64,
    pub ts: Option<chrono::DateTime<chrono::Utc>>,
    pub from_zone: Option<String>,
    pub to_zone: Option<String>,
    pub src_ip: Option<String>,
    pub dst_ip: Option<String>,
    pub proto: Option<String>,
    pub dport: Option<i32>,
    pub cur_rule: Option<String>,
    pub cur_action: Option<String>,
    pub cand_rule: Option<String>,
    pub cand_action: Option<String>,
    pub nat_flag: Option<String>, // "changed"|"same"|"none"
    pub hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FlowDeltaClass {
    NewlyPermitted,
    NewlyDenied,
    Shifted,
    Unchanged,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileSummary {
    pub proposal_id: i64,
    pub scopes: Vec<String>,
    pub kinds: Vec<String>,
    pub rule_counts: std::collections::HashMap<String, usize>,
    pub validation_issues: Vec<String>,
    pub compilation_time_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimSummary {
    pub sim_run_id: i64,
    pub flows_total: i64,
    pub flows_evaluated: i64,
    pub newly_permitted: i64,
    pub newly_denied: i64,
    pub shifted_rules: i64,
    pub unchanged: i64,
    pub risk_score: f64,
    pub duration_ms: u32,
    pub top_causes: Vec<RuleCause>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleCause {
    pub rule_name: String,
    pub count: i64,
    pub delta_class: FlowDeltaClass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticDiff {
    pub summary: DiffSummary,
    pub security_rules: Vec<SecurityRuleDiff>,
    pub nat_rules: Vec<NatRuleDiff>,
    pub objects: Vec<ObjectDiff>,
    pub topology: Vec<TopologyDiff>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffSummary {
    pub rules_added: usize,
    pub rules_removed: usize,
    pub rules_changed: usize,
    pub nat_changes: usize,
    pub object_changes: usize,
    pub topology_changes: usize,
    pub risk_highlights: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityRuleDiff {
    pub rule_name: String,
    pub diff_type: String, // "added"|"removed"|"changed"|"moved"
    pub scope: String,
    pub old_position: Option<i32>,
    pub new_position: Option<i32>,
    pub changes: Vec<String>, // human-readable change descriptions
    pub risk_level: String,   // "low"|"medium"|"high"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatRuleDiff {
    pub rule_name: String,
    pub diff_type: String,
    pub scope: String,
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDiff {
    pub object_name: String,
    pub object_type: String, // "address"|"address_group"|"service"|"service_group"
    pub diff_type: String,
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyDiff {
    pub component: String, // "interface"|"zone"|"vr"|"route"
    pub name: String,
    pub diff_type: String,
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulatorSettings {
    pub default_lookback_hours: u32,
    pub default_max_flows: usize,
    pub runtime_budget_seconds: u32,
    pub store_examples_per_class: usize,
    pub sensitive_to_zones: Vec<String>,
    pub risk_weights: RiskWeights,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskWeights {
    pub newly_permitted_weight: f64,
    pub newly_denied_weight: f64,
    pub shifted_rules_weight: f64,
    pub nat_change_weight: f64,
    pub zone_boost_factor: f64,
    pub critical_rule_boost: f64,
}

impl Default for SimulatorSettings {
    fn default() -> Self {
        Self {
            default_lookback_hours: 24,
            default_max_flows: 25000,
            runtime_budget_seconds: 60,
            store_examples_per_class: 5000,
            sensitive_to_zones: vec!["mgmt".to_string(), "dmz".to_string(), "prod-db".to_string()],
            risk_weights: RiskWeights::default(),
        }
    }
}

impl Default for RiskWeights {
    fn default() -> Self {
        Self {
            newly_permitted_weight: 60.0,
            newly_denied_weight: 20.0,
            shifted_rules_weight: 15.0,
            nat_change_weight: 5.0,
            zone_boost_factor: 1.5,
            critical_rule_boost: 1.3,
        }
    }
}

// Phase 5: EDL Manager models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlProject {
    pub id: Option<i64>,
    pub name: String,
    pub kind: EdlKind,
    pub description: Option<String>,
    pub enabled: bool,
    pub target: EdlTarget,
    pub policy: EdlPolicy,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EdlKind {
    #[serde(rename = "ip")]
    Ip,
    #[serde(rename = "domain")]
    Domain,
    #[serde(rename = "url")]
    Url,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlTarget {
    #[serde(rename = "type")]
    pub target_type: String, // "fs"
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlPolicy {
    // Size & safety
    pub max_items: usize,
    pub max_delta_ratio: f32,
    pub sample_limit: usize,

    // Normalization
    pub normalize: Normalize,
    pub dedupe_case_insensitive: bool,
    pub sort: bool,

    // Filters
    pub drop_private_ips: bool,
    pub drop_reserved_tlds: bool,
    pub allowlist: Vec<String>,
    pub denylist: Vec<String>,

    // Output
    pub format: OutputFormat,
    pub header_comment: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Normalize {
    pub ip_cidr_collapse: bool,
    pub fqdn_to_lower: bool,
    pub url_strip_query: bool,
    pub url_allowed_schemes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    Plain,
    Jsonl,
    Csv,
}

impl Default for EdlPolicy {
    fn default() -> Self {
        Self {
            max_items: 2_000_000,
            max_delta_ratio: 0.40,
            sample_limit: 100,
            normalize: Normalize::default(),
            dedupe_case_insensitive: true,
            sort: true,
            drop_private_ips: true,
            drop_reserved_tlds: true,
            allowlist: Vec::new(),
            denylist: Vec::new(),
            format: OutputFormat::Plain,
            header_comment: true,
        }
    }
}

impl Default for Normalize {
    fn default() -> Self {
        Self {
            ip_cidr_collapse: true,
            fqdn_to_lower: true,
            url_strip_query: false,
            url_allowed_schemes: vec!["http".to_string(), "https".to_string()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlSource {
    pub id: Option<i64>,
    pub project_id: i64,
    pub name: String,
    pub typ: EdlSourceType,
    pub cfg: EdlSourceConfig,
    pub enabled: bool,
    pub order_index: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EdlSourceType {
    #[serde(rename = "http")]
    Http,
    #[serde(rename = "file")]
    File,
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EdlSourceConfig {
    #[serde(rename = "http")]
    Http {
        url: String,
        headers: std::collections::HashMap<String, String>,
        auth: Option<String>, // keychain alias
    },
    #[serde(rename = "file")]
    File {
        path: String,
        format: Option<String>, // "plain" | "json" | "csv"
    },
    #[serde(rename = "inline")]
    Inline { items: Vec<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlVersion {
    pub id: Option<i64>,
    pub project_id: i64,
    pub version: i64,
    pub artifact_path: String,
    pub sha256: String,
    pub count_total: i64,
    pub count_added: i64,
    pub count_removed: i64,
    pub anomalies: EdlAnomalies,
    pub published_by: String,
    pub published_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlDryRun {
    pub id: Option<i64>,
    pub project_id: i64,
    pub run_at: chrono::DateTime<chrono::Utc>,
    pub candidate_count: i64,
    pub baseline_count: i64,
    pub delta_added: i64,
    pub delta_removed: i64,
    pub anomalies: EdlAnomalies,
    pub sample_adds: Vec<String>,
    pub sample_removes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlAnomalies {
    pub invalid_parse: Vec<String>,
    pub private_reserved: Vec<String>,
    pub duplicates: Vec<String>,
    pub disallowed_scheme: Vec<String>,
}

impl Default for EdlAnomalies {
    fn default() -> Self {
        Self {
            invalid_parse: Vec::new(),
            private_reserved: Vec::new(),
            duplicates: Vec::new(),
            disallowed_scheme: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryRunReport {
    pub project_id: i64,
    pub candidate_count: i64,
    pub baseline_count: i64,
    pub delta_added: i64,
    pub delta_removed: i64,
    pub delta_ratio: f32,
    pub anomalies: EdlAnomalies,
    pub source_contributions: Vec<SourceContribution>,
    pub spike_blocked: bool,
    pub run_duration_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceContribution {
    pub source_name: String,
    pub items_raw: i64,
    pub items_normalized: i64,
    pub items_final: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResult {
    pub project_id: i64,
    pub version: i64,
    pub artifact_path: String,
    pub sha256: String,
    pub count_total: i64,
    pub count_added: i64,
    pub count_removed: i64,
    pub anomalies: EdlAnomalies,
    pub publish_duration_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdlDefaults {
    pub max_items: usize,
    pub max_delta_ratio: f32,
    pub sample_limit: usize,
    pub default_output_dir: String,
}

impl Default for EdlDefaults {
    fn default() -> Self {
        Self {
            max_items: 2_000_000,
            max_delta_ratio: 0.40,
            sample_limit: 100,
            default_output_dir: "/var/www/edl".to_string(),
        }
    }
}

// Phase 6: HA Drift Auditor & Upgrade Planner models

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaPair {
    pub id: Option<i64>,
    pub connection_id: String,
    pub peer_a_serial: String,
    pub peer_b_serial: String,
    pub mode: HaMode,
    pub priority_a: Option<i32>,
    pub priority_b: Option<i32>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HaMode {
    #[serde(rename = "active-passive")]
    ActivePassive,
    #[serde(rename = "active-active")]
    ActiveActive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaRuntime {
    pub id: Option<i64>,
    pub device_serial: String,
    pub state: HaState,
    pub link_ha1: Option<LinkStatus>,
    pub link_ha2: Option<LinkStatus>,
    pub session_sync: Option<SessionSyncStatus>,
    pub path_monitor: Option<PathMonitorStatus>,
    pub preempt: Option<bool>,
    pub version: String,
    pub content_version: Option<String>,
    pub uptime: Option<String>,
    pub disk_usage: Option<DiskUsage>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HaState {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "passive")]
    Passive,
    #[serde(rename = "suspended")]
    Suspended,
    #[serde(rename = "non-functional")]
    NonFunctional,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LinkStatus {
    #[serde(rename = "up")]
    Up,
    #[serde(rename = "down")]
    Down,
    #[serde(rename = "degraded")]
    Degraded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSyncStatus {
    pub enabled: bool,
    pub formed: bool,
    pub packets_in: u64,
    pub packets_out: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathMonitorStatus {
    pub enabled: bool,
    pub failures: Vec<String>,
    pub profile: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskUsage {
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeAdvisory {
    pub id: Option<i64>,
    pub device_serial: String,
    pub current_version: String,
    pub suggested_target: String,
    pub path: Vec<String>,
    pub constraints: Vec<UpgradeConstraint>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeConstraint {
    pub kind: ConstraintKind,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConstraintKind {
    #[serde(rename = "version_jump")]
    VersionJump,
    #[serde(rename = "unsupported_path")]
    UnsupportedPath,
    #[serde(rename = "hardware_compat")]
    HardwareCompat,
    #[serde(rename = "license_required")]
    LicenseRequired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftReport {
    pub id: Option<i64>,
    pub pair_id: i64,
    pub score: f32,
    pub grade: DriftGrade,
    pub findings: Vec<DriftFinding>,
    pub remediation_steps: Vec<RemediationStep>,
    pub computed_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DriftGrade {
    A,
    B,
    C,
    D,
    F,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftFinding {
    pub axis: DriftAxis,
    pub severity: DriftSeverity,
    pub description: String,
    pub evidence: serde_json::Value,
    pub weight: f32,
    pub impact_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DriftAxis {
    #[serde(rename = "version")]
    Version,
    #[serde(rename = "content")]
    Content,
    #[serde(rename = "config")]
    Config,
    #[serde(rename = "rulebase")]
    Rulebase,
    #[serde(rename = "objects")]
    Objects,
    #[serde(rename = "nat")]
    Nat,
    #[serde(rename = "ha_settings")]
    HaSettings,
    #[serde(rename = "session_sync")]
    SessionSync,
    #[serde(rename = "path_monitor")]
    PathMonitor,
    #[serde(rename = "interfaces_zones")]
    InterfacesZones,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DriftSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationStep {
    pub order: u32,
    pub category: String,
    pub description: String,
    pub action: String,
    pub evidence_refs: Vec<String>,
    pub status: LifecycleRemediationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LifecycleRemediationStatus {
    Unchecked,
    Done,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradePlan {
    pub id: String,
    pub target_version: String,
    pub devices: Vec<String>,
    pub plan_type: PlanType,
    pub steps: Vec<UpgradeStep>,
    pub prechecks: Vec<PreCheck>,
    pub rollback_steps: Vec<RollbackStep>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlanType {
    Standalone,
    ActivePassive,
    ActiveActive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeStep {
    pub order: u32,
    pub title: String,
    pub description: String,
    pub commands: Vec<String>,
    pub validation_points: Vec<String>,
    pub estimated_duration: Option<u32>, // minutes
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreCheck {
    pub name: String,
    pub description: String,
    pub status: PreCheckStatus,
    pub details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PreCheckStatus {
    Pass,
    Warn,
    Fail,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackStep {
    pub order: u32,
    pub description: String,
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftWeights {
    pub version: f32,
    pub content: f32,
    pub config: f32,
    pub ha_settings: f32,
    pub session_sync: f32,
    pub path_monitor: f32,
    pub rulebase: f32,
    pub objects: f32,
    pub nat: f32,
    pub iface_zone: f32,
}

impl Default for DriftWeights {
    fn default() -> Self {
        Self {
            version: 30.0,
            content: 10.0,
            config: 30.0,
            ha_settings: 20.0,
            session_sync: 20.0,
            path_monitor: 20.0,
            rulebase: 20.0,
            objects: 10.0,
            nat: 10.0,
            iface_zone: 25.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeThresholds {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
}

impl Default for GradeThresholds {
    fn default() -> Self {
        Self {
            a: 5.0,
            b: 15.0,
            c: 30.0,
            d: 60.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeSettings {
    pub prefer_lts: bool,
    pub allow_minor_jump: bool,
}

impl Default for UpgradeSettings {
    fn default() -> Self {
        Self {
            prefer_lts: true,
            allow_minor_jump: true,
        }
    }
}

// Firewall Health Dashboard models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallDevice {
    pub name: String,
    pub serial: String,
    pub hostname: String,
    pub ip_address: String,
    pub connected: bool,
    pub sw_version: String,
    pub uptime: String,
    pub model: String,
    pub family: String,
    pub ha_state: Option<String>,
    pub ha_peer: Option<String>,
    pub cert_expiry: Option<String>,
    pub app_version: Option<String>,
    pub threat_version: Option<String>,
    pub url_filtering_version: Option<String>,
    pub gp_client_version: Option<String>,
    pub operational_mode: Option<String>,
    pub high_speed_mode: Option<bool>,
    pub multi_vsys: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemResources {
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub memory_total: f64,
    pub memory_free: f64,
    pub disk_usage: f64,
    pub session_count: i32,
    pub session_max: i32,
    pub dataplane_cpu: Option<f64>,
    pub management_cpu: Option<f64>,
    pub disk_total: Option<f64>,
    pub disk_free: Option<f64>,
    pub packet_rate: Option<i64>,
    pub flow_rate: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallHealth {
    pub device: FirewallDevice,
    pub resources: SystemResources,
    pub last_updated: String,
    pub status: String, // "healthy", "warning", "critical"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub firewalls: Vec<FirewallHealth>,
    pub last_updated: String,
    pub total_devices: i32,
    pub healthy_devices: i32,
    pub warning_devices: i32,
    pub critical_devices: i32,
}

// PanOS Lifecycle Manager models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleVersionOption {
    pub version: String,
    pub release_type: String,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleDevice {
    pub panorama_connection_id: String,
    pub panorama_label: String,
    pub hostname: String,
    pub serial: String,
    pub mgmt_ip: Option<String>,
    pub ha_state: Option<String>,
    pub ha_peer_serial: Option<String>,
    pub device_group: Option<String>,
    pub site: Option<String>,
    pub tags: Vec<String>,
    pub model: String,
    pub family: String,
    pub current_version: String,
    pub uptime: Option<String>,
    pub available_versions: Vec<LifecycleVersionOption>,
    pub recommended_version: Option<String>,
    pub last_seen: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleInventory {
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub devices: Vec<LifecycleDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum LifecyclePlanScope {
    DeviceGroup,
    HaPair,
    #[default]
    CustomSelection,
}

impl LifecyclePlanScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecyclePlanScope::DeviceGroup => "device_group",
            LifecyclePlanScope::HaPair => "ha_pair",
            LifecyclePlanScope::CustomSelection => "custom_selection",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "device_group" => LifecyclePlanScope::DeviceGroup,
            "ha_pair" => LifecyclePlanScope::HaPair,
            _ => LifecyclePlanScope::CustomSelection,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecyclePlanDevice {
    pub panorama_connection_id: String,
    pub serial: String,
    pub hostname: String,
    pub current_version: String,
    pub target_version: String,
    pub mgmt_ip: Option<String>,
    pub ha_state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecyclePlanRequest {
    pub name: String,
    pub panorama_connection_id: Option<String>,
    pub target_version: String,
    pub scope: LifecyclePlanScope,
    pub devices: Vec<LifecyclePlanDevice>,
    pub concurrency_limit: u32,
    pub auto_start: bool,
    pub depends_on_job_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleJobStatus {
    #[default]
    Draft,
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl LifecycleJobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleJobStatus::Draft => "draft",
            LifecycleJobStatus::Queued => "queued",
            LifecycleJobStatus::Running => "running",
            LifecycleJobStatus::Completed => "completed",
            LifecycleJobStatus::Failed => "failed",
            LifecycleJobStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "queued" => LifecycleJobStatus::Queued,
            "running" => LifecycleJobStatus::Running,
            "completed" => LifecycleJobStatus::Completed,
            "failed" => LifecycleJobStatus::Failed,
            "cancelled" => LifecycleJobStatus::Cancelled,
            _ => LifecycleJobStatus::Draft,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleDeviceStatus {
    #[default]
    Pending,
    Running,
    Success,
    Failed,
    Cancelled,
}

impl LifecycleDeviceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleDeviceStatus::Pending => "pending",
            LifecycleDeviceStatus::Running => "running",
            LifecycleDeviceStatus::Success => "success",
            LifecycleDeviceStatus::Failed => "failed",
            LifecycleDeviceStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "running" => LifecycleDeviceStatus::Running,
            "success" => LifecycleDeviceStatus::Success,
            "failed" => LifecycleDeviceStatus::Failed,
            "cancelled" => LifecycleDeviceStatus::Cancelled,
            _ => LifecycleDeviceStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleStepType {
    #[default]
    Precheck,
    Download,
    Install,
    Reboot,
    Failover,
    Verify,
}

impl LifecycleStepType {
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleStepType::Precheck => "precheck",
            LifecycleStepType::Download => "download",
            LifecycleStepType::Install => "install",
            LifecycleStepType::Reboot => "reboot",
            LifecycleStepType::Failover => "failover",
            LifecycleStepType::Verify => "verify",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "precheck" => LifecycleStepType::Precheck,
            "install" => LifecycleStepType::Install,
            "reboot" => LifecycleStepType::Reboot,
            "failover" => LifecycleStepType::Failover,
            "verify" => LifecycleStepType::Verify,
            _ => LifecycleStepType::Download,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleStepStatus {
    #[default]
    Pending,
    InProgress,
    Success,
    Failed,
    Skipped,
}

impl LifecycleStepStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleStepStatus::Pending => "pending",
            LifecycleStepStatus::InProgress => "in_progress",
            LifecycleStepStatus::Success => "success",
            LifecycleStepStatus::Failed => "failed",
            LifecycleStepStatus::Skipped => "skipped",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "in_progress" => LifecycleStepStatus::InProgress,
            "success" => LifecycleStepStatus::Success,
            "failed" => LifecycleStepStatus::Failed,
            "skipped" => LifecycleStepStatus::Skipped,
            _ => LifecycleStepStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LifecycleJobStep {
    pub step_type: LifecycleStepType,
    pub status: LifecycleStepStatus,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub panorama_job_id: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LifecycleJobDevice {
    pub serial: String,
    pub hostname: String,
    pub panorama_connection_id: String,
    pub current_version: String,
    pub target_version: String,
    pub mgmt_ip: Option<String>,
    pub ha_state: Option<String>,
    pub status: LifecycleDeviceStatus,
    pub last_error: Option<String>,
    #[serde(default)]
    pub steps: Vec<LifecycleJobStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleJobRecord {
    pub id: String,
    pub name: String,
    pub panorama_connection_id: Option<String>,
    pub scope: LifecyclePlanScope,
    pub target_version: String,
    pub concurrency_limit: u32,
    pub status: LifecycleJobStatus,
    pub devices: Vec<LifecycleJobDevice>,
    pub depends_on_job_id: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleJobEvent {
    pub id: i64,
    pub job_id: String,
    pub device_serial: Option<String>,
    pub event_type: String,
    pub message: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

// Panorama Job Status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatus {
    pub job_id: String,
    pub status: String, // "FIN", "RUN", "PEND", etc.
    pub progress: i32,
    pub result: Option<String>,
}

// Device Sync Status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSyncStatus {
    pub serial: String,
    pub connected: bool,
    pub synced: bool,
    pub last_sync: Option<chrono::DateTime<chrono::Utc>>,
}

// Upgrade Path Validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradePath {
    pub current_version: String,
    pub target_version: String,
    pub intermediate_steps: Vec<String>,
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

// Plan Validation Result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanValidationResult {
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub device_validations: std::collections::HashMap<String, DeviceValidationResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceValidationResult {
    pub serial: String,
    pub hostname: String,
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub reachable: bool,
    pub synced: bool,
    pub ha_pair_valid: Option<bool>,
}

// Audit Log Entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: String,
    pub user: String,
    pub action: String,
    pub resource_type: String,
    pub resource_id: String,
    pub details: serde_json::Value,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub success: bool,
    pub error_message: Option<String>,
}

// Lifecycle Statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleStatistics {
    pub total_jobs: usize,
    pub completed_jobs: usize,
    pub failed_jobs: usize,
    pub running_jobs: usize,
    pub total_devices: usize,
    pub successful_devices: usize,
    pub failed_devices: usize,
    pub success_rate: f64,
    pub average_duration_seconds: f64,
}

// Config Snapshot Status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSnapshotStatus {
    pub last_backup: Option<chrono::DateTime<chrono::Utc>>,
    pub age_days: u32,
    pub is_recent: bool,
    pub warning: Option<String>,
}

