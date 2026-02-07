//! EKLIPSE Telemetry Store
//!
//! In-memory time-series storage for metrics with configurable retention.
//! Phase 2: Enhanced with MetricStore, LogStore, and real-time streaming support.

use super::types::*;
use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::broadcast;

/// Time-series data point
#[derive(Debug, Clone)]
pub struct DataPoint<T> {
    pub timestamp: DateTime<Utc>,
    pub value: T,
}

/// Ring buffer for time-series data with automatic pruning
#[derive(Debug)]
pub struct TimeSeriesBuffer<T> {
    data: VecDeque<DataPoint<T>>,
    max_age: Duration,
    max_size: usize,
}

impl<T: Clone> TimeSeriesBuffer<T> {
    pub fn new(max_age: Duration, max_size: usize) -> Self {
        Self {
            data: VecDeque::new(),
            max_age,
            max_size,
        }
    }

    pub fn push(&mut self, value: T) {
        let point = DataPoint {
            timestamp: Utc::now(),
            value,
        };
        self.data.push_back(point);
        self.prune();
    }

    pub fn push_with_timestamp(&mut self, value: T, timestamp: DateTime<Utc>) {
        let point = DataPoint { timestamp, value };
        self.data.push_back(point);
        self.prune();
    }

    fn prune(&mut self) {
        let cutoff = Utc::now() - self.max_age;

        // Remove old entries
        while let Some(front) = self.data.front() {
            if front.timestamp < cutoff {
                self.data.pop_front();
            } else {
                break;
            }
        }

        // Enforce max size
        while self.data.len() > self.max_size {
            self.data.pop_front();
        }
    }

    pub fn get_range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<DataPoint<T>> {
        self.data
            .iter()
            .filter(|p| p.timestamp >= start && p.timestamp <= end)
            .cloned()
            .collect()
    }

    pub fn get_last(&self, count: usize) -> Vec<DataPoint<T>> {
        self.data.iter().rev().take(count).cloned().collect()
    }

    pub fn latest(&self) -> Option<&DataPoint<T>> {
        self.data.back()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// Telemetry store for a single firewall
pub struct FirewallTelemetryStore {
    pub device_id: String,
    pub system_info: RwLock<Option<SystemInfo>>,
    pub cpu_management: RwLock<TimeSeriesBuffer<f64>>,
    pub cpu_dataplane: RwLock<TimeSeriesBuffer<f64>>,
    pub memory_management: RwLock<TimeSeriesBuffer<f64>>,
    pub memory_dataplane: RwLock<TimeSeriesBuffer<f64>>,
    pub packet_buffer: RwLock<TimeSeriesBuffer<f64>>,
    pub active_sessions: RwLock<TimeSeriesBuffer<u64>>,
    pub session_utilization: RwLock<TimeSeriesBuffer<f64>>,
    pub throughput_in: RwLock<TimeSeriesBuffer<u64>>,
    pub throughput_out: RwLock<TimeSeriesBuffer<u64>>,
    pub ha_state: RwLock<Option<HaState>>,
    pub pbp_state: RwLock<Option<PbpState>>,
    pub counters: RwLock<HashMap<String, TimeSeriesBuffer<i64>>>,
    pub alerts: RwLock<Vec<Alert>>,
    pub snapshots: RwLock<TimeSeriesBuffer<TelemetrySnapshot>>,
}

impl FirewallTelemetryStore {
    pub fn new(device_id: &str) -> Self {
        // Default retention: 24 hours, max 10000 points
        let retention = Duration::hours(24);
        let max_points = 10000;

        Self {
            device_id: device_id.to_string(),
            system_info: RwLock::new(None),
            cpu_management: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            cpu_dataplane: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            memory_management: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            memory_dataplane: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            packet_buffer: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            active_sessions: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            session_utilization: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            throughput_in: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            throughput_out: RwLock::new(TimeSeriesBuffer::new(retention, max_points)),
            ha_state: RwLock::new(None),
            pbp_state: RwLock::new(None),
            counters: RwLock::new(HashMap::new()),
            alerts: RwLock::new(Vec::new()),
            snapshots: RwLock::new(TimeSeriesBuffer::new(retention, 1000)),
        }
    }

    /// Update from a telemetry snapshot
    pub fn update_from_snapshot(&self, snapshot: &TelemetrySnapshot) {
        // Update system info
        if let Some(ref info) = snapshot.system_info {
            *self.system_info.write() = Some(info.clone());
        }

        // Update resource metrics
        let metrics = &snapshot.resources;
        self.cpu_management.write().push(metrics.cpu_management);
        self.cpu_dataplane.write().push(metrics.cpu_dataplane);
        self.memory_management.write().push(metrics.memory_management);
        self.memory_dataplane.write().push(metrics.memory_dataplane);
        self.packet_buffer.write().push(metrics.packet_buffer_usage);
        self.active_sessions.write().push(metrics.active_sessions);
        self.session_utilization.write().push(metrics.session_utilization);
        self.throughput_in.write().push(metrics.throughput_in);
        self.throughput_out.write().push(metrics.throughput_out);

        // Update HA state
        if let Some(ref ha) = snapshot.ha_state {
            *self.ha_state.write() = Some(ha.clone());
        }

        // Update PBP state
        if let Some(ref pbp) = snapshot.pbp_state {
            *self.pbp_state.write() = Some(pbp.clone());
        }

        // Store the full snapshot
        self.snapshots.write().push(snapshot.clone());
    }

    /// Add an alert
    pub fn add_alert(&self, alert: Alert) {
        self.alerts.write().push(alert);
    }

    /// Get current resource metrics
    pub fn get_current_metrics(&self) -> ResourceMetrics {
        ResourceMetrics {
            cpu_management: self.cpu_management.read().latest().map(|p| p.value).unwrap_or(0.0),
            cpu_dataplane: self.cpu_dataplane.read().latest().map(|p| p.value).unwrap_or(0.0),
            memory_management: self.memory_management.read().latest().map(|p| p.value).unwrap_or(0.0),
            memory_dataplane: self.memory_dataplane.read().latest().map(|p| p.value).unwrap_or(0.0),
            packet_buffer_usage: self.packet_buffer.read().latest().map(|p| p.value).unwrap_or(0.0),
            session_utilization: self.session_utilization.read().latest().map(|p| p.value).unwrap_or(0.0),
            active_sessions: self.active_sessions.read().latest().map(|p| p.value).unwrap_or(0),
            max_sessions: 0, // Would need to be tracked separately
            throughput_in: self.throughput_in.read().latest().map(|p| p.value).unwrap_or(0),
            throughput_out: self.throughput_out.read().latest().map(|p| p.value).unwrap_or(0),
            timestamp: Utc::now(),
        }
    }

    /// Get active alerts
    pub fn get_alerts(&self) -> Vec<Alert> {
        self.alerts.read().clone()
    }

    /// Clear acknowledged alerts
    pub fn clear_acknowledged_alerts(&self) {
        self.alerts.write().retain(|a| !a.acknowledged);
    }
}

/// Global telemetry manager for multiple firewalls
pub struct TelemetryManager {
    stores: RwLock<HashMap<String, Arc<FirewallTelemetryStore>>>,
}

impl TelemetryManager {
    pub fn new() -> Self {
        Self {
            stores: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_or_create_store(&self, device_id: &str) -> Arc<FirewallTelemetryStore> {
        let mut stores = self.stores.write();
        if let Some(store) = stores.get(device_id) {
            return store.clone();
        }

        let store = Arc::new(FirewallTelemetryStore::new(device_id));
        stores.insert(device_id.to_string(), store.clone());
        store
    }

    pub fn get_store(&self, device_id: &str) -> Option<Arc<FirewallTelemetryStore>> {
        self.stores.read().get(device_id).cloned()
    }

    pub fn list_devices(&self) -> Vec<String> {
        self.stores.read().keys().cloned().collect()
    }
}

impl Default for TelemetryManager {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PHASE 2: METRIC STORE
// ═══════════════════════════════════════════════════════════════════════════════

/// Metric store using MetricPoint for flexible metric storage
pub struct MetricStore {
    /// Metrics indexed by key
    metrics: RwLock<HashMap<String, TimeSeriesBuffer<MetricPoint>>>,
    /// Maximum age for metrics
    max_age: Duration,
    /// Maximum points per metric
    max_points: usize,
    /// Broadcast channel for real-time updates
    tx: broadcast::Sender<MetricPoint>,
}

impl MetricStore {
    pub fn new(max_age: Duration, max_points: usize) -> Self {
        let (tx, _) = broadcast::channel(1000);
        Self {
            metrics: RwLock::new(HashMap::new()),
            max_age,
            max_points,
            tx,
        }
    }

    /// Subscribe to real-time metric updates
    pub fn subscribe(&self) -> broadcast::Receiver<MetricPoint> {
        self.tx.subscribe()
    }

    /// Push a metric point
    pub fn push(&self, point: MetricPoint) {
        let key = point.key.clone();

        // Store in buffer
        {
            let mut metrics = self.metrics.write();
            let buffer = metrics
                .entry(key)
                .or_insert_with(|| TimeSeriesBuffer::new(self.max_age, self.max_points));
            buffer.push(point.clone());
        }

        // Broadcast to subscribers
        let _ = self.tx.send(point);
    }

    /// Push multiple metric points
    pub fn push_batch(&self, points: Vec<MetricPoint>) {
        for point in points {
            self.push(point);
        }
    }

    /// Get latest value for a metric
    pub fn get_latest(&self, key: &str) -> Option<MetricPoint> {
        self.metrics
            .read()
            .get(key)
            .and_then(|b| b.latest().map(|p| p.value.clone()))
    }

    /// Get time series for a metric
    pub fn get_series(&self, key: &str, count: usize) -> Vec<MetricPoint> {
        self.metrics
            .read()
            .get(key)
            .map(|b| b.get_last(count).into_iter().map(|p| p.value).collect())
            .unwrap_or_default()
    }

    /// Get all metrics for a category
    pub fn get_category(&self, category: MetricCategory) -> Vec<MetricPoint> {
        self.metrics
            .read()
            .values()
            .filter_map(|b| b.latest())
            .filter(|p| p.value.category == category)
            .map(|p| p.value.clone())
            .collect()
    }

    /// Get all latest metrics
    pub fn get_all_latest(&self) -> Vec<MetricPoint> {
        self.metrics
            .read()
            .values()
            .filter_map(|b| b.latest().map(|p| p.value.clone()))
            .collect()
    }

    /// Get metric keys
    pub fn keys(&self) -> Vec<String> {
        self.metrics.read().keys().cloned().collect()
    }
}

impl Default for MetricStore {
    fn default() -> Self {
        Self::new(Duration::hours(24), 1000)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PHASE 2: LOG STORE
// ═══════════════════════════════════════════════════════════════════════════════

/// Log store with looping buffer and filtering
pub struct LogStore {
    /// Log entries in a ring buffer
    entries: RwLock<VecDeque<LogEntry>>,
    /// Maximum buffer size
    max_size: usize,
    /// Total entries received (for loop tracking)
    total_received: RwLock<u64>,
    /// Broadcast channel for real-time updates
    tx: broadcast::Sender<LogEntry>,
}

impl LogStore {
    pub fn new(max_size: usize) -> Self {
        let (tx, _) = broadcast::channel(500);
        Self {
            entries: RwLock::new(VecDeque::with_capacity(max_size)),
            max_size,
            total_received: RwLock::new(0),
            tx,
        }
    }

    /// Subscribe to real-time log updates
    pub fn subscribe(&self) -> broadcast::Receiver<LogEntry> {
        self.tx.subscribe()
    }

    /// Push a log entry
    pub fn push(&self, entry: LogEntry) {
        {
            let mut entries = self.entries.write();
            if entries.len() >= self.max_size {
                entries.pop_front();
            }
            entries.push_back(entry.clone());
        }

        *self.total_received.write() += 1;
        let _ = self.tx.send(entry);
    }

    /// Get recent entries
    pub fn get_recent(&self, count: usize) -> Vec<LogEntry> {
        self.entries
            .read()
            .iter()
            .rev()
            .take(count)
            .cloned()
            .collect()
    }

    /// Get entries filtered by source
    pub fn get_by_source(&self, source: LogSource, count: usize) -> Vec<LogEntry> {
        self.entries
            .read()
            .iter()
            .rev()
            .filter(|e| e.source == source)
            .take(count)
            .cloned()
            .collect()
    }

    /// Get entries filtered by minimum severity
    pub fn get_by_severity(&self, min_severity: AlertSeverity, count: usize) -> Vec<LogEntry> {
        self.entries
            .read()
            .iter()
            .rev()
            .filter(|e| e.severity >= min_severity)
            .take(count)
            .cloned()
            .collect()
    }

    /// Get buffer status (current, max, total)
    pub fn buffer_status(&self) -> (usize, usize, u64) {
        let current = self.entries.read().len();
        let total = *self.total_received.read();
        (current, self.max_size, total)
    }

    /// Search entries by pattern
    pub fn search(&self, pattern: &str, count: usize) -> Vec<LogEntry> {
        let pattern_lower = pattern.to_lowercase();
        self.entries
            .read()
            .iter()
            .rev()
            .filter(|e| e.message.to_lowercase().contains(&pattern_lower))
            .take(count)
            .cloned()
            .collect()
    }

    /// Clear all entries
    pub fn clear(&self) {
        self.entries.write().clear();
    }
}

impl Default for LogStore {
    fn default() -> Self {
        Self::new(500)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PHASE 2: ALERT STORE
// ═══════════════════════════════════════════════════════════════════════════════

/// Alert store with history and filtering
pub struct AlertStore {
    /// Active alerts
    active: RwLock<Vec<Alert>>,
    /// Historical alerts (resolved/acknowledged)
    history: RwLock<VecDeque<Alert>>,
    /// Maximum history size
    max_history: usize,
    /// Broadcast channel for real-time updates
    tx: broadcast::Sender<Alert>,
}

impl AlertStore {
    pub fn new(max_history: usize) -> Self {
        let (tx, _) = broadcast::channel(100);
        Self {
            active: RwLock::new(Vec::new()),
            history: RwLock::new(VecDeque::with_capacity(max_history)),
            max_history,
            tx,
        }
    }

    /// Subscribe to real-time alert updates
    pub fn subscribe(&self) -> broadcast::Receiver<Alert> {
        self.tx.subscribe()
    }

    /// Add a new alert
    pub fn add(&self, alert: Alert) {
        self.active.write().push(alert.clone());
        let _ = self.tx.send(alert);
    }

    /// Acknowledge an alert
    pub fn acknowledge(&self, alert_id: &str) {
        let mut active = self.active.write();
        if let Some(alert) = active.iter_mut().find(|a| a.id == alert_id) {
            alert.acknowledged = true;
        }
    }

    /// Resolve an alert (move to history)
    pub fn resolve(&self, alert_id: &str) {
        let mut active = self.active.write();
        if let Some(pos) = active.iter().position(|a| a.id == alert_id) {
            let mut alert = active.remove(pos);
            alert.severity = AlertSeverity::Resolved;

            let mut history = self.history.write();
            if history.len() >= self.max_history {
                history.pop_front();
            }
            history.push_back(alert);
        }
    }

    /// Get active alerts
    pub fn get_active(&self) -> Vec<Alert> {
        self.active.read().clone()
    }

    /// Get active alerts by severity
    pub fn get_by_severity(&self, severity: AlertSeverity) -> Vec<Alert> {
        self.active
            .read()
            .iter()
            .filter(|a| a.severity == severity)
            .cloned()
            .collect()
    }

    /// Get alert counts by severity
    pub fn get_counts(&self) -> AlertCounts {
        let active = self.active.read();
        let mut counts = AlertCounts::default();

        for alert in active.iter() {
            match alert.severity {
                AlertSeverity::Info => counts.info += 1,
                AlertSeverity::Advisory => counts.advisory += 1,
                AlertSeverity::Warning => counts.warning += 1,
                AlertSeverity::Critical => counts.critical += 1,
                AlertSeverity::Emergency => counts.emergency += 1,
                AlertSeverity::Resolved => {}
            }
        }

        counts
    }

    /// Get recent history
    pub fn get_history(&self, count: usize) -> Vec<Alert> {
        self.history
            .read()
            .iter()
            .rev()
            .take(count)
            .cloned()
            .collect()
    }

    /// Clear acknowledged alerts from active
    pub fn clear_acknowledged(&self) {
        let mut active = self.active.write();
        let mut history = self.history.write();

        let acknowledged: Vec<Alert> = active
            .drain(..)
            .filter(|a| {
                if a.acknowledged {
                    if history.len() >= self.max_history {
                        history.pop_front();
                    }
                    history.push_back(a.clone());
                    false
                } else {
                    true
                }
            })
            .collect();

        *active = acknowledged;
    }
}

impl Default for AlertStore {
    fn default() -> Self {
        Self::new(1000)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PHASE 2: MONITOR SESSION
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete monitoring session state
pub struct MonitorSession {
    pub id: String,
    pub device_id: String,
    pub device_name: String,
    pub started_at: DateTime<Utc>,
    pub active_scenario: RwLock<ScenarioId>,
    pub is_paused: RwLock<bool>,
    pub config: RwLock<MonitorConfig>,
    pub metrics: MetricStore,
    pub logs: LogStore,
    pub alerts: AlertStore,
    pub channel_health: RwLock<ChannelHealth>,
    /// Broadcast channel for all monitor messages
    pub message_tx: broadcast::Sender<MonitorMessage>,
}

impl MonitorSession {
    pub fn new(device_id: &str, device_name: &str, config: MonitorConfig) -> Self {
        let (message_tx, _) = broadcast::channel(1000);

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            device_name: device_name.to_string(),
            started_at: Utc::now(),
            active_scenario: RwLock::new(ScenarioId::default()),
            is_paused: RwLock::new(false),
            config: RwLock::new(config.clone()),
            metrics: MetricStore::new(
                Duration::hours(24),
                config.metric_buffer_size,
            ),
            logs: LogStore::new(config.log_buffer_size),
            alerts: AlertStore::default(),
            channel_health: RwLock::new(ChannelHealth::default()),
            message_tx,
        }
    }

    /// Subscribe to all monitor messages
    pub fn subscribe(&self) -> broadcast::Receiver<MonitorMessage> {
        self.message_tx.subscribe()
    }

    /// Emit a metric
    pub fn emit_metric(&self, point: MetricPoint) {
        self.metrics.push(point.clone());
        let _ = self.message_tx.send(MonitorMessage::Metric(point));
    }

    /// Emit a log entry
    pub fn emit_log(&self, entry: LogEntry) {
        self.logs.push(entry.clone());
        let _ = self.message_tx.send(MonitorMessage::Log(entry));
    }

    /// Emit an alert
    pub fn emit_alert(&self, alert: Alert) {
        self.alerts.add(alert.clone());
        let _ = self.message_tx.send(MonitorMessage::Alert(alert));
    }

    /// Emit console output
    pub fn emit_console(&self, output: ConsoleOutput) {
        let _ = self.message_tx.send(MonitorMessage::Console(output));
    }

    /// Emit a prediction
    pub fn emit_prediction(&self, prediction: PredictedOutcome) {
        let _ = self.message_tx.send(MonitorMessage::Prediction(prediction));
    }

    /// Update channel health
    pub fn update_health(&self, health: ChannelHealth) {
        *self.channel_health.write() = health.clone();
        let _ = self.message_tx.send(MonitorMessage::Health(health));
    }

    /// Change scenario
    pub fn set_scenario(&self, scenario: ScenarioId) {
        *self.active_scenario.write() = scenario;
        let _ = self.message_tx.send(MonitorMessage::ScenarioChanged(scenario));
    }

    /// Pause/resume
    pub fn set_paused(&self, paused: bool) {
        *self.is_paused.write() = paused;
    }

    /// Get session info
    pub fn get_info(&self) -> MonitorSessionInfo {
        MonitorSessionInfo {
            id: self.id.clone(),
            device_id: self.device_id.clone(),
            device_name: self.device_name.clone(),
            active_scenario: *self.active_scenario.read(),
            started_at: self.started_at,
            is_paused: *self.is_paused.read(),
            channel_health: self.channel_health.read().clone(),
            alert_count: self.alerts.get_counts(),
        }
    }
}
