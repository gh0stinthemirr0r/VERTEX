//! OVERWATCH WebSocket Broadcast System
//!
//! Real-time push for metrics, alerts, and predictions to connected frontends.
//! Supports:
//! - Per-device metric streams
//! - Alert notifications
//! - Prediction updates
//! - Engine health broadcasts

use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;

use super::engine::EngineEvent;
use super::types::*;

// ═══════════════════════════════════════════════════════════════════════════════
// WEBSOCKET MESSAGE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Message types for WebSocket broadcasts
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
#[serde(rename_all = "snake_case")]
pub enum WsMessage {
    /// Metric update
    Metric(MetricUpdate),
    /// Alert notification
    Alert(AlertMessage),
    /// Prediction update
    Prediction(PredictionMessage),
    /// Engine state change
    EngineState(EngineStateMessage),
    /// Connection status
    Connection(ConnectionMessage),
    /// Heartbeat
    Heartbeat(HeartbeatMessage),
    /// Error
    Error(ErrorMessage),
    /// Batch of metrics
    MetricBatch(MetricBatchMessage),
    /// Log entry
    Log(LogMessage),
}

/// Single metric update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricUpdate {
    pub device_id: String,
    pub metric_key: String,
    pub value: f64,
    pub timestamp: DateTime<Utc>,
    pub unit: MetricUnit,
    pub category: MetricCategory,
    pub source: DataSource,
    /// Trend direction (-1, 0, 1 for down, stable, up)
    pub trend: i8,
    /// Rate of change per second
    pub rate_of_change: Option<f64>,
}

/// Batch of metric updates (more efficient)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricBatchMessage {
    pub device_id: String,
    pub timestamp: DateTime<Utc>,
    pub metrics: Vec<MetricItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricItem {
    pub key: String,
    pub value: f64,
    pub unit: MetricUnit,
    pub category: MetricCategory,
}

/// Alert notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertMessage {
    pub id: String,
    pub device_id: String,
    pub severity: AlertSeverity,
    pub category: AlertCategory,
    pub title: String,
    pub description: String,
    pub timestamp: DateTime<Utc>,
    pub metric_key: Option<String>,
    pub metric_value: Option<f64>,
    pub threshold: Option<f64>,
    pub acknowledged: bool,
}

/// Prediction update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionMessage {
    pub id: String,
    pub device_id: String,
    pub scenario_id: String,
    pub severity: PredictionSeverity,
    pub title: String,
    pub description: String,
    pub timestamp: DateTime<Utc>,
    pub confidence: f64,
    pub predicted_time: Option<DateTime<Utc>>,
    pub time_remaining_secs: Option<i64>,
    pub metric_key: Option<String>,
    pub current_value: Option<f64>,
    pub threshold: Option<f64>,
    pub mitigation_steps: Vec<String>,
}

/// Prediction severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredictionSeverity {
    /// > 60 min or no breach predicted
    Safe,
    /// 30-60 min to breach
    Advisory,
    /// 10-30 min to breach
    Warning,
    /// < 10 min to breach
    Critical,
    /// < 2 min to breach
    Imminent,
}

/// Engine state change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStateMessage {
    pub device_id: String,
    pub state: String,
    pub scenario_id: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// Connection status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionMessage {
    pub device_id: String,
    pub channel: String,
    pub status: ConnectionStatus,
    pub timestamp: DateTime<Utc>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Connected,
    Disconnected,
    Reconnecting,
    Error,
}

/// Heartbeat for connection health
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatMessage {
    pub timestamp: DateTime<Utc>,
    pub devices: Vec<DeviceHeartbeat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceHeartbeat {
    pub device_id: String,
    pub api_connected: bool,
    pub ssh_connected: bool,
    pub metrics_count: usize,
    pub alerts_count: usize,
    pub predictions_count: usize,
}

/// Error message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorMessage {
    pub code: String,
    pub message: String,
    pub device_id: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// Log entry for log stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogMessage {
    pub device_id: String,
    pub source: LogSource,
    pub severity: LogSeverity,
    pub timestamp: DateTime<Utc>,
    pub message: String,
    pub metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogSource {
    System,
    Traffic,
    Threat,
    Config,
    Ha,
    Crash,
    Sysd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogSeverity {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
}

// ═══════════════════════════════════════════════════════════════════════════════
// BROADCAST HUB
// ═══════════════════════════════════════════════════════════════════════════════

/// Central broadcast hub for WebSocket messages
pub struct BroadcastHub {
    /// Main broadcast channel
    sender: broadcast::Sender<WsMessage>,
    /// Per-device channels for filtered subscriptions
    device_senders: RwLock<HashMap<String, broadcast::Sender<WsMessage>>>,
    /// Configuration
    config: BroadcastConfig,
    /// Statistics
    stats: RwLock<BroadcastStats>,
}

#[derive(Debug, Clone)]
pub struct BroadcastConfig {
    /// Main channel capacity
    pub main_capacity: usize,
    /// Per-device channel capacity
    pub device_capacity: usize,
    /// Heartbeat interval (seconds)
    pub heartbeat_interval_secs: u64,
    /// Batch window (milliseconds)
    pub batch_window_ms: u64,
}

impl Default for BroadcastConfig {
    fn default() -> Self {
        Self {
            main_capacity: 1000,
            device_capacity: 500,
            heartbeat_interval_secs: 30,
            batch_window_ms: 100,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BroadcastStats {
    pub messages_sent: u64,
    pub messages_dropped: u64,
    pub active_subscribers: usize,
    pub devices_broadcasting: usize,
}

impl BroadcastHub {
    pub fn new(config: BroadcastConfig) -> Self {
        let (sender, _) = broadcast::channel(config.main_capacity);
        Self {
            sender,
            device_senders: RwLock::new(HashMap::new()),
            config,
            stats: RwLock::new(BroadcastStats::default()),
        }
    }

    /// Subscribe to all messages
    pub fn subscribe(&self) -> broadcast::Receiver<WsMessage> {
        let rx = self.sender.subscribe();
        self.stats.write().active_subscribers += 1;
        rx
    }

    /// Subscribe to messages for a specific device
    pub fn subscribe_device(&self, device_id: &str) -> broadcast::Receiver<WsMessage> {
        let mut senders = self.device_senders.write();
        let sender = senders.entry(device_id.to_string()).or_insert_with(|| {
            let (tx, _) = broadcast::channel(self.config.device_capacity);
            tx
        });
        sender.subscribe()
    }

    /// Broadcast a message to all subscribers
    pub fn broadcast(&self, message: WsMessage) {
        let mut stats = self.stats.write();
        match self.sender.send(message.clone()) {
            Ok(_) => stats.messages_sent += 1,
            Err(_) => stats.messages_dropped += 1,
        }

        // Also send to device-specific channel if applicable
        if let Some(device_id) = Self::get_device_id(&message) {
            if let Some(sender) = self.device_senders.read().get(&device_id) {
                let _ = sender.send(message);
            }
        }
    }

    /// Broadcast metric update
    pub fn broadcast_metric(&self, update: MetricUpdate) {
        self.broadcast(WsMessage::Metric(update));
    }

    /// Broadcast alert
    pub fn broadcast_alert(&self, alert: AlertMessage) {
        self.broadcast(WsMessage::Alert(alert));
    }

    /// Broadcast prediction
    pub fn broadcast_prediction(&self, prediction: PredictionMessage) {
        self.broadcast(WsMessage::Prediction(prediction));
    }

    /// Broadcast engine state change
    pub fn broadcast_engine_state(&self, state: EngineStateMessage) {
        self.broadcast(WsMessage::EngineState(state));
    }

    /// Broadcast connection status
    pub fn broadcast_connection(&self, conn: ConnectionMessage) {
        self.broadcast(WsMessage::Connection(conn));
    }

    /// Broadcast heartbeat
    pub fn broadcast_heartbeat(&self, heartbeat: HeartbeatMessage) {
        self.broadcast(WsMessage::Heartbeat(heartbeat));
    }

    /// Broadcast error
    pub fn broadcast_error(&self, error: ErrorMessage) {
        self.broadcast(WsMessage::Error(error));
    }

    /// Broadcast log entry
    pub fn broadcast_log(&self, log: LogMessage) {
        self.broadcast(WsMessage::Log(log));
    }

    /// Broadcast metric batch
    pub fn broadcast_metric_batch(&self, batch: MetricBatchMessage) {
        self.broadcast(WsMessage::MetricBatch(batch));
    }

    /// Get statistics
    pub fn stats(&self) -> BroadcastStats {
        self.stats.read().clone()
    }

    /// Remove device channel
    pub fn remove_device(&self, device_id: &str) {
        self.device_senders.write().remove(device_id);
    }

    /// Get device ID from a message
    fn get_device_id(message: &WsMessage) -> Option<String> {
        match message {
            WsMessage::Metric(m) => Some(m.device_id.clone()),
            WsMessage::Alert(a) => Some(a.device_id.clone()),
            WsMessage::Prediction(p) => Some(p.device_id.clone()),
            WsMessage::EngineState(e) => Some(e.device_id.clone()),
            WsMessage::Connection(c) => Some(c.device_id.clone()),
            WsMessage::Log(l) => Some(l.device_id.clone()),
            WsMessage::MetricBatch(b) => Some(b.device_id.clone()),
            WsMessage::Error(e) => e.device_id.clone(),
            WsMessage::Heartbeat(_) => None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// MESSAGE BUILDERS
// ═══════════════════════════════════════════════════════════════════════════════

impl MetricUpdate {
    pub fn new(
        device_id: &str,
        metric_key: &str,
        value: f64,
        unit: MetricUnit,
        category: MetricCategory,
        source: DataSource,
    ) -> Self {
        Self {
            device_id: device_id.to_string(),
            metric_key: metric_key.to_string(),
            value,
            timestamp: Utc::now(),
            unit,
            category,
            source,
            trend: 0,
            rate_of_change: None,
        }
    }

    pub fn with_trend(mut self, trend: i8, rate: Option<f64>) -> Self {
        self.trend = trend;
        self.rate_of_change = rate;
        self
    }
}

impl AlertMessage {
    pub fn new(
        device_id: &str,
        severity: AlertSeverity,
        category: AlertCategory,
        title: &str,
        description: &str,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            severity,
            category,
            title: title.to_string(),
            description: description.to_string(),
            timestamp: Utc::now(),
            metric_key: None,
            metric_value: None,
            threshold: None,
            acknowledged: false,
        }
    }

    pub fn with_metric(mut self, key: &str, value: f64, threshold: f64) -> Self {
        self.metric_key = Some(key.to_string());
        self.metric_value = Some(value);
        self.threshold = Some(threshold);
        self
    }
}

impl PredictionMessage {
    pub fn new(
        device_id: &str,
        scenario_id: &str,
        severity: PredictionSeverity,
        title: &str,
        description: &str,
        confidence: f64,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            scenario_id: scenario_id.to_string(),
            severity,
            title: title.to_string(),
            description: description.to_string(),
            timestamp: Utc::now(),
            confidence,
            predicted_time: None,
            time_remaining_secs: None,
            metric_key: None,
            current_value: None,
            threshold: None,
            mitigation_steps: Vec::new(),
        }
    }

    pub fn with_prediction(mut self, predicted_time: DateTime<Utc>) -> Self {
        let now = Utc::now();
        self.predicted_time = Some(predicted_time);
        self.time_remaining_secs = Some((predicted_time - now).num_seconds());
        self
    }

    pub fn with_metric(mut self, key: &str, value: f64, threshold: f64) -> Self {
        self.metric_key = Some(key.to_string());
        self.current_value = Some(value);
        self.threshold = Some(threshold);
        self
    }

    pub fn with_mitigation(mut self, steps: Vec<String>) -> Self {
        self.mitigation_steps = steps;
        self
    }
}

impl ErrorMessage {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.to_string(),
            message: message.to_string(),
            device_id: None,
            timestamp: Utc::now(),
        }
    }

    pub fn for_device(mut self, device_id: &str) -> Self {
        self.device_id = Some(device_id.to_string());
        self
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ENGINE EVENT CONVERTER
// ═══════════════════════════════════════════════════════════════════════════════

impl From<EngineEvent> for WsMessage {
    fn from(event: EngineEvent) -> Self {
        match event {
            EngineEvent::Metric(metric) => WsMessage::Metric(MetricUpdate {
                device_id: String::new(),
                metric_key: metric.key,
                value: metric.value,
                timestamp: metric.timestamp,
                unit: metric.unit,
                category: metric.category,
                source: metric.source,
                trend: 0,
                rate_of_change: None,
            }),
            EngineEvent::Alert(alert) => WsMessage::Alert(AlertMessage {
                id: alert.id,
                device_id: String::new(),
                severity: alert.severity,
                category: alert.category,
                title: alert.title,
                description: alert.message, // Alert uses 'message' not 'description'
                timestamp: alert.timestamp,
                metric_key: Some(alert.metric), // Alert uses 'metric' not 'metric_key'
                metric_value: alert.current_value, // Alert uses 'current_value' not 'value'
                threshold: alert.threshold,
                acknowledged: alert.acknowledged,
            }),
            EngineEvent::Prediction(pred) => WsMessage::Prediction(PredictionMessage {
                id: uuid::Uuid::new_v4().to_string(), // Generate ID
                device_id: String::new(),
                scenario_id: pred.scenario_id.clone(),
                severity: PredictionSeverity::Warning,
                title: pred.scenario_name.clone(),
                description: pred.description,
                timestamp: Utc::now(),
                confidence: pred.confidence,
                predicted_time: None, // Would need to parse estimated_time_to_impact
                time_remaining_secs: pred.lead_time_minutes.map(|m| m as i64 * 60),
                metric_key: None,
                current_value: None,
                threshold: None,
                mitigation_steps: pred.mitigation_steps,
            }),
            EngineEvent::StateChanged(state) => WsMessage::EngineState(EngineStateMessage {
                device_id: String::new(),
                state: format!("{:?}", state),
                scenario_id: None,
                timestamp: Utc::now(),
            }),
            EngineEvent::Error { message, .. } => WsMessage::Error(ErrorMessage::new("ENGINE_ERROR", &message)),
            // Handle other events by converting to appropriate messages
            EngineEvent::Log(_) => WsMessage::Heartbeat(HeartbeatMessage {
                timestamp: Utc::now(),
                devices: vec![],
            }),
            EngineEvent::Console(_) => WsMessage::Heartbeat(HeartbeatMessage {
                timestamp: Utc::now(),
                devices: vec![],
            }),
            EngineEvent::Health(_) => WsMessage::Heartbeat(HeartbeatMessage {
                timestamp: Utc::now(),
                devices: vec![],
            }),
            EngineEvent::ScenarioChanged(scenario_id) => WsMessage::EngineState(EngineStateMessage {
                device_id: String::new(),
                state: "ScenarioChanged".into(),
                scenario_id: Some(format!("{:?}", scenario_id)), // Convert enum to string
                timestamp: Utc::now(),
            }),
            EngineEvent::Snapshot(_) => WsMessage::Heartbeat(HeartbeatMessage {
                timestamp: Utc::now(),
                devices: vec![],
            }),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// GLOBAL BROADCAST HUB
// ═══════════════════════════════════════════════════════════════════════════════

use once_cell::sync::Lazy;

/// Global broadcast hub instance
pub static BROADCAST_HUB: Lazy<Arc<BroadcastHub>> = Lazy::new(|| {
    Arc::new(BroadcastHub::new(BroadcastConfig::default()))
});

/// Get the global broadcast hub
pub fn broadcast_hub() -> &'static Arc<BroadcastHub> {
    &BROADCAST_HUB
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_broadcast_hub() {
        let hub = BroadcastHub::new(BroadcastConfig::default());
        let _rx = hub.subscribe();

        let update = MetricUpdate::new(
            "fw-001",
            "cpu.dataplane",
            45.5,
            MetricUnit::Percent,
            MetricCategory::Cpu,
            DataSource::Api,
        );

        hub.broadcast_metric(update.clone());

        // Can't easily test receive in sync context, but we can check stats
        let stats = hub.stats();
        assert_eq!(stats.messages_sent, 1);
    }

    #[test]
    fn test_metric_update_builder() {
        let update = MetricUpdate::new(
            "fw-001",
            "cpu.dataplane",
            45.5,
            MetricUnit::Percent,
            MetricCategory::Cpu,
            DataSource::Api,
        )
        .with_trend(1, Some(0.5));

        assert_eq!(update.trend, 1);
        assert_eq!(update.rate_of_change, Some(0.5));
    }

    #[test]
    fn test_alert_message_builder() {
        let alert = AlertMessage::new(
            "fw-001",
            AlertSeverity::Critical,
            AlertCategory::Threshold,
            "CPU High",
            "CPU utilization exceeded threshold",
        )
        .with_metric("cpu.dataplane", 95.5, 90.0);

        assert_eq!(alert.severity, AlertSeverity::Critical);
        assert_eq!(alert.metric_value, Some(95.5));
    }

    #[test]
    fn test_prediction_message_builder() {
        let predicted = Utc::now() + chrono::Duration::minutes(10);
        let prediction = PredictionMessage::new(
            "fw-001",
            "session_exhaustion",
            PredictionSeverity::Warning,
            "Session Capacity",
            "Sessions approaching limit",
            0.85,
        )
        .with_prediction(predicted)
        .with_metric("sessions.current", 95000.0, 100000.0)
        .with_mitigation(vec!["Increase session limit".into(), "Clear idle sessions".into()]);

        assert_eq!(prediction.severity, PredictionSeverity::Warning);
        assert!(prediction.time_remaining_secs.unwrap() > 0);
        assert_eq!(prediction.mitigation_steps.len(), 2);
    }

    #[test]
    fn test_ws_message_serialization() {
        let message = WsMessage::Heartbeat(HeartbeatMessage {
            timestamp: Utc::now(),
            devices: vec![DeviceHeartbeat {
                device_id: "fw-001".into(),
                api_connected: true,
                ssh_connected: true,
                metrics_count: 42,
                alerts_count: 1,
                predictions_count: 2,
            }],
        });

        let json = serde_json::to_string(&message).unwrap();
        assert!(json.contains("heartbeat"));
        assert!(json.contains("fw-001"));
    }
}
