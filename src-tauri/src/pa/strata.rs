// Strata Cloud Manager API Client
// Uses OAuth2 authentication with client_id and client_secret

use crate::shared::models::FirewallDevice;
use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;
use tracing;

const STRATA_API_BASE: &str = "https://api.strata.paloaltonetworks.com";

#[derive(Debug)]
pub struct StrataClient {
    client: Client,
    access_token: Option<String>,
    client_id: String,
    client_secret: String,
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    token_type: String,
    expires_in: Option<u64>,
    #[serde(default)]
    scope: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StrataDevice {
    #[serde(rename = "deviceId")]
    device_id: String,
    #[serde(rename = "hostname")]
    hostname: Option<String>,
    #[serde(rename = "serialNumber")]
    serial: Option<String>,
    #[serde(rename = "model")]
    model: Option<String>,
    #[serde(rename = "family")]
    family: Option<String>,
    #[serde(rename = "swVersion")]
    sw_version: Option<String>,
    #[serde(rename = "ipAddress")]
    ip_address: Option<String>,
    #[serde(rename = "haState")]
    ha_state: Option<String>,
    #[serde(rename = "operationalMode")]
    operational_mode: Option<String>,
    #[serde(rename = "deviceGroup")]
    device_group: Option<String>,
    #[serde(rename = "template")]
    template: Option<String>,
    #[serde(rename = "lastSeen")]
    last_seen: Option<String>,
    #[serde(rename = "status")]
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StrataDevicesResponse {
    #[serde(default)]
    data: Vec<StrataDevice>,
    #[serde(default)]
    count: Option<u32>,
}

impl StrataClient {
    pub async fn new(client_id: String, client_secret: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .user_agent("PA-CNTRL/0.1.0")
            .build()?;

        let mut strata_client = Self {
            client,
            access_token: None,
            client_id,
            client_secret,
        };

        // Authenticate and get access token
        strata_client.authenticate().await?;

        Ok(strata_client)
    }

    async fn authenticate(&mut self) -> Result<()> {
        let token_url = format!("{}/oauth2/access_token", STRATA_API_BASE);
        
        let params = [
            ("grant_type", "client_credentials"),
            ("client_id", &self.client_id),
            ("client_secret", &self.client_secret),
        ];

        let response = self.client
            .post(&token_url)
            .form(&params)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to authenticate with Strata: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!("Strata authentication failed with status {}: {}", status, text));
        }

        let token_response: OAuthTokenResponse = response.json().await
            .map_err(|e| anyhow!("Failed to parse OAuth token response: {}", e))?;

        self.access_token = Some(token_response.access_token);
        tracing::info!("Successfully authenticated with Strata Cloud Manager");

        Ok(())
    }

    fn get_access_token(&self) -> Result<&str> {
        self.access_token.as_deref()
            .ok_or_else(|| anyhow!("Not authenticated with Strata"))
    }

    /// Get all devices from Strata Cloud Manager
    pub async fn get_devices(&self) -> Result<Vec<FirewallDevice>> {
        let access_token = self.get_access_token()?;
        
        // Strata API endpoint for NGFW devices
        let url = format!("{}/ngfw/devices", STRATA_API_BASE);
        
        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| anyhow!("Failed to fetch devices from Strata: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!("Strata API request failed with status {}: {}", status, text));
        }

        let devices_response: StrataDevicesResponse = response.json().await
            .map_err(|e| anyhow!("Failed to parse Strata devices response: {}", e))?;

        // Convert Strata devices to FirewallDevice format
        // Note: Strata API returns different structure, we'll convert to match Panorama format
        let firewall_devices: Vec<FirewallDevice> = devices_response.data
            .into_iter()
            .map(|d| {
                let hostname = d.hostname.clone().unwrap_or_else(|| d.device_id.clone());
                let serial = d.serial.clone().unwrap_or_else(|| d.device_id.clone());
                
                FirewallDevice {
                    name: hostname.clone(),
                    serial: serial.clone(),
                    hostname,
                    ip_address: d.ip_address.unwrap_or_default(),
                    connected: d.status.as_ref().map(|s| s == "connected" || s == "online").unwrap_or(false),
                    sw_version: d.sw_version.unwrap_or_default(),
                    uptime: String::new(), // Strata may not provide uptime directly
                    model: d.model.unwrap_or_default(),
                    family: d.family.unwrap_or_default(),
                    ha_state: d.ha_state,
                    ha_peer: None,
                    cert_expiry: None,
                    app_version: None,
                    threat_version: None,
                    url_filtering_version: None,
                    gp_client_version: None,
                    operational_mode: d.operational_mode,
                    high_speed_mode: None,
                    multi_vsys: None,
                }
            })
            .collect();

        Ok(firewall_devices)
    }

    /// Get available tenants from Strata Cloud Manager
    pub async fn get_tenants(&self) -> Result<Vec<String>> {
        let access_token = self.get_access_token()?;
        
        // Strata tenants/orgs endpoint
        let url = format!("{}/orgs", STRATA_API_BASE);
        
        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| anyhow!("Failed to fetch tenants from Strata: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!("Strata tenants API request failed with status {}: {}", status, text));
        }

        // Parse response - Strata API may return orgs in different formats
        let response_json: serde_json::Value = response.json().await
            .map_err(|e| anyhow!("Failed to parse Strata tenants response: {}", e))?;
        
        // Extract tenant/org names from response
        // Response format may be: { "data": [{ "name": "...", "id": "..." }] } or { "orgs": [...] }
        let mut tenants = Vec::new();
        if let Some(data) = response_json.get("data").and_then(|d| d.as_array()) {
            for org in data {
                if let Some(name) = org.get("name").and_then(|n| n.as_str()) {
                    tenants.push(name.to_string());
                } else if let Some(id) = org.get("id").and_then(|i| i.as_str()) {
                    tenants.push(id.to_string());
                }
            }
        } else if let Some(orgs) = response_json.get("orgs").and_then(|o| o.as_array()) {
            for org in orgs {
                if let Some(name) = org.get("name").and_then(|n| n.as_str()) {
                    tenants.push(name.to_string());
                } else if let Some(id) = org.as_str() {
                    tenants.push(id.to_string());
                }
            }
        }
        
        // If no tenants found, return empty list (user may not have multi-tenant access)
        Ok(tenants)
    }

    /// Get logs from Strata Cloud Manager
    /// Note: Strata log API structure may differ from Panorama
    pub async fn get_logs(
        &self,
        log_type: &str,
        time_window_hours: u32,
        limit: u32,
        tenant: Option<&str>,
    ) -> Result<Vec<serde_json::Value>> {
        let access_token = self.get_access_token()?;
        
        // Strata log query endpoint
        // Note: Actual endpoint may vary based on Strata API version
        let url = format!("{}/logs/query", STRATA_API_BASE);
        
        // Calculate time range
        let end_time = chrono::Utc::now();
        let start_time = end_time - chrono::Duration::hours(time_window_hours as i64);
        
        let start_time_str = start_time.to_rfc3339();
        let end_time_str = end_time.to_rfc3339();
        let limit_str = limit.to_string();
        
        let mut query_params = vec![
            ("log_type", log_type),
            ("start_time", start_time_str.as_str()),
            ("end_time", end_time_str.as_str()),
            ("limit", limit_str.as_str()),
        ];
        
        // Add tenant filter if specified
        if let Some(tenant_name) = tenant {
            if tenant_name != "all" {
                query_params.push(("tenant", tenant_name));
            }
        }

        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
            .query(&query_params)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to fetch logs from Strata: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!("Strata log API request failed with status {}: {}", status, text));
        }

        let logs: Vec<serde_json::Value> = response.json().await
            .map_err(|e| anyhow!("Failed to parse Strata logs response: {}", e))?;

        Ok(logs)
    }

    /// Test connection to Strata Cloud Manager
    pub async fn test_connection(&self) -> Result<bool> {
        match self.get_devices().await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }
}

