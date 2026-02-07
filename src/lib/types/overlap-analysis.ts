// ═══════════════════════════════════════════════════════════════════════════════
// OVERLAP ANALYSIS - TYPE DEFINITIONS
// Enterprise-grade types for Palo Alto Panorama policy analysis
// ═══════════════════════════════════════════════════════════════════════════════

// ─────────────────────────────────────────────────────────────────────────────────
// Zone Definitions (Static - Healthcare Network Architecture)
// ─────────────────────────────────────────────────────────────────────────────────

export interface ZoneCategory {
	id: string;
	name: string;
	icon: string;
	gradient: string;
	zones: string[];
}

export const ZONE_CATEGORIES: ZoneCategory[] = [
	{
		id: 'backend',
		name: 'Backend (BE)',
		icon: '🖥️',
		gradient: 'from-cyan-500 to-blue-600',
		zones: ['BE-BACKUP', 'BE-BUSINESS', 'BE-CLINICAL', 'BE-EPIC', 'BE-STORAGE', 'BE-TEST', 'BE-TEIR0']
	},
	{
		id: 'enterprise',
		name: 'Enterprise (EP)',
		icon: '🏢',
		gradient: 'from-violet-500 to-purple-600',
		zones: ['ENTERPRISE-ZONE', 'EP-GENOMICS', 'EP-IM', 'EP-VENDOR']
	},
	{
		id: 'frontend',
		name: 'Frontend (FE)',
		icon: '🌐',
		gradient: 'from-blue-500 to-indigo-600',
		zones: ['FE-BUSINESS', 'FE-CITRIX', 'FE-CLINICAL', 'FE-EPIC', 'FE-INFOBLOX', 'FE-ISE', 'FE-LDAPS', 'FE-LOAD-BALANCER', 'FE-TEST']
	},
	{
		id: 'gateway-network',
		name: 'Gateway Network (GN)',
		icon: '🔀',
		gradient: 'from-emerald-500 to-teal-600',
		zones: ['GN-BE-TEST', 'GN-FE-TEST', 'GN-FE-WEB1', 'GN-HPC', 'GN-MD-APP1', 'GN-MD-TEST']
	},
	{
		id: 'gateway-mgmt',
		name: 'Gateway Mgmt (GM)',
		icon: '⚙️',
		gradient: 'from-amber-500 to-orange-600',
		zones: ['GM-MGMT-SVR-STORAGE', 'GM-MGMT-TEST']
	},
	{
		id: 'iot',
		name: 'IoT',
		icon: '📡',
		gradient: 'from-rose-500 to-pink-600',
		zones: ['IOT-BUSINESS', 'IOT-CLINICAL', 'IOT-SECURITY', 'IOT-TEST']
	},
	{
		id: 'it-mgmt',
		name: 'IT Management',
		icon: '🔧',
		gradient: 'from-orange-500 to-red-600',
		zones: ['IT-HYPERVISOR', 'IT-MGMT-IT-TOOLS', 'IT-MGMT-SVR-STORAGE', 'IT-MGMT-TEST']
	},
	{
		id: 'medical-device',
		name: 'Medical Device (MD)',
		icon: '🏥',
		gradient: 'from-pink-500 to-rose-600',
		zones: ['MD-BUSINESS', 'MD-CITRIX', 'MD-CITRIX-VDI', 'MD-CLINICAL', 'MD-EPIC', 'MD-TEST']
	},
	{
		id: 'special-vpn',
		name: 'Special / VPN',
		icon: '🔐',
		gradient: 'from-slate-500 to-gray-600',
		zones: [
			'multicast',
			'AWS-GENOMICS-MGMT-VPN-ZPNE',
			'AZURE-VPN-ZPNE',
			'B2BLAN-mgmt',
			'byod_svcs',
			'byod_svcs2',
			'CAPSLINK-VPN-ZONE',
			'CHANGEHEALTHCARE-VPN-ZONE',
			'CHCC-VPN-ZONE',
			'CHS_VPN_ZONE',
			'CMS_NET',
			'CRADLEPOINT-VPN-ZONE',
			'DANIEL-HOME-VPN-ZONE',
			'dmz',
			'dmz10',
			'dmz15',
			'dmz20',
			'dmz25',
			'EASY-VISTA-VPN-ZONE',
			'EPIC-VPN-ZONE',
			'EXPERIAN-EDI-PREMIUM-VPN-ZPNE',
			'EXPERIAN-VPN-ZONE',
			'FSI-VPN-ZONE',
			'GE-HEALTHCARE-VPN-ZONE',
			'GLOOKO-REDOX-VPN-ZONE',
			'GP-VPN-TEST-ZONE',
			'GP-VPN-ZONE',
			'ILLUMINA-NEW-VPN-ZONE',
			'ILLUMINA-VPN-ZONE',
			'inside',
			'LABCORB-VPN-ZONE2',
			'MACRO-HELIX-VPN-ZONE',
			'MCNHEALTHCARE-VPN-ZONE-2',
			'MDSTAFF_VPN_ZONE',
			'NDS-NOX-MONITORING-VPN-ZONE',
			'outside',
			'PALOMAR-HEALTH-VPN-ZONE',
			'PCIPAL-PRODUCTION-VPN-ZONE',
			'PCIPAL-STAGING-VPN-ZONE',
			'PIONEER-MEDICAL-VPN-ZONE',
			'PROTON-CLINIC-VPN-ZONE',
			'public_mgmt',
			'public_out',
			'public_svcs',
			'QUEST-DIAGNOSTICS-HUB-VPN-ZONE',
			'QUEST-DIAGNOSTICS-VPN-ZONE',
			'RANCHO-SPRINGS-VPN-ZONE',
			'RCH-AZURE-VPN-ZONE',
			'RCHOC-VPN-ZONE',
			'S2S-TEST',
			'SCRIPPS-HEALTH-VPN-ZONE',
			'SD-HEALTH-CONNECT-SAFR-VPN-ZONE',
			'SDHC-GOOGLECLOUD-VPN-ZONE',
			'SHARP-VPN-ZONE',
			'SIEMENS-HEALTHCARE-ZONE',
			'SIEMENS-NETWORK',
			'UCSD-CAMPUS',
			'UCSD-VPN-ZONE'
		]
	}
];

// Flatten all zones for lookup
export const ALL_ZONES: string[] = ZONE_CATEGORIES.flatMap(cat => cat.zones);

// ─────────────────────────────────────────────────────────────────────────────────
// Policy Objects (Pulled from Panorama API)
// ─────────────────────────────────────────────────────────────────────────────────

export interface AddressObject {
	'@name': string;
	'@location': string;
	'@device-group'?: string;
	'ip-netmask'?: string;
	'ip-range'?: string;
	'ip-wildcard'?: string;
	'fqdn'?: string;
	'description'?: string;
	'tag'?: { member: string[] };
}

export interface AddressGroup {
	'@name': string;
	'@location': string;
	'@device-group'?: string;
	'static'?: { member: string[] };
	'dynamic'?: { filter: string };
	'description'?: string;
	'tag'?: { member: string[] };
}

export interface ServiceObject {
	'@name': string;
	'@location': string;
	'@device-group'?: string;
	'protocol': {
		tcp?: { port: string; 'source-port'?: string };
		udp?: { port: string; 'source-port'?: string };
	};
	'description'?: string;
	'tag'?: { member: string[] };
}

export interface ServiceGroup {
	'@name': string;
	'@location': string;
	'@device-group'?: string;
	'members': { member: string[] };
	'tag'?: { member: string[] };
}

export interface ApplicationObject {
	'@name': string;
	'category'?: string;
	'subcategory'?: string;
	'technology'?: string;
	'risk'?: number;
	'description'?: string;
}

export interface ApplicationGroup {
	'@name': string;
	'@location': string;
	'@device-group'?: string;
	'members': { member: string[] };
}

export interface ApplicationFilter {
	'@name': string;
	'@location': string;
	'@device-group'?: string;
	'category'?: { member: string[] };
	'subcategory'?: { member: string[] };
	'technology'?: { member: string[] };
	'risk'?: { member: string[] };
}

// ─────────────────────────────────────────────────────────────────────────────────
// Security Rules
// ─────────────────────────────────────────────────────────────────────────────────

export interface SecurityRule {
	'@name': string;
	'@uuid': string;
	'@location': string;
	'@device-group'?: string;
	'disabled'?: string;
	'description'?: string;
	'tag'?: { member: string[] };
	'from': { member: string[] };
	'to': { member: string[] };
	'source': { member: string[] };
	'source-user'?: { member: string[] };
	'destination': { member: string[] };
	'application': { member: string[] };
	'service': { member: string[] };
	'action': 'allow' | 'deny' | 'drop' | 'reset-client' | 'reset-server' | 'reset-both';
	'rule-type'?: 'universal' | 'intrazone' | 'interzone';
	'negate-source'?: string;
	'negate-destination'?: string;
	'log-start'?: string;
	'log-end'?: string;
	'log-setting'?: string;
	'profile-setting'?: {
		group?: { member: string[] };
		profiles?: {
			'url-filtering'?: { member: string[] };
			'file-blocking'?: { member: string[] };
			'virus'?: { member: string[] };
			'spyware'?: { member: string[] };
			'vulnerability'?: { member: string[] };
			'wildfire-analysis'?: { member: string[] };
		};
	};
	'category'?: { member: string[] };
	'hip-profiles'?: { member: string[] };
}

export interface RuleHitCount {
	'@name': string;
	'hit-count': number;
	'last-hit-timestamp'?: number;
	'last-reset-timestamp'?: number;
	'first-hit-timestamp'?: number;
	'rule-creation-timestamp'?: number;
	'rule-modification-timestamp'?: number;
}

// ─────────────────────────────────────────────────────────────────────────────────
// Search Criteria
// ─────────────────────────────────────────────────────────────────────────────────

export interface SearchCriteria {
	sourceZones: string[];
	sourceAddresses: string[];
	sourceUsers: string[];
	destinationZones: string[];
	destinationAddresses: string[];
	applications: string[];
	services: string[];
	urlCategories: string[];
	action: 'any' | 'allow' | 'deny' | 'drop';
}

export const DEFAULT_CRITERIA: SearchCriteria = {
	sourceZones: [],
	sourceAddresses: [],
	sourceUsers: [],
	destinationZones: [],
	destinationAddresses: [],
	applications: [],
	services: [],
	urlCategories: [],
	action: 'any'
};

// ─────────────────────────────────────────────────────────────────────────────────
// Matching Rule Result (Enriched for display)
// ─────────────────────────────────────────────────────────────────────────────────

export interface MatchingRule {
	uuid: string;
	name: string;
	disabled: boolean;
	description?: string;
	tags: string[];
	sourceZones: string[];
	sourceAddresses: string[];
	sourceUsers: string[];
	negateSource: boolean;
	destinationZones: string[];
	destinationAddresses: string[];
	negateDestination: boolean;
	applications: string[];
	services: string[];
	urlCategories: string[];
	action: string;
	ruleType: string;
	location: string;
	deviceGroup?: string;
	hitCount?: number;
	lastHit?: Date;
	firstHit?: Date;
}

// ─────────────────────────────────────────────────────────────────────────────────
// User-ID Entry Types
// ─────────────────────────────────────────────────────────────────────────────────

export interface UserIdEntry {
	name: string;
	type: 'user' | 'group' | 'department' | 'predefined';
	domain?: string;
	source?: string; // "ip-mapping", "group-mapping", "group-list", "agent-state"
	description?: string;
}

// ─────────────────────────────────────────────────────────────────────────────────
// API Response Types
// ─────────────────────────────────────────────────────────────────────────────────

export interface DeviceGroup {
	name: string;
	devices?: string[];
	parent?: string;
}

export interface PanoramaConnection {
	connected: boolean;
	hostname?: string;
	version?: string;
	serial?: string;
	model?: string;
}

// ─────────────────────────────────────────────────────────────────────────────────
// UI State Types
// ─────────────────────────────────────────────────────────────────────────────────

export type FieldName = 
	| 'sourceZones' 
	| 'sourceAddresses' 
	| 'sourceUsers' 
	| 'destinationZones' 
	| 'destinationAddresses' 
	| 'applications' 
	| 'services';

export interface DropdownItem {
	value: string;
	label: string;
	sublabel?: string;
	category?: string;
	type?: string;
}

export interface LoadingState {
	addresses: boolean;
	addressGroups: boolean;
	services: boolean;
	serviceGroups: boolean;
	applications: boolean;
	applicationGroups: boolean;
	rules: boolean;
	hitCounts: boolean;
}

// ─────────────────────────────────────────────────────────────────────────────────
// Validation Utilities
// ─────────────────────────────────────────────────────────────────────────────────

export function isValidIPv4(ip: string): boolean {
	const parts = ip.split('.');
	if (parts.length !== 4) return false;
	return parts.every(part => {
		const num = parseInt(part, 10);
		return !isNaN(num) && num >= 0 && num <= 255 && part === num.toString();
	});
}

export function isValidCIDR(cidr: string): boolean {
	const [ip, prefix] = cidr.split('/');
	if (!ip || !prefix) return false;
	const prefixNum = parseInt(prefix, 10);
	return isValidIPv4(ip) && !isNaN(prefixNum) && prefixNum >= 0 && prefixNum <= 32;
}

export function isValidIPRange(range: string): boolean {
	const [start, end] = range.split('-');
	return Boolean(start && end && isValidIPv4(start.trim()) && isValidIPv4(end.trim()));
}

export function isValidNetworkInput(value: string): boolean {
	const trimmed = value.trim();
	return isValidIPv4(trimmed) || isValidCIDR(trimmed) || isValidIPRange(trimmed);
}
