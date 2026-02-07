/**
 * VERTEX Configuration Service
 *
 * Centralized configuration management with type safety,
 * environment variables, and runtime validation.
 */

import { z } from 'zod';
import { logger } from './logger';
import { apiCall, apiCallSafe } from '$lib/api/client';

// ============================================================================
// Configuration Schema
// ============================================================================

export const configSchema = z.object({
  // Application
  app: z.object({
    name: z.string().default('VERTEX'),
    version: z.string().default('1.0.0'),
    environment: z.enum(['development', 'staging', 'production']).default('production'),
    debug: z.boolean().default(false),
  }).prefault({}),

  // Network
  network: z.object({
    defaultTimeout: z.number().min(1000).max(300000).default(30000),
    maxRetries: z.number().min(0).max(10).default(3),
    retryDelay: z.number().min(100).max(60000).default(1000),
    proxyUrl: z.string().url().optional(),
    verifySsl: z.boolean().default(true),
  }).prefault({}),

  // Security
  security: z.object({
    sessionTimeout: z.number().min(60000).max(86400000).default(3600000), // 1 hour
    maxLoginAttempts: z.number().min(1).max(10).default(5),
    lockoutDuration: z.number().min(60000).max(3600000).default(300000), // 5 minutes
    requireStrongPasswords: z.boolean().default(true),
    auditEnabled: z.boolean().default(true),
  }).prefault({}),

  // Logging
  logging: z.object({
    level: z.enum(['debug', 'info', 'warn', 'error']).default('info'),
    maxLogSize: z.number().min(100).max(10000).default(500),
    persistLogs: z.boolean().default(true),
    logToConsole: z.boolean().default(true),
  }).prefault({}),

  // Database
  database: z.object({
    poolSize: z.number().min(1).max(100).default(10),
    connectionTimeout: z.number().min(1000).max(60000).default(5000),
    idleTimeout: z.number().min(1000).max(3600000).default(300000),
  }).prefault({}),

  // SSH
  ssh: z.object({
    defaultPort: z.number().min(1).max(65535).default(22),
    connectionTimeout: z.number().min(1000).max(120000).default(30000),
    keepaliveInterval: z.number().min(0).max(300).default(30),
    maxSessions: z.number().min(1).max(50).default(10),
  }).prefault({}),

  // Panorama
  panorama: z.object({
    defaultPort: z.number().min(1).max(65535).default(443),
    apiTimeout: z.number().min(1000).max(300000).default(60000),
    maxConcurrentRequests: z.number().min(1).max(20).default(5),
    cacheEnabled: z.boolean().default(true),
    cacheTtl: z.number().min(0).max(3600000).default(300000), // 5 minutes
  }).prefault({}),

  // UI
  ui: z.object({
    theme: z.enum(['dark', 'light', 'system']).default('dark'),
    language: z.string().default('en'),
    animationsEnabled: z.boolean().default(true),
    compactMode: z.boolean().default(false),
    showTooltips: z.boolean().default(true),
    autoRefreshInterval: z.number().min(0).max(3600).default(60),
  }).prefault({}),

  // Features
  features: z.object({
    diagnosticsEnabled: z.boolean().default(true),
    sshManagerEnabled: z.boolean().default(true),
    exportEnabled: z.boolean().default(true),
    analyticsEnabled: z.boolean().default(false),
    betaFeatures: z.boolean().default(false),
  }).prefault({}),
});

export type AppConfig = z.infer<typeof configSchema>;

// ============================================================================
// State
// ============================================================================

interface ConfigState {
  config: AppConfig;
  loaded: boolean;
  listeners: Set<(config: AppConfig) => void>;
}

const state: ConfigState = {
  config: configSchema.parse({}),
  loaded: false,
  listeners: new Set(),
};

// ============================================================================
// Core Functions
// ============================================================================

/**
 * Load configuration from backend
 */
export async function loadConfig(): Promise<AppConfig> {
  try {
    const result = await apiCallSafe<Record<string, string>>('get_all_settings');

    if (result.success && result.data) {
      // Parse individual settings into config object
      const rawConfig: Record<string, any> = {};

      for (const [key, value] of Object.entries(result.data)) {
        setNestedValue(rawConfig, key, parseValue(value));
      }

      // Validate and merge with defaults
      const validatedConfig = configSchema.parse(rawConfig);
      state.config = validatedConfig;
      state.loaded = true;

      logger.info('Configuration loaded', {}, 'Config');
      notifyListeners();

      return validatedConfig;
    }
  } catch (error) {
    logger.warn('Failed to load config from backend, using defaults', { error }, 'Config');
  }

  state.loaded = true;
  return state.config;
}

/**
 * Save configuration to backend
 */
export async function saveConfig(config: Partial<AppConfig>): Promise<void> {
  // Merge with existing config
  const mergedConfig = configSchema.parse({
    ...state.config,
    ...config,
  });

  // Flatten config for storage
  const flatConfig = flattenConfig(mergedConfig);

  // Save each setting
  for (const [key, value] of Object.entries(flatConfig)) {
    try {
      await apiCall('set_setting', {
        key,
        value: JSON.stringify(value),
      });
    } catch (error) {
      logger.error(`Failed to save setting: ${key}`, error, 'Config');
    }
  }

  state.config = mergedConfig;
  notifyListeners();

  logger.info('Configuration saved', {}, 'Config');
}

/**
 * Get the current configuration
 */
export function getConfig(): AppConfig {
  return state.config;
}

/**
 * Get a specific configuration value
 */
export function getConfigValue<K extends keyof AppConfig>(key: K): AppConfig[K] {
  return state.config[key];
}

/**
 * Update a specific configuration section
 */
export async function updateConfigSection<K extends keyof AppConfig>(
  section: K,
  values: Partial<AppConfig[K]>
): Promise<void> {
  const currentSection = state.config[section];
  const updatedSection = { ...currentSection, ...values };

  await saveConfig({ [section]: updatedSection } as Partial<AppConfig>);
}

/**
 * Reset configuration to defaults
 */
export async function resetConfig(): Promise<void> {
  const defaultConfig = configSchema.parse({});
  await saveConfig(defaultConfig);
  logger.info('Configuration reset to defaults', {}, 'Config');
}

/**
 * Check if configuration is loaded
 */
export function isConfigLoaded(): boolean {
  return state.loaded;
}

// ============================================================================
// Subscription
// ============================================================================

/**
 * Subscribe to configuration changes
 */
export function subscribeToConfig(callback: (config: AppConfig) => void): () => void {
  state.listeners.add(callback);
  return () => state.listeners.delete(callback);
}

/**
 * Notify all listeners of config changes
 */
function notifyListeners(): void {
  for (const listener of state.listeners) {
    try {
      listener(state.config);
    } catch (error) {
      logger.error('Config listener error', error, 'Config');
    }
  }
}

// ============================================================================
// Environment Detection
// ============================================================================

/**
 * Check if running in development mode
 */
export function isDevelopment(): boolean {
  return state.config.app.environment === 'development' || state.config.app.debug;
}

/**
 * Check if running in production mode
 */
export function isProduction(): boolean {
  return state.config.app.environment === 'production';
}

/**
 * Check if a feature is enabled
 */
export function isFeatureEnabled(feature: keyof AppConfig['features']): boolean {
  return state.config.features[feature];
}

// ============================================================================
// Utility Functions
// ============================================================================

/**
 * Set a nested value in an object using dot notation
 */
function setNestedValue(obj: Record<string, any>, path: string, value: any): void {
  const keys = path.split('.');
  let current = obj;

  for (let i = 0; i < keys.length - 1; i++) {
    const key = keys[i];
    if (key === undefined) continue;
    if (!(key in current)) {
      current[key] = {};
    }
    current = current[key];
  }

  const last = keys[keys.length - 1];
  if (last !== undefined) {
    current[last] = value;
  }
}

/**
 * Parse a string value to its appropriate type
 */
function parseValue(value: string): any {
  try {
    return JSON.parse(value);
  } catch {
    return value;
  }
}

/**
 * Flatten a nested config object to dot notation
 */
function flattenConfig(
  obj: Record<string, any>,
  prefix: string = ''
): Record<string, any> {
  const result: Record<string, any> = {};

  for (const [key, value] of Object.entries(obj)) {
    const newKey = prefix ? `${prefix}.${key}` : key;

    if (value && typeof value === 'object' && !Array.isArray(value)) {
      Object.assign(result, flattenConfig(value, newKey));
    } else {
      result[newKey] = value;
    }
  }

  return result;
}

/**
 * Validate a partial configuration
 */
export function validateConfig(config: unknown): { valid: boolean; errors?: string[] } {
  const result = configSchema.safeParse(config);

  if (result.success) {
    return { valid: true };
  }

  return {
    valid: false,
    errors: result.error.issues.map(e => `${e.path.join('.')}: ${e.message}`),
  };
}

/**
 * Export configuration as JSON
 */
export function exportConfig(): string {
  return JSON.stringify(state.config, null, 2);
}

/**
 * Import configuration from JSON
 */
export async function importConfig(json: string): Promise<void> {
  const parsed = JSON.parse(json);
  const validated = configSchema.parse(parsed);
  await saveConfig(validated);
  logger.info('Configuration imported', {}, 'Config');
}

export default {
  // Core
  loadConfig,
  saveConfig,
  getConfig,
  getConfigValue,
  updateConfigSection,
  resetConfig,
  isConfigLoaded,
  // Subscription
  subscribeToConfig,
  // Environment
  isDevelopment,
  isProduction,
  isFeatureEnabled,
  // Utilities
  validateConfig,
  exportConfig,
  importConfig,
  // Schema
  configSchema,
};
