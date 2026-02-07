// Panorama Timewarp - Enterprise-Grade Historical Configuration & Health Replay Engine
// Features: Smart Diff, Compliance Validation, Drift Detection, Rollback Planning, Change Impact Analysis

use std::collections::{HashMap, HashSet, BTreeMap};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use anyhow::{Result, Context, bail};
use chrono::{DateTime, Utc, Duration};
use uuid::Uuid;
use sha2::{Sha256, Digest};
use flate2::write::GzEncoder;
use flate2::read::GzDecoder;
use flate2::Compression;
use std::io::{Write, Read};

// ============================================================================
// CORE DATA STRUCTURES
// ============================================================================

/// Configuration snapshot with comprehensive metadata and integrity verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSnapshot {
    pub id: String,
    pub version: u32,
    pub timestamp: DateTime<Utc>,
    pub connection_id: String,
    pub snapshot_type: SnapshotType,
    pub snapshot_trigger: SnapshotTrigger,
    pub device_group: Option<String>,
    pub config_data: ConfigData,
    pub health_metrics: Option<HealthMetricsSnapshot>,
    pub metadata: SnapshotMetadata,
    pub integrity: SnapshotIntegrity,
    pub annotations: Vec<Annotation>,
    pub tags: Vec<String>,
    pub parent_snapshot_id: Option<String>,
    pub baseline_reference: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SnapshotType {
    Full,           // Complete configuration snapshot
    Incremental,    // Changes since last snapshot
    Commit,         // Snapshot taken on commit
    Scheduled,      // Periodic scheduled snapshot
    Manual,         // User-initiated snapshot
    Prechange,      // Before a planned change
    Postchange,     // After a planned change
    Compliance,     // Compliance validation snapshot
    Emergency,      // Emergency backup before rollback
    Baseline,       // Golden baseline configuration
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SnapshotTrigger {
    UserInitiated { user_id: String, reason: Option<String> },
    Scheduled { schedule_id: String, schedule_name: String },
    CommitDetected { commit_id: String, admin: Option<String> },
    DriftDetected { drift_score: f64, affected_items: usize },
    ComplianceCheck { check_id: String },
    ApiTriggered { api_key_id: String },
    SystemEvent { event_type: String, description: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigData {
    pub device_groups: Vec<DeviceGroupSnapshot>,
    pub rules: Vec<RuleSnapshot>,
    pub objects: ObjectsSnapshot,
    pub routing: Option<RoutingSnapshot>,
    pub templates: Vec<TemplateSnapshot>,
    pub zones: Vec<ZoneSnapshot>,
    pub interfaces: Vec<InterfaceSnapshot>,
    pub nat_rules: Vec<NatRuleSnapshot>,
    pub qos_policies: Vec<QosPolicySnapshot>,
    pub decryption_rules: Vec<DecryptionRuleSnapshot>,
    pub authentication_policies: Vec<AuthPolicySnapshot>,
    pub log_forwarding: Vec<LogForwardingSnapshot>,
    pub global_settings: GlobalSettingsSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceGroupSnapshot {
    pub name: String,
    pub parent: Option<String>,
    pub children: Vec<String>,
    pub devices: Vec<DeviceReference>,
    pub templates: Vec<String>,
    pub variables: HashMap<String, String>,
    pub description: Option<String>,
    pub last_commit: Option<DateTime<Utc>>,
    pub pending_changes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceReference {
    pub serial: String,
    pub hostname: String,
    pub model: Option<String>,
    pub sw_version: Option<String>,
    pub ha_peer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSnapshot {
    pub uuid: String,
    pub name: String,
    pub position: usize,
    pub device_group: String,
    pub rulebase: RulebaseType,
    pub rule_type: RuleType,
    pub action: String,
    pub source_zones: Vec<String>,
    pub destination_zones: Vec<String>,
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub source_users: Vec<String>,
    pub source_hip_profiles: Vec<String>,
    pub services: Vec<String>,
    pub applications: Vec<String>,
    pub categories: Vec<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub disabled: bool,
    pub log_start: bool,
    pub log_end: bool,
    pub log_setting: Option<String>,
    pub profile_setting: Option<SecurityProfileSetting>,
    pub schedule: Option<String>,
    pub negate_source: bool,
    pub negate_destination: bool,
    pub target: Option<RuleTarget>,
    pub last_modified: Option<DateTime<Utc>>,
    pub last_hit_timestamp: Option<DateTime<Utc>>,
    pub hit_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RulebaseType {
    Pre,
    Post,
    Default,
    Local,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RuleType {
    Security,
    Nat,
    Qos,
    PolicyBasedForwarding,
    Decryption,
    Authentication,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityProfileSetting {
    pub group: Option<String>,
    pub profiles: Option<SecurityProfiles>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityProfiles {
    pub antivirus: Option<String>,
    pub vulnerability: Option<String>,
    pub spyware: Option<String>,
    pub url_filtering: Option<String>,
    pub file_blocking: Option<String>,
    pub wildfire_analysis: Option<String>,
    pub data_filtering: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleTarget {
    pub devices: Vec<String>,
    pub negate: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ObjectsSnapshot {
    pub address_objects: Vec<AddressObjectSnapshot>,
    pub address_groups: Vec<AddressGroupSnapshot>,
    pub service_objects: Vec<ServiceObjectSnapshot>,
    pub service_groups: Vec<ServiceGroupSnapshot>,
    pub application_groups: Vec<ApplicationGroupSnapshot>,
    pub application_filters: Vec<ApplicationFilterSnapshot>,
    pub tags: Vec<TagSnapshot>,
    pub regions: Vec<RegionSnapshot>,
    pub dynamic_user_groups: Vec<DynamicUserGroupSnapshot>,
    pub external_dynamic_lists: Vec<ExternalDynamicListSnapshot>,
    pub schedules: Vec<ScheduleSnapshot>,
    pub security_profile_groups: Vec<SecurityProfileGroupSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddressObjectSnapshot {
    pub name: String,
    pub address_type: AddressType,
    pub value: String,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AddressType {
    IpNetmask,
    IpRange,
    IpWildcardMask,
    Fqdn,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddressGroupSnapshot {
    pub name: String,
    pub group_type: AddressGroupType,
    pub static_members: Vec<String>,
    pub dynamic_filter: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AddressGroupType {
    Static,
    Dynamic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ServiceObjectSnapshot {
    pub name: String,
    pub protocol: String,
    pub source_port: Option<String>,
    pub destination_port: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ServiceGroupSnapshot {
    pub name: String,
    pub members: Vec<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationGroupSnapshot {
    pub name: String,
    pub members: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationFilterSnapshot {
    pub name: String,
    pub category: Vec<String>,
    pub subcategory: Vec<String>,
    pub technology: Vec<String>,
    pub risk: Vec<u8>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TagSnapshot {
    pub name: String,
    pub color: Option<String>,
    pub comment: Option<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionSnapshot {
    pub name: String,
    pub addresses: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicUserGroupSnapshot {
    pub name: String,
    pub filter: String,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExternalDynamicListSnapshot {
    pub name: String,
    pub list_type: String,
    pub source_url: String,
    pub certificate_profile: Option<String>,
    pub recurring: String,
    pub description: Option<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScheduleSnapshot {
    pub name: String,
    pub schedule_type: String,
    pub non_recurring_dates: Vec<String>,
    pub recurring_weekly: Option<HashMap<String, Vec<String>>>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityProfileGroupSnapshot {
    pub name: String,
    pub antivirus: Option<String>,
    pub vulnerability: Option<String>,
    pub spyware: Option<String>,
    pub url_filtering: Option<String>,
    pub file_blocking: Option<String>,
    pub wildfire_analysis: Option<String>,
    pub data_filtering: Option<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSnapshot {
    pub name: String,
    pub zone_type: String,
    pub interfaces: Vec<String>,
    pub protection_profile: Option<String>,
    pub log_setting: Option<String>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceSnapshot {
    pub name: String,
    pub interface_type: String,
    pub ip_address: Option<String>,
    pub zone: Option<String>,
    pub virtual_router: Option<String>,
    pub comment: Option<String>,
    pub device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatRuleSnapshot {
    pub name: String,
    pub position: usize,
    pub device_group: String,
    pub nat_type: String,
    pub source_zones: Vec<String>,
    pub destination_zones: Vec<String>,
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub services: Vec<String>,
    pub source_translation: Option<SourceTranslation>,
    pub destination_translation: Option<DestinationTranslation>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceTranslation {
    pub translation_type: String,
    pub translated_addresses: Vec<String>,
    pub interface: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DestinationTranslation {
    pub translated_address: String,
    pub translated_port: Option<u16>,
    pub dns_rewrite: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QosPolicySnapshot {
    pub name: String,
    pub position: usize,
    pub device_group: String,
    pub source_zones: Vec<String>,
    pub destination_zones: Vec<String>,
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub applications: Vec<String>,
    pub qos_marking: Option<QosMarking>,
    pub description: Option<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QosMarking {
    pub ip_dscp: Option<String>,
    pub ip_precedence: Option<String>,
    pub follow_client_to_server: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecryptionRuleSnapshot {
    pub name: String,
    pub position: usize,
    pub device_group: String,
    pub source_zones: Vec<String>,
    pub destination_zones: Vec<String>,
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub source_users: Vec<String>,
    pub categories: Vec<String>,
    pub action: String,
    pub decryption_type: Option<String>,
    pub decryption_profile: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthPolicySnapshot {
    pub name: String,
    pub position: usize,
    pub device_group: String,
    pub source_zones: Vec<String>,
    pub source_addresses: Vec<String>,
    pub source_users: Vec<String>,
    pub hip_profiles: Vec<String>,
    pub destination_zones: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub services: Vec<String>,
    pub categories: Vec<String>,
    pub authentication_enforcement: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogForwardingSnapshot {
    pub name: String,
    pub match_list: Vec<LogForwardingMatch>,
    pub device_group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogForwardingMatch {
    pub name: String,
    pub log_type: String,
    pub filter: Option<String>,
    pub send_to_panorama: bool,
    pub snmp_profiles: Vec<String>,
    pub email_profiles: Vec<String>,
    pub syslog_profiles: Vec<String>,
    pub http_profiles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettingsSnapshot {
    pub hostname: String,
    pub domain: Option<String>,
    pub dns_servers: Vec<String>,
    pub ntp_servers: Vec<String>,
    pub timezone: Option<String>,
    pub login_banner: Option<String>,
    pub management_interface: Option<ManagementInterface>,
    pub update_schedule: Option<UpdateSchedule>,
}

impl Default for GlobalSettingsSnapshot {
    fn default() -> Self {
        Self {
            hostname: String::new(),
            domain: None,
            dns_servers: Vec::new(),
            ntp_servers: Vec::new(),
            timezone: None,
            login_banner: None,
            management_interface: None,
            update_schedule: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagementInterface {
    pub ip_address: Option<String>,
    pub netmask: Option<String>,
    pub default_gateway: Option<String>,
    pub mtu: Option<u16>,
    pub permitted_ips: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSchedule {
    pub antivirus: Option<String>,
    pub applications: Option<String>,
    pub wildfire: Option<String>,
    pub global_protect: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingSnapshot {
    pub virtual_routers: Vec<VirtualRouterSnapshot>,
    pub static_routes: Vec<StaticRouteSnapshot>,
    pub bgp_config: Option<BgpConfigSnapshot>,
    pub ospf_config: Option<OspfConfigSnapshot>,
    pub rip_config: Option<RipConfigSnapshot>,
    pub multicast_config: Option<MulticastConfigSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualRouterSnapshot {
    pub name: String,
    pub interfaces: Vec<String>,
    pub routing_table: Vec<RouteEntry>,
    pub ecmp: Option<EcmpConfig>,
    pub admin_distances: Option<AdminDistances>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcmpConfig {
    pub enabled: bool,
    pub algorithm: String,
    pub max_paths: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminDistances {
    pub static_routes: u8,
    pub bgp_internal: u8,
    pub bgp_external: u8,
    pub ospf_internal: u8,
    pub ospf_external: u8,
    pub rip: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteEntry {
    pub destination: String,
    pub nexthop: String,
    pub nexthop_type: NexthopType,
    pub interface: Option<String>,
    pub metric: Option<i32>,
    pub admin_distance: Option<u8>,
    pub route_type: String,
    pub flags: Vec<String>,
    pub age: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum NexthopType {
    IpAddress,
    NextVr,
    Discard,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StaticRouteSnapshot {
    pub name: String,
    pub destination: String,
    pub nexthop: String,
    pub nexthop_type: NexthopType,
    pub interface: Option<String>,
    pub metric: Option<i32>,
    pub admin_distance: Option<u8>,
    pub bfd_profile: Option<String>,
    pub virtual_router: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpConfigSnapshot {
    pub enabled: bool,
    pub router_id: Option<String>,
    pub local_as: Option<String>,
    pub peer_groups: Vec<BgpPeerGroupSnapshot>,
    pub peers: Vec<BgpPeerSnapshot>,
    pub aggregate_addresses: Vec<BgpAggregateAddress>,
    pub dampening: Option<BgpDampening>,
    pub redistribution: Vec<BgpRedistribution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpPeerGroupSnapshot {
    pub name: String,
    pub peer_type: String,
    pub remote_as: Option<String>,
    pub import_policy: Option<String>,
    pub export_policy: Option<String>,
    pub local_address: Option<String>,
    pub next_hop: Option<String>,
    pub enable_sender_side_loop_detection: bool,
    pub reflector_client: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpPeerSnapshot {
    pub name: String,
    pub peer_group: String,
    pub peer_address: String,
    pub remote_as: String,
    pub local_address: Option<String>,
    pub enabled: bool,
    pub multihop: Option<u8>,
    pub auth_profile: Option<String>,
    pub keep_alive_interval: Option<u16>,
    pub hold_time: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpAggregateAddress {
    pub prefix: String,
    pub summary_only: bool,
    pub as_set: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpDampening {
    pub enabled: bool,
    pub reach_decay_half_life: Option<u16>,
    pub reuse: Option<u16>,
    pub suppress: Option<u16>,
    pub max_suppress_time: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpRedistribution {
    pub route_type: String,
    pub enabled: bool,
    pub route_map: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfConfigSnapshot {
    pub enabled: bool,
    pub router_id: Option<String>,
    pub areas: Vec<OspfArea>,
    pub redistribution: Vec<OspfRedistribution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfArea {
    pub area_id: String,
    pub area_type: String,
    pub interfaces: Vec<OspfInterface>,
    pub virtual_links: Vec<OspfVirtualLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfInterface {
    pub name: String,
    pub enabled: bool,
    pub passive: bool,
    pub metric: Option<u16>,
    pub priority: Option<u8>,
    pub hello_interval: Option<u16>,
    pub dead_interval: Option<u16>,
    pub auth_profile: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfVirtualLink {
    pub name: String,
    pub neighbor_id: String,
    pub transit_area: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfRedistribution {
    pub route_type: String,
    pub enabled: bool,
    pub metric: Option<u16>,
    pub metric_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RipConfigSnapshot {
    pub enabled: bool,
    pub interfaces: Vec<RipInterface>,
    pub auth_profile: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RipInterface {
    pub name: String,
    pub enabled: bool,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MulticastConfigSnapshot {
    pub enabled: bool,
    pub interfaces: Vec<MulticastInterface>,
    pub rendezvous_points: Vec<RendezvousPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MulticastInterface {
    pub name: String,
    pub igmp_enabled: bool,
    pub pim_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RendezvousPoint {
    pub address: String,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateSnapshot {
    pub name: String,
    pub device_groups: Vec<String>,
    pub stack: Option<String>,
    pub variables: HashMap<String, TemplateVariable>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateVariable {
    pub name: String,
    pub value: String,
    pub variable_type: String,
    pub description: Option<String>,
}

// ============================================================================
// HEALTH METRICS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthMetricsSnapshot {
    pub devices: Vec<DeviceHealthSnapshot>,
    pub overall_health_score: f64,
    pub critical_issues: usize,
    pub warning_issues: usize,
    pub info_issues: usize,
    pub connectivity_status: ConnectivityStatus,
    pub license_status: Vec<LicenseStatus>,
    pub threat_summary: ThreatSummary,
    pub performance_metrics: PerformanceMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceHealthSnapshot {
    pub serial: String,
    pub hostname: String,
    pub model: String,
    pub sw_version: String,
    pub health_score: f64,
    pub status: DeviceStatus,
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub disk_usage: f64,
    pub session_count: i64,
    pub session_utilization: f64,
    pub throughput_mbps: f64,
    pub ha_state: Option<HaState>,
    pub uptime_seconds: i64,
    pub last_commit: Option<DateTime<Utc>>,
    pub pending_changes: bool,
    pub alerts: Vec<DeviceAlert>,
    pub interfaces: Vec<InterfaceHealth>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeviceStatus {
    Connected,
    Disconnected,
    Degraded,
    Maintenance,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaState {
    pub state: String,
    pub peer_state: Option<String>,
    pub peer_serial: Option<String>,
    pub config_synced: bool,
    pub last_sync: Option<DateTime<Utc>>,
    pub preemptive: bool,
    pub priority: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceAlert {
    pub severity: AlertSeverity,
    pub category: String,
    pub message: String,
    pub timestamp: DateTime<Utc>,
    pub acknowledged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlertSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceHealth {
    pub name: String,
    pub state: String,
    pub speed: Option<String>,
    pub duplex: Option<String>,
    pub rx_bytes: i64,
    pub tx_bytes: i64,
    pub rx_errors: i64,
    pub tx_errors: i64,
    pub utilization: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectivityStatus {
    pub total_devices: usize,
    pub connected_devices: usize,
    pub disconnected_devices: usize,
    pub degraded_devices: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseStatus {
    pub feature: String,
    pub status: String,
    pub expires: Option<DateTime<Utc>>,
    pub quantity: Option<i32>,
    pub used: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatSummary {
    pub threats_blocked: i64,
    pub malware_detected: i64,
    pub intrusions_prevented: i64,
    pub urls_blocked: i64,
    pub data_filtering_incidents: i64,
    pub top_threats: Vec<ThreatEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatEntry {
    pub name: String,
    pub category: String,
    pub severity: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub average_latency_ms: f64,
    pub packet_loss_percent: f64,
    pub connections_per_second: i64,
    pub new_sessions_per_second: i64,
    pub ssl_decryption_load: f64,
}

// ============================================================================
// SNAPSHOT METADATA & INTEGRITY
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    pub created_by: Option<String>,
    pub commit_id: Option<String>,
    pub change_description: Option<String>,
    pub labels: Vec<String>,
    pub custom_fields: HashMap<String, String>,
    pub compressed: bool,
    pub compression_algorithm: Option<String>,
    pub original_size_bytes: usize,
    pub compressed_size_bytes: Option<usize>,
    pub encryption: Option<EncryptionInfo>,
    pub retention_policy: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub locked: bool,
    pub lock_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionInfo {
    pub algorithm: String,
    pub key_id: String,
    pub encrypted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotIntegrity {
    pub checksum_algorithm: String,
    pub checksum: String,
    pub verified_at: Option<DateTime<Utc>>,
    pub verification_status: VerificationStatus,
    pub signature: Option<String>,
    pub signed_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VerificationStatus {
    Pending,
    Verified,
    Failed,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    pub author: String,
    pub timestamp: DateTime<Utc>,
    pub content: String,
    pub annotation_type: AnnotationType,
    pub references: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnnotationType {
    Note,
    Warning,
    Approval,
    Rejection,
    ChangeRequest,
    Compliance,
    Audit,
}

// ============================================================================
// DIFF ENGINE
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigDiff {
    pub summary: DiffSummary,
    pub rule_changes: RuleChanges,
    pub object_changes: ObjectChanges,
    pub routing_changes: RoutingChanges,
    pub device_group_changes: Vec<DeviceGroupChange>,
    pub zone_changes: Vec<ZoneChange>,
    pub template_changes: Vec<TemplateChange>,
    pub nat_changes: NatChanges,
    pub health_diff: Option<HealthDiff>,
    pub impact_analysis: ImpactAnalysis,
    pub compliance_impact: ComplianceImpact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffSummary {
    pub total_changes: usize,
    pub additions: usize,
    pub modifications: usize,
    pub deletions: usize,
    pub critical_changes: usize,
    pub high_impact_changes: usize,
    pub medium_impact_changes: usize,
    pub low_impact_changes: usize,
    pub categories: HashMap<String, usize>,
    pub affected_device_groups: Vec<String>,
    pub requires_commit: bool,
    pub estimated_commit_time: Option<Duration>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleChanges {
    pub added_rules: Vec<RuleSnapshot>,
    pub removed_rules: Vec<RuleSnapshot>,
    pub modified_rules: Vec<RuleDiff>,
    pub reordered_rules: Vec<RuleReorder>,
    pub enabled_rules: Vec<RuleSnapshot>,
    pub disabled_rules: Vec<RuleSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleDiff {
    pub rule: RuleSnapshot,
    pub previous_rule: RuleSnapshot,
    pub changes: Vec<FieldChange>,
    pub impact_score: f64,
    pub impact_description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldChange {
    pub field: String,
    pub field_path: String,
    pub old_value: Value,
    pub new_value: Value,
    pub change_type: ChangeType,
    pub impact: ChangeImpact,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ChangeType {
    Added,
    Removed,
    Modified,
    Reordered,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ChangeImpact {
    Critical,
    High,
    Medium,
    Low,
    Informational,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleReorder {
    pub rule: RuleSnapshot,
    pub old_position: usize,
    pub new_position: usize,
    pub affected_rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectChanges {
    pub address_objects: ObjectChangeSet<AddressObjectSnapshot>,
    pub address_groups: ObjectChangeSet<AddressGroupSnapshot>,
    pub service_objects: ObjectChangeSet<ServiceObjectSnapshot>,
    pub service_groups: ObjectChangeSet<ServiceGroupSnapshot>,
    pub tags: ObjectChangeSet<TagSnapshot>,
    pub external_dynamic_lists: ObjectChangeSet<ExternalDynamicListSnapshot>,
    pub schedules: ObjectChangeSet<ScheduleSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectChangeSet<T> {
    pub added: Vec<T>,
    pub removed: Vec<T>,
    pub modified: Vec<ObjectDiff<T>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDiff<T> {
    pub old_object: T,
    pub new_object: T,
    pub changes: Vec<FieldChange>,
    pub dependent_rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingChanges {
    pub static_route_changes: ObjectChangeSet<StaticRouteSnapshot>,
    pub bgp_changes: Option<BgpChanges>,
    pub ospf_changes: Option<OspfChanges>,
    pub virtual_router_changes: Vec<VirtualRouterChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpChanges {
    pub enabled_changed: bool,
    pub peer_changes: ObjectChangeSet<BgpPeerSnapshot>,
    pub peer_group_changes: ObjectChangeSet<BgpPeerGroupSnapshot>,
    pub config_changes: Vec<FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OspfChanges {
    pub enabled_changed: bool,
    pub area_changes: ObjectChangeSet<OspfArea>,
    pub interface_changes: Vec<FieldChange>,
    pub config_changes: Vec<FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualRouterChange {
    pub name: String,
    pub change_type: ChangeType,
    pub changes: Vec<FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceGroupChange {
    pub device_group: String,
    pub change_type: ChangeType,
    pub changes: Vec<FieldChange>,
    pub affected_devices: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneChange {
    pub zone: String,
    pub change_type: ChangeType,
    pub changes: Vec<FieldChange>,
    pub affected_rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateChange {
    pub template: String,
    pub change_type: ChangeType,
    pub changes: Vec<FieldChange>,
    pub affected_device_groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatChanges {
    pub added_rules: Vec<NatRuleSnapshot>,
    pub removed_rules: Vec<NatRuleSnapshot>,
    pub modified_rules: Vec<NatRuleDiff>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatRuleDiff {
    pub rule: NatRuleSnapshot,
    pub previous_rule: NatRuleSnapshot,
    pub changes: Vec<FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthDiff {
    pub health_score_change: f64,
    pub new_alerts: Vec<DeviceAlert>,
    pub resolved_alerts: Vec<DeviceAlert>,
    pub device_status_changes: Vec<DeviceStatusChange>,
    pub resource_utilization_changes: Vec<ResourceUtilizationChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceStatusChange {
    pub serial: String,
    pub hostname: String,
    pub old_status: DeviceStatus,
    pub new_status: DeviceStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUtilizationChange {
    pub serial: String,
    pub hostname: String,
    pub resource: String,
    pub old_value: f64,
    pub new_value: f64,
    pub threshold_exceeded: bool,
}

// ============================================================================
// IMPACT ANALYSIS & COMPLIANCE
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAnalysis {
    pub overall_risk_score: f64,
    pub risk_level: RiskLevel,
    pub affected_services: Vec<AffectedService>,
    pub affected_users: Vec<AffectedUserGroup>,
    pub traffic_impact: TrafficImpact,
    pub rollback_complexity: RollbackComplexity,
    pub recommendations: Vec<Recommendation>,
    pub validation_results: Vec<ValidationResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RiskLevel {
    Critical,
    High,
    Medium,
    Low,
    Minimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectedService {
    pub name: String,
    pub impact_type: String,
    pub impact_description: String,
    pub affected_rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectedUserGroup {
    pub name: String,
    pub estimated_users: Option<i64>,
    pub impact_description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficImpact {
    pub may_block_traffic: bool,
    pub may_allow_new_traffic: bool,
    pub affected_zones: Vec<String>,
    pub affected_applications: Vec<String>,
    pub estimated_sessions_affected: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackComplexity {
    pub complexity_score: f64,
    pub estimated_time_minutes: i32,
    pub requires_commit: bool,
    pub has_dependent_changes: bool,
    pub blocking_issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub severity: AlertSeverity,
    pub category: String,
    pub title: String,
    pub description: String,
    pub remediation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub rule: String,
    pub check_name: String,
    pub status: ValidationStatus,
    pub message: String,
    pub details: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ValidationStatus {
    Passed,
    Failed,
    Warning,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceImpact {
    pub compliance_status: ComplianceStatus,
    pub frameworks_affected: Vec<FrameworkImpact>,
    pub new_violations: Vec<ComplianceViolation>,
    pub resolved_violations: Vec<ComplianceViolation>,
    pub unchanged_violations: Vec<ComplianceViolation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ComplianceStatus {
    Compliant,
    NonCompliant,
    PartiallyCompliant,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkImpact {
    pub framework: String,
    pub version: Option<String>,
    pub current_score: f64,
    pub previous_score: f64,
    pub affected_controls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceViolation {
    pub id: String,
    pub framework: String,
    pub control_id: String,
    pub control_name: String,
    pub severity: AlertSeverity,
    pub description: String,
    pub affected_items: Vec<String>,
    pub remediation: Option<String>,
}

// ============================================================================
// SCHEDULING & RETENTION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotSchedule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub schedule_type: ScheduleType,
    pub cron_expression: Option<String>,
    pub interval_minutes: Option<i32>,
    pub snapshot_type: SnapshotType,
    pub connection_ids: Vec<String>,
    pub device_groups: Option<Vec<String>>,
    pub retention_policy: RetentionPolicy,
    pub notification_settings: Option<NotificationSettings>,
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScheduleType {
    Cron,
    Interval,
    CommitTriggered,
    DriftTriggered,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionPolicy {
    pub name: String,
    pub enabled: bool,
    pub max_snapshots: Option<usize>,
    pub max_age_days: Option<i64>,
    pub keep_hourly: Option<i32>,
    pub keep_daily: Option<i32>,
    pub keep_weekly: Option<i32>,
    pub keep_monthly: Option<i32>,
    pub keep_yearly: Option<i32>,
    pub protect_baselines: bool,
    pub protect_compliance: bool,
    pub protect_annotated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub on_success: bool,
    pub on_failure: bool,
    pub on_drift_detected: bool,
    pub on_compliance_violation: bool,
    pub email_recipients: Vec<String>,
    pub webhook_urls: Vec<String>,
    pub slack_channels: Vec<String>,
}

// ============================================================================
// COMPLIANCE BASELINE
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceBaseline {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub snapshot_id: String,
    pub framework: String,
    pub version: Option<String>,
    pub rules: Vec<ComplianceRule>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub approved_by: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRule {
    pub id: String,
    pub control_id: String,
    pub control_name: String,
    pub description: String,
    pub severity: AlertSeverity,
    pub check_type: ComplianceCheckType,
    pub parameters: Value,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComplianceCheckType {
    RuleExists,
    RuleNotExists,
    ObjectExists,
    ObjectNotExists,
    FieldValue,
    FieldPattern,
    RuleCount,
    TagRequired,
    SecurityProfileRequired,
    LoggingRequired,
    Custom,
}

// ============================================================================
// ROLLBACK PLANNING
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackPlan {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub target_snapshot_id: String,
    pub current_snapshot_id: String,
    pub status: RollbackStatus,
    pub strategy: RollbackStrategy,
    pub steps: Vec<RollbackStep>,
    pub validation_checks: Vec<ValidationCheck>,
    pub estimated_duration_minutes: i32,
    pub risk_assessment: RiskAssessment,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub approved_by: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub executed_by: Option<String>,
    pub executed_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub result: Option<RollbackResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RollbackStatus {
    Draft,
    PendingApproval,
    Approved,
    InProgress,
    Completed,
    Failed,
    Cancelled,
    Rolled_Back,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RollbackStrategy {
    Full,           // Restore entire configuration
    Selective,      // Restore only specific changes
    Incremental,    // Apply changes in reverse order
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackStep {
    pub order: usize,
    pub name: String,
    pub description: String,
    pub step_type: RollbackStepType,
    pub target: String,
    pub action: Value,
    pub validation: Option<String>,
    pub status: StepStatus,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RollbackStepType {
    CreateObject,
    DeleteObject,
    ModifyObject,
    CreateRule,
    DeleteRule,
    ModifyRule,
    ReorderRule,
    ModifyRouting,
    ModifyZone,
    Commit,
    ValidateHealth,
    CustomScript,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum StepStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationCheck {
    pub name: String,
    pub description: String,
    pub check_type: String,
    pub parameters: Value,
    pub required: bool,
    pub status: ValidationStatus,
    pub result: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub overall_risk: RiskLevel,
    pub factors: Vec<RiskFactor>,
    pub mitigations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub name: String,
    pub severity: RiskLevel,
    pub description: String,
    pub likelihood: f64,
    pub impact: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackResult {
    pub success: bool,
    pub steps_completed: usize,
    pub steps_failed: usize,
    pub duration_seconds: i64,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub post_rollback_snapshot_id: Option<String>,
}

// ============================================================================
// DRIFT DETECTION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftReport {
    pub id: String,
    pub baseline_snapshot_id: String,
    pub current_snapshot_id: String,
    pub generated_at: DateTime<Utc>,
    pub drift_score: f64,
    pub drift_level: DriftLevel,
    pub drifts: Vec<DriftItem>,
    pub summary: DriftSummary,
    pub recommendations: Vec<Recommendation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DriftLevel {
    None,
    Minimal,
    Moderate,
    Significant,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftItem {
    pub id: String,
    pub category: String,
    pub item_type: String,
    pub item_name: String,
    pub drift_type: DriftType,
    pub severity: AlertSeverity,
    pub baseline_value: Option<Value>,
    pub current_value: Option<Value>,
    pub description: String,
    pub first_detected: DateTime<Utc>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<String>,
    pub excluded: bool,
    pub exclusion_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DriftType {
    Added,
    Removed,
    Modified,
    Unexpected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftSummary {
    pub total_drifts: usize,
    pub critical_drifts: usize,
    pub high_drifts: usize,
    pub medium_drifts: usize,
    pub low_drifts: usize,
    pub by_category: HashMap<String, usize>,
    pub by_device_group: HashMap<String, usize>,
    pub trend: DriftTrend,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DriftTrend {
    Improving,
    Stable,
    Worsening,
    Unknown,
}

// ============================================================================
// TIMEWARP ENGINE
// ============================================================================

pub struct TimewarpEngine {
    compression_level: u32,
    checksum_algorithm: String,
}

impl Default for TimewarpEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TimewarpEngine {
    pub fn new() -> Self {
        Self {
            compression_level: 6,
            checksum_algorithm: "SHA256".to_string(),
        }
    }
    
    pub fn with_compression(mut self, level: u32) -> Self {
        self.compression_level = level.min(9);
        self
    }
    
    /// Create a comprehensive configuration snapshot
    pub fn create_snapshot(
        &self,
        connection_id: &str,
        config_data: ConfigData,
        health_metrics: Option<HealthMetricsSnapshot>,
        snapshot_type: SnapshotType,
        trigger: SnapshotTrigger,
        metadata: SnapshotMetadata,
        parent_snapshot_id: Option<String>,
    ) -> Result<ConfigSnapshot> {
        let timestamp = Utc::now();
        let id = format!("snap_{}_{}", 
            connection_id.chars().take(8).collect::<String>(),
            timestamp.timestamp_millis()
        );
        
        // Calculate checksum of config data
        let config_json = serde_json::to_string(&config_data)
            .context("Failed to serialize config data")?;
        let checksum = self.calculate_checksum(config_json.as_bytes());
        
        let integrity = SnapshotIntegrity {
            checksum_algorithm: self.checksum_algorithm.clone(),
            checksum,
            verified_at: Some(timestamp),
            verification_status: VerificationStatus::Verified,
            signature: None,
            signed_by: None,
        };
        
        Ok(ConfigSnapshot {
            id,
            version: 2,
            timestamp,
            connection_id: connection_id.to_string(),
            snapshot_type,
            snapshot_trigger: trigger,
            device_group: None,
            config_data,
            health_metrics,
            metadata,
            integrity,
            annotations: Vec::new(),
            tags: Vec::new(),
            parent_snapshot_id,
            baseline_reference: None,
        })
    }
    
    /// Compare two snapshots and generate comprehensive diff
    pub fn compare_snapshots(
        &self,
        old_snapshot: &ConfigSnapshot,
        new_snapshot: &ConfigSnapshot,
    ) -> Result<ConfigDiff> {
        let rule_changes = self.compare_rules(
            &old_snapshot.config_data.rules,
            &new_snapshot.config_data.rules,
        );
        
        let object_changes = self.compare_objects(
            &old_snapshot.config_data.objects,
            &new_snapshot.config_data.objects,
        );
        
        let routing_changes = self.compare_routing(
            old_snapshot.config_data.routing.as_ref(),
            new_snapshot.config_data.routing.as_ref(),
        );
        
        let device_group_changes = self.compare_device_groups(
            &old_snapshot.config_data.device_groups,
            &new_snapshot.config_data.device_groups,
        );
        
        let zone_changes = self.compare_zones(
            &old_snapshot.config_data.zones,
            &new_snapshot.config_data.zones,
        );
        
        let template_changes = self.compare_templates(
            &old_snapshot.config_data.templates,
            &new_snapshot.config_data.templates,
        );
        
        let nat_changes = self.compare_nat_rules(
            &old_snapshot.config_data.nat_rules,
            &new_snapshot.config_data.nat_rules,
        );
        
        let health_diff = match (&old_snapshot.health_metrics, &new_snapshot.health_metrics) {
            (Some(old), Some(new)) => Some(self.compare_health(old, new)),
            _ => None,
        };
        
        // Calculate summary
        let total_changes = rule_changes.added_rules.len()
            + rule_changes.removed_rules.len()
            + rule_changes.modified_rules.len()
            + object_changes.address_objects.added.len()
            + object_changes.address_objects.removed.len()
            + object_changes.address_objects.modified.len()
            + nat_changes.added_rules.len()
            + nat_changes.removed_rules.len()
            + nat_changes.modified_rules.len();
        
        let summary = DiffSummary {
            total_changes,
            additions: rule_changes.added_rules.len() 
                + object_changes.address_objects.added.len()
                + nat_changes.added_rules.len(),
            modifications: rule_changes.modified_rules.len()
                + object_changes.address_objects.modified.len()
                + nat_changes.modified_rules.len(),
            deletions: rule_changes.removed_rules.len()
                + object_changes.address_objects.removed.len()
                + nat_changes.removed_rules.len(),
            critical_changes: 0,
            high_impact_changes: 0,
            medium_impact_changes: 0,
            low_impact_changes: total_changes,
            categories: HashMap::new(),
            affected_device_groups: self.get_affected_device_groups(&rule_changes, &device_group_changes),
            requires_commit: total_changes > 0,
            estimated_commit_time: Some(Duration::seconds(30 + (total_changes as i64 * 2))),
        };
        
        let impact_analysis = self.analyze_impact(&rule_changes, &object_changes, &routing_changes);
        let compliance_impact = self.analyze_compliance_impact(&rule_changes, &object_changes);
        
        Ok(ConfigDiff {
            summary,
            rule_changes,
            object_changes,
            routing_changes,
            device_group_changes,
            zone_changes,
            template_changes,
            nat_changes,
            health_diff,
            impact_analysis,
            compliance_impact,
        })
    }
    
    /// Detect drift from a baseline configuration
    pub fn detect_drift(
        &self,
        baseline: &ConfigSnapshot,
        current: &ConfigSnapshot,
    ) -> Result<DriftReport> {
        let diff = self.compare_snapshots(baseline, current)?;
        let mut drifts = Vec::new();
        let now = Utc::now();
        
        // Convert rule changes to drift items
        for rule in &diff.rule_changes.added_rules {
            drifts.push(DriftItem {
                id: Uuid::new_v4().to_string(),
                category: "security_rules".to_string(),
                item_type: "rule".to_string(),
                item_name: rule.name.clone(),
                drift_type: DriftType::Added,
                severity: AlertSeverity::Medium,
                baseline_value: None,
                current_value: Some(serde_json::to_value(rule).unwrap_or(Value::Null)),
                description: format!("Rule '{}' was added after baseline", rule.name),
                first_detected: now,
                acknowledged: false,
                acknowledged_by: None,
                excluded: false,
                exclusion_reason: None,
            });
        }
        
        for rule in &diff.rule_changes.removed_rules {
            drifts.push(DriftItem {
                id: Uuid::new_v4().to_string(),
                category: "security_rules".to_string(),
                item_type: "rule".to_string(),
                item_name: rule.name.clone(),
                drift_type: DriftType::Removed,
                severity: AlertSeverity::High,
                baseline_value: Some(serde_json::to_value(rule).unwrap_or(Value::Null)),
                current_value: None,
                description: format!("Rule '{}' was removed from baseline", rule.name),
                first_detected: now,
                acknowledged: false,
                acknowledged_by: None,
                excluded: false,
                exclusion_reason: None,
            });
        }
        
        for rule_diff in &diff.rule_changes.modified_rules {
            drifts.push(DriftItem {
                id: Uuid::new_v4().to_string(),
                category: "security_rules".to_string(),
                item_type: "rule".to_string(),
                item_name: rule_diff.rule.name.clone(),
                drift_type: DriftType::Modified,
                severity: if rule_diff.impact_score > 0.7 { AlertSeverity::High } else { AlertSeverity::Medium },
                baseline_value: Some(serde_json::to_value(&rule_diff.previous_rule).unwrap_or(Value::Null)),
                current_value: Some(serde_json::to_value(&rule_diff.rule).unwrap_or(Value::Null)),
                description: rule_diff.impact_description.clone(),
                first_detected: now,
                acknowledged: false,
                acknowledged_by: None,
                excluded: false,
                exclusion_reason: None,
            });
        }
        
        let drift_score = self.calculate_drift_score(&drifts);
        let drift_level = self.calculate_drift_level(drift_score);
        
        let summary = DriftSummary {
            total_drifts: drifts.len(),
            critical_drifts: drifts.iter().filter(|d| d.severity == AlertSeverity::Critical).count(),
            high_drifts: drifts.iter().filter(|d| d.severity == AlertSeverity::High).count(),
            medium_drifts: drifts.iter().filter(|d| d.severity == AlertSeverity::Medium).count(),
            low_drifts: drifts.iter().filter(|d| d.severity == AlertSeverity::Low).count(),
            by_category: drifts.iter()
                .fold(HashMap::new(), |mut acc, d| {
                    *acc.entry(d.category.clone()).or_insert(0) += 1;
                    acc
                }),
            by_device_group: HashMap::new(),
            trend: DriftTrend::Unknown,
        };
        
        Ok(DriftReport {
            id: Uuid::new_v4().to_string(),
            baseline_snapshot_id: baseline.id.clone(),
            current_snapshot_id: current.id.clone(),
            generated_at: now,
            drift_score,
            drift_level,
            drifts,
            summary,
            recommendations: Vec::new(),
        })
    }
    
    /// Generate a rollback plan
    pub fn generate_rollback_plan(
        &self,
        target_snapshot: &ConfigSnapshot,
        current_snapshot: &ConfigSnapshot,
        strategy: RollbackStrategy,
        created_by: &str,
    ) -> Result<RollbackPlan> {
        let diff = self.compare_snapshots(target_snapshot, current_snapshot)?;
        let mut steps = Vec::new();
        let mut order = 0usize;
        
        match strategy {
            RollbackStrategy::Full => {
                // Generate steps to restore entire configuration
                steps.push(RollbackStep {
                    order: { order += 1; order },
                    name: "Create emergency snapshot".to_string(),
                    description: "Create snapshot before rollback".to_string(),
                    step_type: RollbackStepType::CustomScript,
                    target: "system".to_string(),
                    action: serde_json::json!({"action": "create_snapshot", "type": "emergency"}),
                    validation: None,
                    status: StepStatus::Pending,
                    started_at: None,
                    completed_at: None,
                    error: None,
                });
            }
            RollbackStrategy::Selective | RollbackStrategy::Incremental => {
                // Reverse the changes
                for rule in &diff.rule_changes.added_rules {
                    steps.push(RollbackStep {
                        order: { order += 1; order },
                        name: format!("Delete rule: {}", rule.name),
                        description: format!("Remove rule '{}' added after target snapshot", rule.name),
                        step_type: RollbackStepType::DeleteRule,
                        target: rule.uuid.clone(),
                        action: serde_json::json!({"rule_uuid": rule.uuid, "device_group": rule.device_group}),
                        validation: Some(format!("Verify rule '{}' is deleted", rule.name)),
                        status: StepStatus::Pending,
                        started_at: None,
                        completed_at: None,
                        error: None,
                    });
                }
                
                for rule in &diff.rule_changes.removed_rules {
                    steps.push(RollbackStep {
                        order: { order += 1; order },
                        name: format!("Restore rule: {}", rule.name),
                        description: format!("Recreate rule '{}' that was in target snapshot", rule.name),
                        step_type: RollbackStepType::CreateRule,
                        target: rule.uuid.clone(),
                        action: serde_json::to_value(rule).unwrap_or(Value::Null),
                        validation: Some(format!("Verify rule '{}' is created", rule.name)),
                        status: StepStatus::Pending,
                        started_at: None,
                        completed_at: None,
                        error: None,
                    });
                }
                
                for rule_diff in &diff.rule_changes.modified_rules {
                    steps.push(RollbackStep {
                        order: { order += 1; order },
                        name: format!("Restore rule: {}", rule_diff.previous_rule.name),
                        description: format!("Revert rule '{}' to target snapshot state", rule_diff.previous_rule.name),
                        step_type: RollbackStepType::ModifyRule,
                        target: rule_diff.previous_rule.uuid.clone(),
                        action: serde_json::to_value(&rule_diff.previous_rule).unwrap_or(Value::Null),
                        validation: Some(format!("Verify rule '{}' is reverted", rule_diff.previous_rule.name)),
                        status: StepStatus::Pending,
                        started_at: None,
                        completed_at: None,
                        error: None,
                    });
                }
            }
        }
        
        // Add commit step
        steps.push(RollbackStep {
            order: { order += 1; order },
            name: "Commit changes".to_string(),
            description: "Commit all rollback changes to Panorama".to_string(),
            step_type: RollbackStepType::Commit,
            target: "panorama".to_string(),
            action: serde_json::json!({"type": "commit", "force": false}),
            validation: Some("Verify commit successful".to_string()),
            status: StepStatus::Pending,
            started_at: None,
            completed_at: None,
            error: None,
        });
        
        // Add health validation
        steps.push(RollbackStep {
            order: { order += 1; order },
            name: "Validate system health".to_string(),
            description: "Verify all devices are healthy after rollback".to_string(),
            step_type: RollbackStepType::ValidateHealth,
            target: "all_devices".to_string(),
            action: serde_json::json!({"check": "health", "min_score": 80}),
            validation: Some("All devices healthy".to_string()),
            status: StepStatus::Pending,
            started_at: None,
            completed_at: None,
            error: None,
        });
        
        let estimated_duration = 5 + (steps.len() as i32 * 2);
        
        let risk_assessment = RiskAssessment {
            overall_risk: if diff.summary.total_changes > 50 { RiskLevel::High } 
                else if diff.summary.total_changes > 20 { RiskLevel::Medium }
                else { RiskLevel::Low },
            factors: vec![
                RiskFactor {
                    name: "Change volume".to_string(),
                    severity: if diff.summary.total_changes > 50 { RiskLevel::High } else { RiskLevel::Low },
                    description: format!("{} changes to rollback", diff.summary.total_changes),
                    likelihood: 0.5,
                    impact: 0.7,
                },
            ],
            mitigations: vec![
                "Emergency snapshot created before rollback".to_string(),
                "Health validation after completion".to_string(),
            ],
        };
        
        Ok(RollbackPlan {
            id: Uuid::new_v4().to_string(),
            name: format!("Rollback to {}", target_snapshot.timestamp.format("%Y-%m-%d %H:%M")),
            description: Some(format!("Rollback from {} to {}", 
                current_snapshot.timestamp.format("%Y-%m-%d %H:%M"),
                target_snapshot.timestamp.format("%Y-%m-%d %H:%M"))),
            target_snapshot_id: target_snapshot.id.clone(),
            current_snapshot_id: current_snapshot.id.clone(),
            status: RollbackStatus::Draft,
            strategy,
            steps,
            validation_checks: Vec::new(),
            estimated_duration_minutes: estimated_duration,
            risk_assessment,
            created_by: created_by.to_string(),
            created_at: Utc::now(),
            approved_by: None,
            approved_at: None,
            executed_by: None,
            executed_at: None,
            completed_at: None,
            result: None,
        })
    }
    
    /// Compress snapshot data
    pub fn compress_data(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::new(self.compression_level));
        encoder.write_all(data)?;
        encoder.finish().context("Failed to compress data")
    }
    
    /// Decompress snapshot data
    pub fn decompress_data(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut decoder = GzDecoder::new(data);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed)?;
        Ok(decompressed)
    }
    
    /// Verify snapshot integrity
    pub fn verify_integrity(&self, snapshot: &ConfigSnapshot) -> Result<bool> {
        let config_json = serde_json::to_string(&snapshot.config_data)
            .context("Failed to serialize config data")?;
        let calculated_checksum = self.calculate_checksum(config_json.as_bytes());
        Ok(calculated_checksum == snapshot.integrity.checksum)
    }
    
    // ========================================================================
    // PRIVATE HELPER METHODS
    // ========================================================================
    
    fn calculate_checksum(&self, data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }
    
    fn compare_rules(&self, old_rules: &[RuleSnapshot], new_rules: &[RuleSnapshot]) -> RuleChanges {
        let old_map: HashMap<&str, &RuleSnapshot> = old_rules.iter()
            .map(|r| (r.uuid.as_str(), r))
            .collect();
        let new_map: HashMap<&str, &RuleSnapshot> = new_rules.iter()
            .map(|r| (r.uuid.as_str(), r))
            .collect();
        
        let mut added_rules = Vec::new();
        let mut removed_rules = Vec::new();
        let mut modified_rules = Vec::new();
        let mut reordered_rules = Vec::new();
        let mut enabled_rules = Vec::new();
        let mut disabled_rules = Vec::new();
        
        // Find added rules
        for (uuid, rule) in &new_map {
            if !old_map.contains_key(*uuid) {
                added_rules.push((*rule).clone());
            }
        }
        
        // Find removed rules
        for (uuid, rule) in &old_map {
            if !new_map.contains_key(*uuid) {
                removed_rules.push((*rule).clone());
            }
        }
        
        // Find modified rules
        for (uuid, new_rule) in &new_map {
            if let Some(old_rule) = old_map.get(*uuid) {
                let changes = self.compare_rule_fields(old_rule, new_rule);
                if !changes.is_empty() {
                    let impact_score = self.calculate_rule_impact(&changes);
                    modified_rules.push(RuleDiff {
                        rule: (*new_rule).clone(),
                        previous_rule: (*old_rule).clone(),
                        changes,
                        impact_score,
                        impact_description: format!("Rule modified with impact score {:.2}", impact_score),
                    });
                }
                
                // Check for position changes
                if old_rule.position != new_rule.position {
                    reordered_rules.push(RuleReorder {
                        rule: (*new_rule).clone(),
                        old_position: old_rule.position,
                        new_position: new_rule.position,
                        affected_rules: Vec::new(),
                    });
                }
                
                // Check for enabled/disabled changes
                if old_rule.disabled && !new_rule.disabled {
                    enabled_rules.push((*new_rule).clone());
                } else if !old_rule.disabled && new_rule.disabled {
                    disabled_rules.push((*new_rule).clone());
                }
            }
        }
        
        RuleChanges {
            added_rules,
            removed_rules,
            modified_rules,
            reordered_rules,
            enabled_rules,
            disabled_rules,
        }
    }
    
    fn compare_rule_fields(&self, old: &RuleSnapshot, new: &RuleSnapshot) -> Vec<FieldChange> {
        let mut changes = Vec::new();
        
        macro_rules! check_field {
            ($field:ident, $path:expr) => {
                if old.$field != new.$field {
                    changes.push(FieldChange {
                        field: stringify!($field).to_string(),
                        field_path: $path.to_string(),
                        old_value: serde_json::to_value(&old.$field).unwrap_or(Value::Null),
                        new_value: serde_json::to_value(&new.$field).unwrap_or(Value::Null),
                        change_type: ChangeType::Modified,
                        impact: self.assess_field_impact(stringify!($field)),
                    });
                }
            };
        }
        
        check_field!(name, "rule.name");
        check_field!(action, "rule.action");
        check_field!(source_zones, "rule.source_zones");
        check_field!(destination_zones, "rule.destination_zones");
        check_field!(source_addresses, "rule.source_addresses");
        check_field!(destination_addresses, "rule.destination_addresses");
        check_field!(services, "rule.services");
        check_field!(applications, "rule.applications");
        check_field!(disabled, "rule.disabled");
        check_field!(log_start, "rule.log_start");
        check_field!(log_end, "rule.log_end");
        check_field!(tags, "rule.tags");
        
        changes
    }
    
    fn assess_field_impact(&self, field: &str) -> ChangeImpact {
        match field {
            "action" => ChangeImpact::Critical,
            "source_zones" | "destination_zones" => ChangeImpact::High,
            "source_addresses" | "destination_addresses" => ChangeImpact::High,
            "services" | "applications" => ChangeImpact::Medium,
            "disabled" => ChangeImpact::High,
            "log_start" | "log_end" => ChangeImpact::Low,
            "tags" | "description" => ChangeImpact::Informational,
            _ => ChangeImpact::Medium,
        }
    }
    
    fn calculate_rule_impact(&self, changes: &[FieldChange]) -> f64 {
        let mut score = 0.0;
        for change in changes {
            score += match change.impact {
                ChangeImpact::Critical => 1.0,
                ChangeImpact::High => 0.8,
                ChangeImpact::Medium => 0.5,
                ChangeImpact::Low => 0.2,
                ChangeImpact::Informational => 0.1,
            };
        }
        (score / changes.len() as f64).min(1.0)
    }
    
    fn compare_objects(&self, old: &ObjectsSnapshot, new: &ObjectsSnapshot) -> ObjectChanges {
        ObjectChanges {
            address_objects: self.compare_object_set(&old.address_objects, &new.address_objects, |o| o.name.clone()),
            address_groups: self.compare_object_set(&old.address_groups, &new.address_groups, |o| o.name.clone()),
            service_objects: self.compare_object_set(&old.service_objects, &new.service_objects, |o| o.name.clone()),
            service_groups: self.compare_object_set(&old.service_groups, &new.service_groups, |o| o.name.clone()),
            tags: self.compare_object_set(&old.tags, &new.tags, |o| o.name.clone()),
            external_dynamic_lists: self.compare_object_set(&old.external_dynamic_lists, &new.external_dynamic_lists, |o| o.name.clone()),
            schedules: self.compare_object_set(&old.schedules, &new.schedules, |o| o.name.clone()),
        }
    }
    
    fn compare_object_set<T, F>(&self, old: &[T], new: &[T], key_fn: F) -> ObjectChangeSet<T>
    where
        T: Clone + Serialize + PartialEq,
        F: Fn(&T) -> String,
    {
        let old_map: HashMap<String, &T> = old.iter().map(|o| (key_fn(o), o)).collect();
        let new_map: HashMap<String, &T> = new.iter().map(|o| (key_fn(o), o)).collect();
        
        let added: Vec<T> = new_map.iter()
            .filter(|(k, _)| !old_map.contains_key(*k))
            .map(|(_, v)| (*v).clone())
            .collect();
        
        let removed: Vec<T> = old_map.iter()
            .filter(|(k, _)| !new_map.contains_key(*k))
            .map(|(_, v)| (*v).clone())
            .collect();
        
        let modified: Vec<ObjectDiff<T>> = new_map.iter()
            .filter_map(|(k, new_obj)| {
                old_map.get(k).and_then(|old_obj| {
                    if *old_obj != *new_obj {
                        Some(ObjectDiff {
                            old_object: (*old_obj).clone(),
                            new_object: (*new_obj).clone(),
                            changes: Vec::new(), // Would need deep comparison
                            dependent_rules: Vec::new(),
                        })
                    } else {
                        None
                    }
                })
            })
            .collect();
        
        ObjectChangeSet { added, removed, modified }
    }
    
    fn compare_routing(&self, old: Option<&RoutingSnapshot>, new: Option<&RoutingSnapshot>) -> RoutingChanges {
        let empty_routes = Vec::new();
        let old_routes = old.map(|r| &r.static_routes).unwrap_or(&empty_routes);
        let new_routes = new.map(|r| &r.static_routes).unwrap_or(&empty_routes);
        
        RoutingChanges {
            static_route_changes: self.compare_object_set(old_routes, new_routes, |r| r.name.clone()),
            bgp_changes: None,
            ospf_changes: None,
            virtual_router_changes: Vec::new(),
        }
    }
    
    fn compare_device_groups(&self, old: &[DeviceGroupSnapshot], new: &[DeviceGroupSnapshot]) -> Vec<DeviceGroupChange> {
        let old_map: HashMap<&str, &DeviceGroupSnapshot> = old.iter()
            .map(|dg| (dg.name.as_str(), dg))
            .collect();
        let new_map: HashMap<&str, &DeviceGroupSnapshot> = new.iter()
            .map(|dg| (dg.name.as_str(), dg))
            .collect();
        
        let mut changes = Vec::new();
        
        for (name, new_dg) in &new_map {
            if !old_map.contains_key(*name) {
                changes.push(DeviceGroupChange {
                    device_group: name.to_string(),
                    change_type: ChangeType::Added,
                    changes: Vec::new(),
                    affected_devices: new_dg.devices.iter().map(|d| d.serial.clone()).collect(),
                });
            }
        }
        
        for (name, _) in &old_map {
            if !new_map.contains_key(*name) {
                changes.push(DeviceGroupChange {
                    device_group: name.to_string(),
                    change_type: ChangeType::Removed,
                    changes: Vec::new(),
                    affected_devices: Vec::new(),
                });
            }
        }
        
        changes
    }
    
    fn compare_zones(&self, old: &[ZoneSnapshot], new: &[ZoneSnapshot]) -> Vec<ZoneChange> {
        let old_map: HashMap<&str, &ZoneSnapshot> = old.iter()
            .map(|z| (z.name.as_str(), z))
            .collect();
        let new_map: HashMap<&str, &ZoneSnapshot> = new.iter()
            .map(|z| (z.name.as_str(), z))
            .collect();
        
        let mut changes = Vec::new();
        
        for (name, _) in &new_map {
            if !old_map.contains_key(*name) {
                changes.push(ZoneChange {
                    zone: name.to_string(),
                    change_type: ChangeType::Added,
                    changes: Vec::new(),
                    affected_rules: Vec::new(),
                });
            }
        }
        
        for (name, _) in &old_map {
            if !new_map.contains_key(*name) {
                changes.push(ZoneChange {
                    zone: name.to_string(),
                    change_type: ChangeType::Removed,
                    changes: Vec::new(),
                    affected_rules: Vec::new(),
                });
            }
        }
        
        changes
    }
    
    fn compare_templates(&self, old: &[TemplateSnapshot], new: &[TemplateSnapshot]) -> Vec<TemplateChange> {
        let old_map: HashMap<&str, &TemplateSnapshot> = old.iter()
            .map(|t| (t.name.as_str(), t))
            .collect();
        let new_map: HashMap<&str, &TemplateSnapshot> = new.iter()
            .map(|t| (t.name.as_str(), t))
            .collect();
        
        let mut changes = Vec::new();
        
        for (name, _) in &new_map {
            if !old_map.contains_key(*name) {
                changes.push(TemplateChange {
                    template: name.to_string(),
                    change_type: ChangeType::Added,
                    changes: Vec::new(),
                    affected_device_groups: Vec::new(),
                });
            }
        }
        
        for (name, _) in &old_map {
            if !new_map.contains_key(*name) {
                changes.push(TemplateChange {
                    template: name.to_string(),
                    change_type: ChangeType::Removed,
                    changes: Vec::new(),
                    affected_device_groups: Vec::new(),
                });
            }
        }
        
        changes
    }
    
    fn compare_nat_rules(&self, old: &[NatRuleSnapshot], new: &[NatRuleSnapshot]) -> NatChanges {
        let old_map: HashMap<&str, &NatRuleSnapshot> = old.iter()
            .map(|r| (r.name.as_str(), r))
            .collect();
        let new_map: HashMap<&str, &NatRuleSnapshot> = new.iter()
            .map(|r| (r.name.as_str(), r))
            .collect();
        
        let added_rules: Vec<NatRuleSnapshot> = new_map.iter()
            .filter(|(k, _)| !old_map.contains_key(*k))
            .map(|(_, v)| (*v).clone())
            .collect();
        
        let removed_rules: Vec<NatRuleSnapshot> = old_map.iter()
            .filter(|(k, _)| !new_map.contains_key(*k))
            .map(|(_, v)| (*v).clone())
            .collect();
        
        NatChanges {
            added_rules,
            removed_rules,
            modified_rules: Vec::new(),
        }
    }
    
    fn compare_health(&self, old: &HealthMetricsSnapshot, new: &HealthMetricsSnapshot) -> HealthDiff {
        let mut device_status_changes = Vec::new();
        let mut resource_changes = Vec::new();
        
        let old_devices: HashMap<&str, &DeviceHealthSnapshot> = old.devices.iter()
            .map(|d| (d.serial.as_str(), d))
            .collect();
        
        for new_device in &new.devices {
            if let Some(old_device) = old_devices.get(new_device.serial.as_str()) {
                if old_device.status != new_device.status {
                    device_status_changes.push(DeviceStatusChange {
                        serial: new_device.serial.clone(),
                        hostname: new_device.hostname.clone(),
                        old_status: old_device.status.clone(),
                        new_status: new_device.status.clone(),
                    });
                }
                
                let cpu_change = (new_device.cpu_usage - old_device.cpu_usage).abs();
                if cpu_change > 10.0 {
                    resource_changes.push(ResourceUtilizationChange {
                        serial: new_device.serial.clone(),
                        hostname: new_device.hostname.clone(),
                        resource: "cpu".to_string(),
                        old_value: old_device.cpu_usage,
                        new_value: new_device.cpu_usage,
                        threshold_exceeded: new_device.cpu_usage > 80.0,
                    });
                }
            }
        }
        
        HealthDiff {
            health_score_change: new.overall_health_score - old.overall_health_score,
            new_alerts: Vec::new(),
            resolved_alerts: Vec::new(),
            device_status_changes,
            resource_utilization_changes: resource_changes,
        }
    }
    
    fn get_affected_device_groups(&self, rule_changes: &RuleChanges, dg_changes: &[DeviceGroupChange]) -> Vec<String> {
        let mut affected = HashSet::new();
        
        for rule in &rule_changes.added_rules {
            affected.insert(rule.device_group.clone());
        }
        for rule in &rule_changes.removed_rules {
            affected.insert(rule.device_group.clone());
        }
        for diff in &rule_changes.modified_rules {
            affected.insert(diff.rule.device_group.clone());
        }
        for change in dg_changes {
            affected.insert(change.device_group.clone());
        }
        
        affected.into_iter().collect()
    }
    
    fn analyze_impact(&self, rule_changes: &RuleChanges, object_changes: &ObjectChanges, _routing_changes: &RoutingChanges) -> ImpactAnalysis {
        let mut risk_score = 0.0;
        
        // Calculate risk based on changes
        risk_score += rule_changes.added_rules.len() as f64 * 0.3;
        risk_score += rule_changes.removed_rules.len() as f64 * 0.5;
        risk_score += rule_changes.modified_rules.iter()
            .map(|r| r.impact_score)
            .sum::<f64>();
        
        let risk_level = if risk_score > 10.0 { RiskLevel::Critical }
            else if risk_score > 5.0 { RiskLevel::High }
            else if risk_score > 2.0 { RiskLevel::Medium }
            else if risk_score > 0.5 { RiskLevel::Low }
            else { RiskLevel::Minimal };
        
        let may_block = rule_changes.removed_rules.iter()
            .any(|r| r.action == "allow")
            || rule_changes.modified_rules.iter()
                .any(|r| r.changes.iter().any(|c| c.field == "action"));
        
        let may_allow = rule_changes.added_rules.iter()
            .any(|r| r.action == "allow")
            || rule_changes.removed_rules.iter()
                .any(|r| r.action == "deny");
        
        ImpactAnalysis {
            overall_risk_score: risk_score,
            risk_level,
            affected_services: Vec::new(),
            affected_users: Vec::new(),
            traffic_impact: TrafficImpact {
                may_block_traffic: may_block,
                may_allow_new_traffic: may_allow,
                affected_zones: Vec::new(),
                affected_applications: Vec::new(),
                estimated_sessions_affected: None,
            },
            rollback_complexity: RollbackComplexity {
                complexity_score: (rule_changes.added_rules.len() + rule_changes.removed_rules.len() + rule_changes.modified_rules.len()) as f64 * 0.1,
                estimated_time_minutes: 5 + (rule_changes.modified_rules.len() as i32 * 2),
                requires_commit: true,
                has_dependent_changes: !object_changes.address_objects.modified.is_empty(),
                blocking_issues: Vec::new(),
            },
            recommendations: Vec::new(),
            validation_results: Vec::new(),
        }
    }
    
    fn analyze_compliance_impact(&self, _rule_changes: &RuleChanges, _object_changes: &ObjectChanges) -> ComplianceImpact {
        ComplianceImpact {
            compliance_status: ComplianceStatus::Unknown,
            frameworks_affected: Vec::new(),
            new_violations: Vec::new(),
            resolved_violations: Vec::new(),
            unchanged_violations: Vec::new(),
        }
    }
    
    fn calculate_drift_score(&self, drifts: &[DriftItem]) -> f64 {
        let mut score = 0.0;
        for drift in drifts {
            score += match drift.severity {
                AlertSeverity::Critical => 10.0,
                AlertSeverity::High => 5.0,
                AlertSeverity::Medium => 2.0,
                AlertSeverity::Low => 1.0,
                AlertSeverity::Info => 0.5,
            };
        }
        (score / 100.0_f64).min(1.0_f64)
    }
    
    fn calculate_drift_level(&self, score: f64) -> DriftLevel {
        if score < 0.01 { DriftLevel::None }
        else if score < 0.1 { DriftLevel::Minimal }
        else if score < 0.3 { DriftLevel::Moderate }
        else if score < 0.6 { DriftLevel::Significant }
        else { DriftLevel::Critical }
    }
}

// ============================================================================
// UTILITY FUNCTIONS
// ============================================================================

/// Export snapshot to JSON format
pub fn export_snapshot_json(snapshot: &ConfigSnapshot) -> Result<String> {
    serde_json::to_string_pretty(snapshot).context("Failed to serialize snapshot")
}

/// Import snapshot from JSON format
pub fn import_snapshot_json(json: &str) -> Result<ConfigSnapshot> {
    serde_json::from_str(json).context("Failed to deserialize snapshot")
}

/// Generate a diff report as markdown
pub fn generate_diff_report_markdown(diff: &ConfigDiff) -> String {
    let mut report = String::new();
    
    report.push_str("# Configuration Diff Report\n\n");
    report.push_str("## Summary\n\n");
    report.push_str(&format!("- **Total Changes:** {}\n", diff.summary.total_changes));
    report.push_str(&format!("- **Additions:** {}\n", diff.summary.additions));
    report.push_str(&format!("- **Modifications:** {}\n", diff.summary.modifications));
    report.push_str(&format!("- **Deletions:** {}\n", diff.summary.deletions));
    report.push_str(&format!("- **Risk Level:** {:?}\n\n", diff.impact_analysis.risk_level));
    
    if !diff.rule_changes.added_rules.is_empty() {
        report.push_str("## Added Rules\n\n");
        for rule in &diff.rule_changes.added_rules {
            report.push_str(&format!("- **{}** ({}) - Action: {}\n", rule.name, rule.device_group, rule.action));
        }
        report.push('\n');
    }
    
    if !diff.rule_changes.removed_rules.is_empty() {
        report.push_str("## Removed Rules\n\n");
        for rule in &diff.rule_changes.removed_rules {
            report.push_str(&format!("- **{}** ({}) - Action: {}\n", rule.name, rule.device_group, rule.action));
        }
        report.push('\n');
    }
    
    if !diff.rule_changes.modified_rules.is_empty() {
        report.push_str("## Modified Rules\n\n");
        for rule_diff in &diff.rule_changes.modified_rules {
            report.push_str(&format!("### {}\n\n", rule_diff.rule.name));
            for change in &rule_diff.changes {
                report.push_str(&format!("- **{}**: {} → {}\n", 
                    change.field, 
                    change.old_value, 
                    change.new_value
                ));
            }
            report.push('\n');
        }
    }
    
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_snapshot_creation() {
        let engine = TimewarpEngine::new();
        let config_data = ConfigData {
            device_groups: Vec::new(),
            rules: Vec::new(),
            objects: ObjectsSnapshot {
                address_objects: Vec::new(),
                address_groups: Vec::new(),
                service_objects: Vec::new(),
                service_groups: Vec::new(),
                application_groups: Vec::new(),
                application_filters: Vec::new(),
                tags: Vec::new(),
                regions: Vec::new(),
                dynamic_user_groups: Vec::new(),
                external_dynamic_lists: Vec::new(),
                schedules: Vec::new(),
                security_profile_groups: Vec::new(),
            },
            routing: None,
            templates: Vec::new(),
            zones: Vec::new(),
            interfaces: Vec::new(),
            nat_rules: Vec::new(),
            qos_policies: Vec::new(),
            decryption_rules: Vec::new(),
            authentication_policies: Vec::new(),
            log_forwarding: Vec::new(),
            global_settings: GlobalSettingsSnapshot {
                hostname: "test".to_string(),
                domain: None,
                dns_servers: Vec::new(),
                ntp_servers: Vec::new(),
                timezone: None,
                login_banner: None,
                management_interface: None,
                update_schedule: None,
            },
        };
        
        let metadata = SnapshotMetadata {
            created_by: Some("test".to_string()),
            commit_id: None,
            change_description: None,
            labels: Vec::new(),
            custom_fields: HashMap::new(),
            compressed: false,
            compression_algorithm: None,
            original_size_bytes: 0,
            compressed_size_bytes: None,
            encryption: None,
            retention_policy: None,
            expires_at: None,
            locked: false,
            lock_reason: None,
        };
        
        let trigger = SnapshotTrigger::UserInitiated {
            user_id: "test".to_string(),
            reason: Some("Test snapshot".to_string()),
        };
        
        let snapshot = engine.create_snapshot(
            "conn-123",
            config_data,
            None,
            SnapshotType::Manual,
            trigger,
            metadata,
            None,
        ).unwrap();
        
        assert!(snapshot.id.starts_with("snap_"));
        assert_eq!(snapshot.snapshot_type, SnapshotType::Manual);
        assert!(engine.verify_integrity(&snapshot).unwrap());
    }
    
    #[test]
    fn test_compression() {
        let engine = TimewarpEngine::new().with_compression(6);
        let data = b"Hello, World! This is test data for compression.".repeat(100);
        
        let compressed = engine.compress_data(&data).unwrap();
        assert!(compressed.len() < data.len());
        
        let decompressed = engine.decompress_data(&compressed).unwrap();
        assert_eq!(decompressed, data);
    }
}