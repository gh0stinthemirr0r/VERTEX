/**
 * NAT Enumeration Types - Enterprise Edition
 * 
 * Comprehensive type definitions for the NAT Enumeration feature
 * including all advanced functionality types.
 * 
 * @version 2.0.0
 */

// ============================================================================
// PROTOCOL & PACKET TYPES
// ============================================================================

/** Protocol type matching Rust backend */
export type Proto = 'Tcp' | 'Udp' | 'Icmp' | { Other: number };

/** Base packet hint for NAT enumeration */
export interface PacketHint {
  device_id: number;
  scope: string;
  from_zone: string;
  to_zone: string;
  vr_hint?: string;
  src_ip: string;
  dst_ip: string;
  proto: Proto;
  dport?: number;
  app?: string;
  service?: string;
}

/** Extended packet hint with metadata */
export interface ExtendedPacketHint extends PacketHint {
  name?: string;
  description?: string;
  tags?: string[];
  isFavorite?: boolean;
  createdAt?: string;
  updatedAt?: string;
}

// ============================================================================
// NAT DECISION TYPES
// ============================================================================

/** NAT decision result from enumeration */
export interface NatDecision {
  matched: boolean;
  rule_name?: string;
  rule_pos?: number;
  rule_scope: string;
  device_group?: string;
  snat?: string;
  dnat?: string;
  svc_xlate?: number;
  to_interface?: string;
  why: string[];
}

/** Post-NAT packet information */
export interface PostNatPacket {
  vr: string;
  from_zone: string;
  to_zone: string;
  egress_iface: string;
  src_ip: string;
  dst_ip: string;
  proto: Proto;
  dport?: number;
  device_group?: string;
}

/** Security decision result */
export interface SecDecision {
  matched: boolean;
  rule_name?: string;
  rule_pos?: number;
  device_group?: string;
  action?: string;
  why: string[];
}

/** Complete NAT enumeration result */
export interface NatEnumerationResult {
  nat: NatDecision;
  post?: PostNatPacket;
  sec: SecDecision;
  notes: string[];
  duration_ms: number;
}

/** NAT preset configuration */
export interface NatPreset {
  name: string;
  proto: Proto;
  dport?: number;
  description: string;
  category?: string;
  icon?: string;
}

// ============================================================================
// HISTORY & TRACKING TYPES
// ============================================================================

/** Status of an enumeration entry */
export type EnumerationStatus = 'success' | 'error' | 'warning';

/** Real-time enumeration status with progress tracking */
export interface EnumerationProgressStatus {
  isActive: boolean;
  stage: 'idle' | 'validating' | 'nat-lookup' | 'routing' | 'security-check' | 'complete';
  stageProgress: number;
  currentHint?: ExtendedPacketHint;
  startTime?: number;
}

/** Enumeration history entry with full context */
export interface EnumerationHistoryEntry {
  id: string;
  hint: ExtendedPacketHint;
  result: NatEnumerationResult;
  timestamp: string;
  duration: number;
  status: EnumerationStatus;
  notes?: string;
  tags?: string[];
  isFavorite?: boolean;
  comparisonId?: string;
}

// ============================================================================
// BATCH PROCESSING TYPES
// ============================================================================

/** Batch enumeration request status */
export type BatchStatus = 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';

/** Batch enumeration request */
export interface BatchEnumerationRequest {
  id: string;
  hints: ExtendedPacketHint[];
  status: BatchStatus;
  progress: number;
  startedAt?: string;
  completedAt?: string;
  results: Map<string, NatEnumerationResult>;
  errors: Map<string, string>;
  options?: BatchEnumerationOptions;
}

/** Options for batch enumeration */
export interface BatchEnumerationOptions {
  concurrency?: number;
  stopOnError?: boolean;
  retryOnError?: boolean;
  maxRetries?: number;
  timeout?: number;
}

// ============================================================================
// COMPARISON TYPES
// ============================================================================

/** Severity levels for comparison differences */
export type DifferenceSeverity = 'info' | 'warning' | 'critical';

/** A single difference between compared entries */
export interface ComparisonDifference {
  field: string;
  path: string;
  entryIndex1: number;
  entryIndex2: number;
  value1: unknown;
  value2: unknown;
  severity: DifferenceSeverity;
  description: string;
}

/** Summary of comparison results */
export interface ComparisonSummary {
  totalDifferences: number;
  criticalDifferences: number;
  warningDifferences: number;
  infoDifferences: number;
  natMatchDifferences: number;
  securityMatchDifferences: number;
  routingDifferences: number;
}

/** Complete comparison result */
export interface ComparisonResult {
  id: string;
  timestamp: string;
  entries: EnumerationHistoryEntry[];
  differences: ComparisonDifference[];
  summary: ComparisonSummary;
}

// ============================================================================
// ANALYTICS TYPES
// ============================================================================

/** Protocol usage statistics */
export interface ProtocolStats {
  proto: string;
  count: number;
  percentage?: number;
}

/** Port usage statistics */
export interface PortStats {
  port: number;
  count: number;
  percentage?: number;
}

/** Zone usage statistics */
export interface ZoneStats {
  zone: string;
  count: number;
  percentage?: number;
}

/** Time series data point */
export interface TimeSeriesDataPoint {
  date: string;
  count: number;
  avgDuration: number;
  successCount?: number;
  errorCount?: number;
}

/** Recent error record */
export interface RecentError {
  timestamp: string;
  error: string;
  hint: PacketHint;
}

/** Complete analytics data */
export interface EnumerationAnalytics {
  totalEnumerations: number;
  successRate: number;
  averageDuration: number;
  topProtocols: ProtocolStats[];
  topPorts: PortStats[];
  topZones: ZoneStats[];
  matchRates: {
    nat: number;
    security: number;
  };
  timeSeriesData: TimeSeriesDataPoint[];
  recentErrors: RecentError[];
  // Extended analytics
  peakUsageHour?: number;
  mostCommonSourceSubnet?: string;
  mostCommonDestSubnet?: string;
  averageNatRulesChecked?: number;
  averageSecRulesChecked?: number;
}

// ============================================================================
// TEMPLATE TYPES
// ============================================================================

/** Template category */
export interface TemplateCategory {
  id: string;
  label: string;
  icon: string;
  description?: string;
}

/** Template for saved configurations */
export interface EnumerationTemplate {
  id: string;
  name: string;
  description: string;
  hint: Partial<ExtendedPacketHint>;
  tags: string[];
  category: string;
  isBuiltIn: boolean;
  usageCount: number;
  lastUsed?: string;
  createdAt: string;
  updatedAt: string;
  author?: string;
  version?: string;
}

// ============================================================================
// FILTER TYPES
// ============================================================================

/** Date range filter */
export interface DateRange {
  start: string;
  end: string;
}

/** Port range filter */
export interface PortRange {
  min: number;
  max: number;
}

/** Filter configuration for history/analytics */
export interface EnumerationFilter {
  protocols?: Proto[];
  portRange?: PortRange;
  zones?: string[];
  dateRange?: DateRange;
  status?: EnumerationStatus[];
  tags?: string[];
  searchQuery?: string;
  favoritesOnly?: boolean;
  natMatchedOnly?: boolean;
  secMatchedOnly?: boolean;
}

// ============================================================================
// EXPORT TYPES
// ============================================================================

/** Export format options */
export type ExportFormat = 'json' | 'csv' | 'pdf' | 'markdown' | 'html' | 'xlsx';

/** Export configuration */
export interface ExportConfig {
  format: ExportFormat;
  includeHistory?: boolean;
  includeAnalytics?: boolean;
  dateRange?: DateRange;
  entries?: EnumerationHistoryEntry[];
  filename?: string;
  includeMetadata?: boolean;
}

/** Export result */
export interface ExportResult {
  success: boolean;
  filename: string;
  format: ExportFormat;
  size: number;
  timestamp: string;
  error?: string;
}

// ============================================================================
// REAL-TIME STATUS TYPES
// ============================================================================

/** Enumeration processing stage */
export type ProcessingStage = 
  | 'idle' 
  | 'validating' 
  | 'processing' 
  | 'nat-lookup' 
  | 'routing' 
  | 'security-check' 
  | 'complete';

/** Real-time enumeration status */
export interface RealTimeEnumerationStatus {
  isActive: boolean;
  currentHint?: PacketHint;
  stage: ProcessingStage;
  stageProgress: number;
  estimatedTimeRemaining?: number;
  startTime?: number;
  currentStep?: string;
  totalSteps?: number;
}

// ============================================================================
// VALIDATION TYPES
// ============================================================================

/** Validation result */
export interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
  suggestions: string[];
}

/** Field-level validation error */
export interface FieldValidationError {
  field: string;
  message: string;
  severity: 'error' | 'warning' | 'info';
}

// ============================================================================
// UI STATE TYPES
// ============================================================================

/** View mode options */
export type ViewMode = 'grid' | 'list' | 'timeline';

/** Tab options */
export type ActiveTab = 'form' | 'history' | 'analytics' | 'templates' | 'comparison';

/** UI preferences */
export interface UIPreferences {
  viewMode: ViewMode;
  showAdvancedOptions: boolean;
  autoExpandResults: boolean;
  enableAnimations: boolean;
  compactMode: boolean;
  theme: 'light' | 'dark' | 'auto';
}

/** Result section expansion state */
export interface ResultExpansionState {
  nat: boolean;
  routing: boolean;
  security: boolean;
  notes: boolean;
  flow: boolean;
}

// ============================================================================
// STATISTICS TYPES
// ============================================================================

/** Summary statistics for history */
export interface StatisticsSummary {
  total: number;
  successful: number;
  errors: number;
  warnings: number;
  successRate: number;
  avgDuration: number;
  natMatchRate: number;
  secMatchRate: number;
}

// ============================================================================
// API RESPONSE TYPES
// ============================================================================

/** Generic API response wrapper */
export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
  timestamp: string;
}

/** Paginated response */
export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  pageSize: number;
  hasMore: boolean;
}

// ============================================================================
// CACHE TYPES
// ============================================================================

/** Cache entry */
export interface CacheEntry<T> {
  data: T;
  timestamp: number;
  ttl: number;
  key: string;
}

/** Cache statistics */
export interface CacheStats {
  size: number;
  hitRate: number;
  missRate: number;
  oldestEntry?: number;
  newestEntry?: number;
}

// ============================================================================
// NOTIFICATION TYPES
// ============================================================================

/** Notification type */
export type NotificationType = 'success' | 'error' | 'warning' | 'info';

/** Notification */
export interface Notification {
  id: string;
  type: NotificationType;
  title: string;
  message?: string;
  duration?: number;
  timestamp: Date;
  dismissible?: boolean;
  action?: {
    label: string;
    handler: () => void;
  };
}

// ============================================================================
// KEYBOARD SHORTCUT TYPES
// ============================================================================

/** Keyboard shortcut definition */
export interface KeyboardShortcut {
  key: string;
  modifiers: ('ctrl' | 'alt' | 'shift' | 'meta')[];
  description: string;
  action: () => void;
  enabled?: boolean;
}

// ============================================================================
// PRESET CATEGORIES
// ============================================================================

/** Default preset categories */
export const PRESET_CATEGORIES: TemplateCategory[] = [
  { id: 'web', label: 'Web & Internet', icon: 'Globe', description: 'HTTP, HTTPS, and web services' },
  { id: 'remote', label: 'Remote Access', icon: 'Terminal', description: 'SSH, RDP, VNC, and remote protocols' },
  { id: 'database', label: 'Databases', icon: 'Database', description: 'SQL, NoSQL, and database services' },
  { id: 'auth', label: 'Authentication', icon: 'Lock', description: 'LDAP, Kerberos, RADIUS, etc.' },
  { id: 'network', label: 'Network Services', icon: 'Network', description: 'DNS, NTP, SNMP, and core services' },
  { id: 'healthcare', label: 'Healthcare', icon: 'Activity', description: 'DICOM, HL7, FHIR, and medical protocols' },
  { id: 'email', label: 'Email', icon: 'Mail', description: 'SMTP, IMAP, POP3, and email services' },
  { id: 'container', label: 'Containers', icon: 'Box', description: 'Kubernetes, Docker, and orchestration' },
  { id: 'monitoring', label: 'Monitoring', icon: 'Activity', description: 'Syslog, monitoring, and telemetry' },
  { id: 'custom', label: 'Custom', icon: 'Settings', description: 'User-defined configurations' }
];

// ============================================================================
// DEFAULT VALUES
// ============================================================================

/** Default packet hint values */
export const DEFAULT_PACKET_HINT: Partial<PacketHint> = {
  scope: 'pre',
  proto: 'Tcp',
  dport: 443
};

/** Default filter values */
export const DEFAULT_FILTER: EnumerationFilter = {};

/** Default UI preferences */
export const DEFAULT_UI_PREFERENCES: UIPreferences = {
  viewMode: 'list',
  showAdvancedOptions: false,
  autoExpandResults: true,
  enableAnimations: true,
  compactMode: false,
  theme: 'dark'
};

/** Default result expansion state */
export const DEFAULT_RESULT_EXPANSION: ResultExpansionState = {
  nat: true,
  routing: true,
  security: true,
  notes: true,
  flow: true
};

