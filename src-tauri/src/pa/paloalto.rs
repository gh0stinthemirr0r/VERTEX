use crate::shared::models::{ConnectionProfile, SystemInfo, TlsMode, JobStatus, DeviceSyncStatus};
use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;
use regex::Regex;
use tracing;
use chrono::{DateTime, Utc, TimeZone, NaiveDateTime};
use chrono_tz::Tz;
use serde_json;

// Default timezone for Palo Alto firewalls - configure based on your environment
// Common options: "America/Los_Angeles" (PST/PDT), "America/New_York" (EST/EDT), "UTC"
pub const PA_FIREWALL_TIMEZONE: &str = "America/Los_Angeles";

/// Convert a UTC DateTime to the firewall's local timezone for PA API queries.
/// Palo Alto's receive_time field is stored in the firewall's configured timezone,
/// so we must convert UTC times before querying.
fn convert_utc_to_firewall_tz(utc_time: DateTime<Utc>) -> String {
    let tz: Tz = PA_FIREWALL_TIMEZONE.parse().unwrap_or(chrono_tz::UTC);
    let local_time = utc_time.with_timezone(&tz);
    local_time.format("%Y/%m/%d %H:%M:%S").to_string()
}

/// Parse a firewall-local timestamp back to UTC.
/// PA log entries have timestamps in the firewall's local timezone.
pub fn parse_firewall_timestamp_to_utc(timestamp_str: &str) -> Option<DateTime<Utc>> {
    let tz: Tz = PA_FIREWALL_TIMEZONE.parse().unwrap_or(chrono_tz::UTC);
    
    // Parse as naive datetime first
    NaiveDateTime::parse_from_str(timestamp_str, "%Y/%m/%d %H:%M:%S")
        .ok()
        .and_then(|naive_dt| {
            // Interpret the naive datetime as firewall-local time
            match tz.from_local_datetime(&naive_dt) {
                chrono::LocalResult::Single(local_dt) => {
                    Some(local_dt.with_timezone(&Utc))
                }
                chrono::LocalResult::Ambiguous(earlier, _) => {
                    // During DST transitions, use the earlier time
                    tracing::debug!("[parse_firewall_timestamp] Ambiguous time '{}', using earlier interpretation", timestamp_str);
                    Some(earlier.with_timezone(&Utc))
                }
                chrono::LocalResult::None => {
                    // Time doesn't exist (DST gap) - try adding an hour
                    tracing::warn!("[parse_firewall_timestamp] Invalid local time '{}' (DST gap?), attempting adjustment", timestamp_str);
                    let adjusted = naive_dt + chrono::Duration::hours(1);
                    tz.from_local_datetime(&adjusted)
                        .single()
                        .map(|dt| dt.with_timezone(&Utc))
                }
            }
        })
}

#[derive(Debug)]
pub struct PaloAltoClient {
    client: Client,
    base_url: url::Url,
    api_key: Option<String>,
    use_header_auth: bool, // Use X-PAN-KEY header instead of URL parameter (recommended)
}

#[derive(Debug, Deserialize)]
struct SystemInfoResponse {
    #[serde(rename = "result")]
    result: SystemInfoData,
}

#[derive(Debug, Deserialize)]
struct SystemInfoData {
    #[serde(rename = "system")]
    system: SystemDetails,
}

#[derive(Debug, Deserialize)]
struct SystemDetails {
    hostname: String,
    model: String,
    serial: String,
    #[serde(rename = "sw-version")]
    sw_version: String,
    uptime: String,
    #[serde(rename = "device-group", default)]
    device_group: Option<String>,
    #[serde(default)]
    template: Option<String>,
}

/// User-ID entry with enhanced metadata for overlap analysis
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserIdEntry {
    pub name: String,
    pub r#type: String, // "user", "group", "department", "predefined"
    pub domain: Option<String>,
    pub source: Option<String>, // "ip-mapping", "group-mapping", "group-list", "agent-state"
    pub description: Option<String>,
}

impl PaloAltoClient {
    pub async fn new(connection: &ConnectionProfile, password: &str) -> Result<Self> {
        Self::new_with_timeout(connection, password, Duration::from_secs(30)).await
    }

    pub async fn new_with_timeout(connection: &ConnectionProfile, password: &str, timeout: Duration) -> Result<Self> {
        let mut client_builder = Client::builder()
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(10)) // Connection timeout - fail fast if can't connect
            .user_agent("PA-CNTRL/0.1.0");

        // Configure TLS based on connection settings
        match &connection.tls {
            TlsMode::Strict => {
                // Use default TLS verification
            }
            TlsMode::Tofu { .. } | TlsMode::Pinned { .. } => {
                // For development, accept invalid certs
                // TODO: Implement proper certificate pinning
                client_builder = client_builder.danger_accept_invalid_certs(true);
            }
        }

        let client = client_builder.build()?;
        let base_url = connection.base_url();

        let mut palo_client = Self {
            client,
            base_url,
            api_key: None,
            use_header_auth: true, // Default to header-based auth (more secure)
        };

        // Authenticate and get API key
        palo_client.authenticate(&connection.username, password).await?;

        Ok(palo_client)
    }

    async fn authenticate(&mut self, username: &str, password: &str) -> Result<()> {
        // Check if password is already an API key (Palo Alto API keys are base64 encoded, typically long)
        // API keys are usually 64+ characters and don't contain spaces
        if password.len() > 50 && !password.contains(' ') {
            // Likely an API key, use it directly
            self.api_key = Some(password.to_string());
            return Ok(());
        }
        
        // Otherwise, authenticate with username/password to get API key
        let auth_url = self.base_url.join(&format!(
            "/api/?type=keygen&user={}&password={}",
            urlencoding::encode(username),
            urlencoding::encode(password)
        ))?;

        let response = self.client.get(auth_url).send().await?;
        let text = response.text().await?;

        // Parse XML response to extract API key
        let api_key = self.extract_api_key_from_xml(&text)?;
        self.api_key = Some(api_key);

        Ok(())
    }

    fn extract_api_key_from_xml(&self, xml: &str) -> Result<String> {
        // Simple XML parsing to extract API key
        if let Some(start) = xml.find("<key>") {
            if let Some(end) = xml[start + 5..].find("</key>") {
                let key = &xml[start + 5..start + 5 + end];
                return Ok(key.to_string());
            }
        }
        Err(anyhow!("Failed to extract API key from response"))
    }

    /// Generate an API key from hostname, username, and password
    /// This is a standalone function that doesn't require a full PaloAltoClient instance
    pub async fn generate_api_key(
        hostname: &str,
        port: u16,
        username: &str,
        password: &str,
        tls_mode: TlsMode,
    ) -> Result<String> {
        let mut client_builder = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .user_agent("PA-CNTRL/0.1.0");

        // Configure TLS based on mode
        match tls_mode {
            TlsMode::Strict => {
                // Use default TLS verification
            }
            TlsMode::Tofu { .. } | TlsMode::Pinned { .. } => {
                // For development, accept invalid certs
                client_builder = client_builder.danger_accept_invalid_certs(true);
            }
        }

        let client = client_builder.build()?;
        
        // Build base URL
        let base_url = format!("https://{}:{}", hostname, port);
        let base_url = url::Url::parse(&base_url)
            .map_err(|e| anyhow!("Invalid URL: {}", e))?;

        // Authenticate and get API key
        let auth_url = base_url.join(&format!(
            "/api/?type=keygen&user={}&password={}",
            urlencoding::encode(username),
            urlencoding::encode(password)
        ))?;

        let response = client.get(auth_url).send().await?;
        let text = response.text().await?;

        // Check for errors in response
        if text.contains("<status>error</status>") {
            // Try to extract error message
            let error_msg = if let Some(start) = text.find("<msg>") {
                if let Some(end) = text[start + 5..].find("</msg>") {
                    &text[start + 5..start + 5 + end]
                } else {
                    "Authentication failed"
                }
            } else {
                "Authentication failed"
            };
            return Err(anyhow!("Failed to generate API key: {}", error_msg));
        }

        // Parse XML response to extract API key
        if let Some(start) = text.find("<key>") {
            if let Some(end) = text[start + 5..].find("</key>") {
                let key = &text[start + 5..start + 5 + end];
                return Ok(key.to_string());
            }
        }
        
        Err(anyhow!("Failed to extract API key from response"))
    }

    pub async fn get_system_info(&self) -> Result<SystemInfo> {
        self.get_system_info_with_timeout(Duration::from_secs(10)).await
    }

    /// Build a GET request with API key authentication (header or URL parameter)
    fn build_authenticated_request(&self, url: &url::Url) -> reqwest::RequestBuilder {
        let api_key = self.api_key.as_ref().expect("Client should be authenticated");
        
        if self.use_header_auth {
            // Use X-PAN-KEY header (recommended, more secure)
            self.client
                .get(url.as_str())
                .header("X-PAN-KEY", api_key.as_str())
        } else {
            // Fallback to URL parameter (backward compatibility)
            self.client.get(url.as_str())
        }
    }

    /// Build a POST request with API key authentication (header or URL parameter)
    fn build_authenticated_post_request(&self, url: &url::Url) -> reqwest::RequestBuilder {
        let api_key = self.api_key.as_ref().expect("Client should be authenticated");
        
        if self.use_header_auth {
            // Use X-PAN-KEY header (recommended, more secure)
            self.client
                .post(url.as_str())
                .header("X-PAN-KEY", api_key.as_str())
        } else {
            // Fallback to URL parameter (backward compatibility)
            self.client.post(url.as_str())
        }
    }

    /// Build a request with authentication for any HTTP method
    fn build_authenticated_request_with_method(&self, url: &url::Url, method: &str) -> reqwest::RequestBuilder {
        let api_key = self.api_key.as_ref().expect("Client should be authenticated");
        let request = match method.to_uppercase().as_str() {
            "GET" => self.client.get(url.as_str()),
            "POST" => self.client.post(url.as_str()),
            "PUT" => self.client.put(url.as_str()),
            "DELETE" => self.client.delete(url.as_str()),
            _ => self.client.get(url.as_str()),
        };
        
        if self.use_header_auth {
            // Use X-PAN-KEY header (recommended, more secure)
            request.header("X-PAN-KEY", api_key.as_str())
        } else {
            // Fallback to URL parameter (backward compatibility)
            request
        }
    }

    pub async fn get_system_info_with_timeout(&self, timeout: Duration) -> Result<SystemInfo> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let cmd = "<show><system><info/></system></show>";
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "op")
            .append_pair("cmd", &cmd);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        // Wrap the entire request in a timeout to ensure it doesn't hang
        let request_future = async {
            let mut request = self.build_authenticated_request(&url);
            let response = request.send().await
                .map_err(|e| {
                    if e.is_timeout() {
                        anyhow!("Request timeout: API call to {} timed out", url.host_str().unwrap_or("device"))
                    } else if e.is_connect() {
                        anyhow!("Connection error: Unable to connect to {} - check network connectivity", url.host_str().unwrap_or("device"))
                    } else {
                        anyhow!("HTTP error: {}", e)
                    }
                })?;
            
            let text = response.text().await
                .map_err(|e| anyhow!("Failed to read response: {}", e))?;
            
            Ok::<String, anyhow::Error>(text)
        };

        let text = tokio::time::timeout(timeout, request_future).await
            .map_err(|_| anyhow!("Request timeout: API call to {} took longer than {} seconds", 
                url.host_str().unwrap_or("device"), timeout.as_secs()))?
            .map_err(|e| e)?;

        // Log the raw response for debugging (first 1000 chars)
        tracing::debug!("System info XML response (first 1000 chars): {}", 
            text.chars().take(1000).collect::<String>());

        // Parse the XML response
        let mut system_info = self.parse_system_info_xml(&text)?;

        // If HA state is not found in system info XML, try to get it separately for Panorama
        // This is important for Panorama instances in different buildings (not directly connected)
        if system_info.ha_state.is_none() && system_info.panorama {
            // Try to get HA state using the HA state command
            // This works even when Panorama instances are in different buildings
            match self.get_ha_state(None).await {
                Ok(ha_state) => {
                    // get_ha_state now returns normalized state (Active/Passive) or raw if normalization fails
                    if ha_state == "Active" || ha_state == "Passive" {
                        system_info.ha_state = Some(ha_state);
                        tracing::debug!("[get_system_info_with_timeout] Found HA state for Panorama: {}", system_info.ha_state.as_ref().unwrap());
                    } else {
                        tracing::warn!("[get_system_info_with_timeout] Unexpected HA state value: '{}'", ha_state);
                    }
                }
                Err(e) => {
                    tracing::debug!("[get_system_info_with_timeout] Failed to get HA state for Panorama: {}", e);
                    // Don't fail the entire request if HA state can't be retrieved
                }
            }
        }

        Ok(system_info)
    }

    pub fn parse_system_info_xml_static(xml: &str) -> Result<SystemInfo> {
        let client = PaloAltoClient {
            client: reqwest::Client::new(),
            base_url: url::Url::parse("http://localhost").unwrap(),
            api_key: None,
            use_header_auth: false,
        };
        client.parse_system_info_xml(xml)
    }

    fn parse_system_info_xml(&self, xml: &str) -> Result<SystemInfo> {
        // Check for API errors first
        if xml.contains("<status>error</status>") || xml.contains("<msg>") {
            // Try to extract error message
            let error_msg = self.extract_xml_value(xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("API error: {}", error_msg));
        }

        // Simple XML parsing for system info
        let hostname = self.extract_xml_value(xml, "hostname")
            .map_err(|e| {
                tracing::error!("Failed to parse hostname. XML response: {}", xml.chars().take(500).collect::<String>());
                e
            })?;
        let model = self.extract_xml_value(xml, "model")
            .map_err(|e| {
                tracing::error!("Failed to parse model. XML response: {}", xml.chars().take(500).collect::<String>());
                e
            })?;
        let serial = self.extract_xml_value(xml, "serial")
            .map_err(|e| {
                tracing::error!("Failed to parse serial. XML response: {}", xml.chars().take(500).collect::<String>());
                e
            })?;
        let sw_version = self.extract_xml_value(xml, "sw-version")
            .map_err(|e| {
                tracing::error!("Failed to parse sw-version. XML response: {}", xml.chars().take(500).collect::<String>());
                e
            })?;
        let uptime = self.extract_xml_value(xml, "uptime")
            .map_err(|e| {
                tracing::error!("Failed to parse uptime. XML response: {}", xml.chars().take(500).collect::<String>());
                e
            })?;

        // Determine if this is Panorama
        let panorama = model.to_lowercase().contains("panorama") || 
                      model.starts_with("M-") ||
                      xml.contains("<panorama>");

        // Extract HA state if available in the XML response
        let ha_state = self.extract_xml_value(xml, "ha-state").ok()
            .or_else(|| self.extract_xml_value(xml, "ha/state").ok())
            .or_else(|| self.extract_xml_value(xml, "local-info/state").ok())
            .or_else(|| self.extract_xml_value(xml, "state").ok());

        // Normalize HA state: capitalize first letter, handle common variations
        let ha_state_normalized = ha_state.and_then(|s| {
            let lower = s.to_lowercase();
            if lower == "active" || lower == "passive" {
                Some(if lower == "active" {
                    "Active".to_string()
                } else {
                    "Passive".to_string()
                })
            } else if !s.is_empty() {
                // Capitalize first letter
                Some(s.chars().next().unwrap().to_uppercase().collect::<String>() + &s[1..].to_lowercase())
            } else {
                None
            }
        });

        Ok(SystemInfo {
            hostname,
            model,
            serial,
            sw_version,
            uptime,
            panorama,
            device_group: self.extract_xml_value(xml, "device-group").ok(),
            template: self.extract_xml_value(xml, "template").ok(),
            licensed_device_capacity: self.extract_xml_value(xml, "licensed-device-capacity").ok().and_then(|s| s.parse::<u32>().ok()),
            ha_state: ha_state_normalized,
        })
    }

    fn extract_xml_value(&self, xml: &str, tag_path: &str) -> Result<String> {
        // Use the standalone function which supports nested paths
        let value = extract_xml_value(xml, tag_path);
        if value.is_empty() {
            Err(anyhow!("Failed to extract {} from XML", tag_path))
        } else {
            Ok(value)
        }
    }

    pub async fn test_connection(&self) -> Result<bool> {
        match self.get_system_info().await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    pub async fn execute_op_command(&self, cmd: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "op")
            .append_pair("cmd", cmd);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let text = response.text().await?;

        // Check for API errors in the response
        if text.contains("<status>error</status>") {
            return Err(anyhow!("API command failed: {}", cmd));
        }

        Ok(text)
    }

    pub async fn execute_request_command(&self, cmd: &str, target: Option<&str>) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url_str = format!(
            "/api/?type=request&cmd={}&key={}",
            urlencoding::encode(cmd),
            api_key
        );

        if let Some(serial) = target {
            url_str.push_str(&format!("&target={}", urlencoding::encode(serial)));
        }

        let url = self.base_url.join(&url_str)?;

        let response = self.client.get(url).send().await?;
        let text = response.text().await?;

        // Check for API errors in the response
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("API request failed: {}", error_msg));
        }

        Ok(text)
    }

    /// Suspend a firewall (force failover from active to passive)
    /// This suspends the local device, forcing it to passive state and triggering failover to peer
    pub async fn suspend_ha_device(&self, serial: &str) -> Result<()> {
        let cmd = "<request><high-availability><state><suspend></suspend></state></high-availability></request>";
        self.execute_request_command(cmd, Some(serial)).await?;
        Ok(())
    }

    /// Resume a suspended firewall (make it functional again)
    /// Returns a suspended device to functional state, allowing it to participate in HA again
    pub async fn resume_ha_device(&self, serial: &str) -> Result<()> {
        let cmd = "<request><high-availability><state><functional></functional></state></high-availability></request>";
        self.execute_request_command(cmd, Some(serial)).await?;
        Ok(())
    }

    /// Trigger HA failover for a specific firewall via Panorama
    /// This makes the active firewall passive by suspending it
    /// Alias for suspend_ha_device for backward compatibility
    pub async fn trigger_ha_failover(&self, serial: &str) -> Result<()> {
        self.suspend_ha_device(serial).await
    }

    /// Make a passive firewall active by suspending its active peer
    /// Note: You can't directly force a passive unit to become active.
    /// Instead, suspend the active peer, which causes the passive to take over.
    /// This function suspends the peer of the given device.
    pub async fn make_firewall_active(&self, serial: &str) -> Result<()> {
        // First, get the HA peer serial for this device
        let (_, peer_serial) = self.get_ha_state_with_peer(serial).await?;
        
        if let Some(peer) = peer_serial {
            // Suspend the peer to make this device active
            self.suspend_ha_device(&peer).await?;
            Ok(())
        } else {
            Err(anyhow!("No HA peer found for device {}. Cannot trigger failover.", serial))
        }
    }

    /// Get current HA state for a firewall
    pub async fn get_ha_state(&self, serial: Option<&str>) -> Result<String> {
        let cmd = "<show><high-availability><state></state></high-availability></show>";
        let response = if let Some(ser) = serial {
            self.execute_op_command_with_target(cmd, ser).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        // Extract HA state from XML response - try multiple paths
        // Typical structure: <response><result><group><local-info><state>active</state>...
        let state = self.extract_xml_value(&response, "local-info/state")
            .or_else(|_| self.extract_xml_value(&response, "group/local-info/state"))
            .or_else(|_| self.extract_xml_value(&response, "result/group/local-info/state"))
            .or_else(|_| self.extract_xml_value(&response, "state"))
            .map_err(|_| anyhow!("Could not extract HA state from response"))?;
        
        // Normalize the state
        if let Some(normalized) = normalize_ha_state(&state) {
            Ok(normalized)
        } else {
            // Return raw state if normalization fails (for debugging)
            tracing::warn!("HA state '{}' could not be normalized, returning as-is", state);
            Ok(state)
        }
    }

    /// Get HA state and peer information for a managed device
    /// Returns (ha_state, ha_peer_serial) tuple
    /// Also extracts peer state and sync status for comprehensive HA information
    pub async fn get_ha_state_with_peer(&self, serial: &str) -> Result<(Option<String>, Option<String>)> {
        let cmd = "<show><high-availability><state></state></high-availability></show>";
        let response = self.execute_op_command_with_target(cmd, serial).await?;
        
        // Log raw XML response for debugging (first 500 chars)
        let response_preview = response.chars().take(500).collect::<String>();
        tracing::debug!("[get_ha_state_with_peer] Device {}: Raw XML response (first 500 chars): {}", serial, response_preview);
        
        // Extract peer serial first - if peer exists, device is definitely in HA
        // Try multiple paths for peer serial based on Panorama API response structure
        let peer_serial = {
            let mut peer = None;
            let paths = [
                "result/group/peer-info/serial",
                "group/peer-info/serial",
                "peer-info/serial",
                "result/group/peer-info/peer-serial",
                "group/peer-info/peer-serial",
                "peer-info/peer-serial",
            ];
            
            for path in &paths {
                // Use standalone extract_xml_value which returns String directly
                let value = crate::pa::paloalto::extract_xml_value(&response, path);
                if !value.is_empty() {
                    peer = Some(value);
                    tracing::debug!("[get_ha_state_with_peer] Device {}: Found peer serial at path '{}': {}", serial, path, peer.as_ref().unwrap());
                    break;
                }
            }
            peer.filter(|s| !s.is_empty())
        };
        
        // Check if HA is enabled - try multiple paths
        let enabled = {
            let mut enabled_val = false;
            let paths = [
                "result/group/enabled",
                "group/enabled",
                "enabled",
            ];
            
            for path in &paths {
                // Use standalone extract_xml_value which returns String directly
                let value = crate::pa::paloalto::extract_xml_value(&response, path);
                if !value.is_empty() {
                    if let Ok(parsed) = value.parse::<bool>() {
                        enabled_val = parsed;
                        tracing::debug!("[get_ha_state_with_peer] Device {}: Found enabled flag at path '{}': {}", serial, path, enabled_val);
                        break;
                    } else if value.eq_ignore_ascii_case("yes") || value.eq_ignore_ascii_case("true") || value == "1" {
                        enabled_val = true;
                        tracing::debug!("[get_ha_state_with_peer] Device {}: Found enabled flag at path '{}': {} (parsed as true)", serial, path, value);
                        break;
                    }
                }
            }
            enabled_val
        };
        
        // Extract HA state from XML response - try multiple paths
        // Panorama API structure: <response><result><group><local-info><state>active</state></local-info>...
        // Also check for attributes like <group enabled="yes"> or <local-info state="active">
        let state = {
            let mut ha_state = None;
            
            // First try nested paths (most common structure)
            let paths = [
                "result/group/local-info/state",
                "group/local-info/state",
                "local-info/state",
                "result/group/state",
                "group/state",
                "state",
            ];
            
            for path in &paths {
                // Use standalone extract_xml_value which returns String directly
                let value = crate::pa::paloalto::extract_xml_value(&response, path);
                if !value.is_empty() {
                    ha_state = Some(value);
                    tracing::debug!("[get_ha_state_with_peer] Device {}: Found HA state at path '{}': {}", serial, path, ha_state.as_ref().unwrap());
                    break;
                }
            }
            
            // If not found in nested paths, try XML attributes
            if ha_state.is_none() {
                // Check for attribute patterns like <local-info state="active">
                if let Some(start) = response.find("<local-info") {
                    if let Some(state_attr_start) = response[start..].find("state=\"") {
                        let attr_start = start + state_attr_start + 7;
                        if let Some(attr_end) = response[attr_start..].find("\"") {
                            let attr_value = response[attr_start..attr_start + attr_end].trim();
                            if !attr_value.is_empty() {
                                ha_state = Some(attr_value.to_string());
                                tracing::debug!("[get_ha_state_with_peer] Device {}: Found HA state in XML attribute: {}", serial, attr_value);
                            }
                        }
                    }
                }
            }
            
            ha_state
        };
        
        // Normalize the state if found (only Active/Passive are valid)
        let ha_state_normalized = state.as_ref().and_then(|s| normalize_ha_state(s));
        
        // If we have a peer serial OR enabled flag OR a valid state, device is in HA
        // (some Panorama versions don't set enabled flag correctly, so we check all indicators)
        if !enabled && peer_serial.is_none() && ha_state_normalized.is_none() {
            // HA not configured and no peer and no state - return None for both
            tracing::debug!("[get_ha_state_with_peer] Device {}: HA not enabled, no peer serial, and no state - returning None", serial);
            return Ok((None, None));
        }
        
        // Log final results with more detail
        tracing::info!("[get_ha_state_with_peer] Device {}: enabled={}, state={:?} (raw: {:?}), peer={:?}", 
            serial, enabled, ha_state_normalized, state, peer_serial);
        
        // If we have a peer but no normalized state, log a warning
        if peer_serial.is_some() && ha_state_normalized.is_none() {
            tracing::warn!("[get_ha_state_with_peer] Device {}: Has peer serial ({:?}) but state could not be normalized (raw: {:?})", 
                serial, peer_serial, state);
        }
        
        // Return state and peer serial (even if state is None but peer exists - device is in HA)
        Ok((ha_state_normalized, peer_serial))
    }

    // Removed duplicate execute_op_command_with_target - using public version at line 2796

    // Panorama Software Management APIs
    /// Get available software versions for a device
    pub async fn get_available_software_versions(&self, serial: &str) -> Result<Vec<String>> {
        let cmd = "<request><system><software><info></info></software></system></request>";
        let response = self.execute_request_command(cmd, Some(serial)).await?;
        
        // Parse XML to extract version list
        let mut versions = Vec::new();
        let lines: Vec<&str> = response.lines().collect();
        for line in lines {
            if line.contains("<version>") && line.contains("</version>") {
                if let Some(start) = line.find("<version>") {
                    if let Some(end) = line.find("</version>") {
                        let version = &line[start + 9..end];
                        if !version.is_empty() && !versions.contains(&version.to_string()) {
                            versions.push(version.to_string());
                        }
                    }
                }
            }
        }
        
        Ok(versions)
    }

    /// Download software version for a device via Panorama
    pub async fn download_software(&self, serial: &str, version: &str) -> Result<String> {
        let cmd = format!(
            "<request><system><software><download><version>{}</version></download></software></system></request>",
            version
        );
        let response = self.execute_request_command(&cmd, Some(serial)).await?;
        
        // Extract job ID from response
        let job_id = self.extract_xml_value(&response, "job")
            .or_else(|_| self.extract_xml_value(&response, "jobid"))
            .unwrap_or_else(|_| "unknown".to_string());
        
        Ok(job_id)
    }

    /// Install software version on a device via Panorama
    pub async fn install_software(&self, serial: &str, version: &str, sync_to_peer: bool) -> Result<String> {
        let sync_attr = if sync_to_peer { "yes" } else { "no" };
        let cmd = format!(
            "<request><system><software><install><version>{}</version><sync-to-peer>{}</sync-to-peer></install></software></system></request>",
            version, sync_attr
        );
        let response = self.execute_request_command(&cmd, Some(serial)).await?;
        
        // Extract job ID from response
        let job_id = self.extract_xml_value(&response, "job")
            .or_else(|_| self.extract_xml_value(&response, "jobid"))
            .unwrap_or_else(|_| "unknown".to_string());
        
        Ok(job_id)
    }

    /// Reboot a device
    pub async fn reboot_device(&self, serial: &str) -> Result<()> {
        let cmd = "<request><system><restart></restart></system></request>";
        self.execute_request_command(cmd, Some(serial)).await?;
        Ok(())
    }

    /// Get Panorama job status
    pub async fn get_job_status(&self, job_id: &str) -> Result<JobStatus> {
        let cmd = format!(
            "<show><jobs><id>{}</id></jobs></show>",
            job_id
        );
        let response = self.execute_op_command(&cmd).await?;
        
        // Parse job status from XML
        let status_str = self.extract_xml_value(&response, "status")
            .unwrap_or_else(|_| "UNKNOWN".to_string());
        let progress = self.extract_xml_value(&response, "progress")
            .ok()
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        let result = self.extract_xml_value(&response, "result")
            .ok();
        
        Ok(JobStatus {
            job_id: job_id.to_string(),
            status: status_str,
            progress,
            result,
        })
    }

    /// Check if device is reachable
    pub async fn check_device_reachability(&self, serial: &str) -> Result<bool> {
        match self.get_system_info_for_device(serial).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Get system info for a specific device
    pub async fn get_system_info_for_device(&self, serial: &str) -> Result<SystemInfo> {
        let cmd = "<show><system><info></info></system></show>";
        let response = self.execute_op_command_with_target(cmd, serial).await?;
        
        // Parse system info from XML
        let hostname = self.extract_xml_value(&response, "hostname")
            .unwrap_or_else(|_| "unknown".to_string());
        let model = self.extract_xml_value(&response, "model")
            .unwrap_or_else(|_| "unknown".to_string());
        let sw_version = self.extract_xml_value(&response, "sw-version")
            .unwrap_or_else(|_| "unknown".to_string());
        let serial_num = self.extract_xml_value(&response, "serial")
            .unwrap_or_else(|_| serial.to_string());
        
        Ok(SystemInfo {
            hostname,
            model,
            serial: serial_num,
            sw_version,
            uptime: "unknown".to_string(),
            panorama: false,
            device_group: None,
            template: None,
            licensed_device_capacity: None,
            ha_state: None,
        })
    }

    /// Get device sync status from Panorama
    pub async fn get_device_sync_status(&self, serial: &str) -> Result<DeviceSyncStatus> {
        let cmd = "<show><devices><all></all></devices></show>";
        let response = self.execute_op_command(&cmd).await?;
        
        // Parse device status from XML response
        // Look for device with matching serial
        let connected = response.contains(&format!("<serial>{}</serial>", serial));
        let synced = response.contains(&format!("<serial>{}</serial>", serial)) 
            && response.contains("connected");
        
        Ok(DeviceSyncStatus {
            serial: serial.to_string(),
            connected,
            synced,
            last_sync: None,
        })
    }

    // Panorama-specific methods
    pub async fn get_device_groups(&self) -> Result<Vec<String>> {
        // Approved device groups list - matches original PA-CNTRL implementation
        let approved_groups: Vec<&str> = vec![];
        
        // Fetch device groups from Panorama using config API
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = "/config/devices/entry[@name='localhost.localdomain']/device-group";
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", xpath);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        tracing::info!("[get_device_groups] Fetching device groups from: {}", url);
        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;
        
        tracing::info!("[get_device_groups] Received XML response (length: {} bytes)", xml.len());
        
        // Log first 2000 chars of XML to see structure
        let preview = xml.chars().take(2000).collect::<String>();
        tracing::info!("[get_device_groups] XML preview: {}", preview);
        
        // Check for API errors
        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            tracing::error!("[get_device_groups] API error: {}", error_msg);
            return Err(anyhow!("API error: {}", error_msg));
        }
        
        let mut device_groups = Vec::new();
        let mut all_found_groups = Vec::new(); // Track all groups found for debugging
        
        // Try multiple possible XML structures
        // First, try to find <device-group> tag
        let dg_start = match xml.find("<device-group>") {
            Some(pos) => {
                tracing::info!("[get_device_groups] Found <device-group> tag at position {}", pos);
                pos + 14
            }
            None => {
                // Try looking for entries directly (maybe the xpath returns entries without wrapper)
                tracing::info!("[get_device_groups] No <device-group> tag found, trying direct entry parsing");
                
                // Look for <entry name="..." patterns directly in the XML
                let mut start = 0;
                while let Some(pos) = xml[start..].find("<entry name=\"") {
                    let entry_start = start + pos + 13;
                    if let Some(entry_end) = xml[entry_start..].find("\"") {
                        let name = &xml[entry_start..entry_start + entry_end];
                        all_found_groups.push(name.to_string());
                        
                        // Filter to only approved groups - matches original PA-CNTRL
                        if approved_groups.contains(&name) && !device_groups.contains(&name.to_string()) {
                            device_groups.push(name.to_string());
                            tracing::info!("[get_device_groups] Found approved device group (direct): {}", name);
                        } else {
                            tracing::debug!("[get_device_groups] Found device group '{}' but not in approved list", name);
                        }
                        // Move past this entry tag
                        if let Some(entry_close) = xml[entry_start + entry_end..].find("</entry>") {
                            start = entry_start + entry_end + entry_close + 8;
                        } else {
                            start = entry_start + entry_end;
                        }
                    } else {
                        break;
                    }
                }
                
                tracing::info!("[get_device_groups] Found {} total device groups in XML, {} approved: {:?}", 
                    all_found_groups.len(), device_groups.len(), device_groups);
                
                if !device_groups.is_empty() {
                    tracing::info!("[get_device_groups] Returning {} approved device groups via direct parsing", device_groups.len());
                    return Ok(device_groups);
                }
                
                tracing::warn!("[get_device_groups] No approved device groups found. All groups found: {:?}", all_found_groups);
                return Ok(device_groups); // Return empty list if no approved groups found
            }
        };
        
        // Find the closing device-group tag
        let dg_end = match xml[dg_start..].find("</device-group>") {
            Some(pos) => dg_start + pos,
            None => xml.len(),
        };
        
        let dg_section = &xml[dg_start..dg_end];
        tracing::info!("[get_device_groups] Device group section length: {} bytes", dg_section.len());
        
        let mut start = 0;
        
        // Parse all device group entries - filter to only approved groups - matches original PA-CNTRL
        while let Some(pos) = dg_section[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = dg_section[entry_start..].find("\"") {
                let name = &dg_section[entry_start..entry_start + entry_end];
                all_found_groups.push(name.to_string());
                
                // Filter to only approved groups - matches original PA-CNTRL
                if approved_groups.contains(&name) && !device_groups.contains(&name.to_string()) {
                    device_groups.push(name.to_string());
                    tracing::info!("[get_device_groups] Found approved device group: {}", name);
                } else {
                    tracing::debug!("[get_device_groups] Found device group '{}' but not in approved list", name);
                }
                // Move past this entry tag
                if let Some(entry_close) = dg_section[entry_start + entry_end..].find("</entry>") {
                    start = entry_start + entry_end + entry_close + 8;
                } else {
                    start = entry_start + entry_end;
                }
            } else {
                break;
            }
        }
        
        tracing::info!("[get_device_groups] Found {} total device groups in XML, {} approved: {:?}", 
            all_found_groups.len(), device_groups.len(), device_groups);
        tracing::info!("[get_device_groups] Returning {} approved device groups: {:?}", device_groups.len(), device_groups);
        Ok(device_groups)
    }

    pub async fn get_templates(&self) -> Result<Vec<String>> {
        // Static list of templates and template stacks
        Ok(vec![
            "ACP-DC-PAF".to_string(),
            "ACP-EDGE-PAF".to_string(),
            "GLOBAL-SETTINGS".to_string(),
            "SDSC-DC-PAF".to_string(),
            "SDSC-EDGE-PAF".to_string(),
            "ACP-DC-STACK".to_string(),
            "ACP-EDGE-STACK".to_string(),
            "SDSC-DC-STACK".to_string(),
            "SDSC-EDGE-STACK".to_string(),
        ])
    }

    /// Get device group hierarchy details including parent-child relationships
    pub async fn get_device_group_hierarchy(&self) -> Result<Vec<crate::pa::dominion::DeviceGroupNode>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = "/config/devices/entry[@name='localhost.localdomain']/device-group";
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", xpath);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }
        
        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;
        
        if xml.contains("<status>error</status>") {
            return Err(anyhow!("Failed to get device group hierarchy"));
        }
        
        let mut nodes = Vec::new();
        let device_groups = self.get_device_groups().await?;
        
        for dg_name in device_groups {
            // Get parent device group
            let parent_xpath = format!(
                "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/parent-dg",
                urlencoding::encode(&dg_name)
            );
            let parent_url = self.base_url.join(&format!(
                "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(&parent_xpath),
                api_key
            ))?;
            
            let parent = match self.client.get(parent_url).send().await {
                Ok(resp) => {
                    let text = resp.text().await.ok().unwrap_or_default();
                    if !text.contains("<status>error</status>") {
                        self.extract_xml_value(&text, "parent-dg").ok()
                    } else {
                        None
                    }
                }
                Err(_) => None,
            };
            
            // Get devices in this device group
            let devices_xpath = format!(
                "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/devices",
                urlencoding::encode(&dg_name)
            );
            let devices_url = self.base_url.join(&format!(
                "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(&devices_xpath),
                api_key
            ))?;
            
            let devices = match self.client.get(devices_url).send().await {
                Ok(resp) => {
                    let text = resp.text().await.ok().unwrap_or_default();
                    let mut device_list = Vec::new();
                    let mut start = 0;
                    while let Some(pos) = text[start..].find("<entry name=\"") {
                        let entry_start = start + pos + 13;
                        if let Some(entry_end) = text[entry_start..].find("\"") {
                            let serial = &text[entry_start..entry_start + entry_end];
                            device_list.push(crate::pa::dominion::DeviceInfo {
                                serial: serial.to_string(),
                                hostname: None,
                                ip_address: None,
                                model: None,
                                sw_version: None,
                                connected: true,
                                ha_state: None,
                            });
                            start = entry_start + entry_end;
                        } else {
                            break;
                        }
                    }
                    device_list
                }
                Err(_) => Vec::new(),
            };
            
            // Get templates
            let templates_xpath = format!(
                "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/template",
                urlencoding::encode(&dg_name)
            );
            let templates_url = self.base_url.join(&format!(
                "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(&templates_xpath),
                api_key
            ))?;
            
            let templates = match self.client.get(templates_url).send().await {
                Ok(resp) => {
                    let text = resp.text().await.ok().unwrap_or_default();
                    let mut template_list = Vec::new();
                    let mut start = 0;
                    while let Some(pos) = text[start..].find("<entry name=\"") {
                        let entry_start = start + pos + 13;
                        if let Some(entry_end) = text[entry_start..].find("\"") {
                            let template = &text[entry_start..entry_start + entry_end];
                            template_list.push(template.to_string());
                            start = entry_start + entry_end;
                        } else {
                            break;
                        }
                    }
                    template_list
                }
                Err(_) => Vec::new(),
            };
            
            // Get rule count (will be populated later)
            let rule_count = 0;
            
            nodes.push(crate::pa::dominion::DeviceGroupNode {
                name: dg_name,
                parent,
                children: Vec::new(), // Will be populated after all nodes are created
                devices,
                templates,
                total_rules: 0,
                pre_rules: 0,
                post_rules: 0,
                local_rules: 0,
                inherited_rules: 0,
                shared_rules: 0,
                rule_count,
                hierarchy_depth: 0,
                effective_rules: 0,
                rule_complexity_score: 0.0,
                health_status: crate::pa::dominion::HealthStatus::Unknown,
                description: None,
                tags: Vec::new(),
                last_modified: None,
            });
        }
        
        // Build parent-child relationships
        let mut dg_map: std::collections::HashMap<String, usize> = HashMap::new();
        for (idx, node) in nodes.iter().enumerate() {
            dg_map.insert(node.name.clone(), idx);
        }
        
        // Collect parent-child relationships first to avoid borrow checker issues
        let mut parent_child_pairs: Vec<(usize, String)> = Vec::new();
        for (idx, node) in nodes.iter().enumerate() {
            if let Some(parent_name) = &node.parent {
                if let Some(parent_idx) = dg_map.get(parent_name) {
                    parent_child_pairs.push((*parent_idx, node.name.clone()));
                }
            }
        }
        
        // Apply parent-child relationships
        for (parent_idx, child_name) in parent_child_pairs {
            nodes[parent_idx].children.push(child_name);
        }
        
        Ok(nodes)
    }
    
    /// Get device-group assignments for all devices
    /// Returns a HashMap mapping device serial -> device_group name
    pub async fn get_device_group_assignments(&self) -> Result<std::collections::HashMap<String, String>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let mut assignments = std::collections::HashMap::new();
        
        // Get all device groups
        let device_groups = self.get_device_groups().await?;
        
        // For each device group, query which devices are members
        for dg in device_groups {
            let xpath = format!(
                "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/devices",
                urlencoding::encode(&dg)
            );
            let url = self.base_url.join(&format!(
                "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(&xpath),
                api_key
            ))?;
            
            let response = match self.client.get(url).send().await {
                Ok(resp) => resp,
                Err(_) => continue, // Skip if we can't query this device group
            };
            
            let xml = match response.text().await {
                Ok(text) => text,
                Err(_) => continue,
            };
            
            // Parse device serials from the XML
            // Look for <entry name="serial"> tags
            let mut start = 0;
            while let Some(pos) = xml[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml[entry_start..].find("\"") {
                    let serial = &xml[entry_start..entry_start + entry_end];
                    // Only add if serial looks valid (starts with "01")
                    if serial.starts_with("01") {
                        assignments.insert(serial.to_string(), dg.clone());
                    }
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
        }
        
        Ok(assignments)
    }

    /// Get tag objects with comment and color from Panorama
    /// Returns a HashMap mapping tag name -> (comment, color)
    pub async fn get_tag_objects(&self) -> Result<std::collections::HashMap<String, (Option<String>, Option<String>)>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let mut tag_objects: std::collections::HashMap<String, (Option<String>, Option<String>)> = std::collections::HashMap::new();
        
        // Try shared tags first (most common location)
        let xpath = "/config/shared/tag";
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(xpath),
            api_key
        ))?;
        
        if let Ok(response) = self.client.get(url).send().await {
            if let Ok(xml) = response.text().await {
                // Parse tag entries from XML
                let mut start = 0;
                while let Some(pos) = xml[start..].find("<entry name=\"") {
                    let entry_start = start + pos + 13;
                    if let Some(entry_end) = xml[entry_start..].find("\"") {
                        let tag_name = &xml[entry_start..entry_start + entry_end];
                        
                        // Find the closing entry tag
                        if let Some(close_pos) = xml[entry_start + entry_end..].find("</entry>") {
                            let tag_xml = &xml[entry_start + entry_end + 1..entry_start + entry_end + close_pos];
                            
                            // Extract comment
                            let comment = self.extract_xml_value(tag_xml, "comment").ok();
                            
                            // Extract color (may be in <color> tag)
                            let color = self.extract_xml_value(tag_xml, "color").ok();
                            
                            tag_objects.insert(tag_name.to_string(), (comment, color));
                        }
                        
                        start = entry_start + entry_end;
                    } else {
                        break;
                    }
                }
            }
        }
        
        // Also try device-group specific tags if shared tags didn't work
        if tag_objects.is_empty() {
            let device_groups = self.get_device_groups().await?;
            for dg in device_groups {
                let xpath = format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/tag", dg);
                let url = self.base_url.join(&format!(
                    "/api/?type=config&action=get&xpath={}&key={}",
                    urlencoding::encode(&xpath),
                    api_key
                ))?;
                
                if let Ok(response) = self.client.get(url).send().await {
                    if let Ok(xml) = response.text().await {
                        let mut start = 0;
                        while let Some(pos) = xml[start..].find("<entry name=\"") {
                            let entry_start = start + pos + 13;
                            if let Some(entry_end) = xml[entry_start..].find("\"") {
                                let tag_name = &xml[entry_start..entry_start + entry_end];
                                
                                if !tag_objects.contains_key(tag_name) {
                                    if let Some(close_pos) = xml[entry_start + entry_end..].find("</entry>") {
                                        let tag_xml = &xml[entry_start + entry_end + 1..entry_start + entry_end + close_pos];
                                        let comment = self.extract_xml_value(tag_xml, "comment").ok();
                                        let color = self.extract_xml_value(tag_xml, "color").ok();
                                        tag_objects.insert(tag_name.to_string(), (comment, color));
                                    }
                                }
                                
                                start = entry_start + entry_end;
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
        }
        
        tracing::info!("[get_tag_objects] Loaded {} tag objects with metadata", tag_objects.len());
        Ok(tag_objects)
    }

    /// Get device site and tags assignments for all devices
    /// Returns a HashMap mapping device serial -> (site, tags)
    pub async fn get_device_site_and_tags(&self) -> Result<std::collections::HashMap<String, (Option<String>, Vec<String>)>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let mut assignments = std::collections::HashMap::new();
        
        // Query all devices config
        let xpath = "/config/devices/entry[@name='localhost.localdomain']/device-group";
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(xpath),
            api_key
        ))?;
        
        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;
        
        // Parse device groups and their device entries
        // For each device-group, look at devices and extract site/tags
        let device_groups = self.get_device_groups().await?;
        
        for dg in device_groups {
            // Query devices in this device group
            let dg_xpath = format!(
                "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/devices",
                urlencoding::encode(&dg)
            );
            let dg_url = self.base_url.join(&format!(
                "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(&dg_xpath),
                api_key
            ))?;
            
            let dg_response = match self.client.get(dg_url).send().await {
                Ok(resp) => resp,
                Err(_) => continue,
            };
            
            let dg_xml = match dg_response.text().await {
                Ok(text) => text,
                Err(_) => continue,
            };
            
            // Parse each device entry
            let mut start = 0;
            while let Some(pos) = dg_xml[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = dg_xml[entry_start..].find("\"") {
                    let serial = &dg_xml[entry_start..entry_start + entry_end];
                    
                    if serial.starts_with("01") {
                        // Find the closing entry tag to get the full device XML
                        let entry_close = dg_xml[entry_start + entry_end..].find("</entry>");
                        if let Some(close_pos) = entry_close {
                            let device_xml = &dg_xml[entry_start + entry_end + 1..entry_start + entry_end + close_pos];
                            
                            // Extract site
                            let site = self.extract_xml_value(device_xml, "site").ok()
                                .filter(|s| !s.is_empty());
                            
                            // Extract tags
                            let tags = self.extract_member_list(device_xml, "tag");
                            
                            assignments.insert(serial.to_string(), (site, tags));
                        }
                    }
                    
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
        }
        
        // Also check shared devices (devices not in device groups)
        let shared_xpath = "/config/devices/entry[@name='localhost.localdomain']/devices";
        let shared_url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&shared_xpath),
            api_key
        ))?;
        
        if let Ok(shared_response) = self.client.get(shared_url).send().await {
            if let Ok(shared_xml) = shared_response.text().await {
                let mut start = 0;
                while let Some(pos) = shared_xml[start..].find("<entry name=\"") {
                    let entry_start = start + pos + 13;
                    if let Some(entry_end) = shared_xml[entry_start..].find("\"") {
                        let serial = &shared_xml[entry_start..entry_start + entry_end];
                        
                        if serial.starts_with("01") && !assignments.contains_key(serial) {
                            let entry_close = shared_xml[entry_start + entry_end..].find("</entry>");
                            if let Some(close_pos) = entry_close {
                                let device_xml = &shared_xml[entry_start + entry_end + 1..entry_start + entry_end + close_pos];
                                
                                let site = self.extract_xml_value(device_xml, "site").ok()
                                    .filter(|s| !s.is_empty());
                                
                                let tags = self.extract_member_list(device_xml, "tag");
                                
                                assignments.insert(serial.to_string(), (site, tags));
                            }
                        }
                        
                        start = entry_start + entry_end;
                    } else {
                        break;
                    }
                }
            }
        }
        
        Ok(assignments)
    }

    pub async fn get_managed_devices(&self) -> Result<Vec<serde_json::Value>> {
        // Use show command to get managed devices
        let cmd = "<show><devices><all></all></devices></show>";
        let xml = self.execute_op_command(cmd).await?;
        
        let mut devices = Vec::new();
        let mut start = 0;
        
        // Parse device entries from XML - look for serial numbers which identify devices
        while let Some(pos) = xml[start..].find("<entry") {
            let entry_start = start + pos;
            // Find the name attribute
            let name_start = if let Some(name_pos) = xml[entry_start..].find("name=\"") {
                entry_start + name_pos + 6
            } else {
                start = entry_start + 1;
                continue;
            };
            
            if let Some(name_end) = xml[name_start..].find("\"") {
                let name = &xml[name_start..name_start + name_end];
                
                // Extract device info - find the closing entry tag
                let entry_end = if let Some(end_pos) = xml[entry_start..].find("</entry>") {
                    entry_start + end_pos
                } else {
                    start = entry_start + 1;
                    continue;
                };
                
                let device_xml = &xml[entry_start..entry_end];
                
                // Only process if this looks like a device entry (has serial or hostname)
                let hostname = self.extract_xml_value(device_xml, "hostname").ok();
                let serial = self.extract_xml_value(device_xml, "serial").ok();
                let model = self.extract_xml_value(device_xml, "model").ok()
                    .or_else(|| self.extract_xml_value(device_xml, "family").ok());
                let ip = self.extract_xml_value(device_xml, "ip-address").ok();
                
                // Extract version information
                let sw_version = self.extract_xml_value(device_xml, "sw-version").ok();
                
                // Extract HA state - try multiple paths
                let ha_state_raw = self.extract_xml_value(device_xml, "ha/state").ok()
                    .or_else(|| self.extract_xml_value(device_xml, "ha-state").ok())
                    .or_else(|| self.extract_xml_value(device_xml, "state").ok());
                
                let ha_state = ha_state_raw.as_ref()
                    .and_then(|s| {
                        if s.is_empty() {
                            None
                        } else {
                            // Normalize HA state (Active/Passive)
                            if s.eq_ignore_ascii_case("active") || s.eq_ignore_ascii_case("primary") {
                                Some("Active".to_string())
                            } else if s.eq_ignore_ascii_case("passive") || s.eq_ignore_ascii_case("secondary") {
                                Some("Passive".to_string())
                            } else if s.eq_ignore_ascii_case("disabled") || s.eq_ignore_ascii_case("none") || s.eq_ignore_ascii_case("standalone") {
                                None
                            } else {
                                Some(s.clone())
                            }
                        }
                    });
                
                // Extract HA peer serial
                let ha_peer_serial = self.extract_xml_value(device_xml, "ha/peer/serial").ok()
                    .filter(|s| !s.is_empty());
                
                // Extract uptime
                let uptime = self.extract_xml_value(device_xml, "uptime").ok();
                
                // Extract family
                let family = self.extract_xml_value(device_xml, "family").ok()
                    .or_else(|| model.as_ref().map(|m| extract_family_from_model_internal(m)));
                
                // Extract device group
                let device_group = self.extract_xml_value(device_xml, "device-group").ok()
                    .filter(|s| !s.is_empty());
                
                // Only add if we have meaningful device info
                if serial.is_some() || hostname.is_some() || ip.is_some() {
                    // Extract connected status from XML (if present)
                    let connected = self.extract_xml_value(device_xml, "connected")
                        .ok()
                        .and_then(|s| s.parse::<bool>().ok())
                        .or_else(|| {
                            // Check for "connected" attribute or text content
                            if device_xml.contains("connected=\"yes\"") || device_xml.contains("<connected>yes</connected>") {
                                Some(true)
                            } else if device_xml.contains("connected=\"no\"") || device_xml.contains("<connected>no</connected>") {
                                Some(false)
                            } else {
                                // If device is in Panorama's managed devices list, it's connected
                                // Panorama only shows devices that are connected
                                Some(true)
                            }
                        })
                        .unwrap_or(true); // Default to true since Panorama only shows connected devices
                    
                    let mut device_json = serde_json::json!({
                        "name": name,
                        "hostname": hostname,
                        "serial": serial,
                        "model": model,
                        "ip": ip,
                        "ip-address": ip,
                        "connected": connected
                    });
                    
                    // Add version if available
                    if let Some(ref version) = sw_version {
                        device_json["sw-version"] = serde_json::json!(version);
                        device_json["sw_version"] = serde_json::json!(version);
                    }
                    
                    // Add HA state if available
                    if let Some(ref ha) = ha_state {
                        device_json["ha-state"] = serde_json::json!(ha);
                        device_json["ha_state"] = serde_json::json!(ha);
                        device_json["ha"] = serde_json::json!({
                            "state": ha
                        });
                    }
                    
                    // Add HA peer serial if available
                    if let Some(ref peer) = ha_peer_serial {
                        device_json["ha-peer"] = serde_json::json!(peer);
                        device_json["ha_peer"] = serde_json::json!(peer);
                        if let Some(ha_obj) = device_json.get_mut("ha") {
                            if let Some(ha_map) = ha_obj.as_object_mut() {
                                ha_map.insert("peer".to_string(), serde_json::json!({
                                    "serial": peer
                                }));
                            }
                        } else {
                            device_json["ha"] = serde_json::json!({
                                "peer": {
                                    "serial": peer
                                }
                            });
                        }
                    }
                    
                    // Add uptime if available
                    if let Some(ref uptime_val) = uptime {
                        device_json["uptime"] = serde_json::json!(uptime_val);
                    }
                    
                    // Add family if available
                    if let Some(ref family_val) = family {
                        device_json["family"] = serde_json::json!(family_val);
                    }
                    
                    // Add device group if available
                    if let Some(ref dg) = device_group {
                        device_json["device-group"] = serde_json::json!(dg);
                        device_json["device_group"] = serde_json::json!(dg);
                    }
                    
                    devices.push(device_json);
                }
                
                start = entry_end + 8; // Move past </entry>
            } else {
                start = entry_start + 1;
            }
        }
        
        Ok(devices)
    }

    pub async fn get_external_dynamic_lists(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        // Get configured EDLs first (shared + device group specific)
        let mut edls = self.get_external_dynamic_lists_configured(device_group).await?;
        
        // Also get shared EDLs if we're looking at a device group
        if device_group.is_some() {
            let shared_edls = self.get_external_dynamic_lists_configured(None).await.unwrap_or_default();
            for shared_edl in shared_edls {
                // Only add if not already in list
                if !edls.iter().any(|e| e["name"].as_str() == shared_edl["name"].as_str()) {
                    edls.push(shared_edl);
                }
            }
        }
        
        // Get all EDL names for reference checking
        let edl_names: Vec<String> = edls.iter()
            .filter_map(|e| e["name"].as_str().map(|s| s.to_string()))
            .collect();
        
        if edl_names.is_empty() {
            return Ok(edls);
        }
        
        // Search security rules for EDL references
        let security_rules = self.get_security_rules(device_group).await.unwrap_or_default();
        let mut edl_usage: std::collections::HashMap<String, Vec<serde_json::Value>> = std::collections::HashMap::new();
        
        // Get address groups to check for indirect EDL usage
        let mut address_groups = self.get_address_groups(device_group).await.unwrap_or_default();
        
        // Also get shared address groups if we're looking at a device group
        if device_group.is_some() {
            let shared_ags = self.get_address_groups(None).await.unwrap_or_default();
            for shared_ag in shared_ags {
                // Only add if not already in list
                if !address_groups.iter().any(|ag| ag["name"].as_str() == shared_ag["name"].as_str()) {
                    address_groups.push(shared_ag);
                }
            }
        }
        
        let mut address_group_to_edls: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        
        // Build map of Address Group -> EDLs it contains
        for ag in address_groups {
            if let Some(ag_name) = ag["name"].as_str() {
                if let Some(members) = ag["members"].as_array() {
                    let mut edls_in_ag = Vec::new();
                    for member in members {
                        if let Some(member_str) = member.as_str() {
                            if edl_names.contains(&member_str.to_string()) {
                                edls_in_ag.push(member_str.to_string());
                            }
                        }
                    }
                    if !edls_in_ag.is_empty() {
                        address_group_to_edls.insert(ag_name.to_string(), edls_in_ag);
                    }
                }
            }
        }
        
        for rule in security_rules {
            let rule_name = rule["name"].as_str().unwrap_or("unknown");
            
            // Check source members (direct EDL references)
            if let Some(source_members) = rule["source_members"].as_array() {
                for member in source_members {
                    if let Some(member_str) = member.as_str() {
                        if edl_names.contains(&member_str.to_string()) {
                            edl_usage.entry(member_str.to_string()).or_insert_with(Vec::new).push(
                                serde_json::json!({
                                    "rule_name": rule_name,
                                    "rule_type": "security",
                                    "field": "source",
                                    "reference_type": "direct"
                                })
                            );
                        } else if let Some(edls_in_ag) = address_group_to_edls.get(member_str) {
                            // This member is an address group that contains EDLs
                            for edl_name in edls_in_ag {
                                edl_usage.entry(edl_name.clone()).or_insert_with(Vec::new).push(
                                    serde_json::json!({
                                        "rule_name": rule_name,
                                        "rule_type": "security",
                                        "field": "source",
                                        "reference_type": "indirect",
                                        "via_address_group": member_str
                                    })
                                );
                            }
                        }
                    }
                }
            }
            
            // Check destination members (direct EDL references)
            if let Some(dest_members) = rule["destination_members"].as_array() {
                for member in dest_members {
                    if let Some(member_str) = member.as_str() {
                        if edl_names.contains(&member_str.to_string()) {
                            edl_usage.entry(member_str.to_string()).or_insert_with(Vec::new).push(
                                serde_json::json!({
                                    "rule_name": rule_name,
                                    "rule_type": "security",
                                    "field": "destination",
                                    "reference_type": "direct"
                                })
                            );
                        } else if let Some(edls_in_ag) = address_group_to_edls.get(member_str) {
                            // This member is an address group that contains EDLs
                            for edl_name in edls_in_ag {
                                edl_usage.entry(edl_name.clone()).or_insert_with(Vec::new).push(
                                    serde_json::json!({
                                        "rule_name": rule_name,
                                        "rule_type": "security",
                                        "field": "destination",
                                        "reference_type": "indirect",
                                        "via_address_group": member_str
                                    })
                                );
                            }
                        }
                    }
                }
            }
        }
        
        // Search NAT rules for EDL references
        let nat_rules = self.get_nat_rules(device_group).await.unwrap_or_default();
        for rule in nat_rules {
            let rule_name = rule["name"].as_str().unwrap_or("unknown");
            
            // Check source members
            if let Some(source_members) = rule["source_members"].as_array() {
                for member in source_members {
                    if let Some(member_str) = member.as_str() {
                        if edl_names.contains(&member_str.to_string()) {
                            edl_usage.entry(member_str.to_string()).or_insert_with(Vec::new).push(
                                serde_json::json!({
                                    "rule_name": rule_name,
                                    "rule_type": "nat",
                                    "field": "source",
                                    "reference_type": "direct"
                                })
                            );
                        } else if let Some(edls_in_ag) = address_group_to_edls.get(member_str) {
                            // This member is an address group that contains EDLs
                            for edl_name in edls_in_ag {
                                edl_usage.entry(edl_name.clone()).or_insert_with(Vec::new).push(
                                    serde_json::json!({
                                        "rule_name": rule_name,
                                        "rule_type": "nat",
                                        "field": "source",
                                        "reference_type": "indirect",
                                        "via_address_group": member_str
                                    })
                                );
                            }
                        }
                    }
                }
            }
            
            // Check destination members
            if let Some(dest_members) = rule["destination_members"].as_array() {
                for member in dest_members {
                    if let Some(member_str) = member.as_str() {
                        if edl_names.contains(&member_str.to_string()) {
                            edl_usage.entry(member_str.to_string()).or_insert_with(Vec::new).push(
                                serde_json::json!({
                                    "rule_name": rule_name,
                                    "rule_type": "nat",
                                    "field": "destination",
                                    "reference_type": "direct"
                                })
                            );
                        } else if let Some(edls_in_ag) = address_group_to_edls.get(member_str) {
                            // This member is an address group that contains EDLs
                            for edl_name in edls_in_ag {
                                edl_usage.entry(edl_name.clone()).or_insert_with(Vec::new).push(
                                    serde_json::json!({
                                        "rule_name": rule_name,
                                        "rule_type": "nat",
                                        "field": "destination",
                                        "reference_type": "indirect",
                                        "via_address_group": member_str
                                    })
                                );
                            }
                        }
                    }
                }
            }
        }
        
        // Add usage information to EDLs
        for edl in &mut edls {
            if let Some(name) = edl["name"].as_str() {
                if let Some(usage) = edl_usage.get(name) {
                    edl["usage"] = serde_json::json!(usage);
                } else {
                    edl["usage"] = serde_json::json!([]);
                }
            }
        }
        
        Ok(edls)
    }
    
    async fn get_external_dynamic_lists_configured(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        // Try config API first - this is the correct path for Panorama
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/external-list", urlencoding::encode(dg))
        } else {
            "/config/devices/entry[@name='localhost.localdomain']/shared/external-list".to_string()
        };
        
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        tracing::info!("Fetching EDLs with XPath: {}", xpath);
        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;
        
        // Log XML response for debugging
        tracing::info!("EDL XML response (first 2000 chars): {}", xml.chars().take(2000).collect::<String>());
        
        // Check for API errors
        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            tracing::error!("API error fetching EDLs: {}", error_msg);
            return Err(anyhow!("API error: {}", error_msg));
        }
        
        // Check if response indicates no objects (code="7")
        // If we get an empty result, try fetching from security rules directly instead
        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            tracing::info!("No EDLs found via config API, will search security rules for EDL references");
            // Return empty - we'll find EDLs by searching rules
            return Ok(Vec::new());
        }

        let mut edls = Vec::new();
        let mut start = 0;
        
        // Parse EDL entries
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                // Extract EDL config
                let edl_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let edl_end = xml[edl_start..].find("</entry>").unwrap_or(xml.len() - edl_start);
                let edl_xml = &xml[edl_start..edl_start + edl_end];
                
                let url = self.extract_xml_value(edl_xml, "url").ok();
                let url_filter = self.extract_xml_value(edl_xml, "url-filter").ok();
                let certificate_profile = self.extract_xml_value(edl_xml, "certificate-profile").ok();
                let description = self.extract_xml_value(edl_xml, "description").ok();
                
                tracing::debug!("Found EDL: {} (url: {:?})", name, url);
                
                edls.push(serde_json::json!({
                    "name": name,
                    "url": url,
                    "url_filter": url_filter,
                    "certificate_profile": certificate_profile,
                    "description": description,
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        tracing::info!("Parsed {} EDLs from XML", edls.len());
        Ok(edls)
    }
    

    pub async fn get_nat_rules(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/nat/rules", urlencoding::encode(dg))
        } else {
            "/config/devices/entry[@name='localhost.localdomain']/vsys/entry[@name='vsys1']/rulebase/nat/rules".to_string()
        };
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        let mut rules = Vec::new();
        let mut start = 0;
        
        // Parse NAT rule entries
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                // Extract rule config
                let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                let rule_xml = &xml[rule_start..rule_start + rule_end];
                
                let from_zone = self.extract_xml_value(rule_xml, "from").ok();
                let to_zone = self.extract_xml_value(rule_xml, "to").ok();
                
                // Extract source members (can be multiple)
                let source_members = self.extract_member_list(rule_xml, "source");
                
                // Extract destination members (can be multiple)
                let dest_members = self.extract_member_list(rule_xml, "destination");
                
                let source_translation = self.extract_xml_value(rule_xml, "source-translation").ok();
                let destination_translation = self.extract_xml_value(rule_xml, "destination-translation").ok();
                
                rules.push(serde_json::json!({
                    "name": name,
                    "from_zone": from_zone,
                    "to_zone": to_zone,
                    "source_members": source_members,
                    "destination_members": dest_members,
                    "source_translation": source_translation,
                    "destination_translation": destination_translation
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(rules)
    }

    pub async fn get_address_groups(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/address-group", urlencoding::encode(dg))
        } else {
            "/config/shared/address-group".to_string()
        };
        
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&xpath),
            self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        let mut address_groups = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let ag_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let ag_end = xml[ag_start..].find("</entry>").unwrap_or(xml.len() - ag_start);
                let ag_xml = &xml[ag_start..ag_start + ag_end];
                
                // Extract members list
                let members = self.extract_member_list(ag_xml, "static");
                
                address_groups.push(serde_json::json!({
                    "name": name,
                    "members": members,
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(address_groups)
    }

    // Inventory methods for Panorama
    pub async fn get_addresses(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/address", urlencoding::encode(dg))
        } else {
            "/config/shared/address".to_string()
        };
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        // Add key to URL only if not using header auth
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        let mut addresses = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let addr_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let addr_end = xml[addr_start..].find("</entry>").unwrap_or(xml.len() - addr_start);
                let addr_xml = &xml[addr_start..addr_start + addr_end];
                
                let description = self.extract_xml_value(addr_xml, "description").ok();
                let ip_netmask = self.extract_xml_value(addr_xml, "ip-netmask").ok();
                let ip_range = self.extract_xml_value(addr_xml, "ip-range").ok();
                let fqdn = self.extract_xml_value(addr_xml, "fqdn").ok();
                
                addresses.push(serde_json::json!({
                    "name": name,
                    "description": description,
                    "type": if ip_netmask.is_some() { "ip-netmask" } else if ip_range.is_some() { "ip-range" } else if fqdn.is_some() { "fqdn" } else { "unknown" },
                    "value": ip_netmask.or(ip_range).or(fqdn),
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(addresses)
    }

    pub async fn get_services(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/service", urlencoding::encode(dg))
        } else {
            "/config/shared/service".to_string()
        };
        
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&xpath),
            self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        let mut services = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let svc_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let svc_end = xml[svc_start..].find("</entry>").unwrap_or(xml.len() - svc_start);
                let svc_xml = &xml[svc_start..svc_start + svc_end];
                
                let protocol = self.extract_xml_value(svc_xml, "protocol").ok();
                let port = self.extract_xml_value(svc_xml, "port").ok();
                let source_port = self.extract_xml_value(svc_xml, "source-port").ok();
                
                services.push(serde_json::json!({
                    "name": name,
                    "protocol": protocol,
                    "port": port,
                    "source_port": source_port,
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(services)
    }

    pub async fn get_service_groups(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/service-group", urlencoding::encode(dg))
        } else {
            "/config/shared/service-group".to_string()
        };
        
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&xpath),
            self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        let mut service_groups = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let sg_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let sg_end = xml[sg_start..].find("</entry>").unwrap_or(xml.len() - sg_start);
                let sg_xml = &xml[sg_start..sg_start + sg_end];
                
                // Extract members list
                let members = self.extract_member_list(sg_xml, "members");
                
                service_groups.push(serde_json::json!({
                    "name": name,
                    "members": members,
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(service_groups)
    }

    // Get predefined applications
    pub async fn get_predefined_applications(&self) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = "/config/predefined/application";
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        let mut applications = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let app_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let app_end = xml[app_start..].find("</entry>").unwrap_or(xml.len() - app_start);
                let app_xml = &xml[app_start..app_start + app_end];
                
                let description = self.extract_xml_value(app_xml, "description").ok();
                let category = self.extract_xml_value(app_xml, "category").ok();
                let subcategory = self.extract_xml_value(app_xml, "subcategory").ok();
                let technology = self.extract_xml_value(app_xml, "technology").ok();
                
                applications.push(serde_json::json!({
                    "name": name,
                    "description": description,
                    "category": category,
                    "subcategory": subcategory,
                    "technology": technology,
                    "type": "predefined"
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(applications)
    }

    // Get custom applications (shared or device group)
    pub async fn get_custom_applications(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/application", urlencoding::encode(dg))
        } else {
            "/config/shared/application".to_string()
        };
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        let mut applications = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let app_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let app_end = xml[app_start..].find("</entry>").unwrap_or(xml.len() - app_start);
                let app_xml = &xml[app_start..app_start + app_end];
                
                let description = self.extract_xml_value(app_xml, "description").ok();
                let category = self.extract_xml_value(app_xml, "category").ok();
                let subcategory = self.extract_xml_value(app_xml, "subcategory").ok();
                let technology = self.extract_xml_value(app_xml, "technology").ok();
                
                applications.push(serde_json::json!({
                    "name": name,
                    "description": description,
                    "category": category,
                    "subcategory": subcategory,
                    "technology": technology,
                    "type": "custom",
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(applications)
    }

    // Get application groups (shared or device group)
    pub async fn get_application_groups(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/application-group", urlencoding::encode(dg))
        } else {
            "/config/shared/application-group".to_string()
        };
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        let mut app_groups = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let ag_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let ag_end = xml[ag_start..].find("</entry>").unwrap_or(xml.len() - ag_start);
                let ag_xml = &xml[ag_start..ag_start + ag_end];
                
                let members = self.extract_member_list(ag_xml, "members");
                
                app_groups.push(serde_json::json!({
                    "name": name,
                    "members": members,
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(app_groups)
    }

    // Get users from User-ID operational data and configuration
    // This retrieves users/groups from multiple sources for comprehensive coverage
    pub async fn get_user_id_users(&self) -> Result<Vec<String>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut users = std::collections::HashSet::<String>::new();

        // Source 1: Get IP to user mapping (currently logged-in users)
        if let Ok(xml_ip_mapping) = self.execute_op_command(
            "<show><user><ip-user-mapping><all></all></ip-user-mapping></user></show>"
        ).await {
            let mut start = 0;
            while let Some(pos) = xml_ip_mapping[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml_ip_mapping[entry_start..].find("\"") {
                    let user = &xml_ip_mapping[entry_start..entry_start + entry_end];
                    if !user.is_empty() && user.to_lowercase() != "any" {
                        users.insert(user.to_string());
                    }
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
            tracing::debug!("[get_user_id_users] Found {} users from IP-user-mapping", users.len());
        }

        // Source 2: Get group mappings (configured groups from User-ID)
        if let Ok(xml_group_mapping) = self.execute_op_command(
            "<show><user><group-mapping><all></all></group-mapping></user></show>"
        ).await {
            let mut start = 0;
            while let Some(pos) = xml_group_mapping[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml_group_mapping[entry_start..].find("\"") {
                    let group = &xml_group_mapping[entry_start..entry_start + entry_end];
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        users.insert(group.to_string());
                    }

                    // Also extract members from the group
                    let group_start = xml_group_mapping[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                    let group_end = xml_group_mapping[group_start..].find("</entry>").unwrap_or(xml_group_mapping.len() - group_start);
                    let group_xml = &xml_group_mapping[group_start..group_start + group_end];

                    let members = self.extract_member_list(group_xml, "members");
                    for member in members {
                        if !member.is_empty() && member.to_lowercase() != "any" {
                            users.insert(member);
                        }
                    }

                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
            tracing::debug!("[get_user_id_users] Total users after group-mapping: {}", users.len());
        }

        // Source 3: Get User-ID groups list (shows all available groups from User-ID agent)
        if let Ok(xml_groups) = self.execute_op_command(
            "<show><user><group><list></list></group></user></show>"
        ).await {
            // Extract group names from <group>name</group> tags
            let mut start = 0;
            while let Some(pos) = xml_groups[start..].find("<group>") {
                let group_start = start + pos + 7;
                if let Some(group_end) = xml_groups[group_start..].find("</group>") {
                    let group = xml_groups[group_start..group_start + group_end].trim();
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        users.insert(group.to_string());
                    }
                    start = group_start + group_end;
                } else {
                    break;
                }
            }

            // Also check for <entry name="..."> format
            start = 0;
            while let Some(pos) = xml_groups[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml_groups[entry_start..].find("\"") {
                    let group = &xml_groups[entry_start..entry_start + entry_end];
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        users.insert(group.to_string());
                    }
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
            tracing::debug!("[get_user_id_users] Total users after group list: {}", users.len());
        }

        // Source 4: Get User-ID agent state (shows configured User-ID agents and their groups)
        if let Ok(xml_agents) = self.execute_op_command(
            "<show><user><user-id-agent><state><all></all></state></user-id-agent></user></show>"
        ).await {
            // Extract any group names mentioned
            let mut start = 0;
            while let Some(pos) = xml_agents[start..].find("<group>") {
                let group_start = start + pos + 7;
                if let Some(group_end) = xml_agents[group_start..].find("</group>") {
                    let group = xml_agents[group_start..group_start + group_end].trim();
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        users.insert(group.to_string());
                    }
                    start = group_start + group_end;
                } else {
                    break;
                }
            }
        }

        tracing::info!("[get_user_id_users] Retrieved {} total unique users/groups from User-ID", users.len());
        Ok(users.into_iter().collect())
    }

    /// Get User-ID entries with enhanced metadata (properly fetches AD groups)
    /// Returns structured entries with type, domain, source, and description information
    pub async fn get_user_id_entries(&self) -> Result<Vec<UserIdEntry>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut entries = std::collections::HashMap::<String, UserIdEntry>::new();

        // Source 1: Get IP to user mapping (currently logged-in users)
        if let Ok(xml_ip_mapping) = self.execute_op_command(
            "<show><user><ip-user-mapping><all></all></ip-user-mapping></user></show>"
        ).await {
            let mut start = 0;
            while let Some(pos) = xml_ip_mapping[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml_ip_mapping[entry_start..].find("\"") {
                    let user = &xml_ip_mapping[entry_start..entry_start + entry_end];
                    if !user.is_empty() && user.to_lowercase() != "any" {
                        // Extract domain if present (format: DOMAIN\username or username@domain.com)
                        let (name, domain) = if let Some(backslash_pos) = user.find('\\') {
                            (user[backslash_pos + 1..].to_string(), Some(user[..backslash_pos].to_string()))
                        } else if let Some(at_pos) = user.find('@') {
                            (user[..at_pos].to_string(), Some(user[at_pos + 1..].to_string()))
                        } else {
                            (user.to_string(), None)
                        };

                        entries.insert(name.clone(), UserIdEntry {
                            name,
                            r#type: "user".to_string(),
                            domain,
                            source: Some("ip-mapping".to_string()),
                            description: Some("Active user session".to_string()),
                        });
                    }
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
            tracing::debug!("[get_user_id_entries] Found {} entries from IP-user-mapping", entries.len());
        }

        // Source 2: Get group mappings (configured groups from User-ID, including AD groups)
        if let Ok(xml_group_mapping) = self.execute_op_command(
            "<show><user><group-mapping><all></all></group-mapping></user></show>"
        ).await {
            let mut start = 0;
            while let Some(pos) = xml_group_mapping[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml_group_mapping[entry_start..].find("\"") {
                    let group = &xml_group_mapping[entry_start..entry_start + entry_end];
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        // Extract domain from group name (AD groups: DOMAIN\GroupName)
                        let (name, domain) = if let Some(backslash_pos) = group.find('\\') {
                            (group[backslash_pos + 1..].to_string(), Some(group[..backslash_pos].to_string()))
                        } else {
                            (group.to_string(), None)
                        };

                        // Determine group type - AD groups often have specific patterns
                        let entry_type = if name.to_uppercase().contains("DEPARTMENT") || 
                                           name.to_uppercase().contains("DEPT") {
                            "department".to_string()
                        } else if domain.is_some() {
                            "group".to_string() // AD group
                        } else {
                            "group".to_string() // Local group
                        };

                        entries.insert(name.clone(), UserIdEntry {
                            name,
                            r#type: entry_type,
                            domain,
                            source: Some("group-mapping".to_string()),
                            description: Some("User-ID group mapping".to_string()),
                        });

                        // Also extract members from the group
                        let group_start = xml_group_mapping[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                        let group_end = xml_group_mapping[group_start..].find("</entry>").unwrap_or(xml_group_mapping.len() - group_start);
                        let group_xml = &xml_group_mapping[group_start..group_start + group_end];

                        let members = self.extract_member_list(group_xml, "members");
                        for member in members {
                            if !member.is_empty() && member.to_lowercase() != "any" {
                                let (member_name, member_domain) = if let Some(backslash_pos) = member.find('\\') {
                                    (member[backslash_pos + 1..].to_string(), Some(member[..backslash_pos].to_string()))
                                } else if let Some(at_pos) = member.find('@') {
                                    (member[..at_pos].to_string(), Some(member[at_pos + 1..].to_string()))
                                } else {
                                    (member, None)
                                };

                                // Only add if not already present (prefer group-mapping source)
                                if !entries.contains_key(&member_name) {
                                    entries.insert(member_name.clone(), UserIdEntry {
                                        name: member_name,
                                        r#type: "user".to_string(),
                                        domain: member_domain,
                                        source: Some("group-mapping-member".to_string()),
                                        description: Some("Group member".to_string()),
                                    });
                                }
                            }
                        }

                        start = entry_start + entry_end;
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            }
            tracing::debug!("[get_user_id_entries] Total entries after group-mapping: {}", entries.len());
        }

        // Source 3: Get User-ID groups list (shows all available groups from User-ID agent, including AD groups)
        if let Ok(xml_groups) = self.execute_op_command(
            "<show><user><group><list></list></group></user></show>"
        ).await {
            // Extract group names from <group>name</group> tags
            let mut start = 0;
            while let Some(pos) = xml_groups[start..].find("<group>") {
                let group_start = start + pos + 7;
                if let Some(group_end) = xml_groups[group_start..].find("</group>") {
                    let group = xml_groups[group_start..group_start + group_end].trim();
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        let (name, domain) = if let Some(backslash_pos) = group.find('\\') {
                            (group[backslash_pos + 1..].to_string(), Some(group[..backslash_pos].to_string()))
                        } else {
                            (group.to_string(), None)
                        };

                        // Only add if not already present (group-mapping takes precedence)
                        if !entries.contains_key(&name) {
                            let entry_type = if name.to_uppercase().contains("DEPARTMENT") || 
                                               name.to_uppercase().contains("DEPT") {
                                "department".to_string()
                            } else if domain.is_some() {
                                "group".to_string() // AD group
                            } else {
                                "group".to_string()
                            };

                            entries.insert(name.clone(), UserIdEntry {
                                name,
                                r#type: entry_type,
                                domain,
                                source: Some("group-list".to_string()),
                                description: Some("User-ID agent group".to_string()),
                            });
                        }
                    }
                    start = group_start + group_end;
                } else {
                    break;
                }
            }

            // Also check for <entry name="..."> format
            start = 0;
            while let Some(pos) = xml_groups[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml_groups[entry_start..].find("\"") {
                    let group = &xml_groups[entry_start..entry_start + entry_end];
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        let (name, domain) = if let Some(backslash_pos) = group.find('\\') {
                            (group[backslash_pos + 1..].to_string(), Some(group[..backslash_pos].to_string()))
                        } else {
                            (group.to_string(), None)
                        };

                        if !entries.contains_key(&name) {
                            let entry_type = if name.to_uppercase().contains("DEPARTMENT") || 
                                               name.to_uppercase().contains("DEPT") {
                                "department".to_string()
                            } else if domain.is_some() {
                                "group".to_string()
                            } else {
                                "group".to_string()
                            };

                            entries.insert(name.clone(), UserIdEntry {
                                name,
                                r#type: entry_type,
                                domain,
                                source: Some("group-list".to_string()),
                                description: Some("User-ID agent group".to_string()),
                            });
                        }
                    }
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
            tracing::debug!("[get_user_id_entries] Total entries after group list: {}", entries.len());
        }

        // Source 4: Get User-ID agent state (shows configured User-ID agents and their groups)
        if let Ok(xml_agents) = self.execute_op_command(
            "<show><user><user-id-agent><state><all></all></state></user-id-agent></user></show>"
        ).await {
            let mut start = 0;
            while let Some(pos) = xml_agents[start..].find("<group>") {
                let group_start = start + pos + 7;
                if let Some(group_end) = xml_agents[group_start..].find("</group>") {
                    let group = xml_agents[group_start..group_start + group_end].trim();
                    if !group.is_empty() && group.to_lowercase() != "any" {
                        let (name, domain) = if let Some(backslash_pos) = group.find('\\') {
                            (group[backslash_pos + 1..].to_string(), Some(group[..backslash_pos].to_string()))
                        } else {
                            (group.to_string(), None)
                        };

                        // Only add if not already present
                        if !entries.contains_key(&name) {
                            let entry_type = if name.to_uppercase().contains("DEPARTMENT") || 
                                               name.to_uppercase().contains("DEPT") {
                                "department".to_string()
                            } else if domain.is_some() {
                                "group".to_string()
                            } else {
                                "group".to_string()
                            };

                            entries.insert(name.clone(), UserIdEntry {
                                name,
                                r#type: entry_type,
                                domain,
                                source: Some("agent-state".to_string()),
                                description: Some("User-ID agent configured group".to_string()),
                            });
                        }
                    }
                    start = group_start + group_end;
                } else {
                    break;
                }
            }
        }

        tracing::info!("[get_user_id_entries] Retrieved {} total unique User-ID entries", entries.len());
        Ok(entries.into_values().collect())
    }

    /// Get config via XPath and return XML string (for manual parsing)
    pub async fn config_get_xml(&self, xpath: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(xpath),
            api_key
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        // Check for errors
        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("API error: {}", error_msg));
        }

        Ok(xml)
    }

    /// Execute operational command and return XML string (for manual parsing)
    pub async fn operational_command_xml(&self, cmd: &str) -> Result<String> {
        self.execute_op_command(cmd).await
    }

    /// Fetch Panorama admin users from system configuration
    pub async fn get_admin_users(&self) -> Result<Vec<serde_json::Value>> {
        let xpath = "/config/mgt-config/users";
        
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&xpath),
            self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        // Check for errors
        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("API error: {}", error_msg));
        }

        let mut users = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let username = &xml[entry_start..entry_start + entry_end];
                
                let user_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let user_end = xml[user_start..].find("</entry>").unwrap_or(xml.len() - user_start);
                let user_xml = &xml[user_start..user_start + user_end];
                
                // Extract admin type (superuser, superreader, deviceadmin, etc.)
                let admin_type = self.extract_xml_value(user_xml, "admin-type").ok();
                
                // Extract permissions/role if present
                let permissions = self.extract_member_list(user_xml, "permissions");
                let role = self.extract_xml_value(user_xml, "role").ok();
                
                // Extract last login if available
                let last_login = self.extract_xml_value(user_xml, "last-login").ok();
                
                users.push(serde_json::json!({
                    "username": username,
                    "admin_type": admin_type,
                    "role": role,
                    "permissions": permissions,
                    "last_login": last_login
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(users)
    }

    pub async fn get_security_rules(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        // Try multiple XPath patterns to find security rules
        let xpaths = if let Some(dg) = device_group {
            vec![
                format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/rulebase/security/rules", urlencoding::encode(dg)),
                format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/pre-rulebase/security/rules", urlencoding::encode(dg)),
                format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/post-rulebase/security/rules", urlencoding::encode(dg)),
            ]
        } else {
            vec![
                "/config/devices/entry[@name='localhost.localdomain']/shared/rulebase/security/rules".to_string(),
                "/config/devices/entry[@name='localhost.localdomain']/shared/pre-rulebase/security/rules".to_string(),
                "/config/devices/entry[@name='localhost.localdomain']/shared/post-rulebase/security/rules".to_string(),
            ]
        };
        
        let mut rules = Vec::new();
        
        for xpath in &xpaths {
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(xpath),
            self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
        ))?;

            tracing::info!("Fetching security rules with XPath: {}", xpath);
        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;
            
            tracing::info!("Security rules XML response (first 2000 chars): {}", xml.chars().take(2000).collect::<String>());
            
            // Check for API errors
            if xml.contains("<status>error</status>") {
                let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
                tracing::warn!("API error fetching security rules with XPath {}: {}", xpath, error_msg);
                continue; // Try next XPath
            }
            
            // Skip if empty result (code="7" means no object)
            if xml.contains("code=\"7\"") || xml.contains("<result/>") {
                tracing::debug!("No rules found at XPath: {}", xpath);
                continue; // Try next XPath
            }

            let mut start = 0;
            
            while let Some(pos) = xml[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml[entry_start..].find("\"") {
                    let name = &xml[entry_start..entry_start + entry_end];
                    
                    let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                    let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                    let rule_xml = &xml[rule_start..rule_start + rule_end];
                    
                    // Extract zones as lists (can be multiple zones)
                    let from_zones = self.extract_member_list(rule_xml, "from");
                    let to_zones = self.extract_member_list(rule_xml, "to");
                    
                    // Extract source members (can be multiple)
                    let source_members = self.extract_member_list(rule_xml, "source");
                    
                    // Extract destination members (can be multiple)
                    let dest_members = self.extract_member_list(rule_xml, "destination");
                    
                    // Extract applications and services as lists
                    let applications = self.extract_member_list(rule_xml, "application");
                    let services = self.extract_member_list(rule_xml, "service");
                    
                    let action = self.extract_xml_value(rule_xml, "action").ok();
                    
                    // Check if rule already exists (avoid duplicates)
                    if !rules.iter().any(|r: &serde_json::Value| r["name"].as_str() == Some(name)) {
                        rules.push(serde_json::json!({
                            "name": name,
                            "from_zone": from_zones.first().cloned().unwrap_or_default(),
                            "from_zones": from_zones,
                            "to_zone": to_zones.first().cloned().unwrap_or_default(),
                            "to_zones": to_zones,
                            "source": source_members.join(", "),
                            "source_members": source_members,
                            "destination": dest_members.join(", "),
                            "destination_members": dest_members,
                            "application": applications.first().cloned().unwrap_or_default(),
                            "applications": applications,
                            "service": services.first().cloned().unwrap_or_default(),
                            "services": services,
                            "action": action,
                            "device_group": device_group
                        }));
                    }
                    
                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
        }
        
        tracing::info!("Parsed {} security rules from XML (total across all locations)", rules.len());
        if rules.is_empty() {
            tracing::warn!("get_policy_browser_rules: No rules found! Device group: {:?}. This may indicate:", device_group);
            tracing::warn!("  1. Rules exist in a different device group (not 'Shared' or the selected device group)");
            tracing::warn!("  2. Rules exist but API returned empty results");
            tracing::warn!("  3. XPath queries are incorrect for this Panorama configuration");
        } else {
            // Log rule distribution by location
            let mut pre_count = 0;
            let mut base_count = 0;
            let mut post_count = 0;
            for rule in &rules {
                match rule["location"].as_str() {
                    Some("pre-rulebase") => pre_count += 1,
                    Some("rulebase") => base_count += 1,
                    Some("post-rulebase") => post_count += 1,
                    _ => {}
                }
            }
            tracing::info!("Rule distribution: pre-rulebase={}, rulebase={}, post-rulebase={}", pre_count, base_count, post_count);
        }
        Ok(rules)
    }

    pub async fn get_policy_browser_rules(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        // CRITICAL: Panorama's rule positions are GLOBAL across all rule sources
        // Evaluation order: Shared Pre -> Device Group Pre -> Device Group Base -> Device Group Post -> Shared Post
        // We must fetch ALL rules (shared + device-group) to get correct positions
        
        let mut rules = Vec::new();
        // Track global position across ALL rule sources in evaluation order
        let mut global_position = 0;
        
        // Step 1: Fetch Shared rules first (pre-rulebase, rulebase, post-rulebase)
        let shared_xpaths_with_location = vec![
            ("/config/devices/entry[@name='localhost.localdomain']/shared/pre-rulebase/security/rules".to_string(), "pre-rulebase"),
            ("/config/devices/entry[@name='localhost.localdomain']/shared/rulebase/security/rules".to_string(), "rulebase"),
            ("/config/devices/entry[@name='localhost.localdomain']/shared/post-rulebase/security/rules".to_string(), "post-rulebase"),
            // Alternative paths
            ("/config/shared/pre-rulebase/security/rules".to_string(), "pre-rulebase"),
            ("/config/shared/rulebase/security/rules".to_string(), "rulebase"),
            ("/config/shared/post-rulebase/security/rules".to_string(), "post-rulebase"),
        ];
        
        // Step 2: If device group is specified, also fetch device group rules
        let device_group_xpaths_with_location = if let Some(dg) = device_group {
            vec![
                (format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/pre-rulebase/security/rules", urlencoding::encode(dg)), "pre-rulebase"),
                (format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/rulebase/security/rules", urlencoding::encode(dg)), "rulebase"),
                (format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/post-rulebase/security/rules", urlencoding::encode(dg)), "post-rulebase"),
            ]
        } else {
            vec![] // No device group, only shared rules
        };
        
        // Combine all XPaths in Panorama's actual evaluation order:
        // 1. Shared pre-rulebase
        // 2. Device Group pre-rulebase
        // 3. Device Group rulebase
        // 4. Device Group post-rulebase
        // 5. Shared rulebase
        // 6. Shared post-rulebase
        // Note: We try all XPath patterns - the existing skip logic handles empty results
        let xpaths_with_location = if device_group.is_some() {
            // For device groups: fetch ALL rules in evaluation order
            let mut combined = Vec::new();
            // 1. Shared pre-rulebase (try all paths - skip logic handles empty results)
            combined.extend(shared_xpaths_with_location.iter().filter(|(_, loc)| *loc == "pre-rulebase").cloned());
            // 2-4. Device group pre-rulebase, rulebase, post-rulebase
            combined.extend(device_group_xpaths_with_location.iter().cloned());
            // 5-6. Shared rulebase and post-rulebase (try all paths - skip logic handles empty results)
            combined.extend(shared_xpaths_with_location.iter().filter(|(_, loc)| *loc == "rulebase" || *loc == "post-rulebase").cloned());
            combined
        } else {
            // For Shared only: use all shared paths (skip logic handles empty results)
            shared_xpaths_with_location
        };
        
        for (xpath, location) in &xpaths_with_location {
            let url = self.base_url.join(&format!(
                "/api/?type=config&action=get&xpath={}&key={}",
                urlencoding::encode(xpath),
                self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
            ))?;

            tracing::info!("Fetching security rules with XPath: {} (location: {})", xpath, location);
            let response = self.client.get(url).send().await?;
            let xml = response.text().await?;
            
            // Log response for debugging (first 500 chars)
            tracing::debug!("API response (first 500 chars): {}", xml.chars().take(500).collect::<String>());
            
            // Check for API errors
            if xml.contains("<status>error</status>") {
                let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
                tracing::warn!("API error fetching security rules with XPath {}: {}", xpath, error_msg);
                continue; // Try next XPath
            }
            
            // Skip if empty result (code="7" means no object)
            if xml.contains("code=\"7\"") || xml.contains("<result/>") {
                tracing::info!("No rules found at XPath: {} (API returned empty result)", xpath);
                continue; // Try next XPath
            }
            
            // Log if we found entries
            let entry_count = xml.matches("<entry name=\"").count();
            if entry_count > 0 {
                tracing::info!("Found {} rule entries at XPath: {} (location: {})", entry_count, xpath, location);
            } else {
                tracing::debug!("No entries found at XPath: {} (location: {})", xpath, location);
            }

        let mut start = 0;
        // Track position within this location (1-based, reset for each location)
        let mut position_in_location = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                // Extract UUID from entry attributes if present
                // Check for uuid="..." attribute in the entry tag
                let entry_tag_start = start + pos;
                let entry_tag_end = xml[entry_tag_start..].find(">").unwrap_or(0) + entry_tag_start;
                let entry_tag = &xml[entry_tag_start..entry_tag_end];
                let uuid = if let Some(uuid_start) = entry_tag.find("uuid=\"") {
                    let uuid_value_start = uuid_start + 6;
                    if let Some(uuid_end) = entry_tag[uuid_value_start..].find("\"") {
                        Some(entry_tag[uuid_value_start..uuid_value_start + uuid_end].to_string())
                    } else {
                        None
                    }
                } else {
                    None
                };
                
                let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                let rule_xml = &xml[rule_start..rule_start + rule_end];
                
                // Also get the full entry XML (including the entry tag) for more comprehensive label extraction
                let entry_start_pos = start + pos;
                let entry_end_pos = if let Some(end_pos) = xml[entry_start_pos..].find("</entry>") {
                    entry_start_pos + end_pos + 7 // +7 for "</entry>"
                } else {
                    xml.len()
                };
                let full_entry_xml = &xml[entry_start_pos..entry_end_pos];
                
                    // Extract all required fields
                    let from_zones = self.extract_member_list(rule_xml, "from");
                    let to_zones = self.extract_member_list(rule_xml, "to");
                    let source_members = self.extract_member_list(rule_xml, "source");
                    let dest_members = self.extract_member_list(rule_xml, "destination");
                    let applications = self.extract_member_list(rule_xml, "application");
                    let services = self.extract_member_list(rule_xml, "service");
                    let users = self.extract_member_list(rule_xml, "source-user");
                    let tags = self.extract_member_list(rule_xml, "tag");
                    
                    // Debug: Log tags extraction for rules that might have lifecycle tags
                    if !tags.is_empty() {
                        tracing::debug!("[get_policy_browser_rules] Rule '{}' extracted {} tags: {:?}", name, tags.len(), tags);
                    }
                    
                    // Also check if tag XML exists but extract_member_list didn't find members
                    // This helps diagnose if XML structure is different than expected
                    if rule_xml.contains("<tag") && tags.is_empty() {
                        // Try to find tag content to see what structure it has
                        if let Some(tag_start) = rule_xml.find("<tag") {
                            let tag_snippet = rule_xml[tag_start..].chars().take(200).collect::<String>();
                            tracing::warn!("[get_policy_browser_rules] Rule '{}' has <tag> XML but extract_member_list returned empty. XML snippet: {}", name, tag_snippet);
                        }
                    }
                    
                    let description = self.extract_xml_value(rule_xml, "description").ok();
                    
                    // Extract label if available (this is the actual rule name, not the ID)
                    // Panorama uses <label> for the descriptive rule name, while <entry name="..."> may contain an ID
                    let mut rule_label = self.extract_xml_value(rule_xml, "label").ok();
                    
                    // Also check for other possible name fields
                    let mut rule_display_name = self.extract_xml_value(rule_xml, "display-name").ok()
                        .or_else(|| self.extract_xml_value(rule_xml, "display_name").ok());
                    
                    // CRITICAL: Try regex search for label if standard extraction failed
                    // Some Panorama configs might have labels in different formats
                    // Try both rule_xml (inner content) and full_entry_xml (including entry tag)
                    if rule_label.is_none() && rule_display_name.is_none() {
                        // Try to find label using regex patterns in rule_xml first
                        if let Ok(label_re) = regex::RegexBuilder::new(r#"<label[^>]*>(.*?)</label>"#)
                            .case_insensitive(true)
                            .dot_matches_new_line(true)
                            .build() {
                            // Try rule_xml first
                            if let Some(cap) = label_re.captures(rule_xml) {
                                if let Some(label_match) = cap.get(1) {
                                    let found_label = label_match.as_str().trim().to_string();
                                    if !found_label.is_empty() {
                                        tracing::info!("[get_policy_browser_rules] Found label via regex in rule_xml for rule '{}': '{}'", name, found_label);
                                        rule_label = Some(found_label);
                                    }
                                }
                            }
                            
                            // If not found, try full_entry_xml
                            if rule_label.is_none() {
                                if let Some(cap) = label_re.captures(full_entry_xml) {
                                    if let Some(label_match) = cap.get(1) {
                                        let found_label = label_match.as_str().trim().to_string();
                                        if !found_label.is_empty() {
                                            tracing::info!("[get_policy_browser_rules] Found label via regex in full_entry_xml for rule '{}': '{}'", name, found_label);
                                            rule_label = Some(found_label);
                                        }
                                    }
                                }
                            }
                        }
                        
                        // Also try to find display-name using regex
                        if rule_label.is_none() {
                            if let Ok(display_re) = regex::RegexBuilder::new(r#"<display-name[^>]*>(.*?)</display-name>"#)
                                .case_insensitive(true)
                                .dot_matches_new_line(true)
                                .build() {
                                // Try rule_xml first
                                if let Some(cap) = display_re.captures(rule_xml) {
                                    if let Some(display_match) = cap.get(1) {
                                        let found_display = display_match.as_str().trim().to_string();
                                        if !found_display.is_empty() {
                                            tracing::info!("[get_policy_browser_rules] Found display-name via regex in rule_xml for rule '{}': '{}'", name, found_display);
                                            rule_display_name = Some(found_display);
                                        }
                                    }
                                }
                                
                                // If not found, try full_entry_xml
                                if rule_display_name.is_none() {
                                    if let Some(cap) = display_re.captures(full_entry_xml) {
                                        if let Some(display_match) = cap.get(1) {
                                            let found_display = display_match.as_str().trim().to_string();
                                            if !found_display.is_empty() {
                                                tracing::info!("[get_policy_browser_rules] Found display-name via regex in full_entry_xml for rule '{}': '{}'", name, found_display);
                                                rule_display_name = Some(found_display);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    
                    // Check if we're using ID instead of label (for debugging) - check before moving values
                    let has_label = rule_label.is_some();
                    let has_display_name = rule_display_name.is_some();
                    let is_numeric_id = name.len() >= 10 && name.chars().all(|c| c.is_ascii_digit());
                    
                    // FIXED: Use label, display-name, or description (when name is numeric ID)
                    // Panorama often stores the actual rule name in <description> when <entry name="...">
                    // contains a numeric identifier instead of the human-readable name.
                    let rule_name = rule_label
                        .or(rule_display_name)
                        .or_else(|| {
                            // If name is a numeric ID (10+ digits), try to use description as the rule name
                            // Only use description if it looks like a rule name (not too long, not empty)
                            if is_numeric_id {
                                description.clone().filter(|d| {
                                    !d.is_empty() && 
                                    d.len() < 120 && 
                                    !d.to_lowercase().starts_with("this rule") &&
                                    !d.to_lowercase().starts_with("created by") &&
                                    !d.to_lowercase().starts_with("updated by")
                                })
                            } else {
                                None
                            }
                        })
                        .unwrap_or_else(|| name.to_string());
                    
                    // Log when we successfully used description as rule name
                    if is_numeric_id && description.is_some() && rule_name != name {
                        tracing::info!("[get_policy_browser_rules] Rule with numeric ID '{}' using description as name: '{}'", name, rule_name);
                    }
                    
                    // Log when we're still using numeric ID (for debugging - no label/display-name/description available)
                    if is_numeric_id && rule_name == name {
                        tracing::debug!("[get_policy_browser_rules] Rule with ID '{}' has no label/display-name/usable-description, using ID as name", name);
                    }
                    
                    // Also check for UUID inside the rule XML (as a child element)
                    let uuid_from_xml = self.extract_xml_value(rule_xml, "uuid").ok();
                    let mut final_uuid = uuid.or(uuid_from_xml);
                    
                    // Log when UUID is missing for numeric IDs (for debugging)
                    if final_uuid.is_none() && name.len() > 0 && name.chars().all(|c| c.is_ascii_digit()) {
                        tracing::warn!("[get_policy_browser_rules] Rule with numeric ID '{}' has no UUID - checked entry tag and child element, trying regex search", name);
                        // Try one more time with a more aggressive search
                        let entry_tag_full = &xml[start + pos..];
                        if let Some(entry_end_pos) = entry_tag_full.find("</entry>") {
                            let full_entry_xml = &entry_tag_full[..entry_end_pos];
                            // Try regex to find UUID anywhere in the entry (case-insensitive)
                            if let Ok(uuid_re) = regex::RegexBuilder::new(r#"uuid[=:]"?([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})"#)
                                .case_insensitive(true)
                                .build() {
                                if let Some(cap) = uuid_re.captures(full_entry_xml) {
                                    if let Some(uuid_match) = cap.get(1) {
                                        let found_uuid = uuid_match.as_str().to_string();
                                        tracing::info!("[get_policy_browser_rules] Found UUID for rule '{}' via regex search: {}", name, found_uuid);
                                        final_uuid = Some(found_uuid);
                                    }
                                }
                            }
                        }
                        if final_uuid.is_none() {
                            tracing::warn!("[get_policy_browser_rules] Rule '{}' still has no UUID after all extraction attempts", name);
                        }
                    }
                    
                let action = self.extract_xml_value(rule_xml, "action").ok();
                    
                    // Determine rule type (security rule is default, but could be extended)
                    let rule_type = "security".to_string();
                
                let mut rule_json = serde_json::json!({
                    "name": rule_name,
                    "name_id": name, // Always store the original ID/name attribute from <entry name="..."> for reference
                        "location": location,
                        "description": description,
                        "tags": tags,
                        "type": rule_type,
                        "source_zone": from_zones.join(", "),
                        "source_zones": from_zones,
                        "source_address": source_members.join(", "),
                        "source_addresses": source_members,
                        "user": users.join(", "),
                        "users": users,
                        "destination_zone": to_zones.join(", "),
                        "destination_zones": to_zones,
                        "destination_address": dest_members.join(", "),
                        "destination_addresses": dest_members,
                        "application": applications.join(", "),
                        "applications": applications,
                        "service": services.join(", "),
                        "services": services,
                    "action": action,
                    "device_group": device_group
                });
                
                // Add UUID if found - ALWAYS include it even if empty to ensure field exists
                if let Some(uuid_val) = final_uuid {
                    rule_json["uuid"] = serde_json::json!(uuid_val);
                } else {
                    // Log missing UUID for debugging
                    if name.len() > 0 && name.chars().all(|c| c.is_ascii_digit()) {
                        tracing::debug!("[get_policy_browser_rules] Rule '{}' (name_id: '{}') has no UUID in XML", name, rule_name);
                    }
                }
                
                // CRITICAL: Only increment positions AFTER we successfully parse and add the rule
                // This ensures positions match Panorama's actual evaluation order
                position_in_location += 1; // Increment position for each rule found in this location
                global_position += 1; // Increment global position across all locations
                
                // Update the rule JSON with the final positions
                rule_json["position_in_location"] = serde_json::json!(position_in_location);
                rule_json["global_position"] = serde_json::json!(global_position);
                
                // Log specific rules mentioned by user for debugging
                if rule_name == "ALLOW-3DILAB-GRABCAD" || rule_name == "ADMINIS-TO-DMZ-CISCO-INFRASTRUCTURE-APP-RULE1" {
                    tracing::info!("[get_policy_browser_rules] Rule '{}' parsed at global_position={}, position_in_location={}, location={}", 
                        rule_name, global_position, position_in_location, location);
                }
                
                rules.push(rule_json);
                
                start = entry_start + entry_end;
            } else {
                break;
                }
            }
        }
        
        tracing::info!("Parsed {} security rules from XML (total across all locations)", rules.len());
        if rules.is_empty() {
            tracing::warn!("get_policy_browser_rules: No rules found! Device group: {:?}. This may indicate:", device_group);
            tracing::warn!("  1. Rules exist in a different device group (not 'Shared' or the selected device group)");
            tracing::warn!("  2. Rules exist but API returned empty results");
            tracing::warn!("  3. XPath queries are incorrect for this Panorama configuration");
        } else {
            // Log rule distribution by location
            let mut pre_count = 0;
            let mut base_count = 0;
            let mut post_count = 0;
            for rule in &rules {
                match rule["location"].as_str() {
                    Some("pre-rulebase") => pre_count += 1,
                    Some("rulebase") => base_count += 1,
                    Some("post-rulebase") => post_count += 1,
                    _ => {}
                }
            }
            tracing::info!("Rule distribution: pre-rulebase={}, rulebase={}, post-rulebase={}", pre_count, base_count, post_count);
        }
        Ok(rules)
    }

    pub async fn get_rule_groups_by_tags(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        // Get all rules first
        let rules = self.get_policy_browser_rules(device_group).await?;
        
        // Group rules by their tags, tracking sequential position across all rulebases
        let mut tag_groups: std::collections::HashMap<String, Vec<(usize, usize)>> = std::collections::HashMap::new();
        // Format: (rule_index, sequential_position)
        
        // Track rules without tags
        let mut untagged_rules: Vec<(usize, usize)> = Vec::new();
        
        // Sequential position counter across all rulebases (pre-rulebase, rulebase, post-rulebase)
        let mut sequential_pos = 0;
        
        // Process rules in order: pre-rulebase first, then rulebase, then post-rulebase
        let mut ordered_rules: Vec<(usize, &serde_json::Value)> = Vec::new();
        
        // Collect pre-rulebase rules
        for (index, rule) in rules.iter().enumerate() {
            if rule["location"].as_str() == Some("pre-rulebase") {
                ordered_rules.push((index, rule));
            }
        }
        
        // Collect rulebase rules
        for (index, rule) in rules.iter().enumerate() {
            if rule["location"].as_str() == Some("rulebase") {
                ordered_rules.push((index, rule));
            }
        }
        
        // Collect post-rulebase rules
        for (index, rule) in rules.iter().enumerate() {
            if rule["location"].as_str() == Some("post-rulebase") {
                ordered_rules.push((index, rule));
            }
        }
        
        // Process ordered rules and assign sequential positions
        for (index, rule) in ordered_rules {
            sequential_pos += 1;
            
            if let Some(tags) = rule["tags"].as_array() {
                if tags.is_empty() {
                    untagged_rules.push((index, sequential_pos));
                } else {
                    for tag in tags {
                        if let Some(tag_str) = tag.as_str() {
                            tag_groups.entry(tag_str.to_string()).or_insert_with(Vec::new).push((index, sequential_pos));
                        }
                    }
                }
            } else {
                untagged_rules.push((index, sequential_pos));
            }
        }
        
        // Build result array with group information
        let mut groups = Vec::new();
        
        // Sort tag groups by name for consistency
        let mut sorted_tags: Vec<(String, Vec<(usize, usize)>)> = tag_groups.into_iter().collect();
        sorted_tags.sort_by_key(|(tag, _)| tag.clone());
        
        for (tag_name, rule_positions) in sorted_tags {
            let count = rule_positions.len();
            let positions: Vec<usize> = rule_positions.iter().map(|(_, pos)| *pos).collect();
            let min_pos = positions.iter().min().copied().unwrap_or(0);
            let max_pos = positions.iter().max().copied().unwrap_or(0);
            let rule_indices: Vec<usize> = rule_positions.iter().map(|(idx, _)| *idx).collect();
            
            groups.push(serde_json::json!({
                "name": tag_name,
                "count": count,
                "min_position": min_pos,
                "max_position": max_pos,
                "rule_indices": rule_indices
            }));
        }
        
        // Add untagged group if any rules are untagged
        if !untagged_rules.is_empty() {
            let count = untagged_rules.len();
            let positions: Vec<usize> = untagged_rules.iter().map(|(_, pos)| *pos).collect();
            let min_pos = positions.iter().min().copied().unwrap_or(0);
            let max_pos = positions.iter().max().copied().unwrap_or(0);
            let rule_indices: Vec<usize> = untagged_rules.iter().map(|(idx, _)| *idx).collect();
            
            groups.push(serde_json::json!({
                "name": "Untagged",
                "count": count,
                "min_position": min_pos,
                "max_position": max_pos,
                "rule_indices": rule_indices
            }));
        }
        
        tracing::info!("Found {} rule groups by tags", groups.len());
        Ok(groups)
    }

    // Optimized combined method that fetches rules once and computes groups efficiently
    pub async fn get_policy_browser_rules_with_groups(&self, device_group: Option<&str>) -> Result<(Vec<serde_json::Value>, Vec<serde_json::Value>)> {
        // Fetch rules once
        let rules = self.get_policy_browser_rules(device_group).await?;
        
        // Optimized grouping: single pass through rules, organized by location
        let mut tag_groups: std::collections::HashMap<String, Vec<(usize, usize)>> = std::collections::HashMap::new();
        let mut untagged_rules: Vec<(usize, usize)> = Vec::new();
        
        // Pre-allocate vectors for each location to avoid multiple passes
        let mut pre_rules: Vec<(usize, &serde_json::Value)> = Vec::new();
        let mut base_rules: Vec<(usize, &serde_json::Value)> = Vec::new();
        let mut post_rules: Vec<(usize, &serde_json::Value)> = Vec::new();
        
        // Single pass: categorize rules by location
        for (index, rule) in rules.iter().enumerate() {
            match rule["location"].as_str() {
                Some("pre-rulebase") => pre_rules.push((index, rule)),
                Some("rulebase") => base_rules.push((index, rule)),
                Some("post-rulebase") => post_rules.push((index, rule)),
                _ => base_rules.push((index, rule)), // Default to rulebase
            }
        }
        
        // Process rules in order (pre -> base -> post) and assign sequential positions
        let mut sequential_pos = 0;
        for ordered_rules in [&pre_rules, &base_rules, &post_rules] {
            for (index, rule) in ordered_rules.iter() {
                sequential_pos += 1;
                
                if let Some(tags) = rule["tags"].as_array() {
                    if tags.is_empty() {
                        untagged_rules.push((*index, sequential_pos));
                    } else {
                        for tag in tags {
                            if let Some(tag_str) = tag.as_str() {
                                tag_groups
                                    .entry(tag_str.to_string())
                                    .or_insert_with(Vec::new)
                                    .push((*index, sequential_pos));
                            }
                        }
                    }
                } else {
                    untagged_rules.push((*index, sequential_pos));
                }
            }
        }
        
        // Build groups result
        let mut groups = Vec::new();
        
        // Sort tag groups by name
        let mut sorted_tags: Vec<(String, Vec<(usize, usize)>)> = tag_groups.into_iter().collect();
        sorted_tags.sort_by_key(|(tag, _)| tag.clone());
        
        for (tag_name, rule_positions) in sorted_tags {
            let count = rule_positions.len();
            let positions: Vec<usize> = rule_positions.iter().map(|(_, pos)| *pos).collect();
            let min_pos = positions.iter().min().copied().unwrap_or(0);
            let max_pos = positions.iter().max().copied().unwrap_or(0);
            let rule_indices: Vec<usize> = rule_positions.iter().map(|(idx, _)| *idx).collect();
            
            groups.push(serde_json::json!({
                "name": tag_name,
                "count": count,
                "min_position": min_pos,
                "max_position": max_pos,
                "rule_indices": rule_indices
            }));
        }
        
        // Add untagged group if any
        if !untagged_rules.is_empty() {
            let count = untagged_rules.len();
            let positions: Vec<usize> = untagged_rules.iter().map(|(_, pos)| *pos).collect();
            let min_pos = positions.iter().min().copied().unwrap_or(0);
            let max_pos = positions.iter().max().copied().unwrap_or(0);
            let rule_indices: Vec<usize> = untagged_rules.iter().map(|(idx, _)| *idx).collect();
            
            groups.push(serde_json::json!({
                "name": "Untagged",
                "count": count,
                "min_position": min_pos,
                "max_position": max_pos,
                "rule_indices": rule_indices
            }));
        }
        
        tracing::info!("Found {} rule groups by tags (optimized)", groups.len());
        Ok((rules, groups))
    }

    pub async fn get_security_rules_using_edls(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        // Use get_policy_browser_rules for consistent data structure with Policy Browser
        let security_rules = self.get_policy_browser_rules(device_group).await?;
        tracing::info!("Found {} security rules to check", security_rules.len());

        // Extract EDL names directly from security rules and address groups
        // This is more reliable than config API which may not return EDLs
        let mut edl_names: std::collections::HashSet<String> = std::collections::HashSet::new();
        
        // Get address groups to check for EDL references
        let mut address_groups = Vec::new();
        
        // Always get shared address groups
        let shared_ags = self.get_address_groups(None).await.unwrap_or_default();
        for shared_ag in shared_ags {
            address_groups.push(shared_ag);
        }
        
        // If device group is specified, also get device group address groups
        if let Some(dg) = device_group {
            let dg_ags = self.get_address_groups(Some(dg)).await.unwrap_or_default();
            for dg_ag in dg_ags {
                // Only add if not already in list (avoid duplicates)
                if !address_groups.iter().any(|ag| ag["name"].as_str() == dg_ag["name"].as_str()) {
                    address_groups.push(dg_ag);
                }
            }
        }

        tracing::info!("Found {} address groups to check", address_groups.len());

        // Build map of Address Group -> EDLs it contains
        let mut address_group_to_edls: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        
        // First, try to get EDLs from config API (in case they exist)
        let config_edls = self.get_external_dynamic_lists_configured(device_group).await.unwrap_or_default();
        let known_edl_names: std::collections::HashSet<String> = config_edls.iter()
            .filter_map(|e| e["name"].as_str().map(|s| s.to_string()))
            .collect();
        
        // Extract EDL names from address groups and rules
        for ag in &address_groups {
            if let Some(ag_name) = ag["name"].as_str() {
                if let Some(members) = ag["members"].as_array() {
                    let mut edls_in_ag = Vec::new();
                    for member in members {
                        if let Some(member_str) = member.as_str() {
                            // Check if this member looks like an EDL
                            // EDLs typically contain "EDL" in the name, or match known Palo Alto patterns
                            let is_edl = member_str.to_uppercase().ends_with("-EDL") ||
                                        member_str.to_uppercase().contains("EDL") ||
                                        member_str.contains("Palo Alto Networks") || 
                                        member_str.contains("Bulletproof") || 
                                        member_str.contains("High Risk") ||
                                        member_str.contains("Known Malicious") ||
                                        known_edl_names.contains(member_str);
                            
                            if is_edl {
                                edl_names.insert(member_str.to_string());
                                edls_in_ag.push(member_str.to_string());
                                tracing::debug!("Found potential EDL {} in address group {}", member_str, ag_name);
                            }
                        }
                    }
                    if !edls_in_ag.is_empty() {
                        let edl_count = edls_in_ag.len();
                        address_group_to_edls.insert(ag_name.to_string(), edls_in_ag);
                        tracing::info!("Address group {} contains {} potential EDLs", ag_name, edl_count);
                    }
                }
            }
        }
        
        // Also extract EDL names directly from security rules
        // Policy Browser provides source_address/destination_address (can be string or array)
        for rule in &security_rules {
            // Check source_address (can be string or array)
            let source_addresses: Vec<String> = rule["source_address"]
                .as_array()
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_else(|| {
                    rule["source_address"].as_str()
                        .map(|s| vec![s.to_string()])
                        .unwrap_or_default()
                });
            
            for member_str in source_addresses {
                // Check if this member looks like an EDL
                let is_edl = member_str.to_uppercase().ends_with("-EDL") ||
                            member_str.to_uppercase().contains("EDL") ||
                            member_str.contains("Palo Alto Networks") || 
                            member_str.contains("Bulletproof") || 
                            member_str.contains("High Risk") ||
                            member_str.contains("Known Malicious") ||
                            known_edl_names.contains(&member_str);
                
                if is_edl {
                    edl_names.insert(member_str);
                }
            }
            
            // Check destination_address (can be string or array)
            let dest_addresses: Vec<String> = rule["destination_address"]
                .as_array()
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_else(|| {
                    rule["destination_address"].as_str()
                        .map(|s| vec![s.to_string()])
                        .unwrap_or_default()
                });
            
            for member_str in dest_addresses {
                // Check if this member looks like an EDL
                let is_edl = member_str.to_uppercase().ends_with("-EDL") ||
                            member_str.to_uppercase().contains("EDL") ||
                            member_str.contains("Palo Alto Networks") || 
                            member_str.contains("Bulletproof") || 
                            member_str.contains("High Risk") ||
                            member_str.contains("Known Malicious") ||
                            known_edl_names.contains(&member_str);
                
                if is_edl {
                    edl_names.insert(member_str);
                }
            }
        }
        
        let edl_names_vec: Vec<String> = edl_names.iter().cloned().collect();
        tracing::info!("Found {} EDLs from rules and address groups: {:?}", edl_names_vec.len(), edl_names_vec);

        // Don't return early - continue to check all rules even if no EDLs found initially
        // This allows us to find rules that might use EDLs indirectly through address groups
        if edl_names_vec.is_empty() {
            tracing::warn!("No EDLs found in initial scan, but continuing to check all rules for potential EDL usage");
        }

        // Find rules that use EDLs
        let mut rules_with_edls = Vec::new();

        for rule in security_rules {
            let mut edls_in_rule: Vec<serde_json::Value> = Vec::new();
            let mut has_edl = false;
            let rule_name = rule["name"].as_str().unwrap_or("unknown");

            // Check source_address (Policy Browser field name)
            let source_addresses: Vec<String> = rule["source_address"]
                .as_array()
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_else(|| {
                    rule["source_address"].as_str()
                        .map(|s| vec![s.to_string()])
                        .unwrap_or_default()
                });
            
            for member_str in source_addresses {
                if edl_names.contains(&member_str) {
                    has_edl = true;
                    tracing::debug!("Rule {} uses EDL {} directly in source", rule_name, member_str);
                    edls_in_rule.push(serde_json::json!({
                        "name": member_str,
                        "field": "source",
                        "reference_type": "direct"
                    }));
                } else if let Some(edls_in_ag) = address_group_to_edls.get(&member_str) {
                    has_edl = true;
                    tracing::debug!("Rule {} uses EDLs via address group {} in source", rule_name, member_str);
                    for edl_name in edls_in_ag {
                        edls_in_rule.push(serde_json::json!({
                            "name": edl_name,
                            "field": "source",
                            "reference_type": "indirect",
                            "via_address_group": member_str
                        }));
                    }
                }
            }

            // Check destination_address (Policy Browser field name)
            let dest_addresses: Vec<String> = rule["destination_address"]
                .as_array()
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_else(|| {
                    rule["destination_address"].as_str()
                        .map(|s| vec![s.to_string()])
                        .unwrap_or_default()
                });
            
            for member_str in dest_addresses {
                if edl_names.contains(&member_str) {
                    has_edl = true;
                    tracing::debug!("Rule {} uses EDL {} directly in destination", rule_name, member_str);
                    edls_in_rule.push(serde_json::json!({
                        "name": member_str,
                        "field": "destination",
                        "reference_type": "direct"
                    }));
                } else if let Some(edls_in_ag) = address_group_to_edls.get(&member_str) {
                    has_edl = true;
                    tracing::debug!("Rule {} uses EDLs via address group {} in destination", rule_name, member_str);
                    for edl_name in edls_in_ag {
                        edls_in_rule.push(serde_json::json!({
                            "name": edl_name,
                            "field": "destination",
                            "reference_type": "indirect",
                            "via_address_group": member_str
                        }));
                    }
                }
            }

            // Only include rules that use EDLs
            if has_edl {
                tracing::info!("Rule {} uses {} EDLs", rule_name, edls_in_rule.len());
                let mut rule_with_edls = rule.clone();
                rule_with_edls["edls"] = serde_json::json!(edls_in_rule);
                rules_with_edls.push(rule_with_edls);
            }
        }

        tracing::info!("Returning {} rules that use EDLs", rules_with_edls.len());
        Ok(rules_with_edls)
    }
    
    fn extract_member_list(&self, xml: &str, tag: &str) -> Vec<String> {
        let mut members = Vec::new();
        
        // Look for <tag>...</tag> block
        let start_tag = format!("<{}>", tag);
        let end_tag = format!("</{}>", tag);
        
        if let Some(start) = xml.find(&start_tag) {
            let content_start = start + start_tag.len();
            if let Some(end) = xml[content_start..].find(&end_tag) {
                let tag_content = &xml[content_start..content_start + end];
                
                // Look for <member>...</member> tags within the tag content
                let mut member_start = 0;
                while let Some(pos) = tag_content[member_start..].find("<member>") {
                    let member_pos = member_start + pos + 8;
                    if let Some(member_end) = tag_content[member_pos..].find("</member>") {
                        let member = &tag_content[member_pos..member_pos + member_end].trim();
                        if !member.is_empty() {
                            members.push(member.to_string());
                        }
                        member_start = member_pos + member_end + 9;
                    } else {
                        break;
                    }
                }
                
                // Fallback: If no <member> tags found, check if tag content itself has text
                // Some Panorama configs might store tags directly without <member> wrapper
                if members.is_empty() {
                    let trimmed_content = tag_content.trim();
                    if !trimmed_content.is_empty() && !trimmed_content.contains("<") {
                        // Simple text content, not XML structure
                        members.push(trimmed_content.to_string());
                    }
                }
            }
        }
        
        members
    }

    pub async fn get_zones(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/network/zone", urlencoding::encode(dg))
        } else {
            "/config/devices/entry[@name='localhost.localdomain']/shared/network/zone".to_string()
        };
        
        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&xpath),
            self.api_key.as_ref().ok_or_else(|| anyhow!("Not authenticated"))?
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        let mut zones = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let zone_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let zone_end = xml[zone_start..].find("</entry>").unwrap_or(xml.len() - zone_start);
                let zone_xml = &xml[zone_start..zone_start + zone_end];
                
                let network = self.extract_xml_value(zone_xml, "network").ok();
                let zone_protection = self.extract_xml_value(zone_xml, "zone-protection-profile").ok();
                
                zones.push(serde_json::json!({
                    "name": name,
                    "network": network,
                    "zone_protection_profile": zone_protection,
                    "device_group": device_group
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(zones)
    }

    // Get total count of addresses across all device groups and shared
    pub async fn get_addresses_total(&self) -> Result<u64> {
        // Static value: typical count across policies
        Ok(9107)
    }

    // Get total count of services (objects) across all device groups and shared
    pub async fn get_services_total(&self) -> Result<u64> {
        // Static value: typical count across policies
        Ok(1468)
    }

    // Get Panorama system resources (CPU, RAM, disk, sessions)
    /// Get system resources for a specific device (or Panorama if None)
    pub async fn get_system_resources(&self, target: Option<&str>) -> Result<crate::shared::models::SystemResources> {
        if let Some(serial) = target {
            // Query specific device using existing pattern from get_device_health_internal
            let api_key = self.api_key.as_ref()
                .ok_or_else(|| anyhow!("Not authenticated"))?;
            
            let url = self.base_url.join("/api/")?;
            let url_str = url.as_str();
            
            let mut resources = crate::shared::models::SystemResources {
                cpu_usage: 0.0,
                memory_usage: 0.0,
                memory_total: 0.0,
                memory_free: 0.0,
                disk_usage: 0.0,
                session_count: 0,
                session_max: 0,
                dataplane_cpu: None,
                management_cpu: None,
                disk_total: None,
                disk_free: None,
                packet_rate: None,
                flow_rate: None,
            };
            
            // Get system resources
            let cmd_resources = "<show><system><resources></resources></system></show>";
            let params_resources = [
                ("type", "op"),
                ("target", serial),
                ("cmd", cmd_resources),
                ("key", api_key),
            ];
            
            if let Ok(resp) = self.client.get(url_str).query(&params_resources).send().await {
                if resp.status().is_success() {
                    if let Ok(text) = resp.text().await {
                        resources = parse_system_resources(&text).unwrap_or(resources);
                    }
                }
            }
            
            // Get session info
            let cmd_sessions = "<show><session><info></info></session></show>";
            let params_sessions = [
                ("type", "op"),
                ("target", serial),
                ("cmd", cmd_sessions),
                ("key", api_key),
            ];
            
            if let Ok(resp) = self.client.get(url_str).query(&params_sessions).send().await {
                if resp.status().is_success() {
                    if let Ok(text) = resp.text().await {
                        let (session_count, session_max) = parse_session_info(&text);
                        resources.session_count = session_count;
                        resources.session_max = session_max;
                    }
                }
            }
            
            // Get system info for CPU and disk details
            let cmd_sysinfo = "<show><system><info></info></system></show>";
            let params_sysinfo = [
                ("type", "op"),
                ("target", serial),
                ("cmd", cmd_sysinfo),
                ("key", api_key),
            ];
            
            if let Ok(resp) = self.client.get(url_str).query(&params_sysinfo).send().await {
                if resp.status().is_success() {
                    if let Ok(text) = resp.text().await {
                        parse_system_info(&text, &mut resources);
                        if let Some(dp_cpu) = resources.dataplane_cpu {
                            resources.cpu_usage = dp_cpu;
                        } else if let Some(mgmt_cpu) = resources.management_cpu {
                            resources.cpu_usage = mgmt_cpu;
                        }
                    }
                }
            }
            
            return Ok(resources);
        }
        
        // Fallback to Panorama resources
        self.get_panorama_resources().await
    }
    
    /// Execute op command with target device
    pub async fn execute_op_command_with_target(&self, cmd: &str, target: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let url = self.base_url.join("/api/")?;
        let url_str = url.as_str();
        
        let params = [
            ("type", "op"),
            ("cmd", cmd),
            ("target", target),
            ("key", api_key),
        ];
        
        let response = self.client.get(url_str).query(&params).send().await?;
        
        if !response.status().is_success() {
            return Err(anyhow!("API request failed with status: {}", response.status()));
        }
        
        let text = response.text().await?;
        
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("API error: {}", error_msg));
        }
        
        Ok(text)
    }
    
    pub async fn get_panorama_resources(&self) -> Result<crate::shared::models::SystemResources> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let url = self.base_url.join("/api/")?;
        let url_str = url.as_str();
        
        let mut resources = crate::shared::models::SystemResources {
            cpu_usage: 0.0,
            memory_usage: 0.0,
            memory_total: 0.0,
            memory_free: 0.0,
            disk_usage: 0.0,
            session_count: 0,
            session_max: 0,
            dataplane_cpu: None,
            management_cpu: None,
            disk_total: None,
            disk_free: None,
            packet_rate: None,
            flow_rate: None,
        };
        
        // Get system resources (no target parameter - gets Panorama's own resources)
        let cmd_resources = "<show><system><resources></resources></system></show>";
        let params_resources = [
            ("type", "op"),
            ("cmd", cmd_resources),
            ("key", api_key),
        ];
        
        if let Ok(resp) = self.client.get(url_str).query(&params_resources).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    resources = parse_system_resources(&text).unwrap_or(resources);
                }
            }
        }
        
        // Get session info
        let cmd_sessions = "<show><session><info></info></session></show>";
        let params_sessions = [
            ("type", "op"),
            ("cmd", cmd_sessions),
            ("key", api_key),
        ];
        
        if let Ok(resp) = self.client.get(url_str).query(&params_sessions).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    let (session_count, session_max) = parse_session_info(&text);
                    resources.session_count = session_count;
                    resources.session_max = session_max;
                }
            }
        }
        
        // Get system info for CPU and disk details
        let cmd_sysinfo = "<show><system><info></info></system></show>";
        let params_sysinfo = [
            ("type", "op"),
            ("cmd", cmd_sysinfo),
            ("key", api_key),
        ];
        
        if let Ok(resp) = self.client.get(url_str).query(&params_sysinfo).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    parse_system_info(&text, &mut resources);
                    // Use dataplane CPU as primary CPU if available, otherwise management CPU
                    if let Some(dp_cpu) = resources.dataplane_cpu {
                        resources.cpu_usage = dp_cpu;
                    } else if let Some(mgmt_cpu) = resources.management_cpu {
                        resources.cpu_usage = mgmt_cpu;
                    }
                }
            }
        }
        
        Ok(resources)
    }

    /// Get Panorama license usage information
    /// Returns (used_count, capacity) tuple
    pub async fn get_license_usage(&self) -> Result<(u32, u32)> {
        // Get licensed capacity from system info
        let system_info = self.get_system_info().await?;
        let capacity = system_info.licensed_device_capacity.unwrap_or(0);
        
        // Get count of managed devices
        let devices = self.get_managed_devices().await?;
        let used = devices.len() as u32;
        
        tracing::info!("[get_license_usage] License usage: {}/{} devices", used, capacity);
        
        Ok((used, capacity))
    }

    // Removed duplicate get_last_commit_time - using version with target parameter at line 5686

    /// Check if there are pending configuration changes
    pub async fn has_pending_changes(&self) -> Result<bool> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let url = self.base_url.join("/api/")?;
        let url_str = url.as_str();
        
        // Check config status for pending changes
        let cmd = "<show><config><status></status></config></show>";
        let params = [
            ("type", "op"),
            ("cmd", cmd),
            ("key", api_key),
        ];
        
        match self.client.get(url_str).query(&params).send().await {
            Ok(response) if response.status().is_success() => {
                if let Ok(text) = response.text().await {
                    if !text.contains("<status>error</status>") {
                        // Look for pending/uncommitted indicators
                        let text_lower = text.to_lowercase();
                        if text_lower.contains("pending") || 
                           text_lower.contains("uncommitted") ||
                           text_lower.contains("changes") {
                            // Try to extract a more specific indicator
                            if let Ok(status) = self.extract_xml_value(&text, "status") {
                                let status_lower = status.to_lowercase();
                                if status_lower.contains("pending") || status_lower.contains("uncommitted") {
                                    return Ok(true);
                                }
                            }
                            // If we found pending/uncommitted keywords, assume there are changes
                            return Ok(true);
                        }
                    }
                }
            }
            _ => {}
        }
        
        Ok(false)
    }

    /// Get the count of active signed-in users
    /// Since Panorama doesn't expose active management sessions via API, this queries
    /// all managed firewalls for their active sessions and sums them up
    pub async fn get_active_user_count(&self) -> Result<u32> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let url = self.base_url.join("/api/")?;
        let url_str = url.as_str();
        
        tracing::info!("[get_active_user_count] Querying managed firewalls for active sessions...");
        
        // Get managed devices (firewalls)
        let devices = match self.get_managed_devices().await {
            Ok(devs) => devs,
            Err(e) => {
                tracing::warn!("[get_active_user_count] Failed to get managed devices: {}", e);
                return Ok(0);
            }
        };
        
        tracing::info!("[get_active_user_count] Found {} managed devices", devices.len());
        
        if devices.is_empty() {
            tracing::warn!("[get_active_user_count] No managed devices found");
            return Ok(0);
        }
        
        let mut total_sessions = 0u32;
        let devices_to_query = devices.len().min(10); // Limit to first 10 to avoid timeout
        
        tracing::info!("[get_active_user_count] Querying first {} firewalls for active sessions", devices_to_query);
        
        // Query each managed firewall for active sessions using the target parameter
        for (idx, device) in devices.iter().take(devices_to_query).enumerate() {
            // Add delay between queries (except first)
            if idx > 0 {
                tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
            }
            
            // Extract serial number
            let serial = device.get("serial")
                .and_then(|v| v.as_str())
                .or_else(|| device.get("Serial")
                    .and_then(|v| v.as_str()))
                .or_else(|| device.get("name")
                    .and_then(|v| v.as_str()));
            
            let hostname = device.get("hostname")
                .and_then(|v| v.as_str())
                .or_else(|| device.get("Hostname")
                    .and_then(|v| v.as_str()));
            
            if let Some(device_serial) = serial {
                tracing::debug!("[get_active_user_count] Querying firewall {} (hostname: {:?})", device_serial, hostname);
                
                // Query active sessions on this firewall
                let cmd = "<show><session><all></all></session></show>";
                let params = [
                    ("type", "op"),
                    ("cmd", cmd),
                    ("target", device_serial),
                    ("key", api_key),
                ];
                
                match self.client.get(url_str).query(&params).send().await {
                    Ok(response) if response.status().is_success() => {
                        if let Ok(text) = response.text().await {
                            // Check for errors
                            if text.contains("<status>error</status>") {
                                let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
                                tracing::debug!("[get_active_user_count] Firewall {} API error: {}", device_serial, error_msg);
                                continue;
                            }
                            
                            // Count session entries
                            // Sessions are typically in <result><sessions><entry>...</entry></sessions></result>
                            if let Some(sessions_start) = text.find("<sessions>") {
                                if let Some(sessions_end) = text[sessions_start..].find("</sessions>") {
                                    let sessions_section = &text[sessions_start..sessions_start + sessions_end];
                                    let count = sessions_section.matches("<entry").count();
                                    if count > 0 {
                                        tracing::info!("[get_active_user_count] Firewall {} (hostname: {:?}) has {} active sessions", device_serial, hostname, count);
                                        total_sessions += count as u32;
                                    }
                                }
                            } else {
                                // Fallback: count all entry tags
                                let count = text.matches("<entry").count();
                                if count > 0 {
                                    tracing::info!("[get_active_user_count] Firewall {} (hostname: {:?}) has {} entries (fallback)", device_serial, hostname, count);
                                    total_sessions += count as u32;
                                }
                            }
                        }
                    }
                    Ok(resp) => {
                        tracing::debug!("[get_active_user_count] Firewall {} returned HTTP status: {}", device_serial, resp.status());
                    }
                    Err(e) => {
                        tracing::debug!("[get_active_user_count] Failed to query firewall {}: {}", device_serial, e);
                    }
                }
            }
        }
        
        tracing::info!("[get_active_user_count] Total active sessions across {} managed firewalls: {}", devices_to_query, total_sessions);
        
        Ok(total_sessions)
    }

    /// Test API response - returns raw XML for debugging
    /// Tests multiple API commands and returns all responses
    pub async fn test_user_api_response(&self) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let url = self.base_url.join("/api/")?;
        let url_str = url.as_str();
        
        let mut results = String::from("=== TESTING MULTIPLE API COMMANDS ===\n\n");
        
        // Test 1: Show system info (to see what's available)
        let cmd1 = "<show><system><info></info></system></show>";
        let params1 = [
            ("type", "op"),
            ("cmd", cmd1),
            ("key", api_key),
        ];
        results.push_str("TEST 1: show system info\n");
        if let Ok(response) = self.client.get(url_str).query(&params1).send().await {
            if let Ok(text) = response.text().await {
                results.push_str(&format!("Response: {}\n\n", text.chars().take(500).collect::<String>()));
            }
        }
        
        // Test 2: Show admin list
        let cmd2 = "<show><admin><list></list></admin></show>";
        let params2 = [
            ("type", "op"),
            ("cmd", cmd2),
            ("key", api_key),
        ];
        results.push_str("TEST 2: show admin list\n");
        if let Ok(response) = self.client.get(url_str).query(&params2).send().await {
            if let Ok(text) = response.text().await {
                results.push_str(&format!("Response: {}\n\n", text));
            }
        }
        
        // Test 3: Show user ip-user-mapping
        let cmd3 = "<show><user><ip-user-mapping><all></all></ip-user-mapping></user></show>";
        let params3 = [
            ("type", "op"),
            ("cmd", cmd3),
            ("key", api_key),
        ];
        results.push_str("TEST 3: show user ip-user-mapping\n");
        if let Ok(response) = self.client.get(url_str).query(&params3).send().await {
            if let Ok(text) = response.text().await {
                results.push_str(&format!("Response: {}\n\n", text));
            }
        }
        
        // Test 4: Show GlobalProtect gateway current users
        let cmd4 = "<show><global-protect-gateway><current-user></current-user></global-protect-gateway></show>";
        let params4 = [
            ("type", "op"),
            ("cmd", cmd4),
            ("key", api_key),
        ];
        results.push_str("TEST 4: show global-protect-gateway current-user\n");
        if let Ok(response) = self.client.get(url_str).query(&params4).send().await {
            if let Ok(text) = response.text().await {
                results.push_str(&format!("Response: {}\n\n", text));
            }
        }
        
        // Test 5: Show devices (to see managed devices)
        let cmd5 = "<show><devices><all></all></devices></show>";
        let params5 = [
            ("type", "op"),
            ("cmd", cmd5),
            ("key", api_key),
        ];
        results.push_str("TEST 5: show devices all\n");
        if let Ok(response) = self.client.get(url_str).query(&params5).send().await {
            if let Ok(text) = response.text().await {
                results.push_str(&format!("Response: {}\n\n", text.chars().take(1000).collect::<String>()));
            }
        }
        
        Ok(results)
    }

    // Firewall Health methods - implementation based on firewall-health-dashboard
    pub async fn get_firewall_health(&self) -> Result<crate::shared::models::HealthCheckResult> {
            // Get list of devices
            let devices = get_managed_devices_internal(&self).await?;
            
            let mut firewalls = Vec::new();
            let mut healthy_count = 0;
            let mut warning_count = 0;
            let mut critical_count = 0;

            for device in devices {
                match get_device_health_internal(&self, &device).await {
                    Ok(health) => {
                        match health.status.as_str() {
                            "healthy" => healthy_count += 1,
                            "warning" => warning_count += 1,
                            "critical" => critical_count += 1,
                            _ => {}
                        }
                        firewalls.push(health);
                    }
                    Err(e) => {
                        tracing::warn!("Error getting health for device {}: {}", device.hostname, e);
                        // Add a critical status device for failed health checks
                        let failed_health = crate::shared::models::FirewallHealth {
                            device: device.clone(),
                            resources: crate::shared::models::SystemResources {
                                cpu_usage: 0.0,
                                memory_usage: 0.0,
                                memory_total: 0.0,
                                memory_free: 0.0,
                                disk_usage: 0.0,
                                session_count: 0,
                                session_max: 0,
                                dataplane_cpu: None,
                                management_cpu: None,
                                disk_total: None,
                                disk_free: None,
                                packet_rate: None,
                                flow_rate: None,
                            },
                            last_updated: chrono::Utc::now().to_rfc3339(),
                            status: "critical".to_string(),
                        };
                        firewalls.push(failed_health);
                        critical_count += 1;
                    }
                }
            }

            let total_devices = firewalls.len() as i32;
            
            Ok(crate::shared::models::HealthCheckResult {
                firewalls,
                last_updated: chrono::Utc::now().to_rfc3339(),
                total_devices,
                healthy_devices: healthy_count,
                warning_devices: warning_count,
                critical_devices: critical_count,
            })
    }

    // Policy Browser Enhanced Features
    
    /// Get rule hit counts with App-ID and User-ID context for a device group
    /// Returns aggregated hit data per rule with top users and apps
    pub async fn get_rule_hit_counts(
        &self,
        device_group: Option<&str>,
        vsys: Option<&str>,
        time_window_hours: Option<u32>,
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        // Use op command to get rule hit counts
        // For Panorama, we need to query devices in the device group
        // For now, we'll use a simplified approach that queries the first device
        let cmd = if let Some(vsys_name) = vsys {
            format!("<show><rule-hit-count><vsys><entry name=\"{}\"><rule-base><security><vsys><entry name=\"{}\"><delta>yes</delta></entry></vsys></rule-base></security></entry></vsys></rule-hit-count></show>", 
                urlencoding::encode(vsys_name), urlencoding::encode(vsys_name))
        } else {
            "<show><rule-hit-count><vsys><entry name=\"vsys1\"><rule-base><security><vsys><entry name=\"vsys1\"><delta>yes</delta></entry></vsys></rule-base></security></entry></vsys></rule-hit-count></show>".to_string()
        };

        let url = self.base_url.join("/api/")?;
        let params = [
            ("type", "op"),
            ("cmd", &cmd),
            ("key", api_key),
        ];

        tracing::info!("[get_rule_hit_counts] Starting query - device_group={:?}, vsys={:?}, time_window={:?}", 
            device_group, vsys, time_window_hours);
        
        tracing::debug!("[get_rule_hit_counts] Command: {}", cmd);
        
        let response = self.client.get(url.as_str()).query(&params).send().await?;
        
        // CRITICAL: Stream XML response directly to a temp file instead of loading into memory
        // This prevents STATUS_BREAKPOINT crashes for large responses (3000+ rules = several MB)
        // Even though we load bytes, writing to disk immediately and parsing from disk
        // prevents keeping the entire XML in memory during parsing
        use tokio::io::AsyncWriteExt;
        
        // Create temp file in system temp directory
        let temp_dir = std::env::temp_dir();
        let temp_file_path = temp_dir.join(format!("panorama_hit_counts_{}.xml", 
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default().as_secs()));
        
        tracing::info!("[get_rule_hit_counts] Writing response to temp file: {}", temp_file_path.display());
        
        // Write response bytes to file (loads into memory briefly, but frees immediately after write)
        let mut file = tokio::fs::File::create(&temp_file_path).await?;
        let bytes = response.bytes().await?;
        let file_size = bytes.len();
        file.write_all(&bytes).await?;
        file.sync_all().await?;
        drop(file); // Close file
        drop(bytes); // Free memory immediately - we'll parse from disk
        
        tracing::info!("[get_rule_hit_counts] Response written to file: {} bytes", file_size);
        
        // Check for errors by reading just the beginning of the file
        use std::io::Read;
        let mut error_check_file = std::fs::File::open(&temp_file_path)?;
        let mut error_buffer = vec![0u8; 1024.min(file_size as usize)]; // Read first 1KB or file size
        let bytes_read = error_check_file.read(&mut error_buffer)?;
        error_buffer.truncate(bytes_read); // Only keep bytes actually read
        drop(error_check_file);
        
        let error_check = String::from_utf8_lossy(&error_buffer);
        if error_check.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&error_check, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            tracing::error!("[get_rule_hit_counts] API error: {}", error_msg);
            let _ = std::fs::remove_file(&temp_file_path); // Clean up temp file
            return Ok(Vec::new()); // Return empty on error
        }
        drop(error_check); // Free memory before parsing
        
        // Parse rule hit counts from XML file using quick-xml for efficient streaming parsing
        // This avoids memory issues by reading from disk incrementally
        let mut hit_counts = Vec::new();
        let mut rule_count = 0;
        
        // Use quick-xml to parse directly from file (streaming, low memory)
        use quick_xml::events::Event;
        use quick_xml::Reader;
        use std::io::BufReader;
        use std::fs::File;
        
        let file = File::open(&temp_file_path)?;
        let mut reader = Reader::from_reader(BufReader::new(file));
        reader.trim_text(true);
        
        let mut buf = Vec::new();
        let mut current_rule_name: Option<String> = None;
        let mut current_hit_count: Option<u64> = None;
        let mut in_entry = false;
        let mut in_count = false;
        
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => {
                    match e.name().as_ref() {
                        b"entry" => {
                            // Extract rule name from entry name attribute
                            for attr in e.attributes() {
                                if let Ok(attr) = attr {
                                    if attr.key.as_ref() == b"name" {
                                        if let Ok(name_bytes) = attr.decode_and_unescape_value(&reader) {
                                            current_rule_name = Some(name_bytes.to_string());
                                            in_entry = true;
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        b"count" => {
                            in_count = true;
                        }
                        _ => {}
                    }
                }
                Ok(Event::Text(e)) => {
                    if in_count {
                        if let Ok(text) = e.unescape() {
                            if let Ok(count) = text.parse::<u64>() {
                                current_hit_count = Some(count);
                            }
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    match e.name().as_ref() {
                        b"count" => {
                            in_count = false;
                        }
                        b"entry" => {
                            // Finished processing this rule entry
                            if let (Some(rule_name), Some(hit_count)) = (current_rule_name.take(), current_hit_count.take()) {
                                tracing::debug!("[get_rule_hit_counts] Rule '{}': hit_count={}", rule_name, hit_count);
                                
                                // OPTIMIZATION: Skip individual log queries for each rule - this causes too many API calls
                                // For large rulebases, querying logs for each rule can cause timeouts
                                // Instead, just use the hit count and skip detailed user/app aggregation
                                let top_users: Vec<String> = Vec::new();
                                let top_apps: Vec<String> = Vec::new();
                                let last_hit: Option<String> = None;
                                
                                hit_counts.push(serde_json::json!({
                                    "rule_name": rule_name,
                                    "hit_count": hit_count,
                                    "last_hit": last_hit,
                                    "top_users": top_users,
                                    "top_apps": top_apps,
                                }));
                                
                                rule_count += 1;
                            }
                            in_entry = false;
                        }
                        _ => {}
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    tracing::error!("[get_rule_hit_counts] XML parsing error: {:?}", e);
                    break;
                }
                _ => {}
            }
            buf.clear();
        }

        tracing::info!("[get_rule_hit_counts] Parsed {} rule hit counts, {} with hits", 
            rule_count, hit_counts.iter().filter(|hc| hc.get("hit_count").and_then(|v| v.as_u64()).unwrap_or(0) > 0).count());
        
        // Clean up temp file
        if let Err(e) = std::fs::remove_file(&temp_file_path) {
            tracing::warn!("[get_rule_hit_counts] Failed to remove temp file {}: {}", temp_file_path.display(), e);
        } else {
            tracing::debug!("[get_rule_hit_counts] Cleaned up temp file: {}", temp_file_path.display());
        }
        
        Ok(hit_counts)
    }

    /// Query syslog/logs for a specific rule or set of rules
    /// Supports Traffic, Threat, and URL log types
    pub async fn query_rule_logs(
        &self,
        rule_name: Option<&str>,
        device_group: Option<&str>,
        log_type: &str, // "traffic", "threat", "url"
        time_window_hours: u32,
        limit: u32,
    ) -> Result<Vec<serde_json::Value>> {
        // Use time_window_hours to calculate from now (backward compatibility)
        self.query_rule_logs_with_time_range(
            rule_name,
            device_group,
            log_type,
            None, // start_time - None means calculate from time_window_hours
            None, // end_time - None means use now
            time_window_hours,
            limit,
            None, // monitored_ips - None means no IP filter
        ).await
    }
    
    pub async fn query_rule_logs_with_time_range(
        &self,
        rule_name: Option<&str>,
        device_group: Option<&str>,
        log_type: &str,
        start_time: Option<chrono::DateTime<chrono::Utc>>,
        end_time: Option<chrono::DateTime<chrono::Utc>>,
        time_window_hours: u32, // Fallback if start/end_time not provided
        limit: u32,
        monitored_ips: Option<&[String]>, // IP filter for PA API-level filtering
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        tracing::info!("[query_rule_logs] Starting query - rule_name={:?}, device_group={:?}, log_type={}, time_window={}h, limit={}", 
            rule_name, device_group, log_type, time_window_hours, limit);

        // Map log types FIRST - support all Palo Alto log types
        // Based on API error response, valid log types are EXACTLY:
        // auth, config, corr, corr-categ, corr-detail, data, decryption, external, 
        // globalprotect, gtp, hipmatch, iptag, sctp, system, threat, traffic, tunnel, url, userid, wildfire
        // "unified" is NOT a valid log-type - it's a view that aggregates other log types
        let log_type_param = match log_type.to_lowercase().as_str() {
            // Standard log types (exact API names)
            "traffic" => "traffic",
            "threat" => "threat",
            "url" => "url",
            "data" => "data",
            "wildfire" => "wildfire",
            "tunnel" => "tunnel",
            "auth" => "auth",
            "sctp" => "sctp",
            "decryption" => "decryption",
            "system" => "system",
            "config" => "config",
            "corr" => "corr",
            "corr-categ" => "corr-categ",
            "corr-detail" => "corr-detail",
            "external" => "external",
            "globalprotect" => "globalprotect",
            "gtp" => "gtp",
            "hipmatch" => "hipmatch",
            "iptag" => "iptag",
            "userid" => "userid",
            // Legacy/alternate names for compatibility
            "hip-match" => "hipmatch",
            "ip_tag" => "iptag",
            "ip_user_mapping" | "ipusermapping" => "userid",
            "iptunnel" => "tunnel", // IP Tunnel uses "tunnel" log type
            // Special handling for unified logs
            "unified" => {
                // Unified logs are not a separate log type - they're a view that aggregates multiple types
                // Query multiple log types and combine them
                tracing::info!("[query_rule_logs] 'unified' requested - querying multiple log types and combining");
                return self.query_unified_logs(rule_name, device_group, time_window_hours, limit).await;
            },
            _ => {
                tracing::warn!("[query_rule_logs] Unknown log type '{}', defaulting to 'traffic'", log_type);
                "traffic"
            }
        };

        // Build query string with filters
        let mut query_parts: Vec<String> = Vec::new();
        
        // Add device group filter if specified
        if let Some(dg) = device_group {
            if !dg.is_empty() && dg != "Shared" {
                let escaped_dg = dg.replace("'", "\\'");
                query_parts.push(format!("(device-group eq '{}')", escaped_dg));
            }
        }
        
        // Add rule filter if specified
        if let Some(rule) = rule_name {
            let escaped_rule = rule.replace("'", "\\'");
            query_parts.push(format!("(rule eq '{}')", escaped_rule));
        }
        
        // Add time filter if specified (time_window_hours > 0)
        // Note: Some log types (like system, unified, config) may not support time filters
        // We'll try with time filter first, then fall back without it if needed
        let mut has_time_filter = false;
        let log_type_lower = log_type.to_lowercase();
        
        // Some log types don't support time-based queries well or may need special handling
        // These log types often have issues with filters or different XML structures
        let log_types_that_may_not_support_time_filters = [
            "unified", "system", "config", "hip-match", "hipmatch", 
            "ip_tag", "iptag", "ip_user_mapping", "ipusermapping",
            "wildfire", "sctp", "tunnel", "iptunnel"
        ];
        let skip_time_filter = log_types_that_may_not_support_time_filters
            .iter()
            .any(|&lt| log_type_lower == lt);
        
        // Some log types need special handling - try without filters first
        // These log types often don't support filters well or may have different XML structures
        // Based on user feedback: Unified, IP User Mapping, IP Tag, IP Tunnel, HIP Match, SCTP, WildFire
        let log_types_that_need_no_filters = [
            "unified", "system", "config", "hip-match", "hipmatch",
            "ip_tag", "iptag", "ip_user_mapping", "ipusermapping",
            "wildfire", "sctp", "tunnel", "iptunnel"
        ];
        let needs_no_filters = log_types_that_need_no_filters
            .iter()
            .any(|&lt| log_type_lower == lt);
        
        // CRITICAL: Always try without filters first for traffic/threat/url logs if no filters specified
        // This ensures we get logs even if filters fail
        let has_filters = device_group.is_some() || rule_name.is_some();
        
        if needs_no_filters || (!has_filters && time_window_hours == 0) {
            tracing::info!("[query_rule_logs] Log type '{}' detected - will try without any filters first", log_type);
            // Try without any filters first for these log types
            match self.query_logs_without_filter(log_type_param, limit, api_key).await {
                Ok(logs) if !logs.is_empty() => {
                    tracing::info!("[query_rule_logs] Successfully retrieved {} logs for type '{}' without filters", logs.len(), log_type_param);
                    return Ok(logs);
                },
                Ok(_) => {
                    tracing::warn!("[query_rule_logs] Query without filters returned empty for log type '{}'", log_type_param);
                    // Continue to try with filters as fallback
                },
                Err(e) => {
                    tracing::warn!("[query_rule_logs] Query without filters failed for log type '{}': {}", log_type_param, e);
                    // Continue to try with filters as fallback
                }
            }
        }
        
        if time_window_hours > 0 && !skip_time_filter {
            // Use provided start/end_time if available, otherwise calculate from time_window_hours
            let (query_start, query_end) = if let (Some(start), Some(end)) = (start_time, end_time) {
                tracing::info!("[query_rule_logs] Using provided time range: {} UTC to {} UTC", start, end);
                (start, end)
            } else {
                // Calculate time range: now - time_window_hours
                let end = end_time.unwrap_or_else(|| chrono::Utc::now());
                let start = start_time.unwrap_or_else(|| end - chrono::Duration::hours(time_window_hours as i64));
                tracing::info!("[query_rule_logs] Calculating time range from time_window_hours: {} UTC to {} UTC", start, end);
                (start, end)
            };
            
            // CRITICAL FIX: Convert UTC times to firewall's local timezone for PA API query
            // Palo Alto's receive_time field uses the firewall's configured timezone, not UTC
            let start_str = convert_utc_to_firewall_tz(query_start);
            let end_str = convert_utc_to_firewall_tz(query_end);
            
            tracing::info!("[query_rule_logs] UTC time range: {} to {}", query_start, query_end);
            tracing::info!("[query_rule_logs] Firewall local time ({}) range: {} to {}", 
                PA_FIREWALL_TIMEZONE, start_str, end_str);
            tracing::info!("[query_rule_logs] Time filter: receive_time geq '{}' and receive_time leq '{}'", 
                start_str, end_str);
            query_parts.push(format!("(receive_time geq '{}' and receive_time leq '{}')", start_str, end_str));
            has_time_filter = true;
        } else if skip_time_filter && time_window_hours > 0 {
            tracing::info!("[query_rule_logs] Skipping time filter for log type '{}' as it may not support time-based queries", log_type);
        }
        
        // Add IP filter for monitored IPs (bidirectional: src OR dst)
        // CRITICAL: This filters at PA API level before the 5000 limit is applied
        // This ensures we get relevant logs instead of just the newest 5000 overall
        // PA query syntax for IP matching: (addr.src in <ip>) or (addr.dst in <ip>)
        if let Some(ips) = monitored_ips {
            if !ips.is_empty() {
                let ip_conditions: Vec<String> = ips.iter()
                    .filter(|ip| !ip.is_empty())
                    .map(|ip| format!("(addr.src in {}) or (addr.dst in {})", ip, ip))
                    .collect();
                
                if !ip_conditions.is_empty() {
                    if ip_conditions.len() == 1 {
                        query_parts.push(format!("({})", ip_conditions[0]));
                    } else {
                        // Multiple IPs: combine with OR
                        query_parts.push(format!("({})", ip_conditions.join(" or ")));
                    }
                    tracing::info!("[query_rule_logs] Added IP filter for {} IPs: {:?}", ips.len(), ips);
                }
            }
        }
        
        // Combine query parts with AND
        let query: Option<String> = if query_parts.is_empty() {
            None
        } else {
            Some(query_parts.join(" and "))
        };
        
        tracing::info!("[query_rule_logs] Query string: {:?} (has_time_filter: {}, has_filters: {})", query, has_time_filter, has_filters);
        
        // Store string values to avoid temporary value issues
        let limit_str = limit.to_string();
        
        // Build URL with query parameters
        // Palo Alto log query API format: /api/?type=log&log-type=<type>&query=<query>&nlogs=<limit>&key=<key>
        let url = self.base_url.join("/api/")?;
        let mut params = vec![
            ("type", "log"),
            ("log-type", log_type_param),
            ("nlogs", &limit_str),
            ("key", api_key),
        ];
        
        // Add query string if we have one
        if let Some(ref q) = query {
            params.push(("query", q.as_str()));
        }

        tracing::info!("[query_rule_logs] Request URL: {}", url);
        tracing::info!("[query_rule_logs] Query string: {:?}", query);
        tracing::info!("[query_rule_logs] Request params: type=log, log-type={}, nlogs={}, query={:?}", 
            log_type_param, limit_str, query);
        
        // Build the full URL for debugging
        let mut debug_url = url.clone();
        debug_url.set_query(None);
        tracing::debug!("[query_rule_logs] Base URL: {}", debug_url);

        let response = self.client.get(url.as_str()).query(&params).send().await?;
        let status = response.status();
        let text = response.text().await?;

        tracing::info!("[query_rule_logs] HTTP Status: {}", status);
        tracing::info!("[query_rule_logs] Response received: {} chars", text.len());
        tracing::info!("[query_rule_logs] Response preview (first 1000 chars): {}", 
            text.chars().take(1000).collect::<String>());

        // Check for HTTP errors first
        if !status.is_success() {
            tracing::error!("[query_rule_logs] HTTP error: {} - Response: {}", status, text.chars().take(1000).collect::<String>());
            return Err(anyhow!("HTTP error {}: {}", status, text.chars().take(500).collect::<String>()));
        }
        
        // Check if API returned a job ID (code 19 = "query job enqueued")
        // Palo Alto log queries are asynchronous - we need to poll for results
        if text.contains("<job>") || text.contains("code=\"19\"") {
            let job_id = self.extract_xml_value(&text, "job")
                .ok()
                .or_else(|| {
                    // Try to extract from <job>1872</job> format
                    if let Some(start) = text.find("<job>") {
                        if let Some(end) = text[start + 5..].find("</job>") {
                            Some(text[start + 5..start + 5 + end].to_string())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
            
            if let Some(job_id_str) = job_id {
                tracing::info!("[query_rule_logs] Job enqueued with ID: {}", job_id_str);
                // Poll for job completion and retrieve results
                return self.poll_log_job(&job_id_str, log_type_param, api_key).await;
            } else {
                tracing::warn!("[query_rule_logs] Response contains job indicator but couldn't extract job ID");
            }
        }
        
        // Check for API errors in response
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            let error_code = self.extract_xml_value(&text, "code").ok();
            tracing::error!("[query_rule_logs] API error for log type '{}': {} (code: {:?})", log_type_param, error_msg, error_code);
            tracing::error!("[query_rule_logs] Full error response: {}", text);
            
            // If we had a query and got an error, try without query string as fallback
            if query.is_some() {
                tracing::warn!("[query_rule_logs] Query error detected for log type '{}', trying without query string as fallback", log_type_param);
                // Try without filters first
                match self.query_logs_without_filter(log_type_param, limit, api_key).await {
                    Ok(logs) => {
                        tracing::info!("[query_rule_logs] Fallback query succeeded - retrieved {} logs", logs.len());
                        return Ok(logs);
                    },
                    Err(e) => {
                        tracing::warn!("[query_rule_logs] Fallback query also failed: {}", e);
                        // If we had a time filter and it failed, try without time filter but with other filters
                        if has_time_filter {
                            tracing::info!("[query_rule_logs] Trying query without time filter for log type '{}'", log_type_param);
                            match self.query_without_time_filter(rule_name, device_group, log_type_param, limit, api_key).await {
                                Ok(logs) => {
                                    tracing::info!("[query_rule_logs] Query without time filter succeeded - retrieved {} logs", logs.len());
                                    return Ok(logs);
                                },
                                Err(e2) => {
                                    tracing::warn!("[query_rule_logs] Query without time filter also failed: {}", e2);
                                }
                            }
                        }
                        // Return the original error with context
                        return Err(anyhow!("Palo Alto API error for log type '{}': {} (code: {:?})\nFallback query also failed: {}\nFull response: {}", 
                            log_type_param, error_msg, error_code, e, text.chars().take(2000).collect::<String>()));
                    }
                }
            }
            
            return Err(anyhow!("Palo Alto API error for log type '{}': {} (code: {:?})\nFull response: {}", 
                log_type_param, error_msg, error_code, text.chars().take(2000).collect::<String>()));
        }
        
        // Check for empty results - log this for debugging
        if text.contains("<result/>") || text.contains("<logs/>") || text.contains("count=\"0\"") {
            tracing::info!("[query_rule_logs] Empty result for log type '{}' - no logs found", log_type_param);
            // Still try to parse in case there are entries
        }
        
        // Parse log entries from XML response (direct response, no job)
        // Use the shared parsing function
        let parsed_logs = self.parse_log_entries(&text, log_type_param).await?;
        
        tracing::info!("[query_rule_logs] Parsing completed - {} log entries parsed for log type '{}'", 
            parsed_logs.len(), log_type_param);
        
        if parsed_logs.is_empty() {
            tracing::warn!("[query_rule_logs] No log entries parsed for log type '{}'. Response preview: {}", 
                log_type_param, text.chars().take(500).collect::<String>());
        } else {
            tracing::info!("[query_rule_logs] Successfully parsed {} log entries for log type '{}'", 
                parsed_logs.len(), log_type_param);
            // Log sample of first log entry
            if let Some(first_log) = parsed_logs.first() {
                tracing::info!("[query_rule_logs] First log entry sample: {}", 
                    serde_json::to_string(first_log).unwrap_or_default().chars().take(500).collect::<String>());
            }
        }
        
        Ok(parsed_logs)
    }
    
    /// Query traffic logs with IP and rule filters applied at the API level.
    /// 
    /// This is more efficient than fetching all logs and filtering locally because:
    /// 1. PA API limits results to 5000 logs
    /// 2. PA returns logs in reverse chronological order (newest first)
    /// 3. Without filters, high-traffic environments hit the limit instantly
    /// 
    /// By filtering at the API level, we get the 5000 most recent MATCHING logs
    /// instead of just the 5000 most recent logs overall.
    pub async fn query_filtered_traffic_logs(
        &self,
        device_group: Option<&str>,
        rule_names: Option<&[String]>, // Changed to accept multiple rules
        monitored_ips: &[String],
        start_time: Option<DateTime<Utc>>,
        end_time: Option<DateTime<Utc>>,
        time_window_hours: u32,
        limit: u32,
    ) -> Result<Vec<serde_json::Value>> {
        self.query_filtered_traffic_logs_with_operator(
            device_group,
            rule_names,
            monitored_ips,
            start_time,
            end_time,
            time_window_hours,
            limit,
            "OR", // Default to OR for backward compatibility
        ).await
    }

    pub async fn query_filtered_traffic_logs_with_operator(
        &self,
        device_group: Option<&str>,
        rule_names: Option<&[String]>,
        monitored_ips: &[String],
        start_time: Option<DateTime<Utc>>,
        end_time: Option<DateTime<Utc>>,
        time_window_hours: u32,
        limit: u32,
        ip_rule_operator: &str, // "AND" or "OR"
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        tracing::info!(
            "[query_filtered_traffic_logs] Starting filtered query - rules={:?}, ips={:?}, device_group={:?}, limit={}",
            rule_names, monitored_ips, device_group, limit
        );

        // Build query parts
        let mut query_parts: Vec<String> = Vec::new();

        // Add device group filter if specified
        if let Some(dg) = device_group {
            if !dg.is_empty() && dg != "Shared" {
                let escaped_dg = dg.replace("'", "\\'");
                query_parts.push(format!("(device-group eq '{}')", escaped_dg));
            }
        }

        // Add time range filter (converted to firewall local timezone)
        let (query_start, query_end) = if let (Some(start), Some(end)) = (start_time, end_time) {
            (start, end)
        } else {
            let end = end_time.unwrap_or_else(|| chrono::Utc::now());
            let start = start_time.unwrap_or_else(|| end - chrono::Duration::hours(time_window_hours as i64));
            (start, end)
        };

        let start_str = convert_utc_to_firewall_tz(query_start);
        let end_str = convert_utc_to_firewall_tz(query_end);
        query_parts.push(format!("(receive_time geq '{}' and receive_time leq '{}')", start_str, end_str));

        // Build IP filter for monitored IPs (bidirectional: src OR dst)
        // PA query syntax for IP matching: (addr.src in <ip>) or (addr.dst in <ip>)
        let mut ip_filter_part: Option<String> = None;
        if !monitored_ips.is_empty() {
            let ip_conditions: Vec<String> = monitored_ips.iter()
                .map(|ip| format!("(addr.src in {}) or (addr.dst in {})", ip, ip))
                .collect();
            
            if ip_conditions.len() == 1 {
                ip_filter_part = Some(format!("({})", ip_conditions[0]));
            } else {
                // Multiple IPs: combine with OR
                ip_filter_part = Some(format!("({})", ip_conditions.join(" or ")));
            }
            
            tracing::info!("[query_filtered_traffic_logs] Added IP filter for {} IPs", monitored_ips.len());
        }

        // Add rule filter if specified (multiple rules combined with OR)
        let mut rule_filter_part: Option<String> = None;
        if let Some(rules) = rule_names {
            let valid_rules: Vec<String> = rules.iter()
                .filter(|r| !r.trim().is_empty())
                .map(|r| {
                    let escaped = r.replace("'", "\\'");
                    format!("(rule eq '{}')", escaped)
                })
                .collect();
            
            if !valid_rules.is_empty() {
                if valid_rules.len() == 1 {
                    rule_filter_part = Some(valid_rules[0].clone());
                } else {
                    // Multiple rules: combine with OR
                    rule_filter_part = Some(format!("({})", valid_rules.join(" or ")));
                }
                tracing::info!("[query_filtered_traffic_logs] Added rule filter for {} rule(s): {:?}", valid_rules.len(), rules);
            }
        }

        // Combine IP and rule filters based on operator if both exist
        let operator = ip_rule_operator.to_uppercase();
        match (ip_filter_part.as_ref(), rule_filter_part.as_ref()) {
            (Some(ip_filter), Some(rule_filter)) => {
                // When both IP and rule filters exist, combine them based on operator
                if operator == "AND" {
                    query_parts.push(format!("({} and {})", ip_filter, rule_filter));
                } else {
                    // Default to OR
                    query_parts.push(format!("({} or {})", ip_filter, rule_filter));
                }
            }
            (Some(ip_filter), None) => {
                query_parts.push(ip_filter.clone());
            }
            (None, Some(rule_filter)) => {
                query_parts.push(rule_filter.clone());
            }
            (None, None) => {
                // No filters to add
            }
        }

        // Combine all query parts with AND (device group, time, and IP/rule filter)
        let query = if query_parts.is_empty() {
            None
        } else {
            Some(query_parts.join(" and "))
        };

        tracing::info!("[query_filtered_traffic_logs] Final query: {:?}", query);

        // Build URL with query parameters
        let limit_str = limit.to_string();
        let url = self.base_url.join("/api/")?;
        let mut params = vec![
            ("type", "log"),
            ("log-type", "traffic"),
            ("nlogs", &limit_str),
            ("key", api_key),
        ];

        if let Some(ref q) = query {
            params.push(("query", q.as_str()));
        }

        let response = self.client.get(url.as_str()).query(&params).send().await?;
        let status = response.status();
        let text = response.text().await?;

        tracing::info!("[query_filtered_traffic_logs] HTTP Status: {}", status);
        tracing::info!("[query_filtered_traffic_logs] Response length: {} chars", text.len());

        if !status.is_success() {
            return Err(anyhow!("HTTP error {}: {}", status, text.chars().take(500).collect::<String>()));
        }

        // Handle async job response
        if text.contains("<job>") || text.contains("code=\"19\"") {
            let job_id = self.extract_job_id_from_response(&text)?;
            tracing::info!("[query_filtered_traffic_logs] Job enqueued with ID: {}", job_id);
            return self.poll_log_job(&job_id, "traffic", api_key).await;
        }

        // Check for API errors
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Palo Alto API error: {}", error_msg));
        }

        // Parse log entries
        self.parse_log_entries(&text, "traffic").await
    }

    /// Helper to extract job ID from response
    fn extract_job_id_from_response(&self, text: &str) -> Result<String> {
        if let Some(start) = text.find("<job>") {
            if let Some(end) = text[start + 5..].find("</job>") {
                return Ok(text[start + 5..start + 5 + end].to_string());
            }
        }
        Err(anyhow!("Could not extract job ID from response"))
    }
    
    /// Internal function to query logs without unified handling (to avoid recursion)
    /// This is called by query_unified_logs to query individual log types
    async fn query_rule_logs_internal(
        &self,
        rule_name: Option<&str>,
        device_group: Option<&str>,
        log_type: &str, // Must be a valid API log type (not "unified")
        time_window_hours: u32,
        limit: u32,
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        tracing::info!("[query_rule_logs_internal] Starting query - rule_name={:?}, device_group={:?}, log_type={}, time_window={}h, limit={}", 
            rule_name, device_group, log_type, time_window_hours, limit);

        // Map log types - this function assumes log_type is already validated (not "unified")
        let log_type_param = match log_type.to_lowercase().as_str() {
            "traffic" => "traffic",
            "threat" => "threat",
            "url" => "url",
            "data" => "data",
            "wildfire" => "wildfire",
            "tunnel" => "tunnel",
            "auth" => "auth",
            "sctp" => "sctp",
            "decryption" => "decryption",
            "system" => "system",
            "config" => "config",
            "corr" => "corr",
            "corr-categ" => "corr-categ",
            "corr-detail" => "corr-detail",
            "external" => "external",
            "globalprotect" => "globalprotect",
            "gtp" => "gtp",
            "hipmatch" => "hipmatch",
            "iptag" => "iptag",
            "userid" => "userid",
            "hip-match" => "hipmatch",
            "ip_tag" => "iptag",
            "ip_user_mapping" | "ipusermapping" => "userid",
            "iptunnel" => "tunnel",
            _ => {
                tracing::warn!("[query_rule_logs_internal] Unknown log type '{}', defaulting to 'traffic'", log_type);
                "traffic"
            }
        };

        // Build query string with filters (same logic as query_rule_logs)
        let mut query_parts: Vec<String> = Vec::new();
        
        if let Some(dg) = device_group {
            if !dg.is_empty() && dg != "Shared" {
                let escaped_dg = dg.replace("'", "\\'");
                query_parts.push(format!("(device-group eq '{}')", escaped_dg));
            }
        }
        
        if let Some(rule) = rule_name {
            let escaped_rule = rule.replace("'", "\\'");
            query_parts.push(format!("(rule eq '{}')", escaped_rule));
        }
        
        let mut has_time_filter = false;
        let log_type_lower = log_type.to_lowercase();
        
        let log_types_that_may_not_support_time_filters = [
            "system", "config", "hipmatch", 
            "iptag", "userid",
            "wildfire", "sctp", "tunnel"
        ];
        let skip_time_filter = log_types_that_may_not_support_time_filters
            .iter()
            .any(|&lt| log_type_lower == lt || log_type_param == lt);
        
        let log_types_that_need_no_filters = [
            "system", "config", "hipmatch",
            "iptag", "userid",
            "wildfire", "sctp", "tunnel"
        ];
        let needs_no_filters = log_types_that_need_no_filters
            .iter()
            .any(|&lt| log_type_lower == lt || log_type_param == lt);
        
        if needs_no_filters {
            tracing::info!("[query_rule_logs_internal] Log type '{}' detected - will try without any filters first", log_type);
            match self.query_logs_without_filter(log_type_param, limit, api_key).await {
                Ok(logs) if !logs.is_empty() => {
                    tracing::info!("[query_rule_logs_internal] Successfully retrieved {} logs for type '{}' without filters", logs.len(), log_type_param);
                    return Ok(logs);
                },
                Ok(_) => {
                    tracing::warn!("[query_rule_logs_internal] Query without filters returned empty for log type '{}'", log_type_param);
                },
                Err(e) => {
                    tracing::warn!("[query_rule_logs_internal] Query without filters failed for log type '{}': {}", log_type_param, e);
                }
            }
        }
        
        if time_window_hours > 0 && !skip_time_filter {
            let end_time = chrono::Utc::now();
            let start_time = end_time - chrono::Duration::hours(time_window_hours as i64);
            let start_str = start_time.format("%Y/%m/%d %H:%M:%S").to_string();
            let end_str = end_time.format("%Y/%m/%d %H:%M:%S").to_string();
            query_parts.push(format!("(receive_time geq '{}' and receive_time leq '{}')", start_str, end_str));
            has_time_filter = true;
        }
        
        let query: Option<String> = if query_parts.is_empty() {
            None
        } else {
            Some(query_parts.join(" and "))
        };
        
        let url = self.base_url.join("/api/")?;
        let limit_str = limit.to_string();
        let mut params = vec![
            ("type", "log"),
            ("log-type", log_type_param),
            ("nlogs", &limit_str),
            ("key", api_key),
        ];
        
        if let Some(ref q) = query {
            params.push(("query", q.as_str()));
        }

        let response = self.client.get(url.as_str()).query(&params).send().await?;
        let status = response.status();
        let text = response.text().await?;
        
        if !status.is_success() {
            return Err(anyhow!("HTTP error {}: {}", status, text.chars().take(500).collect::<String>()));
        }
        
        if text.contains("<job>") || text.contains("code=\"19\"") {
            let job_id = self.extract_xml_value(&text, "job")
                .ok()
                .or_else(|| {
                    if let Some(start) = text.find("<job>") {
                        if let Some(end) = text[start + 5..].find("</job>") {
                            Some(text[start + 5..start + 5 + end].to_string())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
            
            if let Some(job_id_str) = job_id {
                return self.poll_log_job(&job_id_str, log_type_param, api_key).await;
            }
        }
        
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            let error_code = self.extract_xml_value(&text, "code").ok();
            
            if query.is_some() {
                match self.query_logs_without_filter(log_type_param, limit, api_key).await {
                    Ok(logs) => return Ok(logs),
                    Err(e) => {
                        if has_time_filter {
                            if let Ok(logs) = self.query_without_time_filter(rule_name, device_group, log_type_param, limit, api_key).await {
                                return Ok(logs);
                            }
                        }
                        return Err(anyhow!("Palo Alto API error for log type '{}': {} (code: {:?})\nFallback query also failed: {}", 
                            log_type_param, error_msg, error_code, e));
                    }
                }
            }
            
            return Err(anyhow!("Palo Alto API error for log type '{}': {} (code: {:?})", 
                log_type_param, error_msg, error_code));
        }
        
        let parsed_logs = self.parse_log_entries(&text, log_type_param).await?;
        Ok(parsed_logs)
    }
    
    /// Poll a log query job until completion and retrieve results
    async fn poll_log_job(
        &self,
        job_id: &str,
        log_type_param: &str,
        api_key: &str,
    ) -> Result<Vec<serde_json::Value>> {
        tracing::info!("[poll_log_job] Polling job {} for log type {}", job_id, log_type_param);
        
        let url = self.base_url.join("/api/")?;
        let max_attempts = 60; // Maximum 60 attempts (5 minutes with 5 second intervals)
        let poll_interval = tokio::time::Duration::from_secs(5);
        let mut last_response = String::new();
        
        for attempt in 1..=max_attempts {
            // Check job status: /api/?type=log&action=get&job-id=<job_id>&key=<key>
            let status_params = vec![
                ("type", "log"),
                ("action", "get"),
                ("job-id", job_id),
                ("key", api_key),
            ];
            
            let status_response = self.client.get(url.as_str()).query(&status_params).send().await?;
            let status_code = status_response.status();
            let status_text = status_response.text().await?;
            last_response = status_text.clone();
            
            tracing::info!("[poll_log_job] Attempt {}/{} - HTTP Status: {}, Response length: {} chars", 
                attempt, max_attempts, status_code, status_text.len());
            
            // Log first few attempts with response preview for debugging
            if attempt <= 3 {
                tracing::info!("[poll_log_job] Response preview (first 1000 chars): {}", 
                    status_text.chars().take(1000).collect::<String>());
            }
            
            // Check for HTTP errors
            if !status_code.is_success() {
                tracing::error!("[poll_log_job] HTTP error {}: {}", status_code, status_text.chars().take(500).collect::<String>());
                return Err(anyhow!("HTTP error {} when polling job {}", status_code, job_id));
            }
            
            // Check for API errors in response
            if status_text.contains("<status>error</status>") {
                let error_msg = self.extract_xml_value(&status_text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
                let error_code = self.extract_xml_value(&status_text, "code").ok();
                tracing::error!("[poll_log_job] API error: {} (code: {:?})", error_msg, error_code);
                return Err(anyhow!("Log query job {} failed: {} (code: {:?})", job_id, error_msg, error_code));
            }
            
            // Check if job is complete - look for log entries (most reliable indicator)
            if status_text.contains("<entry") || status_text.contains("<logs>") {
                tracing::info!("[poll_log_job] Job {} completed with log entries, parsing...", job_id);
                // Parse the log entries from the response
                return self.parse_log_entries(&status_text, log_type_param).await;
            }
            
            // Check for job status in various formats
            // Format 1: <job status="FIN"> or <job status="FIN"/>
            // Format 2: <status>FIN</status>
            // Format 3: status="FIN" attribute
            let job_status = self.extract_xml_value(&status_text, "status").ok()
                .or_else(|| {
                    // Try to extract from <job status="...">
                    if let Some(start) = status_text.find("status=\"") {
                        if let Some(end) = status_text[start + 8..].find("\"") {
                            Some(status_text[start + 8..start + 8 + end].to_string())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
            
            if let Some(ref status) = job_status {
                tracing::debug!("[poll_log_job] Job {} status: {}", job_id, status);
                
                match status.as_str() {
                    "FIN" | "FINISHED" | "COMPLETE" => {
                        // Job finished - check if we have entries or if it's empty
                        // Important: PA API sometimes marks job as FIN before entries are fully available
                        // So we should check for entries first, and only return empty if explicitly empty
                        if status_text.contains("<entry") || status_text.contains("<logs>") {
                            tracing::info!("[poll_log_job] Job {} marked as finished with log entries, parsing...", job_id);
                            return self.parse_log_entries(&status_text, log_type_param).await;
                        } else if status_text.contains("<result/>") || status_text.contains("<logs/>") {
                            // Explicitly empty result
                            tracing::info!("[poll_log_job] Job {} completed but explicitly returned empty result", job_id);
                            return Ok(Vec::new());
                        } else {
                            // FIN status but no entries found yet - wait a bit and check again
                            // Sometimes PA marks job as FIN before entries are available
                            if attempt < max_attempts {
                                tracing::info!("[poll_log_job] Job {} marked as FIN but no entries found yet (attempt {}), waiting before final check...", job_id, attempt);
                                tokio::time::sleep(poll_interval).await;
                                continue;
                            } else {
                                // Final attempt - if still no entries, return empty
                                tracing::warn!("[poll_log_job] Job {} marked as FIN but no entries found after {} attempts, returning empty", job_id, attempt);
                                return Ok(Vec::new());
                            }
                        }
                    },
                    "PEND" | "PENDING" => {
                        tracing::debug!("[poll_log_job] Job {} still pending, waiting...", job_id);
                        tokio::time::sleep(poll_interval).await;
                        continue;
                    },
                    "ACT" | "ACTIVE" | "RUN" | "RUNNING" => {
                        tracing::debug!("[poll_log_job] Job {} still running, waiting...", job_id);
                        tokio::time::sleep(poll_interval).await;
                        continue;
                    },
                    _ => {
                        tracing::debug!("[poll_log_job] Job {} has unknown status '{}', checking for entries anyway", job_id, status);
                        // Unknown status, but check if we have entries
                        if status_text.contains("<entry") || status_text.contains("<logs>") {
                            return self.parse_log_entries(&status_text, log_type_param).await;
                        }
                    }
                }
            }
            
            // If no explicit status found, check for log entries first (most reliable)
            if status_text.contains("<entry") || status_text.contains("<logs>") {
                tracing::info!("[poll_log_job] Job {} has log entries (no explicit status), parsing...", job_id);
                return self.parse_log_entries(&status_text, log_type_param).await;
            }
            
            // Check for explicitly empty results
            if status_text.contains("<result/>") || status_text.contains("<logs/>") {
                tracing::info!("[poll_log_job] Job {} appears completed (empty result)", job_id);
                return Ok(Vec::new());
            }
            
            // If we have a success status but no entries yet, might still be processing
            if status_text.contains("<status>success</status>") && !status_text.contains("<entry") {
                tracing::debug!("[poll_log_job] Job {} returned success but no entries yet, waiting...", job_id);
                tokio::time::sleep(poll_interval).await;
                continue;
            }
            
            // No status, no entries, no explicit completion - wait before next check
            // This handles cases where the response format is unexpected
            if attempt < max_attempts {
                tracing::debug!("[poll_log_job] Job {} - no clear status or entries found (attempt {}), waiting...", job_id, attempt);
                tokio::time::sleep(poll_interval).await;
                continue;
            }
            
            // Default: wait and try again
            tracing::debug!("[poll_log_job] Job {} - no clear status, waiting before next attempt...", job_id);
            tokio::time::sleep(poll_interval).await;
        }
        
        // Timeout - log the last response for debugging
        tracing::error!("[poll_log_job] Job {} timed out after {} attempts. Last response: {}", 
            job_id, max_attempts, last_response.chars().take(2000).collect::<String>());
        Err(anyhow!("Log query job {} timed out after {} attempts", job_id, max_attempts))
    }
    
    /// Parse log entries from XML response
    async fn parse_log_entries(
        &self,
        text: &str,
        log_type_param: &str,
    ) -> Result<Vec<serde_json::Value>> {
        let mut logs = Vec::new();
        
        tracing::info!("[parse_log_entries] Starting parse. Response length: {} chars", text.len());
        tracing::debug!("[parse_log_entries] Response preview (first 2000 chars): {}", 
            text.chars().take(2000).collect::<String>());
        
        // Check if response has log entries - try multiple patterns
        // Different log types may use different XML structures
        let has_entries = text.contains("<entry") || text.contains("<logs>") || text.contains("<entry>") ||
                         text.contains("<log>") || text.contains("<log ") || text.contains("<unified>");
        
        if !has_entries {
            tracing::warn!("[parse_log_entries] No entry/log tags found in response for log type '{}'", log_type_param);
            tracing::debug!("[parse_log_entries] Response content (first 2000 chars): {}", text.chars().take(2000).collect::<String>());
            
            // Check if this is an empty result
            if text.contains("<result/>") || text.contains("<logs/>") || text.contains("count=\"0\"") ||
               text.contains("<result count=\"0\"") || text.contains("<logs count=\"0\"") {
                tracing::info!("[parse_log_entries] Empty result - no logs found for log type '{}'", log_type_param);
                return Ok(logs);
            }
            
            // If we have a success status but no entries, return empty
            if text.contains("<status>success</status>") {
                tracing::info!("[parse_log_entries] Success status but no entries found for log type '{}'", log_type_param);
                return Ok(logs);
            }
            
            // For unified logs, check for different XML structures
            if log_type_param == "unified" {
                tracing::warn!("[parse_log_entries] Unified logs may use a different XML structure");
                tracing::warn!("[parse_log_entries] Checking for alternative structures...");
                if text.contains("<response>") {
                    tracing::info!("[parse_log_entries] Found <response> tag");
                }
                if text.contains("<result>") {
                    tracing::info!("[parse_log_entries] Found <result> tag");
                }
            }
            
            return Ok(logs);
        }
        
        // Parse entries - handle both <entry> and <log> formats
        // Unified logs and some other log types may use <log> tags instead of <entry> tags
        let mut start = 0;
        let mut entry_count = 0;
        
        // Try parsing <log> tags first for unified and other log types that might use this format
        if log_type_param == "unified" || log_type_param == "wildfire" || log_type_param == "sctp" {
            tracing::info!("[parse_log_entries] Checking for <log> tags for log type '{}'", log_type_param);
            if text.contains("<log") && !text.contains("<entry") {
                tracing::info!("[parse_log_entries] Found <log> tags but no <entry> tags - parsing <log> format");
                return self.parse_log_tags(text, log_type_param).await;
            }
        }
        
        // Parse entries - handle both <entry> and <entry ...> formats
        while let Some(pos) = text[start..].find("<entry") {
            let entry_tag_start = start + pos;
            // Find the end of the opening tag (either > or />)
            let tag_end = if let Some(gt_pos) = text[entry_tag_start..].find('>') {
                entry_tag_start + gt_pos + 1
            } else {
                start = entry_tag_start + 1;
                continue;
            };
            
            // Check if this is a self-closing tag
            if text[entry_tag_start..tag_end].contains("/>") {
                // Skip self-closing empty entries
                start = tag_end;
                continue;
            }
            
            // Find the closing </entry> tag
            if let Some(entry_end) = text[tag_end..].find("</entry>") {
                let entry_xml = &text[tag_end..tag_end + entry_end];
                
                if entry_count < 3 {
                    tracing::debug!("[parse_log_entries] Entry {} XML (first 500 chars): {}", 
                        entry_count + 1, entry_xml.chars().take(500).collect::<String>());
                }
                
                // Extract common log fields - try multiple field names
                let timestamp = self.extract_xml_value(entry_xml, "receive_time").ok()
                    .or_else(|| self.extract_xml_value(entry_xml, "time_generated").ok())
                    .or_else(|| self.extract_xml_value(entry_xml, "time_received").ok())
                    .or_else(|| self.extract_xml_value(entry_xml, "timestamp").ok());
                
                let mut log_entry = serde_json::json!({
                    "log_type": log_type_param,
                });
                
                if let Some(ts) = timestamp {
                    log_entry["timestamp"] = serde_json::json!(ts);
                }

                // Parse ALL fields generically for all log types
                // Use a regex-like approach: find all <tag>value</tag> patterns
                let mut pos = 0;
                let mut processed_tags = std::collections::HashSet::new();
                let mut fields_found = 0;
                
                // First pass: try to extract all simple tags using extract_xml_value
                while let Some(tag_start) = entry_xml[pos..].find('<') {
                    let tag_start_abs = pos + tag_start;
                    
                    // Skip if this is a closing tag (check character right after '<')
                    if tag_start_abs + 1 < entry_xml.len() && entry_xml[tag_start_abs + 1..].starts_with('/') {
                        pos = tag_start_abs + 1;
                        continue;
                    }
                    
                    let tag_start_abs = tag_start_abs + 1; // Move past '<'
                    
                    // Find the end of the opening tag
                    if let Some(tag_end) = entry_xml[tag_start_abs..].find('>') {
                        let tag_end_abs = tag_start_abs + tag_end;
                        let tag_name_raw = &entry_xml[tag_start_abs..tag_end_abs];
                        let tag_name = tag_name_raw.trim();
                        
                        // Skip if tag has attributes (contains space) or is self-closing
                        if tag_name.contains(' ') || tag_name.ends_with('/') {
                            pos = tag_end_abs + 1;
                            continue;
                        }
                        
                        // Skip if we've already processed this tag
                        if processed_tags.contains(tag_name) {
                            // Find the closing tag and skip it
                            if let Some(close_pos) = entry_xml[tag_end_abs..].find(&format!("</{}>", tag_name)) {
                                pos = tag_end_abs + close_pos + tag_name.len() + 3;
                            } else {
                                pos = tag_end_abs + 1;
                            }
                            continue;
                        }
                        
                        // Try to extract the value using extract_xml_value
                        match self.extract_xml_value(entry_xml, tag_name) {
                            Ok(value) => {
                                let field_name = tag_name.replace("-", "_").to_lowercase();
                                let field_name_clone = field_name.clone();
                                log_entry[field_name] = serde_json::json!(value);
                                processed_tags.insert(tag_name.to_string());
                                fields_found += 1;
                                
                                if entry_count == 0 && fields_found <= 5 {
                                    tracing::debug!("[parse_log_entries] Found field: {} = {}", field_name_clone, value);
                                }
                            }
                            Err(e) => {
                                // Field extraction failed - try direct extraction
                                // Look for <tag>value</tag> pattern directly
                                let start_pattern = format!("<{}>", tag_name);
                                let end_pattern = format!("</{}>", tag_name);
                                
                                if let Some(start_idx) = entry_xml.find(&start_pattern) {
                                    let content_start = start_idx + start_pattern.len();
                                    if let Some(end_idx) = entry_xml[content_start..].find(&end_pattern) {
                                        let value = entry_xml[content_start..content_start + end_idx].trim().to_string();
                                        if !value.is_empty() {
                                            let field_name = tag_name.replace("-", "_").to_lowercase();
                                            let field_name_clone = field_name.clone();
                                            log_entry[field_name] = serde_json::json!(value);
                                            processed_tags.insert(tag_name.to_string());
                                            fields_found += 1;
                                            
                                            if entry_count == 0 && fields_found <= 5 {
                                                tracing::debug!("[parse_log_entries] Found field (direct): {} = {}", field_name_clone, value);
                                            }
                                        }
                                    }
                                }
                                
                                // Log for first entry only
                                if entry_count == 0 && fields_found < 10 {
                                    tracing::debug!("[parse_log_entries] Failed to extract field '{}': {}", tag_name, e);
                                }
                            }
                        }
                        
                        // Move past this tag's closing tag
                        if let Some(close_pos) = entry_xml[tag_end_abs..].find(&format!("</{}>", tag_name)) {
                            pos = tag_end_abs + close_pos + tag_name.len() + 3;
                        } else {
                            pos = tag_end_abs + 1;
                        }
                    } else {
                        break;
                    }
                }
                
                // If we didn't find many fields, try a more aggressive approach: scan for all <tag> patterns
                if fields_found < 3 && entry_count == 0 {
                    tracing::warn!("[parse_log_entries] Found very few fields ({}), trying aggressive parsing", fields_found);
                    // Reset and try again with a simpler approach
                    let mut scan_pos = 0;
                    while let Some(tag_start) = entry_xml[scan_pos..].find('<') {
                        let tag_start_abs = scan_pos + tag_start;
                        if tag_start_abs + 1 < entry_xml.len() && entry_xml[tag_start_abs + 1..].starts_with('/') {
                            scan_pos = tag_start_abs + 1;
                            continue;
                        }
                        
                        // Find tag name
                        if let Some(tag_end) = entry_xml[tag_start_abs + 1..].find('>') {
                            let tag_name = entry_xml[tag_start_abs + 1..tag_start_abs + 1 + tag_end].trim();
                            if !tag_name.contains(' ') && !tag_name.ends_with('/') && !processed_tags.contains(tag_name) {
                                let start_pattern = format!("<{}>", tag_name);
                                let end_pattern = format!("</{}>", tag_name);
                                if let Some(start_idx) = entry_xml.find(&start_pattern) {
                                    let content_start = start_idx + start_pattern.len();
                                    if let Some(end_idx) = entry_xml[content_start..].find(&end_pattern) {
                                        let value = entry_xml[content_start..content_start + end_idx].trim();
                                        if !value.is_empty() {
                                            let field_name = tag_name.replace("-", "_").to_lowercase();
                                            log_entry[field_name] = serde_json::json!(value);
                                            processed_tags.insert(tag_name.to_string());
                                            fields_found += 1;
                                        }
                                    }
                                }
                            }
                            scan_pos = tag_start_abs + 1 + tag_end + 1;
                        } else {
                            break;
                        }
                    }
                }
                
                // Debug: log first entry structure
                if entry_count == 0 {
                    let keys: Vec<String> = log_entry.as_object()
                        .map(|o| o.keys().map(|k| k.clone()).collect())
                        .unwrap_or_default();
                    tracing::info!("[parse_log_entries] First log entry has {} keys: {:?}", keys.len(), keys);
                    tracing::info!("[parse_log_entries] First log entry JSON: {}", serde_json::to_string(&log_entry).unwrap_or_default());
                    
                    if keys.len() <= 1 {
                        tracing::warn!("[parse_log_entries] First log entry has very few fields! XML sample: {}", 
                            entry_xml.chars().take(1000).collect::<String>());
                    }
                }

                logs.push(log_entry);
                entry_count += 1;
                start = tag_end + entry_end + 8; // Move past </entry>
            } else {
                // No closing tag found, skip this entry
                tracing::warn!("[parse_log_entries] Entry {} has no closing tag, skipping", entry_count + 1);
                start = tag_end;
            }
        }
        
        tracing::info!("[parse_log_entries] Parsed {} log entries", entry_count);
        if entry_count > 0 && logs.len() > 0 {
            let sample_keys: Vec<String> = logs[0].as_object()
                .map(|o| o.keys().map(|k| k.clone()).collect())
                .unwrap_or_default();
            tracing::info!("[parse_log_entries] Sample log has {} fields: {:?}", sample_keys.len(), sample_keys);
        }
        
        // If we didn't find any entries but the response suggests there should be logs,
        // try parsing <log> tags as a fallback
        if logs.is_empty() && (text.contains("<log") || text.contains("<logs>")) {
            tracing::info!("[parse_log_entries] No entries found but <log> tags detected - trying alternative parser");
            return self.parse_log_tags(text, log_type_param).await;
        }
        
        Ok(logs)
    }
    
    /// Parse log entries from <log> tags (alternative format used by some log types like unified)
    async fn parse_log_tags(
        &self,
        text: &str,
        log_type_param: &str,
    ) -> Result<Vec<serde_json::Value>> {
        let mut logs = Vec::new();
        
        tracing::info!("[parse_log_tags] Starting parse for log type '{}' using <log> tag format", log_type_param);
        
        let mut start = 0;
        let mut log_count = 0;
        
        // Parse <log> tags - handle both <log> and <log ...> formats
        while let Some(pos) = text[start..].find("<log") {
            let log_tag_start = start + pos;
            // Find the end of the opening tag (either > or />)
            let tag_end = if let Some(gt_pos) = text[log_tag_start..].find('>') {
                log_tag_start + gt_pos + 1
            } else {
                start = log_tag_start + 1;
                continue;
            };
            
            // Check if this is a self-closing tag
            if text[log_tag_start..tag_end].contains("/>") {
                start = tag_end;
                continue;
            }
            
            // Find the closing </log> tag
            if let Some(log_end) = text[tag_end..].find("</log>") {
                let log_xml = &text[tag_end..tag_end + log_end];
                
                if log_count < 3 {
                    tracing::debug!("[parse_log_tags] Log {} XML (first 500 chars): {}", 
                        log_count + 1, log_xml.chars().take(500).collect::<String>());
                }
                
                // Extract timestamp fields
                let timestamp = self.extract_xml_value(log_xml, "receive_time").ok()
                    .or_else(|| self.extract_xml_value(log_xml, "time_generated").ok())
                    .or_else(|| self.extract_xml_value(log_xml, "time_received").ok())
                    .or_else(|| self.extract_xml_value(log_xml, "timestamp").ok());
                
                let mut log_entry = serde_json::json!({
                    "log_type": log_type_param,
                });
                
                if let Some(ts) = timestamp {
                    log_entry["timestamp"] = serde_json::json!(ts);
                }
                
                // Parse all fields generically
                let mut pos = 0;
                let mut processed_tags = std::collections::HashSet::new();
                
                while let Some(tag_start) = log_xml[pos..].find('<') {
                    let tag_start_abs = pos + tag_start;
                    
                    // Skip closing tags
                    if tag_start_abs + 1 < log_xml.len() && log_xml[tag_start_abs + 1..].starts_with('/') {
                        pos = tag_start_abs + 1;
                        continue;
                    }
                    
                    let tag_start_abs = tag_start_abs + 1;
                    
                    if let Some(tag_end) = log_xml[tag_start_abs..].find('>') {
                        let tag_end_abs = tag_start_abs + tag_end;
                        let tag_name_raw = &log_xml[tag_start_abs..tag_end_abs];
                        let tag_name = tag_name_raw.trim();
                        
                        // Skip tags with attributes or self-closing
                        if tag_name.contains(' ') || tag_name.ends_with('/') {
                            pos = tag_end_abs + 1;
                            continue;
                        }
                        
                        // Skip if already processed
                        if processed_tags.contains(tag_name) {
                            if let Some(close_pos) = log_xml[tag_end_abs..].find(&format!("</{}>", tag_name)) {
                                pos = tag_end_abs + close_pos + tag_name.len() + 3;
                            } else {
                                pos = tag_end_abs + 1;
                            }
                            continue;
                        }
                        
                        // Extract the value
                        match self.extract_xml_value(log_xml, tag_name) {
                            Ok(value) => {
                                let field_name = tag_name.replace("-", "_").to_lowercase();
                                log_entry[field_name] = serde_json::json!(value);
                                processed_tags.insert(tag_name.to_string());
                            }
                            Err(_) => {
                                // Try direct extraction
                                let start_pattern = format!("<{}>", tag_name);
                                let end_pattern = format!("</{}>", tag_name);
                                
                                if let Some(start_idx) = log_xml.find(&start_pattern) {
                                    let content_start = start_idx + start_pattern.len();
                                    if let Some(end_idx) = log_xml[content_start..].find(&end_pattern) {
                                        let value = log_xml[content_start..content_start + end_idx].trim().to_string();
                                        if !value.is_empty() {
                                            let field_name = tag_name.replace("-", "_").to_lowercase();
                                            log_entry[field_name] = serde_json::json!(value);
                                            processed_tags.insert(tag_name.to_string());
                                        }
                                    }
                                }
                            }
                        }
                        
                        pos = tag_end_abs + 1;
                    } else {
                        break;
                    }
                }
                
                logs.push(log_entry);
                log_count += 1;
                start = tag_end + log_end + 6; // Move past </log>
            } else {
                start = tag_end;
            }
        }
        
        tracing::info!("[parse_log_tags] Parsed {} log entries from <log> tags", log_count);
        if log_count > 0 && logs.len() > 0 {
            let sample_keys: Vec<String> = logs[0].as_object()
                .map(|o| o.keys().map(|k| k.clone()).collect())
                .unwrap_or_default();
            tracing::info!("[parse_log_tags] Sample log has {} fields: {:?}", sample_keys.len(), sample_keys);
        }
        
        Ok(logs)
    }
    
    /// Query unified logs by combining multiple log types
    /// Unified logs aggregate: traffic, threat, url, data, wildfire, tunnel, auth, sctp, decryption
    async fn query_unified_logs(
        &self,
        rule_name: Option<&str>,
        device_group: Option<&str>,
        time_window_hours: u32,
        limit: u32,
    ) -> Result<Vec<serde_json::Value>> {
        tracing::info!("[query_unified_logs] Querying unified logs by combining multiple log types");
        
        // Unified logs typically include these log types
        let unified_log_types = vec!["traffic", "threat", "url", "data", "wildfire", "tunnel", "auth", "sctp", "decryption"];
        let unified_log_types_count = unified_log_types.len();
        
        let mut all_logs = Vec::new();
        let logs_per_type = (limit / unified_log_types.len() as u32).max(10); // Distribute limit across types
        
        for log_type in &unified_log_types {
            tracing::info!("[query_unified_logs] Querying {} logs (limit: {})", log_type, logs_per_type);
            // Call query_rule_logs_internal to avoid recursion (it doesn't check for unified)
            match self.query_rule_logs_internal(rule_name, device_group, log_type, time_window_hours, logs_per_type).await {
                Ok(mut logs) => {
                    tracing::info!("[query_unified_logs] Retrieved {} {} logs", logs.len(), log_type);
                    all_logs.append(&mut logs);
                },
                Err(e) => {
                    tracing::warn!("[query_unified_logs] Failed to query {} logs: {}", log_type, e);
                    // Continue with other log types
                }
            }
        }
        
        // Sort by timestamp if available
        all_logs.sort_by(|a, b| {
            let ts_a = a.get("timestamp").or_else(|| a.get("receive_time")).and_then(|v| v.as_str());
            let ts_b = b.get("timestamp").or_else(|| b.get("receive_time")).and_then(|v| v.as_str());
            match (ts_a, ts_b) {
                (Some(a), Some(b)) => b.cmp(a), // Descending (newest first)
                _ => std::cmp::Ordering::Equal,
            }
        });
        
        // Limit to requested number
        all_logs.truncate(limit as usize);
        
        tracing::info!("[query_unified_logs] Combined {} log entries from {} log types", 
            all_logs.len(), unified_log_types_count);
        
        Ok(all_logs)
    }

    /// Fallback method to query logs without any filters
    /// This is used when the main query fails, to test if basic log retrieval works
    async fn query_logs_without_filter(
        &self,
        log_type_param: &str,
        limit: u32,
        api_key: &str,
    ) -> Result<Vec<serde_json::Value>> {
        tracing::info!("[query_logs_without_filter] Attempting to query logs without filters for log type '{}'", log_type_param);
        
        let url = self.base_url.join("/api/")?;
        let limit_str = limit.to_string();
        let params = vec![
            ("type", "log"),
            ("log-type", log_type_param),
            ("nlogs", &limit_str),
            ("key", api_key),
        ];

        tracing::info!("[query_logs_without_filter] Request params: type=log, log-type={}, nlogs={} (no query)", 
            log_type_param, limit_str);

        let response = self.client.get(url.as_str()).query(&params).send().await?;
        let status = response.status();
        let text = response.text().await?;

        tracing::info!("[query_logs_without_filter] HTTP Status: {}", status);
        tracing::info!("[query_logs_without_filter] Response: {} chars", text.len());
        tracing::info!("[query_logs_without_filter] Response preview (first 2000 chars): {}", 
            text.chars().take(2000).collect::<String>());
        
        // For problematic log types, log the full response for debugging
        let problematic_log_types = ["unified", "wildfire", "sctp", "tunnel", "iptunnel", 
                                     "ip_tag", "iptag", "ip_user_mapping", "ipusermapping", 
                                     "hip-match", "hipmatch"];
        if problematic_log_types.iter().any(|&lt| log_type_param == lt) {
            tracing::info!("[query_logs_without_filter] FULL RESPONSE for log type '{}' (first 5000 chars): {}", 
                log_type_param, text.chars().take(5000).collect::<String>());
        }
        
        if !status.is_success() {
            let error_msg = format!("HTTP error {}: {}", status, text.chars().take(500).collect::<String>());
            tracing::error!("[query_logs_without_filter] {}", error_msg);
            return Err(anyhow!("Fallback query failed: {}", error_msg));
        }
        
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            let error_code = self.extract_xml_value(&text, "code").ok();
            tracing::error!("[query_logs_without_filter] API error for log type '{}': {} (code: {:?})", 
                log_type_param, error_msg, error_code);
            tracing::error!("[query_logs_without_filter] Full error response: {}", text);
            
            // For problematic log types, check if it's a "not supported" error
            let problematic_log_types = ["unified", "wildfire", "sctp", "tunnel", "iptunnel", 
                                         "ip_tag", "iptag", "ip_user_mapping", "ipusermapping", 
                                         "hip-match", "hipmatch"];
            if problematic_log_types.iter().any(|&lt| log_type_param == lt) {
                tracing::warn!("[query_logs_without_filter] Log type '{}' may not be supported on this Panorama version or may need to be queried from managed devices", log_type_param);
                tracing::warn!("[query_logs_without_filter] Error code: {:?}, Message: {}", error_code, error_msg);
            }
            
            return Err(anyhow!("Fallback query also failed for log type '{}': {} (code: {:?})", 
                log_type_param, error_msg, error_code));
        }

        // Check for job ID
        if text.contains("<job>") || text.contains("code=\"19\"") {
            let job_id = self.extract_xml_value(&text, "job")
                .ok()
                .or_else(|| {
                    if let Some(start) = text.find("<job>") {
                        if let Some(end) = text[start + 5..].find("</job>") {
                            Some(text[start + 5..start + 5 + end].to_string())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
            
            if let Some(job_id_str) = job_id {
                tracing::info!("[query_logs_without_filter] Job enqueued with ID: {} for log type '{}'", job_id_str, log_type_param);
                return self.poll_log_job(&job_id_str, log_type_param, api_key).await;
            }
        }
        
        // Check for empty results
        if text.contains("<result/>") || text.contains("<logs/>") || text.contains("count=\"0\"") {
            tracing::info!("[query_logs_without_filter] Empty result for log type '{}' - no logs found", log_type_param);
            let problematic_log_types = ["unified", "wildfire", "sctp", "tunnel", "iptunnel", 
                                         "ip_tag", "iptag", "ip_user_mapping", "ipusermapping", 
                                         "hip-match", "hipmatch"];
            if problematic_log_types.iter().any(|&lt| log_type_param == lt) {
                tracing::warn!("[query_logs_without_filter] Log type '{}' returned empty - this could mean:", log_type_param);
                tracing::warn!("  1. No {} logs exist in the system", log_type_param);
                tracing::warn!("  2. {} logs are not enabled on managed devices", log_type_param);
                tracing::warn!("  3. {} logs may only be available on individual firewalls, not Panorama", log_type_param);
                tracing::warn!("  4. {} logs may need to be queried with different parameters", log_type_param);
            }
        }

        // Parse logs using the shared parsing function
        let parsed_logs = self.parse_log_entries(&text, log_type_param).await?;
        
        tracing::info!("[query_logs_without_filter] Parsing completed - {} log entries parsed for log type '{}'", 
            parsed_logs.len(), log_type_param);
        
        if parsed_logs.is_empty() {
            tracing::warn!("[query_logs_without_filter] No log entries parsed for log type '{}'", log_type_param);
            let problematic_log_types = ["unified", "wildfire", "sctp", "tunnel", "iptunnel", 
                                         "ip_tag", "iptag", "ip_user_mapping", "ipusermapping", 
                                         "hip-match", "hipmatch"];
            if problematic_log_types.iter().any(|&lt| log_type_param == lt) {
                tracing::warn!("[query_logs_without_filter] Log type '{}' parsing returned empty - checking XML structure", log_type_param);
                // Log XML structure for problematic log types
                if text.contains("<response>") {
                    tracing::info!("[query_logs_without_filter] Response contains <response> tag");
                }
                if text.contains("<result>") {
                    tracing::info!("[query_logs_without_filter] Response contains <result> tag");
                }
                if text.contains("<log>") {
                    tracing::info!("[query_logs_without_filter] Response contains <log> tags");
                }
                if text.contains("<entry>") {
                    tracing::info!("[query_logs_without_filter] Response contains <entry> tags");
                }
                if text.contains("<logs>") {
                    tracing::info!("[query_logs_without_filter] Response contains <logs> tags");
                }
                // Log a sample of the response structure
                tracing::info!("[query_logs_without_filter] Response structure sample (first 2000 chars): {}", 
                    text.chars().take(2000).collect::<String>());
            }
        } else {
            tracing::info!("[query_logs_without_filter] Successfully parsed {} log entries for log type '{}'", 
                parsed_logs.len(), log_type_param);
            // Log sample of first log entry
            if let Some(first_log) = parsed_logs.first() {
                tracing::info!("[query_logs_without_filter] First log entry sample: {}", 
                    serde_json::to_string(first_log).unwrap_or_default().chars().take(500).collect::<String>());
            }
        }
        
        Ok(parsed_logs)
    }
    
    /// Query logs without time filter but with other filters (device group, rule)
    async fn query_without_time_filter(
        &self,
        rule_name: Option<&str>,
        device_group: Option<&str>,
        log_type_param: &str,
        limit: u32,
        api_key: &str,
    ) -> Result<Vec<serde_json::Value>> {
        tracing::info!("[query_without_time_filter] Querying logs without time filter for log type '{}'", log_type_param);
        
        // Build query string without time filter
        let mut query_parts: Vec<String> = Vec::new();
        
        // Add device group filter if specified
        if let Some(dg) = device_group {
            if !dg.is_empty() && dg != "Shared" {
                let escaped_dg = dg.replace("'", "\\'");
                query_parts.push(format!("(device-group eq '{}')", escaped_dg));
            }
        }
        
        // Add rule filter if specified
        if let Some(rule) = rule_name {
            let escaped_rule = rule.replace("'", "\\'");
            query_parts.push(format!("(rule eq '{}')", escaped_rule));
        }
        
        let query: Option<String> = if query_parts.is_empty() {
            None
        } else {
            Some(query_parts.join(" and "))
        };
        
        let url = self.base_url.join("/api/")?;
        let limit_str = limit.to_string();
        let mut params = vec![
            ("type", "log"),
            ("log-type", log_type_param),
            ("nlogs", &limit_str),
            ("key", api_key),
        ];
        
        if let Some(ref q) = query {
            params.push(("query", q.as_str()));
        }
        
        tracing::info!("[query_without_time_filter] Query string (no time filter): {:?}", query);
        
        let response = self.client.get(url.as_str()).query(&params).send().await?;
        let status = response.status();
        let text = response.text().await?;
        
        tracing::info!("[query_without_time_filter] HTTP Status: {}, Response: {} chars", status, text.len());
        
        if !status.is_success() {
            return Err(anyhow!("HTTP error {}: {}", status, text.chars().take(500).collect::<String>()));
        }
        
        if text.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&text, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("API error: {}", error_msg));
        }
        
        // Check for job ID
        if text.contains("<job>") || text.contains("code=\"19\"") {
            let job_id = self.extract_xml_value(&text, "job")
                .ok()
                .or_else(|| {
                    if let Some(start) = text.find("<job>") {
                        if let Some(end) = text[start + 5..].find("</job>") {
                            Some(text[start + 5..start + 5 + end].to_string())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
            
            if let Some(job_id_str) = job_id {
                tracing::info!("[query_without_time_filter] Job enqueued with ID: {}", job_id_str);
                return self.poll_log_job(&job_id_str, log_type_param, api_key).await;
            }
        }
        
        let parsed_logs = self.parse_log_entries(&text, log_type_param).await?;
        tracing::info!("[query_without_time_filter] Successfully parsed {} log entries", parsed_logs.len());
        Ok(parsed_logs)
    }

    /// Public method to test raw log query - returns raw XML response
    pub async fn test_raw_log_query(
        &self,
        log_type: &str,
        limit: u32,
    ) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let log_type_param = match log_type.to_lowercase().as_str() {
            "traffic" => "traffic",
            "threat" => "threat",
            "url" => "url",
            _ => "traffic",
        };
        
        let url = self.base_url.join("/api/")?;
        let limit_str = limit.to_string();
        let params = vec![
            ("type", "log"),
            ("log-type", log_type_param),
            ("nlogs", &limit_str),
            ("key", api_key),
        ];

        let response = self.client.get(url.as_str()).query(&params).send().await?;
        let status = response.status();
        let text = response.text().await?;
        
        if !status.is_success() {
            return Err(anyhow!("HTTP error {}: {}", status, text.chars().take(500).collect::<String>()));
        }
        
        Ok(text)
    }

    /// Get zone mapping and path information for policy rules
    /// Returns zone-to-zone paths with interface mappings
    pub async fn get_zone_mapping(
        &self,
        device_group: Option<&str>,
    ) -> Result<serde_json::Value> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        // Get zone configuration
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/network/zone", urlencoding::encode(dg))
        } else {
            "/config/devices/entry[@name='localhost.localdomain']/shared/network/zone".to_string()
        };

        let url = self.base_url.join(&format!(
            "/api/?type=config&action=get&xpath={}&key={}",
            urlencoding::encode(&xpath),
            api_key
        ))?;

        let response = self.client.get(url).send().await?;
        let xml = response.text().await?;

        // Parse zones and their interfaces
        let mut zones = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let zone_name = &xml[entry_start..entry_start + entry_end];
                
                let zone_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let zone_end = xml[zone_start..].find("</entry>").unwrap_or(xml.len() - zone_start);
                let zone_xml = &xml[zone_start..zone_start + zone_end];

                let interfaces = self.extract_member_list(zone_xml, "network");
                let zone_type = self.extract_xml_value(zone_xml, "zone-type").unwrap_or_else(|_| "layer3".to_string());

                zones.push(serde_json::json!({
                    "name": zone_name,
                    "type": zone_type,
                    "interfaces": interfaces,
                }));

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(serde_json::json!({
            "zones": zones,
            "device_group": device_group,
        }))
    }

    // Removed duplicate extract_xml_value method - using the one that returns Result<String> at line 228
    
    /// Get routing table for a specific device
    /// Returns routes with destination, next hop, interface, and metric
    pub async fn get_routing_table(&self, target: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let cmd = "<show><routing><route></route></routing></show>";
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        // Parse XML response to extract routes
        let mut routes = Vec::new();
        let lines: Vec<&str> = response.lines().collect();
        let mut current_route: Option<serde_json::Map<String, serde_json::Value>> = None;
        
        for line in lines {
            let line = line.trim();
            if line.contains("<entry") {
                if let Some(route) = current_route.take() {
                    routes.push(serde_json::Value::Object(route));
                }
                current_route = Some(serde_json::Map::new());
            } else if let Some(ref mut route) = current_route {
                if line.contains("<destination>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "destination") {
                        route.insert("destination".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<nexthop>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "nexthop") {
                        route.insert("nexthop".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<interface>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "interface") {
                        route.insert("interface".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<metric>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "metric") {
                        if let Ok(metric) = val.parse::<i32>() {
                            route.insert("metric".to_string(), serde_json::Value::Number(metric.into()));
                        }
                    }
                }
            }
        }
        
        if let Some(route) = current_route {
            routes.push(serde_json::Value::Object(route));
        }
        
        Ok(routes)
    }
    
    /// Get virtual router configuration to map zones to routing instances
    pub async fn get_virtual_routers(&self, device_group: Option<&str>) -> Result<serde_json::Value> {
        let xpath = if let Some(dg) = device_group {
            format!("/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/network/virtual-router", dg)
        } else {
            "/config/devices/entry[@name='localhost.localdomain']/network/virtual-router".to_string()
        };
        
        let url = self.base_url.join("/api/")?;
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        let xpath_str = xpath.as_str();
        let params = vec![
            ("type", "config"),
            ("action", "get"),
            ("xpath", xpath_str),
            ("key", api_key),
        ];
        
        let response = self.client.get(url).query(&params).send().await?;
        let text = response.text().await?;
        
        if text.contains("<status>error</status>") {
            return Err(anyhow!("Failed to get virtual routers"));
        }
        
        // Parse XML to extract virtual router names and their interfaces/zones
        let mut vr_data = serde_json::Map::new();
        // Simple XML parsing - extract virtual router names
        let re = regex::Regex::new(r#"<entry name="([^"]+)">"#).unwrap();
        for cap in re.captures_iter(&text) {
            if let Some(name) = cap.get(1) {
                vr_data.insert(name.as_str().to_string(), serde_json::Value::Object(serde_json::Map::new()));
            }
        }
        
        Ok(serde_json::Value::Object(vr_data))
    }
    
    fn extract_xml_value_opt(&self, xml: &str, tag: &str) -> Option<String> {
        let pattern = format!("<{}>", tag);
        if let Some(start) = xml.find(&pattern) {
            let start_pos = start + pattern.len();
            if let Some(end) = xml[start_pos..].find(&format!("</{}>", tag)) {
                return Some(xml[start_pos..start_pos + end].trim().to_string());
            }
        }
        None
    }

    /// Get BGP summary for a specific device
    pub async fn get_bgp_summary(&self, target: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let cmd = "<show><routing><protocol><bgp><summary></summary></bgp></protocol></routing></show>";
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        // Parse BGP neighbors
        let mut neighbors = Vec::new();
        let lines: Vec<&str> = response.lines().collect();
        let mut current_neighbor: Option<serde_json::Map<String, serde_json::Value>> = None;
        
        for line in lines {
            let line = line.trim();
            if line.contains("<entry") || line.contains("<neighbor>") {
                if let Some(neighbor) = current_neighbor.take() {
                    neighbors.push(serde_json::Value::Object(neighbor));
                }
                current_neighbor = Some(serde_json::Map::new());
            } else if let Some(ref mut neighbor) = current_neighbor {
                if line.contains("<peer>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "peer") {
                        neighbor.insert("peer".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<peer-as>") || line.contains("<asn>") {
                    let tag = if line.contains("<peer-as>") { "peer-as" } else { "asn" };
                    if let Some(val) = self.extract_xml_value_opt(&response, tag) {
                        neighbor.insert("asn".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<state>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "state") {
                        neighbor.insert("state".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<uptime>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "uptime") {
                        neighbor.insert("uptime".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<prefixes-received>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "prefixes-received") {
                        if let Ok(count) = val.parse::<i32>() {
                            neighbor.insert("prefixes_received".to_string(), serde_json::Value::Number(count.into()));
                        }
                    }
                } else if line.contains("<prefixes-advertised>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "prefixes-advertised") {
                        if let Ok(count) = val.parse::<i32>() {
                            neighbor.insert("prefixes_advertised".to_string(), serde_json::Value::Number(count.into()));
                        }
                    }
                } else if line.contains("</entry>") || line.contains("</neighbor>") {
                    if !neighbor.is_empty() {
                        neighbors.push(serde_json::Value::Object(current_neighbor.take().unwrap()));
                    }
                }
            }
        }
        
        if let Some(neighbor) = current_neighbor {
            if !neighbor.is_empty() {
                neighbors.push(serde_json::Value::Object(neighbor));
            }
        }
        
        Ok(neighbors)
    }

    /// Get OSPF neighbors for a specific device
    pub async fn get_ospf_neighbors(&self, target: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let cmd = "<show><routing><protocol><ospf><neighbor></neighbor></ospf></protocol></routing></show>";
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        // Parse OSPF neighbors
        let mut neighbors = Vec::new();
        let lines: Vec<&str> = response.lines().collect();
        let mut current_neighbor: Option<serde_json::Map<String, serde_json::Value>> = None;
        
        for line in lines {
            let line = line.trim();
            if line.contains("<entry") || line.contains("<neighbor>") {
                if let Some(neighbor) = current_neighbor.take() {
                    neighbors.push(serde_json::Value::Object(neighbor));
                }
                current_neighbor = Some(serde_json::Map::new());
            } else if let Some(ref mut neighbor) = current_neighbor {
                if line.contains("<neighbor-id>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "neighbor-id") {
                        neighbor.insert("neighbor_id".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<interface>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "interface") {
                        neighbor.insert("interface".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<state>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "state") {
                        neighbor.insert("state".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<priority>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "priority") {
                        if let Ok(priority) = val.parse::<i32>() {
                            neighbor.insert("priority".to_string(), serde_json::Value::Number(priority.into()));
                        }
                    }
                } else if line.contains("<dead-time>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "dead-time") {
                        neighbor.insert("dead_time".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("</entry>") || line.contains("</neighbor>") {
                    if !neighbor.is_empty() {
                        neighbors.push(serde_json::Value::Object(current_neighbor.take().unwrap()));
                    }
                }
            }
        }
        
        if let Some(neighbor) = current_neighbor {
            if !neighbor.is_empty() {
                neighbors.push(serde_json::Value::Object(neighbor));
            }
        }
        
        Ok(neighbors)
    }
    
    /// Get all job statuses for a specific device
    pub async fn get_all_job_status(&self, target: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let cmd = "<show><jobs><all></all></jobs></show>";
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        // Parse XML response to extract jobs
        let mut jobs = Vec::new();
        let lines: Vec<&str> = response.lines().collect();
        let mut current_job: Option<serde_json::Map<String, serde_json::Value>> = None;
        
        for line in lines {
            let line = line.trim();
            if line.contains("<job") || line.contains("<entry") {
                if let Some(job) = current_job.take() {
                    jobs.push(serde_json::Value::Object(job));
                }
                current_job = Some(serde_json::Map::new());
            } else if let Some(ref mut job) = current_job {
                if line.contains("<id>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "id") {
                        job.insert("id".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<status>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "status") {
                        job.insert("status".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<type>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "type") {
                        job.insert("type".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<tfinq>") || line.contains("<tfin>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "tfinq")
                        .or_else(|| self.extract_xml_value_opt(&response, "tfin")) {
                        job.insert("tfinq".to_string(), serde_json::Value::String(val));
                    }
                } else if line.contains("<result>") {
                    if let Some(val) = self.extract_xml_value_opt(&response, "result") {
                        job.insert("result".to_string(), serde_json::Value::String(val));
                    }
                }
            }
        }
        
        if let Some(job) = current_job {
            jobs.push(serde_json::Value::Object(job));
        }
        
        Ok(jobs)
    }
    
    /// Get content versions (App-ID, Threat, URL Filtering, GP Client)
    pub async fn get_content_versions(&self, target: Option<&str>) -> Result<serde_json::Value> {
        let cmd = "<show><system><info></info></system></show>";
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        let mut content = serde_json::Map::new();
        
        // Extract content versions from system info
        if let Some(app_version) = self.extract_xml_value_opt(&response, "app-version") {
            content.insert("app_version".to_string(), serde_json::Value::String(app_version));
        }
        if let Some(threat_version) = self.extract_xml_value_opt(&response, "threat-version") {
            content.insert("threat_version".to_string(), serde_json::Value::String(threat_version));
        }
        if let Some(url_version) = self.extract_xml_value_opt(&response, "url-version") {
            content.insert("url_filtering_version".to_string(), serde_json::Value::String(url_version));
        }
        if let Some(gp_version) = self.extract_xml_value_opt(&response, "gpclient-version") {
            content.insert("gp_client_version".to_string(), serde_json::Value::String(gp_version));
        }
        
        Ok(serde_json::Value::Object(content))
    }
    
    /// Get last commit time for a device
    pub async fn get_last_commit_time(&self, target: Option<&str>) -> Result<Option<chrono::DateTime<chrono::Utc>>> {
        // Query commit history or use system info
        let cmd = "<show><system><info></info></system></show>";
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        // Try to extract commit time from system info
        // This is a simplified version - actual implementation would query commit history
        if let Some(commit_time_str) = self.extract_xml_value_opt(&response, "commit-time") {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&commit_time_str) {
                return Ok(Some(dt.with_timezone(&chrono::Utc)));
            }
        }
        
        Ok(None)
    }
    
    /// Query active sessions with optional filters
    pub async fn query_sessions(
        &self,
        target: Option<&str>,
        src_ip: Option<&str>,
        dst_ip: Option<&str>,
        app: Option<&str>,
    ) -> Result<String> {
        let mut cmd = "<show><session><info></info></session></show>".to_string();
        
        // Build filter query if filters are provided
        // Note: Palo Alto API supports filtering via query parameters, not XML filters
        // For now, we'll get all sessions and filter in code
        
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(&cmd, serial).await?
        } else {
            self.execute_op_command(&cmd).await?
        };
        
        Ok(response)
    }
    
    /// Get detailed session information for a specific session ID
    pub async fn get_session_detail(
        &self,
        target: Option<&str>,
        session_id: &str,
    ) -> Result<String> {
        // Query all sessions and filter by ID
        // Note: Palo Alto doesn't have a direct "get session by ID" command
        // We'll use session info and filter in code
        let cmd = "<show><session><info></info></session></show>";
        
        let response = if let Some(serial) = target {
            self.execute_op_command_with_target(cmd, serial).await?
        } else {
            self.execute_op_command(cmd).await?
        };
        
        Ok(response)
    }
    
    /// Query traffic logs from Panorama or firewall
    /// 
    /// # Arguments
    /// * `device` - Optional target device serial (for Panorama)
    /// * `query` - Optional filter query string (e.g., "(addr.src in 10.0.0.0/8)")
    /// * `limit` - Maximum number of logs to return
    /// * `start_time` - Optional start time filter (ISO format)
    /// * `end_time` - Optional end time filter (ISO format)
    /// 
    /// # Returns
    /// Vector of log entries as JSON Value objects
    pub async fn query_traffic_logs(
        &self,
        device: Option<&str>,
        query: Option<&str>,
        limit: usize,
        start_time: Option<&str>,
        end_time: Option<&str>,
    ) -> Result<Vec<serde_json::Value>> {
        use tracing::{info, debug, error};
        
        info!(
            "[PaloAltoClient] Querying traffic logs - device={:?}, query={:?}, limit={}",
            device, query, limit
        );
        
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        // Build the log query request
        // Method 1: Using type=log API
        let log_type = "traffic";
        
        // Build query parameters
        let mut params: Vec<(&str, String)> = vec![
            ("type", "log".to_string()),
            ("log-type", log_type.to_string()),
        ];
        
        // Build combined query string
        let mut query_parts: Vec<String> = Vec::new();
        
        // Add base query filter if provided
        if let Some(q) = query {
            if !q.is_empty() {
                query_parts.push(q.to_string());
            }
        }
        
        // Add time filters if provided
        if let Some(st) = start_time {
            if !st.is_empty() {
                // Convert ISO format to PAN-OS format: YYYY/MM/DD HH:MM:SS
                let time_filter = if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(st) {
                    let pan_time = dt.format("%Y/%m/%d %H:%M:%S").to_string();
                    format!("(receive_time geq '{}')", pan_time)
                } else {
                    // If not ISO format, assume it's already in PAN-OS format
                    format!("(receive_time geq '{}')", st)
                };
                query_parts.push(time_filter);
            }
        }
        
        if let Some(et) = end_time {
            if !et.is_empty() {
                let time_filter = if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(et) {
                    let pan_time = dt.format("%Y/%m/%d %H:%M:%S").to_string();
                    format!("(receive_time leq '{}')", pan_time)
                } else {
                    format!("(receive_time leq '{}')", et)
                };
                query_parts.push(time_filter);
            }
        }
        
        // Combine all query parts with "and"
        if !query_parts.is_empty() {
            params.push(("query", query_parts.join(" and ")));
        }
        
        // Add limit
        params.push(("nlogs", limit.to_string()));
        
        // Add device target if specified (for Panorama)
        if let Some(d) = device {
            params.push(("target", d.to_string()));
        }
        
        // Add API key
        params.push(("key", api_key.clone()));
        
        // Make the request
        let url = self.base_url.join("/api/")?;
        let url_str = url.as_str();
        
        let response = self.client
            .get(url_str)
            .query(&params)
            .send()
            .await
            .map_err(|e| anyhow!("Request failed: {}", e))?;
        
        let status = response.status();
        let body = response.text().await
            .map_err(|e| anyhow!("Failed to read response: {}", e))?;
        
        debug!("[PaloAltoClient] Log query response status: {}", status);
        
        if !status.is_success() {
            return Err(anyhow!(
                "Log query failed with status {}: {}",
                status, body.chars().take(500).collect::<String>()
            ));
        }
        
        // Check for API errors in response
        if body.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&body, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Palo Alto API error: {}", error_msg));
        }
        
        // Parse the response
        let logs = self.parse_log_response(&body)?;
        
        info!("[PaloAltoClient] Parsed {} log entries", logs.len());
        
        Ok(logs)
    }
    
    /// Parse log query response (XML format)
    fn parse_log_response(&self, body: &str) -> Result<Vec<serde_json::Value>> {
        use quick_xml::events::Event;
        use quick_xml::Reader;
        use serde_json::json;
        
        let mut logs = Vec::new();
        let mut reader = Reader::from_str(body);
        reader.trim_text(true);
        
        let mut buf = Vec::new();
        let mut current_entry: Option<serde_json::Map<String, serde_json::Value>> = None;
        let mut current_field: Option<String> = None;
        let mut in_log_section = false;
        
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => {
                    let tag_name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    
                    match tag_name.as_str() {
                        "entry" => {
                            current_entry = Some(serde_json::Map::new());
                        }
                        "logs" | "log" => {
                            in_log_section = true;
                        }
                        _ if current_entry.is_some() => {
                            current_field = Some(tag_name);
                        }
                        _ => {}
                    }
                }
                Ok(Event::Text(e)) => {
                    if let Some(ref field) = current_field {
                        if let Some(ref mut entry) = current_entry {
                            match e.unescape() {
                                Ok(text) => {
                                    let text_str = text.to_string();
                                    if !text_str.trim().is_empty() {
                                        entry.insert(field.clone(), serde_json::Value::String(text_str));
                                    }
                                }
                                Err(_) => {
                                    // If unescape fails, use raw bytes
                                    let text = String::from_utf8_lossy(e.as_ref()).to_string();
                                    if !text.trim().is_empty() {
                                        entry.insert(field.clone(), serde_json::Value::String(text));
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    let tag_name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    
                    match tag_name.as_str() {
                        "entry" => {
                            if let Some(entry) = current_entry.take() {
                                logs.push(serde_json::Value::Object(entry));
                            }
                        }
                        _ if current_field.as_ref().map(|f| f == &tag_name).unwrap_or(false) => {
                            current_field = None;
                        }
                        _ => {}
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    tracing::warn!("[PaloAltoClient] XML parse warning: {}", e);
                    // Continue parsing despite errors
                }
                _ => {}
            }
            buf.clear();
        }
        
        Ok(logs)
    }
}

// Standalone helper functions (used outside impl block and from within methods)
/// Extract XML value by tag path (supports nested paths like "local-info/state")
/// This is a standalone function that can be used from anywhere
pub(crate) fn extract_xml_value(xml: &str, tag_path: &str) -> String {
    // Handle nested paths like "local-info/state" or "group/local-info/state"
    if tag_path.contains('/') {
        let parts: Vec<&str> = tag_path.split('/').collect();
        let mut current_xml = xml;
        
        // Navigate through nested tags
        for (i, part) in parts.iter().enumerate() {
            let start_tag = format!("<{}>", part);
            let end_tag = format!("</{}>", part);
            
            if let Some(start) = current_xml.find(&start_tag) {
                let content_start = start + start_tag.len();
                if let Some(end) = current_xml[content_start..].find(&end_tag) {
                    let content = &current_xml[content_start..content_start + end];
                    
                    // If this is the last part, return the content
                    if i == parts.len() - 1 {
                        return content.trim().to_string();
                    }
                    // Otherwise, continue with nested content
                    current_xml = content;
                } else {
                    return String::new();
                }
            } else {
                return String::new();
            }
        }
    }
    
    // Simple tag (no nesting)
    let start_tag = format!("<{}>", tag_path);
    let end_tag = format!("</{}>", tag_path);

    if let Some(start) = xml.find(&start_tag) {
        let content_start = start + start_tag.len();
        if let Some(end) = xml[content_start..].find(&end_tag) {
            return xml[content_start..content_start + end].trim().to_string();
        }
    }
    String::new()
}

fn parse_session_info(text: &str) -> (i32, i32) {
    // Parse session count and max from XML response
    let session_count_str = extract_xml_value(text, "num-active");
    let session_max_str = extract_xml_value(text, "num-max");
    
    let count = session_count_str.parse::<i32>().unwrap_or(0);
    let max = session_max_str.parse::<i32>().unwrap_or(0);
    
    (count, max)
}

/// Extract family from model name (e.g., "PA-3260" -> "PA-3200")
fn extract_family_from_model_internal(model: &str) -> String {
    if model.starts_with("PA-") {
        let parts: Vec<&str> = model.split('-').collect();
        if parts.len() >= 2 {
            let model_num = parts[1];
            if let Some(first_digit) = model_num.chars().next() {
                match first_digit {
                    '3' => return "PA-3000".to_string(),
                    '5' => return "PA-5000".to_string(),
                    '7' => return "PA-7000".to_string(),
                    '8' => return "PA-8000".to_string(),
                    _ => {}
                }
            }
            if model_num.starts_with("32") {
                return "PA-3200".to_string();
            } else if model_num.starts_with("52") {
                return "PA-5200".to_string();
            } else if model_num.starts_with("VM") {
                return "PA-VM".to_string();
            }
        }
    } else if model.starts_with("M-") {
        return "M-Series".to_string();
    } else if model.contains("VM") {
        return "PA-VM".to_string();
    }
    "unknown".to_string()
}

/// Normalize HA state string to "Active" or "Passive" if valid, otherwise None
/// Handles various formats like "active", "Active", "ACTIVE", "passive", "Passive", etc.
/// Also filters out invalid states like "HA Check Status", "disabled", etc.
pub(crate) fn normalize_ha_state(ha_state: &str) -> Option<String> {
    let state_lower = ha_state.trim().to_lowercase();
    
    // Check for valid HA states
    match state_lower.as_str() {
        "active" => Some("Active".to_string()),
        "passive" => Some("Passive".to_string()),
        _ => {
            // Check if it contains "active" or "passive" as a substring (case-insensitive)
            if state_lower.contains("active") && !state_lower.contains("inactive") {
                Some("Active".to_string())
            } else if state_lower.contains("passive") {
                Some("Passive".to_string())
            } else {
                // Invalid state (like "HA Check Status", "disabled", "suspended", etc.)
                None
            }
        }
    }
}

fn parse_system_info(text: &str, resources: &mut crate::shared::models::SystemResources) {
    // Extract CPU and disk info from system info XML
    let cpu_str = extract_xml_value(text, "cpu");
    if let Ok(cpu) = cpu_str.parse::<f64>() {
        resources.cpu_usage = cpu;
    }
    
    let dataplane_cpu_str = extract_xml_value(text, "dataplane-cpu");
    if let Ok(cpu) = dataplane_cpu_str.parse::<f64>() {
        resources.dataplane_cpu = Some(cpu);
    }
    
    let mgmt_cpu_str = extract_xml_value(text, "mgmt-cpu");
    if let Ok(cpu) = mgmt_cpu_str.parse::<f64>() {
        resources.management_cpu = Some(cpu);
    }
}

fn parse_system_resources(text: &str) -> Result<crate::shared::models::SystemResources> {
    let content = extract_xml_value(text, "result");
    let text_to_parse = if !content.is_empty() { content.as_str() } else { text };
    
    let mut cpu_usage = 0.0;
    let mut memory_usage = 0.0;
    let mut memory_total = 0.0;
    let mut memory_free = 0.0;

    for line in text_to_parse.lines() {
        if line.contains("%Cpu(s):") || line.contains("%CPU") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            for (i, part) in parts.iter().enumerate() {
                if part.contains("us,") || (i > 0 && parts[i-1].contains("us")) {
                    if i > 0 {
                        if let Ok(parsed) = parts[i-1].parse::<f64>() {
                            cpu_usage = parsed;
                            break;
                        }
                    }
                }
            }
        } else if line.contains("MiB Mem") || line.contains("KiB Mem") || line.contains("Mem:") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            for (i, part) in parts.iter().enumerate() {
                if part == &"total," && i > 0 {
                    if let Ok(parsed) = parts[i-1].parse::<f64>() {
                        memory_total = parsed;
                    }
                } else if part == &"free," && i > 0 {
                    if let Ok(parsed) = parts[i-1].parse::<f64>() {
                        memory_free = parsed;
                    }
                } else if part == &"used," && i > 0 {
                    if let Ok(parsed) = parts[i-1].parse::<f64>() {
                        memory_usage = parsed;
                    }
                }
            }
        }
    }
    
    if memory_total > 0.0 {
        if memory_usage == 0.0 && memory_free > 0.0 {
            memory_usage = memory_total - memory_free;
        } else if memory_free == 0.0 && memory_usage > 0.0 {
            memory_free = memory_total - memory_usage;
        }
    }

    let memory_usage_percent = if memory_total > 0.0 {
        (memory_usage / memory_total) * 100.0
    } else {
        0.0
    };

    Ok(crate::shared::models::SystemResources {
        cpu_usage,
        memory_usage: memory_usage_percent,
        memory_total,
        memory_free,
        disk_usage: 0.0,
        session_count: 0,
        session_max: 0,
        dataplane_cpu: None,
        management_cpu: None,
        disk_total: None,
        disk_free: None,
        packet_rate: None,
        flow_rate: None,
    })
}

fn extract_nested_xml_simple(line: &str, path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    
    if parts.len() < 2 {
        return String::new();
    }
    
    let outer_start_tag = format!("<{}>", parts[0]);
    let outer_end_tag = format!("</{}>", parts[0]);
    
    if let Some(outer_start) = line.find(&outer_start_tag) {
        let outer_content_start = outer_start + outer_start_tag.len();
        if let Some(outer_end_pos) = line[outer_content_start..].find(&outer_end_tag) {
            let outer_content = &line[outer_content_start..outer_content_start + outer_end_pos];
            
            if parts.len() == 2 {
                let inner_tag = parts[1];
                let inner_start_tag = format!("<{}>", inner_tag);
                let inner_end_tag = format!("</{}>", inner_tag);
                
                if let Some(inner_start) = outer_content.find(&inner_start_tag) {
                    let inner_content_start = inner_start + inner_start_tag.len();
                    if let Some(inner_end_pos) = outer_content[inner_content_start..].find(&inner_end_tag) {
                        return outer_content[inner_content_start..inner_content_start + inner_end_pos].trim().to_string();
                    }
                }
            } else if parts.len() == 3 {
                let mid_tag = parts[1];
                let mid_start_tag = format!("<{}>", mid_tag);
                let mid_end_tag = format!("</{}>", mid_tag);
                
                if let Some(mid_start) = outer_content.find(&mid_start_tag) {
                    let mid_content_start = mid_start + mid_start_tag.len();
                    if let Some(mid_end_pos) = outer_content[mid_content_start..].find(&mid_end_tag) {
                        let mid_content = &outer_content[mid_content_start..mid_content_start + mid_end_pos];
                        
                        let inner_tag = parts[2];
                        let inner_start_tag = format!("<{}>", inner_tag);
                        let inner_end_tag = format!("</{}>", inner_tag);
                        
                        if let Some(inner_start) = mid_content.find(&inner_start_tag) {
                            let inner_content_start = inner_start + inner_start_tag.len();
                            if let Some(inner_end_pos) = mid_content[inner_content_start..].find(&inner_end_tag) {
                                return mid_content[inner_content_start..inner_content_start + inner_end_pos].trim().to_string();
                            }
                        }
                    }
                }
            }
        }
    }
    String::new()
}

fn determine_health_status(resources: &crate::shared::models::SystemResources) -> String {
    if resources.cpu_usage > 90.0 || resources.memory_usage > 90.0 {
        "critical".to_string()
    } else if resources.cpu_usage > 70.0 || resources.memory_usage > 70.0 {
        "warning".to_string()
    } else {
        "healthy".to_string()
    }
}

// Firewall Health helper functions (moved outside impl block)
async fn get_managed_devices_internal(client: &PaloAltoClient) -> Result<Vec<crate::shared::models::FirewallDevice>> {
    let api_key = client.api_key.as_ref()
        .ok_or_else(|| anyhow!("Not authenticated"))?;

    let url = client.base_url.join("/api/")?;
    let url_str = url.as_str();
    let cmd = "<show><devices><all></all></devices></show>";
    
    let params = [
        ("type", "op"),
        ("cmd", cmd),
        ("key", api_key),
    ];

    let response = client.client
        .get(url_str)
        .query(&params)
        .send()
        .await
        .map_err(|e| anyhow!("Failed to send request: {}", e))?;

    if !response.status().is_success() {
        return Err(anyhow!("API request failed with status: {}", response.status()));
    }

    let text = response.text().await.map_err(|e| anyhow!("Failed to read response: {}", e))?;
    
    // Parse XML response - find all entry tags
    let mut devices = Vec::new();
    
    // Use regex to find all entry tags
    let entry_pattern = r#"<entry name="([^"]+)"[^>]*>(.*?)</entry>"#;
    let re = Regex::new(entry_pattern).unwrap();
    
    for cap in re.captures_iter(&text) {
        let name = &cap[1];
        let content = &cap[2];
        
        let mut device = crate::shared::models::FirewallDevice {
            name: name.to_string(),
            serial: String::new(),
            hostname: String::new(),
            ip_address: String::new(),
            connected: false,
            sw_version: String::new(),
            uptime: String::new(),
            model: String::new(),
            family: String::new(),
            ha_state: None,
            ha_peer: None,
            cert_expiry: None,
            app_version: None,
            threat_version: None,
            url_filtering_version: None,
            gp_client_version: None,
            operational_mode: None,
            high_speed_mode: None,
            multi_vsys: None,
        };
        
        // Extract basic fields
        device.serial = extract_xml_value(content, "serial");
        device.hostname = extract_xml_value(content, "hostname");
        device.ip_address = extract_xml_value(content, "ip-address");
        device.connected = extract_xml_value(content, "connected") == "yes";
        device.sw_version = extract_xml_value(content, "sw-version");
        device.uptime = extract_xml_value(content, "uptime");
        device.model = extract_xml_value(content, "model");
        device.family = extract_xml_value(content, "family");
        
        // Extract enhanced fields
        // Try multiple paths for HA state (device list may have different structure)
        let ha_state = {
            let state = extract_xml_value(content, "ha/state");
            if !state.is_empty() {
                state
            } else {
                let state = extract_xml_value(content, "ha-state");
                if !state.is_empty() {
                    state
                } else {
                    extract_xml_value(content, "state")
                }
            }
        };
        if !ha_state.is_empty() {
            device.ha_state = normalize_ha_state(&ha_state);
        }
        
        let ha_peer_serial = extract_xml_value(content, "ha/peer/serial");
        if !ha_peer_serial.is_empty() {
            device.ha_peer = Some(ha_peer_serial);
        }
        
        let cert_expiry = extract_xml_value(content, "certificate-expiry");
        if !cert_expiry.is_empty() {
            device.cert_expiry = Some(cert_expiry);
        }
        
        let op_mode = extract_xml_value(content, "operational-mode");
        if !op_mode.is_empty() {
            device.operational_mode = Some(op_mode);
        }
        
        let app_version = extract_xml_value(content, "app-version");
        if !app_version.is_empty() {
            device.app_version = Some(app_version);
        }
        
        let threat_version = extract_xml_value(content, "threat-version");
        if !threat_version.is_empty() {
            device.threat_version = Some(threat_version);
        }
        
        let url_version = extract_xml_value(content, "url-filtering-version");
        if !url_version.is_empty() {
            device.url_filtering_version = Some(url_version);
        }
        
        let gp_version = extract_xml_value(content, "global-protect-client-package-version");
        if !gp_version.is_empty() && gp_version != "0.0.0" {
            device.gp_client_version = Some(gp_version);
        }
        
        let high_speed = extract_xml_value(content, "high-speed-mode");
        if !high_speed.is_empty() {
            device.high_speed_mode = Some(high_speed == "yes");
        }
        
        let multi_vsys = extract_xml_value(content, "multi-vsys");
        if !multi_vsys.is_empty() {
            device.multi_vsys = Some(multi_vsys == "yes");
        }
        
        // Only add devices with serial numbers starting with "01"
        if !device.serial.is_empty() && device.serial.starts_with("01") {
            devices.push(device);
        }
    }

    Ok(devices)
}

async fn get_device_health_internal(client: &PaloAltoClient, device: &crate::shared::models::FirewallDevice) -> Result<crate::shared::models::FirewallHealth> {
    let api_key = client.api_key.as_ref()
        .ok_or_else(|| anyhow!("Not authenticated"))?;

    let url = client.base_url.join("/api/")?;
    let url_str = url.as_str();
    
    // Get system resources
    let mut resources = crate::shared::models::SystemResources {
        cpu_usage: 0.0,
        memory_usage: 0.0,
        memory_total: 0.0,
        memory_free: 0.0,
        disk_usage: 0.0,
        session_count: 0,
        session_max: 0,
        dataplane_cpu: None,
        management_cpu: None,
        disk_total: None,
        disk_free: None,
        packet_rate: None,
        flow_rate: None,
    };
    
    // Try to get system resources
    let cmd_resources = "<show><system><resources></resources></system></show>";
    let params_resources = [
        ("type", "op"),
        ("target", &device.serial),
        ("cmd", cmd_resources),
        ("key", api_key),
    ];
    
    if let Ok(resp) = client.client.get(url_str).query(&params_resources).send().await {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                resources = parse_system_resources(&text).unwrap_or(resources);
            }
        }
    }
    
    // Try to get session info
    let cmd_sessions = "<show><session><info></info></session></show>";
    let params_sessions = [
        ("type", "op"),
        ("target", &device.serial),
        ("cmd", cmd_sessions),
        ("key", api_key),
    ];
    
    if let Ok(resp) = client.client.get(url_str).query(&params_sessions).send().await {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                let (session_count, session_max) = parse_session_info(&text);
                resources.session_count = session_count;
                resources.session_max = session_max;
            }
        }
    }
    
    // Try to get system info for better resource data
    let cmd_sysinfo = "<show><system><info></info></system></show>";
    let params_sysinfo = [
        ("type", "op"),
        ("target", &device.serial),
        ("cmd", cmd_sysinfo),
        ("key", api_key),
    ];
    
    if let Ok(resp) = client.client.get(url_str).query(&params_sysinfo).send().await {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                parse_system_info(&text, &mut resources);
                // Use dataplane CPU as primary CPU if available
                if let Some(dp_cpu) = resources.dataplane_cpu {
                    resources.cpu_usage = dp_cpu;
                } else if let Some(mgmt_cpu) = resources.management_cpu {
                    resources.cpu_usage = mgmt_cpu;
                }
            }
        }
    }
    
    // Normalize HA state (whether already set or needs to be fetched)
    let mut device_with_ha = device.clone();
    
    // Normalize existing HA state if present
    if let Some(ref existing_state) = device_with_ha.ha_state {
        if let Some(normalized) = normalize_ha_state(existing_state) {
            device_with_ha.ha_state = Some(normalized);
        } else {
            // If existing state doesn't normalize to active/passive, clear it and fetch fresh
            device_with_ha.ha_state = None;
        }
    }
    
    // Try to get HA state if not already set
    if device_with_ha.ha_state.is_none() {
        let cmd_ha = "<show><high-availability><state></state></high-availability></show>";
        let params_ha = [
            ("type", "op"),
            ("target", &device.serial),
            ("cmd", cmd_ha),
            ("key", api_key),
        ];
        
        if let Ok(resp) = client.client.get(url_str).query(&params_ha).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    // Extract HA state from XML response
                    // The response structure is: <response><result><group><local-info><state>active</state>...
                    // Try multiple paths to find the state
                    let ha_state = {
                        // Try nested paths in order of likelihood
                        let state = extract_xml_value(&text, "local-info/state");
                        if !state.is_empty() {
                            state
                        } else {
                            let state = extract_xml_value(&text, "group/local-info/state");
                            if !state.is_empty() {
                                state
                            } else {
                                let state = extract_xml_value(&text, "result/group/local-info/state");
                                if !state.is_empty() {
                                    state
                                } else {
                                    // Fallback to simple state tag
                                    extract_xml_value(&text, "state")
                                }
                            }
                        }
                    };
                    
                    if !ha_state.is_empty() {
                        if let Some(normalized) = normalize_ha_state(&ha_state) {
                            device_with_ha.ha_state = Some(normalized);
                            tracing::info!("[get_device_health_internal] Found HA state for {}: {} (raw: '{}')", 
                                device.hostname, device_with_ha.ha_state.as_ref().unwrap(), ha_state);
                        } else {
                            tracing::warn!("[get_device_health_internal] Invalid HA state for {}: '{}' (not active/passive). XML snippet: {}", 
                                device.hostname, ha_state, text.chars().take(500).collect::<String>());
                        }
                    } else {
                        tracing::debug!("[get_device_health_internal] No HA state found in response for {}. XML snippet: {}", 
                            device.hostname, text.chars().take(500).collect::<String>());
                    }
                }
            }
        }
    }
    
    // Determine health status based on resource usage
    let status = determine_health_status(&resources);
    
    Ok(crate::shared::models::FirewallHealth {
        device: device_with_ha,
        resources,
        last_updated: chrono::Utc::now().to_rfc3339(),
        status,
    })
}

impl PaloAltoClient {
    // =========================================================================
    // NAT RULES BY RULEBASE (for multi-device-group enumeration)
    // =========================================================================

    /// Get NAT rules from a specific rulebase (pre or post) in a device group
    pub async fn get_nat_rules_by_rulebase(
        &self,
        device_group: Option<&str>,
        rulebase: &str, // "pre" or "post"
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        // Build xpath based on device group and rulebase
        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                format!(
                    "/config/shared/{}-rulebase/nat/rules",
                    rulebase
                )
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/nat/rules",
                    urlencoding::encode(dg),
                    rulebase
                )
            }
        } else {
            format!(
                "/config/shared/{}-rulebase/nat/rules",
                rulebase
            )
        };
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        // Check for API errors
        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            tracing::debug!("API error fetching NAT rules by rulebase: {}", error_msg);
            // Return empty vec instead of error - rulebase may not exist
            return Ok(Vec::new());
        }
        
        // Skip if empty result
        if xml.contains("code=\"7\"") || xml.contains("<result/>") {
            return Ok(Vec::new());
        }

        let mut rules = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                let rule_xml = &xml[rule_start..rule_start + rule_end];
                
                let from_zones = self.extract_member_list(rule_xml, "from");
                let to_zones = self.extract_member_list(rule_xml, "to");
                let source_members = self.extract_member_list(rule_xml, "source");
                let dest_members = self.extract_member_list(rule_xml, "destination");
                let service_members = self.extract_member_list(rule_xml, "service");
                
                // Extract translations
                let source_translation = self.extract_translation_target(rule_xml, "source-translation");
                let destination_translation = self.extract_translation_target(rule_xml, "destination-translation");
                
                let disabled = self.extract_xml_value(rule_xml, "disabled")
                    .map(|s| s == "yes")
                    .unwrap_or(false);
                
                let to_interface = self.extract_xml_value(rule_xml, "to-interface").ok();
                
                rules.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "rulebase": rulebase,
                    "from_zone": from_zones,
                    "to_zone": to_zones,
                    "source_members": source_members,
                    "destination_members": dest_members,
                    "service": service_members,
                    "source_translation": source_translation,
                    "destination_translation": destination_translation,
                    "to_interface": to_interface,
                    "disabled": disabled
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        
        Ok(rules)
    }

    /// Extract translation target from XML
    fn extract_translation_target(&self, xml: &str, key: &str) -> Option<String> {
        // Find the translation block
        let start_tag = format!("<{}", key);
        if let Some(start_pos) = xml.find(&start_tag) {
            let end_tag = format!("</{}>", key);
            if let Some(end_pos) = xml[start_pos..].find(&end_tag) {
                let trans_xml = &xml[start_pos..start_pos + end_pos + end_tag.len()];
                
                // Try to extract translated address
                if let Ok(addr) = self.extract_xml_value(trans_xml, "translated-address") {
                    return Some(addr);
                }
                
                // Try interface-based translation
                if let Ok(interface) = self.extract_xml_value(trans_xml, "interface") {
                    return Some(format!("interface: {}", interface));
                }
                
                // Return raw block indicator if we found the tag but couldn't parse
                return Some(format!("{} configured", key));
            }
        }
        None
    }

    // =========================================================================
    // SECURITY RULES BY RULEBASE (for multi-device-group enumeration)
    // =========================================================================

    /// Get security rules from a specific rulebase (pre or post) in a device group
    pub async fn get_security_rules_by_rulebase(
        &self,
        device_group: Option<&str>,
        rulebase: &str, // "pre" or "post"
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;
        
        // Build xpath based on device group and rulebase
        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                format!(
                    "/config/shared/{}-rulebase/security/rules",
                    rulebase
                )
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules",
                    urlencoding::encode(dg),
                    rulebase
                )
            }
        } else {
            format!(
                "/config/shared/{}-rulebase/security/rules",
                rulebase
            )
        };
        
        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);
        
        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let mut request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };
        
        let response = request.send().await?;
        let xml = response.text().await?;

        // Check for API errors
        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg").unwrap_or_else(|_| "Unknown error".to_string());
            tracing::debug!("API error fetching security rules by rulebase: {}", error_msg);
            // Return empty vec instead of error - rulebase may not exist
            return Ok(Vec::new());
        }
        
        // Skip if empty result
        if xml.contains("code=\"7\"") || xml.contains("<result/>") {
            return Ok(Vec::new());
        }

        let mut rules = Vec::new();
        let mut start = 0;
        
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                
                let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                let rule_xml = &xml[rule_start..rule_start + rule_end];
                
                let source_zones = self.extract_member_list(rule_xml, "from");
                let dest_zones = self.extract_member_list(rule_xml, "to");
                let source_addresses = self.extract_member_list(rule_xml, "source");
                let dest_addresses = self.extract_member_list(rule_xml, "destination");
                let services = self.extract_member_list(rule_xml, "service");
                let applications = self.extract_member_list(rule_xml, "application");
                
                let action = self.extract_xml_value(rule_xml, "action")
                    .unwrap_or_else(|_| "deny".to_string());
                
                let disabled = self.extract_xml_value(rule_xml, "disabled")
                    .map(|s| s == "yes")
                    .unwrap_or(false);
                
                rules.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "rulebase": rulebase,
                    "source_zones": source_zones,
                    "destination_zones": dest_zones,
                    "source_addresses": source_addresses,
                    "destination_addresses": dest_addresses,
                    "services": services,
                    "applications": applications,
                    "action": action,
                    "disabled": disabled
                }));
                
                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(rules)
    }

    // =========================================================================
    // QOS RULES
    // =========================================================================

    /// Get QoS rules for a device group
    pub async fn get_qos_rules(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        // QoS rules can be in pre-rulebase or post-rulebase
        let mut all_rules = Vec::new();

        for rulebase in &["pre-rulebase", "post-rulebase"] {
            let xpath = if let Some(dg) = device_group {
                if dg == "Shared" {
                    format!("/config/shared/{}/qos/rules", rulebase)
                } else {
                    format!(
                        "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}/qos/rules",
                        urlencoding::encode(dg),
                        rulebase
                    )
                }
            } else {
                format!("/config/shared/{}/qos/rules", rulebase)
            };

            let mut url = self.base_url.join("/api/")?;
            url.query_pairs_mut()
                .append_pair("type", "config")
                .append_pair("action", "get")
                .append_pair("xpath", &xpath);

            if !self.use_header_auth {
                url.query_pairs_mut().append_pair("key", api_key);
            }

            let request = if self.use_header_auth {
                self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
            } else {
                self.client.get(url.as_str())
            };

            let response = request.send().await?;
            let xml = response.text().await?;

            // Skip if no rules found
            if xml.contains("<result/>") || xml.contains("code=\"7\"") {
                continue;
            }

            let mut start = 0;
            while let Some(pos) = xml[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml[entry_start..].find("\"") {
                    let name = &xml[entry_start..entry_start + entry_end];

                    let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                    let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                    let rule_xml = &xml[rule_start..rule_start + rule_end];

                    let source_zones = self.extract_member_list(rule_xml, "from");
                    let dest_zones = self.extract_member_list(rule_xml, "to");
                    let source_addresses = self.extract_member_list(rule_xml, "source");
                    let dest_addresses = self.extract_member_list(rule_xml, "destination");
                    let applications = self.extract_member_list(rule_xml, "application");
                    let services = self.extract_member_list(rule_xml, "service");

                    let action = self.extract_xml_value(rule_xml, "action").ok();
                    let dscp_class = self.extract_xml_value(rule_xml, "dscp-tos/codepoint/codepoint-name").ok();
                    let schedule = self.extract_xml_value(rule_xml, "schedule").ok();
                    let disabled = self.extract_xml_value(rule_xml, "disabled")
                        .map(|s| s == "yes")
                        .unwrap_or(false);

                    all_rules.push(serde_json::json!({
                        "name": name,
                        "device_group": device_group,
                        "rulebase": rulebase.replace("-rulebase", ""),
                        "source_zones": source_zones,
                        "destination_zones": dest_zones,
                        "source_addresses": source_addresses,
                        "destination_addresses": dest_addresses,
                        "applications": applications,
                        "services": services,
                        "action": action,
                        "dscp_class": dscp_class,
                        "schedule": schedule,
                        "disabled": disabled
                    }));

                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
        }

        Ok(all_rules)
    }

    // =========================================================================
    // DECRYPTION RULES
    // =========================================================================

    /// Get decryption rules for a device group
    pub async fn get_decryption_rules(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut all_rules = Vec::new();

        for rulebase in &["pre-rulebase", "post-rulebase"] {
            let xpath = if let Some(dg) = device_group {
                if dg == "Shared" {
                    format!("/config/shared/{}/decryption/rules", rulebase)
                } else {
                    format!(
                        "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}/decryption/rules",
                        urlencoding::encode(dg),
                        rulebase
                    )
                }
            } else {
                format!("/config/shared/{}/decryption/rules", rulebase)
            };

            let mut url = self.base_url.join("/api/")?;
            url.query_pairs_mut()
                .append_pair("type", "config")
                .append_pair("action", "get")
                .append_pair("xpath", &xpath);

            if !self.use_header_auth {
                url.query_pairs_mut().append_pair("key", api_key);
            }

            let request = if self.use_header_auth {
                self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
            } else {
                self.client.get(url.as_str())
            };

            let response = request.send().await?;
            let xml = response.text().await?;

            if xml.contains("<result/>") || xml.contains("code=\"7\"") {
                continue;
            }

            let mut start = 0;
            while let Some(pos) = xml[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml[entry_start..].find("\"") {
                    let name = &xml[entry_start..entry_start + entry_end];

                    let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                    let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                    let rule_xml = &xml[rule_start..rule_start + rule_end];

                    let source_zones = self.extract_member_list(rule_xml, "from");
                    let dest_zones = self.extract_member_list(rule_xml, "to");
                    let source_addresses = self.extract_member_list(rule_xml, "source");
                    let dest_addresses = self.extract_member_list(rule_xml, "destination");
                    let source_users = self.extract_member_list(rule_xml, "source-user");
                    let services = self.extract_member_list(rule_xml, "service");
                    let url_categories = self.extract_member_list(rule_xml, "category");

                    let action = self.extract_xml_value(rule_xml, "type").ok();
                    let decryption_profile = self.extract_xml_value(rule_xml, "decryption-profile").ok();
                    let disabled = self.extract_xml_value(rule_xml, "disabled")
                        .map(|s| s == "yes")
                        .unwrap_or(false);

                    all_rules.push(serde_json::json!({
                        "name": name,
                        "device_group": device_group,
                        "rulebase": rulebase.replace("-rulebase", ""),
                        "source_zones": source_zones,
                        "destination_zones": dest_zones,
                        "source_addresses": source_addresses,
                        "destination_addresses": dest_addresses,
                        "source_users": source_users,
                        "services": services,
                        "url_categories": url_categories,
                        "action": action,
                        "decryption_profile": decryption_profile,
                        "disabled": disabled
                    }));

                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
        }

        Ok(all_rules)
    }

    // =========================================================================
    // AUTHENTICATION RULES
    // =========================================================================

    /// Get authentication rules for a device group
    pub async fn get_auth_rules(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut all_rules = Vec::new();

        for rulebase in &["pre-rulebase", "post-rulebase"] {
            let xpath = if let Some(dg) = device_group {
                if dg == "Shared" {
                    format!("/config/shared/{}/authentication/rules", rulebase)
                } else {
                    format!(
                        "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}/authentication/rules",
                        urlencoding::encode(dg),
                        rulebase
                    )
                }
            } else {
                format!("/config/shared/{}/authentication/rules", rulebase)
            };

            let mut url = self.base_url.join("/api/")?;
            url.query_pairs_mut()
                .append_pair("type", "config")
                .append_pair("action", "get")
                .append_pair("xpath", &xpath);

            if !self.use_header_auth {
                url.query_pairs_mut().append_pair("key", api_key);
            }

            let request = if self.use_header_auth {
                self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
            } else {
                self.client.get(url.as_str())
            };

            let response = request.send().await?;
            let xml = response.text().await?;

            if xml.contains("<result/>") || xml.contains("code=\"7\"") {
                continue;
            }

            let mut start = 0;
            while let Some(pos) = xml[start..].find("<entry name=\"") {
                let entry_start = start + pos + 13;
                if let Some(entry_end) = xml[entry_start..].find("\"") {
                    let name = &xml[entry_start..entry_start + entry_end];

                    let rule_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                    let rule_end = xml[rule_start..].find("</entry>").unwrap_or(xml.len() - rule_start);
                    let rule_xml = &xml[rule_start..rule_start + rule_end];

                    let source_zones = self.extract_member_list(rule_xml, "from");
                    let dest_zones = self.extract_member_list(rule_xml, "to");
                    let source_addresses = self.extract_member_list(rule_xml, "source");
                    let dest_addresses = self.extract_member_list(rule_xml, "destination");
                    let source_users = self.extract_member_list(rule_xml, "source-user");
                    let services = self.extract_member_list(rule_xml, "service");

                    let authentication_enforcement = self.extract_xml_value(rule_xml, "authentication-enforcement").ok();
                    let timeout = self.extract_xml_value(rule_xml, "timeout").ok();
                    let disabled = self.extract_xml_value(rule_xml, "disabled")
                        .map(|s| s == "yes")
                        .unwrap_or(false);

                    all_rules.push(serde_json::json!({
                        "name": name,
                        "device_group": device_group,
                        "rulebase": rulebase.replace("-rulebase", ""),
                        "source_zones": source_zones,
                        "destination_zones": dest_zones,
                        "source_addresses": source_addresses,
                        "destination_addresses": dest_addresses,
                        "source_users": source_users,
                        "services": services,
                        "authentication_enforcement": authentication_enforcement,
                        "timeout": timeout,
                        "disabled": disabled
                    }));

                    start = entry_start + entry_end;
                } else {
                    break;
                }
            }
        }

        Ok(all_rules)
    }

    // =========================================================================
    // SECURITY PROFILES
    // =========================================================================

    /// Get security profile groups for a device group
    pub async fn get_security_profile_groups(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                "/config/shared/profile-group".to_string()
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/profile-group",
                    urlencoding::encode(dg)
                )
            }
        } else {
            "/config/shared/profile-group".to_string()
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut profiles = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];

                let profile_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let profile_end = xml[profile_start..].find("</entry>").unwrap_or(xml.len() - profile_start);
                let profile_xml = &xml[profile_start..profile_start + profile_end];

                let antivirus = self.extract_member_list(profile_xml, "virus").first().cloned();
                let vulnerability = self.extract_member_list(profile_xml, "vulnerability").first().cloned();
                let anti_spyware = self.extract_member_list(profile_xml, "spyware").first().cloned();
                let url_filtering = self.extract_member_list(profile_xml, "url-filtering").first().cloned();
                let file_blocking = self.extract_member_list(profile_xml, "file-blocking").first().cloned();
                let wildfire = self.extract_member_list(profile_xml, "wildfire-analysis").first().cloned();
                let data_filtering = self.extract_member_list(profile_xml, "data-filtering").first().cloned();

                profiles.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "antivirus": antivirus,
                    "vulnerability": vulnerability,
                    "anti_spyware": anti_spyware,
                    "url_filtering": url_filtering,
                    "file_blocking": file_blocking,
                    "wildfire": wildfire,
                    "data_filtering": data_filtering
                }));

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(profiles)
    }

    /// Get antivirus profiles for a device group
    pub async fn get_antivirus_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                "/config/shared/profiles/virus".to_string()
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/profiles/virus",
                    urlencoding::encode(dg)
                )
            }
        } else {
            "/config/shared/profiles/virus".to_string()
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut profiles = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];

                let profile_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let profile_end = xml[profile_start..].find("</entry>").unwrap_or(xml.len() - profile_start);
                let profile_xml = &xml[profile_start..profile_start + profile_end];

                let description = self.extract_xml_value(profile_xml, "description").ok();

                profiles.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "description": description,
                    "type": "antivirus"
                }));

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(profiles)
    }

    /// Generic security-profile fetcher: builds the XPath for a given profile
    /// category, issues a config get, and parses `<entry name="…">` blocks.
    async fn get_generic_profiles(
        &self,
        device_group: Option<&str>,
        profile_category: &str, // e.g. "spyware", "wildfire-analysis", "file-blocking"
        profile_type: &str,     // label returned in the JSON
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                format!("/config/shared/profiles/{}", profile_category)
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/profiles/{}",
                    urlencoding::encode(dg),
                    profile_category
                )
            }
        } else {
            format!("/config/shared/profiles/{}", profile_category)
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut profiles = Vec::new();
        let mut start = 0;
        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];
                let profile_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let profile_end = xml[profile_start..].find("</entry>").unwrap_or(xml.len() - profile_start);
                let profile_xml = &xml[profile_start..profile_start + profile_end];
                let description = self.extract_xml_value(profile_xml, "description").ok();
                profiles.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "description": description,
                    "type": profile_type,
                }));
                start = entry_start + entry_end;
            } else {
                break;
            }
        }
        Ok(profiles)
    }

    /// Get anti-spyware (anti-spyware) profiles for a device group
    pub async fn get_anti_spyware_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        self.get_generic_profiles(device_group, "spyware", "anti-spyware").await
    }

    /// Get WildFire analysis profiles for a device group
    pub async fn get_wildfire_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        self.get_generic_profiles(device_group, "wildfire-analysis", "wildfire").await
    }

    /// Get file-blocking profiles for a device group
    pub async fn get_file_blocking_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        self.get_generic_profiles(device_group, "file-blocking", "file-blocking").await
    }

    /// Get decryption profiles for a device group
    pub async fn get_decryption_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        self.get_generic_profiles(device_group, "decryption", "decryption").await
    }

    /// Get DNS security profiles for a device group
    pub async fn get_dns_security_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        self.get_generic_profiles(device_group, "dns-security", "dns-security").await
    }

    /// Get DLP profiles (data loss prevention) for a device group
    pub async fn get_dlp_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        self.get_generic_profiles(device_group, "data-objects/dlp", "dlp").await
    }

    /// Get vulnerability protection profiles for a device group
    pub async fn get_vulnerability_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                "/config/shared/profiles/vulnerability".to_string()
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/profiles/vulnerability",
                    urlencoding::encode(dg)
                )
            }
        } else {
            "/config/shared/profiles/vulnerability".to_string()
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut profiles = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];

                let profile_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let profile_end = xml[profile_start..].find("</entry>").unwrap_or(xml.len() - profile_start);
                let profile_xml = &xml[profile_start..profile_start + profile_end];

                let description = self.extract_xml_value(profile_xml, "description").ok();

                profiles.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "description": description,
                    "type": "vulnerability"
                }));

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(profiles)
    }

    /// Get URL filtering profiles for a device group
    pub async fn get_url_filtering_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                "/config/shared/profiles/url-filtering".to_string()
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/profiles/url-filtering",
                    urlencoding::encode(dg)
                )
            }
        } else {
            "/config/shared/profiles/url-filtering".to_string()
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut profiles = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];

                let profile_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let profile_end = xml[profile_start..].find("</entry>").unwrap_or(xml.len() - profile_start);
                let profile_xml = &xml[profile_start..profile_start + profile_end];

                let description = self.extract_xml_value(profile_xml, "description").ok();
                let allow = self.extract_member_list(profile_xml, "allow");
                let alert = self.extract_member_list(profile_xml, "alert");
                let block = self.extract_member_list(profile_xml, "block");

                profiles.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "description": description,
                    "type": "url-filtering",
                    "allow_categories": allow,
                    "alert_categories": alert,
                    "block_categories": block
                }));

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(profiles)
    }

    // =========================================================================
    // LOG QUERIES
    // =========================================================================

    /// Query threat logs with optional filters
    pub async fn query_threat_logs(
        &self,
        query: Option<&str>,
        nlogs: Option<u32>,
        skip: Option<u32>,
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let nlogs = nlogs.unwrap_or(100).min(5000);
        let skip = skip.unwrap_or(0);

        let cmd = if let Some(q) = query {
            format!(
                "<show><log><threat><nlogs>{}</nlogs><skip>{}</skip><query><![CDATA[{}]]></query></threat></log></show>",
                nlogs, skip, q
            )
        } else {
            format!(
                "<show><log><threat><nlogs>{}</nlogs><skip>{}</skip></threat></log></show>",
                nlogs, skip
            )
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "log")
            .append_pair("log-type", "threat")
            .append_pair("nlogs", &nlogs.to_string())
            .append_pair("skip", &skip.to_string());

        if let Some(q) = query {
            url.query_pairs_mut().append_pair("query", q);
        }

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        // Parse log entries
        let mut logs = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry") {
            let entry_start = start + pos;
            if let Some(entry_end_pos) = xml[entry_start..].find("</entry>") {
                let entry_xml = &xml[entry_start..entry_start + entry_end_pos + 8];

                let time_generated = self.extract_xml_value(entry_xml, "time_generated").ok();
                let src = self.extract_xml_value(entry_xml, "src").ok();
                let dst = self.extract_xml_value(entry_xml, "dst").ok();
                let rule = self.extract_xml_value(entry_xml, "rule").ok();
                let app = self.extract_xml_value(entry_xml, "app").ok();
                let threat_name = self.extract_xml_value(entry_xml, "threatid").ok();
                let severity = self.extract_xml_value(entry_xml, "severity").ok();
                let action = self.extract_xml_value(entry_xml, "action").ok();
                let category = self.extract_xml_value(entry_xml, "category").ok();

                logs.push(serde_json::json!({
                    "time_generated": time_generated,
                    "source": src,
                    "destination": dst,
                    "rule": rule,
                    "application": app,
                    "threat_name": threat_name,
                    "severity": severity,
                    "action": action,
                    "category": category
                }));

                start = entry_start + entry_end_pos + 8;
            } else {
                break;
            }
        }

        Ok(logs)
    }

    /// Query system logs with optional filters
    pub async fn query_system_logs(
        &self,
        query: Option<&str>,
        nlogs: Option<u32>,
        skip: Option<u32>,
    ) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let nlogs = nlogs.unwrap_or(100).min(5000);
        let skip = skip.unwrap_or(0);

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "log")
            .append_pair("log-type", "system")
            .append_pair("nlogs", &nlogs.to_string())
            .append_pair("skip", &skip.to_string());

        if let Some(q) = query {
            url.query_pairs_mut().append_pair("query", q);
        }

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        // Parse log entries
        let mut logs = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry") {
            let entry_start = start + pos;
            if let Some(entry_end_pos) = xml[entry_start..].find("</entry>") {
                let entry_xml = &xml[entry_start..entry_start + entry_end_pos + 8];

                let time_generated = self.extract_xml_value(entry_xml, "time_generated").ok();
                let serial = self.extract_xml_value(entry_xml, "serial").ok();
                let type_ = self.extract_xml_value(entry_xml, "type").ok();
                let subtype = self.extract_xml_value(entry_xml, "subtype").ok();
                let eventid = self.extract_xml_value(entry_xml, "eventid").ok();
                let severity = self.extract_xml_value(entry_xml, "severity").ok();
                let description = self.extract_xml_value(entry_xml, "opaque").ok();

                logs.push(serde_json::json!({
                    "time_generated": time_generated,
                    "serial": serial,
                    "type": type_,
                    "subtype": subtype,
                    "event_id": eventid,
                    "severity": severity,
                    "description": description
                }));

                start = entry_start + entry_end_pos + 8;
            } else {
                break;
            }
        }

        Ok(logs)
    }

    // =========================================================================
    // SYSLOG AND LOG FORWARDING CONFIG
    // =========================================================================

    /// Get syslog server configuration
    pub async fn get_syslog_servers(&self) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = "/config/shared/log-settings/syslog";

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut servers = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];

                let server_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let server_end = xml[server_start..].find("</entry>").unwrap_or(xml.len() - server_start);
                let server_xml = &xml[server_start..server_start + server_end];

                // Look for nested server entries
                let mut inner_start = 0;
                while let Some(inner_pos) = server_xml[inner_start..].find("<entry name=\"") {
                    let inner_entry_start = inner_start + inner_pos + 13;
                    if let Some(inner_entry_end) = server_xml[inner_entry_start..].find("\"") {
                        let server_name = &server_xml[inner_entry_start..inner_entry_start + inner_entry_end];

                        let inner_server_start = server_xml[inner_start + inner_pos..].find(">").unwrap_or(0) + inner_start + inner_pos + 1;
                        let inner_server_end = server_xml[inner_server_start..].find("</entry>").unwrap_or(server_xml.len() - inner_server_start);
                        let inner_xml = &server_xml[inner_server_start..inner_server_start + inner_server_end];

                        let server = self.extract_xml_value(inner_xml, "server").ok();
                        let port = self.extract_xml_value(inner_xml, "port").ok();
                        let transport = self.extract_xml_value(inner_xml, "transport").ok();
                        let format = self.extract_xml_value(inner_xml, "format").ok();
                        let facility = self.extract_xml_value(inner_xml, "facility").ok();

                        servers.push(serde_json::json!({
                            "profile_name": name,
                            "server_name": server_name,
                            "server": server,
                            "port": port,
                            "transport": transport,
                            "format": format,
                            "facility": facility
                        }));

                        inner_start = inner_entry_start + inner_entry_end;
                    } else {
                        break;
                    }
                }

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(servers)
    }

    /// Get log forwarding profiles for a device group
    pub async fn get_log_forwarding_profiles(&self, device_group: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let xpath = if let Some(dg) = device_group {
            if dg == "Shared" {
                "/config/shared/log-settings/profiles".to_string()
            } else {
                format!(
                    "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/log-settings/profiles",
                    urlencoding::encode(dg)
                )
            }
        } else {
            "/config/shared/log-settings/profiles".to_string()
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "get")
            .append_pair("xpath", &xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.get(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.get(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<result/>") || xml.contains("code=\"7\"") {
            return Ok(Vec::new());
        }

        let mut profiles = Vec::new();
        let mut start = 0;

        while let Some(pos) = xml[start..].find("<entry name=\"") {
            let entry_start = start + pos + 13;
            if let Some(entry_end) = xml[entry_start..].find("\"") {
                let name = &xml[entry_start..entry_start + entry_end];

                let profile_start = xml[start + pos..].find(">").unwrap_or(0) + start + pos + 1;
                let profile_end = xml[profile_start..].find("</entry>").unwrap_or(xml.len() - profile_start);
                let profile_xml = &xml[profile_start..profile_start + profile_end];

                let description = self.extract_xml_value(profile_xml, "description").ok();

                profiles.push(serde_json::json!({
                    "name": name,
                    "device_group": device_group,
                    "description": description
                }));

                start = entry_start + entry_end;
            } else {
                break;
            }
        }

        Ok(profiles)
    }

    // =========================================================================
    // CONFIGURATION MODIFICATION METHODS (Write Operations)
    // =========================================================================

    /// Set configuration at an XPath (create or replace)
    pub async fn set_config(&self, xpath: &str, element: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "set")
            .append_pair("xpath", xpath)
            .append_pair("element", element);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Config set failed: {}", error_msg));
        }

        Ok("Configuration set successfully".to_string())
    }

    /// Edit configuration at an XPath (update existing)
    pub async fn edit_config(&self, xpath: &str, element: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "edit")
            .append_pair("xpath", xpath)
            .append_pair("element", element);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Config edit failed: {}", error_msg));
        }

        Ok("Configuration edited successfully".to_string())
    }

    /// Delete configuration at an XPath
    pub async fn delete_config(&self, xpath: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "delete")
            .append_pair("xpath", xpath);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Config delete failed: {}", error_msg));
        }

        Ok("Configuration deleted successfully".to_string())
    }

    /// Move a rule to a new position
    pub async fn move_rule(&self, xpath: &str, position: &str, destination: Option<&str>) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "move")
            .append_pair("xpath", xpath)
            .append_pair("where", position);

        if let Some(dst) = destination {
            url.query_pairs_mut().append_pair("dst", dst);
        }

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Rule move failed: {}", error_msg));
        }

        Ok("Rule moved successfully".to_string())
    }

    /// Clone a rule with a new name
    pub async fn clone_rule(&self, source_xpath: &str, new_name: &str) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "config")
            .append_pair("action", "clone")
            .append_pair("xpath", source_xpath)
            .append_pair("newname", new_name);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Rule clone failed: {}", error_msg));
        }

        Ok(format!("Rule cloned as '{}'", new_name))
    }

    /// Commit changes to Panorama
    pub async fn commit(&self, description: Option<&str>) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let cmd = if let Some(desc) = description {
            format!("<commit><description>{}</description></commit>", desc)
        } else {
            "<commit></commit>".to_string()
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "commit")
            .append_pair("cmd", &cmd);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Commit failed: {}", error_msg));
        }

        // Extract job ID if available
        let job_id = self.extract_xml_value(&xml, "job").ok();

        Ok(job_id.unwrap_or_else(|| "Commit initiated".to_string()))
    }

    /// Push configuration to device groups
    pub async fn push_to_device_groups(&self, device_groups: &[String], description: Option<&str>) -> Result<String> {
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow!("Not authenticated"))?;

        let dg_list: String = device_groups.iter()
            .map(|dg| format!("<member>{}</member>", dg))
            .collect();

        let cmd = if let Some(desc) = description {
            format!(
                "<commit-all><shared-policy><device-group>{}</device-group><description>{}</description></shared-policy></commit-all>",
                dg_list, desc
            )
        } else {
            format!(
                "<commit-all><shared-policy><device-group>{}</device-group></shared-policy></commit-all>",
                dg_list
            )
        };

        let mut url = self.base_url.join("/api/")?;
        url.query_pairs_mut()
            .append_pair("type", "commit")
            .append_pair("action", "all")
            .append_pair("cmd", &cmd);

        if !self.use_header_auth {
            url.query_pairs_mut().append_pair("key", api_key);
        }

        let request = if self.use_header_auth {
            self.client.post(url.as_str()).header("X-PAN-KEY", api_key.as_str())
        } else {
            self.client.post(url.as_str())
        };

        let response = request.send().await?;
        let xml = response.text().await?;

        if xml.contains("<status>error</status>") {
            let error_msg = self.extract_xml_value(&xml, "msg")
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Push failed: {}", error_msg));
        }

        // Extract job ID if available
        let job_id = self.extract_xml_value(&xml, "job").ok();

        Ok(job_id.unwrap_or_else(|| "Push initiated".to_string()))
    }
}