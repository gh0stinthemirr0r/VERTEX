// =============================================================================
// Policy Hygiene Enterprise Types
// Version: 2.0.0
// Description: Comprehensive TypeScript type definitions for policy hygiene
// =============================================================================

// =============================================================================
// Severity and Classification Types
// =============================================================================

export type Severity = 'critical' | 'high' | 'medium' | 'low' | 'info';

export type Recommendation = 
  | 'delete' 
  | 'disable' 
  | 'review' 
  | 'merge' 
  | 'refactor' 
  | 'monitor' 
  | 'approve';

export type AnalysisType = 
  | 'overlap' 
  | 'unused' 
  | 'lint' 
  | 'lifecycle' 
  | 'compliance' 
  | 'tags' 
  | 'all';

export type AnalysisPhase =
  | 'initializing'
  | 'loading_rules'
  | 'resolving_groups'
  | 'analyzing_overlap'
  | 'analyzing_unused'
  | 'analyzing_lint'
  | 'analyzing_lifecycle'
  | 'analyzing_compliance'
  | 'generating_reports'
  | 'finalizing'
  | 'complete'
  | 'failed';

export type OverlapType = 
  | 'full_shadow' 
  | 'partial_overlap' 
  | 'redundant' 
  | 'conflict' 
  | 'subset';

export type ColdClassification = 
  | 'zero_day' 
  | 'dead_rule' 
  | 'stale' 
  | 'low_activity' 
  | 'newly_cold' 
  | 'protected';

export type LintCategory = 
  | 'naming' 
  | 'security' 
  | 'best_practice' 
  | 'compliance' 
  | 'performance' 
  | 'documentation' 
  | 'duplicate' 
  | 'contradiction' 
  | 'configuration';

export type LifecycleReason = 
  | 'temp_tag_stale' 
  | 'test_tag_stale' 
  | 'expired_rule' 
  | 'expiring_rule' 
  | 'recent_creation' 
  | 'no_owner' 
  | 'no_ticket_ref' 
  | 'aged_rule' 
  | 'zero_hits' 
  | 'orphaned' 
  | 'protected';

export type TagClassification = 
  | 'STANDARD' 
  | 'TEMP' 
  | 'TEST' 
  | 'OWNER' 
  | 'TICKET' 
  | 'EXPIRATION' 
  | 'COMPLIANCE' 
  | 'CUSTOM' 
  | 'UNKNOWN';

export type SecurityDebtGrade = 'A' | 'B' | 'C' | 'D' | 'F';

export type TrendDirection = 'improving' | 'stable' | 'degrading';

export type RemediationActionType = 
  | 'disable_rule' 
  | 'delete_rule' 
  | 'modify_rule' 
  | 'merge_rules' 
  | 'reorder_rule' 
  | 'add_tag' 
  | 'remove_tag' 
  | 'update_description';

export type RemediationStatus = 
  | 'draft' 
  | 'pending' 
  | 'approved' 
  | 'in_progress' 
  | 'completed' 
  | 'failed' 
  | 'cancelled';

// =============================================================================
// Configuration Types
// =============================================================================

export interface HygieneConfig {
  cold_policy: ColdPolicy;
  lint_config: LintConfig;
  overlap_config: OverlapConfig;
  lifecycle_config: LifecycleConfig;
  compliance_config: ComplianceConfig;
  performance_config: PerformanceConfig;
}

export interface ColdPolicy {
  disable_days: number;
  delete_days: number;
  warning_days: number;
  exclude_tags: string[];
  exclude_name_re: string;
  exclude_actions: string[];
  min_rule_age_days: number;
  low_hit_threshold: number;
  detect_zero_day_rules: boolean;
}

export interface LintConfig {
  name_regex: string;
  require_owner_tag: boolean;
  require_intent_tag: boolean;
  require_expiration_on_temp: boolean;
  require_ticket_reference: boolean;
  allow_any_service_tags: string[];
  forbid_any_app_on_allow: boolean;
  forbid_any_service_on_allow: boolean;
  forbid_any_src_on_allow: boolean;
  forbid_any_dst_on_allow: boolean;
  max_sources_per_rule: number | null;
  max_destinations_per_rule: number | null;
  detect_duplicates: boolean;
  detect_contradictions: boolean;
  warn_disabled_rules: boolean;
  warn_no_logging_on_allow: boolean;
  custom_rules: Record<string, CustomLintRule>;
}

export interface CustomLintRule {
  code: string;
  severity: Severity;
  message: string;
  condition: LintCondition;
  fix_hint?: string;
}

export interface LintCondition {
  type: 'NameMatches' | 'TagMissing' | 'TagPresent' | 'FieldContains' | 'And' | 'Or' | 'Not';
  pattern?: string;
  tag_pattern?: string;
  field?: string;
  value?: string;
  conditions?: LintCondition[];
  condition?: LintCondition;
}

export interface OverlapConfig {
  detect_partial_overlap: boolean;
  min_overlap_threshold: number;
  detect_redundancy: boolean;
  detect_conflicts: boolean;
  max_rule_pairs: number;
  skip_disabled_rules: boolean;
  use_hit_data_for_impact: boolean;
  recency_weight: number;
  volume_weight: number;
}

export interface LifecycleConfig {
  temp_tag_patterns: string[];
  test_tag_patterns: string[];
  protected_tag_patterns: string[];
  temp_rule_stale_days: number;
  test_rule_stale_days: number;
  enable_age_priority: boolean;
  enable_hit_priority: boolean;
  age_priority_thresholds: AgePriorityThresholds;
}

export interface AgePriorityThresholds {
  critical: number;
  high: number;
  medium: number;
}

export interface ComplianceConfig {
  enable_pci_dss: boolean;
  enable_hipaa: boolean;
  enable_sox: boolean;
  enable_nist: boolean;
  enable_cis: boolean;
  custom_frameworks: ComplianceFramework[];
}

export interface ComplianceFramework {
  id: string;
  name: string;
  version: string;
  rules: ComplianceRule[];
}

export interface ComplianceRule {
  id: string;
  control_id: string;
  description: string;
  severity: Severity;
  check_type: ComplianceCheckType;
}

export interface ComplianceCheckType {
  type: string;
  pattern?: string;
  from?: string;
  to?: string;
  days?: number;
  expression?: string;
}

export interface PerformanceConfig {
  max_threads: number;
  batch_size: number;
  incremental_analysis: boolean;
  group_cache_ttl_secs: number;
  max_rules_per_run: number;
  stream_progress: boolean;
  progress_interval_ms: number;
}

// =============================================================================
// Report Types
// =============================================================================

export interface HygieneReports {
  overlap: OverlapReport[];
  unused: UnusedReport[];
  lint: LintReport[];
  lifecycle: LifecycleReport[];
  compliance: ComplianceReport[];
}

export interface OverlapReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  shadowed_rule: string;
  shadowed_pos: number;
  shadowed_uuid?: string;
  shadowed_action: string;
  by_rule: string;
  by_pos: number;
  by_uuid?: string;
  by_action: string;
  overlap_type: OverlapType;
  dims: OverlapDimension[];
  overlap_percentage: number;
  impact_score: number;
  estimated_affected_traffic?: number;
  why: string;
  details: OverlapDetails;
  recommendation: Recommendation;
  auto_fix_available: boolean;
}

export interface OverlapDimension {
  dimension: string;
  overlap_type: DimensionOverlapType;
  self_values: string[];
  other_values: string[];
}

export type DimensionOverlapType = 
  | 'identical' 
  | 'self_contains_other' 
  | 'other_contains_self' 
  | 'overlapping' 
  | 'disjoint';

export interface OverlapDetails {
  zones_overlap: boolean;
  src_overlap: boolean;
  dst_overlap: boolean;
  services_overlap: boolean;
  apps_overlap: boolean;
  users_overlap: boolean;
  categories_overlap: boolean;
  schedule_conflict: boolean;
  action_differs: boolean;
}

export interface UnusedReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  rule_name: string;
  rule_uuid?: string;
  rule_pos?: number;
  last_hit?: string;
  days_cold: number;
  hit_count: number;
  avg_daily_hits?: number;
  action: string;
  disabled: boolean;
  tags: string[];
  created_at?: string;
  rule_age_days?: number;
  cold_classification: ColdClassification;
  suggest: Recommendation;
  confidence: number;
  reason: string;
  related_rules: string[];
}

export interface LintReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  rule_name: string;
  rule_uuid?: string;
  rule_pos?: number;
  code: string;
  category: LintCategory;
  severity: Severity;
  message: string;
  fix_hint?: string;
  affected_fields: string[];
  current_values: string[];
  suggested_values: string[];
  auto_fix_available: boolean;
  compliance_violations: string[];
  remediation_effort_minutes?: number;
}

export interface LifecycleReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  rule_name: string;
  rule_uuid?: string;
  rule_pos: number;
  tags: string[];
  reason: LifecycleReason;
  priority: Severity;
  message: string;
  created_at?: string;
  days_old?: number;
  expires_at?: string;
  days_to_expiration?: number;
  hit_count?: number;
  last_hit?: string;
  owner?: string;
  ticket_ref?: string;
  recommendation: Recommendation;
  related_rules: string[];
}

export interface ComplianceReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  rule_name: string;
  rule_uuid?: string;
  rule_pos?: number;
  framework_id: string;
  control_id: string;
  severity: Severity;
  message: string;
  remediation: string;
  evidence: string[];
  affected_fields: string[];
}

// =============================================================================
// Summary and Statistics Types
// =============================================================================

export interface HygieneSummary {
  device_id: number;
  scope: string;
  device_group: string;
  generated_at: string;
  analysis_duration_ms: number;
  overlap_count: number;
  unused_count: number;
  lint_count: number;
  lifecycle_count: number;
  compliance_count: number;
  density_count?: number;
  total_rule_count: number;
  enabled_rule_count: number;
  disabled_rule_count: number;
  severity_breakdown: SeverityBreakdown;
  health_scores: HealthScores;
  trend?: TrendData;
  top_issues: TopIssue[];
}

export interface SeverityBreakdown {
  critical: number;
  high: number;
  medium: number;
  low: number;
  info: number;
}

export interface HealthScores {
  overall: number;
  shadow_health: number;
  usage_health: number;
  lint_health: number;
  lifecycle_health: number;
  compliance_health: number;
  security_health: number;
}

export interface TrendData {
  previous_run: string;
  overlap_delta: number;
  unused_delta: number;
  lint_delta: number;
  lifecycle_delta: number;
  overall_health_delta: number;
  trend_direction: TrendDirection;
}

export interface TopIssue {
  category: string;
  severity: Severity;
  count: number;
  message: string;
  example_rule?: string;
}

// =============================================================================
// Progress Types
// =============================================================================

export interface HygieneProgress {
  device_group: string;
  scope: string;
  phase: AnalysisPhase;
  step: string;
  pct: number;
  rules_processed: number;
  total_rules: number;
  current_analysis?: AnalysisType | null;
  elapsed_ms: number;
  estimated_remaining_ms?: number | null;
}

// =============================================================================
// Tag Types
// =============================================================================

export interface TagCatalogEntry {
  tag_name: string;
  frequency: number;
  usage_locations: TagUsage[];
  classification: TagClassification;
  first_seen?: string;
  last_seen?: string;
  color?: string;
  comment?: string;
  suggested_action?: TagAction;
}

export interface TagUsage {
  object_type: string;
  object_name: string;
  scope: string;
}

export interface TagAction {
  action: string;
  reason: string;
  target?: string;
}

// =============================================================================
// Remediation Types
// =============================================================================

export interface RemediationPlan {
  id: string;
  created_at: string;
  device_group: string;
  scope: string;
  actions: RemediationAction[];
  status: RemediationStatus;
  estimated_impact: RemediationImpact;
}

export interface RemediationAction {
  id: string;
  rule_name: string;
  action_type: RemediationActionType;
  reason: string;
  priority: number;
  dependencies: string[];
  rollback_available: boolean;
}

export interface RemediationImpact {
  rules_affected: number;
  estimated_risk_reduction: number;
  estimated_time_minutes: number;
  requires_commit: boolean;
  requires_push: boolean;
}

// =============================================================================
// Policy Density Types
// =============================================================================

export interface PolicyDensityResult {
  device_group: string;
  scope: string;
  generated_at: string;
  total_rules: number;
  enabled_rules: number;
  disabled_rules: number;
  unique_address_objects: number;
  total_address_references: number;
  unique_service_objects: number;
  total_service_references: number;
  object_reuse_ratio: number;
  unused_ratio: number;
  overlap_density: number;
  lint_violation_rate: number;
  avg_conditions_per_rule: number;
  max_conditions_per_rule: number;
  avg_objects_per_rule: number;
  complexity_index: number;
  security_debt_score: number;
  security_debt_grade: SecurityDebtGrade;
  top_recommendations: string[];
}

// =============================================================================
// API Request/Response Types
// =============================================================================

export interface HygieneRequest {
  device_id: number;
  device_group: string;
  scope: string;
  config?: HygieneConfig;
  analysis_types?: AnalysisType[];
  incremental: boolean;
}

export interface HygieneResponse {
  summary: HygieneSummary;
  reports: HygieneReports;
  unique_tags: TagCatalogEntry[];
  warnings: string[];
}

// =============================================================================
// UI State Types
// =============================================================================

export type HygieneTab = 
  | 'overview' 
  | 'overlap' 
  | 'unused' 
  | 'lint' 
  | 'lifecycle' 
  | 'compliance' 
  | 'tags' 
  | 'density' 
  | 'settings';

export interface TabDefinition {
  id: HygieneTab;
  label: string;
  icon: any;
  badge?: number;
  badgeColor?: string;
}

export interface ChartDataPoint {
  label: string;
  value: number;
  color?: string;
}

export interface TimeSeriesDataPoint {
  timestamp: string;
  value: number;
  label?: string;
}

// =============================================================================
// Export Backward Compatibility Aliases
// =============================================================================

// Legacy type names for backward compatibility
export type HygieneKind = HygieneTab;
export type { OverlapReport as ShadowReport };
export type { UnusedReport as ColdReport };

