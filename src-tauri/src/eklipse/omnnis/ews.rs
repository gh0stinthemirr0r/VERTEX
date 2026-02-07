//! Early Warning System (EWS)
//!
//! Predictive alerting that warns operators BEFORE thresholds are breached.
//! Supports trajectory warnings, baseline deviation, correlation detection,
//! rate-of-change analysis, flap detection, and silent warnings.

use chrono::{DateTime, Utc, Duration as ChronoDuration};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Warning types supported by EWS
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarningType {
    /// Metric trending toward threshold
    Trajectory,
    /// Anomaly score > 2.0 sustained
    BaselineDeviation,
    /// Multiple correlated anomalies
    Correlation,
    /// Metric accelerating (2nd derivative positive)
    RateOfChange,
    /// Metric oscillating between states
    Flap,
    /// Expected metric stopped reporting
    Silent,
}

impl WarningType {
    pub fn as_str(&self) -> &'static str {
        match self {
            WarningType::Trajectory => "trajectory",
            WarningType::BaselineDeviation => "baseline_deviation",
            WarningType::Correlation => "correlation",
            WarningType::RateOfChange => "rate_of_change",
            WarningType::Flap => "flap",
            WarningType::Silent => "silent",
        }
    }
}

/// Escalation level (0-5)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EscalationLevel {
    /// Anomaly detected, score < 2.0, watching
    Monitoring = 0,
    /// Score 2.0-3.0, banner displayed, no notification
    Advisory = 1,
    /// Score > 3.0 OR trajectory warning, toast + badge
    Warning = 2,
    /// Sustained > 3.0 for 5+ min OR correlation pattern
    Alert = 3,
    /// Multiple Level 3 conditions OR known-bad pattern
    Critical = 4,
    /// HA failover detected OR complete loss of connectivity
    Emergency = 5,
}

impl EscalationLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            EscalationLevel::Monitoring => "monitoring",
            EscalationLevel::Advisory => "advisory",
            EscalationLevel::Warning => "warning",
            EscalationLevel::Alert => "alert",
            EscalationLevel::Critical => "critical",
            EscalationLevel::Emergency => "emergency",
        }
    }

    pub fn from_anomaly_score(score: f64, sustained_minutes: u32) -> Self {
        if score >= 3.0 && sustained_minutes >= 5 {
            EscalationLevel::Alert
        } else if score >= 3.0 {
            EscalationLevel::Warning
        } else if score >= 2.0 {
            EscalationLevel::Advisory
        } else {
            EscalationLevel::Monitoring
        }
    }
}

/// EWS Warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EwsWarning {
    pub id: String,
    pub warning_type: WarningType,
    pub device_id: String,
    pub metric_key: String,
    pub message: String,
    pub current_value: f64,
    pub baseline_value: Option<f64>,
    pub anomaly_score: Option<f64>,
    pub projected_breach_time: Option<DateTime<Utc>>,
    pub threshold: Option<f64>,
    pub escalation_level: EscalationLevel,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub resolved: bool,
    pub resolved_at: Option<DateTime<Utc>>,
    pub correlated_metrics: Vec<String>,
    pub recommended_actions: Vec<String>,
    pub diagnostic_commands: Vec<String>,
}

impl EwsWarning {
    pub fn new(
        warning_type: WarningType,
        device_id: &str,
        metric_key: &str,
        message: &str,
        current_value: f64,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            warning_type,
            device_id: device_id.to_string(),
            metric_key: metric_key.to_string(),
            message: message.to_string(),
            current_value,
            baseline_value: None,
            anomaly_score: None,
            projected_breach_time: None,
            threshold: None,
            escalation_level: EscalationLevel::Monitoring,
            first_seen: now,
            last_seen: now,
            acknowledged: false,
            acknowledged_by: None,
            acknowledged_at: None,
            resolved: false,
            resolved_at: None,
            correlated_metrics: Vec::new(),
            recommended_actions: Vec::new(),
            diagnostic_commands: Vec::new(),
        }
    }

    pub fn with_baseline(mut self, baseline: f64, score: f64) -> Self {
        self.baseline_value = Some(baseline);
        self.anomaly_score = Some(score);
        self
    }

    pub fn with_threshold(mut self, threshold: f64, breach_time: Option<DateTime<Utc>>) -> Self {
        self.threshold = Some(threshold);
        self.projected_breach_time = breach_time;
        self
    }

    pub fn with_escalation(mut self, level: EscalationLevel) -> Self {
        self.escalation_level = level;
        self
    }

    pub fn with_actions(mut self, actions: Vec<String>, commands: Vec<String>) -> Self {
        self.recommended_actions = actions;
        self.diagnostic_commands = commands;
        self
    }

    pub fn acknowledge(&mut self, by: &str) {
        self.acknowledged = true;
        self.acknowledged_by = Some(by.to_string());
        self.acknowledged_at = Some(Utc::now());
    }

    pub fn resolve(&mut self) {
        self.resolved = true;
        self.resolved_at = Some(Utc::now());
    }
}

/// Metric state for tracking
#[derive(Debug, Clone)]
struct MetricState {
    device_id: String,
    metric_key: String,
    values: VecDeque<(DateTime<Utc>, f64)>,
    anomaly_scores: VecDeque<(DateTime<Utc>, f64)>,
    last_report: DateTime<Utc>,
    state_changes: VecDeque<(DateTime<Utc>, String)>,
}

impl MetricState {
    fn new(device_id: &str, metric_key: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            metric_key: metric_key.to_string(),
            values: VecDeque::with_capacity(100),
            anomaly_scores: VecDeque::with_capacity(100),
            last_report: Utc::now(),
            state_changes: VecDeque::with_capacity(20),
        }
    }

    fn add_value(&mut self, timestamp: DateTime<Utc>, value: f64) {
        self.values.push_back((timestamp, value));
        if self.values.len() > 100 {
            self.values.pop_front();
        }
        self.last_report = timestamp;
    }

    fn add_anomaly_score(&mut self, timestamp: DateTime<Utc>, score: f64) {
        self.anomaly_scores.push_back((timestamp, score));
        if self.anomaly_scores.len() > 100 {
            self.anomaly_scores.pop_front();
        }
    }

    fn add_state_change(&mut self, timestamp: DateTime<Utc>, state: &str) {
        self.state_changes.push_back((timestamp, state.to_string()));
        if self.state_changes.len() > 20 {
            self.state_changes.pop_front();
        }
    }

    /// Calculate rate of change (first derivative)
    fn rate_of_change(&self) -> Option<f64> {
        if self.values.len() < 2 {
            return None;
        }

        let recent: Vec<_> = self.values.iter().rev().take(5).collect();
        if recent.len() < 2 {
            return None;
        }

        let (t1, v1) = recent[0];
        let (t2, v2) = recent[recent.len() - 1];
        let dt = (t1.timestamp() - t2.timestamp()) as f64;
        if dt == 0.0 {
            return None;
        }

        Some((v1 - v2) / dt)
    }

    /// Calculate acceleration (second derivative)
    fn acceleration(&self) -> Option<f64> {
        if self.values.len() < 3 {
            return None;
        }

        let recent: Vec<_> = self.values.iter().rev().take(10).collect();
        if recent.len() < 3 {
            return None;
        }

        // Calculate two rates
        let mid = recent.len() / 2;
        let rate1 = {
            let (t1, v1) = recent[0];
            let (t2, v2) = recent[mid];
            let dt = (t1.timestamp() - t2.timestamp()) as f64;
            if dt == 0.0 { return None; }
            (v1 - v2) / dt
        };

        let rate2 = {
            let (t1, v1) = recent[mid];
            let (t2, v2) = recent.last()?;
            let dt = (t1.timestamp() - t2.timestamp()) as f64;
            if dt == 0.0 { return None; }
            (v1 - v2) / dt
        };

        let (t1, _) = recent[0];
        let (t2, _) = recent.last()?;
        let dt = (t1.timestamp() - t2.timestamp()) as f64;
        if dt == 0.0 {
            return None;
        }

        Some((rate1 - rate2) / dt)
    }

    /// Check for flapping (oscillation)
    fn flap_count(&self, window_minutes: i64) -> u32 {
        let cutoff = Utc::now() - ChronoDuration::minutes(window_minutes);
        self.state_changes
            .iter()
            .filter(|(t, _)| *t >= cutoff)
            .count() as u32
    }

    /// Get sustained anomaly duration in minutes
    fn sustained_anomaly_minutes(&self, threshold: f64) -> u32 {
        let mut sustained_start: Option<DateTime<Utc>> = None;

        for (timestamp, score) in self.anomaly_scores.iter().rev() {
            if *score >= threshold {
                sustained_start = Some(*timestamp);
            } else {
                break;
            }
        }

        match sustained_start {
            Some(start) => {
                let duration = Utc::now() - start;
                duration.num_minutes() as u32
            }
            None => 0,
        }
    }
}

/// Early Warning System Engine
pub struct EwsEngine {
    /// Active warnings
    warnings: Arc<RwLock<HashMap<String, EwsWarning>>>,
    /// Metric state tracking
    metric_states: Arc<RwLock<HashMap<String, MetricState>>>,
    /// Configuration
    config: EwsConfig,
}

/// EWS Configuration
#[derive(Debug, Clone)]
pub struct EwsConfig {
    /// Anomaly score threshold for advisory
    pub advisory_threshold: f64,
    /// Anomaly score threshold for warning
    pub warning_threshold: f64,
    /// Minutes to sustain for escalation to alert
    pub sustained_minutes_for_alert: u32,
    /// Flap count threshold
    pub flap_threshold: u32,
    /// Flap detection window in minutes
    pub flap_window_minutes: i64,
    /// Silent warning threshold in seconds
    pub silent_threshold_seconds: i64,
    /// Rate of change threshold for warning
    pub rate_of_change_threshold: f64,
}

impl Default for EwsConfig {
    fn default() -> Self {
        Self {
            advisory_threshold: 2.0,
            warning_threshold: 3.0,
            sustained_minutes_for_alert: 5,
            flap_threshold: 4,
            flap_window_minutes: 10,
            silent_threshold_seconds: 60,
            rate_of_change_threshold: 0.1,
        }
    }
}

impl EwsEngine {
    pub fn new() -> Self {
        Self::with_config(EwsConfig::default())
    }

    pub fn with_config(config: EwsConfig) -> Self {
        Self {
            warnings: Arc::new(RwLock::new(HashMap::new())),
            metric_states: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Report a metric observation
    pub async fn report_metric(
        &self,
        device_id: &str,
        metric_key: &str,
        value: f64,
        anomaly_score: Option<f64>,
        baseline: Option<f64>,
        threshold: Option<f64>,
    ) {
        let key = format!("{}:{}", device_id, metric_key);
        let now = Utc::now();

        // Update metric state
        {
            let mut states = self.metric_states.write().await;
            let state = states.entry(key.clone()).or_insert_with(|| {
                MetricState::new(device_id, metric_key)
            });

            state.add_value(now, value);
            if let Some(score) = anomaly_score {
                state.add_anomaly_score(now, score);
            }
        }

        // Evaluate warnings
        self.evaluate_baseline_deviation(device_id, metric_key, value, anomaly_score, baseline).await;
        self.evaluate_trajectory(device_id, metric_key, value, threshold).await;
        self.evaluate_rate_of_change(device_id, metric_key).await;
    }

    /// Report a state change (for flap detection)
    pub async fn report_state_change(&self, device_id: &str, metric_key: &str, state: &str) {
        let key = format!("{}:{}", device_id, metric_key);
        let now = Utc::now();

        {
            let mut states = self.metric_states.write().await;
            let metric_state = states.entry(key.clone()).or_insert_with(|| {
                MetricState::new(device_id, metric_key)
            });
            metric_state.add_state_change(now, state);
        }

        self.evaluate_flap(device_id, metric_key).await;
    }

    /// Evaluate baseline deviation warning
    async fn evaluate_baseline_deviation(
        &self,
        device_id: &str,
        metric_key: &str,
        value: f64,
        anomaly_score: Option<f64>,
        baseline: Option<f64>,
    ) {
        let score = match anomaly_score {
            Some(s) => s,
            None => return,
        };

        let key = format!("{}:{}", device_id, metric_key);

        if score >= self.config.advisory_threshold {
            let states = self.metric_states.read().await;
            let sustained_minutes = states
                .get(&key)
                .map(|s| s.sustained_anomaly_minutes(self.config.advisory_threshold))
                .unwrap_or(0);

            let escalation = EscalationLevel::from_anomaly_score(score, sustained_minutes);

            let message = format!(
                "{} is {:.1}s above baseline (value: {:.2}, baseline: {:.2})",
                metric_key,
                score,
                value,
                baseline.unwrap_or(0.0)
            );

            let mut warning = EwsWarning::new(
                WarningType::BaselineDeviation,
                device_id,
                metric_key,
                &message,
                value,
            )
            .with_escalation(escalation);

            if let Some(b) = baseline {
                warning = warning.with_baseline(b, score);
            }

            warning.recommended_actions = vec![
                format!("Investigate cause of elevated {}", metric_key),
                "Check for unusual traffic patterns".to_string(),
                "Review recent configuration changes".to_string(),
            ];

            warning.diagnostic_commands = vec![
                "show running resource-monitor second last 60".to_string(),
                "show counter global filter delta yes".to_string(),
            ];

            self.add_or_update_warning(warning).await;
        }
    }

    /// Evaluate trajectory warning
    async fn evaluate_trajectory(
        &self,
        device_id: &str,
        metric_key: &str,
        _value: f64,
        threshold: Option<f64>,
    ) {
        let threshold = match threshold {
            Some(t) => t,
            None => return,
        };

        let key = format!("{}:{}", device_id, metric_key);
        let states = self.metric_states.read().await;

        let state = match states.get(&key) {
            Some(s) => s,
            None => return,
        };

        // Calculate trend projection
        let rate = match state.rate_of_change() {
            Some(r) if r > 0.0 => r,
            _ => return,
        };

        if let Some((_, current)) = state.values.back() {
            if *current < threshold && rate > 0.0 {
                let time_to_breach = (threshold - current) / rate;
                if time_to_breach > 0.0 && time_to_breach < 3600.0 {
                    // Less than 1 hour
                    let breach_time = Utc::now() + ChronoDuration::seconds(time_to_breach as i64);
                    let minutes = (time_to_breach / 60.0) as u32;

                    let message = format!(
                        "{} projected to reach {:.0} in ~{} minutes at current rate",
                        metric_key, threshold, minutes
                    );

                    let warning = EwsWarning::new(
                        WarningType::Trajectory,
                        device_id,
                        metric_key,
                        &message,
                        *current,
                    )
                    .with_threshold(threshold, Some(breach_time))
                    .with_escalation(EscalationLevel::Warning);

                    self.add_or_update_warning(warning).await;
                }
            }
        }
    }

    /// Evaluate rate of change warning
    async fn evaluate_rate_of_change(&self, device_id: &str, metric_key: &str) {
        let key = format!("{}:{}", device_id, metric_key);
        let states = self.metric_states.read().await;

        let state = match states.get(&key) {
            Some(s) => s,
            None => return,
        };

        let _acceleration = match state.acceleration() {
            Some(a) if a > self.config.rate_of_change_threshold => a,
            _ => return,
        };

        if let Some((_, current)) = state.values.back() {
            let message = format!(
                "{} acceleration detected — rate increasing rapidly",
                metric_key
            );

            let warning = EwsWarning::new(
                WarningType::RateOfChange,
                device_id,
                metric_key,
                &message,
                *current,
            )
            .with_escalation(EscalationLevel::Warning);

            self.add_or_update_warning(warning).await;
        }
    }

    /// Evaluate flap warning
    async fn evaluate_flap(&self, device_id: &str, metric_key: &str) {
        let key = format!("{}:{}", device_id, metric_key);
        let states = self.metric_states.read().await;

        let state = match states.get(&key) {
            Some(s) => s,
            None => return,
        };

        let flap_count = state.flap_count(self.config.flap_window_minutes);
        if flap_count >= self.config.flap_threshold {
            let message = format!(
                "{} has changed state {} times in the last {} minutes",
                metric_key, flap_count, self.config.flap_window_minutes
            );

            let warning = EwsWarning::new(
                WarningType::Flap,
                device_id,
                metric_key,
                &message,
                flap_count as f64,
            )
            .with_escalation(EscalationLevel::Warning);

            self.add_or_update_warning(warning).await;
        }
    }

    /// Check for silent metrics
    pub async fn check_silent_metrics(&self) {
        let now = Utc::now();
        let threshold = ChronoDuration::seconds(self.config.silent_threshold_seconds);

        let states = self.metric_states.read().await;
        for (_key, state) in states.iter() {
            if now - state.last_report > threshold {
                let message = format!(
                    "No data from {} for {} seconds — possible management plane issue",
                    state.metric_key,
                    self.config.silent_threshold_seconds
                );

                let warning = EwsWarning::new(
                    WarningType::Silent,
                    &state.device_id,
                    &state.metric_key,
                    &message,
                    0.0,
                )
                .with_escalation(EscalationLevel::Warning);

                self.add_or_update_warning(warning).await;
            }
        }
    }

    /// Add or update a warning
    async fn add_or_update_warning(&self, warning: EwsWarning) {
        let key = format!("{}:{}:{}", warning.device_id, warning.metric_key, warning.warning_type.as_str());
        let mut warnings = self.warnings.write().await;

        if let Some(existing) = warnings.get_mut(&key) {
            // Update existing warning
            existing.last_seen = Utc::now();
            existing.current_value = warning.current_value;
            existing.anomaly_score = warning.anomaly_score;
            if warning.escalation_level > existing.escalation_level {
                existing.escalation_level = warning.escalation_level;
            }
        } else {
            // Add new warning
            warnings.insert(key, warning);
        }
    }

    /// Get all active warnings
    pub async fn get_warnings(&self) -> Vec<EwsWarning> {
        let warnings = self.warnings.read().await;
        warnings.values().filter(|w| !w.resolved).cloned().collect()
    }

    /// Acknowledge a warning
    pub async fn acknowledge_warning(&self, warning_id: &str, by: &str) -> bool {
        let mut warnings = self.warnings.write().await;
        if let Some(warning) = warnings.values_mut().find(|w| w.id == warning_id) {
            warning.acknowledge(by);
            true
        } else {
            false
        }
    }

    /// Resolve a warning
    pub async fn resolve_warning(&self, warning_id: &str) -> bool {
        let mut warnings = self.warnings.write().await;
        if let Some(warning) = warnings.values_mut().find(|w| w.id == warning_id) {
            warning.resolve();
            true
        } else {
            false
        }
    }

    /// Clear resolved warnings older than given duration
    pub async fn cleanup_resolved(&self, max_age: ChronoDuration) {
        let cutoff = Utc::now() - max_age;
        let mut warnings = self.warnings.write().await;
        warnings.retain(|_, w| {
            if let Some(resolved_at) = w.resolved_at {
                resolved_at > cutoff
            } else {
                true
            }
        });
    }
}

impl Default for EwsEngine {
    fn default() -> Self {
        Self::new()
    }
}
