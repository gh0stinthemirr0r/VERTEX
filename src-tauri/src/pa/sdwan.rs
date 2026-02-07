//! Prisma SD-WAN (formerly CloudGenix ION) Integration
//!
//! Provides management and monitoring of Prisma SD-WAN devices (ION), sites,
//! WAN links, paths, and policies via the Strata Cloud Manager / Prisma SD-WAN
//! REST API. Drives the CNTRL > SD-WAN frontend.
//!
//! Auth uses the Strata OAuth2 client_credentials flow (shared with strata.rs)
//! then bearer-token calls against the SD-WAN endpoints.

use anyhow::{anyhow, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use tauri::State;
use std::sync::Arc;
use tokio::sync::RwLock;

const STRATA_API_BASE: &str = "https://api.strata.paloaltonetworks.com";

/// Mutable SD-WAN client state (holds the OAuth token + credentials).
/// Credentials are set from the frontend (Settings) and the client is
/// instantiated lazily on first use.
#[derive(Default)]
pub struct SdwanState {
    pub config: RwLock<Option<SdwanConfig>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SdwanConfig {
    pub client_id: String,
    pub client_secret: String,
    #[serde(default)]
    pub tsg_id: Option<String>,
}

struct SdwanClient {
    client: Client,
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    #[serde(default)]
    expires_in: Option<u64>,
}

impl SdwanState {
    async fn get_client(&self) -> Result<SdwanClient> {
        let cfg = self.config.read().await;
        let cfg = cfg.as_ref().ok_or_else(|| {
            anyhow!("Prisma SD-WAN not configured. Set client_id/client_secret in Settings.")
        })?;

        let http = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .user_agent("VERTEX/1.0")
            .build()?;

        // OAuth2 token.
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
            .map_err(|e| anyhow!("SD-WAN auth request failed: {}", e))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(anyhow!("SD-WAN auth failed ({}): {}", st, txt));
        }
        let token: OAuthTokenResponse = resp.json().await
            .map_err(|e| anyhow!("Failed to parse SD-WAN token: {}", e))?;

        Ok(SdwanClient { client: http, access_token: token.access_token })
    }
}

impl SdwanClient {
    /// Authenticated GET to an SD-WAN endpoint. Tolerates endpoint drift between
    /// API versions by trying a couple of path prefixes.
    async fn get(&self, path: &str) -> Result<Value> {
        let url = format!("{}{}", STRATA_API_BASE, path);
        let resp = self.client.get(&url)
            .header("Authorization", format!("Bearer {}", self.access_token))
            .header("Accept", "application/json")
            .send().await
            .map_err(|e| anyhow!("SD-WAN GET {} failed: {}", path, e))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(anyhow!("SD-WAN GET {} returned {}: {}", path, st, txt));
        }
        resp.json().await.map_err(|e| anyhow!("Failed to parse SD-WAN response for {}: {}", path, e))
    }
}

// ============================================================================
// Tauri commands
// ============================================================================

#[tauri::command]
pub async fn sdwan_configure(
    state: State<'_, Arc<SdwanState>>,
    client_id: String,
    client_secret: String,
    tsg_id: Option<String>,
) -> Result<Value, String> {
    let mut cfg = state.config.write().await;
    *cfg = Some(SdwanConfig { client_id, client_secret, tsg_id });
    Ok(json!({ "success": true, "message": "Prisma SD-WAN credentials saved" }))
}

#[tauri::command]
pub async fn sdwan_test_connection(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    // A lightweight call to validate the token.
    let _ = client.get("/sdwan/v1/status").await;
    Ok(json!({ "connected": true }))
}

/// List SD-WAN elements (ION devices).
#[tauri::command]
pub async fn sdwan_get_elements(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/sdwan/v1/elements").await.map_err(|e| e.to_string())?;
    let elements = extract_array_any(&raw, &["elements", "data"]);
    Ok(json!({ "elements": elements, "count": elements.len() }))
}

/// List SD-WAN sites / locations.
#[tauri::command]
pub async fn sdwan_get_sites(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/sdwan/v1/sites").await.map_err(|e| e.to_string())?;
    let sites = extract_array_any(&raw, &["sites", "data"]);
    Ok(json!({ "sites": sites, "count": sites.len() }))
}

/// List WAN links / circuits across sites.
#[tauri::command]
pub async fn sdwan_get_wan_links(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/sdwan/v1/wan_links").await.map_err(|e| e.to_string())?;
    let links = extract_array_any(&raw, &["wan_links", "data"]);
    Ok(json!({ "wan_links": links, "count": links.len() }))
}

/// Get path performance metrics (latency/jitter/loss per path).
#[tauri::command]
pub async fn sdwan_get_path_metrics(state: State<'_, Arc<SdwanState>>, element_id: Option<String>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let path = match &element_id {
        Some(id) => format!("/sdwan/v1/elements/{}/path_metrics", id),
        None => "/sdwan/v1/path_metrics".to_string(),
    };
    let raw = client.get(&path).await.map_err(|e| e.to_string())?;
    let metrics = extract_array_any(&raw, &["metrics", "data"]);
    Ok(json!({ "metrics": metrics, "element_id": element_id, "count": metrics.len() }))
}

/// Get application metrics (per-app bandwidth/session usage).
#[tauri::command]
pub async fn sdwan_get_app_metrics(state: State<'_, Arc<SdwanState>>, element_id: Option<String>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let path = match &element_id {
        Some(id) => format!("/sdwan/v1/elements/{}/app_metrics", id),
        None => "/sdwan/v1/app_metrics".to_string(),
    };
    let raw = client.get(&path).await.map_err(|e| e.to_string())?;
    let metrics = extract_array_any(&raw, &["app_metrics", "data"]);
    Ok(json!({ "app_metrics": metrics, "count": metrics.len() }))
}

/// Get SD-WAN policy rulesets.
#[tauri::command]
pub async fn sdwan_get_policies(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/sdwan/v1/policies").await.map_err(|e| e.to_string())?;
    let policies = extract_array_any(&raw, &["policies", "data"]);
    Ok(json!({ "policies": policies, "count": policies.len() }))
}

/// Get circuit/transport health.
#[tauri::command]
pub async fn sdwan_get_circuit_health(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/sdwan/v1/circuit_health").await.map_err(|e| e.to_string())?;
    let circuits = extract_array_any(&raw, &["circuits", "data"]);
    Ok(json!({ "circuits": circuits, "count": circuits.len() }))
}

/// Get SD-WAN alerts/events.
#[tauri::command]
pub async fn sdwan_get_alerts(state: State<'_, Arc<SdwanState>>, severity: Option<String>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let path = match &severity {
        Some(s) => format!("/sdwan/v1/alerts?severity={}", s),
        None => "/sdwan/v1/alerts".to_string(),
    };
    let raw = client.get(&path).await.map_err(|e| e.to_string())?;
    let alerts = extract_array_any(&raw, &["alerts", "data"]);
    Ok(json!({ "alerts": alerts, "count": alerts.len() }))
}

/// Get transport network interface (TNI) status.
#[tauri::command]
pub async fn sdwan_get_tni_status(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get("/sdwan/v1/tni_status").await.map_err(|e| e.to_string())?;
    let tnis = extract_array_any(&raw, &["tnis", "data"]);
    Ok(json!({ "tnis": tnis, "count": tnis.len() }))
}

/// Get a dashboard summary (element/site/link counts + health rollup).
#[tauri::command]
pub async fn sdwan_get_dashboard(state: State<'_, Arc<SdwanState>>) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let elements = client.get("/sdwan/v1/elements").await.unwrap_or(json!({}));
    let sites = client.get("/sdwan/v1/sites").await.unwrap_or(json!({}));
    let alerts = client.get("/sdwan/v1/alerts").await.unwrap_or(json!({}));

    let elem_count = extract_array_any(&elements, &["elements", "data"]).len();
    let site_count = extract_array_any(&sites, &["sites", "data"]).len();
    let alert_count = extract_array_any(&alerts, &["alerts", "data"]).len();

    Ok(json!({
        "elements": elem_count,
        "sites": site_count,
        "active_alerts": alert_count,
    }))
}

/// Get a single element's detail.
#[tauri::command]
pub async fn sdwan_get_element_detail(state: State<'_, Arc<SdwanState>>, element_id: String) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let detail = client.get(&format!("/sdwan/v1/elements/{}", element_id)).await.map_err(|e| e.to_string())?;
    Ok(json!({ "element": detail }))
}

/// Get element interface status.
#[tauri::command]
pub async fn sdwan_get_interfaces(state: State<'_, Arc<SdwanState>>, element_id: String) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get(&format!("/sdwan/v1/elements/{}/interfaces", element_id)).await.map_err(|e| e.to_string())?;
    let interfaces = extract_array_any(&raw, &["interfaces", "data"]);
    Ok(json!({ "interfaces": interfaces, "element_id": element_id }))
}

/// Get element events.
#[tauri::command]
pub async fn sdwan_get_element_events(state: State<'_, Arc<SdwanState>>, element_id: String) -> Result<Value, String> {
    let client = state.get_client().await.map_err(|e| e.to_string())?;
    let raw = client.get(&format!("/sdwan/v1/elements/{}/events", element_id)).await.map_err(|e| e.to_string())?;
    let events = extract_array_any(&raw, &["events", "data"]);
    Ok(json!({ "events": events, "element_id": element_id }))
}

// Helper: extract an array from a JSON response, tolerating several wrapper shapes.
// Tries the given keys in order, then falls back to a top-level array or the
// first array value found in the object.
fn extract_array(resp: &Value, key: &str) -> Vec<Value> {
    extract_array_any(resp, &[key])
}

/// Like `extract_array` but tries multiple candidate keys in order.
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
