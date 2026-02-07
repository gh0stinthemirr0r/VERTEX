//! Log Loop Engine
//!
//! Manages continuous command execution with configurable intervals,
//! delta tracking, and drift detection.

use crate::eklipse::omnnis::types::*;
use crate::eklipse::omnnis::parsers::{ParsedMetrics, ParserType, parse_api_response};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio::time::Duration;

/// Log loop configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogLoopConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub source: DataSource,
    pub interval_ms: u64,
    pub parser_type: ParserType,
    pub track_deltas: bool,
    pub alert_on_change: bool,
    pub enabled: bool,
}

/// Log loop state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLoopState {
    Stopped,
    Running {
        iteration: u64,
        started_at: DateTime<Utc>,
    },
    Paused {
        iteration: u64,
        paused_at: DateTime<Utc>,
    },
    Error {
        iteration: u64,
        error: String,
    },
}

/// Log loop execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogLoopResult {
    pub loop_id: String,
    pub iteration: u64,
    pub timestamp: DateTime<Utc>,
    pub duration_ms: u64,
    pub metrics: ParsedMetrics,
    pub deltas: Vec<DeltaResult>,
    pub drift_detected: bool,
}

/// Active log loop handle
pub struct LogLoop {
    pub config: LogLoopConfig,
    pub state: Arc<RwLock<LogLoopState>>,
    pub last_result: Arc<RwLock<Option<LogLoopResult>>>,
    pub previous_values: Arc<RwLock<HashMap<String, f64>>>,
}

impl LogLoop {
    pub fn new(config: LogLoopConfig) -> Self {
        Self {
            config,
            state: Arc::new(RwLock::new(LogLoopState::Stopped)),
            last_result: Arc::new(RwLock::new(None)),
            previous_values: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn state(&self) -> LogLoopState {
        self.state.read().await.clone()
    }

    pub async fn last_result(&self) -> Option<LogLoopResult> {
        self.last_result.read().await.clone()
    }
}

/// Log Loop Engine manages multiple loops
pub struct LogLoopEngine {
    loops: Arc<RwLock<HashMap<String, Arc<LogLoop>>>>,
    result_tx: broadcast::Sender<LogLoopResult>,
    active: Arc<RwLock<bool>>,
}

impl LogLoopEngine {
    pub fn new() -> Self {
        let (result_tx, _) = broadcast::channel(256);

        Self {
            loops: Arc::new(RwLock::new(HashMap::new())),
            result_tx,
            active: Arc::new(RwLock::new(false)),
        }
    }

    /// Subscribe to loop results
    pub fn subscribe(&self) -> broadcast::Receiver<LogLoopResult> {
        self.result_tx.subscribe()
    }

    /// Add a new loop
    pub async fn add_loop(&self, config: LogLoopConfig) {
        let log_loop = Arc::new(LogLoop::new(config.clone()));
        self.loops.write().await.insert(config.id.clone(), log_loop);
    }

    /// Remove a loop
    pub async fn remove_loop(&self, id: &str) -> bool {
        self.loops.write().await.remove(id).is_some()
    }

    /// Start a specific loop
    pub async fn start_loop(&self, id: &str) -> Result<(), String> {
        let loops = self.loops.read().await;
        let log_loop = loops.get(id).ok_or_else(|| format!("Loop not found: {}", id))?;

        *log_loop.state.write().await = LogLoopState::Running {
            iteration: 0,
            started_at: Utc::now(),
        };

        // Spawn the loop task
        let loop_clone = log_loop.clone();
        let tx = self.result_tx.clone();
        let active = self.active.clone();

        tokio::spawn(async move {
            Self::run_loop(loop_clone, tx, active).await;
        });

        Ok(())
    }

    /// Stop a specific loop
    pub async fn stop_loop(&self, id: &str) -> Result<(), String> {
        let loops = self.loops.read().await;
        let log_loop = loops.get(id).ok_or_else(|| format!("Loop not found: {}", id))?;

        *log_loop.state.write().await = LogLoopState::Stopped;
        Ok(())
    }

    /// Pause a specific loop
    pub async fn pause_loop(&self, id: &str) -> Result<(), String> {
        let loops = self.loops.read().await;
        let log_loop = loops.get(id).ok_or_else(|| format!("Loop not found: {}", id))?;

        let current_state = log_loop.state.read().await.clone();
        if let LogLoopState::Running { iteration, .. } = current_state {
            *log_loop.state.write().await = LogLoopState::Paused {
                iteration,
                paused_at: Utc::now(),
            };
        }

        Ok(())
    }

    /// Resume a paused loop
    pub async fn resume_loop(&self, id: &str) -> Result<(), String> {
        let loops = self.loops.read().await;
        let log_loop = loops.get(id).ok_or_else(|| format!("Loop not found: {}", id))?;

        let current_state = log_loop.state.read().await.clone();
        if let LogLoopState::Paused { iteration, .. } = current_state {
            *log_loop.state.write().await = LogLoopState::Running {
                iteration,
                started_at: Utc::now(),
            };
        }

        Ok(())
    }

    /// Start all enabled loops
    pub async fn start_all(&self) {
        *self.active.write().await = true;

        let loops = self.loops.read().await;
        for (_id, log_loop) in loops.iter() {
            if log_loop.config.enabled {
                *log_loop.state.write().await = LogLoopState::Running {
                    iteration: 0,
                    started_at: Utc::now(),
                };

                let loop_clone = log_loop.clone();
                let tx = self.result_tx.clone();
                let active = self.active.clone();

                tokio::spawn(async move {
                    Self::run_loop(loop_clone, tx, active).await;
                });
            }
        }
    }

    /// Stop all loops
    pub async fn stop_all(&self) {
        *self.active.write().await = false;

        let loops = self.loops.read().await;
        for log_loop in loops.values() {
            *log_loop.state.write().await = LogLoopState::Stopped;
        }
    }

    /// List all loops
    pub async fn list_loops(&self) -> Vec<(String, LogLoopConfig, LogLoopState)> {
        let loops = self.loops.read().await;
        let mut result = Vec::new();

        for (id, log_loop) in loops.iter() {
            let state = log_loop.state.read().await.clone();
            result.push((id.clone(), log_loop.config.clone(), state));
        }

        result
    }

    /// Internal loop execution
    async fn run_loop(
        log_loop: Arc<LogLoop>,
        tx: broadcast::Sender<LogLoopResult>,
        active: Arc<RwLock<bool>>,
    ) {
        let mut interval = tokio::time::interval(Duration::from_millis(log_loop.config.interval_ms));
        let mut iteration: u64 = 0;

        loop {
            interval.tick().await;

            // Check if we should stop
            if !*active.read().await {
                break;
            }

            // Check loop state
            let state = log_loop.state.read().await.clone();
            match state {
                LogLoopState::Stopped => break,
                LogLoopState::Paused { .. } => continue,
                LogLoopState::Error { .. } => break,
                LogLoopState::Running { .. } => {}
            }

            iteration += 1;
            let start_time = std::time::Instant::now();

            // Execute the command (placeholder - would integrate with actual API/SSH)
            // For now, we'll simulate with empty response
            let xml_response = ""; // Would come from actual command execution

            // Parse the response
            let metrics = parse_api_response(&log_loop.config.parser_type, xml_response);

            // Calculate deltas if enabled
            let mut deltas = Vec::new();
            if log_loop.config.track_deltas {
                let mut prev_values = log_loop.previous_values.write().await;

                for metric in &metrics.metrics {
                    if let MetricValue::Number(current_value) = &metric.value {
                        let metric_name = &metric.name;

                        if let Some(&previous_value) = prev_values.get(metric_name) {
                            let delta = current_value - previous_value;
                            let delta_percent = if previous_value != 0.0 {
                                (delta / previous_value) * 100.0
                            } else {
                                0.0
                            };

                            let direction = if delta > 0.0 {
                                DeltaDirection::Increased
                            } else if delta < 0.0 {
                                DeltaDirection::Decreased
                            } else {
                                DeltaDirection::Unchanged
                            };

                            deltas.push(DeltaResult {
                                metric_name: metric_name.clone(),
                                previous_value,
                                current_value: *current_value,
                                delta,
                                delta_percent,
                                direction,
                                is_drift: delta_percent.abs() > 10.0,
                                timestamp: Utc::now(),
                            });
                        }

                        prev_values.insert(metric_name.clone(), *current_value);
                    }
                }
            }

            let drift_detected = deltas.iter().any(|d| d.is_drift);

            let duration_ms = start_time.elapsed().as_millis() as u64;

            let result = LogLoopResult {
                loop_id: log_loop.config.id.clone(),
                iteration,
                timestamp: Utc::now(),
                duration_ms,
                metrics,
                deltas,
                drift_detected,
            };

            // Store result
            *log_loop.last_result.write().await = Some(result.clone());

            // Update state
            *log_loop.state.write().await = LogLoopState::Running {
                iteration,
                started_at: Utc::now(),
            };

            // Broadcast result
            let _ = tx.send(result);
        }
    }
}

impl Default for LogLoopEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Get default log loop configurations
pub fn get_default_log_loops() -> Vec<LogLoopConfig> {
    vec![
        LogLoopConfig {
            id: "system_resources".into(),
            name: "System Resources".into(),
            command: "show system resources".into(),
            source: DataSource::Ssh,
            interval_ms: 15000,
            parser_type: ParserType::SystemResources,
            track_deltas: true,
            alert_on_change: false,
            enabled: true,
        },
        LogLoopConfig {
            id: "session_info".into(),
            name: "Session Info".into(),
            command: "show session info".into(),
            source: DataSource::Ssh,
            interval_ms: 10000,
            parser_type: ParserType::SessionInfo,
            track_deltas: true,
            alert_on_change: true,
            enabled: true,
        },
        LogLoopConfig {
            id: "global_counters".into(),
            name: "Global Counters (Delta)".into(),
            command: "show counter global filter delta yes".into(),
            source: DataSource::Ssh,
            interval_ms: 15000,
            parser_type: ParserType::GlobalCounters,
            track_deltas: true,
            alert_on_change: true,
            enabled: true,
        },
        LogLoopConfig {
            id: "ha_state".into(),
            name: "HA State".into(),
            command: "show high-availability state".into(),
            source: DataSource::Api,
            interval_ms: 30000,
            parser_type: ParserType::HaState,
            track_deltas: false,
            alert_on_change: true,
            enabled: true,
        },
    ]
}
