/**
 * Panorama State Management
 *
 * Manages the Panorama configuration and managed firewalls list.
 *
 * ## Integration with PA-GEN
 *
 * The easiest way to configure Panorama is to use PA-GEN's default connection:
 *
 * ```typescript
 * import { panoramaState } from '$state/panorama.svelte';
 *
 * // Configure from PA-GEN's default Panorama connection
 * await panoramaState.configureFromPaGen();
 * ```
 *
 * Alternatively, you can configure manually:
 *
 * ```typescript
 * await panoramaState.configure({
 *     host: 'panorama.example.com',
 *     api_key: apiKeyFromPaGen,
 *     verify_ssl: true
 * });
 * ```
 */

import { invoke } from '@tauri-apps/api/core';
import { pagenState, type SavedConnection } from './pagen.svelte';

// Types
export interface PanoramaConfig {
    host: string;
    api_key: string;
    verify_ssl?: boolean;
}

export interface PanoramaConfigPublic {
    host: string;
    verify_ssl: boolean;
    is_configured: boolean;
}

export interface ManagedFirewall {
    serial: string;
    hostname: string;
    ip_address: string;
    model: string;
    sw_version: string;
    connected: boolean;
    state: string;
    device_group: string | null;
    ha_state: string | null;
}

// State
let isConfigured = $state(false);
let isLoading = $state(false);
let error = $state<string | null>(null);
let config = $state<PanoramaConfigPublic | null>(null);
let firewalls = $state<ManagedFirewall[]>([]);
let lastFetch = $state<Date | null>(null);

/**
 * Configure Panorama connection
 *
 * @param panoramaConfig - Configuration including API key from PA-GEN
 */
async function configure(panoramaConfig: PanoramaConfig): Promise<void> {
    isLoading = true;
    error = null;

    try {
        await invoke('set_panorama_config', { config: panoramaConfig });
        isConfigured = true;
        config = {
            host: panoramaConfig.host,
            verify_ssl: panoramaConfig.verify_ssl ?? true,
            is_configured: true
        };
        // Auto-fetch firewalls after configuration
        await fetchFirewalls();
    } catch (e) {
        error = e instanceof Error ? e.message : String(e);
        isConfigured = false;
        throw e;
    } finally {
        isLoading = false;
    }
}

/**
 * Load existing configuration (without API key)
 * If no config exists, attempts to configure from PA-GEN's default Panorama connection
 */
async function loadConfig(): Promise<void> {
    try {
        const result = await invoke<PanoramaConfigPublic | null>('get_panorama_config');
        if (result && result.is_configured) {
            config = result;
            isConfigured = result.is_configured;
            // Auto-fetch firewalls if configured
            fetchFirewalls().catch(console.warn);
            return;
        }
    } catch (e) {
        console.error('Failed to load Panorama config:', e);
    }

    // No existing config - try to configure from PA-GEN
    try {
        // Initialize PA-GEN state first to load saved connections
        await pagenState.initialize();

        // Try to configure from PA-GEN's default Panorama connection
        const configured = await configureFromPaGen();
        if (configured) {
            console.log('Auto-configured Panorama from PA-GEN default connection');
        }
    } catch (e) {
        console.warn('Failed to auto-configure from PA-GEN:', e);
    }
}

/**
 * Clear Panorama configuration
 */
async function clearConfig(): Promise<void> {
    try {
        await invoke('clear_panorama_config');
        isConfigured = false;
        config = null;
        firewalls = [];
        lastFetch = null;
    } catch (e) {
        error = e instanceof Error ? e.message : String(e);
        throw e;
    }
}

/**
 * Fetch managed firewalls from Panorama
 *
 * @param forceRefresh - Force refresh even if cache is valid
 */
async function fetchFirewalls(forceRefresh = false): Promise<ManagedFirewall[]> {
    if (!isConfigured) {
        error = 'Panorama not configured';
        return [];
    }

    isLoading = true;
    error = null;

    try {
        const result = await invoke<ManagedFirewall[]>('get_managed_firewalls', {
            forceRefresh
        });
        firewalls = result;
        lastFetch = new Date();
        return result;
    } catch (e) {
        error = e instanceof Error ? e.message : String(e);
        return [];
    } finally {
        isLoading = false;
    }
}

/**
 * Get firewalls grouped by device group
 */
function getFirewallsByGroup(): Map<string, ManagedFirewall[]> {
    const groups = new Map<string, ManagedFirewall[]>();

    for (const fw of firewalls) {
        const groupName = fw.device_group || 'Ungrouped';
        if (!groups.has(groupName)) {
            groups.set(groupName, []);
        }
        groups.get(groupName)!.push(fw);
    }

    return groups;
}

/**
 * Get only connected firewalls
 */
function getConnectedFirewalls(): ManagedFirewall[] {
    return firewalls.filter(fw => fw.connected);
}

/**
 * Get firewall by hostname
 */
function getFirewallByHostname(hostname: string): ManagedFirewall | undefined {
    return firewalls.find(fw =>
        fw.hostname.toLowerCase() === hostname.toLowerCase()
    );
}

/**
 * Get firewall by IP address
 */
function getFirewallByIp(ip: string): ManagedFirewall | undefined {
    return firewalls.find(fw => fw.ip_address === ip);
}

/**
 * Configure Panorama from PA-GEN's default connection
 *
 * Uses the default Panorama connection from PA-GEN if one is set.
 * This provides seamless integration between PA-GEN and Panorama features.
 *
 * @returns true if successfully configured, false if no default Panorama connection
 */
async function configureFromPaGen(): Promise<boolean> {
    try {
        // Get the default connection from PA-GEN
        const defaultConn = await pagenState.fetchDefaultConnection();

        if (!defaultConn) {
            console.log('No default PA-GEN connection set');
            return false;
        }

        // Only use Panorama connections for Panorama integration
        if (defaultConn.device_type !== 'panorama') {
            console.log('Default PA-GEN connection is not a Panorama device');
            return false;
        }

        // Configure using the default connection
        await configure({
            host: defaultConn.hostname,
            api_key: defaultConn.api_key,
            verify_ssl: defaultConn.verify_ssl,
        });

        return true;
    } catch (e) {
        console.error('Failed to configure from PA-GEN:', e);
        return false;
    }
}

// Export state and methods
export const panoramaState = {
    // Reactive state getters
    get isConfigured() { return isConfigured; },
    get isLoading() { return isLoading; },
    get error() { return error; },
    get config() { return config; },
    get firewalls() { return firewalls; },
    get lastFetch() { return lastFetch; },

    // Computed
    get connectedCount() { return firewalls.filter(fw => fw.connected).length; },
    get totalCount() { return firewalls.length; },

    // Methods
    configure,
    configureFromPaGen,
    loadConfig,
    clearConfig,
    fetchFirewalls,
    getFirewallsByGroup,
    getConnectedFirewalls,
    getFirewallByHostname,
    getFirewallByIp,
};
