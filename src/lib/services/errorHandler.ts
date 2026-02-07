/**
 * VERTEX Error Handler Service
 *
 * Centralized error handling with categorization, recovery strategies,
 * and user-friendly error messages.
 */

import { logger } from './logger';
import { addToast } from '$lib/stores/toasts';

// ============================================================================
// Error Types
// ============================================================================

export enum ErrorCategory {
  Network = 'network',
  Authentication = 'authentication',
  Authorization = 'authorization',
  Validation = 'validation',
  Database = 'database',
  SSH = 'ssh',
  API = 'api',
  FileSystem = 'filesystem',
  Configuration = 'configuration',
  RateLimit = 'ratelimit',
  Timeout = 'timeout',
  Unknown = 'unknown',
}

export enum ErrorSeverity {
  Critical = 'critical',
  High = 'high',
  Medium = 'medium',
  Low = 'low',
}

export enum RecoveryStrategy {
  Retry = 'retry',
  Fallback = 'fallback',
  Notify = 'notify',
  Redirect = 'redirect',
  Ignore = 'ignore',
  Escalate = 'escalate',
}

export interface AppError {
  id: string;
  message: string;
  category: ErrorCategory;
  severity: ErrorSeverity;
  originalError?: unknown;
  context?: Record<string, unknown>;
  timestamp: Date;
  recoveryStrategy: RecoveryStrategy;
  userMessage: string;
  retryable: boolean;
  retryCount?: number;
  maxRetries?: number;
}

// ============================================================================
// Error Classification
// ============================================================================

const ERROR_PATTERNS: Array<{
  pattern: RegExp | string;
  category: ErrorCategory;
  severity: ErrorSeverity;
  recoveryStrategy: RecoveryStrategy;
  userMessage: string;
  retryable: boolean;
}> = [
  // Network errors
  {
    pattern: /network|fetch|connection refused|econnrefused|enotfound/i,
    category: ErrorCategory.Network,
    severity: ErrorSeverity.High,
    recoveryStrategy: RecoveryStrategy.Retry,
    userMessage: 'Network connection failed. Please check your connection.',
    retryable: true,
  },
  {
    pattern: /timeout|etimedout|socket hang up/i,
    category: ErrorCategory.Timeout,
    severity: ErrorSeverity.Medium,
    recoveryStrategy: RecoveryStrategy.Retry,
    userMessage: 'Request timed out. Please try again.',
    retryable: true,
  },
  // Authentication errors
  {
    pattern: /unauthorized|401|invalid credentials|authentication failed/i,
    category: ErrorCategory.Authentication,
    severity: ErrorSeverity.High,
    recoveryStrategy: RecoveryStrategy.Redirect,
    userMessage: 'Authentication failed. Please check your credentials.',
    retryable: false,
  },
  {
    pattern: /forbidden|403|access denied|permission denied/i,
    category: ErrorCategory.Authorization,
    severity: ErrorSeverity.High,
    recoveryStrategy: RecoveryStrategy.Notify,
    userMessage: 'Access denied. You do not have permission for this action.',
    retryable: false,
  },
  // Validation errors
  {
    pattern: /validation|invalid|required field|must be/i,
    category: ErrorCategory.Validation,
    severity: ErrorSeverity.Low,
    recoveryStrategy: RecoveryStrategy.Notify,
    userMessage: 'Please check your input and try again.',
    retryable: false,
  },
  // Database errors
  {
    pattern: /database|sqlite|sqlx|query failed|constraint/i,
    category: ErrorCategory.Database,
    severity: ErrorSeverity.High,
    recoveryStrategy: RecoveryStrategy.Escalate,
    userMessage: 'Database error occurred. Please try again later.',
    retryable: true,
  },
  // SSH errors
  {
    pattern: /ssh|handshake|host key|channel/i,
    category: ErrorCategory.SSH,
    severity: ErrorSeverity.Medium,
    recoveryStrategy: RecoveryStrategy.Retry,
    userMessage: 'SSH connection failed. Please verify the connection settings.',
    retryable: true,
  },
  // Rate limit errors
  {
    pattern: /rate limit|too many requests|429/i,
    category: ErrorCategory.RateLimit,
    severity: ErrorSeverity.Medium,
    recoveryStrategy: RecoveryStrategy.Retry,
    userMessage: 'Too many requests. Please wait a moment before trying again.',
    retryable: true,
  },
  // API errors
  {
    pattern: /api|500|internal server error/i,
    category: ErrorCategory.API,
    severity: ErrorSeverity.High,
    recoveryStrategy: RecoveryStrategy.Retry,
    userMessage: 'Server error occurred. Please try again.',
    retryable: true,
  },
];

// ============================================================================
// Error Handler State
// ============================================================================

interface ErrorHandlerState {
  errors: AppError[];
  maxStoredErrors: number;
  globalErrorHandler?: (error: AppError) => void;
}

const state: ErrorHandlerState = {
  errors: [],
  maxStoredErrors: 100,
};

// ============================================================================
// Core Functions
// ============================================================================

/**
 * Generate a unique error ID
 */
function generateErrorId(): string {
  return `err_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * Classify an error based on patterns
 */
function classifyError(error: unknown): {
  category: ErrorCategory;
  severity: ErrorSeverity;
  recoveryStrategy: RecoveryStrategy;
  userMessage: string;
  retryable: boolean;
} {
  const errorMessage = error instanceof Error ? error.message : String(error);

  for (const pattern of ERROR_PATTERNS) {
    const regex = pattern.pattern instanceof RegExp
      ? pattern.pattern
      : new RegExp(pattern.pattern, 'i');

    if (regex.test(errorMessage)) {
      return {
        category: pattern.category,
        severity: pattern.severity,
        recoveryStrategy: pattern.recoveryStrategy,
        userMessage: pattern.userMessage,
        retryable: pattern.retryable,
      };
    }
  }

  // Default classification
  return {
    category: ErrorCategory.Unknown,
    severity: ErrorSeverity.Medium,
    recoveryStrategy: RecoveryStrategy.Notify,
    userMessage: 'An unexpected error occurred. Please try again.',
    retryable: false,
  };
}

/**
 * Handle an error with full processing
 */
export function handleError(
  error: unknown,
  context?: Record<string, unknown>,
  options?: {
    silent?: boolean;
    showToast?: boolean;
    customMessage?: string;
  }
): AppError {
  const classification = classifyError(error);
  const errorMessage = error instanceof Error ? error.message : String(error);

  const appError: AppError = {
    id: generateErrorId(),
    message: errorMessage,
    category: classification.category,
    severity: classification.severity,
    originalError: error,
    context,
    timestamp: new Date(),
    recoveryStrategy: classification.recoveryStrategy,
    userMessage: options?.customMessage || classification.userMessage,
    retryable: classification.retryable,
    retryCount: 0,
    maxRetries: classification.retryable ? 3 : 0,
  };

  // Store error
  state.errors.unshift(appError);
  if (state.errors.length > state.maxStoredErrors) {
    state.errors.pop();
  }

  // Log error
  if (!options?.silent) {
    const logMethod = appError.severity === ErrorSeverity.Critical ||
                      appError.severity === ErrorSeverity.High
      ? 'error'
      : 'warn';

    logger[logMethod](
      `[${appError.category}] ${appError.message}`,
      { errorId: appError.id, context },
      'ErrorHandler'
    );
  }

  // Show toast notification
  if (options?.showToast !== false) {
    const toastType = appError.severity === ErrorSeverity.Critical ||
                      appError.severity === ErrorSeverity.High
      ? 'error'
      : 'warning';

    addToast({
      type: toastType,
      title: getCategoryTitle(appError.category),
      message: appError.userMessage,
      duration: appError.severity === ErrorSeverity.Critical ? 0 : 5000,
    });
  }

  // Call global handler if set
  if (state.globalErrorHandler) {
    state.globalErrorHandler(appError);
  }

  return appError;
}

/**
 * Get a user-friendly title for an error category
 */
function getCategoryTitle(category: ErrorCategory): string {
  const titles: Record<ErrorCategory, string> = {
    [ErrorCategory.Network]: 'Connection Error',
    [ErrorCategory.Authentication]: 'Authentication Error',
    [ErrorCategory.Authorization]: 'Access Denied',
    [ErrorCategory.Validation]: 'Validation Error',
    [ErrorCategory.Database]: 'Database Error',
    [ErrorCategory.SSH]: 'SSH Error',
    [ErrorCategory.API]: 'Server Error',
    [ErrorCategory.FileSystem]: 'File System Error',
    [ErrorCategory.Configuration]: 'Configuration Error',
    [ErrorCategory.RateLimit]: 'Rate Limited',
    [ErrorCategory.Timeout]: 'Request Timeout',
    [ErrorCategory.Unknown]: 'Error',
  };
  return titles[category];
}

/**
 * Create an error handler for a specific context
 */
export function createErrorHandler(contextName: string) {
  return (error: unknown, additionalContext?: Record<string, unknown>) => {
    return handleError(error, { source: contextName, ...additionalContext });
  };
}

/**
 * Wrap an async function with error handling
 */
export function withErrorHandling<T extends (...args: any[]) => Promise<any>>(
  fn: T,
  context?: string
): T {
  return (async (...args: Parameters<T>): Promise<Awaited<ReturnType<T>>> => {
    try {
      return await fn(...args);
    } catch (error) {
      handleError(error, { source: context, args });
      throw error;
    }
  }) as T;
}

/**
 * Set a global error handler callback
 */
export function setGlobalErrorHandler(handler: (error: AppError) => void): void {
  state.globalErrorHandler = handler;
}

/**
 * Get all stored errors
 */
export function getErrors(): AppError[] {
  return [...state.errors];
}

/**
 * Get errors by category
 */
export function getErrorsByCategory(category: ErrorCategory): AppError[] {
  return state.errors.filter(e => e.category === category);
}

/**
 * Get errors by severity
 */
export function getErrorsBySeverity(severity: ErrorSeverity): AppError[] {
  return state.errors.filter(e => e.severity === severity);
}

/**
 * Clear all stored errors
 */
export function clearErrors(): void {
  state.errors = [];
  logger.info('Error history cleared', {}, 'ErrorHandler');
}

/**
 * Clear errors older than a specified time
 */
export function clearOldErrors(maxAgeMs: number): number {
  const cutoff = Date.now() - maxAgeMs;
  const originalLength = state.errors.length;
  state.errors = state.errors.filter(e => e.timestamp.getTime() > cutoff);
  return originalLength - state.errors.length;
}

/**
 * Check if an error is retryable and increment retry count
 */
export function canRetry(error: AppError): boolean {
  if (!error.retryable || error.retryCount === undefined || error.maxRetries === undefined) {
    return false;
  }
  return error.retryCount < error.maxRetries;
}

/**
 * Increment retry count for an error
 */
export function incrementRetry(error: AppError): void {
  if (error.retryCount !== undefined) {
    error.retryCount++;
  }
}

/**
 * Format error for display
 */
export function formatError(error: AppError): string {
  return `[${error.category.toUpperCase()}] ${error.userMessage}`;
}

/**
 * Export error history for debugging
 */
export function exportErrors(): string {
  return JSON.stringify(state.errors, null, 2);
}

export default {
  handleError,
  createErrorHandler,
  withErrorHandling,
  setGlobalErrorHandler,
  getErrors,
  getErrorsByCategory,
  getErrorsBySeverity,
  clearErrors,
  clearOldErrors,
  canRetry,
  incrementRetry,
  formatError,
  exportErrors,
  ErrorCategory,
  ErrorSeverity,
  RecoveryStrategy,
};
