/**
 * VERTEX Centralized Logging Service
 *
 * Provides structured logging with levels, timestamps, and optional
 * backend forwarding for audit trails. Replaces scattered console.log calls.
 */

export type LogLevel = 'debug' | 'info' | 'warn' | 'error';

export interface LogEntry {
  level: LogLevel;
  message: string;
  timestamp: string;
  context?: string;
  data?: Record<string, unknown>;
  stack?: string;
}

export interface LoggerConfig {
  minLevel: LogLevel;
  enableConsole: boolean;
  enableStorage: boolean;
  maxStoredLogs: number;
  contextPrefix?: string;
}

const LOG_LEVELS: Record<LogLevel, number> = {
  debug: 0,
  info: 1,
  warn: 2,
  error: 3
};

const LOG_COLORS: Record<LogLevel, string> = {
  debug: '#6b7280',
  info: '#00f5ff',
  warn: '#ffaa00',
  error: '#ff3366'
};

class Logger {
  private config: LoggerConfig = {
    minLevel: 'info',
    enableConsole: true,
    enableStorage: true,
    maxStoredLogs: 500
  };

  private logs: LogEntry[] = [];
  private listeners: Set<(entry: LogEntry) => void> = new Set();

  constructor() {
    // Load config from localStorage if available
    if (typeof window !== 'undefined') {
      try {
        const stored = localStorage.getItem('vertex_logger_config');
        if (stored) {
          this.config = { ...this.config, ...JSON.parse(stored) };
        }
      } catch {
        // Use defaults
      }
    }
  }

  configure(config: Partial<LoggerConfig>): void {
    this.config = { ...this.config, ...config };
    if (typeof window !== 'undefined') {
      localStorage.setItem('vertex_logger_config', JSON.stringify(this.config));
    }
  }

  getConfig(): LoggerConfig {
    return { ...this.config };
  }

  private shouldLog(level: LogLevel): boolean {
    return LOG_LEVELS[level] >= LOG_LEVELS[this.config.minLevel];
  }

  private formatMessage(context: string | undefined, message: string): string {
    const prefix = context || this.config.contextPrefix;
    return prefix ? `[${prefix}] ${message}` : message;
  }

  private createEntry(
    level: LogLevel,
    message: string,
    context?: string,
    data?: Record<string, unknown>,
    error?: Error
  ): LogEntry {
    return {
      level,
      message: this.formatMessage(context, message),
      timestamp: new Date().toISOString(),
      context,
      data,
      stack: error?.stack
    };
  }

  private output(entry: LogEntry): void {
    if (!this.shouldLog(entry.level)) return;

    // Console output
    if (this.config.enableConsole) {
      const style = `color: ${LOG_COLORS[entry.level]}; font-weight: bold;`;
      const prefix = `%c[VERTEX ${entry.level.toUpperCase()}]`;
      const timestamp = new Date(entry.timestamp).toLocaleTimeString();

      switch (entry.level) {
        case 'debug':
          console.debug(prefix, style, timestamp, entry.message, entry.data || '');
          break;
        case 'info':
          console.info(prefix, style, timestamp, entry.message, entry.data || '');
          break;
        case 'warn':
          console.warn(prefix, style, timestamp, entry.message, entry.data || '');
          break;
        case 'error':
          console.error(prefix, style, timestamp, entry.message, entry.data || '', entry.stack || '');
          break;
      }
    }

    // Store log
    if (this.config.enableStorage) {
      this.logs.push(entry);
      if (this.logs.length > this.config.maxStoredLogs) {
        this.logs.shift();
      }
    }

    // Notify listeners
    this.listeners.forEach(listener => listener(entry));
  }

  debug(message: string, data?: Record<string, unknown>, context?: string): void {
    this.output(this.createEntry('debug', message, context, data));
  }

  info(message: string, data?: Record<string, unknown>, context?: string): void {
    this.output(this.createEntry('info', message, context, data));
  }

  warn(message: string, data?: Record<string, unknown>, context?: string): void {
    this.output(this.createEntry('warn', message, context, data));
  }

  error(message: string, error?: Error | unknown, context?: string): void {
    const err = error instanceof Error ? error : undefined;
    const data = error && !(error instanceof Error) ? { error } : undefined;
    this.output(this.createEntry('error', message, context, data, err));
  }

  /**
   * Create a child logger with a specific context
   */
  child(context: string): ContextLogger {
    return new ContextLogger(this, context);
  }

  /**
   * Subscribe to log events
   */
  subscribe(listener: (entry: LogEntry) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  /**
   * Get stored logs, optionally filtered by level
   */
  getLogs(minLevel?: LogLevel): LogEntry[] {
    if (!minLevel) return [...this.logs];
    const minLevelNum = LOG_LEVELS[minLevel];
    return this.logs.filter(log => LOG_LEVELS[log.level] >= minLevelNum);
  }

  /**
   * Clear stored logs
   */
  clearLogs(): void {
    this.logs = [];
  }

  /**
   * Export logs as JSON
   */
  exportLogs(): string {
    return JSON.stringify(this.logs, null, 2);
  }
}

class ContextLogger {
  constructor(
    private parent: Logger,
    private context: string
  ) {}

  debug(message: string, data?: Record<string, unknown>): void {
    this.parent.debug(message, data, this.context);
  }

  info(message: string, data?: Record<string, unknown>): void {
    this.parent.info(message, data, this.context);
  }

  warn(message: string, data?: Record<string, unknown>): void {
    this.parent.warn(message, data, this.context);
  }

  error(message: string, error?: Error | unknown): void {
    this.parent.error(message, error, this.context);
  }
}

// Singleton instance
export const logger = new Logger();

// Convenience exports for direct imports
export const { debug, info, warn, error } = {
  debug: logger.debug.bind(logger),
  info: logger.info.bind(logger),
  warn: logger.warn.bind(logger),
  error: logger.error.bind(logger)
};

export default logger;
