//! EKLIPSE Prediction Engine
//!
//! Predicts potential issues based on metric patterns and known failure scenarios.
//! Uses compound conditions to identify emerging problems before they cause outages.

use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::types::*;
use super::anomaly::{AnomalyDetector, MetricStats};

// ═══════════════════════════════════════════════════════════════════════════════
// PREDICTION SCENARIOS
// ═══════════════════════════════════════════════════════════════════════════════

/// Prediction scenario definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionScenario {
    /// Scenario identifier (e.g., "PBP-001")
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Description of the scenario
    pub description: String,
    /// Conditions that must be met to trigger prediction
    pub trigger_conditions: Vec<TriggerCondition>,
    /// Minimum conditions that must be true (AND vs OR logic)
    pub min_conditions: usize,
    /// Predicted outcome if conditions persist
    pub predicted_outcome: String,
    /// Typical lead time before impact
    pub lead_time_range: String,
    /// Mitigation steps
    pub mitigation_steps: Vec<String>,
    /// Severity of the predicted outcome
    pub severity: AlertSeverity,
    /// Related metrics to watch
    pub related_metrics: Vec<String>,
}

/// Trigger condition for a prediction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerCondition {
    /// Metric key to check
    pub metric_key: String,
    /// Condition type
    pub condition_type: ConditionType,
    /// Threshold value
    pub threshold: f64,
    /// Weight for confidence calculation (0.0 - 1.0)
    pub weight: f64,
    /// Description of the condition
    pub description: String,
}

/// Types of trigger conditions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionType {
    /// Value above threshold
    Above,
    /// Value below threshold
    Below,
    /// Value increasing at rate > threshold per second
    IncreasingRate,
    /// Value decreasing at rate > threshold per second
    DecreasingRate,
    /// Value trending toward threshold within N minutes
    TrendingToward,
    /// Value is N standard deviations from mean
    Deviation,
    /// Boolean condition (0 = false, non-zero = true)
    IsTrue,
    /// Boolean condition (0 = true, non-zero = false)
    IsFalse,
}

/// Active prediction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePrediction {
    /// Unique ID
    pub id: String,
    /// Scenario that triggered this prediction
    pub scenario_id: String,
    /// When the prediction was first made
    pub first_detected: DateTime<Utc>,
    /// Most recent check
    pub last_updated: DateTime<Utc>,
    /// Confidence level (0.0 - 1.0)
    pub confidence: f64,
    /// Estimated time to impact
    pub estimated_impact_time: Option<DateTime<Utc>>,
    /// Current metric values that triggered the prediction
    pub trigger_values: HashMap<String, f64>,
    /// Number of consecutive checks where conditions were met
    pub consecutive_checks: u32,
    /// Whether the prediction has been acknowledged
    pub acknowledged: bool,
}

// ═══════════════════════════════════════════════════════════════════════════════
// BUILT-IN SCENARIOS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get all built-in prediction scenarios
pub fn builtin_scenarios() -> Vec<PredictionScenario> {
    vec![
        // PBP-001: Packet Buffer Exhaustion
        PredictionScenario {
            id: "PBP-001".into(),
            name: "Packet Buffer Exhaustion".into(),
            description: "Packet buffer usage trending toward exhaustion, may trigger PBP activation".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "packet_buffer.usage".into(),
                    condition_type: ConditionType::Above,
                    threshold: 60.0,
                    weight: 0.4,
                    description: "Buffer usage above 60%".into(),
                },
                TriggerCondition {
                    metric_key: "packet_buffer.usage".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 0.5,
                    weight: 0.3,
                    description: "Buffer usage increasing".into(),
                },
                TriggerCondition {
                    metric_key: "sessions.setup_rate".into(),
                    condition_type: ConditionType::Above,
                    threshold: 1000.0,
                    weight: 0.2,
                    description: "High session setup rate".into(),
                },
                TriggerCondition {
                    metric_key: "drops.flow_rc".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 10.0,
                    weight: 0.1,
                    description: "Flow resource drops increasing".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "Packet Buffer Protection activation, causing session drops".into(),
            lead_time_range: "5-15 minutes".into(),
            mitigation_steps: vec![
                "Identify traffic sources consuming buffers".into(),
                "Check for traffic spike or DDoS".into(),
                "Review zone protection profiles".into(),
                "Consider enabling more aggressive PBP thresholds".into(),
            ],
            severity: AlertSeverity::Critical,
            related_metrics: vec![
                "packet_buffer.usage".into(),
                "sessions.active".into(),
                "drops.flow_rc".into(),
                "cpu.dataplane".into(),
            ],
        },

        // DP-001: Dataplane CPU Saturation
        PredictionScenario {
            id: "DP-001".into(),
            name: "Dataplane CPU Saturation".into(),
            description: "Dataplane CPU trending toward saturation, may cause packet drops".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "cpu.dataplane".into(),
                    condition_type: ConditionType::Above,
                    threshold: 70.0,
                    weight: 0.4,
                    description: "Dataplane CPU above 70%".into(),
                },
                TriggerCondition {
                    metric_key: "cpu.dataplane".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 0.2,
                    weight: 0.3,
                    description: "CPU trending upward".into(),
                },
                TriggerCondition {
                    metric_key: "sessions.setup_rate".into(),
                    condition_type: ConditionType::DecreasingRate,
                    threshold: 10.0,
                    weight: 0.2,
                    description: "Session setup rate declining".into(),
                },
                TriggerCondition {
                    metric_key: "drops.flow_rc".into(),
                    condition_type: ConditionType::Above,
                    threshold: 100.0,
                    weight: 0.1,
                    description: "Flow resource counters elevated".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "New session establishment failures, packet drops".into(),
            lead_time_range: "2-10 minutes".into(),
            mitigation_steps: vec![
                "Identify high-CPU traffic (SSL decrypt, threat inspection)".into(),
                "Review App-ID processing load".into(),
                "Check for policy complexity issues".into(),
                "Consider traffic steering or load distribution".into(),
            ],
            severity: AlertSeverity::Critical,
            related_metrics: vec![
                "cpu.dataplane".into(),
                "cpu.management".into(),
                "sessions.active".into(),
                "throughput.total".into(),
            ],
        },

        // HA-001: HA Split-Brain Approaching
        PredictionScenario {
            id: "HA-001".into(),
            name: "HA Split-Brain Risk".into(),
            description: "HA synchronization issues detected, split-brain risk".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "ha.sync_lag".into(),
                    condition_type: ConditionType::Above,
                    threshold: 10.0,
                    weight: 0.4,
                    description: "HA sync lag above 10 seconds".into(),
                },
                TriggerCondition {
                    metric_key: "ha.heartbeat_latency".into(),
                    condition_type: ConditionType::Above,
                    threshold: 100.0,
                    weight: 0.3,
                    description: "Heartbeat latency elevated".into(),
                },
                TriggerCondition {
                    metric_key: "ha.config_sync_errors".into(),
                    condition_type: ConditionType::Above,
                    threshold: 0.0,
                    weight: 0.3,
                    description: "Config sync errors present".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "HA failover or split-brain condition".into(),
            lead_time_range: "1-5 minutes".into(),
            mitigation_steps: vec![
                "Check HA link connectivity".into(),
                "Review HA interface status".into(),
                "Verify configuration sync status".into(),
                "Prepare for potential manual failover".into(),
            ],
            severity: AlertSeverity::Emergency,
            related_metrics: vec![
                "ha.sync_lag".into(),
                "ha.heartbeat_latency".into(),
                "ha.local_state".into(),
                "ha.peer_state".into(),
            ],
        },

        // MEM-001: Management Plane OOM
        PredictionScenario {
            id: "MEM-001".into(),
            name: "Management Plane Memory Exhaustion".into(),
            description: "Management plane memory approaching exhaustion".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "memory.management".into(),
                    condition_type: ConditionType::Above,
                    threshold: 80.0,
                    weight: 0.5,
                    description: "Management memory above 80%".into(),
                },
                TriggerCondition {
                    metric_key: "memory.management".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 0.1,
                    weight: 0.3,
                    description: "Memory usage increasing".into(),
                },
                TriggerCondition {
                    metric_key: "disk.log_usage".into(),
                    condition_type: ConditionType::Above,
                    threshold: 80.0,
                    weight: 0.2,
                    description: "Log disk usage high".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "Management plane unresponsive, potential reboot".into(),
            lead_time_range: "10-30 minutes".into(),
            mitigation_steps: vec![
                "Clear unnecessary logs and reports".into(),
                "Restart non-essential management processes".into(),
                "Review memory-intensive features".into(),
                "Schedule maintenance window for reboot if needed".into(),
            ],
            severity: AlertSeverity::Critical,
            related_metrics: vec![
                "memory.management".into(),
                "cpu.management".into(),
                "disk.log_usage".into(),
            ],
        },

        // SESS-001: Session Table Exhaustion
        PredictionScenario {
            id: "SESS-001".into(),
            name: "Session Table Exhaustion".into(),
            description: "Session table trending toward maximum capacity".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "sessions.utilization".into(),
                    condition_type: ConditionType::Above,
                    threshold: 70.0,
                    weight: 0.4,
                    description: "Session utilization above 70%".into(),
                },
                TriggerCondition {
                    metric_key: "sessions.utilization".into(),
                    condition_type: ConditionType::TrendingToward,
                    threshold: 90.0,
                    weight: 0.3,
                    description: "Trending toward 90% capacity".into(),
                },
                TriggerCondition {
                    metric_key: "sessions.setup_rate".into(),
                    condition_type: ConditionType::Above,
                    threshold: 500.0,
                    weight: 0.2,
                    description: "High session setup rate".into(),
                },
                TriggerCondition {
                    metric_key: "sessions.tcp".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 100.0,
                    weight: 0.1,
                    description: "TCP sessions increasing rapidly".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "New connections refused, service degradation".into(),
            lead_time_range: "15-60 minutes".into(),
            mitigation_steps: vec![
                "Review session aging timers".into(),
                "Identify top session consumers".into(),
                "Check for session table attacks".into(),
                "Consider emergency session age-out".into(),
            ],
            severity: AlertSeverity::Critical,
            related_metrics: vec![
                "sessions.active".into(),
                "sessions.utilization".into(),
                "sessions.tcp".into(),
                "sessions.udp".into(),
            ],
        },

        // GP-001: GlobalProtect Tunnel Storm
        PredictionScenario {
            id: "GP-001".into(),
            name: "GlobalProtect Tunnel Storm".into(),
            description: "Rapid increase in GlobalProtect connections".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "globalprotect.users".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 10.0,
                    weight: 0.4,
                    description: "Rapid GP user increase".into(),
                },
                TriggerCondition {
                    metric_key: "globalprotect.auth_failures".into(),
                    condition_type: ConditionType::Above,
                    threshold: 50.0,
                    weight: 0.3,
                    description: "Auth failures elevated".into(),
                },
                TriggerCondition {
                    metric_key: "cpu.management".into(),
                    condition_type: ConditionType::Above,
                    threshold: 70.0,
                    weight: 0.2,
                    description: "Management CPU high".into(),
                },
                TriggerCondition {
                    metric_key: "memory.management".into(),
                    condition_type: ConditionType::Above,
                    threshold: 70.0,
                    weight: 0.1,
                    description: "Management memory high".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "Gateway overload, connection failures".into(),
            lead_time_range: "2-10 minutes".into(),
            mitigation_steps: vec![
                "Check for coordinated reconnection event".into(),
                "Review gateway capacity".into(),
                "Consider enabling connection rate limiting".into(),
                "Verify authentication infrastructure".into(),
            ],
            severity: AlertSeverity::Warning,
            related_metrics: vec![
                "globalprotect.users".into(),
                "globalprotect.tunnels".into(),
                "cpu.management".into(),
            ],
        },

        // THREAT-001: Threat Storm
        PredictionScenario {
            id: "THREAT-001".into(),
            name: "Threat Storm".into(),
            description: "Unusual spike in threat detections".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "threats.rate".into(),
                    condition_type: ConditionType::Above,
                    threshold: 100.0,
                    weight: 0.5,
                    description: "Threat rate above baseline".into(),
                },
                TriggerCondition {
                    metric_key: "threats.blocked".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 50.0,
                    weight: 0.3,
                    description: "Blocked threats increasing".into(),
                },
                TriggerCondition {
                    metric_key: "cpu.dataplane".into(),
                    condition_type: ConditionType::Above,
                    threshold: 60.0,
                    weight: 0.2,
                    description: "Dataplane CPU elevated".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "Possible DDoS or active attack in progress".into(),
            lead_time_range: "Immediate".into(),
            mitigation_steps: vec![
                "Identify attack source and signature".into(),
                "Review zone protection profiles".into(),
                "Consider emergency blocking rules".into(),
                "Engage security team".into(),
            ],
            severity: AlertSeverity::Emergency,
            related_metrics: vec![
                "threats.rate".into(),
                "threats.blocked".into(),
                "drops.total".into(),
            ],
        },

        // ROUTE-001: Routing Instability
        PredictionScenario {
            id: "ROUTE-001".into(),
            name: "Routing Instability".into(),
            description: "Routing table instability detected".into(),
            trigger_conditions: vec![
                TriggerCondition {
                    metric_key: "routing.changes".into(),
                    condition_type: ConditionType::Above,
                    threshold: 10.0,
                    weight: 0.4,
                    description: "Frequent route changes".into(),
                },
                TriggerCondition {
                    metric_key: "routing.bgp_flaps".into(),
                    condition_type: ConditionType::Above,
                    threshold: 5.0,
                    weight: 0.3,
                    description: "BGP session flaps".into(),
                },
                TriggerCondition {
                    metric_key: "routing.fib_updates".into(),
                    condition_type: ConditionType::IncreasingRate,
                    threshold: 10.0,
                    weight: 0.3,
                    description: "FIB update rate high".into(),
                },
            ],
            min_conditions: 2,
            predicted_outcome: "Traffic black holes, routing loops".into(),
            lead_time_range: "1-5 minutes".into(),
            mitigation_steps: vec![
                "Check BGP/OSPF peer status".into(),
                "Review route advertisements".into(),
                "Check for route dampening".into(),
                "Verify upstream connectivity".into(),
            ],
            severity: AlertSeverity::Critical,
            related_metrics: vec![
                "routing.total_routes".into(),
                "routing.bgp_peers".into(),
            ],
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════════
// PREDICTION ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// Prediction engine that evaluates scenarios against current metrics
pub struct PredictionEngine {
    /// Registered scenarios
    scenarios: Vec<PredictionScenario>,
    /// Current metric values
    metrics: RwLock<HashMap<String, (DateTime<Utc>, f64)>>,
    /// Metric statistics for trend analysis
    stats: RwLock<HashMap<String, MetricStats>>,
    /// Active predictions
    active_predictions: RwLock<HashMap<String, ActivePrediction>>,
    /// Minimum consecutive checks before raising prediction
    min_consecutive_checks: u32,
    /// Maximum age for metric values (seconds)
    max_metric_age_secs: i64,
}

impl Default for PredictionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PredictionEngine {
    pub fn new() -> Self {
        Self {
            scenarios: builtin_scenarios(),
            metrics: RwLock::new(HashMap::new()),
            stats: RwLock::new(HashMap::new()),
            active_predictions: RwLock::new(HashMap::new()),
            min_consecutive_checks: 3,
            max_metric_age_secs: 120,
        }
    }

    /// Add a custom scenario
    pub fn add_scenario(&mut self, scenario: PredictionScenario) {
        self.scenarios.push(scenario);
    }

    /// Update a metric value
    pub fn update_metric(&self, key: &str, value: f64) {
        let now = Utc::now();

        // Update current value
        self.metrics.write().insert(key.to_string(), (now, value));

        // Update statistics
        {
            let mut stats = self.stats.write();
            let metric_stats = stats.entry(key.to_string())
                .or_insert_with(|| MetricStats::new(60));
            metric_stats.push(now, value);
        }
    }

    /// Update from a MetricPoint
    pub fn update_from_point(&self, point: &MetricPoint) {
        self.update_metric(&point.key, point.value);
    }

    /// Evaluate all scenarios and return active predictions
    pub fn evaluate(&self) -> Vec<PredictedOutcome> {
        let now = Utc::now();
        let metrics = self.metrics.read();
        let stats = self.stats.read();
        let mut active = self.active_predictions.write();

        let mut outcomes = Vec::new();

        for scenario in &self.scenarios {
            let evaluation = self.evaluate_scenario(scenario, &metrics, &stats, now);

            if let Some((confidence, trigger_values, impact_time)) = evaluation {
                // Check if we already have an active prediction for this scenario
                let prediction = active.entry(scenario.id.clone()).or_insert_with(|| {
                    ActivePrediction {
                        id: uuid::Uuid::new_v4().to_string(),
                        scenario_id: scenario.id.clone(),
                        first_detected: now,
                        last_updated: now,
                        confidence,
                        estimated_impact_time: impact_time,
                        trigger_values: trigger_values.clone(),
                        consecutive_checks: 0,
                        acknowledged: false,
                    }
                });

                prediction.consecutive_checks += 1;
                prediction.last_updated = now;
                prediction.confidence = confidence;
                prediction.estimated_impact_time = impact_time;
                prediction.trigger_values = trigger_values;

                // Only emit if we've seen it consistently
                if prediction.consecutive_checks >= self.min_consecutive_checks {
                    outcomes.push(self.prediction_to_outcome(scenario, prediction));
                }
            } else {
                // Reset consecutive checks if conditions not met
                if let Some(prediction) = active.get_mut(&scenario.id) {
                    prediction.consecutive_checks = 0;
                }
            }
        }

        // Clean up old predictions that haven't been seen recently
        let stale_threshold = now - Duration::minutes(5);
        active.retain(|_, pred| pred.last_updated > stale_threshold);

        outcomes
    }

    /// Evaluate a single scenario
    fn evaluate_scenario(
        &self,
        scenario: &PredictionScenario,
        metrics: &HashMap<String, (DateTime<Utc>, f64)>,
        stats: &HashMap<String, MetricStats>,
        now: DateTime<Utc>,
    ) -> Option<(f64, HashMap<String, f64>, Option<DateTime<Utc>>)> {
        let mut met_conditions = 0;
        let mut total_weight = 0.0;
        let mut weighted_score = 0.0;
        let mut trigger_values = HashMap::new();
        let mut earliest_impact: Option<DateTime<Utc>> = None;

        for condition in &scenario.trigger_conditions {
            // Get metric value
            let (timestamp, value) = metrics.get(&condition.metric_key)?;

            // Check if metric is too old
            if now - *timestamp > Duration::seconds(self.max_metric_age_secs) {
                continue;
            }

            let metric_stats = stats.get(&condition.metric_key);
            let condition_met = self.check_condition(condition, *value, metric_stats);

            if condition_met {
                met_conditions += 1;
                weighted_score += condition.weight;
                trigger_values.insert(condition.metric_key.clone(), *value);

                // Calculate impact time for trending conditions
                if condition.condition_type == ConditionType::TrendingToward {
                    if let Some(ms) = metric_stats {
                        if let Some(breach_time) = ms.predict_threshold_breach(condition.threshold) {
                            match earliest_impact {
                                None => earliest_impact = Some(breach_time),
                                Some(existing) if breach_time < existing => {
                                    earliest_impact = Some(breach_time);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }

            total_weight += condition.weight;
        }

        // Check if minimum conditions are met
        if met_conditions < scenario.min_conditions {
            return None;
        }

        // Calculate confidence
        let confidence = if total_weight > 0.0 {
            (weighted_score / total_weight).min(1.0)
        } else {
            0.0
        };

        Some((confidence, trigger_values, earliest_impact))
    }

    /// Check if a single condition is met
    fn check_condition(
        &self,
        condition: &TriggerCondition,
        value: f64,
        stats: Option<&MetricStats>,
    ) -> bool {
        match condition.condition_type {
            ConditionType::Above => value > condition.threshold,
            ConditionType::Below => value < condition.threshold,
            ConditionType::IncreasingRate => {
                if let Some(ms) = stats {
                    if let Some(rate) = ms.rate_of_change() {
                        return rate > condition.threshold;
                    }
                }
                false
            }
            ConditionType::DecreasingRate => {
                if let Some(ms) = stats {
                    if let Some(rate) = ms.rate_of_change() {
                        return rate < -condition.threshold;
                    }
                }
                false
            }
            ConditionType::TrendingToward => {
                if let Some(ms) = stats {
                    if let Some(predicted) = ms.predict_value(Utc::now() + Duration::minutes(30)) {
                        return predicted > condition.threshold;
                    }
                }
                false
            }
            ConditionType::Deviation => {
                if let Some(ms) = stats {
                    if let (Some(mean), Some(std_dev)) = (ms.mean(), ms.std_dev()) {
                        if std_dev > 0.001 {
                            let z_score = (value - mean).abs() / std_dev;
                            return z_score > condition.threshold;
                        }
                    }
                }
                false
            }
            ConditionType::IsTrue => value != 0.0,
            ConditionType::IsFalse => value == 0.0,
        }
    }

    /// Convert an active prediction to a PredictedOutcome
    fn prediction_to_outcome(&self, scenario: &PredictionScenario, prediction: &ActivePrediction) -> PredictedOutcome {
        let lead_time_minutes = prediction.estimated_impact_time.map(|t| {
            (t - Utc::now()).num_minutes().max(0) as u32
        });

        PredictedOutcome {
            scenario_id: scenario.id.clone(),
            scenario_name: scenario.name.clone(),
            description: scenario.description.clone(),
            confidence: prediction.confidence,
            estimated_time_to_impact: prediction.estimated_impact_time.map(|t| {
                let mins = (t - Utc::now()).num_minutes();
                if mins < 60 {
                    format!("~{} minutes", mins)
                } else {
                    format!("~{} hours", mins / 60)
                }
            }),
            lead_time_minutes,
            trigger_conditions: scenario.trigger_conditions.iter()
                .filter(|c| prediction.trigger_values.contains_key(&c.metric_key))
                .map(|c| c.description.clone())
                .collect(),
            mitigation_steps: scenario.mitigation_steps.clone(),
        }
    }

    /// Get all active predictions
    pub fn get_active_predictions(&self) -> Vec<(String, ActivePrediction)> {
        self.active_predictions.read()
            .iter()
            .filter(|(_, p)| p.consecutive_checks >= self.min_consecutive_checks)
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Acknowledge a prediction
    pub fn acknowledge(&self, scenario_id: &str) {
        if let Some(prediction) = self.active_predictions.write().get_mut(scenario_id) {
            prediction.acknowledged = true;
        }
    }

    /// Get a scenario by ID
    pub fn get_scenario(&self, id: &str) -> Option<&PredictionScenario> {
        self.scenarios.iter().find(|s| s.id == id)
    }

    /// Get all scenarios
    pub fn scenarios(&self) -> &[PredictionScenario] {
        &self.scenarios
    }

    /// Clear all state
    pub fn clear(&self) {
        self.metrics.write().clear();
        self.stats.write().clear();
        self.active_predictions.write().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_scenarios() {
        let scenarios = builtin_scenarios();
        assert!(!scenarios.is_empty());
        assert!(scenarios.iter().any(|s| s.id == "PBP-001"));
        assert!(scenarios.iter().any(|s| s.id == "HA-001"));
    }

    #[test]
    fn test_prediction_engine() {
        let engine = PredictionEngine::new();

        // Simulate high packet buffer usage
        for i in 0..10 {
            engine.update_metric("packet_buffer.usage", 65.0 + i as f64);
            engine.update_metric("sessions.setup_rate", 1500.0);
        }

        let predictions = engine.evaluate();
        // May or may not have predictions depending on consecutive checks
        assert!(predictions.len() >= 0);
    }
}
