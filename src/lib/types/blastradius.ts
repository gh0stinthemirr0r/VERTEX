// Blast Radius TypeScript Types
// Mirrors the Rust backend structures for type safety

export type RiskSeverity = 'critical' | 'high' | 'medium' | 'low' | 'info';

export type AssetCriticality = 'mission_critical' | 'business_critical' | 'important' | 'standard' | 'unknown';

export type ComplianceStatus = 'compliant' | 'partially_compliant' | 'non_compliant' | 'not_applicable';

export type NodeType = 'origin' | 'policy_reachable' | 'routing_reachable' | 'isolated' | 'external';

export type EdgeType = 'policy' | 'routing' | 'implicit';

export type LateralMovementPotential = 'critical' | 'high' | 'medium' | 'low' | 'minimal';

export type RecommendationCategory = 
  | 'zone_isolation'
  | 'security_profile'
  | 'service_restriction'
  | 'access_control'
  | 'logging'
  | 'compliance'
  | 'architecture';

export type EffortEstimate = 'minimal' | 'low' | 'medium' | 'high' | 'significant';

export interface SecurityProfiles {
  antivirus?: string;
  anti_spyware?: string;
  vulnerability?: string;
  url_filtering?: string;
  file_blocking?: string;
  wildfire?: string;
  data_filtering?: string;
}

export interface RiskFactor {
  category: string;
  description: string;
  points: number;
  severity: RiskSeverity;
}

export interface MitreAttackTechnique {
  id: string;
  name: string;
  tactic: string;
  description: string;
  mitigation_ids: string[];
}

export interface ComplianceFinding {
  framework: string;
  control_id: string;
  control_name: string;
  status: ComplianceStatus;
  gap_description?: string;
  remediation_priority: RiskSeverity;
}

export interface ZoneEdge {
  id: string;
  from_zone: string;
  to_zone: string;
  rule_name: string;
  rule_uuid?: string;
  rule_position: number;
  services: string[];
  applications: string[];
  source_addresses: string[];
  destination_addresses: string[];
  action: string;
  has_security_profile: boolean;
  security_profiles: SecurityProfiles;
  logging_enabled: boolean;
  schedule?: string;
  disabled: boolean;
  risk_score: number;
  risk_factors: RiskFactor[];
  mitre_techniques: string[];
}

export interface AttackPathRule {
  rule_name: string;
  from_zone: string;
  to_zone: string;
  services: string[];
  applications: string[];
  risk_contribution: number;
  has_security_profile: boolean;
}

export interface LateralMovementAssessment {
  potential: LateralMovementPotential;
  techniques: string[];
  enabling_services: string[];
  risk_factors: string[];
}

export interface TimeEstimate {
  minimum_minutes: number;
  expected_minutes: number;
  maximum_minutes: number;
  confidence: number;
  factors: string[];
}

export interface ChokePoint {
  zone: string;
  rule_name: string;
  impact_if_blocked: number;
  paths_affected: number;
  recommendation: string;
}

export interface AttackPath {
  id: string;
  path: string[];
  path_length: number;
  rules: string[];
  rule_details: AttackPathRule[];
  total_risk: number;
  risk_severity: RiskSeverity;
  critical_services: string[];
  exposed_protocols: string[];
  mitre_techniques: MitreAttackTechnique[];
  lateral_movement_potential: LateralMovementAssessment;
  time_to_compromise_estimate: TimeEstimate;
  choke_points: ChokePoint[];
}

export interface ReachableZone {
  zone: string;
  risk_score: number;
  risk_severity: RiskSeverity;
  path_count: number;
  shortest_path_length: number;
  critical_rules: string[];
  exposed_services: string[];
  asset_criticality: AssetCriticality;
  data_classification?: string;
  compliance_scope: string[];
  first_hop_rules: string[];
  attack_surface_score: number;
}

export interface NodeMetadata {
  path_count: number;
  critical_services_count: number;
  asset_criticality: AssetCriticality;
  compliance_frameworks: string[];
}

export interface GraphNode {
  id: string;
  label: string;
  zone: string;
  risk_score: number;
  risk_severity: RiskSeverity;
  node_type: NodeType;
  size: number;
  color: string;
  metadata: NodeMetadata;
}

export interface GraphEdge {
  id: string;
  from: string;
  to: string;
  label: string;
  rules: string[];
  edge_type: EdgeType;
  risk_score: number;
  width: number;
  color: string;
  animated: boolean;
}

export interface GraphCluster {
  id: string;
  label: string;
  nodes: string[];
  risk_level: RiskSeverity;
}

export interface LayoutHints {
  suggested_layout: string;
  hierarchical_root?: string;
  cluster_by?: string;
}

export interface GraphData {
  nodes: GraphNode[];
  edges: GraphEdge[];
  clusters: GraphCluster[];
  layout_hints: LayoutHints;
}

export interface HardeningRecommendation {
  id: string;
  priority: number;
  severity: RiskSeverity;
  category: RecommendationCategory;
  title: string;
  description: string;
  affected_rules: string[];
  affected_zones: string[];
  risk_reduction: number;
  effort_estimate: EffortEstimate;
  implementation_steps: string[];
  references: string[];
  compliance_impact: string[];
}

export interface RiskBreakdown {
  policy_risk: number;
  routing_risk: number;
  service_exposure_risk: number;
  lateral_movement_risk: number;
  compliance_risk: number;
  weighted_total: number;
}

export interface MitreCoverage {
  techniques_identified: MitreAttackTechnique[];
  tactics_involved: string[];
  coverage_percentage: number;
  high_risk_techniques: string[];
}

export interface ExecutiveSummary {
  headline: string;
  risk_statement: string;
  key_findings: string[];
  immediate_actions: string[];
  business_impact: string;
}

export interface AnalysisMetrics {
  total_rules_analyzed: number;
  allow_rules_count: number;
  deny_rules_count: number;
  disabled_rules_count: number;
  rules_without_profiles: number;
  rules_with_any_service: number;
  rules_with_any_app: number;
  unique_zones_count: number;
  edge_count: number;
  analysis_duration_ms: number;
}

export interface BlastRadiusResult {
  simulation_id: string;
  origin_zone: string;
  origin_ip_set?: string;
  origin_app_set?: string;
  analysis_timestamp: string;
  
  // Risk Assessment
  total_risk_score: number;
  risk_severity: RiskSeverity;
  risk_breakdown: RiskBreakdown;
  
  // Reachability
  reachable_segments: ReachableZone[];
  routing_reachable_segments: ReachableZone[];
  unreachable_zones: string[];
  total_reachable_count: number;
  
  // Attack Paths
  attack_paths: AttackPath[];
  critical_paths: AttackPath[];
  choke_points: ChokePoint[];
  
  // Compliance
  compliance_findings: ComplianceFinding[];
  mitre_coverage: MitreCoverage;
  
  // Recommendations
  recommendations: HardeningRecommendation[];
  quick_wins: HardeningRecommendation[];
  
  // Visualization
  graph_data: GraphData;
  
  // Metrics
  metrics: AnalysisMetrics;
  
  // Executive Summary
  executive_summary: ExecutiveSummary;
  
  // Legacy compatibility
  risk_score?: number;
  generated_at?: string;
}

export interface BlastRadiusRequest {
  origin: {
    zone: string;
    ip_set?: string;
    app_set?: string;
  };
  options?: {
    max_path_depth?: number;
    include_routing?: boolean;
    include_compliance?: boolean;
    compliance_frameworks?: string[];
    asset_criticality?: Record<string, string>;
    device_group?: string;
  };
}

// RFC1918 CIDR blocks helper
export const RFC1918_CIDR_BLOCKS = [
  '10.0.0.0/8',      // 10.0.0.0 to 10.255.255.255
  '172.16.0.0/12',   // 172.16.0.0 to 172.31.255.255
  '192.168.0.0/16',  // 192.168.0.0 to 192.168.255.255
] as const;

export function expandRfc1918CidrBlocks(ipSet?: string): string[] {
  if (!ipSet) return [];
  
  const ipSetLower = ipSet.toLowerCase();
  const containsRfc1918 = 
    ipSetLower.includes('10.0.0.0') ||
    ipSetLower.includes('172.16.0.0') ||
    ipSetLower.includes('192.168.0.0') ||
    ipSetLower.includes('rfc1918') ||
    ipSetLower.includes('private');
  
  if (containsRfc1918) {
    return [...RFC1918_CIDR_BLOCKS];
  }
  
  return [ipSet];
}

