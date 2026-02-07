//! OVERWATCH Engine Orchestrator
//!
//! The core monitoring engine that coordinates all components:
//! - API and SSH channel management
//! - Data collection and multiplexing
//! - Prediction and anomaly detection
//! - Alert generation and escalation
//! - WebSocket broadcast to frontends

use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc};
use tokio::time::Instant;

use super::anomaly::AnomalyDetector;
use super::correlator::Correlator;
use super::predictor::PredictionEngine;
use super::scenarios::{ScenarioConfig, get_scenario};
use super::types::*;

// ═══════════════════════════════════════════════════════════════════════════════
// ENGINE CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════

/// OVERWATCH engine configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    /// Device identifier
    pub device_id: String,
    /// Device display name
    pub device_name: String,
    /// Enable API channel
    pub enable_api: bool,
    /// Enable SSH channel
    pub enable_ssh: bool,
    /// Initial scenario
    pub initial_scenario: ScenarioId,
    /// Enable prediction engine
    pub enable_predictions: bool,
    /// Enable anomaly detection
    pub enable_anomalies: bool,
    /// Enable correlation analysis
    pub enable_correlation: bool,
    /// Metric buffer size (per metric)
    pub metric_buffer_size: usize,
    /// Log buffer size
    pub log_buffer_size: usize,
    /// Alert history size
    pub alert_history_size: usize,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            device_id: String::new(),
            device_name: String::new(),
            enable_api: true,
            enable_ssh: true,
            initial_scenario: ScenarioId::Overview,
            enable_predictions: true,
            enable_anomalies: true,
            enable_correlation: true,
            metric_buffer_size: 1000,
            log_buffer_size: 5000,
            alert_history_size: 500,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ENGINE STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// Engine operational state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineState {
    /// Engine is initializing
    Initializing,
    /// Engine is running normally
    Running,
    /// Engine is paused (data collection stopped)
    Paused,
    /// Engine encountered an error
    Error,
    /// Engine is shutting down
    ShuttingDown,
    /// Engine has stopped
    Stopped,
}

/// Engine health status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineHealth {
    pub state: EngineState,
    pub uptime_secs: u64,
    pub api_connected: bool,
    pub api_last_poll: Option<DateTime<Utc>>,
    pub api_error_count: u32,
    pub ssh_connected: bool,
    pub ssh_last_command: Option<DateTime<Utc>>,
    pub ssh_error_count: u32,
    pub metrics_collected: u64,
    pub alerts_generated: u64,
    pub predictions_active: u32,
    pub active_scenario: ScenarioId,
}

// ═══════════════════════════════════════════════════════════════════════════════
// ENGINE EVENTS
// ═══════════════════════════════════════════════════════════════════════════════

/// Events broadcast by the engine
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
#[serde(rename_all = "snake_case")]
pub enum EngineEvent {
    /// New metric data point
    Metric(MetricPoint),
    /// Alert generated
    Alert(Alert),
    /// Prediction updated
    Prediction(PredictedOutcome),
    /// Log entry received
    Log(LogEntry),
    /// Console output from SSH
    Console(ConsoleOutput),
    /// Health status update
    Health(EngineHealth),
    /// Scenario changed
    ScenarioChanged(ScenarioId),
    /// Full snapshot (periodic)
    Snapshot(TelemetrySnapshot),
    /// Engine state changed
    StateChanged(EngineState),
    /// Error occurred
    Error { message: String, recoverable: bool },
}

// ═══════════════════════════════════════════════════════════════════════════════
// OVERWATCH ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// The OVERWATCH monitoring engine
pub struct OverwatchEngine {
    /// Configuration
    config: EngineConfig,
    /// Current state
    state: RwLock<EngineState>,
    /// Start time
    started_at: Instant,
    /// Active scenario
    active_scenario: RwLock<ScenarioId>,
    /// Scenario configuration
    scenario_config: RwLock<Option<ScenarioConfig>>,

    // Intelligence components
    /// Anomaly detector
    anomaly_detector: Arc<AnomalyDetector>,
    /// Prediction engine
    prediction_engine: Arc<PredictionEngine>,
    /// Correlator
    correlator: Arc<Correlator>,

    // Data stores
    /// Current metrics snapshot
    current_metrics: RwLock<ResourceMetrics>,
    /// System info cache
    system_info: RwLock<Option<SystemInfo>>,
    /// HA state cache
    ha_state: RwLock<Option<HaState>>,
    /// Session info cache
    session_info: RwLock<Option<SessionInfo>>,
    /// Interface stats cache
    interfaces: RwLock<Vec<InterfaceStats>>,
    /// Active alerts
    alerts: RwLock<Vec<Alert>>,
    /// Recent logs
    logs: RwLock<Vec<LogEntry>>,

    // Counters
    metrics_collected: RwLock<u64>,
    alerts_generated: RwLock<u64>,
    api_error_count: RwLock<u32>,
    ssh_error_count: RwLock<u32>,

    // Channel timestamps
    api_last_poll: RwLock<Option<DateTime<Utc>>>,
    ssh_last_command: RwLock<Option<DateTime<Utc>>>,

    // Connection state
    api_connected: RwLock<bool>,
    ssh_connected: RwLock<bool>,

    // Broadcast channel for events
    event_tx: broadcast::Sender<EngineEvent>,

    // Shutdown signal
    shutdown_tx: Option<mpsc::Sender<()>>,
}

impl OverwatchEngine {
    /// Create a new OVERWATCH engine
    pub fn new(config: EngineConfig) -> Self {
        let (event_tx, _) = broadcast::channel(1000);

        let scenario_config = get_scenario(config.initial_scenario);

        Self {
            state: RwLock::new(EngineState::Initializing),
            started_at: Instant::now(),
            active_scenario: RwLock::new(config.initial_scenario),
            scenario_config: RwLock::new(scenario_config),

            anomaly_detector: Arc::new(AnomalyDetector::default()),
            prediction_engine: Arc::new(PredictionEngine::new()),
            correlator: Arc::new(Correlator::new()),

            current_metrics: RwLock::new(ResourceMetrics::default()),
            system_info: RwLock::new(None),
            ha_state: RwLock::new(None),
            session_info: RwLock::new(None),
            interfaces: RwLock::new(Vec::new()),
            alerts: RwLock::new(Vec::new()),
            logs: RwLock::new(Vec::new()),

            metrics_collected: RwLock::new(0),
            alerts_generated: RwLock::new(0),
            api_error_count: RwLock::new(0),
            ssh_error_count: RwLock::new(0),

            api_last_poll: RwLock::new(None),
            ssh_last_command: RwLock::new(None),

            api_connected: RwLock::new(false),
            ssh_connected: RwLock::new(false),

            event_tx,
            shutdown_tx: None,

            config,
        }
    }

    /// Get event subscriber
    pub fn subscribe(&self) -> broadcast::Receiver<EngineEvent> {
        self.event_tx.subscribe()
    }

    /// Broadcast an event
    fn broadcast(&self, event: EngineEvent) {
        let _ = self.event_tx.send(event);
    }

    /// Get current engine state
    pub fn state(&self) -> EngineState {
        *self.state.read()
    }

    /// Set engine state
    fn set_state(&self, new_state: EngineState) {
        *self.state.write() = new_state;
        self.broadcast(EngineEvent::StateChanged(new_state));
    }

    /// Get engine health
    pub fn health(&self) -> EngineHealth {
        EngineHealth {
            state: *self.state.read(),
            uptime_secs: self.started_at.elapsed().as_secs(),
            api_connected: *self.api_connected.read(),
            api_last_poll: *self.api_last_poll.read(),
            api_error_count: *self.api_error_count.read(),
            ssh_connected: *self.ssh_connected.read(),
            ssh_last_command: *self.ssh_last_command.read(),
            ssh_error_count: *self.ssh_error_count.read(),
            metrics_collected: *self.metrics_collected.read(),
            alerts_generated: *self.alerts_generated.read(),
            predictions_active: self.prediction_engine.get_active_predictions().len() as u32,
            active_scenario: *self.active_scenario.read(),
        }
    }

    /// Change active scenario
    pub fn set_scenario(&self, scenario_id: ScenarioId) {
        *self.active_scenario.write() = scenario_id;
        *self.scenario_config.write() = get_scenario(scenario_id);
        self.broadcast(EngineEvent::ScenarioChanged(scenario_id));
    }

    /// Get current scenario
    pub fn current_scenario(&self) -> ScenarioId {
        *self.active_scenario.read()
    }

    /// Get scenario configuration
    pub fn scenario_config(&self) -> Option<ScenarioConfig> {
        self.scenario_config.read().clone()
    }

    /// Pause monitoring
    pub fn pause(&self) {
        if *self.state.read() == EngineState::Running {
            self.set_state(EngineState::Paused);
        }
    }

    /// Resume monitoring
    pub fn resume(&self) {
        if *self.state.read() == EngineState::Paused {
            self.set_state(EngineState::Running);
        }
    }

    /// Process incoming metric data
    pub fn process_metric(&self, point: MetricPoint) {
        // Update counter
        {
            let mut count = self.metrics_collected.write();
            *count += 1;
        }

        // Update prediction engine
        if self.config.enable_predictions {
            self.prediction_engine.update_from_point(&point);
        }

        // Update correlator
        if self.config.enable_correlation {
            self.correlator.update_from_point(&point);
        }

        // Run anomaly detection
        if self.config.enable_anomalies {
            let anomalies = self.anomaly_detector.analyze(&point);
            for anomaly in anomalies {
                let alert = anomaly.to_alert();
                self.add_alert(alert);
            }
        }

        // Update current metrics based on category
        self.update_current_metrics(&point);

        // Broadcast metric event
        self.broadcast(EngineEvent::Metric(point));
    }

    /// Update current metrics from a metric point
    fn update_current_metrics(&self, point: &MetricPoint) {
        let mut metrics = self.current_metrics.write();
        metrics.timestamp = point.timestamp;

        match point.key.as_str() {
            "cpu.management" => metrics.cpu_management = point.value,
            "cpu.dataplane" => metrics.cpu_dataplane = point.value,
            "memory.management" => metrics.memory_management = point.value,
            "memory.dataplane" => metrics.memory_dataplane = point.value,
            "packet_buffer.usage" => metrics.packet_buffer_usage = point.value,
            "sessions.utilization" => metrics.session_utilization = point.value,
            "sessions.active" => metrics.active_sessions = point.value as u64,
            "sessions.max" => metrics.max_sessions = point.value as u64,
            "throughput.in" => metrics.throughput_in = point.value as u64,
            "throughput.out" => metrics.throughput_out = point.value as u64,
            _ => {}
        }
    }

    /// Add an alert
    pub fn add_alert(&self, alert: Alert) {
        // Increment counter
        {
            let mut count = self.alerts_generated.write();
            *count += 1;
        }

        // Add to alerts list
        {
            let mut alerts = self.alerts.write();
            alerts.push(alert.clone());

            // Trim to max size
            while alerts.len() > self.config.alert_history_size {
                alerts.remove(0);
            }
        }

        // Broadcast alert event
        self.broadcast(EngineEvent::Alert(alert));
    }

    /// Add a log entry
    pub fn add_log(&self, entry: LogEntry) {
        {
            let mut logs = self.logs.write();
            logs.push(entry.clone());

            // Trim to max size
            while logs.len() > self.config.log_buffer_size {
                logs.remove(0);
            }
        }

        // Broadcast log event
        self.broadcast(EngineEvent::Log(entry));
    }

    /// Add console output
    pub fn add_console_output(&self, output: ConsoleOutput) {
        // Update SSH timestamp
        *self.ssh_last_command.write() = Some(output.timestamp);

        // Broadcast console event
        self.broadcast(EngineEvent::Console(output));
    }

    /// Update system info
    pub fn update_system_info(&self, info: SystemInfo) {
        *self.system_info.write() = Some(info);
    }

    /// Update HA state
    pub fn update_ha_state(&self, state: HaState) {
        // Check for HA drift
        if self.config.enable_anomalies {
            if let Some(anomaly) = self.anomaly_detector.check_ha_drift(&state, None) {
                let alert = anomaly.to_alert();
                self.add_alert(alert);
            }
        }

        *self.ha_state.write() = Some(state);
    }

    /// Update session info
    pub fn update_session_info(&self, info: SessionInfo) {
        *self.session_info.write() = Some(info);
    }

    /// Update interfaces
    pub fn update_interfaces(&self, interfaces: Vec<InterfaceStats>) {
        *self.interfaces.write() = interfaces;
    }

    /// Mark API connected
    pub fn set_api_connected(&self, connected: bool) {
        *self.api_connected.write() = connected;
        if connected {
            *self.api_last_poll.write() = Some(Utc::now());
        }
    }

    /// Mark SSH connected
    pub fn set_ssh_connected(&self, connected: bool) {
        *self.ssh_connected.write() = connected;
    }

    /// Increment API error count
    pub fn record_api_error(&self) {
        let mut count = self.api_error_count.write();
        *count += 1;
    }

    /// Increment SSH error count
    pub fn record_ssh_error(&self) {
        let mut count = self.ssh_error_count.write();
        *count += 1;
    }

    /// Run prediction evaluation
    pub fn evaluate_predictions(&self) -> Vec<PredictedOutcome> {
        if !self.config.enable_predictions {
            return Vec::new();
        }

        let predictions = self.prediction_engine.evaluate();

        // Broadcast predictions
        for prediction in &predictions {
            self.broadcast(EngineEvent::Prediction(prediction.clone()));
        }

        predictions
    }

    /// Run correlation evaluation
    pub fn evaluate_correlations(&self) -> Vec<super::correlator::CorrelationMatch> {
        if !self.config.enable_correlation {
            return Vec::new();
        }

        let matches = self.correlator.evaluate();

        // Convert matches to alerts
        for m in &matches {
            let alert = m.to_alert();
            self.add_alert(alert);
        }

        matches
    }

    /// Get current telemetry snapshot
    pub fn get_snapshot(&self) -> TelemetrySnapshot {
        TelemetrySnapshot {
            system_info: self.system_info.read().clone(),
            resources: self.current_metrics.read().clone(),
            ha_state: self.ha_state.read().clone(),
            session_info: self.session_info.read().clone(),
            pbp_state: None, // TODO: Add PBP state tracking
            interfaces: self.interfaces.read().clone(),
            top_counters: Vec::new(), // TODO: Add counter tracking
            alerts: self.alerts.read().clone(),
            timestamp: Utc::now(),
        }
    }

    /// Broadcast full snapshot
    pub fn broadcast_snapshot(&self) {
        let snapshot = self.get_snapshot();
        self.broadcast(EngineEvent::Snapshot(snapshot));
    }

    /// Broadcast health status
    pub fn broadcast_health(&self) {
        let health = self.health();
        self.broadcast(EngineEvent::Health(health));
    }

    /// Acknowledge an alert
    pub fn acknowledge_alert(&self, alert_id: &str) {
        let mut alerts = self.alerts.write();
        if let Some(alert) = alerts.iter_mut().find(|a| a.id == alert_id) {
            alert.acknowledged = true;
        }
    }

    /// Clear acknowledged alerts
    pub fn clear_acknowledged_alerts(&self) {
        let mut alerts = self.alerts.write();
        alerts.retain(|a| !a.acknowledged);
    }

    /// Get alerts by severity
    pub fn get_alerts_by_severity(&self, min_severity: AlertSeverity) -> Vec<Alert> {
        self.alerts.read()
            .iter()
            .filter(|a| a.severity >= min_severity)
            .cloned()
            .collect()
    }

    /// Get unacknowledged alerts
    pub fn get_unacknowledged_alerts(&self) -> Vec<Alert> {
        self.alerts.read()
            .iter()
            .filter(|a| !a.acknowledged)
            .cloned()
            .collect()
    }

    /// Get recent logs
    pub fn get_recent_logs(&self, count: usize) -> Vec<LogEntry> {
        let logs = self.logs.read();
        logs.iter().rev().take(count).cloned().collect()
    }

    /// Clear all state (for reset)
    pub fn clear(&self) {
        self.anomaly_detector.clear();
        self.prediction_engine.clear();
        self.correlator.clear();

        *self.current_metrics.write() = ResourceMetrics::default();
        *self.system_info.write() = None;
        *self.ha_state.write() = None;
        *self.session_info.write() = None;
        self.interfaces.write().clear();
        self.alerts.write().clear();
        self.logs.write().clear();

        *self.metrics_collected.write() = 0;
        *self.alerts_generated.write() = 0;
        *self.api_error_count.write() = 0;
        *self.ssh_error_count.write() = 0;
    }

    /// Start the engine (call this to begin monitoring)
    pub fn start(&self) {
        self.set_state(EngineState::Running);
    }

    /// Stop the engine
    pub fn stop(&self) {
        self.set_state(EngineState::ShuttingDown);
        // Signal shutdown to any background tasks
        if let Some(tx) = &self.shutdown_tx {
            let _ = tx.try_send(());
        }
        self.set_state(EngineState::Stopped);
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ENGINE MANAGER
// ═══════════════════════════════════════════════════════════════════════════════

/// Manages multiple OVERWATCH engines (one per monitored device)
pub struct EngineManager {
    engines: RwLock<HashMap<String, Arc<OverwatchEngine>>>,
}

impl Default for EngineManager {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineManager {
    pub fn new() -> Self {
        Self {
            engines: RwLock::new(HashMap::new()),
        }
    }

    /// Create and register a new engine
    pub fn create_engine(&self, config: EngineConfig) -> Arc<OverwatchEngine> {
        let device_id = config.device_id.clone();
        let engine = Arc::new(OverwatchEngine::new(config));
        self.engines.write().insert(device_id, engine.clone());
        engine
    }

    /// Get an engine by device ID
    pub fn get_engine(&self, device_id: &str) -> Option<Arc<OverwatchEngine>> {
        self.engines.read().get(device_id).cloned()
    }

    /// Remove an engine
    pub fn remove_engine(&self, device_id: &str) -> Option<Arc<OverwatchEngine>> {
        let engine = self.engines.write().remove(device_id);
        if let Some(ref e) = engine {
            e.stop();
        }
        engine
    }

    /// List all device IDs
    pub fn device_ids(&self) -> Vec<String> {
        self.engines.read().keys().cloned().collect()
    }

    /// Get all engines
    pub fn all_engines(&self) -> Vec<Arc<OverwatchEngine>> {
        self.engines.read().values().cloned().collect()
    }

    /// Stop all engines
    pub fn stop_all(&self) {
        for engine in self.engines.read().values() {
            engine.stop();
        }
    }
}

// Global engine manager instance
use once_cell::sync::Lazy;
pub static ENGINE_MANAGER: Lazy<EngineManager> = Lazy::new(EngineManager::new);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let config = EngineConfig {
            device_id: "test-device".into(),
            device_name: "Test Firewall".into(),
            ..Default::default()
        };

        let engine = OverwatchEngine::new(config);
        assert_eq!(engine.state(), EngineState::Initializing);
    }

    #[test]
    fn test_engine_state_transitions() {
        let config = EngineConfig::default();
        let engine = OverwatchEngine::new(config);

        engine.start();
        assert_eq!(engine.state(), EngineState::Running);

        engine.pause();
        assert_eq!(engine.state(), EngineState::Paused);

        engine.resume();
        assert_eq!(engine.state(), EngineState::Running);

        engine.stop();
        assert_eq!(engine.state(), EngineState::Stopped);
    }

    #[test]
    fn test_engine_manager() {
        let manager = EngineManager::new();

        let config = EngineConfig {
            device_id: "fw-001".into(),
            ..Default::default()
        };

        let _engine = manager.create_engine(config);
        assert!(manager.get_engine("fw-001").is_some());
        assert!(manager.get_engine("fw-002").is_none());

        manager.remove_engine("fw-001");
        assert!(manager.get_engine("fw-001").is_none());
    }
}
