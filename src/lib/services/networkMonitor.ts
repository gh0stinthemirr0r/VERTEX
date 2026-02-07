/**
 * VERTEX Network Monitor Service
 *
 * Monitors network connections, tracks health metrics,
 * and provides real-time status updates.
 */

import { logger } from './logger';
import { apiCall, apiCallSafe } from '$lib/api/client';

// ============================================================================
// Types
// ============================================================================

export enum ConnectionStatus {
  Unknown = 'unknown',
  Connecting = 'connecting',
  Connected = 'connected',
  Disconnected = 'disconnected',
  Error = 'error',
  Timeout = 'timeout',
}

export interface ConnectionHealth {
  connectionId: string;
  name: string;
  hostname: string;
  status: ConnectionStatus;
  latencyMs: number | null;
  lastCheck: Date;
  lastSuccess: Date | null;
  consecutiveFailures: number;
  totalChecks: number;
  successRate: number;
  errorMessage?: string;
}

export interface NetworkMetrics {
  totalConnections: number;
  healthyConnections: number;
  unhealthyConnections: number;
  averageLatency: number;
  overallHealthPercent: number;
  lastUpdated: Date;
}

export interface MonitorConfig {
  checkInterval: number; // ms
  timeout: number; // ms
  maxConsecutiveFailures: number;
  enabled: boolean;
}

// ============================================================================
// State
// ============================================================================

interface MonitorState {
  health: Map<string, ConnectionHealth>;
  config: MonitorConfig;
  intervalId: number | null;
  listeners: Set<(health: Map<string, ConnectionHealth>) => void>;
  isRunning: boolean;
}

const state: MonitorState = {
  health: new Map(),
  config: {
    checkInterval: 60000, // 1 minute
    timeout: 10000, // 10 seconds
    maxConsecutiveFailures: 3,
    enabled: true,
  },
  intervalId: null,
  listeners: new Set(),
  isRunning: false,
};

// ============================================================================
// Core Functions
// ============================================================================

/**
 * Initialize the network monitor
 */
export function initNetworkMonitor(config?: Partial<MonitorConfig>): void {
  if (config) {
    state.config = { ...state.config, ...config };
  }

  if (state.config.enabled && !state.isRunning) {
    startMonitoring();
  }

  logger.info('Network monitor initialized', { config: state.config }, 'NetworkMonitor');
}

/**
 * Start monitoring connections
 */
export function startMonitoring(): void {
  if (state.isRunning) {
    logger.warn('Network monitor already running', {}, 'NetworkMonitor');
    return;
  }

  state.isRunning = true;

  // Run initial check
  checkAllConnections();

  // Set up interval
  state.intervalId = window.setInterval(() => {
    checkAllConnections();
  }, state.config.checkInterval);

  logger.info('Network monitoring started', { interval: state.config.checkInterval }, 'NetworkMonitor');
}

/**
 * Stop monitoring connections
 */
export function stopMonitoring(): void {
  if (state.intervalId !== null) {
    clearInterval(state.intervalId);
    state.intervalId = null;
  }

  state.isRunning = false;
  logger.info('Network monitoring stopped', {}, 'NetworkMonitor');
}

/**
 * Check all registered connections
 */
async function checkAllConnections(): Promise<void> {
  try {
    // Get all connections from backend
    const connections = await apiCallSafe<any[]>('get_all_connections');

    if (!connections.success || !connections.data) {
      return;
    }

    // Check each connection
    const checkPromises = connections.data.map(conn => checkConnection(conn));
    await Promise.allSettled(checkPromises);

    // Notify listeners
    notifyListeners();
  } catch (error) {
    logger.error('Failed to check connections', error, 'NetworkMonitor');
  }
}

/**
 * Check a single connection's health
 */
async function checkConnection(connection: {
  id: string;
  name: string;
  hostname: string;
  port?: number;
}): Promise<ConnectionHealth> {
  const startTime = Date.now();
  let health = state.health.get(connection.id);

  // Initialize health record if needed
  if (!health) {
    health = {
      connectionId: connection.id,
      name: connection.name,
      hostname: connection.hostname,
      status: ConnectionStatus.Unknown,
      latencyMs: null,
      lastCheck: new Date(),
      lastSuccess: null,
      consecutiveFailures: 0,
      totalChecks: 0,
      successRate: 0,
    };
  }

  health.status = ConnectionStatus.Connecting;
  health.lastCheck = new Date();
  health.totalChecks++;

  try {
    // Attempt to test connection
    const result = await Promise.race([
      apiCall<boolean>('test_connection', { connection_id: connection.id }),
      new Promise<never>((_, reject) =>
        setTimeout(() => reject(new Error('Timeout')), state.config.timeout)
      ),
    ]);

    const latency = Date.now() - startTime;

    if (result) {
      health.status = ConnectionStatus.Connected;
      health.latencyMs = latency;
      health.lastSuccess = new Date();
      health.consecutiveFailures = 0;
      health.errorMessage = undefined;
    } else {
      throw new Error('Connection test returned false');
    }
  } catch (error) {
    const latency = Date.now() - startTime;
    health.latencyMs = latency;
    health.consecutiveFailures++;

    if (error instanceof Error && error.message === 'Timeout') {
      health.status = ConnectionStatus.Timeout;
      health.errorMessage = `Connection timed out after ${state.config.timeout}ms`;
    } else {
      health.status = ConnectionStatus.Error;
      health.errorMessage = error instanceof Error ? error.message : 'Unknown error';
    }

    // Log if consecutive failures exceed threshold
    if (health.consecutiveFailures >= state.config.maxConsecutiveFailures) {
      logger.warn(
        `Connection ${connection.name} has failed ${health.consecutiveFailures} consecutive times`,
        { connectionId: connection.id, error: health.errorMessage },
        'NetworkMonitor'
      );
    }
  }

  // Calculate success rate
  const successfulChecks = health.lastSuccess
    ? Math.max(0, health.totalChecks - health.consecutiveFailures)
    : 0;
  health.successRate = health.totalChecks > 0
    ? (successfulChecks / health.totalChecks) * 100
    : 0;

  state.health.set(connection.id, health);
  return health;
}

/**
 * Manually check a specific connection
 */
export async function checkConnectionHealth(connectionId: string): Promise<ConnectionHealth | null> {
  try {
    const connection = await apiCall<any>('get_connection', { id: connectionId });

    if (connection) {
      const health = await checkConnection({
        id: connection.id,
        name: connection.name,
        hostname: connection.hostname,
        port: connection.port,
      });

      notifyListeners();
      return health;
    }
  } catch (error) {
    logger.error('Failed to check connection health', error, 'NetworkMonitor');
  }

  return null;
}

// ============================================================================
// Query Functions
// ============================================================================

/**
 * Get health status for all connections
 */
export function getAllConnectionHealth(): ConnectionHealth[] {
  return Array.from(state.health.values());
}

/**
 * Get health status for a specific connection
 */
export function getConnectionHealth(connectionId: string): ConnectionHealth | undefined {
  return state.health.get(connectionId);
}

/**
 * Get connections with errors
 */
export function getUnhealthyConnections(): ConnectionHealth[] {
  return Array.from(state.health.values()).filter(
    h => h.status === ConnectionStatus.Error ||
         h.status === ConnectionStatus.Timeout ||
         h.status === ConnectionStatus.Disconnected
  );
}

/**
 * Get healthy connections
 */
export function getHealthyConnections(): ConnectionHealth[] {
  return Array.from(state.health.values()).filter(
    h => h.status === ConnectionStatus.Connected
  );
}

/**
 * Get network metrics summary
 */
export function getNetworkMetrics(): NetworkMetrics {
  const connections = Array.from(state.health.values());
  const healthy = connections.filter(c => c.status === ConnectionStatus.Connected);
  const latencies = connections
    .filter(c => c.latencyMs !== null)
    .map(c => c.latencyMs as number);

  return {
    totalConnections: connections.length,
    healthyConnections: healthy.length,
    unhealthyConnections: connections.length - healthy.length,
    averageLatency: latencies.length > 0
      ? Math.round(latencies.reduce((a, b) => a + b, 0) / latencies.length)
      : 0,
    overallHealthPercent: connections.length > 0
      ? Math.round((healthy.length / connections.length) * 100)
      : 100,
    lastUpdated: new Date(),
  };
}

/**
 * Check if a connection is healthy
 */
export function isConnectionHealthy(connectionId: string): boolean {
  const health = state.health.get(connectionId);
  return health?.status === ConnectionStatus.Connected;
}

// ============================================================================
// Subscription
// ============================================================================

/**
 * Subscribe to health updates
 */
export function subscribeToHealth(
  callback: (health: Map<string, ConnectionHealth>) => void
): () => void {
  state.listeners.add(callback);
  return () => state.listeners.delete(callback);
}

/**
 * Notify all listeners of health changes
 */
function notifyListeners(): void {
  for (const listener of state.listeners) {
    try {
      listener(state.health);
    } catch (error) {
      logger.error('Health listener error', error, 'NetworkMonitor');
    }
  }
}

// ============================================================================
// Configuration
// ============================================================================

/**
 * Update monitor configuration
 */
export function configureMonitor(config: Partial<MonitorConfig>): void {
  const wasRunning = state.isRunning;

  if (wasRunning) {
    stopMonitoring();
  }

  state.config = { ...state.config, ...config };

  if (wasRunning && state.config.enabled) {
    startMonitoring();
  }

  logger.info('Network monitor reconfigured', { config: state.config }, 'NetworkMonitor');
}

/**
 * Get current monitor configuration
 */
export function getMonitorConfig(): MonitorConfig {
  return { ...state.config };
}

/**
 * Check if monitoring is running
 */
export function isMonitorRunning(): boolean {
  return state.isRunning;
}

// ============================================================================
// Cleanup
// ============================================================================

/**
 * Clear all health data
 */
export function clearHealthData(): void {
  state.health.clear();
  notifyListeners();
  logger.info('Health data cleared', {}, 'NetworkMonitor');
}

/**
 * Remove health data for a specific connection
 */
export function removeConnectionHealth(connectionId: string): void {
  state.health.delete(connectionId);
  notifyListeners();
}

/**
 * Destroy the monitor and clean up
 */
export function destroyMonitor(): void {
  stopMonitoring();
  clearHealthData();
  state.listeners.clear();
  logger.info('Network monitor destroyed', {}, 'NetworkMonitor');
}

export default {
  // Lifecycle
  initNetworkMonitor,
  startMonitoring,
  stopMonitoring,
  destroyMonitor,
  // Health checks
  checkConnectionHealth,
  getAllConnectionHealth,
  getConnectionHealth,
  getUnhealthyConnections,
  getHealthyConnections,
  getNetworkMetrics,
  isConnectionHealthy,
  // Subscription
  subscribeToHealth,
  // Configuration
  configureMonitor,
  getMonitorConfig,
  isMonitorRunning,
  // Cleanup
  clearHealthData,
  removeConnectionHealth,
  // Types
  ConnectionStatus,
};
