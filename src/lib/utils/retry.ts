/**
 * VERTEX Retry Utility
 *
 * Provides retry logic with exponential backoff for API calls
 * and other potentially failing operations.
 */

import { logger } from '$lib/services/logger';

export interface RetryOptions {
  /** Maximum number of retry attempts (default: 3) */
  maxAttempts?: number;
  /** Initial delay in milliseconds (default: 1000) */
  initialDelay?: number;
  /** Maximum delay in milliseconds (default: 30000) */
  maxDelay?: number;
  /** Multiplier for exponential backoff (default: 2) */
  backoffMultiplier?: number;
  /** Whether to add jitter to delays (default: true) */
  jitter?: boolean;
  /** Function to determine if error is retryable (default: all errors) */
  isRetryable?: (error: unknown) => boolean;
  /** Callback called before each retry attempt */
  onRetry?: (attempt: number, error: unknown, delay: number) => void;
  /** Context for logging */
  context?: string;
}

export interface RetryResult<T> {
  success: boolean;
  data?: T;
  error?: unknown;
  attempts: number;
  totalTime: number;
}

const DEFAULT_OPTIONS: Required<Omit<RetryOptions, 'onRetry' | 'context'>> = {
  maxAttempts: 3,
  initialDelay: 1000,
  maxDelay: 30000,
  backoffMultiplier: 2,
  jitter: true,
  isRetryable: () => true
};

/**
 * Calculate delay with exponential backoff and optional jitter
 */
function calculateDelay(
  attempt: number,
  initialDelay: number,
  maxDelay: number,
  multiplier: number,
  jitter: boolean
): number {
  let delay = initialDelay * Math.pow(multiplier, attempt - 1);
  delay = Math.min(delay, maxDelay);

  if (jitter) {
    // Add random jitter of ±25%
    const jitterFactor = 0.75 + Math.random() * 0.5;
    delay = delay * jitterFactor;
  }

  return Math.round(delay);
}

/**
 * Sleep for a specified duration
 */
function sleep(ms: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, ms));
}

/**
 * Retry a function with exponential backoff
 *
 * @example
 * ```ts
 * const result = await retry(
 *   () => fetchData(),
 *   { maxAttempts: 5, context: 'FetchData' }
 * );
 * ```
 */
export async function retry<T>(
  fn: () => Promise<T>,
  options: RetryOptions = {}
): Promise<RetryResult<T>> {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const startTime = Date.now();
  let lastError: unknown;

  for (let attempt = 1; attempt <= opts.maxAttempts; attempt++) {
    try {
      const data = await fn();
      return {
        success: true,
        data,
        attempts: attempt,
        totalTime: Date.now() - startTime
      };
    } catch (error) {
      lastError = error;

      // Check if this error is retryable
      if (!opts.isRetryable(error)) {
        logger.warn(
          `Non-retryable error on attempt ${attempt}`,
          { error, attempt },
          opts.context || 'Retry'
        );
        break;
      }

      // If this was the last attempt, don't wait
      if (attempt >= opts.maxAttempts) {
        logger.error(
          `All ${opts.maxAttempts} retry attempts failed`,
          error,
          opts.context || 'Retry'
        );
        break;
      }

      // Calculate delay for next attempt
      const delay = calculateDelay(
        attempt,
        opts.initialDelay,
        opts.maxDelay,
        opts.backoffMultiplier,
        opts.jitter
      );

      logger.warn(
        `Attempt ${attempt} failed, retrying in ${delay}ms`,
        { error, attempt, delay },
        opts.context || 'Retry'
      );

      // Call onRetry callback if provided
      opts.onRetry?.(attempt, error, delay);

      await sleep(delay);
    }
  }

  return {
    success: false,
    error: lastError,
    attempts: opts.maxAttempts,
    totalTime: Date.now() - startTime
  };
}

/**
 * Retry a function and throw on final failure
 *
 * @example
 * ```ts
 * const data = await retryOrThrow(
 *   () => fetchData(),
 *   { maxAttempts: 3 }
 * );
 * ```
 */
export async function retryOrThrow<T>(
  fn: () => Promise<T>,
  options: RetryOptions = {}
): Promise<T> {
  const result = await retry(fn, options);

  if (!result.success) {
    throw result.error;
  }

  return result.data!;
}

/**
 * Create a retryable version of a function
 *
 * @example
 * ```ts
 * const retryableFetch = withRetry(fetchData, { maxAttempts: 3 });
 * const data = await retryableFetch();
 * ```
 */
export function withRetry<T extends (...args: any[]) => Promise<any>>(
  fn: T,
  options: RetryOptions = {}
): (...args: Parameters<T>) => Promise<RetryResult<Awaited<ReturnType<T>>>> {
  return async (...args: Parameters<T>) => {
    return retry(() => fn(...args), options);
  };
}

/**
 * Check if an error is a network error (typically retryable)
 */
export function isNetworkError(error: unknown): boolean {
  if (error instanceof Error) {
    const message = error.message.toLowerCase();
    return (
      message.includes('network') ||
      message.includes('fetch') ||
      message.includes('timeout') ||
      message.includes('connection') ||
      message.includes('econnreset') ||
      message.includes('econnrefused') ||
      message.includes('socket')
    );
  }
  return false;
}

/**
 * Check if an HTTP status code is retryable
 */
export function isRetryableStatus(status: number): boolean {
  // Retry on server errors (5xx) and some client errors
  return (
    status >= 500 || // Server errors
    status === 408 || // Request Timeout
    status === 429 || // Too Many Requests
    status === 0 // Network error (no response)
  );
}

export default {
  retry,
  retryOrThrow,
  withRetry,
  isNetworkError,
  isRetryableStatus
};
