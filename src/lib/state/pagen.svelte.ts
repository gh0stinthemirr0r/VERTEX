/**
 * PA-GEN State Management
 *
 * Manages Palo Alto API connections for Panorama and Firewall devices.
 * Full Connection Manager with groups, tags, health monitoring, import/export.
 */

import { invoke } from '@tauri-apps/api/core';

// Types
export type DeviceType = 'panorama' | 'firewall';
export type SslMode = 'strict' | 'tofu' | 'insecure';
export type HealthStatus = 'unknown' | 'healthy' | 'degraded' | 'unhealthy' | 'unreachable';

export interface PaGenInput {
    device_type: DeviceType;
    hostname: string;
    port: number;
    use_https: boolean;
    verify_ssl: boolean;
    ssl_mode: SslMode;
    known_fingerprint?: string | null;
    username: string;
    password: string;
    connection_name: string;
    save_connection: boolean;
    set_as_default: boolean;
    timeout_ms: number;
}

export interface ValidationError {
    field: string;
    message: string;
}

export interface ValidationResult {
    valid: boolean;
    errors: ValidationError[];
}

export interface PaGenError {
    code: string;
    message: string;
    details: string | null;
    http_status: number | null;
    troubleshooting: string[];
}

export interface PaGenResult {
    success: boolean;
    api_key: string | null;
    api_key_masked: string | null;
    key_role: string | null;
    device_type: DeviceType;
    device_hostname: string | null;
    device_ip: string | null;
    device_model: string | null;
    device_serial: string | null;
    device_version: string | null;
    connection_url: string;
    verified_ssl: boolean;
    saved: boolean;
    connection_id: string | null;
    set_as_default: boolean;
    generated_at: string;
    generated_by: string;
    error: PaGenError | null;
}

export interface ConnectivityResult {
    success: boolean;
    device_type: DeviceType;
    dns_resolved: boolean;
    dns_ip: string | null;
    tcp_connected: boolean;
    tcp_latency_ms: number | null;
    ssl_valid: boolean;
    ssl_issuer: string | null;
    ssl_expires: string | null;
    ssl_hostname_match: boolean;
    ssl_fingerprint: string | null;
    tofu_new_fingerprint: boolean;
    tofu_fingerprint_matched: boolean | null;
    api_responsive: boolean;
    device_version: string | null;
    error: PaGenError | null;
}

export interface ConnectionGroup {
    id: string;
    name: string;
    description: string | null;
    color: string | null;
    created_at: string;
}

export interface ConnectionSummary {
    id: string;
    name: string;
    device_type: DeviceType;
    hostname: string;
    port: number;
    use_https: boolean;
    ssl_mode: SslMode;
    device_model: string | null;
    device_version: string | null;
    key_role: string | null;
    is_default: boolean;
    is_valid: boolean;
    group_id: string | null;
    tags: string[];
    health_status: HealthStatus;
    last_latency_ms: number | null;
    last_validated: string | null;
    created_at: string;
}

export interface SavedConnection extends ConnectionSummary {
    verify_ssl: boolean;
    cert_fingerprint: string | null;
    api_key: string;
    device_serial: string | null;
    updated_at: string;
}

export interface ConnectionSettingsUpdate {
    name?: string;
    hostname?: string;
    port?: number;
    use_https?: boolean;
    ssl_mode?: SslMode;
    device_type?: DeviceType;
    group_id?: string | null;
    tags?: string[];
}

export interface ConnectionHealthResult {
    id: string;
    name: string;
    health_status: HealthStatus;
    latency_ms: number | null;
    error: string | null;
    checked_at: string;
}

export interface ConnectionExport {
    version: string;
    exported_at: string;
    connections: SavedConnection[];
    groups: ConnectionGroup[];
}

// Connection role types for primary/secondary designations
export type ConnectionRole = 'primary_panorama' | 'secondary_panorama' | 'primary_firewall' | 'secondary_firewall';

export interface ConnectionRoles {
    primary_panorama: string | null;
    secondary_panorama: string | null;
    primary_firewall: string | null;
    secondary_firewall: string | null;
    // Log Analysis Fleet - unlimited connections (Panorama or Firewall)
    firewall_fleet: string[];
    // Focused device for log analysis - only one at a time
    focused_device: string | null;
}

// No longer enforcing a limit on fleet size
export const MAX_FIREWALL_FLEET_SIZE = Infinity;

const ROLES_STORAGE_KEY = 'vortex_connection_roles';

// State
let isLoading = $state(false);
let error = $state<string | null>(null);
let connections = $state<ConnectionSummary[]>([]);
let groups = $state<ConnectionGroup[]>([]);
let allTags = $state<string[]>([]);
let defaultConnection = $state<SavedConnection | null>(null);
let lastResult = $state<PaGenResult | null>(null);
let searchQuery = $state('');
let filterDeviceType = $state<DeviceType | null>(null);
let filterGroupId = $state<string | null>(null);
let filterTags = $state<string[]>([]);
let filterHealthStatus = $state<HealthStatus | null>(null);
let isHealthChecking = $state(false);

// Connection roles state
let connectionRoles = $state<ConnectionRoles>({
    primary_panorama: null,
    secondary_panorama: null,
    primary_firewall: null,
    secondary_firewall: null,
    firewall_fleet: [],
    focused_device: null
});

/**
 * Load connection roles from localStorage
 */
function loadConnectionRoles(): void {
    if (typeof window === 'undefined') return;
    try {
        const stored = localStorage.getItem(ROLES_STORAGE_KEY);
        if (stored) {
            const parsed = JSON.parse(stored);
            // Merge with defaults to handle new fields
            connectionRoles = {
                primary_panorama: parsed.primary_panorama ?? null,
                secondary_panorama: parsed.secondary_panorama ?? null,
                primary_firewall: parsed.primary_firewall ?? null,
                secondary_firewall: parsed.secondary_firewall ?? null,
                firewall_fleet: parsed.firewall_fleet ?? [],
                focused_device: parsed.focused_device ?? null
            };
        }
    } catch (e) {
        console.warn('Failed to load connection roles:', e);
    }
}

/**
 * Save connection roles to localStorage
 */
function saveConnectionRoles(): void {
    if (typeof window === 'undefined') return;
    try {
        localStorage.setItem(ROLES_STORAGE_KEY, JSON.stringify(connectionRoles));
    } catch (e) {
        console.warn('Failed to save connection roles:', e);
    }
}

/**
 * Set a connection role
 * When setting primary_panorama, also sets it as the default connection
 */
async function setConnectionRole(role: ConnectionRole, connectionId: string | null): Promise<void> {
    connectionRoles[role] = connectionId;
    saveConnectionRoles();

    // When setting primary_panorama, also set it as the default connection
    if (role === 'primary_panorama' && connectionId) {
        await setDefault(connectionId);
    } else if (role === 'primary_panorama' && !connectionId) {
        // When clearing primary_panorama, clear the default
        await clearDefault();
    }
}

/**
 * Get connection by role
 */
function getConnectionByRole(role: ConnectionRole): ConnectionSummary | null {
    const id = connectionRoles[role];
    if (!id) return null;
    return connections.find(c => c.id === id) || null;
}

/**
 * Get the role of a connection
 */
function getConnectionRole(connectionId: string): ConnectionRole | null {
    if (connectionRoles.primary_panorama === connectionId) return 'primary_panorama';
    if (connectionRoles.secondary_panorama === connectionId) return 'secondary_panorama';
    if (connectionRoles.primary_firewall === connectionId) return 'primary_firewall';
    if (connectionRoles.secondary_firewall === connectionId) return 'secondary_firewall';
    return null;
}

/**
 * Clear a connection role
 */
function clearConnectionRole(role: ConnectionRole): void {
    connectionRoles[role] = null;
    saveConnectionRoles();
}

/**
 * Add a firewall to the fleet (unlimited capacity)
 */
function addFirewallToFleet(connectionId: string): boolean {
    if (connectionRoles.firewall_fleet.includes(connectionId)) {
        console.warn('Firewall already in fleet');
        return false;
    }
    connectionRoles.firewall_fleet = [...connectionRoles.firewall_fleet, connectionId];
    saveConnectionRoles();
    return true;
}

/**
 * Remove a firewall from the fleet
 */
function removeFirewallFromFleet(connectionId: string): boolean {
    const index = connectionRoles.firewall_fleet.indexOf(connectionId);
    if (index === -1) {
        return false;
    }
    connectionRoles.firewall_fleet = connectionRoles.firewall_fleet.filter(id => id !== connectionId);
    saveConnectionRoles();
    return true;
}

/**
 * Check if a firewall is in the fleet
 */
function isFirewallInFleet(connectionId: string): boolean {
    return connectionRoles.firewall_fleet.includes(connectionId);
}

/**
 * Get all firewalls in the fleet with their connection details
 */
function getFirewallFleet(): ConnectionSummary[] {
    return connectionRoles.firewall_fleet
        .map(id => connections.find(c => c.id === id))
        .filter((c): c is ConnectionSummary => c !== undefined);
}

/**
 * Reorder firewall in fleet
 */
function reorderFirewallFleet(fromIndex: number, toIndex: number): void {
    const fleet = [...connectionRoles.firewall_fleet];
    const [removed] = fleet.splice(fromIndex, 1);
    if (removed === undefined) return;
    fleet.splice(toIndex, 0, removed);
    connectionRoles.firewall_fleet = fleet;
    saveConnectionRoles();
}

/**
 * Set the focused device for log analysis (only one at a time)
 */
function setFocusedDevice(connectionId: string | null): void {
    connectionRoles.focused_device = connectionId;
    saveConnectionRoles();
}

/**
 * Get the focused device connection details
 */
function getFocusedDevice(): ConnectionSummary | null {
    const id = connectionRoles.focused_device;
    if (!id) return null;
    return connections.find(c => c.id === id) || null;
}

/**
 * Check if a device is the focused device
 */
function isFocusedDevice(connectionId: string): boolean {
    return connectionRoles.focused_device === connectionId;
}

/**
 * Validate input parameters
 */
async function validateInput(input: PaGenInput): Promise<ValidationResult> {
    return await invoke<ValidationResult>('pagen_validate_input', { input });
}

/**
 * Test connectivity to a device
 */
async function testConnectivity(
    deviceType: DeviceType,
    hostname: string,
    port: number,
    useHttps: boolean,
    verifySsl: boolean,
    timeoutMs?: number
): Promise<ConnectivityResult> {
    return await invoke<ConnectivityResult>('pagen_test_connectivity', {
        request: {
            device_type: deviceType,
            hostname,
            port,
            use_https: useHttps,
            verify_ssl: verifySsl,
            timeout_ms: timeoutMs ?? 10000,
        },
    });
}

/**
 * Generate API key from credentials
 */
async function generateKey(input: PaGenInput): Promise<PaGenResult> {
    isLoading = true;
    error = null;

    try {
        const result = await invoke<PaGenResult>('pagen_generate_key', { input });
        lastResult = result;

        if (result.success && result.saved) {
            await fetchConnections();
            if (result.set_as_default) {
                await fetchDefaultConnection();
            }
        }

        return result;
    } catch (e) {
        error = e instanceof Error ? e.message : String(e);
        throw e;
    } finally {
        isLoading = false;
    }
}

/**
 * Fetch all saved connections
 */
async function fetchConnections(): Promise<ConnectionSummary[]> {
    try {
        const result = await invoke<ConnectionSummary[]>('pagen_list_connections');
        connections = result;
        return result;
    } catch (e) {
        console.error('Failed to fetch connections:', e);
        return [];
    }
}

/**
 * Search and filter connections
 */
async function searchConnections(): Promise<ConnectionSummary[]> {
    try {
        const result = await invoke<ConnectionSummary[]>('pagen_search_connections', {
            query: searchQuery || null,
            deviceType: filterDeviceType,
            groupId: filterGroupId,
            tags: filterTags.length > 0 ? filterTags : null,
            healthStatus: filterHealthStatus,
        });
        connections = result;
        return result;
    } catch (e) {
        console.error('Failed to search connections:', e);
        return [];
    }
}

/**
 * Get a specific connection with API key
 */
async function getConnection(id: string): Promise<SavedConnection | null> {
    return await invoke<SavedConnection | null>('pagen_get_connection', { id });
}

/**
 * Delete a connection
 */
async function deleteConnection(id: string): Promise<boolean> {
    const result = await invoke<boolean>('pagen_delete_connection', { id });
    if (result) {
        await fetchConnections();
        if (defaultConnection?.id === id) {
            await fetchDefaultConnection();
        }
    }
    return result;
}

/**
 * Set a connection as default
 */
async function setDefault(id: string): Promise<boolean> {
    const result = await invoke<boolean>('pagen_set_default', { id });
    if (result) {
        await fetchConnections();
        await fetchDefaultConnection();
    }
    return result;
}

/**
 * Get the default connection
 */
async function fetchDefaultConnection(): Promise<SavedConnection | null> {
    try {
        const result = await invoke<SavedConnection | null>('pagen_get_default');
        defaultConnection = result;
        return result;
    } catch (e) {
        console.error('Failed to fetch default connection:', e);
        return null;
    }
}

/**
 * Get the default connection's API key
 */
async function getDefaultApiKey(): Promise<string | null> {
    return await invoke<string | null>('pagen_get_default_api_key');
}

/**
 * Validate a saved connection
 */
async function validateConnection(id: string): Promise<boolean> {
    const result = await invoke<boolean>('pagen_validate_connection', { id });
    await fetchConnections();
    return result;
}

/**
 * Update connection settings
 */
async function updateConnectionSettings(id: string, settings: ConnectionSettingsUpdate): Promise<boolean> {
    const result = await invoke<boolean>('pagen_update_connection_settings', { id, settings });
    if (result) {
        await fetchConnections();
    }
    return result;
}

/**
 * Clone a connection
 */
async function cloneConnection(id: string, newName: string): Promise<string> {
    const newId = await invoke<string>('pagen_clone_connection', { id, newName });
    await fetchConnections();
    return newId;
}

/**
 * Regenerate API key for a connection
 */
async function regenerateKey(id: string, username: string, password: string): Promise<boolean> {
    const result = await invoke<boolean>('pagen_regenerate_key', { id, username, password });
    if (result) {
        await fetchConnections();
    }
    return result;
}

/**
 * Export connections to JSON
 */
async function exportConnections(): Promise<string> {
    return await invoke<string>('pagen_export_connections');
}

/**
 * Import connections from JSON
 */
async function importConnections(jsonData: string, merge: boolean = true): Promise<number> {
    const count = await invoke<number>('pagen_import_connections', { jsonData, merge });
    await fetchConnections();
    await fetchGroups();
    return count;
}

/**
 * Run health check on all connections
 */
async function healthCheckAll(): Promise<ConnectionHealthResult[]> {
    isHealthChecking = true;
    try {
        const results = await invoke<ConnectionHealthResult[]>('pagen_health_check_all');
        await fetchConnections();
        return results;
    } finally {
        isHealthChecking = false;
    }
}

/**
 * Clear the default connection
 */
async function clearDefault(): Promise<void> {
    await invoke('pagen_clear_default');
    defaultConnection = null;
    await fetchConnections();
}

// ═══════════════════════════════════════════════════════════════════════════════
// GROUP MANAGEMENT
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Fetch all groups
 */
async function fetchGroups(): Promise<ConnectionGroup[]> {
    try {
        const result = await invoke<ConnectionGroup[]>('pagen_list_groups');
        groups = result;
        return result;
    } catch (e) {
        console.error('Failed to fetch groups:', e);
        return [];
    }
}

/**
 * Create a new group
 */
async function createGroup(name: string, description?: string, color?: string): Promise<ConnectionGroup> {
    const group = await invoke<ConnectionGroup>('pagen_create_group', { name, description, color });
    await fetchGroups();
    return group;
}

/**
 * Update a group
 */
async function updateGroup(id: string, name?: string, description?: string, color?: string): Promise<boolean> {
    const result = await invoke<boolean>('pagen_update_group', { id, name, description, color });
    if (result) {
        await fetchGroups();
    }
    return result;
}

/**
 * Delete a group
 */
async function deleteGroup(id: string): Promise<boolean> {
    const result = await invoke<boolean>('pagen_delete_group', { id });
    if (result) {
        await fetchGroups();
        await fetchConnections();
    }
    return result;
}

/**
 * Move connection to a group
 */
async function moveToGroup(connectionId: string, groupId: string | null): Promise<boolean> {
    const result = await invoke<boolean>('pagen_move_to_group', { connectionId, groupId });
    if (result) {
        await fetchConnections();
    }
    return result;
}

// ═══════════════════════════════════════════════════════════════════════════════
// TAG MANAGEMENT
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Fetch all unique tags
 */
async function fetchAllTags(): Promise<string[]> {
    try {
        const result = await invoke<string[]>('pagen_get_all_tags');
        allTags = result;
        return result;
    } catch (e) {
        console.error('Failed to fetch tags:', e);
        return [];
    }
}

/**
 * Add tags to a connection
 */
async function addTags(id: string, tags: string[]): Promise<boolean> {
    const result = await invoke<boolean>('pagen_add_tags', { id, tags });
    if (result) {
        await fetchConnections();
        await fetchAllTags();
    }
    return result;
}

/**
 * Remove tags from a connection
 */
async function removeTags(id: string, tags: string[]): Promise<boolean> {
    const result = await invoke<boolean>('pagen_remove_tags', { id, tags });
    if (result) {
        await fetchConnections();
        await fetchAllTags();
    }
    return result;
}

/**
 * Default groups configuration
 */
const DEFAULT_GROUPS = [
    { name: 'Panorama', description: 'Panorama management servers', color: '#f97316' },
    { name: 'Datacenter', description: 'Datacenter firewalls', color: '#3b82f6' },
    { name: 'Edge', description: 'Edge/branch firewalls', color: '#10b981' },
    { name: 'Test', description: 'Test lab devices', color: '#ffcc00' },
];

// Guard to prevent concurrent initialization
let isInitializingGroups = false;
let isInitialized = false;
let initializePromise: Promise<void> | null = null;

/**
 * Initialize default groups if they don't exist
 */
async function initializeDefaultGroups(): Promise<number> {
    // Prevent concurrent initialization
    if (isInitializingGroups) {
        return 0;
    }
    isInitializingGroups = true;

    try {
        await fetchGroups();
        let created = 0;

        for (const defaultGroup of DEFAULT_GROUPS) {
            // Case-insensitive check to prevent duplicates like "Test" and "test"
            const exists = groups.some(g => g.name.toLowerCase() === defaultGroup.name.toLowerCase());
            if (!exists) {
                try {
                    await createGroup(defaultGroup.name, defaultGroup.description, defaultGroup.color);
                    created++;
                    // Refresh groups after each creation to prevent duplicates from concurrent calls
                    await fetchGroups();
                } catch (e) {
                    console.warn(`Failed to create group ${defaultGroup.name}:`, e);
                }
            }
        }

        return created;
    } finally {
        isInitializingGroups = false;
    }
}

/**
 * Initialize state on mount
 * Guarded to prevent concurrent initialization and avoid race conditions
 */
async function initialize(): Promise<void> {
    // Return existing promise if initialization is in progress
    if (initializePromise) {
        return initializePromise;
    }

    // Skip if already initialized
    if (isInitialized) {
        return;
    }

    initializePromise = (async () => {
        try {
            loadConnectionRoles();
            await Promise.all([
                fetchConnections(),
                fetchDefaultConnection(),
                fetchGroups(),
                fetchAllTags(),
            ]);

            // Sync primary_panorama with backend default if needed
            const primaryId = connectionRoles.primary_panorama;
            if (primaryId && defaultConnection?.id !== primaryId) {
                // Primary panorama is set but doesn't match backend default, sync it
                await setDefault(primaryId).catch(console.warn);
            }

            // Initialize default groups if needed (run in background)
            initializeDefaultGroups().catch(console.warn);

            isInitialized = true;
        } finally {
            initializePromise = null;
        }
    })();

    return initializePromise;
}

/**
 * Clear all filters
 */
function clearFilters(): void {
    searchQuery = '';
    filterDeviceType = null;
    filterGroupId = null;
    filterTags = [];
    filterHealthStatus = null;
}

/**
 * Get connections filtered by current criteria (client-side)
 */
function getFilteredConnections(): ConnectionSummary[] {
    return connections.filter(conn => {
        // Text search
        if (searchQuery) {
            const q = searchQuery.toLowerCase();
            const matches = conn.name.toLowerCase().includes(q)
                || conn.hostname.toLowerCase().includes(q)
                || (conn.device_model?.toLowerCase().includes(q) ?? false)
                || (conn.key_role?.toLowerCase().includes(q) ?? false);
            if (!matches) return false;
        }

        // Device type filter
        if (filterDeviceType && conn.device_type !== filterDeviceType) {
            return false;
        }

        // Group filter
        if (filterGroupId && conn.group_id !== filterGroupId) {
            return false;
        }

        // Tags filter
        if (filterTags.length > 0) {
            for (const tag of filterTags) {
                if (!conn.tags.includes(tag)) return false;
            }
        }

        // Health status filter
        if (filterHealthStatus && conn.health_status !== filterHealthStatus) {
            return false;
        }

        return true;
    });
}

// Export state and methods
export const pagenState = {
    // Reactive state getters
    get isLoading() { return isLoading; },
    get error() { return error; },
    get connections() { return connections; },
    get groups() { return groups; },
    get allTags() { return allTags; },
    get defaultConnection() { return defaultConnection; },
    get lastResult() { return lastResult; },
    get searchQuery() { return searchQuery; },
    set searchQuery(v: string) { searchQuery = v; },
    get filterDeviceType() { return filterDeviceType; },
    set filterDeviceType(v: DeviceType | null) { filterDeviceType = v; },
    get filterGroupId() { return filterGroupId; },
    set filterGroupId(v: string | null) { filterGroupId = v; },
    get filterTags() { return filterTags; },
    set filterTags(v: string[]) { filterTags = v; },
    get filterHealthStatus() { return filterHealthStatus; },
    set filterHealthStatus(v: HealthStatus | null) { filterHealthStatus = v; },
    get isHealthChecking() { return isHealthChecking; },

    // Computed
    get hasDefault() { return defaultConnection !== null; },
    get connectionCount() { return connections.length; },
    get groupCount() { return groups.length; },
    get filteredConnections() { return getFilteredConnections(); },
    get panoramaConnections() { return connections.filter(c => c.device_type === 'panorama'); },
    get firewallConnections() { return connections.filter(c => c.device_type === 'firewall'); },
    get healthyConnections() { return connections.filter(c => c.health_status === 'healthy'); },
    get unhealthyConnections() { return connections.filter(c => c.health_status === 'unhealthy' || c.health_status === 'unreachable'); },

    // Methods
    initialize,
    validateInput,
    testConnectivity,
    generateKey,
    fetchConnections,
    searchConnections,
    getConnection,
    deleteConnection,
    setDefault,
    fetchDefaultConnection,
    getDefaultApiKey,
    validateConnection,
    updateConnectionSettings,
    cloneConnection,
    regenerateKey,
    exportConnections,
    importConnections,
    healthCheckAll,
    clearDefault,

    // Group methods
    fetchGroups,
    createGroup,
    updateGroup,
    deleteGroup,
    moveToGroup,
    initializeDefaultGroups,

    // Tag methods
    fetchAllTags,
    addTags,
    removeTags,

    // Filter methods
    clearFilters,
    getFilteredConnections,

    // Connection role methods
    get connectionRoles() { return connectionRoles; },
    get primaryPanorama() { return getConnectionByRole('primary_panorama'); },
    get secondaryPanorama() { return getConnectionByRole('secondary_panorama'); },
    get primaryFirewall() { return getConnectionByRole('primary_firewall'); },
    get secondaryFirewall() { return getConnectionByRole('secondary_firewall'); },
    get firewallFleet() { return getFirewallFleet(); },
    get firewallFleetCount() { return connectionRoles.firewall_fleet.length; },
    get firewallFleetFull() { return connectionRoles.firewall_fleet.length >= MAX_FIREWALL_FLEET_SIZE; },
    setConnectionRole,
    getConnectionRole,
    getConnectionByRole,
    clearConnectionRole,
    loadConnectionRoles,
    addFirewallToFleet,
    removeFirewallFromFleet,
    isFirewallInFleet,
    reorderFirewallFleet,

    // Focused device methods
    get focusedDevice() { return getFocusedDevice(); },
    get focusedDeviceId() { return connectionRoles.focused_device; },
    setFocusedDevice,
    isFocusedDevice,
};
