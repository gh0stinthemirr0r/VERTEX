//! Zone Mapr Type Definitions
//!
//! Data structures for network zones, Infoblox records, and IP lookups.

use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

// ============================================================================
// Infoblox Network Record
// ============================================================================

/// Raw Infoblox network record from CSV import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfobloxNetwork {
    /// Network in CIDR notation (e.g., "10.0.0.0/24")
    pub network: String,
    /// Comment/description from Infoblox
    pub comment: String,
    /// IPAM utilization percentage (e.g., "50.00%")
    pub ipam_utilization: Option<String>,
    /// Discover now setting
    pub discover_now: Option<String>,
    /// Discovery engine
    pub discovery_engine: Option<String>,
    /// Discovered VLAN ID
    pub discovered_vlan_id: Option<String>,
    /// Discovered VLAN name
    pub discovered_vlan_name: Option<String>,
    /// Assigned VLAN ID
    pub assigned_vlan_id: Option<String>,
    /// Assigned VLAN name
    pub assigned_vlan_name: Option<String>,
    /// VRF name
    pub vrf_name: Option<String>,
    /// VRF description
    pub vrf_description: Option<String>,
    /// VRF Route Distinguisher
    pub vrf_rd: Option<String>,
    /// BGP AS number
    pub bgp_as: Option<String>,
    /// Parsed network address
    #[serde(skip)]
    pub parsed_network: Option<ipnetwork::Ipv4Network>,
}

// ============================================================================
// Infoblox IP Address Record
// ============================================================================

/// Raw Infoblox IP address record from CSV import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfobloxIpAddress {
    /// IP address
    pub ip_address: String,
    /// Hostname/name
    pub name: Option<String>,
    /// MAC address
    pub mac_address: Option<String>,
    /// DHCP client identifier
    pub dhcp_client_id: Option<String>,
    /// Port reservation
    pub port_reservation: Option<String>,
    /// Status (Used, Unused)
    pub status: String,
    /// Type (IPv4 Network, Host)
    pub ip_type: Option<String>,
    /// Discover now
    pub discover_now: Option<String>,
    /// Usage (DNS, etc.)
    pub usage: Option<String>,
    /// Exclude flag
    pub exclude: Option<String>,
    /// DHCP lease state
    pub lease_state: Option<String>,
    /// User name
    pub user_name: Option<String>,
    /// Task name
    pub task_name: Option<String>,
    /// First discovered timestamp
    pub first_discovered: Option<String>,
    /// Last discovered timestamp
    pub last_discovered: Option<String>,
    /// Operating system
    pub os: Option<String>,
    /// NetBIOS name
    pub netbios_name: Option<String>,
    /// Device types
    pub device_types: Option<String>,
    /// Open ports
    pub open_ports: Option<String>,
    /// Fingerprint
    pub fingerprint: Option<String>,
    /// Comment
    pub comment: Option<String>,
}

// ============================================================================
// Zone Information
// ============================================================================

/// Zone classification based on naming patterns
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ZoneClassification {
    Production,
    Test,
    Development,
    Management,
    Dmz,
    Pci,
    HighSecurity,
    General,
    PointToPoint,
    Vpn,
    Public,
    Unused,
}

impl Default for ZoneClassification {
    fn default() -> Self {
        ZoneClassification::General
    }
}

impl std::fmt::Display for ZoneClassification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ZoneClassification::Production => write!(f, "Production"),
            ZoneClassification::Test => write!(f, "Test"),
            ZoneClassification::Development => write!(f, "Development"),
            ZoneClassification::Management => write!(f, "Management"),
            ZoneClassification::Dmz => write!(f, "DMZ"),
            ZoneClassification::Pci => write!(f, "PCI"),
            ZoneClassification::HighSecurity => write!(f, "High Security"),
            ZoneClassification::General => write!(f, "General"),
            ZoneClassification::PointToPoint => write!(f, "Point-to-Point"),
            ZoneClassification::Vpn => write!(f, "VPN"),
            ZoneClassification::Public => write!(f, "Public"),
            ZoneClassification::Unused => write!(f, "Unused"),
        }
    }
}

/// Enriched zone information derived from Infoblox data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneInfo {
    /// Zone name (derived from comment or network)
    pub zone_name: String,
    /// Datacenter identifier (parsed from naming convention)
    pub datacenter: Option<String>,
    /// Network tier (Frontend, Backend, etc.)
    pub tier: Option<String>,
    /// Network CIDR
    pub network: String,
    /// VLAN ID
    pub vlan: Option<u16>,
    /// Description
    pub description: Option<String>,
    /// Classification
    pub classification: ZoneClassification,
    /// Auto-generated semantic tags
    pub tags: Vec<String>,
    /// Number of usable host IPs
    pub usable_hosts: u32,
    /// CIDR prefix length
    pub cidr_prefix: u8,
    /// Gateway IP (first usable)
    pub gateway: Option<String>,
    /// VRF name if applicable
    pub vrf_name: Option<String>,
    /// IPAM utilization percentage (0-100)
    pub utilization: Option<f32>,
}

// ============================================================================
// Lookup Results
// ============================================================================

/// Result of a single IP lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneLookupResult {
    /// The IP address that was looked up
    pub ip_address: String,
    /// Whether a zone was found
    pub found: bool,
    /// Zone information if found
    pub zone_info: Option<ZoneInfo>,
    /// Human-readable message
    pub message: String,
    /// Whether this is an RFC1918 private IP
    pub is_rfc1918: bool,
    /// Whether this IP is in an unallocated range
    pub is_unallocated: bool,
    /// Lookup time in milliseconds
    pub lookup_time_ms: u64,
    /// Raw Infoblox record if available
    pub infoblox: Option<InfobloxNetwork>,
    /// Parent zones containing this IP
    pub parent_zones: Option<Vec<String>>,
    /// Sibling zones in the same supernet
    pub sibling_zones: Option<Vec<String>>,
}

/// Summary of bulk lookup results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkLookupSummary {
    /// Total IPs processed
    pub total_ips: usize,
    /// IPs with zone matches
    pub found: usize,
    /// IPs without matches
    pub not_found: usize,
    /// IPs in unallocated ranges
    pub unallocated: usize,
    /// Invalid IP addresses
    pub invalid: usize,
    /// Counts by datacenter
    pub by_datacenter: std::collections::HashMap<String, usize>,
    /// Counts by tier
    pub by_tier: std::collections::HashMap<String, usize>,
    /// Number of unique zones found
    pub unique_zones: usize,
}

/// Bulk lookup response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkLookupResponse {
    pub results: Vec<ZoneLookupResult>,
    pub summary: BulkLookupSummary,
}

// ============================================================================
// Zone Search Results
// ============================================================================

/// Zone search result with relevance scoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSearchResult {
    pub zone: ZoneInfo,
    pub relevance_score: f32,
    pub match_fields: Vec<String>,
    pub highlighted_name: String,
}

// ============================================================================
// Statistics
// ============================================================================

/// Statistics for a datacenter
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DatacenterStats {
    pub zone_count: usize,
    pub network_count: usize,
    pub total_ips: u64,
    pub vlan_count: usize,
    pub tiers: Vec<String>,
}

/// Statistics for a tier
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TierStats {
    pub zone_count: usize,
    pub total_ips: u64,
    pub datacenters: Vec<String>,
    pub avg_network_size: f32,
}

/// VLAN range information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VlanRange {
    pub min: u16,
    pub max: u16,
    pub count: usize,
    pub gaps: Vec<(u16, u16)>,
}

/// Network size distribution group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSizeGroup {
    pub prefix_length: u8,
    pub count: usize,
    pub total_hosts: u64,
    pub percentage: f32,
}

/// Overall zone statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneStatistics {
    pub total_zones: usize,
    pub total_networks: usize,
    pub total_usable_ips: u64,
    pub by_datacenter: std::collections::HashMap<String, DatacenterStats>,
    pub by_tier: std::collections::HashMap<String, TierStats>,
    pub by_classification: std::collections::HashMap<String, usize>,
    pub vlan_range: Option<VlanRange>,
    pub network_size_distribution: Vec<NetworkSizeGroup>,
}

// ============================================================================
// Subnet Calculator
// ============================================================================

/// Subnet calculation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubnetCalculation {
    pub input: String,
    pub network_address: String,
    pub broadcast_address: String,
    pub first_usable: String,
    pub last_usable: String,
    pub subnet_mask: String,
    pub wildcard_mask: String,
    pub prefix_length: u8,
    pub total_addresses: u32,
    pub usable_hosts: u32,
    pub binary_network: String,
    pub binary_mask: String,
    pub ip_class: String,
    pub is_private: bool,
}

// ============================================================================
// Filter Options
// ============================================================================

/// Filter criteria for zone browsing
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZoneFilter {
    pub datacenters: Option<Vec<String>>,
    pub tiers: Option<Vec<String>>,
    pub vlan_min: Option<u16>,
    pub vlan_max: Option<u16>,
    pub classifications: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
    pub search_term: Option<String>,
    pub network_prefix: Option<String>,
    pub min_hosts: Option<u32>,
    pub max_hosts: Option<u32>,
}

// ============================================================================
// Import Status
// ============================================================================

/// Status of an Infoblox data import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportStatus {
    pub networks_imported: usize,
    pub ip_addresses_imported: usize,
    pub zones_created: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub import_time_ms: u64,
}

// ============================================================================
// Endpoint Lookup
// ============================================================================

/// Source of IP resolution
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ResolutionSource {
    /// Resolved via DNS (nslookup)
    Dns,
    /// Resolved via Panorama address objects
    Panorama,
    /// Direct IP input (no resolution needed)
    Direct,
    /// Could not resolve
    NotResolved,
}

impl std::fmt::Display for ResolutionSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResolutionSource::Dns => write!(f, "DNS"),
            ResolutionSource::Panorama => write!(f, "Panorama"),
            ResolutionSource::Direct => write!(f, "Direct"),
            ResolutionSource::NotResolved => write!(f, "Not Resolved"),
        }
    }
}

/// Result of an endpoint lookup (hostname -> IP -> zone)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointLookupResult {
    /// Original hostname/client name queried
    pub hostname: String,
    /// Resolved IP address (if successful)
    pub ip_address: Option<String>,
    /// Zone name (from Infoblox lookup)
    pub zone: Option<String>,
    /// Whether the lookup was successful
    pub found: bool,
    /// How the IP was resolved
    pub source: ResolutionSource,
    /// Human-readable message
    pub message: String,
    /// Full zone information if found
    pub zone_info: Option<ZoneInfo>,
    /// Raw Infoblox record if available
    pub infoblox: Option<InfobloxNetwork>,
    /// Formatted output: "hostname  ip  zone"
    pub formatted: Option<String>,
    /// Lookup time in milliseconds
    pub lookup_time_ms: u64,
    /// Whether PA-GEN/Panorama connection is available
    pub panorama_available: bool,
}

/// Panorama address object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanoramaAddressObject {
    /// Object name
    pub name: String,
    /// IP address or FQDN
    pub value: String,
    /// Object type (ip-netmask, fqdn, etc.)
    pub object_type: String,
    /// Description
    pub description: Option<String>,
    /// Device group where found
    pub device_group: Option<String>,
}
