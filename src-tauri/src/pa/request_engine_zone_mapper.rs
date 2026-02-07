// =============================================================================
// Request Engine Zone Mapper - Duplicated Zone Mapping Functionality
// =============================================================================
// This is a duplicate of the Zone Mapr functionality specifically for Request Engine.
// It provides IP address to zone mapping capabilities for firewall request processing.
// =============================================================================

use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};
use std::collections::{HashMap, HashSet};
use ipnet::Ipv4Net;

// =============================================================================
// Core Data Structures
// =============================================================================

/// Zone classification for security and network segmentation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequestEngineZoneClassification {
    Production,
    Test,
    Development,
    Management,
    Dmz,
    Restricted,
    HighSecurity,
    General,
}

impl Default for RequestEngineZoneClassification {
    fn default() -> Self {
        Self::General
    }
}

/// Comprehensive zone information with extended metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestEngineZoneInfo {
    pub zone_name: String,
    pub datacenter: String,
    pub tier: Option<String>,
    pub network: String,
    pub vlan: Option<u16>,
    pub description: Option<String>,
    #[serde(default)]
    pub classification: RequestEngineZoneClassification,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub parent_zone: Option<String>,
    #[serde(default)]
    pub gateway: Option<String>,
    #[serde(default)]
    pub usable_hosts: u32,
    #[serde(default)]
    pub cidr_prefix: u8,
}

impl RequestEngineZoneInfo {
    /// Calculate network statistics for this zone
    pub fn calculate_network_stats(&mut self) {
        if let Ok(net) = self.network.parse::<Ipv4Net>() {
            self.cidr_prefix = net.prefix_len();
            self.usable_hosts = if net.prefix_len() >= 31 {
                2u32.saturating_pow(32 - net.prefix_len() as u32)
            } else {
                2u32.saturating_pow(32 - net.prefix_len() as u32).saturating_sub(2)
            };
            
            // Calculate gateway (typically first usable IP)
            let network_addr = net.network();
            let octets = network_addr.octets();
            if net.prefix_len() < 31 {
                self.gateway = Some(format!("{}.{}.{}.{}", 
                    octets[0], octets[1], octets[2], octets[3] + 1));
            }
        }
    }
    
    /// Infer classification from zone name and tier
    pub fn infer_classification(&mut self) {
        let name_lower = self.zone_name.to_lowercase();
        let tier_lower = self.tier.as_ref().map(|t| t.to_lowercase()).unwrap_or_default();
        
        if name_lower.contains("test") || tier_lower.contains("test") {
            self.classification = RequestEngineZoneClassification::Test;
        } else if name_lower.contains("dev") {
            self.classification = RequestEngineZoneClassification::Development;
        } else if name_lower.contains("mgmt") || name_lower.contains("management") 
            || tier_lower.contains("management") || name_lower.contains("oob") {
            self.classification = RequestEngineZoneClassification::Management;
        } else if name_lower.contains("dmz") {
            self.classification = RequestEngineZoneClassification::Dmz;
        } else if name_lower.contains("security") || name_lower.contains("restricted") {
            self.classification = RequestEngineZoneClassification::HighSecurity;
        } else if name_lower.contains("prd") || name_lower.contains("prod") 
            || tier_lower.contains("frontend") || tier_lower.contains("backend") {
            self.classification = RequestEngineZoneClassification::Production;
        }
    }
    
    /// Generate semantic tags based on zone properties
    pub fn generate_tags(&mut self) {
        let mut tags = HashSet::new();
        let name_lower = self.zone_name.to_lowercase();
        
        // Tier-based tags
        if let Some(ref tier) = self.tier {
            tags.insert(tier.to_lowercase().replace(' ', "-"));
        }
        
        // Application/function tags
        if name_lower.contains("epic") { tags.insert("epic".to_string()); tags.insert("ehr".to_string()); }
        if name_lower.contains("citrix") { tags.insert("citrix".to_string()); tags.insert("vdi".to_string()); }
        if name_lower.contains("nutanix") { tags.insert("nutanix".to_string()); tags.insert("hci".to_string()); }
        if name_lower.contains("genomics") || name_lower.contains("cgenomics") { 
            tags.insert("genomics".to_string()); 
            tags.insert("research".to_string()); 
        }
        if name_lower.contains("clinical") { tags.insert("clinical".to_string()); tags.insert("hipaa".to_string()); }
        if name_lower.contains("business") { tags.insert("business".to_string()); }
        if name_lower.contains("storage") { tags.insert("storage".to_string()); }
        if name_lower.contains("backup") { tags.insert("backup".to_string()); tags.insert("dr".to_string()); }
        if name_lower.contains("lb") || name_lower.contains("load") { tags.insert("load-balancer".to_string()); }
        if name_lower.contains("ise") { tags.insert("ise".to_string()); tags.insert("nac".to_string()); }
        if name_lower.contains("ldap") { tags.insert("ldap".to_string()); tags.insert("directory".to_string()); }
        if name_lower.contains("infoblox") { tags.insert("infoblox".to_string()); tags.insert("dns".to_string()); }
        if name_lower.contains("iot") { tags.insert("iot".to_string()); tags.insert("devices".to_string()); }
        if name_lower.contains("hpc") { tags.insert("hpc".to_string()); tags.insert("compute".to_string()); }
        if name_lower.contains("vendor") { tags.insert("vendor".to_string()); tags.insert("external".to_string()); }
        if name_lower.contains("vmotion") { tags.insert("vmotion".to_string()); tags.insert("vmware".to_string()); }
        if name_lower.contains("hypervisor") { tags.insert("hypervisor".to_string()); tags.insert("vmware".to_string()); }
        if name_lower.contains("idrac") { tags.insert("idrac".to_string()); tags.insert("dell".to_string()); }
        
        self.tags = tags.into_iter().collect();
        self.tags.sort();
    }
}

/// Zone lookup result with extended information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestEngineZoneLookupResult {
    pub ip_address: String,
    pub found: bool,
    pub zone_info: Option<RequestEngineZoneInfo>,
    pub message: String,
    pub is_rfc1918: bool,
    pub is_unallocated: bool,
    pub lookup_time_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_zones: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_zones: Option<Vec<String>>,
}

// =============================================================================
// Request Engine Zone Mapper Service
// =============================================================================

pub struct RequestEngineZoneMapperService {
    zones: Vec<RequestEngineZoneInfo>,
    zone_by_name: HashMap<String, usize>,
    network_index: Vec<(Ipv4Net, usize)>,
    datacenter_zones: HashMap<String, Vec<usize>>,
    tier_zones: HashMap<String, Vec<usize>>,
    vlan_zones: HashMap<u16, Vec<usize>>,
}

impl RequestEngineZoneMapperService {
    pub fn new() -> Self {
        let mut service = Self {
            zones: Vec::new(),
            zone_by_name: HashMap::new(),
            network_index: Vec::new(),
            datacenter_zones: HashMap::new(),
            tier_zones: HashMap::new(),
            vlan_zones: HashMap::new(),
        };
        service.load_zones();
        service.build_indexes();
        service
    }

    // =========================================================================
    // Zone Loading and Indexing
    // =========================================================================
    
    fn load_zones(&mut self) {
        self.zones = Self::get_zone_definitions();
        
        // Enhance zone data
        for zone in &mut self.zones {
            zone.calculate_network_stats();
            zone.infer_classification();
            zone.generate_tags();
        }
    }

    fn build_indexes(&mut self) {
        self.zone_by_name.clear();
        self.network_index.clear();
        self.datacenter_zones.clear();
        self.tier_zones.clear();
        self.vlan_zones.clear();

        for (idx, zone) in self.zones.iter().enumerate() {
            // Name index
            self.zone_by_name.insert(zone.zone_name.to_uppercase(), idx);
            
            // Network index
            if let Ok(net) = zone.network.parse::<Ipv4Net>() {
                self.network_index.push((net, idx));
            }
            
            // Datacenter index
            self.datacenter_zones
                .entry(zone.datacenter.clone())
                .or_default()
                .push(idx);
            
            // Tier index
            if let Some(ref tier) = zone.tier {
                self.tier_zones
                    .entry(tier.clone())
                    .or_default()
                    .push(idx);
            }
            
            // VLAN index
            if let Some(vlan) = zone.vlan {
                self.vlan_zones
                    .entry(vlan)
                    .or_default()
                    .push(idx);
            }
        }
        
        // Sort network index by prefix length (most specific first)
        self.network_index.sort_by(|a, b| {
            b.0.prefix_len().cmp(&a.0.prefix_len())
                .then_with(|| a.0.network().cmp(&b.0.network()))
        });
    }

    // =========================================================================
    // IP Lookup Operations
    // =========================================================================

    /// Lookup zone by IP address with timing
    pub fn lookup_by_ip(&self, ip_str: &str) -> Result<RequestEngineZoneLookupResult> {
        let start = std::time::Instant::now();
        
        // Parse and validate IP
        let ip: Ipv4Addr = ip_str.parse()
            .map_err(|_| anyhow!("Invalid IP address: {}", ip_str))?;
        
        let is_rfc1918 = self.is_rfc1918(&IpAddr::V4(ip));
        let is_in_allocated = self.is_in_allocated_range(&ip);
        let is_unallocated = is_rfc1918 && !is_in_allocated;
        
        // Search for matching zone (most specific match due to sorted index)
        for (net, idx) in &self.network_index {
            if net.contains(&ip) {
                let zone = &self.zones[*idx];
                let lookup_time = start.elapsed().as_secs_f64() * 1000.0;
                
                // Find parent and sibling zones
                let (parent_zones, sibling_zones) = self.find_related_zones(*idx);
                
                return Ok(RequestEngineZoneLookupResult {
                    ip_address: ip_str.to_string(),
                    found: true,
                    zone_info: Some(zone.clone()),
                    message: format!(
                        "Found in {} datacenter, {} tier, zone {}",
                        zone.datacenter,
                        zone.tier.as_ref().unwrap_or(&"Unknown".to_string()),
                        zone.zone_name
                    ),
                    is_rfc1918,
                    is_unallocated: false,
                    lookup_time_ms: lookup_time,
                    parent_zones: if parent_zones.is_empty() { None } else { Some(parent_zones) },
                    sibling_zones: if sibling_zones.is_empty() { None } else { Some(sibling_zones) },
                });
            }
        }
        
        let lookup_time = start.elapsed().as_secs_f64() * 1000.0;
        
        // Not found
        if is_unallocated {
            Ok(RequestEngineZoneLookupResult {
                ip_address: ip_str.to_string(),
                found: false,
                zone_info: None,
                message: "This IP address is in an unallocated RFC1918 network range.".to_string(),
                is_rfc1918: true,
                is_unallocated: true,
                lookup_time_ms: lookup_time,
                parent_zones: None,
                sibling_zones: None,
            })
        } else if is_rfc1918 {
            Ok(RequestEngineZoneLookupResult {
                ip_address: ip_str.to_string(),
                found: false,
                zone_info: None,
                message: "IP address is RFC1918 but not found in any defined zone.".to_string(),
                is_rfc1918: true,
                is_unallocated: false,
                lookup_time_ms: lookup_time,
                parent_zones: None,
                sibling_zones: None,
            })
        } else {
            Ok(RequestEngineZoneLookupResult {
                ip_address: ip_str.to_string(),
                found: false,
                zone_info: None,
                message: "IP address not found in any defined zone.".to_string(),
                is_rfc1918: false,
                is_unallocated: false,
                lookup_time_ms: lookup_time,
                parent_zones: None,
                sibling_zones: None,
            })
        }
    }

    /// Get zone name for an IP address (simplified lookup)
    pub fn get_zone_name_for_ip(&self, ip: &str) -> Option<String> {
        self.lookup_by_ip(ip)
            .ok()
            .and_then(|result| result.zone_info)
            .map(|zone| zone.zone_name)
    }

    // =========================================================================
    // Helper Methods
    // =========================================================================

    fn find_related_zones(&self, zone_idx: usize) -> (Vec<String>, Vec<String>) {
        let zone = &self.zones[zone_idx];
        let zone_net: Ipv4Net = match zone.network.parse() {
            Ok(n) => n,
            Err(_) => return (Vec::new(), Vec::new()),
        };
        
        let mut parents = Vec::new();
        let mut siblings = Vec::new();
        
        for (net, idx) in &self.network_index {
            if *idx == zone_idx { continue; }
            
            // Check if this network contains our zone (parent)
            if net.contains(&zone_net.network()) && net.prefix_len() < zone_net.prefix_len() {
                parents.push(self.zones[*idx].zone_name.clone());
            }
            
            // Check for siblings (same parent tier/datacenter, adjacent networks)
            if self.zones[*idx].datacenter == zone.datacenter 
                && self.zones[*idx].tier == zone.tier
                && net.prefix_len() == zone_net.prefix_len() {
                siblings.push(self.zones[*idx].zone_name.clone());
            }
        }
        
        (parents, siblings)
    }

    fn is_rfc1918(&self, ip: &IpAddr) -> bool {
        match ip {
            IpAddr::V4(ipv4) => {
                let octets = ipv4.octets();
                (octets[0] == 10) ||
                (octets[0] == 172 && octets[1] >= 16 && octets[1] <= 31) ||
                (octets[0] == 192 && octets[1] == 168)
            }
            IpAddr::V6(_) => false,
        }
    }

    fn is_in_allocated_range(&self, ip: &Ipv4Addr) -> bool {
        let allocated_ranges = [
            "10.212.0.0/16".parse::<Ipv4Net>().unwrap(),
            "10.213.0.0/16".parse::<Ipv4Net>().unwrap(),
            "10.214.0.0/16".parse::<Ipv4Net>().unwrap(),
        ];
        
        allocated_ranges.iter().any(|range| range.contains(ip))
    }

    // =========================================================================
    // Zone Definitions - Complete ACP and SDSC Datacenter Definitions
    // =========================================================================

    fn get_zone_definitions() -> Vec<RequestEngineZoneInfo> {
        let mut zones = Vec::new();

        // Helper function to create a zone
        fn create_zone(
            name: &str,
            dc: &str,
            tier: &str,
            network: &str,
            vlan: u16,
            desc: &str,
            classification: RequestEngineZoneClassification,
        ) -> RequestEngineZoneInfo {
            RequestEngineZoneInfo {
                zone_name: name.to_string(),
                datacenter: dc.to_string(),
                tier: Some(tier.to_string()),
                network: network.to_string(),
                vlan: Some(vlan),
                description: Some(desc.to_string()),
                classification,
                tags: Vec::new(),
                parent_zone: None,
                gateway: None,
                usable_hosts: 0,
                cidr_prefix: 0,
            }
        }

        // =====================================================================
        // ACP DATACENTER - CORE TIERS
        // =====================================================================

        // ACP FRONTEND (10.212.16.0/20) | VLAN_RANGE: 401-429, 301-329
        zones.push(create_zone("FE-CLINICAL", "ACP", "FRONTEND", "10.212.20.0/23", 401, "Frontend Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-BUSINESS", "ACP", "FRONTEND", "10.212.24.0/23", 402, "Frontend Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-USER-DR", "ACP", "FRONTEND", "10.212.16.96/27", 403, "Frontend User DR Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-INFOBLOX", "ACP", "FRONTEND", "10.212.16.0/27", 404, "Frontend Infoblox Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-LDAPS", "ACP", "FRONTEND", "10.212.16.32/27", 405, "Frontend LDAPS Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-ISE", "ACP", "FRONTEND", "10.212.16.64/27", 406, "Frontend ISE Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-LB", "ACP", "FRONTEND", "10.212.17.0/24", 407, "Frontend Load Balancer Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-TEST", "ACP", "FRONTEND", "10.212.18.0/24", 408, "Frontend Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("FE-EPIC", "ACP", "FRONTEND", "10.212.19.0/24", 409, "Frontend Epic Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-CITRIX", "ACP", "FRONTEND", "10.212.28.0/24", 410, "Frontend Citrix Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-LB-TEST", "ACP", "FRONTEND", "10.212.29.0/24", 411, "Frontend Load Balancer Test Zone", RequestEngineZoneClassification::Test));

        // ACP IOT (10.212.64.0/20) | VLAN_RANGE: 451-475, 351-375
        zones.push(create_zone("IOT-CLINICAL", "ACP", "IOT", "10.212.64.0/24", 451, "IoT Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-BUSINESS", "ACP", "IOT", "10.212.65.0/24", 452, "IoT Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-SECURITY", "ACP", "IOT", "10.212.66.0/24", 453, "IoT Security Zone", RequestEngineZoneClassification::HighSecurity));
        zones.push(create_zone("IOT-TEST", "ACP", "IOT", "10.212.67.0/24", 454, "IoT Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("IOT-NK-PRD", "ACP", "IOT", "10.212.68.0/24", 455, "IoT Nutanix Production Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-NK-PRD-INTERNET", "ACP", "IOT", "10.212.69.0/27", 456, "IoT Nutanix Production Internet Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-NK-TST", "ACP", "IOT", "10.214.65.0/24", 352, "IoT Nutanix Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("IOT-NK-TST-INTERNET", "ACP", "IOT", "10.214.66.0/27", 353, "IoT Nutanix Test Internet Zone", RequestEngineZoneClassification::Test));

        // ACP MIDDLEWARE (10.212.32.0/20) | VLAN_RANGE: 430-439, 330-339
        zones.push(create_zone("MD-CLINICAL", "ACP", "MIDDLEWARE", "10.212.32.0/23", 431, "Middleware Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-BUSINESS", "ACP", "MIDDLEWARE", "10.212.36.0/23", 432, "Middleware Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-TEST", "ACP", "MIDDLEWARE", "10.212.40.0/24", 433, "Middleware Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("MD-EPIC", "ACP", "MIDDLEWARE", "10.212.41.0/24", 434, "Middleware Epic Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-CITRIX", "ACP", "MIDDLEWARE", "10.212.42.0/23", 435, "Middleware Citrix Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-NUTANIX-VDI", "ACP", "MIDDLEWARE", "10.212.44.0/23", 436, "Middleware Nutanix VDI Zone", RequestEngineZoneClassification::Production));

        // ACP BACKEND (10.212.48.0/20) | VLAN_RANGE: 440-449, 340-349
        zones.push(create_zone("BE-CLINICAL", "ACP", "BACKEND", "10.212.48.0/23", 441, "Backend Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-BUSINESS", "ACP", "BACKEND", "10.212.52.0/23", 442, "Backend Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-STORAGE", "ACP", "BACKEND", "10.212.56.0/23", 443, "Backend Storage Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-TIER0", "ACP", "BACKEND", "10.212.58.0/27", 447, "Backend Tier0 Zone", RequestEngineZoneClassification::HighSecurity));
        zones.push(create_zone("BE-BACKUP", "ACP", "BACKEND", "10.212.59.0/24", 448, "Backend Backup Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-TEST", "ACP", "BACKEND", "10.212.60.0/24", 444, "Backend Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("BE-EPIC", "ACP", "BACKEND", "10.212.61.0/24", 445, "Backend Epic Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-CB-REC-VAULT", "ACP", "BACKEND", "10.212.62.0/24", 446, "Backend CB Recovery Vault Zone", RequestEngineZoneClassification::HighSecurity));

        // ACP IT-MGMT (10.212.0.0/20) | VLAN_RANGE: 476-490, 376-390
        zones.push(create_zone("IT-NWK-LOOPBACK", "ACP", "IT-MGMT", "10.212.0.0/24", 476, "IT Network Loopback Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-NWK-OOB-MGMT", "ACP", "IT-MGMT", "10.212.1.0/24", 477, "IT Network Out-of-Band Management Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-NWK-TRANSPORT", "ACP", "IT-MGMT", "10.212.2.0/24", 478, "IT Network Transport Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-SVR-IDRAC", "ACP", "IT-MGMT", "10.212.5.0/24", 479, "IT Server iDRAC Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-STORAGE-OOB", "ACP", "IT-MGMT", "10.212.6.0/24", 480, "IT Storage Out-of-Band Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-TOOLS", "ACP", "IT-MGMT", "10.212.7.0/24", 481, "IT Tools Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-HYPERVISOR", "ACP", "IT-MGMT", "10.212.8.0/23", 482, "IT Hypervisor Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-VMOTION", "ACP", "IT-MGMT", "10.212.10.0/24", 483, "IT vMotion Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-SVR-STORAGE", "ACP", "IT-MGMT", "10.212.14.0/24", 484, "IT Server Storage Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-TEST", "ACP", "IT-MGMT", "10.212.15.0/24", 485, "IT Test Zone", RequestEngineZoneClassification::Test));

        // ACP ENDPOINT (10.212.240.0/20) | VLAN_RANGE: 491-500, 391-400
        zones.push(create_zone("EP-IM", "ACP", "ENDPOINT", "10.212.254.0/24", 491, "Endpoint IM Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("EP-CGENOMICS", "ACP", "ENDPOINT", "10.212.253.0/24", 492, "Endpoint Clinical Genomics Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("EP-VENDOR", "ACP", "ENDPOINT", "10.212.252.0/24", 493, "Endpoint Vendor Zone", RequestEngineZoneClassification::Restricted));

        // =====================================================================
        // ACP DATACENTER - GENOMICS
        // =====================================================================

        // ACP GENOMICS-FE (10.212.80.0/21) | VLAN_RANGE: 750-759
        zones.push(create_zone("GENOMICS-WEB", "ACP", "GENOMICS-FE", "10.212.80.0/24", 751, "Genomics Web Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("GENOMICS-FE-TEST", "ACP", "GENOMICS-FE", "10.212.81.0/24", 752, "Genomics Frontend Test Zone", RequestEngineZoneClassification::Test));

        // ACP GENOMICS-MD (10.212.88.0/21) | VLAN_RANGE: 760-769
        zones.push(create_zone("GENOMICS-APP", "ACP", "GENOMICS-MD", "10.212.88.0/24", 761, "Genomics App Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("GENOMICS-MD-TEST", "ACP", "GENOMICS-MD", "10.212.89.0/24", 762, "Genomics Middleware Test Zone", RequestEngineZoneClassification::Test));

        // ACP GENOMICS-BE (10.212.96.0/21) | VLAN_RANGE: 770-779
        zones.push(create_zone("GENOMICS-STORAGE", "ACP", "GENOMICS-BE", "10.212.96.0/24", 771, "Genomics Storage Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("GENOMICS-BE-TEST", "ACP", "GENOMICS-BE", "10.212.97.0/24", 772, "Genomics Backend Test Zone", RequestEngineZoneClassification::Test));

        // ACP GENOMICS-MGMT (10.212.104.0/21) | VLAN_RANGE: 780-789
        zones.push(create_zone("GENOMICS-SVR-STORAGE", "ACP", "GENOMICS-MGMT", "10.212.104.0/24", 781, "Genomics Server Storage Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("GENOMICS-MGMT-TEST", "ACP", "GENOMICS-MGMT", "10.212.105.0/24", 782, "Genomics Management Test Zone", RequestEngineZoneClassification::Test));

        // ACP GENOMICS-HPC (10.212.112.0/24) | VLAN_RANGE: 790
        zones.push(create_zone("GENOMICS-HPC", "ACP", "GENOMICS-HPC", "10.212.112.0/24", 790, "Genomics HPC Zone", RequestEngineZoneClassification::Production));

        // =====================================================================
        // SDSC DATACENTER - CORE TIERS
        // =====================================================================

        // SDSC FRONTEND (10.213.16.0/20) | VLAN_RANGE: 601-629, 301-329
        zones.push(create_zone("FE-CLINICAL", "SDSC", "FRONTEND", "10.213.20.0/23", 601, "Frontend Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-BUSINESS", "SDSC", "FRONTEND", "10.213.24.0/23", 602, "Frontend Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-USER-DR", "SDSC", "FRONTEND", "10.213.16.96/27", 603, "Frontend User DR Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-INFOBLOX", "SDSC", "FRONTEND", "10.213.16.0/27", 604, "Frontend Infoblox Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-LDAPS", "SDSC", "FRONTEND", "10.213.16.32/27", 605, "Frontend LDAPS Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-ISE", "SDSC", "FRONTEND", "10.213.16.64/27", 606, "Frontend ISE Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-LB", "SDSC", "FRONTEND", "10.213.17.0/24", 607, "Frontend Load Balancer Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-TEST", "SDSC", "FRONTEND", "10.213.18.0/24", 608, "Frontend Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("FE-EPIC", "SDSC", "FRONTEND", "10.213.19.0/24", 609, "Frontend Epic Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-CITRIX", "SDSC", "FRONTEND", "10.213.28.0/24", 610, "Frontend Citrix Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("FE-LB-TEST", "SDSC", "FRONTEND", "10.213.29.0/24", 611, "Frontend Load Balancer Test Zone", RequestEngineZoneClassification::Test));

        // SDSC IOT (10.213.64.0/20) | VLAN_RANGE: 651-675, 351-375
        zones.push(create_zone("IOT-CLINICAL", "SDSC", "IOT", "10.213.64.0/24", 651, "IoT Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-BUSINESS", "SDSC", "IOT", "10.213.65.0/24", 652, "IoT Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-SECURITY", "SDSC", "IOT", "10.213.66.0/24", 653, "IoT Security Zone", RequestEngineZoneClassification::HighSecurity));
        zones.push(create_zone("IOT-TEST", "SDSC", "IOT", "10.213.67.0/24", 654, "IoT Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("IOT-NKOHDEN-PROD", "SDSC", "IOT", "10.214.64.0/24", 351, "IoT Nutanix Ohden Production Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("IOT-NKOHDEN-TEST", "SDSC", "IOT", "10.214.65.0/24", 352, "IoT Nutanix Ohden Test Zone", RequestEngineZoneClassification::Test));

        // SDSC MIDDLEWARE (10.213.32.0/20) | VLAN_RANGE: 630-639, 330-339
        zones.push(create_zone("MD-CLINICAL", "SDSC", "MIDDLEWARE", "10.213.32.0/23", 631, "Middleware Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-BUSINESS", "SDSC", "MIDDLEWARE", "10.213.36.0/23", 632, "Middleware Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-TEST", "SDSC", "MIDDLEWARE", "10.213.40.0/24", 633, "Middleware Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("MD-EPIC", "SDSC", "MIDDLEWARE", "10.213.41.0/24", 634, "Middleware Epic Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-CITRIX", "SDSC", "MIDDLEWARE", "10.213.42.0/23", 635, "Middleware Citrix Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("MD-NUTANIX-VDI", "SDSC", "MIDDLEWARE", "10.213.44.0/23", 636, "Middleware Nutanix VDI Zone", RequestEngineZoneClassification::Production));

        // SDSC BACKEND (10.213.48.0/20) | VLAN_RANGE: 640-649, 340-349
        zones.push(create_zone("BE-CLINICAL", "SDSC", "BACKEND", "10.213.48.0/23", 641, "Backend Clinical Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-BUSINESS", "SDSC", "BACKEND", "10.213.52.0/23", 642, "Backend Business Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-STORAGE", "SDSC", "BACKEND", "10.213.56.0/23", 643, "Backend Storage Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-TIER0", "SDSC", "BACKEND", "10.213.58.0/27", 647, "Backend Tier0 Zone", RequestEngineZoneClassification::HighSecurity));
        zones.push(create_zone("BE-BACKUP", "SDSC", "BACKEND", "10.213.59.0/24", 648, "Backend Backup Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-TEST", "SDSC", "BACKEND", "10.213.60.0/24", 644, "Backend Test Zone", RequestEngineZoneClassification::Test));
        zones.push(create_zone("BE-EPIC", "SDSC", "BACKEND", "10.213.61.0/24", 645, "Backend Epic Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("BE-CB-REC-VAULT", "SDSC", "BACKEND", "10.213.62.0/24", 646, "Backend CB Recovery Vault Zone", RequestEngineZoneClassification::HighSecurity));

        // SDSC IT-MGMT (10.213.0.0/20) | VLAN_RANGE: 676-690, 376-390
        zones.push(create_zone("IT-NWK-LOOPBACK", "SDSC", "IT-MGMT", "10.213.0.0/24", 676, "IT Network Loopback Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-NWK-OOB-MGMT", "SDSC", "IT-MGMT", "10.213.1.0/24", 677, "IT Network Out-of-Band Management Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-NWK-TRANSPORT", "SDSC", "IT-MGMT", "10.213.2.0/24", 678, "IT Network Transport Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-SVR-IDRAC", "SDSC", "IT-MGMT", "10.213.5.0/24", 679, "IT Server iDRAC Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-STORAGE-OOB", "SDSC", "IT-MGMT", "10.213.6.0/24", 680, "IT Storage Out-of-Band Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-TOOLS", "SDSC", "IT-MGMT", "10.213.7.0/24", 681, "IT Tools Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-HYPERVISOR", "SDSC", "IT-MGMT", "10.213.8.0/23", 682, "IT Hypervisor Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-VMOTION", "SDSC", "IT-MGMT", "10.213.10.0/24", 683, "IT vMotion Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-SVR-STORAGE", "SDSC", "IT-MGMT", "10.213.14.0/24", 684, "IT Server Storage Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("IT-TEST", "SDSC", "IT-MGMT", "10.213.15.0/24", 685, "IT Test Zone", RequestEngineZoneClassification::Test));

        // SDSC ENDPOINT (10.213.240.0/20) | VLAN_RANGE: 691-700, 391-400
        zones.push(create_zone("EP-IM", "SDSC", "ENDPOINT", "10.213.254.0/24", 691, "Endpoint IM Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("EP-GENOMICS", "SDSC", "ENDPOINT", "10.213.253.0/24", 692, "Endpoint Genomics Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("EP-VENDOR", "SDSC", "ENDPOINT", "10.213.252.0/24", 693, "Endpoint Vendor Zone", RequestEngineZoneClassification::Restricted));

        // =====================================================================
        // SDSC DATACENTER - GENOMICS
        // =====================================================================

        // SDSC GENOMICS-FE (10.213.80.0/21) | VLAN_RANGE: 850-859
        zones.push(create_zone("GENOMICS-WEB", "SDSC", "GENOMICS-FE", "10.213.80.0/24", 851, "Genomics Web Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("GENOMICS-FE-TEST", "SDSC", "GENOMICS-FE", "10.213.81.0/24", 852, "Genomics Frontend Test Zone", RequestEngineZoneClassification::Test));

        // SDSC GENOMICS-MD (10.213.88.0/21) | VLAN_RANGE: 860-869
        zones.push(create_zone("GENOMICS-APP", "SDSC", "GENOMICS-MD", "10.213.88.0/24", 861, "Genomics App Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("GENOMICS-MD-TEST", "SDSC", "GENOMICS-MD", "10.213.89.0/24", 862, "Genomics Middleware Test Zone", RequestEngineZoneClassification::Test));

        // SDSC GENOMICS-BE (10.213.96.0/21) | VLAN_RANGE: 870-879
        zones.push(create_zone("GENOMICS-STORAGE", "SDSC", "GENOMICS-BE", "10.213.96.0/24", 871, "Genomics Storage Zone", RequestEngineZoneClassification::Production));
        zones.push(create_zone("GENOMICS-BE-TEST", "SDSC", "GENOMICS-BE", "10.213.97.0/24", 872, "Genomics Backend Test Zone", RequestEngineZoneClassification::Test));

        // SDSC GENOMICS-MGMT (10.213.104.0/21) | VLAN_RANGE: 880-889
        zones.push(create_zone("GENOMICS-SVR-STORAGE", "SDSC", "GENOMICS-MGMT", "10.213.104.0/24", 881, "Genomics Server Storage Zone", RequestEngineZoneClassification::Management));
        zones.push(create_zone("GENOMICS-MGMT-TEST", "SDSC", "GENOMICS-MGMT", "10.213.105.0/24", 882, "Genomics Management Test Zone", RequestEngineZoneClassification::Test));

        // SDSC GENOMICS-HPC (10.213.112.0/24) | VLAN_RANGE: 890
        zones.push(create_zone("GENOMICS-HPC", "SDSC", "GENOMICS-HPC", "10.213.112.0/24", 890, "Genomics HPC Zone", RequestEngineZoneClassification::Production));

        zones
    }
}

impl Default for RequestEngineZoneMapperService {
    fn default() -> Self {
        Self::new()
    }
}
