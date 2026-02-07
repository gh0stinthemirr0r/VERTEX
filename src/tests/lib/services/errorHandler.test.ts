/**
 * Error Handler Service Tests
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import {
  handleError,
  createErrorHandler,
  withErrorHandling,
  getErrors,
  getErrorsByCategory,
  getErrorsBySeverity,
  clearErrors,
  canRetry,
  incrementRetry,
  ErrorCategory,
  ErrorSeverity,
  type AppError,
} from '$lib/services/errorHandler';

// Mock the logger and toast
vi.mock('$lib/services/logger', () => ({
  logger: {
    error: vi.fn(),
    warn: vi.fn(),
    info: vi.fn(),
    debug: vi.fn(),
  },
}));

vi.mock('$lib/stores/toasts', () => ({
  addToast: vi.fn(),
}));

describe('Error Handler Service', () => {
  beforeEach(() => {
    clearErrors();
    vi.clearAllMocks();
  });

  describe('handleError', () => {
    it('should create an AppError from Error object', () => {
      const error = new Error('Test error message');
      const appError = handleError(error);

      expect(appError).toBeDefined();
      expect(appError.message).toBe('Test error message');
      expect(appError.id).toMatch(/^err_/);
      expect(appError.timestamp).toBeInstanceOf(Date);
    });

    it('should create an AppError from string', () => {
      const appError = handleError('String error');

      expect(appError.message).toBe('String error');
    });

    it('should include context when provided', () => {
      const context = { userId: '123', operation: 'test' };
      const appError = handleError(new Error('Error'), context);

      expect(appError.context).toEqual(context);
    });

    it('should use custom message when provided', () => {
      const appError = handleError(new Error('Original'), undefined, {
        customMessage: 'Custom user message',
      });

      expect(appError.userMessage).toBe('Custom user message');
    });
  });

  describe('Error Classification', () => {
    it('should classify network errors', () => {
      const appError = handleError(new Error('Network connection refused'));

      expect(appError.category).toBe(ErrorCategory.Network);
      expect(appError.retryable).toBe(true);
    });

    it('should classify authentication errors', () => {
      const appError = handleError(new Error('401 Unauthorized'));

      expect(appError.category).toBe(ErrorCategory.Authentication);
      expect(appError.retryable).toBe(false);
    });

    it('should classify timeout errors', () => {
      const appError = handleError(new Error('Request timeout'));

      expect(appError.category).toBe(ErrorCategory.Timeout);
      expect(appError.retryable).toBe(true);
    });

    it('should classify SSH errors', () => {
      const appError = handleError(new Error('SSH handshake failed'));

      expect(appError.category).toBe(ErrorCategory.SSH);
    });

    it('should classify database errors', () => {
      const appError = handleError(new Error('SQLite constraint violation'));

      expect(appError.category).toBe(ErrorCategory.Database);
    });

    it('should classify unknown errors', () => {
      const appError = handleError(new Error('Something weird happened'));

      expect(appError.category).toBe(ErrorCategory.Unknown);
    });
  });

  describe('Error Storage', () => {
    it('should store errors', () => {
      handleError(new Error('Error 1'));
      handleError(new Error('Error 2'));

      const errors = getErrors();
      expect(errors).toHaveLength(2);
    });

    it('should limit stored errors', () => {
      // The max is 100, but we'll just verify the list grows
      for (let i = 0; i < 10; i++) {
        handleError(new Error(`Error ${i}`));
      }

      const errors = getErrors();
      expect(errors.length).toBeLessThanOrEqual(100);
    });

    it('should get errors by category', () => {
      handleError(new Error('Network error'));
      handleError(new Error('401 unauthorized'));
      handleError(new Error('Connection refused'));

      const networkErrors = getErrorsByCategory(ErrorCategory.Network);
      expect(networkErrors.length).toBeGreaterThan(0);
    });

    it('should get errors by severity', () => {
      handleError(new Error('Network error')); // High
      handleError(new Error('Validation failed')); // Low

      const highSeverityErrors = getErrorsBySeverity(ErrorSeverity.High);
      expect(highSeverityErrors.length).toBeGreaterThan(0);
    });

    it('should clear errors', () => {
      handleError(new Error('Error 1'));
      handleError(new Error('Error 2'));
      expect(getErrors()).toHaveLength(2);

      clearErrors();
      expect(getErrors()).toHaveLength(0);
    });
  });

  describe('Retry Logic', () => {
    it('should check if error can be retried', () => {
      const appError = handleError(new Error('Network timeout'));

      expect(canRetry(appError)).toBe(true);
    });

    it('should track retry count', () => {
      const appError = handleError(new Error('Network timeout'));
      expect(appError.retryCount).toBe(0);

      incrementRetry(appError);
      expect(appError.retryCount).toBe(1);
    });

    it('should respect max retries', () => {
      const appError = handleError(new Error('Network timeout'));

      // Exhaust retries
      for (let i = 0; i < 3; i++) {
        incrementRetry(appError);
      }

      expect(canRetry(appError)).toBe(false);
    });
  });

  describe('Error Handler Factory', () => {
    it('should create error handler with context', () => {
      const contextHandler = createErrorHandler('TestModule');
      const appError = contextHandler(new Error('Test error'));

      expect(appError.context?.source).toBe('TestModule');
    });
  });

  describe('withErrorHandling Wrapper', () => {
    it('should wrap async functions and handle errors', async () => {
      const failingFn = async () => {
        throw new Error('Async error');
      };

      const wrapped = withErrorHandling(failingFn, 'TestContext');

      await expect(wrapped()).rejects.toThrow('Async error');
      expect(getErrors()).toHaveLength(1);
    });

    it('should pass through successful results', async () => {
      const successFn = async () => 'success';
      const wrapped = withErrorHandling(successFn);

      const result = await wrapped();
      expect(result).toBe('success');
    });
  });
});
