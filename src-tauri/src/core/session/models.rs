//! Session data models

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::core::findings::Finding;
use crate::core::scoring::HealthScore;

/// Severity levels for findings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl Severity {
    pub fn weight(&self) -> f64 {
        match self {
            Severity::Critical => 50.0,
            Severity::High => 25.0,
            Severity::Medium => 10.0,
            Severity::Low => 5.0,
            Severity::Info => 0.0,
        }
    }
}

/// Diagnostic bucket types - 46 buckets across 8 tiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BucketType {
    // Tier 1: Critical Infrastructure
    IdentityEnvironment,
    FastLoop,
    HaStateDetail,
    ChassisHealth,
    ManagementPlane,
    DataplaneDeepDive,
    // Tier 2: Network Infrastructure
    InterfacePhysical,
    InterfaceLogical,
    AggregateLacp,
    RoutingAdvanced,
    BgpNeighbors,
    OspfAdjacency,
    StaticRouteValidation,
    // Tier 3: Security Services
    SecurityPolicy,
    NatPolicy,
    AppIdEngine,
    ContentIdEngine,
    ThreatPrevention,
    UrlFiltering,
    WildfireStatus,
    SslDecryption,
    DecryptionExclusions,
    DosProtection,
    ZoneProtection,
    DataFiltering,
    // Tier 4: VPN Services
    GlobalProtectAuth,
    GlobalProtectDeep,
    GlobalProtectClientless,
    VpnTunnels,
    IkeGateway,
    SiteToSiteVpn,
    // Tier 5: Identity & Access
    UserIdMapping,
    UserIdRedistribution,
    GroupMapping,
    AuthenticationServers,
    // Tier 6: Logging & Monitoring
    LoggingPressure,
    LogForwarding,
    SnmpSyslog,
    // Tier 7: Advanced Features
    DnsProxy,
    CertificateHealth,
    SdWan,
    QosStatus,
    IoTSecurity,
    // Tier 8: Cloud & Virtualization
    VmSeriesHealth,
    CloudConnectivity,
    PanoramaConnection,
}

impl BucketType {
    /// Get the tier number (1-8)
    pub fn tier(&self) -> u8 {
        match self {
            // Tier 1
            BucketType::IdentityEnvironment
            | BucketType::FastLoop
            | BucketType::HaStateDetail
            | BucketType::ChassisHealth
            | BucketType::ManagementPlane
            | BucketType::DataplaneDeepDive => 1,
            // Tier 2
            BucketType::InterfacePhysical
            | BucketType::InterfaceLogical
            | BucketType::AggregateLacp
            | BucketType::RoutingAdvanced
            | BucketType::BgpNeighbors
            | BucketType::OspfAdjacency
            | BucketType::StaticRouteValidation => 2,
            // Tier 3
            BucketType::SecurityPolicy
            | BucketType::NatPolicy
            | BucketType::AppIdEngine
            | BucketType::ContentIdEngine
            | BucketType::ThreatPrevention
            | BucketType::UrlFiltering
            | BucketType::WildfireStatus
            | BucketType::SslDecryption
            | BucketType::DecryptionExclusions
            | BucketType::DosProtection
            | BucketType::ZoneProtection
            | BucketType::DataFiltering => 3,
            // Tier 4
            BucketType::GlobalProtectAuth
            | BucketType::GlobalProtectDeep
            | BucketType::GlobalProtectClientless
            | BucketType::VpnTunnels
            | BucketType::IkeGateway
            | BucketType::SiteToSiteVpn => 4,
            // Tier 5
            BucketType::UserIdMapping
            | BucketType::UserIdRedistribution
            | BucketType::GroupMapping
            | BucketType::AuthenticationServers => 5,
            // Tier 6
            BucketType::LoggingPressure
            | BucketType::LogForwarding
            | BucketType::SnmpSyslog => 6,
            // Tier 7
            BucketType::DnsProxy
            | BucketType::CertificateHealth
            | BucketType::SdWan
            | BucketType::QosStatus
            | BucketType::IoTSecurity => 7,
            // Tier 8
            BucketType::VmSeriesHealth
            | BucketType::CloudConnectivity
            | BucketType::PanoramaConnection => 8,
        }
    }

    /// Get tier name
    pub fn tier_name(&self) -> &'static str {
        match self.tier() {
            1 => "Critical Infrastructure",
            2 => "Network Infrastructure",
            3 => "Security Services",
            4 => "VPN Services",
            5 => "Identity & Access",
            6 => "Logging & Monitoring",
            7 => "Advanced Features",
            8 => "Cloud & Virtualization",
            _ => "Unknown",
        }
    }

    /// Get all bucket types
    pub fn all() -> Vec<BucketType> {
        vec![
            BucketType::IdentityEnvironment,
            BucketType::FastLoop,
            BucketType::HaStateDetail,
            BucketType::ChassisHealth,
            BucketType::ManagementPlane,
            BucketType::DataplaneDeepDive,
            BucketType::InterfacePhysical,
            BucketType::InterfaceLogical,
            BucketType::AggregateLacp,
            BucketType::RoutingAdvanced,
            BucketType::BgpNeighbors,
            BucketType::OspfAdjacency,
            BucketType::StaticRouteValidation,
            BucketType::SecurityPolicy,
            BucketType::NatPolicy,
            BucketType::AppIdEngine,
            BucketType::ContentIdEngine,
            BucketType::ThreatPrevention,
            BucketType::UrlFiltering,
            BucketType::WildfireStatus,
            BucketType::SslDecryption,
            BucketType::DecryptionExclusions,
            BucketType::DosProtection,
            BucketType::ZoneProtection,
            BucketType::DataFiltering,
            BucketType::GlobalProtectAuth,
            BucketType::GlobalProtectDeep,
            BucketType::GlobalProtectClientless,
            BucketType::VpnTunnels,
            BucketType::IkeGateway,
            BucketType::SiteToSiteVpn,
            BucketType::UserIdMapping,
            BucketType::UserIdRedistribution,
            BucketType::GroupMapping,
            BucketType::AuthenticationServers,
            BucketType::LoggingPressure,
            BucketType::LogForwarding,
            BucketType::SnmpSyslog,
            BucketType::DnsProxy,
            BucketType::CertificateHealth,
            BucketType::SdWan,
            BucketType::QosStatus,
            BucketType::IoTSecurity,
            BucketType::VmSeriesHealth,
            BucketType::CloudConnectivity,
            BucketType::PanoramaConnection,
        ]
    }
}

/// Session status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionStatus {
    Initializing,
    Connecting,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

/// System identity information
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemIdentity {
    pub hostname: Option<String>,
    pub serial: Option<String>,
    pub model: Option<String>,
    pub version: Option<String>,
    pub uptime: Option<String>,
}

/// Execution status for commands
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionStatus {
    Success,
    Failed,
    Timeout,
    ConnectionError,
    ParseError,
}

/// Result of a command execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub command_id: String,
    pub command: String,
    pub executed_at: DateTime<Utc>,
    pub duration_ms: u64,
    pub raw_output: String,
    pub parsed_data: Option<serde_json::Value>,
    pub execution_status: ExecutionStatus,
    pub error_message: Option<String>,
    pub findings: Vec<Finding>,
}

/// Bucket execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BucketExecution {
    pub bucket_type: BucketType,
    pub execution_number: u32,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub command_results: Vec<CommandResult>,
    pub bucket_findings: Vec<Finding>,
    pub triggered_by: Option<String>,
}

/// Complete diagnostic session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticSession {
    pub id: String,
    pub firewall_host: String,
    pub firewall_name: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: SessionStatus,
    pub buckets_executed: Vec<BucketExecution>,
    pub findings: Vec<Finding>,
    pub health_score: Option<HealthScore>,
    pub system_identity: Option<SystemIdentity>,
}
