//! OVERWATCH Failure Signature Matcher
//!
//! Matches known failure patterns against telemetry data:
//! - Pre-defined PAN-OS issue signatures (SIG-001 through SIG-010)
//! - Multi-condition pattern matching
//! - Cross-metric correlation for pattern detection
//! - Auto-response suggestions

use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::types::*;

// ═══════════════════════════════════════════════════════════════════════════════
// SIGNATURE DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// A failure signature pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureSignature {
    /// Unique identifier (e.g., SIG-001)
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Detailed description of what this pattern indicates
    pub description: String,
    /// Conditions that must all be true for the pattern to match
    pub conditions: Vec<SignatureCondition>,
    /// How conditions are combined
    pub logic: ConditionLogic,
    /// What this pattern indicates (e.g., known PAN-OS bug)
    pub indicates: String,
    /// Severity when matched
    pub severity: AlertSeverity,
    /// Category for grouping
    pub category: SignatureCategory,
    /// Suggested automatic response
    pub auto_response: Option<AutoResponse>,
    /// Reference (e.g., PAN-221428)
    pub reference: Option<String>,
    /// Applicable PAN-OS versions
    pub affected_versions: Vec<String>,
    /// Whether this signature is enabled
    pub enabled: bool,
}

/// Category of failure signatures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureCategory {
    PacketBuffer,
    HighAvailability,
    Resource,
    Configuration,
    Hardware,
    Security,
    Routing,
    GlobalProtect,
    Software,
}

/// Condition within a signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureCondition {
    /// Type of condition
    pub condition_type: SignatureConditionType,
    /// Description of this condition
    pub description: String,
}

/// Types of conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "params")]
#[serde(rename_all = "snake_case")]
pub enum SignatureConditionType {
    /// Metric is above threshold
    MetricAbove { metric: String, threshold: f64 },
    /// Metric is below threshold
    MetricBelow { metric: String, threshold: f64 },
    /// Metric rate of change exceeds threshold
    MetricRateOfChange { metric: String, threshold: f64, rising: bool },
    /// Metric is stable (not changing significantly)
    MetricStable { metric: String, variance_threshold: f64 },
    /// Counter is increasing
    CounterIncreasing { counter: String, min_delta: f64 },
    /// Counter is spiking (sudden increase)
    CounterSpiking { counter: String, z_score_threshold: f64 },
    /// Two metrics are correlated
    MetricsCorrelated { metric_a: String, metric_b: String, threshold: f64 },
    /// Log message matches pattern
    LogPatternMatch { pattern: String },
    /// Event occurred recently
    EventOccurred { event_type: String, within_minutes: u32 },
    /// HA state is specific value
    HaState { expected_state: String },
    /// Version matches pattern
    VersionMatch { pattern: String },
}

/// How to combine conditions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionLogic {
    /// All conditions must be true
    All,
    /// Any condition can be true
    Any,
    /// At least N conditions must be true
    AtLeast(usize),
}

/// Suggested automatic response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoResponse {
    /// Action type
    pub action: ResponseAction,
    /// Description of the response
    pub description: String,
    /// Commands to suggest/execute
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseAction {
    /// Suggest manual investigation
    Investigate,
    /// Suggest specific command
    SuggestCommand,
    /// Create alert
    Alert,
    /// Log for later analysis
    Log,
    /// Suggest reboot window
    SuggestRestart,
    /// Compare with HA peer
    CompareHaPeer,
}

// ═══════════════════════════════════════════════════════════════════════════════
// BUILT-IN SIGNATURES
// ═══════════════════════════════════════════════════════════════════════════════

/// Get all built-in failure signatures
pub fn builtin_signatures() -> Vec<FailureSignature> {
    vec![
        // SIG-001: Buffer leak (known PAN-OS bug)
        FailureSignature {
            id: "SIG-001".into(),
            name: "Packet Buffer Leak".into(),
            description: "PBP activations with rising buffer usage but stable session count indicates a known buffer leak bug".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::EventOccurred {
                        event_type: "pbp_activation".into(),
                        within_minutes: 10,
                    },
                    description: "PBP activated recently".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricRateOfChange {
                        metric: "buffer.utilization".into(),
                        threshold: 0.5,
                        rising: true,
                    },
                    description: "Buffer utilization is rising".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricStable {
                        metric: "sessions.current".into(),
                        variance_threshold: 0.1,
                    },
                    description: "Session count is stable".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Known PAN-OS buffer leak bug (PAN-221428)".into(),
            severity: AlertSeverity::Critical,
            category: SignatureCategory::PacketBuffer,
            auto_response: Some(AutoResponse {
                action: ResponseAction::SuggestRestart,
                description: "Schedule maintenance window for dataplane restart".into(),
                commands: vec![
                    "request restart dataplane".into(),
                ],
            }),
            reference: Some("PAN-221428".into()),
            affected_versions: vec!["10.1.*".into(), "10.2.0-10.2.3".into()],
            enabled: true,
        },

        // SIG-002: HA config sync failure
        FailureSignature {
            id: "SIG-002".into(),
            name: "HA Config Sync Failure".into(),
            description: "Config sync percentage dropping while config changes are detected".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricBelow {
                        metric: "ha.config_sync_percent".into(),
                        threshold: 99.0,
                    },
                    description: "Config sync below 99%".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::EventOccurred {
                        event_type: "config_change".into(),
                        within_minutes: 30,
                    },
                    description: "Config change occurred recently".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "HA configuration sync failure - split-brain risk".into(),
            severity: AlertSeverity::Critical,
            category: SignatureCategory::HighAvailability,
            auto_response: Some(AutoResponse {
                action: ResponseAction::CompareHaPeer,
                description: "Compare running config with HA peer".into(),
                commands: vec![
                    "show high-availability state".into(),
                    "show high-availability running-config diff".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-003: Policy misconfiguration (flow_rc_drop)
        FailureSignature {
            id: "SIG-003".into(),
            name: "Policy Misconfiguration".into(),
            description: "flow_rc_drop counter spiking while session rate is flat".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterSpiking {
                        counter: "flow_rc_drop".into(),
                        z_score_threshold: 2.5,
                    },
                    description: "flow_rc_drop counter spiking".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricStable {
                        metric: "sessions.rate".into(),
                        variance_threshold: 0.2,
                    },
                    description: "Session rate is stable".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Policy misconfiguration or zone mismatch causing drops".into(),
            severity: AlertSeverity::Warning,
            category: SignatureCategory::Configuration,
            auto_response: Some(AutoResponse {
                action: ResponseAction::SuggestCommand,
                description: "Check denied traffic and zone configuration".into(),
                commands: vec![
                    "show counter global filter delta yes | match flow_rc".into(),
                    "show system log traffic | match denied".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-004: Session distribution imbalance
        FailureSignature {
            id: "SIG-004".into(),
            name: "Session Distribution Imbalance".into(),
            description: "Single DP core at high CPU while others are idle".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricAbove {
                        metric: "cpu.dataplane.max_core".into(),
                        threshold: 90.0,
                    },
                    description: "At least one DP core above 90%".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricBelow {
                        metric: "cpu.dataplane.min_core".into(),
                        threshold: 30.0,
                    },
                    description: "At least one DP core below 30%".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Session distribution policy causing load imbalance".into(),
            severity: AlertSeverity::Warning,
            category: SignatureCategory::Resource,
            auto_response: Some(AutoResponse {
                action: ResponseAction::Investigate,
                description: "Review session distribution policy".into(),
                commands: vec![
                    "show running resource-monitor second last 30".into(),
                    "show session distribution".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-005: DDoS or scan activity
        FailureSignature {
            id: "SIG-005".into(),
            name: "DDoS/Scan Activity".into(),
            description: "tcp_drop and flow_dos counters rising together".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterIncreasing {
                        counter: "tcp_drop".into(),
                        min_delta: 100.0,
                    },
                    description: "tcp_drop counter increasing".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterIncreasing {
                        counter: "flow_dos".into(),
                        min_delta: 50.0,
                    },
                    description: "flow_dos counter increasing".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Possible DDoS attack or port scan activity".into(),
            severity: AlertSeverity::Warning,
            category: SignatureCategory::Security,
            auto_response: Some(AutoResponse {
                action: ResponseAction::SuggestCommand,
                description: "Check threat logs for attack patterns".into(),
                commands: vec![
                    "show counter global filter delta yes | match tcp_drop\\|flow_dos".into(),
                    "show system log threat | match flood\\|scan".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-006: Physical layer issue
        FailureSignature {
            id: "SIG-006".into(),
            name: "Physical Layer Issue".into(),
            description: "Interface CRC errors with increasing drops".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterIncreasing {
                        counter: "interface.crc_errors".into(),
                        min_delta: 10.0,
                    },
                    description: "CRC errors increasing".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterIncreasing {
                        counter: "interface.drops".into(),
                        min_delta: 50.0,
                    },
                    description: "Interface drops increasing".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Physical layer issue (cable/SFP problem)".into(),
            severity: AlertSeverity::Critical,
            category: SignatureCategory::Hardware,
            auto_response: Some(AutoResponse {
                action: ResponseAction::Alert,
                description: "Check physical connectivity on affected interface".into(),
                commands: vec![
                    "show interface all".into(),
                    "show system state filter interface".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-007: Authentication server issue
        FailureSignature {
            id: "SIG-007".into(),
            name: "Authentication Server Issue".into(),
            description: "GP auth failures spiking with LDAP timeouts".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterSpiking {
                        counter: "gp.auth_failures".into(),
                        z_score_threshold: 2.0,
                    },
                    description: "GP auth failures spiking".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::LogPatternMatch {
                        pattern: "(?i)ldap.*timeout|radius.*timeout".into(),
                    },
                    description: "LDAP/RADIUS timeout in logs".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Authentication server connectivity issue".into(),
            severity: AlertSeverity::Warning,
            category: SignatureCategory::GlobalProtect,
            auto_response: Some(AutoResponse {
                action: ResponseAction::SuggestCommand,
                description: "Check authentication server connectivity".into(),
                commands: vec![
                    "test authentication".into(),
                    "show global-protect-gateway statistics".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-008: Software crash loop
        FailureSignature {
            id: "SIG-008".into(),
            name: "Software Crash Loop".into(),
            description: "Crashlog file size increasing".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricRateOfChange {
                        metric: "crashlog.size".into(),
                        threshold: 0.0,
                        rising: true,
                    },
                    description: "Crashlog size increasing".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Software crash loop detected".into(),
            severity: AlertSeverity::Emergency,
            category: SignatureCategory::Software,
            auto_response: Some(AutoResponse {
                action: ResponseAction::Alert,
                description: "Check crashlog and known bugs for PAN-OS version".into(),
                commands: vec![
                    "less mp-log crashlog".into(),
                    "show system info".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-009: Memory leak
        FailureSignature {
            id: "SIG-009".into(),
            name: "Memory Leak".into(),
            description: "Memory utilization climbing without session growth".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricRateOfChange {
                        metric: "memory.utilization".into(),
                        threshold: 0.1,
                        rising: true,
                    },
                    description: "Memory utilization rising".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricStable {
                        metric: "sessions.current".into(),
                        variance_threshold: 0.1,
                    },
                    description: "Session count is stable".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Memory leak (possible PAN-OS bug)".into(),
            severity: AlertSeverity::Warning,
            category: SignatureCategory::Software,
            auto_response: Some(AutoResponse {
                action: ResponseAction::Investigate,
                description: "Check known bugs for this PAN-OS version".into(),
                commands: vec![
                    "show system resources".into(),
                    "show running resource-monitor hour last 24".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },

        // SIG-010: Routing instability
        FailureSignature {
            id: "SIG-010".into(),
            name: "Routing Instability".into(),
            description: "BGP/OSPF neighbor flaps with interface errors".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::EventOccurred {
                        event_type: "routing_flap".into(),
                        within_minutes: 15,
                    },
                    description: "Routing neighbor flap detected".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::CounterIncreasing {
                        counter: "interface.errors".into(),
                        min_delta: 10.0,
                    },
                    description: "Interface errors increasing".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Routing instability from L1/L2 issue".into(),
            severity: AlertSeverity::Critical,
            category: SignatureCategory::Routing,
            auto_response: Some(AutoResponse {
                action: ResponseAction::SuggestCommand,
                description: "Correlate interface status with routing neighbors".into(),
                commands: vec![
                    "show routing protocol bgp peer".into(),
                    "show routing protocol ospf neighbor".into(),
                    "show interface all".into(),
                ],
            }),
            reference: None,
            affected_versions: vec![],
            enabled: true,
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════════
// SIGNATURE MATCH RESULT
// ═══════════════════════════════════════════════════════════════════════════════

/// Result of a signature match
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureMatch {
    pub signature_id: String,
    pub signature_name: String,
    pub matched_at: DateTime<Utc>,
    pub severity: AlertSeverity,
    pub indicates: String,
    pub matched_conditions: Vec<MatchedCondition>,
    pub auto_response: Option<AutoResponse>,
    pub reference: Option<String>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedCondition {
    pub description: String,
    pub current_value: Option<f64>,
    pub threshold: Option<f64>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// SIGNATURE MATCHER
// ═══════════════════════════════════════════════════════════════════════════════

/// Telemetry context for signature matching
#[derive(Debug, Clone, Default)]
pub struct TelemetryContext {
    /// Current metric values
    pub metrics: HashMap<String, f64>,
    /// Counter deltas (current - previous)
    pub counter_deltas: HashMap<String, f64>,
    /// Counter z-scores
    pub counter_z_scores: HashMap<String, f64>,
    /// Metric rates of change
    pub metric_rates: HashMap<String, f64>,
    /// Metric variances
    pub metric_variances: HashMap<String, f64>,
    /// Recent events
    pub recent_events: Vec<RecentEvent>,
    /// Recent log messages
    pub recent_logs: Vec<String>,
    /// HA state
    pub ha_state: Option<String>,
    /// PAN-OS version
    pub version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RecentEvent {
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
}

/// Signature matcher engine
pub struct SignatureMatcher {
    signatures: RwLock<Vec<FailureSignature>>,
    /// Recent matches (for deduplication)
    recent_matches: RwLock<HashMap<String, DateTime<Utc>>>,
    /// Cooldown period for re-matching same signature (seconds)
    cooldown_secs: i64,
    /// Statistics
    stats: RwLock<MatcherStats>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatcherStats {
    pub evaluations: u64,
    pub matches: u64,
    pub signatures_enabled: usize,
}

impl SignatureMatcher {
    pub fn new() -> Self {
        Self {
            signatures: RwLock::new(builtin_signatures()),
            recent_matches: RwLock::new(HashMap::new()),
            cooldown_secs: 300, // 5 minute cooldown
            stats: RwLock::new(MatcherStats::default()),
        }
    }

    /// Evaluate all signatures against the current context
    pub fn evaluate(&self, context: &TelemetryContext) -> Vec<SignatureMatch> {
        let signatures = self.signatures.read();
        let now = Utc::now();
        let mut matches = Vec::new();

        self.stats.write().evaluations += 1;

        for sig in signatures.iter() {
            if !sig.enabled {
                continue;
            }

            // Check cooldown
            if let Some(last_match) = self.recent_matches.read().get(&sig.id) {
                if (now - *last_match).num_seconds() < self.cooldown_secs {
                    continue;
                }
            }

            // Evaluate signature
            if let Some(result) = self.evaluate_signature(sig, context) {
                self.recent_matches.write().insert(sig.id.clone(), now);
                self.stats.write().matches += 1;
                matches.push(result);
            }
        }

        matches
    }

    /// Evaluate a single signature
    fn evaluate_signature(&self, sig: &FailureSignature, context: &TelemetryContext) -> Option<SignatureMatch> {
        let mut matched_conditions = Vec::new();
        let mut match_count = 0;

        for condition in &sig.conditions {
            if let Some(matched) = self.evaluate_condition(&condition.condition_type, context) {
                matched_conditions.push(MatchedCondition {
                    description: condition.description.clone(),
                    current_value: matched.0,
                    threshold: matched.1,
                });
                match_count += 1;
            }
        }

        let is_match = match sig.logic {
            ConditionLogic::All => match_count == sig.conditions.len(),
            ConditionLogic::Any => match_count > 0,
            ConditionLogic::AtLeast(n) => match_count >= n,
        };

        if is_match && !matched_conditions.is_empty() {
            let confidence = match_count as f64 / sig.conditions.len() as f64;
            Some(SignatureMatch {
                signature_id: sig.id.clone(),
                signature_name: sig.name.clone(),
                matched_at: Utc::now(),
                severity: sig.severity,
                indicates: sig.indicates.clone(),
                matched_conditions,
                auto_response: sig.auto_response.clone(),
                reference: sig.reference.clone(),
                confidence,
            })
        } else {
            None
        }
    }

    /// Evaluate a single condition, returning (current_value, threshold) if matched
    fn evaluate_condition(
        &self,
        condition: &SignatureConditionType,
        context: &TelemetryContext,
    ) -> Option<(Option<f64>, Option<f64>)> {
        match condition {
            SignatureConditionType::MetricAbove { metric, threshold } => {
                context.metrics.get(metric).and_then(|v| {
                    if *v > *threshold {
                        Some((Some(*v), Some(*threshold)))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::MetricBelow { metric, threshold } => {
                context.metrics.get(metric).and_then(|v| {
                    if *v < *threshold {
                        Some((Some(*v), Some(*threshold)))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::MetricRateOfChange { metric, threshold, rising } => {
                context.metric_rates.get(metric).and_then(|rate| {
                    if (*rising && *rate > *threshold) || (!*rising && *rate < -*threshold) {
                        Some((Some(*rate), Some(*threshold)))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::MetricStable { metric, variance_threshold } => {
                context.metric_variances.get(metric).and_then(|var| {
                    if *var < *variance_threshold {
                        Some((Some(*var), Some(*variance_threshold)))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::CounterIncreasing { counter, min_delta } => {
                context.counter_deltas.get(counter).and_then(|delta| {
                    if *delta > *min_delta {
                        Some((Some(*delta), Some(*min_delta)))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::CounterSpiking { counter, z_score_threshold } => {
                context.counter_z_scores.get(counter).and_then(|z| {
                    if z.abs() > *z_score_threshold {
                        Some((Some(*z), Some(*z_score_threshold)))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::MetricsCorrelated { metric_a, metric_b, threshold } => {
                // Would need correlation coefficient from context
                // For now, simplified check
                let a = context.metrics.get(metric_a)?;
                let b = context.metrics.get(metric_b)?;
                // Simplified: both above baseline
                if *a > *threshold && *b > *threshold {
                    Some((Some(*a), Some(*threshold)))
                } else {
                    None
                }
            }
            SignatureConditionType::LogPatternMatch { pattern } => {
                let re = regex::Regex::new(pattern).ok()?;
                if context.recent_logs.iter().any(|log| re.is_match(log)) {
                    Some((None, None))
                } else {
                    None
                }
            }
            SignatureConditionType::EventOccurred { event_type, within_minutes } => {
                let cutoff = Utc::now() - chrono::Duration::minutes(*within_minutes as i64);
                if context.recent_events.iter().any(|e| {
                    e.event_type == *event_type && e.timestamp >= cutoff
                }) {
                    Some((None, None))
                } else {
                    None
                }
            }
            SignatureConditionType::HaState { expected_state } => {
                context.ha_state.as_ref().and_then(|state| {
                    if state.to_lowercase().contains(&expected_state.to_lowercase()) {
                        Some((None, None))
                    } else {
                        None
                    }
                })
            }
            SignatureConditionType::VersionMatch { pattern } => {
                context.version.as_ref().and_then(|ver| {
                    if ver.contains(pattern) {
                        Some((None, None))
                    } else {
                        None
                    }
                })
            }
        }
    }

    /// Add a custom signature
    pub fn add_signature(&self, signature: FailureSignature) {
        self.signatures.write().push(signature);
    }

    /// Enable/disable a signature
    pub fn set_signature_enabled(&self, id: &str, enabled: bool) {
        if let Some(sig) = self.signatures.write().iter_mut().find(|s| s.id == id) {
            sig.enabled = enabled;
        }
    }

    /// Get all signatures
    pub fn get_signatures(&self) -> Vec<FailureSignature> {
        self.signatures.read().clone()
    }

    /// Get statistics
    pub fn stats(&self) -> MatcherStats {
        let mut stats = self.stats.read().clone();
        stats.signatures_enabled = self.signatures.read().iter().filter(|s| s.enabled).count();
        stats
    }

    /// Clear cooldowns
    pub fn clear_cooldowns(&self) {
        self.recent_matches.write().clear();
    }
}

impl Default for SignatureMatcher {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_signatures() {
        let sigs = builtin_signatures();
        assert_eq!(sigs.len(), 10);

        let sig001 = sigs.iter().find(|s| s.id == "SIG-001").unwrap();
        assert_eq!(sig001.name, "Packet Buffer Leak");
        assert_eq!(sig001.category, SignatureCategory::PacketBuffer);
    }

    #[test]
    fn test_signature_matcher_basic() {
        let matcher = SignatureMatcher::new();

        // Empty context should not match anything
        let context = TelemetryContext::default();
        let matches = matcher.evaluate(&context);
        assert!(matches.is_empty());
    }

    #[test]
    fn test_metric_above_condition() {
        let matcher = SignatureMatcher::new();

        // Create context with high CPU on max core and low on min core
        let mut context = TelemetryContext::default();
        context.metrics.insert("cpu.dataplane.max_core".into(), 95.0);
        context.metrics.insert("cpu.dataplane.min_core".into(), 10.0);

        let matches = matcher.evaluate(&context);

        // Should match SIG-004 (Session Distribution Imbalance)
        let sig004 = matches.iter().find(|m| m.signature_id == "SIG-004");
        assert!(sig004.is_some());
    }

    #[test]
    fn test_condition_logic() {
        let sig_all = FailureSignature {
            id: "TEST-ALL".into(),
            name: "Test All".into(),
            description: "Test".into(),
            conditions: vec![
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricAbove {
                        metric: "a".into(),
                        threshold: 50.0,
                    },
                    description: "A > 50".into(),
                },
                SignatureCondition {
                    condition_type: SignatureConditionType::MetricAbove {
                        metric: "b".into(),
                        threshold: 50.0,
                    },
                    description: "B > 50".into(),
                },
            ],
            logic: ConditionLogic::All,
            indicates: "Test".into(),
            severity: AlertSeverity::Warning,
            category: SignatureCategory::Resource,
            auto_response: None,
            reference: None,
            affected_versions: vec![],
            enabled: true,
        };

        let matcher = SignatureMatcher::new();
        matcher.add_signature(sig_all.clone());

        // Only A meets condition
        let mut context = TelemetryContext::default();
        context.metrics.insert("a".into(), 60.0);
        context.metrics.insert("b".into(), 40.0);

        let matches = matcher.evaluate(&context);
        assert!(matches.iter().find(|m| m.signature_id == "TEST-ALL").is_none());

        // Both meet condition
        context.metrics.insert("b".into(), 60.0);
        matcher.clear_cooldowns();
        let matches = matcher.evaluate(&context);
        assert!(matches.iter().find(|m| m.signature_id == "TEST-ALL").is_some());
    }
}
