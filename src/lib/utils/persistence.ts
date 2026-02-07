/**
 * VERTEX State Persistence Utilities
 *
 * Provides persistent storage for application state using localStorage
 * with fallback handling and type safety.
 */

import { logger } from '$lib/services/logger';

// ============================================================================
// Types
// ============================================================================

export interface PersistenceOptions {
  /** Storage key prefix */
  prefix?: string;
  /** Serializer function */
  serialize?: (value: unknown) => string;
  /** Deserializer function */
  deserialize?: (value: string) => unknown;
  /** Time-to-live in milliseconds (0 = no expiry) */
  ttl?: number;
  /** Storage backend ('local' | 'session') */
  storage?: 'local' | 'session';
}

interface StoredValue<T> {
  value: T;
  timestamp: number;
  ttl: number;
}

// ============================================================================
// Default Options
// ============================================================================

const DEFAULT_OPTIONS: Required<PersistenceOptions> = {
  prefix: 'vertex',
  serialize: JSON.stringify,
  deserialize: JSON.parse,
  ttl: 0,
  storage: 'local',
};

// ============================================================================
// Storage Access
// ============================================================================

function getStorage(type: 'local' | 'session'): Storage | null {
  try {
    const storage = type === 'local' ? localStorage : sessionStorage;
    // Test if storage is available
    const testKey = '__storage_test__';
    storage.setItem(testKey, testKey);
    storage.removeItem(testKey);
    return storage;
  } catch {
    return null;
  }
}

// ============================================================================
// Core Functions
// ============================================================================

/**
 * Save a value to persistent storage
 */
export function persist<T>(
  key: string,
  value: T,
  options: PersistenceOptions = {}
): boolean {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    logger.warn('Storage not available', { key }, 'Persistence');
    return false;
  }

  try {
    const fullKey = `${opts.prefix}:${key}`;
    const storedValue: StoredValue<T> = {
      value,
      timestamp: Date.now(),
      ttl: opts.ttl,
    };

    storage.setItem(fullKey, opts.serialize(storedValue));
    return true;
  } catch (error) {
    logger.error('Failed to persist value', { key, error }, 'Persistence');
    return false;
  }
}

/**
 * Retrieve a value from persistent storage
 */
export function retrieve<T>(
  key: string,
  defaultValue: T,
  options: PersistenceOptions = {}
): T {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return defaultValue;
  }

  try {
    const fullKey = `${opts.prefix}:${key}`;
    const raw = storage.getItem(fullKey);

    if (!raw) {
      return defaultValue;
    }

    const stored = opts.deserialize(raw) as StoredValue<T>;

    // Check TTL
    if (stored.ttl > 0) {
      const age = Date.now() - stored.timestamp;
      if (age > stored.ttl) {
        // Expired, remove and return default
        storage.removeItem(fullKey);
        return defaultValue;
      }
    }

    return stored.value;
  } catch (error) {
    logger.warn('Failed to retrieve value', { key, error }, 'Persistence');
    return defaultValue;
  }
}

/**
 * Remove a value from persistent storage
 */
export function remove(key: string, options: PersistenceOptions = {}): boolean {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return false;
  }

  try {
    const fullKey = `${opts.prefix}:${key}`;
    storage.removeItem(fullKey);
    return true;
  } catch {
    return false;
  }
}

/**
 * Check if a key exists in storage
 */
export function exists(key: string, options: PersistenceOptions = {}): boolean {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return false;
  }

  const fullKey = `${opts.prefix}:${key}`;
  return storage.getItem(fullKey) !== null;
}

/**
 * Clear all persisted values with the given prefix
 */
export function clearAll(options: PersistenceOptions = {}): number {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return 0;
  }

  const prefix = `${opts.prefix}:`;
  const keysToRemove: string[] = [];

  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (key?.startsWith(prefix)) {
      keysToRemove.push(key);
    }
  }

  keysToRemove.forEach(key => storage.removeItem(key));
  return keysToRemove.length;
}

/**
 * Get all keys with the given prefix
 */
export function keys(options: PersistenceOptions = {}): string[] {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return [];
  }

  const prefix = `${opts.prefix}:`;
  const result: string[] = [];

  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (key?.startsWith(prefix)) {
      result.push(key.slice(prefix.length));
    }
  }

  return result;
}

// ============================================================================
// Svelte Store Integration
// ============================================================================

import { writable, type Writable } from 'svelte/store';

/**
 * Create a Svelte store that automatically persists to storage
 */
export function persistentStore<T>(
  key: string,
  initialValue: T,
  options: PersistenceOptions = {}
): Writable<T> {
  // Get initial value from storage or use default
  const storedValue = retrieve<T>(key, initialValue, options);

  // Create the store
  const store = writable<T>(storedValue);

  // Subscribe to changes and persist
  store.subscribe(value => {
    persist(key, value, options);
  });

  return store;
}

/**
 * Create a Svelte store with debounced persistence
 */
export function debouncedPersistentStore<T>(
  key: string,
  initialValue: T,
  debounceMs: number = 500,
  options: PersistenceOptions = {}
): Writable<T> {
  const storedValue = retrieve<T>(key, initialValue, options);
  const store = writable<T>(storedValue);

  let timeoutId: ReturnType<typeof setTimeout>;

  store.subscribe(value => {
    clearTimeout(timeoutId);
    timeoutId = setTimeout(() => {
      persist(key, value, options);
    }, debounceMs);
  });

  return store;
}

// ============================================================================
// Batch Operations
// ============================================================================

/**
 * Persist multiple values at once
 */
export function persistBatch(
  entries: Record<string, unknown>,
  options: PersistenceOptions = {}
): boolean {
  let success = true;
  for (const [key, value] of Object.entries(entries)) {
    if (!persist(key, value, options)) {
      success = false;
    }
  }
  return success;
}

/**
 * Retrieve multiple values at once
 */
export function retrieveBatch<T extends Record<string, unknown>>(
  keys: (keyof T)[],
  defaults: T,
  options: PersistenceOptions = {}
): T {
  const result = { ...defaults };
  for (const key of keys) {
    result[key] = retrieve(key as string, defaults[key], options) as T[keyof T];
  }
  return result;
}

// ============================================================================
// Migration Support
// ============================================================================

/**
 * Migrate data from one key to another
 */
export function migrate(
  oldKey: string,
  newKey: string,
  options: PersistenceOptions = {}
): boolean {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return false;
  }

  try {
    const oldFullKey = `${opts.prefix}:${oldKey}`;
    const newFullKey = `${opts.prefix}:${newKey}`;

    const value = storage.getItem(oldFullKey);
    if (value) {
      storage.setItem(newFullKey, value);
      storage.removeItem(oldFullKey);
      logger.info(`Migrated ${oldKey} to ${newKey}`, {}, 'Persistence');
      return true;
    }
    return false;
  } catch {
    return false;
  }
}

/**
 * Get storage usage statistics
 */
export function getStorageStats(options: PersistenceOptions = {}): {
  totalKeys: number;
  totalSize: number;
  keyStats: Array<{ key: string; size: number }>;
} {
  const opts = { ...DEFAULT_OPTIONS, ...options };
  const storage = getStorage(opts.storage);

  if (!storage) {
    return { totalKeys: 0, totalSize: 0, keyStats: [] };
  }

  const prefix = `${opts.prefix}:`;
  const keyStats: Array<{ key: string; size: number }> = [];
  let totalSize = 0;

  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (key?.startsWith(prefix)) {
      const value = storage.getItem(key) || '';
      const size = key.length + value.length;
      keyStats.push({ key: key.slice(prefix.length), size });
      totalSize += size;
    }
  }

  return {
    totalKeys: keyStats.length,
    totalSize,
    keyStats: keyStats.sort((a, b) => b.size - a.size),
  };
}

export default {
  persist,
  retrieve,
  remove,
  exists,
  clearAll,
  keys,
  persistentStore,
  debouncedPersistentStore,
  persistBatch,
  retrieveBatch,
  migrate,
  getStorageStats,
};
