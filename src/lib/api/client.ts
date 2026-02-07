/**
 * =============================================================================
 * API Client for PA-TACENG (Tauri Desktop App)
 * =============================================================================
 *
 * Simplified API client that wraps Tauri commands for desktop app usage.
 * Unlike the web-server version, this doesn't use HTTP - it uses Tauri's
 * command invocation system directly.
 */

import { invoke } from '@tauri-apps/api/core';
import { executeRestCall, isRestPath } from '$lib/api/cntrl-router';

// =============================================================================
// Type Definitions
// =============================================================================

export interface ApiError {
  error: string;
  status?: number;
  code?: string;
  details?: Record<string, unknown>;
}

export interface ApiResponse<T> {
  data?: T;
  error?: ApiError;
  success: boolean;
}

// =============================================================================
// Environment Detection
// =============================================================================

/**
 * Check if running in Tauri environment
 */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI__' in window;
}

/**
 * Check if running in browser (non-Tauri)
 */
export function isBrowser(): boolean {
  return typeof window !== 'undefined' && !('__TAURI__' in window);
}

// =============================================================================
// API Client Class
// =============================================================================

class ApiClient {
  /**
   * Invoke a Tauri command.
   *
   * If `command` is a REST-style path (starts with `/api/`), it is routed
   * through the CNTRL routing adapter which resolves it to the real
   * `cntrl_*` Tauri command. See `src/lib/api/cntrl-router.ts` and
   * `docs/cntrl-routing-map.md`.
   */
  async invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    if (isRestPath(command)) {
      // REST-style path — resolve via the adapter (which calls invoke itself).
      return executeRestCall<T>(command, 'get', args);
    }
    if (!isTauri()) {
      throw new Error('Tauri commands are only available in the desktop app');
    }
    return invoke<T>(command, args);
  }

  /**
   * Generic GET-like operation. Pass either a registered Tauri command name
   * (e.g. `'cntrl_get_security_rules'`) or a REST-style path the routing
   * adapter handles (e.g. `'/api/pa/system-info'`).
   */
  async get<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    if (isRestPath(command)) {
      return executeRestCall<T>(command, 'get', args);
    }
    return this.invoke<T>(command, args);
  }

  /**
   * Generic POST-like operation (invokes a Tauri command or REST route).
   */
  async post<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    if (isRestPath(command)) {
      return executeRestCall<T>(command, 'post', args);
    }
    return this.invoke<T>(command, args);
  }

  /**
   * Generic PUT-like operation (invokes a Tauri command or REST route).
   */
  async put<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    if (isRestPath(command)) {
      return executeRestCall<T>(command, 'put', args);
    }
    return this.invoke<T>(command, args);
  }

  /**
   * Generic DELETE-like operation (invokes a Tauri command or REST route).
   */
  async delete<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    if (isRestPath(command)) {
      return executeRestCall<T>(command, 'delete', args);
    }
    return this.invoke<T>(command, args);
  }
}

// =============================================================================
// Singleton Export
// =============================================================================

export const apiClient = new ApiClient();

// =============================================================================
// Convenience Functions
// =============================================================================

/**
 * Wrapper for Tauri command invocation with error handling
 */
export async function apiCall<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T> {
  // REST-style paths route through the CNTRL adapter (see cntrl-router.ts).
  if (isRestPath(command)) {
    return executeRestCall<T>(command, 'get', args);
  }
  if (!isTauri()) {
    throw new Error(`Tauri command '${command}' is only available in the desktop app`);
  }

  try {
    return await invoke<T>(command, args);
  } catch (error) {
    console.error(`API call failed for command '${command}':`, error);
    throw error;
  }
}

/**
 * Wrapper with result/error handling
 */
export async function apiCallSafe<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<ApiResponse<T>> {
  try {
    const data = await apiCall<T>(command, args);
    return { data, success: true };
  } catch (error) {
    return {
      success: false,
      error: {
        error: error instanceof Error ? error.message : String(error),
      },
    };
  }
}

/**
 * API call with automatic retry for transient failures
 */
export async function apiCallWithRetry<T>(
  command: string,
  args?: Record<string, unknown>,
  options: {
    maxRetries?: number;
    initialDelay?: number;
    maxDelay?: number;
    retryOn?: (error: unknown) => boolean;
  } = {}
): Promise<T> {
  // Validate options
  const maxRetries = Math.max(0, Math.min(options.maxRetries ?? 3, 10));
  const initialDelay = Math.max(100, Math.min(options.initialDelay ?? 1000, 60000));
  const maxDelay = Math.max(initialDelay, Math.min(options.maxDelay ?? 10000, 300000));
  const retryOn = options.retryOn ?? isRetryableError;

  // Validate command
  if (!command || typeof command !== 'string' || command.trim().length === 0) {
    throw new Error('Command name is required');
  }

  let lastError: unknown;

  for (let attempt = 0; attempt <= maxRetries; attempt++) {
    try {
      return await apiCall<T>(command, args);
    } catch (error) {
      lastError = error;

      // Don't retry if it's not a retryable error
      if (!retryOn(error)) {
        throw error;
      }

      // Don't wait after the last attempt
      if (attempt < maxRetries) {
        const delay = Math.min(initialDelay * Math.pow(2, attempt), maxDelay);
        // Add jitter (±25%)
        const jitteredDelay = delay * (0.75 + Math.random() * 0.5);
        console.warn(
          `API call '${command}' failed (attempt ${attempt + 1}/${maxRetries + 1}), retrying in ${Math.round(jitteredDelay)}ms...`
        );
        await new Promise(resolve => setTimeout(resolve, jitteredDelay));
      }
    }
  }

  throw lastError;
}

/**
 * Check if an error is retryable (network issues, timeouts, server errors)
 */
function isRetryableError(error: unknown): boolean {
  if (!(error instanceof Error)) return false;

  const message = error.message.toLowerCase();
  return (
    message.includes('network') ||
    message.includes('timeout') ||
    message.includes('connection') ||
    message.includes('econnreset') ||
    message.includes('econnrefused') ||
    message.includes('socket') ||
    message.includes('unavailable') ||
    message.includes('503') ||
    message.includes('502') ||
    message.includes('504')
  );
}

// =============================================================================
// Circuit Breaker
// =============================================================================

type CircuitState = 'closed' | 'open' | 'half-open';

interface CircuitBreakerConfig {
  failureThreshold: number;
  resetTimeout: number;
  halfOpenRequests: number;
}

/**
 * Circuit breaker to prevent cascading failures
 */
class CircuitBreaker {
  private state: CircuitState = 'closed';
  private failures = 0;
  private lastFailureTime = 0;
  private halfOpenAttempts = 0;

  constructor(private config: CircuitBreakerConfig) {}

  /**
   * Check if request should be allowed
   */
  canRequest(): boolean {
    if (this.state === 'closed') {
      return true;
    }

    if (this.state === 'open') {
      // Check if reset timeout has passed
      if (Date.now() - this.lastFailureTime >= this.config.resetTimeout) {
        this.state = 'half-open';
        this.halfOpenAttempts = 0;
        return true;
      }
      return false;
    }

    // Half-open state - allow limited requests
    return this.halfOpenAttempts < this.config.halfOpenRequests;
  }

  /**
   * Record a successful request
   */
  recordSuccess(): void {
    if (this.state === 'half-open') {
      this.halfOpenAttempts++;
      if (this.halfOpenAttempts >= this.config.halfOpenRequests) {
        this.reset();
      }
    } else {
      this.failures = 0;
    }
  }

  /**
   * Record a failed request
   */
  recordFailure(): void {
    this.failures++;
    this.lastFailureTime = Date.now();

    if (this.state === 'half-open') {
      this.state = 'open';
    } else if (this.failures >= this.config.failureThreshold) {
      this.state = 'open';
    }
  }

  /**
   * Reset the circuit breaker
   */
  reset(): void {
    this.state = 'closed';
    this.failures = 0;
    this.halfOpenAttempts = 0;
  }

  /**
   * Get current state
   */
  getState(): CircuitState {
    return this.state;
  }

  /**
   * Get time until circuit can be tried again (ms)
   */
  getTimeUntilRetry(): number {
    if (this.state !== 'open') return 0;
    return Math.max(0, this.config.resetTimeout - (Date.now() - this.lastFailureTime));
  }
}

// Global circuit breakers per command category
const circuitBreakers = new Map<string, CircuitBreaker>();

/**
 * Get or create circuit breaker for a command
 */
function getCircuitBreaker(command: string): CircuitBreaker {
  // Group commands by prefix for shared circuit breakers
  const category = command.split('_')[0] || 'default';

  if (!circuitBreakers.has(category)) {
    circuitBreakers.set(category, new CircuitBreaker({
      failureThreshold: 5,
      resetTimeout: 30000, // 30 seconds
      halfOpenRequests: 2,
    }));
  }

  return circuitBreakers.get(category)!;
}

/**
 * API call with circuit breaker protection
 */
export async function apiCallWithCircuitBreaker<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T> {
  const breaker = getCircuitBreaker(command);

  if (!breaker.canRequest()) {
    const waitTime = breaker.getTimeUntilRetry();
    throw new Error(
      `Circuit breaker open for '${command}'. Retry in ${Math.ceil(waitTime / 1000)}s.`
    );
  }

  try {
    const result = await apiCall<T>(command, args);
    breaker.recordSuccess();
    return result;
  } catch (error) {
    if (isRetryableError(error)) {
      breaker.recordFailure();
    }
    throw error;
  }
}

/**
 * Reset circuit breaker for a command category
 */
export function resetCircuitBreaker(command: string): void {
  const category = command.split('_')[0] || 'default';
  circuitBreakers.get(category)?.reset();
}

/**
 * Get circuit breaker status for monitoring
 */
export function getCircuitBreakerStatus(): Record<string, { state: CircuitState; timeUntilRetry: number }> {
  const status: Record<string, { state: CircuitState; timeUntilRetry: number }> = {};
  for (const [category, breaker] of circuitBreakers) {
    status[category] = {
      state: breaker.getState(),
      timeUntilRetry: breaker.getTimeUntilRetry(),
    };
  }
  return status;
}

// =============================================================================
// Admin API (stubs for compatibility)
// =============================================================================

/**
 * Admin API client for administrative operations
 * In the desktop app, these operations are handled via Tauri commands
 */
export const adminApi = {
  /**
   * List API keys configured in the system
   */
  async listApiKeys(): Promise<any[]> {
    if (!isTauri()) {
      return [];
    }
    try {
      return await invoke<any[]>('pagen_list_connections', {});
    } catch (error) {
      console.warn('Failed to list API keys:', error);
      return [];
    }
  },

  /**
   * Get system health status
   */
  async getHealth(): Promise<any> {
    return { status: 'ok' };
  },
};

// =============================================================================
// Auth API (stubs for compatibility)
// =============================================================================

/**
 * Auth API client for authentication operations
 * In the desktop app, authentication is handled by Tauri/OS
 */
export const authApi = {
  /**
   * Get the current user
   * In Tauri mode, returns a default admin user
   */
  async getCurrentUser(): Promise<any> {
    return {
      id: 'tauri-user',
      email: 'admin@localhost',
      username: 'admin',
      is_admin: true,
      is_elevated: true,
      password_change_required: false,
      platform_access: {
        pa_cntrl: true,
        ise_cntrl: true,
        catalyst_cntrl: true,
        mist_cntrl: true,
        cntrl_omni: true,
        aaron_cntrl: true,
      },
    };
  },

  /**
   * Check if user is authenticated
   */
  async isAuthenticated(): Promise<boolean> {
    return true;
  },

  /**
   * Logout (no-op in Tauri)
   */
  async logout(): Promise<void> {
    // No-op in Tauri
  },
};

// =============================================================================
// Re-exports for compatibility
// =============================================================================

export type { ApiClient };
