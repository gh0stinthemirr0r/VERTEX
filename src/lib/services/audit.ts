/**
 * VERTEX Audit Logging Service
 *
 * Tracks security-sensitive operations for compliance and forensics.
 * All audit logs are persisted and can be exported.
 */

import { logger } from './logger';
import { apiCall } from '$lib/api/client';

// ============================================================================
// Types
// ============================================================================

export enum AuditEventType {
  // Authentication
  Login = 'auth.login',
  Logout = 'auth.logout',
  LoginFailed = 'auth.login_failed',

  // Connection Management
  ConnectionCreated = 'connection.created',
  ConnectionUpdated = 'connection.updated',
  ConnectionDeleted = 'connection.deleted',
  ConnectionTested = 'connection.tested',

  // SSH Operations
  SSHSessionStarted = 'ssh.session_started',
  SSHSessionEnded = 'ssh.session_ended',
  SSHCommandExecuted = 'ssh.command_executed',

  // Data Access
  DataExported = 'data.exported',
  DataImported = 'data.imported',
  ReportGenerated = 'report.generated',

  // Configuration
  SettingsChanged = 'settings.changed',
  CredentialAccessed = 'credential.accessed',
  CredentialModified = 'credential.modified',

  // Diagnostics
  DiagnosticStarted = 'diagnostic.started',
  DiagnosticCompleted = 'diagnostic.completed',

  // Security
  SecurityScanStarted = 'security.scan_started',
  SecurityScanCompleted = 'security.scan_completed',
  SensitiveDataAccessed = 'security.sensitive_access',

  // System
  ApplicationStarted = 'system.app_started',
  ApplicationStopped = 'system.app_stopped',
  ErrorOccurred = 'system.error',
}

export enum AuditSeverity {
  Info = 'info',
  Warning = 'warning',
  Critical = 'critical',
}

export interface AuditEvent {
  id: string;
  timestamp: Date;
  eventType: AuditEventType;
  severity: AuditSeverity;
  userId: string;
  userEmail?: string;
  action: string;
  resource?: string;
  resourceId?: string;
  details?: Record<string, unknown>;
  ipAddress?: string;
  userAgent?: string;
  success: boolean;
  errorMessage?: string;
  metadata?: Record<string, unknown>;
}

export interface AuditFilter {
  startDate?: Date;
  endDate?: Date;
  eventTypes?: AuditEventType[];
  userId?: string;
  severity?: AuditSeverity[];
  success?: boolean;
  resource?: string;
}

// ============================================================================
// State
// ============================================================================

interface AuditState {
  events: AuditEvent[];
  maxEvents: number;
  persistToBackend: boolean;
  currentUser: { id: string; email?: string } | null;
}

const state: AuditState = {
  events: [],
  maxEvents: 1000,
  persistToBackend: true,
  currentUser: null,
};

// ============================================================================
// Core Functions
// ============================================================================

/**
 * Generate a unique audit event ID
 */
function generateEventId(): string {
  return `audit_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * Get severity level for an event type
 */
function getEventSeverity(eventType: AuditEventType): AuditSeverity {
  const criticalEvents = [
    AuditEventType.LoginFailed,
    AuditEventType.CredentialModified,
    AuditEventType.SensitiveDataAccessed,
    AuditEventType.ErrorOccurred,
  ];

  const warningEvents = [
    AuditEventType.ConnectionDeleted,
    AuditEventType.DataExported,
    AuditEventType.SettingsChanged,
    AuditEventType.CredentialAccessed,
  ];

  if (criticalEvents.includes(eventType)) {
    return AuditSeverity.Critical;
  }
  if (warningEvents.includes(eventType)) {
    return AuditSeverity.Warning;
  }
  return AuditSeverity.Info;
}

/**
 * Set the current user for audit tracking
 */
export function setAuditUser(user: { id: string; email?: string } | null): void {
  state.currentUser = user;
}

/**
 * Log an audit event
 */
export async function logAuditEvent(
  eventType: AuditEventType,
  action: string,
  options?: {
    resource?: string;
    resourceId?: string;
    details?: Record<string, unknown>;
    success?: boolean;
    errorMessage?: string;
    metadata?: Record<string, unknown>;
    severity?: AuditSeverity;
  }
): Promise<AuditEvent> {
  const event: AuditEvent = {
    id: generateEventId(),
    timestamp: new Date(),
    eventType,
    severity: options?.severity || getEventSeverity(eventType),
    userId: state.currentUser?.id || 'anonymous',
    userEmail: state.currentUser?.email,
    action,
    resource: options?.resource,
    resourceId: options?.resourceId,
    details: options?.details,
    success: options?.success !== false,
    errorMessage: options?.errorMessage,
    metadata: options?.metadata,
  };

  // Store locally
  state.events.unshift(event);
  if (state.events.length > state.maxEvents) {
    state.events.pop();
  }

  // Log to standard logger
  const logLevel = event.severity === AuditSeverity.Critical ? 'warn' :
                   event.severity === AuditSeverity.Warning ? 'info' : 'debug';
  logger[logLevel](
    `[AUDIT] ${event.eventType}: ${event.action}`,
    { eventId: event.id, resource: event.resource, success: event.success },
    'Audit'
  );

  // Persist to backend if enabled
  if (state.persistToBackend) {
    try {
      await apiCall('audit_log_event', {
        event_type: event.eventType,
        action: event.action,
        user_id: event.userId,
        resource: event.resource,
        resource_id: event.resourceId,
        details: JSON.stringify(event.details),
        success: event.success,
        error_message: event.errorMessage,
      });
    } catch (error) {
      // Don't fail if backend persistence fails
      logger.warn('Failed to persist audit event to backend', { error }, 'Audit');
    }
  }

  return event;
}

// ============================================================================
// Convenience Functions
// ============================================================================

/**
 * Log a connection-related event
 */
export async function logConnectionEvent(
  action: 'created' | 'updated' | 'deleted' | 'tested',
  connectionId: string,
  connectionName: string,
  success: boolean = true,
  errorMessage?: string
): Promise<void> {
  const eventTypes: Record<string, AuditEventType> = {
    created: AuditEventType.ConnectionCreated,
    updated: AuditEventType.ConnectionUpdated,
    deleted: AuditEventType.ConnectionDeleted,
    tested: AuditEventType.ConnectionTested,
  };

  await logAuditEvent(eventTypes[action], `Connection ${action}: ${connectionName}`, {
    resource: 'connection',
    resourceId: connectionId,
    details: { connectionName },
    success,
    errorMessage,
  });
}

/**
 * Log an SSH session event
 */
export async function logSSHEvent(
  action: 'started' | 'ended' | 'command',
  sessionId: string,
  details?: { hostname?: string; command?: string }
): Promise<void> {
  const eventTypes: Record<string, AuditEventType> = {
    started: AuditEventType.SSHSessionStarted,
    ended: AuditEventType.SSHSessionEnded,
    command: AuditEventType.SSHCommandExecuted,
  };

  await logAuditEvent(eventTypes[action], `SSH ${action}`, {
    resource: 'ssh_session',
    resourceId: sessionId,
    details,
  });
}

/**
 * Log a data export event
 */
export async function logExportEvent(
  format: string,
  recordCount: number,
  destination?: string
): Promise<void> {
  await logAuditEvent(AuditEventType.DataExported, `Data exported as ${format}`, {
    resource: 'export',
    details: { format, recordCount, destination },
  });
}

/**
 * Log a diagnostic run
 */
export async function logDiagnosticEvent(
  action: 'started' | 'completed',
  diagnosticType: string,
  targetDevice?: string,
  findingsCount?: number
): Promise<void> {
  const eventType = action === 'started'
    ? AuditEventType.DiagnosticStarted
    : AuditEventType.DiagnosticCompleted;

  await logAuditEvent(eventType, `Diagnostic ${action}: ${diagnosticType}`, {
    resource: 'diagnostic',
    details: { diagnosticType, targetDevice, findingsCount },
  });
}

/**
 * Log a security-sensitive access
 */
export async function logSensitiveAccess(
  resourceType: string,
  resourceId: string,
  action: string
): Promise<void> {
  await logAuditEvent(
    AuditEventType.SensitiveDataAccessed,
    `Sensitive ${resourceType} accessed: ${action}`,
    {
      resource: resourceType,
      resourceId,
      severity: AuditSeverity.Critical,
    }
  );
}

/**
 * Log a settings change
 */
export async function logSettingsChange(
  settingKey: string,
  oldValue: unknown,
  newValue: unknown
): Promise<void> {
  await logAuditEvent(AuditEventType.SettingsChanged, `Setting changed: ${settingKey}`, {
    resource: 'settings',
    resourceId: settingKey,
    details: {
      key: settingKey,
      oldValue: typeof oldValue === 'string' && oldValue.length > 100 ? '[redacted]' : oldValue,
      newValue: typeof newValue === 'string' && newValue.length > 100 ? '[redacted]' : newValue,
    },
  });
}

// ============================================================================
// Query Functions
// ============================================================================

/**
 * Get audit events with optional filtering
 */
export function getAuditEvents(filter?: AuditFilter): AuditEvent[] {
  let events = [...state.events];

  if (filter) {
    if (filter.startDate) {
      events = events.filter(e => e.timestamp >= filter.startDate!);
    }
    if (filter.endDate) {
      events = events.filter(e => e.timestamp <= filter.endDate!);
    }
    if (filter.eventTypes?.length) {
      events = events.filter(e => filter.eventTypes!.includes(e.eventType));
    }
    if (filter.userId) {
      events = events.filter(e => e.userId === filter.userId);
    }
    if (filter.severity?.length) {
      events = events.filter(e => filter.severity!.includes(e.severity));
    }
    if (filter.success !== undefined) {
      events = events.filter(e => e.success === filter.success);
    }
    if (filter.resource) {
      events = events.filter(e => e.resource === filter.resource);
    }
  }

  return events;
}

/**
 * Get recent critical events
 */
export function getCriticalEvents(limit: number = 10): AuditEvent[] {
  return state.events
    .filter(e => e.severity === AuditSeverity.Critical)
    .slice(0, limit);
}

/**
 * Get failed operations
 */
export function getFailedOperations(limit: number = 10): AuditEvent[] {
  return state.events
    .filter(e => !e.success)
    .slice(0, limit);
}

/**
 * Export audit log as JSON
 */
export function exportAuditLog(filter?: AuditFilter): string {
  const events = getAuditEvents(filter);
  return JSON.stringify(events, null, 2);
}

/**
 * Export audit log as CSV
 */
export function exportAuditLogCSV(filter?: AuditFilter): string {
  const events = getAuditEvents(filter);
  const headers = ['timestamp', 'eventType', 'severity', 'userId', 'action', 'resource', 'success', 'errorMessage'];
  const rows = events.map(e => [
    e.timestamp.toISOString(),
    e.eventType,
    e.severity,
    e.userId,
    e.action,
    e.resource || '',
    e.success,
    e.errorMessage || '',
  ]);

  return [headers.join(','), ...rows.map(r => r.join(','))].join('\n');
}

/**
 * Clear local audit events
 */
export function clearLocalAuditEvents(): void {
  state.events = [];
  logger.info('Local audit events cleared', {}, 'Audit');
}

/**
 * Configure audit service
 */
export function configureAudit(options: {
  maxEvents?: number;
  persistToBackend?: boolean;
}): void {
  if (options.maxEvents !== undefined) {
    state.maxEvents = options.maxEvents;
  }
  if (options.persistToBackend !== undefined) {
    state.persistToBackend = options.persistToBackend;
  }
}

export default {
  // Core
  logAuditEvent,
  setAuditUser,
  // Convenience
  logConnectionEvent,
  logSSHEvent,
  logExportEvent,
  logDiagnosticEvent,
  logSensitiveAccess,
  logSettingsChange,
  // Query
  getAuditEvents,
  getCriticalEvents,
  getFailedOperations,
  exportAuditLog,
  exportAuditLogCSV,
  // Config
  clearLocalAuditEvents,
  configureAudit,
  // Types
  AuditEventType,
  AuditSeverity,
};
