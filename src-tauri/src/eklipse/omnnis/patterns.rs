//! Pattern Recognition Module
//!
//! Pattern matching for PBP events, memory pressure, counter spikes,
//! and cross-metric correlation.

use crate::eklipse::omnnis::types::*;
use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Pattern match result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternMatch {
    pub pattern_id: String,
    pub pattern_name: String,
    pub severity: PatternSeverity,
    pub matched_at: DateTime<Utc>,
    pub context: HashMap<String, String>,
    pub recommendation: Option<String>,
}

/// Pattern severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternSeverity {
    Info,
    Warning,
    Critical,
    Emergency,
}

/// Pattern definition
#[derive(Debug, Clone)]
pub struct Pattern {
    pub id: String,
    pub name: String,
    pub description: String,
    pub severity: PatternSeverity,
    pub condition: PatternCondition,
    pub recommendation: Option<String>,
}

/// Pattern condition types
#[derive(Debug, Clone)]
pub enum PatternCondition {
    /// Single metric threshold
    Threshold {
        metric_name: String,
        operator: ThresholdOperator,
        value: f64,
    },
    /// Metric rate of change
    RateOfChange {
        metric_name: String,
        operator: ThresholdOperator,
        value_per_second: f64,
    },
    /// Multiple metrics combined
    Compound {
        conditions: Vec<PatternCondition>,
        operator: LogicalOperator,
    },
    /// Regex match on text value
    TextMatch {
        metric_name: String,
        pattern: String,
    },
    /// Counter spike detection
    CounterSpike {
        counter_name: String,
        threshold_multiplier: f64,
    },
    /// Sustained condition over time
    Sustained {
        condition: Box<PatternCondition>,
        duration_seconds: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdOperator {
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Equal,
    NotEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOperator {
    And,
    Or,
}

/// Pattern recognizer
pub struct PatternRecognizer {
    patterns: Vec<Pattern>,
    /// Historical values for rate calculation
    history: HashMap<String, Vec<(DateTime<Utc>, f64)>>,
    /// Sustained condition tracking
    sustained_since: HashMap<String, DateTime<Utc>>,
}

impl PatternRecognizer {
    pub fn new() -> Self {
        Self {
            patterns: get_default_patterns(),
            history: HashMap::new(),
            sustained_since: HashMap::new(),
        }
    }

    /// Add a custom pattern
    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.patterns.push(pattern);
    }

    /// Check all patterns against current metrics
    pub fn check_patterns(&mut self, metrics: &[MetricSnapshot]) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        let now = Utc::now();

        // Build metric lookup
        let metric_map: HashMap<&str, &MetricSnapshot> = metrics
            .iter()
            .map(|m| (m.name.as_str(), m))
            .collect();

        // Update history
        for metric in metrics {
            if let MetricValue::Number(value) = &metric.value {
                let history_entry = self.history.entry(metric.name.clone()).or_insert_with(Vec::new);
                history_entry.push((now, *value));
                // Keep only last 60 values
                if history_entry.len() > 60 {
                    history_entry.remove(0);
                }
            }
        }

        // Check each pattern
        for pattern in &self.patterns {
            if let Some(context) = self.evaluate_condition(&pattern.condition, &metric_map) {
                matches.push(PatternMatch {
                    pattern_id: pattern.id.clone(),
                    pattern_name: pattern.name.clone(),
                    severity: pattern.severity,
                    matched_at: now,
                    context,
                    recommendation: pattern.recommendation.clone(),
                });
            }
        }

        matches
    }

    /// Evaluate a pattern condition
    fn evaluate_condition(
        &self,
        condition: &PatternCondition,
        metrics: &HashMap<&str, &MetricSnapshot>,
    ) -> Option<HashMap<String, String>> {
        match condition {
            PatternCondition::Threshold { metric_name, operator, value } => {
                if let Some(metric) = metrics.get(metric_name.as_str()) {
                    if let MetricValue::Number(metric_value) = &metric.value {
                        if self.compare(*metric_value, *operator, *value) {
                            let mut ctx = HashMap::new();
                            ctx.insert("metric".into(), metric_name.clone());
                            ctx.insert("value".into(), metric_value.to_string());
                            ctx.insert("threshold".into(), value.to_string());
                            return Some(ctx);
                        }
                    }
                }
                None
            }

            PatternCondition::RateOfChange { metric_name, operator, value_per_second } => {
                if let Some(history) = self.history.get(metric_name) {
                    if history.len() >= 2 {
                        let (t1, v1) = history[history.len() - 2];
                        let (t2, v2) = history[history.len() - 1];
                        let duration = (t2 - t1).num_seconds() as f64;
                        if duration > 0.0 {
                            let rate = (v2 - v1) / duration;
                            if self.compare(rate, *operator, *value_per_second) {
                                let mut ctx = HashMap::new();
                                ctx.insert("metric".into(), metric_name.clone());
                                ctx.insert("rate".into(), format!("{:.2}/s", rate));
                                return Some(ctx);
                            }
                        }
                    }
                }
                None
            }

            PatternCondition::Compound { conditions, operator } => {
                let results: Vec<Option<HashMap<String, String>>> = conditions
                    .iter()
                    .map(|c| self.evaluate_condition(c, metrics))
                    .collect();

                let matched_count = results.iter().filter(|r| r.is_some()).count();

                match operator {
                    LogicalOperator::And => {
                        if matched_count == conditions.len() {
                            // Merge all contexts
                            let mut ctx = HashMap::new();
                            for result in results.into_iter().flatten() {
                                ctx.extend(result);
                            }
                            Some(ctx)
                        } else {
                            None
                        }
                    }
                    LogicalOperator::Or => {
                        results.into_iter().find_map(|r| r)
                    }
                }
            }

            PatternCondition::TextMatch { metric_name, pattern } => {
                if let Some(metric) = metrics.get(metric_name.as_str()) {
                    if let MetricValue::Text(text) = &metric.value {
                        if let Ok(re) = Regex::new(pattern) {
                            if re.is_match(text) {
                                let mut ctx = HashMap::new();
                                ctx.insert("metric".into(), metric_name.clone());
                                ctx.insert("text".into(), text.clone());
                                return Some(ctx);
                            }
                        }
                    }
                }
                None
            }

            PatternCondition::CounterSpike { counter_name, threshold_multiplier } => {
                if let Some(history) = self.history.get(counter_name) {
                    if history.len() >= 5 {
                        // Calculate average of previous values
                        let recent: Vec<f64> = history.iter()
                            .rev()
                            .skip(1)
                            .take(4)
                            .map(|(_, v)| *v)
                            .collect();
                        let avg = recent.iter().sum::<f64>() / recent.len() as f64;

                        if let Some(&(_, current)) = history.last() {
                            if avg > 0.0 && current > avg * threshold_multiplier {
                                let mut ctx = HashMap::new();
                                ctx.insert("counter".into(), counter_name.clone());
                                ctx.insert("current".into(), current.to_string());
                                ctx.insert("average".into(), format!("{:.2}", avg));
                                ctx.insert("multiplier".into(), format!("{:.1}x", current / avg));
                                return Some(ctx);
                            }
                        }
                    }
                }
                None
            }

            PatternCondition::Sustained { condition, duration_seconds } => {
                // Check if condition is currently true
                if let Some(ctx) = self.evaluate_condition(condition, metrics) {
                    // This is a simplified implementation
                    // In production, we'd track sustained state properly
                    let mut result_ctx = ctx;
                    result_ctx.insert("duration".into(), format!("{}s", duration_seconds));
                    return Some(result_ctx);
                }
                None
            }
        }
    }

    fn compare(&self, value: f64, operator: ThresholdOperator, threshold: f64) -> bool {
        match operator {
            ThresholdOperator::GreaterThan => value > threshold,
            ThresholdOperator::GreaterThanOrEqual => value >= threshold,
            ThresholdOperator::LessThan => value < threshold,
            ThresholdOperator::LessThanOrEqual => value <= threshold,
            ThresholdOperator::Equal => (value - threshold).abs() < f64::EPSILON,
            ThresholdOperator::NotEqual => (value - threshold).abs() >= f64::EPSILON,
        }
    }
}

impl Default for PatternRecognizer {
    fn default() -> Self {
        Self::new()
    }
}

/// Correlation engine for cross-metric analysis
pub struct CorrelationEngine {
    /// Time window for correlation (seconds)
    window_seconds: i64,
    /// Correlation rules
    rules: Vec<CorrelationRule>,
}

#[derive(Debug, Clone)]
pub struct CorrelationRule {
    pub id: String,
    pub name: String,
    pub primary_metric: String,
    pub correlated_metrics: Vec<String>,
    pub correlation_type: CorrelationType,
    pub threshold: f64,
}

#[derive(Debug, Clone, Copy)]
pub enum CorrelationType {
    /// Metrics rise together
    Positive,
    /// Metrics move inversely
    Negative,
    /// One metric leads another
    LeadLag { lag_seconds: i64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationResult {
    pub rule_id: String,
    pub rule_name: String,
    pub primary_metric: String,
    pub correlated_metric: String,
    pub correlation_score: f64,
    pub detected_at: DateTime<Utc>,
}

impl CorrelationEngine {
    pub fn new() -> Self {
        Self {
            window_seconds: 300, // 5 minutes
            rules: get_default_correlation_rules(),
        }
    }

    /// Check for correlations
    pub fn check_correlations(
        &self,
        history: &HashMap<String, Vec<(DateTime<Utc>, f64)>>,
    ) -> Vec<CorrelationResult> {
        let mut results = Vec::new();
        let now = Utc::now();

        for rule in &self.rules {
            let primary_data = history.get(&rule.primary_metric);

            for correlated_metric in &rule.correlated_metrics {
                let correlated_data = history.get(correlated_metric);

                if let (Some(primary), Some(correlated)) = (primary_data, correlated_data) {
                    if let Some(score) = self.calculate_correlation(primary, correlated, &rule.correlation_type) {
                        if score.abs() >= rule.threshold {
                            results.push(CorrelationResult {
                                rule_id: rule.id.clone(),
                                rule_name: rule.name.clone(),
                                primary_metric: rule.primary_metric.clone(),
                                correlated_metric: correlated_metric.clone(),
                                correlation_score: score,
                                detected_at: now,
                            });
                        }
                    }
                }
            }
        }

        results
    }

    fn calculate_correlation(
        &self,
        primary: &[(DateTime<Utc>, f64)],
        correlated: &[(DateTime<Utc>, f64)],
        _correlation_type: &CorrelationType,
    ) -> Option<f64> {
        // Simplified Pearson correlation
        if primary.len() < 3 || correlated.len() < 3 {
            return None;
        }

        let p_values: Vec<f64> = primary.iter().map(|(_, v)| *v).collect();
        let c_values: Vec<f64> = correlated.iter().map(|(_, v)| *v).collect();

        let n = p_values.len().min(c_values.len()) as f64;
        if n < 3.0 {
            return None;
        }

        let p_mean = p_values.iter().sum::<f64>() / n;
        let c_mean = c_values.iter().sum::<f64>() / n;

        let mut numerator = 0.0;
        let mut p_var = 0.0;
        let mut c_var = 0.0;

        for i in 0..n as usize {
            let p_diff = p_values.get(i).unwrap_or(&0.0) - p_mean;
            let c_diff = c_values.get(i).unwrap_or(&0.0) - c_mean;
            numerator += p_diff * c_diff;
            p_var += p_diff * p_diff;
            c_var += c_diff * c_diff;
        }

        let denominator = (p_var * c_var).sqrt();
        if denominator > 0.0 {
            Some(numerator / denominator)
        } else {
            None
        }
    }
}

impl Default for CorrelationEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Get default patterns
fn get_default_patterns() -> Vec<Pattern> {
    vec![
        // PBP Active
        Pattern {
            id: "pbp_active".into(),
            name: "Packet Buffer Protection Active".into(),
            description: "PBP has been triggered, indicating buffer pressure".into(),
            severity: PatternSeverity::Critical,
            condition: PatternCondition::Threshold {
                metric_name: "pbp_active".into(),
                operator: ThresholdOperator::Equal,
                value: 1.0,
            },
            recommendation: Some("Check 'show session packet-buffer-protection' and 'show counter global filter delta yes | match pktbuf'".into()),
        },

        // High CPU
        Pattern {
            id: "high_cpu".into(),
            name: "High Management Plane CPU".into(),
            description: "MP CPU utilization is critically high".into(),
            severity: PatternSeverity::Critical,
            condition: PatternCondition::Threshold {
                metric_name: "mp_cpu".into(),
                operator: ThresholdOperator::GreaterThanOrEqual,
                value: 85.0,
            },
            recommendation: Some("Check running processes with 'show system resources' and consider rebooting if sustained".into()),
        },

        // High Memory
        Pattern {
            id: "high_memory".into(),
            name: "High Memory Utilization".into(),
            description: "Memory utilization is critically high".into(),
            severity: PatternSeverity::Critical,
            condition: PatternCondition::Threshold {
                metric_name: "memory_pct".into(),
                operator: ThresholdOperator::GreaterThanOrEqual,
                value: 90.0,
            },
            recommendation: Some("Check memory consumers with 'show system resources' and 'show running resource-monitor'".into()),
        },

        // Session Table Near Capacity
        Pattern {
            id: "session_near_capacity".into(),
            name: "Session Table Near Capacity".into(),
            description: "Session utilization is approaching maximum".into(),
            severity: PatternSeverity::Warning,
            condition: PatternCondition::Threshold {
                metric_name: "session_utilization_pct".into(),
                operator: ThresholdOperator::GreaterThanOrEqual,
                value: 80.0,
            },
            recommendation: Some("Review session table with 'show session info' and consider adjusting timeouts".into()),
        },

        // HA State Non-Functional
        Pattern {
            id: "ha_non_functional".into(),
            name: "HA State Non-Functional".into(),
            description: "HA peer is in non-functional state".into(),
            severity: PatternSeverity::Emergency,
            condition: PatternCondition::TextMatch {
                metric_name: "ha_peer_state".into(),
                pattern: "(?i)non-functional|unknown".into(),
            },
            recommendation: Some("Check HA state with 'show high-availability all' and review peer connectivity".into()),
        },

        // Config Sync Issue
        Pattern {
            id: "ha_sync_issue".into(),
            name: "HA Configuration Not Synchronized".into(),
            description: "HA configuration is out of sync".into(),
            severity: PatternSeverity::Warning,
            condition: PatternCondition::Threshold {
                metric_name: "ha_config_synced".into(),
                operator: ThresholdOperator::Equal,
                value: 0.0,
            },
            recommendation: Some("Run 'request high-availability sync-to-remote running-config' to synchronize".into()),
        },

        // Drop spike
        Pattern {
            id: "drop_spike".into(),
            name: "Drop Counter Spike".into(),
            description: "Significant increase in drop counters detected".into(),
            severity: PatternSeverity::Warning,
            condition: PatternCondition::CounterSpike {
                counter_name: "total_drops".into(),
                threshold_multiplier: 3.0,
            },
            recommendation: Some("Investigate drops with 'show counter global filter delta yes | match drop'".into()),
        },
    ]
}

/// Get default correlation rules
fn get_default_correlation_rules() -> Vec<CorrelationRule> {
    vec![
        CorrelationRule {
            id: "cpu_sessions".into(),
            name: "CPU-Session Correlation".into(),
            primary_metric: "mp_cpu".into(),
            correlated_metrics: vec!["active_sessions".into(), "session_cps".into()],
            correlation_type: CorrelationType::Positive,
            threshold: 0.7,
        },
        CorrelationRule {
            id: "memory_sessions".into(),
            name: "Memory-Session Correlation".into(),
            primary_metric: "memory_pct".into(),
            correlated_metrics: vec!["active_sessions".into()],
            correlation_type: CorrelationType::Positive,
            threshold: 0.7,
        },
        CorrelationRule {
            id: "drops_throughput".into(),
            name: "Drops-Throughput Correlation".into(),
            primary_metric: "total_drops".into(),
            correlated_metrics: vec!["throughput_kbps".into()],
            correlation_type: CorrelationType::Positive,
            threshold: 0.6,
        },
    ]
}
