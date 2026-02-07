/**
 * VERTEX Keyboard Shortcuts Service
 *
 * Global keyboard shortcut system for navigation and actions.
 * Supports chord shortcuts (e.g., Ctrl+K followed by another key).
 */

import { writable, get } from 'svelte/store';
import { goto } from '$app/navigation';
import { browser } from '$app/environment';
import { settingsState } from '$lib/state/settings.svelte';

export interface Shortcut {
  key: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  meta?: boolean;
  description: string;
  category: string;
  action: () => void | Promise<void>;
}

export interface ShortcutGroup {
  category: string;
  shortcuts: Shortcut[];
}

// Store for showing the command palette / shortcut help
export const showCommandPalette = writable(false);
export const showShortcutHelp = writable(false);

// Store for current chord prefix (for multi-key shortcuts)
const chordPrefix = writable<string | null>(null);

// Registered shortcuts
const shortcuts = new Map<string, Shortcut>();

/**
 * Generate a key string from a keyboard event
 */
function getKeyString(e: KeyboardEvent): string {
  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push('Ctrl');
  if (e.shiftKey) parts.push('Shift');
  if (e.altKey) parts.push('Alt');

  // Normalize key names
  let key = e.key;
  if (key === ' ') key = 'Space';
  if (key.length === 1) key = key.toUpperCase();

  parts.push(key);
  return parts.join('+');
}

/**
 * Generate a key string from shortcut definition
 */
function shortcutToKeyString(shortcut: Omit<Shortcut, 'description' | 'category' | 'action'>): string {
  const parts: string[] = [];
  if (shortcut.ctrl || shortcut.meta) parts.push('Ctrl');
  if (shortcut.shift) parts.push('Shift');
  if (shortcut.alt) parts.push('Alt');
  parts.push(shortcut.key.toUpperCase());
  return parts.join('+');
}

/**
 * Register a keyboard shortcut
 */
export function registerShortcut(shortcut: Shortcut): () => void {
  const keyString = shortcutToKeyString(shortcut);
  shortcuts.set(keyString, shortcut);
  return () => shortcuts.delete(keyString);
}

/**
 * Register multiple shortcuts
 */
export function registerShortcuts(newShortcuts: Shortcut[]): () => void {
  const unregisters = newShortcuts.map(registerShortcut);
  return () => unregisters.forEach(fn => fn());
}

/**
 * Get all registered shortcuts grouped by category
 */
export function getShortcutGroups(): ShortcutGroup[] {
  const groups = new Map<string, Shortcut[]>();

  shortcuts.forEach(shortcut => {
    const existing = groups.get(shortcut.category) || [];
    existing.push(shortcut);
    groups.set(shortcut.category, existing);
  });

  return Array.from(groups.entries()).map(([category, categoryShortcuts]) => ({
    category,
    shortcuts: categoryShortcuts
  }));
}

/**
 * Format a shortcut for display
 */
export function formatShortcut(shortcut: Shortcut): string {
  const parts: string[] = [];
  if (shortcut.ctrl || shortcut.meta) parts.push('Ctrl');
  if (shortcut.shift) parts.push('Shift');
  if (shortcut.alt) parts.push('Alt');
  parts.push(shortcut.key.toUpperCase());
  return parts.join(' + ');
}

/**
 * Check if an element should block shortcuts (input, textarea, etc.)
 */
function shouldBlockShortcuts(target: EventTarget | null): boolean {
  if (!target || !(target instanceof HTMLElement)) return false;

  const tagName = target.tagName.toLowerCase();
  if (tagName === 'input' || tagName === 'textarea' || tagName === 'select') {
    return true;
  }

  if (target.isContentEditable) {
    return true;
  }

  return false;
}

/**
 * Handle keyboard events
 */
function handleKeyDown(e: KeyboardEvent): void {
  // Don't handle if typing in an input
  if (shouldBlockShortcuts(e.target)) {
    // Exception: Escape should always work
    if (e.key !== 'Escape') return;
  }

  const keyString = getKeyString(e);
  const currentChord = get(chordPrefix);

  // Check for chord completion
  if (currentChord) {
    const chordKey = `${currentChord} ${keyString}`;
    const shortcut = shortcuts.get(chordKey);

    if (shortcut) {
      e.preventDefault();
      chordPrefix.set(null);
      shortcut.action();
      return;
    }

    // Invalid chord, reset
    chordPrefix.set(null);
  }

  // Check for direct shortcut
  const shortcut = shortcuts.get(keyString);
  if (shortcut) {
    e.preventDefault();
    shortcut.action();
    return;
  }

  // Check if this is the start of a chord
  const isChordStart = Array.from(shortcuts.keys()).some(key => key.startsWith(`${keyString} `));
  if (isChordStart) {
    e.preventDefault();
    chordPrefix.set(keyString);
    // Reset chord after timeout
    setTimeout(() => chordPrefix.set(null), 1500);
  }
}

/**
 * Initialize the keyboard shortcuts system
 */
export function initKeyboardShortcuts(): () => void {
  if (!browser) return () => {};

  // Register default shortcuts
  const defaultShortcuts: Shortcut[] = [
    // Navigation
    {
      key: 'K',
      ctrl: true,
      description: 'Open command palette',
      category: 'Navigation',
      action: () => showCommandPalette.update(v => !v)
    },
    {
      key: '/',
      ctrl: true,
      description: 'Show keyboard shortcuts',
      category: 'Navigation',
      action: () => showShortcutHelp.update(v => !v)
    },
    {
      key: 'Escape',
      description: 'Close dialogs / Cancel',
      category: 'Navigation',
      action: () => {
        showCommandPalette.set(false);
        showShortcutHelp.set(false);
      }
    },
    {
      key: 'H',
      ctrl: true,
      shift: true,
      description: 'Go to Dashboard',
      category: 'Navigation',
      action: () => goto('/')
    },
    {
      key: 'G',
      ctrl: true,
      shift: true,
      description: 'Go to GHOSTSUITE',
      category: 'Navigation',
      action: () => goto('/ghostsuite')
    },
    {
      key: 'D',
      ctrl: true,
      shift: true,
      description: 'Go to Diagnostics',
      category: 'Navigation',
      action: () => goto('/diagnostics')
    },
    {
      key: 'P',
      ctrl: true,
      shift: true,
      description: 'Go to PA-GEN',
      category: 'Navigation',
      action: () => goto('/pa-gen')
    },
    {
      key: 'C',
      ctrl: true,
      shift: true,
      description: 'Go to CNTRL',
      category: 'Navigation',
      action: () => goto('/cntrl')
    },
    {
      key: 'U',
      ctrl: true,
      shift: true,
      description: 'Go to Utilities',
      category: 'Navigation',
      action: () => goto('/utilities')
    },
    {
      key: 'T',
      ctrl: true,
      shift: true,
      description: 'Go to GHOST Terminal',
      category: 'Navigation',
      action: () => goto('/ghost')
    },
    // Security
    {
      key: 'L',
      alt: true,
      description: 'Lock application',
      category: 'Security',
      action: () => settingsState.lock()
    }
  ];

  const unregister = registerShortcuts(defaultShortcuts);

  // Add event listener
  window.addEventListener('keydown', handleKeyDown);

  return () => {
    unregister();
    window.removeEventListener('keydown', handleKeyDown);
  };
}

export default {
  register: registerShortcut,
  registerMultiple: registerShortcuts,
  getGroups: getShortcutGroups,
  format: formatShortcut,
  init: initKeyboardShortcuts,
  showCommandPalette,
  showShortcutHelp
};
