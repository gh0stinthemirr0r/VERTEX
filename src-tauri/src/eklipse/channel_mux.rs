//! OVERWATCH Channel Multiplexer
//!
//! Merges data from API and SSH channels with preference handling,
//! deduplication, and quality-based selection.

use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use super::types::*;
use super::engine::OverwatchEngine;

// ═══════════════════════════════════════════════════════════════════════════════
// CHANNEL PREFERENCE
// ═══════════════════════════════════════════════════════════════════════════════

/// Preference for which channel to use for a metric
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelPreference {
    /// API provides richer structured data
    ApiPrimary,
    /// SSH gives more detailed output
    SshPrimary,
    /// Merge data from both channels
    BothMerge,
    /// Only available via API (logs, structured queries)
    ApiOnly,
    /// Only available via SSH (crashlog, sysd)
    SshOnly,
}

/// Data quality indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataQuality {
    /// Data is stale (older than expected)
    Stale,
    /// Data was interpolated
    Interpolated,
    /// Data is good
    Good,
    /// Data is fresh (just received)
    Fresh,
}

/// Data point with quality metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualifiedDataPoint {
    pub metric_key: String,
    pub value: f64,
    pub timestamp: DateTime<Utc>,
    pub source: DataSource,
    pub quality: DataQuality,
    pub unit: MetricUnit,
}

// ═══════════════════════════════════════════════════════════════════════════════
// CHANNEL MULTIPLEXER
// ═══════════════════════════════════════════════════════════════════════════════

/// Configuration for multiplexer
#[derive(Debug, Clone)]
pub struct MuxConfig {
    /// Maximum age for data to be considered fresh (seconds)
    pub freshness_threshold_secs: i64,
    /// Maximum age before data is considered stale (seconds)
    pub staleness_threshold_secs: i64,
    /// Preference map for metrics
    pub preferences: HashMap<String, ChannelPreference>,
}

impl Default for MuxConfig {
    fn default() -> Self {
        let mut preferences = HashMap::new();

        // API Primary - structured data better from API
        preferences.insert("system.info".into(), ChannelPreference::ApiPrimary);
        preferences.insert("threat.*".into(), ChannelPreference::ApiOnly);
        preferences.insert("traffic.*".into(), ChannelPreference::ApiOnly);

        // SSH Primary - richer detail from CLI
        preferences.insert("counter.*".into(), ChannelPreference::SshPrimary);
        preferences.insert("resource_monitor.*".into(), ChannelPreference::SshPrimary);
        preferences.insert("crashlog".into(), ChannelPreference::SshOnly);
        preferences.insert("sysd.*".into(), ChannelPreference::SshOnly);

        // Both channels merged
        preferences.insert("cpu.*".into(), ChannelPreference::BothMerge);
        preferences.insert("memory.*".into(), ChannelPreference::BothMerge);
        preferences.insert("sessions.*".into(), ChannelPreference::BothMerge);
        preferences.insert("ha.*".into(), ChannelPreference::BothMerge);
        preferences.insert("interface.*".into(), ChannelPreference::BothMerge);

        Self {
            freshness_threshold_secs: 30,
            staleness_threshold_secs: 120,
            preferences,
        }
    }
}

/// Channel multiplexer that merges API and SSH data
pub struct ChannelMultiplexer {
    config: MuxConfig,
    /// Last values from API channel
    api_values: RwLock<HashMap<String, QualifiedDataPoint>>,
    /// Last values from SSH channel
    ssh_values: RwLock<HashMap<String, QualifiedDataPoint>>,
    /// Merged output values
    merged_values: RwLock<HashMap<String, QualifiedDataPoint>>,
    /// Reference to the engine for output
    engine: Option<Arc<OverwatchEngine>>,
}

impl ChannelMultiplexer {
    pub fn new(config: MuxConfig) -> Self {
        Self {
            config,
            api_values: RwLock::new(HashMap::new()),
            ssh_values: RwLock::new(HashMap::new()),
            merged_values: RwLock::new(HashMap::new()),
            engine: None,
        }
    }

    /// Set the engine reference for output
    pub fn set_engine(&mut self, engine: Arc<OverwatchEngine>) {
        self.engine = Some(engine);
    }

    /// Get preference for a metric key
    fn get_preference(&self, metric_key: &str) -> ChannelPreference {
        // Check exact match first
        if let Some(pref) = self.config.preferences.get(metric_key) {
            return *pref;
        }

        // Check wildcard patterns
        for (pattern, pref) in &self.config.preferences {
            if pattern.ends_with(".*") {
                let prefix = &pattern[..pattern.len() - 2];
                if metric_key.starts_with(prefix) {
                    return *pref;
                }
            }
        }

        // Default: merge both
        ChannelPreference::BothMerge
    }

    /// Determine data quality based on timestamp
    fn assess_quality(&self, timestamp: DateTime<Utc>) -> DataQuality {
        let now = Utc::now();
        let age = (now - timestamp).num_seconds();

        if age < 0 {
            // Future timestamp (clock skew)
            DataQuality::Good
        } else if age <= self.config.freshness_threshold_secs {
            DataQuality::Fresh
        } else if age <= self.config.staleness_threshold_secs {
            DataQuality::Good
        } else {
            DataQuality::Stale
        }
    }

    /// Ingest data from API channel
    pub fn ingest_api(&self, metric_key: &str, value: f64, timestamp: DateTime<Utc>, unit: MetricUnit) {
        let quality = self.assess_quality(timestamp);
        let point = QualifiedDataPoint {
            metric_key: metric_key.to_string(),
            value,
            timestamp,
            source: DataSource::Api,
            quality,
            unit,
        };

        self.api_values.write().insert(metric_key.to_string(), point.clone());
        self.merge_and_emit(metric_key);
    }

    /// Ingest data from SSH channel
    pub fn ingest_ssh(&self, metric_key: &str, value: f64, timestamp: DateTime<Utc>, unit: MetricUnit) {
        let quality = self.assess_quality(timestamp);
        let point = QualifiedDataPoint {
            metric_key: metric_key.to_string(),
            value,
            timestamp,
            source: DataSource::Ssh,
            quality,
            unit,
        };

        self.ssh_values.write().insert(metric_key.to_string(), point.clone());
        self.merge_and_emit(metric_key);
    }

    /// Merge data and emit to engine
    fn merge_and_emit(&self, metric_key: &str) {
        let preference = self.get_preference(metric_key);
        let api_point = self.api_values.read().get(metric_key).cloned();
        let ssh_point = self.ssh_values.read().get(metric_key).cloned();

        let merged = match preference {
            ChannelPreference::ApiPrimary | ChannelPreference::ApiOnly => {
                api_point.or(ssh_point)
            }
            ChannelPreference::SshPrimary | ChannelPreference::SshOnly => {
                ssh_point.or(api_point)
            }
            ChannelPreference::BothMerge => {
                // Select based on quality and recency
                match (api_point, ssh_point) {
                    (Some(api), Some(ssh)) => {
                        // Prefer higher quality, then more recent
                        if api.quality > ssh.quality {
                            Some(api)
                        } else if ssh.quality > api.quality {
                            Some(ssh)
                        } else if api.timestamp > ssh.timestamp {
                            Some(api)
                        } else {
                            Some(ssh)
                        }
                    }
                    (Some(api), None) => Some(api),
                    (None, Some(ssh)) => Some(ssh),
                    (None, None) => None,
                }
            }
        };

        if let Some(point) = merged {
            // Store merged value
            self.merged_values.write().insert(metric_key.to_string(), point.clone());

            // Emit to engine
            if let Some(engine) = &self.engine {
                let metric_point = MetricPoint {
                    timestamp: point.timestamp,
                    source: point.source,
                    category: self.categorize_metric(metric_key),
                    key: point.metric_key,
                    value: point.value,
                    unit: point.unit,
                    metadata: None,
                };
                engine.process_metric(metric_point);
            }
        }
    }

    /// Categorize a metric key
    fn categorize_metric(&self, key: &str) -> MetricCategory {
        if key.starts_with("cpu.") {
            MetricCategory::Cpu
        } else if key.starts_with("memory.") {
            MetricCategory::Memory
        } else if key.starts_with("sessions.") || key.starts_with("session.") {
            MetricCategory::Sessions
        } else if key.starts_with("packet_buffer.") || key.starts_with("buffer.") {
            MetricCategory::Buffers
        } else if key.starts_with("throughput.") || key.starts_with("bandwidth.") {
            MetricCategory::Throughput
        } else if key.starts_with("drop") || key.starts_with("discard") {
            MetricCategory::Drops
        } else if key.starts_with("threat") {
            MetricCategory::Threats
        } else if key.starts_with("ha.") {
            MetricCategory::Ha
        } else if key.starts_with("globalprotect.") || key.starts_with("gp.") {
            MetricCategory::GlobalProtect
        } else if key.starts_with("routing.") || key.starts_with("bgp.") || key.starts_with("ospf.") {
            MetricCategory::Routing
        } else if key.starts_with("interface.") || key.starts_with("if.") {
            MetricCategory::Interfaces
        } else if key.starts_with("log.") {
            MetricCategory::Logging
        } else if key.starts_with("cert.") {
            MetricCategory::Certificates
        } else {
            MetricCategory::System
        }
    }

    /// Get current merged value for a metric
    pub fn get_value(&self, metric_key: &str) -> Option<QualifiedDataPoint> {
        self.merged_values.read().get(metric_key).cloned()
    }

    /// Get all merged values
    pub fn get_all_values(&self) -> HashMap<String, QualifiedDataPoint> {
        self.merged_values.read().clone()
    }

    /// Get values by source
    pub fn get_values_by_source(&self, source: DataSource) -> Vec<QualifiedDataPoint> {
        self.merged_values.read()
            .values()
            .filter(|p| p.source == source)
            .cloned()
            .collect()
    }

    /// Clear all cached values
    pub fn clear(&self) {
        self.api_values.write().clear();
        self.ssh_values.write().clear();
        self.merged_values.write().clear();
    }

    /// Mark stale entries
    pub fn mark_stale(&self) {
        let now = Utc::now();
        let threshold = Duration::seconds(self.config.staleness_threshold_secs);

        // Update API values
        {
            let mut api_values = self.api_values.write();
            for point in api_values.values_mut() {
                if now - point.timestamp > threshold {
                    point.quality = DataQuality::Stale;
                }
            }
        }

        // Update SSH values
        {
            let mut ssh_values = self.ssh_values.write();
            for point in ssh_values.values_mut() {
                if now - point.timestamp > threshold {
                    point.quality = DataQuality::Stale;
                }
            }
        }
    }

    /// Get channel health summary
    pub fn get_health_summary(&self) -> MuxHealthSummary {
        let api_values = self.api_values.read();
        let ssh_values = self.ssh_values.read();
        let merged_values = self.merged_values.read();

        let api_fresh = api_values.values().filter(|p| p.quality == DataQuality::Fresh).count();
        let ssh_fresh = ssh_values.values().filter(|p| p.quality == DataQuality::Fresh).count();
        let api_stale = api_values.values().filter(|p| p.quality == DataQuality::Stale).count();
        let ssh_stale = ssh_values.values().filter(|p| p.quality == DataQuality::Stale).count();

        MuxHealthSummary {
            api_metrics: api_values.len(),
            ssh_metrics: ssh_values.len(),
            merged_metrics: merged_values.len(),
            api_fresh_count: api_fresh,
            ssh_fresh_count: ssh_fresh,
            api_stale_count: api_stale,
            ssh_stale_count: ssh_stale,
        }
    }
}

/// Health summary for the multiplexer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MuxHealthSummary {
    pub api_metrics: usize,
    pub ssh_metrics: usize,
    pub merged_metrics: usize,
    pub api_fresh_count: usize,
    pub ssh_fresh_count: usize,
    pub api_stale_count: usize,
    pub ssh_stale_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preference_matching() {
        let mux = ChannelMultiplexer::new(MuxConfig::default());

        assert_eq!(mux.get_preference("cpu.dataplane"), ChannelPreference::BothMerge);
        assert_eq!(mux.get_preference("counter.global"), ChannelPreference::SshPrimary);
        assert_eq!(mux.get_preference("threat.logs"), ChannelPreference::ApiOnly);
    }

    #[test]
    fn test_quality_assessment() {
        let mux = ChannelMultiplexer::new(MuxConfig::default());

        let now = Utc::now();
        assert_eq!(mux.assess_quality(now), DataQuality::Fresh);
        assert_eq!(mux.assess_quality(now - Duration::seconds(60)), DataQuality::Good);
        assert_eq!(mux.assess_quality(now - Duration::seconds(300)), DataQuality::Stale);
    }

    #[test]
    fn test_data_ingestion() {
        let mux = ChannelMultiplexer::new(MuxConfig::default());
        let now = Utc::now();

        mux.ingest_api("cpu.dataplane", 45.5, now, MetricUnit::Percent);
        mux.ingest_ssh("cpu.dataplane", 46.0, now + Duration::seconds(1), MetricUnit::Percent);

        let value = mux.get_value("cpu.dataplane").unwrap();
        // SSH should be preferred as it's more recent
        assert_eq!(value.value, 46.0);
    }
}
