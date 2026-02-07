// Dominion v2.0 - Enterprise Type Definitions
// Comprehensive TypeScript types for the Dominion device group analyzer

// ============================================================================
// CORE ENUMS
// ============================================================================

export type Priority = 'critical' | 'high' | 'medium' | 'low' | 'info';

export type RecommendationType =
  | 'move_rules_to_parent'
  | 'collapse_device_group'
  | 'split_device_group'
  | 'flatten_hierarchy'
  | 'shadow_rule_detected'
  | 'duplicate_rule'
  | 'overly_permissive_rule'
  | 'unused_rule'
  | 'orphan_rule'
  | 'security_risk'
  | 'compliance_violation'
  | 'best_practice_violation'
  | 'rule_order_optimization'
  | 'excessive_rule_count'
  | 'naming_convention_violation'
  | 'missing_description'
  | 'stale_configuration';

export type RuleSourceType = 'local' | 'inherited' | 'shared' | 'pre_rule' | 'post_rule';

export type HealthStatus = 'healthy' | 'warning' | 'critical' | 'unknown';

export type ComplexityLevel = 'trivial' | 'low' | 'medium' | 'high' | 'very_high';

export type RuleType =
  | 'security'
  | 'nat'
  | 'qos'
  | 'policy_based_forwarding'
  | 'decryption'
  | 'application'
  | 'authentication';

// ============================================================================
// DEVICE GROUP STRUCTURES
// ============================================================================

export interface DeviceInfo {
  serial: string;
  hostname: string | null;
  ip_address: string | null;
  model: string | null;
  sw_version: string | null;
  connected: boolean;
  ha_state: string | null;
}

export interface DeviceGroupNode {
  name: string;
  parent: string | null;
  children: string[];
  devices: DeviceInfo[];
  templates: string[];
  
  // Rule statistics
  total_rules: number;
  pre_rules: number;
  post_rules: number;
  local_rules: number;
  inherited_rules: number;
  shared_rules: number;
  
  // Legacy compatibility
  rule_count?: number;
  
  // Enhanced metrics
  hierarchy_depth: number;
  effective_rules: number;
  rule_complexity_score: number;
  health_status: HealthStatus;
  
  // Metadata
  description: string | null;
  tags: string[];
  last_modified: string | null;
}

// Legacy compatibility - maps to enhanced structure
export interface LegacyDeviceGroupNode {
  name: string;
  parent: string | null;
  children: string[];
  devices: string[];
  templates: string[];
  rule_count: number;
  inherited_rules: number;
  local_rules: number;
  shared_rules: number;
}

// ============================================================================
// RULE STRUCTURES
// ============================================================================

export interface RuleSource {
  type: RuleSourceType;
  from?: string;
  depth?: number;
}

export interface RuleInfo {
  uuid: string;
  name: string;
  device_group: string;
  position: number;
  rule_type: RuleType;
  source: RuleSource;
  
  // Rule configuration
  source_zones: string[];
  destination_zones: string[];
  source_addresses: string[];
  destination_addresses: string[];
  applications: string[];
  services: string[];
  action: string;
  
  // Metadata
  description: string | null;
  tags: string[];
  disabled: boolean;
  log_setting: string | null;
  
  // Analytics
  hit_count: number | null;
  last_hit: string | null;
  created_at: string | null;
  modified_at: string | null;
  
  // Analysis flags
  is_shadowed: boolean;
  is_duplicate: boolean;
  is_overly_permissive: boolean;
  referenced_objects: string[];
  missing_objects: string[];
}

export interface RuleInheritance {
  rule_uuid: string;
  rule_name: string;
  device_group: string;
  source: RuleSourceType;
  inherited_from: string | null;
  inheritance_chain: string[];
  effective_in: string[];
  overridden_by: string[];
}

export interface RuleReference {
  uuid: string;
  name: string;
  device_group: string;
  position: number | null;
}

// ============================================================================
// RECOMMENDATION STRUCTURES
// ============================================================================

export interface RefactorStep {
  order: number;
  action: string;
  target: string;
  parameters: Record<string, unknown>;
  description: string;
}

export interface RefactorPlan {
  action: string;
  steps: RefactorStep[];
  rollback_steps: RefactorStep[];
  validation_checks: string[];
}

export interface EffortEstimate {
  hours_min: number;
  hours_max: number;
  complexity: ComplexityLevel;
}

export interface RiskAssessment {
  level: Priority;
  factors: string[];
  mitigations: string[];
  requires_change_window: boolean;
  requires_peer_review: boolean;
}

export interface Recommendation {
  id: string;
  recommendation_type: RecommendationType;
  priority: Priority;
  category: string;
  
  // Details
  title: string;
  description: string;
  rationale: string;
  expected_benefit: string;
  
  // Affected items
  affected_device_groups: string[];
  affected_rules: RuleReference[];
  
  // Action plan
  refactor_plan: RefactorPlan;
  estimated_effort: EffortEstimate;
  risk_assessment: RiskAssessment;
  
  // Metrics
  impact_score: number;
  confidence_score: number;
  
  // Metadata
  generated_at: string;
  valid_until: string | null;
}

// ============================================================================
// SECURITY STRUCTURES
// ============================================================================

export interface SecurityDimensions {
  least_privilege: number;
  defense_in_depth: number;
  segmentation: number;
  visibility: number;
  compliance: number;
}

export interface SecurityViolation {
  severity: Priority;
  category: string;
  description: string;
  affected_rules: RuleReference[];
  remediation: string;
}

export interface SecurityPosture {
  overall_score: number;
  grade: string;
  dimensions: SecurityDimensions;
  violations: SecurityViolation[];
  strengths: string[];
  weaknesses: string[];
}

// ============================================================================
// METRICS STRUCTURES
// ============================================================================

export interface AnalysisMetrics {
  // Hierarchy metrics
  total_device_groups: number;
  max_hierarchy_depth: number;
  avg_hierarchy_depth: number;
  total_devices: number;
  
  // Rule metrics
  total_rules: number;
  pre_rules: number;
  post_rules: number;
  shared_rules: number;
  unique_rules: number;
  duplicate_rules: number;
  shadowed_rules: number;
  unused_rules: number;
  
  // Inheritance metrics
  inheritance_utilization: number;
  avg_inheritance_depth: number;
  rules_eligible_for_promotion: number;
  
  // Quality metrics
  rules_with_descriptions: number;
  rules_with_logging: number;
  overly_permissive_rules: number;
  
  // Performance metrics
  analysis_duration_ms: number;
  rules_analyzed_per_second: number;
}

export interface AnalysisSummary {
  health_score: number;
  health_status: HealthStatus;
  critical_issues: number;
  high_issues: number;
  medium_issues: number;
  low_issues: number;
  top_recommendations: string[];
  quick_wins: string[];
}

// ============================================================================
// MAIN ANALYSIS RESULT
// ============================================================================

export interface DominionAnalysis {
  tree: DeviceGroupNode[];
  rule_inheritance: RuleInheritance[];
  recommendations: Recommendation[];
  security_posture: SecurityPosture;
  metrics: AnalysisMetrics;
  summary: AnalysisSummary;
  version: string;
  generated_at: string;
  panorama_version: string | null;
  connection_id: string | null;
}

// ============================================================================
// UI STATE TYPES
// ============================================================================

export type TabId = 'tree' | 'recommendations' | 'inheritance' | 'security' | 'metrics';

export interface FilterState {
  priority: Priority | 'all';
  category: string | 'all';
  search: string;
  showResolved: boolean;
}

export interface TreeViewState {
  expandedNodes: Set<string>;
  selectedNode: string | null;
  viewMode: 'tree' | 'flat' | 'grouped';
}

export interface ExportOptions {
  format: 'json' | 'csv' | 'pdf' | 'html';
  includeRecommendations: boolean;
  includeSecurity: boolean;
  includeMetrics: boolean;
  includeRawData: boolean;
}

// ============================================================================
// CHART DATA TYPES
// ============================================================================

export interface PieChartData {
  name: string;
  value: number;
  color: string;
}

export interface BarChartData {
  label: string;
  value: number;
  category?: string;
}

export interface TimeSeriesData {
  timestamp: string;
  value: number;
  label?: string;
}

export interface SecurityRadarData {
  dimension: string;
  value: number;
  fullMark: number;
}

// ============================================================================
// UTILITY TYPES
// ============================================================================

export type SortDirection = 'asc' | 'desc';

export interface SortConfig<T> {
  key: keyof T;
  direction: SortDirection;
}

export interface PaginationState {
  page: number;
  pageSize: number;
  totalItems: number;
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

export const priorityOrder: Record<Priority, number> = {
  critical: 4,
  high: 3,
  medium: 2,
  low: 1,
  info: 0
};

export const priorityColors: Record<Priority, string> = {
  critical: '#ef4444', // red-500
  high: '#f97316',     // orange-500
  medium: '#eab308',   // yellow-500
  low: '#3b82f6',      // blue-500
  info: '#6b7280'      // gray-500
};

export const healthColors: Record<HealthStatus, string> = {
  healthy: '#22c55e',  // green-500
  warning: '#eab308',  // yellow-500
  critical: '#ef4444', // red-500
  unknown: '#6b7280'   // gray-500
};

export const categoryLabels: Record<string, string> = {
  structural: 'Structural Optimization',
  rule_quality: 'Rule Quality',
  security: 'Security',
  performance: 'Performance',
  maintenance: 'Maintenance'
};

export function formatPriority(priority: Priority): string {
  return priority.charAt(0).toUpperCase() + priority.slice(1);
}

export function formatComplexity(complexity: ComplexityLevel): string {
  return complexity.split('_').map(w => w.charAt(0).toUpperCase() + w.slice(1)).join(' ');
}

export function formatHealthStatus(status: HealthStatus): string {
  return status.charAt(0).toUpperCase() + status.slice(1);
}

export function getHealthIcon(status: HealthStatus): string {
  switch (status) {
    case 'healthy': return '✓';
    case 'warning': return '⚠';
    case 'critical': return '✗';
    default: return '?';
  }
}

export function calculateHealthPercentage(score: number): number {
  return Math.round(score * 100);
}

export function getGradeColor(grade: string): string {
  switch (grade) {
    case 'A': return '#22c55e';
    case 'B': return '#84cc16';
    case 'C': return '#eab308';
    case 'D': return '#f97316';
    case 'F': return '#ef4444';
    default: return '#6b7280';
  }
}

// Convert legacy node format to enhanced format
export function convertLegacyNode(legacy: LegacyDeviceGroupNode): DeviceGroupNode {
  return {
    name: legacy.name,
    parent: legacy.parent,
    children: legacy.children,
    devices: legacy.devices.map(serial => ({
      serial,
      hostname: null,
      ip_address: null,
      model: null,
      sw_version: null,
      connected: true,
      ha_state: null
    })),
    templates: legacy.templates,
    total_rules: legacy.rule_count,
    pre_rules: 0,
    post_rules: 0,
    local_rules: legacy.local_rules,
    inherited_rules: legacy.inherited_rules,
    shared_rules: legacy.shared_rules,
    hierarchy_depth: 0,
    effective_rules: legacy.rule_count,
    rule_complexity_score: 0,
    health_status: 'unknown',
    description: null,
    tags: [],
    last_modified: null
  };
}

