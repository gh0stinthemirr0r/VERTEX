// ═══════════════════════════════════════════════════════════════════════════════
// OVERLAP ANALYSIS - PANORAMA API CLIENT
// Enterprise-grade API integration with robust data normalization
// ═══════════════════════════════════════════════════════════════════════════════

import { apiClient } from '$lib/api/client';
import type {
	AddressObject,
	AddressGroup,
	ServiceObject,
	ServiceGroup,
	ApplicationObject,
	ApplicationGroup,
	SecurityRule,
	RuleHitCount,
	DeviceGroup,
	MatchingRule,
	SearchCriteria,
	UserIdEntry
} from '$lib/types/overlap-analysis';

// ─────────────────────────────────────────────────────────────────────────────────
// API Base Configuration
// ─────────────────────────────────────────────────────────────────────────────────

const API_BASE = '/api/pa';

// Enable debug logging for troubleshooting
const DEBUG = false;

function debugLog(context: string, ...args: any[]) {
	if (DEBUG) {
		console.log(`[OverlapAnalysis:${context}]`, ...args);
	}
}

// ─────────────────────────────────────────────────────────────────────────────────
// Data Normalization Utilities
// These functions transform backend response formats to match TypeScript types
// ─────────────────────────────────────────────────────────────────────────────────

/**
 * Normalize an array field - handles both direct arrays and { member: [] } structures
 * Backend may return: ["a", "b"] OR { member: ["a", "b"] }
 * We normalize to: { member: ["a", "b"] }
 */
function normalizeArrayField(value: any): { member: string[] } {
	if (!value) return { member: [] };
	if (Array.isArray(value)) return { member: value };
	if (value.member && Array.isArray(value.member)) return value;
	if (typeof value === 'string') return { member: [value] };
	return { member: [] };
}

/**
 * Extract string array from various formats
 */
function extractStringArray(value: any): string[] {
	if (!value) return [];
	if (Array.isArray(value)) return value.filter(v => typeof v === 'string');
	if (value.member && Array.isArray(value.member)) return value.member;
	if (typeof value === 'string') return [value];
	return [];
}

/**
 * Normalize a security rule from backend format to expected TypeScript format
 * Handles field naming differences (@name vs name) and structure differences
 */
function normalizeSecurityRule(raw: any): SecurityRule {
	// Handle field naming: backend uses 'name', frontend expects '@name'
	const name = raw['@name'] || raw.name || 'unnamed';
	const uuid = raw['@uuid'] || raw.uuid || raw.name_id || `${name}-${Date.now()}`;
	const location = raw['@location'] || raw.location || 'unknown';
	const deviceGroup = raw['@device-group'] || raw.device_group || raw.deviceGroup;

	// Normalize array fields - backend may return:
	// - Palo Alto XML format: from, to, source, destination, application, service
	// - Backend transformed format: source_zones, destination_zones, source_addresses, etc.
	// - Direct arrays or nested { member: [] } structures
	const fromZones = normalizeArrayField(raw.from || raw.source_zones);
	const toZones = normalizeArrayField(raw.to || raw.destination_zones);
	const sourceAddrs = normalizeArrayField(raw.source || raw.source_addresses);
	const destAddrs = normalizeArrayField(raw.destination || raw.destination_addresses);
	const apps = normalizeArrayField(raw.application || raw.applications);
	const svcs = normalizeArrayField(raw.service || raw.services);
	const sourceUsers = normalizeArrayField(raw['source-user'] || raw.source_user || raw.users);
	const tags = normalizeArrayField(raw.tag || raw.tags);
	const categories = normalizeArrayField(raw.category);
	const hipProfiles = normalizeArrayField(raw['hip-profiles'] || raw.hip_profiles);

	// Normalize boolean fields
	const disabled = raw.disabled === 'yes' || raw.disabled === true || raw.disabled === 'true' ? 'yes' : undefined;
	const negateSource = raw['negate-source'] === 'yes' || raw.negate_source === true || raw.negateSource === true ? 'yes' : undefined;
	const negateDest = raw['negate-destination'] === 'yes' || raw.negate_destination === true || raw.negateDestination === true ? 'yes' : undefined;
	const logStart = raw['log-start'] === 'yes' || raw.log_start === true ? 'yes' : undefined;
	const logEnd = raw['log-end'] === 'yes' || raw.log_end === true ? 'yes' : undefined;

	// Normalize action
	const action = (raw.action || 'allow').toLowerCase() as SecurityRule['action'];
	
	// Normalize rule type
	const ruleType = raw['rule-type'] || raw.rule_type || raw.ruleType || 'universal';

	const normalized: SecurityRule = {
		'@name': name,
		'@uuid': uuid,
		'@location': location,
		'from': fromZones,
		'to': toZones,
		'source': sourceAddrs,
		'destination': destAddrs,
		'application': apps,
		'service': svcs,
		'action': action,
	};

	// Add optional fields only if present
	if (deviceGroup) normalized['@device-group'] = deviceGroup;
	if (disabled) normalized.disabled = disabled;
	if (raw.description) normalized.description = raw.description;
	if (tags.member.length > 0) normalized.tag = tags;
	// Include source-user if there are specific users (not just "any" by itself)
	// In Palo Alto, "any" alone means all users, but mixed lists like ["any", "domain\\admin"]
	// or specific users should be preserved for accurate matching
	const hasOnlyAny = sourceUsers.member.length === 1 &&
		sourceUsers.member[0].toLowerCase() === 'any';
	if (sourceUsers.member.length > 0 && !hasOnlyAny) {
		normalized['source-user'] = sourceUsers;
	}
	if (negateSource) normalized['negate-source'] = negateSource;
	if (negateDest) normalized['negate-destination'] = negateDest;
	if (ruleType !== 'universal') normalized['rule-type'] = ruleType as SecurityRule['rule-type'];
	if (logStart) normalized['log-start'] = logStart;
	if (logEnd) normalized['log-end'] = logEnd;
	if (raw['log-setting'] || raw.log_setting) {
		normalized['log-setting'] = raw['log-setting'] || raw.log_setting;
	}
	if (categories.member.length > 0) normalized.category = categories;
	if (hipProfiles.member.length > 0) normalized['hip-profiles'] = hipProfiles;

	// Handle profile settings
	if (raw['profile-setting'] || raw.profile_setting) {
		normalized['profile-setting'] = raw['profile-setting'] || raw.profile_setting;
	}

	return normalized;
}

/**
 * Normalize an address object from backend format
 */
function normalizeAddressObject(raw: any): AddressObject {
	const name = raw['@name'] || raw.name || '';
	const location = raw['@location'] || raw.location || 'shared';
	const deviceGroup = raw['@device-group'] || raw.device_group || raw.deviceGroup;

	const normalized: AddressObject = {
		'@name': name,
		'@location': location,
	};

	if (deviceGroup) normalized['@device-group'] = deviceGroup;
	if (raw.description) normalized.description = raw.description;

	// Handle various address type formats
	// Backend might return: { type: "ip-netmask", value: "10.0.0.0/8" }
	// Or: { "ip-netmask": "10.0.0.0/8" }
	if (raw['ip-netmask']) {
		normalized['ip-netmask'] = raw['ip-netmask'];
	} else if (raw.type === 'ip-netmask' && raw.value) {
		normalized['ip-netmask'] = raw.value;
	} else if (raw.ip_netmask) {
		normalized['ip-netmask'] = raw.ip_netmask;
	}

	if (raw['ip-range']) {
		normalized['ip-range'] = raw['ip-range'];
	} else if (raw.type === 'ip-range' && raw.value) {
		normalized['ip-range'] = raw.value;
	} else if (raw.ip_range) {
		normalized['ip-range'] = raw.ip_range;
	}

	if (raw['ip-wildcard']) {
		normalized['ip-wildcard'] = raw['ip-wildcard'];
	} else if (raw.type === 'ip-wildcard' && raw.value) {
		normalized['ip-wildcard'] = raw.value;
	} else if (raw.ip_wildcard) {
		normalized['ip-wildcard'] = raw.ip_wildcard;
	}

	if (raw.fqdn) {
		normalized.fqdn = raw.fqdn;
	} else if (raw.type === 'fqdn' && raw.value) {
		normalized.fqdn = raw.value;
	}

	// Handle tags
	if (raw.tag) {
		normalized.tag = normalizeArrayField(raw.tag);
	}

	return normalized;
}

/**
 * Normalize an address group from backend format
 */
function normalizeAddressGroup(raw: any): AddressGroup {
	const name = raw['@name'] || raw.name || '';
	const location = raw['@location'] || raw.location || 'shared';
	const deviceGroup = raw['@device-group'] || raw.device_group || raw.deviceGroup;

	const normalized: AddressGroup = {
		'@name': name,
		'@location': location,
	};

	if (deviceGroup) normalized['@device-group'] = deviceGroup;
	if (raw.description) normalized.description = raw.description;

	// Handle static members - backend might return: { members: [...] } or { static: { member: [...] } }
	const members = raw.members || raw.static?.member || raw.member || [];
	if (Array.isArray(members) && members.length > 0) {
		normalized.static = { member: members };
	}

	// Handle dynamic filter
	if (raw.dynamic) {
		normalized.dynamic = typeof raw.dynamic === 'string' 
			? { filter: raw.dynamic }
			: raw.dynamic;
	}

	if (raw.tag) {
		normalized.tag = normalizeArrayField(raw.tag);
	}

	return normalized;
}

/**
 * Normalize a service object from backend format
 */
function normalizeServiceObject(raw: any): ServiceObject {
	const name = raw['@name'] || raw.name || '';
	const location = raw['@location'] || raw.location || 'shared';
	const deviceGroup = raw['@device-group'] || raw.device_group || raw.deviceGroup;

	const normalized: ServiceObject = {
		'@name': name,
		'@location': location,
		protocol: {},
	};

	if (deviceGroup) normalized['@device-group'] = deviceGroup;
	if (raw.description) normalized.description = raw.description;

	// Handle protocol - backend might return various formats
	if (raw.protocol) {
		normalized.protocol = raw.protocol;
	} else if (raw.tcp_port || raw.port) {
		// Backend returns: { tcp_port: "443" } or { port: "443", protocol: "tcp" }
		const port = raw.tcp_port || raw.port;
		if (raw.proto === 'tcp' || raw.tcp_port || !raw.proto) {
			normalized.protocol.tcp = { port };
		} else if (raw.proto === 'udp' || raw.udp_port) {
			normalized.protocol.udp = { port: raw.udp_port || port };
		}
	} else if (raw.udp_port) {
		normalized.protocol.udp = { port: raw.udp_port };
	}

	if (raw.tag) {
		normalized.tag = normalizeArrayField(raw.tag);
	}

	return normalized;
}

/**
 * Normalize a service group from backend format
 */
function normalizeServiceGroup(raw: any): ServiceGroup {
	const name = raw['@name'] || raw.name || '';
	const location = raw['@location'] || raw.location || 'shared';
	const deviceGroup = raw['@device-group'] || raw.device_group || raw.deviceGroup;

	// Handle members array
	const members = raw.members?.member || raw.members || raw.member || [];
	const memberArray = Array.isArray(members) ? members : [members].filter(Boolean);

	const normalized: ServiceGroup = {
		'@name': name,
		'@location': location,
		members: { member: memberArray },
	};

	if (deviceGroup) normalized['@device-group'] = deviceGroup;

	if (raw.tag) {
		normalized.tag = normalizeArrayField(raw.tag);
	}

	return normalized;
}

/**
 * Normalize an application object from backend format
 */
function normalizeApplicationObject(raw: any): ApplicationObject {
	const name = raw['@name'] || raw.name || '';

	const normalized: ApplicationObject = {
		'@name': name,
	};

	if (raw.category) normalized.category = raw.category;
	if (raw.subcategory) normalized.subcategory = raw.subcategory;
	if (raw.technology) normalized.technology = raw.technology;
	if (raw.risk !== undefined) normalized.risk = raw.risk;
	if (raw.description) normalized.description = raw.description;

	return normalized;
}

/**
 * Normalize an application group from backend format
 */
function normalizeApplicationGroup(raw: any): ApplicationGroup {
	const name = raw['@name'] || raw.name || '';
	const location = raw['@location'] || raw.location || 'shared';
	const deviceGroup = raw['@device-group'] || raw.device_group || raw.deviceGroup;

	// Handle members array
	const members = raw.members?.member || raw.members || raw.member || [];
	const memberArray = Array.isArray(members) ? members : [members].filter(Boolean);

	const normalized: ApplicationGroup = {
		'@name': name,
		'@location': location,
		members: { member: memberArray },
	};

	if (deviceGroup) normalized['@device-group'] = deviceGroup;

	return normalized;
}

/**
 * Normalize a rule hit count from backend format
 */
function normalizeRuleHitCount(raw: any): RuleHitCount {
	const name = raw['@name'] || raw.name || raw.rule_name || '';
	const hitCount = raw['hit-count'] ?? raw.hit_count ?? raw.hitCount ?? 0;

	const normalized: RuleHitCount = {
		'@name': name,
		'hit-count': typeof hitCount === 'number' ? hitCount : parseInt(hitCount, 10) || 0,
	};

	// Handle timestamps - backend might return various formats
	const lastHit = raw['last-hit-timestamp'] ?? raw.last_hit_timestamp ?? raw.last_hit;
	if (lastHit !== undefined && lastHit !== null) {
		normalized['last-hit-timestamp'] = typeof lastHit === 'number' ? lastHit : parseInt(lastHit, 10);
	}

	const firstHit = raw['first-hit-timestamp'] ?? raw.first_hit_timestamp ?? raw.first_hit;
	if (firstHit !== undefined && firstHit !== null) {
		normalized['first-hit-timestamp'] = typeof firstHit === 'number' ? firstHit : parseInt(firstHit, 10);
	}

	const lastReset = raw['last-reset-timestamp'] ?? raw.last_reset_timestamp;
	if (lastReset !== undefined && lastReset !== null) {
		normalized['last-reset-timestamp'] = typeof lastReset === 'number' ? lastReset : parseInt(lastReset, 10);
	}

	const ruleCreation = raw['rule-creation-timestamp'] ?? raw.rule_creation_timestamp;
	if (ruleCreation !== undefined && ruleCreation !== null) {
		normalized['rule-creation-timestamp'] = typeof ruleCreation === 'number' ? ruleCreation : parseInt(ruleCreation, 10);
	}

	const ruleModification = raw['rule-modification-timestamp'] ?? raw.rule_modification_timestamp;
	if (ruleModification !== undefined && ruleModification !== null) {
		normalized['rule-modification-timestamp'] = typeof ruleModification === 'number' ? ruleModification : parseInt(ruleModification, 10);
	}

	return normalized;
}

// ─────────────────────────────────────────────────────────────────────────────────
// Device Groups
// ─────────────────────────────────────────────────────────────────────────────────

export async function getDeviceGroups(): Promise<DeviceGroup[]> {
	const response = await apiClient.get<any>(`${API_BASE}/device-groups`);
	
	// Handle various response formats
	if (Array.isArray(response)) {
		return response.map(dg => typeof dg === 'string' ? { name: dg } : dg);
	}
	if (response?.device_groups) {
		return response.device_groups;
	}
	return [];
}

// ─────────────────────────────────────────────────────────────────────────────────
// Zones
// ─────────────────────────────────────────────────────────────────────────────────

export interface ZoneObject {
	'@name': string;
	'@location'?: string;
	'@device-group'?: string;
	'network'?: {
		'layer3'?: { member?: string[] };
		'layer2'?: { member?: string[] };
		'virtual-wire'?: { member?: string[] };
		'tap'?: { member?: string[] };
		'tunnel'?: { member?: string[] };
	};
	'enable-user-identification'?: string;
	'enable-device-identification'?: string;
}

export async function getZones(deviceGroup?: string): Promise<string[]> {
	// First try the new zones-from-rules endpoint (more reliable as it extracts zones from actual policies)
	try {
		const endpoint = deviceGroup
			? `${API_BASE}/zones-from-rules?deviceGroup=${encodeURIComponent(deviceGroup)}`
			: `${API_BASE}/zones-from-rules`;

		const response = await apiClient.get<any[]>(endpoint);
		const zones = response ?? [];

		// Normalize zone names from response
		const zoneNames = zones
			.map(zone => {
				if (typeof zone === 'string') return zone;
				return zone['@name'] || zone.name || '';
			})
			.filter(name => name !== '')
			.sort((a, b) => a.localeCompare(b));

		if (zoneNames.length > 0) {
			debugLog('getZones', `Loaded ${zoneNames.length} zones from rules for ${deviceGroup || 'shared'}`);
			return zoneNames;
		}
	} catch (err) {
		debugLog('getZones', 'zones-from-rules failed, falling back to zones endpoint:', err);
	}

	// Fallback to original zones endpoint (queries Panorama zone config)
	const endpoint = deviceGroup
		? `${API_BASE}/zones?deviceGroup=${encodeURIComponent(deviceGroup)}`
		: `${API_BASE}/zones`;

	const response = await apiClient.get<any[]>(endpoint);
	const zones = response ?? [];

	// Normalize zone names from various response formats
	return zones
		.map(zone => {
			if (typeof zone === 'string') return zone;
			return zone['@name'] || zone.name || '';
		})
		.filter(name => name !== '')
		.sort((a, b) => a.localeCompare(b));
}

export async function getZoneObjects(deviceGroup?: string): Promise<ZoneObject[]> {
	const endpoint = deviceGroup
		? `${API_BASE}/zones?deviceGroup=${encodeURIComponent(deviceGroup)}`
		: `${API_BASE}/zones`;
	
	const response = await apiClient.get<any[]>(endpoint);
	return (response ?? []).map(zone => ({
		'@name': zone['@name'] || zone.name || '',
		'@location': zone['@location'] || zone.location,
		'@device-group': zone['@device-group'] || zone.device_group,
		network: zone.network,
		'enable-user-identification': zone['enable-user-identification'],
		'enable-device-identification': zone['enable-device-identification'],
	}));
}

// ─────────────────────────────────────────────────────────────────────────────────
// Address Objects
// ─────────────────────────────────────────────────────────────────────────────────

export async function getAddresses(deviceGroup: string): Promise<AddressObject[]> {
	const response = await apiClient.get<any[]>(
		`${API_BASE}/addresses?deviceGroup=${encodeURIComponent(deviceGroup)}`
	);
	const raw = response ?? [];
	debugLog('getAddresses', `Received ${raw.length} addresses for ${deviceGroup}`);
	return raw.map(normalizeAddressObject);
}

export async function getAddressGroups(deviceGroup: string): Promise<AddressGroup[]> {
	const response = await apiClient.get<any[]>(
		`${API_BASE}/address-groups?deviceGroup=${encodeURIComponent(deviceGroup)}`
	);
	const raw = response ?? [];
	debugLog('getAddressGroups', `Received ${raw.length} address groups for ${deviceGroup}`);
	return raw.map(normalizeAddressGroup);
}

export async function getSharedAddresses(): Promise<AddressObject[]> {
	const response = await apiClient.get<any[]>(`${API_BASE}/addresses?location=shared`);
	const raw = response ?? [];
	debugLog('getSharedAddresses', `Received ${raw.length} shared addresses`);
	return raw.map(normalizeAddressObject);
}

export async function getSharedAddressGroups(): Promise<AddressGroup[]> {
	const response = await apiClient.get<any[]>(`${API_BASE}/address-groups?location=shared`);
	const raw = response ?? [];
	debugLog('getSharedAddressGroups', `Received ${raw.length} shared address groups`);
	return raw.map(normalizeAddressGroup);
}

// ─────────────────────────────────────────────────────────────────────────────────
// Service Objects
// ─────────────────────────────────────────────────────────────────────────────────

export async function getServices(deviceGroup: string): Promise<ServiceObject[]> {
	const response = await apiClient.get<any[]>(
		`${API_BASE}/services?deviceGroup=${encodeURIComponent(deviceGroup)}`
	);
	const raw = response ?? [];
	debugLog('getServices', `Received ${raw.length} services for ${deviceGroup}`);
	return raw.map(normalizeServiceObject);
}

export async function getServiceGroups(deviceGroup: string): Promise<ServiceGroup[]> {
	const response = await apiClient.get<any[]>(
		`${API_BASE}/service-groups?deviceGroup=${encodeURIComponent(deviceGroup)}`
	);
	const raw = response ?? [];
	debugLog('getServiceGroups', `Received ${raw.length} service groups for ${deviceGroup}`);
	return raw.map(normalizeServiceGroup);
}

export async function getSharedServices(): Promise<ServiceObject[]> {
	const response = await apiClient.get<any[]>(`${API_BASE}/services?location=shared`);
	const raw = response ?? [];
	debugLog('getSharedServices', `Received ${raw.length} shared services`);
	return raw.map(normalizeServiceObject);
}

export async function getSharedServiceGroups(): Promise<ServiceGroup[]> {
	const response = await apiClient.get<any[]>(`${API_BASE}/service-groups?location=shared`);
	const raw = response ?? [];
	debugLog('getSharedServiceGroups', `Received ${raw.length} shared service groups`);
	return raw.map(normalizeServiceGroup);
}

// ─────────────────────────────────────────────────────────────────────────────────
// Application Objects
// ─────────────────────────────────────────────────────────────────────────────────

export async function getPredefinedApplications(): Promise<ApplicationObject[]> {
	const response = await apiClient.get<any[]>(`${API_BASE}/applications`);
	const allApps = response ?? [];
	debugLog('getPredefinedApplications', `Received ${allApps.length} applications`);
	
	// Normalize all applications
	return allApps
		.map(normalizeApplicationObject)
		.filter(app => app['@name'] !== '');
}

export async function getApplications(deviceGroup?: string): Promise<string[]> {
	const endpoint = deviceGroup && deviceGroup !== 'shared'
		? `${API_BASE}/applications?deviceGroup=${encodeURIComponent(deviceGroup)}`
		: `${API_BASE}/applications`;
	
	const response = await apiClient.get<any[]>(endpoint);
	const apps = response ?? [];
	
	return apps
		.map(app => app['@name'] || app.name || '')
		.filter(name => name !== '');
}

export async function getApplicationGroups(deviceGroup: string): Promise<ApplicationGroup[]> {
	const response = await apiClient.get<any[]>(
		`${API_BASE}/application-groups?deviceGroup=${encodeURIComponent(deviceGroup)}`
	);
	const raw = response ?? [];
	debugLog('getApplicationGroups', `Received ${raw.length} application groups for ${deviceGroup}`);
	return raw.map(normalizeApplicationGroup);
}

export async function getSharedApplicationGroups(): Promise<ApplicationGroup[]> {
	const response = await apiClient.get<any[]>(`${API_BASE}/application-groups?location=shared`);
	const raw = response ?? [];
	debugLog('getSharedApplicationGroups', `Received ${raw.length} shared application groups`);
	return raw.map(normalizeApplicationGroup);
}

// ─────────────────────────────────────────────────────────────────────────────────
// URL Categories
// ─────────────────────────────────────────────────────────────────────────────────

export async function getUrlCategories(): Promise<string[]> {
	try {
		const response = await apiClient.get<any>(`${API_BASE}/url-categories`);
		if (Array.isArray(response)) return response;
		if (response?.categories) return response.categories;
		return [];
	} catch {
		return [];
	}
}

export async function getCustomUrlCategories(deviceGroup?: string): Promise<string[]> {
	try {
		const endpoint = deviceGroup
			? `${API_BASE}/custom-url-categories?deviceGroup=${encodeURIComponent(deviceGroup)}`
			: `${API_BASE}/custom-url-categories`;
		const response = await apiClient.get<any>(endpoint);
		if (Array.isArray(response)) return response;
		if (response?.categories) return response.categories;
		return [];
	} catch {
		return [];
	}
}

export async function getAllUrlCategories(deviceGroup?: string): Promise<string[]> {
	const [predefined, custom] = await Promise.all([
		getUrlCategories(),
		getCustomUrlCategories(deviceGroup)
	]);
	const combined = [...new Set([...predefined, ...custom])];
	return combined.sort((a, b) => a.localeCompare(b));
}

// ─────────────────────────────────────────────────────────────────────────────────
// Users
// ─────────────────────────────────────────────────────────────────────────────────

export async function getUsers(deviceGroup?: string): Promise<string[]> {
	// Combine users from multiple sources for comprehensive coverage:
	// 1. Users/groups extracted from security rules (shows what's actually used in policies)
	// 2. Users from User-ID operational data (shows currently active users/groups)

	const allUsers = new Set<string>();

	// Source 1: Extract users/groups from security rules
	try {
		const endpoint = deviceGroup
			? `${API_BASE}/users-from-rules?deviceGroup=${encodeURIComponent(deviceGroup)}`
			: `${API_BASE}/users-from-rules`;
		const response = await apiClient.get<any>(endpoint);
		if (Array.isArray(response)) {
			for (const user of response) {
				if (user && typeof user === 'string' && user.trim()) {
					allUsers.add(user.trim());
				}
			}
			debugLog('getUsers', `Loaded ${response.length} users/groups from rules`);
		}
	} catch (err) {
		debugLog('getUsers', 'users-from-rules failed:', err);
	}

	// Source 2: Get users from User-ID operational data (active sessions)
	try {
		const endpoint = deviceGroup
			? `${API_BASE}/users?deviceGroup=${encodeURIComponent(deviceGroup)}`
			: `${API_BASE}/users`;
		const response = await apiClient.get<any>(endpoint);
		const users = Array.isArray(response) ? response : (response?.users ?? []);
		for (const user of users) {
			if (user && typeof user === 'string' && user.trim()) {
				allUsers.add(user.trim());
			}
		}
		debugLog('getUsers', `Loaded ${users.length} users from User-ID operational data`);
	} catch (err) {
		debugLog('getUsers', 'User-ID users endpoint failed:', err);
	}

	// Convert to sorted array
	const result = Array.from(allUsers).sort((a, b) => a.localeCompare(b));
	debugLog('getUsers', `Total unique users/groups: ${result.length}`);
	return result;
}

/**
 * Get User-ID entries with enhanced metadata (properly fetches AD groups)
 * Returns structured entries with type, domain, source, and description information
 * 
 * Uses the enhanced backend endpoint that fetches from multiple sources:
 * - AD group mappings (configured group-to-user associations)
 * - Registered users (User-ID to IP mappings from agents)
 * - Users extracted from existing security rules
 * 
 * @param deviceGroup Optional device group to scope the query
 * @param options Optional configuration for what sources to include
 */
export async function getUserIdEntries(
	deviceGroup?: string,
	options?: {
		includeGroups?: boolean;
		includeUsers?: boolean;
		includeFromRules?: boolean;
	}
): Promise<UserIdEntry[]> {
	try {
		// Build query parameters
		const params = new URLSearchParams();
		if (deviceGroup) {
			params.append('deviceGroup', deviceGroup);
		}
		// Include sources (default to true if not specified)
		if (options?.includeGroups !== undefined) {
			params.append('includeGroups', options.includeGroups.toString());
		}
		if (options?.includeUsers !== undefined) {
			params.append('includeUsers', options.includeUsers.toString());
		}
		if (options?.includeFromRules !== undefined) {
			params.append('includeFromRules', options.includeFromRules.toString());
		}

		const endpoint = `${API_BASE}/user-id/entries${params.toString() ? `?${params.toString()}` : ''}`;
		const response = await apiClient.get<any>(endpoint);
		
		// Handle enhanced backend response format: { success: true, entries: [...], count: number, errors?: [...] }
		if (response?.success && response?.entries && Array.isArray(response.entries)) {
			if (response.errors && Array.isArray(response.errors) && response.errors.length > 0) {
				console.warn('[getUserIdEntries] Backend returned some errors:', response.errors);
			}
			
			return response.entries.map((entry: any) => ({
				name: entry.name || '',
				// Backend uses 'type' field (from serde rename), handle both formats for compatibility
				type: (entry.type || entry['type'] || entry.entry_type || 'user') as UserIdEntry['type'],
				domain: entry.domain,
				source: entry.source,
				description: entry.description
			}));
		}
		
		// Fallback: Handle direct array response (legacy format)
		if (Array.isArray(response)) {
			return response.map((entry: any) => ({
				name: entry.name || '',
				type: (entry.type || entry['type'] || 'user') as UserIdEntry['type'],
				domain: entry.domain,
				source: entry.source,
				description: entry.description
			}));
		}
		
		// Fallback: Handle { entries: [...] } format
		if (response?.entries && Array.isArray(response.entries)) {
			return response.entries.map((entry: any) => ({
				name: entry.name || '',
				type: (entry.type || entry['type'] || 'user') as UserIdEntry['type'],
				domain: entry.domain,
				source: entry.source,
				description: entry.description
			}));
		}
		
		debugLog('getUserIdEntries', 'No entries found in response', response);
		return [];
	} catch (err) {
		debugLog('getUserIdEntries', 'Failed to get User-ID entries:', err);
		console.error('[getUserIdEntries] Error fetching User-ID entries:', err);
		return [];
	}
}

// ─────────────────────────────────────────────────────────────────────────────────
// Security Rules
// ─────────────────────────────────────────────────────────────────────────────────

export async function getSecurityRules(
	deviceGroup: string,
	rulebase: 'pre' | 'post' = 'pre'
): Promise<SecurityRule[]> {
	const response = await apiClient.get<any>(
		`${API_BASE}/policies/security?device-group=${encodeURIComponent(deviceGroup)}&rulebase=${rulebase}`
	);
	
	// Handle various response formats
	let rawRules: any[] = [];
	if (Array.isArray(response)) {
		rawRules = response;
	} else if (response?.rules && Array.isArray(response.rules)) {
		rawRules = response.rules;
	}
	
	debugLog('getSecurityRules', `Received ${rawRules.length} rules for ${deviceGroup}/${rulebase}`);
	
	// Sample the first rule for debugging
	if (DEBUG && rawRules.length > 0) {
		debugLog('getSecurityRules', 'Sample raw rule:', JSON.stringify(rawRules[0], null, 2));
	}
	
	// Normalize all rules
	return rawRules.map(normalizeSecurityRule);
}

export async function getRuleHitCounts(
	deviceGroup: string,
	rulebase: 'pre' | 'post' = 'pre'
): Promise<RuleHitCount[]> {
	const response = await apiClient.get<any>(
		`${API_BASE}/policies/security/hit-counts?device-group=${encodeURIComponent(deviceGroup)}&rulebase=${rulebase}`
	);
	
	// Handle various response formats
	let rawHits: any[] = [];
	if (Array.isArray(response)) {
		rawHits = response;
	} else if (response?.hit_counts && Array.isArray(response.hit_counts)) {
		rawHits = response.hit_counts;
	}
	
	debugLog('getRuleHitCounts', `Received ${rawHits.length} hit counts for ${deviceGroup}/${rulebase}`);
	
	return rawHits.map(normalizeRuleHitCount);
}

// ─────────────────────────────────────────────────────────────────────────────────
// Combined Policy Object Loader
// ─────────────────────────────────────────────────────────────────────────────────

export interface PolicyObjects {
	addresses: AddressObject[];
	addressGroups: AddressGroup[];
	services: ServiceObject[];
	serviceGroups: ServiceGroup[];
	applications: ApplicationObject[];
	applicationGroups: ApplicationGroup[];
	users: UserIdEntry[];
}

export async function loadAllPolicyObjects(deviceGroup: string): Promise<PolicyObjects> {
	debugLog('loadAllPolicyObjects', `Loading all policy objects for ${deviceGroup}`);
	
	const [
		dgAddresses,
		dgAddressGroups,
		dgServices,
		dgServiceGroups,
		sharedAddresses,
		sharedAddressGroups,
		sharedServices,
		sharedServiceGroups,
		predefinedApps,
		dgAppGroups,
		sharedAppGroups,
		users
	] = await Promise.all([
		getAddresses(deviceGroup).catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get DG addresses:', err); 
			return [] as AddressObject[];
		}),
		getAddressGroups(deviceGroup).catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get DG address groups:', err); 
			return [] as AddressGroup[];
		}),
		getServices(deviceGroup).catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get DG services:', err); 
			return [] as ServiceObject[];
		}),
		getServiceGroups(deviceGroup).catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get DG service groups:', err); 
			return [] as ServiceGroup[];
		}),
		getSharedAddresses().catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get shared addresses:', err); 
			return [] as AddressObject[];
		}),
		getSharedAddressGroups().catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get shared address groups:', err); 
			return [] as AddressGroup[];
		}),
		getSharedServices().catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get shared services:', err); 
			return [] as ServiceObject[];
		}),
		getSharedServiceGroups().catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get shared service groups:', err); 
			return [] as ServiceGroup[];
		}),
		getPredefinedApplications().catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get applications:', err); 
			return [] as ApplicationObject[];
		}),
		getApplicationGroups(deviceGroup).catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get DG app groups:', err); 
			return [] as ApplicationGroup[];
		}),
		getSharedApplicationGroups().catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get shared app groups:', err); 
			return [] as ApplicationGroup[];
		}),
		getUserIdEntries(deviceGroup).catch(err => { 
			console.warn('[loadAllPolicyObjects] Failed to get User-ID entries:', err); 
			return [] as UserIdEntry[];
		})
	]);

	// Deduplicate by name (prefer shared objects first, then device group specific)
	const dedupeByName = <T extends { '@name': string }>(shared: T[], dg: T[]): T[] => {
		const seen = new Set<string>();
		const result: T[] = [];
		
		// Add shared first
		for (const item of shared) {
			if (item['@name'] && !seen.has(item['@name'])) {
				seen.add(item['@name']);
				result.push(item);
			}
		}
		
		// Add device group specific (if not already seen)
		for (const item of dg) {
			if (item['@name'] && !seen.has(item['@name'])) {
				seen.add(item['@name']);
				result.push(item);
			}
		}
		
		return result;
	};

	const result: PolicyObjects = {
		addresses: dedupeByName(sharedAddresses, dgAddresses),
		addressGroups: dedupeByName(sharedAddressGroups, dgAddressGroups),
		services: dedupeByName(sharedServices, dgServices),
		serviceGroups: dedupeByName(sharedServiceGroups, dgServiceGroups),
		applications: predefinedApps,
		applicationGroups: dedupeByName(sharedAppGroups, dgAppGroups),
		users: users
	};

	debugLog('loadAllPolicyObjects', 'Loaded policy objects:', {
		addresses: result.addresses.length,
		addressGroups: result.addressGroups.length,
		services: result.services.length,
		serviceGroups: result.serviceGroups.length,
		applications: result.applications.length,
		applicationGroups: result.applicationGroups.length,
		users: result.users.length
	});

	return result;
}

// ─────────────────────────────────────────────────────────────────────────────────
// Rule Search / Overlap Analysis (Enhanced Version)
// ─────────────────────────────────────────────────────────────────────────────────

export interface FetchProgress {
	stage: string;
	current: number;
	total: number;
	message: string;
}

export type ProgressCallback = (progress: FetchProgress) => void;

export interface SearchResult {
	rules: MatchingRule[];
	stats: {
		totalRulesScanned: number;
		preRulesScanned: number;
		postRulesScanned: number;
		matchingRules: number;
		searchDuration: number;
	};
	errors: string[];
	warnings: string[];
	debug?: {
		sampleRule?: any;
		criteriaUsed: SearchCriteria;
		matchDetails?: string[];
	};
}

function transformRule(rule: SecurityRule & { rulebase: string }, hitData?: RuleHitCount): MatchingRule {
	// UUID is now guaranteed by normalization, but provide fallback just in case
	const ruleUuid = rule['@uuid'] || `${rule['@name']}-${rule['@location']}-${Date.now()}`;
	
	return {
		uuid: ruleUuid,
		name: rule['@name'] || 'Unnamed Rule',
		disabled: rule.disabled === 'yes',
		description: rule.description,
		tags: rule.tag?.member ?? [],
		sourceZones: rule.from?.member ?? [],
		sourceAddresses: rule.source?.member ?? [],
		sourceUsers: rule['source-user']?.member ?? ['any'],
		negateSource: rule['negate-source'] === 'yes',
		destinationZones: rule.to?.member ?? [],
		destinationAddresses: rule.destination?.member ?? [],
		negateDestination: rule['negate-destination'] === 'yes',
		applications: rule.application?.member ?? [],
		services: rule.service?.member ?? [],
		urlCategories: rule.category?.member ?? [],
		action: rule.action,
		ruleType: rule['rule-type'] ?? 'universal',
		location: rule['@location'],
		deviceGroup: rule['@device-group'],
		hitCount: hitData?.['hit-count'],
		lastHit: hitData?.['last-hit-timestamp'] 
			? new Date(hitData['last-hit-timestamp'] * 1000) 
			: undefined,
		firstHit: hitData?.['first-hit-timestamp']
			? new Date(hitData['first-hit-timestamp'] * 1000)
			: undefined
	};
}

interface MatchResult {
	matches: boolean;
	reason?: string;
}

/**
 * Enhanced matching logic with case-insensitive comparison and 'any' wildcard support
 *
 * MATCHING SEMANTICS:
 * This function finds rules that WOULD MATCH the specified traffic criteria.
 * For example, searching for source zone "DMZ" finds:
 * - Rules with "DMZ" in source zones (direct match)
 * - Rules with "any" or empty source zones (wildcard match - would catch DMZ traffic)
 *
 * IMPORTANT NOTES:
 * 1. In Palo Alto policies, an empty array for a field means "any" (matches all values)
 * 2. Matching is by object NAME, not resolved IP values. Searching for "10.0.0.1" matches
 *    rules with literal "10.0.0.1", not address objects that contain that IP
 * 3. Case-insensitive comparison is used throughout
 * 4. A rule matches if ALL specified criteria match (AND logic between fields)
 * 5. Within a field, any single match is sufficient (OR logic within field values)
 */
function matchesCriteriaDetailed(rule: SecurityRule & { rulebase: string }, criteria: SearchCriteria): MatchResult {
	// Helper for case-insensitive array matching
	const hasMatch = (ruleValues: string[], criteriaValues: string[]): boolean => {
		const ruleLower = ruleValues.map(v => v.toLowerCase());
		return criteriaValues.some(cv => ruleLower.includes(cv.toLowerCase()));
	};

	// Check if array contains 'any' wildcard
	const hasAny = (values: string[]): boolean => {
		return values.some(v => v.toLowerCase() === 'any');
	};

	// Check if the field is effectively a wildcard (empty array = any, or contains 'any')
	// In Palo Alto, an empty field means "match all" (same as 'any')
	const isWildcard = (values: string[]): boolean => {
		return values.length === 0 || hasAny(values);
	};

	// Source Zones - empty array means "any zone"
	if (criteria.sourceZones.length > 0) {
		const ruleZones = rule.from?.member ?? [];
		if (!isWildcard(ruleZones) && !hasMatch(ruleZones, criteria.sourceZones)) {
			return {
				matches: false,
				reason: `Source zones don't match (rule: [${ruleZones.join(', ')}], criteria: [${criteria.sourceZones.join(', ')}])`
			};
		}
	}

	// Source Addresses - empty array means "any address"
	if (criteria.sourceAddresses.length > 0) {
		const ruleAddrs = rule.source?.member ?? [];
		if (!isWildcard(ruleAddrs) && !hasMatch(ruleAddrs, criteria.sourceAddresses)) {
			return {
				matches: false,
				reason: `Source addresses don't match (rule: [${ruleAddrs.slice(0, 3).join(', ')}${ruleAddrs.length > 3 ? '...' : ''}])`
			};
		}
	}

	// Source Users - empty array or ['any'] means "any user"
	// Enhanced: Supports flexible domain matching (DOMAIN\user matches domain\user, user@domain, etc.)
	if (criteria.sourceUsers.length > 0) {
		const ruleUsers = rule['source-user']?.member ?? [];
		// For users, empty array also means 'any' (all users)
		if (!isWildcard(ruleUsers)) {
			// Try exact match first
			if (!hasMatch(ruleUsers, criteria.sourceUsers)) {
				// Try flexible domain matching (case-insensitive, domain-flexible)
				const matched = matchUsersFlexible(ruleUsers, criteria.sourceUsers);
				if (!matched) {
					return {
						matches: false,
						reason: `Source users don't match (rule: [${ruleUsers.slice(0, 3).join(', ')}${ruleUsers.length > 3 ? '...' : ''}])`
					};
				}
			}
		}
	}

	// Destination Zones - empty array means "any zone"
	if (criteria.destinationZones.length > 0) {
		const ruleZones = rule.to?.member ?? [];
		if (!isWildcard(ruleZones) && !hasMatch(ruleZones, criteria.destinationZones)) {
			return {
				matches: false,
				reason: `Destination zones don't match (rule: [${ruleZones.join(', ')}], criteria: [${criteria.destinationZones.join(', ')}])`
			};
		}
	}

	// Destination Addresses - empty array means "any address"
	if (criteria.destinationAddresses.length > 0) {
		const ruleAddrs = rule.destination?.member ?? [];
		if (!isWildcard(ruleAddrs) && !hasMatch(ruleAddrs, criteria.destinationAddresses)) {
			return {
				matches: false,
				reason: `Destination addresses don't match`
			};
		}
	}

	// Applications - empty array means "any application"
	if (criteria.applications.length > 0) {
		const ruleApps = rule.application?.member ?? [];
		if (!isWildcard(ruleApps) && !hasMatch(ruleApps, criteria.applications)) {
			return {
				matches: false,
				reason: `Applications don't match (rule: [${ruleApps.slice(0, 3).join(', ')}${ruleApps.length > 3 ? '...' : ''}])`
			};
		}
	}

	// Services - 'any', 'application-default', or empty array are wildcards
	if (criteria.services.length > 0) {
		const ruleSvcs = rule.service?.member ?? [];
		// 'any', 'application-default', and empty array are all wildcards
		const svcIsWildcard = ruleSvcs.length === 0 || ruleSvcs.some(s =>
			s.toLowerCase() === 'any' || s.toLowerCase() === 'application-default'
		);
		if (!svcIsWildcard && !hasMatch(ruleSvcs, criteria.services)) {
			return {
				matches: false,
				reason: `Services don't match (rule: [${ruleSvcs.slice(0, 3).join(', ')}${ruleSvcs.length > 3 ? '...' : ''}])`
			};
		}
	}

	// URL Categories - empty array means "any category"
	if (criteria.urlCategories && criteria.urlCategories.length > 0) {
		const ruleCategories = rule.category?.member ?? [];
		if (!isWildcard(ruleCategories) && !hasMatch(ruleCategories, criteria.urlCategories)) {
			return {
				matches: false,
				reason: `URL categories don't match`
			};
		}
	}

	// Action
	if (criteria.action !== 'any' && rule.action.toLowerCase() !== criteria.action.toLowerCase()) {
		return {
			matches: false,
			reason: `Action doesn't match (rule: ${rule.action}, criteria: ${criteria.action})`
		};
	}

	return { matches: true };
}

/**
 * Flexible user matching that handles domain variations
 * Matches "DOMAIN\user" with "domain\user", "user@domain", etc.
 * Extracts just the username part for comparison (case-insensitive)
 */
function matchUsersFlexible(ruleUsers: string[], criteriaUsers: string[]): boolean {
	const normalizeUser = (user: string): string => {
		const lower = user.toLowerCase();
		
		// Extract just the username part (ignore domain)
		const backslashPos = lower.indexOf('\\');
		if (backslashPos !== -1) {
			return lower.slice(backslashPos + 1);
		}
		
		const atPos = lower.indexOf('@');
		if (atPos !== -1) {
			return lower.slice(0, atPos);
		}
		
		return lower;
	};

	const ruleUsernames = new Set(ruleUsers.map(normalizeUser));
	return criteriaUsers.some(cu => ruleUsernames.has(normalizeUser(cu)));
}

export async function searchRules(
	deviceGroup: string,
	criteria: SearchCriteria,
	onProgress?: ProgressCallback
): Promise<SearchResult> {
	const startTime = Date.now();
	const errors: string[] = [];
	const warnings: string[] = [];
	const matchDetails: string[] = [];
	// Enable debug logging to help diagnose matching issues
	// Set to true to see detailed match/skip reasons in console
	const ENABLE_DEBUG = true;

	// Report progress: Fetching rules
	onProgress?.({
		stage: 'Fetching Rules',
		current: 1,
		total: 4,
		message: 'Fetching security rules from Panorama...'
	});

	// Fetch rules from both rulebases with individual error handling
	const [preRulesResult, postRulesResult, preHitsResult, postHitsResult] = await Promise.allSettled([
		getSecurityRules(deviceGroup, 'pre'),
		getSecurityRules(deviceGroup, 'post'),
		getRuleHitCounts(deviceGroup, 'pre'),
		getRuleHitCounts(deviceGroup, 'post')
	]);

	// Extract results with error tracking
	const preRules = preRulesResult.status === 'fulfilled' ? preRulesResult.value : [];
	const postRules = postRulesResult.status === 'fulfilled' ? postRulesResult.value : [];
	const preHits = preHitsResult.status === 'fulfilled' ? preHitsResult.value : [];
	const postHits = postHitsResult.status === 'fulfilled' ? postHitsResult.value : [];

	if (preRulesResult.status === 'rejected') {
		const error = preRulesResult.reason instanceof Error ? preRulesResult.reason.message : String(preRulesResult.reason);
		errors.push(`Failed to fetch pre-rulebase: ${error}`);
	}
	if (postRulesResult.status === 'rejected') {
		const error = postRulesResult.reason instanceof Error ? postRulesResult.reason.message : String(postRulesResult.reason);
		errors.push(`Failed to fetch post-rulebase: ${error}`);
	}
	if (preHitsResult.status === 'rejected') {
		const error = preHitsResult.reason instanceof Error ? preHitsResult.reason.message : String(preHitsResult.reason);
		warnings.push(`Failed to fetch pre-rulebase hit counts: ${error}`);
	}
	if (postHitsResult.status === 'rejected') {
		const error = postHitsResult.reason instanceof Error ? postHitsResult.reason.message : String(postHitsResult.reason);
		warnings.push(`Failed to fetch post-rulebase hit counts: ${error}`);
	}

	// Check if we got any rules at all
	if (preRules.length === 0 && postRules.length === 0) {
		errors.push('No security rules were retrieved. Verify device group name and API connectivity.');
		
		return {
			rules: [],
			stats: {
				totalRulesScanned: 0,
				preRulesScanned: 0,
				postRulesScanned: 0,
				matchingRules: 0,
				searchDuration: Date.now() - startTime
			},
			errors,
			warnings,
			debug: ENABLE_DEBUG ? {
				criteriaUsed: criteria,
				matchDetails
			} : undefined
		};
	}

	// Report progress: Building index
	onProgress?.({
		stage: 'Building Index',
		current: 2,
		total: 4,
		message: 'Building hit count index...'
	});

	// Create hit count lookup (case-insensitive)
	const hitCountMap = new Map<string, RuleHitCount>();
	[...preHits, ...postHits].forEach(hit => {
		const name = hit['@name'];
		if (name) hitCountMap.set(name.toLowerCase(), hit);
	});

	// Combine all rules with rulebase tag
	const allRules = [
		...preRules.map(r => ({ ...r, rulebase: 'pre-rulebase' as const })),
		...postRules.map(r => ({ ...r, rulebase: 'post-rulebase' as const }))
	];

	// Report progress: Matching rules
	onProgress?.({
		stage: 'Matching Rules',
		current: 3,
		total: 4,
		message: `Scanning ${allRules.length} rules...`
	});

	// Log sample rule and search criteria for debugging
	if (ENABLE_DEBUG) {
		console.log('[searchRules] === DEBUG INFO ===');
		console.log('[searchRules] Device Group:', deviceGroup);
		console.log('[searchRules] Total rules fetched:', allRules.length);
		console.log('[searchRules] Search criteria:', JSON.stringify(criteria, null, 2));
		if (allRules.length > 0) {
			console.log('[searchRules] Sample normalized rule:', JSON.stringify(allRules[0], null, 2));
		}
	}

	// Filter rules
	const matchingRules: MatchingRule[] = [];
	let skipCount = 0;
	const skipReasons: Record<string, number> = {}; // Track skip reasons for summary

	for (const rule of allRules) {
		const ruleName = rule['@name'] || 'unnamed';
		const matchResult = matchesCriteriaDetailed(rule, criteria);

		if (!matchResult.matches) {
			skipCount++;
			// Track skip reasons for summary
			const reasonKey = matchResult.reason?.split('(')[0]?.trim() || 'Unknown reason';
			skipReasons[reasonKey] = (skipReasons[reasonKey] || 0) + 1;

			if (ENABLE_DEBUG && skipCount <= 20 && matchResult.reason) {
				matchDetails.push(`SKIP: ${ruleName} - ${matchResult.reason}`);
			}
			continue;
		}

		if (ENABLE_DEBUG && matchingRules.length < 10) {
			matchDetails.push(`MATCH: ${ruleName}`);
		}

		// Get hit count data (case-insensitive lookup)
		const hitData = hitCountMap.get(ruleName.toLowerCase());

		// Transform to MatchingRule
		matchingRules.push(transformRule(rule, hitData));
	}

	// Log summary of skip reasons
	if (ENABLE_DEBUG && skipCount > 0) {
		console.log('[searchRules] Skip reason summary:', skipReasons);
	}

	// Report progress: Complete
	onProgress?.({
		stage: 'Complete',
		current: 4,
		total: 4,
		message: `Found ${matchingRules.length} matching rules`
	});

	const duration = Date.now() - startTime;

	// Always include debug info when there are no results to help diagnose issues
	const includeDebug = ENABLE_DEBUG || matchingRules.length === 0;

	const result: SearchResult = {
		rules: matchingRules,
		stats: {
			totalRulesScanned: allRules.length,
			preRulesScanned: preRules.length,
			postRulesScanned: postRules.length,
			matchingRules: matchingRules.length,
			searchDuration: duration
		},
		errors,
		warnings,
		debug: includeDebug ? {
			criteriaUsed: criteria,
			matchDetails: matchDetails.length > 0 ? matchDetails : undefined,
			sampleRule: allRules.length > 0 ? allRules[0] : undefined
		} : undefined
	};

	// Log final results
	if (ENABLE_DEBUG) {
		console.log('[searchRules] === RESULTS ===');
		console.log('[searchRules] Matching rules:', matchingRules.length);
		console.log('[searchRules] Skipped rules:', skipCount);
		if (matchingRules.length === 0 && allRules.length > 0) {
			console.log('[searchRules] No matches found. First few skip details:', matchDetails.slice(0, 5));
		}
	}

	return result;
}

// ─────────────────────────────────────────────────────────────────────────────────
// Utility: Format address object for display
// ─────────────────────────────────────────────────────────────────────────────────

export function formatAddressValue(addr: AddressObject): string {
	if (addr['ip-netmask']) return addr['ip-netmask'];
	if (addr['ip-range']) return addr['ip-range'];
	if (addr['ip-wildcard']) return addr['ip-wildcard'];
	if (addr['fqdn']) return addr['fqdn'];
	return '';
}

export function formatServiceValue(svc: ServiceObject): string {
	if (svc.protocol?.tcp) {
		return `tcp/${svc.protocol.tcp.port}`;
	}
	if (svc.protocol?.udp) {
		return `udp/${svc.protocol.udp.port}`;
	}
	return '';
}