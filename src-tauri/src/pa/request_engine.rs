// ============================================================================
// REQUEST ENGINE - Firewall Request Processor
// Enterprise-grade firewall rule request automation for CNTRL Platform
// Features: DNS Resolution with Palo Alto API Fallback
// ============================================================================

use calamine::{open_workbook, Reader, Xlsx, DataType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{IpAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use umya_spreadsheet::Spreadsheet;
use regex::Regex;
use chrono::{Local, Utc};
use crate::pa::request_engine_zone_mapper::RequestEngineZoneMapperService;
use crate::pa::paloalto::PaloAltoClient;
use crate::shared::state::ConnectionState;

// ============================================================================
// TYPE DEFINITIONS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneMapping {
    pub name: String,
    pub cidr_ranges: Vec<String>,
    pub description: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostResolution {
    pub original_value: String,
    pub hostname: Option<String>,
    pub resolved_ip: Option<String>,
    pub provided_ip: Option<String>,
    pub zone: Option<String>,
    pub status: ResolutionStatus,
    pub resolution_source: ResolutionSource,
    pub formatted_output: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ResolutionStatus {
    Success,
    PartialSuccess,
    ResolutionFailed,
    IpMismatch,
    ZoneUnknown,
    InvalidInput,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ResolutionSource {
    DNS,
    PaloAltoAddressObject,
    PaloAltoAddressGroup,
    ProvidedValue,
    SpecialValue,
    NotResolved,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetAnalysis {
    pub sheet_name: String,
    pub sheet_type: SheetType,
    pub header_row: usize,
    pub data_start_row: usize,
    pub source_column: usize,
    pub destination_column: usize,
    pub has_data: bool,
    pub entry_count: usize,
    pub columns: SheetColumns,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetColumns {
    pub source: Option<usize>,
    pub source_type: Option<usize>,
    pub destination: Option<usize>,
    pub dest_type: Option<usize>,
    pub app_id: Option<usize>,
    pub ports: Option<usize>,
    pub comments: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SheetType {
    ProtectedToProtected,
    ProtectedToUnprotected,
    UsersToProtected,
    ProtectedToIoT,
    IoTToProtected,
    UsersToInternet,
    IoTToInternet,
    DMZFlow,
    InternetToDMZ,
    RemoteAccessVPN,
    SiteToSiteVPN,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingResult {
    pub original_file: String,
    pub output_file: String,
    pub ticket_number: String,
    pub processed_at: String,
    pub sheets_processed: Vec<SheetProcessingResult>,
    pub sheets_hidden: Vec<String>,
    pub total_entries: usize,
    pub successful_resolutions: usize,
    pub failed_resolutions: usize,
    pub warnings: Vec<String>,
    pub summary: ProcessingSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetProcessingResult {
    pub sheet_name: String,
    pub entries_processed: usize,
    pub entries_resolved: usize,
    pub entries_failed: usize,
    pub hidden: bool,
    pub resolutions: Vec<HostResolution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingSummary {
    pub zones_identified: HashMap<String, usize>,
    pub resolution_rate: f64,
    pub unknown_zones: Vec<String>,
    pub ip_mismatches: Vec<IpMismatchDetail>,
    pub resolution_sources: HashMap<String, usize>,
    pub palo_alto_lookups: usize,
    pub dns_lookups: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpMismatchDetail {
    pub hostname: String,
    pub provided_ip: String,
    pub resolved_ip: String,
    pub sheet: String,
    pub row: usize,
}

// ============================================================================
// PALO ALTO INTEGRATION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaloAltoConfig {
    pub enabled: bool,
    pub panorama_url: String,
    pub api_key: String,
    pub device_group: String,
    pub verify_ssl: bool,
    pub timeout_ms: u64,
}

impl Default for PaloAltoConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            panorama_url: String::new(),
            api_key: String::new(),
            device_group: "shared".to_string(),
            verify_ssl: true,
            timeout_ms: 10000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaloAltoAddressObject {
    pub name: String,
    pub ip_netmask: Option<String>,
    pub ip_range: Option<String>,
    pub fqdn: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaloAltoAddressGroup {
    pub name: String,
    pub members: Vec<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
}

// Note: Palo Alto client functionality is now provided by PA-CNTRL's PaloAltoClient
// through connection_state. The old custom client code has been removed.

// Helper function to lookup address object using PA-CNTRL client
async fn lookup_address_object_pa_cntrl(
    _name: &str,
    _conn_state: &ConnectionState,
) -> Result<Option<PaloAltoAddressObject>, String> {
    // This would use PA-CNTRL's PaloAltoClient::get_addresses
    // Implementation can be added if needed
    Ok(None)
}

/* Removed old PaloAltoClient implementation - now using PA-CNTRL's client
impl PaloAltoClient {
    pub fn new(config: PaloAltoConfig) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .danger_accept_invalid_certs(!config.verify_ssl)
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

        Ok(Self {
            config,
            client,
            address_cache: Arc::new(RwLock::new(HashMap::new())),
            group_cache: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    /// Search for an address object by name
    pub async fn lookup_address_object(&self, name: &str) -> Result<Option<PaloAltoAddressObject>, String> {
        if !self.config.enabled {
            return Ok(None);
        }

        // Check cache first
        {
            let cache = self.address_cache.read().await;
            if let Some(obj) = cache.get(name) {
                return Ok(Some(obj.clone()));
            }
        }

        // Query Panorama REST API
        let url = format!(
            "{}/restapi/v10.2/Objects/Addresses?location=device-group&device-group={}&name={}",
            self.config.panorama_url,
            self.config.device_group,
            urlencoding::encode(name)
        );

        let response = self.client
            .get(&url)
            .header("X-PAN-KEY", &self.config.api_key)
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| format!("Palo Alto API request failed: {}", e))?;

        if !response.status().is_success() {
            // Try shared location as fallback
            let shared_url = format!(
                "{}/restapi/v10.2/Objects/Addresses?location=shared&name={}",
                self.config.panorama_url,
                urlencoding::encode(name)
            );
            
            let shared_response = self.client
                .get(&shared_url)
                .header("X-PAN-KEY", &self.config.api_key)
                .header("Content-Type", "application/json")
                .send()
                .await
                .map_err(|e| format!("Palo Alto API shared request failed: {}", e))?;
            
            if !shared_response.status().is_success() {
                return Ok(None);
            }
            
            return self.parse_address_response(shared_response, name).await;
        }

        self.parse_address_response(response, name).await
    }

    async fn parse_address_response(
        &self, 
        response: reqwest::Response, 
        name: &str
    ) -> Result<Option<PaloAltoAddressObject>, String> {
        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Palo Alto response: {}", e))?;

        // Parse Panorama REST API response format
        if let Some(result) = json.get("result") {
            if let Some(entry) = result.get("entry").and_then(|e| e.as_array()).and_then(|arr| arr.first()) {
                let obj = PaloAltoAddressObject {
                    name: entry.get("@name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(name)
                        .to_string(),
                    ip_netmask: entry.get("ip-netmask")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    ip_range: entry.get("ip-range")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    fqdn: entry.get("fqdn")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    description: entry.get("description")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    tags: entry.get("tag")
                        .and_then(|v| v.get("member"))
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect())
                        .unwrap_or_default(),
                };

                // Update cache
                {
                    let mut cache = self.address_cache.write().await;
                    cache.insert(name.to_string(), obj.clone());
                }

                return Ok(Some(obj));
            }
        }

        Ok(None)
    }

    /// Search for an address group by name
    pub async fn lookup_address_group(&self, name: &str) -> Result<Option<PaloAltoAddressGroup>, String> {
        if !self.config.enabled {
            return Ok(None);
        }

        // Check cache first
        {
            let cache = self.group_cache.read().await;
            if let Some(grp) = cache.get(name) {
                return Ok(Some(grp.clone()));
            }
        }

        // Query Panorama REST API
        let url = format!(
            "{}/restapi/v10.2/Objects/AddressGroups?location=device-group&device-group={}&name={}",
            self.config.panorama_url,
            self.config.device_group,
            urlencoding::encode(name)
        );

        let response = self.client
            .get(&url)
            .header("X-PAN-KEY", &self.config.api_key)
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| format!("Palo Alto API request failed: {}", e))?;

        if !response.status().is_success() {
            return Ok(None);
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Palo Alto response: {}", e))?;

        if let Some(result) = json.get("result") {
            if let Some(entry) = result.get("entry").and_then(|e| e.as_array()).and_then(|arr| arr.first()) {
                let group = PaloAltoAddressGroup {
                    name: entry.get("@name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(name)
                        .to_string(),
                    members: entry.get("static")
                        .and_then(|v| v.get("member"))
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect())
                        .unwrap_or_default(),
                    description: entry.get("description")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    tags: entry.get("tag")
                        .and_then(|v| v.get("member"))
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect())
                        .unwrap_or_default(),
                };

                // Update cache
                {
                    let mut cache = self.group_cache.write().await;
                    cache.insert(name.to_string(), group.clone());
                }

                return Ok(Some(group));
            }
        }

        Ok(None)
    }

    /// Fetch all address objects and cache them for faster lookups
    pub async fn prefetch_address_objects(&self) -> Result<usize, String> {
        if !self.config.enabled {
            return Ok(0);
        }

        let url = format!(
            "{}/restapi/v10.2/Objects/Addresses?location=device-group&device-group={}",
            self.config.panorama_url,
            self.config.device_group
        );

        let response = self.client
            .get(&url)
            .header("X-PAN-KEY", &self.config.api_key)
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| format!("Palo Alto API request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Palo Alto API returned status: {}", response.status()));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Palo Alto response: {}", e))?;

        let mut count = 0;
        if let Some(result) = json.get("result") {
            if let Some(entries) = result.get("entry").and_then(|e| e.as_array()) {
                let mut cache = self.address_cache.write().await;
                
                for entry in entries {
                    let name = entry.get("@name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    
                    if name.is_empty() {
                        continue;
                    }

                    let obj = PaloAltoAddressObject {
                        name: name.clone(),
                        ip_netmask: entry.get("ip-netmask")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        ip_range: entry.get("ip-range")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        fqdn: entry.get("fqdn")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        description: entry.get("description")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        tags: entry.get("tag")
                            .and_then(|v| v.get("member"))
                            .and_then(|v| v.as_array())
                            .map(|arr| arr.iter()
                                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                .collect())
                            .unwrap_or_default(),
                    };

                    cache.insert(name, obj);
                    count += 1;
                }
            }
        }

        Ok(count)
    }

    /// Get IP from address object (handles ip-netmask, ip-range, fqdn)
    pub fn extract_ip_from_object(&self, obj: &PaloAltoAddressObject) -> Option<String> {
        // First try ip-netmask (most common)
        if let Some(ref ip_netmask) = obj.ip_netmask {
            // Handle both "10.0.0.1" and "10.0.0.1/32" formats
            let ip = ip_netmask.split('/').next().unwrap_or(ip_netmask);
            return Some(ip.to_string());
        }

        // Try ip-range (take first IP)
        if let Some(ref ip_range) = obj.ip_range {
            let first_ip = ip_range.split('-').next().unwrap_or(ip_range);
            return Some(first_ip.to_string());
        }

        // FQDN - return None, caller should try DNS
        None
    }

    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    pub async fn get_cache_stats(&self) -> (usize, usize) {
        let addr_count = self.address_cache.read().await.len();
        let group_count = self.group_cache.read().await.len();
        (addr_count, group_count)
    }
} */

// ============================================================================
// REQUEST ENGINE CONFIGURATION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestEngineConfig {
    pub zone_mappings: Vec<ZoneMapping>,
    pub dns_servers: Vec<String>,
    pub dns_timeout_ms: u64,
    pub resolve_retries: usize,
    pub output_format: OutputFormat,
    pub hide_empty_sheets: bool,
    pub ticket_cell: String,
    pub ticket_title_prefix: String,
    pub palo_alto: PaloAltoConfig,
    pub use_palo_alto_fallback: bool,
    pub prefetch_palo_alto_objects: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    HostnameIpZone,
    IpHostnameZone,
    ZoneHostnameIp,
    Verbose,
}

impl Default for RequestEngineConfig {
    fn default() -> Self {
        Self {
            zone_mappings: default_zone_mappings(),
            dns_servers: vec![
                "8.8.8.8".to_string(),
                "8.8.4.4".to_string(),
            ],
            dns_timeout_ms: 5000,
            resolve_retries: 2,
            output_format: OutputFormat::HostnameIpZone,
            hide_empty_sheets: true,
            ticket_cell: "A1".to_string(),
            ticket_title_prefix: "FW_Request_".to_string(),
            palo_alto: PaloAltoConfig::default(),
            use_palo_alto_fallback: true,
            prefetch_palo_alto_objects: true,
        }
    }
}

fn default_zone_mappings() -> Vec<ZoneMapping> {
    vec![
        ZoneMapping {
            name: "PROTECTED_DATA".to_string(),
            cidr_ranges: vec!["10.10.0.0/16".to_string(), "10.20.0.0/16".to_string()],
            description: "Protected Data Center Network".to_string(),
            color: "#4CAF50".to_string(),
        },
        ZoneMapping {
            name: "UNPROTECTED".to_string(),
            cidr_ranges: vec!["10.100.0.0/16".to_string()],
            description: "Unprotected Network Segment".to_string(),
            color: "#FF9800".to_string(),
        },
        ZoneMapping {
            name: "IOT_BIOMED".to_string(),
            cidr_ranges: vec!["10.132.0.0/16".to_string()],
            description: "Biomedical IoT Devices".to_string(),
            color: "#9C27B0".to_string(),
        },
        ZoneMapping {
            name: "IOT_DATA".to_string(),
            cidr_ranges: vec!["10.128.0.0/16".to_string()],
            description: "Data IoT Devices".to_string(),
            color: "#673AB7".to_string(),
        },
        ZoneMapping {
            name: "IOT_BLDG".to_string(),
            cidr_ranges: vec!["10.131.0.0/16".to_string()],
            description: "Building IoT Devices".to_string(),
            color: "#3F51B5".to_string(),
        },
        ZoneMapping {
            name: "DMZ".to_string(),
            cidr_ranges: vec!["172.16.0.0/16".to_string()],
            description: "Demilitarized Zone".to_string(),
            color: "#F44336".to_string(),
        },
        ZoneMapping {
            name: "USERS".to_string(),
            cidr_ranges: vec!["10.50.0.0/16".to_string(), "10.60.0.0/16".to_string()],
            description: "Internal User Networks".to_string(),
            color: "#2196F3".to_string(),
        },
        ZoneMapping {
            name: "INTERNET".to_string(),
            cidr_ranges: vec![],
            description: "External Internet".to_string(),
            color: "#607D8B".to_string(),
        },
    ]
}

// ============================================================================
// REQUEST ENGINE
// ============================================================================

pub struct RequestEngine {
    config: Arc<RwLock<RequestEngineConfig>>,
    zone_mapper: RequestEngineZoneMapperService,
    ip_regex: Regex,
    hostname_ip_regex: Regex,
    resolution_stats: Arc<RwLock<ResolutionStats>>,
    connection_state: Option<Arc<ConnectionState>>,
}

#[derive(Debug, Default)]
struct ResolutionStats {
    dns_lookups: usize,
    dns_successes: usize,
    palo_alto_lookups: usize,
    palo_alto_successes: usize,
}

impl RequestEngine {
    pub fn new(config: RequestEngineConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            zone_mapper: RequestEngineZoneMapperService::new(),
            ip_regex: Regex::new(r"^(\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})$").unwrap(),
            hostname_ip_regex: Regex::new(
                r"^([a-zA-Z0-9\-_.]+)\s*\((\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})\)"
            ).unwrap(),
            resolution_stats: Arc::new(RwLock::new(ResolutionStats::default())),
            connection_state: None,
        }
    }

    pub fn with_connection_state(mut self, connection_state: Arc<ConnectionState>) -> Self {
        self.connection_state = Some(connection_state);
        self
    }

    /// Initialize Palo Alto integration (now uses PA-CNTRL connection state)
    /// This method is kept for compatibility but connection_state should be set via with_connection_state
    pub async fn init_palo_alto(&self, _pa_config: PaloAltoConfig) -> Result<String, String> {
        if self.connection_state.is_some() {
            Ok("Palo Alto integration available via PA-CNTRL connection state".to_string())
        } else {
            Ok("Palo Alto integration requires connection state to be set".to_string())
        }
    }

    pub async fn update_config(&self, config: RequestEngineConfig) {
        let mut cfg = self.config.write().await;
        *cfg = config;
    }

    pub async fn get_config(&self) -> RequestEngineConfig {
        self.config.read().await.clone()
    }

    /// Analyze an Excel file to understand its structure
    pub async fn analyze_workbook(&self, path: &str) -> Result<Vec<SheetAnalysis>, String> {
        let mut workbook: Xlsx<_> = open_workbook(path)
            .map_err(|e| format!("Failed to open workbook: {}", e))?;

        let sheet_names: Vec<String> = workbook.sheet_names().iter().map(|s| s.to_string()).collect();
        let mut analyses = Vec::new();

        for sheet_name in &sheet_names {
            if let Ok(range) = workbook.worksheet_range(sheet_name) {
                let analysis = self.analyze_sheet(sheet_name, &range).await;
                analyses.push(analysis);
            }
        }

        Ok(analyses)
    }

    async fn analyze_sheet(&self, name: &str, range: &calamine::Range<calamine::Data>) -> SheetAnalysis {
        let sheet_type = self.detect_sheet_type(name);
        let (header_row, data_start, columns) = self.find_structure(range, &sheet_type);
        
        let mut entry_count = 0;
        for row_idx in data_start..range.height() {
            let row: Vec<_> = (0..range.width())
                .map(|col| range.get((row_idx, col)))
                .collect();
            
            if self.is_data_row(&row) {
                entry_count += 1;
            }
        }

        SheetAnalysis {
            sheet_name: name.to_string(),
            sheet_type,
            header_row,
            data_start_row: data_start,
            source_column: columns.source.unwrap_or(1),
            destination_column: columns.destination.unwrap_or(2),
            has_data: entry_count > 0,
            entry_count,
            columns,
        }
    }

    fn detect_sheet_type(&self, name: &str) -> SheetType {
        let lower = name.to_lowercase();
        
        if lower.contains("protected to protected") {
            SheetType::ProtectedToProtected
        } else if lower.contains("protected to unprotected") {
            SheetType::ProtectedToUnprotected
        } else if lower.contains("internal users to protected") || lower.contains("users to protected") {
            SheetType::UsersToProtected
        } else if lower.contains("protected to iot") {
            SheetType::ProtectedToIoT
        } else if lower.contains("iot") && lower.contains("to protected") {
            SheetType::IoTToProtected
        } else if lower.contains("users to internet") {
            SheetType::UsersToInternet
        } else if lower.contains("iot to internet") || (lower.contains("iot") && lower.contains("internet")) {
            SheetType::IoTToInternet
        } else if lower.contains("dmz") {
            SheetType::DMZFlow
        } else if lower.contains("internet to dmz") {
            SheetType::InternetToDMZ
        } else if lower.contains("remote access") || lower.contains("ra vpn") {
            SheetType::RemoteAccessVPN
        } else if lower.contains("s2s") || lower.contains("site to site") {
            SheetType::SiteToSiteVPN
        } else {
            SheetType::Unknown
        }
    }

    fn find_structure(
        &self, 
        range: &calamine::Range<calamine::Data>,
        _sheet_type: &SheetType
    ) -> (usize, usize, SheetColumns) {
        let mut header_row = 0;
        let mut columns = SheetColumns {
            source: None,
            source_type: None,
            destination: None,
            dest_type: None,
            app_id: None,
            ports: None,
            comments: None,
        };

        for row_idx in 0..range.height().min(40) {
            let row_values: Vec<String> = (0..range.width())
                .filter_map(|col| {
                    range.get((row_idx, col)).map(|v| {
                        match v {
                            calamine::Data::String(s) => s.to_lowercase(),
                            _ => String::new(),
                        }
                    })
                })
                .collect();

            let row_text = row_values.join(" ");
            
            if row_text.contains("src dns") || row_text.contains("dst dns") 
                || row_text.contains("source") || row_text.contains("destination")
                || (row_text.contains("user") && row_text.contains("department")) {
                
                header_row = row_idx;
                
                for (col_idx, val) in row_values.iter().enumerate() {
                    if val.contains("src") && (val.contains("dns") || val.contains("ip")) {
                        columns.source = Some(col_idx);
                    } else if val.contains("dst") && (val.contains("dns") || val.contains("ip")) {
                        columns.destination = Some(col_idx);
                    } else if val.contains("user") && val.contains("department") {
                        columns.source = Some(col_idx);
                    } else if val.contains("iot") && val.contains("device") && val.contains("type") {
                        if columns.source_type.is_none() {
                            columns.source_type = Some(col_idx);
                        } else {
                            columns.dest_type = Some(col_idx);
                        }
                    } else if val.contains("app") || val.contains("application") {
                        columns.app_id = Some(col_idx);
                    } else if val.contains("port") {
                        columns.ports = Some(col_idx);
                    } else if val.contains("comment") || val.contains("note") {
                        columns.comments = Some(col_idx);
                    }
                }
                
                break;
            }
        }

        let data_start = header_row + 3;
        (header_row, data_start, columns)
    }

    fn is_data_row(&self, row: &[Option<&calamine::Data>]) -> bool {
        row.iter().any(|cell| {
            if let Some(dt) = cell {
                match dt {
                    calamine::Data::String(s) => !s.trim().is_empty() && !s.starts_with("Ex.") && !s.starts_with("*"),
                    calamine::Data::Float(_) | calamine::Data::Int(_) => true,
                    _ => false,
                }
            } else {
                false
            }
        })
    }

    /// Resolve a hostname or IP value with Palo Alto fallback
    pub async fn resolve_host(&self, value: &str) -> HostResolution {
        let trimmed = value.trim();
        
        // Skip empty values
        if trimmed.is_empty() {
            return HostResolution {
                original_value: value.to_string(),
                hostname: None,
                resolved_ip: None,
                provided_ip: None,
                zone: None,
                status: ResolutionStatus::Skipped,
                resolution_source: ResolutionSource::NotResolved,
                formatted_output: String::new(),
                warnings: vec![],
            };
        }

        // Skip example entries
        if trimmed.starts_with("Ex.") || trimmed.starts_with("*") || trimmed.contains("Ex. ") {
            return HostResolution {
                original_value: value.to_string(),
                hostname: None,
                resolved_ip: None,
                provided_ip: None,
                zone: None,
                status: ResolutionStatus::Skipped,
                resolution_source: ResolutionSource::NotResolved,
                formatted_output: trimmed.to_string(),
                warnings: vec!["Example entry - skipped".to_string()],
            };
        }

        // Handle special values
        let lower = trimmed.to_lowercase();
        if lower == "internet" || lower.contains("domain users") 
            || lower.starts_with("im –") || lower.starts_with("im -") {
            return HostResolution {
                original_value: value.to_string(),
                hostname: Some(trimmed.to_string()),
                resolved_ip: None,
                provided_ip: None,
                zone: Some(self.determine_special_zone(trimmed).await),
                status: ResolutionStatus::Success,
                resolution_source: ResolutionSource::SpecialValue,
                formatted_output: trimmed.to_string(),
                warnings: vec![],
            };
        }

        let mut hostname: Option<String> = None;
        let mut provided_ip: Option<String> = None;
        let mut resolved_ip: Option<String> = None;
        let mut warnings = Vec::new();
        let mut resolution_source = ResolutionSource::NotResolved;

        // Parse the value
        if let Some(caps) = self.hostname_ip_regex.captures(trimmed) {
            hostname = Some(caps.get(1).unwrap().as_str().to_string());
            provided_ip = Some(caps.get(2).unwrap().as_str().to_string());
        } else if self.ip_regex.is_match(trimmed) {
            provided_ip = Some(trimmed.to_string());
            resolution_source = ResolutionSource::ProvidedValue;
        } else if self.is_valid_hostname(trimmed) {
            hostname = Some(trimmed.to_string());
        } else if trimmed.contains('.') && !trimmed.contains(' ') {
            hostname = Some(trimmed.to_string());
        } else {
            hostname = Some(trimmed.to_string());
        }

        // RESOLUTION CHAIN: DNS first, then Palo Alto fallback
        if let Some(ref host) = hostname {
            // Update stats
            {
                let mut stats = self.resolution_stats.write().await;
                stats.dns_lookups += 1;
            }

            // Try DNS first
            match self.dns_lookup(host).await {
                Ok(ip) => {
                    resolved_ip = Some(ip.clone());
                    resolution_source = ResolutionSource::DNS;
                    
                    {
                        let mut stats = self.resolution_stats.write().await;
                        stats.dns_successes += 1;
                    }
                    
                    // Check for IP mismatch
                    if let Some(ref prov_ip) = provided_ip {
                        if prov_ip != &ip {
                            warnings.push(format!(
                                "IP mismatch: provided {} but DNS resolved to {}",
                                prov_ip, ip
                            ));
                        }
                    }
                }
                Err(dns_error) => {
                    // DNS failed - try Palo Alto fallback using PA-CNTRL connection
                    let config = self.config.read().await;
                    if config.use_palo_alto_fallback {
                        if let Some(ref conn_state) = self.connection_state {
                            {
                                let mut stats = self.resolution_stats.write().await;
                                stats.palo_alto_lookups += 1;
                            }

                            // Get Panorama connection and password
                            if let Ok(Some(conn)) = conn_state.get_primary_panorama_connection().await {
                                if let Ok(Some(password)) = conn_state.get_password(&conn.id).await {
                                    // Create PA-CNTRL PaloAltoClient
                                    if let Ok(client) = PaloAltoClient::new(&conn, &password).await {
                                        // Try shared addresses first
                                        if let Ok(addresses) = client.get_addresses(None).await {
                                            for addr in addresses {
                                                if let Some(name) = addr.get("name").and_then(|n| n.as_str()) {
                                                    if name.eq_ignore_ascii_case(host) {
                                                        // Found the address object, extract IP
                                                        if let Some(value) = addr.get("value").and_then(|v| v.as_str()) {
                                                            // Parse IP from value (could be IP, CIDR, or range)
                                                            let ip_str = value.split('/').next().unwrap_or(value);
                                                            if ip_str.parse::<std::net::Ipv4Addr>().is_ok() {
                                                                resolved_ip = Some(ip_str.to_string());
                                                                resolution_source = ResolutionSource::PaloAltoAddressObject;
                                                                warnings.push(format!(
                                                                    "Resolved via Palo Alto object '{}' (DNS failed: {})",
                                                                    name, dns_error
                                                                ));
                                                                
                                                                {
                                                                    let mut stats = self.resolution_stats.write().await;
                                                                    stats.palo_alto_successes += 1;
                                                                }

                                                                // Check for IP mismatch
                                                                if let Some(ref prov_ip) = provided_ip {
                                                                    if prov_ip != ip_str {
                                                                        warnings.push(format!(
                                                                            "IP mismatch: provided {} but PA object has {}",
                                                                            prov_ip, ip_str
                                                                        ));
                                                                    }
                                                                }
                                                                break;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        // If not found in shared, try device groups (common ones)
                                        if resolved_ip.is_none() {
                                            let device_groups = ["Production", "Test", "Development"];
                                            for dg in &device_groups {
                                                if let Ok(addresses) = client.get_addresses(Some(dg)).await {
                                                    for addr in addresses {
                                                        if let Some(name) = addr.get("name").and_then(|n| n.as_str()) {
                                                            if name.eq_ignore_ascii_case(host) {
                                                                if let Some(value) = addr.get("value").and_then(|v| v.as_str()) {
                                                                    let ip_str = value.split('/').next().unwrap_or(value);
                                                                    if ip_str.parse::<std::net::Ipv4Addr>().is_ok() {
                                                                        resolved_ip = Some(ip_str.to_string());
                                                                        resolution_source = ResolutionSource::PaloAltoAddressObject;
                                                                        warnings.push(format!(
                                                                            "Resolved via Palo Alto object '{}' in device group '{}' (DNS failed: {})",
                                                                            name, dg, dns_error
                                                                        ));
                                                                        
                                                                        {
                                                                            let mut stats = self.resolution_stats.write().await;
                                                                            stats.palo_alto_successes += 1;
                                                                        }
                                                                        break;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if resolved_ip.is_some() {
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        
                        if resolved_ip.is_none() {
                            warnings.push(format!("DNS resolution failed: {}", dns_error));
                            warnings.push("Not found in Palo Alto address objects".to_string());
                        }
                    } else {
                        warnings.push(format!("DNS resolution failed: {}", dns_error));
                    }
                }
            }
        }

        // Determine zone
        let ip_for_zone = resolved_ip.as_ref().or(provided_ip.as_ref());
        let zone = if let Some(ip) = ip_for_zone {
            self.determine_zone(ip).await
        } else {
            None
        };

        // Determine status
        let status = if resolved_ip.is_some() && zone.is_some() {
            if provided_ip.is_some() && provided_ip != resolved_ip {
                ResolutionStatus::IpMismatch
            } else {
                ResolutionStatus::Success
            }
        } else if resolved_ip.is_some() || provided_ip.is_some() {
            if zone.is_none() {
                ResolutionStatus::ZoneUnknown
            } else {
                ResolutionStatus::PartialSuccess
            }
        } else if resolution_source == ResolutionSource::PaloAltoAddressGroup {
            // Address group found but no single IP
            ResolutionStatus::PartialSuccess
        } else {
            ResolutionStatus::ResolutionFailed
        };

        // Format output
        let formatted_output = self.format_output(
            hostname.as_deref(),
            resolved_ip.as_ref().or(provided_ip.as_ref()).map(|s| s.as_str()),
            zone.as_deref(),
            &resolution_source,
        ).await;

        HostResolution {
            original_value: value.to_string(),
            hostname,
            resolved_ip,
            provided_ip,
            zone,
            status,
            resolution_source,
            formatted_output,
            warnings,
        }
    }

    async fn dns_lookup(&self, hostname: &str) -> Result<String, String> {
        let addr = format!("{}:0", hostname);
        
        match tokio::task::spawn_blocking(move || {
            addr.to_socket_addrs()
        }).await {
            Ok(Ok(mut addrs)) => {
                if let Some(addr) = addrs.next() {
                    Ok(addr.ip().to_string())
                } else {
                    Err("No addresses found".to_string())
                }
            }
            Ok(Err(e)) => Err(format!("Resolution failed: {}", e)),
            Err(e) => Err(format!("Task failed: {}", e)),
        }
    }

    async fn determine_zone(&self, ip: &str) -> Option<String> {
        // Use Request Engine Zone Mapper to determine zone
        match self.zone_mapper.lookup_by_ip(ip) {
            Ok(result) if result.found => {
                result.zone_info.map(|z| z.zone_name)
            }
            _ => None,
        }
    }

    async fn determine_special_zone(&self, value: &str) -> String {
        let lower = value.to_lowercase();
        
        if lower == "internet" {
            "INTERNET".to_string()
        } else if lower.contains("domain users") || lower.starts_with("im –") || lower.starts_with("im -") {
            "USERS".to_string()
        } else {
            "UNKNOWN".to_string()
        }
    }

    fn is_valid_hostname(&self, value: &str) -> bool {
        let hostname_regex = Regex::new(r"^[a-zA-Z][a-zA-Z0-9\-]*[a-zA-Z0-9]?$").unwrap();
        hostname_regex.is_match(value) || 
        value.split('.').all(|part| {
            !part.is_empty() && part.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
    }

    async fn format_output(
        &self,
        hostname: Option<&str>,
        ip: Option<&str>,
        zone: Option<&str>,
        source: &ResolutionSource,
    ) -> String {
        let config = self.config.read().await;
        
        let host = hostname.unwrap_or("UNKNOWN");
        let ip_str = ip.unwrap_or("UNRESOLVED");
        let zone_str = zone.unwrap_or("UNKNOWN_ZONE");

        // Add source indicator for PA lookups
        let source_tag = match source {
            ResolutionSource::PaloAltoAddressObject => " {PA}",
            ResolutionSource::PaloAltoAddressGroup => " {PA-GRP}",
            _ => "",
        };

        match config.output_format {
            OutputFormat::HostnameIpZone => {
                if hostname.is_some() && ip.is_some() {
                    format!("{} ({}) [{}]{}", host, ip_str, zone_str, source_tag)
                } else if ip.is_some() {
                    format!("{} [{}]{}", ip_str, zone_str, source_tag)
                } else {
                    format!("{} [{}]{}", host, zone_str, source_tag)
                }
            }
            OutputFormat::IpHostnameZone => {
                format!("{} ({}) [{}]{}", ip_str, host, zone_str, source_tag)
            }
            OutputFormat::ZoneHostnameIp => {
                format!("[{}] {} ({}){}", zone_str, host, ip_str, source_tag)
            }
            OutputFormat::Verbose => {
                let src_info = match source {
                    ResolutionSource::DNS => "via DNS",
                    ResolutionSource::PaloAltoAddressObject => "via PA Object",
                    ResolutionSource::PaloAltoAddressGroup => "via PA Group",
                    _ => "",
                };
                format!("{} | IP: {} | Zone: {} {}", host, ip_str, zone_str, src_info)
            }
        }
    }

    /// Process the entire workbook
    pub async fn process_workbook(
        &self,
        input_path: &str,
        output_dir: &str,
        ticket_number: &str,
    ) -> Result<ProcessingResult, String> {
        // Reset stats
        {
            let mut stats = self.resolution_stats.write().await;
            *stats = ResolutionStats::default();
        }

        let config = self.config.read().await;
        let analyses = self.analyze_workbook(input_path).await?;

        let mut book = umya_spreadsheet::reader::xlsx::read(input_path)
            .map_err(|e| format!("Failed to read workbook: {}", e))?;

        let mut sheets_processed = Vec::new();
        let mut sheets_hidden = Vec::new();
        let mut total_entries = 0;
        let mut successful_resolutions = 0;
        let mut failed_resolutions = 0;
        let mut all_warnings = Vec::new();
        let mut zone_counts: HashMap<String, usize> = HashMap::new();
        let mut unknown_zones = Vec::new();
        let mut ip_mismatches = Vec::new();
        let mut source_counts: HashMap<String, usize> = HashMap::new();

        for analysis in &analyses {
            let sheet_result = self.process_sheet(&mut book, analysis, ticket_number).await?;
            
            total_entries += sheet_result.entries_processed;
            successful_resolutions += sheet_result.entries_resolved;
            failed_resolutions += sheet_result.entries_failed;

            for resolution in &sheet_result.resolutions {
                if let Some(ref zone) = resolution.zone {
                    *zone_counts.entry(zone.clone()).or_insert(0) += 1;
                    
                    if zone == "UNKNOWN_ZONE" || zone == "UNKNOWN" {
                        unknown_zones.push(resolution.original_value.clone());
                    }
                }

                // Track resolution sources
                let source_name = format!("{:?}", resolution.resolution_source);
                *source_counts.entry(source_name).or_insert(0) += 1;

                if resolution.status == ResolutionStatus::IpMismatch {
                    ip_mismatches.push(IpMismatchDetail {
                        hostname: resolution.hostname.clone().unwrap_or_default(),
                        provided_ip: resolution.provided_ip.clone().unwrap_or_default(),
                        resolved_ip: resolution.resolved_ip.clone().unwrap_or_default(),
                        sheet: analysis.sheet_name.clone(),
                        row: 0,
                    });
                }

                all_warnings.extend(resolution.warnings.clone());
            }

            if config.hide_empty_sheets && !analysis.has_data {
                if let Some(_sheet) = book.get_sheet_by_name_mut(&analysis.sheet_name) {
                    // Hide sheet - umya_spreadsheet 2.x API may differ
                    // For now, just track that we want to hide it
                    sheets_hidden.push(analysis.sheet_name.clone());
                }
            }

            sheets_processed.push(sheet_result);
        }

        // Add ticket number to first sheet
        if let Some(sheet) = book.get_sheet_mut(&0) {
            let ticket_info = format!("Ticket: {} | Processed: {}",
                ticket_number,
                Local::now().format("%Y-%m-%d %H:%M:%S")
            );
            // Use cell reference string directly (e.g., "A1")
            sheet.get_cell_mut(config.ticket_cell.as_str()).set_value(&ticket_info);
        }

        // Generate output filename
        let timestamp = Local::now().format("%Y%m%d_%H%M%S");
        let output_filename = format!("{}{}_{}_.xlsx", 
            config.ticket_title_prefix, 
            ticket_number,
            timestamp
        );
        let output_path = PathBuf::from(output_dir).join(&output_filename);

        umya_spreadsheet::writer::xlsx::write(&book, &output_path)
            .map_err(|e| format!("Failed to write workbook: {}", e))?;

        let resolution_rate = if total_entries > 0 {
            (successful_resolutions as f64 / total_entries as f64) * 100.0
        } else {
            0.0
        };

        // Get final stats
        let stats = self.resolution_stats.read().await;

        Ok(ProcessingResult {
            original_file: input_path.to_string(),
            output_file: output_path.to_string_lossy().to_string(),
            ticket_number: ticket_number.to_string(),
            processed_at: Utc::now().to_rfc3339(),
            sheets_processed,
            sheets_hidden,
            total_entries,
            successful_resolutions,
            failed_resolutions,
            warnings: all_warnings,
            summary: ProcessingSummary {
                zones_identified: zone_counts,
                resolution_rate,
                unknown_zones,
                ip_mismatches,
                resolution_sources: source_counts,
                palo_alto_lookups: stats.palo_alto_lookups,
                dns_lookups: stats.dns_lookups,
            },
        })
    }

    async fn process_sheet(
        &self,
        book: &mut Spreadsheet,
        analysis: &SheetAnalysis,
        _ticket_number: &str,
    ) -> Result<SheetProcessingResult, String> {
        let mut resolutions = Vec::new();
        let mut entries_resolved = 0;
        let mut entries_failed = 0;

        if !analysis.has_data {
            return Ok(SheetProcessingResult {
                sheet_name: analysis.sheet_name.clone(),
                entries_processed: 0,
                entries_resolved: 0,
                entries_failed: 0,
                hidden: true,
                resolutions,
            });
        }

        let sheet = book.get_sheet_by_name_mut(&analysis.sheet_name)
            .ok_or_else(|| format!("Sheet not found: {}", analysis.sheet_name))?;

        // Process source column
        if let Some(src_col) = analysis.columns.source {
            for row_idx in analysis.data_start_row..100 {
                let cell_ref = format!("{}{}",
                    col_num_to_letter(src_col + 1),
                    row_idx + 1
                );

                if let Some(cell) = sheet.get_cell(cell_ref.as_str()) {
                    let value = cell.get_value().to_string();
                    if !value.is_empty() {
                        let resolution = self.resolve_host(&value).await;

                        if resolution.status == ResolutionStatus::Success
                            || resolution.status == ResolutionStatus::PartialSuccess {
                            entries_resolved += 1;
                        } else if resolution.status == ResolutionStatus::ResolutionFailed {
                            entries_failed += 1;
                        }

                        if resolution.status != ResolutionStatus::Skipped {
                            sheet.get_cell_mut(cell_ref.as_str())
                                .set_value(&resolution.formatted_output);
                        }

                        resolutions.push(resolution);
                    }
                }
            }
        }

        // Process destination column
        if let Some(dst_col) = analysis.columns.destination {
            for row_idx in analysis.data_start_row..100 {
                let cell_ref = format!("{}{}",
                    col_num_to_letter(dst_col + 1),
                    row_idx + 1
                );

                if let Some(cell) = sheet.get_cell(cell_ref.as_str()) {
                    let value = cell.get_value().to_string();
                    if !value.is_empty() {
                        let resolution = self.resolve_host(&value).await;

                        if resolution.status == ResolutionStatus::Success
                            || resolution.status == ResolutionStatus::PartialSuccess {
                            entries_resolved += 1;
                        } else if resolution.status == ResolutionStatus::ResolutionFailed {
                            entries_failed += 1;
                        }

                        if resolution.status != ResolutionStatus::Skipped {
                            sheet.get_cell_mut(cell_ref.as_str())
                                .set_value(&resolution.formatted_output);
                        }

                        resolutions.push(resolution);
                    }
                }
            }
        }

        Ok(SheetProcessingResult {
            sheet_name: analysis.sheet_name.clone(),
            entries_processed: resolutions.len(),
            entries_resolved,
            entries_failed,
            hidden: false,
            resolutions,
        })
    }

    /// Get Palo Alto connection status using PA-CNTRL connection state
    pub async fn get_palo_alto_status(&self) -> PaloAltoStatus {
        if let Some(ref conn_state) = self.connection_state {
            if let Ok(Some(_conn)) = conn_state.get_primary_panorama_connection().await {
                PaloAltoStatus {
                    connected: true,
                    enabled: true,
                    cached_addresses: 0, // Cache stats not available with PA-CNTRL client
                    cached_groups: 0,
                }
            } else {
                PaloAltoStatus {
                    connected: false,
                    enabled: false,
                    cached_addresses: 0,
                    cached_groups: 0,
                }
            }
        } else {
            PaloAltoStatus {
                connected: false,
                enabled: false,
                cached_addresses: 0,
                cached_groups: 0,
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaloAltoStatus {
    pub connected: bool,
    pub enabled: bool,
    pub cached_addresses: usize,
    pub cached_groups: usize,
}

fn col_num_to_letter(col: usize) -> String {
    let mut result = String::new();
    let mut n = col;
    
    while n > 0 {
        n -= 1;
        result.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    
    result
}

// ============================================================================
// TAURI COMMANDS
// ============================================================================

use tauri::State;
use tokio::sync::Mutex;

pub struct RequestEngineState(pub Mutex<Option<RequestEngine>>);

impl Default for RequestEngineState {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

#[tauri::command]
pub async fn request_engine_init(
    state: State<'_, RequestEngineState>,
) -> Result<String, String> {
    let engine = RequestEngine::new(RequestEngineConfig::default());
    let mut guard = state.0.lock().await;
    *guard = Some(engine);
    Ok("Request Engine initialized".to_string())
}

#[tauri::command]
pub async fn request_engine_init_palo_alto(
    state: State<'_, RequestEngineState>,
    panorama_url: String,
    api_key: String,
    device_group: String,
    verify_ssl: bool,
) -> Result<String, String> {
    let guard = state.0.lock().await;
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;
    
    let pa_config = PaloAltoConfig {
        enabled: true,
        panorama_url,
        api_key,
        device_group,
        verify_ssl,
        timeout_ms: 10000,
    };
    
    engine.init_palo_alto(pa_config).await
}

#[tauri::command]
pub async fn request_engine_analyze(
    state: State<'_, RequestEngineState>,
    file_path: String,
) -> Result<Vec<SheetAnalysis>, String> {
    let guard = state.0.lock().await;
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;
    engine.analyze_workbook(&file_path).await
}

#[tauri::command]
pub async fn request_engine_process(
    state: State<'_, RequestEngineState>,
    file_path: Option<String>,
    output_dir: Option<String>,
    ticket_number: Option<String>,
    request: Option<String>,
    connection_id: Option<String>,
) -> Result<ProcessingResult, String> {
    let _ = connection_id;
    let mut guard = state.0.lock().await;
    if guard.is_none() {
        *guard = Some(RequestEngine::new(RequestEngineConfig::default()));
    }
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;

    if let Some(fp) = file_path.as_deref().filter(|s| !s.trim().is_empty()) {
        let out = output_dir.unwrap_or_else(|| "./request_engine_output".to_string());
        let ticket = ticket_number.unwrap_or_default();
        return engine.process_workbook(fp, &out, &ticket).await;
    }

    let req_text = request.ok_or("Either file_path or request text is required")?;
    let tokens: Vec<String> = req_text
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .map(|s| s.trim_matches(|ch: char| ch == '(' || ch == ')' || ch == '\'' || ch == '"').to_string())
        .filter(|s| {
            !s.is_empty()
                && (s.contains('.')
                    && s.chars().any(|c| c.is_ascii_alphanumeric()))
        })
        .collect();

    let mut resolutions = Vec::new();
    let mut zones_identified: HashMap<String, usize> = HashMap::new();
    let mut resolution_sources: HashMap<String, usize> = HashMap::new();
    let mut ok_count = 0usize;
    let mut fail_count = 0usize;
    let mut unknown_zones = Vec::new();

    for token in &tokens {
        let res = engine.resolve_host(token).await;
        if let Some(zone) = &res.zone {
            *zones_identified.entry(zone.clone()).or_insert(0) += 1;
            ok_count += 1;
        } else {
            unknown_zones.push(token.clone());
            fail_count += 1;
        }
        *resolution_sources.entry(format!("{:?}", res.resolution_source)).or_insert(0) += 1;
        resolutions.push(res);
    }

    let total = tokens.len();
    let rate = if total > 0 {
        (ok_count as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    Ok(ProcessingResult {
        original_file: String::new(),
        output_file: String::new(),
        ticket_number: ticket_number.unwrap_or_default(),
        processed_at: chrono::Utc::now().to_rfc3339(),
        sheets_processed: vec![SheetProcessingResult {
            sheet_name: "text_request".to_string(),
            entries_processed: total,
            entries_resolved: ok_count,
            entries_failed: fail_count,
            hidden: false,
            resolutions,
        }],
        sheets_hidden: vec![],
        total_entries: total,
        successful_resolutions: ok_count,
        failed_resolutions: fail_count,
        warnings: if total == 0 {
            vec!["No hostnames or IP addresses detected in request text.".to_string()]
        } else {
            vec![]
        },
        summary: ProcessingSummary {
            zones_identified,
            resolution_rate: rate,
            unknown_zones,
            ip_mismatches: vec![],
            resolution_sources,
            palo_alto_lookups: 0,
            dns_lookups: total,
        },
    })
}

#[tauri::command]
pub async fn request_engine_resolve_host(
    state: State<'_, RequestEngineState>,
    value: String,
) -> Result<HostResolution, String> {
    let guard = state.0.lock().await;
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;
    Ok(engine.resolve_host(&value).await)
}

#[tauri::command]
pub async fn request_engine_update_zones(
    state: State<'_, RequestEngineState>,
    zones: Vec<ZoneMapping>,
) -> Result<String, String> {
    let guard = state.0.lock().await;
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;
    
    let mut config = engine.get_config().await;
    config.zone_mappings = zones;
    engine.update_config(config).await;
    
    Ok("Zone mappings updated".to_string())
}

#[tauri::command]
pub async fn request_engine_get_config(
    state: State<'_, RequestEngineState>,
) -> Result<RequestEngineConfig, String> {
    let guard = state.0.lock().await;
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;
    Ok(engine.get_config().await)
}

#[tauri::command]
pub async fn request_engine_palo_alto_status(
    state: State<'_, RequestEngineState>,
) -> Result<PaloAltoStatus, String> {
    let guard = state.0.lock().await;
    let engine = guard.as_ref().ok_or("Request Engine not initialized")?;
    Ok(engine.get_palo_alto_status().await)
}

#[tauri::command]
pub async fn request_engine_prefetch_palo_alto(
    state: State<'_, RequestEngineState>,
) -> Result<usize, String> {
    // Prefetching is now handled automatically via PA-CNTRL connection state
    // This command is kept for compatibility
    Ok(0)
}
