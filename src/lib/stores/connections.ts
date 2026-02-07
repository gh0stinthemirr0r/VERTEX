/**
 * Connection Service Store v6.0
 * Enterprise-grade connection management with robust kind normalization,
 * comprehensive error handling, and detailed debugging.
 *
 * v6.0: Added PA-GEN (Connection Manager) compatibility layer.
 * In Tauri mode, Palo Alto connections are delegated to PA-GEN via pagenState.
 * Other platforms (Cisco ISE, Catalyst, Mist) continue using the original API patterns.
 */

import { writable, get, derived } from 'svelte/store';
import { apiCall, apiClient, isTauri, adminApi } from '$lib/api/client';
import { pagenState, type SavedConnection, type ConnectionSummary, type DeviceType } from '$lib/state/pagen.svelte';

// ============================================================================
// Types & Interfaces
// ============================================================================

export interface Connection {
  id: string;
  host: string;
  port: number;
  kind: string;
  username: string;
  platform?: string;
  is_global?: boolean;
  status?: ConnectionStatus;
  lastTested?: Date;
  metadata?: ConnectionMetadata;
  use_a_account?: boolean;
  a_account_credential_id?: string;
}

export type ConnectionStatus = 'active' | 'tested' | 'error' | 'unknown' | 'connecting' | 'passive' | 'inactive';

export interface ConnectionMetadata {
  version?: string;
  serialNumber?: string;
  model?: string;
  lastSeen?: Date;
}

export interface ConnectionTestResult {
  success: boolean;
  latency?: number;
  message?: string;
  metadata?: ConnectionMetadata;
}

export type Platform = 'pa_cntrl' | 'ise_cntrl' | 'catalyst_cntrl' | 'mist_cntrl';

// Per-connection error tracking
export interface ConnectionError {
  connectionId?: string;
  platform?: string;
  code: string;
  message: string;
  timestamp: Date;
  recoveryHint?: string;
}

// ============================================================================
// Connection Error Messages
// ============================================================================

export const CONNECTION_ERROR_MESSAGES = {
  CATALYST: 'No Catalyst Connection Found. Please configure your A-Account Credentials in Connection Manager to set up your Unified Credentials.',
  ISE: 'No ISE Connection Found. Please configure your A-Account Credentials in Connection Manager to set up your Unified Credentials.',
  MIST: 'No Mist Connection Found. Please set up your Mist connection within Admin > API > Juniper Mist.',
  PALO_ALTO: 'No Palo Alto Panorama Connection Found. Please set up your Palo Alto Panorama Primary and Secondary connections in Admin > API > Palo Alto.',
} as const;

export type ConnectionPlatformKey = keyof typeof CONNECTION_ERROR_MESSAGES;

// ============================================================================
// Stores
// ============================================================================

export const activeConnection = writable<Connection | null>(null);
export const connections = writable<Connection[]>([]);
export const connectionStatus = writable<Record<string, ConnectionStatus>>({});
export const connectionErrors = writable<ConnectionError[]>([]);

// Derived store for connection health summary
export const connectionHealth = derived(
  [connections, connectionStatus],
  ([$connections, $status]) => {
    const total = $connections.length;
    const active = Object.values($status).filter(s => s === 'active' || s === 'tested').length;
    const errors = Object.values($status).filter(s => s === 'error').length;
    
    return {
      total,
      active,
      errors,
      unknown: total - active - errors,
      healthPercentage: total > 0 ? Math.round((active / total) * 100) : 0
    };
  }
);

// ============================================================================
// Configuration
// ============================================================================

const DEFAULT_TIMEOUT_MS = 30000;
const RETRY_ATTEMPTS = 3;
const RETRY_DELAY_MS = 1000;

// ============================================================================
// Connection Kind Normalization & Matching
// ============================================================================

/**
 * Normalize connection kind to a canonical form for comparison
 * Handles all variations: CatalystCenter, Catalyst Center, catalyst_center, CATALYST_CENTER, etc.
 */
export function normalizeConnectionKind(kind: string | undefined | null): string {
  if (!kind) return '';
  
  // Remove spaces, underscores, hyphens and convert to lowercase
  return kind
    .toLowerCase()
    .replace(/[\s_-]+/g, '')
    .trim();
}

/**
 * Check if a connection kind represents Catalyst Center
 */
export function isCatalystCenterKind(kind: string | undefined | null): boolean {
  const normalized = normalizeConnectionKind(kind);
  return (
    normalized === 'catalystcenter' ||
    normalized === 'catalystcntrl' ||
    normalized === 'catalyst' ||
    normalized.includes('catalyst')
  );
}

/**
 * Check if a connection kind represents ISE
 */
export function isISEKind(kind: string | undefined | null): boolean {
  const normalized = normalizeConnectionKind(kind);
  return (
    normalized === 'ise' ||
    normalized === 'ciscoidentityservicesengine' ||
    normalized === 'identityservicesengine' ||
    normalized.includes('ise')
  );
}

/**
 * Check if a connection kind represents Palo Alto Panorama/Firewall
 */
export function isPaloAltoKind(kind: string | undefined | null): boolean {
  const normalized = normalizeConnectionKind(kind);
  return (
    normalized === 'panorama' ||
    normalized === 'firewall' ||
    normalized === 'paloalto' ||
    normalized === 'panos' ||
    normalized.includes('panorama') ||
    normalized.includes('firewall') ||
    normalized.includes('paloalto')
  );
}

/**
 * Check if a connection kind represents Juniper Mist
 */
export function isMistKind(kind: string | undefined | null): boolean {
  const normalized = normalizeConnectionKind(kind);
  return (
    normalized === 'mist' ||
    normalized === 'junipermist' ||
    normalized.includes('mist')
  );
}

// ============================================================================
// Helper Functions
// ============================================================================

/**
 * Delay execution for specified milliseconds
 */
function delay(ms: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, ms));
}

/**
 * Execute with timeout wrapper
 */
async function withTimeout<T>(
  promise: Promise<T>,
  timeoutMs: number,
  errorMessage: string
): Promise<T> {
  const timeoutPromise = new Promise<never>((_, reject) => {
    setTimeout(() => reject(new Error(errorMessage)), timeoutMs);
  });
  
  return Promise.race([promise, timeoutPromise]);
}

/**
 * Retry wrapper with exponential backoff
 */
async function withRetry<T>(
  fn: () => Promise<T>,
  attempts: number = RETRY_ATTEMPTS,
  delayMs: number = RETRY_DELAY_MS
): Promise<T> {
  let lastError: Error | undefined;
  
  for (let i = 0; i < attempts; i++) {
    try {
      return await fn();
    } catch (error) {
      lastError = error as Error;
      console.warn(`[ConnectionService] Attempt ${i + 1}/${attempts} failed:`, lastError.message);
      
      if (i < attempts - 1) {
        await delay(delayMs * Math.pow(2, i));
      }
    }
  }
  
  throw lastError;
}

/**
 * Check if error is authentication related
 */
function isAuthError(error: unknown): boolean {
  if (error && typeof error === 'object') {
    const err = error as Record<string, unknown>;
    return err.status === 401 || err.status === 403;
  }
  return false;
}

/**
 * Parse connection error and generate recovery hints
 */
export function parseConnectionError(error: unknown, platform?: string): ConnectionError {
  const timestamp = new Date();
  
  if (error && typeof error === 'object') {
    const err = error as Record<string, unknown>;
    const message = String(err.message || err.error || 'Unknown error');
    const status = err.status as number | undefined;
    
    // Authentication errors
    if (status === 401 || status === 403 || message.includes('401') || message.includes('403')) {
      return {
        platform,
        code: 'AUTH_ERROR',
        message: 'Authentication failed',
        timestamp,
        recoveryHint: 'Update your A-Account credentials in Settings > A-Account'
      };
    }
    
    // Connection not found
    if (status === 404 || message.includes('not found') || message.includes('404')) {
      // Use platform-specific error message
      let recoveryHint = `Configure a ${platform || 'platform'} connection`;
      if (platform === 'catalyst_cntrl') {
        recoveryHint = CONNECTION_ERROR_MESSAGES.CATALYST;
      } else if (platform === 'ise_cntrl') {
        recoveryHint = CONNECTION_ERROR_MESSAGES.ISE;
      } else if (platform === 'mist_cntrl') {
        recoveryHint = CONNECTION_ERROR_MESSAGES.MIST;
      } else if (platform === 'pa_cntrl') {
        recoveryHint = CONNECTION_ERROR_MESSAGES.PALO_ALTO;
      }
      
      return {
        platform,
        code: 'CONNECTION_NOT_FOUND',
        message: 'No connection configured',
        timestamp,
        recoveryHint
      };
    }
    
    // A-Account expired
    if (message.includes('expired') || message.includes('A_ACCOUNT_EXPIRED')) {
      return {
        platform,
        code: 'A_ACCOUNT_EXPIRED',
        message: 'A-Account credential has expired',
        timestamp,
        recoveryHint: 'Update your password in Settings > A-Account'
      };
    }
    
    // Network/timeout errors
    if (message.includes('timeout') || message.includes('ETIMEDOUT') || message.includes('ECONNREFUSED')) {
      return {
        platform,
        code: 'NETWORK_ERROR',
        message: 'Network connection failed',
        timestamp,
        recoveryHint: 'Check your network connection and verify the host is reachable'
      };
    }
    
    return {
      platform,
      code: 'UNKNOWN_ERROR',
      message,
      timestamp,
      recoveryHint: 'Check logs for details or contact support'
    };
  }
  
  return {
    platform,
    code: 'UNKNOWN_ERROR',
    message: String(error),
    timestamp
  };
}

/**
 * Log connection details for debugging
 */
function logConnectionDetails(label: string, conn: Connection | null): void {
  if (!conn) {
    console.log(`[ConnectionService] ${label}: null`);
    return;
  }
  
  console.log(`[ConnectionService] ${label}:`, {
    id: conn.id,
    kind: conn.kind,
    normalizedKind: normalizeConnectionKind(conn.kind),
    isCatalystCenter: isCatalystCenterKind(conn.kind),
    isISE: isISEKind(conn.kind),
    isPaloAlto: isPaloAltoKind(conn.kind),
    isMist: isMistKind(conn.kind),
    host: conn.host,
    platform: conn.platform,
    use_a_account: conn.use_a_account,
    a_account_credential_id: conn.a_account_credential_id
  });
}

/**
 * Determine vendor from connection kind
 */
function getVendorFromKind(kind: string): string {
  if (isPaloAltoKind(kind)) return 'Palo Alto';
  if (isMistKind(kind)) return 'Juniper';
  if (isISEKind(kind) || isCatalystCenterKind(kind)) return 'Cisco';
  return 'Unknown';
}

// ============================================================================
// PA-GEN Compatibility Layer
// ============================================================================

/**
 * Convert PA-GEN SavedConnection/ConnectionSummary to legacy Connection format
 */
function pagenToConnection(pagen: SavedConnection | ConnectionSummary): Connection {
  return {
    id: pagen.id,
    host: pagen.hostname,
    port: pagen.port,
    kind: pagen.device_type === 'panorama' ? 'Panorama' : 'Firewall',
    username: '', // PA-GEN uses API keys, not stored credentials
    platform: 'pa_cntrl',
    is_global: true,
    status: pagenHealthToStatus(pagen.health_status),
    lastTested: pagen.last_validated ? new Date(pagen.last_validated) : undefined,
    metadata: {
      version: pagen.device_version ?? undefined,
      model: pagen.device_model ?? undefined,
      serialNumber: 'device_serial' in pagen ? (pagen as SavedConnection).device_serial ?? undefined : undefined,
    },
  };
}

/**
 * Convert PA-GEN health status to legacy connection status
 */
function pagenHealthToStatus(health: string): ConnectionStatus {
  switch (health) {
    case 'healthy': return 'active';
    case 'degraded': return 'tested';
    case 'unhealthy': return 'error';
    case 'unreachable': return 'error';
    default: return 'unknown';
  }
}

/**
 * Check if we should use PA-GEN for this platform (Palo Alto only in Tauri mode)
 */
function shouldUsePaGen(platform?: string): boolean {
  return isTauri() && (!platform || platform === 'pa_cntrl');
}

/**
 * Initialize PA-GEN state if in Tauri mode
 */
let pagenInitialized = false;
async function ensurePaGenInitialized(): Promise<void> {
  if (!isTauri() || pagenInitialized) return;
  try {
    await pagenState.initialize();
    pagenInitialized = true;
    console.log('[ConnectionService] PA-GEN initialized');
  } catch (e) {
    console.error('[ConnectionService] Failed to initialize PA-GEN:', e);
  }
}

// ============================================================================
// Connection Service
// ============================================================================

export const connectionService = {
  /**
   * Load all connections, optionally filtered by platform
   * For pa_cntrl in Tauri mode, uses PA-GEN (Connection Manager)
   */
  async loadConnections(platform?: string): Promise<Connection[]> {
    try {
      // Use PA-GEN for Palo Alto connections in Tauri mode
      if (shouldUsePaGen(platform)) {
        await ensurePaGenInitialized();
        await pagenState.fetchConnections();

        // Filter by device type if platform specifies it
        let pagenConnections = pagenState.connections;

        // Convert to legacy format
        const connectionList = pagenConnections.map(pagenToConnection);

        console.log(`[ConnectionService] loadConnections(${platform || 'all'}) via PA-GEN:`, connectionList.length, 'connections');
        connectionList.forEach((c, i) => {
          console.log(`  [${i}] id=${c.id}, kind=${c.kind}, host=${c.host}, platform=${c.platform}`);
        });

        connections.set(connectionList);
        return connectionList;
      }

      // Original API call for other platforms
      const params = platform ? `?platform=${platform}` : '';
      const result = await apiCall<Connection[]>(`/api/connections${params}`);
      const connectionList = result || [];

      console.log(`[ConnectionService] loadConnections(${platform || 'all'}):`, connectionList.length, 'connections');
      connectionList.forEach((c, i) => {
        console.log(`  [${i}] id=${c.id}, kind=${c.kind}, host=${c.host}, platform=${c.platform}`);
      });

      connections.set(connectionList);
      return connectionList;
    } catch (error) {
      console.error('[ConnectionService] Failed to load connections:', error);
      connections.set([]);
      return [];
    }
  },

  /**
   * Load the active connection for a platform with timeout protection
   * For pa_cntrl in Tauri mode, uses PA-GEN default connection
   */
  async loadActiveConnection(
    platform: string,
    timeoutMs: number = DEFAULT_TIMEOUT_MS
  ): Promise<Connection | null> {
    try {
      console.log(`[ConnectionService] loadActiveConnection: fetching for platform=${platform}`);

      // Use PA-GEN for Palo Alto connections in Tauri mode
      if (shouldUsePaGen(platform)) {
        await ensurePaGenInitialized();
        const pagenDefault = await pagenState.fetchDefaultConnection();

        if (pagenDefault) {
          const result = pagenToConnection(pagenDefault);
          logConnectionDetails(`loadActiveConnection result for ${platform} via PA-GEN`, result);
          activeConnection.set(result);
          connectionStatus.update(s => ({ ...s, [result.id]: 'active' }));
          return result;
        }

        // Try primary panorama role if no default
        const primaryPanorama = pagenState.primaryPanorama;
        if (primaryPanorama) {
          const result = pagenToConnection(primaryPanorama);
          logConnectionDetails(`loadActiveConnection using primaryPanorama for ${platform}`, result);
          activeConnection.set(result);
          connectionStatus.update(s => ({ ...s, [result.id]: 'active' }));
          return result;
        }

        console.warn(`[ConnectionService] No active PA-GEN connection for platform=${platform}`);
        return null;
      }

      // Original API call for other platforms
      const result = await withTimeout(
        apiCall<Connection | null>(`/api/connections/active?platform=${platform}`),
        timeoutMs,
        `loadActiveConnection timeout for ${platform} after ${timeoutMs}ms`
      );

      logConnectionDetails(`loadActiveConnection result for ${platform}`, result);

      if (result) {
        activeConnection.set(result);
        connectionStatus.update(s => ({ ...s, [result.id]: 'active' }));
        return result;
      }

      console.warn(`[ConnectionService] No active connection returned for platform=${platform}`);
      return null;
    } catch (error: unknown) {
      console.error(`[ConnectionService] Failed to load active connection for ${platform}:`, error);

      const parsedError = parseConnectionError(error, platform);
      connectionErrors.update(errors => [...errors.slice(-9), parsedError]);

      if (isAuthError(error)) {
        activeConnection.set(null);
      }

      return null;
    }
  },

  /**
   * Ensure Primary Panorama connection for CNTRL features
   * Prioritizes the primary_panorama role from Connection Manager
   * Falls back to default connection or first panorama found
   */
  async ensurePrimaryPanorama(): Promise<string | null> {
    console.log('[ensurePrimaryPanorama] Starting connection check...');

    try {
      // Use PA-GEN in Tauri mode
      if (isTauri()) {
        await ensurePaGenInitialized();

        // First priority: primary_panorama role
        const primaryPanorama = pagenState.primaryPanorama;
        if (primaryPanorama) {
          const conn = pagenToConnection(primaryPanorama);
          activeConnection.set(conn);
          console.log('[ensurePrimaryPanorama] Using primary panorama role:', primaryPanorama.id, '-', primaryPanorama.hostname);
          return primaryPanorama.id;
        }

        // Second priority: default connection (if it's a panorama)
        let pagenDefault = pagenState.defaultConnection;
        if (!pagenDefault) {
          await pagenState.fetchDefaultConnection();
          pagenDefault = pagenState.defaultConnection;
        }

        if (pagenDefault && pagenDefault.device_type === 'panorama') {
          const conn = pagenToConnection(pagenDefault);
          activeConnection.set(conn);
          console.log('[ensurePrimaryPanorama] Fallback to default connection:', pagenDefault.id);
          return pagenDefault.id;
        }

        // Third priority: first panorama connection found
        await pagenState.fetchConnections();
        const panoramaConn = pagenState.panoramaConnections[0];
        if (panoramaConn) {
          const conn = pagenToConnection(panoramaConn);
          activeConnection.set(conn);
          console.log('[ensurePrimaryPanorama] Fallback to first panorama:', panoramaConn.id);
          return panoramaConn.id;
        }

        console.warn('[ensurePrimaryPanorama] No Panorama connection found in Connection Manager');
        return null;
      }

      // Non-Tauri mode: delegate to standard method
      return this.ensurePaloAltoConnection();
    } catch (error) {
      console.error('[ensurePrimaryPanorama] Error:', error);
      return null;
    }
  },

  /**
   * Ensure Palo Alto Panorama connection exists and is active
   * In Tauri mode, uses PA-GEN (Connection Manager)
   */
  async ensurePaloAltoConnection(): Promise<string | null> {
    console.log('[ensurePaloAltoConnection] Starting connection check...');

    try {
      // Use PA-GEN in Tauri mode
      if (isTauri()) {
        await ensurePaGenInitialized();

        // First check for default connection
        let pagenDefault = pagenState.defaultConnection;
        if (!pagenDefault) {
          await pagenState.fetchDefaultConnection();
          pagenDefault = pagenState.defaultConnection;
        }

        if (pagenDefault && pagenDefault.device_type === 'panorama') {
          const conn = pagenToConnection(pagenDefault);
          activeConnection.set(conn);
          console.log('[ensurePaloAltoConnection] Found PA-GEN default connection:', pagenDefault.id);
          return pagenDefault.id;
        }

        // Try primary panorama role
        const primaryPanorama = pagenState.primaryPanorama;
        if (primaryPanorama) {
          const conn = pagenToConnection(primaryPanorama);
          activeConnection.set(conn);
          console.log('[ensurePaloAltoConnection] Found PA-GEN primary panorama:', primaryPanorama.id);
          return primaryPanorama.id;
        }

        // Search all PA-GEN connections for a panorama
        await pagenState.fetchConnections();
        const panoramaConn = pagenState.panoramaConnections[0];
        if (panoramaConn) {
          // Set it as default
          await pagenState.setDefault(panoramaConn.id);
          const conn = pagenToConnection(panoramaConn);
          activeConnection.set(conn);
          console.log('[ensurePaloAltoConnection] Activated PA-GEN panorama:', panoramaConn.id);
          return panoramaConn.id;
        }

        console.warn('[ensurePaloAltoConnection] No Palo Alto connection found in Connection Manager');
        return null;
      }

      // Original implementation for non-Tauri mode
      await this.loadConnections('pa_cntrl');

      let conn = await this.loadActiveConnection('pa_cntrl', DEFAULT_TIMEOUT_MS);

      if (conn && isPaloAltoKind(conn.kind)) {
        console.log('[ensurePaloAltoConnection] Found active connection:', conn.id);
        return conn.id;
      }

      console.log('[ensurePaloAltoConnection] No active connection, searching all connections...');
      const allConnections = get(connections);
      const panoramaConn = allConnections.find(c => isPaloAltoKind(c.kind));

      if (panoramaConn) {
        console.log('[ensurePaloAltoConnection] Found connection, activating:', panoramaConn.id, 'kind:', panoramaConn.kind);

        try {
          await this.setActiveConnection(panoramaConn.id, 'pa_cntrl');
          conn = await this.loadActiveConnection('pa_cntrl', 10000);

          if (conn) {
            return conn.id;
          }
        } catch (setError) {
          console.error('[ensurePaloAltoConnection] Failed to activate:', setError);
        }
      }

      console.warn('[ensurePaloAltoConnection] No Palo Alto connection found');
      return null;
    } catch (error) {
      console.error('[ensurePaloAltoConnection] Error:', error);
      return null;
    }
  },

  /**
   * Ensure Catalyst Center connection exists and is active
   * Uses the same pattern as Exception Report (minus SSH-specific diagnostics)
   * 1. Try getActiveUserConnection
   * 2. Try loadUserConnections and activate first
   * 3. Fallback to admin/global connections
   */
  async ensureCatalystCenterConnection(): Promise<string | null> {
    console.log('[ensureCatalystCenterConnection] Starting...');
    
    try {
      // Step 1: Try getActiveUserConnection (new A-Account method)
      let conn = await this.getActiveUserConnection('catalyst_cntrl');
      
      if (conn && isCatalystCenterKind(conn.kind)) {
        console.log('[ensureCatalystCenterConnection] Found active user connection:', conn.id, 'kind:', conn.kind);
        // Update activeConnection store
        activeConnection.set(conn);
        return conn.id;
      }
      
      // Step 2: Try loadUserConnections and activate first connection
      let userConnections = await this.loadUserConnections('catalyst_cntrl');
      let catalystConnections = userConnections.filter(c => isCatalystCenterKind(c.kind));
      
      if (catalystConnections.length > 0) {
        const connToActivate = catalystConnections[0];
        console.log('[ensureCatalystCenterConnection] Activating first user connection:', connToActivate.id);
        
        try {
          await this.setActiveConnection(connToActivate.id, 'catalyst_cntrl');
          conn = await this.getActiveUserConnection('catalyst_cntrl') || await this.loadActiveConnection('catalyst_cntrl');
          
          if (conn && isCatalystCenterKind(conn.kind)) {
            activeConnection.set(conn);
            return conn.id;
          }
        } catch (activateErr) {
          console.warn('[ensureCatalystCenterConnection] Activation failed, using connection anyway:', activateErr);
          // Even if activation failed, try using the connection
          activeConnection.set(connToActivate);
          return connToActivate.id;
        }
      }
      
      // Step 3: Fallback to admin/global connections
      let adminConnections: Connection[] = [];
      if (isTauri()) {
        await this.loadConnections('catalyst_cntrl');
        const currentConnections = get(connections);
        adminConnections = currentConnections
          .filter(c => isCatalystCenterKind(c.kind) && c.is_global !== false);
      } else {
        try {
          const adminResponse = await adminApi.listApiKeys().catch((err) => {
            console.warn('[ensureCatalystCenterConnection] adminApi.listApiKeys failed:', err);
            return null;
          });
          
          if (adminResponse) {
            const responseObj = adminResponse as Record<string, unknown>;
            
            // Structure: { cisco: { connections: [...] } }
            if (responseObj.cisco && typeof responseObj.cisco === 'object') {
              const cisco = responseObj.cisco as Record<string, unknown>;
              if (Array.isArray(cisco.connections)) {
                adminConnections = (cisco.connections as Connection[])
                  .filter(c => isCatalystCenterKind(c.kind))
                  .map(c => ({ ...c, is_global: true }));
              }
            }
          }
        } catch (err) {
          console.warn('[ensureCatalystCenterConnection] Failed to load admin connections:', err);
        }
      }
      
      // Prefer user connections over admin connections
      const allConnections = [...catalystConnections, ...adminConnections];
      
      if (allConnections.length > 0) {
        const connToActivate = catalystConnections[0] || allConnections[0];
        console.log('[ensureCatalystCenterConnection] Activating connection:', connToActivate.id);
        
        await this.setActiveConnection(connToActivate.id, 'catalyst_cntrl');
        conn = await this.getActiveUserConnection('catalyst_cntrl') || await this.loadActiveConnection('catalyst_cntrl');
        
        if (conn && isCatalystCenterKind(conn.kind)) {
          activeConnection.set(conn);
          return conn.id;
        }
      }
      
      console.warn('[ensureCatalystCenterConnection] No Catalyst Center connection found');
      return null;
    } catch (error) {
      console.error('[ensureCatalystCenterConnection] Error:', error);
      return null;
    }
  },

  /**
   * Ensure Mist connection exists and is active
   */
  async ensureMistConnection(): Promise<string | null> {
    console.log('[ensureMistConnection] Starting...');
    
    try {
      let conn = await this.loadActiveConnection('mist_cntrl');
      
      if (conn && isMistKind(conn.kind)) {
        console.log('[ensureMistConnection] Found active:', conn.id);
        return conn.id;
      }
      
      let allMistConnections: Connection[] = [];
      
      if (isTauri()) {
        await this.loadConnections('mist_cntrl');
        const currentConnections = get(connections);
        allMistConnections = currentConnections.filter(c => isMistKind(c.kind));
      } else {
        const [adminResponse, userConnections] = await Promise.all([
          adminApi.listApiKeys().catch(() => null),
          apiCall<Connection[]>('/api/connections').catch(() => [])
        ]);
        
        let adminConnections: Connection[] = [];
        if (adminResponse) {
          const responseObj = adminResponse as Record<string, unknown>;
          
          // Try various structures
          if (responseObj.juniper && typeof responseObj.juniper === 'object') {
            const juniper = responseObj.juniper as Record<string, unknown>;
            if (Array.isArray(juniper.connections)) {
              adminConnections = juniper.connections as Connection[];
            }
          } else if (Array.isArray(responseObj.connections)) {
            adminConnections = responseObj.connections as Connection[];
          } else if (Array.isArray(adminResponse)) {
            adminConnections = adminResponse as Connection[];
          }
        }
        
        const adminMist = adminConnections
          .filter(c => isMistKind(c.kind))
          .map(c => ({ ...c, is_global: true }));
        
        const userMist = (userConnections || [])
          .filter(c => isMistKind(c.kind))
          .map(c => ({ ...c, is_global: false }));
        
        allMistConnections = [...adminMist, ...userMist];
      }
      
      if (allMistConnections.length > 0) {
        const userConn = allMistConnections.find(c => !c.is_global);
        const connToActivate = userConn || allMistConnections[0];
        
        await this.setActiveConnection(connToActivate.id, 'mist_cntrl');
        conn = await this.loadActiveConnection('mist_cntrl');
        
        if (conn) {
          console.log('[ensureMistConnection] Activated:', conn.id);
          return conn.id;
        }
      }
      
      console.warn('[ensureMistConnection] No connection found');
      return null;
    } catch (error) {
      console.error('[ensureMistConnection] Error:', error);
      return null;
    }
  },

  /**
   * Ensure ISE connection exists and is active
   * Uses user-specific connections with A-Account credentials
   */
  /**
   * Ensure ISE connection exists and is active
   * Uses the same pattern as Exception Report (minus SSH-specific diagnostics)
   * 1. Try getActiveUserConnection
   * 2. Try loadUserConnections and activate first
   * 3. Fallback to admin/global connections
   */
  async ensureISEConnection(): Promise<string | null> {
    console.log('[ensureISEConnection] Starting...');
    
    try {
      // Step 1: Try getActiveUserConnection (new A-Account method)
      let conn = await this.getActiveUserConnection('ise_cntrl');
      
      if (conn && isISEKind(conn.kind)) {
        console.log('[ensureISEConnection] Found active user connection:', conn.id, 'kind:', conn.kind);
        // Update activeConnection store
        activeConnection.set(conn);
        return conn.id;
      }
      
      // Step 2: Try loadUserConnections and activate first connection
      let userConnections = await this.loadUserConnections('ise_cntrl');
      let iseConnections = userConnections.filter(c => isISEKind(c.kind));
      
      if (iseConnections.length > 0) {
        const connToActivate = iseConnections[0];
        console.log('[ensureISEConnection] Activating first user connection:', connToActivate.id);
        
        try {
          await this.setActiveConnection(connToActivate.id, 'ise_cntrl');
          conn = await this.getActiveUserConnection('ise_cntrl') || await this.loadActiveConnection('ise_cntrl');
          
          if (conn && isISEKind(conn.kind)) {
            activeConnection.set(conn);
            return conn.id;
          }
        } catch (activateErr) {
          console.warn('[ensureISEConnection] Activation failed, using connection anyway:', activateErr);
          // Even if activation failed, try using the connection
          activeConnection.set(connToActivate);
          return connToActivate.id;
        }
      }
      
      // Step 3: Fallback to admin/global connections
      let adminConnections: Connection[] = [];
      if (isTauri()) {
        await this.loadConnections('ise_cntrl');
        const currentConnections = get(connections);
        adminConnections = currentConnections
          .filter(c => isISEKind(c.kind) && c.is_global !== false);
      } else {
        try {
          const adminResponse = await adminApi.listApiKeys().catch((err) => {
            console.warn('[ensureISEConnection] adminApi.listApiKeys failed:', err);
            return null;
          });
          
          if (adminResponse) {
            const responseObj = adminResponse as Record<string, unknown>;
            
            // Structure: { cisco: { connections: [...] } }
            if (responseObj.cisco && typeof responseObj.cisco === 'object') {
              const cisco = responseObj.cisco as Record<string, unknown>;
              if (Array.isArray(cisco.connections)) {
                adminConnections = (cisco.connections as Connection[])
                  .filter(c => isISEKind(c.kind))
                  .map(c => ({ ...c, is_global: true }));
              }
            }
          }
        } catch (err) {
          console.warn('[ensureISEConnection] Failed to load admin connections:', err);
        }
      }
      
      // Prefer user connections over admin connections
      const allConnections = [...iseConnections, ...adminConnections];
      
      if (allConnections.length > 0) {
        const connToActivate = iseConnections[0] || allConnections[0];
        console.log('[ensureISEConnection] Activating connection:', connToActivate.id);
        
        await this.setActiveConnection(connToActivate.id, 'ise_cntrl');
        conn = await this.getActiveUserConnection('ise_cntrl') || await this.loadActiveConnection('ise_cntrl');
        
        if (conn && isISEKind(conn.kind)) {
          activeConnection.set(conn);
          return conn.id;
        }
      }
      
      console.warn('[ensureISEConnection] No ISE connection found');
      return null;
    } catch (error) {
      console.error('[ensureISEConnection] Error:', error);
      return null;
    }
  },

  /**
   * Set a connection as active for a platform
   * For pa_cntrl in Tauri mode, uses PA-GEN setDefault
   */
  async setActiveConnection(connectionId: string, platform: string = 'pa_cntrl'): Promise<void> {
    try {
      console.log(`[ConnectionService] setActiveConnection: id=${connectionId}, platform=${platform}`);

      // Use PA-GEN for Palo Alto connections in Tauri mode
      if (shouldUsePaGen(platform)) {
        await ensurePaGenInitialized();
        await pagenState.setDefault(connectionId);
        await this.loadActiveConnection(platform);
        return;
      }

      // Original API call for other platforms
      await apiCall(`/api/connections/${connectionId}/active?platform=${platform}`, {
        method: 'PUT'
      });

      await this.loadActiveConnection(platform);
    } catch (error) {
      console.error('[ConnectionService] Failed to set active connection:', error);
      throw error;
    }
  },

  /**
   * Test a connection and return results
   * For Palo Alto connections in Tauri mode, uses PA-GEN validateConnection
   */
  async testConnection(connectionId: string): Promise<ConnectionTestResult> {
    connectionStatus.update(s => ({ ...s, [connectionId]: 'connecting' }));

    try {
      const startTime = Date.now();

      // Check if this is a PA-GEN connection in Tauri mode
      if (isTauri()) {
        await ensurePaGenInitialized();
        const pagenConn = pagenState.connections.find(c => c.id === connectionId);

        if (pagenConn) {
          // Use PA-GEN validation
          const isValid = await pagenState.validateConnection(connectionId);
          const latency = Date.now() - startTime;

          connectionStatus.update(s => ({ ...s, [connectionId]: isValid ? 'tested' : 'error' }));

          return {
            success: isValid,
            latency,
            message: isValid ? 'Connection successful' : 'Connection validation failed'
          };
        }
      }

      // Original API call for non-PA-GEN connections
      await apiCall(`/api/connections/${connectionId}/test`, {
        method: 'POST'
      });

      const latency = Date.now() - startTime;

      connectionStatus.update(s => ({ ...s, [connectionId]: 'tested' }));

      return {
        success: true,
        latency,
        message: 'Connection successful'
      };
    } catch (error) {
      connectionStatus.update(s => ({ ...s, [connectionId]: 'error' }));

      return {
        success: false,
        message: (error as Error).message || 'Connection failed'
      };
    }
  },

  /**
   * Create a new connection
   * For ISE/Catalyst, use createUserConnection() instead to automatically use A-Account
   */
  async createConnection(connection: {
    kind: string;
    host: string;
    port: number;
    username: string;
    password: string;
    tls: 'Strict' | { TOFU: { fp_sha256: null } };
    platform: string;
    is_global?: boolean;
    use_a_account?: boolean;
  }): Promise<Connection> {
    const tlsValue = connection.tls === 'Strict' 
      ? { Strict: null }
      : { TOFU: { fp_sha256: null } };
    
    const body: Record<string, unknown> = {
      platform: connection.platform,
      kind: connection.kind,
      host: connection.host,
      port: connection.port,
      username: connection.username,
      password: connection.password,
      tls: tlsValue
    };
    
    if (connection.is_global !== undefined) {
      body.is_global = connection.is_global;
    }
    
    if (connection.use_a_account !== undefined) {
      body.use_a_account = connection.use_a_account;
    }
    
    if (isTauri()) {
      return await apiCall('/api/connections', body);
    } else {
      return await apiClient.post('/api/connections', body);
    }
  },

  /**
   * Create a user-specific ISE or Catalyst connection using A-Account credentials
   * Automatically fetches and uses the user's A-Account credential
   */
  async createUserConnection(connection: {
    platform: 'ise_cntrl' | 'catalyst_cntrl';
    host: string;
    port?: number;
    tls?: 'Strict' | { TOFU: { fp_sha256: null } };
  }): Promise<Connection> {
    const tlsValue = connection.tls === 'Strict' 
      ? { Strict: null }
      : connection.tls || { TOFU: { fp_sha256: null } };
    
    const body: Record<string, unknown> = {
      platform: connection.platform,
      host: connection.host,
      tls: tlsValue
    };
    
    if (connection.port !== undefined) {
      body.port = connection.port;
    }
    
    try {
      const result = await apiCall<Connection>('/api/user/connections', body);
      
      // Reload connections to include the new one
      await this.loadConnections(connection.platform);
      
      return result;
    } catch (error) {
      console.error('[ConnectionService] Failed to create user connection:', error);
      throw error;
    }
  },

  /**
   * Create ISE connection using A-Account (convenience method)
   */
  async createISEConnection(host: string, port: number = 443): Promise<Connection> {
    return this.createUserConnection({
      platform: 'ise_cntrl',
      host,
      port
    });
  },

  /**
   * Create Catalyst Center connection using A-Account (convenience method)
   */
  async createCatalystConnection(host: string, port: number = 443): Promise<Connection> {
    return this.createUserConnection({
      platform: 'catalyst_cntrl',
      host,
      port
    });
  },

  /**
   * List user-specific connections (non-global)
   */
  async loadUserConnections(platform?: string): Promise<Connection[]> {
    try {
      const params = platform ? `?platform=${platform}` : '';
      const result = await apiCall<Connection[]>(`/api/user/connections${params}`);
      const connectionList = result || [];
      
      console.log(`[ConnectionService] loadUserConnections(${platform || 'all'}):`, connectionList.length, 'connections');
      
      return connectionList;
    } catch (error) {
      console.error('[ConnectionService] Failed to load user connections:', error);
      return [];
    }
  },

  /**
   * Get active user connection for a platform
   */
  async getActiveUserConnection(platform: string): Promise<Connection | null> {
    try {
      const result = await apiCall<Connection | null>(`/api/user/connections/active?platform=${platform}`);
      
      if (result) {
        activeConnection.set(result);
        connectionStatus.update(s => ({ ...s, [result.id]: 'active' }));
        return result;
      }
      
      return null;
    } catch (error) {
      console.error(`[ConnectionService] Failed to get active user connection for ${platform}:`, error);
      return null;
    }
  },

  // ============================================================================
  // A-Account Credential Methods
  // ============================================================================

  /**
   * Get A-Account credential details
   * Endpoint: GET /api/a-account/credential
   */
  async getAAccountCredential(): Promise<{ id: string; username: string; has_password: boolean } | null> {
    try {
      console.log('[ConnectionService] getAAccountCredential: fetching from /api/a-account/credential');
      
      const result = await apiCall<{ id: string; username: string; has_password?: boolean; password?: string }>('/api/a-account/credential');
      
      if (result) {
        console.log('[ConnectionService] getAAccountCredential: found', {
          id: result.id,
          username: result.username,
          has_password: !!result.has_password || !!result.password
        });
        return {
          id: result.id,
          username: result.username,
          has_password: !!result.has_password || !!result.password
        };
      }
      
      console.log('[ConnectionService] getAAccountCredential: no credential found');
      return null;
    } catch (error) {
      console.error('[ConnectionService] Failed to get A-Account credential:', error);
      return null;
    }
  },

  /**
   * Validate A-Account credential against ISE/Catalyst Center
   * Endpoint: POST /api/a-account/credential/{id}/validate
   */
  async validateAAccountCredential(credentialId: string): Promise<boolean> {
    try {
      console.log(`[ConnectionService] validateAAccountCredential: validating ${credentialId}`);
      
      const result = await apiCall<{ valid: boolean }>(`/api/a-account/credential/${credentialId}/validate`, {
        method: 'POST'
      });
      
      const isValid = result?.valid === true;
      console.log(`[ConnectionService] validateAAccountCredential: ${isValid ? 'valid' : 'invalid'}`);
      return isValid;
    } catch (error) {
      console.error('[ConnectionService] Failed to validate A-Account credential:', error);
      return false;
    }
  },

  /**
   * Update an existing connection
   * For Palo Alto connections in Tauri mode, uses PA-GEN updateConnectionSettings
   */
  async updateConnection(
    connectionId: string,
    updates: {
      platform?: string;
      host?: string;
      port?: number;
      username?: string;
      password?: string;
      tls?: 'Strict' | { TOFU: { fp_sha256: null } };
      use_a_account?: boolean;
    }
  ): Promise<Connection> {
    // Check if this is a PA-GEN connection in Tauri mode
    if (isTauri()) {
      await ensurePaGenInitialized();
      const pagenConn = pagenState.connections.find(c => c.id === connectionId);

      if (pagenConn) {
        // Map to PA-GEN settings format
        const settings: Record<string, unknown> = {};
        if (updates.host !== undefined) settings.hostname = updates.host;
        if (updates.port !== undefined) settings.port = updates.port;

        // Update via PA-GEN
        await pagenState.updateConnectionSettings(connectionId, settings);
        await pagenState.fetchConnections();

        // Return updated connection in legacy format
        const updated = pagenState.connections.find(c => c.id === connectionId);
        if (updated) {
          return pagenToConnection(updated);
        }
      }
    }

    // Original implementation for non-PA-GEN connections
    const body: Record<string, unknown> = {};

    if (updates.host !== undefined) body.host = updates.host;
    if (updates.port !== undefined) body.port = updates.port;
    if (updates.username !== undefined) body.username = updates.username;
    if (updates.password !== undefined) body.password = updates.password;
    if (updates.use_a_account !== undefined) body.use_a_account = updates.use_a_account;
    if (updates.tls !== undefined) {
      body.tls = updates.tls === 'Strict'
        ? { Strict: null }
        : { TOFU: { fp_sha256: null } };
    }

    if (isTauri()) {
      return await apiCall(`/api/connections/${connectionId}`, {
        method: 'PUT',
        body: JSON.stringify(body)
      });
    } else {
      return await apiClient.put(`/api/connections/${connectionId}`, body);
    }
  },

  /**
   * Delete a connection
   * For Palo Alto connections in Tauri mode, uses PA-GEN deleteConnection
   */
  async deleteConnection(connectionId: string): Promise<void> {
    // Check if this is a PA-GEN connection in Tauri mode
    if (isTauri()) {
      await ensurePaGenInitialized();
      const pagenConn = pagenState.connections.find(c => c.id === connectionId);

      if (pagenConn) {
        // Use PA-GEN deletion
        await pagenState.deleteConnection(connectionId);

        // Update local stores
        connections.update(list => list.filter(c => c.id !== connectionId));
        connectionStatus.update(s => {
          const { [connectionId]: _, ...rest } = s;
          return rest;
        });

        // Clear active if it was deleted
        const active = get(activeConnection);
        if (active?.id === connectionId) {
          activeConnection.set(null);
        }
        return;
      }

      // Fallback to original API call for non-PA-GEN connections
      await apiCall(`/api/connections/${connectionId}`, {
        method: 'DELETE'
      });
    } else {
      await apiClient.delete(`/api/connections/${connectionId}`);
    }

    // Update local stores
    connections.update(list => list.filter(c => c.id !== connectionId));
    connectionStatus.update(s => {
      const { [connectionId]: _, ...rest } = s;
      return rest;
    });

    // Clear active if it was deleted
    const active = get(activeConnection);
    if (active?.id === connectionId) {
      activeConnection.set(null);
    }
  },

  /**
   * Get all connections with their current status
   */
  async getAllConnectionsWithStatus(): Promise<Connection[]> {
    const allConnections = get(connections);
    const status = get(connectionStatus);
    
    return allConnections.map(conn => ({
      ...conn,
      status: status[conn.id] || 'unknown'
    }));
  },

  /**
   * Clear connection errors for a platform
   */
  clearErrors(platform?: string): void {
    if (platform) {
      connectionErrors.update(errors => errors.filter(e => e.platform !== platform));
    } else {
      connectionErrors.set([]);
    }
  },

  /**
   * Ensure backup/secondary Panorama connection exists
   * In Tauri mode, uses PA-GEN's secondary panorama role
   */
  async ensureBackupPanoramaConnection(): Promise<string | null> {
    console.log('[ensureBackupPanoramaConnection] Starting...');

    try {
      // Use PA-GEN in Tauri mode
      if (isTauri()) {
        await ensurePaGenInitialized();

        // Check for secondary panorama role
        const secondaryPanorama = pagenState.secondaryPanorama;
        if (secondaryPanorama) {
          console.log('[ensureBackupPanoramaConnection] Found PA-GEN secondary panorama:', secondaryPanorama.id);
          return secondaryPanorama.id;
        }

        // If no secondary is set, try to find another panorama that isn't the primary
        const primaryId = pagenState.connectionRoles.primary_panorama;
        const panoramaConnections = pagenState.panoramaConnections;
        const backupConn = panoramaConnections.find(c => c.id !== primaryId);

        if (backupConn) {
          console.log('[ensureBackupPanoramaConnection] Found alternate panorama:', backupConn.id);
          return backupConn.id;
        }

        console.warn('[ensureBackupPanoramaConnection] No backup Panorama connection found');
        return null;
      }

      // Original implementation - placeholder for non-Tauri mode
      console.warn('[ensureBackupPanoramaConnection] Not implemented for non-Tauri mode');
      return null;
    } catch (error) {
      console.error('[ensureBackupPanoramaConnection] Error:', error);
      return null;
    }
  },

  /**
   * Get access to the underlying PA-GEN state for advanced operations
   * Only available in Tauri mode
   */
  getPaGenState() {
    if (!isTauri()) {
      console.warn('[ConnectionService] PA-GEN is only available in Tauri mode');
      return null;
    }
    return pagenState;
  },

  /**
   * Check if PA-GEN (Connection Manager) is available and initialized
   */
  async isPaGenAvailable(): Promise<boolean> {
    if (!isTauri()) return false;
    await ensurePaGenInitialized();
    return pagenInitialized;
  }
};

// ============================================================================
// PA-GEN Re-exports for convenience
// ============================================================================

// Re-export PA-GEN state and types for features that need direct access
export { pagenState } from '$lib/state/pagen.svelte';
export type {
  SavedConnection,
  ConnectionSummary,
  DeviceType,
  SslMode,
  HealthStatus,
  ConnectionRole,
  ConnectionRoles,
  PaGenInput,
  PaGenResult,
  ConnectivityResult,
  ConnectionGroup,
} from '$lib/state/pagen.svelte';

// ============================================================================
// Exports
// ============================================================================

export default connectionService;
