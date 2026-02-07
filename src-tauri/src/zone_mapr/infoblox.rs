//! Infoblox Data Service
//!
//! Provides IP-to-zone lookup using embedded Infoblox network data.
//! No external CSV files required - all data is compiled into the binary.

use crate::zone_mapr::infoblox_data::INFOBLOX_NETWORKS;
use crate::zone_mapr::types::*;
use ipnetwork::Ipv4Network;
use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::str::FromStr;
use std::sync::Arc;
use parking_lot::RwLock;
use tracing::{debug, info};

// ============================================================================
// Infoblox Service
// ============================================================================

/// Service for managing Infoblox data with embedded network records
pub struct InfobloxService {
    /// All networks indexed by network CIDR
    networks: Arc<RwLock<HashMap<String, InfobloxNetwork>>>,
    /// Networks sorted by prefix length (longest first) for efficient lookup
    sorted_networks: Arc<RwLock<Vec<(Ipv4Network, InfobloxNetwork)>>>,
    /// Zone information derived from networks
    zones: Arc<RwLock<Vec<ZoneInfo>>>,
    /// Whether data has been loaded
    initialized: std::sync::atomic::AtomicBool,
}

impl Default for InfobloxService {
    fn default() -> Self {
        Self::new()
    }
}

impl InfobloxService {
    pub fn new() -> Self {
        Self {
            networks: Arc::new(RwLock::new(HashMap::new())),
            sorted_networks: Arc::new(RwLock::new(Vec::new())),
            zones: Arc::new(RwLock::new(Vec::new())),
            initialized: std::sync::atomic::AtomicBool::new(false),
        }
    }

    // ========================================================================
    // Initialization
    // ========================================================================

    /// Load data from embedded static records
    pub fn load_embedded_data(&self) -> ImportStatus {
        let start = std::time::Instant::now();

        if self.initialized.load(std::sync::atomic::Ordering::SeqCst) {
            return ImportStatus {
                networks_imported: self.networks.read().len(),
                ip_addresses_imported: 0,
                zones_created: self.zones.read().len(),
                errors: Vec::new(),
                warnings: vec!["Data already loaded".to_string()],
                import_time_ms: 0,
            };
        }

        info!("Loading {} embedded Infoblox network records", INFOBLOX_NETWORKS.len());

        let mut networks = self.networks.write();

        for data in INFOBLOX_NETWORKS.iter() {
            let network = data.to_infoblox_network();
            networks.insert(network.network.clone(), network);
        }

        drop(networks);

        // Build sorted index
        self.build_network_index();

        // Generate zones
        let zones_created = self.generate_zones();

        self.initialized.store(true, std::sync::atomic::Ordering::SeqCst);

        let import_time = start.elapsed().as_millis() as u64;

        info!(
            "Loaded {} networks, generated {} zones in {}ms",
            INFOBLOX_NETWORKS.len(),
            zones_created,
            import_time
        );

        ImportStatus {
            networks_imported: INFOBLOX_NETWORKS.len(),
            ip_addresses_imported: 0,
            zones_created,
            errors: Vec::new(),
            warnings: Vec::new(),
            import_time_ms: import_time,
        }
    }

    /// Check if data is loaded
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Ensure data is loaded (auto-initialize if needed)
    pub fn ensure_loaded(&self) {
        if !self.is_initialized() {
            self.load_embedded_data();
        }
    }

    /// Build the sorted network index for efficient lookups
    fn build_network_index(&self) {
        let networks = self.networks.read();
        let mut sorted: Vec<(Ipv4Network, InfobloxNetwork)> = networks
            .values()
            .filter_map(|n| {
                Ipv4Network::from_str(&n.network)
                    .ok()
                    .map(|parsed| (parsed, n.clone()))
            })
            .collect();

        // Sort by prefix length descending (most specific first)
        sorted.sort_by(|a, b| b.0.prefix().cmp(&a.0.prefix()));

        *self.sorted_networks.write() = sorted;
        debug!("Built network index with {} entries", networks.len());
    }

    /// Generate zone information from imported networks
    fn generate_zones(&self) -> usize {
        let networks = self.networks.read();
        let mut zones = Vec::new();

        for network in networks.values() {
            if let Some(zone) = self.network_to_zone(network) {
                zones.push(zone);
            }
        }

        let count = zones.len();
        *self.zones.write() = zones;
        count
    }

    /// Convert an Infoblox network to a ZoneInfo
    fn network_to_zone(&self, network: &InfobloxNetwork) -> Option<ZoneInfo> {
        let parsed = Ipv4Network::from_str(&network.network).ok()?;
        let prefix = parsed.prefix();

        // Calculate usable hosts
        let usable_hosts = if prefix >= 31 {
            2u32.pow(32 - prefix as u32)
        } else {
            2u32.pow(32 - prefix as u32).saturating_sub(2)
        };

        // Parse VLAN
        let vlan = network.assigned_vlan_id
            .as_ref()
            .or(network.discovered_vlan_id.as_ref())
            .and_then(|v| v.parse::<u16>().ok());

        // Parse utilization
        let utilization = network.ipam_utilization.as_ref().and_then(|u| {
            u.trim_end_matches('%').parse::<f32>().ok()
        });

        // Extract datacenter and tier from comment
        let (datacenter, tier) = self.parse_naming_convention(&network.comment);

        // Classify the zone
        let classification = self.classify_zone(&network.comment, &network.network);

        // Generate tags
        let tags = self.generate_tags(&network.comment);

        // Calculate gateway
        let gateway = if usable_hosts > 0 {
            let first_ip = parsed.nth(1)?;
            Some(first_ip.to_string())
        } else {
            None
        };

        Some(ZoneInfo {
            zone_name: if network.comment.is_empty() {
                network.network.clone()
            } else {
                network.comment.clone()
            },
            datacenter,
            tier,
            network: network.network.clone(),
            vlan,
            description: if network.comment.is_empty() {
                None
            } else {
                Some(network.comment.clone())
            },
            classification,
            tags,
            usable_hosts,
            cidr_prefix: prefix,
            gateway,
            vrf_name: network.vrf_name.clone(),
            utilization,
        })
    }

    /// Parse datacenter and tier from naming convention
    fn parse_naming_convention(&self, comment: &str) -> (Option<String>, Option<String>) {
        let upper = comment.to_uppercase();

        // Common datacenter patterns
        let datacenter = if upper.contains("ACP-DC") || upper.contains("ACP_DC") {
            Some("ACP".to_string())
        } else if upper.contains("NHP-DC") || upper.contains("NHP_DC") || upper.contains("NHP-") {
            Some("NHP".to_string())
        } else if upper.contains("SDSC") {
            Some("SDSC".to_string())
        } else if upper.contains("ADC") {
            Some("ADC".to_string())
        } else {
            None
        };

        // Common tier patterns
        let tier = if upper.contains("_P2P_") || upper.contains("-P2P-") || upper.contains("P2P") {
            Some("Point-to-Point".to_string())
        } else if upper.contains("CORE") {
            Some("Core".to_string())
        } else if upper.contains("DIST") {
            Some("Distribution".to_string())
        } else if upper.contains("ACCESS") {
            Some("Access".to_string())
        } else if upper.contains("DMZ") {
            Some("DMZ".to_string())
        } else if upper.contains("MGMT") || upper.contains("MANAGEMENT") {
            Some("Management".to_string())
        } else if upper.contains("PROD") {
            Some("Production".to_string())
        } else if upper.contains("TEST") || upper.contains("QA") {
            Some("Test".to_string())
        } else if upper.contains("DEV") {
            Some("Development".to_string())
        } else {
            None
        };

        (datacenter, tier)
    }

    /// Classify a zone based on naming patterns
    fn classify_zone(&self, comment: &str, network: &str) -> ZoneClassification {
        let upper = comment.to_uppercase();

        if upper.contains("UNUSED") || upper.contains("VACANT") {
            ZoneClassification::Unused
        } else if upper.contains("PCI") {
            ZoneClassification::Pci
        } else if upper.contains("DMZ") {
            ZoneClassification::Dmz
        } else if upper.contains("VPN") || upper.contains("SITE-TO-SITE") {
            ZoneClassification::Vpn
        } else if upper.contains("_P2P_") || upper.contains("-P2P-") {
            ZoneClassification::PointToPoint
        } else if upper.contains("MGMT") || upper.contains("MANAGEMENT") {
            ZoneClassification::Management
        } else if upper.contains("PUBLIC") || network.starts_with("4.") || network.starts_with("8.") {
            ZoneClassification::Public
        } else if upper.contains("PROD") {
            ZoneClassification::Production
        } else if upper.contains("TEST") || upper.contains("QA") {
            ZoneClassification::Test
        } else if upper.contains("DEV") {
            ZoneClassification::Development
        } else if upper.contains("SECURE") || upper.contains("RESTRICTED") {
            ZoneClassification::HighSecurity
        } else {
            ZoneClassification::General
        }
    }

    /// Generate semantic tags from comment
    fn generate_tags(&self, comment: &str) -> Vec<String> {
        let upper = comment.to_uppercase();
        let mut tags = Vec::new();

        // Infrastructure tags
        if upper.contains("CORE") { tags.push("core".to_string()); }
        if upper.contains("DIST") { tags.push("distribution".to_string()); }
        if upper.contains("ASA") || upper.contains("FIREWALL") { tags.push("firewall".to_string()); }
        if upper.contains("SWX") || upper.contains("SWITCH") { tags.push("switch".to_string()); }
        if upper.contains("RTR") || upper.contains("ROUTER") { tags.push("router".to_string()); }

        // Application tags
        if upper.contains("EPIC") { tags.push("epic".to_string()); }
        if upper.contains("CITRIX") { tags.push("citrix".to_string()); }
        if upper.contains("VMW") || upper.contains("VMWARE") || upper.contains("ESX") {
            tags.push("vmware".to_string());
        }

        // Security tags
        if upper.contains("PCI") { tags.push("pci".to_string()); }
        if upper.contains("HIPAA") { tags.push("hipaa".to_string()); }

        // Location tags
        if upper.contains("IDF") { tags.push("idf".to_string()); }
        if upper.contains("BDF") { tags.push("bdf".to_string()); }
        if upper.contains("TELCO") { tags.push("telco".to_string()); }

        tags
    }

    // ========================================================================
    // Query Functions
    // ========================================================================

    /// Lookup an IP address and find its zone
    /// Supports plain IP (10.1.2.3) or CIDR notation (10.1.2.0/24)
    pub fn lookup_ip(&self, ip_str: &str) -> ZoneLookupResult {
        self.ensure_loaded();
        let start = std::time::Instant::now();

        info!("lookup_ip: input='{}', networks_loaded={}", ip_str, self.networks.read().len());

        // Handle CIDR notation - extract the IP part
        let ip_part = if ip_str.contains('/') {
            info!("lookup_ip: detected CIDR notation, trying direct network lookup");
            // Check if it's a direct network lookup first
            if let Some(result) = self.lookup_network_direct(ip_str, start) {
                info!("lookup_ip: direct network match found!");
                return result;
            }
            info!("lookup_ip: no direct match, falling back to IP lookup");
            // Otherwise extract the network address
            ip_str.split('/').next().unwrap_or(ip_str)
        } else {
            ip_str
        };

        // Parse the IP
        let ip = match Ipv4Addr::from_str(ip_part) {
            Ok(ip) => ip,
            Err(_) => {
                return ZoneLookupResult {
                    ip_address: ip_str.to_string(),
                    found: false,
                    zone_info: None,
                    message: "Invalid IP address format".to_string(),
                    is_rfc1918: false,
                    is_unallocated: false,
                    lookup_time_ms: start.elapsed().as_millis() as u64,
                    infoblox: None,
                    parent_zones: None,
                    sibling_zones: None,
                };
            }
        };

        let is_rfc1918 = Self::is_rfc1918(&ip);

        // Search sorted networks (most specific first)
        let sorted = self.sorted_networks.read();
        let mut matching_network: Option<&InfobloxNetwork> = None;
        let mut parent_zones = Vec::new();

        for (network, infoblox) in sorted.iter() {
            if network.contains(ip) {
                if matching_network.is_none() {
                    // First (most specific) match
                    matching_network = Some(infoblox);
                } else {
                    // Parent network
                    parent_zones.push(infoblox.comment.clone());
                }
            }
        }

        let lookup_time = start.elapsed().as_millis() as u64;

        match matching_network {
            Some(infoblox) => {
                let zone_info = self.network_to_zone(infoblox);
                ZoneLookupResult {
                    ip_address: ip_str.to_string(),
                    found: true,
                    zone_info,
                    message: format!("Found in zone: {}", infoblox.comment),
                    is_rfc1918,
                    is_unallocated: false,
                    lookup_time_ms: lookup_time,
                    infoblox: Some(infoblox.clone()),
                    parent_zones: if parent_zones.is_empty() { None } else { Some(parent_zones) },
                    sibling_zones: None,
                }
            }
            None => {
                ZoneLookupResult {
                    ip_address: ip_str.to_string(),
                    found: false,
                    zone_info: None,
                    message: "No matching zone found".to_string(),
                    is_rfc1918,
                    is_unallocated: is_rfc1918,
                    lookup_time_ms: lookup_time,
                    infoblox: None,
                    parent_zones: None,
                    sibling_zones: None,
                }
            }
        }
    }

    /// Direct lookup by network CIDR - checks if the exact network exists
    fn lookup_network_direct(&self, cidr: &str, start: std::time::Instant) -> Option<ZoneLookupResult> {
        let networks = self.networks.read();

        // Try exact match first
        if let Some(infoblox) = networks.get(cidr) {
            let zone_info = self.network_to_zone(infoblox);
            let ip_part = cidr.split('/').next().unwrap_or(cidr);
            let ip: Option<Ipv4Addr> = ip_part.parse().ok();
            let is_rfc1918 = ip.map(|i| Self::is_rfc1918(&i)).unwrap_or(false);

            return Some(ZoneLookupResult {
                ip_address: cidr.to_string(),
                found: true,
                zone_info,
                message: format!("Direct network match: {}", infoblox.comment),
                is_rfc1918,
                is_unallocated: false,
                lookup_time_ms: start.elapsed().as_millis() as u64,
                infoblox: Some(infoblox.clone()),
                parent_zones: None,
                sibling_zones: None,
            });
        }

        // No direct match found
        None
    }

    /// Bulk lookup multiple IPs
    pub fn bulk_lookup(&self, ip_addresses: &[String]) -> BulkLookupResponse {
        self.ensure_loaded();
        let mut results = Vec::with_capacity(ip_addresses.len());
        let mut summary = BulkLookupSummary {
            total_ips: ip_addresses.len(),
            found: 0,
            not_found: 0,
            unallocated: 0,
            invalid: 0,
            by_datacenter: HashMap::new(),
            by_tier: HashMap::new(),
            unique_zones: 0,
        };

        let mut unique_zones = std::collections::HashSet::new();

        for ip in ip_addresses {
            let result = self.lookup_ip(ip);

            if result.found {
                summary.found += 1;
                if let Some(ref zone) = result.zone_info {
                    unique_zones.insert(zone.zone_name.clone());
                    if let Some(ref dc) = zone.datacenter {
                        *summary.by_datacenter.entry(dc.clone()).or_insert(0) += 1;
                    }
                    if let Some(ref tier) = zone.tier {
                        *summary.by_tier.entry(tier.clone()).or_insert(0) += 1;
                    }
                }
            } else if result.is_unallocated {
                summary.unallocated += 1;
            } else if result.message.contains("Invalid") {
                summary.invalid += 1;
            } else {
                summary.not_found += 1;
            }

            results.push(result);
        }

        summary.unique_zones = unique_zones.len();

        BulkLookupResponse { results, summary }
    }

    /// Search zones by name
    pub fn search_zones(&self, query: &str) -> Vec<ZoneSearchResult> {
        self.ensure_loaded();
        let zones = self.zones.read();
        let query_upper = query.to_uppercase();

        let mut results: Vec<ZoneSearchResult> = zones
            .iter()
            .filter_map(|zone| {
                let zone_upper = zone.zone_name.to_uppercase();
                let network_match = zone.network.starts_with(query);
                let name_match = zone_upper.contains(&query_upper);

                if !name_match && !network_match {
                    return None;
                }

                let mut match_fields = Vec::new();
                let mut score = 0.0;

                if network_match {
                    match_fields.push("network".to_string());
                    score += 80.0;
                }
                if name_match {
                    match_fields.push("zone_name".to_string());
                    score += if zone_upper == query_upper { 100.0 } else { 50.0 };
                }

                Some(ZoneSearchResult {
                    zone: zone.clone(),
                    relevance_score: score,
                    match_fields,
                    highlighted_name: zone.zone_name.clone(),
                })
            })
            .collect();

        results.sort_by(|a, b| b.relevance_score.partial_cmp(&a.relevance_score).unwrap());
        results.truncate(100);
        results
    }

    /// Get all zones with optional filtering
    pub fn get_zones(&self, filter: Option<&ZoneFilter>) -> Vec<ZoneInfo> {
        self.ensure_loaded();
        let zones = self.zones.read();

        match filter {
            None => zones.clone(),
            Some(f) => {
                zones.iter()
                    .filter(|z| self.zone_matches_filter(z, f))
                    .cloned()
                    .collect()
            }
        }
    }

    /// Check if a zone matches filter criteria
    fn zone_matches_filter(&self, zone: &ZoneInfo, filter: &ZoneFilter) -> bool {
        // Datacenter filter
        if let Some(ref dcs) = filter.datacenters {
            if !dcs.is_empty() {
                if let Some(ref zdc) = zone.datacenter {
                    if !dcs.contains(zdc) {
                        return false;
                    }
                } else {
                    return false;
                }
            }
        }

        // Tier filter
        if let Some(ref tiers) = filter.tiers {
            if !tiers.is_empty() {
                if let Some(ref ztier) = zone.tier {
                    if !tiers.contains(ztier) {
                        return false;
                    }
                } else {
                    return false;
                }
            }
        }

        // VLAN range filter
        if let Some(vmin) = filter.vlan_min {
            if zone.vlan.map_or(true, |v| v < vmin) {
                return false;
            }
        }
        if let Some(vmax) = filter.vlan_max {
            if zone.vlan.map_or(true, |v| v > vmax) {
                return false;
            }
        }

        // Host count filter
        if let Some(min) = filter.min_hosts {
            if zone.usable_hosts < min {
                return false;
            }
        }
        if let Some(max) = filter.max_hosts {
            if zone.usable_hosts > max {
                return false;
            }
        }

        // Search term filter
        if let Some(ref term) = filter.search_term {
            let upper = term.to_uppercase();
            if !zone.zone_name.to_uppercase().contains(&upper) {
                return false;
            }
        }

        // Network prefix filter
        if let Some(ref prefix) = filter.network_prefix {
            if !zone.network.starts_with(prefix) {
                return false;
            }
        }

        true
    }

    /// Get zone statistics
    pub fn get_statistics(&self) -> ZoneStatistics {
        self.ensure_loaded();
        let zones = self.zones.read();

        let mut stats = ZoneStatistics {
            total_zones: zones.len(),
            total_networks: zones.len(),
            total_usable_ips: 0,
            by_datacenter: HashMap::new(),
            by_tier: HashMap::new(),
            by_classification: HashMap::new(),
            vlan_range: None,
            network_size_distribution: Vec::new(),
        };

        let mut vlans = Vec::new();
        let mut prefix_counts: HashMap<u8, (usize, u64)> = HashMap::new();

        for zone in zones.iter() {
            stats.total_usable_ips += zone.usable_hosts as u64;

            // By datacenter
            if let Some(ref dc) = zone.datacenter {
                let entry = stats.by_datacenter.entry(dc.clone()).or_default();
                entry.zone_count += 1;
                entry.network_count += 1;
                entry.total_ips += zone.usable_hosts as u64;
                if let Some(vlan) = zone.vlan {
                    entry.vlan_count += 1;
                    vlans.push(vlan);
                }
                if let Some(ref tier) = zone.tier {
                    if !entry.tiers.contains(tier) {
                        entry.tiers.push(tier.clone());
                    }
                }
            }

            // By tier
            if let Some(ref tier) = zone.tier {
                let entry = stats.by_tier.entry(tier.clone()).or_default();
                entry.zone_count += 1;
                entry.total_ips += zone.usable_hosts as u64;
                if let Some(ref dc) = zone.datacenter {
                    if !entry.datacenters.contains(dc) {
                        entry.datacenters.push(dc.clone());
                    }
                }
            }

            // By classification
            let class_name = zone.classification.to_string();
            *stats.by_classification.entry(class_name).or_insert(0) += 1;

            // Network size distribution
            let entry = prefix_counts.entry(zone.cidr_prefix).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += zone.usable_hosts as u64;

            // Track VLANs
            if let Some(vlan) = zone.vlan {
                vlans.push(vlan);
            }
        }

        // Calculate average network sizes for tiers
        for (_, tier_stats) in stats.by_tier.iter_mut() {
            if tier_stats.zone_count > 0 {
                tier_stats.avg_network_size = tier_stats.total_ips as f32 / tier_stats.zone_count as f32;
            }
        }

        // Calculate VLAN range
        if !vlans.is_empty() {
            vlans.sort();
            vlans.dedup();
            let min = *vlans.first().unwrap();
            let max = *vlans.last().unwrap();

            // Find gaps
            let mut gaps = Vec::new();
            for i in 0..vlans.len() - 1 {
                if vlans[i + 1] - vlans[i] > 1 {
                    gaps.push((vlans[i] + 1, vlans[i + 1] - 1));
                }
            }

            stats.vlan_range = Some(VlanRange {
                min,
                max,
                count: vlans.len(),
                gaps,
            });
        }

        // Network size distribution
        let total_networks = stats.total_networks as f32;
        stats.network_size_distribution = prefix_counts
            .into_iter()
            .map(|(prefix, (count, hosts))| NetworkSizeGroup {
                prefix_length: prefix,
                count,
                total_hosts: hosts,
                percentage: (count as f32 / total_networks) * 100.0,
            })
            .collect();
        stats.network_size_distribution.sort_by_key(|g| g.prefix_length);

        stats
    }

    /// Get Infoblox network records for browsing
    pub fn get_networks(&self, limit: usize, offset: usize) -> (Vec<InfobloxNetwork>, usize) {
        self.ensure_loaded();
        let networks = self.networks.read();
        let total = networks.len();
        let records: Vec<InfobloxNetwork> = networks
            .values()
            .skip(offset)
            .take(limit)
            .cloned()
            .collect();
        (records, total)
    }

    /// Search Infoblox networks across all fields
    /// Searches: network, comment, VLAN names, VRF name/description, IPAM utilization
    pub fn search_networks(&self, query: &str) -> Vec<InfobloxNetwork> {
        self.ensure_loaded();
        let networks = self.networks.read();
        let query_lower = query.to_lowercase();
        let query_upper = query.to_uppercase();

        debug!("search_networks: query='{}', searching {} networks", query, networks.len());

        networks
            .values()
            .filter(|n| {
                // Network CIDR match
                n.network.contains(query) ||
                // Comment match (case-insensitive)
                n.comment.to_uppercase().contains(&query_upper) ||
                // VLAN name match (assigned or discovered)
                n.assigned_vlan_name.as_ref().map(|v| v.to_lowercase().contains(&query_lower)).unwrap_or(false) ||
                n.discovered_vlan_name.as_ref().map(|v| v.to_lowercase().contains(&query_lower)).unwrap_or(false) ||
                n.assigned_vlan_id.as_ref().map(|v| v.contains(query)).unwrap_or(false) ||
                n.discovered_vlan_id.as_ref().map(|v| v.contains(query)).unwrap_or(false) ||
                // VRF match
                n.vrf_name.as_ref().map(|v| v.to_lowercase().contains(&query_lower)).unwrap_or(false) ||
                n.vrf_description.as_ref().map(|v| v.to_lowercase().contains(&query_lower)).unwrap_or(false) ||
                n.vrf_rd.as_ref().map(|v| v.contains(query)).unwrap_or(false) ||
                // BGP AS match
                n.bgp_as.as_ref().map(|v| v.contains(query)).unwrap_or(false) ||
                // IPAM utilization match
                n.ipam_utilization.as_ref().map(|v| v.contains(query)).unwrap_or(false)
            })
            .take(200) // Increased limit for broader search
            .cloned()
            .collect()
    }

    /// Get total network count
    pub fn get_network_count(&self) -> usize {
        self.ensure_loaded();
        self.networks.read().len()
    }

    /// Check if IP is RFC1918 private
    fn is_rfc1918(ip: &Ipv4Addr) -> bool {
        let octets = ip.octets();
        // 10.0.0.0/8
        octets[0] == 10 ||
        // 172.16.0.0/12
        (octets[0] == 172 && (octets[1] >= 16 && octets[1] <= 31)) ||
        // 192.168.0.0/16
        (octets[0] == 192 && octets[1] == 168)
    }

    /// Calculate subnet details
    pub fn calculate_subnet(&self, cidr: &str) -> Result<SubnetCalculation, String> {
        let network = Ipv4Network::from_str(cidr)
            .map_err(|e| format!("Invalid CIDR notation: {}", e))?;

        let prefix = network.prefix();
        let network_addr = network.network();
        let broadcast = network.broadcast();

        let total_addresses = 2u32.pow(32 - prefix as u32);
        let usable_hosts = if prefix >= 31 { total_addresses } else { total_addresses.saturating_sub(2) };

        let first_usable = if prefix < 31 {
            Ipv4Addr::from(u32::from(network_addr) + 1)
        } else {
            network_addr
        };

        let last_usable = if prefix < 31 {
            Ipv4Addr::from(u32::from(broadcast) - 1)
        } else {
            broadcast
        };

        let mask = network.mask();
        let wildcard = Ipv4Addr::from(!u32::from(mask));

        let ip_class = match network_addr.octets()[0] {
            0..=127 => "A",
            128..=191 => "B",
            192..=223 => "C",
            224..=239 => "D (Multicast)",
            240..=255 => "E (Reserved)",
        };

        Ok(SubnetCalculation {
            input: cidr.to_string(),
            network_address: network_addr.to_string(),
            broadcast_address: broadcast.to_string(),
            first_usable: first_usable.to_string(),
            last_usable: last_usable.to_string(),
            subnet_mask: mask.to_string(),
            wildcard_mask: wildcard.to_string(),
            prefix_length: prefix,
            total_addresses,
            usable_hosts,
            binary_network: format!("{:032b}", u32::from(network_addr)),
            binary_mask: format!("{:032b}", u32::from(mask)),
            ip_class: ip_class.to_string(),
            is_private: Self::is_rfc1918(&network_addr),
        })
    }
}
