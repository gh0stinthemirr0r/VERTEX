/**
 * VERTEX Validation Schemas
 *
 * Zod schemas for runtime validation of data structures.
 * Use these to validate API responses, form inputs, and configuration.
 */

import { z } from 'zod';

// ============================================================================
// Common Validators
// ============================================================================

export const ipv4Schema = z.string().regex(
  /^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$/,
  'Invalid IPv4 address'
);

export const ipv6Schema = z.string().regex(
  /^(?:[0-9a-fA-F]{1,4}:){7}[0-9a-fA-F]{1,4}$|^::(?:[0-9a-fA-F]{1,4}:){0,6}[0-9a-fA-F]{1,4}$|^(?:[0-9a-fA-F]{1,4}:){1,7}:$|^(?:[0-9a-fA-F]{1,4}:){0,6}::(?:[0-9a-fA-F]{1,4}:){0,5}[0-9a-fA-F]{1,4}$/,
  'Invalid IPv6 address'
);

export const ipAddressSchema = z.union([ipv4Schema, ipv6Schema]);

export const hostnameSchema = z.string().regex(
  /^(?!-)[a-zA-Z0-9-]{1,63}(?<!-)(?:\.(?!-)[a-zA-Z0-9-]{1,63}(?<!-))*$/,
  'Invalid hostname'
);

export const hostSchema = z.union([ipAddressSchema, hostnameSchema]);

export const portSchema = z.number().int().min(1).max(65535);

export const macAddressSchema = z.string().regex(
  /^([0-9A-Fa-f]{2}[:-]){5}([0-9A-Fa-f]{2})$/,
  'Invalid MAC address'
);

export const uuidSchema = z.string().uuid();

// ============================================================================
// Connection Schemas
// ============================================================================

export const connectionSchema = z.object({
  id: uuidSchema.optional(),
  name: z.string().min(1, 'Name is required').max(100),
  hostname: hostSchema,
  port: portSchema.default(443),
  username: z.string().min(1, 'Username is required').max(64),
  password: z.string().min(1, 'Password is required'),
  api_key: z.string().optional(),
  device_type: z.enum(['panorama', 'firewall']).default('panorama'),
  is_primary: z.boolean().default(false),
  verify_ssl: z.boolean().default(true),
  timeout_seconds: z.number().int().min(5).max(300).default(30),
  created_at: z.string().datetime().optional(),
  updated_at: z.string().datetime().optional(),
});

export type Connection = z.infer<typeof connectionSchema>;

export const connectionCreateSchema = connectionSchema.omit({
  id: true,
  created_at: true,
  updated_at: true,
});

export type ConnectionCreate = z.infer<typeof connectionCreateSchema>;

// ============================================================================
// SSH Connection Schemas
// ============================================================================

export const sshConnectionSchema = z.object({
  id: uuidSchema.optional(),
  name: z.string().min(1).max(100),
  hostname: hostSchema,
  port: portSchema.default(22),
  username: z.string().min(1).max(64),
  auth_method: z.enum(['password', 'key', 'agent']).default('password'),
  password: z.string().optional(),
  private_key: z.string().optional(),
  passphrase: z.string().optional(),
  keepalive_interval: z.number().int().min(0).max(300).default(30),
  connection_timeout: z.number().int().min(5).max(120).default(30),
});

export type SSHConnection = z.infer<typeof sshConnectionSchema>;

// ============================================================================
// Device Schemas
// ============================================================================

export const deviceSchema = z.object({
  serial: z.string().min(1),
  hostname: z.string().optional(),
  ip_address: ipAddressSchema.optional(),
  model: z.string().optional(),
  sw_version: z.string().optional(),
  app_version: z.string().optional(),
  av_version: z.string().optional(),
  wildfire_version: z.string().optional(),
  threat_version: z.string().optional(),
  ha_state: z.enum(['active', 'passive', 'disabled', 'unknown']).optional(),
  connected: z.boolean().default(false),
  last_seen: z.string().datetime().optional(),
});

export type Device = z.infer<typeof deviceSchema>;

// ============================================================================
// Zone Schemas
// ============================================================================

export const zoneSchema = z.object({
  name: z.string().min(1).max(64),
  type: z.enum(['layer3', 'layer2', 'virtual-wire', 'tap', 'tunnel']).optional(),
  interfaces: z.array(z.string()).default([]),
  protection_profile: z.string().optional(),
  log_setting: z.string().optional(),
  enable_user_identification: z.boolean().default(false),
});

export type Zone = z.infer<typeof zoneSchema>;

// ============================================================================
// Policy Schemas
// ============================================================================

export const securityPolicySchema = z.object({
  name: z.string().min(1).max(64),
  uuid: uuidSchema.optional(),
  source_zones: z.array(z.string()).min(1),
  destination_zones: z.array(z.string()).min(1),
  source_addresses: z.array(z.string()).default(['any']),
  destination_addresses: z.array(z.string()).default(['any']),
  applications: z.array(z.string()).default(['any']),
  services: z.array(z.string()).default(['application-default']),
  action: z.enum(['allow', 'deny', 'drop', 'reset-client', 'reset-server', 'reset-both']),
  log_start: z.boolean().default(false),
  log_end: z.boolean().default(true),
  disabled: z.boolean().default(false),
  description: z.string().max(1024).optional(),
  tags: z.array(z.string()).default([]),
});

export type SecurityPolicy = z.infer<typeof securityPolicySchema>;

// ============================================================================
// Finding Schemas
// ============================================================================

export const findingSeveritySchema = z.enum(['critical', 'high', 'medium', 'low', 'info']);

export const findingSchema = z.object({
  id: uuidSchema,
  title: z.string().min(1),
  description: z.string(),
  severity: findingSeveritySchema,
  category: z.string(),
  affected_resource: z.string().optional(),
  recommendation: z.string().optional(),
  remediation_steps: z.array(z.string()).default([]),
  references: z.array(z.string().url()).default([]),
  created_at: z.string().datetime(),
  resolved: z.boolean().default(false),
  resolved_at: z.string().datetime().optional(),
});

export type Finding = z.infer<typeof findingSchema>;

// ============================================================================
// API Response Schemas
// ============================================================================

export const apiResponseSchema = <T extends z.ZodType>(dataSchema: T) =>
  z.object({
    success: z.boolean(),
    data: dataSchema.optional(),
    error: z.string().optional(),
    timestamp: z.string().datetime().optional(),
  });

export const paginatedResponseSchema = <T extends z.ZodType>(itemSchema: T) =>
  z.object({
    items: z.array(itemSchema),
    total: z.number().int().min(0),
    page: z.number().int().min(1),
    page_size: z.number().int().min(1).max(1000),
    has_more: z.boolean(),
  });

// ============================================================================
// Settings Schemas
// ============================================================================

export const appSettingsSchema = z.object({
  theme: z.enum(['dark', 'light', 'system']).default('dark'),
  language: z.string().default('en'),
  notifications_enabled: z.boolean().default(true),
  auto_refresh_interval: z.number().int().min(0).max(3600).default(60),
  max_concurrent_connections: z.number().int().min(1).max(50).default(5),
  log_level: z.enum(['debug', 'info', 'warn', 'error']).default('info'),
  telemetry_enabled: z.boolean().default(false),
});

export type AppSettings = z.infer<typeof appSettingsSchema>;

// ============================================================================
// Validation Helpers
// ============================================================================

/**
 * Safely parse data with a schema, returning null on failure
 */
export function safeParse<T>(schema: z.ZodType<T>, data: unknown): T | null {
  const result = schema.safeParse(data);
  return result.success ? result.data : null;
}

/**
 * Parse data with a schema, throwing a detailed error on failure
 */
export function parseOrThrow<T>(schema: z.ZodType<T>, data: unknown, context?: string): T {
  const result = schema.safeParse(data);
  if (!result.success) {
    const errors = result.error.errors
      .map(e => `${e.path.join('.')}: ${e.message}`)
      .join(', ');
    throw new Error(`Validation failed${context ? ` for ${context}` : ''}: ${errors}`);
  }
  return result.data;
}

/**
 * Validate data without throwing, returning validation errors
 */
export function validate<T>(
  schema: z.ZodType<T>,
  data: unknown
): { valid: true; data: T } | { valid: false; errors: string[] } {
  const result = schema.safeParse(data);
  if (result.success) {
    return { valid: true, data: result.data };
  }
  return {
    valid: false,
    errors: result.error.errors.map(e => `${e.path.join('.')}: ${e.message}`),
  };
}

export default {
  // Common
  ipv4Schema,
  ipv6Schema,
  ipAddressSchema,
  hostnameSchema,
  hostSchema,
  portSchema,
  macAddressSchema,
  uuidSchema,
  // Connections
  connectionSchema,
  connectionCreateSchema,
  sshConnectionSchema,
  // Devices
  deviceSchema,
  // Zones
  zoneSchema,
  // Policies
  securityPolicySchema,
  // Findings
  findingSchema,
  findingSeveritySchema,
  // API
  apiResponseSchema,
  paginatedResponseSchema,
  // Settings
  appSettingsSchema,
  // Helpers
  safeParse,
  parseOrThrow,
  validate,
};
