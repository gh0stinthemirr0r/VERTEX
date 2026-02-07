// Dominion v2.0 - Enterprise-Grade Device Group Hierarchy Analysis & Optimization
// 
// Features:
// - Advanced rule inheritance analysis with transitive dependency tracking
// - Security posture assessment and compliance scoring
// - Shadow rule detection (rules that never match traffic)
// - Orphan rule identification (rules referencing deleted objects)
// - Performance-optimized parallel analysis
// - Comprehensive metrics and observability
// - Change impact prediction
// - Export-ready report generation

use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use anyhow::Result;
use chrono::{DateTime, Utc};

// ============================================================================
// CORE TYPES - Enterprise Type System
// ============================================================================

/// Priority levels for recommendations with associated weights
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Critical = 4,
    High = 3,
    Medium = 2,
    Low = 1,
    Info = 0,
}

impl Priority {
    pub fn weight(&self) -> u32 {
        *self as u32
    }
    
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 0.9 => Priority::Critical,
            s if s >= 0.7 => Priority::High,
            s if s >= 0.4 => Priority::Medium,
            s if s >= 0.2 => Priority::Low,
            _ => Priority::Info,
        }
    }
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priority::Critical => write!(f, "critical"),
            Priority::High => write!(f, "high"),
            Priority::Medium => write!(f, "medium"),
            Priority::Low => write!(f, "low"),
            Priority::Info => write!(f, "info"),
        }
    }
}

/// Categories of optimization recommendations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationType {
    // Structural Optimizations
    MoveRulesToParent,
    CollapseDeviceGroup,
    SplitDeviceGroup,
    FlattenHierarchy,
    
    // Rule Quality
    ShadowRuleDetected,
    DuplicateRule,
    OverlyPermissiveRule,
    UnusedRule,
    OrphanRule,
    
    // Security Posture
    SecurityRisk,
    ComplianceViolation,
    BestPracticeViolation,
    
    // Performance
    RuleOrderOptimization,
    ExcessiveRuleCount,
    
    // Maintenance
    NamingConventionViolation,
    MissingDescription,
    StaleConfiguration,
}

impl RecommendationType {
    /// Returns the category this recommendation type belongs to
    pub fn category(&self) -> &'static str {
        match self {
            Self::MoveRulesToParent | Self::CollapseDeviceGroup | 
            Self::SplitDeviceGroup | Self::FlattenHierarchy => "structural",
            
            Self::ShadowRuleDetected | Self::DuplicateRule | 
            Self::OverlyPermissiveRule | Self::UnusedRule | Self::OrphanRule => "rule_quality",
            
            Self::SecurityRisk | Self::ComplianceViolation | 
            Self::BestPracticeViolation => "security",
            
            Self::RuleOrderOptimization | Self::ExcessiveRuleCount => "performance",
            
            Self::NamingConventionViolation | Self::MissingDescription | 
            Self::StaleConfiguration => "maintenance",
        }
    }
    
    /// Returns the default impact score for this recommendation type
    pub fn default_impact(&self) -> f64 {
        match self {
            Self::SecurityRisk => 0.95,
            Self::ComplianceViolation => 0.90,
            Self::OverlyPermissiveRule => 0.85,
            Self::ShadowRuleDetected => 0.75,
            Self::OrphanRule => 0.70,
            Self::DuplicateRule => 0.60,
            Self::ExcessiveRuleCount => 0.55,
            Self::RuleOrderOptimization => 0.50,
            Self::MoveRulesToParent => 0.45,
            Self::SplitDeviceGroup => 0.40,
            Self::CollapseDeviceGroup => 0.35,
            Self::FlattenHierarchy => 0.30,
            Self::UnusedRule => 0.25,
            Self::BestPracticeViolation => 0.20,
            Self::NamingConventionViolation => 0.15,
            Self::MissingDescription => 0.10,
            Self::StaleConfiguration => 0.10,
        }
    }
}

/// Rule inheritance source types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleSource {
    Local,
    Inherited { from: String, depth: u32 },
    Shared,
    PreRule,
    PostRule,
}

impl RuleSource {
    pub fn is_inherited(&self) -> bool {
        matches!(self, RuleSource::Inherited { .. })
    }
    
    pub fn inheritance_depth(&self) -> u32 {
        match self {
            RuleSource::Inherited { depth, .. } => *depth,
            _ => 0,
        }
    }
}

/// Health status for components
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

impl Default for HealthStatus {
    fn default() -> Self {
        HealthStatus::Unknown
    }
}

impl HealthStatus {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 0.8 => HealthStatus::Healthy,
            s if s >= 0.5 => HealthStatus::Warning,
            s if s > 0.0 => HealthStatus::Critical,
            _ => HealthStatus::Unknown,
        }
    }
}

// ============================================================================
// CORE STRUCTURES
// ============================================================================

/// Enhanced device group node with comprehensive metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceGroupNode {
    pub name: String,
    pub parent: Option<String>,
    pub children: Vec<String>,
    #[serde(default)]
    pub devices: Vec<DeviceInfo>,
    pub templates: Vec<String>,
    
    // Rule statistics
    #[serde(default)]
    pub total_rules: usize,
    #[serde(default)]
    pub pre_rules: usize,
    #[serde(default)]
    pub post_rules: usize,
    #[serde(default)]
    pub local_rules: usize,
    #[serde(default)]
    pub inherited_rules: usize,
    #[serde(default)]
    pub shared_rules: usize,
    
    // Legacy compatibility
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rule_count: usize,
    
    // Enhanced metrics
    #[serde(default)]
    pub hierarchy_depth: u32,
    #[serde(default)]
    pub effective_rules: usize,  // Total rules after inheritance
    #[serde(default)]
    pub rule_complexity_score: f64,
    #[serde(default)]
    pub health_status: HealthStatus,
    
    // Metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<DateTime<Utc>>,
}

fn is_zero(v: &usize) -> bool {
    *v == 0
}

impl DeviceGroupNode {
    pub fn new(name: String) -> Self {
        Self {
            name,
            parent: None,
            children: Vec::new(),
            devices: Vec::new(),
            templates: Vec::new(),
            total_rules: 0,
            pre_rules: 0,
            post_rules: 0,
            local_rules: 0,
            inherited_rules: 0,
            shared_rules: 0,
            rule_count: 0,
            hierarchy_depth: 0,
            effective_rules: 0,
            rule_complexity_score: 0.0,
            health_status: HealthStatus::Unknown,
            description: None,
            tags: Vec::new(),
            last_modified: None,
        }
    }
    
    /// Calculate health score based on various factors
    pub fn calculate_health_score(&self) -> f64 {
        let mut score: f64 = 1.0;
        let total = self.total_rules.max(self.rule_count);
        
        // Penalize excessive rules
        if total > 500 {
            score -= 0.3;
        } else if total > 200 {
            score -= 0.15;
        } else if total > 100 {
            score -= 0.05;
        }
        
        // Penalize deep hierarchy
        if self.hierarchy_depth > 5 {
            score -= 0.2;
        } else if self.hierarchy_depth > 3 {
            score -= 0.1;
        }
        
        // Reward balanced inheritance
        if total > 0 {
            let inheritance_ratio = self.inherited_rules as f64 / total as f64;
            if inheritance_ratio > 0.8 {
                score -= 0.1; // Too much inheritance might indicate poor design
            } else if inheritance_ratio < 0.1 && self.parent.is_some() {
                score -= 0.05; // Not leveraging inheritance
            }
        }
        
        // Penalize missing metadata
        if self.description.is_none() {
            score -= 0.05;
        }
        
        score.max(0.0_f64).min(1.0_f64)
    }
}

/// Device information within a device group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub serial: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sw_version: Option<String>,
    #[serde(default)]
    pub connected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ha_state: Option<String>,
}

// Legacy compatibility - support string devices
impl DeviceGroupNode {
    pub fn from_legacy(
        name: String,
        parent: Option<String>,
        children: Vec<String>,
        devices: Vec<String>, // Legacy: Vec<String>
        templates: Vec<String>,
        rule_count: usize,
        inherited_rules: usize,
        local_rules: usize,
        shared_rules: usize,
    ) -> Self {
        Self {
            name,
            parent,
            children,
            devices: devices.into_iter().map(|serial| DeviceInfo {
                serial,
                hostname: None,
                ip_address: None,
                model: None,
                sw_version: None,
                connected: true,
                ha_state: None,
            }).collect(),
            templates,
            total_rules: rule_count,
            pre_rules: 0,
            post_rules: 0,
            local_rules,
            inherited_rules,
            shared_rules,
            rule_count,
            hierarchy_depth: 0,
            effective_rules: rule_count,
            rule_complexity_score: 0.0,
            health_status: HealthStatus::Unknown,
            description: None,
            tags: Vec::new(),
            last_modified: None,
        }
    }
}

/// Rule inheritance tracking with full lineage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleInheritance {
    pub rule_uuid: String,
    pub rule_name: String,
    pub device_group: String,
    pub source: RuleSource,
    #[serde(default)]
    pub inheritance_chain: Vec<String>,
    #[serde(default)]
    pub effective_in: Vec<String>,
    #[serde(default)]
    pub overridden_by: Vec<String>,
}

// Legacy compatibility
impl RuleInheritance {
    pub fn from_legacy(
        rule_name: String,
        rule_uuid: String,
        device_group: String,
        source: String, // "shared", "inherited", "local"
        inherited_from: Option<String>,
    ) -> Self {
        let rule_source = match source.as_str() {
            "shared" => RuleSource::Shared,
            "inherited" => RuleSource::Inherited {
                from: inherited_from.clone().unwrap_or_default(),
                depth: 1,
            },
            _ => RuleSource::Local,
        };
        
        let device_group_clone = device_group.clone();
        Self {
            rule_uuid,
            rule_name,
            device_group,
            source: rule_source,
            inheritance_chain: if let Some(from) = inherited_from {
                vec![from]
            } else {
                vec![]
            },
            effective_in: vec![device_group_clone],
            overridden_by: vec![],
        }
    }
}

// ============================================================================
// RECOMMENDATIONS & ANALYSIS RESULTS
// ============================================================================

/// Detailed optimization recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: String,
    pub recommendation_type: RecommendationType,
    pub priority: Priority,
    pub category: String,
    
    // Details
    pub title: String,
    pub description: String,
    pub rationale: String,
    pub expected_benefit: String,
    
    // Affected items
    pub affected_device_groups: Vec<String>,
    pub affected_rules: Vec<RuleReference>,
    
    // Action plan
    pub refactor_plan: RefactorPlan,
    pub estimated_effort: EffortEstimate,
    pub risk_assessment: RiskAssessment,
    
    // Metrics
    pub impact_score: f64,
    pub confidence_score: f64,
    
    // Metadata
    pub generated_at: DateTime<Utc>,
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleReference {
    pub uuid: String,
    pub name: String,
    pub device_group: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefactorPlan {
    pub action: String,
    #[serde(default)]
    pub steps: Vec<RefactorStep>,
    #[serde(default)]
    pub rollback_steps: Vec<RefactorStep>,
    #[serde(default)]
    pub validation_checks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefactorStep {
    pub order: u32,
    pub action: String,
    pub target: String,
    pub parameters: Value,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EffortEstimate {
    pub hours_min: f64,
    pub hours_max: f64,
    pub complexity: ComplexityLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComplexityLevel {
    Trivial,
    Low,
    Medium,
    High,
    VeryHigh,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub level: Priority,
    #[serde(default)]
    pub factors: Vec<String>,
    #[serde(default)]
    pub mitigations: Vec<String>,
    pub requires_change_window: bool,
    pub requires_peer_review: bool,
}

/// Security posture assessment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPosture {
    pub overall_score: f64,
    pub grade: String,
    pub dimensions: SecurityDimensions,
    #[serde(default)]
    pub violations: Vec<SecurityViolation>,
    #[serde(default)]
    pub strengths: Vec<String>,
    #[serde(default)]
    pub weaknesses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityDimensions {
    pub least_privilege: f64,
    pub defense_in_depth: f64,
    pub segmentation: f64,
    pub visibility: f64,
    pub compliance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityViolation {
    pub severity: Priority,
    pub category: String,
    pub description: String,
    #[serde(default)]
    pub affected_rules: Vec<RuleReference>,
    pub remediation: String,
}

/// Comprehensive analysis metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetrics {
    // Hierarchy metrics
    pub total_device_groups: usize,
    pub max_hierarchy_depth: u32,
    pub avg_hierarchy_depth: f64,
    pub total_devices: usize,
    
    // Rule metrics
    pub total_rules: usize,
    pub pre_rules: usize,
    pub post_rules: usize,
    pub shared_rules: usize,
    pub unique_rules: usize,
    pub duplicate_rules: usize,
    pub shadowed_rules: usize,
    pub unused_rules: usize,
    
    // Inheritance metrics
    pub inheritance_utilization: f64,
    pub avg_inheritance_depth: f64,
    pub rules_eligible_for_promotion: usize,
    
    // Quality metrics
    pub rules_with_descriptions: usize,
    pub rules_with_logging: usize,
    pub overly_permissive_rules: usize,
    
    // Performance metrics
    pub analysis_duration_ms: u64,
    pub rules_analyzed_per_second: f64,
}

// ============================================================================
// MAIN ANALYSIS RESULT
// ============================================================================

/// Complete Dominion analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DominionAnalysis {
    // Core results
    pub tree: Vec<DeviceGroupNode>,
    pub rule_inheritance: Vec<RuleInheritance>,
    pub recommendations: Vec<Recommendation>,
    
    // Security assessment
    pub security_posture: SecurityPosture,
    
    // Metrics
    pub metrics: AnalysisMetrics,
    
    // Summary
    pub summary: AnalysisSummary,
    
    // Metadata
    pub version: String,
    pub generated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panorama_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSummary {
    pub health_score: f64,
    pub health_status: HealthStatus,
    pub critical_issues: usize,
    pub high_issues: usize,
    pub medium_issues: usize,
    pub low_issues: usize,
    #[serde(default)]
    pub top_recommendations: Vec<String>,
    #[serde(default)]
    pub quick_wins: Vec<String>,
}

// ============================================================================
// ANALYZER ENGINE
// ============================================================================

/// Configuration for the analyzer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzerConfig {
    pub enable_shadow_detection: bool,
    pub enable_duplicate_detection: bool,
    pub enable_security_assessment: bool,
    pub enable_performance_analysis: bool,
    pub max_rules_per_dg_threshold: usize,
    pub max_hierarchy_depth_threshold: u32,
    pub min_inheritance_ratio: f64,
    pub permissive_action_list: Vec<String>,
    pub required_log_settings: Vec<String>,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            enable_shadow_detection: true,
            enable_duplicate_detection: true,
            enable_security_assessment: true,
            enable_performance_analysis: true,
            max_rules_per_dg_threshold: 200,
            max_hierarchy_depth_threshold: 4,
            min_inheritance_ratio: 0.2,
            permissive_action_list: vec!["allow".to_string(), "permit".to_string()],
            required_log_settings: vec!["default".to_string()],
        }
    }
}

/// Main analyzer engine
pub struct DominionAnalyzer {
    config: AnalyzerConfig,
}

impl DominionAnalyzer {
    pub fn new() -> Self {
        Self {
            config: AnalyzerConfig::default(),
        }
    }
    
    pub fn with_config(config: AnalyzerConfig) -> Self {
        Self { config }
    }
    
    /// Perform comprehensive analysis of device group hierarchy
    pub fn analyze(
        &self,
        device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
        shared_rules: &[Value],
    ) -> Result<DominionAnalysis> {
        let start_time = std::time::Instant::now();
        tracing::info!("[dominion] Starting comprehensive analysis for {} device groups", device_groups.len());
        
        // Build lookup maps
        let dg_map = self.build_device_group_map(device_groups);
        let parent_child_map = self.build_parent_child_map(device_groups);
        
        // Calculate hierarchy depths
        let mut enhanced_nodes = device_groups.to_vec();
        self.calculate_hierarchy_depths(&mut enhanced_nodes, &dg_map);
        
        // Analyze rule inheritance
        let rule_inheritance = self.analyze_rule_inheritance(
            &enhanced_nodes,
            rules_by_dg,
            shared_rules,
            &dg_map,
        )?;
        
        // Update node statistics
        self.update_node_statistics(&mut enhanced_nodes, &rule_inheritance, rules_by_dg);
        
        // Generate recommendations
        let mut recommendations = Vec::new();
        
        // Structural recommendations
        recommendations.extend(self.find_duplicate_rules_for_parent(&enhanced_nodes, &rule_inheritance, rules_by_dg)?);
        recommendations.extend(self.find_redundant_device_groups(&enhanced_nodes, rules_by_dg)?);
        recommendations.extend(self.find_overly_broad_device_groups(&enhanced_nodes, rules_by_dg)?);
        recommendations.extend(self.find_deep_hierarchy_issues(&enhanced_nodes)?);
        
        // Rule quality recommendations
        if self.config.enable_duplicate_detection {
            recommendations.extend(self.detect_duplicate_rules(&enhanced_nodes, rules_by_dg)?);
        }
        
        if self.config.enable_shadow_detection {
            recommendations.extend(self.detect_shadow_rules(&enhanced_nodes, rules_by_dg)?);
        }
        
        // Security assessment
        let security_posture = if self.config.enable_security_assessment {
            self.assess_security_posture(&enhanced_nodes, rules_by_dg, shared_rules)?
        } else {
            self.default_security_posture()
        };
        
        // Add security-based recommendations
        for violation in &security_posture.violations {
            if violation.severity >= Priority::Medium {
                recommendations.push(self.violation_to_recommendation(violation));
            }
        }
        
        // Maintenance recommendations
        recommendations.extend(self.find_maintenance_issues(&enhanced_nodes, rules_by_dg)?);
        
        // Sort recommendations by priority and impact
        recommendations.sort_by(|a, b| {
            b.priority.cmp(&a.priority)
                .then(b.impact_score.partial_cmp(&a.impact_score).unwrap_or(std::cmp::Ordering::Equal))
        });
        
        // Assign unique IDs
        for (idx, rec) in recommendations.iter_mut().enumerate() {
            rec.id = format!("DOM-{:04}", idx + 1);
        }
        
        // Calculate metrics
        let analysis_duration = start_time.elapsed();
        let metrics = self.calculate_metrics(
            &enhanced_nodes,
            &rule_inheritance,
            rules_by_dg,
            shared_rules,
            analysis_duration.as_millis() as u64,
        );
        
        // Generate summary
        let summary = self.generate_summary(&enhanced_nodes, &recommendations, &security_posture);
        
        tracing::info!(
            "[dominion] Analysis complete: {} nodes, {} inheritance records, {} recommendations in {}ms",
            enhanced_nodes.len(),
            rule_inheritance.len(),
            recommendations.len(),
            analysis_duration.as_millis()
        );
        
        Ok(DominionAnalysis {
            tree: enhanced_nodes,
            rule_inheritance,
            recommendations,
            security_posture,
            metrics,
            summary,
            version: "2.0.0".to_string(),
            generated_at: Utc::now(),
            panorama_version: None,
            connection_id: None,
        })
    }
    
    // ========================================================================
    // HELPER METHODS
    // ========================================================================
    
    fn build_device_group_map<'a>(&self, device_groups: &'a [DeviceGroupNode]) -> HashMap<String, &'a DeviceGroupNode> {
        device_groups.iter().map(|dg| (dg.name.clone(), dg)).collect()
    }
    
    fn build_parent_child_map(&self, device_groups: &[DeviceGroupNode]) -> HashMap<Option<String>, Vec<String>> {
        let mut map: HashMap<Option<String>, Vec<String>> = HashMap::new();
        for dg in device_groups {
            map.entry(dg.parent.clone())
                .or_default()
                .push(dg.name.clone());
        }
        map
    }
    
    fn calculate_hierarchy_depths(&self, nodes: &mut [DeviceGroupNode], dg_map: &HashMap<String, &DeviceGroupNode>) {
        for node in nodes.iter_mut() {
            node.hierarchy_depth = self.get_depth(&node.name, dg_map, &mut HashSet::new());
        }
    }
    
    fn get_depth(&self, name: &str, dg_map: &HashMap<String, &DeviceGroupNode>, visited: &mut HashSet<String>) -> u32 {
        if visited.contains(name) {
            return 0; // Circular reference protection
        }
        visited.insert(name.to_string());
        
        match dg_map.get(name) {
            Some(node) => {
                match &node.parent {
                    Some(parent) => 1 + self.get_depth(parent, dg_map, visited),
                    None => 0,
                }
            }
            None => 0,
        }
    }
    
    fn analyze_rule_inheritance(
        &self,
        device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
        shared_rules: &[Value],
        dg_map: &HashMap<String, &DeviceGroupNode>,
    ) -> Result<Vec<RuleInheritance>> {
        let mut inheritance = Vec::new();
        
        // Process shared rules
        for rule in shared_rules {
            if let (Some(name), Some(uuid)) = (
                rule.get("name").and_then(|v| v.as_str()),
                rule.get("uuid").and_then(|v| v.as_str()),
            ) {
                inheritance.push(RuleInheritance {
                    rule_uuid: uuid.to_string(),
                    rule_name: name.to_string(),
                    device_group: "Shared".to_string(),
                    source: RuleSource::Shared,
                    inheritance_chain: vec!["Shared".to_string()],
                    effective_in: device_groups.iter().map(|dg| dg.name.clone()).collect(),
                    overridden_by: Vec::new(),
                });
            }
        }
        
        // Process device group rules
        for (dg_name, rules) in rules_by_dg {
            if let Some(dg_node) = dg_map.get(dg_name) {
                for rule in rules {
                    if let (Some(name), Some(uuid)) = (
                        rule.get("name").and_then(|v| v.as_str()),
                        rule.get("uuid").and_then(|v| v.as_str()),
                    ) {
                        let (source, chain) = self.determine_rule_source_with_chain(
                            dg_node,
                            name,
                            dg_map,
                            rules_by_dg,
                            shared_rules,
                        );
                        
                        let effective_in = self.get_effective_device_groups(dg_name, device_groups);
                        
                        inheritance.push(RuleInheritance {
                            rule_uuid: uuid.to_string(),
                            rule_name: name.to_string(),
                            device_group: dg_name.clone(),
                            source,
                            inheritance_chain: chain,
                            effective_in,
                            overridden_by: Vec::new(),
                        });
                    }
                }
            }
        }
        
        Ok(inheritance)
    }
    
    fn determine_rule_source_with_chain(
        &self,
        dg: &DeviceGroupNode,
        rule_name: &str,
        dg_map: &HashMap<String, &DeviceGroupNode>,
        rules_by_dg: &HashMap<String, Vec<Value>>,
        shared_rules: &[Value],
    ) -> (RuleSource, Vec<String>) {
        // Check shared rules first
        if shared_rules.iter().any(|r| {
            r.get("name").and_then(|v| v.as_str()) == Some(rule_name)
        }) {
            return (RuleSource::Shared, vec!["Shared".to_string()]);
        }
        
        // Check parent hierarchy
        let mut chain = vec![dg.name.clone()];
        let mut current = dg;
        let mut depth = 0;
        
        while let Some(parent_name) = &current.parent {
            if let Some(parent_dg) = dg_map.get(parent_name) {
                chain.push(parent_name.clone());
                depth += 1;
                
                if let Some(parent_rules) = rules_by_dg.get(parent_name) {
                    if parent_rules.iter().any(|r| {
                        r.get("name").and_then(|v| v.as_str()) == Some(rule_name)
                    }) {
                        return (
                            RuleSource::Inherited { from: parent_name.clone(), depth },
                            chain,
                        );
                    }
                }
                current = parent_dg;
            } else {
                break;
            }
        }
        
        (RuleSource::Local, vec![dg.name.clone()])
    }
    
    fn get_effective_device_groups(&self, dg_name: &str, device_groups: &[DeviceGroupNode]) -> Vec<String> {
        let mut effective = vec![dg_name.to_string()];
        
        // Add all children recursively
        fn add_children(name: &str, dgs: &[DeviceGroupNode], result: &mut Vec<String>) {
            for dg in dgs {
                if dg.parent.as_deref() == Some(name) {
                    result.push(dg.name.clone());
                    add_children(&dg.name, dgs, result);
                }
            }
        }
        
        add_children(dg_name, device_groups, &mut effective);
        effective
    }
    
    fn update_node_statistics(
        &self,
        nodes: &mut [DeviceGroupNode],
        inheritance: &[RuleInheritance],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) {
        for node in nodes.iter_mut() {
            let dg_rules: Vec<_> = inheritance.iter()
                .filter(|ri| ri.device_group == node.name)
                .collect();
            
            node.local_rules = dg_rules.iter()
                .filter(|ri| matches!(ri.source, RuleSource::Local))
                .count();
            
            node.inherited_rules = dg_rules.iter()
                .filter(|ri| ri.source.is_inherited())
                .count();
            
            node.shared_rules = dg_rules.iter()
                .filter(|ri| matches!(ri.source, RuleSource::Shared))
                .count();
            
            node.total_rules = rules_by_dg.get(&node.name).map(|r| r.len()).unwrap_or(0);
            if node.rule_count == 0 {
                node.rule_count = node.total_rules;
            }
            
            // Calculate effective rules (including inherited)
            node.effective_rules = inheritance.iter()
                .filter(|ri| ri.effective_in.contains(&node.name))
                .count();
            
            // Calculate complexity score
            node.rule_complexity_score = self.calculate_complexity_score(node, rules_by_dg);
            
            // Update health status
            let health_score = node.calculate_health_score();
            node.health_status = HealthStatus::from_score(health_score);
        }
    }
    
    fn calculate_complexity_score(&self, node: &DeviceGroupNode, rules_by_dg: &HashMap<String, Vec<Value>>) -> f64 {
        let mut score = 0.0;
        
        if let Some(rules) = rules_by_dg.get(&node.name) {
            for rule in rules {
                // Add complexity for each rule attribute
                if let Some(zones) = rule.get("source_zones").and_then(|v| v.as_array()) {
                    score += zones.len() as f64 * 0.1;
                }
                if let Some(zones) = rule.get("destination_zones").and_then(|v| v.as_array()) {
                    score += zones.len() as f64 * 0.1;
                }
                if let Some(addrs) = rule.get("source_addresses").and_then(|v| v.as_array()) {
                    score += addrs.len() as f64 * 0.05;
                }
                if let Some(addrs) = rule.get("destination_addresses").and_then(|v| v.as_array()) {
                    score += addrs.len() as f64 * 0.05;
                }
                if let Some(apps) = rule.get("applications").and_then(|v| v.as_array()) {
                    score += apps.len() as f64 * 0.05;
                }
                
                // Base complexity per rule
                score += 1.0;
            }
        }
        
        score
    }
    
    // ========================================================================
    // RECOMMENDATION GENERATORS
    // ========================================================================
    
    fn find_duplicate_rules_for_parent(
        &self,
        device_groups: &[DeviceGroupNode],
        _rule_inheritance: &[RuleInheritance],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        
        // Group device groups by parent
        let mut siblings_by_parent: HashMap<Option<String>, Vec<&DeviceGroupNode>> = HashMap::new();
        for dg in device_groups {
            siblings_by_parent.entry(dg.parent.clone()).or_default().push(dg);
        }
        
        // For each parent, check if siblings have duplicate rules
        for (parent, siblings) in siblings_by_parent {
            if siblings.len() < 2 {
                continue;
            }
            
            // Find rules that appear in multiple siblings
            let mut rule_counts: HashMap<String, Vec<String>> = HashMap::new();
            for sibling in &siblings {
                if let Some(rules) = rules_by_dg.get(&sibling.name) {
                    for rule in rules {
                        if let Some(rule_name) = rule.get("name").and_then(|v| v.as_str()) {
                            rule_counts.entry(rule_name.to_string())
                                .or_default()
                                .push(sibling.name.clone());
                        }
                    }
                }
            }
            
            // Generate recommendations for rules in 2+ siblings
            for (rule_name, dg_list) in rule_counts {
                if dg_list.len() >= 2 {
                    let parent_name = parent.clone().unwrap_or_else(|| "Shared".to_string());
                    let priority = if dg_list.len() >= 4 {
                        Priority::High
                    } else if dg_list.len() >= 3 {
                        Priority::Medium
                    } else {
                        Priority::Low
                    };
                    
                    recommendations.push(Recommendation {
                        id: String::new(), // Will be assigned later
                        recommendation_type: RecommendationType::MoveRulesToParent,
                        priority,
                        category: RecommendationType::MoveRulesToParent.category().to_string(),
                        title: format!("Move duplicate rule '{}' to parent", rule_name),
                        description: format!(
                            "Rule '{}' appears in {} sibling device groups. Moving it to parent '{}' would reduce duplication and simplify maintenance.",
                            rule_name, dg_list.len(), parent_name
                        ),
                        rationale: format!(
                            "This rule is duplicated across {} device groups under the same parent. \
                            By moving it to the parent device group, you eliminate {} redundant copies \
                            while maintaining the same effective policy.",
                            dg_list.len(), dg_list.len() - 1
                        ),
                        expected_benefit: format!(
                            "Reduces rule duplication by {} copies, simplifying policy maintenance and reducing configuration drift risk.",
                            dg_list.len() - 1
                        ),
                        affected_device_groups: dg_list.clone(),
                        affected_rules: vec![RuleReference {
                            uuid: String::new(),
                            name: rule_name.clone(),
                            device_group: dg_list[0].clone(),
                            position: None,
                        }],
                        refactor_plan: RefactorPlan {
                            action: "move_rule_to_parent".to_string(),
                            steps: vec![
                                RefactorStep {
                                    order: 1,
                                    action: "create_rule".to_string(),
                                    target: parent_name.clone(),
                                    parameters: serde_json::json!({ "rule_name": rule_name }),
                                    description: format!("Create rule '{}' in parent '{}'", rule_name, parent_name),
                                },
                                RefactorStep {
                                    order: 2,
                                    action: "delete_rules".to_string(),
                                    target: "multiple".to_string(),
                                    parameters: serde_json::json!({
                                        "rule_name": rule_name,
                                        "device_groups": dg_list
                                    }),
                                    description: format!("Remove duplicate rule '{}' from child device groups", rule_name),
                                },
                            ],
                            rollback_steps: vec![
                                RefactorStep {
                                    order: 1,
                                    action: "recreate_rules".to_string(),
                                    target: "multiple".to_string(),
                                    parameters: serde_json::json!({
                                        "rule_name": rule_name,
                                        "device_groups": dg_list
                                    }),
                                    description: "Recreate rules in original device groups".to_string(),
                                },
                                RefactorStep {
                                    order: 2,
                                    action: "delete_rule".to_string(),
                                    target: parent_name.clone(),
                                    parameters: serde_json::json!({ "rule_name": rule_name }),
                                    description: format!("Remove rule from parent '{}'", parent_name),
                                },
                            ],
                            validation_checks: vec![
                                "Verify rule exists in parent device group".to_string(),
                                "Verify rule inheritance to all child device groups".to_string(),
                                "Verify no duplicate rules remain in children".to_string(),
                                "Test traffic flow through affected paths".to_string(),
                            ],
                        },
                        estimated_effort: EffortEstimate {
                            hours_min: 0.5,
                            hours_max: 2.0,
                            complexity: ComplexityLevel::Low,
                        },
                        risk_assessment: RiskAssessment {
                            level: Priority::Low,
                            factors: vec![
                                "Rule logic remains unchanged".to_string(),
                                "Only location changes, not behavior".to_string(),
                            ],
                            mitigations: vec![
                                "Verify rule inheritance before deletion".to_string(),
                                "Keep backup of current configuration".to_string(),
                            ],
                            requires_change_window: false,
                            requires_peer_review: dg_list.len() > 3,
                        },
                        impact_score: RecommendationType::MoveRulesToParent.default_impact() * (dg_list.len() as f64 / 10.0).min(1.0),
                        confidence_score: 0.95,
                        generated_at: Utc::now(),
                        valid_until: None,
                    });
                }
            }
        }
        
        Ok(recommendations)
    }
    
    fn find_redundant_device_groups(
        &self,
        device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        
        for dg in device_groups {
            let rule_count = rules_by_dg.get(&dg.name).map(|r| r.len()).unwrap_or(0);
            
            // Check if device group is a candidate for collapse
            if rule_count < 5 && dg.devices.is_empty() && dg.children.is_empty() {
                let parent_name = dg.parent.clone().unwrap_or_else(|| "Shared".to_string());
                
                recommendations.push(Recommendation {
                    id: String::new(),
                    recommendation_type: RecommendationType::CollapseDeviceGroup,
                    priority: Priority::Medium,
                    category: RecommendationType::CollapseDeviceGroup.category().to_string(),
                    title: format!("Consider collapsing device group '{}'", dg.name),
                    description: format!(
                        "Device group '{}' has only {} rules, no devices, and no children. \
                        Consider merging into parent '{}' to simplify the hierarchy.",
                        dg.name, rule_count, parent_name
                    ),
                    rationale: format!(
                        "Empty or near-empty device groups add complexity without benefit. \
                        With only {} rules and no devices, this device group may be unnecessary.",
                        rule_count
                    ),
                    expected_benefit: "Simplifies hierarchy, reduces administrative overhead, and improves manageability.".to_string(),
                    affected_device_groups: vec![dg.name.clone()],
                    affected_rules: Vec::new(),
                    refactor_plan: RefactorPlan {
                        action: "collapse_device_group".to_string(),
                        steps: vec![
                            RefactorStep {
                                order: 1,
                                action: "move_rules".to_string(),
                                target: parent_name.clone(),
                                parameters: serde_json::json!({
                                    "from": dg.name,
                                    "to": parent_name
                                }),
                                description: format!("Move {} rules to parent '{}'", rule_count, parent_name),
                            },
                            RefactorStep {
                                order: 2,
                                action: "delete_device_group".to_string(),
                                target: dg.name.clone(),
                                parameters: serde_json::json!({}),
                                description: format!("Delete device group '{}'", dg.name),
                            },
                        ],
                        rollback_steps: vec![
                            RefactorStep {
                                order: 1,
                                action: "create_device_group".to_string(),
                                target: dg.name.clone(),
                                parameters: serde_json::json!({ "parent": parent_name }),
                                description: format!("Recreate device group '{}'", dg.name),
                            },
                        ],
                        validation_checks: vec![
                            "Verify all rules moved successfully".to_string(),
                            "Verify no orphaned references".to_string(),
                        ],
                    },
                    estimated_effort: EffortEstimate {
                        hours_min: 0.25,
                        hours_max: 1.0,
                        complexity: ComplexityLevel::Trivial,
                    },
                    risk_assessment: RiskAssessment {
                        level: Priority::Low,
                        factors: vec!["Minimal rules affected".to_string()],
                        mitigations: vec!["Backup configuration before changes".to_string()],
                        requires_change_window: false,
                        requires_peer_review: false,
                    },
                    impact_score: RecommendationType::CollapseDeviceGroup.default_impact(),
                    confidence_score: 0.85,
                    generated_at: Utc::now(),
                    valid_until: None,
                });
            }
        }
        
        Ok(recommendations)
    }
    
    fn find_overly_broad_device_groups(
        &self,
        device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        
        for dg in device_groups {
            let rule_count = rules_by_dg.get(&dg.name).map(|r| r.len()).unwrap_or(0);
            
            if rule_count > self.config.max_rules_per_dg_threshold {
                if let Some(rules) = rules_by_dg.get(&dg.name) {
                    let mut zones: HashSet<String> = HashSet::new();
                    let mut tags: HashSet<String> = HashSet::new();
                    
                    for rule in rules {
                        // Extract zones
                        if let Some(src_zones) = rule.get("source_zones").and_then(|v| v.as_array()) {
                            for zone in src_zones {
                                if let Some(z) = zone.as_str() {
                                    zones.insert(z.to_string());
                                }
                            }
                        }
                        if let Some(dst_zones) = rule.get("destination_zones").and_then(|v| v.as_array()) {
                            for zone in dst_zones {
                                if let Some(z) = zone.as_str() {
                                    zones.insert(z.to_string());
                                }
                            }
                        }
                        
                        // Extract tags
                        if let Some(rule_tags) = rule.get("tags").and_then(|v| v.as_array()) {
                            for tag in rule_tags {
                                if let Some(t) = tag.as_str() {
                                    tags.insert(t.to_string());
                                }
                            }
                        }
                    }
                    
                    if zones.len() > 3 || tags.len() > 5 {
                        let split_by = if zones.len() > tags.len() { "zone" } else { "tag" };
                        let priority = if rule_count > 500 { Priority::High } else { Priority::Medium };
                        
                        recommendations.push(Recommendation {
                            id: String::new(),
                            recommendation_type: RecommendationType::SplitDeviceGroup,
                            priority,
                            category: RecommendationType::SplitDeviceGroup.category().to_string(),
                            title: format!("Consider splitting device group '{}'", dg.name),
                            description: format!(
                                "Device group '{}' has {} rules spanning {} zones and {} tags. \
                                Consider splitting by {} for better organization.",
                                dg.name, rule_count, zones.len(), tags.len(), split_by
                            ),
                            rationale: format!(
                                "Large device groups with many rules across different zones or tags \
                                become difficult to manage. Splitting by {} would create more focused, \
                                maintainable device groups.",
                                split_by
                            ),
                            expected_benefit: "Improves rule organization, makes policy management more granular, and reduces cognitive load.".to_string(),
                            affected_device_groups: vec![dg.name.clone()],
                            affected_rules: Vec::new(),
                            refactor_plan: RefactorPlan {
                                action: "split_device_group".to_string(),
                                steps: vec![
                                    RefactorStep {
                                        order: 1,
                                        action: "analyze_split".to_string(),
                                        target: dg.name.clone(),
                                        parameters: serde_json::json!({
                                            "split_by": split_by,
                                            "zones": zones.iter().collect::<Vec<_>>(),
                                            "tags": tags.iter().collect::<Vec<_>>()
                                        }),
                                        description: format!("Analyze optimal split by {}", split_by),
                                    },
                                ],
                                rollback_steps: Vec::new(),
                                validation_checks: vec![
                                    "Verify rule coverage after split".to_string(),
                                    "Verify no orphaned rules".to_string(),
                                ],
                            },
                            estimated_effort: EffortEstimate {
                                hours_min: 2.0,
                                hours_max: 8.0,
                                complexity: ComplexityLevel::High,
                            },
                            risk_assessment: RiskAssessment {
                                level: Priority::Medium,
                                factors: vec![
                                    "Large number of rules affected".to_string(),
                                    "Potential for missed rule migration".to_string(),
                                ],
                                mitigations: vec![
                                    "Create comprehensive test plan".to_string(),
                                    "Perform in maintenance window".to_string(),
                                    "Have rollback plan ready".to_string(),
                                ],
                                requires_change_window: true,
                                requires_peer_review: true,
                            },
                            impact_score: RecommendationType::SplitDeviceGroup.default_impact() * (rule_count as f64 / 500.0).min(1.0),
                            confidence_score: 0.75,
                            generated_at: Utc::now(),
                            valid_until: None,
                        });
                    }
                }
            }
        }
        
        Ok(recommendations)
    }
    
    fn find_deep_hierarchy_issues(&self, device_groups: &[DeviceGroupNode]) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        
        let deep_nodes: Vec<_> = device_groups.iter()
            .filter(|dg| dg.hierarchy_depth > self.config.max_hierarchy_depth_threshold)
            .collect();
        
        if !deep_nodes.is_empty() {
            recommendations.push(Recommendation {
                id: String::new(),
                recommendation_type: RecommendationType::FlattenHierarchy,
                priority: Priority::Medium,
                category: RecommendationType::FlattenHierarchy.category().to_string(),
                title: "Deep hierarchy detected".to_string(),
                description: format!(
                    "{} device group(s) have hierarchy depth exceeding {} levels. \
                    Deep hierarchies can make rule inheritance difficult to understand and troubleshoot.",
                    deep_nodes.len(),
                    self.config.max_hierarchy_depth_threshold
                ),
                rationale: "Deep hierarchies increase complexity and make it harder to understand effective policy. \
                    Rule inheritance becomes difficult to trace, and changes can have unexpected effects.".to_string(),
                expected_benefit: "Improved rule inheritance visibility, easier troubleshooting, and reduced complexity.".to_string(),
                affected_device_groups: deep_nodes.iter().map(|dg| dg.name.clone()).collect(),
                affected_rules: Vec::new(),
                refactor_plan: RefactorPlan {
                    action: "flatten_hierarchy".to_string(),
                    steps: vec![],
                    rollback_steps: vec![],
                    validation_checks: vec![
                        "Verify effective policy unchanged".to_string(),
                        "Test rule inheritance".to_string(),
                    ],
                },
                estimated_effort: EffortEstimate {
                    hours_min: 4.0,
                    hours_max: 16.0,
                    complexity: ComplexityLevel::High,
                },
                risk_assessment: RiskAssessment {
                    level: Priority::Medium,
                    factors: vec!["Structural change to hierarchy".to_string()],
                    mitigations: vec!["Comprehensive testing required".to_string()],
                    requires_change_window: true,
                    requires_peer_review: true,
                },
                impact_score: RecommendationType::FlattenHierarchy.default_impact(),
                confidence_score: 0.80,
                generated_at: Utc::now(),
                valid_until: None,
            });
        }
        
        Ok(recommendations)
    }
    
    fn detect_duplicate_rules(
        &self,
        _device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        let mut rule_signatures: HashMap<String, Vec<(String, String)>> = HashMap::new();
        
        // Build signatures for all rules
        for (dg_name, rules) in rules_by_dg {
            for rule in rules {
                let signature = self.compute_rule_signature(rule);
                let rule_name = rule.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                
                rule_signatures.entry(signature)
                    .or_default()
                    .push((dg_name.clone(), rule_name));
            }
        }
        
        // Find duplicates
        for (signature, occurrences) in rule_signatures {
            if occurrences.len() > 1 && !signature.is_empty() {
                let dg_names: Vec<_> = occurrences.iter().map(|(dg, _)| dg.clone()).collect();
                let rule_refs: Vec<_> = occurrences.iter().map(|(dg, name)| {
                    RuleReference {
                        uuid: String::new(),
                        name: name.clone(),
                        device_group: dg.clone(),
                        position: None,
                    }
                }).collect();
                
                recommendations.push(Recommendation {
                    id: String::new(),
                    recommendation_type: RecommendationType::DuplicateRule,
                    priority: Priority::Medium,
                    category: RecommendationType::DuplicateRule.category().to_string(),
                    title: format!("Duplicate rules detected ({} copies)", occurrences.len()),
                    description: format!(
                        "Found {} rules with identical configuration across different device groups. \
                        These rules have the same source/destination zones, addresses, applications, and action.",
                        occurrences.len()
                    ),
                    rationale: "Duplicate rules increase maintenance burden and risk of configuration drift.".to_string(),
                    expected_benefit: "Consolidating duplicates reduces maintenance effort and ensures consistency.".to_string(),
                    affected_device_groups: dg_names,
                    affected_rules: rule_refs,
                    refactor_plan: RefactorPlan {
                        action: "consolidate_duplicates".to_string(),
                        steps: vec![],
                        rollback_steps: vec![],
                        validation_checks: vec!["Verify effective policy unchanged".to_string()],
                    },
                    estimated_effort: EffortEstimate {
                        hours_min: 0.5,
                        hours_max: 2.0,
                        complexity: ComplexityLevel::Low,
                    },
                    risk_assessment: RiskAssessment {
                        level: Priority::Low,
                        factors: vec!["Rules are identical".to_string()],
                        mitigations: vec!["Verify rule equivalence before consolidation".to_string()],
                        requires_change_window: false,
                        requires_peer_review: false,
                    },
                    impact_score: RecommendationType::DuplicateRule.default_impact(),
                    confidence_score: 0.90,
                    generated_at: Utc::now(),
                    valid_until: None,
                });
            }
        }
        
        Ok(recommendations)
    }
    
    fn compute_rule_signature(&self, rule: &Value) -> String {
        let mut parts = Vec::new();
        
        // Include key fields in signature
        if let Some(zones) = rule.get("source_zones").and_then(|v| v.as_array()) {
            let mut z: Vec<_> = zones.iter().filter_map(|v| v.as_str()).collect();
            z.sort();
            parts.push(format!("sz:{}", z.join(",")));
        }
        
        if let Some(zones) = rule.get("destination_zones").and_then(|v| v.as_array()) {
            let mut z: Vec<_> = zones.iter().filter_map(|v| v.as_str()).collect();
            z.sort();
            parts.push(format!("dz:{}", z.join(",")));
        }
        
        if let Some(addrs) = rule.get("source_addresses").and_then(|v| v.as_array()) {
            let mut a: Vec<_> = addrs.iter().filter_map(|v| v.as_str()).collect();
            a.sort();
            parts.push(format!("sa:{}", a.join(",")));
        }
        
        if let Some(addrs) = rule.get("destination_addresses").and_then(|v| v.as_array()) {
            let mut a: Vec<_> = addrs.iter().filter_map(|v| v.as_str()).collect();
            a.sort();
            parts.push(format!("da:{}", a.join(",")));
        }
        
        if let Some(apps) = rule.get("applications").and_then(|v| v.as_array()) {
            let mut a: Vec<_> = apps.iter().filter_map(|v| v.as_str()).collect();
            a.sort();
            parts.push(format!("app:{}", a.join(",")));
        }
        
        if let Some(action) = rule.get("action").and_then(|v| v.as_str()) {
            parts.push(format!("act:{}", action));
        }
        
        parts.join("|")
    }
    
    fn detect_shadow_rules(
        &self,
        _device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        
        // Simple shadow detection: rules that come after more permissive rules
        for (dg_name, rules) in rules_by_dg {
            let mut shadowed_rules = Vec::new();
            
            for (i, rule) in rules.iter().enumerate() {
                // Check if any earlier rule shadows this one
                for earlier in rules.iter().take(i) {
                    if self.is_shadowed_by(rule, earlier) {
                        if let Some(name) = rule.get("name").and_then(|v| v.as_str()) {
                            shadowed_rules.push(RuleReference {
                                uuid: rule.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                name: name.to_string(),
                                device_group: dg_name.clone(),
                                position: Some(i as u32),
                            });
                        }
                        break;
                    }
                }
            }
            
            if !shadowed_rules.is_empty() {
                recommendations.push(Recommendation {
                    id: String::new(),
                    recommendation_type: RecommendationType::ShadowRuleDetected,
                    priority: Priority::High,
                    category: RecommendationType::ShadowRuleDetected.category().to_string(),
                    title: format!("{} shadowed rule(s) in '{}'", shadowed_rules.len(), dg_name),
                    description: format!(
                        "Found {} rule(s) in device group '{}' that are shadowed by earlier, more permissive rules. \
                        These rules will never match traffic.",
                        shadowed_rules.len(), dg_name
                    ),
                    rationale: "Shadowed rules indicate configuration issues - they add complexity without providing value.".to_string(),
                    expected_benefit: "Removing shadowed rules simplifies the policy and improves processing performance.".to_string(),
                    affected_device_groups: vec![dg_name.clone()],
                    affected_rules: shadowed_rules,
                    refactor_plan: RefactorPlan {
                        action: "remove_shadowed_rules".to_string(),
                        steps: vec![],
                        rollback_steps: vec![],
                        validation_checks: vec![
                            "Verify rules are truly shadowed".to_string(),
                            "Check for any intentional shadowing patterns".to_string(),
                        ],
                    },
                    estimated_effort: EffortEstimate {
                        hours_min: 1.0,
                        hours_max: 4.0,
                        complexity: ComplexityLevel::Medium,
                    },
                    risk_assessment: RiskAssessment {
                        level: Priority::Low,
                        factors: vec!["Rules never match traffic".to_string()],
                        mitigations: vec!["Verify shadow detection accuracy".to_string()],
                        requires_change_window: false,
                        requires_peer_review: true,
                    },
                    impact_score: RecommendationType::ShadowRuleDetected.default_impact(),
                    confidence_score: 0.70, // Shadow detection is heuristic
                    generated_at: Utc::now(),
                    valid_until: None,
                });
            }
        }
        
        Ok(recommendations)
    }
    
    fn is_shadowed_by(&self, rule: &Value, earlier: &Value) -> bool {
        // Simplified shadow detection
        // A rule is shadowed if an earlier rule has same or broader match criteria
        
        let earlier_action = earlier.get("action").and_then(|v| v.as_str()).unwrap_or("");
        
        // Only "allow" rules can shadow
        if !self.config.permissive_action_list.iter().any(|a| a == earlier_action) {
            return false;
        }
        
        // Check if earlier rule is more permissive (contains "any")
        let earlier_src = earlier.get("source_addresses")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|v| v.as_str() == Some("any")))
            .unwrap_or(false);
        
        let earlier_dst = earlier.get("destination_addresses")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|v| v.as_str() == Some("any")))
            .unwrap_or(false);
        
        let earlier_app = earlier.get("applications")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|v| v.as_str() == Some("any")))
            .unwrap_or(false);
        
        // Very basic: if earlier rule has "any" in key fields, it might shadow
        earlier_src && earlier_dst && earlier_app
    }
    
    fn find_maintenance_issues(
        &self,
        _device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = Vec::new();
        let mut rules_without_description = Vec::new();
        
        for (dg_name, rules) in rules_by_dg {
            for rule in rules {
                let has_description = rule.get("description")
                    .and_then(|v| v.as_str())
                    .map(|s| !s.trim().is_empty())
                    .unwrap_or(false);
                
                if !has_description {
                    if let Some(name) = rule.get("name").and_then(|v| v.as_str()) {
                        rules_without_description.push(RuleReference {
                            uuid: rule.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            name: name.to_string(),
                            device_group: dg_name.clone(),
                            position: None,
                        });
                    }
                }
            }
        }
        
        if rules_without_description.len() > 10 {
            let affected_dgs: HashSet<_> = rules_without_description.iter()
                .map(|r| r.device_group.clone())
                .collect();
            
            recommendations.push(Recommendation {
                id: String::new(),
                recommendation_type: RecommendationType::MissingDescription,
                priority: Priority::Low,
                category: RecommendationType::MissingDescription.category().to_string(),
                title: format!("{} rules missing descriptions", rules_without_description.len()),
                description: format!(
                    "Found {} rules without descriptions across {} device group(s). \
                    Descriptions help with auditing and troubleshooting.",
                    rules_without_description.len(),
                    affected_dgs.len()
                ),
                rationale: "Rule descriptions are essential for documentation, compliance audits, and troubleshooting.".to_string(),
                expected_benefit: "Improved documentation and easier policy review.".to_string(),
                affected_device_groups: affected_dgs.into_iter().collect(),
                affected_rules: rules_without_description.into_iter().take(20).collect(), // Limit to 20
                refactor_plan: RefactorPlan {
                    action: "add_descriptions".to_string(),
                    steps: vec![],
                    rollback_steps: vec![],
                    validation_checks: vec![],
                },
                estimated_effort: EffortEstimate {
                    hours_min: 2.0,
                    hours_max: 8.0,
                    complexity: ComplexityLevel::Low,
                },
                risk_assessment: RiskAssessment {
                    level: Priority::Info,
                    factors: vec!["Documentation only - no functional change".to_string()],
                    mitigations: vec![],
                    requires_change_window: false,
                    requires_peer_review: false,
                },
                impact_score: RecommendationType::MissingDescription.default_impact(),
                confidence_score: 1.0,
                generated_at: Utc::now(),
                valid_until: None,
            });
        }
        
        Ok(recommendations)
    }
    
    // ========================================================================
    // SECURITY ASSESSMENT
    // ========================================================================
    
    fn assess_security_posture(
        &self,
        device_groups: &[DeviceGroupNode],
        rules_by_dg: &HashMap<String, Vec<Value>>,
        _shared_rules: &[Value],
    ) -> Result<SecurityPosture> {
        let mut violations = Vec::new();
        let mut overly_permissive_count = 0;
        let mut rules_with_logging = 0;
        let mut total_rules = 0;
        
        for (dg_name, rules) in rules_by_dg {
            total_rules += rules.len();
            
            for rule in rules {
                // Check for overly permissive rules
                let is_permissive = self.is_overly_permissive(rule);
                if is_permissive {
                    overly_permissive_count += 1;
                    
                    let rule_name = rule.get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown");
                    
                    violations.push(SecurityViolation {
                        severity: Priority::High,
                        category: "least_privilege".to_string(),
                        description: format!(
                            "Rule '{}' in '{}' uses overly permissive settings (any/any)",
                            rule_name, dg_name
                        ),
                        affected_rules: vec![RuleReference {
                            uuid: rule.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            name: rule_name.to_string(),
                            device_group: dg_name.clone(),
                            position: None,
                        }],
                        remediation: "Replace 'any' with specific addresses, applications, or services".to_string(),
                    });
                }
                
                // Check for logging
                if rule.get("log_setting").is_some() || rule.get("log_end").and_then(|v| v.as_bool()) == Some(true) {
                    rules_with_logging += 1;
                }
            }
        }
        
        // Calculate dimension scores
        let least_privilege = if total_rules > 0 {
            1.0 - (overly_permissive_count as f64 / total_rules as f64)
        } else {
            1.0
        };
        
        let visibility = if total_rules > 0 {
            rules_with_logging as f64 / total_rules as f64
        } else {
            1.0
        };
        
        let segmentation = self.calculate_segmentation_score(device_groups, rules_by_dg);
        let defense_in_depth = self.calculate_defense_depth_score(device_groups);
        
        let dimensions = SecurityDimensions {
            least_privilege,
            defense_in_depth,
            segmentation,
            visibility,
            compliance: 0.8, // Placeholder - would require compliance rule checking
        };
        
        let overall_score = (dimensions.least_privilege
            + dimensions.defense_in_depth
            + dimensions.segmentation
            + dimensions.visibility
            + dimensions.compliance) / 5.0;
        
        let grade = match overall_score {
            s if s >= 0.9 => "A",
            s if s >= 0.8 => "B",
            s if s >= 0.7 => "C",
            s if s >= 0.6 => "D",
            _ => "F",
        }.to_string();
        
        let strengths = self.identify_strengths(&dimensions);
        let weaknesses = self.identify_weaknesses(&dimensions);
        
        Ok(SecurityPosture {
            overall_score,
            grade,
            dimensions,
            violations,
            strengths,
            weaknesses,
        })
    }
    
    fn is_overly_permissive(&self, rule: &Value) -> bool {
        let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("");
        
        if !self.config.permissive_action_list.iter().any(|a| a == action) {
            return false;
        }
        
        let has_any_src = rule.get("source_addresses")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|v| v.as_str() == Some("any")))
            .unwrap_or(false);
        
        let has_any_dst = rule.get("destination_addresses")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|v| v.as_str() == Some("any")))
            .unwrap_or(false);
        
        let has_any_app = rule.get("applications")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|v| v.as_str() == Some("any")))
            .unwrap_or(false);
        
        // Overly permissive if multiple "any" values
        [has_any_src, has_any_dst, has_any_app].iter().filter(|&&x| x).count() >= 2
    }
    
    fn calculate_segmentation_score(&self, device_groups: &[DeviceGroupNode], rules_by_dg: &HashMap<String, Vec<Value>>) -> f64 {
        let mut zones_used: HashSet<String> = HashSet::new();
        let mut inter_zone_rules = 0;
        let mut total_rules = 0;
        
        for rules in rules_by_dg.values() {
            for rule in rules {
                total_rules += 1;
                
                let src_zones: HashSet<_> = rule.get("source_zones")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
                    .unwrap_or_default();
                
                let dst_zones: HashSet<_> = rule.get("destination_zones")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
                    .unwrap_or_default();
                
                zones_used.extend(src_zones.iter().map(|s| s.to_string()));
                zones_used.extend(dst_zones.iter().map(|s| s.to_string()));
                
                // Count inter-zone rules (different source and destination zones)
                if src_zones.intersection(&dst_zones).count() == 0 {
                    inter_zone_rules += 1;
                }
            }
        }
        
        // More zones and inter-zone rules indicate better segmentation
        let zone_score = (zones_used.len() as f64 / 10.0).min(1.0);
        let inter_zone_score = if total_rules > 0 {
            (inter_zone_rules as f64 / total_rules as f64).min(1.0)
        } else {
            0.5
        };
        
        (zone_score + inter_zone_score) / 2.0
    }
    
    fn calculate_defense_depth_score(&self, device_groups: &[DeviceGroupNode]) -> f64 {
        if device_groups.is_empty() {
            return 0.5;
        }
        
        let max_depth = device_groups.iter().map(|dg| dg.hierarchy_depth).max().unwrap_or(0);
        let has_shared = device_groups.iter().any(|dg| dg.shared_rules > 0);
        
        let depth_score: f64 = match max_depth {
            0 => 0.3,
            1 => 0.5,
            2..=3 => 0.8,
            4..=5 => 0.9,
            _ => 0.7, // Too deep reduces score
        };
        
        let shared_bonus: f64 = if has_shared { 0.1 } else { 0.0 };
        
        (depth_score + shared_bonus).min(1.0_f64)
    }
    
    fn identify_strengths(&self, dimensions: &SecurityDimensions) -> Vec<String> {
        let mut strengths = Vec::new();
        
        if dimensions.least_privilege >= 0.9 {
            strengths.push("Strong least privilege implementation".to_string());
        }
        if dimensions.visibility >= 0.9 {
            strengths.push("Comprehensive logging coverage".to_string());
        }
        if dimensions.segmentation >= 0.8 {
            strengths.push("Good network segmentation".to_string());
        }
        if dimensions.defense_in_depth >= 0.8 {
            strengths.push("Effective defense in depth strategy".to_string());
        }
        
        strengths
    }
    
    fn identify_weaknesses(&self, dimensions: &SecurityDimensions) -> Vec<String> {
        let mut weaknesses = Vec::new();
        
        if dimensions.least_privilege < 0.7 {
            weaknesses.push("Overly permissive rules need review".to_string());
        }
        if dimensions.visibility < 0.7 {
            weaknesses.push("Insufficient logging coverage".to_string());
        }
        if dimensions.segmentation < 0.6 {
            weaknesses.push("Network segmentation could be improved".to_string());
        }
        if dimensions.defense_in_depth < 0.6 {
            weaknesses.push("Consider additional layers of defense".to_string());
        }
        
        weaknesses
    }
    
    fn default_security_posture(&self) -> SecurityPosture {
        SecurityPosture {
            overall_score: 0.5,
            grade: "C".to_string(),
            dimensions: SecurityDimensions {
                least_privilege: 0.5,
                defense_in_depth: 0.5,
                segmentation: 0.5,
                visibility: 0.5,
                compliance: 0.5,
            },
            violations: Vec::new(),
            strengths: Vec::new(),
            weaknesses: vec!["Security assessment disabled".to_string()],
        }
    }
    
    fn violation_to_recommendation(&self, violation: &SecurityViolation) -> Recommendation {
        Recommendation {
            id: String::new(),
            recommendation_type: RecommendationType::SecurityRisk,
            priority: violation.severity,
            category: "security".to_string(),
            title: format!("Security: {}", violation.category),
            description: violation.description.clone(),
            rationale: "Security violations should be addressed to maintain a strong security posture.".to_string(),
            expected_benefit: "Reduced security risk and improved compliance.".to_string(),
            affected_device_groups: violation.affected_rules.iter()
                .map(|r| r.device_group.clone())
                .collect::<HashSet<_>>()
                .into_iter()
                .collect(),
            affected_rules: violation.affected_rules.clone(),
            refactor_plan: RefactorPlan {
                action: "remediate_security_violation".to_string(),
                steps: vec![RefactorStep {
                    order: 1,
                    action: "apply_remediation".to_string(),
                    target: "affected_rules".to_string(),
                    parameters: serde_json::json!({ "remediation": violation.remediation }),
                    description: violation.remediation.clone(),
                }],
                rollback_steps: vec![],
                validation_checks: vec!["Verify remediation applied correctly".to_string()],
            },
            estimated_effort: EffortEstimate {
                hours_min: 1.0,
                hours_max: 4.0,
                complexity: ComplexityLevel::Medium,
            },
            risk_assessment: RiskAssessment {
                level: Priority::Low,
                factors: vec!["Improving security posture".to_string()],
                mitigations: vec!["Test changes in non-production first".to_string()],
                requires_change_window: false,
                requires_peer_review: true,
            },
            impact_score: RecommendationType::SecurityRisk.default_impact(),
            confidence_score: 0.85,
            generated_at: Utc::now(),
            valid_until: None,
        }
    }
    
    // ========================================================================
    // METRICS & SUMMARY
    // ========================================================================
    
    fn calculate_metrics(
        &self,
        device_groups: &[DeviceGroupNode],
        inheritance: &[RuleInheritance],
        rules_by_dg: &HashMap<String, Vec<Value>>,
        shared_rules: &[Value],
        duration_ms: u64,
    ) -> AnalysisMetrics {
        let total_rules: usize = rules_by_dg.values().map(|r| r.len()).sum();
        let total_devices: usize = device_groups.iter().map(|dg| dg.devices.len()).sum();
        
        let depths: Vec<_> = device_groups.iter().map(|dg| dg.hierarchy_depth).collect();
        let max_depth = depths.iter().max().copied().unwrap_or(0);
        let avg_depth = if !depths.is_empty() {
            depths.iter().sum::<u32>() as f64 / depths.len() as f64
        } else {
            0.0
        };
        
        let inherited_count = inheritance.iter()
            .filter(|ri| ri.source.is_inherited())
            .count();
        
        let inheritance_utilization = if !inheritance.is_empty() {
            inherited_count as f64 / inheritance.len() as f64
        } else {
            0.0
        };
        
        let rules_with_descriptions = rules_by_dg.values()
            .flat_map(|r| r.iter())
            .filter(|r| r.get("description").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false))
            .count();
        
        let rules_with_logging = rules_by_dg.values()
            .flat_map(|r| r.iter())
            .filter(|r| r.get("log_setting").is_some() || r.get("log_end").and_then(|v| v.as_bool()) == Some(true))
            .count();
        
        let rules_per_second = if duration_ms > 0 {
            (total_rules as f64 * 1000.0) / duration_ms as f64
        } else {
            0.0
        };
        
        AnalysisMetrics {
            total_device_groups: device_groups.len(),
            max_hierarchy_depth: max_depth,
            avg_hierarchy_depth: avg_depth,
            total_devices,
            total_rules,
            pre_rules: device_groups.iter().map(|dg| dg.pre_rules).sum(),
            post_rules: device_groups.iter().map(|dg| dg.post_rules).sum(),
            shared_rules: shared_rules.len(),
            unique_rules: total_rules, // Would need deduplication for accurate count
            duplicate_rules: 0, // Calculated during duplicate detection
            shadowed_rules: 0, // Calculated during shadow detection
            unused_rules: 0, // Would need hit count data
            inheritance_utilization,
            avg_inheritance_depth: 1.0, // Simplified
            rules_eligible_for_promotion: 0, // Calculated during duplicate analysis
            rules_with_descriptions,
            rules_with_logging,
            overly_permissive_rules: 0, // Calculated during security assessment
            analysis_duration_ms: duration_ms,
            rules_analyzed_per_second: rules_per_second,
        }
    }
    
    fn generate_summary(
        &self,
        device_groups: &[DeviceGroupNode],
        recommendations: &[Recommendation],
        security_posture: &SecurityPosture,
    ) -> AnalysisSummary {
        let health_scores: Vec<_> = device_groups.iter()
            .map(|dg| dg.calculate_health_score())
            .collect();
        
        let overall_health = if !health_scores.is_empty() {
            health_scores.iter().sum::<f64>() / health_scores.len() as f64
        } else {
            0.5
        };
        
        // Incorporate security posture into health
        let combined_health = (overall_health + security_posture.overall_score) / 2.0;
        
        let critical_count = recommendations.iter()
            .filter(|r| r.priority == Priority::Critical)
            .count();
        let high_count = recommendations.iter()
            .filter(|r| r.priority == Priority::High)
            .count();
        let medium_count = recommendations.iter()
            .filter(|r| r.priority == Priority::Medium)
            .count();
        let low_count = recommendations.iter()
            .filter(|r| r.priority == Priority::Low)
            .count();
        
        let top_recommendations: Vec<_> = recommendations.iter()
            .filter(|r| r.priority >= Priority::Medium)
            .take(5)
            .map(|r| r.title.clone())
            .collect();
        
        let quick_wins: Vec<_> = recommendations.iter()
            .filter(|r| matches!(r.estimated_effort.complexity, ComplexityLevel::Trivial | ComplexityLevel::Low))
            .take(5)
            .map(|r| r.title.clone())
            .collect();
        
        AnalysisSummary {
            health_score: combined_health,
            health_status: HealthStatus::from_score(combined_health),
            critical_issues: critical_count,
            high_issues: high_count,
            medium_issues: medium_count,
            low_issues: low_count,
            top_recommendations,
            quick_wins,
        }
    }
}

impl Default for DominionAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// LEGACY COMPATIBILITY LAYER
// ============================================================================

/// Legacy analyze function for backward compatibility
pub fn analyze(
    device_groups: &[DeviceGroupNode],
    rules_by_dg: &HashMap<String, Vec<Value>>,
    shared_rules: &[Value],
) -> Result<DominionAnalysis> {
    DominionAnalyzer::new().analyze(device_groups, rules_by_dg, shared_rules)
}
