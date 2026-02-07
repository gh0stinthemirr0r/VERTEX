//! Correlation Engine
//!
//! Discovers relationships between findings, anomalies, and metrics across
//! multiple commands. Identifies causal chains, common root causes,
//! temporal correlations, and resource contention patterns.

use std::collections::{HashMap, HashSet};

use super::{
    Anomaly, CommandAnalysis, Correlation, CorrelationType,
    Evidence, MetricStatus, MetricValue,
};

// ═══════════════════════════════════════════════════════════════════════════════
// Correlation Rules
// ═══════════════════════════════════════════════════════════════════════════════

/// Defines a correlation rule between different types of findings
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct CorrelationRule {
    /// Rule identifier
    id: &'static str,

    /// Description of the correlation
    description: &'static str,
    
    /// Type of correlation this rule identifies
    correlation_type: CorrelationType,
    
    /// Patterns that must be present (any match)
    source_patterns: Vec<&'static str>,
    
    /// Patterns that correlate with source (any match)
    target_patterns: Vec<&'static str>,
    
    /// Causal hypothesis explaining the relationship
    causal_hypothesis: Option<&'static str>,
    
    /// Base correlation strength (0.0 - 1.0)
    base_strength: f64,
}

/// Pre-defined correlation rules for PAN-OS diagnostics
fn get_correlation_rules() -> Vec<CorrelationRule> {
    vec![
        // ═══════════════════════════════════════════════════════════════════
        // Resource Contention Correlations
        // ═══════════════════════════════════════════════════════════════════
        CorrelationRule {
            id: "cpu_session_correlation",
            description: "High CPU correlates with high session count",
            correlation_type: CorrelationType::ResourceContention,
            source_patterns: vec!["cpu", "utilization", "load"],
            target_patterns: vec!["session", "cps", "connections"],
            causal_hypothesis: Some(
                "High session counts increase CPU load for packet processing, \
                 policy evaluation, and session management."
            ),
            base_strength: 0.85,
        },
        CorrelationRule {
            id: "cpu_logging_correlation",
            description: "High CPU correlates with logging pressure",
            correlation_type: CorrelationType::ResourceContention,
            source_patterns: vec!["cpu", "management", "mp"],
            target_patterns: vec!["log", "logging", "queue"],
            causal_hypothesis: Some(
                "Excessive logging creates management plane CPU pressure, \
                 affecting commits, API calls, and log forwarding."
            ),
            base_strength: 0.80,
        },
        CorrelationRule {
            id: "buffer_drops_correlation",
            description: "Packet buffer exhaustion causes drops",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["packet buffer", "buffer", "pkt_buf"],
            target_patterns: vec!["drop", "discard", "loss"],
            causal_hypothesis: Some(
                "When packet buffers are exhausted, incoming packets must be \
                 dropped to protect system stability."
            ),
            base_strength: 0.95,
        },
        CorrelationRule {
            id: "memory_session_correlation",
            description: "High memory correlates with session table usage",
            correlation_type: CorrelationType::ResourceContention,
            source_patterns: vec!["memory", "mem"],
            target_patterns: vec!["session", "table"],
            causal_hypothesis: Some(
                "Each session consumes memory. High session counts directly \
                 impact memory utilization."
            ),
            base_strength: 0.85,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // Causal Chain Correlations
        // ═══════════════════════════════════════════════════════════════════
        CorrelationRule {
            id: "ha_sync_config_correlation",
            description: "HA sync issues cause config mismatch",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["ha", "sync", "synchronization"],
            target_patterns: vec!["config", "mismatch", "out of sync"],
            causal_hypothesis: Some(
                "HA synchronization failures prevent configuration from being \
                 replicated to the peer, causing mismatches."
            ),
            base_strength: 0.90,
        },
        CorrelationRule {
            id: "interface_routing_correlation",
            description: "Interface down causes routing issues",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["interface", "down", "link"],
            target_patterns: vec!["route", "routing", "bgp", "ospf", "unreachable"],
            causal_hypothesis: Some(
                "When an interface goes down, routes using that interface are \
                 withdrawn, affecting routing protocol neighbors."
            ),
            base_strength: 0.90,
        },
        CorrelationRule {
            id: "certificate_ssl_correlation",
            description: "Certificate issues affect SSL decryption",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["certificate", "cert", "expired", "invalid"],
            target_patterns: vec!["ssl", "decryption", "decrypt", "tls"],
            causal_hypothesis: Some(
                "Expired or invalid certificates prevent SSL decryption from \
                 functioning, creating security blind spots."
            ),
            base_strength: 0.90,
        },
        CorrelationRule {
            id: "auth_server_userid_correlation",
            description: "Auth server issues affect User-ID",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["authentication", "ldap", "radius", "auth server"],
            target_patterns: vec!["user-id", "userid", "user mapping", "group mapping"],
            causal_hypothesis: Some(
                "Authentication server connectivity issues prevent User-ID from \
                 learning user-to-IP mappings."
            ),
            base_strength: 0.85,
        },
        CorrelationRule {
            id: "panorama_policy_correlation",
            description: "Panorama disconnect affects policy updates",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["panorama", "disconnect", "not connected"],
            target_patterns: vec!["policy", "push", "template", "device group"],
            causal_hypothesis: Some(
                "When Panorama connection is lost, policy updates and template \
                 changes cannot be pushed to the firewall."
            ),
            base_strength: 0.85,
        },
        CorrelationRule {
            id: "content_threat_correlation",
            description: "Content update failures affect threat prevention",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["content", "update", "signature", "antivirus"],
            target_patterns: vec!["threat", "detection", "wildfire", "protection"],
            causal_hypothesis: Some(
                "Failed content updates leave threat prevention with outdated \
                 signatures, reducing detection capability."
            ),
            base_strength: 0.85,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // Common Cause Correlations
        // ═══════════════════════════════════════════════════════════════════
        CorrelationRule {
            id: "ddos_multiple_symptoms",
            description: "DDoS attack causes multiple symptoms",
            correlation_type: CorrelationType::CommonCause,
            source_patterns: vec!["session", "cps", "flood", "attack"],
            target_patterns: vec!["cpu", "buffer", "drop", "exhaustion"],
            causal_hypothesis: Some(
                "DDoS attacks create high session rates, CPU load, buffer \
                 exhaustion, and packet drops simultaneously."
            ),
            base_strength: 0.80,
        },
        CorrelationRule {
            id: "network_outage_multiple",
            description: "Network outage causes multiple failures",
            correlation_type: CorrelationType::CommonCause,
            source_patterns: vec!["interface", "down", "disconnect"],
            target_patterns: vec!["bgp", "ospf", "vpn", "tunnel", "panorama"],
            causal_hypothesis: Some(
                "Upstream network outages can cause multiple services to fail \
                 simultaneously as they lose connectivity."
            ),
            base_strength: 0.75,
        },
        CorrelationRule {
            id: "hardware_multiple_symptoms",
            description: "Hardware issues cause multiple symptoms",
            correlation_type: CorrelationType::CommonCause,
            source_patterns: vec!["hardware", "fan", "temperature", "psu", "chassis"],
            target_patterns: vec!["error", "failure", "unstable", "reboot"],
            causal_hypothesis: Some(
                "Hardware problems like overheating or power issues can cause \
                 unpredictable behavior across multiple components."
            ),
            base_strength: 0.75,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // Configuration Dependency Correlations
        // ═══════════════════════════════════════════════════════════════════
        CorrelationRule {
            id: "zone_policy_correlation",
            description: "Zone config affects policy enforcement",
            correlation_type: CorrelationType::ConfigurationDependency,
            source_patterns: vec!["zone", "zone protection"],
            target_patterns: vec!["policy", "rule", "deny", "drop"],
            causal_hypothesis: Some(
                "Zone configuration determines which policies apply to traffic. \
                 Zone misconfigurations can cause unexpected policy behavior."
            ),
            base_strength: 0.70,
        },
        CorrelationRule {
            id: "nat_session_correlation",
            description: "NAT config affects session handling",
            correlation_type: CorrelationType::ConfigurationDependency,
            source_patterns: vec!["nat", "translation"],
            target_patterns: vec!["session", "asymmetric", "drop"],
            causal_hypothesis: Some(
                "NAT configuration issues can cause asymmetric routing detection \
                 and session drops."
            ),
            base_strength: 0.75,
        },
        CorrelationRule {
            id: "qos_throughput_correlation",
            description: "QoS config affects throughput",
            correlation_type: CorrelationType::ConfigurationDependency,
            source_patterns: vec!["qos", "bandwidth", "rate limit", "shaping"],
            target_patterns: vec!["throughput", "slow", "latency", "performance"],
            causal_hypothesis: Some(
                "QoS policies intentionally limit bandwidth for certain traffic \
                 classes, which may appear as performance issues."
            ),
            base_strength: 0.70,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // VPN-Specific Correlations
        // ═══════════════════════════════════════════════════════════════════
        CorrelationRule {
            id: "ike_ipsec_correlation",
            description: "IKE issues cause IPSec tunnel failure",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["ike", "phase 1", "phase 2", "proposal"],
            target_patterns: vec!["ipsec", "tunnel", "vpn", "sa"],
            causal_hypothesis: Some(
                "IKE negotiation failures prevent IPSec security associations \
                 from being established, causing tunnel failures."
            ),
            base_strength: 0.95,
        },
        CorrelationRule {
            id: "gp_auth_connection_correlation",
            description: "GP auth issues affect user connections",
            correlation_type: CorrelationType::CausalChain,
            source_patterns: vec!["globalprotect", "authentication", "auth"],
            target_patterns: vec!["user", "connection", "login", "portal"],
            causal_hypothesis: Some(
                "GlobalProtect authentication failures prevent users from \
                 establishing VPN connections."
            ),
            base_strength: 0.90,
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════════
// Correlation Engine
// ═══════════════════════════════════════════════════════════════════════════════

/// Engine for discovering correlations across command analyses
pub struct CorrelationEngine {
    /// Correlation rules
    rules: Vec<CorrelationRule>,
    
    /// Minimum strength threshold for reporting correlations
    min_strength: f64,
    
    /// Maximum time difference for temporal correlations (seconds)
    temporal_window_seconds: i64,
}

impl CorrelationEngine {
    /// Create a new correlation engine
    pub fn new() -> Self {
        Self {
            rules: get_correlation_rules(),
            min_strength: 0.5,
            temporal_window_seconds: 300, // 5 minutes
        }
    }
    
    /// Create with custom settings
    pub fn with_settings(min_strength: f64, temporal_window_seconds: i64) -> Self {
        Self {
            rules: get_correlation_rules(),
            min_strength,
            temporal_window_seconds,
        }
    }
    
    /// Find correlations across command analyses
    pub fn find_correlations(&self, analyses: &[CommandAnalysis]) -> Vec<Correlation> {
        let mut correlations = Vec::new();
        let mut correlation_counter = 0;
        
        // Rule-based correlations
        correlations.extend(self.find_rule_based_correlations(analyses, &mut correlation_counter));
        
        // Temporal correlations
        correlations.extend(self.find_temporal_correlations(analyses, &mut correlation_counter));
        
        // Metric-based correlations
        correlations.extend(self.find_metric_correlations(analyses, &mut correlation_counter));
        
        // Bucket-based correlations
        correlations.extend(self.find_bucket_correlations(analyses, &mut correlation_counter));
        
        // Deduplicate and filter by strength
        correlations = self.deduplicate_correlations(correlations);
        correlations.retain(|c| c.strength >= self.min_strength);
        
        // Sort by strength (strongest first)
        correlations.sort_by(|a, b| {
            b.strength.partial_cmp(&a.strength).unwrap_or(std::cmp::Ordering::Equal)
        });
        
        correlations
    }
    
    /// Find correlations based on predefined rules
    fn find_rule_based_correlations(
        &self,
        analyses: &[CommandAnalysis],
        counter: &mut usize,
    ) -> Vec<Correlation> {
        let mut correlations = Vec::new();
        
        // Collect all anomaly texts for pattern matching
        let anomaly_texts: Vec<(String, &CommandAnalysis, &Anomaly)> = analyses.iter()
            .flat_map(|a| {
                a.anomalies.iter().map(move |anomaly| {
                    let text = format!(
                        "{} {} {} {}",
                        anomaly.title,
                        anomaly.description,
                        anomaly.value,
                        a.command
                    ).to_lowercase();
                    (text, a, anomaly)
                })
            })
            .collect();
        
        // Also include metric names (reserved for future metric-based correlation)
        let _metric_texts: Vec<(String, &CommandAnalysis)> = analyses.iter()
            .flat_map(|a| {
                a.extracted_metrics.keys().map(move |name| {
                    (name.to_lowercase(), a)
                })
            })
            .collect();
        
        for rule in &self.rules {
            // Find sources matching source patterns
            let mut source_matches: Vec<(&CommandAnalysis, &Anomaly)> = Vec::new();
            for (text, analysis, anomaly) in &anomaly_texts {
                if rule.source_patterns.iter().any(|p| text.contains(*p)) {
                    source_matches.push((*analysis, *anomaly));
                }
            }
            
            // Find targets matching target patterns
            let mut target_matches: Vec<(&CommandAnalysis, &Anomaly)> = Vec::new();
            for (text, analysis, anomaly) in &anomaly_texts {
                if rule.target_patterns.iter().any(|p| text.contains(*p)) {
                    target_matches.push((*analysis, *anomaly));
                }
            }
            
            // If we have both source and target matches, create correlation
            if !source_matches.is_empty() && !target_matches.is_empty() {
                // Don't correlate the same anomaly with itself
                let source_ids: HashSet<_> = source_matches.iter()
                    .map(|(_, a)| &a.id)
                    .collect();
                let target_ids: HashSet<_> = target_matches.iter()
                    .map(|(_, a)| &a.id)
                    .collect();
                
                if source_ids.intersection(&target_ids).count() < source_ids.len().min(target_ids.len()) {
                    *counter += 1;
                    
                    let mut command_ids: Vec<String> = source_matches.iter()
                        .chain(target_matches.iter())
                        .map(|(a, _)| a.command_id.clone())
                        .collect();
                    command_ids.sort();
                    command_ids.dedup();
                    
                    let mut finding_ids: Vec<String> = source_matches.iter()
                        .chain(target_matches.iter())
                        .map(|(_, a)| a.id.clone())
                        .collect();
                    finding_ids.sort();
                    finding_ids.dedup();
                    
                    let evidence: Vec<Evidence> = source_matches.iter()
                        .chain(target_matches.iter())
                        .take(5)
                        .map(|(analysis, anomaly)| Evidence {
                            command_id: analysis.command_id.clone(),
                            excerpt: anomaly.value.clone(),
                            line_range: anomaly.line_number.map(|ln| (ln, ln)),
                            highlighted: None,
                            explanation: anomaly.description.clone(),
                        })
                        .collect();
                    
                    // Adjust strength based on number of matches
                    let match_count = (source_matches.len() + target_matches.len()) as f64;
                    let strength = (rule.base_strength * (1.0 + (match_count - 2.0) * 0.05))
                        .min(1.0);
                    
                    correlations.push(Correlation {
                        id: format!("corr-rule-{}", counter),
                        correlation_type: rule.correlation_type,
                        strength,
                        command_ids,
                        finding_ids,
                        description: rule.description.to_string(),
                        causal_hypothesis: rule.causal_hypothesis.map(String::from),
                        evidence,
                    });
                }
            }
        }
        
        correlations
    }
    
    /// Find temporal correlations (issues occurring close together in time)
    fn find_temporal_correlations(
        &self,
        analyses: &[CommandAnalysis],
        counter: &mut usize,
    ) -> Vec<Correlation> {
        let mut correlations = Vec::new();
        
        // Group anomalies by approximate time
        let mut time_groups: HashMap<i64, Vec<(&CommandAnalysis, &Anomaly)>> = HashMap::new();
        
        for analysis in analyses {
            // Use execution time as proxy for when anomaly was detected
            let timestamp = analysis.execution.executed_at.timestamp();
            let time_bucket = timestamp / self.temporal_window_seconds;
            
            for anomaly in &analysis.anomalies {
                time_groups.entry(time_bucket)
                    .or_default()
                    .push((analysis, anomaly));
            }
        }
        
        // Find time buckets with multiple anomalies
        for (_, group) in time_groups {
            if group.len() >= 2 {
                // Check if anomalies are from different commands (more interesting correlation)
                let unique_commands: HashSet<_> = group.iter()
                    .map(|(a, _)| &a.command_id)
                    .collect();
                
                if unique_commands.len() >= 2 {
                    *counter += 1;
                    
                    let command_ids: Vec<String> = unique_commands.into_iter().cloned().collect();
                    let finding_ids: Vec<String> = group.iter()
                        .map(|(_, a)| a.id.clone())
                        .collect();
                    
                    let evidence: Vec<Evidence> = group.iter()
                        .take(5)
                        .map(|(analysis, anomaly)| Evidence {
                            command_id: analysis.command_id.clone(),
                            excerpt: anomaly.value.clone(),
                            line_range: anomaly.line_number.map(|ln| (ln, ln)),
                            highlighted: None,
                            explanation: format!("Occurred at {}", analysis.execution.executed_at),
                        })
                        .collect();
                    
                    // Strength based on number of co-occurring anomalies
                    let strength = 0.6 + (group.len() as f64 - 2.0) * 0.1;
                    
                    correlations.push(Correlation {
                        id: format!("corr-temporal-{}", counter),
                        correlation_type: CorrelationType::Temporal,
                        strength: strength.min(0.9),
                        command_ids,
                        finding_ids,
                        description: format!(
                            "{} anomalies occurred within {} seconds of each other",
                            group.len(),
                            self.temporal_window_seconds
                        ),
                        causal_hypothesis: Some(
                            "Issues occurring simultaneously may share a common trigger \
                             or represent cascading failures.".into()
                        ),
                        evidence,
                    });
                }
            }
        }
        
        correlations
    }
    
    /// Find correlations based on metric relationships
    fn find_metric_correlations(
        &self,
        analyses: &[CommandAnalysis],
        counter: &mut usize,
    ) -> Vec<Correlation> {
        let mut correlations = Vec::new();
        
        // Collect all metrics
        let mut all_metrics: Vec<(&CommandAnalysis, &str, &MetricValue)> = Vec::new();
        for analysis in analyses {
            for (name, value) in &analysis.extracted_metrics {
                all_metrics.push((analysis, name.as_str(), value));
            }
        }
        
        // Find metrics that are both in warning/critical state
        let problem_metrics: Vec<_> = all_metrics.iter()
            .filter(|(_, _, m)| matches!(m.status, MetricStatus::Warning | MetricStatus::Critical))
            .collect();
        
        if problem_metrics.len() >= 2 {
            *counter += 1;
            
            let command_ids: Vec<String> = problem_metrics.iter()
                .map(|(a, _, _)| a.command_id.clone())
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            
            let evidence: Vec<Evidence> = problem_metrics.iter()
                .take(5)
                .map(|(analysis, name, metric)| Evidence {
                    command_id: analysis.command_id.clone(),
                    excerpt: format!("{}: {:?}", name, metric.value),
                    line_range: None,
                    highlighted: None,
                    explanation: format!("{} is in {:?} state", name, metric.status),
                })
                .collect();
            
            correlations.push(Correlation {
                id: format!("corr-metric-{}", counter),
                correlation_type: CorrelationType::ResourceContention,
                strength: 0.75,
                command_ids,
                finding_ids: Vec::new(),
                description: format!(
                    "{} metrics are exceeding thresholds simultaneously",
                    problem_metrics.len()
                ),
                causal_hypothesis: Some(
                    "Multiple resources under pressure may indicate a common load source \
                     or cascading resource exhaustion.".into()
                ),
                evidence,
            });
        }
        
        // Look for specific metric pairs that commonly correlate
        let metric_pairs = [
            ("cpu", "session", "High session count drives CPU usage"),
            ("memory", "session", "Sessions consume memory"),
            ("cpu", "throughput", "High throughput increases CPU load"),
            ("buffer", "drop", "Buffer exhaustion causes drops"),
        ];
        
        for (metric_a, metric_b, description) in metric_pairs {
            let has_a = all_metrics.iter().any(|(_, name, m)| {
                name.contains(metric_a) && matches!(m.status, MetricStatus::Warning | MetricStatus::Critical)
            });
            let has_b = all_metrics.iter().any(|(_, name, m)| {
                name.contains(metric_b) && matches!(m.status, MetricStatus::Warning | MetricStatus::Critical)
            });
            
            if has_a && has_b {
                *counter += 1;
                
                let relevant: Vec<_> = all_metrics.iter()
                    .filter(|(_, name, _)| name.contains(metric_a) || name.contains(metric_b))
                    .collect();
                
                let command_ids: Vec<String> = relevant.iter()
                    .map(|(a, _, _)| a.command_id.clone())
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect();
                
                correlations.push(Correlation {
                    id: format!("corr-metric-pair-{}", counter),
                    correlation_type: CorrelationType::ResourceContention,
                    strength: 0.80,
                    command_ids,
                    finding_ids: Vec::new(),
                    description: description.to_string(),
                    causal_hypothesis: Some(format!(
                        "High {} is correlated with high {}. Address the underlying cause.",
                        metric_a, metric_b
                    )),
                    evidence: relevant.iter()
                        .take(4)
                        .map(|(analysis, name, metric)| Evidence {
                            command_id: analysis.command_id.clone(),
                            excerpt: format!("{}: {:?}", name, metric.value),
                            line_range: None,
                            highlighted: None,
                            explanation: format!("{} status: {:?}", name, metric.status),
                        })
                        .collect(),
                });
            }
        }
        
        correlations
    }
    
    /// Find correlations based on bucket/tier relationships
    fn find_bucket_correlations(
        &self,
        analyses: &[CommandAnalysis],
        counter: &mut usize,
    ) -> Vec<Correlation> {
        let mut correlations = Vec::new();
        
        // Group findings by tier
        let mut tier_findings: HashMap<u8, Vec<(&CommandAnalysis, &Anomaly)>> = HashMap::new();
        
        for analysis in analyses {
            let tier = analysis.bucket_type.tier();
            for anomaly in &analysis.anomalies {
                tier_findings.entry(tier).or_default().push((analysis, anomaly));
            }
        }
        
        // Check for Tier 1 (Critical Infrastructure) issues affecting other tiers
        if let Some(tier1_issues) = tier_findings.get(&1) {
            if !tier1_issues.is_empty() {
                // Check if other tiers also have issues
                let other_tier_issues: Vec<_> = tier_findings.iter()
                    .filter(|(tier, _)| **tier != 1)
                    .flat_map(|(_, issues)| issues.iter())
                    .collect();
                
                if !other_tier_issues.is_empty() {
                    *counter += 1;
                    
                    let command_ids: Vec<String> = tier1_issues.iter()
                        .chain(other_tier_issues.iter().copied())
                        .map(|(a, _)| a.command_id.clone())
                        .collect::<HashSet<_>>()
                        .into_iter()
                        .collect();
                    
                    correlations.push(Correlation {
                        id: format!("corr-tier-cascade-{}", counter),
                        correlation_type: CorrelationType::CausalChain,
                        strength: 0.85,
                        command_ids,
                        finding_ids: tier1_issues.iter()
                            .chain(other_tier_issues.iter().copied())
                            .map(|(_, a)| a.id.clone())
                            .collect(),
                        description: format!(
                            "Critical infrastructure issues (Tier 1) may be causing \
                             {} downstream issues in other tiers",
                            other_tier_issues.len()
                        ),
                        causal_hypothesis: Some(
                            "Tier 1 components (HA, chassis, management/data planes) form the \
                             foundation. Issues here often cascade to dependent services.".into()
                        ),
                        evidence: tier1_issues.iter()
                            .take(3)
                            .map(|(analysis, anomaly)| Evidence {
                                command_id: analysis.command_id.clone(),
                                excerpt: anomaly.value.clone(),
                                line_range: anomaly.line_number.map(|ln| (ln, ln)),
                                highlighted: None,
                                explanation: format!("Tier 1: {}", anomaly.title),
                            })
                            .collect(),
                    });
                }
            }
        }
        
        // Check for Security Services (Tier 3) correlation
        if let Some(tier3_issues) = tier_findings.get(&3) {
            if tier3_issues.len() >= 2 {
                *counter += 1;
                
                correlations.push(Correlation {
                    id: format!("corr-security-{}", counter),
                    correlation_type: CorrelationType::CommonCause,
                    strength: 0.70,
                    command_ids: tier3_issues.iter()
                        .map(|(a, _)| a.command_id.clone())
                        .collect::<HashSet<_>>()
                        .into_iter()
                        .collect(),
                    finding_ids: tier3_issues.iter()
                        .map(|(_, a)| a.id.clone())
                        .collect(),
                    description: format!(
                        "Multiple security service issues detected ({})",
                        tier3_issues.len()
                    ),
                    causal_hypothesis: Some(
                        "Multiple security service issues may indicate content update failures, \
                         license problems, or resource constraints affecting inspection.".into()
                    ),
                    evidence: tier3_issues.iter()
                        .take(5)
                        .map(|(analysis, anomaly)| Evidence {
                            command_id: analysis.command_id.clone(),
                            excerpt: anomaly.value.clone(),
                            line_range: anomaly.line_number.map(|ln| (ln, ln)),
                            highlighted: None,
                            explanation: anomaly.title.clone(),
                        })
                        .collect(),
                });
            }
        }
        
        // Check for VPN Services (Tier 4) correlation
        if let Some(tier4_issues) = tier_findings.get(&4) {
            if tier4_issues.len() >= 2 {
                *counter += 1;
                
                correlations.push(Correlation {
                    id: format!("corr-vpn-{}", counter),
                    correlation_type: CorrelationType::CommonCause,
                    strength: 0.75,
                    command_ids: tier4_issues.iter()
                        .map(|(a, _)| a.command_id.clone())
                        .collect::<HashSet<_>>()
                        .into_iter()
                        .collect(),
                    finding_ids: tier4_issues.iter()
                        .map(|(_, a)| a.id.clone())
                        .collect(),
                    description: format!(
                        "Multiple VPN service issues detected ({})",
                        tier4_issues.len()
                    ),
                    causal_hypothesis: Some(
                        "VPN issues often share common causes: certificate problems, \
                         authentication server issues, or network connectivity.".into()
                    ),
                    evidence: tier4_issues.iter()
                        .take(5)
                        .map(|(analysis, anomaly)| Evidence {
                            command_id: analysis.command_id.clone(),
                            excerpt: anomaly.value.clone(),
                            line_range: anomaly.line_number.map(|ln| (ln, ln)),
                            highlighted: None,
                            explanation: anomaly.title.clone(),
                        })
                        .collect(),
                });
            }
        }
        
        correlations
    }
    
    /// Deduplicate correlations with similar findings
    fn deduplicate_correlations(&self, correlations: Vec<Correlation>) -> Vec<Correlation> {
        let mut seen: HashSet<String> = HashSet::new();
        let mut result = Vec::new();
        
        for corr in correlations {
            // Create a signature from sorted finding IDs
            let mut sig_parts: Vec<_> = corr.finding_ids.clone();
            sig_parts.sort();
            let signature = sig_parts.join(",");
            
            if !signature.is_empty() && seen.contains(&signature) {
                continue;
            }
            
            if !signature.is_empty() {
                seen.insert(signature);
            }
            result.push(corr);
        }
        
        result
    }
    
    /// Add custom correlation rule
    #[allow(dead_code)]
    pub(crate) fn add_rule(&mut self, rule: CorrelationRule) {
        self.rules.push(rule);
    }
    
    /// Set minimum strength threshold
    pub fn set_min_strength(&mut self, strength: f64) {
        self.min_strength = strength.clamp(0.0, 1.0);
    }
    
    /// Set temporal window
    pub fn set_temporal_window(&mut self, seconds: i64) {
        self.temporal_window_seconds = seconds.max(1);
    }
}

impl Default for CorrelationEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Correlation Analysis Utilities
// ═══════════════════════════════════════════════════════════════════════════════

/// Utilities for analyzing correlation results
pub struct CorrelationAnalyzer;

impl CorrelationAnalyzer {
    /// Find the most likely root cause from correlations
    pub fn find_root_cause(correlations: &[Correlation]) -> Option<&Correlation> {
        correlations.iter()
            .filter(|c| matches!(c.correlation_type, CorrelationType::CausalChain | CorrelationType::CommonCause))
            .max_by(|a, b| a.strength.partial_cmp(&b.strength).unwrap_or(std::cmp::Ordering::Equal))
    }
    
    /// Get correlations involving a specific command
    pub fn get_command_correlations<'a>(
        correlations: &'a [Correlation],
        command_id: &str,
    ) -> Vec<&'a Correlation> {
        correlations.iter()
            .filter(|c| c.command_ids.contains(&command_id.to_string()))
            .collect()
    }
    
    /// Get correlation graph (nodes = findings, edges = correlations)
    pub fn build_correlation_graph(correlations: &[Correlation]) -> CorrelationGraph {
        let mut nodes: HashSet<String> = HashSet::new();
        let mut edges: Vec<(String, String, f64)> = Vec::new();
        
        for corr in correlations {
            for finding_id in &corr.finding_ids {
                nodes.insert(finding_id.clone());
            }
            
            // Create edges between all pairs in this correlation
            for i in 0..corr.finding_ids.len() {
                for j in (i + 1)..corr.finding_ids.len() {
                    edges.push((
                        corr.finding_ids[i].clone(),
                        corr.finding_ids[j].clone(),
                        corr.strength,
                    ));
                }
            }
        }
        
        CorrelationGraph {
            nodes: nodes.into_iter().collect(),
            edges,
        }
    }
    
    /// Calculate overall correlation strength for a set of findings
    pub fn calculate_cohesion(correlations: &[Correlation]) -> f64 {
        if correlations.is_empty() {
            return 0.0;
        }
        
        let total: f64 = correlations.iter().map(|c| c.strength).sum();
        total / correlations.len() as f64
    }
}

/// Graph representation of correlations
#[derive(Debug, Clone)]
pub struct CorrelationGraph {
    /// Node IDs (finding IDs)
    pub nodes: Vec<String>,
    
    /// Edges (from, to, weight)
    pub edges: Vec<(String, String, f64)>,
}

impl CorrelationGraph {
    /// Get connected components (clusters of related findings)
    pub fn get_clusters(&self) -> Vec<Vec<String>> {
        let mut visited: HashSet<&str> = HashSet::new();
        let mut clusters: Vec<Vec<String>> = Vec::new();
        
        for node in &self.nodes {
            if visited.contains(node.as_str()) {
                continue;
            }
            
            let mut cluster = Vec::new();
            let mut stack = vec![node.as_str()];
            
            while let Some(current) = stack.pop() {
                if visited.contains(current) {
                    continue;
                }
                
                visited.insert(current);
                cluster.push(current.to_string());
                
                // Find neighbors
                for (from, to, _) in &self.edges {
                    if from == current && !visited.contains(to.as_str()) {
                        stack.push(to.as_str());
                    }
                    if to == current && !visited.contains(from.as_str()) {
                        stack.push(from.as_str());
                    }
                }
            }
            
            if !cluster.is_empty() {
                clusters.push(cluster);
            }
        }
        
        // Sort clusters by size (largest first)
        clusters.sort_by_key(|c| std::cmp::Reverse(c.len()));
        
        clusters
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_correlation_rules_loaded() {
        let rules = get_correlation_rules();
        assert!(!rules.is_empty());
        assert!(rules.len() >= 10);
    }
    
    #[test]
    fn test_correlation_engine_creation() {
        let engine = CorrelationEngine::new();
        assert!(!engine.rules.is_empty());
    }
    
    #[test]
    fn test_correlation_graph_clusters() {
        let graph = CorrelationGraph {
            nodes: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            edges: vec![
                ("a".into(), "b".into(), 0.8),
                ("c".into(), "d".into(), 0.7),
            ],
        };
        
        let clusters = graph.get_clusters();
        assert_eq!(clusters.len(), 2);
    }
}
