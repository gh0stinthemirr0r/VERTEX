// Policy Forge - Enterprise-Grade Type Definitions
// Comprehensive type system for rule transformation operations

import type { Platform } from '$lib/types/platform';

// ============================================================================
// Core Rule Types
// ============================================================================

export interface SecurityRule {
  uuid: string;
  name: string;
  description?: string;
  position: number;
  location: 'pre-rulebase' | 'post-rulebase';
  deviceGroup: string;
  
  // Rule matching criteria
  sourceZones: string[];
  destinationZones: string[];
  sourceAddresses: string[];
  destinationAddresses: string[];
  sourceUsers: string[];
  services: string[];
  applications: string[];
  
  // Rule action and settings
  action: RuleAction;
  disabled: boolean;
  logSetting?: string;
  logStart: boolean;
  logEnd: boolean;
  
  // Metadata
  tags: string[];
  groupTag?: string;
  schedule?: string;
  profileSetting?: SecurityProfile;
  
  // Audit fields
  createdAt?: string;
  modifiedAt?: string;
  createdBy?: string;
  modifiedBy?: string;
  
  // Analytics
  hitCount?: number;
  lastHitAt?: string;
  bytesMatched?: number;
  sessionsMatched?: number;
}

export type RuleAction = 'allow' | 'deny' | 'drop' | 'reset-client' | 'reset-server' | 'reset-both';

export interface SecurityProfile {
  type: 'group' | 'profiles';
  group?: string;
  virus?: string;
  spyware?: string;
  vulnerability?: string;
  urlFiltering?: string;
  fileBlocking?: string;
  dataFiltering?: string;
  wildfire?: string;
}

// ============================================================================
// Transformation Types
// ============================================================================

export type TransformationType = 
  | 'merge'
  | 'split'
  | 'split_by_service'
  | 'split_by_application'
  | 'split_by_zone'
  | 'tighten_cidrs'
  | 'standardize_logging'
  | 'normalize_naming'
  | 'add_tags'
  | 'remove_tags'
  | 'set_profile'
  | 'enable_rule'
  | 'disable_rule'
  | 'decommission'
  | 'clone'
  | 'reorder'
  | 'convert_to_group'
  | 'expand_group'
  | 'optimize_shadowed'
  | 'consolidate_addresses'
  | 'apply_template';

export type TransformationStatus = 
  | 'pending'
  | 'validating'
  | 'validated'
  | 'validation_failed'
  | 'applying'
  | 'applied'
  | 'failed'
  | 'rolled_back'
  | 'pending_approval'
  | 'approved'
  | 'rejected';

export interface TransformationBase {
  id: string;
  type: TransformationType;
  status: TransformationStatus;
  createdAt: string;
  createdBy: string;
  modifiedAt?: string;
  modifiedBy?: string;
  description?: string;
  priority: number;
  dependencies: string[];
  
  // Validation results
  validationErrors: ValidationError[];
  validationWarnings: ValidationWarning[];
  
  // Execution metadata
  executedAt?: string;
  executedBy?: string;
  executionDuration?: number;
  rollbackAvailable: boolean;
}

export interface MergeTransformation extends TransformationBase {
  type: 'merge';
  sourceRules: RuleReference[];
  targetRule: Partial<SecurityRule>;
  mergeStrategy: MergeStrategy;
}

export interface SplitTransformation extends TransformationBase {
  type: 'split' | 'split_by_service' | 'split_by_application' | 'split_by_zone';
  sourceRule: RuleReference;
  targetRules: Partial<SecurityRule>[];
  splitCriteria: SplitCriteria;
}

export interface ModifyTransformation extends TransformationBase {
  type: 'tighten_cidrs' | 'standardize_logging' | 'normalize_naming' | 'add_tags' | 'remove_tags' | 'set_profile' | 'enable_rule' | 'disable_rule';
  sourceRule: RuleReference;
  modifications: RuleModification[];
}

export interface DecommissionTransformation extends TransformationBase {
  type: 'decommission';
  sourceRule: RuleReference;
  reason: string;
  retainAuditDays: number;
  archiveRule: boolean;
}

export interface CloneTransformation extends TransformationBase {
  type: 'clone';
  sourceRule: RuleReference;
  targetRule: Partial<SecurityRule>;
  targetDeviceGroup?: string;
  targetLocation?: 'pre-rulebase' | 'post-rulebase';
}

export interface ReorderTransformation extends TransformationBase {
  type: 'reorder';
  sourceRule: RuleReference;
  targetPosition: number;
  relativeTo?: RuleReference;
  placement: 'before' | 'after' | 'absolute';
}

export interface TemplateTransformation extends TransformationBase {
  type: 'apply_template';
  templateId: string;
  templateName: string;
  sourceRules: RuleReference[];
  templateParameters: Record<string, unknown>;
}

export type Transformation = 
  | MergeTransformation 
  | SplitTransformation 
  | ModifyTransformation 
  | DecommissionTransformation
  | CloneTransformation
  | ReorderTransformation
  | TemplateTransformation;

// ============================================================================
// Supporting Types
// ============================================================================

export interface RuleReference {
  uuid: string;
  name: string;
  position: number;
  location: 'pre-rulebase' | 'post-rulebase';
  deviceGroup: string;
}

export interface MergeStrategy {
  namePattern: 'first' | 'concat' | 'custom';
  customName?: string;
  descriptionPattern: 'merge' | 'first' | 'custom';
  customDescription?: string;
  addressHandling: 'union' | 'intersection' | 'smart';
  serviceHandling: 'union' | 'intersection';
  applicationHandling: 'union' | 'any';
  tagHandling: 'union' | 'intersection' | 'none';
  preservePosition: 'first' | 'last' | 'custom';
  customPosition?: number;
  actionConflictResolution: 'allow' | 'deny' | 'most_restrictive' | 'least_restrictive';
}

export interface SplitCriteria {
  splitBy: 'service' | 'application' | 'source_zone' | 'destination_zone' | 'source_address' | 'destination_address';
  namingPattern: string;
  preserveOriginal: boolean;
  groupResults: boolean;
  groupName?: string;
}

export interface RuleModification {
  field: keyof SecurityRule | string;
  operation: 'set' | 'add' | 'remove' | 'clear' | 'transform';
  value?: unknown;
  transformer?: string;
}

export interface ValidationError {
  code: string;
  message: string;
  severity: 'error';
  field?: string;
  ruleId?: string;
  suggestion?: string;
}

export interface ValidationWarning {
  code: string;
  message: string;
  severity: 'warning';
  field?: string;
  ruleId?: string;
  suggestion?: string;
}

// ============================================================================
// Transformation Set (Batch Operations)
// ============================================================================

export interface TransformationSet {
  id: string;
  name: string;
  description?: string;
  deviceGroup: string;
  location: 'pre-rulebase' | 'post-rulebase';
  
  transformations: Transformation[];
  status: TransformationSetStatus;
  
  // Metadata
  createdAt: string;
  createdBy: string;
  modifiedAt?: string;
  modifiedBy?: string;
  
  // Approval workflow
  requiresApproval: boolean;
  approvalStatus?: ApprovalStatus;
  approvedBy?: string;
  approvedAt?: string;
  rejectionReason?: string;
  
  // Execution
  scheduledFor?: string;
  executedAt?: string;
  executionResult?: ExecutionResult;
  
  // Rollback
  rollbackAvailable: boolean;
  rollbackDeadline?: string;
  originalState?: TransformationSetSnapshot;
}

export type TransformationSetStatus = 
  | 'draft'
  | 'validating'
  | 'validated'
  | 'pending_approval'
  | 'approved'
  | 'rejected'
  | 'scheduled'
  | 'executing'
  | 'completed'
  | 'failed'
  | 'rolled_back'
  | 'archived';

export interface ApprovalStatus {
  required: boolean;
  requiredApprovers: number;
  currentApprovers: ApproverRecord[];
  threshold: number;
}

export interface ApproverRecord {
  userId: string;
  username: string;
  decision: 'approved' | 'rejected' | 'pending';
  timestamp?: string;
  comment?: string;
}

export interface ExecutionResult {
  success: boolean;
  transformationsApplied: number;
  transformationsFailed: number;
  errors: ExecutionError[];
  warnings: string[];
  duration: number;
  commitId?: string;
}

export interface ExecutionError {
  transformationId: string;
  code: string;
  message: string;
  recoverable: boolean;
  details?: Record<string, unknown>;
}

export interface TransformationSetSnapshot {
  id: string;
  capturedAt: string;
  rules: SecurityRule[];
  checksum: string;
}

// ============================================================================
// Simulation and Impact Analysis
// ============================================================================

export interface SimulationRequest {
  transformationSetId: string;
  options: SimulationOptions;
}

export interface SimulationOptions {
  analyzeImpact: boolean;
  detectConflicts: boolean;
  validateSyntax: boolean;
  checkShadowing: boolean;
  estimatePerformance: boolean;
  trafficSampleSize?: number;
}

export interface SimulationResult {
  id: string;
  transformationSetId: string;
  simulatedAt: string;
  duration: number;
  
  summary: SimulationSummary;
  impactAnalysis?: ImpactAnalysis;
  conflictReport?: ConflictReport;
  shadowingReport?: ShadowingReport;
  performanceEstimate?: PerformanceEstimate;
  
  validationErrors: ValidationError[];
  validationWarnings: ValidationWarning[];
  
  recommendation: SimulationRecommendation;
}

export interface SimulationSummary {
  totalRulesBefore: number;
  totalRulesAfter: number;
  rulesAdded: number;
  rulesModified: number;
  rulesRemoved: number;
  estimatedChangeComplexity: 'low' | 'medium' | 'high' | 'critical';
}

export interface ImpactAnalysis {
  affectedTrafficEstimate: number;
  affectedZones: string[];
  affectedApplications: string[];
  potentialDisruptions: DisruptionRisk[];
  rollbackComplexity: 'simple' | 'moderate' | 'complex';
}

export interface DisruptionRisk {
  severity: 'low' | 'medium' | 'high' | 'critical';
  description: string;
  affectedRules: string[];
  mitigationSuggestion?: string;
}

export interface ConflictReport {
  hasConflicts: boolean;
  conflicts: RuleConflict[];
}

export interface RuleConflict {
  type: 'overlap' | 'contradiction' | 'redundancy' | 'ordering';
  severity: 'warning' | 'error';
  rules: RuleReference[];
  description: string;
  resolution?: string;
}

export interface ShadowingReport {
  hasShadowing: boolean;
  shadowedRules: ShadowedRule[];
}

export interface ShadowedRule {
  rule: RuleReference;
  shadowedBy: RuleReference[];
  coveragePercentage: number;
  recommendation: string;
}

export interface PerformanceEstimate {
  lookupTimeChange: number;
  memoryImpact: number;
  sessionCapacityImpact: number;
  recommendations: string[];
}

export type SimulationRecommendation = 
  | 'proceed'
  | 'proceed_with_caution'
  | 'review_required'
  | 'not_recommended'
  | 'blocked';

// ============================================================================
// Diff and Preview
// ============================================================================

export interface DiffResult {
  id: string;
  generatedAt: string;
  transformationSetId: string;
  
  added: DiffEntry[];
  modified: DiffModification[];
  removed: DiffEntry[];
  reordered: DiffReorder[];
  
  xmlDiff?: string;
  humanReadableSummary: string;
}

export interface DiffEntry {
  rule: Partial<SecurityRule>;
  position: number;
  location: 'pre-rulebase' | 'post-rulebase';
}

export interface DiffModification {
  before: Partial<SecurityRule>;
  after: Partial<SecurityRule>;
  changes: FieldChange[];
}

export interface FieldChange {
  field: string;
  oldValue: unknown;
  newValue: unknown;
  changeType: 'added' | 'removed' | 'modified';
}

export interface DiffReorder {
  rule: RuleReference;
  fromPosition: number;
  toPosition: number;
}

// ============================================================================
// Templates
// ============================================================================

export interface TransformationTemplate {
  id: string;
  name: string;
  description?: string;
  category: TemplateCategory;
  
  transformationType: TransformationType;
  defaultParameters: Record<string, unknown>;
  parameterSchema: ParameterSchema[];
  
  applicableTo: RuleFilter;
  
  createdAt: string;
  createdBy: string;
  isBuiltIn: boolean;
  isPublic: boolean;
  usageCount: number;
}

export type TemplateCategory = 
  | 'optimization'
  | 'compliance'
  | 'security_hardening'
  | 'cleanup'
  | 'migration'
  | 'standardization'
  | 'custom';

export interface ParameterSchema {
  name: string;
  type: 'string' | 'number' | 'boolean' | 'array' | 'object' | 'select';
  required: boolean;
  default?: unknown;
  options?: { value: unknown; label: string }[];
  validation?: string;
  description?: string;
}

export interface RuleFilter {
  locations?: ('pre-rulebase' | 'post-rulebase')[];
  deviceGroups?: string[];
  actions?: RuleAction[];
  tagPatterns?: string[];
  namePatterns?: string[];
  hasProfile?: boolean;
  isDisabled?: boolean;
  minHitCount?: number;
  maxHitCount?: number;
  lastHitBefore?: string;
  lastHitAfter?: string;
}

// ============================================================================
// Audit and History
// ============================================================================

export interface TransformationAuditEntry {
  id: string;
  timestamp: string;
  userId: string;
  username: string;
  action: AuditAction;
  
  transformationSetId?: string;
  transformationId?: string;
  
  details: Record<string, unknown>;
  ipAddress?: string;
  userAgent?: string;
  
  result: 'success' | 'failure';
  errorMessage?: string;
}

export type AuditAction = 
  | 'create_set'
  | 'update_set'
  | 'delete_set'
  | 'add_transformation'
  | 'remove_transformation'
  | 'validate'
  | 'simulate'
  | 'request_approval'
  | 'approve'
  | 'reject'
  | 'execute'
  | 'rollback'
  | 'archive'
  | 'export'
  | 'import';

// ============================================================================
// API Request/Response Types
// ============================================================================

export interface CreateTransformationSetRequest {
  name: string;
  description?: string;
  deviceGroup: string;
  location: 'pre-rulebase' | 'post-rulebase';
  transformations?: Transformation[];
  requiresApproval?: boolean;
}

export interface UpdateTransformationSetRequest {
  name?: string;
  description?: string;
  transformations?: Transformation[];
  status?: TransformationSetStatus;
}

export interface AddTransformationRequest {
  type: TransformationType;
  sourceRules?: RuleReference[];
  targetRule?: Partial<SecurityRule>;
  parameters?: Record<string, unknown>;
}

export interface ExecuteTransformationSetRequest {
  transformationSetId: string;
  options: ExecutionOptions;
}

export interface ExecutionOptions {
  dryRun: boolean;
  stopOnError: boolean;
  createRollbackPoint: boolean;
  commitMessage?: string;
  notifyOnComplete: boolean;
  scheduledTime?: string;
}

export interface RollbackRequest {
  transformationSetId: string;
  reason: string;
  forceRollback?: boolean;
}

export interface ExportTransformationSetRequest {
  transformationSetId: string;
  format: 'json' | 'yaml' | 'xml' | 'panorama_partial';
  includeMetadata: boolean;
}

export interface ImportTransformationSetRequest {
  data: string;
  format: 'json' | 'yaml' | 'xml';
  targetDeviceGroup: string;
  targetLocation: 'pre-rulebase' | 'post-rulebase';
  conflictResolution: 'skip' | 'overwrite' | 'rename';
}

// ============================================================================
// UI State Types
// ============================================================================

export interface PolicyForgeState {
  // Data
  deviceGroups: string[];
  selectedDeviceGroup: string | null;
  selectedLocation: 'pre-rulebase' | 'post-rulebase';
  rules: SecurityRule[];
  preRules: SecurityRule[];
  postRules: SecurityRule[];
  
  // Selection
  selectedRules: Set<string>;
  hoveredRule: string | null;
  
  // Transformation workspace
  currentTransformationSet: TransformationSet | null;
  transformationHistory: TransformationSet[];
  
  // UI state
  activeTab: PolicyForgeTab;
  expandedSections: Set<string>;
  searchQuery: string;
  filterCriteria: RuleFilter;
  sortBy: SortCriteria;
  
  // Async state
  loading: boolean;
  loadingMessage: string;
  error: string | null;
  
  // Simulation/Preview
  simulationResult: SimulationResult | null;
  diffResult: DiffResult | null;
  
  // Modals/Dialogs
  showSimulationModal: boolean;
  showDiffModal: boolean;
  showApprovalModal: boolean;
  showExportModal: boolean;
  showTemplateModal: boolean;
}

export type PolicyForgeTab = 
  | 'workspace'
  | 'transformations'
  | 'simulation'
  | 'diff'
  | 'history'
  | 'templates';

export interface SortCriteria {
  field: keyof SecurityRule;
  direction: 'asc' | 'desc';
}

// ============================================================================
// Notification Types
// ============================================================================

export interface PolicyForgeNotification {
  id: string;
  type: 'info' | 'success' | 'warning' | 'error';
  title: string;
  message: string;
  timestamp: string;
  read: boolean;
  actionUrl?: string;
  actionLabel?: string;
  autoClose?: number;
}

// ============================================================================
// WebSocket Event Types
// ============================================================================

export interface PolicyForgeEvent {
  type: PolicyForgeEventType;
  payload: unknown;
  timestamp: string;
  userId?: string;
}

export type PolicyForgeEventType = 
  | 'transformation_set_updated'
  | 'transformation_set_validated'
  | 'transformation_set_executed'
  | 'transformation_set_failed'
  | 'transformation_set_rolled_back'
  | 'approval_requested'
  | 'approval_granted'
  | 'approval_rejected'
  | 'simulation_complete'
  | 'conflict_detected'
  | 'rule_lock_acquired'
  | 'rule_lock_released';

// ============================================================================
// Constants
// ============================================================================

export const DEFAULT_MERGE_STRATEGY: MergeStrategy = {
  namePattern: 'custom',
  descriptionPattern: 'merge',
  addressHandling: 'union',
  serviceHandling: 'union',
  applicationHandling: 'union',
  tagHandling: 'union',
  preservePosition: 'first',
  actionConflictResolution: 'most_restrictive'
};

export const DEFAULT_SPLIT_CRITERIA: SplitCriteria = {
  splitBy: 'service',
  namingPattern: '{original}-{criterion}-{index}',
  preserveOriginal: false,
  groupResults: true
};

export const DEFAULT_SIMULATION_OPTIONS: SimulationOptions = {
  analyzeImpact: true,
  detectConflicts: true,
  validateSyntax: true,
  checkShadowing: true,
  estimatePerformance: false,
  trafficSampleSize: 1000
};

export const DEFAULT_EXECUTION_OPTIONS: ExecutionOptions = {
  dryRun: false,
  stopOnError: true,
  createRollbackPoint: true,
  notifyOnComplete: true
};

