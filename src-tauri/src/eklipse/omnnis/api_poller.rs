//! OMNNIS API Poller Engine
//!
//! Manages API polling for structured data from PAN-OS XML API.

use crate::eklipse::omnnis::types::*;
use chrono::Utc;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio::time::Duration;

/// Endpoint credentials used to execute live PAN-OS XML API polls.
#[derive(Debug, Clone)]
pub struct ApiEndpointConfig {
    /// Base URL of the firewall or Panorama (e.g. `"https://10.0.0.1"`).
    pub base_url: String,
    /// PAN-OS API key.
    pub api_key: String,
    /// Whether to verify TLS certificates.
    pub verify_ssl: bool,
}

/// API Poller Engine
///
/// Manages multiple polling loops for different metric categories.
pub struct ApiPollerEngine {
    /// Polling configurations
    configs: Vec<ApiPollConfig>,
    /// Optional live endpoint configuration
    endpoint: Option<ApiEndpointConfig>,
    /// Broadcast channel for metric updates
    metric_tx: broadcast::Sender<MetricSnapshot>,
    /// Active polling handles
    active: Arc<RwLock<bool>>,
}

impl ApiPollerEngine {
    /// Create a new API poller engine
    pub fn new(configs: Vec<ApiPollConfig>) -> Self {
        let (metric_tx, _) = broadcast::channel(1024);

        Self {
            configs,
            endpoint: None,
            metric_tx,
            active: Arc::new(RwLock::new(false)),
        }
    }

    /// Create an API poller engine wired to a real PAN-OS XML API endpoint.
    pub fn with_endpoint(configs: Vec<ApiPollConfig>, endpoint: ApiEndpointConfig) -> Self {
        let (metric_tx, _) = broadcast::channel(1024);

        Self {
            configs,
            endpoint: Some(endpoint),
            metric_tx,
            active: Arc::new(RwLock::new(false)),
        }
    }

    /// Create with default polling configuration
    pub fn with_defaults() -> Self {
        Self::new(get_default_poll_configs())
    }

    /// Subscribe to metric updates
    pub fn subscribe(&self) -> broadcast::Receiver<MetricSnapshot> {
        self.metric_tx.subscribe()
    }

    /// Start all polling loops
    pub async fn start(&self) {
        *self.active.write().await = true;

        for config in &self.configs {
            if config.enabled {
                let config = config.clone();
                let tx = self.metric_tx.clone();
                let active = self.active.clone();
                let endpoint = self.endpoint.clone();

                tokio::spawn(async move {
                    Self::poll_loop(config, endpoint, tx, active).await;
                });
            }
        }

        tracing::info!("API poller engine started with {} configs", self.configs.len());
    }

    /// Stop all polling loops
    pub async fn stop(&self) {
        *self.active.write().await = false;
        tracing::info!("API poller engine stopped");
    }

    /// Internal polling loop
    async fn poll_loop(
        config: ApiPollConfig,
        endpoint: Option<ApiEndpointConfig>,
        tx: broadcast::Sender<MetricSnapshot>,
        active: Arc<RwLock<bool>>,
    ) {
        let mut interval = tokio::time::interval(Duration::from_millis(config.interval_ms.max(50)));
        let http = endpoint.as_ref().and_then(|ep| {
            reqwest::Client::builder()
                .danger_accept_invalid_certs(!ep.verify_ssl)
                .timeout(Duration::from_millis(config.timeout_ms.max(500)))
                .build()
                .ok()
        });

        loop {
            interval.tick().await;

            if !*active.read().await {
                break;
            }

            let snapshot = match (&endpoint, &http) {
                (Some(ep), Some(client)) => Self::execute_xml_poll(client, ep, &config).await,
                _ => MetricSnapshot {
                    name: config.name.clone(),
                    category: config.category,
                    value: MetricValue::Text("unconfigured".to_string()),
                    unit: String::new(),
                    timestamp: Utc::now(),
                    trend: None,
                    delta: None,
                    warning_level: Some(WarningLevel::Normal),
                },
            };

            let _ = tx.send(snapshot);
        }
    }

    /// Execute one PAN-OS XML op command and extract a numeric or text metric.
    async fn execute_xml_poll(
        client: &reqwest::Client,
        ep: &ApiEndpointConfig,
        config: &ApiPollConfig,
    ) -> MetricSnapshot {
        let base = ep.base_url.trim_end_matches('/');
        let url = format!(
            "{}/api/?type=op&cmd={}&key={}",
            base,
            urlencoding::encode(&config.xml_cmd),
            urlencoding::encode(&ep.api_key)
        );

        match client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let body = resp.text().await.unwrap_or_default();
                let extracted = extract_first_metric_value(&body);
                MetricSnapshot {
                    name: config.name.clone(),
                    category: config.category,
                    value: extracted,
                    unit: String::new(),
                    timestamp: Utc::now(),
                    trend: None,
                    delta: None,
                    warning_level: Some(WarningLevel::Normal),
                }
            }
            Ok(resp) => MetricSnapshot {
                name: config.name.clone(),
                category: config.category,
                value: MetricValue::Text(format!("HTTP {}", resp.status())),
                unit: String::new(),
                timestamp: Utc::now(),
                trend: None,
                delta: None,
                warning_level: Some(WarningLevel::Warning),
            },
            Err(e) => MetricSnapshot {
                name: config.name.clone(),
                category: config.category,
                value: MetricValue::Text(format!("error: {}", e)),
                unit: String::new(),
                timestamp: Utc::now(),
                trend: None,
                delta: None,
                warning_level: Some(WarningLevel::Critical),
            },
        }
    }
}

/// Extract the first numeric leaf value from a PAN-OS XML response (falling
/// back to the raw trimmed response text).
fn extract_first_metric_value(xml: &str) -> MetricValue {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut reader = Reader::from_str(xml);
    reader.trim_text(true);
    let mut buf = Vec::new();
    let mut first_text: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(t)) => {
                let s = t.unescape().unwrap_or_default().trim().to_string();
                if s.is_empty() {
                    continue;
                }
                if let Ok(n) = s.parse::<f64>() {
                    return MetricValue::Number(n);
                }
                if first_text.is_none() {
                    first_text = Some(s);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    match first_text {
        Some(t) => MetricValue::Text(t),
        None => MetricValue::Text(String::new()),
    }
}

/// Get default polling configurations
pub fn get_default_poll_configs() -> Vec<ApiPollConfig> {
    vec![
        ApiPollConfig {
            name: "system_info".to_string(),
            category: MetricCategory::System,
            xml_cmd: "<show><system><info></info></system></show>".to_string(),
            interval_ms: 1000 * 60,
            timeout_ms: 1000 * 15,
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "system_resources".to_string(),
            category: MetricCategory::Performance,
            xml_cmd: "<show><system><resources></resources></system></show>".to_string(),
            interval_ms: 1000 * 15,
            timeout_ms: 1000 * 10,
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "session_info".to_string(),
            category: MetricCategory::Session,
            xml_cmd: "<show><session><info></info></session></show>".to_string(),
            interval_ms: 1000 * 10,
            timeout_ms: 1000 * 10,
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "session_meter".to_string(),
            category: MetricCategory::Session,
            xml_cmd: "<show><session><meter></meter></session></show>".to_string(),
            interval_ms: 1000 * 10,
            timeout_ms: 1000 * 10,
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "ha_state".to_string(),
            category: MetricCategory::Ha,
            xml_cmd: "<show><high-availability><state></state></high-availability></show>".to_string(),
            interval_ms: 1000 * 30,
            timeout_ms: 1000 * 15,
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "interfaces".to_string(),
            category: MetricCategory::Network,
            xml_cmd: "<show><interface><all></all></interface></show>".to_string(),
            interval_ms: 1000 * 30,
            timeout_ms: 1000 * 30,
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "global_counters".to_string(),
            category: MetricCategory::Performance,
            xml_cmd: "<show><counter><global></global></counter></show>".to_string(),
            interval_ms: 1000 * 15,
            timeout_ms: 1000 * 60,
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "globalprotect".to_string(),
            category: MetricCategory::GlobalProtect,
            xml_cmd: "<show><global-protect-gateway><current-user></current-user></global-protect-gateway></show>".to_string(),
            interval_ms: 1000 * 30,
            timeout_ms: 1000 * 15,
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "routing".to_string(),
            category: MetricCategory::Routing,
            xml_cmd: "<show><routing><route></route></routing></show>".to_string(),
            interval_ms: 1000 * 120,
            timeout_ms: 1000 * 60,
            enabled: true,
            priority: PollPriority::Background,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "ipsec_tunnels".to_string(),
            category: MetricCategory::Vpn,
            xml_cmd: "<show><vpn><ipsec-sa></ipsec-sa></vpn></show>".to_string(),
            interval_ms: 1000 * 30,
            timeout_ms: 1000 * 15,
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "licenses".to_string(),
            category: MetricCategory::Licensing,
            xml_cmd: "<show><license><all></all></license></show>".to_string(),
            interval_ms: 1000 * 3600,
            timeout_ms: 1000 * 30,
            enabled: true,
            priority: PollPriority::Background,
            retry_policy: RetryPolicy::default(),
        },
    ]
}
