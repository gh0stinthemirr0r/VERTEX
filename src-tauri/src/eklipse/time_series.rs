//! OVERWATCH Time-Series Ring Buffer Store
//!
//! Efficient storage for metric time-series data with:
//! - Ring buffers for raw data points
//! - Automatic rollup/aggregation (1min, 5min, 1hr, 1day)
//! - Baseline profile tracking
//! - Configurable retention policies

use chrono::{DateTime, Duration, Timelike, Utc, Datelike};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

use super::types::*;

// ═══════════════════════════════════════════════════════════════════════════════
// DATA POINTS
// ═══════════════════════════════════════════════════════════════════════════════

/// Raw data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    pub source: DataSource,
    pub quality: DataPointQuality,
}

/// Quality indicator for data points
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataPointQuality {
    Good,
    Interpolated,
    Stale,
}

/// Aggregated data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatePoint {
    pub timestamp: DateTime<Utc>,
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    pub sum: f64,
    pub count: u64,
    pub p50: Option<f64>,
    pub p95: Option<f64>,
    pub p99: Option<f64>,
}

impl AggregatePoint {
    /// Create from a set of values
    pub fn from_values(timestamp: DateTime<Utc>, values: &[f64]) -> Self {
        if values.is_empty() {
            return Self {
                timestamp,
                min: 0.0,
                max: 0.0,
                avg: 0.0,
                sum: 0.0,
                count: 0,
                p50: None,
                p95: None,
                p99: None,
            };
        }

        let mut sorted = values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let count = sorted.len();
        let sum: f64 = sorted.iter().sum();
        let avg = sum / count as f64;
        let min = sorted[0];
        let max = sorted[count - 1];

        let p50 = Self::percentile(&sorted, 0.50);
        let p95 = Self::percentile(&sorted, 0.95);
        let p99 = Self::percentile(&sorted, 0.99);

        Self {
            timestamp,
            min,
            max,
            avg,
            sum,
            count: count as u64,
            p50: Some(p50),
            p95: Some(p95),
            p99: Some(p99),
        }
    }

    fn percentile(sorted: &[f64], p: f64) -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let idx = ((sorted.len() as f64 - 1.0) * p).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// RETENTION POLICY
// ═══════════════════════════════════════════════════════════════════════════════

/// Retention policy for time-series data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionPolicy {
    /// Raw data retention (default: 4 hours)
    pub raw: Duration,
    /// 1-minute rollup retention (default: 24 hours)
    pub one_minute: Duration,
    /// 5-minute rollup retention (default: 7 days)
    pub five_minute: Duration,
    /// 1-hour rollup retention (default: 90 days)
    pub one_hour: Duration,
    /// 1-day rollup retention (default: 1 year)
    pub one_day: Duration,
}

impl Default for RetentionPolicy {
    fn default() -> Self {
        Self {
            raw: Duration::hours(4),
            one_minute: Duration::hours(24),
            five_minute: Duration::days(7),
            one_hour: Duration::days(90),
            one_day: Duration::days(365),
        }
    }
}

/// Rollup interval
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollupInterval {
    OneMinute,
    FiveMinute,
    OneHour,
    OneDay,
}

impl RollupInterval {
    /// Get the duration for this interval
    pub fn duration(&self) -> Duration {
        match self {
            RollupInterval::OneMinute => Duration::minutes(1),
            RollupInterval::FiveMinute => Duration::minutes(5),
            RollupInterval::OneHour => Duration::hours(1),
            RollupInterval::OneDay => Duration::days(1),
        }
    }

    /// Truncate a timestamp to this interval boundary
    pub fn truncate(&self, ts: DateTime<Utc>) -> DateTime<Utc> {
        match self {
            RollupInterval::OneMinute => ts
                .with_second(0).unwrap()
                .with_nanosecond(0).unwrap(),
            RollupInterval::FiveMinute => ts
                .with_second(0).unwrap()
                .with_nanosecond(0).unwrap()
                .with_minute((ts.minute() / 5) * 5).unwrap(),
            RollupInterval::OneHour => ts
                .with_second(0).unwrap()
                .with_nanosecond(0).unwrap()
                .with_minute(0).unwrap(),
            RollupInterval::OneDay => ts
                .with_second(0).unwrap()
                .with_nanosecond(0).unwrap()
                .with_minute(0).unwrap()
                .with_hour(0).unwrap(),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// METRIC SERIES
// ═══════════════════════════════════════════════════════════════════════════════

/// Time-series for a single metric
pub struct MetricSeries {
    /// Metric key
    pub key: String,
    /// Raw data points (ring buffer)
    raw: VecDeque<DataPoint>,
    /// Max raw points to keep
    raw_max: usize,
    /// Rollup buffers
    rollups: HashMap<RollupInterval, VecDeque<AggregatePoint>>,
    /// Max rollup points per interval
    rollup_max: HashMap<RollupInterval, usize>,
    /// Pending values for current rollup window
    pending_1m: Vec<f64>,
    pending_5m: Vec<f64>,
    pending_1h: Vec<f64>,
    pending_1d: Vec<f64>,
    /// Current window timestamps
    current_1m: Option<DateTime<Utc>>,
    current_5m: Option<DateTime<Utc>>,
    current_1h: Option<DateTime<Utc>>,
    current_1d: Option<DateTime<Utc>>,
}

impl MetricSeries {
    pub fn new(key: &str, policy: &RetentionPolicy) -> Self {
        // Calculate max points based on retention and expected data rate
        // Assuming ~1 point per 15-30 seconds for raw data
        let raw_max = (policy.raw.num_seconds() / 15) as usize;
        let one_min_max = policy.one_minute.num_minutes() as usize;
        let five_min_max = (policy.five_minute.num_minutes() / 5) as usize;
        let one_hr_max = policy.one_hour.num_hours() as usize;
        let one_day_max = policy.one_day.num_days() as usize;

        let mut rollups = HashMap::new();
        rollups.insert(RollupInterval::OneMinute, VecDeque::with_capacity(one_min_max));
        rollups.insert(RollupInterval::FiveMinute, VecDeque::with_capacity(five_min_max));
        rollups.insert(RollupInterval::OneHour, VecDeque::with_capacity(one_hr_max));
        rollups.insert(RollupInterval::OneDay, VecDeque::with_capacity(one_day_max));

        let mut rollup_max = HashMap::new();
        rollup_max.insert(RollupInterval::OneMinute, one_min_max);
        rollup_max.insert(RollupInterval::FiveMinute, five_min_max);
        rollup_max.insert(RollupInterval::OneHour, one_hr_max);
        rollup_max.insert(RollupInterval::OneDay, one_day_max);

        Self {
            key: key.to_string(),
            raw: VecDeque::with_capacity(raw_max),
            raw_max,
            rollups,
            rollup_max,
            pending_1m: Vec::new(),
            pending_5m: Vec::new(),
            pending_1h: Vec::new(),
            pending_1d: Vec::new(),
            current_1m: None,
            current_5m: None,
            current_1h: None,
            current_1d: None,
        }
    }

    /// Add a data point
    pub fn push(&mut self, point: DataPoint) {
        let ts = point.timestamp;
        let value = point.value;

        // Add to raw buffer
        self.raw.push_back(point);
        while self.raw.len() > self.raw_max {
            self.raw.pop_front();
        }

        // Process rollups - inline to avoid borrow issues
        Self::process_rollup_inline(
            RollupInterval::OneMinute, ts, value,
            &mut self.pending_1m, &mut self.current_1m,
            &mut self.rollups, &self.rollup_max,
        );
        Self::process_rollup_inline(
            RollupInterval::FiveMinute, ts, value,
            &mut self.pending_5m, &mut self.current_5m,
            &mut self.rollups, &self.rollup_max,
        );
        Self::process_rollup_inline(
            RollupInterval::OneHour, ts, value,
            &mut self.pending_1h, &mut self.current_1h,
            &mut self.rollups, &self.rollup_max,
        );
        Self::process_rollup_inline(
            RollupInterval::OneDay, ts, value,
            &mut self.pending_1d, &mut self.current_1d,
            &mut self.rollups, &self.rollup_max,
        );
    }

    fn process_rollup_inline(
        interval: RollupInterval,
        ts: DateTime<Utc>,
        value: f64,
        pending: &mut Vec<f64>,
        current_window: &mut Option<DateTime<Utc>>,
        rollups: &mut HashMap<RollupInterval, VecDeque<AggregatePoint>>,
        rollup_max: &HashMap<RollupInterval, usize>,
    ) {
        let window = interval.truncate(ts);

        match current_window {
            Some(cw) if *cw == window => {
                // Same window, accumulate
                pending.push(value);
            }
            Some(cw) => {
                // New window, flush previous
                if !pending.is_empty() {
                    let agg = AggregatePoint::from_values(*cw, pending);
                    if let Some(buffer) = rollups.get_mut(&interval) {
                        buffer.push_back(agg);
                        let max = rollup_max.get(&interval).copied().unwrap_or(1000);
                        while buffer.len() > max {
                            buffer.pop_front();
                        }
                    }
                }
                pending.clear();
                pending.push(value);
                *current_window = Some(window);
            }
            None => {
                pending.push(value);
                *current_window = Some(window);
            }
        }
    }

    /// Get raw data points in a time range
    pub fn get_raw(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<DataPoint> {
        self.raw.iter()
            .filter(|p| p.timestamp >= start && p.timestamp <= end)
            .cloned()
            .collect()
    }

    /// Get rollup data in a time range
    pub fn get_rollup(&self, interval: RollupInterval, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<AggregatePoint> {
        if let Some(buffer) = self.rollups.get(&interval) {
            buffer.iter()
                .filter(|p| p.timestamp >= start && p.timestamp <= end)
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Get the latest value
    pub fn latest(&self) -> Option<&DataPoint> {
        self.raw.back()
    }

    /// Get statistics for a time range
    pub fn stats(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Option<AggregatePoint> {
        let values: Vec<f64> = self.raw.iter()
            .filter(|p| p.timestamp >= start && p.timestamp <= end)
            .map(|p| p.value)
            .collect();

        if values.is_empty() {
            None
        } else {
            Some(AggregatePoint::from_values(end, &values))
        }
    }

    /// Get raw data point count
    pub fn raw_count(&self) -> usize {
        self.raw.len()
    }

    /// Clear all data
    pub fn clear(&mut self) {
        self.raw.clear();
        for buffer in self.rollups.values_mut() {
            buffer.clear();
        }
        self.pending_1m.clear();
        self.pending_5m.clear();
        self.pending_1h.clear();
        self.pending_1d.clear();
        self.current_1m = None;
        self.current_5m = None;
        self.current_1h = None;
        self.current_1d = None;
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// BASELINE PROFILE
// ═══════════════════════════════════════════════════════════════════════════════

/// Baseline profile for a metric (hour-of-day, day-of-week)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineProfile {
    /// Average value per hour of day (0-23)
    pub hourly_avg: [f64; 24],
    /// Standard deviation per hour
    pub hourly_std: [f64; 24],
    /// Sample count per hour
    pub hourly_count: [u64; 24],
    /// Average value per day of week (0=Sunday, 6=Saturday)
    pub daily_avg: [f64; 7],
    /// Standard deviation per day
    pub daily_std: [f64; 7],
    /// Sample count per day
    pub daily_count: [u64; 7],
    /// Exponential moving average alpha
    pub ema_alpha: f64,
}

impl Default for BaselineProfile {
    fn default() -> Self {
        Self {
            hourly_avg: [0.0; 24],
            hourly_std: [0.0; 24],
            hourly_count: [0; 24],
            daily_avg: [0.0; 7],
            daily_std: [0.0; 7],
            daily_count: [0; 7],
            ema_alpha: 0.1, // 10% weight for new values
        }
    }
}

impl BaselineProfile {
    /// Update baseline with a new value
    pub fn update(&mut self, timestamp: DateTime<Utc>, value: f64) {
        let hour = timestamp.hour() as usize;
        let day = timestamp.weekday().num_days_from_sunday() as usize;

        // Update hourly baseline using EMA
        if self.hourly_count[hour] == 0 {
            self.hourly_avg[hour] = value;
            self.hourly_std[hour] = 0.0;
        } else {
            let old_avg = self.hourly_avg[hour];
            let new_avg = old_avg + self.ema_alpha * (value - old_avg);
            let diff = value - new_avg;
            let old_var = self.hourly_std[hour].powi(2);
            let new_var = (1.0 - self.ema_alpha) * (old_var + self.ema_alpha * diff.powi(2));
            self.hourly_avg[hour] = new_avg;
            self.hourly_std[hour] = new_var.sqrt();
        }
        self.hourly_count[hour] += 1;

        // Update daily baseline using EMA
        if self.daily_count[day] == 0 {
            self.daily_avg[day] = value;
            self.daily_std[day] = 0.0;
        } else {
            let old_avg = self.daily_avg[day];
            let new_avg = old_avg + self.ema_alpha * (value - old_avg);
            let diff = value - new_avg;
            let old_var = self.daily_std[day].powi(2);
            let new_var = (1.0 - self.ema_alpha) * (old_var + self.ema_alpha * diff.powi(2));
            self.daily_avg[day] = new_avg;
            self.daily_std[day] = new_var.sqrt();
        }
        self.daily_count[day] += 1;
    }

    /// Get expected value for a timestamp
    pub fn expected(&self, timestamp: DateTime<Utc>) -> f64 {
        let hour = timestamp.hour() as usize;
        self.hourly_avg[hour]
    }

    /// Calculate deviation from baseline
    pub fn deviation(&self, timestamp: DateTime<Utc>, value: f64) -> Option<f64> {
        let hour = timestamp.hour() as usize;
        let std = self.hourly_std[hour];

        if std < 0.001 || self.hourly_count[hour] < 10 {
            return None;
        }

        let expected = self.hourly_avg[hour];
        Some((value - expected).abs() / std)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TIME-SERIES STORE
// ═══════════════════════════════════════════════════════════════════════════════

/// Main time-series store
pub struct TimeSeriesStore {
    /// Retention policy
    policy: RetentionPolicy,
    /// Series per metric key
    series: RwLock<HashMap<String, MetricSeries>>,
    /// Baseline profiles per metric
    baselines: RwLock<HashMap<String, BaselineProfile>>,
}

impl TimeSeriesStore {
    pub fn new(policy: RetentionPolicy) -> Self {
        Self {
            policy,
            series: RwLock::new(HashMap::new()),
            baselines: RwLock::new(HashMap::new()),
        }
    }

    /// Store a data point
    pub fn store(&self, key: &str, value: f64, timestamp: DateTime<Utc>, source: DataSource) {
        let point = DataPoint {
            timestamp,
            value,
            source,
            quality: DataPointQuality::Good,
        };

        // Get or create series
        let mut series_map = self.series.write();
        let series = series_map
            .entry(key.to_string())
            .or_insert_with(|| MetricSeries::new(key, &self.policy));

        series.push(point);

        // Update baseline
        drop(series_map);
        let mut baselines = self.baselines.write();
        let baseline = baselines
            .entry(key.to_string())
            .or_insert_with(BaselineProfile::default);
        baseline.update(timestamp, value);
    }

    /// Store a metric point
    pub fn store_point(&self, point: &MetricPoint) {
        self.store(&point.key, point.value, point.timestamp, point.source);
    }

    /// Get raw data for a metric
    pub fn get_raw(&self, key: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<DataPoint> {
        if let Some(series) = self.series.read().get(key) {
            series.get_raw(start, end)
        } else {
            Vec::new()
        }
    }

    /// Get rollup data for a metric
    pub fn get_rollup(&self, key: &str, interval: RollupInterval, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<AggregatePoint> {
        if let Some(series) = self.series.read().get(key) {
            series.get_rollup(interval, start, end)
        } else {
            Vec::new()
        }
    }

    /// Get latest value for a metric
    pub fn latest(&self, key: &str) -> Option<DataPoint> {
        self.series.read().get(key).and_then(|s| s.latest().cloned())
    }

    /// Get statistics for a metric
    pub fn stats(&self, key: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> Option<AggregatePoint> {
        self.series.read().get(key).and_then(|s| s.stats(start, end))
    }

    /// Get baseline for a metric
    pub fn get_baseline(&self, key: &str) -> Option<BaselineProfile> {
        self.baselines.read().get(key).cloned()
    }

    /// Calculate deviation from baseline
    pub fn deviation(&self, key: &str, timestamp: DateTime<Utc>, value: f64) -> Option<f64> {
        self.baselines.read()
            .get(key)
            .and_then(|b| b.deviation(timestamp, value))
    }

    /// Get all metric keys
    pub fn keys(&self) -> Vec<String> {
        self.series.read().keys().cloned().collect()
    }

    /// Clear all data
    pub fn clear(&self) {
        self.series.write().clear();
        self.baselines.write().clear();
    }

    /// Clear data for a specific metric
    pub fn clear_metric(&self, key: &str) {
        self.series.write().remove(key);
        self.baselines.write().remove(key);
    }

    /// Get store statistics
    pub fn stats_summary(&self) -> StoreStats {
        let series = self.series.read();
        let total_metrics = series.len();
        let total_points: usize = series.values().map(|s| s.raw_count()).sum();

        StoreStats {
            total_metrics,
            total_raw_points: total_points,
            baselines_count: self.baselines.read().len(),
        }
    }
}

/// Store statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreStats {
    pub total_metrics: usize,
    pub total_raw_points: usize,
    pub baselines_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregate_point() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let agg = AggregatePoint::from_values(Utc::now(), &values);

        assert_eq!(agg.min, 1.0);
        assert_eq!(agg.max, 5.0);
        assert_eq!(agg.avg, 3.0);
        assert_eq!(agg.count, 5);
    }

    #[test]
    fn test_metric_series() {
        let policy = RetentionPolicy::default();
        let mut series = MetricSeries::new("cpu.test", &policy);

        for i in 0..100 {
            let point = DataPoint {
                timestamp: Utc::now() + Duration::seconds(i),
                value: i as f64,
                source: DataSource::Api,
                quality: DataPointQuality::Good,
            };
            series.push(point);
        }

        assert_eq!(series.raw_count(), 100);
        assert!(series.latest().is_some());
    }

    #[test]
    fn test_baseline_profile() {
        let mut baseline = BaselineProfile::default();

        for i in 0..100 {
            baseline.update(Utc::now(), 50.0 + (i % 10) as f64);
        }

        let hour = Utc::now().hour() as usize;
        assert!(baseline.hourly_avg[hour] > 0.0);
        assert!(baseline.hourly_count[hour] > 0);
    }

    #[test]
    fn test_time_series_store() {
        let store = TimeSeriesStore::new(RetentionPolicy::default());

        store.store("cpu.test", 50.0, Utc::now(), DataSource::Api);
        store.store("cpu.test", 55.0, Utc::now() + Duration::seconds(10), DataSource::Api);

        let latest = store.latest("cpu.test");
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().value, 55.0);
    }
}
