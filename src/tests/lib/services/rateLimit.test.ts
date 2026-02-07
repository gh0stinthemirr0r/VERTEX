/**
 * Rate Limit Service Tests
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import {
  configureRateLimit,
  isRateLimited,
  getRemainingTokens,
  getTimeUntilNextToken,
  acquireToken,
  releaseToken,
  withRateLimit,
  getRateLimitStats,
  resetRateLimits,
} from '$lib/services/rateLimit';

// Mock logger
vi.mock('$lib/services/logger', () => ({
  logger: {
    debug: vi.fn(),
    info: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
  },
}));

describe('Rate Limit Service', () => {
  beforeEach(() => {
    resetRateLimits();
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  describe('Basic Rate Limiting', () => {
    it('should allow requests within limits', async () => {
      configureRateLimit('test', { maxRequests: 5, windowMs: 60000 });

      for (let i = 0; i < 5; i++) {
        await acquireToken('test');
      }

      expect(getRemainingTokens('test')).toBe(0);
    });

    it('should block requests over limit', async () => {
      configureRateLimit('test', {
        maxRequests: 2,
        windowMs: 60000,
        queueExcess: false,
      });

      await acquireToken('test');
      await acquireToken('test');

      await expect(acquireToken('test')).rejects.toThrow('Rate limit exceeded');
    });

    it('should check if operation is rate limited', async () => {
      configureRateLimit('test', { maxRequests: 1, windowMs: 60000 });

      expect(isRateLimited('test')).toBe(false);

      await acquireToken('test');

      expect(isRateLimited('test')).toBe(true);
    });
  });

  describe('Token Refill', () => {
    it('should refill tokens over time', async () => {
      configureRateLimit('test', { maxRequests: 10, windowMs: 10000 });

      // Use all tokens
      for (let i = 0; i < 10; i++) {
        await acquireToken('test');
      }
      expect(getRemainingTokens('test')).toBe(0);

      // Advance time by full window
      vi.advanceTimersByTime(10000);

      expect(getRemainingTokens('test')).toBe(10);
    });

    it('should partially refill tokens', async () => {
      configureRateLimit('test', { maxRequests: 10, windowMs: 10000 });

      // Use all tokens
      for (let i = 0; i < 10; i++) {
        await acquireToken('test');
      }

      // Advance time by half window
      vi.advanceTimersByTime(5000);

      expect(getRemainingTokens('test')).toBe(5);
    });
  });

  describe('Time Until Next Token', () => {
    it('should return 0 when tokens available', () => {
      configureRateLimit('test', { maxRequests: 5, windowMs: 60000 });

      expect(getTimeUntilNextToken('test')).toBe(0);
    });

    it('should return time until next refill when exhausted', async () => {
      configureRateLimit('test', { maxRequests: 1, windowMs: 10000 });

      await acquireToken('test');
      const timeUntil = getTimeUntilNextToken('test');

      expect(timeUntil).toBeGreaterThan(0);
      expect(timeUntil).toBeLessThanOrEqual(10000);
    });
  });

  describe('Token Release', () => {
    it('should release tokens back to bucket', async () => {
      configureRateLimit('test', { maxRequests: 2, windowMs: 60000 });

      await acquireToken('test');
      await acquireToken('test');
      expect(getRemainingTokens('test')).toBe(0);

      releaseToken('test');
      expect(getRemainingTokens('test')).toBe(1);
    });

    it('should not exceed max tokens when releasing', async () => {
      configureRateLimit('test', { maxRequests: 2, windowMs: 60000 });

      releaseToken('test');
      releaseToken('test');
      releaseToken('test');

      expect(getRemainingTokens('test')).toBe(2);
    });
  });

  describe('Rate Limit Wrapper', () => {
    it('should wrap async functions with rate limiting', async () => {
      configureRateLimit('wrapper-test', { maxRequests: 2, windowMs: 60000 });

      const mockFn = vi.fn().mockResolvedValue('result');
      const wrapped = withRateLimit('wrapper-test', mockFn);

      await wrapped();
      await wrapped();

      expect(mockFn).toHaveBeenCalledTimes(2);
      expect(getRemainingTokens('wrapper-test')).toBe(0);
    });
  });

  describe('Statistics', () => {
    it('should return rate limit stats', async () => {
      configureRateLimit('test1', { maxRequests: 10, windowMs: 60000 });
      configureRateLimit('test2', { maxRequests: 5, windowMs: 30000 });

      await acquireToken('test1');
      await acquireToken('test2');

      const stats = getRateLimitStats();

      expect(stats.test1).toBeDefined();
      expect(stats.test1.tokens).toBe(9);
      expect(stats.test1.maxTokens).toBe(10);

      expect(stats.test2).toBeDefined();
      expect(stats.test2.tokens).toBe(4);
      expect(stats.test2.maxTokens).toBe(5);
    });
  });

  describe('Default Configurations', () => {
    it('should use default config for unknown operations', async () => {
      // Default is 50 req/min
      expect(getRemainingTokens('unknown')).toBe(50);
    });

    it('should use specific defaults for known operation types', async () => {
      // SSH default is 10 req/min
      expect(getRemainingTokens('ssh')).toBe(10);

      // Export default is 5 req/min
      expect(getRemainingTokens('export')).toBe(5);
    });
  });

  describe('Reset', () => {
    it('should reset all rate limits', async () => {
      configureRateLimit('test', { maxRequests: 5, windowMs: 60000 });

      await acquireToken('test');
      await acquireToken('test');
      expect(getRemainingTokens('test')).toBe(3);

      resetRateLimits();

      // After reset, bucket is recreated with full tokens
      expect(getRemainingTokens('test')).toBe(5);
    });
  });
});
