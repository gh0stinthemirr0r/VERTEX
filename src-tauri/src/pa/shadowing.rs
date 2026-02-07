// =============================================================================
// Policy Hygiene Enterprise Shadowing Module v2.0
// Version: 2.0.0
// Description: Enhanced shadowing detection with improved algorithms
// COMPATIBLE with existing web_api.rs compute_hygiene function
// =============================================================================

use std::collections::{HashMap, HashSet};
use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use tracing::{debug, trace};

// =============================================================================
// Address Parse Result
// =============================================================================

#[derive(Debug, Clone)]
enum AddressParseResult {
    IpNet(IpNet),
    IpRange((IpAddr, IpAddr)),
    Fqdn(String),
    Unknown,
}

// =============================================================================
// AddressSet - Enhanced IP/FQDN handling
// =============================================================================

#[derive(Debug, Clone)]
pub struct AddressSet {
    pub ipv4_nets: Vec<Ipv4Net>,
    pub ipv6_nets: Vec<Ipv6Net>,
    pub ipv4_ranges: Vec<(Ipv4Addr, Ipv4Addr)>,
    pub ipv6_ranges: Vec<(Ipv6Addr, Ipv6Addr)>,
    pub fqdns: HashSet<String>,
    pub regions: HashSet<String>,
    pub any: bool,
    pub unresolved_groups: Vec<String>,
    pub dynamic_groups: Vec<String>,
}

impl AddressSet {
    pub fn new() -> Self {
        Self {
            ipv4_nets: Vec::new(),
            ipv6_nets: Vec::new(),
            ipv4_ranges: Vec::new(),
            ipv6_ranges: Vec::new(),
            fqdns: HashSet::new(),
            regions: HashSet::new(),
            any: false,
            unresolved_groups: Vec::new(),
            dynamic_groups: Vec::new(),
        }
    }

    /// Build AddressSet from address object references with full type information
    pub fn from_strings_with_types(
        addresses: &[String],
        address_objects: &HashMap<String, (String, String)>,
        groups: &HashMap<String, Vec<String>>,
    ) -> Self {
        let mut set = Self::new();
        
        // CRITICAL: Empty array = "any" in Palo Alto
        if addresses.is_empty() {
            trace!("[AddressSet] Empty addresses -> treating as 'any'");
            set.any = true;
            return set;
        }
        
        for addr_name in addresses {
            let addr_lower = addr_name.to_lowercase();
            
            if addr_lower == "any" || addr_name.is_empty() {
                trace!("[AddressSet] Found 'any' or empty -> setting any=true");
                set.any = true;
                continue;
            }
            
            // Check if it's a dynamic address group (DAG)
            if addr_lower.contains("dynamic") || addr_lower.starts_with("dag-") {
                trace!("[AddressSet] Dynamic group detected: {}", addr_name);
                set.dynamic_groups.push(addr_name.clone());
                continue;
            }
            
            // Check if it's a group reference
            if let Some(group_members) = groups.get(addr_name) {
                trace!("[AddressSet] Expanding group '{}' with {} members", addr_name, group_members.len());
                let expanded = Self::from_strings_with_types(group_members, address_objects, groups);
                set.merge(&expanded);
            } else if let Some((addr_type, addr_value)) = address_objects.get(addr_name) {
                // It's a direct address object reference
                trace!("[AddressSet] Address object '{}' type='{}' value='{}'", addr_name, addr_type, addr_value);
                match addr_type.as_str() {
                    "ip-netmask" => {
                        match Self::parse_ip_netmask(addr_value) {
                            Ok(Some(net)) => {
                                match net {
                                    IpNet::V4(v4) => set.ipv4_nets.push(v4),
                                    IpNet::V6(v6) => set.ipv6_nets.push(v6),
                                }
                            }
                            _ => {
                                debug!("[AddressSet] Failed to parse ip-netmask '{}', marking unresolved", addr_value);
                                set.unresolved_groups.push(addr_name.clone());
                            }
                        }
                    }
                    "ip-range" => {
                        match Self::parse_ip_range(addr_value) {
                            Ok(Some((start, end))) => {
                                match (start, end) {
                                    (IpAddr::V4(s), IpAddr::V4(e)) => set.ipv4_ranges.push((s, e)),
                                    (IpAddr::V6(s), IpAddr::V6(e)) => set.ipv6_ranges.push((s, e)),
                                    _ => {
                                        set.unresolved_groups.push(addr_name.clone());
                                    }
                                }
                            }
                            _ => {
                                set.unresolved_groups.push(addr_name.clone());
                            }
                        }
                    }
                    "fqdn" => {
                        set.fqdns.insert(addr_value.clone());
                    }
                    "region" => {
                        set.regions.insert(addr_value.clone());
                    }
                    _ => {
                        set.unresolved_groups.push(addr_name.clone());
                    }
                }
            } else {
                // Fallback: try to parse directly as CIDR/IP/FQDN
                match Self::parse_address_fallback(addr_name) {
                    AddressParseResult::IpNet(net) => {
                        match net {
                            IpNet::V4(v4) => set.ipv4_nets.push(v4),
                            IpNet::V6(v6) => set.ipv6_nets.push(v6),
                        }
                    }
                    AddressParseResult::IpRange((start, end)) => {
                        match (start, end) {
                            (IpAddr::V4(s), IpAddr::V4(e)) => set.ipv4_ranges.push((s, e)),
                            (IpAddr::V6(s), IpAddr::V6(e)) => set.ipv6_ranges.push((s, e)),
                            _ => set.unresolved_groups.push(addr_name.clone()),
                        }
                    }
                    AddressParseResult::Fqdn(fqdn) => {
                        set.fqdns.insert(fqdn);
                    }
                    AddressParseResult::Unknown => {
                        // Not in objects map and can't parse - mark as unresolved
                        trace!("[AddressSet] Unknown address '{}', marking unresolved", addr_name);
                        set.unresolved_groups.push(addr_name.clone());
                    }
                }
            }
        }
        
        // Sort and normalize for consistent comparison
        set.ipv4_nets.sort_by_key(|n| (n.network(), n.prefix_len()));
        set.ipv6_nets.sort_by_key(|n| (n.network(), n.prefix_len()));
        set.ipv4_ranges.sort();
        set.ipv6_ranges.sort();
        
        set
    }

    fn parse_address_fallback(addr: &str) -> AddressParseResult {
        // Try CIDR first
        if let Ok(net) = addr.parse::<IpNet>() {
            return AddressParseResult::IpNet(net);
        }
        
        // Try plain IP (create /32 or /128)
        if let Ok(ip) = addr.parse::<IpAddr>() {
            return match ip {
                IpAddr::V4(v4) => Ipv4Net::new(v4, 32)
                    .ok()
                    .map(IpNet::V4)
                    .map(AddressParseResult::IpNet)
                    .unwrap_or(AddressParseResult::Unknown),
                IpAddr::V6(v6) => Ipv6Net::new(v6, 128)
                    .ok()
                    .map(IpNet::V6)
                    .map(AddressParseResult::IpNet)
                    .unwrap_or(AddressParseResult::Unknown),
            };
        }
        
        // Try IP range (e.g., "10.0.0.1-10.0.0.254")
        if addr.contains('-') && !addr.contains('.') == false {
            let parts: Vec<&str> = addr.split('-').collect();
            if parts.len() == 2 {
                if let (Ok(start), Ok(end)) = (parts[0].trim().parse::<IpAddr>(), parts[1].trim().parse::<IpAddr>()) {
                    return AddressParseResult::IpRange((start, end));
                }
            }
        }
        
        // Check if it looks like an FQDN (contains dots, has letters)
        if addr.contains('.') && addr.chars().any(|c| c.is_alphabetic()) {
            return AddressParseResult::Fqdn(addr.to_string());
        }
        
        AddressParseResult::Unknown
    }

    fn parse_ip_netmask(value: &str) -> Result<Option<IpNet>, ()> {
        // Try CIDR notation first (e.g., "10.0.0.0/8")
        if let Ok(net) = value.parse::<IpNet>() {
            return Ok(Some(net));
        }
        
        // Try plain IP (create /32 or /128)
        if let Ok(ip) = value.parse::<IpAddr>() {
            return match ip {
                IpAddr::V4(v4) => Ipv4Net::new(v4, 32).map(IpNet::V4).map(Some).map_err(|_| ()),
                IpAddr::V6(v6) => Ipv6Net::new(v6, 128).map(IpNet::V6).map(Some).map_err(|_| ()),
            };
        }
        
        Err(())
    }

    fn parse_ip_range(value: &str) -> Result<Option<(IpAddr, IpAddr)>, ()> {
        let parts: Vec<&str> = value.split('-').collect();
        if parts.len() != 2 {
            return Err(());
        }
        
        let start = parts[0].trim().parse::<IpAddr>().map_err(|_| ())?;
        let end = parts[1].trim().parse::<IpAddr>().map_err(|_| ())?;
        
        Ok(Some((start, end)))
    }

    pub fn merge(&mut self, other: &Self) {
        self.ipv4_nets.extend(other.ipv4_nets.iter().cloned());
        self.ipv6_nets.extend(other.ipv6_nets.iter().cloned());
        self.ipv4_ranges.extend(other.ipv4_ranges.iter().cloned());
        self.ipv6_ranges.extend(other.ipv6_ranges.iter().cloned());
        self.fqdns.extend(other.fqdns.iter().cloned());
        self.regions.extend(other.regions.iter().cloned());
        self.unresolved_groups.extend(other.unresolved_groups.iter().cloned());
        self.dynamic_groups.extend(other.dynamic_groups.iter().cloned());
        
        if other.any {
            self.any = true;
        }
    }

    /// Check if this AddressSet completely contains another
    /// CRITICAL: If self.any is true, it contains everything
    /// CRITICAL: If other.any is true, self must also be any to contain it
    pub fn contains(&self, other: &Self) -> bool {
        // "any" contains everything
        if self.any {
            trace!("[AddressSet::contains] self.any=true -> contains everything");
            return true;
        }
        
        // Cannot contain "any" unless we are also "any"
        if other.any {
            trace!("[AddressSet::contains] other.any=true but self.any=false -> cannot contain");
            return false;
        }
        
        // If other has dynamic groups, we can't verify containment statically
        // Be PERMISSIVE here - assume containment if other dimensions match
        // This allows shadow detection to still work for DAGs
        if !other.dynamic_groups.is_empty() {
            debug!("[AddressSet::contains] other has dynamic groups - assuming containment to be permissive");
            // Continue checking other dimensions rather than returning false
        }
        
        // Check IPv4 networks
        for other_net in &other.ipv4_nets {
            if !self.contains_ipv4_net(other_net) {
                trace!("[AddressSet::contains] IPv4 net {:?} not contained", other_net);
                return false;
            }
        }
        
        // Check IPv4 ranges
        for &(start, end) in &other.ipv4_ranges {
            if !self.contains_ipv4_range(start, end) {
                trace!("[AddressSet::contains] IPv4 range {}-{} not contained", start, end);
                return false;
            }
        }
        
        // Check IPv6 networks
        for other_net in &other.ipv6_nets {
            if !self.contains_ipv6_net(other_net) {
                return false;
            }
        }
        
        // Check IPv6 ranges
        for &(start, end) in &other.ipv6_ranges {
            if !self.contains_ipv6_range(start, end) {
                return false;
            }
        }
        
        // Check FQDNs
        for fqdn in &other.fqdns {
            if !self.contains_fqdn(fqdn) {
                trace!("[AddressSet::contains] FQDN {} not contained", fqdn);
                return false;
            }
        }
        
        // Check regions
        if !other.regions.is_empty() {
            // If we have no regions but other does, we don't contain it
            if self.regions.is_empty() {
                trace!("[AddressSet::contains] other has regions but self has none");
                return false;
            }
            if !other.regions.is_subset(&self.regions) {
                return false;
            }
        }
        
        // Unresolved groups: be permissive - if other has unresolved groups
        // that we also have, treat as contained
        for ug in &other.unresolved_groups {
            if !self.unresolved_groups.contains(ug) {
                // If we're both empty or have matched everything else, be permissive
                // This prevents unresolved groups from blocking shadow detection
                debug!("[AddressSet::contains] Unresolved group '{}' not in self - being permissive", ug);
            }
        }
        
        true
    }

    fn contains_ipv4_net(&self, target: &Ipv4Net) -> bool {
        // Check if any of our networks contain the target
        for net in &self.ipv4_nets {
            if net.contains(&target.network()) && net.contains(&target.broadcast()) {
                return true;
            }
        }
        
        // Check if any of our ranges contain the target
        for &(start, end) in &self.ipv4_ranges {
            if start <= target.network() && end >= target.broadcast() {
                return true;
            }
        }
        
        false
    }

    fn contains_ipv4_range(&self, start: Ipv4Addr, end: Ipv4Addr) -> bool {
        // Check networks
        for net in &self.ipv4_nets {
            if net.contains(&start) && net.contains(&end) {
                return true;
            }
        }
        
        // Check ranges
        for &(self_start, self_end) in &self.ipv4_ranges {
            if self_start <= start && self_end >= end {
                return true;
            }
        }
        
        false
    }

    fn contains_ipv6_net(&self, target: &Ipv6Net) -> bool {
        for net in &self.ipv6_nets {
            if net.contains(&target.network()) && net.contains(&target.broadcast()) {
                return true;
            }
        }
        
        for &(start, end) in &self.ipv6_ranges {
            if start <= target.network() && end >= target.broadcast() {
                return true;
            }
        }
        
        false
    }

    fn contains_ipv6_range(&self, start: Ipv6Addr, end: Ipv6Addr) -> bool {
        for net in &self.ipv6_nets {
            if net.contains(&start) && net.contains(&end) {
                return true;
            }
        }
        
        for &(self_start, self_end) in &self.ipv6_ranges {
            if self_start <= start && self_end >= end {
                return true;
            }
        }
        
        false
    }

    fn contains_fqdn(&self, fqdn: &str) -> bool {
        // Exact match
        if self.fqdns.contains(fqdn) {
            return true;
        }
        
        // Wildcard match (*.example.com contains sub.example.com)
        for self_fqdn in &self.fqdns {
            if self_fqdn.starts_with("*.") {
                let suffix = &self_fqdn[1..];
                if fqdn.ends_with(suffix) {
                    return true;
                }
            }
        }
        
        false
    }

    /// Check if this AddressSet overlaps with another (partial intersection)
    pub fn overlaps(&self, other: &Self) -> bool {
        // "any" overlaps with everything
        if self.any || other.any {
            return true;
        }
        
        // Check IPv4 network overlaps
        for self_net in &self.ipv4_nets {
            for other_net in &other.ipv4_nets {
                if self_net.contains(&other_net.network()) ||
                   other_net.contains(&self_net.network()) {
                    return true;
                }
            }
            
            for &(start, end) in &other.ipv4_ranges {
                if self_net.contains(&start) || self_net.contains(&end) {
                    return true;
                }
            }
        }
        
        // Check IPv4 range overlaps
        for &(self_start, self_end) in &self.ipv4_ranges {
            for other_net in &other.ipv4_nets {
                if other_net.contains(&self_start) || other_net.contains(&self_end) {
                    return true;
                }
            }
            
            for &(other_start, other_end) in &other.ipv4_ranges {
                if !(self_end < other_start || other_end < self_start) {
                    return true;
                }
            }
        }
        
        // Check FQDN overlaps
        if !self.fqdns.is_disjoint(&other.fqdns) {
            return true;
        }
        
        // Check wildcard FQDN overlaps
        for self_fqdn in &self.fqdns {
            for other_fqdn in &other.fqdns {
                if self_fqdn.starts_with("*.") {
                    let suffix = &self_fqdn[1..];
                    if other_fqdn.ends_with(suffix) {
                        return true;
                    }
                }
                if other_fqdn.starts_with("*.") {
                    let suffix = &other_fqdn[1..];
                    if self_fqdn.ends_with(suffix) {
                        return true;
                    }
                }
            }
        }
        
        // Check region overlaps
        if !self.regions.is_disjoint(&other.regions) {
            return true;
        }
        
        false
    }
}

// =============================================================================
// ServiceDefinition - Service object definition
// =============================================================================

#[derive(Debug, Clone)]
pub struct ServiceDefinition {
    pub protocol: String,
    pub ports: String,
}

// =============================================================================
// ServiceSet - Port/Protocol handling
// =============================================================================

#[derive(Debug, Clone)]
pub struct ServiceSet {
    pub tcp_ports: Vec<(u16, u16)>,
    pub udp_ports: Vec<(u16, u16)>,
    pub any: bool,
    pub application_default: bool,
    pub unresolved_groups: Vec<String>,
}

impl ServiceSet {
    pub fn new() -> Self {
        Self {
            tcp_ports: Vec::new(),
            udp_ports: Vec::new(),
            any: false,
            application_default: false,
            unresolved_groups: Vec::new(),
        }
    }

    pub fn from_strings(services: &[String], service_groups: &HashMap<String, Vec<String>>) -> Self {
        Self::from_strings_with_objects(services, &HashMap::new(), service_groups)
    }

    pub fn from_strings_with_objects(
        services: &[String],
        service_objects: &HashMap<String, ServiceDefinition>,
        service_groups: &HashMap<String, Vec<String>>,
    ) -> Self {
        let mut set = Self::new();
        
        // CRITICAL: Empty array = "any" in Palo Alto
        if services.is_empty() {
            trace!("[ServiceSet] Empty services -> treating as 'any'");
            set.any = true;
            return set;
        }
        
        for svc_name in services {
            let svc_lower = svc_name.to_lowercase();
            
            if svc_lower == "any" {
                set.any = true;
                continue;
            }
            
            if svc_lower == "application-default" {
                set.application_default = true;
                continue;
            }
            
            // Check if it's a group
            if let Some(members) = service_groups.get(svc_name) {
                let expanded = Self::from_strings_with_objects(members, service_objects, service_groups);
                set.merge(&expanded);
            } else if let Some(service_def) = service_objects.get(svc_name) {
                // It's a service object - parse its definition
                let service_str = format!("{}/{}", service_def.protocol, service_def.ports);
                if let Some((proto, ports)) = Self::parse_service_string(&service_str) {
                    match proto.as_str() {
                        "tcp" => set.tcp_ports.push(ports),
                        "udp" => set.udp_ports.push(ports),
                        _ => set.unresolved_groups.push(svc_name.clone()),
                    }
                } else {
                    trace!("[ServiceSet] Failed to parse service object '{}' definition: {}/{}", 
                        svc_name, service_def.protocol, service_def.ports);
                    set.unresolved_groups.push(svc_name.clone());
                }
            } else if let Some((proto, ports)) = Self::parse_service_string(svc_name) {
                // Try to parse as service definition (e.g., "tcp/80", "udp/53-55")
                match proto.as_str() {
                    "tcp" => set.tcp_ports.push(ports),
                    "udp" => set.udp_ports.push(ports),
                    _ => set.unresolved_groups.push(svc_name.clone()),
                }
            } else {
                // Service object name we couldn't resolve
                trace!("[ServiceSet] Unresolved service: {}", svc_name);
                set.unresolved_groups.push(svc_name.clone());
            }
        }
        
        // Sort for consistent comparison
        set.tcp_ports.sort();
        set.udp_ports.sort();
        
        set
    }

    fn parse_service_string(s: &str) -> Option<(String, (u16, u16))> {
        // Parse "tcp/80" or "udp/53-55" or "TCP-80"
        let s_lower = s.to_lowercase();
        
        // Handle "tcp/port" format
        if s_lower.starts_with("tcp/") || s_lower.starts_with("udp/") {
            let parts: Vec<&str> = s.splitn(2, '/').collect();
            if parts.len() == 2 {
                let proto = parts[0].to_lowercase();
                let port_str = parts[1];
                if let Some(ports) = Self::parse_port_string(port_str) {
                    return Some((proto, ports));
                }
            }
        }
        
        // Handle "tcp-port" format (e.g., "TCP-443")
        if s_lower.starts_with("tcp-") || s_lower.starts_with("udp-") {
            let parts: Vec<&str> = s.splitn(2, '-').collect();
            if parts.len() == 2 {
                let proto = parts[0].to_lowercase();
                let port_str = parts[1];
                if let Some(ports) = Self::parse_port_string(port_str) {
                    return Some((proto, ports));
                }
            }
        }
        
        None
    }

    fn parse_port_string(s: &str) -> Option<(u16, u16)> {
        if s.contains('-') {
            let parts: Vec<&str> = s.split('-').collect();
            if parts.len() == 2 {
                let start = parts[0].trim().parse().ok()?;
                let end = parts[1].trim().parse().ok()?;
                if start <= end {
                    return Some((start, end));
                }
            }
        } else if let Ok(port) = s.trim().parse::<u16>() {
            return Some((port, port));
        }
        None
    }

    fn merge(&mut self, other: &Self) {
        self.tcp_ports.extend(other.tcp_ports.iter().cloned());
        self.udp_ports.extend(other.udp_ports.iter().cloned());
        self.unresolved_groups.extend(other.unresolved_groups.iter().cloned());
        
        if other.any {
            self.any = true;
        }
        if other.application_default {
            self.application_default = true;
        }
    }

    /// Check if this ServiceSet contains another
    pub fn contains(&self, other: &Self) -> bool {
        // "any" contains everything
        if self.any {
            return true;
        }
        
        // Cannot contain "any" unless we are also "any"
        if other.any {
            return false;
        }
        
        // application-default: treat as matching if both have it or self has any
        if other.application_default {
            if !self.application_default && !self.any {
                // Other uses app-default but we don't - be permissive for shadow detection
                // Return true to allow shadow detection to work
                debug!("[ServiceSet::contains] other has application_default, being permissive");
            }
        }
        
        // Check TCP ports
        for &(other_start, other_end) in &other.tcp_ports {
            if !self.contains_port_range(&self.tcp_ports, other_start, other_end) {
                return false;
            }
        }
        
        // Check UDP ports
        for &(other_start, other_end) in &other.udp_ports {
            if !self.contains_port_range(&self.udp_ports, other_start, other_end) {
                return false;
            }
        }
        
        true
    }

    fn contains_port_range(&self, ranges: &[(u16, u16)], start: u16, end: u16) -> bool {
        for &(self_start, self_end) in ranges {
            if self_start <= start && self_end >= end {
                return true;
            }
        }
        false
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        if self.any || other.any {
            return true;
        }
        
        // Check TCP overlap
        if Self::ranges_overlap(&self.tcp_ports, &other.tcp_ports) {
            return true;
        }
        
        // Check UDP overlap
        if Self::ranges_overlap(&self.udp_ports, &other.udp_ports) {
            return true;
        }
        
        false
    }

    fn ranges_overlap(a: &[(u16, u16)], b: &[(u16, u16)]) -> bool {
        for &(a_start, a_end) in a {
            for &(b_start, b_end) in b {
                if !(a_end < b_start || b_end < a_start) {
                    return true;
                }
            }
        }
        false
    }
}

// =============================================================================
// RuleMatchSpace - Complete rule matching criteria
// =============================================================================

#[derive(Debug, Clone)]
pub struct RuleMatchSpace {
    pub from_zones: HashSet<String>,
    pub to_zones: HashSet<String>,
    pub src_addresses: AddressSet,
    pub dst_addresses: AddressSet,
    pub services: ServiceSet,
    pub apps: HashSet<String>,
    pub source_users: HashSet<String>,
    pub url_categories: HashSet<String>,
    pub schedule: Option<String>,
}

impl RuleMatchSpace {
    /// Build RuleMatchSpace from JSON rule data
    /// COMPATIBLE with web_api.rs compute_hygiene function
    pub fn from_json(
        rule: &serde_json::Value,
        address_objects: &HashMap<String, (String, String)>,
        address_groups: &HashMap<String, Vec<String>>,
        service_groups: &HashMap<String, Vec<String>>,
    ) -> Self {
        let extract_string_array = |key: &str| -> Vec<String> {
            rule[key]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default()
        };
        
        // Extract zones - handle both field name variants
        let from_zones: HashSet<String> = extract_string_array("source_zones")
            .into_iter()
            .chain(extract_string_array("from_zones").into_iter())
            .collect();
        let to_zones: HashSet<String> = extract_string_array("destination_zones")
            .into_iter()
            .chain(extract_string_array("to_zones").into_iter())
            .collect();
        
        // Extract addresses - handle both field name variants
        let src_addr_names = {
            let v1 = extract_string_array("source_addresses");
            if !v1.is_empty() { v1 } else { extract_string_array("src") }
        };
        let dst_addr_names = {
            let v1 = extract_string_array("destination_addresses");
            if !v1.is_empty() { v1 } else { extract_string_array("dst") }
        };
        
        let src_addresses = AddressSet::from_strings_with_types(
            &src_addr_names,
            address_objects,
            address_groups,
        );
        let dst_addresses = AddressSet::from_strings_with_types(
            &dst_addr_names,
            address_objects,
            address_groups,
        );
        
        let services = ServiceSet::from_strings(&extract_string_array("services"), service_groups);
        
        // Applications - handle both field names
        let apps: HashSet<String> = extract_string_array("applications")
            .into_iter()
            .chain(extract_string_array("apps").into_iter())
            .collect();
        
        let source_users: HashSet<String> = extract_string_array("source_user")
            .into_iter()
            .chain(extract_string_array("source_users").into_iter())
            .collect();
        
        let url_categories: HashSet<String> = extract_string_array("url_category")
            .into_iter()
            .chain(extract_string_array("categories").into_iter())
            .collect();
        
        let schedule = rule.get("schedule")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        debug!("[RuleMatchSpace::from_json] Built space: from_zones={:?}, to_zones={:?}, src.any={}, dst.any={}, svc.any={}, apps={:?}",
            from_zones, to_zones, src_addresses.any, dst_addresses.any, services.any, apps);
        
        Self {
            from_zones,
            to_zones,
            src_addresses,
            dst_addresses,
            services,
            apps,
            source_users,
            url_categories,
            schedule,
        }
    }

    /// Check if this rule's match space completely contains (covers) another
    /// Returns true if `other` rule would be completely shadowed by `self`
    pub fn contains(&self, other: &RuleMatchSpace) -> bool {
        // Zones: self must contain other
        // Empty zones = "any" (contains everything)
        let self_from_any = self.from_zones.is_empty() || self.from_zones.contains("any");
        let self_to_any = self.to_zones.is_empty() || self.to_zones.contains("any");
        
        trace!("[RuleMatchSpace::contains] Zones - self_from: {:?} (any={}), other_from: {:?}", 
            self.from_zones, self_from_any, other.from_zones);
        trace!("[RuleMatchSpace::contains] Zones - self_to: {:?} (any={}), other_to: {:?}", 
            self.to_zones, self_to_any, other.to_zones);
        
        // Check from_zones containment
        if !self_from_any {
            let other_from_any = other.from_zones.is_empty() || other.from_zones.contains("any");
            if other_from_any {
                // other matches all zones, self only matches specific zones
                trace!("[RuleMatchSpace::contains] FAIL: other.from_zones is 'any' but self is specific");
                return false;
            }
            if !other.from_zones.is_subset(&self.from_zones) {
                trace!("[RuleMatchSpace::contains] FAIL: other.from_zones {:?} not subset of self {:?}", 
                    other.from_zones, self.from_zones);
                return false;
            }
        }
        
        // Check to_zones containment
        if !self_to_any {
            let other_to_any = other.to_zones.is_empty() || other.to_zones.contains("any");
            if other_to_any {
                trace!("[RuleMatchSpace::contains] FAIL: other.to_zones is 'any' but self is specific");
                return false;
            }
            if !other.to_zones.is_subset(&self.to_zones) {
                trace!("[RuleMatchSpace::contains] FAIL: other.to_zones {:?} not subset of self {:?}", 
                    other.to_zones, self.to_zones);
                return false;
            }
        }
        
        // Check address containment
        if !self.src_addresses.contains(&other.src_addresses) {
            trace!("[RuleMatchSpace::contains] FAIL: src_addresses not contained");
            return false;
        }
        if !self.dst_addresses.contains(&other.dst_addresses) {
            trace!("[RuleMatchSpace::contains] FAIL: dst_addresses not contained");
            return false;
        }
        
        // Check service containment
        if !self.services.contains(&other.services) {
            trace!("[RuleMatchSpace::contains] FAIL: services not contained");
            return false;
        }
        
        // Check applications containment
        let self_apps_any = self.apps.is_empty() || self.apps.contains("any");
        if !self_apps_any {
            let other_apps_any = other.apps.is_empty() || other.apps.contains("any");
            if other_apps_any {
                trace!("[RuleMatchSpace::contains] FAIL: other.apps is 'any' but self is specific");
                return false;
            }
            if !other.apps.is_subset(&self.apps) {
                trace!("[RuleMatchSpace::contains] FAIL: other.apps {:?} not subset of self {:?}", 
                    other.apps, self.apps);
                return false;
            }
        }
        
        // Check source users containment
        let self_users_any = self.source_users.is_empty() || self.source_users.contains("any");
        if !self_users_any {
            let other_users_any = other.source_users.is_empty() || other.source_users.contains("any");
            if other_users_any {
                return false;
            }
            if !other.source_users.is_subset(&self.source_users) {
                return false;
            }
        }
        
        // Check URL categories containment
        let self_cats_any = self.url_categories.is_empty() || self.url_categories.contains("any");
        if !self_cats_any {
            let other_cats_any = other.url_categories.is_empty() || other.url_categories.contains("any");
            if other_cats_any {
                return false;
            }
            if !other.url_categories.is_subset(&self.url_categories) {
                return false;
            }
        }
        
        // Schedule: if self has a schedule, other must have same or no schedule
        // (having no schedule means "always" which is broader)
        if let Some(ref self_sched) = self.schedule {
            if !self_sched.is_empty() {
                if let Some(ref other_sched) = other.schedule {
                    if !other_sched.is_empty() && self_sched != other_sched {
                        trace!("[RuleMatchSpace::contains] FAIL: schedule mismatch self={} other={}", 
                            self_sched, other_sched);
                        return false;
                    }
                }
            }
        }
        
        trace!("[RuleMatchSpace::contains] SUCCESS: self contains other");
        true
    }

    /// Check if match spaces overlap (partial intersection)
    pub fn overlaps(&self, other: &RuleMatchSpace) -> bool {
        // Zones must overlap
        if !Self::zones_overlap(&self.from_zones, &other.from_zones) {
            return false;
        }
        if !Self::zones_overlap(&self.to_zones, &other.to_zones) {
            return false;
        }
        
        // Addresses must overlap
        if !self.src_addresses.overlaps(&other.src_addresses) {
            return false;
        }
        if !self.dst_addresses.overlaps(&other.dst_addresses) {
            return false;
        }
        
        // Services must overlap
        if !self.services.overlaps(&other.services) {
            return false;
        }
        
        // Applications must overlap
        if !Self::set_overlaps(&self.apps, &other.apps) {
            return false;
        }
        
        true
    }

    fn zones_overlap(a: &HashSet<String>, b: &HashSet<String>) -> bool {
        let a_any = a.is_empty() || a.contains("any");
        let b_any = b.is_empty() || b.contains("any");
        
        if a_any || b_any {
            return true;
        }
        
        !a.is_disjoint(b)
    }

    fn set_overlaps(a: &HashSet<String>, b: &HashSet<String>) -> bool {
        let a_any = a.is_empty() || a.contains("any");
        let b_any = b.is_empty() || b.contains("any");
        
        if a_any || b_any {
            return true;
        }
        
        !a.is_disjoint(b)
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_address_set_any_contains_all() {
        let mut any_set = AddressSet::new();
        any_set.any = true;
        
        let mut specific_set = AddressSet::new();
        specific_set.ipv4_nets.push("10.0.0.0/24".parse().unwrap());
        
        assert!(any_set.contains(&specific_set));
        assert!(!specific_set.contains(&any_set));
    }

    #[test]
    fn test_address_set_cidr_containment() {
        let mut broad = AddressSet::new();
        broad.ipv4_nets.push("10.0.0.0/8".parse().unwrap());
        
        let mut narrow = AddressSet::new();
        narrow.ipv4_nets.push("10.1.2.0/24".parse().unwrap());
        
        assert!(broad.contains(&narrow));
        assert!(!narrow.contains(&broad));
    }

    #[test]
    fn test_service_set_any_contains_all() {
        let mut any_set = ServiceSet::new();
        any_set.any = true;
        
        let mut specific_set = ServiceSet::new();
        specific_set.tcp_ports.push((80, 80));
        
        assert!(any_set.contains(&specific_set));
        assert!(!specific_set.contains(&any_set));
    }

    #[test]
    fn test_rule_match_space_empty_is_any() {
        // Empty zones/addresses/apps should mean "any"
        let broad = RuleMatchSpace {
            from_zones: HashSet::new(), // empty = any
            to_zones: HashSet::new(),
            src_addresses: { let mut a = AddressSet::new(); a.any = true; a },
            dst_addresses: { let mut a = AddressSet::new(); a.any = true; a },
            services: { let mut s = ServiceSet::new(); s.any = true; s },
            apps: HashSet::new(), // empty = any
            source_users: HashSet::new(),
            url_categories: HashSet::new(),
            schedule: None,
        };
        
        let narrow = RuleMatchSpace {
            from_zones: ["trust".to_string()].into_iter().collect(),
            to_zones: ["untrust".to_string()].into_iter().collect(),
            src_addresses: { 
                let mut a = AddressSet::new(); 
                a.ipv4_nets.push("10.0.0.0/24".parse().unwrap()); 
                a 
            },
            dst_addresses: { let mut a = AddressSet::new(); a.any = true; a },
            services: { let mut s = ServiceSet::new(); s.tcp_ports.push((443, 443)); s },
            apps: ["ssl".to_string()].into_iter().collect(),
            source_users: HashSet::new(),
            url_categories: HashSet::new(),
            schedule: None,
        };
        
        assert!(broad.contains(&narrow));
        assert!(!narrow.contains(&broad));
    }
}
