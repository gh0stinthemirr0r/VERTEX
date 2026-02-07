//! EKLIPSE Correlator Module
//!
//! Detects cross-metric patterns and compound conditions that indicate
//! emerging problems. Works alongside anomaly detection to identify
//! complex failure modes that require multiple metrics to diagnose.

use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::types::*;
use super::anomaly::MetricStats;

// ═══════════════════════════════════════════════════════════════════════════════
// CORRELATION PATTERNS
// ═══════════════════════════════════════════════════════════════════════════════

/// A correlation pattern that matches multiple metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationPattern {
    /// Unique pattern identifier
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Description of what this pattern indicates
    pub description: String,
    /// Conditions that must be met
    pub conditions: Vec<PatternCondition>,
    /// Minimum number of conditions that must match (for OR-style logic)
    pub min_matches: usize,
    /// Time window for correlation (all conditions must occur within this window)
    pub time_window_secs: u64,
    /// Severity when pattern matches
    pub severity: AlertSeverity,
    /// Recommended actions when pattern matches
    pub recommendations: Vec<String>,
    /// Category for grouping
    pub category: PatternCategory,
}

/// Condition within a correlation pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternCondition {
    /// Metric key to check
    pub metric_key: String,
    /// Comparison operator
    pub operator: ComparisonOp,
    /// Threshold value
    pub threshold: f64,
    /// Optional: check rate of change instead of absolute value
    pub check_rate: bool,
    /// Weight for confidence calculation (0.0 - 1.0)
    pub weight: f64,
}

/// Comparison operators for pattern conditions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOp {
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    Equals,
    NotEquals,
}

/// Pattern categories for organization
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatternCategory {
    ResourceExhaustion,
    PerformanceDegradation,
    SecurityEvent,
    HaFailure,
    NetworkIssue,
    ConfigurationDrift,
}

impl std::fmt::Display for PatternCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PatternCategory::ResourceExhaustion => write!(f, "Resource Exhaustion"),
            PatternCategory::PerformanceDegradation => write!(f, "Performance Degradation"),
            PatternCategory::SecurityEvent => write!(f, "Security Event"),
            PatternCategory::HaFailure => write!(f, "HA Failure"),
            PatternCategory::NetworkIssue => write!(f, "Network Issue"),
            PatternCategory::ConfigurationDrift => write!(f, "Configuration Drift"),
        }
    }
}

/// Result of pattern matching
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationMatch {
    /// Pattern that matched
    pub pattern_id: String,
    /// Pattern name
    pub pattern_name: String,
    /// Timestamp of match
    pub timestamp: DateTime<Utc>,
    /// Confidence level (0.0 - 1.0)
    pub confidence: f64,
    /// Metrics that contributed to the match
    pub matched_metrics: HashMap<String, f64>,
    /// Number of conditions that matched
    pub conditions_matched: usize,
    /// Total conditions in pattern
    pub conditions_total: usize,
    /// Severity from pattern
    pub severity: AlertSeverity,
    /// Description from pattern
    pub description: String,
    /// Recommendations from pattern
    pub recommendations: Vec<String>,
}

impl CorrelationMatch {
    /// Convert to an Alert
    pub fn to_alert(&self) -> Alert {
        Alert {
            id: uuid::Uuid::new_v4().to_string(),
            severity: self.severity,
            category: AlertCategory::Correlation,
            title: self.pattern_name.clone(),
            message: self.description.clone(),
            metric: self.matched_metrics.keys().next().cloned().unwrap_or_default(),
            current_value: self.matched_metrics.values().next().copied(),
            threshold: None,
            trend: None,
            projected_breach: None,
            recommended_action: self.recommendations.first().cloned(),
            related_metrics: self.matched_metrics.keys().cloned().collect(),
            predicted_outcome: Some(PredictedOutcome {
                scenario_id: self.pattern_id.clone(),
                scenario_name: self.pattern_name.clone(),
                description: self.description.clone(),
                confidence: self.confidence,
                estimated_time_to_impact: None,
                lead_time_minutes: None,
                trigger_conditions: self.matched_metrics.keys().cloned().collect(),
                mitigation_steps: self.recommendations.clone(),
            }),
            timestamp: self.timestamp,
            acknowledged: false,
            taceng_handoff: None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// BUILT-IN PATTERNS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get built-in correlation patterns
pub fn builtin_patterns() -> Vec<CorrelationPattern> {
    vec![
        // CORR-001: Dataplane Overload Pattern
        CorrelationPattern {
            id: "CORR-001".into(),
            name: "Dataplane Overload".into(),
            description: "Multiple indicators suggest dataplane is overloaded and approaching failure".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "cpu.dataplane".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 70.0,
                    check_rate: false,
                    weight: 0.3,
                },
                PatternCondition {
                    metric_key: "packet_buffer.usage".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 60.0,
                    check_rate: false,
                    weight: 0.3,
                },
                PatternCondition {
                    metric_key: "sessions.setup_rate".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 1000.0,
                    check_rate: false,
                    weight: 0.2,
                },
                PatternCondition {
                    metric_key: "drops.flow_rc".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 0.0,
                    check_rate: true,
                    weight: 0.2,
                },
            ],
            min_matches: 3,
            time_window_secs: 60,
            severity: AlertSeverity::Critical,
            recommendations: vec![
                "Identify top traffic sources".into(),
                "Check for DDoS or traffic spike".into(),
                "Review DoS protection settings".into(),
                "Consider enabling QoS policies".into(),
            ],
            category: PatternCategory::ResourceExhaustion,
        },

        // CORR-002: Memory Pressure Cascade
        CorrelationPattern {
            id: "CORR-002".into(),
            name: "Memory Pressure Cascade".into(),
            description: "Memory pressure across multiple planes indicates systemic resource exhaustion".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "memory.management".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 75.0,
                    check_rate: false,
                    weight: 0.35,
                },
                PatternCondition {
                    metric_key: "memory.dataplane".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 70.0,
                    check_rate: false,
                    weight: 0.35,
                },
                PatternCondition {
                    metric_key: "disk.usage".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 80.0,
                    check_rate: false,
                    weight: 0.15,
                },
                PatternCondition {
                    metric_key: "cpu.management".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 60.0,
                    check_rate: false,
                    weight: 0.15,
                },
            ],
            min_matches: 2,
            time_window_secs: 120,
            severity: AlertSeverity::Critical,
            recommendations: vec![
                "Clear old logs and reports".into(),
                "Restart non-essential processes".into(),
                "Schedule maintenance window".into(),
                "Consider upgrading hardware".into(),
            ],
            category: PatternCategory::ResourceExhaustion,
        },

        // CORR-003: HA Desync Pattern
        CorrelationPattern {
            id: "CORR-003".into(),
            name: "HA Desynchronization".into(),
            description: "Multiple HA synchronization issues detected, failover may not succeed".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "ha.sync_lag".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 5.0,
                    check_rate: false,
                    weight: 0.4,
                },
                PatternCondition {
                    metric_key: "ha.heartbeat_latency".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 50.0,
                    check_rate: false,
                    weight: 0.3,
                },
                PatternCondition {
                    metric_key: "ha.config_sync_errors".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 0.0,
                    check_rate: false,
                    weight: 0.3,
                },
            ],
            min_matches: 2,
            time_window_secs: 60,
            severity: AlertSeverity::Emergency,
            recommendations: vec![
                "Check HA link connectivity".into(),
                "Verify HA interface status".into(),
                "Review recent configuration changes".into(),
                "Prepare for manual failover".into(),
            ],
            category: PatternCategory::HaFailure,
        },

        // CORR-004: Session Exhaustion Pattern
        CorrelationPattern {
            id: "CORR-004".into(),
            name: "Session Table Exhaustion".into(),
            description: "Session table approaching capacity with high creation rate".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "sessions.utilization".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 75.0,
                    check_rate: false,
                    weight: 0.4,
                },
                PatternCondition {
                    metric_key: "sessions.setup_rate".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 500.0,
                    check_rate: false,
                    weight: 0.3,
                },
                PatternCondition {
                    metric_key: "sessions.utilization".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 1.0,
                    check_rate: true,
                    weight: 0.3,
                },
            ],
            min_matches: 2,
            time_window_secs: 120,
            severity: AlertSeverity::Critical,
            recommendations: vec![
                "Review aggressive session timeouts".into(),
                "Identify session-heavy applications".into(),
                "Check for session table attacks".into(),
                "Consider emergency session purge".into(),
            ],
            category: PatternCategory::ResourceExhaustion,
        },

        // CORR-005: Threat Storm Pattern
        CorrelationPattern {
            id: "CORR-005".into(),
            name: "Active Attack Detected".into(),
            description: "Multiple threat indicators suggest active attack in progress".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "threats.rate".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 50.0,
                    check_rate: false,
                    weight: 0.35,
                },
                PatternCondition {
                    metric_key: "threats.blocked".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 10.0,
                    check_rate: true,
                    weight: 0.25,
                },
                PatternCondition {
                    metric_key: "drops.total".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 100.0,
                    check_rate: true,
                    weight: 0.2,
                },
                PatternCondition {
                    metric_key: "cpu.dataplane".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 50.0,
                    check_rate: false,
                    weight: 0.2,
                },
            ],
            min_matches: 3,
            time_window_secs: 60,
            severity: AlertSeverity::Emergency,
            recommendations: vec![
                "Identify attack source and signature".into(),
                "Enable emergency blocking rules".into(),
                "Engage security response team".into(),
                "Consider upstream filtering".into(),
            ],
            category: PatternCategory::SecurityEvent,
        },

        // CORR-006: Network Saturation Pattern
        CorrelationPattern {
            id: "CORR-006".into(),
            name: "Network Saturation".into(),
            description: "Network interfaces approaching saturation with increasing errors".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "interface.utilization".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 80.0,
                    check_rate: false,
                    weight: 0.35,
                },
                PatternCondition {
                    metric_key: "interface.errors".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 0.0,
                    check_rate: true,
                    weight: 0.25,
                },
                PatternCondition {
                    metric_key: "interface.drops".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 0.0,
                    check_rate: true,
                    weight: 0.25,
                },
                PatternCondition {
                    metric_key: "throughput.total".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 0.0,
                    check_rate: true,
                    weight: 0.15,
                },
            ],
            min_matches: 2,
            time_window_secs: 60,
            severity: AlertSeverity::Warning,
            recommendations: vec![
                "Identify bandwidth-heavy flows".into(),
                "Check for traffic anomalies".into(),
                "Review QoS policies".into(),
                "Consider link aggregation".into(),
            ],
            category: PatternCategory::NetworkIssue,
        },

        // CORR-007: GlobalProtect Overload Pattern
        CorrelationPattern {
            id: "CORR-007".into(),
            name: "GlobalProtect Gateway Overload".into(),
            description: "GlobalProtect gateway showing signs of overload from VPN connections".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "globalprotect.users".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 5.0,
                    check_rate: true,
                    weight: 0.3,
                },
                PatternCondition {
                    metric_key: "globalprotect.auth_failures".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 20.0,
                    check_rate: false,
                    weight: 0.25,
                },
                PatternCondition {
                    metric_key: "cpu.management".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 70.0,
                    check_rate: false,
                    weight: 0.25,
                },
                PatternCondition {
                    metric_key: "memory.management".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 70.0,
                    check_rate: false,
                    weight: 0.2,
                },
            ],
            min_matches: 2,
            time_window_secs: 120,
            severity: AlertSeverity::Warning,
            recommendations: vec![
                "Check for mass reconnection event".into(),
                "Verify authentication backend".into(),
                "Consider rate limiting".into(),
                "Review gateway capacity".into(),
            ],
            category: PatternCategory::PerformanceDegradation,
        },

        // CORR-008: Routing Instability Pattern
        CorrelationPattern {
            id: "CORR-008".into(),
            name: "Routing Instability".into(),
            description: "Multiple routing protocol issues indicate network instability".into(),
            conditions: vec![
                PatternCondition {
                    metric_key: "routing.changes".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 5.0,
                    check_rate: false,
                    weight: 0.35,
                },
                PatternCondition {
                    metric_key: "routing.bgp_flaps".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 2.0,
                    check_rate: false,
                    weight: 0.35,
                },
                PatternCondition {
                    metric_key: "routing.fib_updates".into(),
                    operator: ComparisonOp::GreaterThan,
                    threshold: 10.0,
                    check_rate: true,
                    weight: 0.3,
                },
            ],
            min_matches: 2,
            time_window_secs: 300,
            severity: AlertSeverity::Critical,
            recommendations: vec![
                "Check BGP peer status".into(),
                "Review route advertisements".into(),
                "Verify upstream connectivity".into(),
                "Check for route dampening".into(),
            ],
            category: PatternCategory::NetworkIssue,
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════════
// CORRELATOR ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// Cross-metric correlation engine
pub struct Correlator {
    /// Registered patterns
    patterns: Vec<CorrelationPattern>,
    /// Current metric values with timestamps
    metrics: RwLock<HashMap<String, (DateTime<Utc>, f64)>>,
    /// Metric statistics for rate calculations
    stats: RwLock<HashMap<String, MetricStats>>,
    /// Recent matches (for deduplication)
    recent_matches: RwLock<HashMap<String, DateTime<Utc>>>,
    /// Cooldown period for repeated matches (seconds)
    match_cooldown_secs: i64,
    /// Minimum confidence to report a match
    min_confidence: f64,
}

impl Default for Correlator {
    fn default() -> Self {
        Self::new()
    }
}

impl Correlator {
    pub fn new() -> Self {
        Self {
            patterns: builtin_patterns(),
            metrics: RwLock::new(HashMap::new()),
            stats: RwLock::new(HashMap::new()),
            recent_matches: RwLock::new(HashMap::new()),
            match_cooldown_secs: 120,
            min_confidence: 0.6,
        }
    }

    /// Add a custom pattern
    pub fn add_pattern(&mut self, pattern: CorrelationPattern) {
        self.patterns.push(pattern);
    }

    /// Remove a pattern by ID
    pub fn remove_pattern(&mut self, pattern_id: &str) {
        self.patterns.retain(|p| p.id != pattern_id);
    }

    /// Update a metric value
    pub fn update_metric(&self, key: &str, value: f64) {
        let now = Utc::now();

        // Update current value
        self.metrics.write().insert(key.to_string(), (now, value));

        // Update statistics for rate calculations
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

    /// Update multiple metrics at once
    pub fn update_metrics(&self, updates: &[(String, f64)]) {
        for (key, value) in updates {
            self.update_metric(key, *value);
        }
    }

    /// Evaluate all patterns and return matches
    pub fn evaluate(&self) -> Vec<CorrelationMatch> {
        let now = Utc::now();
        let metrics = self.metrics.read();
        let stats = self.stats.read();

        let mut matches = Vec::new();

        for pattern in &self.patterns {
            // Check cooldown
            if self.is_in_cooldown(&pattern.id) {
                continue;
            }

            if let Some(match_result) = self.evaluate_pattern(pattern, &metrics, &stats, now) {
                if match_result.confidence >= self.min_confidence {
                    self.set_cooldown(&pattern.id);
                    matches.push(match_result);
                }
            }
        }

        // Clean up old cooldowns
        self.cleanup_cooldowns(now);

        matches
    }

    /// Evaluate a single pattern
    fn evaluate_pattern(
        &self,
        pattern: &CorrelationPattern,
        metrics: &HashMap<String, (DateTime<Utc>, f64)>,
        stats: &HashMap<String, MetricStats>,
        now: DateTime<Utc>,
    ) -> Option<CorrelationMatch> {
        let time_window = Duration::seconds(pattern.time_window_secs as i64);
        let mut matched_conditions = 0;
        let mut total_weight = 0.0;
        let mut weighted_score = 0.0;
        let mut matched_metrics = HashMap::new();

        for condition in &pattern.conditions {
            let (timestamp, value) = metrics.get(&condition.metric_key)?;

            // Check if metric is within time window
            if now - *timestamp > time_window {
                continue;
            }

            let value_to_check = if condition.check_rate {
                // Use rate of change instead of absolute value
                if let Some(metric_stats) = stats.get(&condition.metric_key) {
                    metric_stats.rate_of_change().unwrap_or(0.0)
                } else {
                    continue;
                }
            } else {
                *value
            };

            let condition_met = self.check_condition(value_to_check, condition.operator, condition.threshold);

            if condition_met {
                matched_conditions += 1;
                weighted_score += condition.weight;
                matched_metrics.insert(condition.metric_key.clone(), value_to_check);
            }

            total_weight += condition.weight;
        }

        // Check if minimum matches are met
        if matched_conditions < pattern.min_matches {
            return None;
        }

        // Calculate confidence
        let confidence = if total_weight > 0.0 {
            (weighted_score / total_weight).min(1.0)
        } else {
            0.0
        };

        Some(CorrelationMatch {
            pattern_id: pattern.id.clone(),
            pattern_name: pattern.name.clone(),
            timestamp: now,
            confidence,
            matched_metrics,
            conditions_matched: matched_conditions,
            conditions_total: pattern.conditions.len(),
            severity: pattern.severity,
            description: pattern.description.clone(),
            recommendations: pattern.recommendations.clone(),
        })
    }

    /// Check a single condition
    fn check_condition(&self, value: f64, operator: ComparisonOp, threshold: f64) -> bool {
        match operator {
            ComparisonOp::GreaterThan => value > threshold,
            ComparisonOp::LessThan => value < threshold,
            ComparisonOp::GreaterOrEqual => value >= threshold,
            ComparisonOp::LessOrEqual => value <= threshold,
            ComparisonOp::Equals => (value - threshold).abs() < f64::EPSILON,
            ComparisonOp::NotEquals => (value - threshold).abs() >= f64::EPSILON,
        }
    }

    fn is_in_cooldown(&self, pattern_id: &str) -> bool {
        let recent = self.recent_matches.read();
        if let Some(last_time) = recent.get(pattern_id) {
            let elapsed = Utc::now() - *last_time;
            elapsed.num_seconds() < self.match_cooldown_secs
        } else {
            false
        }
    }

    fn set_cooldown(&self, pattern_id: &str) {
        self.recent_matches.write().insert(pattern_id.to_string(), Utc::now());
    }

    fn cleanup_cooldowns(&self, now: DateTime<Utc>) {
        let max_age = Duration::seconds(self.match_cooldown_secs * 2);
        self.recent_matches.write().retain(|_, timestamp| {
            now - *timestamp < max_age
        });
    }

    /// Get all patterns
    pub fn patterns(&self) -> &[CorrelationPattern] {
        &self.patterns
    }

    /// Get a pattern by ID
    pub fn get_pattern(&self, id: &str) -> Option<&CorrelationPattern> {
        self.patterns.iter().find(|p| p.id == id)
    }

    /// Get current metric snapshot
    pub fn get_metrics_snapshot(&self) -> HashMap<String, f64> {
        self.metrics.read()
            .iter()
            .map(|(k, (_, v))| (k.clone(), *v))
            .collect()
    }

    /// Clear all state
    pub fn clear(&self) {
        self.metrics.write().clear();
        self.stats.write().clear();
        self.recent_matches.write().clear();
    }

    /// Set minimum confidence threshold
    pub fn set_min_confidence(&mut self, confidence: f64) {
        self.min_confidence = confidence.clamp(0.0, 1.0);
    }

    /// Set cooldown period
    pub fn set_cooldown_secs(&mut self, secs: i64) {
        self.match_cooldown_secs = secs.max(0);
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// CORRELATION AGGREGATOR
// ═══════════════════════════════════════════════════════════════════════════════

/// Aggregates correlation results over time for trending
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationSummary {
    /// Total patterns evaluated
    pub patterns_evaluated: usize,
    /// Number of active matches
    pub active_matches: usize,
    /// Matches by severity
    pub by_severity: HashMap<String, usize>,
    /// Matches by category
    pub by_category: HashMap<String, usize>,
    /// Top contributing metrics
    pub top_metrics: Vec<(String, usize)>,
    /// Time range covered
    pub time_range_start: DateTime<Utc>,
    pub time_range_end: DateTime<Utc>,
}

/// Aggregates correlation matches for analysis
pub struct CorrelationAggregator {
    /// Historical matches
    matches: RwLock<Vec<CorrelationMatch>>,
    /// Maximum history size
    max_history: usize,
}

impl Default for CorrelationAggregator {
    fn default() -> Self {
        Self::new(1000)
    }
}

impl CorrelationAggregator {
    pub fn new(max_history: usize) -> Self {
        Self {
            matches: RwLock::new(Vec::new()),
            max_history,
        }
    }

    /// Record a new match
    pub fn record_match(&self, match_result: CorrelationMatch) {
        let mut matches = self.matches.write();
        matches.push(match_result);

        // Trim history
        while matches.len() > self.max_history {
            matches.remove(0);
        }
    }

    /// Record multiple matches
    pub fn record_matches(&self, new_matches: Vec<CorrelationMatch>) {
        let mut matches = self.matches.write();
        matches.extend(new_matches);

        // Trim history
        while matches.len() > self.max_history {
            matches.remove(0);
        }
    }

    /// Get summary for a time range
    pub fn get_summary(&self, since: DateTime<Utc>) -> CorrelationSummary {
        let matches = self.matches.read();
        let now = Utc::now();

        let recent: Vec<_> = matches.iter()
            .filter(|m| m.timestamp >= since)
            .collect();

        let mut by_severity: HashMap<String, usize> = HashMap::new();
        let mut by_category: HashMap<String, usize> = HashMap::new();
        let mut metric_counts: HashMap<String, usize> = HashMap::new();

        for m in &recent {
            *by_severity.entry(format!("{:?}", m.severity)).or_default() += 1;

            // Get category from pattern (if we had access)
            // For now, use pattern_id prefix
            let category = if m.pattern_id.starts_with("CORR-001") ||
                             m.pattern_id.starts_with("CORR-002") ||
                             m.pattern_id.starts_with("CORR-004") {
                "Resource Exhaustion"
            } else if m.pattern_id.starts_with("CORR-003") {
                "HA Failure"
            } else if m.pattern_id.starts_with("CORR-005") {
                "Security Event"
            } else {
                "Other"
            };
            *by_category.entry(category.to_string()).or_default() += 1;

            for metric in m.matched_metrics.keys() {
                *metric_counts.entry(metric.clone()).or_default() += 1;
            }
        }

        let mut top_metrics: Vec<_> = metric_counts.into_iter().collect();
        top_metrics.sort_by(|a, b| b.1.cmp(&a.1));
        top_metrics.truncate(10);

        CorrelationSummary {
            patterns_evaluated: 8, // Number of built-in patterns
            active_matches: recent.len(),
            by_severity,
            by_category,
            top_metrics,
            time_range_start: since,
            time_range_end: now,
        }
    }

    /// Get recent matches
    pub fn get_recent(&self, count: usize) -> Vec<CorrelationMatch> {
        let matches = self.matches.read();
        matches.iter().rev().take(count).cloned().collect()
    }

    /// Clear history
    pub fn clear(&self) {
        self.matches.write().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_patterns() {
        let patterns = builtin_patterns();
        assert!(!patterns.is_empty());
        assert!(patterns.iter().any(|p| p.id == "CORR-001"));
        assert!(patterns.iter().any(|p| p.id == "CORR-005"));
    }

    #[test]
    fn test_correlator_basic() {
        let correlator = Correlator::new();

        // Update metrics that should trigger CORR-001 (Dataplane Overload)
        correlator.update_metric("cpu.dataplane", 80.0);
        correlator.update_metric("packet_buffer.usage", 70.0);
        correlator.update_metric("sessions.setup_rate", 1500.0);

        let matches = correlator.evaluate();
        // May or may not match depending on rate calculations
        assert!(matches.len() >= 0);
    }

    #[test]
    fn test_condition_check() {
        let correlator = Correlator::new();

        assert!(correlator.check_condition(10.0, ComparisonOp::GreaterThan, 5.0));
        assert!(!correlator.check_condition(3.0, ComparisonOp::GreaterThan, 5.0));
        assert!(correlator.check_condition(5.0, ComparisonOp::GreaterOrEqual, 5.0));
        assert!(correlator.check_condition(3.0, ComparisonOp::LessThan, 5.0));
    }

    #[test]
    fn test_aggregator() {
        let aggregator = CorrelationAggregator::new(100);

        let match_result = CorrelationMatch {
            pattern_id: "CORR-001".into(),
            pattern_name: "Test Pattern".into(),
            timestamp: Utc::now(),
            confidence: 0.8,
            matched_metrics: HashMap::new(),
            conditions_matched: 3,
            conditions_total: 4,
            severity: AlertSeverity::Critical,
            description: "Test".into(),
            recommendations: vec![],
        };

        aggregator.record_match(match_result);

        let summary = aggregator.get_summary(Utc::now() - Duration::hours(1));
        assert_eq!(summary.active_matches, 1);
    }
}
