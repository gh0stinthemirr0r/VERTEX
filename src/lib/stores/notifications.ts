import { writable, derived, get } from 'svelte/store';
import type { Readable, Writable } from 'svelte/store';

// =============================================================================
// Types & Interfaces
// =============================================================================

export type NotificationType = 'info' | 'success' | 'warning' | 'error';

export interface NotificationAction {
  label: string;
  onClick: () => void;
  variant?: 'primary' | 'secondary' | 'danger';
}

export interface Notification {
  id: string;
  type: NotificationType;
  title?: string;
  message: string;
  timestamp: Date;
  duration?: number; // Auto-dismiss duration in ms (0 = persistent)
  dismissible?: boolean;
  action?: NotificationAction;
  icon?: string;
  progress?: number; // 0-100 for progress notifications
  persistent?: boolean; // Survives page navigation
  category?: string; // For grouping/filtering
}

export interface NotificationState {
  notifications: Notification[];
  history: Notification[];
  isPaused: boolean;
  maxVisible: number;
  maxHistory: number;
  defaultDuration: number;
  position: 'top-right' | 'top-left' | 'bottom-right' | 'bottom-left' | 'top-center' | 'bottom-center';
}

// =============================================================================
// Constants
// =============================================================================

const DEFAULT_DURATION_MS = 5000;
const MAX_VISIBLE_NOTIFICATIONS = 5;
const MAX_HISTORY_LENGTH = 50;

const INITIAL_STATE: NotificationState = {
  notifications: [],
  history: [],
  isPaused: false,
  maxVisible: MAX_VISIBLE_NOTIFICATIONS,
  maxHistory: MAX_HISTORY_LENGTH,
  defaultDuration: DEFAULT_DURATION_MS,
  position: 'top-right',
};

// =============================================================================
// Notification Store
// =============================================================================

function createNotificationStore() {
  const { subscribe, set, update } = writable<NotificationState>({ ...INITIAL_STATE });
  
  // Track timeout IDs for cleanup
  const timeoutMap = new Map<string, ReturnType<typeof setTimeout>>();

  /**
   * Generate unique notification ID
   */
  const generateId = (): string => {
    return `notif-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`;
  };

  /**
   * Schedule auto-dismiss for a notification
   */
  const scheduleAutoDismiss = (id: string, duration: number): void => {
    if (duration <= 0) return;

    // Clear existing timeout if any
    const existingTimeout = timeoutMap.get(id);
    if (existingTimeout) {
      clearTimeout(existingTimeout);
    }

    const timeout = setTimeout(() => {
      dismiss(id);
      timeoutMap.delete(id);
    }, duration);

    timeoutMap.set(id, timeout);
  };

  /**
   * Add a new notification
   */
  const add = (
    options: Omit<Notification, 'id' | 'timestamp'> | string
  ): string => {
    const id = generateId();
    const timestamp = new Date();

    // Handle string shorthand
    const notification: Notification = typeof options === 'string'
      ? {
          id,
          timestamp,
          type: 'info',
          message: options,
          dismissible: true,
        }
      : {
          ...options,
          id,
          timestamp,
          dismissible: options.dismissible ?? true,
        };

    update(state => {
      // Add to beginning of array
      const notifications = [notification, ...state.notifications];
      
      // Limit visible notifications
      const visible = notifications.slice(0, state.maxVisible);
      
      // Move excess to history
      const overflow = notifications.slice(state.maxVisible);
      const history = [...overflow, ...state.history].slice(0, state.maxHistory);

      return {
        ...state,
        notifications: visible,
        history,
      };
    });

    // Schedule auto-dismiss
    const currentState = get({ subscribe });
    const duration = notification.duration ?? currentState.defaultDuration;
    if (!currentState.isPaused && duration > 0) {
      scheduleAutoDismiss(id, duration);
    }

    return id;
  };

  /**
   * Dismiss a notification by ID
   */
  const dismiss = (id: string): void => {
    // Clear timeout
    const timeout = timeoutMap.get(id);
    if (timeout) {
      clearTimeout(timeout);
      timeoutMap.delete(id);
    }

    update(state => {
      const notification = state.notifications.find(n => n.id === id);
      const notifications = state.notifications.filter(n => n.id !== id);
      
      // Add to history if not already there
      const history = notification && !notification.persistent
        ? [notification, ...state.history].slice(0, state.maxHistory)
        : state.history;

      return {
        ...state,
        notifications,
        history,
      };
    });
  };

  /**
   * Dismiss all notifications
   */
  const dismissAll = (): void => {
    // Clear all timeouts
    timeoutMap.forEach((timeout) => clearTimeout(timeout));
    timeoutMap.clear();

    update(state => ({
      ...state,
      notifications: [],
      history: [...state.notifications, ...state.history].slice(0, state.maxHistory),
    }));
  };

  /**
   * Update an existing notification
   */
  const updateNotification = (
    id: string,
    updates: Partial<Omit<Notification, 'id' | 'timestamp'>>
  ): void => {
    update(state => ({
      ...state,
      notifications: state.notifications.map(n =>
        n.id === id ? { ...n, ...updates } : n
      ),
    }));
  };

  /**
   * Pause auto-dismiss (useful for hover)
   */
  const pause = (): void => {
    update(state => ({ ...state, isPaused: true }));
    
    // Clear all pending timeouts
    timeoutMap.forEach((timeout) => clearTimeout(timeout));
    timeoutMap.clear();
  };

  /**
   * Resume auto-dismiss
   */
  const resume = (): void => {
    update(state => ({ ...state, isPaused: false }));
    
    // Reschedule all notifications
    const currentState = get({ subscribe });
    currentState.notifications.forEach(notification => {
      const duration = notification.duration ?? currentState.defaultDuration;
      if (duration > 0) {
        scheduleAutoDismiss(notification.id, duration);
      }
    });
  };

  /**
   * Clear history
   */
  const clearHistory = (): void => {
    update(state => ({ ...state, history: [] }));
  };

  /**
   * Configure store settings
   */
  const configure = (options: Partial<Pick<NotificationState, 'maxVisible' | 'maxHistory' | 'defaultDuration' | 'position'>>): void => {
    update(state => ({ ...state, ...options }));
  };

  // Convenience methods for different notification types
  const success = (message: string, options?: Partial<Omit<Notification, 'id' | 'timestamp' | 'type' | 'message'>>): string => {
    return add({ type: 'success', message, ...options });
  };

  const error = (message: string, options?: Partial<Omit<Notification, 'id' | 'timestamp' | 'type' | 'message'>>): string => {
    return add({ 
      type: 'error', 
      message, 
      duration: 0, // Errors are persistent by default
      ...options 
    });
  };

  const warning = (message: string, options?: Partial<Omit<Notification, 'id' | 'timestamp' | 'type' | 'message'>>): string => {
    return add({ 
      type: 'warning', 
      message, 
      duration: 8000, // Warnings last longer
      ...options 
    });
  };

  const info = (message: string, options?: Partial<Omit<Notification, 'id' | 'timestamp' | 'type' | 'message'>>): string => {
    return add({ type: 'info', message, ...options });
  };

  /**
   * Create a progress notification
   */
  const progress = (
    message: string,
    initialProgress = 0
  ): { id: string; update: (progress: number, message?: string) => void; complete: (message?: string) => void; fail: (message?: string) => void } => {
    const id = add({
      type: 'info',
      message,
      progress: initialProgress,
      duration: 0, // Progress notifications don't auto-dismiss
      dismissible: false,
    });

    return {
      id,
      update: (newProgress: number, newMessage?: string) => {
        updateNotification(id, {
          progress: Math.min(100, Math.max(0, newProgress)),
          ...(newMessage && { message: newMessage }),
        });
      },
      complete: (completeMessage?: string) => {
        updateNotification(id, {
          type: 'success',
          message: completeMessage ?? message,
          progress: 100,
          dismissible: true,
          duration: DEFAULT_DURATION_MS,
        });
        scheduleAutoDismiss(id, DEFAULT_DURATION_MS);
      },
      fail: (errorMessage?: string) => {
        updateNotification(id, {
          type: 'error',
          message: errorMessage ?? message,
          progress: undefined,
          dismissible: true,
        });
      },
    };
  };

  /**
   * Promise-based notification
   */
  const promise = <T>(
    promise: Promise<T>,
    options: {
      loading: string;
      success: string | ((result: T) => string);
      error: string | ((err: any) => string);
    }
  ): Promise<T> => {
    const tracker = progress(options.loading);

    return promise
      .then(result => {
        const message = typeof options.success === 'function' 
          ? options.success(result) 
          : options.success;
        tracker.complete(message);
        return result;
      })
      .catch(err => {
        const message = typeof options.error === 'function'
          ? options.error(err)
          : options.error;
        tracker.fail(message);
        throw err;
      });
  };

  return {
    subscribe,
    add,
    dismiss,
    dismissAll,
    update: updateNotification,
    pause,
    resume,
    clearHistory,
    configure,
    success,
    error,
    warning,
    info,
    progress,
    promise,
  };
}

// =============================================================================
// Store Exports
// =============================================================================

export const notifications = createNotificationStore();

// =============================================================================
// Derived Stores
// =============================================================================

export const visibleNotifications: Readable<Notification[]> = derived(
  notifications,
  ($state) => $state.notifications
);

export const notificationCount: Readable<number> = derived(
  notifications,
  ($state) => $state.notifications.length
);

export const hasNotifications: Readable<boolean> = derived(
  notifications,
  ($state) => $state.notifications.length > 0
);

export const notificationHistory: Readable<Notification[]> = derived(
  notifications,
  ($state) => $state.history
);

export const errorCount: Readable<number> = derived(
  notifications,
  ($state) => $state.notifications.filter(n => n.type === 'error').length
);

// =============================================================================
// Utility Functions
// =============================================================================

/**
 * Get icon for notification type
 */
export function getNotificationIcon(type: NotificationType): string {
  const icons: Record<NotificationType, string> = {
    success: 'check-circle',
    error: 'x-circle',
    warning: 'alert-triangle',
    info: 'info',
  };
  return icons[type];
}

/**
 * Get color classes for notification type
 */
export function getNotificationColors(type: NotificationType): {
  bg: string;
  border: string;
  text: string;
  icon: string;
} {
  const colors: Record<NotificationType, { bg: string; border: string; text: string; icon: string }> = {
    success: {
      bg: 'bg-emerald-500/10',
      border: 'border-emerald-500/30',
      text: 'text-emerald-400',
      icon: 'text-emerald-400',
    },
    error: {
      bg: 'bg-rose-500/10',
      border: 'border-rose-500/30',
      text: 'text-rose-400',
      icon: 'text-rose-400',
    },
    warning: {
      bg: 'bg-amber-500/10',
      border: 'border-amber-500/30',
      text: 'text-amber-400',
      icon: 'text-amber-400',
    },
    info: {
      bg: 'bg-blue-500/10',
      border: 'border-blue-500/30',
      text: 'text-blue-400',
      icon: 'text-blue-400',
    },
  };
  return colors[type];
}

/**
 * Format notification timestamp
 */
export function formatNotificationTime(timestamp: Date): string {
  const now = new Date();
  const diff = now.getTime() - timestamp.getTime();
  
  if (diff < 60000) return 'Just now';
  if (diff < 3600000) return `${Math.floor(diff / 60000)}m ago`;
  if (diff < 86400000) return `${Math.floor(diff / 3600000)}h ago`;
  
  return timestamp.toLocaleDateString('en-US', {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

// =============================================================================
// Backward Compatibility Layer
// =============================================================================
// The old API expected an array directly, so we create a derived store
// that returns just the notifications array for backward compatibility

export const notificationService = {
  ...notifications,
  // Override subscribe to return array directly for backward compatibility
  subscribe: (callback: (value: Notification[]) => void) => {
    return derived(notifications, ($state) => $state.notifications).subscribe(callback);
  },
};

