/**
 * Validate IP address (IPv4)
 */
export function isValidIPv4(ip: string): boolean {
	const pattern = /^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$/;
	return pattern.test(ip);
}

/**
 * Validate IP address (IPv6)
 */
export function isValidIPv6(ip: string): boolean {
	const pattern = /^(?:(?:[0-9a-fA-F]{1,4}:){7}[0-9a-fA-F]{1,4}|(?:[0-9a-fA-F]{1,4}:){1,7}:|(?:[0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|(?:[0-9a-fA-F]{1,4}:){1,5}(?::[0-9a-fA-F]{1,4}){1,2}|(?:[0-9a-fA-F]{1,4}:){1,4}(?::[0-9a-fA-F]{1,4}){1,3}|(?:[0-9a-fA-F]{1,4}:){1,3}(?::[0-9a-fA-F]{1,4}){1,4}|(?:[0-9a-fA-F]{1,4}:){1,2}(?::[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:(?:(?::[0-9a-fA-F]{1,4}){1,6})|:(?:(?::[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(?::[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]+|::(?:ffff(?::0{1,4})?:)?(?:(?:25[0-5]|(?:2[0-4]|1?[0-9])?[0-9])\.){3}(?:25[0-5]|(?:2[0-4]|1?[0-9])?[0-9])|(?:[0-9a-fA-F]{1,4}:){1,4}:(?:(?:25[0-5]|(?:2[0-4]|1?[0-9])?[0-9])\.){3}(?:25[0-5]|(?:2[0-4]|1?[0-9])?[0-9]))$/;
	return pattern.test(ip);
}

/**
 * Validate IP address (either IPv4 or IPv6)
 */
export function isValidIP(ip: string): boolean {
	return isValidIPv4(ip) || isValidIPv6(ip);
}

/**
 * Validate hostname
 */
export function isValidHostname(hostname: string): boolean {
	if (hostname.length > 253) return false;
	const pattern = /^(?!-)[A-Za-z0-9-]{1,63}(?<!-)(?:\.(?!-)[A-Za-z0-9-]{1,63}(?<!-))*$/;
	return pattern.test(hostname);
}

/**
 * Validate hostname or IP address
 */
export function isValidHostnameOrIP(value: string): boolean {
	return isValidIP(value) || isValidHostname(value);
}

/**
 * Validate port number
 */
export function isValidPort(port: number): boolean {
	return Number.isInteger(port) && port >= 1 && port <= 65535;
}

/**
 * Validate username (alphanumeric with some special chars)
 */
export function isValidUsername(username: string): boolean {
	if (username.length < 1 || username.length > 64) return false;
	const pattern = /^[a-zA-Z0-9_.-]+$/;
	return pattern.test(username);
}

/**
 * Validate connection parameters
 */
export interface ConnectionParams {
	hostname: string;
	port: number;
	username: string;
	password: string;
}

export interface ValidationResult {
	valid: boolean;
	errors: string[];
}

export function validateConnection(params: ConnectionParams): ValidationResult {
	const errors: string[] = [];

	if (!params.hostname || !params.hostname.trim()) {
		errors.push('Hostname is required');
	} else if (!isValidHostnameOrIP(params.hostname.trim())) {
		errors.push('Invalid hostname or IP address');
	}

	if (!isValidPort(params.port)) {
		errors.push('Port must be between 1 and 65535');
	}

	if (!params.username || !params.username.trim()) {
		errors.push('Username is required');
	} else if (!isValidUsername(params.username.trim())) {
		errors.push('Invalid username format');
	}

	if (!params.password) {
		errors.push('Password is required');
	}

	return {
		valid: errors.length === 0,
		errors
	};
}

/**
 * Sanitize string for display (prevent XSS)
 */
export function sanitizeString(input: string): string {
	return input
		.replace(/&/g, '&amp;')
		.replace(/</g, '&lt;')
		.replace(/>/g, '&gt;')
		.replace(/"/g, '&quot;')
		.replace(/'/g, '&#x27;');
}

/**
 * Check if value is empty (null, undefined, empty string, empty array)
 */
export function isEmpty(value: unknown): boolean {
	if (value === null || value === undefined) return true;
	if (typeof value === 'string') return value.trim().length === 0;
	if (Array.isArray(value)) return value.length === 0;
	if (typeof value === 'object') return Object.keys(value).length === 0;
	return false;
}

/**
 * Ensure value is within range
 */
export function clamp(value: number, min: number, max: number): number {
	return Math.min(Math.max(value, min), max);
}

/**
 * Generate a unique ID
 */
export function generateId(): string {
	return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 11)}`;
}

// =============================================================================
// Command Validation
// =============================================================================

/**
 * Maximum allowed command length
 */
export const MAX_COMMAND_LENGTH = 4096;

/**
 * Validate command string for safety
 */
export function validateCommand(command: string): ValidationResult {
	const errors: string[] = [];

	if (!command || !command.trim()) {
		errors.push('Command is required');
	} else {
		if (command.length > MAX_COMMAND_LENGTH) {
			errors.push(`Command too long (max ${MAX_COMMAND_LENGTH} characters)`);
		}
		if (command.includes('\x00')) {
			errors.push('Command cannot contain null bytes');
		}
	}

	return { valid: errors.length === 0, errors };
}

// =============================================================================
// JSON Validation
// =============================================================================

/**
 * Safely parse JSON with error handling
 */
export function safeJsonParse<T = unknown>(
	str: string
): { success: true; data: T } | { success: false; error: string } {
	try {
		const data = JSON.parse(str) as T;
		return { success: true, data };
	} catch (e) {
		return {
			success: false,
			error: e instanceof Error ? e.message : 'Invalid JSON',
		};
	}
}

/**
 * Check if string is valid JSON
 */
export function isValidJson(str: string): boolean {
	try {
		JSON.parse(str);
		return true;
	} catch {
		return false;
	}
}

// =============================================================================
// Path Validation
// =============================================================================

/**
 * Validate file path for security (no path traversal)
 */
export function validatePath(path: string): ValidationResult {
	const errors: string[] = [];

	if (!path || !path.trim()) {
		errors.push('Path is required');
	} else {
		if (path.includes('..')) {
			errors.push('Path traversal not allowed');
		}
		if (path.includes('\x00')) {
			errors.push('Path cannot contain null bytes');
		}
		if (path.length > 4096) {
			errors.push('Path too long');
		}
	}

	return { valid: errors.length === 0, errors };
}

// =============================================================================
// API Key Validation
// =============================================================================

/**
 * Validate API key format
 */
export function validateApiKey(apiKey: string): ValidationResult {
	const errors: string[] = [];

	if (!apiKey || !apiKey.trim()) {
		errors.push('API key is required');
	} else {
		if (apiKey.length < 10) {
			errors.push('API key too short');
		}
		if (apiKey.length > 512) {
			errors.push('API key too long');
		}
	}

	return { valid: errors.length === 0, errors };
}

// =============================================================================
// Panorama Connection Validation
// =============================================================================

export interface PanoramaConnectionParams {
	host: string;
	apiKey: string;
	port?: number;
}

export function validatePanoramaConnection(
	params: PanoramaConnectionParams
): ValidationResult {
	const errors: string[] = [];

	if (!params.host || !params.host.trim()) {
		errors.push('Host is required');
	} else if (!isValidHostnameOrIP(params.host.trim())) {
		errors.push('Invalid host format');
	}

	const apiKeyResult = validateApiKey(params.apiKey);
	if (!apiKeyResult.valid) {
		errors.push(...apiKeyResult.errors);
	}

	if (params.port !== undefined && !isValidPort(params.port)) {
		errors.push('Invalid port number');
	}

	return { valid: errors.length === 0, errors };
}

// =============================================================================
// Data Size Limits
// =============================================================================

/**
 * Maximum records for export operations
 */
export const MAX_EXPORT_RECORDS = 100000;

/**
 * Maximum file size for uploads (50MB)
 */
export const MAX_UPLOAD_SIZE_BYTES = 50 * 1024 * 1024;

/**
 * Validate export data size
 */
export function validateExportSize(recordCount: number): ValidationResult {
	const errors: string[] = [];

	if (recordCount > MAX_EXPORT_RECORDS) {
		errors.push(
			`Export limited to ${MAX_EXPORT_RECORDS} records (${recordCount} requested)`
		);
	}

	return { valid: errors.length === 0, errors };
}

// =============================================================================
// Rate Limiting Helpers
// =============================================================================

/**
 * Simple in-memory rate limiter for client-side protection
 */
export class RateLimiter {
	private timestamps: number[] = [];

	constructor(
		private maxRequests: number,
		private windowMs: number
	) {}

	/**
	 * Check if request is allowed
	 */
	isAllowed(): boolean {
		const now = Date.now();
		const windowStart = now - this.windowMs;

		// Remove old timestamps
		this.timestamps = this.timestamps.filter((t) => t > windowStart);

		if (this.timestamps.length >= this.maxRequests) {
			return false;
		}

		this.timestamps.push(now);
		return true;
	}

	/**
	 * Get time until next allowed request (ms)
	 */
	getTimeUntilAllowed(): number {
		if (this.timestamps.length < this.maxRequests) {
			return 0;
		}

		const oldestTimestamp = this.timestamps[0];
		if (!oldestTimestamp) return 0;

		return Math.max(0, oldestTimestamp + this.windowMs - Date.now());
	}

	/**
	 * Reset the limiter
	 */
	reset(): void {
		this.timestamps = [];
	}
}
