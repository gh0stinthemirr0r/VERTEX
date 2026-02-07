// ═══════════════════════════════════════════════════════════════════════════
// OVERWATCH — Predictive Firewall Intelligence & Monitoring Platform
// TypeScript Type Definitions
// ═══════════════════════════════════════════════════════════════════════════

// ── Channel Status ──
export type ChannelStatus = 'connected' | 'connecting' | 'disconnected' | 'error';

// ── Metric Categories ──
export type MetricCategory =
	| 'system'
	| 'session'
	| 'network'
	| 'security'
	| 'ha'
	| 'globalprotect'
	| 'vpn'
	| 'routing'
	| 'performance'
	| 'licensing'
	| 'content';

// ── Trend Direction ──
export type TrendDirection = 'rising' | 'falling' | 'stable' | 'volatile';

// ── Warning Tiers ──
export type WarningTier = 'advisory' | 'warning' | 'critical' | 'emergency';

// ── Delta Direction ──
export type DeltaDirection = 'increased' | 'decreased' | 'unchanged';

// ── Loop State ──
export type LoopState =
	| { type: 'stopped' }
	| { type: 'running'; iteration: number; startedAt: string }
	| { type: 'paused'; iteration: number; pausedAt: string }
	| { type: 'error'; iteration: number; error: string };

// ── Firewall Target ──
export interface FirewallTarget {
	connectionId: string;
	host: string;
	displayName: string;
	model?: string;
	serialNumber?: string;
	panOsVersion?: string;
}

// ── Session ──
export interface OverwatchSession {
	id: string;
	firewallTarget: FirewallTarget;
	activeScenario: string;
	apiChannelStatus: ChannelStatus;
	sshChannelStatus: ChannelStatus;
	startedAt: string;
	uptime: number;
	warnings: EarlyWarning[];
	activeLoops: LogLoop[];
}

// ── Delta Result ──
export interface DeltaResult {
	metricName: string;
	previousValue: number;
	currentValue: number;
	delta: number;
	deltaPercent: number;
	direction: DeltaDirection;
	isDrift: boolean;
	timestamp: string;
}

// ── Metric Snapshot ──
export interface MetricSnapshot {
	name: string;
	category: MetricCategory;
	value: number | string | boolean;
	unit: string;
	timestamp: string;
	trend?: TrendDirection;
	delta?: DeltaResult;
	warningLevel?: 'normal' | 'warning' | 'critical';
}

// ── Time Series Point ──
export interface TimeSeriesPoint {
	timestamp: string;
	value: number;
	predicted?: boolean;
}

// ── Time Series Data ──
export interface TimeSeriesData {
	metricName: string;
	points: TimeSeriesPoint[];
	predictionPoints?: TimeSeriesPoint[];
	timeToThreshold?: number;
}

// ── Early Warning ──
export interface EarlyWarning {
	id: string;
	tier: WarningTier;
	title: string;
	description: string;
	category: MetricCategory;
	triggerMetric: MetricSnapshot;
	correlatedMetrics: MetricSnapshot[];
	matchedPattern?: string;
	timeToImpact?: number;
	recommendedActions: string[];
	diagnosticCommands: string[];
	references: string[];
	raisedAt: string;
	updatedAt: string;
	acknowledged: boolean;
	acknowledgedBy?: string;
	acknowledgedAt?: string;
}

// ── Console Entry ──
export interface ConsoleEntry {
	timestamp: string;
	command: string;
	alias: string;
	rawOutput: string;
	duration: number;
	parsedMetrics?: MetricValue[];
	delta?: DeltaResult[];
	severity: 'normal' | 'warning' | 'error';
}

// ── Metric Value ──
export interface MetricValue {
	name: string;
	value: number;
	unit?: string;
}

// ── Log Loop ──
export interface LogLoop {
	id: string;
	name: string;
	commands: SshCommandDef[];
	interval: number;
	maxIterations?: number;
	deltaTracking: boolean;
	driftDetection: boolean;
	driftThreshold: number;
	persistRawOutput: boolean;
	bufferSize: number;
	state: LoopState;
}

// ── SSH Command Definition ──
export interface SshCommandDef {
	command: string;
	alias: string;
	timeout: number;
	parser: SshOutputParser;
	category: MetricCategory;
	expectedPatterns: string[];
	deltaTracking: boolean;
}

// ── SSH Output Parser Type ──
export type SshOutputParser =
	| { type: 'table'; delimiter: string; headers: boolean }
	| { type: 'keyValue'; separator: string }
	| { type: 'counters' }
	| { type: 'resourceMonitor' }
	| { type: 'logText'; severityPatterns: string[] }
	| { type: 'raw' }
	| { type: 'regex'; patterns: NamedPattern[] };

// ── Named Pattern ──
export interface NamedPattern {
	name: string;
	regex: string;
	dataType: 'string' | 'number' | 'boolean';
}

// ── Scenario Configuration ──
export interface ScenarioConfig {
	id: string;
	name: string;
	icon: string;
	description: string;
	activeBuckets: number[];
	dashboardMetrics: DashboardMetric[];
	charts: ChartConfig[];
	defaultLayout: string;
	counterFilters: string[];
	quickCommands: string[];
}

// ── Dashboard Metric ──
export interface DashboardMetric {
	name: string;
	label: string;
	icon: string;
	source: 'api' | 'ssh';
	format: MetricFormat;
	warningThreshold?: number;
	criticalThreshold?: number;
	trendEnabled: boolean;
}

// ── Metric Format ──
export type MetricFormat =
	| { type: 'number'; decimals?: number }
	| { type: 'percent'; decimals?: number }
	| { type: 'bytes'; unit: 'B' | 'KB' | 'MB' | 'GB' }
	| { type: 'duration'; unit: 's' | 'ms' | 'us' }
	| { type: 'rate'; unit: string }
	| { type: 'string' }
	| { type: 'boolean' };

// ── Chart Configuration ──
export interface ChartConfig {
	id: string;
	title: string;
	chartType: ChartType;
	series: ChartSeries[];
	timeRange: TimeRange;
	autoScale: boolean;
	showPredictions: boolean;
	refreshInterval: number;
}

// ── Chart Type ──
export type ChartType =
	| 'line'
	| 'area'
	| 'stackedArea'
	| 'bar'
	| 'stackedBar'
	| 'gauge'
	| 'heatmap'
	| 'sparkline'
	| 'scatter';

// ── Chart Series ──
export interface ChartSeries {
	id: string;
	metricName: string;
	label: string;
	color: string;
	fill?: boolean;
	showPoints?: boolean;
}

// ── Time Range ──
export interface TimeRange {
	start?: string;
	end?: string;
	duration?: number; // seconds
}

// ── Quick Command ──
export interface QuickCommand {
	label: string;
	icon: string;
	cmd: string;
	category: string;
}

// ── Counter Entry (Parsed) ──
export interface CounterEntry {
	name: string;
	value: number;
	rate: number;
	severity: CounterSeverity;
	aspect: string;
	description: string;
	category: string;
	delta?: number;
}

// ── Counter Severity ──
export type CounterSeverity = 'drop' | 'error' | 'warn' | 'info';

// ── HA State Info ──
export interface HaStateInfo {
	enabled: boolean;
	mode: 'active-passive' | 'active-active';
	localState: HaRole;
	peerState: HaRole;
	peerAddress?: string;
	configSynced: boolean;
	runningSynced: boolean;
	link1Status: 'up' | 'down';
	link2Status: 'up' | 'down';
	lastFailover?: string;
	preemptive: boolean;
}

// ── HA Role ──
export type HaRole =
	| 'active'
	| 'passive'
	| 'active_primary'
	| 'active_secondary'
	| 'tentative'
	| 'initial'
	| 'suspended'
	| 'non_functional'
	| 'standalone'
	| 'unknown';

// ── Resource Monitor Data ──
export interface ResourceMonitorData {
	timestamps: string[];
	dpCpu: number[];
	mpCpu: number[];
	throughputKbps: number[];
	sessionRate: number[];
	packetRate: number[];
}

// ── Interface Status ──
export interface InterfaceStatus {
	name: string;
	zone?: string;
	vsys?: string;
	state: 'up' | 'down' | 'admin-down';
	speed?: string;
	duplex?: string;
	rxBytes: number;
	txBytes: number;
	rxPackets: number;
	txPackets: number;
	rxErrors: number;
	txErrors: number;
	macAddress?: string;
	ipAddress?: string;
}

// ── Session Info ──
export interface SessionInfo {
	activeSessions: number;
	maxSessions: number;
	sessionUtilization: number;
	tcpActive: number;
	udpActive: number;
	icmpActive: number;
	sslDecryptActive: number;
	setupRate: number;
	teardownRate: number;
	pbpActive: boolean;
	pbpBlockedIps: number;
	packetBufferPct: number;
}

// ── System Resources ──
export interface SystemResources {
	mpCpu: number;
	dpCpu: DpCpuCore[];
	memoryUsedPct: number;
	memoryUsedMb: number;
	memoryTotalMb: number;
	diskUsedPct: number;
	diskUsedGb: number;
	diskTotalGb: number;
	loadAverage1m: number;
	loadAverage5m: number;
	loadAverage15m: number;
}

// ── DP CPU Core ──
export interface DpCpuCore {
	dpId: number;
	coreId: number;
	utilizationPct: number;
}

// ── Threat Log Entry ──
export interface ThreatLogEntry {
	receiveTime: string;
	severity: 'critical' | 'high' | 'medium' | 'low' | 'informational';
	threatType: string;
	threatName: string;
	threatId: number;
	sourceIp: string;
	destinationIp: string;
	sourcePort: number;
	destinationPort: number;
	protocol: string;
	application: string;
	action: string;
	rule: string;
	zone?: string;
}

// ── WebSocket Messages ──
export type WsMessage =
	| { type: 'metric_update'; name: string; data: MetricSnapshot }
	| { type: 'console_entry'; entry: ConsoleEntry }
	| { type: 'warning_raised'; warning: EarlyWarning }
	| { type: 'warning_escalated'; warningId: string; newTier: WarningTier }
	| { type: 'warning_resolved'; warningId: string }
	| { type: 'warning_acknowledged'; warningId: string; by: string }
	| { type: 'loop_iteration'; loopId: string; iteration: number }
	| { type: 'loop_state_changed'; loopId: string; state: LoopState }
	| { type: 'channel_status'; channel: 'api' | 'ssh'; status: ChannelStatus }
	| { type: 'pattern_matched'; pattern: string; severity: string; details: string }
	| { type: 'prediction'; metric: string; timeToThreshold: number; confidence: number }
	| { type: 'anomaly_detected'; metric: string; score: number; description: string }
	| { type: 'session_update'; session: Partial<OverwatchSession> };

// ── Layout Configuration ──
export interface LayoutConfig {
	id: string;
	name: string;
	columns: number;
	rows: number;
	panels: LayoutPanel[];
}

// ── Layout Panel ──
export interface LayoutPanel {
	id: string;
	view: ViewType;
	column: number;
	row: number;
	colSpan: number;
	rowSpan: number;
	config?: Record<string, unknown>;
}

// ── View Types ──
export type ViewType =
	| 'command-console'
	| 'metric-dashboard'
	| 'timeseries-chart'
	| 'counter-table'
	| 'resource-gauges'
	| 'threat-feed'
	| 'ha-status'
	| 'interface-grid'
	| 'alert-feed'
	| 'topology'
	| 'log-viewer'
	| 'prediction-panel'
	| 'heatmap'
	| 'correlation-graph';

// ── Syntax Highlighting Theme ──
export interface PanOsSyntaxTheme {
	commandVerb: string;
	commandNoun: string;
	commandModifier: string;
	ipAddress: string;
	subnet: string;
	macAddress: string;
	number: string;
	percentage: string;
	statusUp: string;
	statusDown: string;
	statusWarning: string;
	criticalKeyword: string;
	warningKeyword: string;
	infoKeyword: string;
	separator: string;
	tableHeader: string;
	timestamp: string;
	pipe: string;
	sectionHeader: string;
	counterName: string;
	counterValue: string;
}

// ── Default Syntax Theme ──
export const DEFAULT_SYNTAX_THEME: PanOsSyntaxTheme = {
	commandVerb: '#00E5FF',
	commandNoun: '#B388FF',
	commandModifier: '#80CBC4',
	ipAddress: '#FFD740',
	subnet: '#FFAB40',
	macAddress: '#FF80AB',
	number: '#84FFFF',
	percentage: '#69F0AE',
	statusUp: '#00E676',
	statusDown: '#FF1744',
	statusWarning: '#FFD600',
	criticalKeyword: '#FF1744',
	warningKeyword: '#FFD600',
	infoKeyword: '#00E5FF',
	separator: '#455A64',
	tableHeader: '#B388FF',
	timestamp: '#78909C',
	pipe: '#FF6E40',
	sectionHeader: '#E040FB',
	counterName: '#80DEEA',
	counterValue: '#A5D6A7',
};

// ── OVERWATCH Design Tokens ──
export const OVERWATCH_TOKENS = {
	colors: {
		bgPrimary: '#0a0e1a',
		bgSecondary: '#111827',
		bgTertiary: '#1a2332',
		bgGlass: 'rgba(17, 24, 39, 0.7)',
		neonCyan: '#00E5FF',
		neonViolet: '#B388FF',
		neonMagenta: '#E040FB',
		neonGreen: '#00E676',
		neonOrange: '#FF6E40',
		neonGold: '#FFD740',
		neonRed: '#FF1744',
		tierAdvisory: '#00E5FF',
		tierWarning: '#FFD740',
		tierCritical: '#FF6E40',
		tierEmergency: '#FF1744',
		statusUp: '#00E676',
		statusDown: '#FF1744',
		statusDegraded: '#FF6E40',
		statusUnknown: '#78909C',
		glassBorder: 'rgba(255, 255, 255, 0.08)',
		glassShadow: '0 8px 32px rgba(0, 0, 0, 0.4)',
	},
	timing: {
		transitionFast: '150ms',
		transitionNormal: '300ms',
		transitionSlow: '600ms',
		racingDuration: '3s',
		pulseDuration: '2s',
	},
	fonts: {
		display: "'Orbitron', sans-serif",
		body: "'Inter', sans-serif",
		mono: "'JetBrains Mono', monospace",
	},
} as const;

// ── Predefined Scenarios ──
export const SCENARIOS = {
	GENERAL_HEALTH: 'general_health',
	PBP_CRISIS: 'pbp_crisis',
	PERFORMANCE_TRIAGE: 'performance_triage',
	HA_FAILOVER: 'ha_failover',
	SECURITY_INCIDENT: 'security_incident',
	SESSION_ANALYSIS: 'session_analysis',
	VPN_DIAGNOSTICS: 'vpn_diagnostics',
	GLOBALPROTECT_ANALYSIS: 'globalprotect_analysis',
	NETWORK_TRIAGE: 'network_triage',
	CAPACITY_PLANNING: 'capacity_planning',
	CUSTOM: 'custom',
} as const;

// ── Scenario Configurations Array ──
export const SCENARIO_CONFIGS: ScenarioConfig[] = [
	{
		id: 'general_health',
		name: 'General Health',
		icon: 'Activity',
		description: 'Overall firewall health monitoring with balanced coverage',
		activeBuckets: [0, 1, 2],
		dashboardMetrics: [],
		charts: [],
		defaultLayout: 'grid-2x2',
		counterFilters: ['drop', 'error'],
		quickCommands: ['show system info', 'show session info']
	},
	{
		id: 'pbp_crisis',
		name: 'PBP Crisis Mode',
		icon: 'ShieldAlert',
		description: 'Packet Buffer Protection diagnostics',
		activeBuckets: [1],
		dashboardMetrics: [],
		charts: [],
		defaultLayout: 'grid-1x3',
		counterFilters: ['pktbuf', 'pbp', 'buffer'],
		quickCommands: ['show session packet-buffer-protection']
	},
	{
		id: 'performance_triage',
		name: 'Performance Triage',
		icon: 'Zap',
		description: 'CPU, memory, and throughput deep-dive',
		activeBuckets: [1, 2],
		dashboardMetrics: [],
		charts: [],
		defaultLayout: 'grid-2x2',
		counterFilters: ['resource', 'queue'],
		quickCommands: ['show running resource-monitor second last 10']
	},
	{
		id: 'ha_failover',
		name: 'HA Failover Analysis',
		icon: 'RefreshCw',
		description: 'High Availability state monitoring',
		activeBuckets: [0, 1],
		dashboardMetrics: [],
		charts: [],
		defaultLayout: 'grid-1x3',
		counterFilters: ['ha', 'sync'],
		quickCommands: ['show high-availability state']
	},
	{
		id: 'session_analysis',
		name: 'Session Analysis',
		icon: 'Network',
		description: 'Session table utilization and flow analysis',
		activeBuckets: [1, 2],
		dashboardMetrics: [],
		charts: [],
		defaultLayout: 'grid-2x2',
		counterFilters: ['session', 'flow'],
		quickCommands: ['show session info', 'show session meter']
	}
];

// ── Quick Commands Configuration ──
export const QUICK_COMMANDS: QuickCommand[] = [
	// System
	{ label: 'SysInfo', icon: 'Cpu', cmd: 'show system info', category: 'system' },
	{ label: 'Resources', icon: 'Activity', cmd: 'show system resources', category: 'system' },
	{ label: 'Disk', icon: 'HardDrive', cmd: 'show system disk-space', category: 'system' },
	{ label: 'Clock', icon: 'Clock', cmd: 'show clock', category: 'system' },
	{ label: 'Uptime', icon: 'Timer', cmd: 'show system info | match uptime', category: 'system' },

	// Sessions
	{ label: 'Sessions', icon: 'Network', cmd: 'show session info', category: 'session' },
	{ label: 'PBP', icon: 'Shield', cmd: 'show session packet-buffer-protection', category: 'session' },
	{ label: 'Meter', icon: 'Gauge', cmd: 'show session meter', category: 'session' },

	// Counters
	{ label: 'Drops', icon: 'AlertTriangle', cmd: 'show counter global filter delta yes | match "drop|discard|error"', category: 'counters' },
	{ label: 'All Counters', icon: 'BarChart', cmd: 'show counter global filter delta yes', category: 'counters' },
	{ label: 'PBP Counters', icon: 'ShieldAlert', cmd: 'show counter global filter delta yes | match "pktbuf|pbp|pbuf"', category: 'counters' },

	// Resources
	{ label: 'ResM 10s', icon: 'Zap', cmd: 'show running resource-monitor second last 10', category: 'resources' },
	{ label: 'ResM 60m', icon: 'TrendingUp', cmd: 'show running resource-monitor minute last 60', category: 'resources' },
	{ label: 'Backlogs', icon: 'Layers', cmd: 'show running resource-monitor ingress-backlogs', category: 'resources' },

	// Network
	{ label: 'Interfaces', icon: 'Wifi', cmd: 'show interface all', category: 'network' },
	{ label: 'Routes', icon: 'GitBranch', cmd: 'show routing route', category: 'network' },
	{ label: 'ARP', icon: 'Link', cmd: 'show arp all', category: 'network' },
	{ label: 'VPN', icon: 'Lock', cmd: 'show vpn ipsec-sa', category: 'network' },

	// HA
	{ label: 'HA State', icon: 'RefreshCw', cmd: 'show high-availability state', category: 'ha' },

	// Logs
	{ label: 'Crashlog', icon: 'Skull', cmd: 'less mp-log crashlog', category: 'logs' },
	{ label: 'SysLog', icon: 'FileText', cmd: 'less mp-log sysd.log', category: 'logs' },
	{ label: 'SysEvents', icon: 'AlertCircle', cmd: 'show system log system last 100', category: 'logs' },
];

// ── Platform Session Maximums ──
export const PLATFORM_SESSION_LIMITS: Record<string, number> = {
	'PA-220': 64000,
	'PA-440': 200000,
	'PA-450': 300000,
	'PA-460': 400000,
	'PA-3220': 1000000,
	'PA-3260': 2000000,
	'PA-5220': 4000000,
	'PA-5260': 8000000,
	'PA-5280': 16000000,
	'PA-7050': 40000000,
	'PA-7080': 80000000,
	'VM-50': 64000,
	'VM-100': 250000,
	'VM-300': 819200,
	'VM-500': 2000000,
	'VM-700': 8000000,
};

// ── Critical Counters ──
export const CRITICAL_COUNTERS = [
	'flow_rcv_dot1q_tag_err',
	'flow_rc_pkt_buf_dep',
	'flow_dos_pkt_ip_blocked_count',
	'flow_alloc_failed',
	'tcp_drop_out_of_wndw',
	'tcp_drop_graceful_close_timeout',
	'pktbuf_sys_low_water_mark',
	'flow_fwd_l3_mcast_drop',
	'session_install_error',
	'appid_proc_limit_exceeded',
];

// ── PBP Threat IDs ──
export const PBP_THREAT_IDS = {
	PACKET_DROP: 8507,
	SESSION_DISCARDED: 8508,
	IP_BLOCKED: 8509,
};
