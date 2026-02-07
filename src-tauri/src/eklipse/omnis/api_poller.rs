//! OMNIS API Poller Engine
//!
//! Manages API polling for structured data from PAN-OS XML API.

use crate::eklipse::omnis::types::*;
use chrono::Utc;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio::time::Duration;

/// API Poller Engine
///
/// Manages multiple polling loops for different metric categories.
pub struct ApiPollerEngine {
    /// Polling configurations
    configs: Vec<ApiPollConfig>,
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

                tokio::spawn(async move {
                    Self::poll_loop(config, tx, active).await;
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
        tx: broadcast::Sender<MetricSnapshot>,
        active: Arc<RwLock<bool>>,
    ) {
        let mut interval = tokio::time::interval(Duration::from_millis(config.interval_ms));

        loop {
            interval.tick().await;

            if !*active.read().await {
                break;
            }

            // TODO: Execute actual API call
            // For now, emit a placeholder metric
            let snapshot = MetricSnapshot {
                name: config.name.clone(),
                category: config.category,
                value: MetricValue::Number(0.0),
                unit: String::new(),
                timestamp: Utc::now(),
                trend: None,
                delta: None,
                warning_level: Some(WarningLevel::Normal),
            };

            let _ = tx.send(snapshot);
        }
    }
}

/// Get default polling configurations
pub fn get_default_poll_configs() -> Vec<ApiPollConfig> {
    vec![
        ApiPollConfig {
            name: "system_info".to_string(),
            category: MetricCategory::System,
            xml_cmd: "<show><system><info></info></system></show>".to_string(),
            interval_ms: 1000 * (60),
            timeout_ms: 1000 * (15),
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "system_resources".to_string(),
            category: MetricCategory::Performance,
            xml_cmd: "<show><system><resources></resources></system></show>".to_string(),
            interval_ms: 1000 * (15),
            timeout_ms: 1000 * (10),
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "session_info".to_string(),
            category: MetricCategory::Session,
            xml_cmd: "<show><session><info></info></session></show>".to_string(),
            interval_ms: 1000 * (10),
            timeout_ms: 1000 * (10),
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "session_meter".to_string(),
            category: MetricCategory::Session,
            xml_cmd: "<show><session><meter></meter></session></show>".to_string(),
            interval_ms: 1000 * (10),
            timeout_ms: 1000 * (10),
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "ha_state".to_string(),
            category: MetricCategory::Ha,
            xml_cmd: "<show><high-availability><state></state></high-availability></show>".to_string(),
            interval_ms: 1000 * (30),
            timeout_ms: 1000 * (15),
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "interfaces".to_string(),
            category: MetricCategory::Network,
            xml_cmd: "<show><interface><all></all></interface></show>".to_string(),
            interval_ms: 1000 * (30),
            timeout_ms: 1000 * (30),
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "global_counters".to_string(),
            category: MetricCategory::Performance,
            xml_cmd: "<show><counter><global></global></counter></show>".to_string(),
            interval_ms: 1000 * (15),
            timeout_ms: 1000 * (60),
            enabled: true,
            priority: PollPriority::Realtime,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "globalprotect".to_string(),
            category: MetricCategory::GlobalProtect,
            xml_cmd: "<show><global-protect-gateway><current-user></current-user></global-protect-gateway></show>".to_string(),
            interval_ms: 1000 * (30),
            timeout_ms: 1000 * (15),
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "routing".to_string(),
            category: MetricCategory::Routing,
            xml_cmd: "<show><routing><route></route></routing></show>".to_string(),
            interval_ms: 1000 * (120),
            timeout_ms: 1000 * (60),
            enabled: true,
            priority: PollPriority::Background,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "ipsec_tunnels".to_string(),
            category: MetricCategory::Vpn,
            xml_cmd: "<show><vpn><ipsec-sa></ipsec-sa></vpn></show>".to_string(),
            interval_ms: 1000 * (30),
            timeout_ms: 1000 * (15),
            enabled: true,
            priority: PollPriority::Standard,
            retry_policy: RetryPolicy::default(),
        },
        ApiPollConfig {
            name: "licenses".to_string(),
            category: MetricCategory::Licensing,
            xml_cmd: "<show><license><all></all></license></show>".to_string(),
            interval_ms: 1000 * (3600),
            timeout_ms: 1000 * (30),
            enabled: true,
            priority: PollPriority::Background,
            retry_policy: RetryPolicy::default(),
        },
    ]
}
