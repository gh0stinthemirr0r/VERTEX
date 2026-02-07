// Core data types matching the Rust backend

// TLS Mode types matching Rust enum structure
export type TlsMode = 
  | 'Strict'
  | { TOFU: { fp_sha256: string | null } }
  | { Pinned: { fp_sha256: string } };

export interface ConnectionProfile {
  id: string;
  kind: 'Panorama' | 'Firewall';
  host: string;
  port: number;
  username: string;
  tls: TlsMode;
  created_at: string;
  updated_at: string;
}

export interface NewConnection {
  kind: 'Panorama' | 'Firewall';
  host: string;
  port: number;
  username: string;
  password: string;
  tls: TlsMode;
}

export interface SystemInfo {
  hostname: string;
  model: string;
  serial: string;
  sw_version: string;
  uptime: string;
  panorama: boolean;
  device_group?: string;
  template?: string;
  licensed_device_capacity?: number;
  /** App-ID version */
  app_version?: string;
  /** Threat version */
  threat_version?: string;
  /** URL filtering version */
  url_filtering_version?: string;
  /** WildFire version */
  wildfire_version?: string;
  /** GlobalProtect client version */
  gp_client_version?: string;
  /** Device certificate expiration */
  device_cert_expiry?: string;
  /** Management plane software version */
  mp_version?: string;
  /** Data plane software version */
  dp_version?: string;
  /** High Availability state (active/passive/disabled) */
  ha_state?: string;
}

export interface SystemResources {
  cpu_usage: number;
  memory_usage: number;
  memory_total: number;
  memory_free: number;
  disk_usage: number;
  session_count: number;
  session_max: number;
  dataplane_cpu?: number;
  management_cpu?: number;
  disk_total?: number;
  disk_free?: number;
  packet_rate?: number;
  flow_rate?: number;
  /** Logging rate (logs/sec) */
  logging_rate?: number;
  /** SSL decryption sessions */
  ssl_decrypt_sessions?: number;
  /** SSL decryption capacity */
  ssl_decrypt_capacity?: number;
  /** Threat inspection throughput (Mbps) */
  threat_throughput?: number;
  /** Per-core CPU metrics */
  cpu_cores?: CpuCoreMetric[];
}

/**
 * Per-CPU core metrics
 */
export interface CpuCoreMetric {
  /** Core identifier */
  core_id: number;
  /** Core type (management/dataplane) */
  core_type: 'mp' | 'dp';
  /** CPU usage percentage */
  usage: number;
}

export interface ConnectionStatus {
  connection_id: string;
  status: 'Connected' | 'Connecting' | 'Disconnected' | 'Error';
  last_seen?: string;
  latency_ms?: number;
  error_message?: string;
}

// UI State types
export interface AppState {
  activeConnectionId: string | null;
  connections: ConnectionProfile[];
  systemInfo: SystemInfo | null;
  loading: boolean;
  error: string | null;
}

// Navigation types
export type Page = 
  | 'dashboard'
  | 'connections' 
  | 'inventory'
  | 'hygiene'
  | 'troubleshoot'
  | 'change-safety'
  | 'reliability'
  | 'settings';

export interface NavItem {
  id: string;
  label: string;
  icon: any; // Lucide icon component
  href: string;
  description?: string;
}

// API Response types
export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

// Toast notification types
export interface ToastNotification {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  title: string;
  message?: string;
  duration?: number;
  timestamp: Date;
}

// Form validation types
export interface ValidationError {
  field: string;
  message: string;
}

export interface FormValidation {
  valid: boolean;
  errors: ValidationError[];
}

// Settings types
export interface AppSettings {
  theme: 'dark' | 'light' | 'auto';
  animationsEnabled: boolean;
  autoRefreshInterval: number;
  maxLogEntries: number;
  exportFormat: 'json' | 'csv' | 'xlsx';
  notifications: {
    enabled: boolean;
    showSuccess: boolean;
    showErrors: boolean;
    showWarnings: boolean;
  };
}

// Phase 1: Inventory types
export interface Device {
  id: number;
  connection_id: string;
  hostname?: string;
  model?: string;
  serial?: string;
  version?: string;
  uptime?: string;
  panorama: boolean;
  pulled_at: string;
}

export interface Zone {
  id: number;
  device_id: number;
  name: string;
  interfaces: string[];
}

export interface Interface {
  id: number;
  device_id: number;
  name: string;
  ip_cidrs: string[];
  zone?: string;
  vr?: string;
}

export interface VirtualRouter {
  id: number;
  device_id: number;
  name: string;
}

export interface Route {
  id: number;
  device_id: number;
  vr: string;
  dest: string;
  next_hop?: string;
  iface?: string;
  metric?: number;
}

export interface Address {
  id: number;
  device_id: number;
  name: string;
  address_type: string;
  value: string;
}

export interface AddressGroup {
  id: number;
  device_id: number;
  name: string;
  members: string[];
}

export interface Service {
  id: number;
  device_id: number;
  name: string;
  proto: string;
  port: string;
}

export interface ServiceGroup {
  id: number;
  device_id: number;
  name: string;
  members: string[];
}

export interface SecurityRule {
  id: number;
  device_id: number;
  name: string;
  from_zones: string[];
  to_zones: string[];
  src: string[];
  dst: string[];
  apps: string[];
  services: string[];
  action: string;
  position?: number;
}

export interface NatRule {
  id: number;
  device_id: number;
  name: string;
  from_zones: string[];
  to_zones: string[];
  src: string[];
  dst: string[];
  snat?: any;
  dnat?: any;
  svc_xlate?: any;
  position?: number;
}

export interface PullStatus {
  connection_id: string;
  status: 'Idle' | 'Running' | 'Completed' | 'Failed';
  started_at?: string;
  completed_at?: string;
  error_message?: string;
  progress: PullProgress;
}

export interface PullProgress {
  current_step: string;
  completed_steps: string[];
  total_steps: number;
  percentage: number;
  items_processed: number;
  total_items?: number;
}

export type InventoryKind = 
  | 'devices'
  | 'zones' 
  | 'interfaces'
  | 'virtual_routers'
  | 'routes'
  | 'addresses'
  | 'services'
  | 'security_rules'
  | 'nat_rules';

// Phase 2: Hygiene analysis types
export interface RuleHit {
  id: number;
  device_id: number;
  scope: string;
  rule_name: string;
  ts_hour: string;
  count: number;
}

export interface OverlapReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  shadowed_rule: string;
  shadowed_pos: number;
  by_rule: string;
  by_pos: number;
  dims: string[];
  impact_score: number;
  why?: string;
}

export interface UnusedReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  rule_name: string;
  last_hit?: string;
  days_cold: number;
  action: string;
  disabled: boolean;
  tags: string[];
  suggest: string;
}

export interface LintReport {
  id: number;
  device_id: number;
  scope: string;
  generated_at: string;
  rule_name: string;
  code: string;
  severity: string;
  message: string;
  fix_hint?: string;
}

export interface LifecycleReport {
  id?: number;
  device_id?: number;
  scope: string;
  generated_at?: string;
  rule_name: string;
  rule_pos: number;
  tags: string[];
  reason: string;
  priority: string;
  message: string;
  created_at?: string;
  days_old?: number;
  hit_count?: number;
  last_hit?: string;
  uuid?: string;
}

export interface HygieneSummary {
  overlap_count: number;
  unused_count: number;
  lint_count: number;
  lifecycle_count: number;
  compliance_count: number;
  density_count: number;
  total_rule_count: number;
  generated_at: string;
}

export interface HygieneRun {
  device_id: number;
  scope: string;
}

export interface ColdPolicy {
  disable_days: number;
  delete_days: number;
  exclude_tags: string[];
  exclude_name_re: string;
}

export interface LintConfig {
  name_regex: string;
  require_owner_tag: boolean;
  require_intent_tag: boolean;
  allow_any_service_tags: string[];
  forbid_any_app_on_allow: boolean;
}

export type HygieneKind = 'overlap' | 'unused' | 'lint' | 'lifecycle' | 'compliance' | 'tags' | 'density';

// Phase 3: NAT Enumeration types
export type Proto = 'Tcp' | 'Udp' | 'Icmp' | { Other: number };

export interface PacketHint {
  device_id: number;
  scope: string;
  from_zone: string;
  vr_hint?: string;
  src_ip: string;
  dst_ip: string;
  proto: Proto;
  dport?: number;
  app?: string;
}

export interface NatDecision {
  matched: boolean;
  rule_name?: string;
  rule_pos?: number;
  rule_scope: string;
  snat?: string;
  dnat?: string;
  svc_xlate?: number;
  to_interface?: string;
  why: string[];
}

export interface PostNatPacket {
  vr: string;
  from_zone: string;
  to_zone: string;
  egress_iface: string;
  src_ip: string;
  dst_ip: string;
  proto: Proto;
  dport?: number;
}

export interface SecDecision {
  matched: boolean;
  rule_name?: string;
  rule_pos?: number;
  action?: string;
  why: string[];
}

export interface NatEnumerationResult {
  nat: NatDecision;
  post?: PostNatPacket;
  sec: SecDecision;
  notes: string[];
  duration_ms: number;
}

export interface NatPreset {
  name: string;
  proto: Proto;
  dport?: number;
  description: string;
}

// Phase 4: Pre-Change Simulator & Semantic Diff types
export interface SampleSpec {
  lookback_hours: number;
  max_flows: number;
  filters?: any;
}

export interface CompileSummary {
  proposal_id: number;
  scopes: string[];
  kinds: string[];
  rule_counts: Record<string, number>;
  validation_issues: string[];
  compilation_time_ms: number;
}

export interface SimSummary {
  sim_run_id: number;
  flows_total: number;
  flows_evaluated: number;
  newly_permitted: number;
  newly_denied: number;
  shifted_rules: number;
  unchanged: number;
  risk_score: number;
  duration_ms: number;
  top_causes: RuleCause[];
}

export interface RuleCause {
  rule_name: string;
  count: number;
  delta_class: FlowDeltaClass;
}

export type FlowDeltaClass = 'NewlyPermitted' | 'NewlyDenied' | 'Shifted' | 'Unchanged';

export interface SemanticDiff {
  summary: DiffSummary;
  security_rules: SecurityRuleDiff[];
  nat_rules: NatRuleDiff[];
  objects: ObjectDiff[];
  topology: TopologyDiff[];
}

export interface DiffSummary {
  rules_added: number;
  rules_removed: number;
  rules_changed: number;
  nat_changes: number;
  object_changes: number;
  topology_changes: number;
  risk_highlights: string[];
}

export interface SecurityRuleDiff {
  rule_name: string;
  diff_type: string;
  scope: string;
  old_position?: number;
  new_position?: number;
  changes: string[];
  risk_level: string;
}

export interface NatRuleDiff {
  rule_name: string;
  diff_type: string;
  scope: string;
  changes: string[];
}

export interface ObjectDiff {
  object_name: string;
  object_type: string;
  diff_type: string;
  changes: string[];
}

export interface TopologyDiff {
  component: string;
  name: string;
  diff_type: string;
  changes: string[];
}

export interface SimulatorSettings {
  default_lookback_hours: number;
  default_max_flows: number;
  runtime_budget_seconds: number;
  store_examples_per_class: number;
  sensitive_to_zones: string[];
  risk_weights: RiskWeights;
}

export interface RiskWeights {
  newly_permitted_weight: number;
  newly_denied_weight: number;
  shifted_rules_weight: number;
  nat_change_weight: number;
  zone_boost_factor: number;
  critical_rule_boost: number;
}

// Phase 5: EDL Manager types
export type EdlKind = 'ip' | 'domain' | 'url';

export interface EdlTarget {
  type: string;
  path: string;
}

export interface EdlProject {
  id?: number;
  name: string;
  kind: EdlKind;
  description?: string;
  enabled: boolean;
  target: EdlTarget;
  policy: EdlPolicy;
  created_at: string;
  updated_at: string;
}

export interface EdlPolicy {
  max_items: number;
  max_delta_ratio: number;
  sample_limit: number;
  normalize: Normalize;
  dedupe_case_insensitive: boolean;
  sort: boolean;
  drop_private_ips: boolean;
  drop_reserved_tlds: boolean;
  allowlist: string[];
  denylist: string[];
  format: OutputFormat;
  header_comment: boolean;
}

export interface Normalize {
  ip_cidr_collapse: boolean;
  fqdn_to_lower: boolean;
  url_strip_query: boolean;
  url_allowed_schemes: string[];
}

export type OutputFormat = 'Plain' | 'Jsonl' | 'Csv';

export type EdlSourceType = 'http' | 'file' | 'inline';

export interface EdlSource {
  id?: number;
  project_id: number;
  name: string;
  typ: EdlSourceType;
  cfg: EdlSourceConfig;
  enabled: boolean;
  order_index: number;
  created_at: string;
}

export type EdlSourceConfig = 
  | { type: 'http'; url: string; headers: Record<string, string>; auth?: string }
  | { type: 'file'; path: string; format?: string }
  | { type: 'inline'; items: string[] };

export interface EdlVersion {
  id?: number;
  project_id: number;
  version: number;
  artifact_path: string;
  sha256: string;
  count_total: number;
  count_added: number;
  count_removed: number;
  anomalies: EdlAnomalies;
  published_by: string;
  published_at: string;
}

export interface EdlAnomalies {
  invalid_parse: string[];
  private_reserved: string[];
  duplicates: string[];
  disallowed_scheme: string[];
}

export interface DryRunReport {
  project_id: number;
  candidate_count: number;
  baseline_count: number;
  delta_added: number;
  delta_removed: number;
  delta_ratio: number;
  anomalies: EdlAnomalies;
  source_contributions: SourceContribution[];
  spike_blocked: boolean;
  run_duration_ms: number;
}

export interface SourceContribution {
  source_name: string;
  items_raw: number;
  items_normalized: number;
  items_final: number;
}

export interface PublishResult {
  project_id: number;
  version: number;
  artifact_path: string;
  sha256: string;
  count_total: number;
  count_added: number;
  count_removed: number;
  anomalies: EdlAnomalies;
  publish_duration_ms: number;
}

export interface EdlDefaults {
  max_items: number;
  max_delta_ratio: number;
  sample_limit: number;
  default_output_dir: string;
}

// Phase 6: HA Drift Auditor & Upgrade Planner types

export type HaMode = 'active-passive' | 'active-active';
export type HaState = 'active' | 'passive' | 'suspended' | 'non-functional' | 'standalone';
export type LinkStatus = 'up' | 'down' | 'degraded';
export type DriftGrade = 'A' | 'B' | 'C' | 'D' | 'F';
export type DriftAxis = 'version' | 'content' | 'config' | 'rulebase' | 'objects' | 'nat' | 'ha_settings' | 'session_sync' | 'path_monitor' | 'interfaces_zones';
export type DriftSeverity = 'Low' | 'Medium' | 'High' | 'Critical';
export type RemediationStatus = 'Unchecked' | 'Done' | 'Skipped';
export type PlanType = 'Standalone' | 'ActivePassive' | 'ActiveActive';
export type PreCheckStatus = 'Pass' | 'Warn' | 'Fail' | 'Unknown';

export interface HaPair {
  id?: number;
  connection_id: string;
  peer_a_serial: string;
  peer_b_serial: string;
  mode: HaMode;
  priority_a?: number;
  priority_b?: number;
  last_seen: string;
}

export interface SessionSyncStatus {
  enabled: boolean;
  formed: boolean;
  packets_in: number;
  packets_out: number;
}

export interface PathMonitorStatus {
  enabled: boolean;
  failures: string[];
  profile?: string;
}

export interface DiskUsage {
  total_mb: number;
  used_mb: number;
  available_mb: number;
}

export interface HaRuntime {
  id?: number;
  device_serial: string;
  state: HaState;
  link_ha1?: LinkStatus;
  link_ha2?: LinkStatus;
  session_sync?: SessionSyncStatus;
  path_monitor?: PathMonitorStatus;
  preempt?: boolean;
  version: string;
  content_version?: string;
  uptime?: string;
  disk_usage?: DiskUsage;
  last_seen: string;
}

export interface DriftFinding {
  axis: DriftAxis;
  severity: DriftSeverity;
  description: string;
  evidence: any;
  weight: number;
  impact_score: number;
}

export interface RemediationStep {
  order: number;
  category: string;
  description: string;
  action: string;
  evidence_refs: string[];
  status: RemediationStatus;
}

export interface DriftReport {
  id?: number;
  pair_id: number;
  score: number;
  grade: DriftGrade;
  findings: DriftFinding[];
  remediation_steps: RemediationStep[];
  computed_at: string;
}

export interface UpgradeStep {
  order: number;
  title: string;
  description: string;
  commands: string[];
  validation_points: string[];
  estimated_duration?: number;
}

export interface PreCheck {
  name: string;
  description: string;
  status: PreCheckStatus;
  details?: string;
}

export interface RollbackStep {
  order: number;
  description: string;
  commands: string[];
}

export interface UpgradePlan {
  id: string;
  target_version: string;
  devices: string[];
  plan_type: PlanType;
  steps: UpgradeStep[];
  prechecks: PreCheck[];
  rollback_steps: RollbackStep[];
  generated_at: string;
}

export interface DriftWeights {
  version: number;
  content: number;
  config: number;
  ha_settings: number;
  session_sync: number;
  path_monitor: number;
  rulebase: number;
  objects: number;
  nat: number;
  iface_zone: number;
}

export interface GradeThresholds {
  a: number;
  b: number;
  c: number;
  d: number;
}

export interface UpgradeSettings {
  prefer_lts: boolean;
  allow_minor_jump: boolean;
}

export interface HaProgress {
  pair_id: number;
  step: string;
  pct: number;
}

// Phase 7: Storage & Diagnostics Types
export interface BackupInfo {
  path: string;
  created_at: string;
  size_bytes: number;
  checksum: string;
}

export interface DatabaseStats {
  size_bytes: number;
  wal_size_bytes: number;
  wal_mode: boolean;
  last_modified: string;
}

export interface DiagnosticsSettings {
  log_level: 'error' | 'warn' | 'info' | 'debug' | 'trace';
  enable_metrics: boolean;
  metrics_port: number;
  enable_file_logging: boolean;
  enable_json_logging: boolean;
}

export interface NetworkSettings {
  default_timeout: number;
  proxy_enabled: boolean;
  proxy_url: string;
  tls_strict: boolean;
  tls_verify_hostname: boolean;
}

export interface UpdateSettings {
  auto_update: boolean;
  channel: 'stable' | 'beta' | 'prerelease';
  check_frequency: 'daily' | 'weekly' | 'monthly';
}

// PanOS Lifecycle Manager types
// ============================================================================
// Pan-OS Lifecycle Manager - Enhanced Type Definitions
// Enterprise-grade types for firmware orchestration and device management
// ============================================================================

// ============================================================================
// VERSION & RELEASE TYPES
// ============================================================================

export interface LifecycleVersionOption {
  version: string;
  release_type: 'feature' | 'maintenance' | 'hotfix' | 'eos';
  release_date?: string;
  recommended: boolean;
  lts: boolean;
  eol_date?: string;
  known_issues?: string[];
  release_notes_url?: string;
}

export interface UpgradePath {
  current_version: string;
  target_version: string;
  intermediate_steps: string[];
  is_valid: boolean;
  warnings: string[];
  errors: string[];
  estimated_duration_minutes: number;
  requires_reboot: boolean;
  requires_content_update: boolean;
}

// ============================================================================
// DEVICE TYPES
// ============================================================================

export interface LifecycleDevice {
  panorama_connection_id: string;
  panorama_label: string;
  hostname: string;
  serial: string;
  mgmt_ip?: string;
  ha_state?: 'active' | 'passive' | 'suspended' | 'tentative' | 'non-functional' | null;
  ha_peer_serial?: string;
  ha_peer_state?: string;
  device_group?: string;
  template?: string;
  site?: string;
  tags: string[];
  model: string;
  family: string;
  current_version: string;
  uptime?: string;
  available_versions: LifecycleVersionOption[];
  recommended_version?: string;
  last_seen?: string;
  last_commit?: string;
  config_status?: 'synced' | 'out_of_sync' | 'unknown';
  license_status?: 'valid' | 'expired' | 'expiring_soon' | 'unknown';
  license_expiry?: string;
  content_version?: string;
  threat_version?: string;
  antivirus_version?: string;
  wildfire_version?: string;
}

export interface DeviceHealthStatus {
  serial: string;
  hostname: string;
  overall_status: 'healthy' | 'warning' | 'critical' | 'unknown';
  health_score: number; // 0-100
  checks: DeviceHealthCheck[];
  last_checked: string;
}

export interface DeviceHealthCheck {
  name: string;
  category: 'connectivity' | 'performance' | 'security' | 'configuration' | 'hardware';
  status: 'passed' | 'warning' | 'failed' | 'skipped' | 'unknown';
  message?: string;
  value?: string | number;
  threshold?: string | number;
  remediation?: string;
}

// ============================================================================
// INVENTORY TYPES
// ============================================================================

export interface LifecycleInventory {
  generated_at: string;
  devices: LifecycleDevice[];
  panorama_count: number;
  device_groups: string[];
  sites: string[];
  tags: string[];
  version_distribution: Record<string, number>;
  ha_pair_count: number;
}

// ============================================================================
// PLAN TYPES
// ============================================================================

export type LifecyclePlanScope = 
  | 'device_group' 
  | 'ha_pair' 
  | 'custom_selection' 
  | 'site' 
  | 'tag' 
  | 'all';

export interface LifecyclePlanDevice {
  panorama_connection_id: string;
  serial: string;
  hostname: string;
  current_version: string;
  target_version: string;
  mgmt_ip?: string;
  ha_state?: string;
  ha_peer_serial?: string;
  wave_number?: number;
  is_canary?: boolean;
}

export interface LifecycleWave {
  id: string;
  name: string;
  order: number;
  devices: string[]; // serials
  is_canary: boolean;
  scheduled_start?: string;
  delay_after_previous_minutes?: number;
  auto_proceed: boolean;
  validation_required: boolean;
}

export interface LifecyclePlanRequest {
  name: string;
  description?: string;
  panorama_connection_id?: string;
  target_version: string;
  scope: LifecyclePlanScope;
  devices: LifecyclePlanDevice[];
  waves?: LifecycleWave[];
  concurrency_limit: number;
  auto_start: boolean;
  depends_on_job_id?: string;
  
  // Validation options
  enable_pre_validation: boolean;
  enable_post_validation: boolean;
  validation_checks: ValidationCheckConfig;
  
  // HA options
  ha_aware_sequencing: boolean;
  fail_on_ha_mismatch: boolean;
  
  // Rollback options
  enable_auto_rollback: boolean;
  rollback_on_validation_failure: boolean;
  
  // Notification options
  notify_on_start: boolean;
  notify_on_complete: boolean;
  notify_on_failure: boolean;
  notification_channels?: string[];
  
  // Scheduling
  scheduled_start?: string;
  maintenance_window_start?: string;
  maintenance_window_end?: string;
  
  // Tags/metadata
  tags?: string[];
  created_by?: string;
}

export interface ValidationCheckConfig {
  ping_check: boolean;
  api_health_check: boolean;
  session_count_check: boolean;
  config_sync_check: boolean;
  disk_space_check: boolean;
  memory_check: boolean;
  license_check: boolean;
  ha_sync_check: boolean;
  pending_commits_check: boolean;
  custom_checks?: CustomValidationCheck[];
}

export interface CustomValidationCheck {
  name: string;
  type: 'cli_command' | 'api_query' | 'script';
  command: string;
  expected_result?: string;
  timeout_seconds: number;
  fail_on_error: boolean;
}

// ============================================================================
// JOB TYPES
// ============================================================================

export type LifecycleJobStatus =
  | 'draft'
  | 'scheduled'
  | 'queued'
  | 'running'
  | 'paused'
  | 'completed'
  | 'failed'
  | 'cancelled'
  | 'rolling_back';

export type LifecycleDeviceStatus =
  | 'pending'
  | 'queued'
  | 'running'
  | 'success'
  | 'failed'
  | 'cancelled'
  | 'skipped'
  | 'rolling_back'
  | 'rolled_back';

export type LifecycleStepType =
  | 'precheck'
  | 'backup_config'
  | 'download'
  | 'install'
  | 'content_update'
  | 'reboot'
  | 'wait_online'
  | 'failover'
  | 'verify'
  | 'postcheck'
  | 'rollback';

export type LifecycleStepStatus =
  | 'pending'
  | 'in_progress'
  | 'success'
  | 'failed'
  | 'skipped'
  | 'cancelled';

export interface LifecycleJobStep {
  step_type: LifecycleStepType;
  status: LifecycleStepStatus;
  started_at?: string;
  completed_at?: string;
  duration_seconds?: number;
  panorama_job_id?: string;
  message?: string;
  details?: Record<string, unknown>;
  retry_count: number;
  max_retries: number;
}

export interface LifecycleJobDevice {
  serial: string;
  hostname: string;
  panorama_connection_id: string;
  current_version: string;
  target_version: string;
  mgmt_ip?: string;
  ha_state?: string;
  ha_peer_serial?: string;
  status: LifecycleDeviceStatus;
  last_error?: string;
  error_code?: string;
  steps: LifecycleJobStep[];
  started_at?: string;
  completed_at?: string;
  duration_seconds?: number;
  wave_number?: number;
  is_canary?: boolean;
  pre_validation_passed?: boolean;
  post_validation_passed?: boolean;
}

export interface LifecycleJobRecord {
  id: string;
  name: string;
  description?: string;
  panorama_connection_id?: string;
  scope: LifecyclePlanScope;
  target_version: string;
  concurrency_limit: number;
  status: LifecycleJobStatus;
  devices: LifecycleJobDevice[];
  waves?: LifecycleWave[];
  depends_on_job_id?: string;
  created_at: string;
  updated_at: string;
  scheduled_start?: string;
  started_at?: string;
  completed_at?: string;
  created_by?: string;
  cancelled_by?: string;
  cancelled_reason?: string;
  progress_percentage: number;
  devices_completed: number;
  devices_failed: number;
  devices_pending: number;
  estimated_completion?: string;
  tags?: string[];
}

// ============================================================================
// EVENT TYPES
// ============================================================================

export type LifecycleEventType =
  | 'job_created'
  | 'job_started'
  | 'job_paused'
  | 'job_resumed'
  | 'job_completed'
  | 'job_failed'
  | 'job_cancelled'
  | 'device_started'
  | 'device_completed'
  | 'device_failed'
  | 'device_skipped'
  | 'step_started'
  | 'step_completed'
  | 'step_failed'
  | 'step_retrying'
  | 'wave_started'
  | 'wave_completed'
  | 'validation_passed'
  | 'validation_failed'
  | 'rollback_started'
  | 'rollback_completed'
  | 'ha_failover_triggered'
  | 'ha_failover_completed'
  | 'notification_sent'
  | 'user_action';

export type LifecycleEventSeverity = 'info' | 'warning' | 'error' | 'critical';

export interface LifecycleJobEvent {
  id: number;
  job_id: string;
  device_serial?: string;
  event_type: LifecycleEventType;
  severity: LifecycleEventSeverity;
  message?: string;
  details?: Record<string, unknown>;
  metadata?: Record<string, unknown>;
  created_at: string;
  user?: string;
}

// ============================================================================
// VALIDATION TYPES
// ============================================================================

export interface DeviceValidationResult {
  serial: string;
  hostname: string;
  is_valid: boolean;
  warnings: string[];
  errors: string[];
  reachable: boolean;
  synced: boolean;
  ha_pair_valid?: boolean;
  upgrade_path_valid?: boolean;
  checks: ValidationCheckResult[];
}

export interface ValidationCheckResult {
  name: string;
  passed: boolean;
  message?: string;
  value?: string | number;
  expected?: string | number;
}

export interface PlanValidationResult {
  is_valid: boolean;
  warnings: string[];
  errors: string[];
  device_validations: Record<string, DeviceValidationResult>;
  estimated_duration_minutes?: number;
  impact_assessment?: ImpactAssessment;
}

export interface ImpactAssessment {
  total_devices: number;
  ha_pairs_affected: number;
  sites_affected: string[];
  device_groups_affected: string[];
  estimated_downtime_per_device_minutes: number;
  traffic_impact: 'none' | 'minimal' | 'moderate' | 'significant' | 'total';
  recommended_maintenance_window_minutes: number;
}

// ============================================================================
// STATISTICS TYPES
// ============================================================================

export interface LifecycleStatistics {
  total_jobs: number;
  completed_jobs: number;
  failed_jobs: number;
  running_jobs: number;
  cancelled_jobs: number;
  total_devices_upgraded: number;
  successful_devices: number;
  failed_devices: number;
  success_rate: number;
  average_duration_seconds: number;
  average_duration_per_device_seconds: number;
  jobs_by_status: Record<string, number>;
  jobs_by_month: Record<string, number>;
  common_failure_reasons: Array<{ reason: string; count: number }>;
  version_distribution: Record<string, number>;
}

// ============================================================================
// HA OPERATION TYPES
// ============================================================================

export type HaOperation = 
  | 'failover' 
  | 'make_active' 
  | 'suspend' 
  | 'resume' 
  | 'sync_state';

export interface HaPairStatus {
  pair_id: string;
  device1: {
    serial: string;
    hostname: string;
    state: string;
    version: string;
  };
  device2: {
    serial: string;
    hostname: string;
    state: string;
    version: string;
  };
  sync_state: 'synchronized' | 'out_of_sync' | 'unknown';
  last_sync?: string;
  config_sync: boolean;
}

export interface LifecycleStatistics {
  total_jobs: number;
  completed_jobs: number;
  failed_jobs: number;
  running_jobs: number;
  total_devices: number;
  successful_devices: number;
  failed_devices: number;
  success_rate: number;
  average_duration_seconds: number;
}

export interface ConfigSnapshotStatus {
  last_backup?: string;
  age_days: number;
  is_recent: boolean;
  warning?: string;
}

// Session Oracle types
export interface SessionInfo {
  session_id: string;
  source_ip: string;
  source_port: number;
  destination_ip: string;
  destination_port: number;
  protocol: string;
  application: string;
  rule_name?: string;
  rule_uuid?: string;
  nat_type?: string;
  nat_source_ip?: string;
  nat_source_port?: number;
  nat_destination_ip?: string;
  nat_destination_port?: number;
  qos_type?: string;
  qos_priority?: string;
  timeout?: number;
  start_time?: string;
  bytes_sent?: number;
  bytes_received?: number;
  packets_sent?: number;
  packets_received?: number;
  state?: string;
  virtual_router?: string;
  source_zone?: string;
  destination_zone?: string;
  source_user?: string;
  category?: string;
  device_serial?: string;
}

export interface PredictedRule {
  rule_name: string;
  rule_uuid: string;
  rule_position: number;
  match_confidence: number;
  match_reason: string;
  matched_fields: string[];
}

export interface RuleComparison {
  current_rule?: string;
  current_rule_uuid?: string;
  predicted_rule?: PredictedRule;
  matches: boolean;
  drift_detected: boolean;
  drift_reason?: string;
}

export interface PolicyDrift {
  session_id: string;
  application: string;
  expected_app_id?: string;
  detected_app_id: string;
  severity: string;
  description: string;
  timestamp: string;
}

export interface NatTranslation {
  original_ip: string;
  original_port: number;
  translated_ip: string;
  translated_port: number;
}

export interface NatDetails {
  nat_type: string;
  source_nat?: NatTranslation;
  destination_nat?: NatTranslation;
  nat_rule?: string;
}

export interface QosDetails {
  qos_type: string;
  priority: string;
  bandwidth_limit?: number;
  bandwidth_guarantee?: number;
  dscp_marking?: string;
}

export interface TimeoutInfo {
  tcp_timeout?: number;
  udp_timeout?: number;
  icmp_timeout?: number;
  application_timeout?: number;
  current_timeout: number;
}

export interface SessionAnalysis {
  session: SessionInfo;
  rule_comparison?: RuleComparison;
  policy_drift?: PolicyDrift;
  nat_details?: NatDetails;
  qos_details?: QosDetails;
  timeout_info?: TimeoutInfo;
}

export interface SessionSummary {
  total_sessions: number;
  sessions_with_drift: number;
  sessions_without_rule: number;
  top_applications: Array<[string, number]>;
  top_rules: Array<[string, number]>;
  nat_usage: number;
  qos_usage: number;
}

export interface SessionOracleResult {
  sessions: SessionAnalysis[];
  total_sessions: number;
  filtered_count: number;
  policy_drifts: PolicyDrift[];
  summary: SessionSummary;
}

