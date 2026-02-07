//! Insight Generator
//!
//! Generates actionable insights from command analysis results, correlations,
//! and findings. Provides intelligent prioritization, root cause analysis,
//! and links to relevant knowledge base articles.

use std::collections::{HashMap, HashSet};

use crate::core::findings::Finding;
use crate::core::session::{BucketType, Severity};

use super::{
    ActionImpact, ActionRisk, AnomalyType, CommandAnalysis, Correlation,
    CorrelationType, Evidence, Insight, InsightCategory,
    KnowledgeBaseArticle, SuggestedAction,
};

// ═══════════════════════════════════════════════════════════════════════════════
// Knowledge Base Definitions
// ═══════════════════════════════════════════════════════════════════════════════

/// Knowledge base article database for Palo Alto Networks
pub struct KnowledgeBase;

impl KnowledgeBase {
    /// Get KB articles relevant to a topic
    pub fn get_articles(topic: &str) -> Vec<KnowledgeBaseArticle> {
        let topic_lower = topic.to_lowercase();
        let mut articles = Vec::new();
        
        // HA-related articles
        if topic_lower.contains("ha") || topic_lower.contains("high availability") || topic_lower.contains("failover") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClVH".into(),
                title: "How to Troubleshoot HA Issues".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClVH".into(),
                description: Some("Comprehensive guide to troubleshooting High Availability issues".into()),
                relevance: 0.95,
            });
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClWF".into(),
                title: "HA Synchronization and Failover Best Practices".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClWF".into(),
                description: Some("Best practices for HA configuration and monitoring".into()),
                relevance: 0.85,
            });
        }
        
        // Packet buffer articles
        if topic_lower.contains("packet buffer") || topic_lower.contains("buffer") || topic_lower.contains("pkt_buf") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClVH".into(),
                title: "Understanding Packet Buffer Protection".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClVH".into(),
                description: Some("How packet buffer protection works and how to tune it".into()),
                relevance: 0.95,
            });
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClXY".into(),
                title: "Troubleshooting Packet Drops".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClXY".into(),
                description: Some("Guide to identifying and resolving packet drop issues".into()),
                relevance: 0.90,
            });
        }
        
        // Session table articles
        if topic_lower.contains("session") || topic_lower.contains("cps") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClAB".into(),
                title: "Session Table Management and Optimization".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClAB".into(),
                description: Some("Understanding and optimizing session table usage".into()),
                relevance: 0.90,
            });
        }
        
        // CPU/Performance articles
        if topic_lower.contains("cpu") || topic_lower.contains("performance") || topic_lower.contains("resource") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClCD".into(),
                title: "Troubleshooting High CPU on PAN-OS".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClCD".into(),
                description: Some("Guide to diagnosing and resolving high CPU utilization".into()),
                relevance: 0.95,
            });
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClEF".into(),
                title: "Resource Monitoring Best Practices".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClEF".into(),
                description: Some("How to effectively monitor firewall resources".into()),
                relevance: 0.80,
            });
        }
        
        // Interface/Connectivity articles
        if topic_lower.contains("interface") || topic_lower.contains("connectivity") || topic_lower.contains("link") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClGH".into(),
                title: "Interface Troubleshooting Guide".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClGH".into(),
                description: Some("Comprehensive guide to interface diagnostics".into()),
                relevance: 0.90,
            });
        }
        
        // BGP articles
        if topic_lower.contains("bgp") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClIJ".into(),
                title: "BGP Troubleshooting on PAN-OS".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClIJ".into(),
                description: Some("Troubleshooting BGP neighbor and routing issues".into()),
                relevance: 0.95,
            });
        }
        
        // OSPF articles
        if topic_lower.contains("ospf") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClKL".into(),
                title: "OSPF Configuration and Troubleshooting".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClKL".into(),
                description: Some("Guide to OSPF adjacency and routing issues".into()),
                relevance: 0.95,
            });
        }
        
        // VPN/IPSec articles
        if topic_lower.contains("vpn") || topic_lower.contains("ipsec") || topic_lower.contains("ike") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClMN".into(),
                title: "IPSec VPN Troubleshooting".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClMN".into(),
                description: Some("Comprehensive IPSec VPN troubleshooting guide".into()),
                relevance: 0.95,
            });
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClOP".into(),
                title: "IKE Phase 1 and Phase 2 Debugging".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClOP".into(),
                description: Some("Debug IKE negotiation issues".into()),
                relevance: 0.90,
            });
        }
        
        // GlobalProtect articles
        if topic_lower.contains("globalprotect") || topic_lower.contains("gp") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClQR".into(),
                title: "GlobalProtect Troubleshooting Guide".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClQR".into(),
                description: Some("Troubleshoot GlobalProtect connectivity and authentication".into()),
                relevance: 0.95,
            });
        }
        
        // SSL Decryption articles
        if topic_lower.contains("ssl") || topic_lower.contains("decryption") || topic_lower.contains("decrypt") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClST".into(),
                title: "SSL Decryption Troubleshooting".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClST".into(),
                description: Some("Guide to SSL decryption issues and certificate problems".into()),
                relevance: 0.95,
            });
        }
        
        // Certificate articles
        if topic_lower.contains("certificate") || topic_lower.contains("cert") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClUV".into(),
                title: "Certificate Management on PAN-OS".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClUV".into(),
                description: Some("Managing certificates and resolving expiration issues".into()),
                relevance: 0.90,
            });
        }
        
        // Logging articles
        if topic_lower.contains("log") || topic_lower.contains("logging") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClWX".into(),
                title: "Logging Best Practices and Troubleshooting".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClWX".into(),
                description: Some("Optimize logging configuration and resolve forwarding issues".into()),
                relevance: 0.90,
            });
        }
        
        // Panorama articles
        if topic_lower.contains("panorama") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000ClYZ".into(),
                title: "Panorama Connectivity Troubleshooting".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClYZ".into(),
                description: Some("Resolve Panorama connection and sync issues".into()),
                relevance: 0.95,
            });
        }
        
        // Threat Prevention articles
        if topic_lower.contains("threat") || topic_lower.contains("antivirus") || topic_lower.contains("wildfire") {
            articles.push(KnowledgeBaseArticle {
                id: "kA10g000000Cl12".into(),
                title: "Threat Prevention Troubleshooting".into(),
                url: "https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000Cl12".into(),
                description: Some("Troubleshoot threat detection and content updates".into()),
                relevance: 0.90,
            });
        }
        
        // Sort by relevance
        articles.sort_by(|a, b| b.relevance.partial_cmp(&a.relevance).unwrap_or(std::cmp::Ordering::Equal));
        
        articles
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Insight Templates
// ═══════════════════════════════════════════════════════════════════════════════

/// Pre-defined insight templates for common scenarios (reserved for template-based generation)
#[allow(dead_code)]
struct InsightTemplate {
    id: &'static str,
    category: InsightCategory,
    title: &'static str,
    description_template: &'static str,
    conditions: Vec<InsightCondition>,
    suggested_actions: Vec<ActionTemplate>,
    kb_topics: Vec<&'static str>,
}

#[allow(dead_code)]
enum InsightCondition {
    MetricAboveThreshold(&'static str, f64),
    MetricBelowThreshold(&'static str, f64),
    AnomalyPresent(AnomalyType),
    SeverityPresent(Severity),
    MultipleAnomalies(usize),
    CorrelationPresent(CorrelationType),
}

#[allow(dead_code)]
struct ActionTemplate {
    title: &'static str,
    steps: Vec<&'static str>,
    commands: Vec<&'static str>,
    impact: ActionImpact,
    risk: ActionRisk,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Insight Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Generator for actionable insights from analysis data
pub struct InsightGenerator {
    /// Insight counter for unique IDs
    insight_counter: std::sync::atomic::AtomicUsize,

    /// Minimum confidence threshold for insights (reserved for filtering)
    #[allow(dead_code)]
    min_confidence: f64,
}

impl InsightGenerator {
    /// Create a new insight generator
    pub fn new() -> Self {
        Self {
            insight_counter: std::sync::atomic::AtomicUsize::new(0),
            min_confidence: 0.5,
        }
    }
    
    /// Generate insights from analysis data
    pub fn generate(
        &self,
        command_analyses: &[CommandAnalysis],
        correlations: &[Correlation],
        findings: &[Finding],
        max_insights: usize,
    ) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        // Collect all insights from command analyses
        for analysis in command_analyses {
            for insight in &analysis.insights {
                insights.push(insight.clone());
            }
        }
        
        // Generate pattern-based insights
        insights.extend(self.generate_pattern_insights(command_analyses));
        
        // Generate correlation-based insights
        insights.extend(self.generate_correlation_insights(correlations, command_analyses));
        
        // Generate aggregate insights
        insights.extend(self.generate_aggregate_insights(command_analyses, findings));
        
        // Generate resource-related insights
        insights.extend(self.generate_resource_insights(command_analyses));
        
        // Generate security posture insights
        insights.extend(self.generate_security_insights(command_analyses, findings));
        
        // Generate HA insights
        insights.extend(self.generate_ha_insights(command_analyses, findings));
        
        // Deduplicate insights
        insights = self.deduplicate_insights(insights);
        
        // Prioritize and sort insights
        insights = self.prioritize_insights(insights);
        
        // Add KB articles to all insights
        for insight in &mut insights {
            if insight.kb_articles.is_empty() {
                insight.kb_articles = KnowledgeBase::get_articles(&insight.title);
                // Also search by category
                insight.kb_articles.extend(KnowledgeBase::get_articles(insight.category.display_name()));
                // Deduplicate KB articles
                let mut seen_ids: HashSet<String> = HashSet::new();
                insight.kb_articles.retain(|kb| seen_ids.insert(kb.id.clone()));
                // Keep top 3
                insight.kb_articles.truncate(3);
            }
        }
        
        // Limit to max insights
        insights.truncate(max_insights);
        
        insights
    }
    
    /// Generate unique insight ID
    fn next_id(&self) -> String {
        let counter = self.insight_counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        format!("insight-{}", counter)
    }
    
    /// Generate insights from patterns across commands
    fn generate_pattern_insights(&self, analyses: &[CommandAnalysis]) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        // Check for widespread interface errors
        let interface_errors: Vec<_> = analyses.iter()
            .filter(|a| a.command.contains("interface"))
            .flat_map(|a| a.anomalies.iter())
            .filter(|a| a.title.to_lowercase().contains("error"))
            .collect();
        
        if interface_errors.len() >= 2 {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Connectivity,
                severity: Severity::High,
                title: "Multiple Interface Errors Detected".into(),
                description: format!(
                    "Found {} interfaces reporting errors. This may indicate hardware issues, \
                     cable problems, or network infrastructure problems.",
                    interface_errors.len()
                ),
                technical_detail: Some(
                    "Interface errors often indicate Layer 1/2 issues. Check for CRC errors, \
                     input/output errors, and collision counts.".into()
                ),
                evidence: interface_errors.iter().map(|a| Evidence {
                    command_id: String::new(),
                    excerpt: a.value.clone(),
                    line_range: a.line_number.map(|ln| (ln, ln)),
                    highlighted: None,
                    explanation: a.description.clone(),
                }).collect(),
                kb_articles: KnowledgeBase::get_articles("interface errors"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Check physical layer".into(),
                        steps: vec![
                            "Inspect cables and SFP modules".into(),
                            "Verify speed/duplex settings match peer".into(),
                            "Check for environmental issues (heat, EMI)".into(),
                        ],
                        commands: vec![
                            "show interface all".into(),
                            "show counter interface all".into(),
                        ],
                        impact: ActionImpact::Low,
                        risk: ActionRisk::None,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.85,
                related_commands: analyses.iter()
                    .filter(|a| a.command.contains("interface"))
                    .map(|a| a.command.clone())
                    .collect(),
                tags: vec!["connectivity".into(), "interface".into(), "errors".into()],
            });
        }
        
        // Check for routing protocol issues
        let routing_issues: Vec<_> = analyses.iter()
            .filter(|a| a.command.contains("bgp") || a.command.contains("ospf"))
            .flat_map(|a| a.anomalies.iter())
            .collect();
        
        if !routing_issues.is_empty() {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Connectivity,
                severity: Severity::High,
                title: "Routing Protocol Issues Detected".into(),
                description: format!(
                    "Found {} routing protocol anomalies. This may affect network reachability.",
                    routing_issues.len()
                ),
                technical_detail: Some(
                    "Routing protocol issues can cause traffic blackholes or suboptimal paths. \
                     Verify neighbor relationships and route advertisements.".into()
                ),
                evidence: routing_issues.iter().map(|a| Evidence {
                    command_id: String::new(),
                    excerpt: a.value.clone(),
                    line_range: a.line_number.map(|ln| (ln, ln)),
                    highlighted: None,
                    explanation: a.description.clone(),
                }).collect(),
                kb_articles: KnowledgeBase::get_articles("bgp ospf routing"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Verify routing configuration".into(),
                        steps: vec![
                            "Check neighbor IP addresses and AS numbers".into(),
                            "Verify network statements and route advertisements".into(),
                            "Check for authentication mismatches".into(),
                        ],
                        commands: vec![
                            "show routing protocol bgp summary".into(),
                            "show routing protocol ospf neighbor".into(),
                            "show routing route".into(),
                        ],
                        impact: ActionImpact::Low,
                        risk: ActionRisk::None,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.90,
                related_commands: analyses.iter()
                    .filter(|a| a.command.contains("bgp") || a.command.contains("ospf"))
                    .map(|a| a.command.clone())
                    .collect(),
                tags: vec!["connectivity".into(), "routing".into(), "bgp".into(), "ospf".into()],
            });
        }
        
        // Check for drop counter patterns
        let drop_anomalies: Vec<_> = analyses.iter()
            .filter(|a| a.command.contains("counter"))
            .flat_map(|a| a.anomalies.iter())
            .filter(|a| a.title.to_lowercase().contains("drop"))
            .collect();
        
        if !drop_anomalies.is_empty() {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Performance,
                severity: Severity::Medium,
                title: "Packet Drop Counters Incrementing".into(),
                description: format!(
                    "Found {} drop-related counter anomalies. Traffic may be affected.",
                    drop_anomalies.len()
                ),
                technical_detail: Some(
                    "Drop counters can indicate policy denies, resource exhaustion, or \
                     malformed packets. Use packet-filter to identify specific drop reasons.".into()
                ),
                evidence: drop_anomalies.iter().map(|a| Evidence {
                    command_id: String::new(),
                    excerpt: a.value.clone(),
                    line_range: a.line_number.map(|ln| (ln, ln)),
                    highlighted: None,
                    explanation: a.description.clone(),
                }).collect(),
                kb_articles: KnowledgeBase::get_articles("packet drops"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Identify drop reasons".into(),
                        steps: vec![
                            "Use packet-filter to identify specific flows being dropped".into(),
                            "Review security policy for unintended denies".into(),
                            "Check resource utilization for exhaustion".into(),
                        ],
                        commands: vec![
                            "show counter global filter packet-filter yes".into(),
                            "show counter global filter severity drop delta yes".into(),
                            "show session info".into(),
                        ],
                        impact: ActionImpact::Low,
                        risk: ActionRisk::None,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.80,
                related_commands: analyses.iter()
                    .filter(|a| a.command.contains("counter"))
                    .map(|a| a.command.clone())
                    .collect(),
                tags: vec!["performance".into(), "drops".into(), "counters".into()],
            });
        }
        
        insights
    }
    
    /// Generate insights from correlations
    fn generate_correlation_insights(
        &self,
        correlations: &[Correlation],
        _analyses: &[CommandAnalysis],
    ) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        for correlation in correlations {
            let severity = match correlation.correlation_type {
                CorrelationType::CausalChain => Severity::High,
                CorrelationType::CommonCause => Severity::High,
                CorrelationType::ResourceContention => Severity::Medium,
                _ => Severity::Low,
            };
            
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Troubleshooting,
                severity,
                title: format!("Correlated Issues: {}", correlation.description),
                description: format!(
                    "Analysis identified a {} relationship between {} findings. \
                     These issues may share a common root cause.",
                    match correlation.correlation_type {
                        CorrelationType::CausalChain => "causal",
                        CorrelationType::CommonCause => "common cause",
                        CorrelationType::CoOccurrence => "co-occurrence",
                        CorrelationType::Temporal => "temporal",
                        CorrelationType::ResourceContention => "resource contention",
                        CorrelationType::ConfigurationDependency => "configuration dependency",
                    },
                    correlation.finding_ids.len()
                ),
                technical_detail: correlation.causal_hypothesis.clone(),
                evidence: correlation.evidence.clone(),
                kb_articles: Vec::new(),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Investigate root cause".into(),
                        steps: vec![
                            "Review correlated findings together".into(),
                            "Identify common factors (time, traffic, config)".into(),
                            "Address underlying cause before symptoms".into(),
                        ],
                        commands: Vec::new(),
                        impact: ActionImpact::Low,
                        risk: ActionRisk::None,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: correlation.strength,
                related_commands: correlation.command_ids.clone(),
                tags: vec!["correlation".into(), "root-cause".into()],
            });
        }
        
        insights
    }
    
    /// Generate aggregate insights from overall findings
    fn generate_aggregate_insights(
        &self,
        analyses: &[CommandAnalysis],
        findings: &[Finding],
    ) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        // Count findings by severity
        let critical_count = findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high_count = findings.iter().filter(|f| f.severity == Severity::High).count();
        let medium_count = findings.iter().filter(|f| f.severity == Severity::Medium).count();
        
        // Overall health assessment
        if critical_count > 0 {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Troubleshooting,
                severity: Severity::Critical,
                title: "Critical Issues Require Immediate Attention".into(),
                description: format!(
                    "Analysis identified {} critical findings that may impact service availability. \
                     Additionally, there are {} high and {} medium severity findings.",
                    critical_count, high_count, medium_count
                ),
                technical_detail: Some(
                    "Critical findings indicate conditions that could cause service outages, \
                     security breaches, or data loss. Address these before other issues.".into()
                ),
                evidence: findings.iter()
                    .filter(|f| f.severity == Severity::Critical)
                    .take(5)
                    .map(|f| Evidence {
                        command_id: String::new(),
                        excerpt: f.evidence.clone(),
                        line_range: None,
                        highlighted: None,
                        explanation: f.description.clone(),
                    })
                    .collect(),
                kb_articles: Vec::new(),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Address critical findings".into(),
                        steps: vec![
                            "Review each critical finding".into(),
                            "Assess business impact".into(),
                            "Implement remediation in priority order".into(),
                            "Verify resolution".into(),
                        ],
                        commands: Vec::new(),
                        impact: ActionImpact::High,
                        risk: ActionRisk::Medium,
                        requires_maintenance_window: true,
                    },
                ],
                confidence: 1.0,
                related_commands: Vec::new(),
                tags: vec!["critical".into(), "priority".into(), "assessment".into()],
            });
        } else if high_count > 3 {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Troubleshooting,
                severity: Severity::High,
                title: "Multiple High Severity Issues Detected".into(),
                description: format!(
                    "Analysis identified {} high severity findings. While not immediately critical, \
                     these should be addressed to maintain system stability.",
                    high_count
                ),
                technical_detail: None,
                evidence: Vec::new(),
                kb_articles: Vec::new(),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 2,
                        title: "Plan remediation".into(),
                        steps: vec![
                            "Prioritize high severity findings by impact".into(),
                            "Schedule maintenance window if needed".into(),
                            "Implement fixes systematically".into(),
                        ],
                        commands: Vec::new(),
                        impact: ActionImpact::Medium,
                        risk: ActionRisk::Low,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.95,
                related_commands: Vec::new(),
                tags: vec!["high-severity".into(), "assessment".into()],
            });
        } else if critical_count == 0 && high_count == 0 && medium_count < 5 {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::BestPractice,
                severity: Severity::Info,
                title: "System Health is Good".into(),
                description: format!(
                    "No critical or high severity issues detected. {} commands analyzed \
                     with {} minor findings. Continue monitoring for changes.",
                    analyses.len(), findings.len()
                ),
                technical_detail: None,
                evidence: Vec::new(),
                kb_articles: Vec::new(),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 5,
                        title: "Maintain monitoring".into(),
                        steps: vec![
                            "Continue regular diagnostic checks".into(),
                            "Address minor findings as time permits".into(),
                            "Review best practice recommendations".into(),
                        ],
                        commands: Vec::new(),
                        impact: ActionImpact::Low,
                        risk: ActionRisk::None,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.90,
                related_commands: Vec::new(),
                tags: vec!["healthy".into(), "assessment".into()],
            });
        }
        
        // Check for specific issue patterns
        let tier_counts: HashMap<u8, usize> = findings.iter()
            .map(|f| f.bucket.tier())
            .fold(HashMap::new(), |mut acc, tier| {
                *acc.entry(tier).or_insert(0) += 1;
                acc
            });
        
        // If Tier 1 (Critical Infrastructure) has issues
        if tier_counts.get(&1).copied().unwrap_or(0) > 0 {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::HighAvailability,
                severity: Severity::High,
                title: "Critical Infrastructure Issues Detected".into(),
                description: format!(
                    "Found {} findings in critical infrastructure components. \
                     These affect the foundational health of the firewall.",
                    tier_counts.get(&1).unwrap_or(&0)
                ),
                technical_detail: Some(
                    "Tier 1 components include HA state, chassis health, management/data planes. \
                     Issues here can cascade to other functions.".into()
                ),
                evidence: Vec::new(),
                kb_articles: KnowledgeBase::get_articles("critical infrastructure"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Stabilize infrastructure".into(),
                        steps: vec![
                            "Check HA state and synchronization".into(),
                            "Verify chassis health (fans, PSU, temperature)".into(),
                            "Review management and data plane status".into(),
                        ],
                        commands: vec![
                            "show high-availability all".into(),
                            "show system environmentals".into(),
                            "show system resources".into(),
                        ],
                        impact: ActionImpact::High,
                        risk: ActionRisk::Medium,
                        requires_maintenance_window: true,
                    },
                ],
                confidence: 0.95,
                related_commands: Vec::new(),
                tags: vec!["infrastructure".into(), "tier-1".into()],
            });
        }
        
        insights
    }
    
    /// Generate resource-related insights
    fn generate_resource_insights(&self, analyses: &[CommandAnalysis]) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        // Collect all resource metrics
        let mut cpu_values: Vec<f64> = Vec::new();
        let mut memory_values: Vec<f64> = Vec::new();
        let mut session_values: Vec<f64> = Vec::new();
        
        for analysis in analyses {
            for (name, metric) in &analysis.extracted_metrics {
                if name.contains("cpu") {
                    if let super::MetricData::Percentage(v) = metric.value {
                        cpu_values.push(v);
                    }
                }
                if name.contains("memory") {
                    if let super::MetricData::Percentage(v) = metric.value {
                        memory_values.push(v);
                    }
                }
                if name.contains("session") && name.contains("utilization") {
                    if let super::MetricData::Percentage(v) = metric.value {
                        session_values.push(v);
                    }
                }
            }
        }
        
        // CPU insight
        if !cpu_values.is_empty() {
            let max_cpu = cpu_values.iter().cloned().fold(0.0_f64, f64::max);
            let avg_cpu: f64 = cpu_values.iter().sum::<f64>() / cpu_values.len() as f64;
            
            if max_cpu > 80.0 {
                insights.push(Insight {
                    id: self.next_id(),
                    category: InsightCategory::Resources,
                    severity: if max_cpu > 90.0 { Severity::Critical } else { Severity::High },
                    title: "High CPU Utilization Detected".into(),
                    description: format!(
                        "CPU utilization reached {:.1}% (average: {:.1}%). High CPU can impact \
                         packet processing and management operations.",
                        max_cpu, avg_cpu
                    ),
                    technical_detail: Some(
                        "High dataplane CPU affects throughput. High management CPU affects \
                         commits, API calls, and logging. Identify processes consuming CPU.".into()
                    ),
                    evidence: Vec::new(),
                    kb_articles: KnowledgeBase::get_articles("cpu performance"),
                    suggested_actions: vec![
                        SuggestedAction {
                            priority: 1,
                            title: "Reduce CPU load".into(),
                            steps: vec![
                                "Identify high-volume sessions".into(),
                                "Review security policy complexity".into(),
                                "Check for traffic loops or attacks".into(),
                                "Consider QoS or rate limiting".into(),
                            ],
                            commands: vec![
                                "show running resource-monitor minute last 60".into(),
                                "show session all filter count yes".into(),
                                "show counter global filter delta yes severity drop".into(),
                            ],
                            impact: ActionImpact::Medium,
                            risk: ActionRisk::Low,
                            requires_maintenance_window: false,
                        },
                    ],
                    confidence: 0.95,
                    related_commands: Vec::new(),
                    tags: vec!["resources".into(), "cpu".into(), "performance".into()],
                });
            }
        }
        
        // Memory insight
        if !memory_values.is_empty() {
            let max_memory = memory_values.iter().cloned().fold(0.0_f64, f64::max);
            
            if max_memory > 80.0 {
                insights.push(Insight {
                    id: self.next_id(),
                    category: InsightCategory::Resources,
                    severity: if max_memory > 90.0 { Severity::Critical } else { Severity::High },
                    title: "High Memory Utilization Detected".into(),
                    description: format!(
                        "Memory utilization reached {:.1}%. High memory usage can cause instability \
                         and affect various firewall functions.",
                        max_memory
                    ),
                    technical_detail: Some(
                        "Memory is shared across sessions, policies, logs, and processes. \
                         Identify what is consuming memory and optimize accordingly.".into()
                    ),
                    evidence: Vec::new(),
                    kb_articles: KnowledgeBase::get_articles("memory"),
                    suggested_actions: vec![
                        SuggestedAction {
                            priority: 1,
                            title: "Optimize memory usage".into(),
                            steps: vec![
                                "Review session limits and active sessions".into(),
                                "Check log storage utilization".into(),
                                "Identify memory-intensive features".into(),
                            ],
                            commands: vec![
                                "show system resources".into(),
                                "show session info".into(),
                                "debug software memory-usage process".into(),
                            ],
                            impact: ActionImpact::Medium,
                            risk: ActionRisk::Low,
                            requires_maintenance_window: false,
                        },
                    ],
                    confidence: 0.95,
                    related_commands: Vec::new(),
                    tags: vec!["resources".into(), "memory".into()],
                });
            }
        }
        
        // Session table insight
        if !session_values.is_empty() {
            let max_sessions = session_values.iter().cloned().fold(0.0_f64, f64::max);
            
            if max_sessions > 70.0 {
                insights.push(Insight {
                    id: self.next_id(),
                    category: InsightCategory::Capacity,
                    severity: if max_sessions > 85.0 { Severity::Critical } else { Severity::High },
                    title: "Session Table Approaching Capacity".into(),
                    description: format!(
                        "Session table utilization at {:.1}%. New connections may be rejected \
                         if the table becomes full.",
                        max_sessions
                    ),
                    technical_detail: Some(
                        "Session table exhaustion prevents new connections. This can be caused by \
                         legitimate traffic growth, attacks, or misconfigured timeouts.".into()
                    ),
                    evidence: Vec::new(),
                    kb_articles: KnowledgeBase::get_articles("session table"),
                    suggested_actions: vec![
                        SuggestedAction {
                            priority: 1,
                            title: "Manage session capacity".into(),
                            steps: vec![
                                "Identify top session consumers".into(),
                                "Review session timeouts".into(),
                                "Enable DoS protection if not configured".into(),
                                "Consider hardware upgrade for capacity".into(),
                            ],
                            commands: vec![
                                "show session info".into(),
                                "show session all filter count yes".into(),
                                "show session meter".into(),
                            ],
                            impact: ActionImpact::High,
                            risk: ActionRisk::Medium,
                            requires_maintenance_window: false,
                        },
                    ],
                    confidence: 0.95,
                    related_commands: Vec::new(),
                    tags: vec!["capacity".into(), "sessions".into()],
                });
            }
        }
        
        insights
    }
    
    /// Generate security posture insights
    fn generate_security_insights(
        &self,
        _analyses: &[CommandAnalysis],
        findings: &[Finding],
    ) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        // Check for threat prevention issues
        let threat_findings: Vec<_> = findings.iter()
            .filter(|f| matches!(f.bucket, 
                BucketType::ThreatPrevention | 
                BucketType::WildfireStatus |
                BucketType::UrlFiltering))
            .collect();
        
        if !threat_findings.is_empty() {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Security,
                severity: Severity::High,
                title: "Threat Prevention Issues Detected".into(),
                description: format!(
                    "Found {} findings related to threat prevention services. \
                     Security efficacy may be reduced.",
                    threat_findings.len()
                ),
                technical_detail: Some(
                    "Threat prevention includes antivirus, anti-spyware, vulnerability protection, \
                     URL filtering, and WildFire. Issues here reduce protection against threats.".into()
                ),
                evidence: threat_findings.iter().map(|f| Evidence {
                    command_id: String::new(),
                    excerpt: f.evidence.clone(),
                    line_range: None,
                    highlighted: None,
                    explanation: f.description.clone(),
                }).collect(),
                kb_articles: KnowledgeBase::get_articles("threat prevention"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Restore threat prevention".into(),
                        steps: vec![
                            "Verify content update status".into(),
                            "Check license status".into(),
                            "Review threat prevention profiles".into(),
                            "Test signature detection".into(),
                        ],
                        commands: vec![
                            "show system info | match content".into(),
                            "request content upgrade check".into(),
                            "show license info".into(),
                        ],
                        impact: ActionImpact::Medium,
                        risk: ActionRisk::Low,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.90,
                related_commands: Vec::new(),
                tags: vec!["security".into(), "threat-prevention".into()],
            });
        }
        
        // Check for decryption issues
        let decrypt_findings: Vec<_> = findings.iter()
            .filter(|f| matches!(f.bucket, BucketType::SslDecryption | BucketType::DecryptionExclusions))
            .collect();
        
        if !decrypt_findings.is_empty() {
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::Security,
                severity: Severity::Medium,
                title: "SSL Decryption Issues Detected".into(),
                description: format!(
                    "Found {} findings related to SSL decryption. Encrypted traffic \
                     inspection may be impacted.",
                    decrypt_findings.len()
                ),
                technical_detail: Some(
                    "SSL decryption enables inspection of encrypted traffic. Issues can cause \
                     connectivity problems or blind spots in threat detection.".into()
                ),
                evidence: decrypt_findings.iter().map(|f| Evidence {
                    command_id: String::new(),
                    excerpt: f.evidence.clone(),
                    line_range: None,
                    highlighted: None,
                    explanation: f.description.clone(),
                }).collect(),
                kb_articles: KnowledgeBase::get_articles("ssl decryption"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 2,
                        title: "Review SSL decryption".into(),
                        steps: vec![
                            "Check certificate validity".into(),
                            "Review decryption policy".into(),
                            "Verify SSL session capacity".into(),
                        ],
                        commands: vec![
                            "show system setting ssl-decrypt".into(),
                            "show certificate".into(),
                        ],
                        impact: ActionImpact::Medium,
                        risk: ActionRisk::Low,
                        requires_maintenance_window: false,
                    },
                ],
                confidence: 0.85,
                related_commands: Vec::new(),
                tags: vec!["security".into(), "decryption".into(), "ssl".into()],
            });
        }
        
        insights
    }
    
    /// Generate HA-related insights
    fn generate_ha_insights(
        &self,
        analyses: &[CommandAnalysis],
        findings: &[Finding],
    ) -> Vec<Insight> {
        let mut insights = Vec::new();
        
        // Check for HA issues
        let ha_findings: Vec<_> = findings.iter()
            .filter(|f| matches!(f.bucket, BucketType::HaStateDetail))
            .collect();
        
        let ha_anomalies: Vec<_> = analyses.iter()
            .filter(|a| a.command.contains("high-availability"))
            .flat_map(|a| a.anomalies.iter())
            .collect();
        
        if !ha_findings.is_empty() || !ha_anomalies.is_empty() {
            let total_issues = ha_findings.len() + ha_anomalies.len();
            
            insights.push(Insight {
                id: self.next_id(),
                category: InsightCategory::HighAvailability,
                severity: Severity::Critical,
                title: "High Availability Issues Detected".into(),
                description: format!(
                    "Found {} HA-related issues. Failover capability may be compromised.",
                    total_issues
                ),
                technical_detail: Some(
                    "HA issues can prevent proper failover during outages. Both active and passive \
                     units should be synchronized and healthy.".into()
                ),
                evidence: ha_findings.iter().map(|f| Evidence {
                    command_id: String::new(),
                    excerpt: f.evidence.clone(),
                    line_range: None,
                    highlighted: None,
                    explanation: f.description.clone(),
                }).chain(ha_anomalies.iter().map(|a| Evidence {
                    command_id: String::new(),
                    excerpt: a.value.clone(),
                    line_range: a.line_number.map(|ln| (ln, ln)),
                    highlighted: None,
                    explanation: a.description.clone(),
                })).collect(),
                kb_articles: KnowledgeBase::get_articles("high availability"),
                suggested_actions: vec![
                    SuggestedAction {
                        priority: 1,
                        title: "Restore HA health".into(),
                        steps: vec![
                            "Verify HA link connectivity".into(),
                            "Check configuration sync status".into(),
                            "Review HA state on both units".into(),
                            "Test failover if safe to do so".into(),
                        ],
                        commands: vec![
                            "show high-availability all".into(),
                            "show high-availability state".into(),
                            "show high-availability interface all".into(),
                        ],
                        impact: ActionImpact::High,
                        risk: ActionRisk::Medium,
                        requires_maintenance_window: true,
                    },
                ],
                confidence: 0.95,
                related_commands: analyses.iter()
                    .filter(|a| a.command.contains("high-availability"))
                    .map(|a| a.command.clone())
                    .collect(),
                tags: vec!["ha".into(), "high-availability".into(), "failover".into()],
            });
        }
        
        insights
    }
    
    /// Deduplicate insights based on title similarity
    fn deduplicate_insights(&self, mut insights: Vec<Insight>) -> Vec<Insight> {
        let mut seen_titles: HashSet<String> = HashSet::new();
        
        insights.retain(|insight| {
            let normalized = insight.title.to_lowercase();
            if seen_titles.contains(&normalized) {
                false
            } else {
                seen_titles.insert(normalized);
                true
            }
        });
        
        insights
    }
    
    /// Prioritize and sort insights
    fn prioritize_insights(&self, mut insights: Vec<Insight>) -> Vec<Insight> {
        // Sort by severity (Critical first), then by confidence
        insights.sort_by(|a, b| {
            let severity_order = |s: &Severity| match s {
                Severity::Critical => 0,
                Severity::High => 1,
                Severity::Medium => 2,
                Severity::Low => 3,
                Severity::Info => 4,
            };
            
            let severity_cmp = severity_order(&a.severity).cmp(&severity_order(&b.severity));
            if severity_cmp != std::cmp::Ordering::Equal {
                return severity_cmp;
            }
            
            // Higher confidence first
            b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal)
        });
        
        insights
    }
}

impl Default for InsightGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_kb_articles() {
        let articles = KnowledgeBase::get_articles("high availability");
        assert!(!articles.is_empty());
        assert!(articles[0].relevance > 0.8);
    }
    
    #[test]
    fn test_insight_prioritization() {
        let generator = InsightGenerator::new();
        
        let insights = vec![
            Insight {
                id: "1".into(),
                category: InsightCategory::Performance,
                severity: Severity::Low,
                title: "Low".into(),
                description: String::new(),
                technical_detail: None,
                evidence: Vec::new(),
                kb_articles: Vec::new(),
                suggested_actions: Vec::new(),
                confidence: 0.9,
                related_commands: Vec::new(),
                tags: Vec::new(),
            },
            Insight {
                id: "2".into(),
                category: InsightCategory::Security,
                severity: Severity::Critical,
                title: "Critical".into(),
                description: String::new(),
                technical_detail: None,
                evidence: Vec::new(),
                kb_articles: Vec::new(),
                suggested_actions: Vec::new(),
                confidence: 0.8,
                related_commands: Vec::new(),
                tags: Vec::new(),
            },
        ];
        
        let sorted = generator.prioritize_insights(insights);
        assert_eq!(sorted[0].severity, Severity::Critical);
    }
}
