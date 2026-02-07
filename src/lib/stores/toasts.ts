/**
 * VERTEX Toast Notification Store
 *
 * Centralized toast notification system for success, error, warning, and info messages.
 */

import { writable, derived, get } from 'svelte/store';

export type ToastType = 'success' | 'error' | 'warning' | 'info';

export interface Toast {
  id: string;
  type: ToastType;
  title: string;
  message?: string;
  duration?: number;
  dismissible?: boolean;
  action?: {
    label: string;
    onClick: () => void;
  };
  createdAt: number;
}

export interface ToastOptions {
  title: string;
  message?: string;
  duration?: number;
  dismissible?: boolean;
  action?: {
    label: string;
    onClick: () => void;
  };
}

const DEFAULT_DURATION = 5000;
const MAX_TOASTS = 5;

function createToastStore() {
  const { subscribe, update } = writable<Toast[]>([]);

  // Track timeout handles to clean up on manual dismiss
  const timeoutMap = new Map<string, ReturnType<typeof setTimeout>>();

  function generateId(): string {
    return `toast_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`;
  }

  function addToast(type: ToastType, options: ToastOptions): string {
    const id = generateId();
    const toast: Toast = {
      id,
      type,
      title: options.title,
      message: options.message,
      duration: options.duration ?? DEFAULT_DURATION,
      dismissible: options.dismissible ?? true,
      action: options.action,
      createdAt: Date.now()
    };

    update(toasts => {
      const newToasts = [toast, ...toasts];
      // Limit number of toasts, clean up timeouts for removed toasts
      if (newToasts.length > MAX_TOASTS) {
        const removed = newToasts.pop();
        if (removed) {
          const timeout = timeoutMap.get(removed.id);
          if (timeout) {
            clearTimeout(timeout);
            timeoutMap.delete(removed.id);
          }
        }
      }
      return newToasts;
    });

    // Auto-dismiss if duration is set
    if (toast.duration && toast.duration > 0) {
      const timeoutId = setTimeout(() => {
        timeoutMap.delete(id);
        dismiss(id);
      }, toast.duration);
      timeoutMap.set(id, timeoutId);
    }

    return id;
  }

  function dismiss(id: string): void {
    // Clean up timeout if toast is manually dismissed
    const timeout = timeoutMap.get(id);
    if (timeout) {
      clearTimeout(timeout);
      timeoutMap.delete(id);
    }
    update(toasts => toasts.filter(t => t.id !== id));
  }

  function dismissAll(): void {
    // Clean up all timeouts
    for (const timeout of timeoutMap.values()) {
      clearTimeout(timeout);
    }
    timeoutMap.clear();
    update(() => []);
  }

  return {
    subscribe,

    /**
     * Show a success toast
     */
    success(options: ToastOptions | string): string {
      const opts = typeof options === 'string' ? { title: options } : options;
      return addToast('success', opts);
    },

    /**
     * Show an error toast
     */
    error(options: ToastOptions | string): string {
      const opts = typeof options === 'string' ? { title: options } : options;
      // Errors stay longer by default
      return addToast('error', { duration: 8000, ...opts });
    },

    /**
     * Show a warning toast
     */
    warning(options: ToastOptions | string): string {
      const opts = typeof options === 'string' ? { title: options } : options;
      return addToast('warning', { duration: 6000, ...opts });
    },

    /**
     * Show an info toast
     */
    info(options: ToastOptions | string): string {
      const opts = typeof options === 'string' ? { title: options } : options;
      return addToast('info', opts);
    },

    /**
     * Show a promise-based toast (loading -> success/error)
     */
    async promise<T>(
      promise: Promise<T>,
      options: {
        loading: string;
        success: string | ((data: T) => string);
        error: string | ((err: unknown) => string);
      }
    ): Promise<T> {
      const id = addToast('info', {
        title: options.loading,
        duration: 0, // Don't auto-dismiss
        dismissible: false
      });

      try {
        const result = await promise;
        dismiss(id);
        const successMsg = typeof options.success === 'function'
          ? options.success(result)
          : options.success;
        addToast('success', { title: successMsg });
        return result;
      } catch (err) {
        dismiss(id);
        const errorMsg = typeof options.error === 'function'
          ? options.error(err)
          : options.error;
        addToast('error', { title: errorMsg });
        throw err;
      }
    },

    /**
     * Dismiss a specific toast
     */
    dismiss,

    /**
     * Dismiss all toasts
     */
    dismissAll,

    /**
     * Get current toasts
     */
    get(): Toast[] {
      return get({ subscribe });
    }
  };
}

export const toasts = createToastStore();

// Convenience exports
export const toast = {
  success: toasts.success,
  error: toasts.error,
  warning: toasts.warning,
  info: toasts.info,
  promise: toasts.promise,
  dismiss: toasts.dismiss,
  dismissAll: toasts.dismissAll
};

export default toasts;
