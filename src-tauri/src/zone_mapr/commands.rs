//! Zone Mapr Tauri Commands
//!
//! Tauri command handlers for Zone Mapr functionality.
//! Uses embedded Infoblox network data - no external CSV files required.
//! Includes endpoint lookup with DNS and Panorama integration.

use crate::commands::panorama::PanoramaState;
use crate::zone_mapr::infoblox::InfobloxService;
use crate::zone_mapr::types::*;
use std::net::ToSocketAddrs;
use std::sync::Arc;
use tauri::State;
use tracing::{debug, info, warn};

// ============================================================================
// State Management
// ============================================================================

/// Shared state for Zone Mapr service
pub struct ZoneMaprState {
    pub service: Arc<InfobloxService>,
}

impl Default for ZoneMaprState {
    fn default() -> Self {
        Self::new()
    }
}

impl ZoneMaprState {
    pub fn new() -> Self {
        Self {
            service: Arc::new(InfobloxService::new()),
        }
    }
}

// ============================================================================
// Initialization Commands
// ============================================================================

/// Initialize Zone Mapr with embedded Infoblox data
#[tauri::command]
pub async fn zonemapr_initialize(
    state: State<'_, Arc<ZoneMaprState>>,
) -> Result<ImportStatus, String> {
    info!("Zone Mapr: Initializing with embedded data");

    if state.service.is_initialized() {
        return Ok(ImportStatus {
            networks_imported: state.service.get_network_count(),
            ip_addresses_imported: 0,
            zones_created: state.service.get_zones(None).len(),
            errors: Vec::new(),
            warnings: vec!["Already initialized".to_string()],
            import_time_ms: 0,
        });
    }

    let status = state.service.load_embedded_data();
    Ok(status)
}

/// Import data (for backwards compatibility - now uses embedded data)
#[tauri::command]
pub async fn zonemapr_import_data(
    state: State<'_, Arc<ZoneMaprState>>,
    _import_path: Option<String>,
) -> Result<ImportStatus, String> {
    // Now uses embedded data - import_path is ignored
    info!("Zone Mapr: Using embedded data (CSV import deprecated)");
    let status = state.service.load_embedded_data();
    Ok(status)
}

/// Check if Zone Mapr is initialized
#[tauri::command]
pub fn zonemapr_is_initialized(
    state: State<'_, Arc<ZoneMaprState>>,
) -> bool {
    state.service.is_initialized()
}

// ============================================================================
// Lookup Commands
// ============================================================================

/// Lookup a single IP address
#[tauri::command]
pub async fn zonemapr_lookup_ip(
    state: State<'_, Arc<ZoneMaprState>>,
    ip: String,
) -> Result<ZoneLookupResult, String> {
    debug!("Looking up IP: {}", ip);
    Ok(state.service.lookup_ip(&ip))
}

/// Lookup multiple IPs at once
#[tauri::command]
pub async fn zonemapr_bulk_lookup(
    state: State<'_, Arc<ZoneMaprState>>,
    ip_addresses: Vec<String>,
) -> Result<BulkLookupResponse, String> {
    debug!("Bulk lookup for {} IPs", ip_addresses.len());
    Ok(state.service.bulk_lookup(&ip_addresses))
}

// ============================================================================
// Search Commands
// ============================================================================

/// Search zones by name or network
#[tauri::command]
pub async fn zonemapr_search_zones(
    state: State<'_, Arc<ZoneMaprState>>,
    query: String,
) -> Result<Vec<ZoneSearchResult>, String> {
    debug!("Searching zones: {}", query);
    Ok(state.service.search_zones(&query))
}

/// Get all zones with optional filtering
#[tauri::command]
pub async fn zonemapr_get_zones(
    state: State<'_, Arc<ZoneMaprState>>,
    filter: Option<ZoneFilter>,
) -> Result<Vec<ZoneInfo>, String> {
    Ok(state.service.get_zones(filter.as_ref()))
}

// ============================================================================
// Statistics Commands
// ============================================================================

/// Get zone statistics
#[tauri::command]
pub async fn zonemapr_get_statistics(
    state: State<'_, Arc<ZoneMaprState>>,
) -> Result<ZoneStatistics, String> {
    Ok(state.service.get_statistics())
}

// ============================================================================
// Infoblox Browser Commands
// ============================================================================

/// Get Infoblox network stats
#[tauri::command]
pub async fn zonemapr_infoblox_stats(
    state: State<'_, Arc<ZoneMaprState>>,
) -> Result<serde_json::Value, String> {
    let count = state.service.get_network_count();
    Ok(serde_json::json!({
        "total_records": count
    }))
}

/// Browse Infoblox networks with pagination
#[tauri::command]
pub async fn zonemapr_infoblox_browse(
    state: State<'_, Arc<ZoneMaprState>>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<serde_json::Value, String> {
    let limit = limit.unwrap_or(50);
    let offset = offset.unwrap_or(0);

    let (records, total) = state.service.get_networks(limit, offset);

    Ok(serde_json::json!({
        "records": records,
        "count": records.len(),
        "total": total
    }))
}

/// Search Infoblox networks
#[tauri::command]
pub async fn zonemapr_infoblox_search(
    state: State<'_, Arc<ZoneMaprState>>,
    query: String,
) -> Result<serde_json::Value, String> {
    info!("Infoblox search: query='{}', total_networks={}", query, state.service.get_network_count());
    let records = state.service.search_networks(&query);
    info!("Infoblox search: found {} matching records", records.len());

    Ok(serde_json::json!({
        "records": records,
        "count": records.len()
    }))
}

// ============================================================================
// Subnet Calculator Command
// ============================================================================

/// Calculate subnet details from CIDR
#[tauri::command]
pub fn zonemapr_calculate_subnet(
    state: State<'_, Arc<ZoneMaprState>>,
    cidr: String,
) -> Result<SubnetCalculation, String> {
    state.service.calculate_subnet(&cidr)
}

// ============================================================================
// Endpoint Lookup Commands
// ============================================================================

/// Check if Panorama/PA-GEN connection is available
#[tauri::command]
pub async fn zonemapr_check_panorama_connection(
    panorama_state: State<'_, Arc<PanoramaState>>,
) -> Result<bool, String> {
    // Check if Panorama config exists
    let config = panorama_state.get_config();
    Ok(config.is_some())
}

/// Lookup endpoint by hostname - resolves via DNS/Panorama then finds zone
/// Returns formatted result: "hostname  ip  zone"
#[tauri::command]
pub async fn zonemapr_endpoint_lookup(
    zonemapr_state: State<'_, Arc<ZoneMaprState>>,
    panorama_state: State<'_, Arc<PanoramaState>>,
    hostname: String,
) -> Result<EndpointLookupResult, String> {
    let start = std::time::Instant::now();
    let hostname = hostname.trim().to_string();

    if hostname.is_empty() {
        return Err("Hostname is required".to_string());
    }

    info!("Endpoint lookup for: {}", hostname);

    // Check if Panorama is available
    let panorama_available = panorama_state.get_config().is_some();

    // Check if input is already an IP address
    if is_valid_ip(&hostname) {
        debug!("Input is already an IP address, performing direct lookup");
        return perform_zone_lookup(
            &zonemapr_state.service,
            &hostname,
            &hostname,
            ResolutionSource::Direct,
            panorama_available,
            start,
        );
    }

    // Step 1: Try DNS resolution first
    debug!("Attempting DNS resolution for: {}", hostname);
    if let Some(ip) = resolve_dns(&hostname) {
        info!("DNS resolved {} -> {}", hostname, ip);
        return perform_zone_lookup(
            &zonemapr_state.service,
            &hostname,
            &ip,
            ResolutionSource::Dns,
            panorama_available,
            start,
        );
    }

    // Step 2: If DNS fails and Panorama is available, query Panorama address objects
    if panorama_available {
        debug!("DNS failed, attempting Panorama address object lookup for: {}", hostname);
        if let Some(ip) = lookup_panorama_address_object(panorama_state.inner(), &hostname).await {
            info!("Panorama resolved {} -> {}", hostname, ip);
            return perform_zone_lookup(
                &zonemapr_state.service,
                &hostname,
                &ip,
                ResolutionSource::Panorama,
                panorama_available,
                start,
            );
        }
    }

    // Could not resolve hostname
    let lookup_time = start.elapsed().as_millis() as u64;
    warn!("Could not resolve hostname: {}", hostname);

    Ok(EndpointLookupResult {
        hostname: hostname.clone(),
        ip_address: None,
        zone: None,
        found: false,
        source: ResolutionSource::NotResolved,
        message: if panorama_available {
            "Could not resolve hostname via DNS or Panorama".to_string()
        } else {
            "Could not resolve hostname via DNS. Configure PA-GEN connection for Panorama lookup.".to_string()
        },
        zone_info: None,
        infoblox: None,
        formatted: None,
        lookup_time_ms: lookup_time,
        panorama_available,
    })
}

/// Perform zone lookup and build result
fn perform_zone_lookup(
    service: &InfobloxService,
    hostname: &str,
    ip: &str,
    source: ResolutionSource,
    panorama_available: bool,
    start: std::time::Instant,
) -> Result<EndpointLookupResult, String> {
    let zone_result = service.lookup_ip(ip);
    let lookup_time = start.elapsed().as_millis() as u64;

    let zone_name = zone_result.zone_info.as_ref().map(|z| z.zone_name.clone());
    let formatted = zone_name.as_ref().map(|z| {
        format!("{}  {}  {}", hostname, ip, z)
    });

    Ok(EndpointLookupResult {
        hostname: hostname.to_string(),
        ip_address: Some(ip.to_string()),
        zone: zone_name,
        found: zone_result.found,
        source,
        message: if zone_result.found {
            format!("Resolved via {} -> Zone found", source)
        } else {
            format!("Resolved via {} -> No matching zone in Infoblox", source)
        },
        zone_info: zone_result.zone_info,
        infoblox: zone_result.infoblox,
        formatted,
        lookup_time_ms: lookup_time,
        panorama_available,
    })
}

/// Check if a string is a valid IPv4 address
fn is_valid_ip(s: &str) -> bool {
    s.parse::<std::net::Ipv4Addr>().is_ok()
}

/// Resolve hostname via DNS (nslookup)
fn resolve_dns(hostname: &str) -> Option<String> {
    // Try resolving with default port (we don't care about the port, just the IP)
    let lookup = format!("{}:0", hostname);

    match lookup.to_socket_addrs() {
        Ok(mut addrs) => {
            // Get the first IPv4 address
            for addr in addrs.by_ref() {
                if let std::net::SocketAddr::V4(v4) = addr {
                    return Some(v4.ip().to_string());
                }
            }
            None
        }
        Err(e) => {
            debug!("DNS resolution failed for {}: {}", hostname, e);
            None
        }
    }
}

/// Lookup hostname in Panorama address objects
async fn lookup_panorama_address_object(
    panorama_state: &Arc<PanoramaState>,
    hostname: &str,
) -> Option<String> {
    let config = panorama_state.get_config()?;

    // Query Panorama for address objects matching the hostname
    // API: /api/?type=config&action=get&xpath=/config/shared/address/entry[@name='hostname']
    let search_name = hostname.to_lowercase();

    // Try exact match first, then partial match
    let xpaths = [
        format!("/config/shared/address/entry[@name='{}']", hostname),
        format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry/address/entry[@name='{}']", hostname),
    ];

    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(!config.verify_ssl)
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .ok()?;

    for xpath in &xpaths {
        let url = format!(
            "https://{}/api/?type=config&action=get&xpath={}&key={}",
            config.host,
            urlencoding::encode(xpath),
            config.api_key
        );

        if let Ok(response) = client.get(&url).send().await {
            if let Ok(body) = response.text().await {
                // Parse response for IP address
                if let Some(ip) = extract_ip_from_panorama_response(&body) {
                    return Some(ip);
                }
            }
        }
    }

    // Try searching all address objects for a match
    let search_url = format!(
        "https://{}/api/?type=config&action=get&xpath=/config/shared/address&key={}",
        config.host,
        config.api_key
    );

    if let Ok(response) = client.get(&search_url).send().await {
        if let Ok(body) = response.text().await {
            if let Some(ip) = find_address_in_response(&body, &search_name) {
                return Some(ip);
            }
        }
    }

    None
}

/// Extract IP address from Panorama address object response
fn extract_ip_from_panorama_response(xml: &str) -> Option<String> {
    use regex::Regex;

    // Look for ip-netmask value (e.g., <ip-netmask>10.1.2.3/32</ip-netmask> or <ip-netmask>10.1.2.3</ip-netmask>)
    let ip_netmask_regex = Regex::new(r"<ip-netmask>([^<]+)</ip-netmask>").ok()?;
    if let Some(caps) = ip_netmask_regex.captures(xml) {
        let value = &caps[1];
        // Strip /32 or other CIDR notation if present
        let ip = value.split('/').next().unwrap_or(value);
        if is_valid_ip(ip) {
            return Some(ip.to_string());
        }
    }

    // Look for ip-range
    let ip_range_regex = Regex::new(r"<ip-range>([^-<]+)").ok()?;
    if let Some(caps) = ip_range_regex.captures(xml) {
        let ip = caps[1].trim();
        if is_valid_ip(ip) {
            return Some(ip.to_string());
        }
    }

    None
}

/// Find address object by name in full address list response
fn find_address_in_response(xml: &str, search_name: &str) -> Option<String> {
    use regex::Regex;

    // Look for entry with matching name
    let entry_regex = Regex::new(r#"<entry\s+name="([^"]+)"[^>]*>([\s\S]*?)</entry>"#).ok()?;
    let ip_netmask_regex = Regex::new(r"<ip-netmask>([^<]+)</ip-netmask>").ok()?;

    for caps in entry_regex.captures_iter(xml) {
        let name = caps[1].to_lowercase();
        let content = &caps[2];

        // Check if name matches (case-insensitive)
        if name == search_name || name.contains(search_name) || search_name.contains(&name) {
            if let Some(ip_caps) = ip_netmask_regex.captures(content) {
                let value = &ip_caps[1];
                let ip = value.split('/').next().unwrap_or(value);
                if is_valid_ip(ip) {
                    return Some(ip.to_string());
                }
            }
        }
    }

    None
}
