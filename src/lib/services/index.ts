/**
 * VERTEX Services Index
 *
 * Central export point for all application services.
 */

// Core Services
export { logger, createLogger } from './logger';
export type { LogLevel, LogEntry, Logger } from './logger';

export { default as keyboard, initKeyboardShortcuts, registerShortcut } from './keyboard';

// Enterprise Services
export { default as errorHandler, handleError, createErrorHandler, withErrorHandling } from './errorHandler';
export { ErrorCategory, ErrorSeverity, RecoveryStrategy } from './errorHandler';
export type { AppError } from './errorHandler';

export { default as rateLimit, acquireToken, withRateLimit, isRateLimited } from './rateLimit';

export { default as audit, logAuditEvent, setAuditUser } from './audit';
export { AuditEventType, AuditSeverity } from './audit';
export type { AuditEvent, AuditFilter } from './audit';

export { default as config, loadConfig, getConfig, saveConfig } from './config';
export type { AppConfig } from './config';

export {
  default as networkMonitor,
  initNetworkMonitor,
  getNetworkMetrics,
  getAllConnectionHealth,
  subscribeToHealth,
  ConnectionStatus,
} from './networkMonitor';
export type { ConnectionHealth, NetworkMetrics } from './networkMonitor';

// Feature Services (lazy imports to avoid circular dependencies)
export const getExportService = () => import('./export');
export const getGhostService = () => import('./ghost');
