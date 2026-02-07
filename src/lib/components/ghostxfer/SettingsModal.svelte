<script lang="ts">
	import { createEventDispatcher, onMount } from 'svelte';
	import {
		X, Settings, Save, Loader2, Check, AlertTriangle,
		Wifi, ArrowUpDown, FolderSync, Monitor, FileText,
		ChevronDown, ChevronRight, RotateCcw
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';

	const dispatch = createEventDispatcher();

	// Configuration state
	let config: any = null;
	let loading = true;
	let saving = false;
	let error = '';
	let success = false;

	// Expanded sections
	let expandedSections = {
		connection: true,
		transfer: false,
		sync: false,
		ui: false,
		logging: false
	};

	onMount(async () => {
		await loadConfig();
	});

	async function loadConfig() {
		loading = true;
		error = '';
		try {
			await invoke('init_config');
			config = await invoke('get_app_config');
		} catch (e) {
			error = `Failed to load config: ${e}`;
		} finally {
			loading = false;
		}
	}

	async function saveConfig() {
		saving = true;
		error = '';
		try {
			await invoke('save_app_config', { config });
			success = true;
			setTimeout(() => {
				success = false;
			}, 2000);
		} catch (e) {
			error = `Failed to save config: ${e}`;
		} finally {
			saving = false;
		}
	}

	async function resetToDefaults() {
		if (confirm('Reset all settings to defaults? This cannot be undone.')) {
			config = {
				version: 1,
				connection: {
					ssh_connect_timeout_secs: 10,
					tcp_timeout_secs: 30,
					max_retries: 3,
					retry_delay_ms: 1000,
					keepalive_secs: 60
				},
				transfer: {
					buffer_size: 65536,
					max_concurrent: 4,
					throttle_enabled: false,
					max_bandwidth_kbps: 0,
					resume_enabled: true,
					verify_after_transfer: true
				},
				sync: {
					max_hash_size_bytes: 1073741824,
					timestamp_tolerance_secs: 2,
					max_retries: 3,
					preserve_permissions: true,
					preserve_timestamps: true,
					follow_symlinks: false,
					include_hidden: true,
					max_depth: 0,
					delete_orphans: true
				},
				ui: {
					theme: 'dark',
					show_hidden_files: false,
					size_format: 'auto',
					date_format: '%Y-%m-%d %H:%M',
					confirm_delete: true,
					confirm_overwrite: true,
					remember_window: true,
					window_width: 1400,
					window_height: 900,
					recent_paths_count: 10,
					recent_local_paths: [],
					recent_remote_paths: []
				},
				logging: {
					level: 'info',
					file_enabled: true,
					log_path: null,
					max_file_size_mb: 10,
					max_files: 5
				}
			};
		}
	}

	function toggleSection(section: keyof typeof expandedSections) {
		expandedSections[section] = !expandedSections[section];
	}

	function close() {
		dispatch('close');
	}

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const k = 1024;
		const sizes = ['B', 'KB', 'MB', 'GB'];
		const i = Math.floor(Math.log(bytes) / Math.log(k));
		return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
	}
</script>

<div class="modal-overlay" on:click|self={close}>
	<div class="modal-content glass-panel">
		<div class="modal-header">
			<div class="header-title">
				<Settings size={20} class="neon-text-magenta" />
				<span>Settings</span>
			</div>
			<button class="close-btn" on:click={close}>
				<X size={20} />
			</button>
		</div>

		{#if loading}
			<div class="loading-state">
				<Loader2 size={32} class="animate-spin" />
				<span>Loading settings...</span>
			</div>
		{:else if config}
			<div class="modal-body">
				{#if error}
					<div class="error-message">
						<AlertTriangle size={16} />
						<span>{error}</span>
					</div>
				{/if}

				{#if success}
					<div class="success-message">
						<Check size={16} />
						<span>Settings saved successfully!</span>
					</div>
				{/if}

				<!-- Connection Settings -->
				<div class="settings-section">
					<button class="section-header" on:click={() => toggleSection('connection')}>
						{#if expandedSections.connection}
							<ChevronDown size={16} />
						{:else}
							<ChevronRight size={16} />
						{/if}
						<Wifi size={18} />
						<span>Connection</span>
					</button>
					{#if expandedSections.connection}
						<div class="section-content">
							<div class="form-row">
								<div class="form-group">
									<label>SSH Connect Timeout (seconds)</label>
									<input type="number" class="input-field" bind:value={config.connection.ssh_connect_timeout_secs} min="1" max="120" />
								</div>
								<div class="form-group">
									<label>TCP Timeout (seconds)</label>
									<input type="number" class="input-field" bind:value={config.connection.tcp_timeout_secs} min="5" max="300" />
								</div>
							</div>
							<div class="form-row">
								<div class="form-group">
									<label>Max Retries</label>
									<input type="number" class="input-field" bind:value={config.connection.max_retries} min="0" max="10" />
								</div>
								<div class="form-group">
									<label>Retry Delay (ms)</label>
									<input type="number" class="input-field" bind:value={config.connection.retry_delay_ms} min="100" max="10000" step="100" />
								</div>
							</div>
							<div class="form-group">
								<label>Keep-Alive Interval (seconds)</label>
								<input type="number" class="input-field" bind:value={config.connection.keepalive_secs} min="0" max="300" />
								<span class="input-hint">0 = disabled</span>
							</div>
						</div>
					{/if}
				</div>

				<!-- Transfer Settings -->
				<div class="settings-section">
					<button class="section-header" on:click={() => toggleSection('transfer')}>
						{#if expandedSections.transfer}
							<ChevronDown size={16} />
						{:else}
							<ChevronRight size={16} />
						{/if}
						<ArrowUpDown size={18} />
						<span>Transfer</span>
					</button>
					{#if expandedSections.transfer}
						<div class="section-content">
							<div class="form-row">
								<div class="form-group">
									<label>Buffer Size</label>
									<select class="input-field" bind:value={config.transfer.buffer_size}>
										<option value={32768}>32 KB</option>
										<option value={65536}>64 KB (Default)</option>
										<option value={131072}>128 KB</option>
										<option value={262144}>256 KB</option>
										<option value={524288}>512 KB</option>
										<option value={1048576}>1 MB</option>
									</select>
								</div>
								<div class="form-group">
									<label>Max Concurrent Transfers</label>
									<input type="number" class="input-field" bind:value={config.transfer.max_concurrent} min="1" max="16" />
								</div>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.transfer.throttle_enabled} />
									<span>Enable bandwidth throttling</span>
								</label>
							</div>
							{#if config.transfer.throttle_enabled}
								<div class="form-group">
									<label>Max Bandwidth (KB/s)</label>
									<input type="number" class="input-field" bind:value={config.transfer.max_bandwidth_kbps} min="0" step="100" />
									<span class="input-hint">0 = unlimited</span>
								</div>
							{/if}
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.transfer.resume_enabled} />
									<span>Resume incomplete transfers</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.transfer.verify_after_transfer} />
									<span>Verify file integrity after transfer</span>
								</label>
							</div>
						</div>
					{/if}
				</div>

				<!-- Sync Settings -->
				<div class="settings-section">
					<button class="section-header" on:click={() => toggleSection('sync')}>
						{#if expandedSections.sync}
							<ChevronDown size={16} />
						{:else}
							<ChevronRight size={16} />
						{/if}
						<FolderSync size={18} />
						<span>Sync / Compare</span>
					</button>
					{#if expandedSections.sync}
						<div class="section-content">
							<div class="form-group">
								<label>Max Hash Size</label>
								<select class="input-field" bind:value={config.sync.max_hash_size_bytes}>
									<option value={104857600}>100 MB</option>
									<option value={524288000}>500 MB</option>
									<option value={1073741824}>1 GB (Default)</option>
									<option value={5368709120}>5 GB</option>
									<option value={10737418240}>10 GB</option>
								</select>
								<span class="input-hint">Files larger than this will skip content hashing</span>
							</div>
							<div class="form-row">
								<div class="form-group">
									<label>Timestamp Tolerance (seconds)</label>
									<input type="number" class="input-field" bind:value={config.sync.timestamp_tolerance_secs} min="0" max="10" />
								</div>
								<div class="form-group">
									<label>Max Directory Depth</label>
									<input type="number" class="input-field" bind:value={config.sync.max_depth} min="0" max="100" />
									<span class="input-hint">0 = unlimited</span>
								</div>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.sync.preserve_permissions} />
									<span>Preserve file permissions</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.sync.preserve_timestamps} />
									<span>Preserve file timestamps</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.sync.follow_symlinks} />
									<span>Follow symbolic links</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.sync.include_hidden} />
									<span>Include hidden files</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.sync.delete_orphans} />
									<span>Delete files in target that don't exist in source (mirror mode)</span>
								</label>
							</div>
						</div>
					{/if}
				</div>

				<!-- UI Settings -->
				<div class="settings-section">
					<button class="section-header" on:click={() => toggleSection('ui')}>
						{#if expandedSections.ui}
							<ChevronDown size={16} />
						{:else}
							<ChevronRight size={16} />
						{/if}
						<Monitor size={18} />
						<span>Interface</span>
					</button>
					{#if expandedSections.ui}
						<div class="section-content">
							<div class="form-group">
								<label>Size Format</label>
								<select class="input-field" bind:value={config.ui.size_format}>
									<option value="auto">Auto</option>
									<option value="bytes">Bytes</option>
									<option value="kb">KB</option>
									<option value="mb">MB</option>
								</select>
							</div>
							<div class="form-group">
								<label>Date Format</label>
								<input type="text" class="input-field" bind:value={config.ui.date_format} placeholder="%Y-%m-%d %H:%M" />
								<span class="input-hint">Use strftime format codes</span>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.ui.show_hidden_files} />
									<span>Show hidden files by default</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.ui.confirm_delete} />
									<span>Confirm before delete</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.ui.confirm_overwrite} />
									<span>Confirm before overwrite</span>
								</label>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.ui.remember_window} />
									<span>Remember window size and position</span>
								</label>
							</div>
							<div class="form-group">
								<label>Recent Paths to Remember</label>
								<input type="number" class="input-field" bind:value={config.ui.recent_paths_count} min="0" max="50" />
							</div>
						</div>
					{/if}
				</div>

				<!-- Logging Settings -->
				<div class="settings-section">
					<button class="section-header" on:click={() => toggleSection('logging')}>
						{#if expandedSections.logging}
							<ChevronDown size={16} />
						{:else}
							<ChevronRight size={16} />
						{/if}
						<FileText size={18} />
						<span>Logging</span>
					</button>
					{#if expandedSections.logging}
						<div class="section-content">
							<div class="form-group">
								<label>Log Level</label>
								<select class="input-field" bind:value={config.logging.level}>
									<option value="error">Error</option>
									<option value="warn">Warning</option>
									<option value="info">Info (Default)</option>
									<option value="debug">Debug</option>
									<option value="trace">Trace</option>
								</select>
							</div>
							<div class="form-group checkbox-group">
								<label class="checkbox-label">
									<input type="checkbox" bind:checked={config.logging.file_enabled} />
									<span>Enable file logging</span>
								</label>
							</div>
							{#if config.logging.file_enabled}
								<div class="form-group">
									<label>Log File Path</label>
									<input type="text" class="input-field" bind:value={config.logging.log_path} placeholder="Leave empty for default location" />
									<span class="input-hint">Custom directory path for log files (e.g., C:\Logs\GhostXfer)</span>
								</div>
								<div class="form-row">
									<div class="form-group">
										<label>Max Log File Size (MB)</label>
										<input type="number" class="input-field" bind:value={config.logging.max_file_size_mb} min="1" max="100" />
									</div>
									<div class="form-group">
										<label>Max Log Files</label>
										<input type="number" class="input-field" bind:value={config.logging.max_files} min="1" max="20" />
									</div>
								</div>
							{/if}
						</div>
					{/if}
				</div>
			</div>

			<div class="modal-footer">
				<button class="btn btn-ghost" on:click={resetToDefaults}>
					<RotateCcw size={16} />
					<span>Reset Defaults</span>
				</button>
				<div class="footer-right">
					<button class="btn btn-ghost" on:click={close}>Cancel</button>
					<button class="btn btn-primary" on:click={saveConfig} disabled={saving}>
						{#if saving}
							<Loader2 size={16} class="animate-spin" />
							<span>Saving...</span>
						{:else}
							<Save size={16} />
							<span>Save Settings</span>
						{/if}
					</button>
				</div>
			</div>
		{:else}
			<div class="error-state">
				<AlertTriangle size={32} />
				<span>Failed to load settings</span>
				<button class="btn btn-ghost" on:click={loadConfig}>Retry</button>
			</div>
		{/if}
	</div>
</div>

<style>
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 100;
		animation: fadeIn 0.2s ease;
	}

	@keyframes fadeIn {
		from { opacity: 0; }
		to { opacity: 1; }
	}

	.modal-content {
		width: 100%;
		max-width: 600px;
		max-height: 85vh;
		display: flex;
		flex-direction: column;
		animation: slideUp 0.3s ease;
	}

	@keyframes slideUp {
		from {
			opacity: 0;
			transform: translateY(20px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.25rem;
		border-bottom: 1px solid var(--dark-600);
		flex-shrink: 0;
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 1.125rem;
		font-weight: 600;
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: var(--dark-600);
		color: #fff;
	}

	.modal-body {
		padding: 1rem 1.25rem;
		overflow-y: auto;
		flex: 1;
	}

	.loading-state,
	.error-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 3rem;
		gap: 1rem;
		color: #888;
	}

	.error-state {
		color: var(--neon-orange);
	}

	.settings-section {
		margin-bottom: 0.5rem;
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		overflow: hidden;
	}

	.section-header {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.875rem 1rem;
		background: var(--dark-700);
		border: none;
		color: #e0e0e0;
		font-family: inherit;
		font-size: 0.9375rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.section-header:hover {
		background: var(--dark-600);
	}

	.section-content {
		padding: 1rem;
		background: var(--dark-800);
		border-top: 1px solid var(--dark-600);
	}

	.form-group {
		margin-bottom: 1rem;
	}

	.form-group:last-child {
		margin-bottom: 0;
	}

	.form-group label {
		display: block;
		font-size: 0.75rem;
		font-weight: 500;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.375rem;
	}

	.form-row {
		display: flex;
		gap: 1rem;
	}

	.form-row .form-group {
		flex: 1;
	}

	.input-field {
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #e0e0e0;
		font-family: inherit;
		font-size: 0.875rem;
		transition: all 0.2s ease;
	}

	.input-field:focus {
		outline: none;
		border-color: var(--neon-cyan);
	}

	select.input-field {
		cursor: pointer;
	}

	.input-hint {
		display: block;
		font-size: 0.6875rem;
		color: #666;
		margin-top: 0.25rem;
	}

	.checkbox-group {
		margin-bottom: 0.75rem;
	}

	.checkbox-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		color: #b8b8b8;
		cursor: pointer;
	}

	.checkbox-label input {
		width: 16px;
		height: 16px;
		accent-color: var(--neon-cyan);
	}

	.error-message,
	.success-message {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem;
		border-radius: 6px;
		font-size: 0.8125rem;
		margin-bottom: 1rem;
	}

	.error-message {
		background: rgba(255, 102, 0, 0.15);
		border: 1px solid var(--neon-orange);
		color: var(--neon-orange);
	}

	.success-message {
		background: rgba(0, 255, 136, 0.15);
		border: 1px solid var(--neon-green);
		color: var(--neon-green);
	}

	.modal-footer {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 1rem 1.25rem;
		border-top: 1px solid var(--dark-600);
		flex-shrink: 0;
	}

	.footer-right {
		display: flex;
		gap: 0.75rem;
	}

	.btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		border-radius: 6px;
		font-family: inherit;
		font-size: 0.875rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-ghost {
		background: transparent;
		border: 1px solid var(--dark-500);
		color: #888;
	}

	.btn-ghost:hover {
		background: var(--dark-700);
		color: #e0e0e0;
	}

	.btn-primary {
		background: var(--neon-cyan);
		border: 1px solid var(--neon-cyan);
		color: #000;
	}

	.btn-primary:hover {
		background: transparent;
		color: var(--neon-cyan);
	}

	.btn-primary:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	:global(.animate-spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
