/**
 * FIRESIGHT Type Definitions
 * Phase 4: Predictive Firewall Intelligence Monitor
 *
 * TypeScript types mirroring the Rust backend models for type-safe
 * frontend development.
 */

// ═══════════════════════════════════════════════════════════════════════════════
// FIREWALL IDENTITY
// ═══════════════════════════════════════════════════════════════════════════════

/** High Availability role */
export type HaRole =
	| 'active'
	| 'passive'
	| 'active_primary'
	| 'active_secondary'
	| 'tentative'
	| 'non_functional'
	| 'suspended'
	| 'standalone'
	| 'initial'
	| 'unknown';

/** Complete firewall identity information */
export interface FirewallIdentity {
	hostname: string;
	model: string;
	serial: string;
	panos_version: string;
	uptime: string;
	ha_role: HaRole | null;
	management_ip: string;
	app_version?: string;
	threat_version?: string;
	wildfire_version?: string;
	url_version?: string;
}

/** Firewall list entry for the UI selector */
export interface FirewallListEntry {
	id: string;
	hostname: string;
	model: string;
	management_ip: string;
	ha_role: HaRole | null;
	monitoring_active: boolean;
}

// ═══════════════════════════════════════════════════════════════════════════════
// METRIC TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/** Metric unit types */
export type FiresightMetricUnit =
	| 'percent'
	| 'count'
	| 'bytes_per_sec'
	| 'packets_per_sec'
	| 'milliseconds'
	| 'seconds'
	| 'boolean'
	| 'raw'
	| 'kbps'
	| 'mbps'
	| 'gbps';

/** Data channel source */
export type DataChannel = 'api' | 'ssh' | 'derived';

/** Generic metric point for FIRESIGHT */
export interface FiresightMetricPoint {
	timestamp: string;
	name: string;
	value: number;
	unit: FiresightMetricUnit;
	source: DataChannel;
	tags: Record<string, string>;
}

// ═══════════════════════════════════════════════════════════════════════════════
// RESOURCE SNAPSHOT
// ═══════════════════════════════════════════════════════════════════════════════

/** Per-dataplane CPU utilization */
export interface DataplaneCpu {
	dp_id: number;
	core_id: number;
	utilization_pct: number;
}

/** Comprehensive resource snapshot from the firewall */
export interface ResourceSnapshot {
	timestamp: string;
	dp_cpu: DataplaneCpu[];
	mp_cpu: number;
	memory_used_pct: number;
	memory_used_mb: number;
	memory_total_mb: number;
	packet_buffer_pct: number;
	packet_descriptor_pct: number;
	session_count: number;
	session_max: number;
	session_utilization_pct: number;
	cps: number;
	throughput_kbps: number;
	swap_used_pct?: number;
	disk_used_pct?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// COUNTER METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/** Counter severity classification */
export type CounterSeverity = 'drop' | 'discard' | 'warning' | 'info' | 'error';

/** Counter metric from `show counter global` */
export interface CounterMetric {
	timestamp: string;
	category: string;
	name: string;
	value: number;
	severity: CounterSeverity;
	description?: string;
	aspect?: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// PACKET BUFFER PROTECTION
// ═══════════════════════════════════════════════════════════════════════════════

/** PBP zone status */
export interface PbpZone {
	zone_name: string;
	utilization_pct: number;
	activation_threshold: number;
	activated: boolean;
}

/** Blocked IP from PBP */
export interface PbpBlockedIp {
	ip: string;
	zone: string;
	blocked_since: string;
	reason: string;
	threat_id: number;
}

/** Packet Buffer Protection status */
export interface PbpStatus {
	timestamp: string;
	globally_activated: boolean;
	activated_zones: PbpZone[];
	blocked_ips: PbpBlockedIp[];
	total_sessions_discarded: number;
	total_packets_dropped: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// SESSION METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/** Detailed session metrics */
export interface SessionMetrics {
	timestamp: string;
	active_sessions: number;
	max_sessions: number;
	utilization_pct: number;
	cps: number;
	tcp_active: number;
	udp_active: number;
	icmp_active: number;
	tcp_halfopen: number;
	aged_out: number;
	discard: number;
	num_predict: number;
	ssl_proxy_sessions?: number;
	gp_sessions?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// HIGH AVAILABILITY STATE
// ═══════════════════════════════════════════════════════════════════════════════

/** Detailed HA state information */
export interface FiresightHaState {
	timestamp: string;
	enabled: boolean;
	local_state: HaRole;
	peer_state: HaRole;
	peer_ip: string;
	config_synced: boolean;
	running_sync: string;
	running_sync_enabled: boolean;
	preemptive: boolean;
	last_failover?: string;
	failover_reason?: string;
	link1_status?: string;
	link2_status?: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// INTERFACE METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/** Interface operational state */
export type InterfaceState = 'up' | 'down' | 'admin_down' | 'unknown';

/** Interface statistics */
export interface InterfaceMetric {
	name: string;
	state: InterfaceState;
	speed: string;
	rx_bytes: number;
	tx_bytes: number;
	rx_packets: number;
	tx_packets: number;
	rx_errors: number;
	tx_errors: number;
	rx_drops: number;
	tx_drops: number;
	crc_errors?: number;
	runts?: number;
	giants?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// ROUTING METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/** BGP peer state */
export type BgpPeerState =
	| 'established'
	| 'active'
	| 'connect'
	| 'idle'
	| 'open_sent'
	| 'open_confirm'
	| 'unknown';

/** BGP peer information */
export interface BgpPeer {
	peer_name: string;
	peer_ip: string;
	peer_as: number;
	state: BgpPeerState;
	prefixes_received: number;
	uptime: string;
	last_error?: string;
}

/** IPSec tunnel state */
export type IpsecTunnelState = 'active' | 'inactive' | 'init' | 'unknown';

/** IPSec tunnel information */
export interface IpsecTunnel {
	tunnel_name: string;
	peer_ip: string;
	local_spi: string;
	remote_spi: string;
	state: IpsecTunnelState;
	encap: string;
	bytes_in?: number;
	bytes_out?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// GLOBALPROTECT METRICS
// ═══════════════════════════════════════════════════════════════════════════════

/** GlobalProtect gateway statistics */
export interface GpGatewayStats {
	timestamp: string;
	active_tunnels: number;
	max_tunnels: number;
	total_users: number;
	bandwidth_in_kbps: number;
	bandwidth_out_kbps: number;
	tunnel_failures_1h?: number;
	auth_failures_1h?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// FIRESIGHT ALERTS
// ═══════════════════════════════════════════════════════════════════════════════

/** FIRESIGHT alert severity */
export type FiresightAlertSeverity = 'info' | 'warning' | 'critical' | 'prediction';

/** FIRESIGHT-specific alert */
export interface FiresightAlert {
	id: string;
	firewall_id: string;
	severity: FiresightAlertSeverity;
	signal_name: string;
	metric_name: string;
	metric_value: number;
	threshold: number;
	prediction_eta_secs?: number;
	scenario: string;
	message: string;
	recommended_action?: string;
	created_at: string;
	acknowledged_at?: string;
	resolved_at?: string;
	notes?: string;
}

/** Alert severity colors */
export const ALERT_COLORS: Record<FiresightAlertSeverity, string> = {
	info: '#00f0ff',
	warning: '#ffb800',
	critical: '#ff3366',
	prediction: '#a855f7'
};

// ═══════════════════════════════════════════════════════════════════════════════
// SCENARIO DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/** Loop tier for command scheduling */
export type LoopTier = 'fast' | 'medium' | 'slow' | 'on_demand';

/** Command configuration for the loop engine */
export interface LoopCommand {
	command: string;
	tier: LoopTier;
	timeout_secs: number;
	parser: string;
	enabled: boolean;
}

/** Widget grid position */
export interface GridPosition {
	x: number;
	y: number;
	w: number;
	h: number;
}

/** Widget types available in FIRESIGHT */
export type WidgetType =
	| 'area-chart'
	| 'line-chart'
	| 'gauge'
	| 'bar-chart'
	| 'heatmap'
	| 'donut'
	| 'sparkline'
	| 'sankey'
	| 'treemap'
	| 'timeline'
	| 'table'
	| 'stat-card'
	| 'log-stream'
	| 'console';

/** Dashboard widget configuration */
export interface DashboardWidget {
	id: string;
	type: WidgetType;
	title: string;
	grid_position: GridPosition;
	metric_bindings: string[];
	config: Record<string, unknown>;
}

/** Dashboard layout configuration */
export interface FiresightDashboardLayout {
	widgets: DashboardWidget[];
}

/** FIRESIGHT scenario definition */
export interface FiresightScenario {
	id: string;
	name: string;
	icon: string;
	description: string;
	metrics: string[];
	ssh_commands: LoopCommand[];
	alert_overrides: Record<string, number>;
	log_keywords: string[];
	is_builtin: boolean;
	layout?: FiresightDashboardLayout;
}

/** Builtin scenario identifiers */
export type BuiltinScenario =
	| 'general_health'
	| 'packet_buffer_crisis'
	| 'session_exhaustion'
	| 'threat_storm'
	| 'ha_failover'
	| 'global_protect'
	| 'routing_vpn'
	| 'throughput_analysis'
	| 'commit_jobs'
	| 'resource_deep_dive';

/** Scenario metadata */
export const BUILTIN_SCENARIOS: Record<BuiltinScenario, { name: string; icon: string }> = {
	general_health: { name: 'General Health', icon: '🔍' },
	packet_buffer_crisis: { name: 'Packet Buffer Crisis', icon: '🔥' },
	session_exhaustion: { name: 'Session Exhaustion', icon: '⚡' },
	threat_storm: { name: 'Threat Storm', icon: '🛡️' },
	ha_failover: { name: 'HA Failover', icon: '🔄' },
	global_protect: { name: 'GlobalProtect', icon: '📡' },
	routing_vpn: { name: 'Routing & VPN', icon: '🌐' },
	throughput_analysis: { name: 'Throughput Analysis', icon: '📊' },
	commit_jobs: { name: 'Commit & Jobs', icon: '🔧' },
	resource_deep_dive: { name: 'Resource Deep Dive', icon: '🧠' }
};

// ═══════════════════════════════════════════════════════════════════════════════
// PREDICTION ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/** Trend direction */
export type TrendDirection = 'rising' | 'falling' | 'stable' | 'volatile';

/** Prediction method used */
export type PredictionMethod =
	| 'linear_regression'
	| 'exponential_moving_average'
	| 'rate_of_change'
	| 'standard_deviation_band'
	| 'seasonal_decomposition';

/** Prediction from the analytics engine */
export interface FiresightPrediction {
	metric_name: string;
	current_value: number;
	projected_value: number;
	threshold: number;
	eta_seconds?: number;
	confidence: number;
	trend: TrendDirection;
	method: PredictionMethod;
	updated_at: string;
}

/** Prediction severity based on time-to-threshold */
export type PredictionSeverity = 'safe' | 'advisory' | 'warning' | 'critical' | 'imminent';

/** Get prediction severity based on ETA */
export function getPredictionSeverity(etaSeconds: number | null | undefined): PredictionSeverity {
	if (etaSeconds === null || etaSeconds === undefined || etaSeconds < 0) {
		return 'safe';
	}
	if (etaSeconds < 120) return 'imminent'; // < 2 min
	if (etaSeconds < 600) return 'critical'; // < 10 min
	if (etaSeconds < 1800) return 'warning'; // < 30 min
	if (etaSeconds < 3600) return 'advisory'; // < 60 min
	return 'safe';
}

/** Format time-to-threshold for display */
export function formatTimeToThreshold(etaSeconds: number | null | undefined): string {
	if (etaSeconds === null || etaSeconds === undefined) return 'N/A';
	if (etaSeconds <= 0) return 'Imminent';

	if (etaSeconds < 60) return `${etaSeconds}s`;
	if (etaSeconds < 3600) return `${Math.floor(etaSeconds / 60)}m`;
	const hours = Math.floor(etaSeconds / 3600);
	const mins = Math.floor((etaSeconds % 3600) / 60);
	return `${hours}h ${mins}m`;
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG ENTRIES
// ═══════════════════════════════════════════════════════════════════════════════

/** Log source types */
export type LogSourceType = 'system' | 'threat' | 'traffic' | 'config' | 'console' | 'ha';

/** Log severity levels */
export type LogSeverity = 'informational' | 'low' | 'medium' | 'high' | 'critical';

/** FIRESIGHT log entry */
export interface FiresightLogEntry {
	id: string;
	timestamp: string;
	source: LogSourceType;
	severity: LogSeverity;
	message: string;
	fields: Record<string, string>;
	highlighted: boolean;
	pinned: boolean;
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOOP STATUS
// ═══════════════════════════════════════════════════════════════════════════════

/** Loop engine status */
export interface LoopStatus {
	running: boolean;
	last_poll_at?: string;
	next_poll_in_secs: number;
	command_queue_depth: number;
	errors_last_cycle: number;
	current_tier: LoopTier;
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONNECTION STATUS
// ═══════════════════════════════════════════════════════════════════════════════

/** Connection status for a firewall */
export interface FiresightConnectionStatus {
	firewall_id: string;
	api_healthy: boolean;
	ssh_healthy: boolean;
	api_latency_ms: number;
	ssh_latency_ms: number;
	circuit_breaker_open: boolean;
	last_api_call?: string;
	last_ssh_command?: string;
}

/** Connection health state */
export type ConnectionHealthState = 'healthy' | 'degraded' | 'disconnected' | 'unknown';

/** Get overall connection health */
export function getConnectionHealth(status: FiresightConnectionStatus): ConnectionHealthState {
	if (status.circuit_breaker_open) return 'disconnected';
	if (status.api_healthy && status.ssh_healthy) return 'healthy';
	if (status.api_healthy || status.ssh_healthy) return 'degraded';
	return 'disconnected';
}

// ═══════════════════════════════════════════════════════════════════════════════
// RESPONSE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/** Standard response wrapper from backend */
export interface FiresightResponse<T> {
	success: boolean;
	data: T | null;
	error: string | null;
	timestamp: string;
}

/** Full FIRESIGHT snapshot for the dashboard */
export interface FiresightSnapshot {
	firewall_id: string;
	identity: FirewallIdentity | null;
	resources: ResourceSnapshot | null;
	sessions: SessionMetrics | null;
	pbp: PbpStatus | null;
	ha: FiresightHaState | null;
	connection: FiresightConnectionStatus;
	loop_status: LoopStatus;
	active_alerts: FiresightAlert[];
	predictions: FiresightPrediction[];
	timestamp: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// UI-SPECIFIC TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/** Tab identifiers for the FIRESIGHT dashboard */
export type FiresightTab =
	| 'overview'
	| 'counters'
	| 'resources'
	| 'sessions'
	| 'threats'
	| 'logs'
	| 'interfaces'
	| 'ha'
	| 'globalprotect'
	| 'vpn'
	| 'console';

/** Tab configuration */
export interface TabConfig {
	id: FiresightTab;
	label: string;
	icon: string;
	badge?: number;
	disabled?: boolean;
}

/** Default tab configuration */
export const DEFAULT_TABS: TabConfig[] = [
	{ id: 'overview', label: 'Overview', icon: 'layout-dashboard' },
	{ id: 'counters', label: 'Counters', icon: 'list-numbers' },
	{ id: 'resources', label: 'Resources', icon: 'cpu' },
	{ id: 'sessions', label: 'Sessions', icon: 'users' },
	{ id: 'threats', label: 'Threats', icon: 'shield-alert' },
	{ id: 'logs', label: 'Logs', icon: 'file-text' },
	{ id: 'interfaces', label: 'Interfaces', icon: 'network' },
	{ id: 'ha', label: 'HA', icon: 'refresh-cw' },
	{ id: 'globalprotect', label: 'GlobalProtect', icon: 'globe' },
	{ id: 'vpn', label: 'VPN', icon: 'lock' },
	{ id: 'console', label: 'Console', icon: 'terminal' }
];

/** Hero metric card configuration */
export interface HeroMetricConfig {
	id: string;
	label: string;
	metric_key: string;
	unit: string;
	format?: 'number' | 'percent' | 'bytes' | 'duration';
	warning_threshold?: number;
	critical_threshold?: number;
	invert_threshold?: boolean; // For metrics where lower is worse
}

/** Default hero metrics */
export const DEFAULT_HERO_METRICS: HeroMetricConfig[] = [
	{
		id: 'health',
		label: 'Health',
		metric_key: 'health_score',
		unit: '%',
		format: 'percent',
		warning_threshold: 80,
		critical_threshold: 60
	},
	{
		id: 'sessions',
		label: 'Sessions',
		metric_key: 'session_count',
		unit: '',
		format: 'number'
	},
	{
		id: 'cpu',
		label: 'CPU',
		metric_key: 'dp_cpu_avg',
		unit: '%',
		format: 'percent',
		warning_threshold: 70,
		critical_threshold: 85
	},
	{
		id: 'memory',
		label: 'Memory',
		metric_key: 'memory_used_pct',
		unit: '%',
		format: 'percent',
		warning_threshold: 75,
		critical_threshold: 90
	},
	{
		id: 'pbp',
		label: 'Pkt Buf',
		metric_key: 'packet_buffer_pct',
		unit: '%',
		format: 'percent',
		warning_threshold: 40,
		critical_threshold: 60
	}
];

// ═══════════════════════════════════════════════════════════════════════════════
// CHART TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/** Time range for charts */
export type ChartTimeRange = '5m' | '15m' | '30m' | '1h' | '4h' | '12h' | '24h';

/** Chart data point */
export interface ChartDataPoint {
	timestamp: string;
	value: number;
	label?: string;
}

/** Chart series */
export interface ChartSeries {
	id: string;
	label: string;
	color: string;
	data: ChartDataPoint[];
	visible?: boolean;
}

/** Process information from show system resources */
export interface ProcessInfo {
	pid: number;
	user: string;
	cpu_pct: number;
	mem_pct: number;
	vsz: number;
	rss: number;
	command: string;
}

/** Process table snapshot */
export interface ProcessTable {
	timestamp: string;
	processes: ProcessInfo[];
	total_cpu: number;
	total_memory_pct: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// DESIGN SYSTEM TOKENS
// ═══════════════════════════════════════════════════════════════════════════════

/** FIRESIGHT design tokens */
export const FIRESIGHT_TOKENS = {
	colors: {
		bgPrimary: '#0A0E1A',
		bgCard: 'rgba(15, 23, 42, 0.6)',
		bgCardHover: 'rgba(15, 23, 42, 0.8)',
		border: 'rgba(100, 116, 139, 0.2)',
		neonCyan: '#00F0FF',
		neonViolet: '#A855F7',
		neonGreen: '#22C55E',
		neonAmber: '#FFB800',
		neonRed: '#FF3366',
		neonOrange: '#FF6B35',
		neonMagenta: '#FF00FF'
	},
	fonts: {
		display: "'Orbitron', monospace",
		body: "'Inter', sans-serif",
		mono: "'JetBrains Mono', monospace"
	}
} as const;

/** Get status color based on value and thresholds */
export function getStatusColor(
	value: number,
	warningThreshold: number,
	criticalThreshold: number,
	invert = false
): string {
	const check = invert ? value < criticalThreshold : value >= criticalThreshold;
	const checkWarn = invert ? value < warningThreshold : value >= warningThreshold;

	if (check) return FIRESIGHT_TOKENS.colors.neonRed;
	if (checkWarn) return FIRESIGHT_TOKENS.colors.neonAmber;
	return FIRESIGHT_TOKENS.colors.neonGreen;
}
