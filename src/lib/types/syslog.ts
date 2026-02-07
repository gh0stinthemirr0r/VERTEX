// ============================================================================
// ENTERPRISE SYSLOG VIEWER - TYPES & UTILITIES
// Comprehensive type definitions and helper functions
// ============================================================================

// ===== LOG ENTRY TYPES =====

export interface LogEntry {
  [key: string]: unknown;
  log_type?: string;
  timestamp?: string;
  receive_time?: string;
  time_generated?: string;
  severity?: LogSeverity;
  action?: LogAction;
  src?: string;
  dst?: string;
  sport?: number;
  dport?: number;
  rule?: string;
  app?: string;
  user?: string;
  session_id?: string;
  bytes?: number;
  bytes_sent?: number;
  bytes_received?: number;
  packets?: number;
  elapsed?: number;
  category?: string;
  subcategory?: string;
  nat_src?: string;
  nat_dst?: string;
  nat_sport?: number;
  nat_dport?: number;
  src_zone?: string;
  dst_zone?: string;
  inbound_interface?: string;
  outbound_interface?: string;
  device_name?: string;
  serial_number?: string;
  vsys?: string;
}

export type LogSeverity = 
  | 'critical' 
  | 'high' 
  | 'medium' 
  | 'low' 
  | 'informational'
  | string;

export type LogAction = 
  | 'allow'
  | 'deny'
  | 'drop'
  | 'reset'
  | 'reset-client'
  | 'reset-server'
  | 'reset-both'
  | 'alert'
  | 'block'
  | 'sinkhole'
  | string;

// ===== QUERY TYPES =====

export interface LogQueryParams {
  logType: LogType;
  deviceGroup: string | null;
  timeWindowHours: number;
  limit: number;
  queryFilter?: string | null;
  columnFilters?: ColumnFilter[];
  filterOperator?: 'and' | 'or';
  sortColumn?: string;
  sortDirection?: 'asc' | 'desc';
  includeRaw?: boolean;
}

export interface AdvancedQueryParams extends LogQueryParams {
  aggregation?: AggregationConfig;
}

export interface ColumnFilter {
  field: string;
  operator: FilterOperator;
  value: string;
  enabled: boolean;
}

export type FilterOperator =
  | 'contains'
  | 'equals'
  | 'startsWith'
  | 'endsWith'
  | 'notContains'
  | 'notEquals'
  | 'regex'
  | 'greaterThan'
  | 'lessThan'
  | 'greaterThanOrEqual'
  | 'lessThanOrEqual'
  | 'in'
  | 'notIn'
  | 'isNull'
  | 'isNotNull';

export interface AggregationConfig {
  groupBy: string[];
  aggregations: AggregationFunction[];
  timeBucket?: string;
  maxGroups?: number;
}

export interface AggregationFunction {
  function: 'count' | 'sum' | 'avg' | 'min' | 'max' | 'distinct';
  field?: string;
  alias: string;
}

// ===== RESPONSE TYPES =====

export interface LogQueryResponse {
  logs: LogEntry[];
  totalCount: number;
  columns: ColumnInfo[];
  statistics: QueryStatistics;
  metadata: QueryMetadata;
}

export interface ColumnInfo {
  name: string;
  displayName: string;
  dataType: ColumnDataType;
  sampleValues: string[];
  nullCount: number;
  distinctCount: number;
}

export type ColumnDataType = 
  | 'string' 
  | 'number' 
  | 'timestamp' 
  | 'boolean' 
  | 'ip_address' 
  | 'unknown';

export interface QueryStatistics {
  bySeverity: Record<string, number>;
  byAction: Record<string, number>;
  byLogType: Record<string, number>;
  topSources: TopItem[];
  topDestinations: TopItem[];
  topRules: TopItem[];
  topApplications: TopItem[];
  timeline: TimelineBucket[];
}

export interface TopItem {
  value: string;
  count: number;
  percentage: number;
}

export interface TimelineBucket {
  timestamp: string;
  count: number;
  byAction: Record<string, number>;
}

export interface QueryMetadata {
  executionTimeMs: number;
  queryId: string;
  logType: string;
  timeRangeStart: string;
  timeRangeEnd: string;
  filtersApplied: number;
  warnings: string[];
}

// ===== SAVED QUERY TYPES =====

export interface SavedQuery {
  id: string;
  userId?: string;
  name: string;
  description?: string;
  logType: LogType;
  timeWindowHours: number;
  limit: number;
  deviceGroup: string | null;
  searchQuery?: string;
  columnFilters: ColumnFilter[];
  visibleColumns: string[];
  isShared?: boolean;
  createdAt: string;
  updatedAt: string;
}

// ===== EXPORT TYPES =====

export type ExportFormat = 'csv' | 'xlsx' | 'json' | 'ndjson' | 'xml';

export interface ExportRequest {
  logs: LogEntry[];
  format: ExportFormat;
  columns?: string[];
  includeHeaders?: boolean;
}

export interface ExportResponse {
  data: string;
  format: ExportFormat;
  count: number;
}

// ===== LOG TYPE DEFINITIONS =====

export type LogType =
  | 'traffic'
  | 'threat'
  | 'url'
  | 'data'
  | 'wildfire'
  | 'tunnel'
  | 'auth'
  | 'sctp'
  | 'decryption'
  | 'system'
  | 'hipmatch'
  | 'iptag'
  | 'userid'
  | 'config'
  | 'corr'
  | 'corr-categ'
  | 'corr-detail'
  | 'external'
  | 'globalprotect'
  | 'gtp'
  | 'unified';

export interface LogTypeDefinition {
  value: LogType;
  label: string;
  description: string;
  icon: string;
  color: string;
}

// ===== ALERT TYPES =====

export interface LogAlertRule {
  id: string;
  userId: string;
  name: string;
  description?: string;
  enabled: boolean;
  logType: LogType;
  conditions: AlertCondition[];
  conditionOperator: 'and' | 'or';
  threshold: AlertThreshold;
  notificationChannels: string[];
  cooldownMinutes: number;
  createdAt: string;
  updatedAt: string;
  lastTriggered?: string;
}

export interface AlertCondition {
  field: string;
  operator: FilterOperator;
  value: string;
}

export interface AlertThreshold {
  thresholdType: 'count' | 'rate' | 'percentage';
  value: number;
  timeWindowMinutes: number;
}

// ===== VIEW CONFIGURATION =====

export type ViewMode = 'table' | 'cards' | 'raw';

export interface ViewConfig {
  mode: ViewMode;
  compactMode: boolean;
  showTimestampRelative: boolean;
  visibleColumns: string[];
  pinnedColumns: string[];
  columnWidths: Record<string, number>;
  sortColumn?: string;
  sortDirection: 'asc' | 'desc';
  pageSize: number;
}

// ===== CONSTANTS =====

export const LOG_TYPES: LogTypeDefinition[] = [
  { value: 'traffic', label: 'Traffic', description: 'Network traffic logs', icon: 'Globe', color: 'cyan' },
  { value: 'threat', label: 'Threat', description: 'Threat detection logs', icon: 'Shield', color: 'red' },
  { value: 'url', label: 'URL', description: 'URL filtering logs', icon: 'ExternalLink', color: 'purple' },
  { value: 'data', label: 'Data', description: 'Data filtering logs', icon: 'Database', color: 'blue' },
  { value: 'wildfire', label: 'WildFire', description: 'WildFire analysis logs', icon: 'Zap', color: 'orange' },
  { value: 'tunnel', label: 'Tunnel', description: 'Tunnel inspection logs', icon: 'Activity', color: 'green' },
  { value: 'auth', label: 'Authentication', description: 'Authentication logs', icon: 'Shield', color: 'yellow' },
  { value: 'sctp', label: 'SCTP', description: 'SCTP logs', icon: 'Activity', color: 'teal' },
  { value: 'decryption', label: 'Decryption', description: 'SSL/TLS decryption logs', icon: 'Shield', color: 'indigo' },
  { value: 'system', label: 'System', description: 'System event logs', icon: 'Terminal', color: 'gray' },
  { value: 'hipmatch', label: 'HIP Match', description: 'Host Information Profile logs', icon: 'Shield', color: 'pink' },
  { value: 'iptag', label: 'IP Tag', description: 'IP tagging logs', icon: 'Hash', color: 'lime' },
  { value: 'userid', label: 'IP User Mapping', description: 'User-ID logs', icon: 'Shield', color: 'amber' },
  { value: 'config', label: 'Config', description: 'Configuration change logs', icon: 'Settings', color: 'slate' },
  { value: 'corr', label: 'Correlated Events', description: 'Correlated security events', icon: 'Activity', color: 'violet' },
  { value: 'corr-categ', label: 'Corr. by Category', description: 'Correlated events by category', icon: 'BarChart3', color: 'fuchsia' },
  { value: 'corr-detail', label: 'Corr. Details', description: 'Detailed correlated events', icon: 'FileSearch', color: 'rose' },
  { value: 'external', label: 'External', description: 'External log sources', icon: 'ExternalLink', color: 'sky' },
  { value: 'globalprotect', label: 'GlobalProtect', description: 'GlobalProtect VPN logs', icon: 'Globe', color: 'emerald' },
  { value: 'gtp', label: 'GTP', description: 'GPRS Tunneling Protocol logs', icon: 'Activity', color: 'cyan' },
  { value: 'unified', label: 'Unified (Combined)', description: 'Combined view of multiple log types', icon: 'Columns', color: 'gradient' },
];

export const TIME_WINDOWS = [
  { value: 0.25, label: 'Last 15 Minutes' },
  { value: 0.5, label: 'Last 30 Minutes' },
  { value: 1, label: 'Last 1 Hour' },
  { value: 3, label: 'Last 3 Hours' },
  { value: 6, label: 'Last 6 Hours' },
  { value: 12, label: 'Last 12 Hours' },
  { value: 24, label: 'Last 24 Hours' },
  { value: 48, label: 'Last 48 Hours' },
  { value: 72, label: 'Last 3 Days' },
  { value: 168, label: 'Last 7 Days' },
  { value: 336, label: 'Last 14 Days' },
  { value: 720, label: 'Last 30 Days' },
];

export const SEVERITY_COLORS: Record<string, string> = {
  critical: 'bg-red-500/20 text-red-400 border-red-500/50',
  high: 'bg-orange-500/20 text-orange-400 border-orange-500/50',
  medium: 'bg-yellow-500/20 text-yellow-400 border-yellow-500/50',
  low: 'bg-blue-500/20 text-blue-400 border-blue-500/50',
  informational: 'bg-gray-500/20 text-gray-400 border-gray-500/50',
};

export const ACTION_COLORS: Record<string, string> = {
  allow: 'bg-green-500/20 text-green-400 border-green-500/50',
  deny: 'bg-red-500/20 text-red-400 border-red-500/50',
  drop: 'bg-red-500/20 text-red-400 border-red-500/50',
  reset: 'bg-orange-500/20 text-orange-400 border-orange-500/50',
  'reset-client': 'bg-orange-500/20 text-orange-400 border-orange-500/50',
  'reset-server': 'bg-orange-500/20 text-orange-400 border-orange-500/50',
  'reset-both': 'bg-orange-500/20 text-orange-400 border-orange-500/50',
  alert: 'bg-yellow-500/20 text-yellow-400 border-yellow-500/50',
  block: 'bg-red-500/20 text-red-400 border-red-500/50',
  sinkhole: 'bg-purple-500/20 text-purple-400 border-purple-500/50',
};

export const FILTER_OPERATORS: { value: FilterOperator; label: string }[] = [
  { value: 'contains', label: 'Contains' },
  { value: 'equals', label: 'Equals' },
  { value: 'startsWith', label: 'Starts with' },
  { value: 'endsWith', label: 'Ends with' },
  { value: 'notContains', label: 'Does not contain' },
  { value: 'notEquals', label: 'Does not equal' },
  { value: 'regex', label: 'Matches regex' },
  { value: 'greaterThan', label: 'Greater than' },
  { value: 'lessThan', label: 'Less than' },
  { value: 'isNull', label: 'Is empty' },
  { value: 'isNotNull', label: 'Is not empty' },
];

export const PAGE_SIZE_OPTIONS = [25, 50, 100, 250, 500, 1000];

export const DEFAULT_VISIBLE_COLUMNS = [
  'timestamp',
  'log_type',
  'severity',
  'action',
  'src',
  'dst',
  'sport',
  'dport',
  'app',
  'rule',
  'user',
  'bytes',
];

export const PRIORITY_COLUMNS = [
  'timestamp',
  'receive_time',
  'time_generated',
  'log_type',
  'severity',
  'action',
  'src',
  'dst',
  'sport',
  'dport',
  'app',
  'rule',
  'user',
  'category',
  'bytes',
  'session_id',
];

// ===== UTILITY FUNCTIONS =====

/**
 * Format a timestamp for display
 */
export function formatTimestamp(ts: string | null | undefined, relative = false): string {
  if (!ts) return 'N/A';
  
  try {
    const date = new Date(ts);
    
    if (isNaN(date.getTime())) {
      return String(ts);
    }
    
    if (relative) {
      return formatRelativeTime(date);
    }
    
    return date.toLocaleString();
  } catch {
    return String(ts);
  }
}

/**
 * Format a date as relative time (e.g., "5m ago")
 */
export function formatRelativeTime(date: Date): string {
  const now = new Date();
  const diff = now.getTime() - date.getTime();
  const seconds = Math.floor(diff / 1000);
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  const days = Math.floor(hours / 24);
  
  if (days > 0) return `${days}d ago`;
  if (hours > 0) return `${hours}h ago`;
  if (minutes > 0) return `${minutes}m ago`;
  return `${seconds}s ago`;
}

/**
 * Format a value for display in the log table
 */
export function formatValue(value: unknown): string {
  if (value === null || value === undefined) return '-';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}

/**
 * Format bytes to human-readable format
 */
export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(2))} ${sizes[i]}`;
}

/**
 * Format a number with thousand separators
 */
export function formatNumber(num: number): string {
  return num.toLocaleString();
}

/**
 * Format duration in seconds to human-readable format
 */
export function formatDuration(seconds: number): string {
  if (seconds < 60) return `${seconds}s`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
  
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return `${hours}h ${minutes}m`;
}

/**
 * Get severity color classes
 */
export function getSeverityColor(severity: string | undefined): string {
  if (!severity) return 'bg-gray-500/20 text-gray-400 border-gray-500/50';
  return SEVERITY_COLORS[severity.toLowerCase()] || 'bg-gray-500/20 text-gray-400 border-gray-500/50';
}

/**
 * Get action color classes
 */
export function getActionColor(action: string | undefined): string {
  if (!action) return 'bg-gray-500/20 text-gray-400 border-gray-500/50';
  return ACTION_COLORS[action.toLowerCase()] || 'bg-gray-500/20 text-gray-400 border-gray-500/50';
}

/**
 * Get log type definition by value
 */
export function getLogTypeInfo(logType: string): LogTypeDefinition | undefined {
  return LOG_TYPES.find(lt => lt.value === logType);
}

/**
 * Sort columns by priority
 */
export function sortColumnsByPriority(columns: string[]): string[] {
  return [...columns].sort((a, b) => {
    const aIdx = PRIORITY_COLUMNS.indexOf(a);
    const bIdx = PRIORITY_COLUMNS.indexOf(b);
    
    if (aIdx !== -1 && bIdx !== -1) return aIdx - bIdx;
    if (aIdx !== -1) return -1;
    if (bIdx !== -1) return 1;
    
    return a.localeCompare(b);
  });
}

/**
 * Extract all unique columns from log entries
 */
export function extractColumns(logs: LogEntry[]): string[] {
  const columns = new Set<string>();
  
  logs.forEach(log => {
    if (log && typeof log === 'object') {
      Object.keys(log).forEach(key => columns.add(key));
    }
  });
  
  return sortColumnsByPriority(Array.from(columns));
}

/**
 * Apply column filter to a value
 */
export function applyFilter(value: unknown, filter: ColumnFilter): boolean {
  if (!filter.enabled || !filter.value) return true;
  
  const strValue = String(value ?? '').toLowerCase();
  const filterValue = filter.value.toLowerCase();
  
  switch (filter.operator) {
    case 'contains':
      return strValue.includes(filterValue);
    case 'equals':
      return strValue === filterValue;
    case 'startsWith':
      return strValue.startsWith(filterValue);
    case 'endsWith':
      return strValue.endsWith(filterValue);
    case 'notContains':
      return !strValue.includes(filterValue);
    case 'notEquals':
      return strValue !== filterValue;
    case 'regex':
      try {
        return new RegExp(filter.value, 'i').test(strValue);
      } catch {
        return false;
      }
    case 'isNull':
      return !value || strValue === '';
    case 'isNotNull':
      return value !== null && value !== undefined && strValue !== '';
    default:
      return true;
  }
}

/**
 * Filter logs based on column filters
 */
export function filterLogs(
  logs: LogEntry[],
  filters: ColumnFilter[],
  operator: 'and' | 'or' = 'and'
): LogEntry[] {
  const enabledFilters = filters.filter(f => f.enabled && f.value);
  
  if (enabledFilters.length === 0) return logs;
  
  return logs.filter(log => {
    const results = enabledFilters.map(filter => 
      applyFilter(log[filter.field], filter)
    );
    
    return operator === 'and'
      ? results.every(r => r)
      : results.some(r => r);
  });
}

/**
 * Search logs across all fields
 */
export function searchLogs(logs: LogEntry[], query: string): LogEntry[] {
  if (!query) return logs;
  
  const q = query.toLowerCase();
  
  return logs.filter(log => {
    return Object.values(log).some(value => {
      if (value === null || value === undefined) return false;
      if (typeof value === 'string') return value.toLowerCase().includes(q);
      if (typeof value === 'number') return String(value).includes(q);
      if (Array.isArray(value)) return value.some(v => String(v).toLowerCase().includes(q));
      if (typeof value === 'object') return JSON.stringify(value).toLowerCase().includes(q);
      return false;
    });
  });
}

/**
 * Sort logs by column
 */
export function sortLogs(
  logs: LogEntry[],
  column: string,
  direction: 'asc' | 'desc' = 'desc'
): LogEntry[] {
  return [...logs].sort((a, b) => {
    const aVal = a[column] ?? '';
    const bVal = b[column] ?? '';
    
    // Handle numeric comparison
    if (typeof aVal === 'number' && typeof bVal === 'number') {
      return direction === 'asc' ? aVal - bVal : bVal - aVal;
    }
    
    // Handle string comparison
    const cmp = String(aVal).localeCompare(String(bVal), undefined, { numeric: true });
    return direction === 'asc' ? cmp : -cmp;
  });
}

/**
 * Paginate logs
 */
export function paginateLogs(
  logs: LogEntry[],
  page: number,
  pageSize: number
): LogEntry[] {
  const start = (page - 1) * pageSize;
  return logs.slice(start, start + pageSize);
}

/**
 * Calculate total pages
 */
export function calculateTotalPages(totalItems: number, pageSize: number): number {
  return Math.ceil(totalItems / pageSize);
}

/**
 * Generate a unique ID
 */
export function generateId(): string {
  return crypto.randomUUID?.() ?? 
    `${Date.now()}-${Math.random().toString(36).substring(2, 11)}`;
}

/**
 * Copy text to clipboard
 */
export async function copyToClipboard(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // Fallback for older browsers
    const textarea = document.createElement('textarea');
    textarea.value = text;
    textarea.style.position = 'fixed';
    textarea.style.opacity = '0';
    document.body.appendChild(textarea);
    textarea.select();
    
    try {
      document.execCommand('copy');
      return true;
    } catch {
      return false;
    } finally {
      document.body.removeChild(textarea);
    }
  }
}

/**
 * Download data as file
 */
export function downloadFile(
  data: string | Blob,
  filename: string,
  mimeType = 'text/plain'
): void {
  const blob = typeof data === 'string' 
    ? new Blob([data], { type: mimeType })
    : data;
  
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(url);
}

// Storage keys
export const STORAGE_KEYS = {
  SAVED_QUERIES: 'syslog_saved_queries',
  SEARCH_HISTORY: 'syslog_search_history',
  COLUMN_PREFS: 'syslog_column_prefs',
  VIEW_CONFIG: 'syslog_view_config',
  RECENT_LOG_TYPES: 'syslog_recent_log_types',
} as const;

