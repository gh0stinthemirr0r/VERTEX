// =============================================================================
// NAT ENUMERATION ENGINE - Enterprise Edition v2.0
// =============================================================================
// 
// A comprehensive, production-grade NAT path enumeration engine with support for:
// - Multi-device-group policy evaluation
// - Full variable expansion (address objects, address groups, services, service groups)
// - Proper Palo Alto rule evaluation order (pre-rules → post-rules)
// - CIDR matching with proper subnet calculations
// - Service port range matching
// - Device group tracking in results
// - Detailed match reasoning for auditing
//
// © 2025 CNTRL Platform - Healthcare IT Network Management
// =============================================================================

use crate::shared::models::*;
use crate::pa::paloalto::PaloAltoClient;
use anyhow::{Result, anyhow};
use tracing::{info, debug, warn, trace};
use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;
use serde_json::Value;

// =============================================================================
// DATA STRUCTURES
// =============================================================================

/// Represents a fully resolved address (IP, CIDR, or range)
#[derive(Debug, Clone)]
enum ResolvedAddress {
    Single(Ipv4Addr),
    Cidr(Ipv4Addr, u8),
    Range(Ipv4Addr, Ipv4Addr),
    Fqdn(String),
    Any,
}

/// Represents a fully resolved service (protocol + ports)
#[derive(Debug, Clone)]
struct ResolvedService {
    protocol: Option<String>,
    ports: Vec<PortRange>,
}

#[derive(Debug, Clone)]
struct PortRange {
    start: u16,
    end: u16,
}

impl PortRange {
    fn single(port: u16) -> Self {
        Self { start: port, end: port }
    }
    
    fn range(start: u16, end: u16) -> Self {
        Self { start, end }
    }
    
    fn contains(&self, port: u16) -> bool {
        port >= self.start && port <= self.end
    }
}

/// Enriched NAT rule with resolved members and device group context
#[derive(Debug, Clone)]
struct EnrichedNatRule {
    name: String,
    device_group: Option<String>,
    rulebase: String, // "pre" or "post"
    position: i32,
    global_position: i32,
    from_zones: Vec<String>,
    to_zones: Vec<String>,
    source_addresses: Vec<ResolvedAddress>,
    destination_addresses: Vec<ResolvedAddress>,
    services: Vec<ResolvedService>,
    source_translation: Option<String>,
    destination_translation: Option<String>,
    service_translation: Option<u16>,
    to_interface: Option<String>,
    disabled: bool,
    raw: Value,
}

/// Enriched security rule with resolved members
#[derive(Debug, Clone)]
struct EnrichedSecurityRule {
    name: String,
    device_group: Option<String>,
    rulebase: String,
    position: i32,
    global_position: i32,
    source_zones: Vec<String>,
    destination_zones: Vec<String>,
    source_addresses: Vec<ResolvedAddress>,
    destination_addresses: Vec<ResolvedAddress>,
    services: Vec<ResolvedService>,
    applications: Vec<String>,
    action: String,
    disabled: bool,
    raw: Value,
}

/// Variable resolution context - caches resolved objects
#[derive(Debug, Clone, Default)]
struct ResolutionContext {
    address_objects: HashMap<String, Value>,
    address_groups: HashMap<String, Value>,
    service_objects: HashMap<String, Value>,
    service_groups: HashMap<String, Value>,
    application_groups: HashMap<String, Value>,
    // Cache for resolved addresses to avoid repeated resolution
    resolved_addresses: HashMap<String, Vec<ResolvedAddress>>,
    resolved_services: HashMap<String, Vec<ResolvedService>>,
}

// =============================================================================
// NAT ENUMERATION ENGINE
// =============================================================================

#[derive(Debug, Clone)]
pub struct NatEnumerationEngine;

impl NatEnumerationEngine {
    pub fn new() -> Self {
        Self
    }

    // =========================================================================
    // MAIN ENUMERATION ENTRY POINT
    // =========================================================================

    /// Enumerate NAT path using real Panorama data across ALL device groups
    /// 
    /// This implements the proper Palo Alto rule evaluation order:
    /// 1. Pre-rules from all device groups (in order)
    /// 2. Post-rules from all device groups (in order)
    /// 
    /// For each rule, variables are fully expanded to their actual values
    /// before matching against the packet hint.
    pub async fn enumerate_nat_path(
        client: &PaloAltoClient,
        hint: PacketHint,
        device_group_filter: Option<&str>,
    ) -> Result<NatEnumerationResult> {
        let start_time = std::time::Instant::now();
        
        info!(
            "Starting NAT enumeration: {} -> {} ({}:{:?}) from zone '{}' scope '{}'",
            hint.src_ip, hint.dst_ip, 
            match hint.proto { Proto::Tcp => "TCP", Proto::Udp => "UDP", Proto::Icmp => "ICMP", _ => "OTHER" },
            hint.dport,
            hint.from_zone,
            hint.scope
        );
        
        // Step 1: Get all device groups to enumerate
        let device_groups = Self::get_target_device_groups(client, device_group_filter).await?;
        debug!("Target device groups: {:?}", device_groups);
        
        // Step 2: Build resolution context with ALL objects from relevant device groups
        let resolution_ctx = Self::build_resolution_context(client, &device_groups).await?;
        debug!(
            "Resolution context built: {} addresses, {} groups, {} services, {} svc groups",
            resolution_ctx.address_objects.len(),
            resolution_ctx.address_groups.len(),
            resolution_ctx.service_objects.len(),
            resolution_ctx.service_groups.len()
        );
        
        // Step 3: Load and enrich NAT rules from all device groups
        let enriched_nat_rules = Self::load_enriched_nat_rules(
            client, 
            &device_groups, 
            &resolution_ctx
        ).await?;
        info!("Loaded {} enriched NAT rules across {} device groups", 
              enriched_nat_rules.len(), device_groups.len());
        
        // Step 4: Match NAT rule
        let nat_decision = Self::match_nat_rule(&hint, &enriched_nat_rules)?;
        
        // Step 5: Determine post-NAT packet attributes
        let post_nat_packet = Self::determine_post_nat_packet(
            client,
            &hint,
            &nat_decision,
        ).await?;
        
        // Step 6: Load and enrich security rules
        let enriched_sec_rules = Self::load_enriched_security_rules(
            client,
            &device_groups,
            &resolution_ctx
        ).await?;
        info!("Loaded {} enriched security rules", enriched_sec_rules.len());
        
        // Step 7: Match security rule using post-NAT packet
        let sec_decision = Self::match_security_rule(
            &hint,
            &post_nat_packet,
            &enriched_sec_rules
        )?;
        
        // Step 8: Generate analysis notes
        let notes = Self::generate_notes(&hint, &nat_decision, &post_nat_packet, &sec_decision);
        
        let duration_ms = start_time.elapsed().as_millis() as u32;
        info!(
            "NAT enumeration completed in {}ms - NAT: {} ({}), Security: {} ({})",
            duration_ms,
            if nat_decision.matched { "MATCHED" } else { "NO MATCH" },
            nat_decision.rule_name.as_deref().unwrap_or("N/A"),
            if sec_decision.matched { "MATCHED" } else { "NO MATCH" },
            sec_decision.rule_name.as_deref().unwrap_or("implicit deny")
        );

        Ok(NatEnumerationResult {
            nat: nat_decision,
            post: post_nat_packet,
            sec: sec_decision,
            notes,
            duration_ms,
        })
    }

    // =========================================================================
    // DEVICE GROUP MANAGEMENT
    // =========================================================================

    /// Get list of device groups to enumerate
    async fn get_target_device_groups(
        client: &PaloAltoClient,
        filter: Option<&str>,
    ) -> Result<Vec<String>> {
        if let Some(specific_dg) = filter {
            // User specified a specific device group
            return Ok(vec![specific_dg.to_string()]);
        }
        
        // Get all device groups from Panorama
        match client.get_device_groups().await {
            Ok(groups) => {
                if groups.is_empty() {
                    // Fallback to "Shared" if no device groups found
                    Ok(vec!["Shared".to_string()])
                } else {
                    Ok(groups)
                }
            }
            Err(e) => {
                warn!("Failed to get device groups, using Shared: {}", e);
                Ok(vec!["Shared".to_string()])
            }
        }
    }

    // =========================================================================
    // RESOLUTION CONTEXT BUILDING
    // =========================================================================

    /// Build a comprehensive resolution context from all device groups
    /// This includes Shared objects plus device-group specific objects
    async fn build_resolution_context(
        client: &PaloAltoClient,
        device_groups: &[String],
    ) -> Result<ResolutionContext> {
        let mut ctx = ResolutionContext::default();
        
        // First, load Shared objects (these apply to all device groups)
        Self::load_objects_into_context(client, None, &mut ctx).await?;
        
        // Then, load device-group specific objects (these override Shared)
        for dg in device_groups {
            if dg != "Shared" {
                Self::load_objects_into_context(client, Some(dg.as_str()), &mut ctx).await?;
            }
        }
        
        Ok(ctx)
    }

    /// Load address/service objects from a device group into the context
    async fn load_objects_into_context(
        client: &PaloAltoClient,
        device_group: Option<&str>,
        ctx: &mut ResolutionContext,
    ) -> Result<()> {
        let dg_label = device_group.unwrap_or("Shared");
        
        // Load address objects
        if let Ok(addresses) = client.get_addresses(device_group).await {
            for addr in addresses {
                if let Some(name) = addr["name"].as_str() {
                    trace!("Loaded address object '{}' from {}", name, dg_label);
                    ctx.address_objects.insert(name.to_string(), addr);
                }
            }
        }
        
        // Load address groups
        if let Ok(groups) = client.get_address_groups(device_group).await {
            for group in groups {
                if let Some(name) = group["name"].as_str() {
                    trace!("Loaded address group '{}' from {}", name, dg_label);
                    ctx.address_groups.insert(name.to_string(), group);
                }
            }
        }
        
        // Load service objects
        if let Ok(services) = client.get_services(device_group).await {
            for svc in services {
                if let Some(name) = svc["name"].as_str() {
                    trace!("Loaded service object '{}' from {}", name, dg_label);
                    ctx.service_objects.insert(name.to_string(), svc);
                }
            }
        }
        
        // Load service groups
        if let Ok(groups) = client.get_service_groups(device_group).await {
            for group in groups {
                if let Some(name) = group["name"].as_str() {
                    trace!("Loaded service group '{}' from {}", name, dg_label);
                    ctx.service_groups.insert(name.to_string(), group);
                }
            }
        }
        
        Ok(())
    }

    // =========================================================================
    // NAT RULE LOADING & ENRICHMENT
    // =========================================================================

    /// Load NAT rules from all device groups and enrich with resolved variables
    async fn load_enriched_nat_rules(
        client: &PaloAltoClient,
        device_groups: &[String],
        ctx: &ResolutionContext,
    ) -> Result<Vec<EnrichedNatRule>> {
        let mut all_rules: Vec<EnrichedNatRule> = Vec::new();
        let mut global_position = 0;
        
        // First pass: Pre-rules from all device groups
        for dg in device_groups {
            let dg_opt = if dg == "Shared" { None } else { Some(dg.as_str()) };
            
            if let Ok(rules) = client.get_nat_rules_by_rulebase(dg_opt, "pre").await {
                for (pos, rule) in rules.iter().enumerate() {
                    global_position += 1;
                    if let Some(enriched) = Self::enrich_nat_rule(
                        rule, 
                        Some(dg.clone()), 
                        "pre", 
                        pos as i32 + 1,
                        global_position,
                        ctx
                    ) {
                        all_rules.push(enriched);
                    }
                }
            }
        }
        
        // Second pass: Post-rules from all device groups
        for dg in device_groups {
            let dg_opt = if dg == "Shared" { None } else { Some(dg.as_str()) };
            
            if let Ok(rules) = client.get_nat_rules_by_rulebase(dg_opt, "post").await {
                for (pos, rule) in rules.iter().enumerate() {
                    global_position += 1;
                    if let Some(enriched) = Self::enrich_nat_rule(
                        rule,
                        Some(dg.clone()),
                        "post",
                        pos as i32 + 1,
                        global_position,
                        ctx
                    ) {
                        all_rules.push(enriched);
                    }
                }
            }
        }
        
        // If no rules from rulebases, try legacy single-call method
        if all_rules.is_empty() {
            for dg in device_groups {
                let dg_opt = if dg == "Shared" { None } else { Some(dg.as_str()) };
                
                if let Ok(rules) = client.get_nat_rules(dg_opt).await {
                    for (pos, rule) in rules.iter().enumerate() {
                        global_position += 1;
                        let rulebase = rule.get("rulebase")
                            .and_then(|v| v.as_str())
                            .unwrap_or("pre");
                        
                        if let Some(enriched) = Self::enrich_nat_rule(
                            rule,
                            Some(dg.clone()),
                            rulebase,
                            pos as i32 + 1,
                            global_position,
                            ctx
                        ) {
                            all_rules.push(enriched);
                        }
                    }
                }
            }
        }
        
        Ok(all_rules)
    }

    /// Enrich a single NAT rule with resolved variables
    fn enrich_nat_rule(
        rule: &Value,
        device_group: Option<String>,
        rulebase: &str,
        position: i32,
        global_position: i32,
        ctx: &ResolutionContext,
    ) -> Option<EnrichedNatRule> {
        let name = rule["name"].as_str()?.to_string();
        
        // Check if disabled
        let disabled = rule.get("disabled")
            .and_then(|v| v.as_str())
            .map(|s| s == "yes" || s == "true")
            .unwrap_or(false);
        
        // Extract zones
        let from_zones = Self::extract_string_list(rule, "from_zone")
            .or_else(|| Self::extract_member_list(rule, "from"))
            .unwrap_or_default();
        
        let to_zones = Self::extract_string_list(rule, "to_zone")
            .or_else(|| Self::extract_member_list(rule, "to"))
            .unwrap_or_default();
        
        // Resolve source addresses
        let source_members = Self::extract_member_list(rule, "source")
            .or_else(|| Self::extract_string_list(rule, "source_members"))
            .unwrap_or_else(|| vec!["any".to_string()]);
        let source_addresses = Self::resolve_address_list(&source_members, ctx);
        
        // Resolve destination addresses
        let dest_members = Self::extract_member_list(rule, "destination")
            .or_else(|| Self::extract_string_list(rule, "destination_members"))
            .unwrap_or_else(|| vec!["any".to_string()]);
        let destination_addresses = Self::resolve_address_list(&dest_members, ctx);
        
        // Resolve services
        let service_members = Self::extract_member_list(rule, "service")
            .unwrap_or_else(|| vec!["any".to_string()]);
        let services = Self::resolve_service_list(&service_members, ctx);
        
        // Extract translations
        let source_translation = Self::extract_translation_target(rule, "source-translation")
            .or_else(|| rule.get("source_translation").and_then(|v| v.as_str()).map(|s| s.to_string()));
        
        let destination_translation = Self::extract_translation_target(rule, "destination-translation")
            .or_else(|| rule.get("destination_translation").and_then(|v| v.as_str()).map(|s| s.to_string()));
        
        let service_translation = rule.get("service_translation")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<u16>().ok());
        
        let to_interface = rule.get("to_interface")
            .or_else(|| rule.get("to-interface"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        Some(EnrichedNatRule {
            name,
            device_group,
            rulebase: rulebase.to_string(),
            position,
            global_position,
            from_zones,
            to_zones,
            source_addresses,
            destination_addresses,
            services,
            source_translation,
            destination_translation,
            service_translation,
            to_interface,
            disabled,
            raw: rule.clone(),
        })
    }

    // =========================================================================
    // SECURITY RULE LOADING & ENRICHMENT
    // =========================================================================

    /// Load security rules from all device groups
    async fn load_enriched_security_rules(
        client: &PaloAltoClient,
        device_groups: &[String],
        ctx: &ResolutionContext,
    ) -> Result<Vec<EnrichedSecurityRule>> {
        let mut all_rules: Vec<EnrichedSecurityRule> = Vec::new();
        let mut global_position = 0;
        
        // First pass: Pre-rules from all device groups
        for dg in device_groups {
            let dg_opt = if dg == "Shared" { None } else { Some(dg.as_str()) };
            
            if let Ok(rules) = client.get_security_rules_by_rulebase(dg_opt, "pre").await {
                for (pos, rule) in rules.iter().enumerate() {
                    global_position += 1;
                    if let Some(enriched) = Self::enrich_security_rule(
                        rule,
                        Some(dg.clone()),
                        "pre",
                        pos as i32 + 1,
                        global_position,
                        ctx
                    ) {
                        all_rules.push(enriched);
                    }
                }
            }
        }
        
        // Second pass: Post-rules from all device groups
        for dg in device_groups {
            let dg_opt = if dg == "Shared" { None } else { Some(dg.as_str()) };
            
            if let Ok(rules) = client.get_security_rules_by_rulebase(dg_opt, "post").await {
                for (pos, rule) in rules.iter().enumerate() {
                    global_position += 1;
                    if let Some(enriched) = Self::enrich_security_rule(
                        rule,
                        Some(dg.clone()),
                        "post",
                        pos as i32 + 1,
                        global_position,
                        ctx
                    ) {
                        all_rules.push(enriched);
                    }
                }
            }
        }
        
        // If no rules from rulebases, try policy browser method
        if all_rules.is_empty() {
            for dg in device_groups {
                let dg_opt = if dg == "Shared" { None } else { Some(dg.as_str()) };
                
                if let Ok(rules) = client.get_policy_browser_rules(dg_opt).await {
                    for (pos, rule) in rules.iter().enumerate() {
                        global_position += 1;
                        let rulebase = rule.get("rulebase")
                            .and_then(|v| v.as_str())
                            .unwrap_or("pre");
                        
                        if let Some(enriched) = Self::enrich_security_rule(
                            rule,
                            Some(dg.clone()),
                            rulebase,
                            pos as i32 + 1,
                            global_position,
                            ctx
                        ) {
                            all_rules.push(enriched);
                        }
                    }
                }
            }
        }
        
        Ok(all_rules)
    }

    /// Enrich a single security rule with resolved variables
    fn enrich_security_rule(
        rule: &Value,
        device_group: Option<String>,
        rulebase: &str,
        position: i32,
        global_position: i32,
        ctx: &ResolutionContext,
    ) -> Option<EnrichedSecurityRule> {
        let name = rule["name"].as_str()?.to_string();
        
        let disabled = rule.get("disabled")
            .and_then(|v| v.as_str())
            .map(|s| s == "yes" || s == "true")
            .unwrap_or(false);
        
        // Extract zones
        let source_zones = Self::extract_string_list(rule, "source_zones")
            .or_else(|| Self::extract_member_list(rule, "from"))
            .unwrap_or_default();
        
        let destination_zones = Self::extract_string_list(rule, "destination_zones")
            .or_else(|| Self::extract_member_list(rule, "to"))
            .unwrap_or_default();
        
        // Resolve addresses
        let source_members = Self::extract_string_list(rule, "source_addresses")
            .or_else(|| Self::extract_member_list(rule, "source"))
            .unwrap_or_else(|| vec!["any".to_string()]);
        let source_addresses = Self::resolve_address_list(&source_members, ctx);
        
        let dest_members = Self::extract_string_list(rule, "destination_addresses")
            .or_else(|| Self::extract_member_list(rule, "destination"))
            .unwrap_or_else(|| vec!["any".to_string()]);
        let destination_addresses = Self::resolve_address_list(&dest_members, ctx);
        
        // Resolve services
        let service_members = Self::extract_string_list(rule, "services")
            .or_else(|| Self::extract_member_list(rule, "service"))
            .unwrap_or_else(|| vec!["any".to_string()]);
        let services = Self::resolve_service_list(&service_members, ctx);
        
        // Extract applications
        let applications = Self::extract_string_list(rule, "applications")
            .or_else(|| Self::extract_member_list(rule, "application"))
            .unwrap_or_else(|| vec!["any".to_string()]);
        
        let action = rule.get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("deny")
            .to_string();
        
        Some(EnrichedSecurityRule {
            name,
            device_group,
            rulebase: rulebase.to_string(),
            position,
            global_position,
            source_zones,
            destination_zones,
            source_addresses,
            destination_addresses,
            services,
            applications,
            action,
            disabled,
            raw: rule.clone(),
        })
    }

    // =========================================================================
    // VARIABLE RESOLUTION
    // =========================================================================

    /// Resolve a list of address references to actual addresses
    fn resolve_address_list(members: &[String], ctx: &ResolutionContext) -> Vec<ResolvedAddress> {
        let mut resolved = Vec::new();
        let mut visited = HashSet::new();
        
        for member in members {
            Self::resolve_address_recursive(member, ctx, &mut resolved, &mut visited);
        }
        
        resolved
    }

    /// Recursively resolve an address reference
    fn resolve_address_recursive(
        name: &str,
        ctx: &ResolutionContext,
        resolved: &mut Vec<ResolvedAddress>,
        visited: &mut HashSet<String>,
    ) {
        // Prevent infinite recursion
        if visited.contains(name) {
            return;
        }
        visited.insert(name.to_string());
        
        // Handle special cases
        if name == "any" {
            resolved.push(ResolvedAddress::Any);
            return;
        }
        
        // Try to parse as direct IP or CIDR
        if let Some(addr) = Self::parse_ip_or_cidr(name) {
            resolved.push(addr);
            return;
        }
        
        // Check if it's an address object
        if let Some(obj) = ctx.address_objects.get(name) {
            if let Some(ip_netmask) = obj.get("ip_netmask").or_else(|| obj.get("ip-netmask")).and_then(|v| v.as_str()) {
                if let Some(addr) = Self::parse_ip_or_cidr(ip_netmask) {
                    resolved.push(addr);
                }
            } else if let Some(ip_range) = obj.get("ip_range").or_else(|| obj.get("ip-range")).and_then(|v| v.as_str()) {
                if let Some(addr) = Self::parse_ip_range(ip_range) {
                    resolved.push(addr);
                }
            } else if let Some(fqdn) = obj.get("fqdn").and_then(|v| v.as_str()) {
                resolved.push(ResolvedAddress::Fqdn(fqdn.to_string()));
            }
            return;
        }
        
        // Check if it's an address group
        if let Some(group) = ctx.address_groups.get(name) {
            // Get static members
            let members = Self::extract_member_list(group, "static")
                .or_else(|| Self::extract_string_list(group, "members"))
                .unwrap_or_default();
            
            for member in members {
                Self::resolve_address_recursive(&member, ctx, resolved, visited);
            }
            return;
        }
        
        // Unknown reference - log warning
        warn!("Unable to resolve address reference: {}", name);
    }

    /// Resolve a list of service references
    fn resolve_service_list(members: &[String], ctx: &ResolutionContext) -> Vec<ResolvedService> {
        let mut resolved = Vec::new();
        let mut visited = HashSet::new();
        
        for member in members {
            Self::resolve_service_recursive(member, ctx, &mut resolved, &mut visited);
        }
        
        resolved
    }

    /// Recursively resolve a service reference
    fn resolve_service_recursive(
        name: &str,
        ctx: &ResolutionContext,
        resolved: &mut Vec<ResolvedService>,
        visited: &mut HashSet<String>,
    ) {
        if visited.contains(name) {
            return;
        }
        visited.insert(name.to_string());
        
        // Handle special cases
        if name == "any" || name == "application-default" {
            resolved.push(ResolvedService {
                protocol: None,
                ports: vec![PortRange::range(0, 65535)],
            });
            return;
        }
        
        // Check if it's a service object
        if let Some(obj) = ctx.service_objects.get(name) {
            if let Some(svc) = Self::parse_service_object(obj) {
                resolved.push(svc);
            }
            return;
        }
        
        // Check if it's a service group
        if let Some(group) = ctx.service_groups.get(name) {
            let members = Self::extract_member_list(group, "members")
                .unwrap_or_default();
            
            for member in members {
                Self::resolve_service_recursive(&member, ctx, resolved, visited);
            }
            return;
        }
        
        // Try parsing as direct service spec (e.g., "tcp/443")
        if let Some(svc) = Self::parse_service_spec(name) {
            resolved.push(svc);
            return;
        }
        
        warn!("Unable to resolve service reference: {}", name);
    }

    // =========================================================================
    // PARSING HELPERS
    // =========================================================================

    /// Parse an IP address or CIDR notation
    fn parse_ip_or_cidr(s: &str) -> Option<ResolvedAddress> {
        let s = s.trim();
        
        if let Some(slash_pos) = s.find('/') {
            // CIDR notation
            let ip_part = &s[..slash_pos];
            let prefix_part = &s[slash_pos + 1..];
            
            if let Ok(ip) = ip_part.parse::<Ipv4Addr>() {
                if let Ok(prefix) = prefix_part.parse::<u8>() {
                    if prefix <= 32 {
                        return Some(ResolvedAddress::Cidr(ip, prefix));
                    }
                }
            }
        } else {
            // Single IP
            if let Ok(ip) = s.parse::<Ipv4Addr>() {
                return Some(ResolvedAddress::Single(ip));
            }
        }
        
        None
    }

    /// Parse an IP range (e.g., "10.0.0.1-10.0.0.100")
    fn parse_ip_range(s: &str) -> Option<ResolvedAddress> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() == 2 {
            if let (Ok(start), Ok(end)) = (parts[0].trim().parse::<Ipv4Addr>(), parts[1].trim().parse::<Ipv4Addr>()) {
                return Some(ResolvedAddress::Range(start, end));
            }
        }
        None
    }

    /// Parse a service object
    fn parse_service_object(obj: &Value) -> Option<ResolvedService> {
        // Try TCP first
        if let Some(tcp) = obj.get("protocol").and_then(|p| p.get("tcp")) {
            let port = tcp.get("port")
                .and_then(|v| v.as_str())
                .unwrap_or("0-65535");
            return Some(ResolvedService {
                protocol: Some("tcp".to_string()),
                ports: Self::parse_port_list(port),
            });
        }
        
        // Try UDP
        if let Some(udp) = obj.get("protocol").and_then(|p| p.get("udp")) {
            let port = udp.get("port")
                .and_then(|v| v.as_str())
                .unwrap_or("0-65535");
            return Some(ResolvedService {
                protocol: Some("udp".to_string()),
                ports: Self::parse_port_list(port),
            });
        }
        
        // Legacy format
        let protocol = obj.get("protocol")
            .and_then(|v| v.as_str())
            .map(|s| s.to_lowercase());
        
        let port_str = obj.get("destination_port")
            .or_else(|| obj.get("destination-port"))
            .or_else(|| obj.get("port"))
            .and_then(|v| v.as_str())
            .unwrap_or("0-65535");
        
        Some(ResolvedService {
            protocol,
            ports: Self::parse_port_list(port_str),
        })
    }

    /// Parse a direct service specification (e.g., "tcp/443", "udp/53")
    fn parse_service_spec(s: &str) -> Option<ResolvedService> {
        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() == 2 {
            let protocol = parts[0].to_lowercase();
            if protocol == "tcp" || protocol == "udp" {
                return Some(ResolvedService {
                    protocol: Some(protocol),
                    ports: Self::parse_port_list(parts[1]),
                });
            }
        }
        None
    }

    /// Parse a port list/range string
    fn parse_port_list(s: &str) -> Vec<PortRange> {
        let mut ranges = Vec::new();
        
        for part in s.split(',') {
            let part = part.trim();
            if part.contains('-') {
                let range_parts: Vec<&str> = part.split('-').collect();
                if range_parts.len() == 2 {
                    if let (Ok(start), Ok(end)) = (range_parts[0].parse::<u16>(), range_parts[1].parse::<u16>()) {
                        ranges.push(PortRange::range(start, end));
                    }
                }
            } else if let Ok(port) = part.parse::<u16>() {
                ranges.push(PortRange::single(port));
            }
        }
        
        if ranges.is_empty() {
            ranges.push(PortRange::range(0, 65535));
        }
        
        ranges
    }

    // =========================================================================
    // EXTRACTION HELPERS
    // =========================================================================

    /// Extract a list of strings from a JSON value
    fn extract_string_list(obj: &Value, key: &str) -> Option<Vec<String>> {
        obj.get(key).and_then(|v| {
            if let Some(arr) = v.as_array() {
                let list: Vec<String> = arr.iter()
                    .filter_map(|item| item.as_str().map(|s| s.to_string()))
                    .collect();
                if !list.is_empty() {
                    return Some(list);
                }
            } else if let Some(s) = v.as_str() {
                return Some(vec![s.to_string()]);
            }
            None
        })
    }

    /// Extract member list from nested XML structure
    fn extract_member_list(obj: &Value, key: &str) -> Option<Vec<String>> {
        // Try direct access
        if let Some(list) = Self::extract_string_list(obj, key) {
            return Some(list);
        }
        
        // Try nested member structure
        obj.get(key)
            .and_then(|v| v.get("member"))
            .and_then(|members| {
                if let Some(arr) = members.as_array() {
                    let list: Vec<String> = arr.iter()
                        .filter_map(|item| item.as_str().map(|s| s.to_string()))
                        .collect();
                    if !list.is_empty() {
                        return Some(list);
                    }
                } else if let Some(s) = members.as_str() {
                    return Some(vec![s.to_string()]);
                }
                None
            })
    }

    /// Extract translation target from nested structure
    fn extract_translation_target(rule: &Value, key: &str) -> Option<String> {
        // Check various translation formats
        let trans = rule.get(key)?;
        
        // Dynamic IP and port
        if let Some(dip) = trans.get("dynamic-ip-and-port") {
            if let Some(interface) = dip.get("interface-address") {
                return interface.get("interface")
                    .and_then(|v| v.as_str())
                    .map(|s| format!("interface: {}", s));
            }
            if let Some(translated) = dip.get("translated-address") {
                return Self::extract_string_list(translated, "member")
                    .or_else(|| translated.as_str().map(|s| vec![s.to_string()]))
                    .map(|addrs| addrs.join(", "));
            }
        }
        
        // Static IP
        if let Some(static_ip) = trans.get("static-ip") {
            return static_ip.get("translated-address")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }
        
        // Direct string value
        trans.as_str().map(|s| s.to_string())
    }

    // =========================================================================
    // NAT RULE MATCHING
    // =========================================================================

    /// Match packet hint against enriched NAT rules
    fn match_nat_rule(
        hint: &PacketHint,
        rules: &[EnrichedNatRule],
    ) -> Result<NatDecision> {
        let target_scope = if hint.scope == "pre" { "pre" } else { "post" };
        
        // Parse source and destination IPs
        let src_ip = hint.src_ip.parse::<Ipv4Addr>()
            .map_err(|_| anyhow!("Invalid source IP: {}", hint.src_ip))?;
        let dst_ip = hint.dst_ip.parse::<Ipv4Addr>()
            .map_err(|_| anyhow!("Invalid destination IP: {}", hint.dst_ip))?;
        
        for rule in rules {
            // Skip disabled rules
            if rule.disabled {
                trace!("Skipping disabled rule: {}", rule.name);
                continue;
            }
            
            // Skip rules from wrong rulebase if scope filtering is strict
            // (In practice, we usually want to check all rules in order)
            
            let mut match_reasons = Vec::new();
            
            // Check from zone
            if !Self::matches_zone(&hint.from_zone, &rule.from_zones) {
                trace!("Rule '{}' skipped: from zone mismatch", rule.name);
                continue;
            }
            match_reasons.push(format!("From zone '{}' matched", hint.from_zone));
            
            // Check to zone (if specified in hint)
            if let Some(ref to_zone) = hint.to_zone {
                if !to_zone.is_empty() && !Self::matches_zone(to_zone, &rule.to_zones) {
                    trace!("Rule '{}' skipped: to zone mismatch", rule.name);
                    continue;
                }
                if !to_zone.is_empty() {
                    match_reasons.push(format!("To zone '{}' matched", to_zone));
                }
            }
            
            // Check source address
            if !Self::ip_matches_resolved(&src_ip, &rule.source_addresses) {
                trace!("Rule '{}' skipped: source address mismatch", rule.name);
                continue;
            }
            match_reasons.push(format!("Source IP '{}' matched", hint.src_ip));
            
            // Check destination address
            if !Self::ip_matches_resolved(&dst_ip, &rule.destination_addresses) {
                trace!("Rule '{}' skipped: destination address mismatch", rule.name);
                continue;
            }
            match_reasons.push(format!("Destination IP '{}' matched", hint.dst_ip));
            
            // Check service/port
            if let Some(dport) = hint.dport {
                if !Self::port_matches_resolved(dport, &hint.proto, &rule.services) {
                    trace!("Rule '{}' skipped: service/port mismatch", rule.name);
                    continue;
                }
                match_reasons.push(format!("Service port {} matched", dport));
            }
            
            // We have a match!
            info!(
                "NAT rule matched: '{}' (device group: {:?}, pos: {}, scope: {})",
                rule.name, rule.device_group, rule.global_position, rule.rulebase
            );
            
            return Ok(NatDecision {
                matched: true,
                rule_name: Some(rule.name.clone()),
                rule_pos: Some(rule.global_position),
                rule_scope: rule.rulebase.clone(),
                device_group: rule.device_group.clone(),
                snat: rule.source_translation.clone(),
                dnat: rule.destination_translation.clone(),
                svc_xlate: rule.service_translation,
                to_interface: rule.to_interface.clone(),
                why: match_reasons,
            });
        }
        
        // No match found
        Ok(NatDecision {
            matched: false,
            rule_name: None,
            rule_pos: None,
            rule_scope: target_scope.to_string(),
            device_group: None,
            snat: None,
            dnat: None,
            svc_xlate: None,
            to_interface: None,
            why: vec!["No NAT rules matched - pass-through".to_string()],
        })
    }

    // =========================================================================
    // SECURITY RULE MATCHING
    // =========================================================================

    /// Match packet against enriched security rules
    fn match_security_rule(
        hint: &PacketHint,
        post: &Option<PostNatPacket>,
        rules: &[EnrichedSecurityRule],
    ) -> Result<SecDecision> {
        let Some(post_packet) = post else {
            return Ok(SecDecision {
                matched: false,
                rule_name: None,
                rule_pos: None,
                device_group: None,
                action: Some("deny".to_string()),
                why: vec!["No post-NAT packet - implicit deny".to_string()],
            });
        };
        
        // Parse post-NAT IPs
        let src_ip = post_packet.src_ip.parse::<Ipv4Addr>()
            .map_err(|_| anyhow!("Invalid post-NAT source IP: {}", post_packet.src_ip))?;
        let dst_ip = post_packet.dst_ip.parse::<Ipv4Addr>()
            .map_err(|_| anyhow!("Invalid post-NAT destination IP: {}", post_packet.dst_ip))?;
        
        for rule in rules {
            if rule.disabled {
                continue;
            }
            
            let mut match_reasons = Vec::new();
            
            // Check source zone
            if !Self::matches_zone(&post_packet.from_zone, &rule.source_zones) {
                continue;
            }
            match_reasons.push(format!("Source zone '{}' matched", post_packet.from_zone));
            
            // Check destination zone
            if !Self::matches_zone(&post_packet.to_zone, &rule.destination_zones) {
                continue;
            }
            match_reasons.push(format!("Destination zone '{}' matched", post_packet.to_zone));
            
            // Check source address
            if !Self::ip_matches_resolved(&src_ip, &rule.source_addresses) {
                continue;
            }
            match_reasons.push(format!("Source IP '{}' matched", post_packet.src_ip));
            
            // Check destination address
            if !Self::ip_matches_resolved(&dst_ip, &rule.destination_addresses) {
                continue;
            }
            match_reasons.push(format!("Destination IP '{}' matched", post_packet.dst_ip));
            
            // Check service/port
            if let Some(dport) = post_packet.dport {
                if !Self::port_matches_resolved(dport, &post_packet.proto, &rule.services) {
                    continue;
                }
                match_reasons.push(format!("Service port {} matched", dport));
            }
            
            // Check application (if provided)
            if let Some(ref app) = hint.app {
                if !Self::matches_application(app, &rule.applications) {
                    continue;
                }
                match_reasons.push(format!("Application '{}' matched", app));
            }
            
            // Match found
            info!(
                "Security rule matched: '{}' (device group: {:?}, action: {})",
                rule.name, rule.device_group, rule.action
            );
            
            return Ok(SecDecision {
                matched: true,
                rule_name: Some(rule.name.clone()),
                rule_pos: Some(rule.global_position),
                device_group: rule.device_group.clone(),
                action: Some(rule.action.clone()),
                why: match_reasons,
            });
        }
        
        // No match - implicit deny
        warn!(
            "No security rule matched for {} -> {} ({}:{})",
            post_packet.src_ip, post_packet.dst_ip, 
            post_packet.from_zone, post_packet.to_zone
        );
        
        Ok(SecDecision {
            matched: false,
            rule_name: None,
            rule_pos: None,
            device_group: None,
            action: Some("deny".to_string()),
            why: vec!["No security rules matched - implicit deny".to_string()],
        })
    }

    // =========================================================================
    // MATCHING HELPERS
    // =========================================================================

    /// Check if a zone matches a list of zones
    fn matches_zone(zone: &str, rule_zones: &[String]) -> bool {
        if rule_zones.is_empty() {
            return true;
        }
        rule_zones.iter().any(|z| z == "any" || z.eq_ignore_ascii_case(zone))
    }

    /// Check if an IP matches any resolved address
    fn ip_matches_resolved(ip: &Ipv4Addr, addresses: &[ResolvedAddress]) -> bool {
        for addr in addresses {
            match addr {
                ResolvedAddress::Any => return true,
                ResolvedAddress::Single(single_ip) => {
                    if ip == single_ip {
                        return true;
                    }
                }
                ResolvedAddress::Cidr(network, prefix) => {
                    if Self::ip_in_network(ip, network, *prefix) {
                        return true;
                    }
                }
                ResolvedAddress::Range(start, end) => {
                    let ip_val = u32::from(*ip);
                    let start_val = u32::from(*start);
                    let end_val = u32::from(*end);
                    if ip_val >= start_val && ip_val <= end_val {
                        return true;
                    }
                }
                ResolvedAddress::Fqdn(_) => {
                    // FQDN matching would require DNS resolution
                    // For now, skip FQDN addresses
                }
            }
        }
        false
    }

    /// Check if an IP is within a network (proper CIDR calculation)
    fn ip_in_network(ip: &Ipv4Addr, network: &Ipv4Addr, prefix: u8) -> bool {
        if prefix == 0 {
            return true; // /0 matches everything
        }
        if prefix > 32 {
            return false;
        }
        
        let ip_val = u32::from(*ip);
        let network_val = u32::from(*network);
        
        // Create network mask
        let mask = if prefix == 32 {
            u32::MAX
        } else {
            !((1u32 << (32 - prefix)) - 1)
        };
        
        // Compare network portions
        (ip_val & mask) == (network_val & mask)
    }

    /// Check if a port matches any resolved service
    fn port_matches_resolved(port: u16, proto: &Proto, services: &[ResolvedService]) -> bool {
        let proto_str = match proto {
            Proto::Tcp => "tcp",
            Proto::Udp => "udp",
            Proto::Icmp => "icmp",
            _ => return false,
        };
        
        for svc in services {
            // Check protocol match (None = any protocol)
            if let Some(ref svc_proto) = svc.protocol {
                if svc_proto != proto_str {
                    continue;
                }
            }
            
            // Check port match
            for port_range in &svc.ports {
                if port_range.contains(port) {
                    return true;
                }
            }
        }
        
        false
    }

    /// Check if application matches
    fn matches_application(app: &str, rule_apps: &[String]) -> bool {
        if rule_apps.is_empty() {
            return true;
        }
        rule_apps.iter().any(|a| a == "any" || a.eq_ignore_ascii_case(app))
    }

    // =========================================================================
    // POST-NAT PACKET DETERMINATION
    // =========================================================================

    /// Determine post-NAT packet attributes
    async fn determine_post_nat_packet(
        client: &PaloAltoClient,
        hint: &PacketHint,
        nat: &NatDecision,
    ) -> Result<Option<PostNatPacket>> {
        // Apply NAT translations
        let final_src = nat.snat.as_ref().unwrap_or(&hint.src_ip).clone();
        let final_dst = nat.dnat.as_ref().unwrap_or(&hint.dst_ip).clone();
        let final_dport = nat.svc_xlate.or(hint.dport);
        
        // Get routing table
        let routing_table = client.get_routing_table(None).await.unwrap_or_default();
        let routes = Self::parse_routing_table(&routing_table);
        
        // Determine egress interface using LPM
        let egress_iface = Self::find_egress_interface(&final_dst, &routes);
        
        // Use provided to_zone hint if available, otherwise determine from routing/zone mapping
        let to_zone = if let Some(ref hint_to_zone) = hint.to_zone {
            if !hint_to_zone.is_empty() {
                debug!("Using provided destination zone hint: {}", hint_to_zone);
                hint_to_zone.clone()
            } else {
                // Empty string provided, determine from routing
                let zone_mapping = client.get_zone_mapping(nat.device_group.as_deref()).await.ok();
                Self::determine_to_zone(&final_dst, &egress_iface, &zone_mapping)
            }
        } else {
            // No hint provided, determine from routing
            let zone_mapping = client.get_zone_mapping(nat.device_group.as_deref()).await.ok();
            Self::determine_to_zone(&final_dst, &egress_iface, &zone_mapping)
        };
        
        Ok(Some(PostNatPacket {
            vr: hint.vr_hint.clone().unwrap_or_else(|| "default".to_string()),
            from_zone: hint.from_zone.clone(),
            to_zone,
            egress_iface: egress_iface.unwrap_or_else(|| "unknown".to_string()),
            src_ip: final_src,
            dst_ip: final_dst,
            proto: hint.proto,
            dport: final_dport,
            device_group: nat.device_group.clone(),
        }))
    }

    /// Parse routing table JSON
    fn parse_routing_table(routes_json: &[Value]) -> Vec<(Ipv4Addr, u8, String)> {
        let mut routes = Vec::new();
        
        for route in routes_json {
            if let Some(destination) = route["destination"].as_str() {
                let interface = route["interface"].as_str().unwrap_or("unknown").to_string();
                
                // Parse CIDR notation
                if let Some((ip, prefix)) = Self::parse_cidr_to_parts(destination) {
                    routes.push((ip, prefix, interface));
                }
            }
        }
        
        routes
    }

    /// Parse CIDR notation to IP and prefix
    fn parse_cidr_to_parts(cidr: &str) -> Option<(Ipv4Addr, u8)> {
        if let Some(slash_pos) = cidr.find('/') {
            let ip_part = &cidr[..slash_pos];
            let prefix_part = &cidr[slash_pos + 1..];
            
            if let (Ok(ip), Ok(prefix)) = (ip_part.parse::<Ipv4Addr>(), prefix_part.parse::<u8>()) {
                return Some((ip, prefix));
            }
        } else if let Ok(ip) = cidr.parse::<Ipv4Addr>() {
            return Some((ip, 32));
        }
        None
    }

    /// Find egress interface using Longest Prefix Match
    fn find_egress_interface(dst_ip: &str, routes: &[(Ipv4Addr, u8, String)]) -> Option<String> {
        let dst = dst_ip.parse::<Ipv4Addr>().ok()?;
        
        let mut best_match: Option<&str> = None;
        let mut best_prefix_len: u8 = 0;
        
        for (network, prefix, interface) in routes {
            if Self::ip_in_network(&dst, network, *prefix) {
                if *prefix > best_prefix_len {
                    best_prefix_len = *prefix;
                    best_match = Some(interface.as_str());
                }
            }
        }
        
        best_match.map(|s| s.to_string())
    }

    fn determine_to_zone(
        dst_ip: &str,
        egress_iface: &Option<String>,
        zone_mapping: &Option<serde_json::Value>,
    ) -> String {
        // First, try to determine zone from egress interface using actual Palo Alto zone mapping
        if let Some(iface) = egress_iface {
            if let Some(mapping) = zone_mapping {
                if let Some(zones) = mapping.get("zones").and_then(|v| v.as_array()) {
                    for zone in zones {
                        if let Some(interfaces) = zone.get("interfaces").and_then(|v| v.as_array()) {
                            for interface in interfaces {
                                if let Some(iface_name) = interface.as_str() {
                                    // Match interface name (handle variations like "ethernet1/1" vs "ethernet1/1.100")
                                    if iface_name == iface || iface.starts_with(&format!("{}.", iface_name)) {
                                        if let Some(zone_name) = zone.get("name").and_then(|v| v.as_str()) {
                                            debug!("Mapped interface {} to zone {}", iface, zone_name);
                                            return zone_name.to_string();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // Fallback: If we can't determine zone from interface mapping, use "EXTERNAL" 
        // instead of hardcoding "untrust" (which may not exist in the user's policy)
        debug!("Could not determine zone for IP {} with interface {:?}, using EXTERNAL", 
               dst_ip, egress_iface);
        "EXTERNAL".to_string()
    }

    // =========================================================================
    // NOTES GENERATION
    // =========================================================================

    /// Generate analysis notes
    fn generate_notes(
        hint: &PacketHint,
        nat: &NatDecision,
        post: &Option<PostNatPacket>,
        sec: &SecDecision,
    ) -> Vec<String> {
        let mut notes = Vec::new();
        
        // VR hint note
        if hint.vr_hint.is_none() {
            notes.push("Virtual router assumed as 'default' - specify vr_hint for accuracy".to_string());
        }
        
        // Device group info
        if let Some(ref dg) = nat.device_group {
            notes.push(format!("NAT rule from device group: {}", dg));
        }
        if let Some(ref dg) = sec.device_group {
            if sec.device_group != nat.device_group {
                notes.push(format!("Security rule from device group: {}", dg));
            }
        }
        
        // Routing notes
        if let Some(post_packet) = post {
            if post_packet.from_zone == post_packet.to_zone {
                notes.push("⚠️ Hairpin/U-turn routing detected (same source and destination zone)".to_string());
            }
            
            if post_packet.egress_iface == "unknown" {
                notes.push("⚠️ No route found - traffic would be dropped".to_string());
            }
        }
        
        // NAT + Security interaction notes
        if nat.matched && sec.matched {
            if sec.action.as_ref().map(|a| a == "deny").unwrap_or(false) {
                notes.push("⚠️ NAT rule matched but security policy denies - traffic will be blocked".to_string());
            }
        }
        
        if !nat.matched && !sec.matched {
            notes.push("No NAT or security rule matched - traffic would be denied by implicit deny".to_string());
        }
        
        notes
    }
}
