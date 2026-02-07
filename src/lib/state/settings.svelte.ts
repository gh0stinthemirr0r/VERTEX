// ═══════════════════════════════════════════════════════════════════════════════
// PA-TACENG Settings State (Svelte 5 Runes)
// Persistent settings storage using localStorage
// ═══════════════════════════════════════════════════════════════════════════════

import { invoke } from '@tauri-apps/api/core';
import { getThemeById, getDefaultTheme } from '$lib/themes/themes';

const STORAGE_KEY = 'vortex-settings';
const SESSION_INIT_KEY = 'vortex-session-initialized';

export type AuthMethod = 'pin' | 'password';
export type CredentialCycleInterval = 'never' | '1month' | '2months' | '3months';

export interface AppSettings {
	// Connection settings
	defaultTimeout: number;
	keepaliveInterval: number;
	maxRetries: number;
	connectionPoolSize: number;

	// Security settings
	rememberCredentials: boolean;
	autoLockTimeout: number;
	requireMfa: boolean;
	appLockEnabled: boolean;
	lockOnStartup: boolean;
	appLockPinHash: string | null;
	// Password authentication (alternative to PIN)
	appLockMethod: AuthMethod;
	appLockPasswordHash: string | null;
	// Credential cycling
	credentialCycleInterval: CredentialCycleInterval;
	pinLastSetAt: number | null;
	passwordLastSetAt: number | null;
	// API Vault protection
	apiVaultProtection: boolean;

	// Notification settings
	notifyCritical: boolean;
	notifyHigh: boolean;
	notifyMedium: boolean;
	soundEnabled: boolean;

	// Appearance settings
	theme: 'dark' | 'light' | 'system';
	colorTheme: string; // Theme ID from themes.ts
	accentColor: string;
	animationsEnabled: boolean;
	reducedMotion: boolean;

	// Advanced settings
	clearCacheOnRestart: boolean;
}

const defaultSettings: AppSettings = {
	// Connection
	defaultTimeout: 30,
	keepaliveInterval: 60,
	maxRetries: 3,
	connectionPoolSize: 5,

	// Security
	rememberCredentials: false,
	autoLockTimeout: 15,
	requireMfa: false,
	appLockEnabled: false,
	lockOnStartup: false,
	appLockPinHash: null,
	appLockMethod: 'pin',
	appLockPasswordHash: null,
	credentialCycleInterval: 'never',
	pinLastSetAt: null,
	passwordLastSetAt: null,
	apiVaultProtection: false,

	// Notifications
	notifyCritical: true,
	notifyHigh: true,
	notifyMedium: false,
	soundEnabled: true,

	// Appearance
	theme: 'dark',
	colorTheme: 'ghost',
	accentColor: 'cyan',
	animationsEnabled: true,
	reducedMotion: false,

	// Advanced
	clearCacheOnRestart: false
};

function loadSettings(): AppSettings {
	if (typeof window === 'undefined') return { ...defaultSettings };

	try {
		const stored = localStorage.getItem(STORAGE_KEY);
		if (stored) {
			const parsed = JSON.parse(stored);
			return { ...defaultSettings, ...parsed };
		}
	} catch (e) {
		console.error('Failed to load settings:', e);
	}
	return { ...defaultSettings };
}

function saveToStorage(settings: AppSettings): void {
	if (typeof window === 'undefined') return;

	try {
		localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
	} catch (e) {
		console.error('Failed to save settings:', e);
	}
}

class SettingsState {
	// Connection settings
	defaultTimeout = $state(defaultSettings.defaultTimeout);
	keepaliveInterval = $state(defaultSettings.keepaliveInterval);
	maxRetries = $state(defaultSettings.maxRetries);
	connectionPoolSize = $state(defaultSettings.connectionPoolSize);

	// Security settings
	rememberCredentials = $state(defaultSettings.rememberCredentials);
	autoLockTimeout = $state(defaultSettings.autoLockTimeout);
	requireMfa = $state(defaultSettings.requireMfa);
	appLockEnabled = $state(defaultSettings.appLockEnabled);
	lockOnStartup = $state(defaultSettings.lockOnStartup);
	appLockPinHash = $state<string | null>(defaultSettings.appLockPinHash);
	appLockMethod = $state<AuthMethod>(defaultSettings.appLockMethod);
	appLockPasswordHash = $state<string | null>(defaultSettings.appLockPasswordHash);
	credentialCycleInterval = $state<CredentialCycleInterval>(defaultSettings.credentialCycleInterval);
	pinLastSetAt = $state<number | null>(defaultSettings.pinLastSetAt);
	passwordLastSetAt = $state<number | null>(defaultSettings.passwordLastSetAt);
	apiVaultProtection = $state(defaultSettings.apiVaultProtection);

	// App lock state (not persisted)
	isLocked = $state(false);

	// Notification settings
	notifyCritical = $state(defaultSettings.notifyCritical);
	notifyHigh = $state(defaultSettings.notifyHigh);
	notifyMedium = $state(defaultSettings.notifyMedium);
	soundEnabled = $state(defaultSettings.soundEnabled);

	// Appearance settings
	theme = $state<'dark' | 'light' | 'system'>(defaultSettings.theme);
	colorTheme = $state(defaultSettings.colorTheme);
	accentColor = $state(defaultSettings.accentColor);
	animationsEnabled = $state(defaultSettings.animationsEnabled);
	reducedMotion = $state(defaultSettings.reducedMotion);

	// Advanced settings
	clearCacheOnRestart = $state(defaultSettings.clearCacheOnRestart);

	// State flags
	isLoaded = $state(false);
	isSaving = $state(false);
	saveSuccess = $state(false);

	// Session timeout tracking (per Security Standards Section 18.1)
	// Desktop: idle timeout 30 min, absolute timeout 12 hours
	private static readonly IDLE_TIMEOUT_MS = 30 * 60 * 1000; // 30 minutes
	private static readonly ABSOLUTE_TIMEOUT_MS = 12 * 60 * 60 * 1000; // 12 hours
	private static readonly TIMEOUT_CHECK_INTERVAL_MS = 60 * 1000; // Check every minute

	private sessionStartTime: number | null = null;
	private lastActivityTime: number | null = null;
	private timeoutCheckInterval: ReturnType<typeof setInterval> | null = null;

	constructor() {
		// Load settings on initialization (client-side only)
		if (typeof window !== 'undefined') {
			this.load();
		}
	}

	load() {
		const settings = loadSettings();

		// Connection
		this.defaultTimeout = settings.defaultTimeout;
		this.keepaliveInterval = settings.keepaliveInterval;
		this.maxRetries = settings.maxRetries;
		this.connectionPoolSize = settings.connectionPoolSize;

		// Security
		this.rememberCredentials = settings.rememberCredentials;
		this.autoLockTimeout = settings.autoLockTimeout;
		this.requireMfa = settings.requireMfa;
		this.appLockEnabled = settings.appLockEnabled;
		this.lockOnStartup = settings.lockOnStartup;
		this.appLockPinHash = settings.appLockPinHash;
		this.appLockMethod = settings.appLockMethod || 'pin';
		this.appLockPasswordHash = settings.appLockPasswordHash;
		this.credentialCycleInterval = settings.credentialCycleInterval || 'never';
		this.pinLastSetAt = settings.pinLastSetAt;
		this.passwordLastSetAt = settings.passwordLastSetAt;
		this.apiVaultProtection = settings.apiVaultProtection ?? false;

		// Notifications
		this.notifyCritical = settings.notifyCritical;
		this.notifyHigh = settings.notifyHigh;
		this.notifyMedium = settings.notifyMedium;
		this.soundEnabled = settings.soundEnabled;

		// Appearance
		this.theme = settings.theme;
		this.colorTheme = settings.colorTheme || 'ghost';
		this.accentColor = settings.accentColor;
		this.animationsEnabled = settings.animationsEnabled;
		this.reducedMotion = settings.reducedMotion;

		// Advanced
		this.clearCacheOnRestart = settings.clearCacheOnRestart;

		// Startup actions - only on actual first load, not module reloads
		// Use sessionStorage to track if we've already initialized this session
		const isFirstLoad = !sessionStorage.getItem(SESSION_INIT_KEY);
		if (isFirstLoad) {
			sessionStorage.setItem(SESSION_INIT_KEY, 'true');

			// Clear app cache if enabled
			if (this.clearCacheOnRestart) {
				this.clearAppCache();
			}

			// Lock on startup if enabled (supports both PIN and password)
			if (this.appLockEnabled && this.lockOnStartup && this.hasAuthConfigured) {
				this.isLocked = true;
			}
		}

		this.isLoaded = true;

		// Apply theme immediately
		this.applyTheme();
		this.applyColorTheme();
		this.applyAccentColor();
		this.applyMotionPreferences();
	}

	async save(): Promise<boolean> {
		this.isSaving = true;
		this.saveSuccess = false;

		try {
			const settings: AppSettings = {
				defaultTimeout: this.defaultTimeout,
				keepaliveInterval: this.keepaliveInterval,
				maxRetries: this.maxRetries,
				connectionPoolSize: this.connectionPoolSize,
				rememberCredentials: this.rememberCredentials,
				autoLockTimeout: this.autoLockTimeout,
				requireMfa: this.requireMfa,
				appLockEnabled: this.appLockEnabled,
				lockOnStartup: this.lockOnStartup,
				appLockPinHash: this.appLockPinHash,
				appLockMethod: this.appLockMethod,
				appLockPasswordHash: this.appLockPasswordHash,
				credentialCycleInterval: this.credentialCycleInterval,
				pinLastSetAt: this.pinLastSetAt,
				passwordLastSetAt: this.passwordLastSetAt,
				apiVaultProtection: this.apiVaultProtection,
				notifyCritical: this.notifyCritical,
				notifyHigh: this.notifyHigh,
				notifyMedium: this.notifyMedium,
				soundEnabled: this.soundEnabled,
				theme: this.theme,
				colorTheme: this.colorTheme,
				accentColor: this.accentColor,
				animationsEnabled: this.animationsEnabled,
				reducedMotion: this.reducedMotion,
				clearCacheOnRestart: this.clearCacheOnRestart
			};

			saveToStorage(settings);

			// Apply visual settings immediately
			this.applyTheme();
			this.applyColorTheme();
			this.applyAccentColor();
			this.applyMotionPreferences();

			this.isSaving = false;
			this.saveSuccess = true;

			// Clear success message after 2 seconds
			setTimeout(() => {
				this.saveSuccess = false;
			}, 2000);

			return true;
		} catch (e) {
			console.error('Failed to save settings:', e);
			this.isSaving = false;
			return false;
		}
	}

	resetToDefaults() {
		// Connection
		this.defaultTimeout = defaultSettings.defaultTimeout;
		this.keepaliveInterval = defaultSettings.keepaliveInterval;
		this.maxRetries = defaultSettings.maxRetries;
		this.connectionPoolSize = defaultSettings.connectionPoolSize;

		// Security
		this.rememberCredentials = defaultSettings.rememberCredentials;
		this.autoLockTimeout = defaultSettings.autoLockTimeout;
		this.requireMfa = defaultSettings.requireMfa;
		this.appLockEnabled = defaultSettings.appLockEnabled;
		this.lockOnStartup = defaultSettings.lockOnStartup;
		// Note: PIN hash is NOT reset to preserve security

		// Notifications
		this.notifyCritical = defaultSettings.notifyCritical;
		this.notifyHigh = defaultSettings.notifyHigh;
		this.notifyMedium = defaultSettings.notifyMedium;
		this.soundEnabled = defaultSettings.soundEnabled;

		// Appearance
		this.theme = defaultSettings.theme;
		this.colorTheme = defaultSettings.colorTheme;
		this.accentColor = defaultSettings.accentColor;
		this.animationsEnabled = defaultSettings.animationsEnabled;
		this.reducedMotion = defaultSettings.reducedMotion;

		// Advanced
		this.clearCacheOnRestart = defaultSettings.clearCacheOnRestart;
	}

	private applyTheme() {
		if (typeof document === 'undefined') return;

		const root = document.documentElement;

		if (this.theme === 'system') {
			const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
			root.setAttribute('data-theme', prefersDark ? 'dark' : 'light');
		} else {
			root.setAttribute('data-theme', this.theme);
		}
	}

	private applyColorTheme() {
		if (typeof document === 'undefined') return;

		const theme = getThemeById(this.colorTheme) || getDefaultTheme();
		const root = document.documentElement;
		const colors = theme.colors;

		// Set all theme CSS variables (prefixed)
		root.style.setProperty('--theme-primary', colors.primary);
		root.style.setProperty('--theme-secondary', colors.secondary);
		root.style.setProperty('--theme-accent', colors.accent);
		root.style.setProperty('--theme-primary-glow', colors.primaryGlow);
		root.style.setProperty('--theme-secondary-glow', colors.secondaryGlow);
		root.style.setProperty('--theme-bg-primary', colors.bgPrimary);
		root.style.setProperty('--theme-bg-secondary', colors.bgSecondary);
		root.style.setProperty('--theme-bg-tertiary', colors.bgTertiary);
		root.style.setProperty('--theme-bg-elevated', colors.bgElevated);
		root.style.setProperty('--theme-glass-bg', colors.glassBg);
		root.style.setProperty('--theme-glass-border', colors.glassBorder);
		root.style.setProperty('--theme-glass-border-hover', colors.glassBorderHover);
		root.style.setProperty('--theme-text-primary', colors.textPrimary);
		root.style.setProperty('--theme-text-secondary', colors.textSecondary);
		root.style.setProperty('--theme-text-tertiary', colors.textTertiary);
		root.style.setProperty('--theme-border-primary', colors.borderPrimary);
		root.style.setProperty('--theme-border-secondary', colors.borderSecondary);
		root.style.setProperty('--theme-success', colors.success);
		root.style.setProperty('--theme-warning', colors.warning);
		root.style.setProperty('--theme-error', colors.error);
		root.style.setProperty('--theme-info', colors.info);
		root.style.setProperty('--theme-racing-primary', colors.racingPrimary);
		root.style.setProperty('--theme-racing-secondary', colors.racingSecondary);
		root.style.setProperty('--theme-title-start', colors.titleStart);
		root.style.setProperty('--theme-title-end', colors.titleEnd);
		root.style.setProperty('--theme-section-stream', colors.sectionStream);
		root.style.setProperty('--theme-scrollbar-thumb', colors.scrollbarThumb);
		root.style.setProperty('--theme-scrollbar-track', colors.scrollbarTrack);

		// ═══════════════════════════════════════════════════════════════════════════
		// Override ALL base CSS variables from theme.css for full theme support
		// ═══════════════════════════════════════════════════════════════════════════

		// Primary neon colors
		root.style.setProperty('--neon-cyan', colors.primary);
		root.style.setProperty('--neon-cyan-pure', colors.primary);
		root.style.setProperty('--neon-cyan-bright', colors.primary);
		root.style.setProperty('--neon-violet', colors.secondary);
		root.style.setProperty('--neon-violet-pure', colors.secondary);
		root.style.setProperty('--neon-violet-bright', colors.secondary);
		root.style.setProperty('--neon-electric', colors.accent);
		root.style.setProperty('--neon-magenta', colors.secondary);
		root.style.setProperty('--accent-color', colors.accent);

		// Glow effects
		root.style.setProperty('--neon-cyan-glow', colors.primaryGlow);
		root.style.setProperty('--neon-violet-glow', colors.secondaryGlow);
		root.style.setProperty('--neon-magenta-glow', colors.secondaryGlow);
		root.style.setProperty('--neon-electric-glow', colors.primaryGlow);

		// Background colors
		root.style.setProperty('--bg-primary', colors.bgPrimary);
		root.style.setProperty('--bg-secondary', colors.bgSecondary);
		root.style.setProperty('--bg-tertiary', colors.bgTertiary);
		root.style.setProperty('--bg-elevated', colors.bgElevated);
		root.style.setProperty('--bg-overlay', colors.glassBg);
		root.style.setProperty('--bg-hover', colors.primaryGlow.replace('0.4', '0.05'));
		root.style.setProperty('--bg-active', colors.primaryGlow.replace('0.4', '0.1'));
		root.style.setProperty('--bg-selected', colors.primaryGlow.replace('0.4', '0.15'));

		// Text colors
		root.style.setProperty('--text-primary', colors.textPrimary);
		root.style.setProperty('--text-secondary', colors.textSecondary);
		root.style.setProperty('--text-tertiary', colors.textTertiary);
		root.style.setProperty('--text-muted', colors.textTertiary);
		root.style.setProperty('--text-inverse', colors.bgPrimary);

		// Border colors
		root.style.setProperty('--border-primary', colors.borderPrimary);
		root.style.setProperty('--border-secondary', colors.borderSecondary);
		root.style.setProperty('--border-tertiary', colors.borderSecondary);
		root.style.setProperty('--border-focus', colors.primary);
		root.style.setProperty('--border-error', colors.error);
		root.style.setProperty('--border-success', colors.success);
		root.style.setProperty('--border-warning', colors.warning);

		// Semantic colors
		root.style.setProperty('--color-success', colors.success);
		root.style.setProperty('--color-success-bg', colors.success.replace(')', ', 0.1)').replace('rgb', 'rgba').replace('#', 'rgba('));
		root.style.setProperty('--color-warning', colors.warning);
		root.style.setProperty('--color-error', colors.error);
		root.style.setProperty('--color-info', colors.info);

		// Glass effects
		root.style.setProperty('--glass-bg', colors.glassBg);
		root.style.setProperty('--glass-bg-light', colors.glassBg.replace('0.65', '0.55'));
		root.style.setProperty('--glass-bg-dark', colors.glassBg.replace('0.65', '0.8'));
		root.style.setProperty('--glass-border', colors.glassBorder);
		root.style.setProperty('--glass-border-hover', colors.glassBorderHover);
		root.style.setProperty('--glass-border-active', colors.glassBorderHover.replace('0.35', '0.5'));

		// Gradients - regenerate based on theme colors
		root.style.setProperty('--gradient-primary', `linear-gradient(135deg, ${colors.primary} 0%, ${colors.secondary} 100%)`);
		root.style.setProperty('--gradient-secondary', `linear-gradient(135deg, ${colors.secondary} 0%, ${colors.accent} 100%)`);
		root.style.setProperty('--gradient-success', `linear-gradient(135deg, ${colors.success} 0%, ${colors.primary} 100%)`);
		root.style.setProperty('--gradient-neon-sweep', `linear-gradient(90deg, transparent 0%, ${colors.primary} 20%, ${colors.secondary} 80%, transparent 100%)`);
		root.style.setProperty('--gradient-racing-diagonal', `linear-gradient(135deg, ${colors.primary} 0%, ${colors.secondary} 50%, ${colors.accent} 100%)`);
		root.style.setProperty('--gradient-radial-cyan', `radial-gradient(circle, ${colors.primary} 0%, transparent 70%)`);
		root.style.setProperty('--gradient-radial-violet', `radial-gradient(circle, ${colors.secondary} 0%, transparent 70%)`);
		root.style.setProperty('--gradient-mesh', `radial-gradient(at 20% 20%, ${colors.primaryGlow} 0%, transparent 50%), radial-gradient(at 80% 80%, ${colors.secondaryGlow} 0%, transparent 50%)`);

		// Neon glow shadows
		root.style.setProperty('--shadow-neon-cyan-sm', `0 0 10px ${colors.primaryGlow}`);
		root.style.setProperty('--shadow-neon-cyan-md', `0 0 20px ${colors.primaryGlow}`);
		root.style.setProperty('--shadow-neon-cyan-lg', `0 0 30px ${colors.primaryGlow}, 0 0 60px ${colors.primaryGlow.replace('0.4', '0.2')}`);
		root.style.setProperty('--shadow-neon-cyan-xl', `0 0 40px ${colors.primaryGlow}, 0 0 80px ${colors.primaryGlow.replace('0.4', '0.3')}`);
		root.style.setProperty('--shadow-neon-violet-sm', `0 0 10px ${colors.secondaryGlow}`);
		root.style.setProperty('--shadow-neon-violet-md', `0 0 20px ${colors.secondaryGlow}`);
		root.style.setProperty('--shadow-neon-violet-lg', `0 0 30px ${colors.secondaryGlow}, 0 0 60px ${colors.secondaryGlow.replace('0.4', '0.2')}`);
		root.style.setProperty('--shadow-neon-combined', `0 0 20px ${colors.primaryGlow}, 0 0 40px ${colors.secondaryGlow}`);

		// Set data attribute for CSS selectors
		root.setAttribute('data-color-theme', theme.id);
	}

	private applyAccentColor() {
		// Accent color is now handled by the color theme system
		// This function is kept for backward compatibility but doesn't override theme colors
		// The color theme's accent is used instead
	}

	private applyMotionPreferences() {
		if (typeof document === 'undefined') return;

		const root = document.documentElement;

		if (this.reducedMotion || !this.animationsEnabled) {
			root.classList.add('reduce-motion');
		} else {
			root.classList.remove('reduce-motion');
		}
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// App Lock / Authentication Management (PIN and Password)
	// ═══════════════════════════════════════════════════════════════════════════

	/**
	 * Hash a PIN using SHA-256 (frontend fallback, prefer backend)
	 */
	private async hashPinLocal(pin: string): Promise<string> {
		const encoder = new TextEncoder();
		const data = encoder.encode(pin + 'vertex-pin-salt-2024');
		const hashBuffer = await crypto.subtle.digest('SHA-256', data);
		const hashArray = Array.from(new Uint8Array(hashBuffer));
		return hashArray.map(b => b.toString(16).padStart(2, '0')).join('');
	}

	/**
	 * Set a new PIN (uses backend for secure hashing)
	 */
	async setPin(pin: string): Promise<boolean> {
		if (pin.length < 4 || pin.length > 8) {
			console.error('PIN must be 4-8 characters');
			return false;
		}

		try {
			// Try backend hashing first, fall back to local
			let hash: string;
			try {
				const result = await invoke<{ hash: string; method: string }>('auth_hash_pin', { pin });
				hash = result.hash;
			} catch {
				// Fallback to local hashing if backend unavailable
				hash = await this.hashPinLocal(pin);
			}

			this.appLockPinHash = hash;
			this.appLockMethod = 'pin';
			this.appLockPasswordHash = null; // Clear password if switching to PIN
			this.appLockEnabled = true;
			this.pinLastSetAt = Date.now();
			this.passwordLastSetAt = null; // Clear password timestamp
			await this.save();
			return true;
		} catch (e) {
			console.error('Failed to set PIN:', e);
			return false;
		}
	}

	/**
	 * Verify a PIN
	 */
	async verifyPin(pin: string): Promise<boolean> {
		if (!this.appLockPinHash) return false;

		try {
			// Try backend verification first
			try {
				return await invoke<boolean>('auth_verify_pin', {
					pin,
					hash: this.appLockPinHash
				});
			} catch {
				// Fallback to local verification
				const hash = await this.hashPinLocal(pin);
				return hash === this.appLockPinHash;
			}
		} catch (e) {
			console.error('Failed to verify PIN:', e);
			return false;
		}
	}

	/**
	 * Set a new password (uses Argon2id via backend - secure)
	 */
	async setPassword(password: string): Promise<boolean> {
		if (password.length < 8) {
			console.error('Password must be at least 8 characters');
			return false;
		}

		if (password.length > 128) {
			console.error('Password must be at most 128 characters');
			return false;
		}

		try {
			// Password MUST use backend Argon2id hashing
			const result = await invoke<{ hash: string; method: string }>('auth_hash_password', { password });

			this.appLockPasswordHash = result.hash;
			this.appLockMethod = 'password';
			this.appLockPinHash = null; // Clear PIN if switching to password
			this.appLockEnabled = true;
			this.passwordLastSetAt = Date.now();
			this.pinLastSetAt = null; // Clear PIN timestamp
			await this.save();
			return true;
		} catch (e) {
			console.error('Failed to set password:', e);
			return false;
		}
	}

	/**
	 * Verify a password
	 */
	async verifyPassword(password: string): Promise<boolean> {
		if (!this.appLockPasswordHash) return false;

		try {
			return await invoke<boolean>('auth_verify_password', {
				password,
				hash: this.appLockPasswordHash
			});
		} catch (e) {
			console.error('Failed to verify password:', e);
			return false;
		}
	}

	/**
	 * Validate password strength (returns feedback)
	 */
	async validatePasswordStrength(password: string): Promise<{
		score: number;
		strength: 'weak' | 'fair' | 'good' | 'strong';
		meetsRequirements: boolean;
		feedback: string[];
	}> {
		try {
			const result = await invoke<{
				score: number;
				strength: 'weak' | 'fair' | 'good' | 'strong';
				meets_requirements: boolean;
				feedback: string[];
			}>('auth_validate_password_strength', { password });

			return {
				score: result.score,
				strength: result.strength,
				meetsRequirements: result.meets_requirements,
				feedback: result.feedback
			};
		} catch (e) {
			// Fallback validation if backend unavailable
			const score = password.length >= 12 ? 5 : password.length >= 8 ? 3 : 1;
			return {
				score,
				strength: score >= 5 ? 'good' : score >= 3 ? 'fair' : 'weak',
				meetsRequirements: password.length >= 8,
				feedback: password.length < 8 ? ['Password must be at least 8 characters'] : []
			};
		}
	}

	/**
	 * Remove authentication and disable app lock
	 */
	async removeAuth(): Promise<void> {
		this.appLockPinHash = null;
		this.appLockPasswordHash = null;
		this.appLockEnabled = false;
		this.lockOnStartup = false;
		this.isLocked = false;
		await this.save();
	}

	/**
	 * Remove PIN and disable app lock (backward compatibility)
	 */
	async removePin(): Promise<void> {
		return this.removeAuth();
	}

	/**
	 * Lock the application
	 */
	lock(): void {
		if (this.appLockEnabled && this.hasAuthConfigured) {
			this.isLocked = true;
			// Stop session timeout tracking
			this.stopSession();
		}
	}

	/**
	 * Unlock the application with PIN or password (based on configured method)
	 */
	async unlock(credential: string): Promise<boolean> {
		let valid = false;

		if (this.appLockMethod === 'password' && this.appLockPasswordHash) {
			valid = await this.verifyPassword(credential);
		} else if (this.appLockPinHash) {
			valid = await this.verifyPin(credential);
		}

		if (valid) {
			this.isLocked = false;
			// Start session timeout tracking (per Security Standards Section 18.1)
			this.startSession();
			return true;
		}
		return false;
	}

	/**
	 * Reset authentication lock (used by secret recovery)
	 * Removes all auth, disables lock, and unlocks the app
	 */
	async resetPinLock(): Promise<void> {
		return this.removeAuth();
	}

	/**
	 * Check if PIN is configured
	 */
	get hasPinConfigured(): boolean {
		return this.appLockPinHash !== null;
	}

	/**
	 * Check if password is configured
	 */
	get hasPasswordConfigured(): boolean {
		return this.appLockPasswordHash !== null;
	}

	/**
	 * Check if any authentication is configured
	 */
	get hasAuthConfigured(): boolean {
		return this.hasPinConfigured || this.hasPasswordConfigured;
	}

	/**
	 * Get the current authentication method
	 */
	get currentAuthMethod(): AuthMethod {
		return this.appLockMethod;
	}

	/**
	 * Get the cycle interval in milliseconds
	 */
	private getCycleIntervalMs(): number | null {
		switch (this.credentialCycleInterval) {
			case '1month':
				return 30 * 24 * 60 * 60 * 1000; // 30 days
			case '2months':
				return 60 * 24 * 60 * 60 * 1000; // 60 days
			case '3months':
				return 90 * 24 * 60 * 60 * 1000; // 90 days
			case 'never':
			default:
				return null;
		}
	}

	/**
	 * Check if PIN needs to be cycled (changed)
	 */
	get isPinCycleRequired(): boolean {
		if (this.credentialCycleInterval === 'never' || !this.pinLastSetAt) {
			return false;
		}
		const intervalMs = this.getCycleIntervalMs();
		if (!intervalMs) return false;
		return Date.now() - this.pinLastSetAt >= intervalMs;
	}

	/**
	 * Check if password needs to be cycled (changed)
	 */
	get isPasswordCycleRequired(): boolean {
		if (this.credentialCycleInterval === 'never' || !this.passwordLastSetAt) {
			return false;
		}
		const intervalMs = this.getCycleIntervalMs();
		if (!intervalMs) return false;
		return Date.now() - this.passwordLastSetAt >= intervalMs;
	}

	/**
	 * Check if the current credential (PIN or password) needs to be cycled
	 */
	get isCredentialCycleRequired(): boolean {
		if (this.appLockMethod === 'password') {
			return this.isPasswordCycleRequired;
		}
		return this.isPinCycleRequired;
	}

	/**
	 * Get days until next credential cycle is required
	 */
	get daysUntilCycleRequired(): number | null {
		if (this.credentialCycleInterval === 'never') {
			return null;
		}
		const intervalMs = this.getCycleIntervalMs();
		if (!intervalMs) return null;

		const lastSetAt = this.appLockMethod === 'password' ? this.passwordLastSetAt : this.pinLastSetAt;
		if (!lastSetAt) return null;

		const elapsed = Date.now() - lastSetAt;
		const remaining = intervalMs - elapsed;
		if (remaining <= 0) return 0;
		return Math.ceil(remaining / (24 * 60 * 60 * 1000));
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// API Vault Protection
	// ═══════════════════════════════════════════════════════════════════════════

	/**
	 * Check if API vault protection can be enabled
	 * Requires either PIN or password to be configured
	 */
	get canEnableVaultProtection(): boolean {
		return this.hasAuthConfigured;
	}

	/**
	 * Enable API vault protection using the configured PIN/password
	 * This will re-encrypt all stored API keys with a key derived from the auth credential
	 */
	async enableVaultProtection(credential: string): Promise<{ success: boolean; error?: string }> {
		if (!this.hasAuthConfigured) {
			return { success: false, error: 'No PIN or password configured' };
		}

		// Verify the credential first
		let isValid = false;
		if (this.appLockMethod === 'password' && this.appLockPasswordHash) {
			isValid = await this.verifyPassword(credential);
		} else if (this.appLockPinHash) {
			isValid = await this.verifyPin(credential);
		}

		if (!isValid) {
			return { success: false, error: 'Invalid credential' };
		}

		try {
			// Get the appropriate hash for vault key derivation
			const authHash = this.appLockMethod === 'password'
				? this.appLockPasswordHash
				: this.appLockPinHash;

			// Call backend to re-encrypt vault with auth-derived key
			await invoke('vault_enable_protection', { authHash });

			this.apiVaultProtection = true;
			await this.save();
			return { success: true };
		} catch (e) {
			console.error('Failed to enable vault protection:', e);
			return { success: false, error: String(e) };
		}
	}

	/**
	 * Disable API vault protection
	 * This will re-encrypt all stored API keys with only machine-derived keys
	 */
	async disableVaultProtection(credential: string): Promise<{ success: boolean; error?: string }> {
		if (!this.apiVaultProtection) {
			return { success: false, error: 'Vault protection is not enabled' };
		}

		// Verify the credential first
		let isValid = false;
		if (this.appLockMethod === 'password' && this.appLockPasswordHash) {
			isValid = await this.verifyPassword(credential);
		} else if (this.appLockPinHash) {
			isValid = await this.verifyPin(credential);
		}

		if (!isValid) {
			return { success: false, error: 'Invalid credential' };
		}

		try {
			// Get the appropriate hash for decryption
			const authHash = this.appLockMethod === 'password'
				? this.appLockPasswordHash
				: this.appLockPinHash;

			// Call backend to re-encrypt vault with only machine-derived key
			await invoke('vault_disable_protection', { authHash });

			this.apiVaultProtection = false;
			await this.save();
			return { success: true };
		} catch (e) {
			console.error('Failed to disable vault protection:', e);
			return { success: false, error: String(e) };
		}
	}

	/**
	 * Check if vault protection is currently active
	 */
	get isVaultProtected(): boolean {
		return this.apiVaultProtection && this.hasAuthConfigured;
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Session Timeout Management (per Security Standards Section 18.1)
	// ═══════════════════════════════════════════════════════════════════════════

	/**
	 * Start or reset session timing
	 * Called when user successfully authenticates
	 */
	startSession(): void {
		const now = Date.now();
		this.sessionStartTime = now;
		this.lastActivityTime = now;

		// Start timeout checking if not already running
		if (!this.timeoutCheckInterval) {
			this.timeoutCheckInterval = setInterval(() => {
				this.checkSessionTimeout();
			}, SettingsState.TIMEOUT_CHECK_INTERVAL_MS);
		}
	}

	/**
	 * Update last activity timestamp
	 * Should be called on user interactions
	 */
	updateActivity(): void {
		if (this.sessionStartTime !== null && !this.isLocked) {
			this.lastActivityTime = Date.now();
		}
	}

	/**
	 * Check if session has timed out and lock if necessary
	 */
	private checkSessionTimeout(): void {
		// Only check if app lock is enabled and user is not already locked
		if (!this.appLockEnabled || this.isLocked || !this.hasAuthConfigured) {
			return;
		}

		const now = Date.now();

		// Check absolute timeout (12 hours)
		if (this.sessionStartTime !== null) {
			const sessionDuration = now - this.sessionStartTime;
			if (sessionDuration >= SettingsState.ABSOLUTE_TIMEOUT_MS) {
				console.log('[Security] Session absolute timeout reached (12 hours)');
				this.lockDueToTimeout('absolute');
				return;
			}
		}

		// Check idle timeout (30 minutes)
		if (this.lastActivityTime !== null) {
			const idleDuration = now - this.lastActivityTime;
			if (idleDuration >= SettingsState.IDLE_TIMEOUT_MS) {
				console.log('[Security] Session idle timeout reached (30 minutes)');
				this.lockDueToTimeout('idle');
				return;
			}
		}
	}

	/**
	 * Lock the app due to session timeout
	 */
	private lockDueToTimeout(reason: 'idle' | 'absolute'): void {
		this.isLocked = true;
		this.sessionStartTime = null;
		this.lastActivityTime = null;

		// Stop the timeout check interval
		if (this.timeoutCheckInterval) {
			clearInterval(this.timeoutCheckInterval);
			this.timeoutCheckInterval = null;
		}

		// Log the event (would integrate with audit logging in production)
		console.log(`[Security] App locked due to ${reason} timeout`);
	}

	/**
	 * Stop session timeout tracking
	 * Called when user manually locks or logs out
	 */
	stopSession(): void {
		this.sessionStartTime = null;
		this.lastActivityTime = null;

		if (this.timeoutCheckInterval) {
			clearInterval(this.timeoutCheckInterval);
			this.timeoutCheckInterval = null;
		}
	}

	/**
	 * Get remaining time until idle timeout (for UI display)
	 */
	get idleTimeoutRemaining(): number | null {
		if (!this.lastActivityTime || this.isLocked || !this.appLockEnabled) {
			return null;
		}
		const elapsed = Date.now() - this.lastActivityTime;
		const remaining = SettingsState.IDLE_TIMEOUT_MS - elapsed;
		return remaining > 0 ? remaining : 0;
	}

	/**
	 * Get remaining time until absolute timeout (for UI display)
	 */
	get absoluteTimeoutRemaining(): number | null {
		if (!this.sessionStartTime || this.isLocked || !this.appLockEnabled) {
			return null;
		}
		const elapsed = Date.now() - this.sessionStartTime;
		const remaining = SettingsState.ABSOLUTE_TIMEOUT_MS - elapsed;
		return remaining > 0 ? remaining : 0;
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Cache Management
	// ═══════════════════════════════════════════════════════════════════════════

	/**
	 * Clear app cache (localStorage) while preserving settings
	 */
	clearAppCache(): void {
		if (typeof window === 'undefined') return;

		const keysToPreserve = [STORAGE_KEY, SESSION_INIT_KEY];
		const keysToRemove: string[] = [];

		// Collect keys to remove
		for (let i = 0; i < localStorage.length; i++) {
			const key = localStorage.key(i);
			if (key && !keysToPreserve.includes(key)) {
				keysToRemove.push(key);
			}
		}

		// Remove cached data
		keysToRemove.forEach(key => {
			localStorage.removeItem(key);
		});

		console.log(`[Settings] Cleared ${keysToRemove.length} cached items on startup`);
	}

	/**
	 * Manually clear all app cache (can be called from UI)
	 */
	clearAllCache(): void {
		this.clearAppCache();
	}
}

export const settingsState = new SettingsState();
