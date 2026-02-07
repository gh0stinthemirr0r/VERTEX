// ═══════════════════════════════════════════════════════════════════════════════
// PA-TACENG TypeScript Types - Matches Rust Backend Models
// ═══════════════════════════════════════════════════════════════════════════════

export type Severity = 'Critical' | 'High' | 'Medium' | 'Low' | 'Info';
export type HealthGrade = 'A' | 'B' | 'C' | 'D' | 'F';
export type SessionStatus = 'Initializing' | 'Connecting' | 'Running' | 'Paused' | 'Completed' | 'Failed' | 'Cancelled' | 'Pending' | 'Queued';
export type ExecutionStatus = 'Success' | 'Failed' | 'Timeout' | 'ConnectionError' | 'ParseError';

// ═══════════════════════════════════════════════════════════════════════════════
// Bucket Types - 46 buckets across 8 tiers
// ═══════════════════════════════════════════════════════════════════════════════

export type BucketType =
	// Tier 1: Critical Infrastructure
	| 'IdentityEnvironment'
	| 'FastLoop'
	| 'HaStateDetail'
	| 'ChassisHealth'
	| 'ManagementPlane'
	| 'DataplaneDeepDive'
	// Tier 2: Network Infrastructure
	| 'InterfacePhysical'
	| 'InterfaceLogical'
	| 'AggregateLacp'
	| 'RoutingAdvanced'
	| 'BgpNeighbors'
	| 'OspfAdjacency'
	| 'StaticRouteValidation'
	// Tier 3: Security Services
	| 'SecurityPolicy'
	| 'NatPolicy'
	| 'AppIdEngine'
	| 'ContentIdEngine'
	| 'ThreatPrevention'
	| 'UrlFiltering'
	| 'WildfireStatus'
	| 'SslDecryption'
	| 'DecryptionExclusions'
	| 'DosProtection'
	| 'ZoneProtection'
	| 'DataFiltering'
	// Tier 4: VPN Services
	| 'GlobalProtectAuth'
	| 'GlobalProtectDeep'
	| 'GlobalProtectClientless'
	| 'VpnTunnels'
	| 'IkeGateway'
	| 'SiteToSiteVpn'
	// Tier 5: Identity & Access
	| 'UserIdMapping'
	| 'UserIdRedistribution'
	| 'GroupMapping'
	| 'AuthenticationServers'
	// Tier 6: Logging & Monitoring
	| 'LoggingPressure'
	| 'LogForwarding'
	| 'SnmpSyslog'
	// Tier 7: Advanced Features
	| 'DnsProxy'
	| 'CertificateHealth'
	| 'SdWan'
	| 'QosStatus'
	| 'IoTSecurity'
	// Tier 8: Cloud & Virtualization
	| 'VmSeriesHealth'
	| 'CloudConnectivity'
	| 'PanoramaConnection';

// ═══════════════════════════════════════════════════════════════════════════════
// Session Types
// ═══════════════════════════════════════════════════════════════════════════════

export interface StartSessionRequest {
	host: string;
	port?: number;
	username: string;
	password?: string;
	mode?: string;
}

export interface SessionResponse {
	session_id: string;
	status: SessionStatus;
	message: string;
}

export interface SystemIdentity {
	hostname?: string;
	serial?: string;
	model?: string;
	version?: string;
	uptime?: string;
}

export interface DiagnosticSession {
	id: string;
	firewall_host: string;
	firewall_name?: string;
	started_at: string;
	ended_at?: string;
	status: SessionStatus;
	buckets_executed: BucketExecution[];
	findings: Finding[];
	health_score?: HealthScore;
	system_identity?: SystemIdentity;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Finding Types
// ═══════════════════════════════════════════════════════════════════════════════

export interface Finding {
	id: string;
	timestamp: string;
	bucket: BucketType;
	command: string;
	severity: Severity;
	category: string;
	title: string;
	description: string;
	evidence: string;
	recommendation: string;
	kb_articles: string[];
	auto_remediation?: AutoRemediation;
	trend?: FindingTrend;
	correlated_findings: string[];
}

export interface AutoRemediation {
	available: boolean;
	commands: string[];
	risk_level: string;
	requires_reboot: boolean;
}

export interface FindingTrend {
	direction: 'Improving' | 'Stable' | 'Degrading' | 'Unknown';
	previous_value?: string;
	current_value: string;
	change_percent?: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Health Score Types
// ═══════════════════════════════════════════════════════════════════════════════

export interface HealthScore {
	overall: number;
	grade: HealthGrade;
	tier_scores: Record<number, number>;
	category_scores: Record<string, CategoryScore>;
	contributing_factors: ContributingFactor[];
	calculated_at: string;
}

export interface CategoryScore {
	name: string;
	score: number;
	weight: number;
	findings_count: number;
	critical_count: number;
	high_count: number;
}

export interface ContributingFactor {
	category: string;
	impact: number;
	description: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Bucket Types
// ═══════════════════════════════════════════════════════════════════════════════

export interface BucketInfo {
	bucket_type: BucketType;
	name: string;
	tier: number;
	tier_name: string;
	commands: string[];
}

export interface BucketExecution {
	bucket_type: BucketType;
	execution_number: number;
	started_at: string;
	completed_at?: string;
	command_results: CommandResult[];
	bucket_findings: Finding[];
	triggered_by?: string;
}

export interface CommandResult {
	command_id: string;
	command: string;
	executed_at: string;
	duration_ms: number;
	raw_output: string;
	parsed_data?: ParsedOutput;
	execution_status: ExecutionStatus;
	error_message?: string;
	findings: Finding[];
	// Additional fields for UI tracking
	bucket_type?: BucketType;
	success?: boolean;
	error?: string;
}

export interface CommandExecutionResult {
	command: string;
	raw_output: string;
	parsed_output?: ParsedOutput;
	duration_ms: number;
	success: boolean;
}

export type ParsedOutput =
	| { type: 'KeyValue'; data: Record<string, string> }
	| { type: 'Table'; data: { headers: string[]; rows: string[][] } }
	| { type: 'Counters'; data: CounterData }
	| { type: 'SystemInfo'; data: SystemIdentity }
	| { type: 'Raw'; data: string };

export interface CounterData {
	timestamp: string;
	counters: Counter[];
	delta_mode: boolean;
}

export interface Counter {
	name: string;
	value: number;
	rate?: number;
	category: string;
	severity_indicator?: string;
	aspect?: string;
	description?: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Scenario Types
// ═══════════════════════════════════════════════════════════════════════════════

export type ScenarioGroupId =
	| 'PacketProcessingPcp'
	| 'DataplaneCpu'
	| 'PacketBufferDescriptor'
	| 'SessionTableCps'
	| 'NatBehaviors'
	| 'AppIdContentInspection'
	| 'Decryption'
	| 'LoggingImpact'
	| 'PolicyEvaluation'
	| 'HaTrafficEffects'
	| 'InterfaceHardware'
	| 'DiagnosticPitfalls'
	| 'EntTrafficPerformance'
	| 'EntSessionManagement'
	| 'EntNatTranslation'
	| 'EntDataplaneHealth'
	| 'EntLoggingTelemetry'
	| 'EntApplicationPatterns'
	| 'EntPolicyBehavior'
	| 'EntHighAvailability'
	| 'EntInterfacePath'
	| 'EntChangeInduced'
	| 'EntFailureAmplification'
	| 'EntDiagnosticConstraints';

export type ScenarioComplexity = 'Low' | 'Medium' | 'High';
export type ScenarioExecutionStatus = 'Pending' | 'Running' | 'Paused' | 'Completed' | 'Failed' | 'Cancelled';

export interface ScenarioGroupSummary {
	id: ScenarioGroupId;
	name: string;
	description: string;
	icon: string;
	color: string;
	scenario_count: number;
}

export interface ScenarioSummary {
	id: string;
	group_id: ScenarioGroupId;
	name: string;
	description: string;
	complexity: ScenarioComplexity;
	estimated_duration_seconds: number;
	symptom_count: number;
	step_count: number;
}

export interface Scenario {
	id: string;
	group_id: ScenarioGroupId;
	name: string;
	description: string;
	symptoms: string[];
	root_causes: string[];
	diagnostic_steps: ScenarioStep[];
	required_buckets: BucketType[];
	kb_articles: string[];
	estimated_duration_seconds: number;
	complexity: ScenarioComplexity;
}

export interface ScenarioStep {
	order: number;
	name: string;
	description: string;
	bucket_type: BucketType;
	commands: string[];
	timeout_seconds: number;
}

export interface ScenarioExecution {
	id: string;
	scenario_id: string;
	session_id: string;
	status: ScenarioExecutionStatus;
	current_step: number;
	total_steps: number;
	started_at: string;
	completed_at?: string;
	findings: Finding[];
	confidence_score: number;
	execution_duration_ms: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Report Types
// ═══════════════════════════════════════════════════════════════════════════════

export type ReportFormat = 'Pdf' | 'Excel' | 'Json' | 'ServiceNow' | 'Jira';

export interface ReportResult {
	format: ReportFormat;
	filename: string;
	size_bytes: number;
	data: string; // Base64 encoded
}

// ═══════════════════════════════════════════════════════════════════════════════
// Tier Configuration
// ═══════════════════════════════════════════════════════════════════════════════

export const TIER_CONFIG = {
	1: { name: 'Critical Infrastructure', color: '#ff0040' },
	2: { name: 'Network Infrastructure', color: '#ff6b00' },
	3: { name: 'Security Services', color: '#ffcc00' },
	4: { name: 'VPN Services', color: '#00ff88' },
	5: { name: 'Identity & Access', color: '#00d4ff' },
	6: { name: 'Logging & Monitoring', color: '#8b5cf6' },
	7: { name: 'Advanced Features', color: '#ff00ff' },
	8: { name: 'Cloud & Virtualization', color: '#00ffff' }
} as const;

export const SEVERITY_CONFIG = {
	Critical: { color: '#ff0040', weight: 50 },
	High: { color: '#ff6b00', weight: 25 },
	Medium: { color: '#ffcc00', weight: 10 },
	Low: { color: '#00d4ff', weight: 5 },
	Info: { color: '#8b5cf6', weight: 0 }
} as const;

export const GRADE_CONFIG = {
	A: { color: '#00ff88', minScore: 90 },
	B: { color: '#00d4ff', minScore: 80 },
	C: { color: '#ffcc00', minScore: 70 },
	D: { color: '#ff6b00', minScore: 60 },
	F: { color: '#ff0040', minScore: 0 }
} as const;
