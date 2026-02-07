/**
 * ═══════════════════════════════════════════════════════════════════════════════════
 * PANORAMA INVENTORY TYPE DEFINITIONS v5.0
 * ═══════════════════════════════════════════════════════════════════════════════════
 * 
 * Enterprise-grade TypeScript interfaces for the Panorama Inventory system.
 * Provides comprehensive typing for firewall devices, health metrics,
 * analytics, and UI state management.
 * 
 * @version 5.0.0
 */

// ═══════════════════════════════════════════════════════════════════════════════════
// DEVICE TYPES
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Firewall device information retrieved from Panorama
 */
export interface FirewallDevice {
  /** Device hostname */
  hostname: string;
  /** Device model (e.g., PA-3260, PA-5220) */
  model: string;
  /** Device family (e.g., PA-3200, PA-5200) */
  family: string;
  /** Management IP address */
  ip_address: string;
  /** Whether device is connected to Panorama */
  connected: boolean;
  /** PAN-OS software version */
  sw_version: string;
  /** Device uptime string */
  uptime: string;
  /** Device serial number */
  serial: string;
  /** High Availability state (Active/Passive) */
  ha_state?: string;
  /** HA peer serial number */
  ha_peer?: string;
  /** HA peer serial number (alternative field name) */
  ha_peer_serial?: string;
  /** Certificate expiry date */
  cert_expiry?: string;
  /** Application content version */
  app_version?: string;
  /** Threat content version */
  threat_version?: string;
  /** URL filtering database version */
  url_filtering_version?: string;
  /** GlobalProtect client version */
  gp_client_version?: string;
  /** Operational mode (normal, maintenance, etc.) */
  operational_mode?: string;
  /** Whether high-speed mode is enabled */
  high_speed_mode?: boolean;
  /** Whether multi-vsys is enabled */
  multi_vsys?: boolean;
  /** Device group membership */
  device_group?: string;
  /** Template stack */
  template_stack?: string;
  /** Log collector group */
  log_collector_group?: string;
  /** Last contact timestamp */
  last_contact?: string;
}

/**
 * System resource utilization metrics
 */
export interface SystemResources {
  /** Overall CPU usage percentage */
  cpu_usage: number;
  /** Memory usage percentage */
  memory_usage: number;
  /** Total memory in bytes */
  memory_total: number;
  /** Free memory in bytes */
  memory_free?: number;
  /** Current active session count */
  session_count: number;
  /** Maximum supported sessions */
  session_max: number;
  /** Disk usage percentage */
  disk_usage?: number;
  /** Dataplane CPU usage percentage */
  dataplane_cpu?: number;
  /** Management plane CPU usage percentage */
  management_cpu?: number;
  /** Total disk space in bytes */
  disk_total?: number;
  /** Free disk space in bytes */
  disk_free?: number;
  /** Packets processed per second */
  packet_rate?: number;
  /** Traffic flow rate (bps) */
  flow_rate?: number;
  /** TCP sessions */
  tcp_sessions?: number;
  /** UDP sessions */
  udp_sessions?: number;
  /** ICMP sessions */
  icmp_sessions?: number;
  /** SSL-VPN sessions */
  ssl_vpn_sessions?: number;
  /** GlobalProtect sessions */
  gp_sessions?: number;
}

/**
 * Health status enumeration
 */
export type HealthStatus = 'healthy' | 'warning' | 'critical';

/**
 * Complete firewall health information
 */
export interface FirewallHealth {
  /** Device information */
  device: FirewallDevice;
  /** Resource utilization metrics */
  resources: SystemResources;
  /** Health status classification */
  status: HealthStatus;
  /** ISO timestamp of last health check */
  last_updated: string;
  /** Health score (0-100) */
  health_score?: number;
  /** Active alerts on this device */
  alerts?: DeviceAlert[];
}

/**
 * Device alert information
 */
export interface DeviceAlert {
  /** Alert ID */
  id: string;
  /** Alert severity */
  severity: 'info' | 'warning' | 'critical';
  /** Alert message */
  message: string;
  /** Alert timestamp */
  timestamp: string;
  /** Alert category */
  category: 'resource' | 'connectivity' | 'security' | 'certificate' | 'content';
  /** Whether alert has been acknowledged */
  acknowledged: boolean;
}

// ═══════════════════════════════════════════════════════════════════════════════════
// API RESPONSE TYPES
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Health data response from the API
 */
export interface HealthDataResponse {
  /** Total number of managed devices */
  total_devices: number;
  /** Count of healthy devices */
  healthy_devices: number;
  /** Count of devices with warnings */
  warning_devices: number;
  /** Count of devices in critical state */
  critical_devices: number;
  /** Array of firewall health records */
  firewalls: FirewallHealth[];
  /** Timestamp of data collection */
  collected_at?: string;
}

/**
 * System info response from Panorama
 */
export interface PanoramaSystemInfo {
  /** Panorama hostname */
  hostname: string;
  /** Panorama model */
  model: string;
  /** Serial number */
  serial: string;
  /** PAN-OS version */
  sw_version: string;
  /** System uptime */
  uptime: string;
  /** Whether this is a Panorama (vs firewall) */
  panorama: boolean;
  /** HA mode */
  ha_mode?: string;
  /** HA state */
  ha_state?: string;
  /** HA peer IP */
  ha_peer_ip?: string;
  /** Log storage capacity */
  log_storage?: number;
  /** Log storage used */
  log_used?: number;
}

/**
 * License information response
 */
export interface LicenseInfo {
  /** Number of licenses used */
  used: number;
  /** Total license capacity */
  capacity: number;
  /** License type */
  type?: string;
  /** Expiry date */
  expiry?: string;
  /** Support level */
  support_level?: string;
}

/**
 * Commit history entry
 */
export interface CommitEntry {
  /** Commit ID/job number */
  id: string;
  /** Commit type */
  type: 'config' | 'partial' | 'validate';
  /** Commit status */
  status: 'success' | 'failed' | 'pending' | 'queued';
  /** Admin who initiated commit */
  admin?: string;
  /** Commit timestamp */
  timestamp: string;
  /** Commit description */
  description?: string;
  /** Number of changes */
  changes?: number;
  /** Error message if failed */
  error?: string;
  /** Target device groups */
  device_groups?: string[];
  /** Duration in seconds */
  duration?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════════
// ANALYTICS TYPES
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Aggregated fleet metrics for analytics
 */
export interface FleetMetrics {
  /** Total devices in fleet */
  total: number;
  /** Connected devices count */
  connected: number;
  /** Disconnected devices count */
  disconnected: number;
  /** Average CPU usage across fleet */
  avgCpu: number;
  /** Average memory usage across fleet */
  avgMemory: number;
  /** Total active sessions across fleet */
  totalSessions: number;
  /** Maximum possible sessions across fleet */
  maxSessions: number;
  /** Session utilization percentage */
  sessionUtilization: number;
  /** Count of HA Active devices */
  haActive: number;
  /** Count of HA Passive devices */
  haPassive: number;
  /** Count of standalone (non-HA) devices */
  standalone: number;
  /** Distribution of PAN-OS versions */
  versionDistribution: Record<string, number>;
  /** Distribution of device models */
  modelDistribution: Record<string, number>;
  /** Distribution of device families */
  familyDistribution?: Record<string, number>;
  /** Distribution of device groups */
  deviceGroupDistribution?: Record<string, number>;
}

/**
 * Resource distribution range for charts
 */
export interface DistributionRange {
  /** Display label (e.g., "0-25%") */
  label: string;
  /** Minimum value (inclusive) */
  min: number;
  /** Maximum value (exclusive) */
  max: number;
  /** Color for visualization */
  color: string;
  /** Gradient classes */
  gradient?: string;
  /** Count of devices in this range */
  count: number;
}

/**
 * Alert summary for dashboard
 */
export interface AlertSummary {
  /** Devices with CPU > threshold */
  highCpu: number;
  /** Devices with memory > threshold */
  highMemory: number;
  /** Devices with session utilization > threshold */
  highSessions: number;
  /** Disconnected devices */
  disconnected: number;
  /** Devices in critical status */
  critical: number;
  /** Total active alerts */
  totalAlerts: number;
}

/**
 * Uptime statistics
 */
export interface UptimeStats {
  /** Average uptime in minutes */
  avg: number;
  /** Maximum uptime in minutes */
  max: number;
  /** Minimum uptime in minutes */
  min: number;
  /** Devices rebooted in last 24 hours */
  recent: number;
}

/**
 * Security posture metrics
 */
export interface SecurityPosture {
  /** Overall security score (0-100) */
  score: number;
  /** Security grade */
  grade: 'A' | 'B' | 'C' | 'D' | 'F';
  /** Connectivity score factor */
  connectivityScore: number;
  /** Content version uniformity score */
  contentScore: number;
  /** HA compliance score */
  haScore: number;
  /** Resource health score */
  healthScore: number;
  /** Certificate health score */
  certScore: number;
}

// ═══════════════════════════════════════════════════════════════════════════════════
// UI STATE TYPES
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * View mode options for device display
 */
export type ViewMode = 'grid' | 'list' | 'compact';

/**
 * Sort field options
 */
export type SortField = 'hostname' | 'status' | 'cpu' | 'memory' | 'sessions' | 'uptime' | 'model' | 'version';

/**
 * Sort direction
 */
export type SortDirection = 'asc' | 'desc';

/**
 * Dashboard tab options
 */
export type DashboardTab = 'overview' | 'inventory' | 'analytics' | 'security' | 'commits';

/**
 * Filter state for device filtering
 */
export interface FilterState {
  /** Status filter */
  status: 'all' | HealthStatus;
  /** Connection filter */
  connection: 'all' | 'connected' | 'disconnected';
  /** HA state filter */
  haState: 'all' | 'active' | 'passive' | 'standalone';
  /** Model filter */
  model: string;
  /** Version filter */
  version: string;
  /** Device group filter */
  deviceGroup?: string;
  /** Search query */
  searchQuery: string;
}

/**
 * User preferences for persistence
 */
export interface UserPreferences {
  /** Selected view mode */
  viewMode: ViewMode;
  /** Auto-refresh enabled */
  autoRefresh: boolean;
  /** Show analytics dashboard */
  showAnalytics: boolean;
  /** Show secondary Panorama */
  showSecondary: boolean;
  /** Default tab on load */
  defaultTab: DashboardTab;
  /** Current sort field */
  sortField: SortField;
  /** Current sort direction */
  sortDirection: SortDirection;
  /** Expanded panel IDs */
  expandedPanels: string[];
  /** Compact mode */
  compactMode: boolean;
  /** Theme preference */
  theme: 'light' | 'dark' | 'system';
}

// ═══════════════════════════════════════════════════════════════════════════════════
// EXPORT DATA TYPES
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Export data structure for JSON export
 */
export interface ExportData {
  /** Export timestamp */
  exported_at: string;
  /** Export format version */
  format_version: string;
  /** Total devices exported */
  total_devices: number;
  /** Summary statistics */
  summary: HealthDataResponse | null;
  /** Fleet metrics at time of export */
  fleet_metrics: FleetMetrics | null;
  /** Security posture */
  security_posture?: SecurityPosture;
  /** Device records */
  devices: FirewallHealth[];
  /** Panorama info */
  panorama?: PanoramaSystemInfo;
}

/**
 * Export format options
 */
export type ExportFormat = 'json' | 'csv' | 'pdf' | 'xlsx';

/**
 * Export configuration
 */
export interface ExportConfig {
  /** Export format */
  format: ExportFormat;
  /** Include device details */
  includeDevices: boolean;
  /** Include analytics */
  includeAnalytics: boolean;
  /** Include security posture */
  includeSecurity: boolean;
  /** Date range for historical data */
  dateRange?: {
    start: string;
    end: string;
  };
}

// ═══════════════════════════════════════════════════════════════════════════════════
// UTILITY TYPES
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Status configuration for visual display
 */
export interface StatusConfig {
  /** Icon component */
  icon: any;
  /** Display label */
  label: string;
  /** Primary color (hex) */
  color: string;
  /** Background color with alpha */
  bg: string;
  /** Border color */
  border: string;
  /** Glow/shadow color */
  glow: string;
  /** Gradient classes */
  gradient: string;
  /** Dot color class */
  dot: string;
}

/**
 * HA state configuration for visual display
 */
export interface HAConfig {
  /** Display label */
  label: string;
  /** Primary color */
  color: string;
  /** Background color with alpha */
  bg: string;
  /** Border color */
  border: string;
  /** Dot color */
  dot: string;
}

/**
 * Sort option for dropdown menu
 */
export interface SortOption {
  /** Sort field identifier */
  field: SortField;
  /** Display label */
  label: string;
  /** Icon component */
  icon: any;
}

/**
 * Resource threshold configuration
 */
export interface ResourceThresholds {
  cpuWarning: number;
  cpuCritical: number;
  memoryWarning: number;
  memoryCritical: number;
  diskWarning: number;
  diskCritical: number;
  sessionWarning: number;
  sessionCritical: number;
  licenseWarning: number;
  licenseCritical: number;
}

/**
 * API error response
 */
export interface ApiError {
  /** Error code */
  code: string;
  /** Error message */
  message: string;
  /** Additional details */
  details?: Record<string, any>;
  /** HTTP status code */
  status?: number;
}

/**
 * Loading state for async operations
 */
export interface LoadingState {
  /** Whether loading is in progress */
  loading: boolean;
  /** Whether this is a refresh (vs initial load) */
  refreshing: boolean;
  /** Error message if failed */
  error: string | null;
  /** Last successful load timestamp */
  lastUpdated: Date | null;
}