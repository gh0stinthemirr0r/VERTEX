//! OVERWATCH Baseline Manager
//!
//! Historical baseline computation for anomaly detection:
//! - Hour-of-day baselines (24 bins)
//! - Day-of-week baselines (7 bins)
//! - Combined time-of-day/day-of-week profiles
//! - Rolling baseline updates
//! - Deviation scoring

use chrono::{DateTime, Datelike, Timelike, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ═══════════════════════════════════════════════════════════════════════════════
// BASELINE STATISTICS
// ═══════════════════════════════════════════════════════════════════════════════

/// Statistics for a single baseline bin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineStats {
    /// Sample count
    pub count: u64,
    /// Running mean
    pub mean: f64,
    /// Running variance (for stddev calculation)
    pub variance: f64,
    /// Minimum observed value
    pub min: f64,
    /// Maximum observed value
    pub max: f64,
    /// Sum of values (for mean recalculation)
    pub sum: f64,
    /// Sum of squared values (for variance)
    pub sum_sq: f64,
    /// Percentile estimates (approximate)
    pub p50: f64,
    pub p90: f64,
    pub p95: f64,
    pub p99: f64,
    /// Last update timestamp
    pub last_updated: DateTime<Utc>,
}

impl Default for BaselineStats {
    fn default() -> Self {
        Self {
            count: 0,
            mean: 0.0,
            variance: 0.0,
            min: f64::MAX,
            max: f64::MIN,
            sum: 0.0,
            sum_sq: 0.0,
            p50: 0.0,
            p90: 0.0,
            p95: 0.0,
            p99: 0.0,
            last_updated: Utc::now(),
        }
    }
}

impl BaselineStats {
    /// Add a new value using Welford's online algorithm
    pub fn add_value(&mut self, value: f64) {
        self.count += 1;
        self.sum += value;
        self.sum_sq += value * value;

        // Update min/max
        if value < self.min {
            self.min = value;
        }
        if value > self.max {
            self.max = value;
        }

        // Welford's online algorithm for mean and variance
        let delta = value - self.mean;
        self.mean += delta / self.count as f64;
        let delta2 = value - self.mean;
        self.variance += delta * delta2;

        self.last_updated = Utc::now();

        // Approximate percentile updates (exponential moving average approach)
        if self.count == 1 {
            self.p50 = value;
            self.p90 = value;
            self.p95 = value;
            self.p99 = value;
        } else {
            // Approximate streaming percentile update
            let alpha = 0.01; // Smoothing factor
            self.p50 += alpha * (value - self.p50).signum();
            self.p90 += alpha * (value - self.p90).signum() * if value > self.p90 { 0.9 } else { 0.1 };
            self.p95 += alpha * (value - self.p95).signum() * if value > self.p95 { 0.95 } else { 0.05 };
            self.p99 += alpha * (value - self.p99).signum() * if value > self.p99 { 0.99 } else { 0.01 };
        }
    }

    /// Get standard deviation
    pub fn stddev(&self) -> f64 {
        if self.count < 2 {
            0.0
        } else {
            (self.variance / (self.count - 1) as f64).sqrt()
        }
    }

    /// Calculate z-score for a value
    pub fn z_score(&self, value: f64) -> f64 {
        let std = self.stddev();
        if std < 0.0001 {
            let diff = value - self.mean;
            if diff.abs() < 0.0001 || self.count < 2 {
                0.0
            } else {
                // Constant baseline with a sudden step change is strongly anomalous,
                // yet stays finite so serde_json serializes it cleanly.
                diff.signum() * 100.0
            }
        } else {
            (value - self.mean) / std
        }
    }

    /// Check if value is anomalous (> threshold standard deviations)
    pub fn is_anomalous(&self, value: f64, threshold: f64) -> bool {
        self.z_score(value).abs() > threshold
    }

    /// Get deviation from mean as percentage
    pub fn deviation_percent(&self, value: f64) -> f64 {
        if self.mean.abs() < 0.0001 {
            0.0
        } else {
            ((value - self.mean) / self.mean) * 100.0
        }
    }

    /// Merge with another baseline (for combining profiles)
    pub fn merge(&mut self, other: &BaselineStats) {
        if other.count == 0 {
            return;
        }

        let combined_count = self.count + other.count;
        let combined_sum = self.sum + other.sum;
        let combined_mean = combined_sum / combined_count as f64;

        // Combined variance using parallel algorithm
        let delta = other.mean - self.mean;
        self.variance = self.variance + other.variance +
            delta * delta * (self.count * other.count) as f64 / combined_count as f64;

        self.count = combined_count;
        self.sum = combined_sum;
        self.sum_sq = self.sum_sq + other.sum_sq;
        self.mean = combined_mean;

        // Update min/max
        if other.min < self.min {
            self.min = other.min;
        }
        if other.max > self.max {
            self.max = other.max;
        }

        // Average percentiles (approximation)
        let weight_self = self.count as f64 / combined_count as f64;
        let weight_other = other.count as f64 / combined_count as f64;
        self.p50 = self.p50 * weight_self + other.p50 * weight_other;
        self.p90 = self.p90 * weight_self + other.p90 * weight_other;
        self.p95 = self.p95 * weight_self + other.p95 * weight_other;
        self.p99 = self.p99 * weight_self + other.p99 * weight_other;

        self.last_updated = Utc::now();
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// METRIC BASELINE PROFILE
// ═══════════════════════════════════════════════════════════════════════════════

/// Baseline profile for a single metric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricBaseline {
    /// Metric key
    pub metric_key: String,
    /// Hour-of-day baselines (0-23)
    pub hourly: [BaselineStats; 24],
    /// Day-of-week baselines (0=Mon, 6=Sun)
    pub daily: [BaselineStats; 7],
    /// Combined hour-of-day + day-of-week (7 * 24 = 168 bins)
    pub combined: Vec<BaselineStats>,
    /// Overall baseline (all data)
    pub overall: BaselineStats,
    /// Configuration
    pub config: BaselineConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineConfig {
    /// Minimum samples before baseline is considered valid
    pub min_samples: u64,
    /// Anomaly detection threshold (z-score)
    pub anomaly_threshold: f64,
    /// Warning threshold (z-score)
    pub warning_threshold: f64,
    /// Enable combined (hour+day) baselines
    pub use_combined: bool,
    /// Decay factor for old data (0.0 = no decay, 1.0 = full decay)
    pub decay_factor: f64,
}

impl Default for BaselineConfig {
    fn default() -> Self {
        Self {
            min_samples: 100,
            anomaly_threshold: 3.0,
            warning_threshold: 2.0,
            use_combined: true,
            decay_factor: 0.0,
        }
    }
}

impl MetricBaseline {
    pub fn new(metric_key: &str, config: BaselineConfig) -> Self {
        let combined = if config.use_combined {
            (0..168).map(|_| BaselineStats::default()).collect()
        } else {
            Vec::new()
        };

        Self {
            metric_key: metric_key.to_string(),
            hourly: std::array::from_fn(|_| BaselineStats::default()),
            daily: std::array::from_fn(|_| BaselineStats::default()),
            combined,
            overall: BaselineStats::default(),
            config,
        }
    }

    /// Add a value at a specific timestamp
    pub fn add_value(&mut self, value: f64, timestamp: DateTime<Utc>) {
        let hour = timestamp.hour() as usize;
        let day = timestamp.weekday().num_days_from_monday() as usize;

        // Update hourly baseline
        self.hourly[hour].add_value(value);

        // Update daily baseline
        self.daily[day].add_value(value);

        // Update combined baseline
        if self.config.use_combined && !self.combined.is_empty() {
            let combined_idx = day * 24 + hour;
            self.combined[combined_idx].add_value(value);
        }

        // Update overall baseline
        self.overall.add_value(value);
    }

    /// Get the appropriate baseline for a timestamp
    pub fn get_baseline(&self, timestamp: DateTime<Utc>) -> &BaselineStats {
        let hour = timestamp.hour() as usize;
        let day = timestamp.weekday().num_days_from_monday() as usize;

        // Prefer combined baseline if enough samples
        if self.config.use_combined && !self.combined.is_empty() {
            let combined_idx = day * 24 + hour;
            if self.combined[combined_idx].count >= self.config.min_samples {
                return &self.combined[combined_idx];
            }
        }

        // Fall back to hourly if enough samples
        if self.hourly[hour].count >= self.config.min_samples {
            return &self.hourly[hour];
        }

        // Fall back to daily if enough samples
        if self.daily[day].count >= self.config.min_samples {
            return &self.daily[day];
        }

        // Fall back to overall
        &self.overall
    }

    /// Check if a value is anomalous
    pub fn is_anomalous(&self, value: f64, timestamp: DateTime<Utc>) -> bool {
        let baseline = self.get_baseline(timestamp);
        if baseline.count < self.config.min_samples {
            return false; // Not enough data
        }
        baseline.is_anomalous(value, self.config.anomaly_threshold)
    }

    /// Check if a value is in warning range
    pub fn is_warning(&self, value: f64, timestamp: DateTime<Utc>) -> bool {
        let baseline = self.get_baseline(timestamp);
        if baseline.count < self.config.min_samples {
            return false;
        }
        let z = baseline.z_score(value).abs();
        z > self.config.warning_threshold && z <= self.config.anomaly_threshold
    }

    /// Get deviation analysis
    pub fn analyze(&self, value: f64, timestamp: DateTime<Utc>) -> DeviationAnalysis {
        let baseline = self.get_baseline(timestamp);

        DeviationAnalysis {
            metric_key: self.metric_key.clone(),
            current_value: value,
            timestamp,
            baseline_mean: baseline.mean,
            baseline_stddev: baseline.stddev(),
            z_score: baseline.z_score(value),
            deviation_percent: baseline.deviation_percent(value),
            baseline_min: baseline.min,
            baseline_max: baseline.max,
            sample_count: baseline.count,
            is_anomalous: self.is_anomalous(value, timestamp),
            is_warning: self.is_warning(value, timestamp),
            baseline_type: self.determine_baseline_type(timestamp),
        }
    }

    /// Determine which baseline type was used
    fn determine_baseline_type(&self, timestamp: DateTime<Utc>) -> BaselineType {
        let hour = timestamp.hour() as usize;
        let day = timestamp.weekday().num_days_from_monday() as usize;

        if self.config.use_combined && !self.combined.is_empty() {
            let combined_idx = day * 24 + hour;
            if self.combined[combined_idx].count >= self.config.min_samples {
                return BaselineType::Combined;
            }
        }

        if self.hourly[hour].count >= self.config.min_samples {
            return BaselineType::Hourly;
        }

        if self.daily[day].count >= self.config.min_samples {
            return BaselineType::Daily;
        }

        BaselineType::Overall
    }

    /// Check if baseline has enough data
    pub fn is_valid(&self) -> bool {
        self.overall.count >= self.config.min_samples
    }

    /// Get total sample count
    pub fn sample_count(&self) -> u64 {
        self.overall.count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaselineType {
    Combined,
    Hourly,
    Daily,
    Overall,
}

/// Result of deviation analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviationAnalysis {
    pub metric_key: String,
    pub current_value: f64,
    pub timestamp: DateTime<Utc>,
    pub baseline_mean: f64,
    pub baseline_stddev: f64,
    pub z_score: f64,
    pub deviation_percent: f64,
    pub baseline_min: f64,
    pub baseline_max: f64,
    pub sample_count: u64,
    pub is_anomalous: bool,
    pub is_warning: bool,
    pub baseline_type: BaselineType,
}

// ═══════════════════════════════════════════════════════════════════════════════
// BASELINE MANAGER
// ═══════════════════════════════════════════════════════════════════════════════

/// Manager for all metric baselines
pub struct BaselineManager {
    /// Per-metric baselines
    baselines: RwLock<HashMap<String, MetricBaseline>>,
    /// Default configuration
    default_config: BaselineConfig,
    /// Statistics
    stats: RwLock<BaselineManagerStats>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BaselineManagerStats {
    pub metrics_tracked: usize,
    pub total_samples: u64,
    pub anomalies_detected: u64,
    pub warnings_detected: u64,
}

impl BaselineManager {
    pub fn new(config: BaselineConfig) -> Self {
        Self {
            baselines: RwLock::new(HashMap::new()),
            default_config: config,
            stats: RwLock::new(BaselineManagerStats::default()),
        }
    }

    /// Add a value for a metric
    pub fn add_value(&self, metric_key: &str, value: f64, timestamp: DateTime<Utc>) {
        let mut baselines = self.baselines.write();
        let baseline = baselines.entry(metric_key.to_string()).or_insert_with(|| {
            MetricBaseline::new(metric_key, self.default_config.clone())
        });
        baseline.add_value(value, timestamp);

        self.stats.write().total_samples += 1;
    }

    /// Check if a value is anomalous
    pub fn is_anomalous(&self, metric_key: &str, value: f64, timestamp: DateTime<Utc>) -> bool {
        let baselines = self.baselines.read();
        if let Some(baseline) = baselines.get(metric_key) {
            let is_anomalous = baseline.is_anomalous(value, timestamp);
            if is_anomalous {
                drop(baselines);
                self.stats.write().anomalies_detected += 1;
            }
            is_anomalous
        } else {
            false
        }
    }

    /// Check if a value is in warning range
    pub fn is_warning(&self, metric_key: &str, value: f64, timestamp: DateTime<Utc>) -> bool {
        let baselines = self.baselines.read();
        if let Some(baseline) = baselines.get(metric_key) {
            let is_warning = baseline.is_warning(value, timestamp);
            if is_warning {
                drop(baselines);
                self.stats.write().warnings_detected += 1;
            }
            is_warning
        } else {
            false
        }
    }

    /// Analyze a value against baseline
    pub fn analyze(&self, metric_key: &str, value: f64, timestamp: DateTime<Utc>) -> Option<DeviationAnalysis> {
        let baselines = self.baselines.read();
        baselines.get(metric_key).map(|b| b.analyze(value, timestamp))
    }

    /// Get baseline for a metric
    pub fn get_baseline(&self, metric_key: &str) -> Option<MetricBaseline> {
        self.baselines.read().get(metric_key).cloned()
    }

    /// Get all tracked metric keys
    pub fn metric_keys(&self) -> Vec<String> {
        self.baselines.read().keys().cloned().collect()
    }

    /// Get statistics
    pub fn stats(&self) -> BaselineManagerStats {
        let mut stats = self.stats.read().clone();
        stats.metrics_tracked = self.baselines.read().len();
        stats
    }

    /// Clear all baselines
    pub fn clear(&self) {
        self.baselines.write().clear();
        *self.stats.write() = BaselineManagerStats::default();
    }

    /// Remove baseline for a specific metric
    pub fn remove_metric(&self, metric_key: &str) {
        self.baselines.write().remove(metric_key);
    }

    /// Export baselines to serializable format
    pub fn export(&self) -> HashMap<String, MetricBaseline> {
        self.baselines.read().clone()
    }

    /// Import baselines from serialized format
    pub fn import(&self, baselines: HashMap<String, MetricBaseline>) {
        *self.baselines.write() = baselines;
    }
}

impl Default for BaselineManager {
    fn default() -> Self {
        Self::new(BaselineConfig::default())
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_baseline_stats() {
        let mut stats = BaselineStats::default();

        for i in 0..100 {
            stats.add_value(i as f64);
        }

        assert_eq!(stats.count, 100);
        assert!((stats.mean - 49.5).abs() < 0.1);
        assert!(stats.min < 1.0);
        assert!(stats.max > 98.0);
        assert!(stats.stddev() > 0.0);
    }

    #[test]
    fn test_z_score() {
        let mut stats = BaselineStats::default();

        // Add values centered around 50
        for _ in 0..1000 {
            stats.add_value(50.0 + (rand::random::<f64>() - 0.5) * 10.0);
        }

        // Value close to mean should have low z-score
        assert!(stats.z_score(50.0).abs() < 0.5);

        // Value far from mean should have high z-score
        assert!(stats.z_score(100.0).abs() > 2.0);
    }

    #[test]
    fn test_metric_baseline() {
        let config = BaselineConfig {
            min_samples: 10,
            ..Default::default()
        };
        let mut baseline = MetricBaseline::new("cpu.dataplane", config);

        // Add values across different hours
        let base_time = Utc.with_ymd_and_hms(2024, 1, 15, 0, 0, 0).unwrap();
        for hour in 0..24 {
            let time = base_time + chrono::Duration::hours(hour);
            for _ in 0..20 {
                baseline.add_value(50.0 + hour as f64, time);
            }
        }

        assert!(baseline.is_valid());
        assert_eq!(baseline.sample_count(), 24 * 20);

        // Check that hourly baselines differ
        let morning_baseline = baseline.get_baseline(base_time + chrono::Duration::hours(6));
        let evening_baseline = baseline.get_baseline(base_time + chrono::Duration::hours(18));
        assert!((morning_baseline.mean - evening_baseline.mean).abs() > 5.0);
    }

    #[test]
    fn test_baseline_manager() {
        let manager = BaselineManager::default();

        let now = Utc::now();
        for i in 0..200 {
            manager.add_value("cpu.dataplane", 50.0 + (i % 10) as f64, now);
        }

        let stats = manager.stats();
        assert_eq!(stats.metrics_tracked, 1);
        assert_eq!(stats.total_samples, 200);

        // Test analysis
        let analysis = manager.analyze("cpu.dataplane", 55.0, now);
        assert!(analysis.is_some());
        let analysis = analysis.unwrap();
        assert!(!analysis.is_anomalous);

        // Test anomaly detection (value far outside normal range)
        let is_anomalous = manager.is_anomalous("cpu.dataplane", 1000.0, now);
        assert!(is_anomalous);
    }

    #[test]
    fn test_deviation_analysis() {
        let config = BaselineConfig {
            min_samples: 10,
            anomaly_threshold: 3.0,
            warning_threshold: 2.0,
            ..Default::default()
        };
        let mut baseline = MetricBaseline::new("test", config);

        let now = Utc::now();
        for _ in 0..100 {
            baseline.add_value(50.0, now);
        }

        let analysis = baseline.analyze(50.0, now);
        assert!(!analysis.is_anomalous);
        assert!(!analysis.is_warning);
        assert!(analysis.z_score.abs() < 0.5);

        let anomaly_analysis = baseline.analyze(500.0, now);
        assert!(anomaly_analysis.is_anomalous);
    }
}
