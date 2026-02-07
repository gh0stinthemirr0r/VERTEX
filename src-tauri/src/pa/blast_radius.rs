// Blast Radius Analysis - Enterprise-Grade Zone Compromise Impact Analysis
// Performs advanced graph traversal, MITRE ATT&CK mapping, compliance assessment,
// asset criticality scoring, and comprehensive attack path analysis

use std::collections::{HashMap, HashSet, VecDeque};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use anyhow::Result;
use chrono::{DateTime, Utc};

// ============================================================================
// Core Data Structures
// ============================================================================

/// Risk severity levels for consistent categorization
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl RiskSeverity {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 90.0 => RiskSeverity::Critical,
            s if s >= 70.0 => RiskSeverity::High,
            s if s >= 40.0 => RiskSeverity::Medium,
            s if s >= 20.0 => RiskSeverity::Low,
            _ => RiskSeverity::Info,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            RiskSeverity::Critical => "critical",
            RiskSeverity::High => "high",
            RiskSeverity::Medium => "medium",
            RiskSeverity::Low => "low",
            RiskSeverity::Info => "info",
        }
    }
}

/// Asset criticality classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetCriticality {
    MissionCritical,
    BusinessCritical,
    Important,
    Standard,
    Unknown,
}

impl AssetCriticality {
    pub fn multiplier(&self) -> f64 {
        match self {
            AssetCriticality::MissionCritical => 2.5,
            AssetCriticality::BusinessCritical => 2.0,
            AssetCriticality::Important => 1.5,
            AssetCriticality::Standard => 1.0,
            AssetCriticality::Unknown => 1.2,
        }
    }
}

/// MITRE ATT&CK technique reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MitreAttackTechnique {
    pub id: String,
    pub name: String,
    pub tactic: String,
    pub description: String,
    pub mitigation_ids: Vec<String>,
}

/// Compliance framework finding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceFinding {
    pub framework: String,
    pub control_id: String,
    pub control_name: String,
    pub status: ComplianceStatus,
    pub gap_description: Option<String>,
    pub remediation_priority: RiskSeverity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComplianceStatus {
    Compliant,
    PartiallyCompliant,
    NonCompliant,
    NotApplicable,
}

/// Zone connectivity edge with enhanced metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneEdge {
    pub id: String,
    pub from_zone: String,
    pub to_zone: String,
    pub rule_name: String,
    pub rule_uuid: Option<String>,
    pub rule_position: usize,
    pub services: Vec<String>,
    pub applications: Vec<String>,
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    pub action: String,
    pub has_security_profile: bool,
    pub security_profiles: SecurityProfiles,
    pub logging_enabled: bool,
    pub schedule: Option<String>,
    pub disabled: bool,
    pub risk_score: f64,
    pub risk_factors: Vec<RiskFactor>,
    pub mitre_techniques: Vec<String>,
}

/// Security profile configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityProfiles {
    pub antivirus: Option<String>,
    pub anti_spyware: Option<String>,
    pub vulnerability: Option<String>,
    pub url_filtering: Option<String>,
    pub file_blocking: Option<String>,
    pub wildfire: Option<String>,
    pub data_filtering: Option<String>,
}

/// Individual risk factor for transparency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub category: String,
    pub description: String,
    pub points: f64,
    pub severity: RiskSeverity,
}

/// Attack path with comprehensive analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttackPath {
    pub id: String,
    pub path: Vec<String>,
    pub path_length: usize,
    pub rules: Vec<String>,
    pub rule_details: Vec<AttackPathRule>,
    pub total_risk: f64,
    pub risk_severity: RiskSeverity,
    pub critical_services: Vec<String>,
    pub exposed_protocols: Vec<String>,
    pub mitre_techniques: Vec<MitreAttackTechnique>,
    pub lateral_movement_potential: LateralMovementAssessment,
    pub time_to_compromise_estimate: TimeEstimate,
    pub choke_points: Vec<ChokePoint>,
}

/// Rule details within an attack path
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttackPathRule {
    pub rule_name: String,
    pub from_zone: String,
    pub to_zone: String,
    pub services: Vec<String>,
    pub applications: Vec<String>,
    pub risk_contribution: f64,
    pub has_security_profile: bool,
}

/// Lateral movement assessment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LateralMovementAssessment {
    pub potential: LateralMovementPotential,
    pub techniques: Vec<String>,
    pub enabling_services: Vec<String>,
    pub risk_factors: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LateralMovementPotential {
    Critical,
    High,
    Medium,
    Low,
    Minimal,
}

/// Time estimate for compromise scenarios
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeEstimate {
    pub minimum_minutes: u32,
    pub expected_minutes: u32,
    pub maximum_minutes: u32,
    pub confidence: f64,
    pub factors: Vec<String>,
}

/// Network choke point identification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChokePoint {
    pub zone: String,
    pub rule_name: String,
    pub impact_if_blocked: f64,
    pub paths_affected: usize,
    pub recommendation: String,
}

/// Reachable zone with comprehensive analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReachableZone {
    pub zone: String,
    pub risk_score: f64,
    pub risk_severity: RiskSeverity,
    pub path_count: usize,
    pub shortest_path_length: usize,
    pub critical_rules: Vec<String>,
    pub exposed_services: Vec<String>,
    pub asset_criticality: AssetCriticality,
    pub data_classification: Option<String>,
    pub compliance_scope: Vec<String>,
    pub first_hop_rules: Vec<String>,
    pub attack_surface_score: f64,
}

/// Graph visualization data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub clusters: Vec<GraphCluster>,
    pub layout_hints: LayoutHints,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub zone: String,
    pub risk_score: f64,
    pub risk_severity: RiskSeverity,
    pub node_type: NodeType,
    pub size: f64,
    pub color: String,
    pub metadata: NodeMetadata,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Origin,
    PolicyReachable,
    RoutingReachable,
    Isolated,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeMetadata {
    pub path_count: usize,
    pub critical_services_count: usize,
    pub asset_criticality: AssetCriticality,
    pub compliance_frameworks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: String,
    pub from: String,
    pub to: String,
    pub label: String,
    pub rules: Vec<String>,
    pub edge_type: EdgeType,
    pub risk_score: f64,
    pub width: f64,
    pub color: String,
    pub animated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeType {
    Policy,
    Routing,
    Implicit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphCluster {
    pub id: String,
    pub label: String,
    pub nodes: Vec<String>,
    pub risk_level: RiskSeverity,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LayoutHints {
    pub suggested_layout: String,
    pub hierarchical_root: Option<String>,
    pub cluster_by: Option<String>,
}

/// Hardening recommendation with prioritization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardeningRecommendation {
    pub id: String,
    pub priority: u8,
    pub severity: RiskSeverity,
    pub category: RecommendationCategory,
    pub title: String,
    pub description: String,
    pub affected_rules: Vec<String>,
    pub affected_zones: Vec<String>,
    pub risk_reduction: f64,
    pub effort_estimate: EffortEstimate,
    pub implementation_steps: Vec<String>,
    pub references: Vec<String>,
    pub compliance_impact: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationCategory {
    ZoneIsolation,
    SecurityProfile,
    ServiceRestriction,
    AccessControl,
    Logging,
    Compliance,
    Architecture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EffortEstimate {
    Minimal,
    Low,
    Medium,
    High,
    Significant,
}

/// Analysis statistics and metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetrics {
    pub total_rules_analyzed: usize,
    pub allow_rules_count: usize,
    pub deny_rules_count: usize,
    pub disabled_rules_count: usize,
    pub rules_without_profiles: usize,
    pub rules_with_any_service: usize,
    pub rules_with_any_app: usize,
    pub unique_zones_count: usize,
    pub edge_count: usize,
    pub analysis_duration_ms: u64,
}

/// Complete blast radius analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlastRadiusResult {
    pub simulation_id: String,
    pub origin_zone: String,
    pub origin_ip_set: Option<String>,
    pub origin_app_set: Option<String>,
    pub analysis_timestamp: DateTime<Utc>,
    
    // Risk assessment
    pub total_risk_score: f64,
    pub risk_severity: RiskSeverity,
    pub risk_breakdown: RiskBreakdown,
    
    // Reachability analysis
    pub reachable_zones: Vec<ReachableZone>,
    pub routing_reachable_zones: Vec<ReachableZone>,
    pub unreachable_zones: Vec<String>,
    pub total_reachable_count: usize,
    
    // Attack path analysis
    pub attack_paths: Vec<AttackPath>,
    pub critical_paths: Vec<AttackPath>,
    pub choke_points: Vec<ChokePoint>,
    
    // Compliance and frameworks
    pub compliance_findings: Vec<ComplianceFinding>,
    pub mitre_coverage: MitreCoverage,
    
    // Recommendations
    pub recommendations: Vec<HardeningRecommendation>,
    pub quick_wins: Vec<HardeningRecommendation>,
    
    // Visualization
    pub graph_data: GraphData,
    
    // Metrics
    pub metrics: AnalysisMetrics,
    
    // Executive summary
    pub executive_summary: ExecutiveSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskBreakdown {
    pub policy_risk: f64,
    pub routing_risk: f64,
    pub service_exposure_risk: f64,
    pub lateral_movement_risk: f64,
    pub compliance_risk: f64,
    pub weighted_total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MitreCoverage {
    pub techniques_identified: Vec<MitreAttackTechnique>,
    pub tactics_involved: Vec<String>,
    pub coverage_percentage: f64,
    pub high_risk_techniques: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutiveSummary {
    pub headline: String,
    pub risk_statement: String,
    pub key_findings: Vec<String>,
    pub immediate_actions: Vec<String>,
    pub business_impact: String,
}

// ============================================================================
// Configuration
// ============================================================================

/// Analysis configuration for customization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub max_path_depth: usize,
    pub max_paths_per_zone: usize,
    pub include_routing_analysis: bool,
    pub include_compliance_check: bool,
    pub compliance_frameworks: Vec<String>,
    pub asset_criticality_map: HashMap<String, AssetCriticality>,
    pub custom_risk_weights: RiskWeights,
    pub zone_data_classification: HashMap<String, String>,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            max_path_depth: 10,
            max_paths_per_zone: 100,
            include_routing_analysis: true,
            include_compliance_check: true,
            compliance_frameworks: vec![
                "PCI-DSS".to_string(),
                "NIST-CSF".to_string(),
                "CIS".to_string(),
            ],
            asset_criticality_map: HashMap::new(),
            custom_risk_weights: RiskWeights::default(),
            zone_data_classification: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskWeights {
    pub critical_service: f64,
    pub high_risk_app: f64,
    pub missing_security_profile: f64,
    pub any_service: f64,
    pub any_application: f64,
    pub no_logging: f64,
    pub lateral_movement_service: f64,
    pub data_exfiltration_risk: f64,
}

impl Default for RiskWeights {
    fn default() -> Self {
        Self {
            critical_service: 30.0,
            high_risk_app: 20.0,
            missing_security_profile: 25.0,
            any_service: 15.0,
            any_application: 15.0,
            no_logging: 10.0,
            lateral_movement_service: 25.0,
            data_exfiltration_risk: 20.0,
        }
    }
}

// ============================================================================
// Main Analyzer
// ============================================================================

pub struct BlastRadiusAnalyzer {
    config: AnalysisConfig,
    mitre_db: MitreAttackDatabase,
}

impl BlastRadiusAnalyzer {
    pub fn new() -> Self {
        Self::with_config(AnalysisConfig::default())
    }

    pub fn with_config(config: AnalysisConfig) -> Self {
        Self {
            config,
            mitre_db: MitreAttackDatabase::new(),
        }
    }

    /// Primary analysis entry point
    pub fn analyze(
        rules: &[Value],
        origin_zone: &str,
        origin_ip_set: Option<&str>,
        origin_app_set: Option<&str>,
        routing_table: Option<&[Value]>,
        zone_to_interface_map: Option<&HashMap<String, Vec<String>>>,
    ) -> Result<BlastRadiusResult> {
        let analyzer = Self::new();
        analyzer.perform_analysis(
            rules,
            origin_zone,
            origin_ip_set,
            origin_app_set,
            routing_table,
            zone_to_interface_map,
        )
    }

    /// Perform comprehensive blast radius analysis
    pub fn perform_analysis(
        &self,
        rules: &[Value],
        origin_zone: &str,
        origin_ip_set: Option<&str>,
        origin_app_set: Option<&str>,
        routing_table: Option<&[Value]>,
        zone_to_interface_map: Option<&HashMap<String, Vec<String>>>,
    ) -> Result<BlastRadiusResult> {
        let start_time = std::time::Instant::now();
        let simulation_id = uuid::Uuid::new_v4().to_string();

        tracing::info!(
            "[blast_radius] Starting enterprise analysis for origin zone: {} (simulation: {})",
            origin_zone,
            simulation_id
        );

        // Phase 1: Build zone connectivity graph
        let (edges, metrics) = self.build_zone_graph(rules)?;
        tracing::info!("[blast_radius] Built graph with {} edges from {} rules", edges.len(), rules.len());

        // Phase 2: Find policy-reachable zones via BFS
        let (reachable_zones, zone_paths) = self.find_reachable_zones(&edges, origin_zone)?;
        tracing::info!("[blast_radius] Found {} policy-reachable zones", reachable_zones.len());

        // Phase 3: Routing-based reachability (optional)
        let routing_reachable = if self.config.include_routing_analysis {
            if let (Some(routes), Some(zone_map)) = (routing_table, zone_to_interface_map) {
                self.find_routing_reachable_zones(routes, zone_map, origin_zone)?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        tracing::info!("[blast_radius] Found {} routing-reachable zones", routing_reachable.len());

        // Phase 4: Build and analyze attack paths
        let attack_paths = self.build_attack_paths(&edges, origin_zone, &reachable_zones, &zone_paths)?;
        let critical_paths: Vec<_> = attack_paths
            .iter()
            .filter(|p| p.risk_severity == RiskSeverity::Critical || p.risk_severity == RiskSeverity::High)
            .cloned()
            .collect();
        tracing::info!("[blast_radius] Built {} attack paths ({} critical)", attack_paths.len(), critical_paths.len());

        // Phase 5: Identify choke points
        let choke_points = self.identify_choke_points(&edges, &attack_paths, origin_zone)?;

        // Phase 6: Compliance assessment
        let compliance_findings = if self.config.include_compliance_check {
            self.assess_compliance(&edges, &reachable_zones, &attack_paths)?
        } else {
            Vec::new()
        };

        // Phase 7: MITRE ATT&CK mapping
        let mitre_coverage = self.map_mitre_techniques(&edges, &attack_paths)?;

        // Phase 8: Calculate risk breakdown
        let risk_breakdown = self.calculate_risk_breakdown(&reachable_zones, &routing_reachable, &attack_paths, &compliance_findings);
        let total_risk_score = risk_breakdown.weighted_total;
        let risk_severity = RiskSeverity::from_score(total_risk_score);

        // Phase 9: Generate recommendations
        let all_recommendations = self.generate_recommendations(&edges, &reachable_zones, &attack_paths, &choke_points, &compliance_findings)?;
        let quick_wins: Vec<_> = all_recommendations
            .iter()
            .filter(|r| r.effort_estimate == EffortEstimate::Minimal || r.effort_estimate == EffortEstimate::Low)
            .take(5)
            .cloned()
            .collect();

        // Phase 10: Build visualization graph
        let graph_data = self.build_graph_data(origin_zone, &reachable_zones, &routing_reachable, &edges)?;

        // Phase 11: Identify unreachable zones
        let all_zones: HashSet<_> = edges.iter()
            .flat_map(|e| vec![e.from_zone.clone(), e.to_zone.clone()])
            .collect();
        let reachable_set: HashSet<_> = reachable_zones.iter().map(|z| z.zone.clone()).collect();
        let unreachable_zones: Vec<_> = all_zones
            .into_iter()
            .filter(|z| !reachable_set.contains(z) && z != origin_zone)
            .collect();

        // Phase 12: Generate executive summary
        let executive_summary = self.generate_executive_summary(
            origin_zone,
            &reachable_zones,
            &critical_paths,
            total_risk_score,
            &all_recommendations,
        );

        let analysis_duration_ms = start_time.elapsed().as_millis() as u64;

        let final_metrics = AnalysisMetrics {
            analysis_duration_ms,
            ..metrics
        };

        tracing::info!(
            "[blast_radius] Analysis complete in {}ms: {} reachable zones, {} attack paths, risk score: {:.2}",
            analysis_duration_ms,
            reachable_zones.len(),
            attack_paths.len(),
            total_risk_score
        );

        Ok(BlastRadiusResult {
            simulation_id,
            origin_zone: origin_zone.to_string(),
            origin_ip_set: origin_ip_set.map(String::from),
            origin_app_set: origin_app_set.map(String::from),
            analysis_timestamp: Utc::now(),
            total_risk_score,
            risk_severity,
            risk_breakdown,
            reachable_zones,
            routing_reachable_zones: routing_reachable,
            unreachable_zones,
            total_reachable_count: reachable_set.len(),
            attack_paths,
            critical_paths,
            choke_points,
            compliance_findings,
            mitre_coverage,
            recommendations: all_recommendations,
            quick_wins,
            graph_data,
            metrics: final_metrics,
            executive_summary,
        })
    }

    // ========================================================================
    // Graph Building
    // ========================================================================

    fn build_zone_graph(&self, rules: &[Value]) -> Result<(Vec<ZoneEdge>, AnalysisMetrics)> {
        let mut edges = Vec::new();
        let mut allow_count = 0;
        let mut deny_count = 0;
        let mut disabled_count = 0;
        let mut no_profile_count = 0;
        let mut any_service_count = 0;
        let mut any_app_count = 0;
        let mut zones = HashSet::new();

        for (idx, rule) in rules.iter().enumerate() {
            // Track disabled rules
            let is_disabled = rule.get("disabled")
                .and_then(|v| v.as_str())
                .map(|s| s.eq_ignore_ascii_case("yes"))
                .unwrap_or(false);

            if is_disabled {
                disabled_count += 1;
                continue;
            }

            let action = rule.get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("deny")
                .to_lowercase();

            if action == "deny" || action == "drop" || action == "reset-client" || action == "reset-server" || action == "reset-both" {
                deny_count += 1;
                continue;
            }

            allow_count += 1;

            let from_zones = Self::extract_string_array(rule, "source_zones");
            let to_zones = Self::extract_string_array(rule, "destination_zones");
            let services = Self::extract_string_array(rule, "services");
            let applications = Self::extract_string_array(rule, "applications");
            let source_addresses = Self::extract_string_array(rule, "source_addresses");
            let destination_addresses = Self::extract_string_array(rule, "destination_addresses");

            // Track zones
            zones.extend(from_zones.iter().cloned());
            zones.extend(to_zones.iter().cloned());

            // Track any rules
            if services.iter().any(|s| s.eq_ignore_ascii_case("any")) {
                any_service_count += 1;
            }
            if applications.iter().any(|a| a.eq_ignore_ascii_case("any")) {
                any_app_count += 1;
            }

            // Extract security profiles
            let (has_security_profile, security_profiles) = Self::extract_security_profiles(rule);
            if !has_security_profile {
                no_profile_count += 1;
            }

            // Check logging
            let logging_enabled = rule.get("log_end")
                .and_then(|v| v.as_str())
                .map(|s| s.eq_ignore_ascii_case("yes"))
                .unwrap_or(false)
                || rule.get("log_start")
                    .and_then(|v| v.as_str())
                    .map(|s| s.eq_ignore_ascii_case("yes"))
                    .unwrap_or(false);

            // Calculate risk
            let (risk_score, risk_factors) = self.calculate_edge_risk(
                &services,
                &applications,
                has_security_profile,
                logging_enabled,
            );

            // Map to MITRE techniques
            let mitre_techniques = self.mitre_db.map_services_to_techniques(&services, &applications);

            let rule_name = rule.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            let rule_uuid = rule.get("uuid")
                .and_then(|v| v.as_str())
                .map(String::from);

            let schedule = rule.get("schedule")
                .and_then(|v| v.as_str())
                .map(String::from);

            // Create edges for each zone pair
            for from_zone in &from_zones {
                for to_zone in &to_zones {
                    edges.push(ZoneEdge {
                        id: format!("{}-{}-{}", from_zone, to_zone, idx),
                        from_zone: from_zone.clone(),
                        to_zone: to_zone.clone(),
                        rule_name: rule_name.clone(),
                        rule_uuid: rule_uuid.clone(),
                        rule_position: idx,
                        services: services.clone(),
                        applications: applications.clone(),
                        source_addresses: source_addresses.clone(),
                        destination_addresses: destination_addresses.clone(),
                        action: action.clone(),
                        has_security_profile,
                        security_profiles: security_profiles.clone(),
                        logging_enabled,
                        schedule: schedule.clone(),
                        disabled: false,
                        risk_score,
                        risk_factors: risk_factors.clone(),
                        mitre_techniques: mitre_techniques.clone(),
                    });
                }
            }
        }

        let metrics = AnalysisMetrics {
            total_rules_analyzed: rules.len(),
            allow_rules_count: allow_count,
            deny_rules_count: deny_count,
            disabled_rules_count: disabled_count,
            rules_without_profiles: no_profile_count,
            rules_with_any_service: any_service_count,
            rules_with_any_app: any_app_count,
            unique_zones_count: zones.len(),
            edge_count: edges.len(),
            analysis_duration_ms: 0, // Will be updated later
        };

        Ok((edges, metrics))
    }

    fn extract_security_profiles(rule: &Value) -> (bool, SecurityProfiles) {
        let mut profiles = SecurityProfiles::default();
        let mut has_any = false;

        if let Some(profile_setting) = rule.get("profile_setting").and_then(|v| v.as_object()) {
            // Check for profile group
            if let Some(groups) = profile_setting.get("group").and_then(|v| v.as_array()) {
                if !groups.is_empty() {
                    has_any = true;
                }
            }

            // Check individual profiles
            if let Some(profiles_obj) = profile_setting.get("profiles").and_then(|v| v.as_object()) {
                if let Some(av) = profiles_obj.get("virus").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.antivirus = av.as_str().map(String::from);
                    has_any = true;
                }
                if let Some(as_) = profiles_obj.get("spyware").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.anti_spyware = as_.as_str().map(String::from);
                    has_any = true;
                }
                if let Some(vuln) = profiles_obj.get("vulnerability").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.vulnerability = vuln.as_str().map(String::from);
                    has_any = true;
                }
                if let Some(url) = profiles_obj.get("url-filtering").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.url_filtering = url.as_str().map(String::from);
                    has_any = true;
                }
                if let Some(fb) = profiles_obj.get("file-blocking").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.file_blocking = fb.as_str().map(String::from);
                    has_any = true;
                }
                if let Some(wf) = profiles_obj.get("wildfire-analysis").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.wildfire = wf.as_str().map(String::from);
                    has_any = true;
                }
                if let Some(df) = profiles_obj.get("data-filtering").and_then(|v| v.as_array()).and_then(|a| a.first()) {
                    profiles.data_filtering = df.as_str().map(String::from);
                    has_any = true;
                }
            }
        }

        (has_any, profiles)
    }

    // ========================================================================
    // Reachability Analysis
    // ========================================================================

    fn find_reachable_zones(
        &self,
        edges: &[ZoneEdge],
        origin_zone: &str,
    ) -> Result<(Vec<ReachableZone>, HashMap<String, Vec<Vec<String>>>)> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut zone_data: HashMap<String, ReachableZoneBuilder> = HashMap::new();
        let mut zone_paths: HashMap<String, Vec<Vec<String>>> = HashMap::new();

        // Initialize BFS
        queue.push_back((origin_zone.to_string(), 0.0, vec![origin_zone.to_string()], 0usize));
        visited.insert(origin_zone.to_string());

        while let Some((current_zone, path_risk, path, depth)) = queue.pop_front() {
            if depth >= self.config.max_path_depth {
                continue;
            }

            for edge in edges.iter().filter(|e| e.from_zone == current_zone) {
                let to_zone = &edge.to_zone;
                let new_path_risk = path_risk + edge.risk_score;
                let mut new_path = path.clone();
                new_path.push(to_zone.clone());

                // Store path
                zone_paths.entry(to_zone.clone())
                    .or_insert_with(Vec::new)
                    .push(new_path.clone());

                if !visited.contains(to_zone) {
                    visited.insert(to_zone.clone());
                    queue.push_back((to_zone.clone(), new_path_risk, new_path.clone(), depth + 1));

                    // Initialize zone data
                    let builder = zone_data.entry(to_zone.clone()).or_insert_with(|| {
                        ReachableZoneBuilder::new(to_zone.clone())
                    });
                    builder.update(edge, new_path_risk, new_path.len());
                } else {
                    // Update existing zone data if this path is riskier or shorter
                    if let Some(builder) = zone_data.get_mut(to_zone) {
                        builder.update(edge, new_path_risk, new_path.len());
                    }
                }
            }
        }

        // Build final reachable zones
        let mut reachable: Vec<ReachableZone> = zone_data
            .into_iter()
            .map(|(zone, builder)| {
                let asset_criticality = self.config.asset_criticality_map
                    .get(&zone)
                    .copied()
                    .unwrap_or(AssetCriticality::Unknown);
                
                let data_classification = self.config.zone_data_classification
                    .get(&zone)
                    .cloned();

                builder.build(asset_criticality, data_classification)
            })
            .collect();

        // Sort by risk score (highest first)
        reachable.sort_by(|a, b| b.risk_score.partial_cmp(&a.risk_score).unwrap_or(std::cmp::Ordering::Equal));

        Ok((reachable, zone_paths))
    }

    fn find_routing_reachable_zones(
        &self,
        routes: &[Value],
        zone_to_interface_map: &HashMap<String, Vec<String>>,
        origin_zone: &str,
    ) -> Result<Vec<ReachableZone>> {
        let mut reachable = Vec::new();
        let mut visited = HashSet::new();

        let origin_interfaces = zone_to_interface_map.get(origin_zone)
            .cloned()
            .unwrap_or_default();

        if origin_interfaces.is_empty() {
            tracing::warn!("[blast_radius] No interfaces found for origin zone: {}", origin_zone);
            return Ok(reachable);
        }

        // Build routing graph
        let mut routing_graph: HashMap<String, Vec<String>> = HashMap::new();
        for route in routes {
            if let (Some(interface), Some(dest)) = (
                route.get("interface").and_then(|v| v.as_str()),
                route.get("destination").and_then(|v| v.as_str()),
            ) {
                routing_graph
                    .entry(interface.to_string())
                    .or_default()
                    .push(dest.to_string());
            }
        }

        // Find reachable zones via routing
        for origin_iface in &origin_interfaces {
            if let Some(destinations) = routing_graph.get(origin_iface) {
                for _dest in destinations {
                    for (zone, interfaces) in zone_to_interface_map {
                        if zone != origin_zone && !visited.contains(zone) {
                            for iface in interfaces {
                                if routing_graph.contains_key(iface) {
                                    visited.insert(zone.clone());

                                    let asset_criticality = self.config.asset_criticality_map
                                        .get(zone)
                                        .copied()
                                        .unwrap_or(AssetCriticality::Unknown);

                                    reachable.push(ReachableZone {
                                        zone: zone.clone(),
                                        risk_score: 25.0 * asset_criticality.multiplier(),
                                        risk_severity: RiskSeverity::Low,
                                        path_count: 1,
                                        shortest_path_length: 1,
                                        critical_rules: Vec::new(),
                                        exposed_services: Vec::new(),
                                        asset_criticality,
                                        data_classification: None,
                                        compliance_scope: Vec::new(),
                                        first_hop_rules: Vec::new(),
                                        attack_surface_score: 25.0,
                                    });
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(reachable)
    }

    // ========================================================================
    // Attack Path Analysis
    // ========================================================================

    fn build_attack_paths(
        &self,
        edges: &[ZoneEdge],
        origin_zone: &str,
        reachable_zones: &[ReachableZone],
        zone_paths: &HashMap<String, Vec<Vec<String>>>,
    ) -> Result<Vec<AttackPath>> {
        let mut paths = Vec::new();

        for zone in reachable_zones {
            if let Some(all_paths) = zone_paths.get(&zone.zone) {
                // Take top paths by risk
                let paths_to_analyze: Vec<_> = all_paths.iter()
                    .take(self.config.max_paths_per_zone)
                    .collect();

                for path in paths_to_analyze {
                    if path.len() < 2 {
                        continue;
                    }

                    let (rules, rule_details, total_risk, critical_services, exposed_protocols, mitre_techniques) =
                        self.analyze_path(edges, path);

                    let lateral_movement = self.assess_lateral_movement(&critical_services, &exposed_protocols);
                    let time_estimate = self.estimate_time_to_compromise(&rule_details, &critical_services);
                    let choke_points = self.find_path_choke_points(edges, path);

                    let risk_severity = RiskSeverity::from_score(total_risk);

                    paths.push(AttackPath {
                        id: uuid::Uuid::new_v4().to_string(),
                        path: path.clone(),
                        path_length: path.len(),
                        rules,
                        rule_details,
                        total_risk,
                        risk_severity,
                        critical_services,
                        exposed_protocols,
                        mitre_techniques,
                        lateral_movement_potential: lateral_movement,
                        time_to_compromise_estimate: time_estimate,
                        choke_points,
                    });
                }
            }
        }

        // Sort by risk
        paths.sort_by(|a, b| b.total_risk.partial_cmp(&a.total_risk).unwrap_or(std::cmp::Ordering::Equal));

        Ok(paths)
    }

    fn analyze_path(
        &self,
        edges: &[ZoneEdge],
        path: &[String],
    ) -> (Vec<String>, Vec<AttackPathRule>, f64, Vec<String>, Vec<String>, Vec<MitreAttackTechnique>) {
        let mut rules = Vec::new();
        let mut rule_details = Vec::new();
        let mut total_risk = 0.0;
        let mut critical_services = HashSet::new();
        let mut exposed_protocols = HashSet::new();
        let mut mitre_techniques = Vec::new();

        for i in 0..path.len().saturating_sub(1) {
            let from = &path[i];
            let to = &path[i + 1];

            // Only the first matching edge contributes (the loop below used to
            // end in an unconditional `break`, which clippy correctly flagged as
            // a loop that never loops). `find` states that intent directly.
            if let Some(edge) = edges.iter().find(|e| e.from_zone == *from && e.to_zone == *to) {
                rules.push(edge.rule_name.clone());
                total_risk += edge.risk_score;

                rule_details.push(AttackPathRule {
                    rule_name: edge.rule_name.clone(),
                    from_zone: edge.from_zone.clone(),
                    to_zone: edge.to_zone.clone(),
                    services: edge.services.clone(),
                    applications: edge.applications.clone(),
                    risk_contribution: edge.risk_score,
                    has_security_profile: edge.has_security_profile,
                });

                // Collect critical services
                for service in &edge.services {
                    if Self::is_critical_service(service) {
                        critical_services.insert(service.clone());
                    }
                    exposed_protocols.insert(service.clone());
                }

                // Collect MITRE techniques
                for tech_id in &edge.mitre_techniques {
                    if let Some(tech) = self.mitre_db.get_technique(tech_id) {
                        mitre_techniques.push(tech);
                    }
                }
            }
        }

        (
            rules,
            rule_details,
            total_risk,
            critical_services.into_iter().collect(),
            exposed_protocols.into_iter().collect(),
            mitre_techniques,
        )
    }

    fn assess_lateral_movement(
        &self,
        critical_services: &[String],
        protocols: &[String],
    ) -> LateralMovementAssessment {
        let mut techniques = Vec::new();
        let mut enabling_services = Vec::new();
        let mut risk_factors = Vec::new();

        let lateral_services = ["rdp", "ssh", "smb", "winrm", "wmi", "psexec", "dcom"];
        
        for service in protocols {
            let s_lower = service.to_lowercase();
            for ls in &lateral_services {
                if s_lower.contains(ls) {
                    enabling_services.push(service.clone());
                    techniques.push(format!("Lateral Movement via {}", ls.to_uppercase()));
                }
            }
        }

        if critical_services.iter().any(|s| s.to_lowercase().contains("rdp")) {
            risk_factors.push("RDP enables remote desktop access".to_string());
            techniques.push("T1021.001 - Remote Desktop Protocol".to_string());
        }

        if critical_services.iter().any(|s| s.to_lowercase().contains("ssh")) {
            risk_factors.push("SSH enables remote shell access".to_string());
            techniques.push("T1021.004 - SSH".to_string());
        }

        if critical_services.iter().any(|s| s.to_lowercase().contains("smb") || s.contains("445")) {
            risk_factors.push("SMB enables file sharing and remote execution".to_string());
            techniques.push("T1021.002 - SMB/Windows Admin Shares".to_string());
        }

        let potential = match enabling_services.len() {
            0 => LateralMovementPotential::Minimal,
            1 => LateralMovementPotential::Low,
            2 => LateralMovementPotential::Medium,
            3..=4 => LateralMovementPotential::High,
            _ => LateralMovementPotential::Critical,
        };

        LateralMovementAssessment {
            potential,
            techniques,
            enabling_services,
            risk_factors,
        }
    }

    fn estimate_time_to_compromise(
        &self,
        rule_details: &[AttackPathRule],
        critical_services: &[String],
    ) -> TimeEstimate {
        let base_time = 30u32; // Base 30 minutes per hop
        let path_length = rule_details.len() as u32;
        
        let mut minimum = base_time * path_length;
        let mut expected = minimum * 2;
        let mut maximum = minimum * 5;
        let mut factors = Vec::new();

        // Adjust for security profiles
        let profiles_missing = rule_details.iter().filter(|r| !r.has_security_profile).count();
        if profiles_missing > 0 {
            minimum = minimum.saturating_sub(10 * profiles_missing as u32);
            factors.push(format!("{} rules lack security profiles", profiles_missing));
        }

        // Adjust for critical services
        if !critical_services.is_empty() {
            minimum = minimum.saturating_sub(15);
            factors.push("Critical services enable faster exploitation".to_string());
        }

        // Confidence based on data quality
        let confidence = if rule_details.is_empty() { 0.3 } else { 0.7 };

        TimeEstimate {
            minimum_minutes: minimum.max(5),
            expected_minutes: expected.max(15),
            maximum_minutes: maximum.max(60),
            confidence,
            factors,
        }
    }

    fn find_path_choke_points(
        &self,
        edges: &[ZoneEdge],
        path: &[String],
    ) -> Vec<ChokePoint> {
        let mut choke_points = Vec::new();

        for i in 0..path.len().saturating_sub(1) {
            let from = &path[i];
            let to = &path[i + 1];

            // Count alternative paths
            let alternatives = edges.iter()
                .filter(|e| e.from_zone == *from && e.to_zone != *to)
                .count();

            if alternatives == 0 {
                if let Some(edge) = edges.iter().find(|e| e.from_zone == *from && e.to_zone == *to) {
                    choke_points.push(ChokePoint {
                        zone: from.clone(),
                        rule_name: edge.rule_name.clone(),
                        impact_if_blocked: 100.0,
                        paths_affected: 1,
                        recommendation: format!(
                            "Blocking rule '{}' would completely prevent access from {} to {}",
                            edge.rule_name, from, to
                        ),
                    });
                }
            }
        }

        choke_points
    }

    fn identify_choke_points(
        &self,
        edges: &[ZoneEdge],
        attack_paths: &[AttackPath],
        origin_zone: &str,
    ) -> Result<Vec<ChokePoint>> {
        let mut rule_path_counts: HashMap<String, usize> = HashMap::new();
        let mut rule_zones: HashMap<String, (String, String)> = HashMap::new();

        // Count how many paths each rule appears in
        for path in attack_paths {
            for rule in &path.rules {
                *rule_path_counts.entry(rule.clone()).or_insert(0) += 1;
            }
            for detail in &path.rule_details {
                rule_zones.entry(detail.rule_name.clone())
                    .or_insert((detail.from_zone.clone(), detail.to_zone.clone()));
            }
        }

        let total_paths = attack_paths.len();
        let mut choke_points = Vec::new();

        for (rule_name, count) in rule_path_counts {
            let impact = (count as f64 / total_paths as f64) * 100.0;
            
            if impact >= 25.0 {
                let (from_zone, to_zone) = rule_zones.get(&rule_name)
                    .cloned()
                    .unwrap_or(("unknown".to_string(), "unknown".to_string()));

                choke_points.push(ChokePoint {
                    zone: from_zone.clone(),
                    rule_name: rule_name.clone(),
                    impact_if_blocked: impact,
                    paths_affected: count,
                    recommendation: format!(
                        "Rule '{}' appears in {:.0}% of attack paths. Consider reviewing or restricting this rule.",
                        rule_name, impact
                    ),
                });
            }
        }

        choke_points.sort_by(|a, b| b.impact_if_blocked.partial_cmp(&a.impact_if_blocked).unwrap_or(std::cmp::Ordering::Equal));
        Ok(choke_points)
    }

    // ========================================================================
    // Risk Calculation
    // ========================================================================

    fn calculate_edge_risk(
        &self,
        services: &[String],
        applications: &[String],
        has_security_profile: bool,
        logging_enabled: bool,
    ) -> (f64, Vec<RiskFactor>) {
        let mut risk = 10.0; // Base risk
        let mut factors = Vec::new();
        let weights = &self.config.custom_risk_weights;

        // Critical services
        let critical_count = services.iter().filter(|s| Self::is_critical_service(s)).count();
        if critical_count > 0 {
            let points = weights.critical_service * critical_count as f64;
            risk += points;
            factors.push(RiskFactor {
                category: "Critical Services".to_string(),
                description: format!("{} critical service(s) exposed (RDP, SSH, DB)", critical_count),
                points,
                severity: RiskSeverity::High,
            });
        }

        // High-risk applications
        let high_risk_count = applications.iter().filter(|a| Self::is_high_risk_app(a)).count();
        if high_risk_count > 0 {
            let points = weights.high_risk_app * high_risk_count as f64;
            risk += points;
            factors.push(RiskFactor {
                category: "High-Risk Applications".to_string(),
                description: format!("{} high-risk application(s)", high_risk_count),
                points,
                severity: RiskSeverity::Medium,
            });
        }

        // Missing security profile
        if !has_security_profile {
            risk += weights.missing_security_profile;
            factors.push(RiskFactor {
                category: "Security Profile".to_string(),
                description: "No security profile applied".to_string(),
                points: weights.missing_security_profile,
                severity: RiskSeverity::High,
            });
        }

        // Any service
        if services.iter().any(|s| s.eq_ignore_ascii_case("any")) {
            risk += weights.any_service;
            factors.push(RiskFactor {
                category: "Service Scope".to_string(),
                description: "Rule allows 'any' service".to_string(),
                points: weights.any_service,
                severity: RiskSeverity::Medium,
            });
        }

        // Any application
        if applications.iter().any(|a| a.eq_ignore_ascii_case("any")) {
            risk += weights.any_application;
            factors.push(RiskFactor {
                category: "Application Scope".to_string(),
                description: "Rule allows 'any' application".to_string(),
                points: weights.any_application,
                severity: RiskSeverity::Medium,
            });
        }

        // No logging
        if !logging_enabled {
            risk += weights.no_logging;
            factors.push(RiskFactor {
                category: "Visibility".to_string(),
                description: "Logging not enabled".to_string(),
                points: weights.no_logging,
                severity: RiskSeverity::Low,
            });
        }

        // Lateral movement services
        let lateral_services = services.iter()
            .filter(|s| Self::is_lateral_movement_service(s))
            .count();
        if lateral_services > 0 {
            let points = weights.lateral_movement_service * lateral_services as f64;
            risk += points;
            factors.push(RiskFactor {
                category: "Lateral Movement".to_string(),
                description: format!("{} service(s) enable lateral movement", lateral_services),
                points,
                severity: RiskSeverity::High,
            });
        }

        (risk.min(100.0), factors)
    }

    fn calculate_risk_breakdown(
        &self,
        reachable_zones: &[ReachableZone],
        routing_reachable: &[ReachableZone],
        attack_paths: &[AttackPath],
        compliance_findings: &[ComplianceFinding],
    ) -> RiskBreakdown {
        // Policy risk from reachable zones
        let policy_risk = if reachable_zones.is_empty() {
            0.0
        } else {
            let total: f64 = reachable_zones.iter().map(|z| z.risk_score).sum();
            (total / reachable_zones.len() as f64).min(100.0)
        };

        // Routing risk
        let routing_risk = if routing_reachable.is_empty() {
            0.0
        } else {
            let total: f64 = routing_reachable.iter().map(|z| z.risk_score).sum();
            (total / routing_reachable.len() as f64).min(100.0) * 0.5 // Weight routing lower
        };

        // Service exposure risk
        let service_exposure_risk = if attack_paths.is_empty() {
            0.0
        } else {
            let paths_with_critical: usize = attack_paths.iter()
                .filter(|p| !p.critical_services.is_empty())
                .count();
            ((paths_with_critical as f64 / attack_paths.len() as f64) * 100.0).min(100.0)
        };

        // Lateral movement risk
        let lateral_movement_risk = if attack_paths.is_empty() {
            0.0
        } else {
            let high_lateral: usize = attack_paths.iter()
                .filter(|p| matches!(p.lateral_movement_potential.potential, 
                    LateralMovementPotential::High | LateralMovementPotential::Critical))
                .count();
            ((high_lateral as f64 / attack_paths.len() as f64) * 100.0).min(100.0)
        };

        // Compliance risk
        let compliance_risk = if compliance_findings.is_empty() {
            0.0
        } else {
            let non_compliant: usize = compliance_findings.iter()
                .filter(|f| matches!(f.status, ComplianceStatus::NonCompliant))
                .count();
            ((non_compliant as f64 / compliance_findings.len() as f64) * 100.0).min(100.0)
        };

        // Weighted total
        let weighted_total = (
            policy_risk * 0.35 +
            routing_risk * 0.10 +
            service_exposure_risk * 0.25 +
            lateral_movement_risk * 0.20 +
            compliance_risk * 0.10
        ).min(100.0);

        RiskBreakdown {
            policy_risk,
            routing_risk,
            service_exposure_risk,
            lateral_movement_risk,
            compliance_risk,
            weighted_total,
        }
    }

    // ========================================================================
    // Compliance Assessment
    // ========================================================================

    fn assess_compliance(
        &self,
        edges: &[ZoneEdge],
        reachable_zones: &[ReachableZone],
        attack_paths: &[AttackPath],
    ) -> Result<Vec<ComplianceFinding>> {
        let mut findings = Vec::new();

        // PCI-DSS checks
        if self.config.compliance_frameworks.contains(&"PCI-DSS".to_string()) {
            findings.extend(self.check_pci_dss(edges, reachable_zones)?);
        }

        // NIST CSF checks
        if self.config.compliance_frameworks.contains(&"NIST-CSF".to_string()) {
            findings.extend(self.check_nist_csf(edges, reachable_zones)?);
        }

        // CIS checks
        if self.config.compliance_frameworks.contains(&"CIS".to_string()) {
            findings.extend(self.check_cis_controls(edges, reachable_zones)?);
        }

        Ok(findings)
    }

    fn check_pci_dss(&self, edges: &[ZoneEdge], _reachable_zones: &[ReachableZone]) -> Result<Vec<ComplianceFinding>> {
        let mut findings = Vec::new();

        // PCI-DSS 1.3 - Restrict inbound/outbound traffic
        let any_rules: Vec<_> = edges.iter()
            .filter(|e| e.services.iter().any(|s| s.eq_ignore_ascii_case("any")))
            .collect();

        if !any_rules.is_empty() {
            findings.push(ComplianceFinding {
                framework: "PCI-DSS".to_string(),
                control_id: "1.3.1".to_string(),
                control_name: "Restrict inbound traffic to necessary services".to_string(),
                status: ComplianceStatus::NonCompliant,
                gap_description: Some(format!(
                    "{} rules allow 'any' service, violating least-privilege principle",
                    any_rules.len()
                )),
                remediation_priority: RiskSeverity::High,
            });
        }

        // PCI-DSS 1.3.2 - Logging
        let no_logging: Vec<_> = edges.iter()
            .filter(|e| !e.logging_enabled)
            .collect();

        if !no_logging.is_empty() {
            findings.push(ComplianceFinding {
                framework: "PCI-DSS".to_string(),
                control_id: "10.1".to_string(),
                control_name: "Implement audit trails".to_string(),
                status: if no_logging.len() > edges.len() / 2 {
                    ComplianceStatus::NonCompliant
                } else {
                    ComplianceStatus::PartiallyCompliant
                },
                gap_description: Some(format!(
                    "{} rules do not have logging enabled",
                    no_logging.len()
                )),
                remediation_priority: RiskSeverity::Medium,
            });
        }

        Ok(findings)
    }

    fn check_nist_csf(&self, edges: &[ZoneEdge], _reachable_zones: &[ReachableZone]) -> Result<Vec<ComplianceFinding>> {
        let mut findings = Vec::new();

        // NIST CSF PR.AC-5 - Network integrity
        let no_profiles: Vec<_> = edges.iter()
            .filter(|e| !e.has_security_profile)
            .collect();

        if !no_profiles.is_empty() {
            findings.push(ComplianceFinding {
                framework: "NIST-CSF".to_string(),
                control_id: "PR.AC-5".to_string(),
                control_name: "Network integrity is protected".to_string(),
                status: if no_profiles.len() > edges.len() / 2 {
                    ComplianceStatus::NonCompliant
                } else {
                    ComplianceStatus::PartiallyCompliant
                },
                gap_description: Some(format!(
                    "{} rules lack security profiles for threat prevention",
                    no_profiles.len()
                )),
                remediation_priority: RiskSeverity::High,
            });
        }

        Ok(findings)
    }

    fn check_cis_controls(&self, edges: &[ZoneEdge], _reachable_zones: &[ReachableZone]) -> Result<Vec<ComplianceFinding>> {
        let mut findings = Vec::new();

        // CIS Control 12 - Network Infrastructure Management
        let critical_exposed: Vec<_> = edges.iter()
            .filter(|e| e.services.iter().any(|s| Self::is_critical_service(s)))
            .collect();

        if !critical_exposed.is_empty() {
            findings.push(ComplianceFinding {
                framework: "CIS".to_string(),
                control_id: "12.4".to_string(),
                control_name: "Deny communications with known malicious IPs".to_string(),
                status: ComplianceStatus::PartiallyCompliant,
                gap_description: Some(format!(
                    "{} rules expose critical services (RDP, SSH, DB) that require additional protection",
                    critical_exposed.len()
                )),
                remediation_priority: RiskSeverity::High,
            });
        }

        Ok(findings)
    }

    // ========================================================================
    // MITRE ATT&CK Mapping
    // ========================================================================

    fn map_mitre_techniques(
        &self,
        edges: &[ZoneEdge],
        attack_paths: &[AttackPath],
    ) -> Result<MitreCoverage> {
        let mut all_techniques: HashMap<String, MitreAttackTechnique> = HashMap::new();
        let mut tactics: HashSet<String> = HashSet::new();

        // Collect from edges
        for edge in edges {
            for tech_id in &edge.mitre_techniques {
                if let Some(tech) = self.mitre_db.get_technique(tech_id) {
                    tactics.insert(tech.tactic.clone());
                    all_techniques.insert(tech_id.clone(), tech);
                }
            }
        }

        // Collect from attack paths
        for path in attack_paths {
            for tech in &path.mitre_techniques {
                tactics.insert(tech.tactic.clone());
                all_techniques.insert(tech.id.clone(), tech.clone());
            }
        }

        let high_risk: Vec<_> = all_techniques.values()
            .filter(|t| t.tactic == "Lateral Movement" || t.tactic == "Initial Access")
            .map(|t| t.id.clone())
            .collect();

        let coverage = (all_techniques.len() as f64 / 200.0 * 100.0).min(100.0); // Rough estimate

        Ok(MitreCoverage {
            techniques_identified: all_techniques.into_values().collect(),
            tactics_involved: tactics.into_iter().collect(),
            coverage_percentage: coverage,
            high_risk_techniques: high_risk,
        })
    }

    // ========================================================================
    // Recommendations
    // ========================================================================

    fn generate_recommendations(
        &self,
        edges: &[ZoneEdge],
        reachable_zones: &[ReachableZone],
        attack_paths: &[AttackPath],
        choke_points: &[ChokePoint],
        compliance_findings: &[ComplianceFinding],
    ) -> Result<Vec<HardeningRecommendation>> {
        let mut recommendations = Vec::new();
        let mut priority = 1u8;

        // High-risk zones recommendation
        let high_risk_zones: Vec<_> = reachable_zones.iter()
            .filter(|z| z.risk_score > 70.0)
            .collect();

        if !high_risk_zones.is_empty() {
            recommendations.push(HardeningRecommendation {
                id: uuid::Uuid::new_v4().to_string(),
                priority,
                severity: RiskSeverity::Critical,
                category: RecommendationCategory::ZoneIsolation,
                title: "Isolate High-Risk Zones".to_string(),
                description: format!(
                    "{} zones have risk scores above 70. Implement network segmentation to limit blast radius.",
                    high_risk_zones.len()
                ),
                affected_rules: Vec::new(),
                affected_zones: high_risk_zones.iter().map(|z| z.zone.clone()).collect(),
                risk_reduction: 25.0,
                effort_estimate: EffortEstimate::High,
                implementation_steps: vec![
                    "Review traffic patterns to/from high-risk zones".to_string(),
                    "Implement micro-segmentation policies".to_string(),
                    "Add security profiles to all inter-zone rules".to_string(),
                    "Enable logging for visibility".to_string(),
                ],
                references: vec![
                    "NIST SP 800-125B".to_string(),
                    "CIS Control 12".to_string(),
                ],
                compliance_impact: vec!["PCI-DSS 1.3".to_string(), "NIST CSF PR.AC-5".to_string()],
            });
            priority += 1;
        }

        // Rules without security profiles
        let no_profile_rules: Vec<_> = edges.iter()
            .filter(|e| !e.has_security_profile)
            .map(|e| e.rule_name.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        if !no_profile_rules.is_empty() {
            recommendations.push(HardeningRecommendation {
                id: uuid::Uuid::new_v4().to_string(),
                priority,
                severity: RiskSeverity::High,
                category: RecommendationCategory::SecurityProfile,
                title: "Apply Security Profiles to Allow Rules".to_string(),
                description: format!(
                    "{} allow rules lack security profiles. This prevents threat detection on permitted traffic.",
                    no_profile_rules.len()
                ),
                affected_rules: no_profile_rules.clone(),
                affected_zones: Vec::new(),
                risk_reduction: 20.0,
                effort_estimate: EffortEstimate::Low,
                implementation_steps: vec![
                    "Create or select appropriate security profile group".to_string(),
                    "Apply profile group to identified rules".to_string(),
                    "Monitor for false positives".to_string(),
                    "Fine-tune profiles as needed".to_string(),
                ],
                references: vec![
                    "Palo Alto Best Practices".to_string(),
                ],
                compliance_impact: vec!["NIST CSF PR.AC-5".to_string()],
            });
            priority += 1;
        }

        // Critical services exposed
        let critical_service_rules: Vec<_> = edges.iter()
            .filter(|e| e.services.iter().any(|s| Self::is_critical_service(s)))
            .map(|e| e.rule_name.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        if !critical_service_rules.is_empty() {
            recommendations.push(HardeningRecommendation {
                id: uuid::Uuid::new_v4().to_string(),
                priority,
                severity: RiskSeverity::High,
                category: RecommendationCategory::ServiceRestriction,
                title: "Restrict Critical Service Access".to_string(),
                description: format!(
                    "{} rules expose critical services (RDP, SSH, databases). Implement additional controls.",
                    critical_service_rules.len()
                ),
                affected_rules: critical_service_rules,
                affected_zones: Vec::new(),
                risk_reduction: 15.0,
                effort_estimate: EffortEstimate::Medium,
                implementation_steps: vec![
                    "Review necessity of each critical service rule".to_string(),
                    "Implement multi-factor authentication where possible".to_string(),
                    "Restrict source addresses to known management hosts".to_string(),
                    "Enable enhanced logging and monitoring".to_string(),
                ],
                references: vec![
                    "CIS Control 4.2".to_string(),
                    "NIST SP 800-53 AC-17".to_string(),
                ],
                compliance_impact: vec!["PCI-DSS 8.3".to_string()],
            });
            priority += 1;
        }

        // Any service/app rules
        let any_rules: Vec<_> = edges.iter()
            .filter(|e| {
                e.services.iter().any(|s| s.eq_ignore_ascii_case("any")) ||
                e.applications.iter().any(|a| a.eq_ignore_ascii_case("any"))
            })
            .map(|e| e.rule_name.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        if !any_rules.is_empty() {
            recommendations.push(HardeningRecommendation {
                id: uuid::Uuid::new_v4().to_string(),
                priority,
                severity: RiskSeverity::Medium,
                category: RecommendationCategory::AccessControl,
                title: "Replace 'Any' Service/Application Rules".to_string(),
                description: format!(
                    "{} rules use 'any' for services or applications. Define specific allowed services.",
                    any_rules.len()
                ),
                affected_rules: any_rules,
                affected_zones: Vec::new(),
                risk_reduction: 10.0,
                effort_estimate: EffortEstimate::Medium,
                implementation_steps: vec![
                    "Enable App-ID and service logging".to_string(),
                    "Analyze traffic patterns over 7-14 days".to_string(),
                    "Replace 'any' with specific services/applications".to_string(),
                    "Test in monitor mode before enforcing".to_string(),
                ],
                references: vec![
                    "Palo Alto App-ID Best Practices".to_string(),
                ],
                compliance_impact: vec!["PCI-DSS 1.3.1".to_string()],
            });
            priority += 1;
        }

        // Choke point recommendations
        for cp in choke_points.iter().take(3) {
            if cp.impact_if_blocked >= 50.0 {
                recommendations.push(HardeningRecommendation {
                    id: uuid::Uuid::new_v4().to_string(),
                    priority,
                    severity: RiskSeverity::Medium,
                    category: RecommendationCategory::Architecture,
                    title: format!("Review Choke Point: {}", cp.rule_name),
                    description: cp.recommendation.clone(),
                    affected_rules: vec![cp.rule_name.clone()],
                    affected_zones: vec![cp.zone.clone()],
                    risk_reduction: cp.impact_if_blocked * 0.2,
                    effort_estimate: EffortEstimate::Low,
                    implementation_steps: vec![
                        "Evaluate if rule can be restricted".to_string(),
                        "Consider splitting into multiple specific rules".to_string(),
                        "Add enhanced monitoring".to_string(),
                    ],
                    references: Vec::new(),
                    compliance_impact: Vec::new(),
                });
                priority += 1;
            }
        }

        // Logging recommendations
        let no_logging_rules: Vec<_> = edges.iter()
            .filter(|e| !e.logging_enabled)
            .map(|e| e.rule_name.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        if !no_logging_rules.is_empty() {
            recommendations.push(HardeningRecommendation {
                id: uuid::Uuid::new_v4().to_string(),
                priority,
                severity: RiskSeverity::Low,
                category: RecommendationCategory::Logging,
                title: "Enable Logging on Security Rules".to_string(),
                description: format!(
                    "{} rules do not have logging enabled. This limits visibility and incident response capability.",
                    no_logging_rules.len()
                ),
                affected_rules: no_logging_rules,
                affected_zones: Vec::new(),
                risk_reduction: 5.0,
                effort_estimate: EffortEstimate::Minimal,
                implementation_steps: vec![
                    "Enable 'Log at Session End' for all rules".to_string(),
                    "Configure log forwarding to SIEM".to_string(),
                    "Set up alerts for suspicious patterns".to_string(),
                ],
                references: vec![
                    "PCI-DSS 10.1".to_string(),
                ],
                compliance_impact: vec!["PCI-DSS 10.1".to_string(), "NIST CSF DE.AE-3".to_string()],
            });
        }

        // Sort by priority
        recommendations.sort_by_key(|r| r.priority);

        Ok(recommendations)
    }

    // ========================================================================
    // Visualization
    // ========================================================================

    fn build_graph_data(
        &self,
        origin_zone: &str,
        policy_reachable: &[ReachableZone],
        routing_reachable: &[ReachableZone],
        edges: &[ZoneEdge],
    ) -> Result<GraphData> {
        let mut nodes = Vec::new();
        let mut graph_edges = Vec::new();
        let mut zone_set = HashSet::new();
        let mut clusters: HashMap<RiskSeverity, Vec<String>> = HashMap::new();

        // Origin node
        nodes.push(GraphNode {
            id: origin_zone.to_string(),
            label: format!("{} (Origin)", origin_zone),
            zone: origin_zone.to_string(),
            risk_score: 0.0,
            risk_severity: RiskSeverity::Info,
            node_type: NodeType::Origin,
            size: 40.0,
            color: "#ef4444".to_string(), // Red
            metadata: NodeMetadata {
                path_count: 0,
                critical_services_count: 0,
                asset_criticality: AssetCriticality::Unknown,
                compliance_frameworks: Vec::new(),
            },
        });
        zone_set.insert(origin_zone.to_string());

        // Policy-reachable nodes
        for zone in policy_reachable {
            if !zone_set.contains(&zone.zone) {
                let color = Self::risk_to_color(zone.risk_severity);
                let size = 20.0 + (zone.risk_score / 5.0);

                nodes.push(GraphNode {
                    id: zone.zone.clone(),
                    label: zone.zone.clone(),
                    zone: zone.zone.clone(),
                    risk_score: zone.risk_score,
                    risk_severity: zone.risk_severity,
                    node_type: NodeType::PolicyReachable,
                    size,
                    color,
                    metadata: NodeMetadata {
                        path_count: zone.path_count,
                        critical_services_count: zone.exposed_services.len(),
                        asset_criticality: zone.asset_criticality,
                        compliance_frameworks: zone.compliance_scope.clone(),
                    },
                });
                zone_set.insert(zone.zone.clone());

                clusters.entry(zone.risk_severity)
                    .or_default()
                    .push(zone.zone.clone());
            }
        }

        // Routing-reachable nodes
        for zone in routing_reachable {
            if !zone_set.contains(&zone.zone) {
                nodes.push(GraphNode {
                    id: zone.zone.clone(),
                    label: format!("{} (Routing)", zone.zone),
                    zone: zone.zone.clone(),
                    risk_score: zone.risk_score,
                    risk_severity: zone.risk_severity,
                    node_type: NodeType::RoutingReachable,
                    size: 20.0,
                    color: "#6366f1".to_string(), // Indigo
                    metadata: NodeMetadata {
                        path_count: 1,
                        critical_services_count: 0,
                        asset_criticality: zone.asset_criticality,
                        compliance_frameworks: Vec::new(),
                    },
                });
                zone_set.insert(zone.zone.clone());
            }
        }

        // Policy edges
        let mut edge_map: HashMap<(String, String), Vec<String>> = HashMap::new();
        for edge in edges {
            if zone_set.contains(&edge.from_zone) && zone_set.contains(&edge.to_zone) {
                edge_map.entry((edge.from_zone.clone(), edge.to_zone.clone()))
                    .or_default()
                    .push(edge.rule_name.clone());
            }
        }

        for ((from, to), rules) in edge_map {
            let max_risk = edges.iter()
                .filter(|e| e.from_zone == from && e.to_zone == to)
                .map(|e| e.risk_score)
                .fold(0.0f64, |a, b| a.max(b));

            let color = Self::risk_to_color(RiskSeverity::from_score(max_risk));
            let width = 1.0 + (max_risk / 25.0);

            graph_edges.push(GraphEdge {
                id: format!("{}-{}", from, to),
                from,
                to,
                label: if rules.len() == 1 {
                    rules[0].clone()
                } else {
                    format!("{} rules", rules.len())
                },
                rules,
                edge_type: EdgeType::Policy,
                risk_score: max_risk,
                width,
                color,
                animated: max_risk > 70.0,
            });
        }

        // Routing edges
        for zone in routing_reachable {
            graph_edges.push(GraphEdge {
                id: format!("{}-{}-routing", origin_zone, zone.zone),
                from: origin_zone.to_string(),
                to: zone.zone.clone(),
                label: "Routing".to_string(),
                rules: Vec::new(),
                edge_type: EdgeType::Routing,
                risk_score: zone.risk_score,
                width: 1.5,
                color: "#6366f1".to_string(),
                animated: false,
            });
        }

        // Build clusters
        let graph_clusters: Vec<GraphCluster> = clusters.into_iter()
            .map(|(severity, zones)| GraphCluster {
                id: format!("cluster-{}", severity.as_str()),
                label: format!("{} Risk", severity.as_str()),
                nodes: zones,
                risk_level: severity,
            })
            .collect();

        Ok(GraphData {
            nodes,
            edges: graph_edges,
            clusters: graph_clusters,
            layout_hints: LayoutHints {
                suggested_layout: "hierarchical".to_string(),
                hierarchical_root: Some(origin_zone.to_string()),
                cluster_by: Some("risk_severity".to_string()),
            },
        })
    }

    fn risk_to_color(severity: RiskSeverity) -> String {
        match severity {
            RiskSeverity::Critical => "#ef4444".to_string(), // Red
            RiskSeverity::High => "#f97316".to_string(),     // Orange
            RiskSeverity::Medium => "#eab308".to_string(),   // Yellow
            RiskSeverity::Low => "#22c55e".to_string(),      // Green
            RiskSeverity::Info => "#3b82f6".to_string(),     // Blue
        }
    }

    // ========================================================================
    // Executive Summary
    // ========================================================================

    fn generate_executive_summary(
        &self,
        origin_zone: &str,
        reachable_zones: &[ReachableZone],
        critical_paths: &[AttackPath],
        total_risk: f64,
        recommendations: &[HardeningRecommendation],
    ) -> ExecutiveSummary {
        let headline = if total_risk >= 70.0 {
            format!("CRITICAL: High blast radius from zone '{}'", origin_zone)
        } else if total_risk >= 40.0 {
            format!("WARNING: Moderate blast radius from zone '{}'", origin_zone)
        } else {
            format!("Zone '{}' has limited blast radius impact", origin_zone)
        };

        let risk_statement = format!(
            "If zone '{}' is compromised, an attacker could potentially reach {} other zones with an overall risk score of {:.1}/100.",
            origin_zone,
            reachable_zones.len(),
            total_risk
        );

        let mut key_findings = Vec::new();

        if !critical_paths.is_empty() {
            key_findings.push(format!(
                "{} critical/high-risk attack paths identified",
                critical_paths.len()
            ));
        }

        let critical_zones: Vec<_> = reachable_zones.iter()
            .filter(|z| matches!(z.risk_severity, RiskSeverity::Critical | RiskSeverity::High))
            .collect();
        if !critical_zones.is_empty() {
            key_findings.push(format!(
                "{} high-risk zones are reachable from the origin",
                critical_zones.len()
            ));
        }

        let high_lateral: Vec<_> = critical_paths.iter()
            .filter(|p| matches!(p.lateral_movement_potential.potential,
                LateralMovementPotential::High | LateralMovementPotential::Critical))
            .collect();
        if !high_lateral.is_empty() {
            key_findings.push(format!(
                "{} paths have high lateral movement potential",
                high_lateral.len()
            ));
        }

        let immediate_actions: Vec<String> = recommendations.iter()
            .filter(|r| matches!(r.severity, RiskSeverity::Critical | RiskSeverity::High))
            .take(3)
            .map(|r| r.title.clone())
            .collect();

        let business_impact = if total_risk >= 70.0 {
            "A compromise of this zone could lead to significant lateral movement and potential access to critical business systems. Immediate hardening is recommended.".to_string()
        } else if total_risk >= 40.0 {
            "A compromise could allow access to multiple systems. Review and implement recommended controls to reduce risk.".to_string()
        } else {
            "Current segmentation limits potential impact. Continue monitoring and maintain security controls.".to_string()
        };

        ExecutiveSummary {
            headline,
            risk_statement,
            key_findings,
            immediate_actions,
            business_impact,
        }
    }

    // ========================================================================
    // Helper Functions
    // ========================================================================

    fn extract_string_array(value: &Value, key: &str) -> Vec<String> {
        value.get(key)
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn is_critical_service(service: &str) -> bool {
        let s = service.to_lowercase();
        s == "application-default" || s == "any" ||
        s.contains("rdp") || s.contains("3389") ||
        s.contains("ssh") || s.contains("22") ||
        s.contains("1433") || s.contains("mssql") ||
        s.contains("3306") || s.contains("mysql") ||
        s.contains("5432") || s.contains("postgres") ||
        s.contains("1521") || s.contains("oracle") ||
        s.contains("27017") || s.contains("mongo") ||
        s.contains("6379") || s.contains("redis") ||
        s.contains("database") || s.contains("db")
    }

    fn is_high_risk_app(app: &str) -> bool {
        let a = app.to_lowercase();
        a.contains("rdp") || a.contains("ssh") ||
        a.contains("telnet") || a.contains("ftp") ||
        a.contains("database") || a.contains("sql") ||
        a.contains("remote") || a.contains("vnc") ||
        a.contains("teamviewer") || a.contains("anydesk")
    }

    fn is_lateral_movement_service(service: &str) -> bool {
        let s = service.to_lowercase();
        s.contains("smb") || s.contains("445") ||
        s.contains("wmi") || s.contains("135") ||
        s.contains("winrm") || s.contains("5985") || s.contains("5986") ||
        s.contains("psexec") || s.contains("dcom")
    }

    /// Expand RFC1918 CIDR blocks to ensure all private address space is included
    /// Returns a vector of CIDR blocks covering the entire RFC1918 space
    pub fn expand_rfc1918_cidr_blocks() -> Vec<String> {
        vec![
            "10.0.0.0/8".to_string(),      // 10.0.0.0 to 10.255.255.255
            "172.16.0.0/12".to_string(),   // 172.16.0.0 to 172.31.255.255
            "192.168.0.0/16".to_string(),  // 192.168.0.0 to 192.168.255.255
        ]
    }

    /// Check if a CIDR block or IP set string contains RFC1918 ranges
    /// If it does, expand it to include all RFC1918 space
    pub fn normalize_ip_set_with_rfc1918(ip_set: &str) -> Vec<String> {
        let ip_set_lower = ip_set.to_lowercase();
        let mut result = vec![ip_set.to_string()];

        // Check if the IP set contains any RFC1918 ranges
        let contains_rfc1918 = ip_set_lower.contains("10.0.0.0") ||
            ip_set_lower.contains("172.16.0.0") ||
            ip_set_lower.contains("192.168.0.0") ||
            ip_set_lower.contains("rfc1918") ||
            ip_set_lower.contains("private");

        if contains_rfc1918 {
            // Add all RFC1918 blocks to ensure complete coverage
            let rfc1918_blocks = Self::expand_rfc1918_cidr_blocks();
            for block in rfc1918_blocks {
                if !result.contains(&block) {
                    result.push(block);
                }
            }
        }

        result
    }
}

// ============================================================================
// Builder Pattern for ReachableZone
// ============================================================================

struct ReachableZoneBuilder {
    zone: String,
    max_risk: f64,
    path_count: usize,
    shortest_path: usize,
    critical_rules: HashSet<String>,
    exposed_services: HashSet<String>,
    first_hop_rules: HashSet<String>,
}

impl ReachableZoneBuilder {
    fn new(zone: String) -> Self {
        Self {
            zone,
            max_risk: 0.0,
            path_count: 0,
            shortest_path: usize::MAX,
            critical_rules: HashSet::new(),
            exposed_services: HashSet::new(),
            first_hop_rules: HashSet::new(),
        }
    }

    fn update(&mut self, edge: &ZoneEdge, path_risk: f64, path_length: usize) {
        self.max_risk = self.max_risk.max(path_risk);
        self.path_count += 1;
        self.shortest_path = self.shortest_path.min(path_length);

        if edge.risk_score > 50.0 {
            self.critical_rules.insert(edge.rule_name.clone());
        }

        for service in &edge.services {
            if BlastRadiusAnalyzer::is_critical_service(service) {
                self.exposed_services.insert(service.clone());
            }
        }

        if path_length == 2 {
            self.first_hop_rules.insert(edge.rule_name.clone());
        }
    }

    fn build(self, asset_criticality: AssetCriticality, data_classification: Option<String>) -> ReachableZone {
        let adjusted_risk = (self.max_risk * asset_criticality.multiplier()).min(100.0);
        let attack_surface = (self.exposed_services.len() as f64 * 10.0 + self.path_count as f64 * 5.0).min(100.0);

        ReachableZone {
            zone: self.zone,
            risk_score: adjusted_risk,
            risk_severity: RiskSeverity::from_score(adjusted_risk),
            path_count: self.path_count,
            shortest_path_length: if self.shortest_path == usize::MAX { 0 } else { self.shortest_path },
            critical_rules: self.critical_rules.into_iter().collect(),
            exposed_services: self.exposed_services.into_iter().collect(),
            asset_criticality,
            data_classification,
            compliance_scope: Vec::new(),
            first_hop_rules: self.first_hop_rules.into_iter().collect(),
            attack_surface_score: attack_surface,
        }
    }
}

// ============================================================================
// MITRE ATT&CK Database
// ============================================================================

struct MitreAttackDatabase {
    techniques: HashMap<String, MitreAttackTechnique>,
}

impl MitreAttackDatabase {
    fn new() -> Self {
        let mut techniques = HashMap::new();

        // Pre-populate common techniques
        let entries = vec![
            ("T1021.001", "Remote Desktop Protocol", "Lateral Movement", "RDP for remote access"),
            ("T1021.002", "SMB/Windows Admin Shares", "Lateral Movement", "SMB for file shares"),
            ("T1021.004", "SSH", "Lateral Movement", "SSH for remote shell"),
            ("T1021.006", "Windows Remote Management", "Lateral Movement", "WinRM for remote management"),
            ("T1059.001", "PowerShell", "Execution", "PowerShell command execution"),
            ("T1059.003", "Windows Command Shell", "Execution", "CMD command execution"),
            ("T1190", "Exploit Public-Facing Application", "Initial Access", "Web application exploitation"),
            ("T1133", "External Remote Services", "Initial Access", "VPN/Remote access services"),
            ("T1078", "Valid Accounts", "Defense Evasion", "Use of legitimate credentials"),
            ("T1505.003", "Web Shell", "Persistence", "Web shell installation"),
        ];

        for (id, name, tactic, desc) in entries {
            techniques.insert(id.to_string(), MitreAttackTechnique {
                id: id.to_string(),
                name: name.to_string(),
                tactic: tactic.to_string(),
                description: desc.to_string(),
                mitigation_ids: Vec::new(),
            });
        }

        Self { techniques }
    }

    fn get_technique(&self, id: &str) -> Option<MitreAttackTechnique> {
        self.techniques.get(id).cloned()
    }

    fn map_services_to_techniques(&self, services: &[String], applications: &[String]) -> Vec<String> {
        let mut techniques = Vec::new();

        for service in services {
            let s = service.to_lowercase();
            if s.contains("rdp") || s.contains("3389") {
                techniques.push("T1021.001".to_string());
            }
            if s.contains("ssh") || s.contains("22") {
                techniques.push("T1021.004".to_string());
            }
            if s.contains("smb") || s.contains("445") {
                techniques.push("T1021.002".to_string());
            }
            if s.contains("winrm") || s.contains("5985") || s.contains("5986") {
                techniques.push("T1021.006".to_string());
            }
        }

        for app in applications {
            let a = app.to_lowercase();
            if a.contains("powershell") {
                techniques.push("T1059.001".to_string());
            }
            if a.contains("web") || a.contains("http") {
                techniques.push("T1190".to_string());
            }
        }

        techniques.sort();
        techniques.dedup();
        techniques
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_risk_severity_from_score() {
        assert_eq!(RiskSeverity::from_score(95.0), RiskSeverity::Critical);
        assert_eq!(RiskSeverity::from_score(75.0), RiskSeverity::High);
        assert_eq!(RiskSeverity::from_score(50.0), RiskSeverity::Medium);
        assert_eq!(RiskSeverity::from_score(25.0), RiskSeverity::Low);
        assert_eq!(RiskSeverity::from_score(10.0), RiskSeverity::Info);
    }

    #[test]
    fn test_is_critical_service() {
        assert!(BlastRadiusAnalyzer::is_critical_service("rdp"));
        assert!(BlastRadiusAnalyzer::is_critical_service("ssh"));
        assert!(BlastRadiusAnalyzer::is_critical_service("application-default"));
        assert!(BlastRadiusAnalyzer::is_critical_service("tcp-3389"));
    }

    #[test]
    fn test_asset_criticality_multiplier() {
        assert_eq!(AssetCriticality::MissionCritical.multiplier(), 2.5);
        assert_eq!(AssetCriticality::Standard.multiplier(), 1.0);
    }
}
