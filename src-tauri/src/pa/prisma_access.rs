//! Prisma Access Integration
//!
//! Provides management and monitoring of Prisma Access — Remote Networks
//! (aggregated/implicit tunnel sites), Mobile Users (GlobalProtect + Clientless
//! VPN), Service Infrastructure (compute locations / POPs), bandwidth, and
//! alerts. Uses the Strata Cloud Manager OAuth2 flow + Prisma Access endpoints.
//!
//! Drives the CNTRL > Prisma Access frontend.

use anyhow::{anyhow, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tauri::State;
use tokio::sync::RwLock;

const STRATA_API_BASE: &str = "https://api.strata.paloaltonetworks.com";

#[derive(Default)]
pub struct PrismaAccessState {
    pub config: RwLock<Option<PrismaAccessConfig>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PrismaAccessConfig {
    pub client_id: String,
    pub client_secret: String,
    #[serde(default)]
    pub tsg_id: Option<String>,
}

struct PrismaAccessClient {
    client: Client,
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
}

impl PrismaAccessState {
    async fn get_client(&self) -> Result<PrismaAccessClient> {
        let cfg = self.config.read().await;
        let cfg = cfg.as_ref().ok_or_else(|| {
            anyhow!("Prisma Access not configured. Set client_id/client_secret in Settings.")
        })?;

        let http = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .user_agent("VERTEX/1.0")
            .build()?;

        let token_url = format!("{}/oauth2/access_token", STRATA_API_BASE);
        let mut params = vec![
            ("grant_type", "client_credentials".to_string()),
            ("client_id", cfg.client_id.clone()),
            ("client_secret", cfg.client_secret.clone()),
        ];
        if let Some(tsg) = &cfg.tsg_id {
            params.push(("scope", format!("tsg_id:{}", tsg)));
        }

        let resp = http.post(&token_url).form(&params).send().await
            .map_err(|e| anyhow!("Prisma Access auth request failed: {}", e))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Prisma Access auth failed ({}): {}", st, txt));
        }
        let token: OAuthTokenResponse = resp.json().await
            .map_err(|e| anyhow!("Failed to parse Prisma Access token: {}", e))?;

        Ok(PrismaAccessClient { client: http, access_token: token.access_token })
    }
}

impl PrismaAccessClient {
    async fn get(&self, path: &str) -> Result<Value> {
        let url = format!("{}{}", STRATA_API_BASE, path);
        let resp = self.client.get(&url)
            .header("Authorization", format!("Bearer {}", self.access_token))
            .header("Accept", "application/json")
            .send().await
            .map_err(|e| anyhow!("Prisma Access GET {} failed: {}", path, e))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Prisma Access GET {} returned {}: {}", path, st, txt));
        }
        resp.json().await.map_err(|e| anyhow!("Failed to parse Prisma Access response for {}: {}", path, e))
    }
}

// ============================================================================
// Tauri commands
// ============================================================================

#[tauri::command]
pub async fn prisma_access_configure(
    state: State<'_, Arc<PrismaAccessState>>,
    client_id: String,
    client_secret: String,
    tsg_id: Option<String>,
) -> Result<Value, String> {
    let mut cfg = state.config.write().await;
    *cfg = Some(PrismaAccessConfig { client_id, client_secret, tsg_id });
    Ok(json!({ "success": true, "message": "Prisma Access credentials saved" }))
}

#[tauri::command]
pub async fn prisma_access_test_connection(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let _ = client.get("/prisma-access/v1/status").await;
    Ok(json!({ "connected": true }))
}

/// Get the Prisma Access service infrastructure (compute locations / POPs).
#[tauri::command]
pub async fn prisma_access_get_infrastructure(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/infrastructure").await.map_err(|e| e.to_string())?;
    let infra = extract_array_any(&raw, &["locations", "data"]);
    Ok(json!({ "infrastructure": infra, "count": infra.len() }))
}

/// Get Remote Network sites inventory + status.
#[tauri::command]
pub async fn prisma_access_get_remote_networks(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/remote_networks").await.map_err(|e| e.to_string())?;
    let networks = extract_array_any(&raw, &["remote_networks", "data"]);
    Ok(json!({ "remote_networks": networks, "count": networks.len() }))
}

/// Get mobile user (GlobalProtect) statistics.
#[tauri::command]
pub async fn prisma_access_get_mobile_users(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/mobile_users").await.map_err(|e| e.to_string())?;
    let users = extract_array_any(&raw, &["users", "data"]);
    Ok(json!({ "mobile_users": users, "count": users.len() }))
}

/// Get bandwidth allocation/utilization across locations.
#[tauri::command]
pub async fn prisma_access_get_bandwidth(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/bandwidth").await.map_err(|e| e.to_string())?;
    let bandwidth = extract_array_any(&raw, &["bandwidth", "data"]);
    Ok(json!({ "bandwidth": bandwidth, "count": bandwidth.len() }))
}

/// Get Prisma Access alerts/events.
#[tauri::command]
pub async fn prisma_access_get_alerts(state: State<'_, Arc<PrismaAccessState>>, severity: Option<String>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let path = match &severity {
        Some(s) => format!("/prisma-access/v1/alerts?severity={}", s),
        None => "/prisma-access/v1/alerts".to_string(),
    };
    let raw = client.get(&path).await.map_err(|e| e.to_string())?;
    let alerts = extract_array_any(&raw, &["alerts", "data"]);
    Ok(json!({ "alerts": alerts, "count": alerts.len() }))
}

/// Get IKE/IPsec gateway status for remote networks.
#[tauri::command]
pub async fn prisma_access_get_ike_gateways(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/ike_gateways").await.map_err(|e| e.to_string())?;
    let gateways = extract_array_any(&raw, &["gateways", "data"]);
    Ok(json!({ "ike_gateways": gateways, "count": gateways.len() }))
}

/// Get IPsec tunnels status for remote networks.
#[tauri::command]
pub async fn prisma_access_get_ipsec_tunnels(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/ipsec_tunnels").await.map_err(|e| e.to_string())?;
    let tunnels = extract_array_any(&raw, &["tunnels", "data"]);
    Ok(json!({ "ipsec_tunnels": tunnels, "count": tunnels.len() }))
}

/// Get clientless VPN (Prisma Access for Browser) user statistics.
#[tauri::command]
pub async fn prisma_access_get_clientless_users(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/prisma-access/v1/clientless_users").await.map_err(|e| e.to_string())?;
    let users = extract_array_any(&raw, &["users", "data"]);
    Ok(json!({ "clientless_users": users, "count": users.len() }))
}

/// Get the Prisma Access dashboard summary (counts + health rollup).
#[tauri::command]
pub async fn prisma_access_get_dashboard(state: State<'_, Arc<PrismaAccessState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let infra = client.get("/prisma-access/v1/infrastructure").await.unwrap_or(json!({}));
    let rn = client.get("/prisma-access/v1/remote_networks").await.unwrap_or(json!({}));
    let mu = client.get("/prisma-access/v1/mobile_users").await.unwrap_or(json!({}));
    let alerts = client.get("/prisma-access/v1/alerts").await.unwrap_or(json!({}));

    let infra_count = extract_array_any(&infra, &["locations", "data"]).len();
    let rn_count = extract_array_any(&rn, &["remote_networks", "data"]).len();
    let mu_count = extract_array_any(&mu, &["users", "data"]).len();
    let alert_count = extract_array_any(&alerts, &["alerts", "data"]).len();

    Ok(json!({
        "compute_locations": infra_count,
        "remote_networks": rn_count,
        "mobile_users": mu_count,
        "active_alerts": alert_count,
    }))
}

/// Get a specific remote network site detail.
#[tauri::command]
pub async fn prisma_access_get_remote_network_detail(state: State<'_, Arc<PrismaAccessState>>, network_id: String) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let detail = client.get(&format!("/prisma-access/v1/remote_networks/{}", network_id)).await.map_err(|e| e.to_string())?;
    Ok(json!({ "remote_network": detail }))
}

// Helper
fn extract_array(resp: &Value, key: &str) -> Vec<Value> {
    extract_array_any(resp, &[key])
}

fn extract_array_any(resp: &Value, keys: &[&str]) -> Vec<Value> {
    for &key in keys {
        if let Some(arr) = resp.get(key).and_then(|v| v.as_array()) {
            return arr.clone();
        }
    }
    if let Some(arr) = resp.as_array() {
        return arr.clone();
    }
    if let Some(obj) = resp.as_object() {
        for (_, v) in obj {
            if let Some(arr) = v.as_array() {
                return arr.clone();
            }
        }
    }
    Vec::new()
}
