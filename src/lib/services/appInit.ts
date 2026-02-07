/**
 * VERTEX Application Initializer
 *
 * Coordinates startup of all application services in the correct order.
 * Provides a single entry point for application initialization.
 */

import { logger } from './logger';
import { loadConfig, getConfig } from './config';
import { initKeyboardShortcuts } from './keyboard';
import { setAuditUser, logAuditEvent, AuditEventType } from './audit';
import { initNetworkMonitor } from './networkMonitor';
import { setGlobalErrorHandler, handleError } from './errorHandler';
import { authApi } from '$lib/api/client';
import { mark, measure, logMemoryUsage } from '$lib/utils/performance';

// ============================================================================
// Types
// ============================================================================

export interface InitOptions {
  skipConfig?: boolean;
  skipKeyboard?: boolean;
  skipNetworkMonitor?: boolean;
  skipAudit?: boolean;
  debug?: boolean;
}

export interface InitResult {
  success: boolean;
  duration: number;
  errors: string[];
  warnings: string[];
}

// ============================================================================
// State
// ============================================================================

let initialized = false;
let initPromise: Promise<InitResult> | null = null;

// ============================================================================
// Initialization
// ============================================================================

/**
 * Initialize all application services
 */
export async function initializeApp(options: InitOptions = {}): Promise<InitResult> {
  // Prevent double initialization
  if (initPromise) {
    return initPromise;
  }

  initPromise = doInitialize(options);
  return initPromise;
}

async function doInitialize(options: InitOptions): Promise<InitResult> {
  const errors: string[] = [];
  const warnings: string[] = [];

  mark('app-init-start');
  logger.info('Application initialization started', { options }, 'AppInit');

  try {
    // 1. Load configuration
    if (!options.skipConfig) {
      mark('config-load-start');
      try {
        await loadConfig();
        mark('config-load-end');
        measure('config-load', 'config-load-start', 'config-load-end');
        logger.debug('Configuration loaded', {}, 'AppInit');
      } catch (error) {
        warnings.push('Failed to load configuration, using defaults');
        logger.warn('Configuration load failed', { error }, 'AppInit');
      }
    }

    // 2. Set up global error handler
    setGlobalErrorHandler((appError) => {
      // Log critical errors to audit
      if (appError.severity === 'critical' || appError.severity === 'high') {
        logAuditEvent(AuditEventType.ErrorOccurred, appError.message, {
          details: {
            category: appError.category,
            severity: appError.severity,
          },
          success: false,
          errorMessage: appError.message,
        }).catch(() => {
          // Ignore audit failures in error handler
        });
      }
    });

    // 3. Get current user and set up audit context
    if (!options.skipAudit) {
      mark('auth-check-start');
      try {
        const user = await authApi.getCurrentUser();
        setAuditUser({ id: user.id, email: user.email });
        mark('auth-check-end');
        measure('auth-check', 'auth-check-start', 'auth-check-end');
        logger.debug('User context established', { userId: user.id }, 'AppInit');
      } catch (error) {
        warnings.push('Failed to get current user');
        logger.warn('User context setup failed', { error }, 'AppInit');
      }
    }

    // 4. Initialize keyboard shortcuts
    if (!options.skipKeyboard) {
      mark('keyboard-init-start');
      try {
        initKeyboardShortcuts();
        mark('keyboard-init-end');
        measure('keyboard-init', 'keyboard-init-start', 'keyboard-init-end');
        logger.debug('Keyboard shortcuts initialized', {}, 'AppInit');
      } catch (error) {
        warnings.push('Failed to initialize keyboard shortcuts');
        logger.warn('Keyboard init failed', { error }, 'AppInit');
      }
    }

    // 5. Initialize network monitor
    if (!options.skipNetworkMonitor) {
      mark('network-monitor-start');
      try {
        const config = getConfig();
        initNetworkMonitor({
          checkInterval: config.network.defaultTimeout * 2,
          timeout: config.network.defaultTimeout,
          enabled: true,
        });
        mark('network-monitor-end');
        measure('network-monitor', 'network-monitor-start', 'network-monitor-end');
        logger.debug('Network monitor initialized', {}, 'AppInit');
      } catch (error) {
        warnings.push('Failed to initialize network monitor');
        logger.warn('Network monitor init failed', { error }, 'AppInit');
      }
    }

    // 6. Log application start event
    if (!options.skipAudit) {
      try {
        await logAuditEvent(AuditEventType.ApplicationStarted, 'VERTEX application started', {
          details: {
            version: getConfig().app.version,
            environment: getConfig().app.environment,
          },
        });
      } catch (error) {
        // Non-critical, ignore
      }
    }

    // Complete
    initialized = true;
    mark('app-init-end');
    const initMeasure = measure('app-init', 'app-init-start', 'app-init-end');

    if (options.debug) {
      logMemoryUsage('AppInit');
    }

    logger.info(
      `Application initialized in ${initMeasure?.duration.toFixed(2)}ms`,
      { warnings: warnings.length, errors: errors.length },
      'AppInit'
    );

    return {
      success: errors.length === 0,
      duration: initMeasure?.duration || 0,
      errors,
      warnings,
    };
  } catch (error) {
    const errorMessage = error instanceof Error ? error.message : 'Unknown error';
    errors.push(errorMessage);
    logger.error('Application initialization failed', error, 'AppInit');

    return {
      success: false,
      duration: performance.now(),
      errors,
      warnings,
    };
  }
}

/**
 * Check if application is initialized
 */
export function isInitialized(): boolean {
  return initialized;
}

/**
 * Wait for initialization to complete
 */
export async function waitForInit(): Promise<InitResult> {
  if (initPromise) {
    return initPromise;
  }
  return initializeApp();
}

/**
 * Reset initialization state (for testing)
 */
export function resetInit(): void {
  initialized = false;
  initPromise = null;
}

// ============================================================================
// Shutdown
// ============================================================================

/**
 * Gracefully shutdown the application
 */
export async function shutdownApp(): Promise<void> {
  logger.info('Application shutdown initiated', {}, 'AppInit');

  try {
    // Log shutdown event
    await logAuditEvent(AuditEventType.ApplicationStopped, 'VERTEX application stopped');
  } catch {
    // Ignore audit failures during shutdown
  }

  // Reset state
  initialized = false;
  initPromise = null;

  logger.info('Application shutdown complete', {}, 'AppInit');
}

export default {
  initializeApp,
  isInitialized,
  waitForInit,
  resetInit,
  shutdownApp,
};
