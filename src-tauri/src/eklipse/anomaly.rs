//! EKLIPSE Anomaly Detection Engine
//!
//! Detects anomalies in telemetry data using multiple methods:
//! - Static threshold checking
//! - Rate of change detection
//! - Moving average deviation
//! - Trend extrapolation
//! - Pattern correlation
//! - Historical baseline comparison
//! - HA drift detection

use chrono::{DateTime, Duration, Timelike, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

use super::types::*;

// ═══════════════════════════════════════════════════════════════════════════════
// CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════

/// Anomaly detection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyConfig {
    /// Window size for moving average (in data points)
    pub moving_avg_window: usize,
    /// Standard deviations for anomaly threshold
    pub sigma_threshold: f64,
    /// Minimum rate of change to trigger alert (per second)
    pub rate_of_change_threshold: f64,
    /// Enable trend extrapolation
    pub enable_trend_prediction: bool,
    /// Trend prediction horizon (minutes)
    pub trend_horizon_minutes: u32,
    /// Minimum data points for statistical analysis
    pub min_data_points: usize,
}

impl Default for AnomalyConfig {
    fn default() -> Self {
        Self {
            moving_avg_window: 30,
            sigma_threshold: 3.0,
            rate_of_change_threshold: 10.0,
            enable_trend_prediction: true,
            trend_horizon_minutes: 60,
            min_data_points: 10,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// THRESHOLD DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// Static thresholds for a metric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricThresholds {
    pub warning: Option<f64>,
    pub critical: Option<f64>,
    pub emergency: Option<f64>,
    /// Threshold direction: true = alert when above, false = alert when below
    pub alert_above: bool,
}

impl Default for MetricThresholds {
    fn default() -> Self {
        Self {
            warning: None,
            critical: None,
            emergency: None,
            alert_above: true,
        }
    }
}

/// Default thresholds for common metrics
pub fn default_thresholds() -> HashMap<String, MetricThresholds> {
    let mut thresholds = HashMap::new();

    // CPU thresholds
    thresholds.insert("cpu.management".into(), MetricThresholds {
        warning: Some(70.0),
        critical: Some(85.0),
        emergency: Some(95.0),
        alert_above: true,
    });
    thresholds.insert("cpu.dataplane".into(), MetricThresholds {
        warning: Some(60.0),
        critical: Some(80.0),
        emergency: Some(90.0),
        alert_above: true,
    });

    // Memory thresholds
    thresholds.insert("memory.management".into(), MetricThresholds {
        warning: Some(70.0),
        critical: Some(85.0),
        emergency: Some(95.0),
        alert_above: true,
    });
    thresholds.insert("memory.dataplane".into(), MetricThresholds {
        warning: Some(70.0),
        critical: Some(85.0),
        emergency: Some(95.0),
        alert_above: true,
    });

    // Session thresholds
    thresholds.insert("sessions.utilization".into(), MetricThresholds {
        warning: Some(60.0),
        critical: Some(80.0),
        emergency: Some(90.0),
        alert_above: true,
    });

    // Packet buffer thresholds
    thresholds.insert("packet_buffer.usage".into(), MetricThresholds {
        warning: Some(50.0),
        critical: Some(75.0),
        emergency: Some(90.0),
        alert_above: true,
    });

    // Disk thresholds
    thresholds.insert("disk.usage".into(), MetricThresholds {
        warning: Some(70.0),
        critical: Some(85.0),
        emergency: Some(95.0),
        alert_above: true,
    });

    thresholds
}

// ═══════════════════════════════════════════════════════════════════════════════
// ANOMALY TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Type of anomaly detected
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyType {
    /// Value exceeds static threshold
    ThresholdBreach,
    /// Rapid rate of change
    RateOfChange,
    /// Deviation from moving average
    StatisticalDeviation,
    /// Trend predicts future threshold breach
    TrendPrediction,
    /// Multiple metrics correlating in known-bad pattern
    PatternMatch,
    /// Deviation from historical baseline
    BaselineDeviation,
    /// HA state drift detected
    HaDrift,
}

/// Detected anomaly
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub anomaly_type: AnomalyType,
    pub severity: AlertSeverity,
    pub metric_key: String,
    pub current_value: f64,
    pub threshold: Option<f64>,
    pub expected_value: Option<f64>,
    pub deviation: Option<f64>,
    pub rate_of_change: Option<f64>,
    pub predicted_breach_time: Option<DateTime<Utc>>,
    pub description: String,
    pub related_metrics: Vec<String>,
}

impl Anomaly {
    /// Convert to an Alert
    pub fn to_alert(&self) -> Alert {
        Alert {
            id: self.id.clone(),
            severity: self.severity,
            category: AlertCategory::Threshold,
            title: format!("{:?} on {}", self.anomaly_type, self.metric_key),
            message: self.description.clone(),
            metric: self.metric_key.clone(),
            current_value: Some(self.current_value),
            threshold: self.threshold,
            trend: self.rate_of_change.map(|r| {
                if r > 0.0 { format!("+{:.1}/s", r) } else { format!("{:.1}/s", r) }
            }),
            projected_breach: self.predicted_breach_time.map(|t| {
                let duration = t - Utc::now();
                format_duration(duration)
            }),
            recommended_action: self.recommended_action(),
            related_metrics: self.related_metrics.clone(),
            predicted_outcome: None,
            timestamp: self.timestamp,
            acknowledged: false,
            taceng_handoff: None,
        }
    }

    fn recommended_action(&self) -> Option<String> {
        match self.anomaly_type {
            AnomalyType::ThresholdBreach => {
                if self.metric_key.contains("cpu") {
                    Some("Check for high-traffic policies or resource-intensive features".into())
                } else if self.metric_key.contains("memory") {
                    Some("Review memory-intensive processes, consider restart if sustained".into())
                } else if self.metric_key.contains("session") {
                    Some("Review session table, check for session exhaustion attack".into())
                } else if self.metric_key.contains("buffer") {
                    Some("Check for traffic spike, review PBP settings".into())
                } else {
                    None
                }
            }
            AnomalyType::RateOfChange => {
                Some("Rapid change detected - investigate recent changes or traffic patterns".into())
            }
            AnomalyType::TrendPrediction => {
                Some("Take preventive action before predicted threshold breach".into())
            }
            AnomalyType::HaDrift => {
                Some("Check HA sync status, verify configuration consistency".into())
            }
            _ => None,
        }
    }
}

fn format_duration(duration: Duration) -> String {
    let minutes = duration.num_minutes();
    if minutes < 60 {
        format!("~{} minutes", minutes)
    } else {
        let hours = minutes / 60;
        let mins = minutes % 60;
        if mins > 0 {
            format!("~{}h {}m", hours, mins)
        } else {
            format!("~{} hours", hours)
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// METRIC STATISTICS
// ═══════════════════════════════════════════════════════════════════════════════

/// Rolling statistics for a metric
#[derive(Debug, Clone)]
pub struct MetricStats {
    /// Recent values for moving average
    values: VecDeque<(DateTime<Utc>, f64)>,
    /// Window size
    window_size: usize,
    /// Running sum for efficient mean calculation
    sum: f64,
    /// Running sum of squares for variance
    sum_sq: f64,
    /// Min value seen
    min: f64,
    /// Max value seen
    max: f64,
    /// Last value
    last_value: Option<f64>,
    /// Last timestamp
    last_timestamp: Option<DateTime<Utc>>,
}

impl MetricStats {
    pub fn new(window_size: usize) -> Self {
        Self {
            values: VecDeque::with_capacity(window_size),
            window_size,
            sum: 0.0,
            sum_sq: 0.0,
            min: f64::MAX,
            max: f64::MIN,
            last_value: None,
            last_timestamp: None,
        }
    }

    /// Add a new value
    pub fn push(&mut self, timestamp: DateTime<Utc>, value: f64) {
        // Remove old value if at capacity
        if self.values.len() >= self.window_size {
            if let Some((_, old_val)) = self.values.pop_front() {
                self.sum -= old_val;
                self.sum_sq -= old_val * old_val;
            }
        }

        // Add new value
        self.values.push_back((timestamp, value));
        self.sum += value;
        self.sum_sq += value * value;

        // Update min/max
        if value < self.min {
            self.min = value;
        }
        if value > self.max {
            self.max = value;
        }

        self.last_value = Some(value);
        self.last_timestamp = Some(timestamp);
    }

    /// Get the mean
    pub fn mean(&self) -> Option<f64> {
        if self.values.is_empty() {
            None
        } else {
            Some(self.sum / self.values.len() as f64)
        }
    }

    /// Get the variance
    pub fn variance(&self) -> Option<f64> {
        let n = self.values.len();
        if n < 2 {
            return None;
        }

        let mean = self.sum / n as f64;
        let variance = (self.sum_sq / n as f64) - (mean * mean);
        Some(variance.max(0.0))
    }

    /// Get the standard deviation
    pub fn std_dev(&self) -> Option<f64> {
        self.variance().map(|v| v.sqrt())
    }

    /// Get the rate of change (per second)
    pub fn rate_of_change(&self) -> Option<f64> {
        if self.values.len() < 2 {
            return None;
        }

        let (t1, v1) = self.values.front()?;
        let (t2, v2) = self.values.back()?;

        let dt = (*t2 - *t1).num_milliseconds() as f64 / 1000.0;
        if dt <= 0.0 {
            return None;
        }

        Some((v2 - v1) / dt)
    }

    /// Calculate linear regression and predict future value
    pub fn predict_value(&self, future_time: DateTime<Utc>) -> Option<f64> {
        if self.values.len() < 3 {
            return None;
        }

        // Simple linear regression
        let n = self.values.len() as f64;
        let base_time = self.values.front()?.0;

        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let mut sum_xy = 0.0;
        let mut sum_xx = 0.0;

        for (t, v) in &self.values {
            let x = (*t - base_time).num_seconds() as f64;
            sum_x += x;
            sum_y += v;
            sum_xy += x * v;
            sum_xx += x * x;
        }

        let denom = n * sum_xx - sum_x * sum_x;
        if denom.abs() < 1e-10 {
            return None;
        }

        let slope = (n * sum_xy - sum_x * sum_y) / denom;
        let intercept = (sum_y - slope * sum_x) / n;

        let future_x = (future_time - base_time).num_seconds() as f64;
        Some(slope * future_x + intercept)
    }

    /// Predict when a threshold will be reached
    pub fn predict_threshold_breach(&self, threshold: f64) -> Option<DateTime<Utc>> {
        if self.values.len() < 3 {
            return None;
        }

        let current = self.last_value?;
        let rate = self.rate_of_change()?;

        // Check if we're moving toward the threshold
        if (threshold > current && rate <= 0.0) || (threshold < current && rate >= 0.0) {
            return None;
        }

        // Calculate time to threshold
        let delta = (threshold - current).abs();
        let seconds_to_breach = delta / rate.abs();

        // Don't predict more than 24 hours out
        if seconds_to_breach > 86400.0 {
            return None;
        }

        let now = self.last_timestamp?;
        Some(now + Duration::seconds(seconds_to_breach as i64))
    }

    /// Get count of data points
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ANOMALY DETECTOR
// ═══════════════════════════════════════════════════════════════════════════════

/// Anomaly detection engine
pub struct AnomalyDetector {
    /// Configuration
    config: AnomalyConfig,
    /// Per-metric statistics
    stats: RwLock<HashMap<String, MetricStats>>,
    /// Static thresholds
    thresholds: RwLock<HashMap<String, MetricThresholds>>,
    /// Historical baselines (hour-of-day averages)
    baselines: RwLock<HashMap<String, [f64; 24]>>,
    /// Recent anomalies for deduplication
    recent_anomalies: RwLock<HashMap<String, DateTime<Utc>>>,
    /// Cooldown period for repeated anomalies (seconds)
    cooldown_secs: i64,
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new(AnomalyConfig::default())
    }
}

impl AnomalyDetector {
    pub fn new(config: AnomalyConfig) -> Self {
        Self {
            config,
            stats: RwLock::new(HashMap::new()),
            thresholds: RwLock::new(default_thresholds()),
            baselines: RwLock::new(HashMap::new()),
            recent_anomalies: RwLock::new(HashMap::new()),
            cooldown_secs: 60,
        }
    }

    /// Set thresholds for a metric
    pub fn set_threshold(&self, metric_key: &str, thresholds: MetricThresholds) {
        self.thresholds.write().insert(metric_key.to_string(), thresholds);
    }

    /// Update baseline for a metric
    pub fn update_baseline(&self, metric_key: &str, hour: usize, value: f64) {
        let mut baselines = self.baselines.write();
        let baseline = baselines.entry(metric_key.to_string()).or_insert([0.0; 24]);
        // Exponential moving average for baseline
        baseline[hour] = baseline[hour] * 0.9 + value * 0.1;
    }

    /// Analyze a metric point and detect anomalies
    pub fn analyze(&self, point: &MetricPoint) -> Vec<Anomaly> {
        let mut anomalies = Vec::new();

        // Update statistics
        {
            let mut stats = self.stats.write();
            let metric_stats = stats.entry(point.key.clone())
                .or_insert_with(|| MetricStats::new(self.config.moving_avg_window));
            metric_stats.push(point.timestamp, point.value);
        }

        // Check for cooldown
        if self.is_in_cooldown(&point.key) {
            return anomalies;
        }

        // Run detection methods
        if let Some(anomaly) = self.check_threshold(point) {
            anomalies.push(anomaly);
        }

        if let Some(anomaly) = self.check_rate_of_change(point) {
            anomalies.push(anomaly);
        }

        if let Some(anomaly) = self.check_statistical_deviation(point) {
            anomalies.push(anomaly);
        }

        if self.config.enable_trend_prediction {
            if let Some(anomaly) = self.check_trend_prediction(point) {
                anomalies.push(anomaly);
            }
        }

        if let Some(anomaly) = self.check_baseline_deviation(point) {
            anomalies.push(anomaly);
        }

        // Update cooldown for detected anomalies
        for anomaly in &anomalies {
            self.set_cooldown(&anomaly.metric_key);
        }

        anomalies
    }

    /// Check static threshold
    fn check_threshold(&self, point: &MetricPoint) -> Option<Anomaly> {
        let thresholds = self.thresholds.read();
        let threshold = thresholds.get(&point.key)?;

        let (severity, threshold_value) = if threshold.alert_above {
            if let Some(emergency) = threshold.emergency {
                if point.value >= emergency {
                    (AlertSeverity::Emergency, emergency)
                } else if let Some(critical) = threshold.critical {
                    if point.value >= critical {
                        (AlertSeverity::Critical, critical)
                    } else if let Some(warning) = threshold.warning {
                        if point.value >= warning {
                            (AlertSeverity::Warning, warning)
                        } else {
                            return None;
                        }
                    } else {
                        return None;
                    }
                } else {
                    return None;
                }
            } else {
                return None;
            }
        } else {
            // Alert when below threshold
            if let Some(emergency) = threshold.emergency {
                if point.value <= emergency {
                    (AlertSeverity::Emergency, emergency)
                } else if let Some(critical) = threshold.critical {
                    if point.value <= critical {
                        (AlertSeverity::Critical, critical)
                    } else if let Some(warning) = threshold.warning {
                        if point.value <= warning {
                            (AlertSeverity::Warning, warning)
                        } else {
                            return None;
                        }
                    } else {
                        return None;
                    }
                } else {
                    return None;
                }
            } else {
                return None;
            }
        };

        Some(Anomaly {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: point.timestamp,
            anomaly_type: AnomalyType::ThresholdBreach,
            severity,
            metric_key: point.key.clone(),
            current_value: point.value,
            threshold: Some(threshold_value),
            expected_value: None,
            deviation: None,
            rate_of_change: None,
            predicted_breach_time: None,
            description: format!(
                "{} is at {:.1}, {} threshold of {:.1}",
                point.key, point.value,
                if threshold.alert_above { "exceeds" } else { "below" },
                threshold_value
            ),
            related_metrics: Vec::new(),
        })
    }

    /// Check rate of change
    fn check_rate_of_change(&self, point: &MetricPoint) -> Option<Anomaly> {
        let stats = self.stats.read();
        let metric_stats = stats.get(&point.key)?;

        if metric_stats.len() < self.config.min_data_points {
            return None;
        }

        let rate = metric_stats.rate_of_change()?;
        let abs_rate = rate.abs();

        if abs_rate < self.config.rate_of_change_threshold {
            return None;
        }

        let severity = if abs_rate > self.config.rate_of_change_threshold * 3.0 {
            AlertSeverity::Critical
        } else if abs_rate > self.config.rate_of_change_threshold * 2.0 {
            AlertSeverity::Warning
        } else {
            AlertSeverity::Advisory
        };

        let direction = if rate > 0.0 { "increasing" } else { "decreasing" };

        Some(Anomaly {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: point.timestamp,
            anomaly_type: AnomalyType::RateOfChange,
            severity,
            metric_key: point.key.clone(),
            current_value: point.value,
            threshold: Some(self.config.rate_of_change_threshold),
            expected_value: None,
            deviation: None,
            rate_of_change: Some(rate),
            predicted_breach_time: None,
            description: format!(
                "{} is rapidly {} at {:.2}/second",
                point.key, direction, abs_rate
            ),
            related_metrics: Vec::new(),
        })
    }

    /// Check statistical deviation
    fn check_statistical_deviation(&self, point: &MetricPoint) -> Option<Anomaly> {
        let stats = self.stats.read();
        let metric_stats = stats.get(&point.key)?;

        if metric_stats.len() < self.config.min_data_points {
            return None;
        }

        let mean = metric_stats.mean()?;
        let std_dev = metric_stats.std_dev()?;

        if std_dev < 0.001 {
            return None; // Avoid division by near-zero
        }

        let z_score = (point.value - mean).abs() / std_dev;

        if z_score < self.config.sigma_threshold {
            return None;
        }

        let severity = if z_score > self.config.sigma_threshold * 2.0 {
            AlertSeverity::Critical
        } else if z_score > self.config.sigma_threshold * 1.5 {
            AlertSeverity::Warning
        } else {
            AlertSeverity::Advisory
        };

        Some(Anomaly {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: point.timestamp,
            anomaly_type: AnomalyType::StatisticalDeviation,
            severity,
            metric_key: point.key.clone(),
            current_value: point.value,
            threshold: None,
            expected_value: Some(mean),
            deviation: Some(z_score),
            rate_of_change: None,
            predicted_breach_time: None,
            description: format!(
                "{} at {:.1} is {:.1}σ from mean {:.1}",
                point.key, point.value, z_score, mean
            ),
            related_metrics: Vec::new(),
        })
    }

    /// Check trend prediction
    fn check_trend_prediction(&self, point: &MetricPoint) -> Option<Anomaly> {
        let stats = self.stats.read();
        let metric_stats = stats.get(&point.key)?;

        if metric_stats.len() < self.config.min_data_points {
            return None;
        }

        let thresholds = self.thresholds.read();
        let threshold_config = thresholds.get(&point.key)?;

        // Check prediction against critical threshold
        let critical = threshold_config.critical?;
        let breach_time = metric_stats.predict_threshold_breach(critical)?;

        // Only alert if breach is within horizon
        let horizon = Duration::minutes(self.config.trend_horizon_minutes as i64);
        if breach_time > Utc::now() + horizon {
            return None;
        }

        let minutes_to_breach = (breach_time - Utc::now()).num_minutes();

        let severity = if minutes_to_breach < 5 {
            AlertSeverity::Critical
        } else if minutes_to_breach < 15 {
            AlertSeverity::Warning
        } else {
            AlertSeverity::Advisory
        };

        Some(Anomaly {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: point.timestamp,
            anomaly_type: AnomalyType::TrendPrediction,
            severity,
            metric_key: point.key.clone(),
            current_value: point.value,
            threshold: Some(critical),
            expected_value: None,
            deviation: None,
            rate_of_change: metric_stats.rate_of_change(),
            predicted_breach_time: Some(breach_time),
            description: format!(
                "{} trending toward critical threshold ({:.1}), estimated breach in ~{} minutes",
                point.key, critical, minutes_to_breach
            ),
            related_metrics: Vec::new(),
        })
    }

    /// Check baseline deviation
    fn check_baseline_deviation(&self, point: &MetricPoint) -> Option<Anomaly> {
        let baselines = self.baselines.read();
        let baseline = baselines.get(&point.key)?;

        let hour = point.timestamp.hour() as usize;
        let expected = baseline[hour];

        if expected < 0.001 {
            return None; // No baseline established
        }

        let deviation_pct = ((point.value - expected) / expected * 100.0).abs();

        if deviation_pct < 50.0 {
            return None; // Less than 50% deviation from baseline
        }

        let severity = if deviation_pct > 200.0 {
            AlertSeverity::Critical
        } else if deviation_pct > 100.0 {
            AlertSeverity::Warning
        } else {
            AlertSeverity::Advisory
        };

        let direction = if point.value > expected { "above" } else { "below" };

        Some(Anomaly {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: point.timestamp,
            anomaly_type: AnomalyType::BaselineDeviation,
            severity,
            metric_key: point.key.clone(),
            current_value: point.value,
            threshold: None,
            expected_value: Some(expected),
            deviation: Some(deviation_pct),
            rate_of_change: None,
            predicted_breach_time: None,
            description: format!(
                "{} is {:.0}% {} historical baseline for this hour ({:.1} vs {:.1})",
                point.key, deviation_pct, direction, point.value, expected
            ),
            related_metrics: Vec::new(),
        })
    }

    /// Check HA drift
    pub fn check_ha_drift(&self, local_state: &HaState, peer_state: Option<&HaState>) -> Option<Anomaly> {
        // Check if HA is enabled
        if !local_state.enabled {
            return None;
        }

        // Check config sync issues
        if let Some(sync) = &local_state.config_sync {
            if sync.to_lowercase().contains("out of sync") || sync.to_lowercase().contains("failed") {
                return Some(Anomaly {
                    id: uuid::Uuid::new_v4().to_string(),
                    timestamp: Utc::now(),
                    anomaly_type: AnomalyType::HaDrift,
                    severity: AlertSeverity::Warning,
                    metric_key: "ha.config_sync".into(),
                    current_value: 0.0,
                    threshold: None,
                    expected_value: None,
                    deviation: None,
                    rate_of_change: None,
                    predicted_breach_time: None,
                    description: format!("HA configuration sync issue: {}", sync),
                    related_metrics: vec!["ha.running_sync".into()],
                });
            }
        }

        // Check running sync issues
        if let Some(sync) = &local_state.running_sync {
            if sync.to_lowercase().contains("out of sync") {
                return Some(Anomaly {
                    id: uuid::Uuid::new_v4().to_string(),
                    timestamp: Utc::now(),
                    anomaly_type: AnomalyType::HaDrift,
                    severity: AlertSeverity::Critical,
                    metric_key: "ha.running_sync".into(),
                    current_value: 0.0,
                    threshold: None,
                    expected_value: None,
                    deviation: None,
                    rate_of_change: None,
                    predicted_breach_time: None,
                    description: format!("HA running configuration out of sync: {}", sync),
                    related_metrics: vec!["ha.config_sync".into()],
                });
            }
        }

        // Check peer state
        if let Some(peer) = &local_state.peer_state {
            let peer_lower = peer.to_lowercase();
            if peer_lower.contains("non-functional") || peer_lower.contains("suspended") {
                return Some(Anomaly {
                    id: uuid::Uuid::new_v4().to_string(),
                    timestamp: Utc::now(),
                    anomaly_type: AnomalyType::HaDrift,
                    severity: AlertSeverity::Emergency,
                    metric_key: "ha.peer_state".into(),
                    current_value: 0.0,
                    threshold: None,
                    expected_value: None,
                    deviation: None,
                    rate_of_change: None,
                    predicted_breach_time: None,
                    description: format!("HA peer in abnormal state: {}", peer),
                    related_metrics: vec!["ha.local_state".into()],
                });
            }
        }

        None
    }

    fn is_in_cooldown(&self, metric_key: &str) -> bool {
        let recent = self.recent_anomalies.read();
        if let Some(last_time) = recent.get(metric_key) {
            let elapsed = Utc::now() - *last_time;
            elapsed.num_seconds() < self.cooldown_secs
        } else {
            false
        }
    }

    fn set_cooldown(&self, metric_key: &str) {
        self.recent_anomalies.write().insert(metric_key.to_string(), Utc::now());
    }

    /// Get statistics for a metric
    pub fn get_stats(&self, metric_key: &str) -> Option<(f64, f64, f64)> {
        let stats = self.stats.read();
        let metric_stats = stats.get(metric_key)?;
        Some((
            metric_stats.mean()?,
            metric_stats.std_dev()?,
            metric_stats.rate_of_change().unwrap_or(0.0),
        ))
    }

    /// Clear all statistics (for reset)
    pub fn clear(&self) {
        self.stats.write().clear();
        self.recent_anomalies.write().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metric_stats() {
        let mut stats = MetricStats::new(10);

        let now = Utc::now();
        for i in 0..10 {
            stats.push(now + Duration::seconds(i), (i * 10) as f64);
        }

        assert_eq!(stats.len(), 10);
        assert!(stats.mean().is_some());
        assert!(stats.std_dev().is_some());
        assert!(stats.rate_of_change().is_some());
    }

    #[test]
    fn test_threshold_detection() {
        let detector = AnomalyDetector::default();

        let point = MetricPoint {
            timestamp: Utc::now(),
            source: DataSource::Ssh,
            category: MetricCategory::Cpu,
            key: "cpu.management".into(),
            value: 90.0,
            unit: MetricUnit::Percent,
            metadata: None,
        };

        let anomalies = detector.analyze(&point);
        assert!(!anomalies.is_empty());
        assert_eq!(anomalies[0].anomaly_type, AnomalyType::ThresholdBreach);
    }
}
