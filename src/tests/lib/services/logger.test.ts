/**
 * Logger Service Tests
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { logger, type LogLevel } from '$lib/services/logger';

describe('Logger Service', () => {
  beforeEach(() => {
    logger.clearLogs();
    vi.spyOn(console, 'debug').mockImplementation(() => {});
    vi.spyOn(console, 'info').mockImplementation(() => {});
    vi.spyOn(console, 'warn').mockImplementation(() => {});
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  describe('Logging Methods', () => {
    it('should log debug messages', () => {
      logger.configure({ minLevel: 'debug' });
      logger.debug('Debug message', { key: 'value' });

      const logs = logger.getLogs();
      expect(logs).toHaveLength(1);
      expect(logs[0].level).toBe('debug');
      expect(logs[0].message).toContain('Debug message');
    });

    it('should log info messages', () => {
      logger.info('Info message', { data: 123 });

      const logs = logger.getLogs();
      expect(logs).toHaveLength(1);
      expect(logs[0].level).toBe('info');
    });

    it('should log warning messages', () => {
      logger.warn('Warning message');

      const logs = logger.getLogs();
      expect(logs).toHaveLength(1);
      expect(logs[0].level).toBe('warn');
    });

    it('should log error messages with stack traces', () => {
      const error = new Error('Test error');
      logger.error('Error occurred', error);

      const logs = logger.getLogs();
      expect(logs).toHaveLength(1);
      expect(logs[0].level).toBe('error');
      expect(logs[0].stack).toBeDefined();
    });
  });

  describe('Log Level Filtering', () => {
    it('should respect minimum log level', () => {
      logger.configure({ minLevel: 'warn' });

      logger.debug('Should not appear');
      logger.info('Should not appear');
      logger.warn('Should appear');
      logger.error('Should appear');

      const logs = logger.getLogs();
      expect(logs).toHaveLength(2);
    });

    it('should filter logs by level when retrieving', () => {
      logger.configure({ minLevel: 'debug' });

      logger.debug('Debug');
      logger.info('Info');
      logger.warn('Warn');
      logger.error('Error');

      const warningLogs = logger.getLogs('warn');
      expect(warningLogs).toHaveLength(2); // warn + error
    });
  });

  describe('Child Loggers', () => {
    it('should create child logger with context', () => {
      const childLogger = logger.child('TestContext');
      childLogger.info('Child message');

      const logs = logger.getLogs();
      expect(logs).toHaveLength(1);
      expect(logs[0].context).toBe('TestContext');
    });
  });

  describe('Log Storage', () => {
    it('should limit stored logs to maxStoredLogs', () => {
      logger.configure({ maxStoredLogs: 5 });

      for (let i = 0; i < 10; i++) {
        logger.info(`Message ${i}`);
      }

      const logs = logger.getLogs();
      expect(logs).toHaveLength(5);
    });

    it('should clear logs', () => {
      logger.info('Message 1');
      logger.info('Message 2');
      expect(logger.getLogs()).toHaveLength(2);

      logger.clearLogs();
      expect(logger.getLogs()).toHaveLength(0);
    });

    it('should export logs as JSON', () => {
      logger.info('Test message');

      const exported = logger.exportLogs();
      const parsed = JSON.parse(exported);

      expect(Array.isArray(parsed)).toBe(true);
      expect(parsed).toHaveLength(1);
    });
  });

  describe('Subscriptions', () => {
    it('should notify subscribers on new logs', () => {
      const subscriber = vi.fn();
      const unsubscribe = logger.subscribe(subscriber);

      logger.info('Test message');

      expect(subscriber).toHaveBeenCalledTimes(1);
      expect(subscriber).toHaveBeenCalledWith(expect.objectContaining({
        level: 'info',
      }));

      unsubscribe();
    });

    it('should allow unsubscribing', () => {
      const subscriber = vi.fn();
      const unsubscribe = logger.subscribe(subscriber);

      logger.info('Message 1');
      expect(subscriber).toHaveBeenCalledTimes(1);

      unsubscribe();
      logger.info('Message 2');
      expect(subscriber).toHaveBeenCalledTimes(1);
    });
  });

  describe('Configuration', () => {
    it('should persist configuration to localStorage', () => {
      logger.configure({ minLevel: 'warn', enableConsole: false });

      const stored = localStorage.getItem('vertex_logger_config');
      expect(stored).toBeDefined();

      const config = JSON.parse(stored!);
      expect(config.minLevel).toBe('warn');
      expect(config.enableConsole).toBe(false);
    });

    it('should return current configuration', () => {
      logger.configure({ minLevel: 'error' });

      const config = logger.getConfig();
      expect(config.minLevel).toBe('error');
    });
  });
});
