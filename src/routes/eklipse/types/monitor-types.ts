// ═══════════════════════════════════════════════════════════════════════════════
// EKLIPSE Monitor TypeScript Types
// ═══════════════════════════════════════════════════════════════════════════════

// Data Source
export type DataSource = 'api' | 'ssh' | 'computed';

// Metric Categories
export type MetricCategory =
	| 'cpu'
	| 'memory'
	| 'sessions'
	| 'buffers'
	| 'throughput'
	| 'drops'
	| 'threats'
	| 'ha'
	| 'globalprotect'
	| 'routing'
	| 'interfaces'
	| 'logging'
	| 'certificates'
	| 'system';

// Metric Units
export type MetricUnit =
	| 'percent'
	| 'count'
	| 'bytes_per_sec'
	| 'packets_per_sec'
	| 'milliseconds'
	| 'seconds'
	| 'bytes'
	| 'boolean'
	| 'text';

// Alert Severity Levels
export type AlertSeverity = 'info' | 'advisory' | 'warning' | 'critical' | 'emergency' | 'resolved';

// Log Source
export type LogSource = 'api' | 'ssh' | 'prediction' | 'system' | 'ha' | 'threat';

// Alert Category
export type AlertCategory = 'threshold' | 'rate_of_change' | 'anomaly' | 'prediction' | 'pattern' | 'ha_drift' | 'system';

// Scenario IDs
export type ScenarioId =
	| 'overview'
	| 'packet_buffer_crisis'
	| 'session_capacity'
	| 'ha_health'
	| 'threat_investigation'
	| 'interface_diagnostics'
	| 'global_protect'
	| 'performance_baseline'
	| 'routing_stability'
	| 'compliance_audit'
	| 'custom';

// ═══════════════════════════════════════════════════════════════════════════════
// CORE DATA TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export interface MetricPoint {
	timestamp: Date;
	source: DataSource;
	category: MetricCategory;
	key: string;
	value: number;
	unit: MetricUnit;
	metadata?: Record<string, string>;
}

export interface SystemInfo {
	hostname: string;
	model: string;
	serial: string;
	sw_version: string;
	uptime: string;
	mgmt_ip?: string;
	ha_mode?: string;
}

export interface ResourceMetrics {
	cpuManagement: number;
	cpuDataplane: number;
	memoryManagement: number;
	memoryDataplane: number;
	packetBufferUsage: number;
	sessionUtilization: number;
	activeSessions: number;
	maxSessions: number;
	throughputIn: number;
	throughputOut: number;
	timestamp: Date;
}

export interface HaState {
	enabled: boolean;
	localState: string;
	peerState?: string;
	configSync?: string;
	runningSync?: string;
	preemptive: boolean;
}

export interface SessionInfo {
	active: number;
	max: number;
	tcp: number;
	udp: number;
	icmp: number;
	other: number;
	setupRate: number;
	teardownRate: number;
}

export interface PbpZoneState {
	zoneName: string;
	usagePercent: number;
	thresholdAlert: number;
	thresholdActivate: number;
	activated: boolean;
}

export interface PbpState {
	activated: boolean;
	bufferUsage: number;
	blockedIps: string[];
	zones: PbpZoneState[];
}

export interface CounterData {
	name: string;
	value: number;
	delta: number;
	rate: number;
	severity: string;
	category: string;
	aspect: string;
	description: string;
}

export interface InterfaceStats {
	name: string;
	state: string;
	speed: string;
	rxBytes: number;
	txBytes: number;
	rxPackets: number;
	txPackets: number;
	rxErrors: number;
	txErrors: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// ALERT TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export interface PredictedOutcome {
	scenarioId: string;
	scenarioName: string;
	description: string;
	confidence: number;
	estimatedTimeToImpact?: string;
	leadTimeMinutes?: number;
	triggerConditions: string[];
	mitigationSteps: string[];
}

export interface Alert {
	id: string;
	severity: AlertSeverity;
	category: AlertCategory;
	title: string;
	message: string;
	metric: string;
	currentValue?: number;
	threshold?: number;
	trend?: string;
	projectedBreach?: string;
	recommendedAction?: string;
	relatedMetrics: string[];
	predictedOutcome?: PredictedOutcome;
	timestamp: Date;
	acknowledged: boolean;
	tacengHandoff?: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export interface LogEntry {
	id: string;
	timestamp: Date;
	severity: AlertSeverity;
	source: LogSource;
	message: string;
	details?: string;
	rawOutput?: string;
	relatedMetric?: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONSOLE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export interface ConsoleOutput {
	id: string;
	command: string;
	output: string;
	highlighted: string;
	timestamp: Date;
	isAutomated: boolean;
	isPinned: boolean;
}

// ═══════════════════════════════════════════════════════════════════════════════
// SCENARIO & CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════

export interface DashboardLayout {
	primaryTiles: string[];
	secondaryTiles: string[];
	hiddenTiles: string[];
	enlargedTiles: string[];
}

export interface ChartSeries {
	metricKey: string;
	label: string;
	color: string;
	yAxis: string;
	enabled: boolean;
}

export interface LogFilter {
	source?: DataSource;
	severityMin?: AlertSeverity;
	categories: MetricCategory[];
	pattern?: string;
}

export interface ThresholdConfig {
	warning?: number;
	critical?: number;
	emergency?: number;
	rateOfChangeThreshold?: number;
	baselineDeviationSigma?: number;
}

export interface PollingProfile {
	name: string;
	identityIntervalSecs: number;
	fastIntervalSecs: number;
	mediumIntervalSecs: number;
	slowIntervalSecs: number;
}

export interface Scenario {
	id: ScenarioId;
	name: string;
	description: string;
	dashboardLayout: DashboardLayout;
	chartConfig: ChartSeries[];
	logFilters: LogFilter[];
	alertThresholds: Record<string, ThresholdConfig>;
	focusMetrics: MetricCategory[];
	pollingOverrides?: PollingProfile;
}

// ═══════════════════════════════════════════════════════════════════════════════
// TELEMETRY SNAPSHOT
// ═══════════════════════════════════════════════════════════════════════════════

export interface TelemetrySnapshot {
	systemInfo?: SystemInfo;
	resources: ResourceMetrics;
	haState?: HaState;
	sessionInfo?: SessionInfo;
	pbpState?: PbpState;
	interfaces: InterfaceStats[];
	topCounters: CounterData[];
	alerts: Alert[];
	timestamp: Date;
}

// ═══════════════════════════════════════════════════════════════════════════════
// MONITOR SESSION
// ═══════════════════════════════════════════════════════════════════════════════

export interface ChannelHealth {
	apiConnected: boolean;
	apiLastPoll?: Date;
	apiLatencyMs?: number;
	apiErrors: number;
	sshConnected: boolean;
	sshLastCommand?: Date;
	sshLatencyMs?: number;
	sshErrors: number;
}

export interface AlertCounts {
	info: number;
	advisory: number;
	warning: number;
	critical: number;
	emergency: number;
}

export interface MonitorSessionInfo {
	id: string;
	deviceId: string;
	deviceName: string;
	activeScenario: ScenarioId;
	startedAt: Date;
	isPaused: boolean;
	channelHealth: ChannelHealth;
	alertCount: AlertCounts;
}

export interface MonitorConfig {
	pollingProfile: PollingProfile;
	logBufferSize: number;
	metricBufferSize: number;
	enablePredictions: boolean;
	enableSoundAlerts: boolean;
	autoAcknowledgeResolved: boolean;
}

// ═══════════════════════════════════════════════════════════════════════════════
// WEBSOCKET MESSAGE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export type MonitorMessageType =
	| 'metric'
	| 'alert'
	| 'console'
	| 'log'
	| 'prediction'
	| 'health'
	| 'snapshot'
	| 'scenario_changed';

export interface MonitorMessage {
	type: MonitorMessageType;
	data: MetricPoint | Alert | ConsoleOutput | LogEntry | PredictedOutcome | ChannelHealth | TelemetrySnapshot | ScenarioId;
}

// Client commands
export type ClientCommandType =
	| 'command'
	| 'scenario'
	| 'focus'
	| 'pause'
	| 'config'
	| 'acknowledge_alert';

export interface ClientCommand {
	type: ClientCommandType;
	data: {
		command?: string;
		scenarioId?: ScenarioId;
		category?: MetricCategory;
		paused?: boolean;
		alertId?: string;
	} | MonitorConfig;
}

// ═══════════════════════════════════════════════════════════════════════════════
// UTILITY TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export interface Connection {
	id: string;
	name: string;
	host: string;
	apiKey?: string;
	type: 'panorama' | 'firewall';
}

export interface TimeSeriesData {
	id: string;
	label: string;
	color: string;
	data: { timestamp: Date; value: number }[];
	enabled: boolean;
	unit?: string;
	threshold?: { warning: number; critical: number };
}

// Helper functions for severity
export function getSeverityColor(severity: AlertSeverity): string {
	switch (severity) {
		case 'info': return '#00f0ff';
		case 'advisory': return '#ffaa00';
		case 'warning': return '#ff8800';
		case 'critical': return '#ff3366';
		case 'emergency': return '#ff0000';
		case 'resolved': return '#00ff88';
		default: return '#00f0ff';
	}
}

export function getSeverityLevel(severity: AlertSeverity): number {
	switch (severity) {
		case 'resolved': return 0;
		case 'info': return 1;
		case 'advisory': return 2;
		case 'warning': return 3;
		case 'critical': return 4;
		case 'emergency': return 5;
		default: return 0;
	}
}
