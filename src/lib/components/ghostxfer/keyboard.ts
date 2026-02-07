// GHOSTXFER - Keyboard Shortcuts Module
// Provides global keyboard shortcut handling

import { browser } from '$app/environment';

export interface ShortcutHandler {
	key: string;
	ctrl?: boolean;
	shift?: boolean;
	alt?: boolean;
	handler: () => void;
	description: string;
}

export interface ShortcutGroup {
	name: string;
	shortcuts: ShortcutHandler[];
}

// Global shortcuts registry
const shortcuts: Map<string, ShortcutHandler> = new Map();

/**
 * Generate a unique key for a shortcut combination
 */
function getShortcutKey(key: string, ctrl?: boolean, shift?: boolean, alt?: boolean): string {
	const parts: string[] = [];
	if (ctrl) parts.push('Ctrl');
	if (shift) parts.push('Shift');
	if (alt) parts.push('Alt');
	parts.push(key.toUpperCase());
	return parts.join('+');
}

/**
 * Register a keyboard shortcut
 */
export function registerShortcut(handler: ShortcutHandler): () => void {
	const key = getShortcutKey(handler.key, handler.ctrl, handler.shift, handler.alt);
	shortcuts.set(key, handler);

	// Return unregister function
	return () => {
		shortcuts.delete(key);
	};
}

/**
 * Unregister a keyboard shortcut
 */
export function unregisterShortcut(key: string, ctrl?: boolean, shift?: boolean, alt?: boolean): void {
	const shortcutKey = getShortcutKey(key, ctrl, shift, alt);
	shortcuts.delete(shortcutKey);
}

/**
 * Clear all shortcuts
 */
export function clearShortcuts(): void {
	shortcuts.clear();
}

/**
 * Get all registered shortcuts (for help display)
 */
export function getShortcuts(): ShortcutHandler[] {
	return Array.from(shortcuts.values());
}

/**
 * Format shortcut key for display
 */
export function formatShortcut(handler: ShortcutHandler): string {
	const parts: string[] = [];
	if (handler.ctrl) parts.push('Ctrl');
	if (handler.shift) parts.push('Shift');
	if (handler.alt) parts.push('Alt');
	parts.push(handler.key.toUpperCase());
	return parts.join('+');
}

/**
 * Global keyboard event handler
 */
function handleKeyDown(event: KeyboardEvent): void {
	// Don't handle shortcuts when typing in inputs
	const target = event.target as HTMLElement;
	if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable) {
		// Allow Escape in inputs
		if (event.key !== 'Escape') {
			return;
		}
	}

	const key = getShortcutKey(event.key, event.ctrlKey, event.shiftKey, event.altKey);
	const handler = shortcuts.get(key);

	if (handler) {
		event.preventDefault();
		handler.handler();
	}
}

/**
 * Initialize global keyboard listener
 */
export function initKeyboardShortcuts(): () => void {
	if (!browser) return () => {};

	document.addEventListener('keydown', handleKeyDown);

	return () => {
		document.removeEventListener('keydown', handleKeyDown);
	};
}

// Common shortcut definitions
export const COMMON_SHORTCUTS = {
	REFRESH: { key: 'F5', description: 'Refresh current view' },
	NEW_FOLDER: { key: 'F7', description: 'Create new folder' },
	DELETE: { key: 'Delete', description: 'Delete selected items' },
	SELECT_ALL: { key: 'a', ctrl: true, description: 'Select all items' },
	COPY: { key: 'c', ctrl: true, description: 'Copy selected items' },
	PASTE: { key: 'v', ctrl: true, description: 'Paste items' },
	ESCAPE: { key: 'Escape', description: 'Cancel / Close' },
	ENTER: { key: 'Enter', description: 'Open / Confirm' },
	UPLOAD: { key: 'u', ctrl: true, description: 'Upload files' },
	DOWNLOAD: { key: 'd', ctrl: true, description: 'Download files' },
	COMPARE: { key: 'k', ctrl: true, description: 'Compare folders' },
	SETTINGS: { key: ',', ctrl: true, description: 'Open settings' },
};
