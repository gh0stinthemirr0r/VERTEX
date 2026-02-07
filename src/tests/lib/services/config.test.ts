/**
 * Configuration Service Tests
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import {
  getConfig,
  getConfigValue,
  validateConfig,
  isDevelopment,
  isProduction,
  isFeatureEnabled,
  configSchema,
} from '$lib/services/config';

// Mock the API client
vi.mock('$lib/api/client', () => ({
  apiCall: vi.fn(),
  apiCallSafe: vi.fn().mockResolvedValue({ success: false }),
}));

// Mock logger
vi.mock('$lib/services/logger', () => ({
  logger: {
    debug: vi.fn(),
    info: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
  },
}));

describe('Configuration Service', () => {
  describe('Schema Validation', () => {
    it('should parse empty config with defaults', () => {
      const result = configSchema.safeParse({});

      expect(result.success).toBe(true);
      if (result.success) {
        expect(result.data.app.name).toBe('VERTEX');
        expect(result.data.app.version).toBe('1.0.0');
        expect(result.data.app.environment).toBe('production');
      }
    });

    it('should validate network configuration', () => {
      const result = configSchema.safeParse({
        network: {
          defaultTimeout: 5000,
          maxRetries: 5,
          verifySsl: false,
        },
      });

      expect(result.success).toBe(true);
      if (result.success) {
        expect(result.data.network.defaultTimeout).toBe(5000);
        expect(result.data.network.maxRetries).toBe(5);
        expect(result.data.network.verifySsl).toBe(false);
      }
    });

    it('should reject invalid timeout values', () => {
      const result = configSchema.safeParse({
        network: {
          defaultTimeout: 500, // Below minimum
        },
      });

      expect(result.success).toBe(false);
    });

    it('should validate security configuration', () => {
      const result = configSchema.safeParse({
        security: {
          sessionTimeout: 7200000, // 2 hours
          maxLoginAttempts: 3,
          requireStrongPasswords: true,
        },
      });

      expect(result.success).toBe(true);
      if (result.success) {
        expect(result.data.security.sessionTimeout).toBe(7200000);
        expect(result.data.security.maxLoginAttempts).toBe(3);
      }
    });

    it('should validate SSH configuration', () => {
      const result = configSchema.safeParse({
        ssh: {
          defaultPort: 2222,
          connectionTimeout: 60000,
          maxSessions: 20,
        },
      });

      expect(result.success).toBe(true);
      if (result.success) {
        expect(result.data.ssh.defaultPort).toBe(2222);
        expect(result.data.ssh.maxSessions).toBe(20);
      }
    });

    it('should reject invalid port numbers', () => {
      const result = configSchema.safeParse({
        ssh: {
          defaultPort: 70000, // Above max
        },
      });

      expect(result.success).toBe(false);
    });

    it('should validate UI configuration', () => {
      const result = configSchema.safeParse({
        ui: {
          theme: 'light',
          language: 'es',
          animationsEnabled: false,
          compactMode: true,
        },
      });

      expect(result.success).toBe(true);
      if (result.success) {
        expect(result.data.ui.theme).toBe('light');
        expect(result.data.ui.language).toBe('es');
      }
    });

    it('should reject invalid theme values', () => {
      const result = configSchema.safeParse({
        ui: {
          theme: 'invalid-theme',
        },
      });

      expect(result.success).toBe(false);
    });

    it('should validate feature flags', () => {
      const result = configSchema.safeParse({
        features: {
          diagnosticsEnabled: false,
          betaFeatures: true,
        },
      });

      expect(result.success).toBe(true);
      if (result.success) {
        expect(result.data.features.diagnosticsEnabled).toBe(false);
        expect(result.data.features.betaFeatures).toBe(true);
      }
    });
  });

  describe('validateConfig', () => {
    it('should return valid for correct config', () => {
      const result = validateConfig({
        app: { name: 'Test', environment: 'development' },
      });

      expect(result.valid).toBe(true);
      expect(result.errors).toBeUndefined();
    });

    it('should return errors for invalid config', () => {
      const result = validateConfig({
        network: { defaultTimeout: -1 },
      });

      expect(result.valid).toBe(false);
      expect(result.errors).toBeDefined();
      expect(result.errors!.length).toBeGreaterThan(0);
    });
  });

  describe('Default Values', () => {
    it('should have sensible defaults for all sections', () => {
      const config = configSchema.parse({});

      // App defaults
      expect(config.app.name).toBe('VERTEX');
      expect(config.app.debug).toBe(false);

      // Network defaults
      expect(config.network.defaultTimeout).toBe(30000);
      expect(config.network.maxRetries).toBe(3);
      expect(config.network.verifySsl).toBe(true);

      // Security defaults
      expect(config.security.sessionTimeout).toBe(3600000);
      expect(config.security.maxLoginAttempts).toBe(5);
      expect(config.security.auditEnabled).toBe(true);

      // Logging defaults
      expect(config.logging.level).toBe('info');
      expect(config.logging.persistLogs).toBe(true);

      // SSH defaults
      expect(config.ssh.defaultPort).toBe(22);
      expect(config.ssh.maxSessions).toBe(10);

      // UI defaults
      expect(config.ui.theme).toBe('dark');
      expect(config.ui.language).toBe('en');

      // Feature defaults
      expect(config.features.diagnosticsEnabled).toBe(true);
      expect(config.features.analyticsEnabled).toBe(false);
    });
  });

  describe('Boundary Values', () => {
    it('should accept minimum valid values', () => {
      const result = configSchema.safeParse({
        network: {
          defaultTimeout: 1000, // Min
          maxRetries: 0, // Min
        },
        security: {
          sessionTimeout: 60000, // Min
          maxLoginAttempts: 1, // Min
        },
      });

      expect(result.success).toBe(true);
    });

    it('should accept maximum valid values', () => {
      const result = configSchema.safeParse({
        network: {
          defaultTimeout: 300000, // Max
          maxRetries: 10, // Max
        },
        security: {
          sessionTimeout: 86400000, // Max
          maxLoginAttempts: 10, // Max
        },
      });

      expect(result.success).toBe(true);
    });
  });
});
