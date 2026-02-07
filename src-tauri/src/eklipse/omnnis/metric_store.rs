//! OMNNIS Metric Store
//!
//! Time-series ring buffer storage for metrics.

use crate::eklipse::omnnis::types::*;
use chrono::{DateTime, Duration, Utc};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Time series data for a single metric
#[derive(Debug, Clone)]
pub struct MetricTimeSeries {
    /// Metric name
    pub name: String,
    /// Metric category
    pub category: MetricCategory,
    /// Data points in chronological order
    points: VecDeque<TimeSeriesPoint>,
    /// Maximum number of points to retain
    max_points: usize,
    /// Maximum age of points to retain
    max_age: Duration,
}

impl MetricTimeSeries {
    /// Create a new time series
    pub fn new(name: String, category: MetricCategory, max_points: usize, max_age: Duration) -> Self {
        Self {
            name,
            category,
            points: VecDeque::with_capacity(max_points),
            max_points,
            max_age,
        }
    }

    /// Add a new data point
    pub fn push(&mut self, value: f64, timestamp: DateTime<Utc>) {
        // Remove old points
        self.prune();

        // Add new point
        self.points.push_back(TimeSeriesPoint {
            timestamp,
            value,
            predicted: false,
        });

        // Enforce max points
        while self.points.len() > self.max_points {
            self.points.pop_front();
        }
    }

    /// Get all points
    pub fn points(&self) -> Vec<TimeSeriesPoint> {
        self.points.iter().cloned().collect()
    }

    /// Get points within a time range
    pub fn points_in_range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<TimeSeriesPoint> {
        self.points
            .iter()
            .filter(|p| p.timestamp >= start && p.timestamp <= end)
            .cloned()
            .collect()
    }

    /// Get the latest value
    pub fn latest(&self) -> Option<&TimeSeriesPoint> {
        self.points.back()
    }

    /// Get the latest N points
    pub fn latest_n(&self, n: usize) -> Vec<TimeSeriesPoint> {
        self.points.iter().rev().take(n).rev().cloned().collect()
    }

    /// Compute statistics
    pub fn stats(&self) -> Option<TimeSeriesStats> {
        if self.points.is_empty() {
            return None;
        }

        let values: Vec<f64> = self.points.iter().map(|p| p.value).collect();
        let count = values.len();
        let sum: f64 = values.iter().sum();
        let mean = sum / count as f64;

        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count as f64;
        let std_dev = variance.sqrt();

        Some(TimeSeriesStats {
            count,
            min,
            max,
            mean,
            std_dev,
            latest: values.last().cloned().unwrap_or(0.0),
        })
    }

    /// Prune old points based on max_age
    fn prune(&mut self) {
        let cutoff = Utc::now() - self.max_age;
        while let Some(front) = self.points.front() {
            if front.timestamp < cutoff {
                self.points.pop_front();
            } else {
                break;
            }
        }
    }
}

/// Statistics for a time series
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimeSeriesStats {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub std_dev: f64,
    pub latest: f64,
}

/// Metric Store
///
/// Central storage for all metric time series.
#[derive(Debug, Default)]
pub struct MetricStore {
    /// Time series by metric name
    series: HashMap<String, MetricTimeSeries>,
    /// Default max points per series
    default_max_points: usize,
    /// Default max age
    default_max_age: Duration,
}

impl MetricStore {
    /// Create a new metric store
    pub fn new() -> Self {
        Self {
            series: HashMap::new(),
            default_max_points: 1000,
            default_max_age: Duration::hours(24),
        }
    }

    /// Create with custom defaults
    pub fn with_defaults(max_points: usize, max_age: Duration) -> Self {
        Self {
            series: HashMap::new(),
            default_max_points: max_points,
            default_max_age: max_age,
        }
    }

    /// Push a metric value
    pub fn push(&mut self, name: &str, category: MetricCategory, value: f64) {
        let now = Utc::now();
        self.push_at(name, category, value, now);
    }

    /// Push a metric value at a specific timestamp
    pub fn push_at(&mut self, name: &str, category: MetricCategory, value: f64, timestamp: DateTime<Utc>) {
        let series = self.series.entry(name.to_string()).or_insert_with(|| {
            MetricTimeSeries::new(
                name.to_string(),
                category,
                self.default_max_points,
                self.default_max_age,
            )
        });

        series.push(value, timestamp);
    }

    /// Get a time series by name
    pub fn get(&self, name: &str) -> Option<&MetricTimeSeries> {
        self.series.get(name)
    }

    /// Get all series for a category
    pub fn by_category(&self, category: MetricCategory) -> Vec<&MetricTimeSeries> {
        self.series
            .values()
            .filter(|s| s.category == category)
            .collect()
    }

    /// Get latest values for all metrics
    pub fn latest_values(&self) -> HashMap<String, TimeSeriesPoint> {
        self.series
            .iter()
            .filter_map(|(name, series)| {
                series.latest().map(|p| (name.clone(), p.clone()))
            })
            .collect()
    }

    /// Get stats for all metrics
    pub fn all_stats(&self) -> HashMap<String, TimeSeriesStats> {
        self.series
            .iter()
            .filter_map(|(name, series)| {
                series.stats().map(|s| (name.clone(), s))
            })
            .collect()
    }

    /// Get the number of stored series
    pub fn series_count(&self) -> usize {
        self.series.len()
    }

    /// Get all metric names
    pub fn metric_names(&self) -> Vec<String> {
        self.series.keys().cloned().collect()
    }

    /// Clear all data
    pub fn clear(&mut self) {
        self.series.clear();
    }
}

/// Thread-safe metric store wrapper
pub type SharedMetricStore = Arc<RwLock<MetricStore>>;

/// Create a new shared metric store
pub fn new_shared_store() -> SharedMetricStore {
    Arc::new(RwLock::new(MetricStore::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_series_push() {
        let mut ts = MetricTimeSeries::new(
            "test".to_string(),
            MetricCategory::System,
            100,
            Duration::hours(1),
        );

        ts.push(10.0, Utc::now());
        ts.push(20.0, Utc::now());
        ts.push(30.0, Utc::now());

        assert_eq!(ts.points().len(), 3);
        assert_eq!(ts.latest().unwrap().value, 30.0);
    }

    #[test]
    fn test_time_series_stats() {
        let mut ts = MetricTimeSeries::new(
            "test".to_string(),
            MetricCategory::System,
            100,
            Duration::hours(1),
        );

        for i in 1..=10 {
            ts.push(i as f64 * 10.0, Utc::now());
        }

        let stats = ts.stats().unwrap();
        assert_eq!(stats.count, 10);
        assert_eq!(stats.min, 10.0);
        assert_eq!(stats.max, 100.0);
        assert_eq!(stats.mean, 55.0);
    }

    #[test]
    fn test_metric_store() {
        let mut store = MetricStore::new();

        store.push("cpu", MetricCategory::System, 50.0);
        store.push("cpu", MetricCategory::System, 60.0);
        store.push("memory", MetricCategory::System, 70.0);

        assert_eq!(store.series_count(), 2);
        assert!(store.get("cpu").is_some());
        assert!(store.get("memory").is_some());
        assert!(store.get("nonexistent").is_none());
    }
}
