// Session Oracle - Enterprise-Grade TypeScript Definitions
// Comprehensive type definitions for session analysis, monitoring, and visualization

// ============================================================================
// QUERY MODE
// ============================================================================

/**
 * Query mode determines data source:
 * - 'session': Real-time active sessions from firewall session table
 * - 'log': Historical traffic logs from log database
 */
export type QueryMode = 'session' | 'log';

// ============================================================================
// CORE SESSION TYPES
// ============================================================================

export type IpVersion = 'IPv4' | 'IPv6';

export type RuleType = 'PreRule' | 'PostRule' | 'LocalRule' | 'DefaultRule';

export type SessionState =
  | 'Init'
  | 'Opening'
  | 'Active'
  | 'Closing'
  | 'Closed'
  | 'Discarded'
  | 'Aged'
  | 'Unknown';

export type TcpState =
  | 'SynSent'
  | 'SynReceived'
  | 'Established'
  | 'FinWait1'
  | 'FinWait2'
  | 'CloseWait'
  | 'Closing'
  | 'LastAck'
  | 'TimeWait'
  | 'Closed';

export interface SessionFlags {
  syn: boolean;
  syn_ack: boolean;
  ack: boolean;
  fin: boolean;
  rst: boolean;
  psh: boolean;
  urg: boolean;
  ece: boolean;
  cwr: boolean;
  offloaded: boolean;
  predict: boolean;
  c2s_flow_ctl: boolean;
  s2c_flow_ctl: boolean;
}

export type CertificateStatus =
  | 'Valid'
  | 'Expired'
  | 'Revoked'
  | 'SelfSigned'
  | 'UntrustedCA'
  | 'Unknown';

export type ThreatSeverity =
  | 'Informational'
  | 'Low'
  | 'Medium'
  | 'High'
  | 'Critical';

export interface GeoLocation {
  country_code: string;
  country_name: string;
  region?: string;
  city?: string;
  latitude?: number;
  longitude?: number;
  asn?: number;
  as_org?: string;
  is_vpn: boolean;
  is_tor: boolean;
  is_proxy: boolean;
  is_hosting: boolean;
  risk_score?: number;
}

export interface SessionInfo {
  // Core identifiers
  session_id: string;
  flow_id?: string;
  correlation_id?: string;

  // Network tuple (5-tuple)
  source_ip: string;
  source_port: number;
  destination_ip: string;
  destination_port: number;
  protocol: string;
  ip_version: IpVersion;

  // Application layer
  application: string;
  application_category?: string;
  application_subcategory?: string;
  application_technology?: string;
  application_risk?: number;
  application_characteristic: string[];

  // Security policy
  rule_name?: string;
  rule_uuid?: string;
  rule_type?: RuleType;
  security_profile_group?: string;
  log_profile?: string;

  // NAT information
  nat_type?: string;
  nat_rule_name?: string;
  nat_source_ip?: string;
  nat_source_port?: number;
  nat_destination_ip?: string;
  nat_destination_port?: number;

  // QoS information
  qos_class?: string;
  qos_priority?: string;
  dscp_marking?: number;
  egress_interface?: string;

  // Timing
  start_time?: string;
  last_activity?: string;
  timeout?: number;
  age_seconds?: number;
  idle_seconds?: number;

  // Traffic statistics
  bytes_sent?: number;
  bytes_received?: number;
  packets_sent?: number;
  packets_received?: number;
  total_bytes?: number;
  packet_rate?: number;
  byte_rate?: number;

  // Session state
  state: SessionState;
  tcp_state?: TcpState;
  flags: SessionFlags;

  // Topology
  virtual_router?: string;
  vsys?: string;
  source_zone?: string;
  destination_zone?: string;
  ingress_interface?: string;
  egress_interface_name?: string;

  // Identity
  source_user?: string;
  source_user_domain?: string;
  source_device?: string;
  source_device_category?: string;
  source_device_profile?: string;
  hip_match?: string;

  // Content inspection
  url_category?: string;
  url?: string;
  referer?: string;
  content_type?: string;
  file_name?: string;
  file_type?: string;

  // SSL/TLS
  decrypted: boolean;
  ssl_version?: string;
  ssl_cipher?: string;
  ssl_cert_cn?: string;
  ssl_cert_issuer?: string;
  ssl_cert_status?: CertificateStatus;

  // Threat detection
  threat_id?: string;
  threat_name?: string;
  threat_category?: string;
  threat_severity?: ThreatSeverity;
  threat_action?: string;

  // Geolocation
  source_geo?: GeoLocation;
  destination_geo?: GeoLocation;

  // Device context
  device_serial?: string;
  device_hostname?: string;
  device_group?: string;

  // Extended metadata
  tags: string[];
  custom_fields: Record<string, string>;
}

// ============================================================================
// RULE PREDICTION & DRIFT DETECTION
// ============================================================================

export type MatchType =
  | 'Exact'
  | 'Contains'
  | 'WildcardPrefix'
  | 'WildcardSuffix'
  | 'Regex'
  | 'Range'
  | 'Group'
  | 'Any';

export interface MatchedField {
  field_name: string;
  field_value: string;
  match_type: MatchType;
  weight: number;
}

export interface AlternativeRule {
  rule_name: string;
  rule_uuid: string;
  rule_position: number;
  confidence: number;
  blocked_by?: string;
}

export interface PredictedRule {
  rule_name: string;
  rule_uuid: string;
  rule_position: number;
  rule_type: RuleType;
  match_confidence: number;
  match_reason: string;
  matched_fields: MatchedField[];
  alternative_rules: AlternativeRule[];
}

export type DriftType =
  | 'RuleMismatch'
  | 'RuleOrderChange'
  | 'ObjectModification'
  | 'ApplicationReclassification'
  | 'ZoneChange'
  | 'ServiceMismatch'
  | 'ShadowedRule'
  | 'UnmatchedSession';

export type DriftSeverity = 'None' | 'Low' | 'Medium' | 'High' | 'Critical';

export interface RuleComparison {
  current_rule?: string;
  current_rule_uuid?: string;
  current_rule_position?: number;
  predicted_rule?: PredictedRule;
  matches: boolean;
  drift_detected: boolean;
  drift_type?: DriftType;
  drift_severity: DriftSeverity;
  drift_reason?: string;
  recommendations: string[];
}

export interface PolicyDrift {
  id: string;
  session_id: string;
  drift_type: DriftType;
  severity: DriftSeverity;
  application: string;
  expected_value?: string;
  detected_value: string;
  description: string;
  impact_assessment: string;
  remediation_steps: string[];
  affected_rules: string[];
  timestamp: string;
  acknowledged: boolean;
  acknowledged_by?: string;
  acknowledged_at?: string;
}

// ============================================================================
// NAT, QOS, TIMEOUT DETAILS
// ============================================================================

export type NatType =
  | 'None'
  | 'SourceNat'
  | 'DestinationNat'
  | 'BiDirectional'
  | 'NPTv6'
  | 'Nat64'
  | 'Nat46';

export type NatPolicyType =
  | 'Static'
  | 'DynamicIp'
  | 'DynamicIpAndPort'
  | 'PolicyBased';

export interface NatTranslation {
  original_ip: string;
  original_port: number;
  translated_ip: string;
  translated_port: number;
  translation_type: string;
  pool_name?: string;
}

export interface NatDetails {
  nat_type: NatType;
  nat_rule_name?: string;
  nat_policy_type: NatPolicyType;
  source_nat?: NatTranslation;
  destination_nat?: NatTranslation;
  bidirectional: boolean;
  persistent: boolean;
  pool_utilization?: number;
}

export type QosPriority =
  | 'RealTime'
  | 'High'
  | 'Medium'
  | 'Low'
  | 'BestEffort';

export type DscpAction = 'Preserve' | 'Set' | 'Clear';

export interface QosDetails {
  qos_enabled: boolean;
  class_name?: string;
  priority: QosPriority;
  bandwidth_limit?: number;
  bandwidth_guarantee?: number;
  current_rate?: number;
  packets_queued?: number;
  packets_dropped?: number;
  dscp_marking?: number;
  dscp_action?: DscpAction;
}

export type TimeoutType = 'Protocol' | 'Application' | 'Custom' | 'Global';

export interface ProtocolTimeouts {
  tcp_established: number;
  tcp_handshake: number;
  tcp_closing: number;
  udp: number;
  icmp: number;
  other: number;
}

export interface TimeoutInfo {
  timeout_type: TimeoutType;
  configured_timeout: number;
  current_timeout: number;
  remaining_seconds: number;
  extended: boolean;
  extension_reason?: string;
  protocol_defaults: ProtocolTimeouts;
}

// ============================================================================
// THREAT & RISK ASSESSMENT
// ============================================================================

export type ThreatLevel =
  | 'None'
  | 'Suspicious'
  | 'Low'
  | 'Medium'
  | 'High'
  | 'Critical';

export type IndicatorType =
  | 'MaliciousIp'
  | 'MaliciousDomain'
  | 'MaliciousUrl'
  | 'MalwareSignature'
  | 'C2Communication'
  | 'DataExfiltration'
  | 'BruteForce'
  | 'PortScan'
  | 'Anomaly'
  | 'Custom';

export interface ThreatIndicator {
  indicator_type: IndicatorType;
  indicator_value: string;
  confidence: number;
  source: string;
  description: string;
  first_seen?: string;
  last_seen?: string;
  ttl?: number;
}

export interface CorrelatedThreat {
  threat_id: string;
  threat_name: string;
  correlation_strength: number;
  related_sessions: string[];
  attack_pattern?: string;
  mitre_tactics: string[];
  mitre_techniques: string[];
}

export interface IocMatch {
  ioc_type: string;
  ioc_value: string;
  feed_name: string;
  feed_category: string;
  severity: ThreatSeverity;
  confidence: number;
  context: string;
  last_updated: string;
}

export type ActionType =
  | 'Block'
  | 'Alert'
  | 'Quarantine'
  | 'RateLimit'
  | 'Investigate'
  | 'NoAction';

export type ActionPriority = 'Low' | 'Medium' | 'High' | 'Immediate';

export interface RecommendedAction {
  action_type: ActionType;
  priority: ActionPriority;
  description: string;
  automated: boolean;
  requires_approval: boolean;
}

export interface ThreatAssessment {
  threat_score: number;
  threat_level: ThreatLevel;
  indicators: ThreatIndicator[];
  correlated_threats: CorrelatedThreat[];
  ioc_matches: IocMatch[];
  recommended_actions: RecommendedAction[];
}

export type RiskFactorType =
  | 'HighRiskApplication'
  | 'UnknownApplication'
  | 'HighRiskGeo'
  | 'UnusualPort'
  | 'HighDataVolume'
  | 'LongDuration'
  | 'EncryptedWithBadCert'
  | 'KnownThreat'
  | 'AnomalousBehavior'
  | 'PolicyViolation'
  | 'NoUserIdentity'
  | 'UnmanagedDevice';

export interface RiskFactor {
  factor_type: RiskFactorType;
  score_contribution: number;
  description: string;
  evidence: string[];
}

// ============================================================================
// BEHAVIORAL ANALYSIS
// ============================================================================

export type EntityType =
  | 'User'
  | 'Device'
  | 'IpAddress'
  | 'Subnet'
  | 'Application'
  | 'Zone';

export interface BehaviorProfile {
  entity_type: EntityType;
  entity_id: string;
  profile_age_days: number;
  typical_applications: string[];
  typical_destinations: string[];
  typical_ports: number[];
  typical_data_volume_mb: number;
  typical_session_duration_seconds: number;
  active_hours: number[];
  confidence_level: number;
}

export type AnomalyType =
  | 'UnusualApplication'
  | 'UnusualDestination'
  | 'UnusualPort'
  | 'UnusualVolume'
  | 'UnusualDuration'
  | 'UnusualTime'
  | 'UnusualProtocol'
  | 'RapidConnections'
  | 'GeoAnomaly'
  | 'ApplicationHopping';

export type AnomalySeverity = 'Low' | 'Medium' | 'High';

export interface BehaviorAnomaly {
  anomaly_type: AnomalyType;
  severity: AnomalySeverity;
  expected_value: string;
  observed_value: string;
  deviation_factor: number;
  description: string;
}

export interface PeerComparison {
  peer_group: string;
  peer_count: number;
  percentile_data_volume: number;
  percentile_session_count: number;
  unique_behaviors: string[];
}

export interface TimePattern {
  hour_of_day: number;
  day_of_week: number;
  is_business_hours: boolean;
  is_typical_time: boolean;
  historical_activity: number[];
}

export interface BehavioralAnalysis {
  behavior_profile: BehaviorProfile;
  anomaly_score: number;
  anomalies: BehaviorAnomaly[];
  baseline_deviation: number;
  peer_comparison?: PeerComparison;
  time_pattern?: TimePattern;
}

// ============================================================================
// RELATED SESSIONS & ANNOTATIONS
// ============================================================================

export type RelationType =
  | 'SameSource'
  | 'SameDestination'
  | 'SameUser'
  | 'SameApplication'
  | 'SameRule'
  | 'Sequential'
  | 'Correlated'
  | 'ChildSession'
  | 'ParentSession';

export interface RelatedSession {
  session_id: string;
  relation_type: RelationType;
  relation_strength: number;
  description: string;
}

export type AnnotationType =
  | 'Note'
  | 'Investigation'
  | 'FalsePositive'
  | 'TruePositive'
  | 'Escalation'
  | 'Resolution';

export interface SessionAnnotation {
  id: string;
  annotation_type: AnnotationType;
  content: string;
  created_by: string;
  created_at: string;
  updated_at?: string;
  tags: string[];
}

// ============================================================================
// SESSION ANALYSIS RESULT
// ============================================================================

export interface SessionAnalysis {
  session: SessionInfo;
  rule_comparison?: RuleComparison;
  policy_drift?: PolicyDrift;
  nat_details?: NatDetails;
  qos_details?: QosDetails;
  timeout_info?: TimeoutInfo;
  threat_assessment?: ThreatAssessment;
  behavioral_analysis?: BehavioralAnalysis;
  related_sessions: RelatedSession[];
  annotations: SessionAnnotation[];
  risk_score: number;
  risk_factors: RiskFactor[];
}

// ============================================================================
// SESSION ORACLE RESULT
// ============================================================================

export interface SessionSummary {
  total_sessions: number;
  active_sessions: number;
  sessions_with_drift: number;
  sessions_without_rule: number;
  sessions_with_threats: number;
  high_risk_sessions: number;

  total_bytes: number;
  total_packets: number;
  average_duration_seconds: number;

  top_applications: Array<[string, number, number]>;
  top_rules: Array<[string, number, number]>;
  top_source_ips: Array<[string, number, number]>;
  top_destination_ips: Array<[string, number, number]>;
  top_users: Array<[string, number, number]>;
  top_source_zones: Array<[string, number]>;
  top_destination_zones: Array<[string, number]>;
  top_countries: Array<[string, number]>;

  protocol_distribution: Record<string, number>;
  state_distribution: Record<string, number>;
  application_category_distribution: Record<string, number>;

  nat_usage: number;
  qos_usage: number;
  decrypted_sessions: number;
  ssl_sessions: number;
}

export interface TimeSeriesPoint {
  timestamp: string;
  session_count: number;
  bytes: number;
  packets: number;
  new_sessions: number;
  closed_sessions: number;
}

export interface BandwidthPoint {
  timestamp: string;
  bytes_in: number;
  bytes_out: number;
  packets_in: number;
  packets_out: number;
}

export interface RiskDistribution {
  critical: number;
  high: number;
  medium: number;
  low: number;
  none: number;
}

export interface GeoDistribution {
  country_code: string;
  country_name: string;
  session_count: number;
  bytes: number;
  inbound: number;
  outbound: number;
}

export type TrendDirection = 'Increasing' | 'Decreasing' | 'Stable';

export interface ApplicationTrend {
  application: string;
  category?: string;
  session_count: number;
  bytes: number;
  trend_direction: TrendDirection;
  change_percentage: number;
}

export interface AnomalySummary {
  total_anomalies: number;
  anomaly_types: Record<string, number>;
  affected_entities: number;
  severity_breakdown: Record<string, number>;
}

export interface ZoneFlow {
  source_zone: string;
  destination_zone: string;
  session_count: number;
  bytes: number;
  allowed: number;
  denied: number;
}

export interface FlowMatrix {
  zones: string[];
  flows: ZoneFlow[];
}

export interface SessionAnalytics {
  time_series: TimeSeriesPoint[];
  bandwidth_trend: BandwidthPoint[];
  session_rate: number;
  byte_rate: number;
  packet_rate: number;
  risk_distribution: RiskDistribution;
  geographic_distribution: GeoDistribution[];
  application_trends: ApplicationTrend[];
  anomaly_summary: AnomalySummary;
  flow_matrix?: FlowMatrix;
}

export type AlertType =
  | 'PolicyDrift'
  | 'ThreatDetected'
  | 'AnomalyDetected'
  | 'ThresholdExceeded'
  | 'RuleNotMatched'
  | 'HighRiskTraffic'
  | 'UnusualActivity'
  | 'ConfigurationIssue';

export type AlertSeverity = 'Info' | 'Warning' | 'Error' | 'Critical';

export interface SessionAlert {
  alert_id: string;
  alert_type: AlertType;
  severity: AlertSeverity;
  title: string;
  description: string;
  affected_sessions: string[];
  triggered_at: string;
  auto_resolved: boolean;
  resolution?: string;
}

export type QueryType = 'RealTime' | 'Historical' | 'Aggregated' | 'Streaming';

export interface FilterInfo {
  field: string;
  operator: string;
  value: string;
  matched_count: number;
}

export interface QueryMetadata {
  query_type: QueryType;
  filters_applied: FilterInfo[];
  data_sources: string[];
  cache_hit: boolean;
  partial_results: boolean;
  truncated: boolean;
  max_results_reached: boolean;
}

export interface SessionOracleResult {
  query_id: string;
  executed_at: string;
  execution_time_ms: number;
  sessions: SessionAnalysis[];
  total_sessions: number;
  filtered_count: number;
  policy_drifts: PolicyDrift[];
  summary: SessionSummary;
  analytics: SessionAnalytics;
  alerts: SessionAlert[];
  query_metadata: QueryMetadata;
}

// ============================================================================
// SEARCH & FILTER
// ============================================================================

export type SortField =
  | 'StartTime'
  | 'Bytes'
  | 'Packets'
  | 'Duration'
  | 'RiskScore'
  | 'Application'
  | 'Rule'
  | 'SourceIp'
  | 'DestinationIp';

export type SortOrder = 'Asc' | 'Desc';

export interface SessionSearchRequest {
  // Basic filters
  source_ip?: string;
  destination_ip?: string;
  source_port?: number;
  destination_port?: number;
  protocol?: string;
  application?: string;

  // Network context
  source_zone?: string;
  destination_zone?: string;
  device?: string;
  device_group?: string;
  virtual_router?: string;

  // Security context
  rule_name?: string;
  user?: string;
  threat_only?: boolean;
  decrypted_only?: boolean;

  // State filters
  state?: SessionState;
  active_only?: boolean;

  // Risk filters
  min_risk_score?: number;
  drift_only?: boolean;
  anomaly_only?: boolean;

  // Time range
  start_time?: string;
  end_time?: string;
  max_age_seconds?: number;

  // Traffic filters
  min_bytes?: number;
  max_bytes?: number;
  min_duration_seconds?: number;

  // Pagination
  page?: number;
  page_size?: number;
  sort_by?: SortField;
  sort_order?: SortOrder;

  // Advanced
  include_related?: boolean;
  include_analytics?: boolean;
  include_flow_matrix?: boolean;
  query?: string;
  saved_filter_id?: string;
}

/**
 * Session search request with field names that match the Rust backend
 * Uses camelCase for API communication but accepts snake_case inputs
 */
export interface SessionSearchApiRequest {
  // Query mode
  queryMode?: QueryMode;
  
  // Network filters (camelCase for Rust backend)
  srcIp?: string;
  dstIp?: string;
  srcPort?: number;
  dstPort?: number;
  protocol?: string;
  app?: string;
  
  // Topology
  srcZone?: string;
  dstZone?: string;
  device?: string;
  deviceGroup?: string;
  
  // Security
  rule?: string;
  user?: string;
  
  // Boolean filters
  threatOnly?: boolean;
  decryptedOnly?: boolean;
  activeOnly?: boolean;
  driftOnly?: boolean;
  anomalyOnly?: boolean;
  
  // Risk
  minRiskScore?: number;
  
  // Traffic
  minBytes?: number;
  maxBytes?: number;
  minDurationSeconds?: number;
  
  // Time
  startTime?: string;
  endTime?: string;
  
  // Pagination
  page?: number;
  pageSize?: number;
  sortBy?: string;
  sortOrder?: string;
  
  // Include flags
  includeRelated?: boolean;
  includeAnalytics?: boolean;
  includeFlowMatrix?: boolean;
}

/**
 * Convert frontend snake_case fields to backend camelCase format
 */
export function convertToApiRequest(filters: SessionSearchRequest, queryMode?: QueryMode): SessionSearchApiRequest {
  return {
    queryMode: queryMode || 'log',  // Default to log mode
    srcIp: filters.source_ip,
    dstIp: filters.destination_ip,
    srcPort: filters.source_port,
    dstPort: filters.destination_port,
    protocol: filters.protocol,
    app: filters.application,
    srcZone: filters.source_zone,
    dstZone: filters.destination_zone,
    device: filters.device,
    deviceGroup: filters.device_group,
    rule: filters.rule_name,
    user: filters.user,
    threatOnly: filters.threat_only,
    decryptedOnly: filters.decrypted_only,
    activeOnly: filters.active_only,
    driftOnly: filters.drift_only,
    anomalyOnly: filters.anomaly_only,
    minRiskScore: filters.min_risk_score,
    minBytes: filters.min_bytes,
    maxBytes: filters.max_bytes,
    minDurationSeconds: filters.min_duration_seconds,
    startTime: filters.start_time,
    endTime: filters.end_time,
    page: filters.page,
    pageSize: filters.page_size,
    sortBy: filters.sort_by,
    sortOrder: filters.sort_order,
    includeRelated: filters.include_related,
    includeAnalytics: filters.include_analytics,
    includeFlowMatrix: filters.include_flow_matrix,
  };
}

export interface SavedFilter {
  id: string;
  name: string;
  description?: string;
  filter: SessionSearchRequest;
  created_by: string;
  created_at: string;
  updated_at: string;
  is_default: boolean;
  is_shared: boolean;
  tags: string[];
}

// ============================================================================
// REAL-TIME MONITORING
// ============================================================================

export type AlertConditionType =
  | 'SessionCountExceeds'
  | 'BytesPerSecondExceeds'
  | 'PacketsPerSecondExceeds'
  | 'NewConnectionsExceeds'
  | 'DriftCountExceeds'
  | 'ThreatCountExceeds'
  | 'AnomalyScoreExceeds'
  | 'ErrorRateExceeds'
  | 'LatencyExceeds';

export interface AlertCondition {
  type: AlertConditionType;
  expression?: string;
}

export type AlertActionType =
  | 'Email'
  | 'Slack'
  | 'Webhook'
  | 'Syslog'
  | 'Snmp'
  | 'PagerDuty'
  | 'ServiceNow'
  | 'RunScript';

export interface AlertAction {
  action_type: AlertActionType;
  config: Record<string, string>;
}

export interface AlertRule {
  rule_id: string;
  name: string;
  condition: AlertCondition;
  threshold: number;
  window_seconds: number;
  severity: AlertSeverity;
  cooldown_seconds: number;
  auto_resolve: boolean;
  actions: AlertAction[];
}

export interface SessionMonitorConfig {
  monitor_id: string;
  name: string;
  filters: SessionSearchRequest;
  alert_rules: AlertRule[];
  notification_channels: string[];
  polling_interval_seconds: number;
  retention_minutes: number;
  enabled: boolean;
}

export interface SessionSnapshot {
  snapshot_id: string;
  taken_at: string;
  session_count: number;
  sessions: SessionInfo[];
  summary: SessionSummary;
  reason: string;
  taken_by: string;
  retention_days: number;
}

// ============================================================================
// UI COMPONENT TYPES
// ============================================================================

export interface SessionTableColumn {
  id: string;
  label: string;
  accessor: keyof SessionInfo | string;
  sortable: boolean;
  filterable: boolean;
  visible: boolean;
  width?: string;
  align?: 'left' | 'center' | 'right';
  formatter?: (value: unknown, session: SessionInfo) => string;
}

export interface SessionDetailTab {
  id: string;
  label: string;
  icon: string;
  content: 'basic' | 'network' | 'security' | 'nat' | 'qos' | 'threat' | 'behavior' | 'related' | 'timeline' | 'raw';
}

export interface ChartConfig {
  type: 'line' | 'bar' | 'pie' | 'donut' | 'area' | 'sankey' | 'heatmap' | 'geo';
  title: string;
  data_key: string;
  colors?: string[];
  show_legend?: boolean;
  interactive?: boolean;
}

export interface DashboardWidget {
  id: string;
  type: 'summary' | 'chart' | 'table' | 'alert' | 'map' | 'flow' | 'custom';
  title: string;
  config: ChartConfig | Record<string, unknown>;
  position: { x: number; y: number; w: number; h: number };
  refresh_interval_seconds?: number;
}

export interface DashboardLayout {
  id: string;
  name: string;
  widgets: DashboardWidget[];
  is_default: boolean;
  created_by: string;
  created_at: string;
}

// ============================================================================
// VISUALIZATION DATA TYPES
// ============================================================================

/** Node for flow constellation visualization */
export interface ConstellationNode {
  id: string;
  type: 'source' | 'destination' | 'application' | 'rule' | 'zone';
  label: string;
  value: number;
  risk: number;
  x?: number;
  y?: number;
  radius?: number;
  color?: string;
}

/** Link for flow constellation */
export interface ConstellationLink {
  source: string;
  target: string;
  value: number;
  sessions: number;
  risk: number;
}

/** Data structure for flow constellation */
export interface ConstellationData {
  nodes: ConstellationNode[];
  links: ConstellationLink[];
}

/** Session for river/timeline visualization */
export interface RiverSession {
  id: string;
  startTime: Date;
  endTime?: Date;
  application: string;
  bytes: number;
  risk: number;
  zone: string;
}

/** Threat for radar visualization */
export interface ThreatPoint {
  id: string;
  angle: number;
  distance: number;
  severity: ThreatSeverity;
  type: string;
  description: string;
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/**
 * Compute constellation data from session analyses
 */
export function computeConstellationData(sessions: SessionAnalysis[]): ConstellationData {
  const nodeMap = new Map<string, ConstellationNode>();
  const linkMap = new Map<string, ConstellationLink>();
  
  sessions.forEach(analysis => {
    const session = analysis.session;
    
    // Source node
    const srcId = `src:${session.source_ip}`;
    if (!nodeMap.has(srcId)) {
      nodeMap.set(srcId, {
        id: srcId,
        type: 'source',
        label: session.source_ip,
        value: 0,
        risk: 0,
      });
    }
    const srcNode = nodeMap.get(srcId)!;
    srcNode.value += session.bytes_sent || 0;
    srcNode.risk = Math.max(srcNode.risk, analysis.risk_score);
    
    // Destination node
    const dstId = `dst:${session.destination_ip}`;
    if (!nodeMap.has(dstId)) {
      nodeMap.set(dstId, {
        id: dstId,
        type: 'destination',
        label: session.destination_ip,
        value: 0,
        risk: 0,
      });
    }
    const dstNode = nodeMap.get(dstId)!;
    dstNode.value += session.bytes_received || 0;
    dstNode.risk = Math.max(dstNode.risk, analysis.risk_score);
    
    // Application node
    const appId = `app:${session.application}`;
    if (!nodeMap.has(appId)) {
      nodeMap.set(appId, {
        id: appId,
        type: 'application',
        label: session.application,
        value: 0,
        risk: 0,
      });
    }
    const appNode = nodeMap.get(appId)!;
    appNode.value += (session.bytes_sent || 0) + (session.bytes_received || 0);
    
    // Links
    const linkId = `${srcId}->${appId}`;
    if (!linkMap.has(linkId)) {
      linkMap.set(linkId, {
        source: srcId,
        target: appId,
        value: 0,
        sessions: 0,
        risk: 0,
      });
    }
    const link = linkMap.get(linkId)!;
    link.value += session.bytes_sent || 0;
    link.sessions++;
    link.risk = Math.max(link.risk, analysis.risk_score);
    
    const linkId2 = `${appId}->${dstId}`;
    if (!linkMap.has(linkId2)) {
      linkMap.set(linkId2, {
        source: appId,
        target: dstId,
        value: 0,
        sessions: 0,
        risk: 0,
      });
    }
    const link2 = linkMap.get(linkId2)!;
    link2.value += session.bytes_received || 0;
    link2.sessions++;
    link2.risk = Math.max(link2.risk, analysis.risk_score);
  });
  
  return {
    nodes: Array.from(nodeMap.values()),
    links: Array.from(linkMap.values()),
  };
}

/**
 * Format bytes to human readable string
 */
export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
}

/**
 * Get risk color based on score
 */
export function getRiskColor(score: number): string {
  if (score >= 80) return '#ef4444'; // red
  if (score >= 60) return '#f97316'; // orange
  if (score >= 40) return '#eab308'; // yellow
  if (score >= 20) return '#22c55e'; // green
  return '#06b6d4'; // cyan
}

/**
 * Get state color
 */
export function getStateColor(state: SessionState): string {
  switch (state) {
    case 'Active': return '#22c55e';
    case 'Opening': return '#3b82f6';
    case 'Closing': return '#f97316';
    case 'Closed': return '#6b7280';
    case 'Discarded': return '#ef4444';
    case 'Aged': return '#8b5cf6';
    default: return '#6b7280';
  }
}

// ============================================================================
// EXPORT TYPES
// ============================================================================

export type ExportFormat = 'csv' | 'json' | 'xlsx' | 'pdf';

export interface ExportOptions {
  format: ExportFormat;
  include_summary: boolean;
  include_analytics: boolean;
  include_raw_data: boolean;
  columns?: string[];
  max_rows?: number;
  filename_prefix?: string;
}

export interface ExportResult {
  success: boolean;
  filename: string;
  size_bytes: number;
  row_count: number;
  download_url?: string;
  error?: string;
}

// ============================================================================
// WEBSOCKET TYPES
// ============================================================================

export type WebSocketMessageType =
  | 'session_update'
  | 'session_new'
  | 'session_closed'
  | 'alert'
  | 'drift_detected'
  | 'threat_detected'
  | 'stats_update'
  | 'heartbeat';

export interface WebSocketMessage<T = unknown> {
  type: WebSocketMessageType;
  timestamp: string;
  payload: T;
}

export interface SessionUpdatePayload {
  session_id: string;
  changes: Partial<SessionInfo>;
}

export interface StatsUpdatePayload {
  session_count: number;
  session_rate: number;
  byte_rate: number;
  packet_rate: number;
  alerts_active: number;
}