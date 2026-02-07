<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, slide, scale } from 'svelte/transition';
	import { cubicOut, backOut, quintOut } from 'svelte/easing';
	import {
		Settings, Wifi, Shield, Bell, Database, Key, Save, RefreshCw,
		Check, Volume2, VolumeX, Trash2, Download, FileDown,
		Info, Zap, Lock, Unlock, Timer, HardDrive, FolderOpen,
		AlertTriangle, AlertCircle, Loader2, CheckCircle2, Palette,
		Terminal, FileText, ScrollText, Eye, EyeOff, KeyRound
	} from 'lucide-svelte';
	import { open as openDialog } from '@tauri-apps/plugin-dialog';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import { settingsState } from '$state/settings.svelte';
	import { themes, categoryLabels, type Theme } from '$lib/themes/themes';
	import { ghostLogService, eklipseLogService, omnnisLogService, paDiagLogService, DEFAULT_EKLIPSE_LOG_SETTINGS, DEFAULT_OMNNIS_LOG_SETTINGS } from '$lib/services/ghost';
	import type { LogSettings, EklipseLogSettings, OmnnisLogSettings } from '$lib/services/ghost';
	import { DEFAULT_LOG_SETTINGS } from '$lib/services/ghost/types';

	type SettingsTab = 'connection' | 'security' | 'notifications' | 'themes' | 'logging' | 'data' | 'about';

	let activeTab = $state<SettingsTab>('connection');
	let pageReady = $state(false);

	// Ghost SSH Logging settings
	let logSettings = $state<LogSettings>({ ...DEFAULT_LOG_SETTINGS });
	let logSettingsLoading = $state(false);
	let logSettingsSaving = $state(false);
	let logSettingsError = $state<string | null>(null);
	let defaultLogDirectory = $state('');

	// Eklipse Session Logging settings
	let eklipseLogSettings = $state<EklipseLogSettings>({ ...DEFAULT_EKLIPSE_LOG_SETTINGS });
	let eklipseLogSettingsLoading = $state(false);
	let eklipseLogSettingsSaving = $state(false);
	let eklipseLogSettingsError = $state<string | null>(null);
	let defaultEklipseLogDirectory = $state('');

	// Omnnis Session Logging settings
	let omnnisLogSettings = $state<OmnnisLogSettings>({ ...DEFAULT_OMNNIS_LOG_SETTINGS });
	let omnnisLogSettingsLoading = $state(false);
	let omnnisLogSettingsSaving = $state(false);
	let omnnisLogSettingsError = $state<string | null>(null);
	let defaultOmnnisLogDirectory = $state('');

	// PA-DIAG Logging settings
	let paDiagLogDirectory = $state('');

	// PIN dialog states
	let showSetPinDialog = $state(false);
	let showChangePinDialog = $state(false);
	let showRemovePinDialog = $state(false);
	let pinInput = $state('');
	let pinConfirmInput = $state('');
	let currentPinInput = $state('');
	let pinError = $state('');
	let pinLoading = $state(false);

	// Password dialog states
	let showSetPasswordDialog = $state(false);
	let showChangePasswordDialog = $state(false);
	let showRemovePasswordDialog = $state(false);
	let passwordInput = $state('');
	let passwordConfirmInput = $state('');
	let currentPasswordInput = $state('');
	let passwordError = $state('');
	let passwordLoading = $state(false);
	let showPasswordText = $state(false);
	let passwordStrength = $state<{
		score: number;
		strength: 'weak' | 'fair' | 'good' | 'strong';
		meetsRequirements: boolean;
		feedback: string[];
	} | null>(null);

	// API Vault protection dialog states
	let showEnableVaultDialog = $state(false);
	let showDisableVaultDialog = $state(false);
	let vaultCredentialInput = $state('');
	let vaultError = $state('');
	let vaultLoading = $state(false);

	onMount(async () => {
		setTimeout(() => pageReady = true, 100);
		await Promise.all([
			loadLogSettings(),
			loadEklipseLogSettings(),
			loadOmnnisLogSettings(),
			loadPaDiagLogDirectory()
		]);
	});

	async function loadLogSettings() {
		logSettingsLoading = true;
		logSettingsError = null;
		try {
			const [settings, defaultDir] = await Promise.all([
				ghostLogService.getLogSettings(),
				ghostLogService.getDefaultLogDirectory()
			]);
			logSettings = settings;
			defaultLogDirectory = defaultDir;
			// If log directory is empty, use the default
			if (!logSettings.logDirectory) {
				logSettings.logDirectory = defaultDir;
			}
		} catch (e) {
			console.error('Failed to load log settings:', e);
			logSettingsError = String(e);
		} finally {
			logSettingsLoading = false;
		}
	}

	async function saveLogSettings() {
		logSettingsSaving = true;
		logSettingsError = null;
		try {
			await ghostLogService.saveLogSettings(logSettings);
		} catch (e) {
			console.error('Failed to save log settings:', e);
			logSettingsError = String(e);
		} finally {
			logSettingsSaving = false;
		}
	}

	async function openLogDirectory() {
		try {
			await ghostLogService.openLogDirectory();
		} catch (e) {
			console.error('Failed to open log directory:', e);
		}
	}

	async function browseLogDirectory() {
		try {
			const selected = await openDialog({
				directory: true,
				multiple: false,
				title: 'Select Log Directory',
				defaultPath: logSettings.logDirectory || defaultLogDirectory
			});
			if (selected && typeof selected === 'string') {
				logSettings.logDirectory = selected;
				await saveLogSettings();
			}
		} catch (e) {
			console.error('Failed to browse for log directory:', e);
			logSettingsError = 'Failed to open folder picker';
		}
	}

	// Eklipse Session Logging functions
	async function loadEklipseLogSettings() {
		eklipseLogSettingsLoading = true;
		eklipseLogSettingsError = null;
		try {
			const [settings, defaultDir] = await Promise.all([
				eklipseLogService.getLogSettings(),
				eklipseLogService.getDefaultLogDirectory()
			]);
			eklipseLogSettings = settings;
			defaultEklipseLogDirectory = defaultDir;
			if (!eklipseLogSettings.logDirectory) {
				eklipseLogSettings.logDirectory = defaultDir;
			}
		} catch (e) {
			console.error('Failed to load Eklipse log settings:', e);
			eklipseLogSettingsError = String(e);
		} finally {
			eklipseLogSettingsLoading = false;
		}
	}

	async function saveEklipseLogSettings() {
		eklipseLogSettingsSaving = true;
		eklipseLogSettingsError = null;
		try {
			await eklipseLogService.saveLogSettings(eklipseLogSettings);
		} catch (e) {
			console.error('Failed to save Eklipse log settings:', e);
			eklipseLogSettingsError = String(e);
		} finally {
			eklipseLogSettingsSaving = false;
		}
	}

	async function openEklipseLogDirectory() {
		try {
			await eklipseLogService.openLogDirectory();
		} catch (e) {
			console.error('Failed to open Eklipse log directory:', e);
		}
	}

	async function browseEklipseLogDirectory() {
		try {
			const selected = await openDialog({
				directory: true,
				multiple: false,
				title: 'Select Eklipse Log Directory',
				defaultPath: eklipseLogSettings.logDirectory || defaultEklipseLogDirectory
			});
			if (selected && typeof selected === 'string') {
				eklipseLogSettings.logDirectory = selected;
				await saveEklipseLogSettings();
			}
		} catch (e) {
			console.error('Failed to browse for Eklipse log directory:', e);
			eklipseLogSettingsError = 'Failed to open folder picker';
		}
	}

	// Omnnis Session Logging functions
	async function loadOmnnisLogSettings() {
		omnnisLogSettingsLoading = true;
		omnnisLogSettingsError = null;
		try {
			const [settings, defaultDir] = await Promise.all([
				omnnisLogService.getLogSettings(),
				omnnisLogService.getDefaultLogDirectory()
			]);
			omnnisLogSettings = settings;
			defaultOmnnisLogDirectory = defaultDir;
			if (!omnnisLogSettings.logDirectory) {
				omnnisLogSettings.logDirectory = defaultDir;
			}
		} catch (e) {
			console.error('Failed to load Omnnis log settings:', e);
			omnnisLogSettingsError = String(e);
		} finally {
			omnnisLogSettingsLoading = false;
		}
	}

	async function saveOmnnisLogSettings() {
		omnnisLogSettingsSaving = true;
		omnnisLogSettingsError = null;
		try {
			await omnnisLogService.saveLogSettings(omnnisLogSettings);
		} catch (e) {
			console.error('Failed to save Omnnis log settings:', e);
			omnnisLogSettingsError = String(e);
		} finally {
			omnnisLogSettingsSaving = false;
		}
	}

	async function openOmnnisLogDirectory() {
		try {
			await omnnisLogService.openLogDirectory();
		} catch (e) {
			console.error('Failed to open Omnnis log directory:', e);
		}
	}

	async function browseOmnnisLogDirectory() {
		try {
			const selected = await openDialog({
				directory: true,
				multiple: false,
				title: 'Select Omnnis Log Directory',
				defaultPath: omnnisLogSettings.logDirectory || defaultOmnnisLogDirectory
			});
			if (selected && typeof selected === 'string') {
				omnnisLogSettings.logDirectory = selected;
				await saveOmnnisLogSettings();
			}
		} catch (e) {
			console.error('Failed to browse for Omnnis log directory:', e);
			omnnisLogSettingsError = 'Failed to open folder picker';
		}
	}

	// PA-DIAG Logging functions
	async function loadPaDiagLogDirectory() {
		try {
			paDiagLogDirectory = await paDiagLogService.getLogDirectory();
		} catch (e) {
			console.error('Failed to load PA-DIAG log directory:', e);
		}
	}

	async function openPaDiagLogDirectory() {
		try {
			await paDiagLogService.openLogDirectory();
		} catch (e) {
			console.error('Failed to open PA-DIAG log directory:', e);
		}
	}

	async function handleSetPin() {
		pinError = '';

		if (pinInput.length < 4 || pinInput.length > 8) {
			pinError = 'PIN must be 4-8 characters';
			return;
		}

		if (pinInput !== pinConfirmInput) {
			pinError = 'PINs do not match';
			return;
		}

		pinLoading = true;
		const success = await settingsState.setPin(pinInput);
		pinLoading = false;

		if (success) {
			showSetPinDialog = false;
			pinInput = '';
			pinConfirmInput = '';
		} else {
			pinError = 'Failed to set PIN';
		}
	}

	async function handleChangePin() {
		pinError = '';

		const valid = await settingsState.verifyPin(currentPinInput);
		if (!valid) {
			pinError = 'Current PIN is incorrect';
			return;
		}

		if (pinInput.length < 4 || pinInput.length > 8) {
			pinError = 'New PIN must be 4-8 characters';
			return;
		}

		if (pinInput !== pinConfirmInput) {
			pinError = 'New PINs do not match';
			return;
		}

		pinLoading = true;
		const success = await settingsState.setPin(pinInput);
		pinLoading = false;

		if (success) {
			showChangePinDialog = false;
			pinInput = '';
			pinConfirmInput = '';
			currentPinInput = '';
		} else {
			pinError = 'Failed to change PIN';
		}
	}

	async function handleRemovePin() {
		pinError = '';

		const valid = await settingsState.verifyPin(currentPinInput);
		if (!valid) {
			pinError = 'PIN is incorrect';
			return;
		}

		pinLoading = true;
		await settingsState.removePin();
		pinLoading = false;

		showRemovePinDialog = false;
		currentPinInput = '';
	}

	function closePinDialogs() {
		showSetPinDialog = false;
		showChangePinDialog = false;
		showRemovePinDialog = false;
		pinInput = '';
		pinConfirmInput = '';
		currentPinInput = '';
		pinError = '';
	}

	// Password handlers
	async function handleSetPassword() {
		passwordError = '';

		if (passwordInput.length < 8) {
			passwordError = 'Password must be at least 8 characters';
			return;
		}

		if (passwordInput.length > 128) {
			passwordError = 'Password must be at most 128 characters';
			return;
		}

		// Check password strength
		if (passwordStrength && !passwordStrength.meetsRequirements) {
			passwordError = 'Password does not meet requirements';
			return;
		}

		if (passwordInput !== passwordConfirmInput) {
			passwordError = 'Passwords do not match';
			return;
		}

		passwordLoading = true;
		const success = await settingsState.setPassword(passwordInput);
		passwordLoading = false;

		if (success) {
			closePasswordDialogs();
		} else {
			passwordError = 'Failed to set password';
		}
	}

	async function handleChangePassword() {
		passwordError = '';

		const valid = await settingsState.verifyPassword(currentPasswordInput);
		if (!valid) {
			passwordError = 'Current password is incorrect';
			return;
		}

		if (passwordInput.length < 8) {
			passwordError = 'New password must be at least 8 characters';
			return;
		}

		if (passwordStrength && !passwordStrength.meetsRequirements) {
			passwordError = 'Password does not meet requirements';
			return;
		}

		if (passwordInput !== passwordConfirmInput) {
			passwordError = 'New passwords do not match';
			return;
		}

		passwordLoading = true;
		const success = await settingsState.setPassword(passwordInput);
		passwordLoading = false;

		if (success) {
			closePasswordDialogs();
		} else {
			passwordError = 'Failed to change password';
		}
	}

	async function handleRemovePassword() {
		passwordError = '';

		const valid = await settingsState.verifyPassword(currentPasswordInput);
		if (!valid) {
			passwordError = 'Password is incorrect';
			return;
		}

		passwordLoading = true;
		await settingsState.removeAuth();
		passwordLoading = false;

		closePasswordDialogs();
	}

	function closePasswordDialogs() {
		showSetPasswordDialog = false;
		showChangePasswordDialog = false;
		showRemovePasswordDialog = false;
		passwordInput = '';
		passwordConfirmInput = '';
		currentPasswordInput = '';
		passwordError = '';
		passwordStrength = null;
		showPasswordText = false;
	}

	async function checkPasswordStrength() {
		if (passwordInput.length >= 4) {
			passwordStrength = await settingsState.validatePasswordStrength(passwordInput);
		} else {
			passwordStrength = null;
		}
	}

	function getStrengthColor(strength: string): string {
		switch (strength) {
			case 'weak': return 'var(--theme-error, #ff3366)';
			case 'fair': return 'var(--theme-warning, #ff9900)';
			case 'good': return 'var(--theme-info, #00aaff)';
			case 'strong': return 'var(--theme-success, #00ff88)';
			default: return 'var(--theme-text-tertiary)';
		}
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// API Vault Protection Handlers
	// ═══════════════════════════════════════════════════════════════════════════

	async function handleEnableVaultProtection() {
		vaultError = '';

		if (!vaultCredentialInput) {
			vaultError = settingsState.appLockMethod === 'password' ? 'Please enter your password' : 'Please enter your PIN';
			return;
		}

		vaultLoading = true;
		const result = await settingsState.enableVaultProtection(vaultCredentialInput);
		vaultLoading = false;

		if (result.success) {
			closeVaultDialogs();
		} else {
			vaultError = result.error || 'Failed to enable vault protection';
		}
	}

	async function handleDisableVaultProtection() {
		vaultError = '';

		if (!vaultCredentialInput) {
			vaultError = settingsState.appLockMethod === 'password' ? 'Please enter your password' : 'Please enter your PIN';
			return;
		}

		vaultLoading = true;
		const result = await settingsState.disableVaultProtection(vaultCredentialInput);
		vaultLoading = false;

		if (result.success) {
			closeVaultDialogs();
		} else {
			vaultError = result.error || 'Failed to disable vault protection';
		}
	}

	function closeVaultDialogs() {
		showEnableVaultDialog = false;
		showDisableVaultDialog = false;
		vaultCredentialInput = '';
		vaultError = '';
	}

	const tabs = [
		{ id: 'connection' as const, label: 'Connection', icon: Wifi, description: 'SSH & timeout settings' },
		{ id: 'security' as const, label: 'Security', icon: Shield, description: 'Auth & credentials' },
		{ id: 'notifications' as const, label: 'Notifications', icon: Bell, description: 'Alerts & sounds' },
		{ id: 'themes' as const, label: 'Themes', icon: Palette, description: 'Visual appearance' },
		{ id: 'logging' as const, label: 'Logging', icon: ScrollText, description: 'Session logs & output' },
		{ id: 'data' as const, label: 'Data & Storage', icon: Database, description: 'Cache & export' },
		{ id: 'about' as const, label: 'About', icon: Info, description: 'App information' }
	];

	// Theme selection
	function selectTheme(themeId: string) {
		settingsState.colorTheme = themeId;
		settingsState.save();
	}

	// Get themes grouped by category
	function getGroupedThemes() {
		const groups: { category: Theme['category']; label: string; themes: Theme[] }[] = [];
		const categories: Theme['category'][] = ['dark', 'vibrant', 'elegant', 'nature', 'retro'];

		for (const category of categories) {
			const categoryThemes = themes.filter(t => t.category === category);
			if (categoryThemes.length > 0) {
				groups.push({
					category,
					label: categoryLabels[category],
					themes: categoryThemes
				});
			}
		}
		return groups;
	}

	async function saveSettings() {
		await settingsState.save();
	}

	function resetToDefaults() {
		settingsState.resetToDefaults();
	}

	function getTabColor(tabId: SettingsTab): string {
		const colors: Record<SettingsTab, string> = {
			connection: '#00f5ff',
			security: '#ff3366',
			notifications: '#ffaa00',
			themes: '#bf00ff',
			logging: '#a855f7',
			data: '#00ffaa',
			about: '#00f5ff'
		};
		return colors[tabId];
	}
</script>

<div class="settings-page" class:ready={pageReady}>
	<!-- Ambient Background -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="grid-overlay"></div>
	</div>

	<!-- Header -->
	<header class="page-header glass-panel racing-trail">
		<div class="header-left">
			<div class="title-row">
				<div class="icon-wrapper pulse-glow">
					<Settings size={28} strokeWidth={1.5} />
				</div>
				<div class="title-content">
					<GlowText as="h1" color="cyan" size="2xl">Settings</GlowText>
					<p class="subtitle">Configure application preferences</p>
				</div>
			</div>
		</div>
		
		<div class="header-actions">
			<NeonButton variant="secondary" onclick={resetToDefaults}>
				<RefreshCw size={18} />
				Reset Defaults
			</NeonButton>
			<NeonButton
				variant="primary"
				onclick={saveSettings}
				loading={settingsState.isSaving}
				disabled={settingsState.isSaving}
			>
				{#if settingsState.saveSuccess}
					<CheckCircle2 size={18} />
					Saved!
				{:else if settingsState.isSaving}
					<Loader2 size={18} class="spin" />
					Saving...
				{:else}
					<Save size={18} />
					Save Changes
				{/if}
			</NeonButton>
		</div>
	</header>

	<!-- Main Content -->
	<div class="main-content">
		<!-- Navigation Sidebar -->
		<nav class="settings-nav glass-panel">
			<div class="nav-header">
				<span class="nav-title">Categories</span>
			</div>
			<div class="nav-list">
				{#each tabs as tab, i}
					<button
						class="nav-item"
						class:active={activeTab === tab.id}
						style="
							--tab-color: {getTabColor(tab.id)};
							animation-delay: {i * 50}ms;
						"
						onclick={() => activeTab = tab.id}
					>
						<div class="nav-icon">
							<svelte:component this={tab.icon} size={18} />
						</div>
						<div class="nav-content">
							<span class="nav-label">{tab.label}</span>
							<span class="nav-hint">{tab.description}</span>
						</div>
						{#if activeTab === tab.id}
							<div class="active-indicator"></div>
						{/if}
					</button>
				{/each}
			</div>
		</nav>

		<!-- Settings Content -->
		<div class="settings-content glass-panel">
			{#key activeTab}
				<div 
					class="settings-section"
					in:fly={{ x: 20, duration: 300, easing: cubicOut }}
				>
					{#if activeTab === 'connection'}
						<!-- Connection Settings -->
						<div class="section-header">
							<div class="section-icon" style="--icon-color: {getTabColor('connection')}">
								<Wifi size={22} />
							</div>
							<div class="section-title-content">
								<h2>Connection Settings</h2>
								<p>Configure SSH connection behavior and timeouts</p>
							</div>
						</div>

						<div class="settings-groups">
							<div class="settings-group">
								<h3 class="group-title">
									<Timer size={16} />
									Timeouts
								</h3>

								<div class="setting-item">
									<div class="setting-info">
										<label for="timeout">Command Timeout</label>
										<span class="setting-hint">Maximum time to wait for command response</span>
									</div>
									<div class="setting-control">
										<div class="number-input-wrapper">
											<input
												id="timeout"
												type="number"
												bind:value={settingsState.defaultTimeout}
												min="5"
												max="300"
											/>
											<span class="input-unit">sec</span>
										</div>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="keepalive">Keepalive Interval</label>
										<span class="setting-hint">Interval for sending keepalive packets</span>
									</div>
									<div class="setting-control">
										<div class="number-input-wrapper">
											<input
												id="keepalive"
												type="number"
												bind:value={settingsState.keepaliveInterval}
												min="10"
												max="300"
											/>
											<span class="input-unit">sec</span>
										</div>
									</div>
								</div>
							</div>

							<div class="settings-group">
								<h3 class="group-title">
									<Zap size={16} />
									Performance
								</h3>

								<div class="setting-item">
									<div class="setting-info">
										<label for="retries">Max Retries</label>
										<span class="setting-hint">Number of connection retry attempts</span>
									</div>
									<div class="setting-control">
										<div class="number-input-wrapper compact">
											<input
												id="retries"
												type="number"
												bind:value={settingsState.maxRetries}
												min="0"
												max="10"
											/>
										</div>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="poolsize">Connection Pool Size</label>
										<span class="setting-hint">Maximum concurrent connections</span>
									</div>
									<div class="setting-control">
										<div class="number-input-wrapper compact">
											<input
												id="poolsize"
												type="number"
												bind:value={settingsState.connectionPoolSize}
												min="1"
												max="20"
											/>
										</div>
									</div>
								</div>
							</div>
						</div>

					{:else if activeTab === 'security'}
						<!-- Security Settings -->
						<div class="section-header">
							<div class="section-icon" style="--icon-color: {getTabColor('security')}">
								<Shield size={22} />
							</div>
							<div class="section-title-content">
								<h2>Security Settings</h2>
								<p>Configure security and authentication options</p>
							</div>
						</div>

						<div class="settings-groups">
							<div class="settings-group">
								<h3 class="group-title">
									<Lock size={16} />
									Authentication
								</h3>

								<div class="setting-item">
									<div class="setting-info">
										<label>Remember Credentials</label>
										<span class="setting-hint">Store credentials in secure keychain</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={settingsState.rememberCredentials} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if settingsState.rememberCredentials}
														<Unlock size={12} />
													{:else}
														<Lock size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="autolock">Auto-Lock Timeout</label>
										<span class="setting-hint">Lock application after inactivity</span>
									</div>
									<div class="setting-control">
										<select id="autolock" bind:value={settingsState.autoLockTimeout} class="select-input">
											<option value={5}>5 minutes</option>
											<option value={15}>15 minutes</option>
											<option value={30}>30 minutes</option>
											<option value={60}>1 hour</option>
											<option value={0}>Never</option>
										</select>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Require MFA</label>
										<span class="setting-hint">Require multi-factor authentication</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={settingsState.requireMfa} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if settingsState.requireMfa}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>
							</div>

							<div class="settings-group">
								<h3 class="group-title">
									<Shield size={16} />
									App Lock
								</h3>
								<p class="group-description">Protect the application with a PIN or password</p>

								<div class="setting-item">
									<div class="setting-info">
										<label>Enable App Lock</label>
										<span class="setting-hint">Require authentication to access the application</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input
												type="checkbox"
												checked={settingsState.appLockEnabled}
												onchange={(e) => {
													if (!e.currentTarget.checked) {
														// Disabling - show confirmation based on current method
														if (settingsState.hasPasswordConfigured) {
															showRemovePasswordDialog = true;
														} else {
															showRemovePinDialog = true;
														}
													} else if (!settingsState.hasAuthConfigured) {
														// Enabling without auth - show set PIN dialog (default)
														showSetPinDialog = true;
													} else {
														settingsState.appLockEnabled = true;
													}
												}}
												disabled={!settingsState.hasAuthConfigured && !settingsState.appLockEnabled}
											/>
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if settingsState.appLockEnabled}
														<Lock size={12} />
													{:else}
														<Unlock size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Lock on Startup</label>
										<span class="setting-hint">Require authentication when application starts</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input
												type="checkbox"
												bind:checked={settingsState.lockOnStartup}
												disabled={!settingsState.appLockEnabled}
											/>
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if settingsState.lockOnStartup}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="credential-cycle">Credential Cycling</label>
										<span class="setting-hint">Require periodic PIN/password changes</span>
									</div>
									<div class="setting-control">
										<select
											id="credential-cycle"
											bind:value={settingsState.credentialCycleInterval}
											class="select-input"
											disabled={!settingsState.hasAuthConfigured}
										>
											<option value="never">Never</option>
											<option value="1month">1 Month</option>
											<option value="2months">2 Months</option>
											<option value="3months">3 Months</option>
										</select>
									</div>
								</div>

								{#if settingsState.hasAuthConfigured && settingsState.credentialCycleInterval !== 'never'}
									<div class="setting-item cycle-status">
										<div class="setting-info">
											<label>Next Change Due</label>
											<span class="setting-hint">
												{#if settingsState.isCredentialCycleRequired}
													<span class="cycle-warning">Change required now</span>
												{:else if settingsState.daysUntilCycleRequired !== null}
													In {settingsState.daysUntilCycleRequired} day{settingsState.daysUntilCycleRequired === 1 ? '' : 's'}
												{:else}
													Not set
												{/if}
											</span>
										</div>
									</div>
								{/if}

								<!-- Current auth method indicator -->
								{#if settingsState.hasAuthConfigured}
									<div class="setting-item">
										<div class="setting-info">
											<label>Current Method</label>
											<span class="setting-hint">
												{settingsState.hasPasswordConfigured ? 'Password (Argon2id secured)' : 'PIN (SHA-256 secured)'}
											</span>
										</div>
										<div class="setting-control">
											<span class="auth-method-badge" class:password={settingsState.hasPasswordConfigured}>
												{#if settingsState.hasPasswordConfigured}
													<Key size={14} />
													Password
												{:else}
													<KeyRound size={14} />
													PIN
												{/if}
											</span>
										</div>
									</div>
								{/if}

								<!-- PIN Actions -->
								<div class="auth-section">
									<h4 class="auth-section-title">
										<KeyRound size={14} />
										PIN Authentication
									</h4>
									<p class="auth-section-hint">Quick 4-8 character access code</p>
									<div class="action-buttons">
										{#if settingsState.hasPinConfigured}
											<NeonButton variant="secondary" size="sm" onclick={() => showChangePinDialog = true}>
												<Key size={16} />
												Change PIN
											</NeonButton>
											<NeonButton variant="ghost" size="sm" onclick={() => showRemovePinDialog = true}>
												<Trash2 size={16} />
												Remove PIN
											</NeonButton>
										{:else}
											<NeonButton variant="primary" size="sm" onclick={() => showSetPinDialog = true} disabled={settingsState.hasPasswordConfigured}>
												<Key size={16} />
												Set PIN
											</NeonButton>
											{#if settingsState.hasPasswordConfigured}
												<span class="auth-note">Remove password first to switch to PIN</span>
											{/if}
										{/if}
									</div>
								</div>

								<!-- Password Actions -->
								<div class="auth-section">
									<h4 class="auth-section-title">
										<Key size={14} />
										Password Authentication
									</h4>
									<p class="auth-section-hint">Stronger security with Argon2id hashing</p>
									<div class="action-buttons">
										{#if settingsState.hasPasswordConfigured}
											<NeonButton variant="secondary" size="sm" onclick={() => showChangePasswordDialog = true}>
												<Key size={16} />
												Change Password
											</NeonButton>
											<NeonButton variant="ghost" size="sm" onclick={() => showRemovePasswordDialog = true}>
												<Trash2 size={16} />
												Remove Password
											</NeonButton>
										{:else}
											<NeonButton variant="primary" size="sm" onclick={() => showSetPasswordDialog = true} disabled={settingsState.hasPinConfigured}>
												<Key size={16} />
												Set Password
											</NeonButton>
											{#if settingsState.hasPinConfigured}
												<span class="auth-note">Remove PIN first to switch to password</span>
											{/if}
										{/if}
									</div>
								</div>
							</div>

							<div class="settings-group">
								<h3 class="group-title">
									<Key size={16} />
									Credential Management
								</h3>
								<p class="group-description">Manage stored credentials and sessions</p>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm">
										<Key size={16} />
										Manage Stored Credentials
									</NeonButton>
									<NeonButton variant="ghost" size="sm">
										<Trash2 size={16} />
										Clear All Credentials
									</NeonButton>
								</div>
							</div>

							<div class="settings-group">
								<h3 class="group-title">
									<Database size={16} />
									API Vault Protection
								</h3>
								<p class="group-description">Secure your stored API keys with your PIN or password</p>

								<div class="setting-item">
									<div class="setting-info">
										<label>Vault Protection</label>
										<span class="setting-hint">
											{#if settingsState.isVaultProtected}
												API keys are encrypted with your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'}
											{:else if settingsState.canEnableVaultProtection}
												Add an extra layer of security to your stored API keys
											{:else}
												Set up a PIN or password first to enable vault protection
											{/if}
										</span>
									</div>
									<div class="setting-control">
										{#if settingsState.isVaultProtected}
											<span class="status-badge protected">
												<Lock size={14} />
												Protected
											</span>
										{:else}
											<span class="status-badge unprotected">
												<Unlock size={14} />
												Unprotected
											</span>
										{/if}
									</div>
								</div>

								<div class="action-buttons">
									{#if settingsState.isVaultProtected}
										<NeonButton
											variant="ghost"
											size="sm"
											onclick={() => showDisableVaultDialog = true}
										>
											<Unlock size={16} />
											Disable Vault Protection
										</NeonButton>
									{:else}
										<NeonButton
											variant="primary"
											size="sm"
											onclick={() => showEnableVaultDialog = true}
											disabled={!settingsState.canEnableVaultProtection}
										>
											<Lock size={16} />
											Enable Vault Protection
										</NeonButton>
										{#if !settingsState.canEnableVaultProtection}
											<span class="auth-note">Configure a PIN or password first</span>
										{/if}
									{/if}
								</div>

								{#if settingsState.canEnableVaultProtection && !settingsState.isVaultProtected}
									<div class="vault-info-box">
										<Info size={16} />
										<div class="vault-info-content">
											<strong>About Vault Protection</strong>
											<p>When enabled, your API keys will be encrypted using a key derived from both your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'} and machine identifiers. This means:</p>
											<ul>
												<li>API keys cannot be decrypted without your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'}</li>
												<li>If you forget your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'}, you will need to re-enter your API keys</li>
												<li>Provides defense-in-depth even if someone gains access to your device</li>
											</ul>
										</div>
									</div>
								{/if}
							</div>
						</div>

					{:else if activeTab === 'notifications'}
						<!-- Notification Settings -->
						<div class="section-header">
							<div class="section-icon" style="--icon-color: {getTabColor('notifications')}">
								<Bell size={22} />
							</div>
							<div class="section-title-content">
								<h2>Notification Settings</h2>
								<p>Configure alerts and notification preferences</p>
							</div>
						</div>

						<div class="settings-groups">
							<div class="settings-group">
								<h3 class="group-title">
									<AlertTriangle size={16} />
									Finding Alerts
								</h3>

								<div class="setting-item">
									<div class="setting-info">
										<div class="setting-label-row">
											<span class="severity-dot critical"></span>
											<label>Critical Findings</label>
										</div>
										<span class="setting-hint">Alert on critical severity findings</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={settingsState.notifyCritical} />
											<span class="toggle-track critical">
												<span class="toggle-thumb">
													{#if settingsState.notifyCritical}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<div class="setting-label-row">
											<span class="severity-dot high"></span>
											<label>High Severity</label>
										</div>
										<span class="setting-hint">Alert on high severity findings</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={settingsState.notifyHigh} />
											<span class="toggle-track high">
												<span class="toggle-thumb">
													{#if settingsState.notifyHigh}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<div class="setting-label-row">
											<span class="severity-dot medium"></span>
											<label>Medium Severity</label>
										</div>
										<span class="setting-hint">Alert on medium severity findings</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={settingsState.notifyMedium} />
											<span class="toggle-track medium">
												<span class="toggle-thumb">
													{#if settingsState.notifyMedium}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>
							</div>

							<div class="settings-group">
								<h3 class="group-title">
									{#if settingsState.soundEnabled}
										<Volume2 size={16} />
									{:else}
										<VolumeX size={16} />
									{/if}
									Sound
								</h3>

								<div class="setting-item">
									<div class="setting-info">
										<label>Sound Effects</label>
										<span class="setting-hint">Play sounds for notifications</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={settingsState.soundEnabled} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if settingsState.soundEnabled}
														<Volume2 size={12} />
													{:else}
														<VolumeX size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>
							</div>
						</div>

					{:else if activeTab === 'themes'}
						<!-- Theme Settings -->
						<div class="section-header">
							<div class="section-icon" style="--icon-color: {getTabColor('themes')}">
								<Palette size={22} />
							</div>
							<div class="section-title-content">
								<h2>Themes</h2>
								<p>Customize the visual appearance of VERTEX</p>
							</div>
						</div>

						<div class="themes-container">
							{#each getGroupedThemes() as group}
								<div class="theme-category">
									<h3 class="category-title">{group.label}</h3>
									<div class="themes-grid">
										{#each group.themes as theme}
											<button
												class="theme-card"
												class:active={settingsState.colorTheme === theme.id}
												onclick={() => selectTheme(theme.id)}
												style="
													--theme-preview-primary: {theme.colors.primary};
													--theme-preview-secondary: {theme.colors.secondary};
													--theme-preview-accent: {theme.colors.accent};
													--theme-preview-bg: {theme.colors.bgPrimary};
													--theme-preview-bg-secondary: {theme.colors.bgSecondary};
													--theme-preview-racing-primary: {theme.colors.racingPrimary};
													--theme-preview-racing-secondary: {theme.colors.racingSecondary};
												"
											>
												<div class="theme-preview">
													<div class="preview-bg">
														<div class="preview-orb orb-1"></div>
														<div class="preview-orb orb-2"></div>
													</div>
													<div class="preview-content">
														<div class="preview-header">
															<div class="preview-dot"></div>
															<div class="preview-title-bar"></div>
														</div>
														<div class="preview-body">
															<div class="preview-sidebar">
																<div class="preview-nav-item"></div>
																<div class="preview-nav-item active"></div>
																<div class="preview-nav-item"></div>
															</div>
															<div class="preview-main">
																<div class="preview-card"></div>
																<div class="preview-card sm"></div>
															</div>
														</div>
													</div>
													<div class="preview-racing-light"></div>
												</div>
												<div class="theme-info">
													<span class="theme-name">{theme.name}</span>
													<span class="theme-desc">{theme.description}</span>
												</div>
												{#if settingsState.colorTheme === theme.id}
													<div class="theme-active-badge">
														<Check size={12} />
														Active
													</div>
												{/if}
												{#if theme.id === 'ghost'}
													<div class="theme-default-badge">Default</div>
												{/if}
											</button>
										{/each}
									</div>
								</div>
							{/each}
						</div>

					{:else if activeTab === 'logging'}
						<!-- Logging Settings -->
						<div class="section-header">
							<div class="section-icon" style="--icon-color: {getTabColor('logging')}">
								<ScrollText size={22} />
							</div>
							<div class="section-title-content">
								<h2>Logging</h2>
								<p>Configure session logging for Ghost SSH Manager</p>
							</div>
						</div>

						<div class="settings-groups">
							<div class="settings-group ghost-logging-section">
								<h3 class="group-title">
									<Terminal size={16} />
									Ghost SSH Session Logging
								</h3>
								<p class="group-description">Automatically log all SSH session output to files</p>

								{#if logSettingsError}
									<div class="log-settings-error">
										<AlertCircle size={14} />
										{logSettingsError}
									</div>
								{/if}

								<div class="setting-item">
									<div class="setting-info">
										<label>Enable Session Logging</label>
										<span class="setting-hint">Automatically log all SSH session output to files</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={logSettings.enabled} onchange={saveLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if logSettings.enabled}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="log-directory">Log Directory</label>
										<span class="setting-hint">Where session logs are saved</span>
									</div>
									<div class="setting-control log-path-control">
										<input
											id="log-directory"
											type="text"
											class="text-input log-path-input"
											bind:value={logSettings.logDirectory}
											placeholder={defaultLogDirectory}
											onblur={saveLogSettings}
										/>
										<button class="open-folder-btn" title="Browse for log folder" onclick={browseLogDirectory}>
											<FolderOpen size={16} />
										</button>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="log-name-format">Log Filename Format</label>
										<span class="setting-hint">Pattern for log file names</span>
									</div>
									<div class="setting-control">
										<select
											id="log-name-format"
											class="select-input"
											bind:value={logSettings.nameFormat}
											onchange={saveLogSettings}
										>
											<option value="device_datetime">device_datetime (DEVICENAME_DATE_TIME.log)</option>
											<option value="datetime_device">datetime_device (DATE_TIME_DEVICENAME.log)</option>
										</select>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Include Timestamps</label>
										<span class="setting-hint">Add timestamps to each line in the log</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={logSettings.includeTimestamps} onchange={saveLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if logSettings.includeTimestamps}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Include ANSI Codes</label>
										<span class="setting-hint">Preserve terminal colors in logs (larger files)</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={logSettings.includeAnsiCodes} onchange={saveLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if logSettings.includeAnsiCodes}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log User Input</label>
										<span class="setting-hint">Include commands you type in the logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={logSettings.includeInput} onchange={saveLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if logSettings.includeInput}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="log-format-preview">
									<div class="preview-header">
										<FileText size={14} />
										<span>Example log filename:</span>
									</div>
									<code class="log-filename-preview">
										{#if logSettings.nameFormat === 'device_datetime'}
											DEVICENAME_20260202_0906.log
										{:else}
											20260202_0906_DEVICENAME.log
										{/if}
									</code>
								</div>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm" onclick={openLogDirectory}>
										<FolderOpen size={16} />
										Open Log Folder
									</NeonButton>
								</div>
							</div>

							<!-- Eklipse Session Logging Section -->
							<div class="settings-group eklipse-logging-section">
								<h3 class="group-title">
									<Zap size={16} />
									Eklipse Session Logging
								</h3>
								<p class="group-description">Log monitoring sessions with HTML reports and structured logs</p>

								{#if eklipseLogSettingsError}
									<div class="log-settings-error">
										<AlertCircle size={14} />
										{eklipseLogSettingsError}
									</div>
								{/if}

								<div class="setting-item">
									<div class="setting-info">
										<label>Enable Session Logging</label>
										<span class="setting-hint">Automatically log all Eklipse monitoring sessions</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.enabled} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.enabled}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="eklipse-log-directory">Log Directory</label>
										<span class="setting-hint">Where session logs and HTML reports are saved</span>
									</div>
									<div class="setting-control log-path-control">
										<input
											id="eklipse-log-directory"
											type="text"
											class="text-input log-path-input"
											bind:value={eklipseLogSettings.logDirectory}
											placeholder={defaultEklipseLogDirectory}
											onblur={saveEklipseLogSettings}
										/>
										<button class="open-folder-btn" title="Browse for log folder" onclick={browseEklipseLogDirectory}>
											<FolderOpen size={16} />
										</button>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Generate HTML Reports</label>
										<span class="setting-hint">Create beautiful HTML reports for each session</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.generateHtml} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.generateHtml}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Generate Log Files</label>
										<span class="setting-hint">Create structured .log files with timestamps</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.generateLog} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.generateLog}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Metrics</label>
										<span class="setting-hint">Include metric data points in logs (can be verbose)</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.logMetrics} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.logMetrics}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Commands</label>
										<span class="setting-hint">Include executed commands in logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.logCommands} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.logCommands}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Firewall Logs</label>
										<span class="setting-hint">Include firewall log entries captured during session</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.logFirewallLogs} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.logFirewallLogs}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Console Output</label>
										<span class="setting-hint">Include console entries in logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={eklipseLogSettings.logConsole} onchange={saveEklipseLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if eklipseLogSettings.logConsole}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="log-format-preview">
									<div class="preview-header">
										<FileText size={14} />
										<span>Session output:</span>
									</div>
									<code class="log-filename-preview">
										{#if eklipseLogSettings.generateHtml && eklipseLogSettings.generateLog}
											HOSTNAME_2026-02-03_14-30-52.html + .log
										{:else if eklipseLogSettings.generateHtml}
											HOSTNAME_2026-02-03_14-30-52.html
										{:else if eklipseLogSettings.generateLog}
											HOSTNAME_2026-02-03_14-30-52.log
										{:else}
											(logging disabled)
										{/if}
									</code>
								</div>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm" onclick={openEklipseLogDirectory}>
										<FolderOpen size={16} />
										Open Log Folder
									</NeonButton>
								</div>
							</div>

							<!-- Omnnis Session Logging Section -->
							<div class="settings-group omnnis-logging-section">
								<h3 class="group-title">
									<Eye size={16} />
									Omnnis Session Logging
								</h3>
								<p class="group-description">Log predictive monitoring sessions with HTML reports and structured logs</p>

								{#if omnnisLogSettingsError}
									<div class="log-settings-error">
										<AlertCircle size={14} />
										{omnnisLogSettingsError}
									</div>
								{/if}

								<div class="setting-item">
									<div class="setting-info">
										<label>Enable Logging</label>
										<span class="setting-hint">Automatically log all Omnnis monitoring sessions</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.enabled} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.enabled}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label for="omnnis-log-directory">Log Directory</label>
										<span class="setting-hint">Where session logs and HTML reports are saved</span>
									</div>
									<div class="setting-control log-path-control">
										<input
											id="omnnis-log-directory"
											type="text"
											class="text-input log-path-input"
											bind:value={omnnisLogSettings.logDirectory}
											placeholder={defaultOmnnisLogDirectory}
											onblur={saveOmnnisLogSettings}
										/>
										<button class="open-folder-btn" title="Browse for log folder" onclick={browseOmnnisLogDirectory}>
											<FolderOpen size={16} />
										</button>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Generate HTML Reports</label>
										<span class="setting-hint">Create beautiful HTML reports for each session</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.generateHtml} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.generateHtml}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Generate Log Files</label>
										<span class="setting-hint">Create structured .log files with timestamps</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.generateLog} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.generateLog}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Metrics</label>
										<span class="setting-hint">Include metric data points in session logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.logMetrics} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.logMetrics}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Commands</label>
										<span class="setting-hint">Include SSH commands in session logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.logCommands} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.logCommands}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Warnings</label>
										<span class="setting-hint">Include early warning alerts in session logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.logWarnings} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.logWarnings}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Console</label>
										<span class="setting-hint">Include console output in session logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.logConsole} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.logConsole}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Baseline Deviations</label>
										<span class="setting-hint">Include baseline deviation alerts in session logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.logBaseline} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.logBaseline}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Pattern Matches</label>
										<span class="setting-hint">Include pattern detection events in session logs</span>
									</div>
									<div class="setting-control">
										<label class="toggle-switch">
											<input type="checkbox" bind:checked={omnnisLogSettings.logPatterns} onchange={saveOmnnisLogSettings} />
											<span class="toggle-track">
												<span class="toggle-thumb">
													{#if omnnisLogSettings.logPatterns}
														<Check size={12} />
													{/if}
												</span>
											</span>
										</label>
									</div>
								</div>

								<div class="log-format-preview">
									<div class="preview-header">
										<FileText size={14} />
										<span>Session output:</span>
									</div>
									<code class="log-filename-preview">
										{#if omnnisLogSettings.generateHtml && omnnisLogSettings.generateLog}
											HOSTNAME_2026-02-03_14-30-52.html + .log
										{:else if omnnisLogSettings.generateHtml}
											HOSTNAME_2026-02-03_14-30-52.html
										{:else if omnnisLogSettings.generateLog}
											HOSTNAME_2026-02-03_14-30-52.log
										{:else}
											(logging disabled)
										{/if}
									</code>
								</div>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm" onclick={openOmnnisLogDirectory}>
										<FolderOpen size={16} />
										Open Log Folder
									</NeonButton>
								</div>
							</div>

							<!-- PA-DIAG Logging Section -->
							<div class="settings-group padiag-logging-section">
								<h3 class="group-title">
									<Terminal size={16} />
									PA-DIAG Reporting
								</h3>
								<p class="group-description">Diagnostic reports and analysis outputs (.log, .html, .json, .csv, .pdf)</p>

								<div class="setting-item">
									<div class="setting-info">
										<label>Log Directory</label>
										<span class="setting-hint">Where diagnostic reports are saved</span>
									</div>
									<div class="setting-control">
										<code class="log-directory-display">{paDiagLogDirectory || 'Loading...'}</code>
									</div>
								</div>

								<div class="log-format-preview">
									<div class="preview-header">
										<FileText size={14} />
										<span>Output formats:</span>
									</div>
									<code class="log-filename-preview">
										PA_Diag_HOSTNAME_2026-02-03_14-30-52.log / .html / .json / .csv / .pdf
									</code>
								</div>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm" onclick={openPaDiagLogDirectory}>
										<FolderOpen size={16} />
										Open Log Folder
									</NeonButton>
								</div>
							</div>
						</div>

					{:else if activeTab === 'data'}
						<!-- Data & Storage Settings -->
						<div class="section-header">
							<div class="section-icon" style="--icon-color: {getTabColor('data')}">
								<Database size={22} />
							</div>
							<div class="section-title-content">
								<h2>Data & Storage</h2>
								<p>Manage application data and storage</p>
							</div>
						</div>

						<div class="settings-groups">
							<div class="settings-group">
								<h3 class="group-title">
									<HardDrive size={16} />
									Cache
								</h3>

								<div class="storage-grid">
									<div class="storage-card">
										<div class="storage-icon">
											<FolderOpen size={20} />
										</div>
										<div class="storage-info">
											<span class="storage-label">Command Cache</span>
											<span class="storage-value">24.5 MB</span>
										</div>
										<button class="storage-action">
											<Trash2 size={14} />
										</button>
									</div>

									<div class="storage-card">
										<div class="storage-icon">
											<FolderOpen size={20} />
										</div>
										<div class="storage-info">
											<span class="storage-label">Report Cache</span>
											<span class="storage-value">156.2 MB</span>
										</div>
										<button class="storage-action">
											<Trash2 size={14} />
										</button>
									</div>

									<div class="storage-card">
										<div class="storage-icon">
											<FolderOpen size={20} />
										</div>
										<div class="storage-info">
											<span class="storage-label">Session Logs</span>
											<span class="storage-value">45.8 MB</span>
										</div>
										<button class="storage-action">
											<Trash2 size={14} />
										</button>
									</div>
								</div>

								<div class="setting-item">
									<div class="setting-info">
										<span class="setting-label">Clear cache on restart</span>
										<span class="setting-description">Automatically clear cached data when the app starts</span>
									</div>
									<label class="toggle-switch">
										<input
											type="checkbox"
											bind:checked={settingsState.clearCacheOnRestart}
											onchange={() => settingsState.save()}
										/>
										<span class="toggle-slider"></span>
									</label>
								</div>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm" onclick={() => settingsState.clearAllCache()}>
										<Trash2 size={16} />
										Clear All Cache
									</NeonButton>
								</div>
							</div>

							<div class="settings-group">
								<h3 class="group-title">
									<Download size={16} />
									Export Data
								</h3>
								<p class="group-description">Export your settings and data for backup</p>

								<div class="action-buttons">
									<NeonButton variant="secondary" size="sm">
										<FileDown size={16} />
										Export Settings
									</NeonButton>
									<NeonButton variant="secondary" size="sm">
										<FileDown size={16} />
										Export Session History
									</NeonButton>
									<NeonButton variant="secondary" size="sm">
										<FileDown size={16} />
										Export All Data
									</NeonButton>
								</div>
							</div>
						</div>

					{:else if activeTab === 'about'}
						<!-- About -->
						<div class="section-header centered">
							<div class="about-app-icon">
								<img src="/icon.png" alt="VERTEX" class="about-logo-image" draggable="false" />
							</div>
							<div class="section-title-content centered">
								<h2>VERTEX</h2>
								<p class="about-subtitle">Network Analysis Suite</p>
							</div>
						</div>

						<div class="about-content">
							<div class="version-badges">
								<div class="version-badge">
									<span class="version-label">Version</span>
									<span class="version-number">1.0.0</span>
								</div>
								<div class="version-badge">
									<span class="version-label">Author</span>
									<span class="version-number">Aaron Stovall</span>
								</div>
							</div>

							<div class="info-grid">
								<div class="info-card">
									<span class="info-label">Build</span>
									<span class="info-value">2025.02.01.001</span>
								</div>
								<div class="info-card">
									<span class="info-label">Platform</span>
									<span class="info-value">Tauri 2.0 + SvelteKit 5.0</span>
								</div>
								<div class="info-card">
									<span class="info-label">Diagnostic Buckets</span>
									<span class="info-value highlight">46 across 8 tiers</span>
								</div>
								<div class="info-card">
									<span class="info-label">Scenarios</span>
									<span class="info-value highlight">115+ in 24 groups</span>
								</div>
							</div>

							<div class="about-description">
								<p>
									VERTEX is a comprehensive network analysis suite designed for
									enterprise infrastructure. It provides automated diagnostics,
									secure credential management, health monitoring, and detailed
									analysis tools for network engineers.
								</p>
							</div>

							<div class="features-section">
								<h3 class="features-title">Core Modules</h3>
								<div class="features-grid">
									<div class="feature-item">
										<span class="feature-icon">🔍</span>
										<div class="feature-content">
											<span class="feature-name">PA-DIAG</span>
											<span class="feature-desc">Automated Palo Alto firewall diagnostics</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">📊</span>
										<div class="feature-content">
											<span class="feature-name">Tech Analyzer</span>
											<span class="feature-desc">Deep technical analysis and reporting</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">🔗</span>
										<div class="feature-content">
											<span class="feature-name">Connection Manager</span>
											<span class="feature-desc">Manage firewall connections and sessions</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">🗺️</span>
										<div class="feature-content">
											<span class="feature-name">Zone Mapr</span>
											<span class="feature-desc">Visual zone topology mapping</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">🎯</span>
										<div class="feature-content">
											<span class="feature-name">CNTRL Platform</span>
											<span class="feature-desc">Centralized command and control</span>
										</div>
									</div>
								</div>
							</div>

							<div class="features-section">
								<h3 class="features-title">Ghost Suite</h3>
								<div class="features-grid">
									<div class="feature-item">
										<span class="feature-icon">👻</span>
										<div class="feature-content">
											<span class="feature-name">Ghostsuite</span>
											<span class="feature-desc">Integrated security toolkit</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">🔐</span>
										<div class="feature-content">
											<span class="feature-name">GhostVault</span>
											<span class="feature-desc">AES-256-GCM encrypted credential storage</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">💻</span>
										<div class="feature-content">
											<span class="feature-name">Ghost SSH Manager</span>
											<span class="feature-desc">Secure SSH session management</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">📤</span>
										<div class="feature-content">
											<span class="feature-name">Ghostxfer</span>
											<span class="feature-desc">Secure file transfer utility</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">🔧</span>
										<div class="feature-content">
											<span class="feature-name">Ghost USB Repair</span>
											<span class="feature-desc">USB device diagnostics and repair</span>
										</div>
									</div>
								</div>
							</div>

							<div class="features-section">
								<h3 class="features-title">System Tools</h3>
								<div class="features-grid">
									<div class="feature-item">
										<span class="feature-icon">👁️</span>
										<div class="feature-content">
											<span class="feature-name">RSAT Vision</span>
											<span class="feature-desc">Remote Server Administration Tools</span>
										</div>
									</div>
									<div class="feature-item">
										<span class="feature-icon">📈</span>
										<div class="feature-content">
											<span class="feature-name">EV Trackr</span>
											<span class="feature-desc">Event tracking and monitoring</span>
										</div>
									</div>
								</div>
							</div>

						</div>
					{/if}
				</div>
			{/key}
		</div>
	</div>
</div>

<!-- Set PIN Dialog -->
{#if showSetPinDialog}
	<div class="dialog-backdrop" onclick={closePinDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header">
				<Key size={24} />
				<h3>Set PIN</h3>
			</div>
			<p class="dialog-description">Create a 4-8 character PIN to protect your application.</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="new-pin">New PIN</label>
					<input
						id="new-pin"
						type="password"
						bind:value={pinInput}
						placeholder="Enter PIN"
						maxlength="8"
						class="pin-input"
					/>
				</div>
				<div class="form-group">
					<label for="confirm-pin">Confirm PIN</label>
					<input
						id="confirm-pin"
						type="password"
						bind:value={pinConfirmInput}
						placeholder="Confirm PIN"
						maxlength="8"
						class="pin-input"
					/>
				</div>

				{#if pinError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{pinError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closePinDialogs}>Cancel</NeonButton>
				<NeonButton variant="primary" onclick={handleSetPin} loading={pinLoading}>Set PIN</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Change PIN Dialog -->
{#if showChangePinDialog}
	<div class="dialog-backdrop" onclick={closePinDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header">
				<Key size={24} />
				<h3>Change PIN</h3>
			</div>
			<p class="dialog-description">Enter your current PIN and create a new one.</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="current-pin">Current PIN</label>
					<input
						id="current-pin"
						type="password"
						bind:value={currentPinInput}
						placeholder="Current PIN"
						maxlength="8"
						class="pin-input"
					/>
				</div>
				<div class="form-group">
					<label for="new-pin-change">New PIN</label>
					<input
						id="new-pin-change"
						type="password"
						bind:value={pinInput}
						placeholder="New PIN"
						maxlength="8"
						class="pin-input"
					/>
				</div>
				<div class="form-group">
					<label for="confirm-pin-change">Confirm New PIN</label>
					<input
						id="confirm-pin-change"
						type="password"
						bind:value={pinConfirmInput}
						placeholder="Confirm New PIN"
						maxlength="8"
						class="pin-input"
					/>
				</div>

				{#if pinError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{pinError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closePinDialogs}>Cancel</NeonButton>
				<NeonButton variant="primary" onclick={handleChangePin} loading={pinLoading}>Change PIN</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Remove PIN Dialog -->
{#if showRemovePinDialog}
	<div class="dialog-backdrop" onclick={closePinDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header danger">
				<Trash2 size={24} />
				<h3>Remove PIN</h3>
			</div>
			<p class="dialog-description">Enter your current PIN to disable app lock protection.</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="remove-pin">Current PIN</label>
					<input
						id="remove-pin"
						type="password"
						bind:value={currentPinInput}
						placeholder="Enter PIN"
						maxlength="8"
						class="pin-input"
					/>
				</div>

				{#if pinError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{pinError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closePinDialogs}>Cancel</NeonButton>
				<NeonButton variant="danger" onclick={handleRemovePin} loading={pinLoading}>Remove PIN</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Set Password Dialog -->
{#if showSetPasswordDialog}
	<div class="dialog-backdrop" onclick={closePasswordDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header">
				<Key size={24} />
				<h3>Set Password</h3>
			</div>
			<p class="dialog-description">Create a strong password (8+ characters) to protect your application with Argon2id encryption.</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="new-password">New Password</label>
					<div class="password-input-wrapper">
						<input
							id="new-password"
							type={showPasswordText ? 'text' : 'password'}
							bind:value={passwordInput}
							oninput={checkPasswordStrength}
							placeholder="Enter password"
							maxlength="128"
							class="pin-input password-field"
						/>
						<button type="button" class="toggle-password-btn" onclick={() => showPasswordText = !showPasswordText}>
							{#if showPasswordText}
								<EyeOff size={18} />
							{:else}
								<Eye size={18} />
							{/if}
						</button>
					</div>
				</div>

				{#if passwordStrength && passwordInput.length >= 4}
					<div class="password-strength-indicator">
						<div class="strength-bar">
							<div
								class="strength-fill"
								style="width: {(passwordStrength.score / 7) * 100}%; background: {getStrengthColor(passwordStrength.strength)}"
							></div>
						</div>
						<span class="strength-label" style="color: {getStrengthColor(passwordStrength.strength)}">
							{passwordStrength.strength.charAt(0).toUpperCase() + passwordStrength.strength.slice(1)}
						</span>
					</div>
				{/if}

				<div class="form-group">
					<label for="confirm-password">Confirm Password</label>
					<div class="password-input-wrapper">
						<input
							id="confirm-password"
							type={showPasswordText ? 'text' : 'password'}
							bind:value={passwordConfirmInput}
							placeholder="Confirm password"
							maxlength="128"
							class="pin-input password-field"
						/>
					</div>
				</div>

				{#if passwordError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{passwordError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closePasswordDialogs}>Cancel</NeonButton>
				<NeonButton variant="primary" onclick={handleSetPassword} loading={passwordLoading}>Set Password</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Change Password Dialog -->
{#if showChangePasswordDialog}
	<div class="dialog-backdrop" onclick={closePasswordDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header">
				<Key size={24} />
				<h3>Change Password</h3>
			</div>
			<p class="dialog-description">Enter your current password and create a new one.</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="current-password">Current Password</label>
					<div class="password-input-wrapper">
						<input
							id="current-password"
							type={showPasswordText ? 'text' : 'password'}
							bind:value={currentPasswordInput}
							placeholder="Current password"
							maxlength="128"
							class="pin-input password-field"
						/>
						<button type="button" class="toggle-password-btn" onclick={() => showPasswordText = !showPasswordText}>
							{#if showPasswordText}
								<EyeOff size={18} />
							{:else}
								<Eye size={18} />
							{/if}
						</button>
					</div>
				</div>
				<div class="form-group">
					<label for="new-password-change">New Password</label>
					<div class="password-input-wrapper">
						<input
							id="new-password-change"
							type={showPasswordText ? 'text' : 'password'}
							bind:value={passwordInput}
							oninput={checkPasswordStrength}
							placeholder="New password"
							maxlength="128"
							class="pin-input password-field"
						/>
					</div>
				</div>

				{#if passwordStrength && passwordInput.length >= 4}
					<div class="password-strength-indicator">
						<div class="strength-bar">
							<div
								class="strength-fill"
								style="width: {(passwordStrength.score / 7) * 100}%; background: {getStrengthColor(passwordStrength.strength)}"
							></div>
						</div>
						<span class="strength-label" style="color: {getStrengthColor(passwordStrength.strength)}">
							{passwordStrength.strength.charAt(0).toUpperCase() + passwordStrength.strength.slice(1)}
						</span>
					</div>
				{/if}

				<div class="form-group">
					<label for="confirm-password-change">Confirm New Password</label>
					<div class="password-input-wrapper">
						<input
							id="confirm-password-change"
							type={showPasswordText ? 'text' : 'password'}
							bind:value={passwordConfirmInput}
							placeholder="Confirm new password"
							maxlength="128"
							class="pin-input password-field"
						/>
					</div>
				</div>

				{#if passwordError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{passwordError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closePasswordDialogs}>Cancel</NeonButton>
				<NeonButton variant="primary" onclick={handleChangePassword} loading={passwordLoading}>Change Password</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Remove Password Dialog -->
{#if showRemovePasswordDialog}
	<div class="dialog-backdrop" onclick={closePasswordDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header danger">
				<Trash2 size={24} />
				<h3>Remove Password</h3>
			</div>
			<p class="dialog-description">Enter your current password to disable app lock protection.</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="remove-password">Current Password</label>
					<div class="password-input-wrapper">
						<input
							id="remove-password"
							type={showPasswordText ? 'text' : 'password'}
							bind:value={currentPasswordInput}
							placeholder="Enter password"
							maxlength="128"
							class="pin-input password-field"
						/>
						<button type="button" class="toggle-password-btn" onclick={() => showPasswordText = !showPasswordText}>
							{#if showPasswordText}
								<EyeOff size={18} />
							{:else}
								<Eye size={18} />
							{/if}
						</button>
					</div>
				</div>

				{#if passwordError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{passwordError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closePasswordDialogs}>Cancel</NeonButton>
				<NeonButton variant="danger" onclick={handleRemovePassword} loading={passwordLoading}>Remove Password</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Enable Vault Protection Dialog -->
{#if showEnableVaultDialog}
	<div class="dialog-backdrop" onclick={closeVaultDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header">
				<Lock size={24} />
				<h3>Enable Vault Protection</h3>
			</div>
			<p class="dialog-description">
				Enter your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'} to encrypt your API keys with additional protection.
			</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="vault-credential">
						{settingsState.appLockMethod === 'password' ? 'Password' : 'PIN'}
					</label>
					<div class="password-input-wrapper">
						<input
							id="vault-credential"
							type="password"
							bind:value={vaultCredentialInput}
							placeholder={settingsState.appLockMethod === 'password' ? 'Enter password' : 'Enter PIN'}
							maxlength={settingsState.appLockMethod === 'password' ? 128 : 8}
							class="pin-input password-field"
						/>
					</div>
				</div>

				{#if vaultError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{vaultError}
					</div>
				{/if}
			</div>

			<div class="vault-warning-box">
				<AlertTriangle size={16} />
				<span>If you forget your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'}, you will need to re-enter all API keys.</span>
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closeVaultDialogs}>Cancel</NeonButton>
				<NeonButton variant="primary" onclick={handleEnableVaultProtection} loading={vaultLoading}>
					<Lock size={16} />
					Enable Protection
				</NeonButton>
			</div>
		</div>
	</div>
{/if}

<!-- Disable Vault Protection Dialog -->
{#if showDisableVaultDialog}
	<div class="dialog-backdrop" onclick={closeVaultDialogs} role="button" tabindex="-1" onkeydown={() => {}}>
		<div class="dialog pin-dialog" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" onkeydown={() => {}}>
			<div class="dialog-header danger">
				<Unlock size={24} />
				<h3>Disable Vault Protection</h3>
			</div>
			<p class="dialog-description">
				Enter your {settingsState.appLockMethod === 'password' ? 'password' : 'PIN'} to remove the additional encryption from your API keys.
			</p>

			<div class="pin-form">
				<div class="form-group">
					<label for="vault-credential-disable">
						{settingsState.appLockMethod === 'password' ? 'Password' : 'PIN'}
					</label>
					<div class="password-input-wrapper">
						<input
							id="vault-credential-disable"
							type="password"
							bind:value={vaultCredentialInput}
							placeholder={settingsState.appLockMethod === 'password' ? 'Enter password' : 'Enter PIN'}
							maxlength={settingsState.appLockMethod === 'password' ? 128 : 8}
							class="pin-input password-field"
						/>
					</div>
				</div>

				{#if vaultError}
					<div class="pin-error">
						<AlertCircle size={14} />
						{vaultError}
					</div>
				{/if}
			</div>

			<div class="dialog-actions">
				<NeonButton variant="ghost" onclick={closeVaultDialogs}>Cancel</NeonButton>
				<NeonButton variant="danger" onclick={handleDisableVaultProtection} loading={vaultLoading}>
					<Unlock size={16} />
					Disable Protection
				</NeonButton>
			</div>
		</div>
	</div>
{/if}

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Page Container
	   ═══════════════════════════════════════════════════════════════════════════ */
	
	.settings-page {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
		min-height: 100%;
		opacity: 0;
		transform: translateY(20px);
		transition: all 0.6s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.settings-page.ready {
		opacity: 1;
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ambient Background
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: -1;
		overflow: hidden;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(100px);
		opacity: 0.25;
		animation: ambientDrift 15s ease-in-out infinite;
	}

	.orb-1 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, var(--neon-cyan, #00f5ff) 0%, transparent 70%);
		top: -150px;
		left: -150px;
	}

	.orb-2 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--neon-violet, #bf00ff) 0%, transparent 70%);
		bottom: -100px;
		right: -100px;
		animation-delay: -7s;
	}

	@keyframes ambientDrift {
		0%, 100% { 
			transform: translate(0, 0) scale(1);
			opacity: 0.2;
		}
		50% {
			transform: translate(30px, 20px) scale(1.1);
			opacity: 0.3;
		}
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image: 
			linear-gradient(rgba(0, 245, 255, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 245, 255, 0.02) 1px, transparent 1px);
		background-size: 50px 50px;
		mask-image: radial-gradient(ellipse at center, black 0%, transparent 70%);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Glass Panel Base
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel {
		background: var(--glass-bg, rgba(10, 15, 30, 0.65));
		border: 1px solid var(--glass-border, rgba(0, 245, 255, 0.15));
		border-radius: var(--radius-xl, 1rem);
		backdrop-filter: blur(var(--glass-blur, 20px));
		-webkit-backdrop-filter: blur(var(--glass-blur, 20px));
		position: relative;
		overflow: hidden;
	}

	.glass-panel::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, 
			transparent 0%, 
			var(--neon-cyan, #00f5ff) 20%, 
			var(--neon-violet, #bf00ff) 80%, 
			transparent 100%
		);
		opacity: 0.5;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.page-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-5) var(--space-6);
		gap: var(--space-6);
	}

	.header-left {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.title-row {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.icon-wrapper {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 52px;
		height: 52px;
		background: linear-gradient(135deg, 
			rgba(0, 245, 255, 0.15) 0%, 
			rgba(191, 0, 255, 0.1) 100%
		);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-lg);
		color: var(--neon-cyan, #00f5ff);
	}

	.pulse-glow {
		animation: pulseGlow 3s ease-in-out infinite;
	}

	@keyframes pulseGlow {
		0%, 100% {
			box-shadow: 0 0 20px rgba(0, 245, 255, 0.2);
		}
		50% {
			box-shadow: 0 0 35px rgba(0, 245, 255, 0.4);
		}
	}

	.title-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.subtitle {
		color: var(--text-tertiary, #64748b);
		font-size: var(--text-sm);
		margin: 0;
	}

	.header-actions {
		display: flex;
		gap: var(--space-3);
	}

	/* Spin animation */
	:global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Main Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.main-content {
		display: flex;
		gap: var(--space-6);
		min-height: 600px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Navigation Sidebar
	   ═══════════════════════════════════════════════════════════════════════════ */

	.settings-nav {
		width: 260px;
		flex-shrink: 0;
		display: flex;
		flex-direction: column;
	}

	.nav-header {
		padding: var(--space-4) var(--space-5);
		border-bottom: 1px solid var(--glass-border);
	}

	.nav-title {
		font-size: var(--text-xs);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--text-tertiary);
	}

	.nav-list {
		padding: var(--space-3);
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.nav-item {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3) var(--space-4);
		background: transparent;
		border: 1px solid transparent;
		border-radius: var(--radius-lg);
		cursor: pointer;
		text-align: left;
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
		opacity: 0;
		animation: fadeInLeft 0.4s var(--ease-luxury) forwards;
	}

	@keyframes fadeInLeft {
		from {
			opacity: 0;
			transform: translateX(-10px);
		}
		to {
			opacity: 1;
			transform: translateX(0);
		}
	}

	.nav-item:hover {
		background: rgba(255, 255, 255, 0.03);
		border-color: rgba(255, 255, 255, 0.08);
	}

	.nav-item.active {
		background: color-mix(in srgb, var(--tab-color) 10%, transparent);
		border-color: color-mix(in srgb, var(--tab-color) 30%, transparent);
	}

	.nav-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: var(--bg-secondary);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		transition: all 0.3s ease;
		flex-shrink: 0;
	}

	.nav-item.active .nav-icon {
		background: color-mix(in srgb, var(--tab-color) 20%, transparent);
		color: var(--tab-color);
		box-shadow: 0 0 15px color-mix(in srgb, var(--tab-color) 30%, transparent);
	}

	.nav-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
		min-width: 0;
	}

	.nav-label {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.nav-item.active .nav-label {
		color: var(--tab-color);
	}

	.nav-hint {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.active-indicator {
		position: absolute;
		right: 0;
		top: 50%;
		transform: translateY(-50%);
		width: 3px;
		height: 60%;
		background: var(--tab-color);
		border-radius: var(--radius-full) 0 0 var(--radius-full);
		box-shadow: 0 0 10px var(--tab-color);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Settings Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.settings-content {
		flex: 1;
		padding: var(--space-6);
		overflow-y: auto;
	}

	.settings-section {
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
	}

	/* Section Header */
	.section-header {
		display: flex;
		align-items: flex-start;
		gap: var(--space-4);
	}

	.section-header.centered {
		flex-direction: column;
		align-items: center;
		text-align: center;
		padding: var(--space-6) 0;
	}

	.section-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: color-mix(in srgb, var(--icon-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--icon-color) 30%, transparent);
		border-radius: var(--radius-lg);
		color: var(--icon-color);
		flex-shrink: 0;
	}

	.section-icon.large {
		width: 80px;
		height: 80px;
		border-radius: var(--radius-xl);
		box-shadow: 0 0 40px color-mix(in srgb, var(--icon-color) 30%, transparent);
	}

	.section-title-content h2 {
		font-size: var(--text-xl);
		font-weight: 600;
		color: var(--text-primary);
		margin: 0 0 var(--space-1);
	}

	.section-title-content p {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
	}

	.section-title-content.centered h2 {
		font-size: var(--text-2xl);
		background: linear-gradient(135deg, var(--neon-cyan) 0%, var(--neon-violet) 100%);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	/* Settings Groups */
	.settings-groups {
		display: flex;
		flex-direction: column;
		gap: var(--space-5);
	}

	.settings-group {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
		padding: var(--space-5);
		background: var(--bg-secondary, #0f1424);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg);
	}

	.group-title {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-cyan);
		margin: 0;
		text-transform: uppercase;
		letter-spacing: 0.03em;
	}

	.group-description {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
	}

	/* Setting Item */
	.setting-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-3) 0;
		border-bottom: 1px solid var(--border-secondary);
		gap: var(--space-4);
	}

	.setting-item:last-child {
		border-bottom: none;
		padding-bottom: 0;
	}

	.setting-info {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
		flex: 1;
	}

	.setting-info label {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.setting-label-row {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}

	.severity-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}

	.severity-dot.critical { background: #ff3366; box-shadow: 0 0 8px #ff3366; }
	.severity-dot.high { background: #ff6b35; box-shadow: 0 0 8px #ff6b35; }
	.severity-dot.medium { background: #ffaa00; box-shadow: 0 0 8px #ffaa00; }

	.setting-hint {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.setting-control {
		flex-shrink: 0;
	}

	/* Number Input */
	.number-input-wrapper {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		background: var(--bg-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		padding: var(--space-1) var(--space-2);
		transition: all 0.2s ease;
	}

	.number-input-wrapper:focus-within {
		border-color: var(--neon-cyan);
		box-shadow: 0 0 0 3px rgba(0, 245, 255, 0.15);
	}

	.number-input-wrapper input {
		width: 60px;
		background: transparent;
		border: none;
		color: var(--text-primary);
		font-size: var(--text-sm);
		text-align: right;
		font-variant-numeric: tabular-nums;
	}

	.number-input-wrapper input:focus {
		outline: none;
	}

	.number-input-wrapper.compact {
		padding: var(--space-2);
	}

	.number-input-wrapper.compact input {
		width: 40px;
	}

	.input-unit {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	/* Select Input */
	.select-input {
		padding: var(--space-2) var(--space-3);
		background: var(--bg-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		font-size: var(--text-sm);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.select-input:hover {
		border-color: var(--neon-cyan);
	}

	.select-input:focus {
		outline: none;
		border-color: var(--neon-cyan);
		box-shadow: 0 0 0 3px rgba(0, 245, 255, 0.15);
	}

	/* Toggle Switch */
	.toggle-switch {
		position: relative;
		display: inline-block;
		cursor: pointer;
	}

	.toggle-switch input {
		position: absolute;
		opacity: 0;
		width: 0;
		height: 0;
	}

	.toggle-track {
		display: flex;
		align-items: center;
		width: 52px;
		height: 28px;
		background: var(--bg-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-full);
		padding: 2px;
		transition: all 0.3s var(--ease-luxury);
	}

	.toggle-switch input:checked + .toggle-track {
		background: var(--neon-cyan);
		border-color: var(--neon-cyan);
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.3);
	}

	.toggle-track.critical:has(input:checked) {
		background: #ff3366;
		border-color: #ff3366;
	}

	.toggle-track.high:has(input:checked) {
		background: #ff6b35;
		border-color: #ff6b35;
	}

	.toggle-track.medium:has(input:checked) {
		background: #ffaa00;
		border-color: #ffaa00;
	}

	.toggle-switch input:checked + .toggle-track.critical {
		background: #ff3366;
		border-color: #ff3366;
		box-shadow: 0 0 15px rgba(255, 51, 102, 0.3);
	}

	.toggle-switch input:checked + .toggle-track.high {
		background: #ff6b35;
		border-color: #ff6b35;
		box-shadow: 0 0 15px rgba(255, 107, 53, 0.3);
	}

	.toggle-switch input:checked + .toggle-track.medium {
		background: #ffaa00;
		border-color: #ffaa00;
		box-shadow: 0 0 15px rgba(255, 170, 0, 0.3);
	}

	.toggle-thumb {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		background: var(--text-tertiary);
		border-radius: 50%;
		transition: all 0.3s var(--ease-luxury);
		color: var(--bg-primary);
	}

	.toggle-switch input:checked + .toggle-track .toggle-thumb {
		transform: translateX(24px);
		background: white;
	}

	/* Storage Grid */
	.storage-grid {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.storage-card {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		background: var(--bg-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		transition: all 0.2s ease;
	}

	.storage-card:hover {
		border-color: rgba(0, 245, 255, 0.2);
	}

	.storage-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: rgba(0, 255, 170, 0.1);
		border-radius: var(--radius-sm);
		color: var(--neon-electric, #00ffaa);
	}

	.storage-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
	}

	.storage-label {
		font-size: var(--text-sm);
		color: var(--text-primary);
	}

	.storage-value {
		font-size: var(--text-xs);
		color: var(--neon-cyan);
		font-family: var(--font-mono);
	}

	.storage-action {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.storage-action:hover {
		background: rgba(255, 51, 102, 0.1);
		border-color: #ff3366;
		color: #ff3366;
	}

	/* Ghost SSH Logging Section */
	.ghost-logging-section {
		border-color: rgba(168, 85, 247, 0.3);
	}

	.ghost-logging-section .group-title {
		color: #a855f7;
	}

	/* Eklipse Session Logging Section */
	.eklipse-logging-section {
		border-color: rgba(0, 245, 255, 0.3);
	}

	.eklipse-logging-section .group-title {
		color: #00f5ff;
	}

	/* Omnnis Session Logging Section */
	.omnnis-logging-section {
		border-color: rgba(138, 43, 226, 0.3);
	}

	.omnnis-logging-section .group-title {
		color: #8a2be2;
	}

	/* PA-DIAG Logging Section */
	.padiag-logging-section {
		border-color: rgba(255, 165, 0, 0.3);
	}

	.padiag-logging-section .group-title {
		color: #ffa500;
	}

	.log-directory-display {
		font-family: var(--font-mono);
		font-size: var(--text-sm);
		color: #ffa500;
		background: rgba(255, 165, 0, 0.1);
		padding: 0.5rem 1rem;
		border-radius: 6px;
		border: 1px solid rgba(255, 165, 0, 0.2);
		word-break: break-all;
	}

	.log-settings-error {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3);
		background: rgba(255, 51, 102, 0.1);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: var(--radius-md);
		color: #ff3366;
		font-size: var(--text-sm);
	}

	.log-path-control {
		display: flex;
		gap: var(--space-2);
		align-items: center;
	}

	.log-path-input {
		flex: 1;
		min-width: 280px;
	}

	.text-input {
		padding: var(--space-2) var(--space-3);
		background: var(--bg-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		font-size: var(--text-sm);
		font-family: var(--font-mono);
		transition: all 0.2s ease;
	}

	.text-input:hover {
		border-color: rgba(168, 85, 247, 0.3);
	}

	.text-input:focus {
		outline: none;
		border-color: #a855f7;
		box-shadow: 0 0 0 3px rgba(168, 85, 247, 0.15);
	}

	.open-folder-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		background: rgba(168, 85, 247, 0.1);
		border: 1px solid rgba(168, 85, 247, 0.3);
		border-radius: var(--radius-md);
		color: #a855f7;
		cursor: pointer;
		transition: all 0.2s ease;
		flex-shrink: 0;
	}

	.open-folder-btn:hover {
		background: rgba(168, 85, 247, 0.2);
		border-color: #a855f7;
		box-shadow: 0 0 10px rgba(168, 85, 247, 0.3);
	}

	.log-format-preview {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		padding: var(--space-3);
		background: rgba(168, 85, 247, 0.05);
		border: 1px solid rgba(168, 85, 247, 0.2);
		border-radius: var(--radius-md);
		margin-top: var(--space-2);
	}

	.log-format-preview .preview-header {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.log-filename-preview {
		font-family: var(--font-mono);
		font-size: var(--text-sm);
		color: #a855f7;
		background: rgba(0, 0, 0, 0.3);
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-sm);
	}

	/* Action Buttons */
	.action-buttons {
		display: flex;
		gap: var(--space-2);
		flex-wrap: wrap;
		padding-top: var(--space-2);
	}

	/* About Content */
	.about-app-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 80px;
		height: 80px;
		background: linear-gradient(135deg,
			rgba(0, 245, 255, 0.2) 0%,
			rgba(191, 0, 255, 0.15) 100%
		);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-xl);
		overflow: hidden;
		box-shadow:
			0 0 30px rgba(0, 245, 255, 0.15),
			0 0 60px rgba(191, 0, 255, 0.1);
	}

	.about-logo-image {
		width: 100%;
		height: 100%;
		object-fit: cover;
		border-radius: var(--radius-xl);
		filter: drop-shadow(0 0 8px rgba(191, 0, 255, 0.5));
	}

	.about-subtitle {
		color: var(--neon-cyan, #00f5ff) !important;
		font-weight: 500;
	}

	.about-content {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-6);
		text-align: center;
	}

	.version-badges {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		flex-wrap: wrap;
		justify-content: center;
	}

	.version-badge {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-2) var(--space-4);
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.2);
		border-radius: var(--radius-full);
	}

	.version-label {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.version-number {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.info-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: var(--space-4);
		width: 100%;
		max-width: 500px;
	}

	.info-card {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
		padding: var(--space-4);
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-lg);
	}

	.info-label {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.info-value {
		font-size: var(--text-sm);
		color: var(--text-primary);
		font-weight: 500;
	}

	.info-value.highlight {
		color: var(--neon-cyan);
	}

	.about-description {
		max-width: 500px;
	}

	.about-description p {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		line-height: 1.7;
		margin: 0;
	}

	.features-section {
		width: 100%;
		max-width: 600px;
		margin-top: var(--space-4);
	}

	.features-title {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-secondary);
		text-transform: uppercase;
		letter-spacing: 0.1em;
		margin: 0 0 var(--space-4) 0;
		padding-bottom: var(--space-2);
		border-bottom: 1px solid var(--border-secondary);
	}

	.features-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: var(--space-3);
	}

	.feature-item {
		display: flex;
		align-items: flex-start;
		gap: var(--space-3);
		padding: var(--space-3);
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		text-align: left;
		transition: all 0.2s ease;
	}

	.feature-item:hover {
		border-color: rgba(0, 245, 255, 0.3);
		background: rgba(0, 245, 255, 0.05);
	}

	.feature-icon {
		font-size: 18px;
		line-height: 1;
		flex-shrink: 0;
	}

	.feature-content {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.feature-name {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.feature-desc {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		line-height: 1.4;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Racing Trail
	   ═══════════════════════════════════════════════════════════════════════════ */

	.racing-trail::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: -30%;
		width: 30%;
		height: 2px;
		background: linear-gradient(90deg, 
			transparent 0%, 
			var(--neon-violet, #bf00ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--neon-violet, #bf00ff);
		animation: racingLight 4s ease-in-out infinite;
		animation-delay: 2s;
	}

	@keyframes racingLight {
		0% { left: -30%; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { left: 130%; opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1200px) {
		.main-content {
			flex-direction: column;
		}

		.settings-nav {
			width: 100%;
		}

		.nav-list {
			flex-direction: row;
			flex-wrap: wrap;
		}

		.nav-item {
			flex: 1 1 auto;
			min-width: 150px;
		}

		.nav-hint {
			display: none;
		}

		.active-indicator {
			display: none;
		}
	}

	@media (max-width: 768px) {
		.page-header {
			flex-direction: column;
			align-items: flex-start;
			gap: var(--space-4);
		}

		.header-actions {
			width: 100%;
		}

		.info-grid {
			grid-template-columns: 1fr;
		}

		.setting-item {
			flex-direction: column;
			align-items: flex-start;
			gap: var(--space-3);
		}

		.setting-control {
			width: 100%;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.settings-page,
		.nav-item {
			opacity: 1;
			transform: none;
			animation: none;
		}

		.ambient-orb,
		.racing-trail::after,
		.pulse-glow,
		:global(.spin) {
			animation: none;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   PIN Dialog Styles
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dialog-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.7);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 10000;
	}

	.pin-dialog {
		background: var(--bg-primary, #0f1424);
		border: 1px solid var(--border-primary, rgba(255, 255, 255, 0.1));
		border-radius: var(--radius-xl, 16px);
		padding: var(--space-6, 24px);
		width: 100%;
		max-width: 400px;
		box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
	}

	.dialog-header {
		display: flex;
		align-items: center;
		gap: var(--space-3, 12px);
		margin-bottom: var(--space-2, 8px);
		color: var(--neon-cyan, #00f5ff);
	}

	.dialog-header.danger {
		color: var(--neon-red, #ff3366);
	}

	.dialog-header h3 {
		font-size: var(--text-lg, 18px);
		font-weight: 600;
		margin: 0;
		color: var(--text-primary, #fff);
	}

	.dialog-description {
		font-size: var(--text-sm, 14px);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
		margin: 0 0 var(--space-5, 20px) 0;
		line-height: 1.5;
	}

	.pin-form {
		display: flex;
		flex-direction: column;
		gap: var(--space-4, 16px);
	}

	.form-group {
		display: flex;
		flex-direction: column;
		gap: var(--space-2, 8px);
	}

	.form-group label {
		font-size: var(--text-sm, 14px);
		font-weight: 500;
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.pin-input {
		width: 100%;
		padding: var(--space-3, 12px) var(--space-4, 16px);
		background: var(--bg-secondary, rgba(255, 255, 255, 0.05));
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.1));
		border-radius: var(--radius-md, 8px);
		color: var(--text-primary, #fff);
		font-size: var(--text-base, 16px);
		font-family: var(--font-mono, monospace);
		letter-spacing: 0.2em;
		text-align: center;
		transition: all 0.2s ease;
	}

	.pin-input:focus {
		outline: none;
		border-color: var(--neon-cyan, #00f5ff);
		box-shadow: 0 0 0 2px rgba(0, 245, 255, 0.2);
	}

	.pin-input::placeholder {
		letter-spacing: normal;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.4));
	}

	.pin-error {
		display: flex;
		align-items: center;
		gap: var(--space-2, 8px);
		padding: var(--space-2, 8px) var(--space-3, 12px);
		background: rgba(255, 51, 102, 0.1);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: var(--radius-md, 8px);
		color: var(--neon-red, #ff3366);
		font-size: var(--text-sm, 14px);
	}

	.dialog-actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--space-3, 12px);
		margin-top: var(--space-5, 20px);
		padding-top: var(--space-4, 16px);
		border-top: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.1));
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Password Dialog & Auth Section Styles
	   ═══════════════════════════════════════════════════════════════════════════ */

	.password-input-wrapper {
		position: relative;
		display: flex;
		align-items: center;
	}

	.password-field {
		letter-spacing: 0.1em;
		text-align: left;
		padding-right: 48px;
	}

	.toggle-password-btn {
		position: absolute;
		right: 12px;
		background: transparent;
		border: none;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.4));
		cursor: pointer;
		padding: 4px;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: color 0.2s ease;
	}

	.toggle-password-btn:hover {
		color: var(--neon-cyan, #00f5ff);
	}

	.password-strength-indicator {
		display: flex;
		align-items: center;
		gap: var(--space-3, 12px);
	}

	.strength-bar {
		flex: 1;
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: hidden;
	}

	.strength-fill {
		height: 100%;
		border-radius: 2px;
		transition: width 0.3s ease, background 0.3s ease;
	}

	.strength-label {
		font-size: var(--text-xs, 12px);
		font-weight: 500;
		min-width: 50px;
		text-align: right;
	}

	/* Auth method badge */
	.auth-method-badge {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2, 8px);
		padding: var(--space-2, 8px) var(--space-3, 12px);
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-md, 8px);
		color: var(--neon-cyan, #00f5ff);
		font-size: var(--text-sm, 14px);
		font-weight: 500;
	}

	.auth-method-badge.password {
		background: rgba(191, 0, 255, 0.1);
		border-color: rgba(191, 0, 255, 0.3);
		color: var(--neon-violet, #bf00ff);
	}

	/* Auth sections */
	.auth-section {
		margin-top: var(--space-4, 16px);
		padding: var(--space-4, 16px);
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg, 12px);
	}

	.auth-section-title {
		display: flex;
		align-items: center;
		gap: var(--space-2, 8px);
		font-size: var(--text-sm, 14px);
		font-weight: 600;
		color: var(--text-primary, #fff);
		margin: 0 0 var(--space-1, 4px) 0;
	}

	.auth-section-hint {
		font-size: var(--text-xs, 12px);
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		margin: 0 0 var(--space-3, 12px) 0;
	}

	.auth-note {
		font-size: var(--text-xs, 12px);
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		font-style: italic;
	}

	/* Status badge for vault protection */
	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2, 8px);
		padding: var(--space-2, 8px) var(--space-3, 12px);
		border-radius: var(--radius-md, 8px);
		font-size: var(--text-sm, 14px);
		font-weight: 500;
	}

	.status-badge.protected {
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		color: var(--color-success, #00ff88);
	}

	.status-badge.unprotected {
		background: rgba(255, 153, 0, 0.1);
		border: 1px solid rgba(255, 153, 0, 0.3);
		color: var(--color-warning, #ff9900);
	}

	/* Vault info box */
	.vault-info-box {
		display: flex;
		gap: var(--space-3, 12px);
		padding: var(--space-4, 16px);
		margin-top: var(--space-4, 16px);
		background: rgba(0, 170, 255, 0.05);
		border: 1px solid rgba(0, 170, 255, 0.2);
		border-radius: var(--radius-lg, 12px);
		color: var(--color-info, #00aaff);
	}

	.vault-info-box > :global(svg) {
		flex-shrink: 0;
		margin-top: 2px;
	}

	.vault-info-content {
		flex: 1;
	}

	.vault-info-content strong {
		display: block;
		margin-bottom: var(--space-2, 8px);
		color: var(--text-primary, #fff);
	}

	.vault-info-content p {
		margin: 0 0 var(--space-2, 8px) 0;
		font-size: var(--text-sm, 14px);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.vault-info-content ul {
		margin: 0;
		padding-left: var(--space-4, 16px);
		font-size: var(--text-sm, 14px);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.vault-info-content li {
		margin-bottom: var(--space-1, 4px);
	}

	/* Vault warning box in dialog */
	.vault-warning-box {
		display: flex;
		align-items: center;
		gap: var(--space-2, 8px);
		padding: var(--space-3, 12px);
		margin-top: var(--space-3, 12px);
		background: rgba(255, 153, 0, 0.1);
		border: 1px solid rgba(255, 153, 0, 0.3);
		border-radius: var(--radius-md, 8px);
		color: var(--color-warning, #ff9900);
		font-size: var(--text-sm, 14px);
	}

	.vault-warning-box > :global(svg) {
		flex-shrink: 0;
	}

	/* Credential cycling status */
	.cycle-status .setting-info {
		flex: 1;
	}

	.cycle-warning {
		color: var(--color-warning, #ffaa00);
		font-weight: 500;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Theme Picker Styles
	   ═══════════════════════════════════════════════════════════════════════════ */

	.themes-container {
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
	}

	.theme-category {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
	}

	.category-title {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-violet, #bf00ff);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin: 0;
		padding-bottom: var(--space-2);
		border-bottom: 1px solid rgba(191, 0, 255, 0.2);
	}

	.themes-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
		gap: var(--space-4);
	}

	.theme-card {
		position: relative;
		display: flex;
		flex-direction: column;
		background: var(--bg-secondary);
		border: 2px solid var(--border-secondary);
		border-radius: var(--radius-lg);
		padding: 0;
		cursor: pointer;
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
		text-align: left;
	}

	.theme-card:hover {
		border-color: var(--theme-preview-primary);
		transform: translateY(-2px);
		box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3),
			0 0 20px color-mix(in srgb, var(--theme-preview-primary) 20%, transparent);
	}

	.theme-card.active {
		border-color: var(--theme-preview-primary);
		box-shadow: 0 0 0 2px color-mix(in srgb, var(--theme-preview-primary) 30%, transparent),
			0 8px 32px rgba(0, 0, 0, 0.3);
	}

	.theme-preview {
		position: relative;
		height: 120px;
		overflow: hidden;
		border-radius: var(--radius-md) var(--radius-md) 0 0;
	}

	.preview-bg {
		position: absolute;
		inset: 0;
		background: var(--theme-preview-bg);
		overflow: hidden;
	}

	.preview-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(20px);
		opacity: 0.4;
	}

	.preview-orb.orb-1 {
		width: 60px;
		height: 60px;
		background: var(--theme-preview-primary);
		top: -20px;
		left: -20px;
	}

	.preview-orb.orb-2 {
		width: 50px;
		height: 50px;
		background: var(--theme-preview-secondary);
		bottom: -15px;
		right: -15px;
	}

	.preview-content {
		position: relative;
		display: flex;
		flex-direction: column;
		height: 100%;
		padding: 8px;
		gap: 6px;
	}

	.preview-header {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 4px 6px;
		background: var(--theme-preview-bg-secondary);
		border-radius: 4px;
		border: 1px solid color-mix(in srgb, var(--theme-preview-primary) 20%, transparent);
	}

	.preview-dot {
		width: 8px;
		height: 8px;
		background: var(--theme-preview-primary);
		border-radius: 50%;
		box-shadow: 0 0 6px var(--theme-preview-primary);
	}

	.preview-title-bar {
		flex: 1;
		height: 4px;
		background: linear-gradient(90deg,
			var(--theme-preview-secondary),
			var(--theme-preview-primary)
		);
		border-radius: 2px;
		opacity: 0.6;
	}

	.preview-body {
		display: flex;
		gap: 6px;
		flex: 1;
	}

	.preview-sidebar {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 4px;
		background: var(--theme-preview-bg-secondary);
		border-radius: 4px;
		border: 1px solid color-mix(in srgb, var(--theme-preview-primary) 15%, transparent);
	}

	.preview-nav-item {
		width: 20px;
		height: 6px;
		background: color-mix(in srgb, var(--theme-preview-primary) 20%, transparent);
		border-radius: 2px;
	}

	.preview-nav-item.active {
		background: var(--theme-preview-primary);
		box-shadow: 0 0 4px var(--theme-preview-primary);
	}

	.preview-main {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.preview-card {
		flex: 1;
		background: var(--theme-preview-bg-secondary);
		border: 1px solid color-mix(in srgb, var(--theme-preview-primary) 20%, transparent);
		border-radius: 4px;
	}

	.preview-card.sm {
		flex: 0.5;
	}

	.preview-racing-light {
		position: absolute;
		bottom: 0;
		left: -30%;
		width: 40%;
		height: 2px;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-preview-racing-primary) 30%,
			var(--theme-preview-racing-secondary) 70%,
			transparent 100%
		);
		box-shadow: 0 0 10px var(--theme-preview-racing-primary);
		animation: previewRacing 3s ease-in-out infinite;
	}

	.theme-card:hover .preview-racing-light {
		animation-duration: 1.5s;
	}

	@keyframes previewRacing {
		0% { left: -40%; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { left: 130%; opacity: 0; }
	}

	.theme-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: var(--space-3);
	}

	.theme-name {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.theme-card.active .theme-name {
		color: var(--theme-preview-primary);
	}

	.theme-desc {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		line-height: 1.3;
	}

	.theme-active-badge {
		position: absolute;
		top: 8px;
		right: 8px;
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 4px 8px;
		background: var(--theme-preview-primary);
		color: var(--theme-preview-bg);
		font-size: 10px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.03em;
		border-radius: var(--radius-full);
		box-shadow: 0 2px 8px color-mix(in srgb, var(--theme-preview-primary) 50%, transparent);
	}

	.theme-default-badge {
		position: absolute;
		top: 8px;
		left: 8px;
		padding: 4px 8px;
		background: rgba(0, 0, 0, 0.6);
		color: var(--text-secondary);
		font-size: 10px;
		font-weight: 500;
		text-transform: uppercase;
		letter-spacing: 0.03em;
		border-radius: var(--radius-full);
		backdrop-filter: blur(4px);
	}

	@media (max-width: 768px) {
		.themes-grid {
			grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
		}
	}
</style>