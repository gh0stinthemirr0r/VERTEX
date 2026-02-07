//! OMNNIS Warning System
//!
//! Multi-tier early warning system with escalation and notifications.

use crate::eklipse::omnnis::types::*;
use chrono::{Duration, Utc};
use std::collections::HashMap;
use uuid::Uuid;

/// Warning evaluator configuration
#[derive(Debug, Clone)]
pub struct WarningConfig {
    /// Advisory threshold (Tier 1)
    pub advisory_threshold: f64,
    /// Warning threshold (Tier 2)
    pub warning_threshold: f64,
    /// Critical threshold (Tier 3)
    pub critical_threshold: f64,
    /// Emergency threshold (Tier 4)
    pub emergency_threshold: f64,
    /// Auto-escalation delay
    pub escalation_delay: Duration,
    /// Whether higher values are worse
    pub higher_is_worse: bool,
}

impl Default for WarningConfig {
    fn default() -> Self {
        Self {
            advisory_threshold: 60.0,
            warning_threshold: 70.0,
            critical_threshold: 85.0,
            emergency_threshold: 95.0,
            escalation_delay: Duration::minutes(5),
            higher_is_worse: true,
        }
    }
}

/// Warning Evaluator
///
/// Evaluates metrics against thresholds to generate warnings.
pub struct WarningEvaluator {
    /// Per-metric configurations
    configs: HashMap<String, WarningConfig>,
    /// Default configuration
    default_config: WarningConfig,
}

impl Default for WarningEvaluator {
    fn default() -> Self {
        Self {
            configs: HashMap::new(),
            default_config: WarningConfig::default(),
        }
    }
}

impl WarningEvaluator {
    /// Create a new warning evaluator
    pub fn new() -> Self {
        Self::default()
    }

    /// Set configuration for a specific metric
    pub fn set_config(&mut self, metric_name: &str, config: WarningConfig) {
        self.configs.insert(metric_name.to_string(), config);
    }

    /// Evaluate a metric and return warning if thresholds are breached
    pub fn evaluate(&self, snapshot: &MetricSnapshot) -> Option<EarlyWarning> {
        let value = match &snapshot.value {
            MetricValue::Number(n) => *n,
            MetricValue::Integer(n) => *n as f64,
            _ => return None,
        };

        let config = self.configs
            .get(&snapshot.name)
            .unwrap_or(&self.default_config);

        let tier = self.determine_tier(value, config);

        tier.map(|tier| self.create_warning(snapshot, tier, value, config))
    }

    /// Determine warning tier based on value
    fn determine_tier(&self, value: f64, config: &WarningConfig) -> Option<WarningTier> {
        if config.higher_is_worse {
            if value >= config.emergency_threshold {
                Some(WarningTier::Emergency)
            } else if value >= config.critical_threshold {
                Some(WarningTier::Critical)
            } else if value >= config.warning_threshold {
                Some(WarningTier::Warning)
            } else if value >= config.advisory_threshold {
                Some(WarningTier::Advisory)
            } else {
                None
            }
        } else {
            // Lower is worse (e.g., disk space remaining)
            if value <= config.emergency_threshold {
                Some(WarningTier::Emergency)
            } else if value <= config.critical_threshold {
                Some(WarningTier::Critical)
            } else if value <= config.warning_threshold {
                Some(WarningTier::Warning)
            } else if value <= config.advisory_threshold {
                Some(WarningTier::Advisory)
            } else {
                None
            }
        }
    }

    /// Create a warning from evaluation
    fn create_warning(
        &self,
        snapshot: &MetricSnapshot,
        tier: WarningTier,
        value: f64,
        config: &WarningConfig,
    ) -> EarlyWarning {
        let now = Utc::now();

        let title = format!(
            "{} {} threshold breached",
            snapshot.name,
            match tier {
                WarningTier::Advisory => "advisory",
                WarningTier::Warning => "warning",
                WarningTier::Critical => "critical",
                WarningTier::Emergency => "emergency",
            }
        );

        let description = format!(
            "{} is at {:.1}{} which exceeds the {} threshold of {:.1}{}",
            snapshot.name,
            value,
            snapshot.unit,
            match tier {
                WarningTier::Advisory => "advisory",
                WarningTier::Warning => "warning",
                WarningTier::Critical => "critical",
                WarningTier::Emergency => "emergency",
            },
            match tier {
                WarningTier::Advisory => config.advisory_threshold,
                WarningTier::Warning => config.warning_threshold,
                WarningTier::Critical => config.critical_threshold,
                WarningTier::Emergency => config.emergency_threshold,
            },
            snapshot.unit
        );

        let recommended_actions = self.get_recommended_actions(&snapshot.name, tier);
        let diagnostic_commands = self.get_diagnostic_commands(&snapshot.name);

        EarlyWarning {
            id: Uuid::new_v4().to_string(),
            tier,
            title,
            description,
            category: snapshot.category,
            trigger_metric: snapshot.clone(),
            correlated_metrics: vec![],
            matched_pattern: None,
            time_to_impact: None,
            recommended_actions,
            diagnostic_commands,
            references: vec![],
            raised_at: now,
            updated_at: now,
            acknowledged: false,
            acknowledged_by: None,
            acknowledged_at: None,
        }
    }

    /// Get recommended actions for a metric
    fn get_recommended_actions(&self, metric_name: &str, tier: WarningTier) -> Vec<String> {
        let base_actions = match metric_name {
            name if name.contains("cpu") => vec![
                "Review running processes for high CPU usage".to_string(),
                "Check for commit/log operations in progress".to_string(),
                "Verify no threat prevention resource exhaustion".to_string(),
            ],
            name if name.contains("memory") => vec![
                "Check for memory leaks in system processes".to_string(),
                "Review session table utilization".to_string(),
                "Consider clearing old logs if applicable".to_string(),
            ],
            name if name.contains("session") => vec![
                "Review session table for zombie sessions".to_string(),
                "Check for DDoS or session flooding".to_string(),
                "Verify PBP is not triggering".to_string(),
            ],
            name if name.contains("pbp") || name.contains("buffer") => vec![
                "Review packet buffer utilization".to_string(),
                "Check for ingress backlog issues".to_string(),
                "Consider enabling PBP if not already active".to_string(),
                "Review counter global for drop patterns".to_string(),
            ],
            _ => vec!["Monitor the metric for continued changes".to_string()],
        };

        if tier >= WarningTier::Critical {
            let mut actions = base_actions;
            actions.insert(0, "Consider engaging TAC support".to_string());
            actions
        } else {
            base_actions
        }
    }

    /// Get diagnostic commands for a metric
    fn get_diagnostic_commands(&self, metric_name: &str) -> Vec<String> {
        match metric_name {
            name if name.contains("cpu") => vec![
                "show system resources".to_string(),
                "show running resource-monitor second last 10".to_string(),
                "show system software status".to_string(),
            ],
            name if name.contains("memory") => vec![
                "show system resources".to_string(),
                "show session info".to_string(),
                "show system disk-space".to_string(),
            ],
            name if name.contains("session") => vec![
                "show session info".to_string(),
                "show session meter".to_string(),
                "show session packet-buffer-protection".to_string(),
            ],
            name if name.contains("pbp") || name.contains("buffer") => vec![
                "show session packet-buffer-protection".to_string(),
                "show counter global filter delta yes | match pktbuf".to_string(),
                "show running resource-monitor ingress-backlogs".to_string(),
            ],
            _ => vec!["show system info".to_string()],
        }
    }
}

/// Escalation Manager
///
/// Handles automatic escalation of warnings based on duration.
pub struct EscalationManager {
    /// Escalation delays per tier
    tier_delays: HashMap<WarningTier, Duration>,
}

impl Default for EscalationManager {
    fn default() -> Self {
        let mut tier_delays = HashMap::new();
        tier_delays.insert(WarningTier::Advisory, Duration::minutes(15));
        tier_delays.insert(WarningTier::Warning, Duration::minutes(10));
        tier_delays.insert(WarningTier::Critical, Duration::minutes(5));

        Self { tier_delays }
    }
}

impl EscalationManager {
    /// Check if a warning should be escalated
    pub fn should_escalate(&self, warning: &EarlyWarning) -> Option<WarningTier> {
        if warning.acknowledged {
            return None;
        }

        if warning.tier == WarningTier::Emergency {
            return None; // Already at max tier
        }

        let delay = self.tier_delays.get(&warning.tier)?;
        let elapsed = Utc::now() - warning.raised_at;

        if elapsed > *delay {
            Some(match warning.tier {
                WarningTier::Advisory => WarningTier::Warning,
                WarningTier::Warning => WarningTier::Critical,
                WarningTier::Critical => WarningTier::Emergency,
                WarningTier::Emergency => WarningTier::Emergency,
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_warning_evaluation() {
        let evaluator = WarningEvaluator::new();

        let snapshot = MetricSnapshot {
            name: "cpu_usage".to_string(),
            category: MetricCategory::System,
            value: MetricValue::Number(75.0),
            unit: "%".to_string(),
            timestamp: Utc::now(),
            trend: None,
            delta: None,
            warning_level: None,
        };

        let warning = evaluator.evaluate(&snapshot);
        assert!(warning.is_some());
        assert_eq!(warning.unwrap().tier, WarningTier::Warning);
    }

    #[test]
    fn test_no_warning_below_threshold() {
        let evaluator = WarningEvaluator::new();

        let snapshot = MetricSnapshot {
            name: "cpu_usage".to_string(),
            category: MetricCategory::System,
            value: MetricValue::Number(50.0),
            unit: "%".to_string(),
            timestamp: Utc::now(),
            trend: None,
            delta: None,
            warning_level: None,
        };

        let warning = evaluator.evaluate(&snapshot);
        assert!(warning.is_none());
    }

    #[test]
    fn test_tier_ordering() {
        assert!(WarningTier::Emergency > WarningTier::Critical);
        assert!(WarningTier::Critical > WarningTier::Warning);
        assert!(WarningTier::Warning > WarningTier::Advisory);
    }
}
