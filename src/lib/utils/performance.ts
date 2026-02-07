/**
 * VERTEX Performance Monitoring Utilities
 *
 * Tools for measuring and tracking application performance.
 */

import { logger } from '$lib/services/logger';

// ============================================================================
// Types
// ============================================================================

export interface PerformanceMark {
  name: string;
  timestamp: number;
  metadata?: Record<string, unknown>;
}

export interface PerformanceMeasure {
  name: string;
  startMark: string;
  endMark: string;
  duration: number;
  metadata?: Record<string, unknown>;
}

export interface PerformanceMetrics {
  marks: PerformanceMark[];
  measures: PerformanceMeasure[];
  memory?: {
    usedJSHeapSize: number;
    totalJSHeapSize: number;
    jsHeapSizeLimit: number;
  };
}

// ============================================================================
// State
// ============================================================================

const marks: Map<string, PerformanceMark> = new Map();
const measures: PerformanceMeasure[] = [];
const timers: Map<string, number> = new Map();

// ============================================================================
// Marks & Measures
// ============================================================================

/**
 * Create a performance mark
 */
export function mark(name: string, metadata?: Record<string, unknown>): void {
  const perfMark: PerformanceMark = {
    name,
    timestamp: performance.now(),
    metadata,
  };
  marks.set(name, perfMark);

  // Also use native Performance API if available
  if (typeof performance !== 'undefined' && performance.mark) {
    try {
      performance.mark(name);
    } catch {
      // Ignore if mark already exists
    }
  }
}

/**
 * Measure time between two marks
 */
export function measure(
  name: string,
  startMark: string,
  endMark: string,
  metadata?: Record<string, unknown>
): PerformanceMeasure | null {
  const start = marks.get(startMark);
  const end = marks.get(endMark);

  if (!start || !end) {
    logger.warn(
      `Cannot measure "${name}": missing marks`,
      { startMark, endMark, hasStart: !!start, hasEnd: !!end },
      'Performance'
    );
    return null;
  }

  const perfMeasure: PerformanceMeasure = {
    name,
    startMark,
    endMark,
    duration: end.timestamp - start.timestamp,
    metadata,
  };

  measures.push(perfMeasure);

  // Use native Performance API if available
  if (typeof performance !== 'undefined' && performance.measure) {
    try {
      performance.measure(name, startMark, endMark);
    } catch {
      // Ignore errors
    }
  }

  return perfMeasure;
}

/**
 * Clear all marks and measures
 */
export function clearMarks(): void {
  marks.clear();
  measures.length = 0;

  if (typeof performance !== 'undefined') {
    try {
      performance.clearMarks();
      performance.clearMeasures();
    } catch {
      // Ignore errors
    }
  }
}

// ============================================================================
// Timers
// ============================================================================

/**
 * Start a timer
 */
export function startTimer(name: string): void {
  timers.set(name, performance.now());
}

/**
 * End a timer and get duration
 */
export function endTimer(name: string): number | null {
  const start = timers.get(name);
  if (start === undefined) {
    return null;
  }

  const duration = performance.now() - start;
  timers.delete(name);
  return duration;
}

/**
 * End a timer and log the result
 */
export function endTimerAndLog(name: string, context?: string): number | null {
  const duration = endTimer(name);
  if (duration !== null) {
    logger.debug(
      `Timer "${name}" completed in ${duration.toFixed(2)}ms`,
      { duration },
      context || 'Performance'
    );
  }
  return duration;
}

// ============================================================================
// Function Timing
// ============================================================================

/**
 * Time an async function execution
 */
export async function timeAsync<T>(
  name: string,
  fn: () => Promise<T>,
  options?: { log?: boolean; context?: string }
): Promise<{ result: T; duration: number }> {
  const start = performance.now();

  try {
    const result = await fn();
    const duration = performance.now() - start;

    if (options?.log !== false) {
      logger.debug(
        `${name} completed in ${duration.toFixed(2)}ms`,
        { duration },
        options?.context || 'Performance'
      );
    }

    return { result, duration };
  } catch (error) {
    const duration = performance.now() - start;
    logger.warn(
      `${name} failed after ${duration.toFixed(2)}ms`,
      { duration, error },
      options?.context || 'Performance'
    );
    throw error;
  }
}

/**
 * Time a sync function execution
 */
export function timeSync<T>(
  name: string,
  fn: () => T,
  options?: { log?: boolean; context?: string }
): { result: T; duration: number } {
  const start = performance.now();

  try {
    const result = fn();
    const duration = performance.now() - start;

    if (options?.log !== false) {
      logger.debug(
        `${name} completed in ${duration.toFixed(2)}ms`,
        { duration },
        options?.context || 'Performance'
      );
    }

    return { result, duration };
  } catch (error) {
    const duration = performance.now() - start;
    logger.warn(
      `${name} failed after ${duration.toFixed(2)}ms`,
      { duration, error },
      options?.context || 'Performance'
    );
    throw error;
  }
}

/**
 * Create a timed version of an async function
 */
export function withTiming<T extends (...args: any[]) => Promise<any>>(
  fn: T,
  name: string,
  options?: { log?: boolean; context?: string }
): T {
  return (async (...args: Parameters<T>): Promise<Awaited<ReturnType<T>>> => {
    const { result } = await timeAsync(name, () => fn(...args), options);
    return result;
  }) as T;
}

// ============================================================================
// Memory Monitoring
// ============================================================================

/**
 * Get current memory usage (if available)
 */
export function getMemoryUsage(): {
  usedJSHeapSize: number;
  totalJSHeapSize: number;
  jsHeapSizeLimit: number;
} | null {
  if (typeof performance !== 'undefined' && 'memory' in performance) {
    const memory = (performance as any).memory;
    return {
      usedJSHeapSize: memory.usedJSHeapSize,
      totalJSHeapSize: memory.totalJSHeapSize,
      jsHeapSizeLimit: memory.jsHeapSizeLimit,
    };
  }
  return null;
}

/**
 * Format bytes to human readable string
 */
export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(2))} ${sizes[i]}`;
}

/**
 * Log current memory usage
 */
export function logMemoryUsage(context?: string): void {
  const memory = getMemoryUsage();
  if (memory) {
    logger.debug(
      `Memory: ${formatBytes(memory.usedJSHeapSize)} / ${formatBytes(memory.totalJSHeapSize)}`,
      {
        used: memory.usedJSHeapSize,
        total: memory.totalJSHeapSize,
        limit: memory.jsHeapSizeLimit,
      },
      context || 'Performance'
    );
  }
}

// ============================================================================
// Metrics Collection
// ============================================================================

/**
 * Get all collected performance metrics
 */
export function getMetrics(): PerformanceMetrics {
  return {
    marks: Array.from(marks.values()),
    measures: [...measures],
    memory: getMemoryUsage() || undefined,
  };
}

/**
 * Get performance entries from native API
 */
export function getNativeEntries(type?: 'mark' | 'measure' | 'resource' | 'navigation'): PerformanceEntry[] {
  if (typeof performance !== 'undefined' && performance.getEntriesByType) {
    if (type) {
      return performance.getEntriesByType(type);
    }
    return performance.getEntries();
  }
  return [];
}

/**
 * Export metrics as JSON
 */
export function exportMetrics(): string {
  return JSON.stringify(getMetrics(), null, 2);
}

// ============================================================================
// Debounce & Throttle
// ============================================================================

/**
 * Debounce a function
 */
export function debounce<T extends (...args: any[]) => any>(
  fn: T,
  delay: number
): (...args: Parameters<T>) => void {
  let timeoutId: ReturnType<typeof setTimeout>;

  return (...args: Parameters<T>) => {
    clearTimeout(timeoutId);
    timeoutId = setTimeout(() => fn(...args), delay);
  };
}

/**
 * Throttle a function
 */
export function throttle<T extends (...args: any[]) => any>(
  fn: T,
  limit: number
): (...args: Parameters<T>) => void {
  let inThrottle = false;

  return (...args: Parameters<T>) => {
    if (!inThrottle) {
      fn(...args);
      inThrottle = true;
      setTimeout(() => (inThrottle = false), limit);
    }
  };
}

/**
 * Create a function that only runs once
 */
export function once<T extends (...args: any[]) => any>(fn: T): T {
  let called = false;
  let result: ReturnType<T>;

  return ((...args: Parameters<T>): ReturnType<T> => {
    if (!called) {
      called = true;
      result = fn(...args);
    }
    return result;
  }) as T;
}

export default {
  // Marks & Measures
  mark,
  measure,
  clearMarks,
  // Timers
  startTimer,
  endTimer,
  endTimerAndLog,
  // Function Timing
  timeAsync,
  timeSync,
  withTiming,
  // Memory
  getMemoryUsage,
  formatBytes,
  logMemoryUsage,
  // Metrics
  getMetrics,
  getNativeEntries,
  exportMetrics,
  // Utilities
  debounce,
  throttle,
  once,
};
