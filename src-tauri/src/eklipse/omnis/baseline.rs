//! Baseline Engine
//!
//! Learns normal metric values per device, per hour-of-week.
//! Provides anomaly scoring against learned baselines.

use chrono::{DateTime, Datelike, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Baseline slot for a specific hour of the week
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineSlot {
    /// Expected value (exponentially weighted moving average)
    pub mean: f64,
    /// Standard deviation
    pub std_dev: f64,
    /// Minimum observed in this slot
    pub min_observed: f64,
    /// Maximum observed in this slot
    pub max_observed: f64,
    /// Number of samples contributing
    pub sample_count: u32,
    /// Percentiles
    pub percentiles: Percentiles,
}

impl Default for BaselineSlot {
    fn default() -> Self {
        Self {
            mean: 0.0,
            std_dev: 0.0,
            min_observed: f64::MAX,
            max_observed: f64::MIN,
            sample_count: 0,
            percentiles: Percentiles::default(),
        }
    }
}

/// Percentile values for a baseline slot
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Percentiles {
    pub p50: f64,
    pub p90: f64,
    pub p95: f64,
    pub p99: f64,
}

/// Baseline profile for a specific metric on a specific device
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineProfile {
    /// Device this baseline belongs to
    pub device_id: String,
    /// Metric this baseline tracks
    pub metric_key: String,
    /// 7-day x 24-hour matrix of expected values
    /// [day_of_week][hour_of_day] -> BaselineSlot
    pub weekly_matrix: [[BaselineSlot; 24]; 7],
    /// Minimum data points before baseline is considered valid
    pub maturity_threshold: u32,
    /// How aggressively new data shifts the baseline (0.0-1.0)
    pub learning_rate: f64,
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
}

impl BaselineProfile {
    pub fn new(device_id: String, metric_key: String) -> Self {
        Self {
            device_id,
            metric_key,
            weekly_matrix: std::array::from_fn(|_| std::array::from_fn(|_| BaselineSlot::default())),
            maturity_threshold: 168, // 1 week of hourly samples
            learning_rate: 0.05,
            last_updated: Utc::now(),
        }
    }

    /// Get the slot for a given timestamp
    pub fn get_slot(&self, timestamp: &DateTime<Utc>) -> &BaselineSlot {
        let day = timestamp.weekday().num_days_from_monday() as usize;
        let hour = timestamp.hour() as usize;
        &self.weekly_matrix[day][hour]
    }

    /// Update baseline with a new observation
    pub fn observe(&mut self, value: f64, timestamp: DateTime<Utc>) {
        // Read learning rate first before getting mutable slot
        let alpha = self.learning_rate;
        let day = timestamp.weekday().num_days_from_monday() as usize;
        let hour = timestamp.hour() as usize;
        let slot = &mut self.weekly_matrix[day][hour];

        // Update sample count
        slot.sample_count += 1;

        // Update min/max
        slot.min_observed = slot.min_observed.min(value);
        slot.max_observed = slot.max_observed.max(value);

        // Exponentially weighted moving average for mean
        if slot.sample_count == 1 {
            slot.mean = value;
            slot.std_dev = 0.0;
        } else {
            let old_mean = slot.mean;
            slot.mean = (1.0 - alpha) * old_mean + alpha * value;

            // Welford's online algorithm for variance
            let delta = value - old_mean;
            let delta2 = value - slot.mean;
            let variance = if slot.sample_count > 1 {
                let old_variance = slot.std_dev * slot.std_dev;
                (1.0 - alpha) * (old_variance + alpha * delta * delta2)
            } else {
                0.0
            };
            slot.std_dev = variance.sqrt();
        }

        self.last_updated = timestamp;
    }

    /// Check if baseline is mature enough to be trusted
    pub fn is_mature(&self) -> bool {
        let total_samples: u32 = self.weekly_matrix
            .iter()
            .flat_map(|day| day.iter())
            .map(|slot| slot.sample_count)
            .sum();
        total_samples >= self.maturity_threshold
    }

    /// Calculate anomaly score for a value at a given time
    pub fn score(&self, value: f64, timestamp: &DateTime<Utc>) -> AnomalyScore {
        let slot = self.get_slot(timestamp);

        if slot.sample_count < 3 {
            // Not enough data to score
            return AnomalyScore {
                value,
                baseline_mean: slot.mean,
                baseline_std_dev: slot.std_dev,
                score: 0.0,
                level: AnomalyLevel::Unknown,
                is_mature: false,
            };
        }

        let score = if slot.std_dev > 0.0 {
            (value - slot.mean).abs() / slot.std_dev
        } else {
            0.0
        };

        let level = match score {
            s if s < 1.0 => AnomalyLevel::Normal,
            s if s < 2.0 => AnomalyLevel::Elevated,
            s if s < 3.0 => AnomalyLevel::Warning,
            _ => AnomalyLevel::Critical,
        };

        AnomalyScore {
            value,
            baseline_mean: slot.mean,
            baseline_std_dev: slot.std_dev,
            score,
            level,
            is_mature: self.is_mature(),
        }
    }
}

/// Anomaly score result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyScore {
    pub value: f64,
    pub baseline_mean: f64,
    pub baseline_std_dev: f64,
    pub score: f64,
    pub level: AnomalyLevel,
    pub is_mature: bool,
}

/// Anomaly severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnomalyLevel {
    Unknown,
    Normal,
    Elevated,
    Warning,
    Critical,
}

impl AnomalyLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            AnomalyLevel::Unknown => "unknown",
            AnomalyLevel::Normal => "normal",
            AnomalyLevel::Elevated => "elevated",
            AnomalyLevel::Warning => "warning",
            AnomalyLevel::Critical => "critical",
        }
    }
}

/// Metric key for identifying unique metrics
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricKey {
    pub device_id: String,
    pub category: String,
    pub name: String,
    pub qualifier: Option<String>,
}

impl MetricKey {
    pub fn new(device_id: &str, category: &str, name: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            category: category.to_string(),
            name: name.to_string(),
            qualifier: None,
        }
    }

    pub fn with_qualifier(mut self, qualifier: &str) -> Self {
        self.qualifier = Some(qualifier.to_string());
        self
    }

    pub fn to_string_key(&self) -> String {
        match &self.qualifier {
            Some(q) => format!("{}:{}:{}:{}", self.device_id, self.category, self.name, q),
            None => format!("{}:{}:{}", self.device_id, self.category, self.name),
        }
    }
}

/// Baseline Engine manages all baseline profiles
pub struct BaselineEngine {
    profiles: Arc<RwLock<HashMap<String, BaselineProfile>>>,
    default_learning_rate: f64,
    default_maturity_threshold: u32,
}

impl BaselineEngine {
    pub fn new() -> Self {
        Self {
            profiles: Arc::new(RwLock::new(HashMap::new())),
            default_learning_rate: 0.05,
            default_maturity_threshold: 168,
        }
    }

    /// Get or create a baseline profile for a metric
    pub async fn get_or_create(&self, key: &MetricKey) -> BaselineProfile {
        let key_str = key.to_string_key();

        let profiles = self.profiles.read().await;
        if let Some(profile) = profiles.get(&key_str) {
            return profile.clone();
        }
        drop(profiles);

        // Create new profile
        let mut profiles = self.profiles.write().await;
        let profile = BaselineProfile::new(key.device_id.clone(), key_str.clone());
        profiles.insert(key_str.clone(), profile.clone());
        profile
    }

    /// Record an observation for a metric
    pub async fn observe(&self, key: &MetricKey, value: f64, timestamp: DateTime<Utc>) {
        let key_str = key.to_string_key();
        let mut profiles = self.profiles.write().await;

        let profile = profiles.entry(key_str.clone()).or_insert_with(|| {
            let mut p = BaselineProfile::new(key.device_id.clone(), key_str);
            p.learning_rate = self.default_learning_rate;
            p.maturity_threshold = self.default_maturity_threshold;
            p
        });

        profile.observe(value, timestamp);
    }

    /// Score a value against baseline
    pub async fn score(&self, key: &MetricKey, value: f64, timestamp: &DateTime<Utc>) -> AnomalyScore {
        let key_str = key.to_string_key();
        let profiles = self.profiles.read().await;

        if let Some(profile) = profiles.get(&key_str) {
            profile.score(value, timestamp)
        } else {
            AnomalyScore {
                value,
                baseline_mean: 0.0,
                baseline_std_dev: 0.0,
                score: 0.0,
                level: AnomalyLevel::Unknown,
                is_mature: false,
            }
        }
    }

    /// Get all baseline profiles
    pub async fn get_all_profiles(&self) -> Vec<BaselineProfile> {
        let profiles = self.profiles.read().await;
        profiles.values().cloned().collect()
    }

    /// Get baseline profile for a specific key
    pub async fn get_profile(&self, key: &MetricKey) -> Option<BaselineProfile> {
        let key_str = key.to_string_key();
        let profiles = self.profiles.read().await;
        profiles.get(&key_str).cloned()
    }

    /// Export all baselines for persistence
    pub async fn export(&self) -> HashMap<String, BaselineProfile> {
        let profiles = self.profiles.read().await;
        profiles.clone()
    }

    /// Import baselines from persistence
    pub async fn import(&self, baselines: HashMap<String, BaselineProfile>) {
        let mut profiles = self.profiles.write().await;
        *profiles = baselines;
    }

    /// Set default learning rate for new profiles
    pub fn set_default_learning_rate(&mut self, rate: f64) {
        self.default_learning_rate = rate.clamp(0.01, 0.5);
    }

    /// Set default maturity threshold for new profiles
    pub fn set_default_maturity_threshold(&mut self, threshold: u32) {
        self.default_maturity_threshold = threshold;
    }
}

impl Default for BaselineEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Trend projection for metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendProjection {
    pub metric_key: String,
    pub current: f64,
    /// Projected values at various time horizons
    pub projections: Vec<(u64, f64)>, // (seconds from now, projected value)
    /// Slope (rate of change per second)
    pub slope: f64,
    /// R squared confidence (0.0-1.0)
    pub r_squared: f64,
    /// Estimated time to breach threshold in seconds
    pub time_to_threshold: Option<u64>,
    /// Which threshold would be breached
    pub threshold_target: Option<f64>,
}

impl TrendProjection {
    /// Calculate trend projection from recent data points
    pub fn calculate(metric_key: &str, points: &[(DateTime<Utc>, f64)], threshold: Option<f64>) -> Option<Self> {
        if points.len() < 3 {
            return None;
        }

        // Convert to relative seconds from first point
        let first_time = points[0].0.timestamp() as f64;
        let data: Vec<(f64, f64)> = points
            .iter()
            .map(|(t, v)| (t.timestamp() as f64 - first_time, *v))
            .collect();

        // Linear regression
        let n = data.len() as f64;
        let sum_x: f64 = data.iter().map(|(x, _)| x).sum();
        let sum_y: f64 = data.iter().map(|(_, y)| y).sum();
        let sum_xy: f64 = data.iter().map(|(x, y)| x * y).sum();
        let sum_xx: f64 = data.iter().map(|(x, _)| x * x).sum();

        let denom = n * sum_xx - sum_x * sum_x;
        if denom.abs() < 1e-10 {
            return None;
        }

        let slope = (n * sum_xy - sum_x * sum_y) / denom;
        let intercept = (sum_y - slope * sum_x) / n;

        // Calculate R squared
        let mean_y = sum_y / n;
        let ss_tot: f64 = data.iter().map(|(_, y)| (y - mean_y).powi(2)).sum();
        let ss_res: f64 = data
            .iter()
            .map(|(x, y)| {
                let predicted = slope * x + intercept;
                (y - predicted).powi(2)
            })
            .sum();
        let r_squared = if ss_tot > 0.0 { 1.0 - ss_res / ss_tot } else { 0.0 };

        // Current value and projections
        let last_time = data.last().map(|(x, _)| *x).unwrap_or(0.0);
        let current = slope * last_time + intercept;

        let projections = vec![
            (300, slope * (last_time + 300.0) + intercept),   // +5 min
            (900, slope * (last_time + 900.0) + intercept),   // +15 min
            (1800, slope * (last_time + 1800.0) + intercept), // +30 min
            (3600, slope * (last_time + 3600.0) + intercept), // +1 hour
        ];

        // Time to threshold
        let time_to_threshold = threshold.and_then(|thresh| {
            if (slope > 0.0 && current < thresh) || (slope < 0.0 && current > thresh) {
                let time_needed = (thresh - current) / slope;
                if time_needed > 0.0 {
                    Some(time_needed as u64)
                } else {
                    None
                }
            } else {
                None
            }
        });

        Some(Self {
            metric_key: metric_key.to_string(),
            current,
            projections,
            slope,
            r_squared,
            time_to_threshold,
            threshold_target: threshold,
        })
    }
}
