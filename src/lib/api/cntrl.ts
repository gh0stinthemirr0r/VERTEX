/**
 * CNTRL Platform API Client
 *
 * Enterprise-grade Panorama API client that integrates with PA-GEN Connection Manager.
 * All API calls route through the connection manager for authentication and configuration.
 *
 * Architecture:
 * - pagenState: Connection Manager (handles auth, connection storage, health)
 * - panoramaState: Panorama-specific state (firewalls, device groups)
 * - This module: API methods that use the above for all operations
 */

import { invoke } from '@tauri-apps/api/core';
import { panoramaState } from '$state/panorama.svelte';
import { pagenState, type SavedConnection } from '$state/pagen.svelte';

// ═══════════════════════════════════════════════════════════════════════════════
// Types
// ═══════════════════════════════════════════════════════════════════════════════

export interface DeviceGroup {
	name: string;
	description?: string;
	devices?: string[];
}

export interface PolicyRule {
	name: string;
	uuid?: string;
	description?: string;
	action?: string;
	location?: string;
	type?: string;
	source_zone?: string;
	source_address?: string;
	user?: string;
	destination_zone?: string;
	destination_address?: string;
	application?: string;
	service?: string;
	tags?: string[];
	disabled?: boolean;
	hit_count?: number;
	last_hit?: string;
}

export interface RuleHitCount {
	rule_name: string;
	rule_uuid?: string;
	hit_count: number;
	last_hit?: string;
	last_reset?: string;
}

export interface HitmapAnalysis {
	device_group: string;
	analysis_id: string;
	time_range_days: number;
	rules: RuleHitData[];
	summary: AnalysisSummary;
	cold_rules: ColdRuleInfo[];
	hot_rules: TopRuleInfo[];
	generated_at: string;
}

export interface RuleHitData {
	rule_uuid: string;
	rule_name: string;
	rule_position: number;
	total_hits: number;
	current_hits: number;
	hit_trend: string;
	last_hit_time: string | null;
	days_without_hits: number | null;
	health_score: number;
}

export interface AnalysisSummary {
	total_rules: number;
	total_hits: number;
	active_rules: number;
	cold_rules_count: number;
	hot_rules_count: number;
	average_hits_per_rule: number;
}

export interface ColdRuleInfo {
	rule_uuid: string;
	rule_name: string;
	rule_position: number;
	days_cold: number;
	last_hit: string | null;
}

export interface TopRuleInfo {
	rule_uuid: string;
	rule_name: string;
	rule_position: number;
	hits: number;
	percent_of_total: number;
}

export interface SessionInfo {
	session_id: string;
	source_ip: string;
	source_port: number;
	destination_ip: string;
	destination_port: number;
	protocol: string;
	application: string;
	rule_name?: string;
	source_zone?: string;
	destination_zone?: string;
	source_user?: string;
	state: string;
	start_time?: string;
	bytes_sent?: number;
	bytes_received?: number;
}

export interface SessionSearchResult {
	sessions: SessionInfo[];
	total_count: number;
	page: number;
	page_size: number;
}

export interface PolicyDensityData {
	device_group: string;
	total_rules: number;
	rules_by_zone: Record<string, number>;
	rules_by_application: Record<string, number>;
	complexity_score: number;
}

// ─────────────────────────────────────────────────────────────────────────────
// Panorama Dashboard / Panopticus Types
// ─────────────────────────────────────────────────────────────────────────────

export interface DeviceHealth {
	device_id: string;
	hostname: string;
	status: 'healthy' | 'warning' | 'critical' | 'unknown';
	cpu_usage: number;
	memory_usage: number;
	disk_usage: number;
	session_count: number;
	uptime_seconds: number;
	last_check: string;
}

export interface OrgHealth {
	total_devices: number;
	healthy_devices: number;
	warning_devices: number;
	critical_devices: number;
	average_cpu: number;
	average_memory: number;
	total_sessions: number;
	last_updated: string;
}

export interface PanoramaInfo {
	hostname: string;
	ip_address: string;
	serial: string;
	model: string;
	sw_version: string;
	app_version: string;
	threat_version: string;
	wildfire_version: string;
	url_db_version: string;
	uptime: string;
	ha_mode: string;
	ha_state: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Inventory Types
// ─────────────────────────────────────────────────────────────────────────────

export interface ManagedFirewall {
	serial: string;
	hostname: string;
	ip_address: string;
	model: string;
	sw_version: string;
	device_group: string;
	template: string;
	connected: boolean;
	last_connected: string;
	ha_peer?: string;
	ha_state?: string;
}

export interface Template {
	name: string;
	description?: string;
	devices?: string[];
	stack_member?: boolean;
}

export interface TemplateStack {
	name: string;
	description?: string;
	templates: string[];
	devices?: string[];
}

export interface LogCollector {
	name: string;
	serial: string;
	ip_address: string;
	status: string;
	disk_usage: number;
	log_rate: number;
}

export interface WildfireAppliance {
	name: string;
	serial: string;
	ip_address: string;
	status: string;
	cluster?: string;
	submissions_today: number;
}

// ─────────────────────────────────────────────────────────────────────────────
// Policy Objects Types
// ─────────────────────────────────────────────────────────────────────────────

export interface AddressObject {
	name: string;
	type: 'ip-netmask' | 'ip-range' | 'ip-wildcard' | 'fqdn';
	value: string;
	description?: string;
	tags?: string[];
}

export interface ServiceObject {
	name: string;
	protocol: 'tcp' | 'udp' | 'sctp';
	destination_port: string;
	source_port?: string;
	description?: string;
	tags?: string[];
}

export interface ApplicationGroup {
	name: string;
	members: string[];
	description?: string;
}

export interface NatRule {
	name: string;
	uuid?: string;
	description?: string;
	source_zone: string[];
	destination_zone: string;
	source_address: string[];
	destination_address: string[];
	service: string;
	source_translation?: {
		type: string;
		address?: string;
		interface?: string;
	};
	destination_translation?: {
		address?: string;
		port?: number;
	};
	disabled?: boolean;
}

export interface QosRule {
	name: string;
	uuid?: string;
	description?: string;
	source_zone: string[];
	source_address: string[];
	destination_zone: string[];
	destination_address: string[];
	application: string[];
	service: string[];
	dscp_class?: string;
	action: {
		class: string;
	};
	disabled?: boolean;
}

// ─────────────────────────────────────────────────────────────────────────────
// Hygiene Types
// ─────────────────────────────────────────────────────────────────────────────

export interface HygieneAnalysis {
	device_group: string;
	analysis_id: string;
	total_rules: number;
	hygiene_score: number;
	issues: HygieneIssue[];
	recommendations: string[];
	generated_at: string;
}

export interface HygieneIssue {
	rule_name: string;
	rule_uuid?: string;
	issue_type: 'unused' | 'shadowed' | 'overly_permissive' | 'duplicate' | 'no_logging' | 'no_description';
	severity: 'high' | 'medium' | 'low';
	description: string;
	recommendation?: string;
}

export interface UnusedRule {
	name: string;
	uuid?: string;
	location: string;
	days_unused: number;
	last_hit?: string;
	created_date?: string;
}

export interface ShadowedRule {
	rule_name: string;
	rule_uuid?: string;
	shadowed_by: string;
	shadow_type: 'full' | 'partial';
	overlap_percentage: number;
}

export interface OverlyPermissiveRule {
	name: string;
	uuid?: string;
	issues: string[];
	risk_score: number;
	recommendation: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Dominion (Device Group Hierarchy) Types
// ─────────────────────────────────────────────────────────────────────────────

export interface DeviceGroupHierarchy {
	name: string;
	parent?: string;
	children: DeviceGroupHierarchy[];
	devices: string[];
	templates: string[];
	direct_policies: number;
	inherited_policies: number;
}

export interface InheritanceInfo {
	device_group: string;
	inherited_from: InheritedItem[];
	overridden_settings: OverriddenSetting[];
}

export interface InheritedItem {
	name: string;
	type: 'rule' | 'object' | 'profile';
	source: string;
}

export interface OverriddenSetting {
	name: string;
	type: string;
	local_value: string;
	parent_value: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Overlap Analysis Types
// ─────────────────────────────────────────────────────────────────────────────

export interface OverlapAnalysis {
	device_group: string;
	analysis_id: string;
	total_rules: number;
	overlapping_pairs: number;
	redundant_rules: number;
	results: OverlapResult[];
	generated_at: string;
}

export interface OverlapResult {
	rule1_name: string;
	rule1_uuid?: string;
	rule2_name: string;
	rule2_uuid?: string;
	overlap_type: 'full' | 'partial' | 'subset';
	overlap_percentage: number;
	recommendation: string;
}

export interface RedundantRule {
	name: string;
	uuid?: string;
	redundant_with: string;
	confidence: number;
	reason: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Blast Radius Types
// ─────────────────────────────────────────────────────────────────────────────

export interface BlastRadiusResult {
	rule_name: string;
	rule_uuid?: string;
	affected_zones: string[];
	affected_addresses: number;
	affected_applications: number;
	affected_services: number;
	risk_score: number;
	impact_summary: string;
}

export interface RuleChangeSimulation {
	original_rule: PolicyRule;
	proposed_changes: Partial<PolicyRule>;
	impact: {
		sessions_affected: number;
		traffic_change_percentage: number;
		new_allows: string[];
		new_denies: string[];
		risk_level: 'low' | 'medium' | 'high' | 'critical';
	};
}

// ─────────────────────────────────────────────────────────────────────────────
// Route Sentry Types
// ─────────────────────────────────────────────────────────────────────────────

export interface RoutingTable {
	device: string;
	virtual_router: string;
	routes: RouteEntry[];
	total_routes: number;
}

export interface RouteEntry {
	destination: string;
	nexthop: string;
	interface: string;
	metric: number;
	flags: string;
	age?: number;
	route_table: string;
}

export interface RouteAnalysis {
	device: string;
	issues: RouteIssue[];
	recommendations: string[];
}

export interface RouteIssue {
	type: 'asymmetric' | 'blackhole' | 'suboptimal' | 'missing';
	description: string;
	affected_routes: string[];
	severity: 'high' | 'medium' | 'low';
}

export interface BgpPeer {
	peer_address: string;
	peer_as: number;
	local_as: number;
	state: string;
	uptime: string;
	prefixes_received: number;
	prefixes_sent: number;
	last_error?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Timewarp (Config History) Types
// ─────────────────────────────────────────────────────────────────────────────

export interface ConfigSnapshot {
	id: string;
	timestamp: string;
	type: 'running' | 'candidate' | 'committed';
	description?: string;
	admin?: string;
	comment?: string;
}

export interface ConfigComparison {
	snapshot1_id: string;
	snapshot2_id: string;
	differences: ConfigDiff[];
	summary: {
		added: number;
		modified: number;
		deleted: number;
	};
}

export interface ConfigDiff {
	path: string;
	type: 'added' | 'modified' | 'deleted';
	old_value?: string;
	new_value?: string;
}

export interface AuditLogEntry {
	timestamp: string;
	admin: string;
	action: string;
	path: string;
	details?: string;
	result: 'success' | 'failure';
	client_ip?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// PAN-OS Lifecycle Types
// ─────────────────────────────────────────────────────────────────────────────

export interface SoftwareVersion {
	device: string;
	current_version: string;
	latest_version: string;
	update_available: boolean;
	release_date?: string;
	end_of_life?: string;
}

export interface ContentVersion {
	device: string;
	type: 'antivirus' | 'wildfire' | 'url' | 'threat';
	current_version: string;
	latest_version: string;
	last_updated: string;
	update_available: boolean;
}

export interface UpgradePath {
	device: string;
	current_version: string;
	target_version: string;
	path: string[];
	estimated_downtime: string;
	prerequisites: string[];
}

// ─────────────────────────────────────────────────────────────────────────────
// Health Monitor Types
// ─────────────────────────────────────────────────────────────────────────────

export interface SystemHealth {
	device: string;
	overall_status: 'healthy' | 'warning' | 'critical';
	components: ComponentHealth[];
	last_check: string;
}

export interface ComponentHealth {
	name: string;
	status: 'healthy' | 'warning' | 'critical' | 'unknown';
	message?: string;
}

export interface SystemResources {
	device: string;
	cpu_usage: number;
	memory_usage: number;
	disk_usage: number;
	session_count: number;
	session_max: number;
	dataplane_buffers: number;
	packet_rate: number;
}

export interface InterfaceStatus {
	name: string;
	status: 'up' | 'down';
	speed?: string;
	duplex?: string;
	zone?: string;
	ip_address?: string;
	mac_address: string;
	rx_bytes: number;
	tx_bytes: number;
	rx_errors: number;
	tx_errors: number;
}

export interface HaStatus {
	enabled: boolean;
	mode: 'active-passive' | 'active-active';
	local_state: string;
	peer_state: string;
	peer_ip?: string;
	last_failover?: string;
	config_sync_status: string;
	running_sync_enabled: boolean;
}

// ─────────────────────────────────────────────────────────────────────────────
// Syslog / Logr Types
// ─────────────────────────────────────────────────────────────────────────────

export interface SyslogConfig {
	name: string;
	server: string;
	port: number;
	transport: 'udp' | 'tcp' | 'ssl';
	format: 'bsd' | 'ietf';
	facility: string;
}

export interface LogProfile {
	name: string;
	description?: string;
	log_types: string[];
	filter?: string;
	forward_to: string[];
}

export interface TrafficLog {
	receive_time: string;
	serial: string;
	type: string;
	subtype: string;
	source_ip: string;
	destination_ip: string;
	source_port: number;
	destination_port: number;
	protocol: string;
	application: string;
	action: string;
	rule: string;
	bytes_sent: number;
	bytes_received: number;
	session_id: string;
}

export interface ThreatLog {
	receive_time: string;
	serial: string;
	type: string;
	subtype: string;
	source_ip: string;
	destination_ip: string;
	threat_name: string;
	threat_id: string;
	category: string;
	severity: string;
	action: string;
	rule: string;
	direction: string;
	file_name?: string;
	url?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Policy Forge Types
// ─────────────────────────────────────────────────────────────────────────────

export interface RuleCreateRequest {
	name: string;
	device_group: string;
	rulebase: 'pre' | 'post';
	description?: string;
	source_zone: string[];
	source_address: string[];
	source_user?: string[];
	destination_zone: string[];
	destination_address: string[];
	application: string[];
	service: string[];
	action: 'allow' | 'deny' | 'drop' | 'reset-client' | 'reset-server' | 'reset-both';
	log_start?: boolean;
	log_end?: boolean;
	log_setting?: string;
	profile_setting?: {
		group?: string;
		profiles?: Record<string, string>;
	};
	tags?: string[];
	disabled?: boolean;
}

export interface RuleUpdateRequest {
	uuid: string;
	device_group: string;
	updates: Partial<RuleCreateRequest>;
}

export interface RuleMoveRequest {
	uuid: string;
	device_group: string;
	rulebase: 'pre' | 'post';
	destination: 'top' | 'bottom' | 'before' | 'after';
	reference_rule?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Commit Types
// ─────────────────────────────────────────────────────────────────────────────

export interface CommitRequest {
	description?: string;
	admin?: string;
	force?: boolean;
	partial?: {
		device_groups?: string[];
		templates?: string[];
		admin_scope?: string[];
	};
}

export interface CommitResult {
	job_id: string;
	status: 'pending' | 'in_progress' | 'completed' | 'failed';
	progress: number;
	messages: string[];
	started_at: string;
	completed_at?: string;
}

export interface PushRequest {
	device_groups?: string[];
	templates?: string[];
	devices?: string[];
	include_template?: boolean;
	force_template_values?: boolean;
	merge_with_candidate?: boolean;
}

export interface JobStatus {
	id: string;
	type: string;
	status: 'pending' | 'running' | 'completed' | 'failed';
	progress: number;
	result?: string;
	details?: string[];
	started_at: string;
	completed_at?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Security Profiles Types
// ─────────────────────────────────────────────────────────────────────────────

export interface SecurityProfileGroup {
	name: string;
	virus?: string;
	spyware?: string;
	vulnerability?: string;
	url_filtering?: string;
	file_blocking?: string;
	wildfire?: string;
	data_filtering?: string;
}

export interface UrlFilteringProfile {
	name: string;
	description?: string;
	categories: UrlCategory[];
	credential_enforcement?: boolean;
	log_container_page_only?: boolean;
}

export interface UrlCategory {
	name: string;
	action: 'allow' | 'alert' | 'block' | 'continue' | 'override';
	log?: boolean;
}

export interface AntivirusProfile {
	name: string;
	description?: string;
	decoders: DecoderAction[];
	wildfire_action?: string;
}

export interface DecoderAction {
	name: string;
	action: 'default' | 'allow' | 'alert' | 'block' | 'drop';
	wildfire_action?: string;
}

export interface VulnerabilityProfile {
	name: string;
	description?: string;
	rules: VulnerabilityRule[];
}

export interface VulnerabilityRule {
	name: string;
	threat_name: string;
	severity: string[];
	action: string;
	packet_capture?: string;
}

export interface SpywareProfile {
	name: string;
	description?: string;
	rules: SpywareRule[];
	botnet_domains?: {
		lists: string[];
		sinkhole?: {
			ipv4_address: string;
			ipv6_address?: string;
		};
	};
}

export interface SpywareRule {
	name: string;
	threat_name: string;
	severity: string[];
	action: string;
	packet_capture?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Policy Enumeration Types
// ─────────────────────────────────────────────────────────────────────────────

export interface PolicyEnumeration {
	device_group: string;
	pre_rules: PolicyRule[];
	post_rules: PolicyRule[];
	default_rules: PolicyRule[];
	inherited_rules: InheritedRule[];
	total_count: number;
}

export interface InheritedRule {
	rule: PolicyRule;
	source_device_group: string;
	inheritance_level: number;
}

export interface PolicyHierarchy {
	device_group: string;
	parent_groups: string[];
	child_groups: string[];
	effective_rule_count: number;
	local_rule_count: number;
	inherited_rule_count: number;
}

// Error types for better error handling
export class ConnectionError extends Error {
	constructor(message: string, public readonly code: 'NOT_CONFIGURED' | 'NOT_PANORAMA' | 'UNHEALTHY' | 'AUTH_FAILED') {
		super(message);
		this.name = 'ConnectionError';
	}
}

export class ApiError extends Error {
	constructor(message: string, public readonly statusCode?: number, public readonly details?: unknown) {
		super(message);
		this.name = 'ApiError';
	}
}

// ═══════════════════════════════════════════════════════════════════════════════
// Connection Management (uses PA-GEN)
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get the active Panorama connection from the Connection Manager
 * @param connectionId Optional specific connection ID, otherwise uses default
 */
async function getConnection(connectionId?: string): Promise<SavedConnection> {
	// Initialize PA-GEN state if needed
	if (pagenState.connections.length === 0) {
		await pagenState.initialize();
	}

	let connection: SavedConnection | null = null;

	if (connectionId) {
		// Get specific connection
		connection = await pagenState.getConnection(connectionId);
	} else {
		// First check for primary panorama role assignment
		const primaryPanorama = pagenState.primaryPanorama;
		if (primaryPanorama) {
			// Fetch full connection details (ConnectionSummary -> SavedConnection)
			connection = await pagenState.getConnection(primaryPanorama.id);
		} else {
			// Fall back to default connection from backend
			connection = await pagenState.fetchDefaultConnection();
		}
	}

	if (!connection) {
		throw new ConnectionError(
			'No Panorama connection configured. Please set up a connection in PA-GEN.',
			'NOT_CONFIGURED'
		);
	}

	if (connection.device_type !== 'panorama') {
		throw new ConnectionError(
			'Default connection is not a Panorama device. Please set a Panorama connection as default in PA-GEN.',
			'NOT_PANORAMA'
		);
	}

	// Check connection health if available
	if (connection.health_status === 'unreachable' || connection.health_status === 'unhealthy') {
		console.warn(`Connection ${connection.name} is ${connection.health_status}, proceeding anyway`);
	}

	return connection;
}

/**
 * Ensure Panorama state is configured from the Connection Manager
 */
async function ensurePanoramaConfigured(connection?: SavedConnection): Promise<void> {
	const conn = connection || await getConnection();

	if (!panoramaState.isConfigured || panoramaState.config?.host !== conn.hostname) {
		await panoramaState.configure({
			host: conn.hostname,
			api_key: conn.api_key,
			verify_ssl: conn.verify_ssl
		});
	}
}

/**
 * Execute an API call with connection management and retry logic
 */
async function executeApiCall<T>(
	operation: string,
	apiCall: () => Promise<T>,
	options: { retries?: number; retryDelay?: number } = {}
): Promise<T> {
	const { retries = 2, retryDelay = 1000 } = options;
	let lastError: Error | null = null;

	for (let attempt = 0; attempt <= retries; attempt++) {
		try {
			// Ensure connection is ready
			const connection = await getConnection();
			await ensurePanoramaConfigured(connection);

			// Execute the API call
			return await apiCall();
		} catch (err) {
			lastError = err instanceof Error ? err : new Error(String(err));

			// Don't retry connection errors
			if (err instanceof ConnectionError) {
				throw err;
			}

			// Check for auth errors (don't retry)
			const errorMessage = String(err).toLowerCase();
			if (errorMessage.includes('unauthorized') || errorMessage.includes('403') || errorMessage.includes('invalid key')) {
				throw new ConnectionError('API authentication failed. Please verify your API key in PA-GEN.', 'AUTH_FAILED');
			}

			// Retry for transient errors
			if (attempt < retries) {
				console.warn(`API call '${operation}' failed (attempt ${attempt + 1}/${retries + 1}), retrying...`);
				await new Promise(resolve => setTimeout(resolve, retryDelay * (attempt + 1)));
			}
		}
	}

	throw new ApiError(`API call '${operation}' failed after ${retries + 1} attempts`, undefined, lastError);
}

// ═══════════════════════════════════════════════════════════════════════════════
// Device Groups
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Fetch device groups from Panorama
 * Falls back to cached firewalls if API call fails
 */
export async function getDeviceGroups(connectionId?: string): Promise<string[]> {
	return executeApiCall('getDeviceGroups', async () => {
		try {
			// Use CNTRL command with connection manager
			const groups = await invoke<string[]>('cntrl_get_device_groups', { connection_id: connectionId });
			return groups;
		} catch (err) {
			console.warn('Failed to fetch device groups from API, using cached data:', err);
			// Fallback to device groups from cached firewalls
			return getDeviceGroupsFromCache();
		}
	});
}

/**
 * Get device groups from cached firewall data
 */
function getDeviceGroupsFromCache(): string[] {
	const groups = new Set<string>();
	groups.add('Shared');

	for (const fw of panoramaState.firewalls) {
		if (fw.device_group) {
			groups.add(fw.device_group);
		}
	}

	return Array.from(groups).sort();
}

// ═══════════════════════════════════════════════════════════════════════════════
// Policy Rules
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Fetch security policy rules for a device group
 */
export async function getPolicyRules(
	deviceGroup: string | null,
	rulebase: 'pre' | 'post' | 'both' = 'both',
	connectionId?: string
): Promise<PolicyRule[]> {
	return executeApiCall('getPolicyRules', async () => {
		// Use CNTRL command with connection manager
		return await invoke<PolicyRule[]>('cntrl_get_security_rules', {
			device_group: deviceGroup || 'Shared',
			rulebase,
			connection_id: connectionId
		});
	});
}

/**
 * Fetch rule hit counts for a device group
 * Uses hitmap analysis command and extracts hit count data
 */
export async function getRuleHitCounts(
	deviceGroup: string | null,
	timeWindowHours: number = 24,
	connectionId?: string
): Promise<RuleHitCount[]> {
	return executeApiCall('getRuleHitCounts', async () => {
		// Convert hours to days for hitmap analysis
		const timeRangeDays = Math.max(1, Math.ceil(timeWindowHours / 24));

		// Use CNTRL hitmap analysis command with connection manager
		const analysis = await invoke<HitmapAnalysis>('cntrl_get_hitmap_analysis', {
			device_group: deviceGroup || 'Shared',
			time_range_days: timeRangeDays,
			connection_id: connectionId
		});

		// Extract hit counts from analysis rules
		if (analysis && analysis.rules && Array.isArray(analysis.rules)) {
			return analysis.rules.map((rule) => ({
				rule_name: (rule as { name?: string }).name || '',
				rule_uuid: (rule as { uuid?: string }).uuid || '',
				hit_count: (rule as { hit_count?: number }).hit_count || 0,
				last_hit: (rule as { last_hit?: string }).last_hit
			}));
		}

		return [];
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Hitmap Analysis
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get hitmap analysis for a device group
 */
export async function getHitmapAnalysis(
	deviceGroup: string | null,
	timeRangeDays: number = 7
): Promise<HitmapAnalysis> {
	return executeApiCall('getHitmapAnalysis', async () => {
		try {
			return await invoke<HitmapAnalysis>('get_hitmap_analysis', {
				deviceGroup,
				timeRangeDays
			});
		} catch (err) {
			// If backend command not available, construct from hit counts
			console.warn('Hitmap analysis command not available, building from hit counts');
			const hitCounts = await getRuleHitCounts(deviceGroup, timeRangeDays * 24);
			return buildHitmapFromHitCounts(deviceGroup, hitCounts, timeRangeDays);
		}
	});
}

/**
 * Build hitmap analysis from raw hit counts
 */
function buildHitmapFromHitCounts(
	deviceGroup: string | null,
	hitCounts: RuleHitCount[],
	timeRangeDays: number
): HitmapAnalysis {
	const totalHits = hitCounts.reduce((sum, hc) => sum + hc.hit_count, 0);
	const activeRules = hitCounts.filter((hc) => hc.hit_count > 0);
	const coldRules = hitCounts.filter((hc) => hc.hit_count === 0);

	// Sort by hit count for top rules
	const sortedByHits = [...hitCounts].sort((a, b) => b.hit_count - a.hit_count);
	const topRules = sortedByHits.slice(0, 10);

	return {
		device_group: deviceGroup || 'Shared',
		analysis_id: crypto.randomUUID(),
		time_range_days: timeRangeDays,
		rules: hitCounts.map((hc, idx) => ({
			rule_uuid: hc.rule_uuid || `rule-${idx}`,
			rule_name: hc.rule_name,
			rule_position: idx + 1,
			total_hits: hc.hit_count,
			current_hits: hc.hit_count,
			hit_trend: hc.hit_count > 0 ? 'Stable' : 'Zero',
			last_hit_time: hc.last_hit || null,
			days_without_hits: hc.hit_count === 0 ? timeRangeDays : null,
			health_score: hc.hit_count > 0 ? 80 : 40
		})),
		summary: {
			total_rules: hitCounts.length,
			total_hits: totalHits,
			active_rules: activeRules.length,
			cold_rules_count: coldRules.length,
			hot_rules_count: Math.min(10, activeRules.length),
			average_hits_per_rule: hitCounts.length > 0 ? totalHits / hitCounts.length : 0
		},
		cold_rules: coldRules.map((hc, idx) => ({
			rule_uuid: hc.rule_uuid || `rule-cold-${idx}`,
			rule_name: hc.rule_name,
			rule_position: hitCounts.findIndex((r) => r.rule_name === hc.rule_name) + 1,
			days_cold: timeRangeDays,
			last_hit: hc.last_hit || null
		})),
		hot_rules: topRules.map((hc) => ({
			rule_uuid: hc.rule_uuid || '',
			rule_name: hc.rule_name,
			rule_position: hitCounts.findIndex((r) => r.rule_name === hc.rule_name) + 1,
			hits: hc.hit_count,
			percent_of_total: totalHits > 0 ? (hc.hit_count / totalHits) * 100 : 0
		})),
		generated_at: new Date().toISOString()
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// Sessions
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Search active sessions
 */
export async function searchSessions(filters: {
	deviceGroup?: string;
	sourceIp?: string;
	destinationIp?: string;
	application?: string;
	protocol?: string;
	page?: number;
	pageSize?: number;
}): Promise<SessionSearchResult> {
	return executeApiCall('searchSessions', async () => {
		return await invoke<SessionSearchResult>('search_panorama_sessions', { filters });
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Policy Density
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get policy density analysis
 */
export async function getPolicyDensity(deviceGroup: string | null): Promise<PolicyDensityData> {
	return executeApiCall('getPolicyDensity', async () => {
		try {
			return await invoke<PolicyDensityData>('get_policy_density', { deviceGroup });
		} catch (err) {
			// Build from rules if command not available
			console.warn('Policy density command not available, building from rules');
			const rules = await getPolicyRules(deviceGroup);
			return buildPolicyDensityFromRules(deviceGroup, rules);
		}
	});
}

/**
 * Build policy density from rules
 */
function buildPolicyDensityFromRules(
	deviceGroup: string | null,
	rules: PolicyRule[]
): PolicyDensityData {
	const rulesByZone: Record<string, number> = {};
	const rulesByApp: Record<string, number> = {};

	for (const rule of rules) {
		// Count by zone
		if (rule.source_zone) {
			rulesByZone[rule.source_zone] = (rulesByZone[rule.source_zone] || 0) + 1;
		}
		if (rule.destination_zone) {
			rulesByZone[rule.destination_zone] = (rulesByZone[rule.destination_zone] || 0) + 1;
		}
		// Count by application
		if (rule.application) {
			rulesByApp[rule.application] = (rulesByApp[rule.application] || 0) + 1;
		}
	}

	// Calculate complexity score (simple heuristic)
	const uniqueZones = Object.keys(rulesByZone).length;
	const uniqueApps = Object.keys(rulesByApp).length;
	const complexityScore = Math.min(100, (rules.length / 10 + uniqueZones * 2 + uniqueApps) / 3);

	return {
		device_group: deviceGroup || 'Shared',
		total_rules: rules.length,
		rules_by_zone: rulesByZone,
		rules_by_application: rulesByApp,
		complexity_score: Math.round(complexityScore)
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// Connection Status Helpers
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Check if a Panorama connection is available and configured
 */
export async function isConnectionReady(): Promise<boolean> {
	try {
		await getConnection();
		return true;
	} catch {
		return false;
	}
}

/**
 * Get current connection info (for display purposes)
 */
export async function getConnectionInfo(): Promise<{
	name: string;
	hostname: string;
	isHealthy: boolean;
} | null> {
	try {
		const conn = await getConnection();
		return {
			name: conn.name,
			hostname: conn.hostname,
			isHealthy: conn.health_status === 'healthy'
		};
	} catch {
		return null;
	}
}

/**
 * Refresh connection and re-configure Panorama state
 */
export async function refreshConnection(): Promise<void> {
	await pagenState.initialize();
	const conn = await getConnection();
	await panoramaState.configure({
		host: conn.hostname,
		api_key: conn.api_key,
		verify_ssl: conn.verify_ssl
	});
	await panoramaState.fetchFirewalls(true);
}

// ═══════════════════════════════════════════════════════════════════════════════
// Panorama Dashboard / Panopticus
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get device health information
 */
export async function getDeviceHealth(deviceSerial: string, connectionId?: string): Promise<DeviceHealth> {
	return executeApiCall('getDeviceHealth', async () => {
		return await invoke<DeviceHealth>('cntrl_get_device_health', {
			deviceSerial,
			connectionId
		});
	});
}

/**
 * Get organization-wide health summary
 */
export async function getOrgHealth(connectionId?: string): Promise<OrgHealth> {
	return executeApiCall('getOrgHealth', async () => {
		return await invoke<OrgHealth>('cntrl_get_org_health', { connectionId });
	});
}

/**
 * Get Panorama system information
 */
export async function getPanoramaInfo(connectionId?: string): Promise<PanoramaInfo> {
	return executeApiCall('getPanoramaInfo', async () => {
		return await invoke<PanoramaInfo>('cntrl_get_panorama_info', { connectionId });
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Panorama Inventory
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get list of managed firewalls
 */
export async function getManagedFirewalls(connectionId?: string): Promise<ManagedFirewall[]> {
	return executeApiCall('getManagedFirewalls', async () => {
		return await invoke<ManagedFirewall[]>('cntrl_get_managed_firewalls', { connectionId });
	});
}

/**
 * Get list of device groups with details
 */
export async function getDeviceGroupsDetailed(connectionId?: string): Promise<DeviceGroup[]> {
	return executeApiCall('getDeviceGroupsDetailed', async () => {
		return await invoke<DeviceGroup[]>('cntrl_get_device_groups', { connectionId });
	});
}

/**
 * Get list of templates
 */
export async function getTemplates(connectionId?: string): Promise<Template[]> {
	return executeApiCall('getTemplates', async () => {
		return await invoke<Template[]>('cntrl_get_templates', { connectionId });
	});
}

/**
 * Get list of template stacks
 */
export async function getTemplateStacks(connectionId?: string): Promise<TemplateStack[]> {
	return executeApiCall('getTemplateStacks', async () => {
		return await invoke<TemplateStack[]>('cntrl_get_template_stacks', { connectionId });
	});
}

/**
 * Get list of log collectors
 */
export async function getLogCollectors(connectionId?: string): Promise<LogCollector[]> {
	return executeApiCall('getLogCollectors', async () => {
		return await invoke<LogCollector[]>('cntrl_get_log_collectors', { connectionId });
	});
}

/**
 * Get list of WildFire appliances
 */
export async function getWildfireAppliances(connectionId?: string): Promise<WildfireAppliance[]> {
	return executeApiCall('getWildfireAppliances', async () => {
		return await invoke<WildfireAppliance[]>('cntrl_get_wildfire_appliances', { connectionId });
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Policy Browser
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get security rules for a device group
 */
export async function getSecurityRules(
	deviceGroup: string,
	rulebase: 'pre' | 'post' | 'both' = 'both',
	connectionId?: string
): Promise<PolicyRule[]> {
	return executeApiCall('getSecurityRules', async () => {
		return await invoke<PolicyRule[]>('cntrl_get_security_rules', {
			deviceGroup,
			rulebase,
			connectionId
		});
	});
}

/**
 * Get NAT rules for a device group
 */
export async function getNatRules(
	deviceGroup: string,
	rulebase: 'pre' | 'post' | 'both' = 'both',
	connectionId?: string
): Promise<NatRule[]> {
	return executeApiCall('getNatRules', async () => {
		return await invoke<NatRule[]>('cntrl_get_nat_rules', {
			deviceGroup,
			rulebase,
			connectionId
		});
	});
}

/**
 * Get QoS rules for a device group
 */
export async function getQosRules(
	deviceGroup: string,
	rulebase: 'pre' | 'post' | 'both' = 'both',
	connectionId?: string
): Promise<QosRule[]> {
	return executeApiCall('getQosRules', async () => {
		return await invoke<QosRule[]>('cntrl_get_qos_rules', {
			deviceGroup,
			rulebase,
			connectionId
		});
	});
}

/**
 * Get all policy objects for a device group
 */
export async function getPolicyObjects(deviceGroup: string, connectionId?: string): Promise<{
	addresses: AddressObject[];
	services: ServiceObject[];
	application_groups: ApplicationGroup[];
}> {
	return executeApiCall('getPolicyObjects', async () => {
		return await invoke('cntrl_get_policy_objects', { deviceGroup, connectionId });
	});
}

/**
 * Get address objects
 */
export async function getAddressObjects(deviceGroup: string, connectionId?: string): Promise<AddressObject[]> {
	return executeApiCall('getAddressObjects', async () => {
		return await invoke<AddressObject[]>('cntrl_get_address_objects', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get service objects
 */
export async function getServiceObjects(deviceGroup: string, connectionId?: string): Promise<ServiceObject[]> {
	return executeApiCall('getServiceObjects', async () => {
		return await invoke<ServiceObject[]>('cntrl_get_service_objects', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get application groups
 */
export async function getApplicationGroups(deviceGroup: string, connectionId?: string): Promise<ApplicationGroup[]> {
	return executeApiCall('getApplicationGroups', async () => {
		return await invoke<ApplicationGroup[]>('cntrl_get_application_groups', {
			deviceGroup,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Hygiene Analysis
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Run comprehensive policy hygiene analysis
 */
export async function analyzePolicyHygiene(
	deviceGroup: string,
	connectionId?: string
): Promise<HygieneAnalysis> {
	return executeApiCall('analyzePolicyHygiene', async () => {
		return await invoke<HygieneAnalysis>('cntrl_analyze_policy_hygiene', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get unused rules
 */
export async function getUnusedRules(
	deviceGroup: string,
	daysThreshold: number = 30,
	connectionId?: string
): Promise<UnusedRule[]> {
	return executeApiCall('getUnusedRules', async () => {
		return await invoke<UnusedRule[]>('cntrl_get_unused_rules', {
			deviceGroup,
			daysThreshold,
			connectionId
		});
	});
}

/**
 * Get shadowed rules
 */
export async function getShadowedRules(
	deviceGroup: string,
	connectionId?: string
): Promise<ShadowedRule[]> {
	return executeApiCall('getShadowedRules', async () => {
		return await invoke<ShadowedRule[]>('cntrl_get_shadowed_rules', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get overly permissive rules
 */
export async function getOverlyPermissiveRules(
	deviceGroup: string,
	connectionId?: string
): Promise<OverlyPermissiveRule[]> {
	return executeApiCall('getOverlyPermissiveRules', async () => {
		return await invoke<OverlyPermissiveRule[]>('cntrl_get_overly_permissive_rules', {
			deviceGroup,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Policy Density
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get detailed policy density analysis
 */
export async function getPolicyDensityAnalysis(
	deviceGroup: string,
	connectionId?: string
): Promise<PolicyDensityData> {
	return executeApiCall('getPolicyDensityAnalysis', async () => {
		return await invoke<PolicyDensityData>('cntrl_get_policy_density', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get rule complexity metrics
 */
export async function getRuleComplexity(
	deviceGroup: string,
	connectionId?: string
): Promise<{
	average_complexity: number;
	max_complexity: number;
	complex_rules: Array<{ name: string; complexity: number; factors: string[] }>;
}> {
	return executeApiCall('getRuleComplexity', async () => {
		return await invoke('cntrl_get_rule_complexity', {
			deviceGroup,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Dominion (Device Group Hierarchy)
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get device group hierarchy
 */
export async function getDeviceGroupHierarchy(connectionId?: string): Promise<DeviceGroupHierarchy> {
	return executeApiCall('getDeviceGroupHierarchy', async () => {
		return await invoke<DeviceGroupHierarchy>('cntrl_get_device_group_hierarchy', {
			connectionId
		});
	});
}

/**
 * Get inheritance information for a device group
 */
export async function getInheritanceInfo(
	deviceGroup: string,
	connectionId?: string
): Promise<InheritanceInfo> {
	return executeApiCall('getInheritanceInfo', async () => {
		return await invoke<InheritanceInfo>('cntrl_get_inheritance_info', {
			deviceGroup,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Hitmap 360
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get rule hit counts with details
 */
export async function getRuleHitCountsDetailed(
	deviceGroup: string,
	vsys: string = 'vsys1',
	timeWindowHours: number = 24,
	connectionId?: string
): Promise<RuleHitCount[]> {
	return executeApiCall('getRuleHitCountsDetailed', async () => {
		return await invoke<RuleHitCount[]>('cntrl_get_rule_hit_counts', {
			deviceGroup,
			vsys,
			timeWindowHours,
			connectionId
		});
	});
}

/**
 * Get hit count trends over time
 */
export async function getHitCountTrends(
	deviceGroup: string,
	ruleName: string,
	days: number = 7,
	connectionId?: string
): Promise<Array<{ date: string; hits: number }>> {
	return executeApiCall('getHitCountTrends', async () => {
		return await invoke('cntrl_get_hit_count_trends', {
			deviceGroup,
			ruleName,
			days,
			connectionId
		});
	});
}

/**
 * Get cold (unused) rules
 */
export async function getColdRules(
	deviceGroup: string,
	daysThreshold: number = 30,
	connectionId?: string
): Promise<ColdRuleInfo[]> {
	return executeApiCall('getColdRules', async () => {
		return await invoke<ColdRuleInfo[]>('cntrl_get_cold_rules', {
			deviceGroup,
			daysThreshold,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Overlap Analysis
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Analyze rule overlaps
 */
export async function analyzeRuleOverlap(
	deviceGroup: string,
	connectionId?: string
): Promise<OverlapAnalysis> {
	return executeApiCall('analyzeRuleOverlap', async () => {
		return await invoke<OverlapAnalysis>('cntrl_analyze_rule_overlap', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get redundant rules
 */
export async function getRedundantRules(
	deviceGroup: string,
	connectionId?: string
): Promise<RedundantRule[]> {
	return executeApiCall('getRedundantRules', async () => {
		return await invoke<RedundantRule[]>('cntrl_get_redundant_rules', {
			deviceGroup,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Blast Radius
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Calculate blast radius for a rule
 */
export async function calculateBlastRadius(
	deviceGroup: string,
	ruleUuid: string,
	connectionId?: string
): Promise<BlastRadiusResult> {
	return executeApiCall('calculateBlastRadius', async () => {
		return await invoke<BlastRadiusResult>('cntrl_calculate_blast_radius', {
			deviceGroup,
			ruleUuid,
			connectionId
		});
	});
}

/**
 * Simulate a rule change
 */
export async function simulateRuleChange(
	deviceGroup: string,
	ruleUuid: string,
	proposedChanges: Partial<PolicyRule>,
	connectionId?: string
): Promise<RuleChangeSimulation> {
	return executeApiCall('simulateRuleChange', async () => {
		return await invoke<RuleChangeSimulation>('cntrl_simulate_rule_change', {
			deviceGroup,
			ruleUuid,
			proposedChanges,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Route Sentry
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get routing table for a device
 */
export async function getRoutingTable(
	device: string,
	virtualRouter: string = 'default',
	connectionId?: string
): Promise<RoutingTable> {
	return executeApiCall('getRoutingTable', async () => {
		return await invoke<RoutingTable>('cntrl_get_routing_table', {
			device,
			virtualRouter,
			connectionId
		});
	});
}

/**
 * Analyze routes for issues
 */
export async function analyzeRoutes(device: string, connectionId?: string): Promise<RouteAnalysis> {
	return executeApiCall('analyzeRoutes', async () => {
		return await invoke<RouteAnalysis>('cntrl_analyze_routes', {
			device,
			connectionId
		});
	});
}

/**
 * Get BGP peer status
 */
export async function getBgpPeers(
	device: string,
	virtualRouter: string = 'default',
	connectionId?: string
): Promise<BgpPeer[]> {
	return executeApiCall('getBgpPeers', async () => {
		return await invoke<BgpPeer[]>('cntrl_get_bgp_peers', {
			device,
			virtualRouter,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Session Oracle
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Query active sessions
 */
export async function querySessions(
	target: string,
	filters: {
		sourceIp?: string;
		destinationIp?: string;
		application?: string;
	},
	connectionId?: string
): Promise<SessionSearchResult> {
	return executeApiCall('querySessions', async () => {
		return await invoke<SessionSearchResult>('cntrl_query_sessions', {
			target,
			srcIp: filters.sourceIp,
			dstIp: filters.destinationIp,
			app: filters.application,
			connectionId
		});
	});
}

/**
 * Get session details
 */
export async function getSessionDetails(
	target: string,
	sessionId: string,
	connectionId?: string
): Promise<SessionInfo> {
	return executeApiCall('getSessionDetails', async () => {
		return await invoke<SessionInfo>('cntrl_get_session_details', {
			target,
			sessionId,
			connectionId
		});
	});
}

/**
 * Clear a specific session
 */
export async function clearSession(
	target: string,
	sessionId: string,
	connectionId?: string
): Promise<{ success: boolean; message: string }> {
	return executeApiCall('clearSession', async () => {
		return await invoke('cntrl_clear_session', {
			target,
			sessionId,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Timewarp (Config History)
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get configuration history
 */
export async function getConfigHistory(
	limit: number = 50,
	connectionId?: string
): Promise<ConfigSnapshot[]> {
	return executeApiCall('getConfigHistory', async () => {
		return await invoke<ConfigSnapshot[]>('cntrl_get_config_history', {
			limit,
			connectionId
		});
	});
}

/**
 * Compare two configuration snapshots
 */
export async function compareConfigs(
	snapshot1Id: string,
	snapshot2Id: string,
	connectionId?: string
): Promise<ConfigComparison> {
	return executeApiCall('compareConfigs', async () => {
		return await invoke<ConfigComparison>('cntrl_compare_configs', {
			snapshot1Id,
			snapshot2Id,
			connectionId
		});
	});
}

/**
 * Get audit log entries
 */
export async function getAuditLog(
	startTime?: string,
	endTime?: string,
	limit: number = 100,
	connectionId?: string
): Promise<AuditLogEntry[]> {
	return executeApiCall('getAuditLog', async () => {
		return await invoke<AuditLogEntry[]>('cntrl_get_audit_log', {
			startTime,
			endTime,
			limit,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Policy Enumeration
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Enumerate all policies for a device group
 */
export async function enumeratePolicies(
	deviceGroup: string,
	connectionId?: string
): Promise<PolicyEnumeration> {
	return executeApiCall('enumeratePolicies', async () => {
		return await invoke<PolicyEnumeration>('cntrl_enumerate_policies', {
			deviceGroup,
			connectionId
		});
	});
}

/**
 * Get policy hierarchy showing inheritance
 */
export async function getPolicyHierarchy(
	deviceGroup: string,
	connectionId?: string
): Promise<PolicyHierarchy> {
	return executeApiCall('getPolicyHierarchy', async () => {
		return await invoke<PolicyHierarchy>('cntrl_get_policy_hierarchy', {
			deviceGroup,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// PAN-OS Lifecycle
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get software versions for all devices
 */
export async function getSoftwareVersions(connectionId?: string): Promise<SoftwareVersion[]> {
	return executeApiCall('getSoftwareVersions', async () => {
		return await invoke<SoftwareVersion[]>('cntrl_get_software_versions', {
			connectionId
		});
	});
}

/**
 * Get content versions for all devices
 */
export async function getContentVersions(connectionId?: string): Promise<ContentVersion[]> {
	return executeApiCall('getContentVersions', async () => {
		return await invoke<ContentVersion[]>('cntrl_get_content_versions', {
			connectionId
		});
	});
}

/**
 * Check upgrade path for a device
 */
export async function checkUpgradePath(
	device: string,
	targetVersion: string,
	connectionId?: string
): Promise<UpgradePath> {
	return executeApiCall('checkUpgradePath', async () => {
		return await invoke<UpgradePath>('cntrl_check_upgrade_path', {
			device,
			targetVersion,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Health Monitor
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get system health status
 */
export async function getSystemHealth(device: string, connectionId?: string): Promise<SystemHealth> {
	return executeApiCall('getSystemHealth', async () => {
		return await invoke<SystemHealth>('cntrl_get_system_health', {
			device,
			connectionId
		});
	});
}

/**
 * Get system resource usage
 */
export async function getSystemResources(device: string, connectionId?: string): Promise<SystemResources> {
	return executeApiCall('getSystemResources', async () => {
		return await invoke<SystemResources>('cntrl_get_system_resources', {
			device,
			connectionId
		});
	});
}

/**
 * Get interface status
 */
export async function getInterfaceStatus(device: string, connectionId?: string): Promise<InterfaceStatus[]> {
	return executeApiCall('getInterfaceStatus', async () => {
		return await invoke<InterfaceStatus[]>('cntrl_get_interface_status', {
			device,
			connectionId
		});
	});
}

/**
 * Get HA status
 */
export async function getHaStatus(device: string, connectionId?: string): Promise<HaStatus> {
	return executeApiCall('getHaStatus', async () => {
		return await invoke<HaStatus>('cntrl_get_ha_status', {
			device,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Syslog / Logr
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get syslog server configuration
 */
export async function getSyslogConfig(connectionId?: string): Promise<SyslogConfig[]> {
	return executeApiCall('getSyslogConfig', async () => {
		return await invoke<SyslogConfig[]>('cntrl_get_syslog_config', { connectionId });
	});
}

/**
 * Get log forwarding profiles
 */
export async function getLogProfiles(connectionId?: string): Promise<LogProfile[]> {
	return executeApiCall('getLogProfiles', async () => {
		return await invoke<LogProfile[]>('cntrl_get_log_profiles', { connectionId });
	});
}

/**
 * Query logs with filters
 */
export async function queryLogs(
	logType: 'traffic' | 'threat' | 'system' | 'config',
	query: string,
	limit: number = 100,
	connectionId?: string
): Promise<unknown[]> {
	return executeApiCall('queryLogs', async () => {
		return await invoke('cntrl_query_logs', {
			logType,
			query,
			limit,
			connectionId
		});
	});
}

/**
 * Get traffic logs
 */
export async function getTrafficLogs(
	device: string,
	query?: string,
	limit: number = 100,
	startTime?: string,
	endTime?: string,
	connectionId?: string
): Promise<TrafficLog[]> {
	return executeApiCall('getTrafficLogs', async () => {
		return await invoke<TrafficLog[]>('cntrl_get_traffic_logs', {
			device,
			query,
			limit,
			startTime,
			endTime,
			connectionId
		});
	});
}

/**
 * Get threat logs
 */
export async function getThreatLogs(
	device: string,
	query?: string,
	limit: number = 100,
	startTime?: string,
	endTime?: string,
	connectionId?: string
): Promise<ThreatLog[]> {
	return executeApiCall('getThreatLogs', async () => {
		return await invoke<ThreatLog[]>('cntrl_get_threat_logs', {
			device,
			query,
			limit,
			startTime,
			endTime,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Policy Forge (Rule Management)
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Create a new security rule
 */
export async function createRule(
	request: RuleCreateRequest,
	connectionId?: string
): Promise<{ uuid: string; name: string }> {
	return executeApiCall('createRule', async () => {
		return await invoke('cntrl_create_rule', { request, connectionId });
	});
}

/**
 * Update an existing rule
 */
export async function updateRule(
	request: RuleUpdateRequest,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('updateRule', async () => {
		return await invoke('cntrl_update_rule', { request, connectionId });
	});
}

/**
 * Delete a rule
 */
export async function deleteRule(
	deviceGroup: string,
	ruleUuid: string,
	rulebase: 'pre' | 'post',
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('deleteRule', async () => {
		return await invoke('cntrl_delete_rule', {
			deviceGroup,
			ruleUuid,
			rulebase,
			connectionId
		});
	});
}

/**
 * Move a rule to a new position
 */
export async function moveRule(
	request: RuleMoveRequest,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('moveRule', async () => {
		return await invoke('cntrl_move_rule', { request, connectionId });
	});
}

/**
 * Clone a rule
 */
export async function cloneRule(
	deviceGroup: string,
	ruleUuid: string,
	newName: string,
	connectionId?: string
): Promise<{ uuid: string; name: string }> {
	return executeApiCall('cloneRule', async () => {
		return await invoke('cntrl_clone_rule', {
			deviceGroup,
			ruleUuid,
			newName,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Commit Operations
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Commit changes to Panorama
 */
export async function commitChanges(
	request?: CommitRequest,
	connectionId?: string
): Promise<CommitResult> {
	return executeApiCall('commitChanges', async () => {
		return await invoke<CommitResult>('cntrl_commit_changes', {
			request,
			connectionId
		});
	});
}

/**
 * Push configuration to devices
 */
export async function pushToDevices(
	request: PushRequest,
	connectionId?: string
): Promise<CommitResult> {
	return executeApiCall('pushToDevices', async () => {
		return await invoke<CommitResult>('cntrl_push_to_devices', {
			request,
			connectionId
		});
	});
}

/**
 * Get commit job status
 */
export async function getCommitStatus(jobId: string, connectionId?: string): Promise<CommitResult> {
	return executeApiCall('getCommitStatus', async () => {
		return await invoke<CommitResult>('cntrl_get_commit_status', {
			jobId,
			connectionId
		});
	});
}

/**
 * Get general job status
 */
export async function getJobStatus(jobId: string, connectionId?: string): Promise<JobStatus> {
	return executeApiCall('getJobStatus', async () => {
		return await invoke<JobStatus>('cntrl_get_job_status', {
			jobId,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Object Management
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Create an address object
 */
export async function createAddressObject(
	deviceGroup: string,
	obj: AddressObject,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('createAddressObject', async () => {
		return await invoke('cntrl_create_address_object', {
			deviceGroup,
			object: obj,
			connectionId
		});
	});
}

/**
 * Update an address object
 */
export async function updateAddressObject(
	deviceGroup: string,
	name: string,
	updates: Partial<AddressObject>,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('updateAddressObject', async () => {
		return await invoke('cntrl_update_address_object', {
			deviceGroup,
			name,
			updates,
			connectionId
		});
	});
}

/**
 * Delete an address object
 */
export async function deleteAddressObject(
	deviceGroup: string,
	name: string,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('deleteAddressObject', async () => {
		return await invoke('cntrl_delete_address_object', {
			deviceGroup,
			name,
			connectionId
		});
	});
}

/**
 * Create a service object
 */
export async function createServiceObject(
	deviceGroup: string,
	obj: ServiceObject,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('createServiceObject', async () => {
		return await invoke('cntrl_create_service_object', {
			deviceGroup,
			object: obj,
			connectionId
		});
	});
}

/**
 * Update a service object
 */
export async function updateServiceObject(
	deviceGroup: string,
	name: string,
	updates: Partial<ServiceObject>,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('updateServiceObject', async () => {
		return await invoke('cntrl_update_service_object', {
			deviceGroup,
			name,
			updates,
			connectionId
		});
	});
}

/**
 * Delete a service object
 */
export async function deleteServiceObject(
	deviceGroup: string,
	name: string,
	connectionId?: string
): Promise<{ success: boolean }> {
	return executeApiCall('deleteServiceObject', async () => {
		return await invoke('cntrl_delete_service_object', {
			deviceGroup,
			name,
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Security Profiles
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get all security profile groups
 */
export async function getSecurityProfiles(connectionId?: string): Promise<SecurityProfileGroup[]> {
	return executeApiCall('getSecurityProfiles', async () => {
		return await invoke<SecurityProfileGroup[]>('cntrl_get_security_profiles', {
			connectionId
		});
	});
}

/**
 * Get URL filtering profiles
 */
export async function getUrlFilteringProfiles(connectionId?: string): Promise<UrlFilteringProfile[]> {
	return executeApiCall('getUrlFilteringProfiles', async () => {
		return await invoke<UrlFilteringProfile[]>('cntrl_get_url_filtering_profiles', {
			connectionId
		});
	});
}

/**
 * Get antivirus profiles
 */
export async function getAntivirusProfiles(connectionId?: string): Promise<AntivirusProfile[]> {
	return executeApiCall('getAntivirusProfiles', async () => {
		return await invoke<AntivirusProfile[]>('cntrl_get_antivirus_profiles', {
			connectionId
		});
	});
}

/**
 * Get vulnerability protection profiles
 */
export async function getVulnerabilityProfiles(connectionId?: string): Promise<VulnerabilityProfile[]> {
	return executeApiCall('getVulnerabilityProfiles', async () => {
		return await invoke<VulnerabilityProfile[]>('cntrl_get_vulnerability_profiles', {
			connectionId
		});
	});
}

/**
 * Get anti-spyware profiles
 */
export async function getSpywareProfiles(connectionId?: string): Promise<SpywareProfile[]> {
	return executeApiCall('getSpywareProfiles', async () => {
		return await invoke<SpywareProfile[]>('cntrl_get_spyware_profiles', {
			connectionId
		});
	});
}

// ═══════════════════════════════════════════════════════════════════════════════
// Export API object
// ═══════════════════════════════════════════════════════════════════════════════

export const cntrlApi = {
	// Connection status (delegates to pagenState)
	get isConnected() {
		return pagenState.hasDefault && panoramaState.isConfigured;
	},
	get connectionName() {
		return pagenState.defaultConnection?.name ?? null;
	},
	get connectionHost() {
		return pagenState.defaultConnection?.hostname ?? null;
	},

	// Connection management
	isConnectionReady,
	getConnectionInfo,
	refreshConnection,

	// ─────────────────────────────────────────────────────────────────────────
	// Panorama Dashboard / Panopticus
	// ─────────────────────────────────────────────────────────────────────────
	getDeviceHealth,
	getOrgHealth,
	getPanoramaInfo,

	// ─────────────────────────────────────────────────────────────────────────
	// Panorama Inventory
	// ─────────────────────────────────────────────────────────────────────────
	getManagedFirewalls,
	getDeviceGroups,
	getDeviceGroupsDetailed,
	getTemplates,
	getTemplateStacks,
	getLogCollectors,
	getWildfireAppliances,

	// ─────────────────────────────────────────────────────────────────────────
	// Policy Browser
	// ─────────────────────────────────────────────────────────────────────────
	getPolicyRules,
	getSecurityRules,
	getNatRules,
	getQosRules,
	getPolicyObjects,
	getAddressObjects,
	getServiceObjects,
	getApplicationGroups,

	// ─────────────────────────────────────────────────────────────────────────
	// Hygiene Analysis
	// ─────────────────────────────────────────────────────────────────────────
	analyzePolicyHygiene,
	getUnusedRules,
	getShadowedRules,
	getOverlyPermissiveRules,

	// ─────────────────────────────────────────────────────────────────────────
	// Policy Density
	// ─────────────────────────────────────────────────────────────────────────
	getPolicyDensity,
	getPolicyDensityAnalysis,
	getRuleComplexity,

	// ─────────────────────────────────────────────────────────────────────────
	// Dominion (Device Group Hierarchy)
	// ─────────────────────────────────────────────────────────────────────────
	getDeviceGroupHierarchy,
	getInheritanceInfo,

	// ─────────────────────────────────────────────────────────────────────────
	// Hitmap 360
	// ─────────────────────────────────────────────────────────────────────────
	getRuleHitCounts,
	getRuleHitCountsDetailed,
	getHitmapAnalysis,
	getHitCountTrends,
	getColdRules,

	// ─────────────────────────────────────────────────────────────────────────
	// Overlap Analysis
	// ─────────────────────────────────────────────────────────────────────────
	analyzeRuleOverlap,
	getRedundantRules,

	// ─────────────────────────────────────────────────────────────────────────
	// Blast Radius
	// ─────────────────────────────────────────────────────────────────────────
	calculateBlastRadius,
	simulateRuleChange,

	// ─────────────────────────────────────────────────────────────────────────
	// Route Sentry
	// ─────────────────────────────────────────────────────────────────────────
	getRoutingTable,
	analyzeRoutes,
	getBgpPeers,

	// ─────────────────────────────────────────────────────────────────────────
	// Session Oracle
	// ─────────────────────────────────────────────────────────────────────────
	searchSessions,
	querySessions,
	getSessionDetails,
	clearSession,

	// ─────────────────────────────────────────────────────────────────────────
	// Timewarp (Config History)
	// ─────────────────────────────────────────────────────────────────────────
	getConfigHistory,
	compareConfigs,
	getAuditLog,

	// ─────────────────────────────────────────────────────────────────────────
	// Policy Enumeration
	// ─────────────────────────────────────────────────────────────────────────
	enumeratePolicies,
	getPolicyHierarchy,

	// ─────────────────────────────────────────────────────────────────────────
	// PAN-OS Lifecycle
	// ─────────────────────────────────────────────────────────────────────────
	getSoftwareVersions,
	getContentVersions,
	checkUpgradePath,

	// ─────────────────────────────────────────────────────────────────────────
	// Health Monitor
	// ─────────────────────────────────────────────────────────────────────────
	getSystemHealth,
	getSystemResources,
	getInterfaceStatus,
	getHaStatus,

	// ─────────────────────────────────────────────────────────────────────────
	// Syslog / Logr
	// ─────────────────────────────────────────────────────────────────────────
	getSyslogConfig,
	getLogProfiles,
	queryLogs,
	getTrafficLogs,
	getThreatLogs,

	// ─────────────────────────────────────────────────────────────────────────
	// Policy Forge (Rule Management)
	// ─────────────────────────────────────────────────────────────────────────
	createRule,
	updateRule,
	deleteRule,
	moveRule,
	cloneRule,

	// ─────────────────────────────────────────────────────────────────────────
	// Commit Operations
	// ─────────────────────────────────────────────────────────────────────────
	commitChanges,
	pushToDevices,
	getCommitStatus,
	getJobStatus,

	// ─────────────────────────────────────────────────────────────────────────
	// Object Management
	// ─────────────────────────────────────────────────────────────────────────
	createAddressObject,
	updateAddressObject,
	deleteAddressObject,
	createServiceObject,
	updateServiceObject,
	deleteServiceObject,

	// ─────────────────────────────────────────────────────────────────────────
	// Security Profiles
	// ─────────────────────────────────────────────────────────────────────────
	getSecurityProfiles,
	getUrlFilteringProfiles,
	getAntivirusProfiles,
	getVulnerabilityProfiles,
	getSpywareProfiles,

	// ─────────────────────────────────────────────────────────────────────────
	// Error types for consumers
	// ─────────────────────────────────────────────────────────────────────────
	ConnectionError,
	ApiError
};
