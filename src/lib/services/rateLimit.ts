/**
 * VERTEX Rate Limiting Service
 *
 * Provides client-side rate limiting to prevent API abuse
 * and protect backend resources.
 */

import { logger } from './logger';

interface RateLimitConfig {
  /** Maximum number of requests allowed in the window */
  maxRequests: number;
  /** Time window in milliseconds */
  windowMs: number;
  /** Whether to queue requests that exceed the limit */
  queueExcess?: boolean;
  /** Maximum queue size (if queueExcess is true) */
  maxQueueSize?: number;
}

interface RateLimitBucket {
  tokens: number;
  lastRefill: number;
  queue: Array<{
    resolve: () => void;
    reject: (error: Error) => void;
    timestamp: number;
  }>;
}

interface RateLimitState {
  buckets: Map<string, RateLimitBucket>;
  configs: Map<string, RateLimitConfig>;
}

const state: RateLimitState = {
  buckets: new Map(),
  configs: new Map(),
};

// Default configurations for different operation types
const DEFAULT_CONFIGS: Record<string, RateLimitConfig> = {
  api: { maxRequests: 100, windowMs: 60000 }, // 100 req/min
  ssh: { maxRequests: 10, windowMs: 60000 }, // 10 connections/min
  export: { maxRequests: 5, windowMs: 60000 }, // 5 exports/min
  diagnostic: { maxRequests: 20, windowMs: 60000 }, // 20 diagnostics/min
  connection: { maxRequests: 30, windowMs: 60000 }, // 30 connection ops/min
  default: { maxRequests: 50, windowMs: 60000 }, // 50 req/min default
};

/**
 * Configure rate limiting for a specific operation type
 */
export function configureRateLimit(operation: string, config: RateLimitConfig): void {
  state.configs.set(operation, config);
  logger.debug(`Rate limit configured for ${operation}`, config, 'RateLimit');
}

/**
 * Get or create a rate limit bucket for an operation
 */
function getBucket(operation: string): RateLimitBucket {
  let bucket = state.buckets.get(operation);
  if (!bucket) {
    const config = getConfig(operation);
    bucket = {
      tokens: config.maxRequests,
      lastRefill: Date.now(),
      queue: [],
    };
    state.buckets.set(operation, bucket);
  }
  return bucket;
}

/**
 * Get configuration for an operation type
 */
function getConfig(operation: string): RateLimitConfig {
  return (
    state.configs.get(operation) ||
    DEFAULT_CONFIGS[operation] ||
    DEFAULT_CONFIGS.default
  );
}

/**
 * Refill tokens based on elapsed time
 */
function refillTokens(bucket: RateLimitBucket, config: RateLimitConfig): void {
  const now = Date.now();
  const elapsed = now - bucket.lastRefill;
  const tokensToAdd = Math.floor((elapsed / config.windowMs) * config.maxRequests);

  if (tokensToAdd > 0) {
    bucket.tokens = Math.min(config.maxRequests, bucket.tokens + tokensToAdd);
    bucket.lastRefill = now;
  }
}

/**
 * Process queued requests when tokens become available
 */
function processQueue(operation: string): void {
  const bucket = state.buckets.get(operation);
  if (!bucket || bucket.queue.length === 0) return;

  const config = getConfig(operation);
  refillTokens(bucket, config);

  while (bucket.tokens > 0 && bucket.queue.length > 0) {
    const request = bucket.queue.shift();
    if (request) {
      // Check if request has timed out (30 second max wait)
      if (Date.now() - request.timestamp > 30000) {
        request.reject(new Error('Rate limit queue timeout'));
      } else {
        bucket.tokens--;
        request.resolve();
      }
    }
  }

  // Schedule next processing if queue still has items
  if (bucket.queue.length > 0) {
    setTimeout(() => processQueue(operation), 1000);
  }
}

/**
 * Check if an operation is rate limited
 */
export function isRateLimited(operation: string): boolean {
  const bucket = getBucket(operation);
  const config = getConfig(operation);
  refillTokens(bucket, config);
  return bucket.tokens <= 0;
}

/**
 * Get remaining tokens for an operation
 */
export function getRemainingTokens(operation: string): number {
  const bucket = getBucket(operation);
  const config = getConfig(operation);
  refillTokens(bucket, config);
  return bucket.tokens;
}

/**
 * Get time until next token is available (in ms)
 */
export function getTimeUntilNextToken(operation: string): number {
  const bucket = getBucket(operation);
  const config = getConfig(operation);

  if (bucket.tokens > 0) return 0;

  const elapsed = Date.now() - bucket.lastRefill;
  const msPerToken = config.windowMs / config.maxRequests;
  return Math.max(0, msPerToken - elapsed);
}

/**
 * Acquire a rate limit token for an operation
 * Returns a promise that resolves when a token is available
 */
export async function acquireToken(operation: string): Promise<void> {
  const bucket = getBucket(operation);
  const config = getConfig(operation);
  refillTokens(bucket, config);

  if (bucket.tokens > 0) {
    bucket.tokens--;
    return;
  }

  // Check if we should queue the request
  if (config.queueExcess !== false) {
    const maxQueue = config.maxQueueSize || 100;

    if (bucket.queue.length >= maxQueue) {
      logger.warn(
        `Rate limit queue full for ${operation}`,
        { queueSize: bucket.queue.length, maxQueue },
        'RateLimit'
      );
      throw new Error(`Rate limit exceeded for ${operation}. Queue is full.`);
    }

    return new Promise((resolve, reject) => {
      bucket.queue.push({ resolve, reject, timestamp: Date.now() });
      logger.debug(
        `Request queued for ${operation}`,
        { queuePosition: bucket.queue.length },
        'RateLimit'
      );

      // Start queue processing if not already running
      if (bucket.queue.length === 1) {
        const msUntilToken = getTimeUntilNextToken(operation);
        setTimeout(() => processQueue(operation), msUntilToken);
      }
    });
  }

  logger.warn(`Rate limit exceeded for ${operation}`, { tokens: bucket.tokens }, 'RateLimit');
  throw new Error(`Rate limit exceeded for ${operation}. Please try again later.`);
}

/**
 * Release a token back to the bucket (for failed operations)
 */
export function releaseToken(operation: string): void {
  const bucket = state.buckets.get(operation);
  const config = getConfig(operation);

  if (bucket) {
    bucket.tokens = Math.min(config.maxRequests, bucket.tokens + 1);
  }
}

/**
 * Decorator function to rate limit an async operation
 */
export function withRateLimit<T extends (...args: any[]) => Promise<any>>(
  operation: string,
  fn: T
): T {
  return (async (...args: Parameters<T>): Promise<Awaited<ReturnType<T>>> => {
    await acquireToken(operation);
    try {
      return await fn(...args);
    } catch (error) {
      // Don't release token on error - the request was made
      throw error;
    }
  }) as T;
}

/**
 * Get rate limit statistics for all operations
 */
export function getRateLimitStats(): Record<string, {
  tokens: number;
  maxTokens: number;
  queueLength: number;
  windowMs: number;
}> {
  const stats: Record<string, any> = {};

  for (const [operation, bucket] of state.buckets) {
    const config = getConfig(operation);
    refillTokens(bucket, config);
    stats[operation] = {
      tokens: bucket.tokens,
      maxTokens: config.maxRequests,
      queueLength: bucket.queue.length,
      windowMs: config.windowMs,
    };
  }

  return stats;
}

/**
 * Reset rate limits (for testing or admin purposes)
 */
export function resetRateLimits(): void {
  state.buckets.clear();
  logger.info('Rate limits reset', {}, 'RateLimit');
}

export default {
  configureRateLimit,
  isRateLimited,
  getRemainingTokens,
  getTimeUntilNextToken,
  acquireToken,
  releaseToken,
  withRateLimit,
  getRateLimitStats,
  resetRateLimits,
};
