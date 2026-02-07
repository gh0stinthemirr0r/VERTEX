//! Panorama API Integration
//!
//! Provides commands to fetch managed firewalls from a Panorama instance.
//!
//! ## API Key Integration Notes (for PA-GEN bridge)
//!
//! The API key should be provided via the `set_panorama_config` command.
//! To integrate with PA-GEN:
//!
//! 1. Call `set_panorama_config` from the frontend with the API key retrieved from PA-GEN
//! 2. The API key is stored in memory (not persisted) for security
//! 3. Call `get_managed_firewalls` to fetch the list of managed devices
//!
//! Example frontend integration:
//! ```typescript
//! // After retrieving API key from PA-GEN
//! await invoke('set_panorama_config', {
//!     config: {
//!         host: 'panorama.example.com',
//!         api_key: apiKeyFromPaGen,
//!         verify_ssl: true
//!     }
//! });
//!
//! // Then fetch firewalls
//! const firewalls = await invoke('get_managed_firewalls');
//! ```

use lazy_static::lazy_static;
use parking_lot::RwLock;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// =============================================================================
// Lazy-compiled regex patterns for XML parsing
// =============================================================================

lazy_static! {
    static ref ERROR_MSG_REGEX: Regex = Regex::new(r"<msg>(.*?)</msg>").unwrap();
    static ref ENTRY_REGEX: Regex = Regex::new(r#"<entry\s+name="([^"]+)"[^>]*>([\s\S]*?)</entry>"#).unwrap();
    static ref HOSTNAME_REGEX: Regex = Regex::new(r"<hostname>([^<]*)</hostname>").unwrap();
    static ref IP_REGEX: Regex = Regex::new(r"<ip-address>([^<]*)</ip-address>").unwrap();
    static ref MODEL_REGEX: Regex = Regex::new(r"<model>([^<]*)</model>").unwrap();
    static ref SW_VERSION_REGEX: Regex = Regex::new(r"<sw-version>([^<]*)</sw-version>").unwrap();
    static ref CONNECTED_REGEX: Regex = Regex::new(r"<connected>([^<]*)</connected>").unwrap();
    static ref HA_STATE_REGEX: Regex = Regex::new(r"<ha>.*?<state>([^<]*)</state>.*?</ha>").unwrap();
    static ref DEVICE_GROUP_REGEX: Regex = Regex::new(r"<device-group>([^<]*)</device-group>").unwrap();
    static ref OPERATIONAL_MODE_REGEX: Regex = Regex::new(r"<operational-mode>([^<]*)</operational-mode>").unwrap();
    // Host validation: alphanumeric, hyphens, dots (FQDN or IP)
    static ref VALID_HOST_REGEX: Regex = Regex::new(r"^[a-zA-Z0-9]([a-zA-Z0-9\-\.]{0,253}[a-zA-Z0-9])?$").unwrap();
}

/// Panorama configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PanoramaConfig {
    /// Panorama hostname (e.g., "panorama.example.com")
    pub host: String,
    /// API key for authentication
    /// NOTE: This should come from PA-GEN - do not hardcode!
    pub api_key: String,
    /// Whether to verify SSL certificates
    #[serde(default = "default_verify_ssl")]
    pub verify_ssl: bool,
}

fn default_verify_ssl() -> bool {
    true
}

/// Managed firewall information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagedFirewall {
    /// Device serial number
    pub serial: String,
    /// Device hostname
    pub hostname: String,
    /// IP address
    pub ip_address: String,
    /// Device model (e.g., "PA-5220", "PA-850")
    pub model: String,
    /// Software version
    pub sw_version: String,
    /// Connection status
    pub connected: bool,
    /// Device state
    pub state: String,
    /// Device group (if any)
    pub device_group: Option<String>,
    /// HA status
    pub ha_state: Option<String>,
}

/// State for Panorama integration
#[derive(Debug, Default)]
pub struct PanoramaState {
    config: RwLock<Option<PanoramaConfig>>,
    cached_firewalls: RwLock<Vec<ManagedFirewall>>,
    last_fetch: RwLock<Option<std::time::Instant>>,
}

impl PanoramaState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get current config (for use by other modules like Zone Mapr)
    pub fn get_config(&self) -> Option<PanoramaConfig> {
        self.config.read().clone()
    }
}

/// Validate host format (FQDN or IP address)
fn is_valid_host(host: &str) -> bool {
    if host.is_empty() || host.len() > 255 {
        return false;
    }
    // Check against valid hostname pattern
    VALID_HOST_REGEX.is_match(host)
}

/// Set Panorama configuration
///
/// Call this with the API key from PA-GEN to enable Panorama integration.
#[tauri::command]
pub async fn set_panorama_config(
    config: PanoramaConfig,
    state: tauri::State<'_, Arc<PanoramaState>>,
) -> Result<(), String> {
    // Validate host
    let host = config.host.trim();
    if host.is_empty() {
        return Err("Panorama host is required".to_string());
    }
    if !is_valid_host(host) {
        return Err("Invalid Panorama host format. Must be a valid hostname or IP address.".to_string());
    }

    // Validate API key
    let api_key = config.api_key.trim();
    if api_key.is_empty() {
        return Err("API key is required".to_string());
    }
    if api_key.len() < 10 {
        return Err("API key appears too short".to_string());
    }
    if api_key.len() > 1024 {
        return Err("API key exceeds maximum length".to_string());
    }

    // Store with trimmed values
    let validated_config = PanoramaConfig {
        host: host.to_string(),
        api_key: api_key.to_string(),
        verify_ssl: config.verify_ssl,
    };

    tracing::info!("Panorama config set for host: {}", validated_config.host);
    *state.config.write() = Some(validated_config);

    // Clear cache when config changes
    state.cached_firewalls.write().clear();
    *state.last_fetch.write() = None;

    Ok(())
}

/// Get current Panorama configuration (without API key for security)
#[tauri::command]
pub async fn get_panorama_config(
    state: tauri::State<'_, Arc<PanoramaState>>,
) -> Result<Option<PanoramaConfigPublic>, String> {
    let config = state.config.read();
    Ok(config.as_ref().map(|c| PanoramaConfigPublic {
        host: c.host.clone(),
        verify_ssl: c.verify_ssl,
        is_configured: true,
    }))
}

/// Public panorama config (without API key)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanoramaConfigPublic {
    pub host: String,
    pub verify_ssl: bool,
    pub is_configured: bool,
}

/// Clear Panorama configuration
#[tauri::command]
pub async fn clear_panorama_config(
    state: tauri::State<'_, Arc<PanoramaState>>,
) -> Result<(), String> {
    *state.config.write() = None;
    state.cached_firewalls.write().clear();
    *state.last_fetch.write() = None;
    tracing::info!("Panorama config cleared");
    Ok(())
}

/// Fetch managed firewalls from Panorama
///
/// Returns a list of all firewalls managed by the configured Panorama instance.
/// Results are cached for 5 minutes to reduce API calls.
#[tauri::command]
pub async fn get_managed_firewalls(
    state: tauri::State<'_, Arc<PanoramaState>>,
    force_refresh: Option<bool>,
) -> Result<Vec<ManagedFirewall>, String> {
    let config = state.config.read().clone();
    let config = config.ok_or("Panorama not configured. Set API key from PA-GEN first.")?;

    // Check cache (5 minute TTL)
    let cache_ttl = std::time::Duration::from_secs(300);
    let should_refresh = force_refresh.unwrap_or(false) || {
        let last_fetch = state.last_fetch.read();
        match *last_fetch {
            Some(t) => t.elapsed() > cache_ttl,
            None => true,
        }
    };

    if !should_refresh {
        let cached = state.cached_firewalls.read().clone();
        if !cached.is_empty() {
            tracing::debug!("Returning cached firewall list ({} devices)", cached.len());
            return Ok(cached);
        }
    }

    // Fetch from Panorama API
    tracing::info!("Fetching managed firewalls from Panorama: {}", config.host);

    let firewalls = fetch_devices_from_panorama(&config).await?;

    // Update cache
    *state.cached_firewalls.write() = firewalls.clone();
    *state.last_fetch.write() = Some(std::time::Instant::now());

    tracing::info!("Fetched {} managed firewalls from Panorama", firewalls.len());
    Ok(firewalls)
}

/// Fetch devices from Panorama XML API
async fn fetch_devices_from_panorama(config: &PanoramaConfig) -> Result<Vec<ManagedFirewall>, String> {
    // URL-encode the API key to handle special characters safely
    let encoded_key = urlencoding::encode(&config.api_key);

    // Build the API URL
    // Panorama XML API: /api/?type=op&cmd=<show><devices><all/></devices></show>
    let url = format!(
        "https://{}/api/?type=op&cmd=<show><devices><all/></devices></show>&key={}",
        config.host,
        encoded_key
    );

    // Create HTTP client
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(!config.verify_ssl)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    // Make the request
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to connect to Panorama: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Panorama API error: HTTP {}", response.status()));
    }

    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read response: {}", e))?;

    // Parse XML response
    parse_devices_xml(&body)
}

/// Parse Panorama XML response for device list
fn parse_devices_xml(xml: &str) -> Result<Vec<ManagedFirewall>, String> {
    let mut firewalls = Vec::new();

    // Check for API error
    if xml.contains("<response status=\"error\">") {
        if let Some(caps) = ERROR_MSG_REGEX.captures(xml) {
            return Err(format!("Panorama API error: {}", &caps[1]));
        }
        return Err("Panorama API returned an error".to_string());
    }

    // Parse each <entry> in the devices result
    // Expected format:
    // <devices><entry name="serial">
    //   <hostname>...</hostname>
    //   <ip-address>...</ip-address>
    //   <model>...</model>
    //   <sw-version>...</sw-version>
    //   <connected>yes|no</connected>
    //   <deactivated>no</deactivated>
    //   <ha><state>...</state></ha>
    // </entry></devices>

    for caps in ENTRY_REGEX.captures_iter(xml) {
        let serial = caps[1].to_string();
        let entry_content = &caps[2];

        let hostname = HOSTNAME_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string())
            .unwrap_or_else(|| serial.clone());

        let ip_address = IP_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string())
            .unwrap_or_default();

        let model = MODEL_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string())
            .unwrap_or_default();

        let sw_version = SW_VERSION_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string())
            .unwrap_or_default();

        let connected = CONNECTED_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_lowercase() == "yes")
            .unwrap_or(false);

        let ha_state = HA_STATE_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string());

        let device_group = DEVICE_GROUP_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string());

        let state = OPERATIONAL_MODE_REGEX
            .captures(entry_content)
            .map(|c| c[1].to_string())
            .unwrap_or_else(|| if connected { "connected".to_string() } else { "disconnected".to_string() });

        firewalls.push(ManagedFirewall {
            serial,
            hostname,
            ip_address,
            model,
            sw_version,
            connected,
            state,
            device_group,
            ha_state,
        });
    }

    // Sort by hostname
    firewalls.sort_by(|a, b| a.hostname.to_lowercase().cmp(&b.hostname.to_lowercase()));

    Ok(firewalls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_devices_xml() {
        let xml = r#"
        <response status="success">
            <result>
                <devices>
                    <entry name="0123456789">
                        <hostname>fw-edge-01</hostname>
                        <ip-address>192.168.1.1</ip-address>
                        <model>PA-5220</model>
                        <sw-version>11.1.2</sw-version>
                        <connected>yes</connected>
                        <ha><state>active</state></ha>
                    </entry>
                    <entry name="9876543210">
                        <hostname>fw-core-01</hostname>
                        <ip-address>192.168.1.2</ip-address>
                        <model>PA-850</model>
                        <sw-version>11.0.3</sw-version>
                        <connected>no</connected>
                    </entry>
                </devices>
            </result>
        </response>
        "#;

        let firewalls = parse_devices_xml(xml).unwrap();
        assert_eq!(firewalls.len(), 2);
        assert_eq!(firewalls[0].hostname, "fw-core-01"); // Sorted alphabetically
        assert_eq!(firewalls[1].hostname, "fw-edge-01");
        assert!(firewalls[1].connected);
        assert!(!firewalls[0].connected);
    }
}
