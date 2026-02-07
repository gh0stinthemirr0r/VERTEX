<script lang="ts">
	import {
		FolderSync, Folder, ArrowRight, ArrowLeft, ArrowLeftRight,
		Copy, Trash2, AlertTriangle, Check, X, Loader2, FolderOpen,
		Play, RefreshCw, Ban, Wifi, Settings, ChevronRight, Filter,
		Shield, RotateCcw, Archive, Clock, Eye
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import PathSelector from './PathSelector.svelte';
	import { syncStore, connectionsStore } from './stores';

	interface SyncItem {
		relative_path: string;
		name: string;
		is_dir: boolean;
		action: string;
		direction: string;
		source_path: string | null;
		target_path: string | null;
		size: number;
		status_message: string;
	}

	interface SyncPlan {
		items: SyncItem[];
		total_copy: number;
		total_delete: number;
		total_update: number;
		total_skip: number;
		total_conflicts: number;
		total_size: number;
	}

	interface SyncProgress {
		current_file: string;
		files_processed: number;
		files_total: number;
		bytes_processed: number;
		bytes_total: number;
		current_action: string;
		errors: string[];
		completed: boolean;
		cancelled: boolean;
	}

	let leftPath = '';
	let rightPath = '';
	let leftConnectionId: string | null = null;
	let rightConnectionId: string | null = null;
	let leftType: 'local' | 'sftp' | 'ftp' | 'scp' = 'local';
	let rightType: 'local' | 'sftp' | 'ftp' | 'scp' = 'local';
	let direction = 'left_to_right';
	let compareContent = false;

	let planning = false;
	let syncing = false;
	let plan: SyncPlan | null = null;
	let progress: SyncProgress | null = null;
	let error = '';

	// Advanced options
	let showAdvancedOptions = false;
	let verifyAfterCopy = false;
	let useRecycleBin = true;
	let preserveTimestamps = true;
	let backupBeforeOverwrite = false;
	let backupPath = '';
	let excludePatterns = '';
	let includePatterns = '';
	let maxRetries = 3;
	let ignoreHidden = false;
	let caseInsensitive = true;
	let dryRun = false;

	const directionOptions = [
		{ value: 'left_to_right', label: 'Source → Target', icon: ArrowRight, color: 'cyan' },
		{ value: 'right_to_left', label: 'Target → Source', icon: ArrowLeft, color: 'magenta' },
		{ value: 'bidirectional', label: 'Bidirectional', icon: ArrowLeftRight, color: 'green' },
		{ value: 'mirror', label: 'Mirror (exact copy)', icon: Copy, color: 'orange' },
	];

	const actionConfig: Record<string, { icon: any; color: string; label: string }> = {
		'Copy': { icon: Copy, color: 'cyan', label: 'Copy' },
		'Delete': { icon: Trash2, color: 'red', label: 'Delete' },
		'Update': { icon: RefreshCw, color: 'yellow', label: 'Update' },
		'Skip': { icon: Ban, color: 'gray', label: 'Skip' },
		'Conflict': { icon: AlertTriangle, color: 'orange', label: 'Conflict' },
	};

	function handleLeftChange(e: CustomEvent) {
		leftPath = e.detail.path;
		leftConnectionId = e.detail.connectionId;
		leftType = e.detail.type;
	}

	function handleRightChange(e: CustomEvent) {
		rightPath = e.detail.path;
		rightConnectionId = e.detail.connectionId;
		rightType = e.detail.type;
	}

	async function previewSync() {
		if (!leftPath || !rightPath) {
			error = 'Please select both source and target folders';
			return;
		}

		planning = true;
		error = '';
		plan = null;

		try {
			plan = await invoke('get_sync_preview', {
				request: {
					left_path: leftPath,
					right_path: rightPath,
					direction,
					compare_content: compareContent,
					left_connection_id: leftConnectionId,
					right_connection_id: rightConnectionId
				}
			});
		} catch (e) {
			error = String(e);
		} finally {
			planning = false;
		}
	}

	async function executeSync() {
		if (!plan) return;

		syncing = true;
		error = '';
		progress = null;

		try {
			// Build request with connection info for history tracking
			const request = {
				plan,
				left_path: leftPath,
				right_path: rightPath,
				direction,
				compare_content: compareContent,
				left_type: leftType,
				left_host: leftConnectionId ? getConnectionHost(leftConnectionId) : null,
				left_port: leftConnectionId ? getConnectionPort(leftConnectionId) : null,
				left_username: leftConnectionId ? getConnectionUsername(leftConnectionId) : null,
				right_type: rightType,
				right_host: rightConnectionId ? getConnectionHost(rightConnectionId) : null,
				right_port: rightConnectionId ? getConnectionPort(rightConnectionId) : null,
				right_username: rightConnectionId ? getConnectionUsername(rightConnectionId) : null
			};

			progress = await invoke('sync_folders', {
				plan,
				request
			});
		} catch (e) {
			error = String(e);
		} finally {
			syncing = false;
		}
	}

	function getConnectionHost(connId: string): string | null {
		const conn = $connectionsStore.find(c => c.id === connId);
		return conn?.host || null;
	}

	function getConnectionPort(connId: string): number | null {
		const conn = $connectionsStore.find(c => c.id === connId);
		return conn?.port || null;
	}

	function getConnectionUsername(connId: string): string | null {
		const conn = $connectionsStore.find(c => c.id === connId);
		return conn?.username || null;
	}

	async function cancelSync() {
		try {
			await invoke('cancel_operation');
		} catch (e) {
			console.error('Failed to cancel:', e);
		}
	}

	function formatSize(bytes: number): string {
		if (bytes === 0) return '0 B';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	function resetSync() {
		plan = null;
		progress = null;
		error = '';
	}

	$: activeItems = plan?.items.filter(i => i.action !== 'Skip') || [];
	$: progressPercent = progress ? (progress.bytes_processed / progress.bytes_total) * 100 : 0;
	$: isRemoteSync = leftType !== 'local' || rightType !== 'local';
</script>

<div class="sync-view">
	<!-- Setup Panel -->
	<div class="setup-panel glass-panel">
		<div class="panel-header">
			<div class="panel-title">
				<FolderSync size={20} class="neon-text-green" />
				<span>Folder Sync</span>
			</div>
			{#if isRemoteSync}
				<div class="remote-badge">
					<Wifi size={14} />
					<span>Remote Transfer</span>
				</div>
			{/if}
		</div>

		<div class="setup-row">
			<div class="path-group">
				<PathSelector
					label="Source"
					labelColor="cyan"
					bind:path={leftPath}
					bind:connectionId={leftConnectionId}
					on:change={handleLeftChange}
					disabled={syncing}
				/>
			</div>

			<div class="sync-icon">
				<FolderSync size={24} class="neon-text-green animate-pulse-glow" />
			</div>

			<div class="path-group">
				<PathSelector
					label="Target"
					labelColor="magenta"
					bind:path={rightPath}
					bind:connectionId={rightConnectionId}
					on:change={handleRightChange}
					disabled={syncing}
				/>
			</div>
		</div>

		<!-- Direction Selector -->
		<div class="direction-selector">
			<span class="direction-label">Sync Direction:</span>
			<div class="direction-options">
				{#each directionOptions as opt}
					<button
						class="direction-btn {opt.color}"
						class:active={direction === opt.value}
						on:click={() => direction = opt.value}
						disabled={syncing}
					>
						<svelte:component this={opt.icon} size={16} />
						<span>{opt.label}</span>
					</button>
				{/each}
			</div>
		</div>

		<!-- Advanced Options Toggle -->
		<button
			class="options-toggle"
			on:click={() => showAdvancedOptions = !showAdvancedOptions}
			class:expanded={showAdvancedOptions}
		>
			<Settings size={16} />
			<span>Advanced Options</span>
			<span class="toggle-chevron" class:rotated={showAdvancedOptions}>
				<ChevronRight size={16} />
			</span>
		</button>

		<!-- Advanced Options Panel -->
		{#if showAdvancedOptions}
			<div class="advanced-options">
				<div class="options-grid">
					<!-- Safety Options -->
					<div class="option-group">
						<span class="option-label">
							<Shield size={14} />
							Safety Options
						</span>
						<div class="checkbox-group">
							<label class="checkbox-option">
								<input type="checkbox" bind:checked={verifyAfterCopy} disabled={syncing} />
								<span>Verify files after copy (SHA-256)</span>
							</label>
							<label class="checkbox-option">
								<input type="checkbox" bind:checked={useRecycleBin} disabled={syncing} />
								<span>Use recycle bin for deletes</span>
							</label>
							<label class="checkbox-option">
								<input type="checkbox" bind:checked={preserveTimestamps} disabled={syncing} />
								<Clock size={14} />
								<span>Preserve timestamps</span>
							</label>
						</div>
					</div>

					<!-- Backup Options -->
					<div class="option-group">
						<span class="option-label">
							<Archive size={14} />
							Backup Options
						</span>
						<label class="checkbox-option">
							<input type="checkbox" bind:checked={backupBeforeOverwrite} disabled={syncing} />
							<span>Backup before overwrite</span>
						</label>
						{#if backupBeforeOverwrite}
							<input
								type="text"
								bind:value={backupPath}
								placeholder="Backup folder path (optional)"
								class="option-input"
								disabled={syncing}
							/>
							<span class="option-hint">Leave empty to use default backup location</span>
						{/if}
					</div>

					<!-- Retry Options -->
					<div class="option-group">
						<label class="option-label" for="max-retries">
							<RotateCcw size={14} />
							Max Retries on Error
						</label>
						<input
							id="max-retries"
							type="number"
							bind:value={maxRetries}
							min="0"
							max="10"
							class="option-input"
							disabled={syncing}
						/>
						<span class="option-hint">Number of retry attempts for failed operations</span>
					</div>

					<!-- File Handling Options -->
					<div class="option-group">
						<span class="option-label">
							<Eye size={14} />
							File Handling
						</span>
						<div class="checkbox-group">
							<label class="checkbox-option">
								<input type="checkbox" bind:checked={ignoreHidden} disabled={syncing} />
								<span>Ignore hidden files</span>
							</label>
							<label class="checkbox-option">
								<input type="checkbox" bind:checked={caseInsensitive} disabled={syncing} />
								<span>Case-insensitive file names</span>
							</label>
							<label class="checkbox-option warning">
								<input type="checkbox" bind:checked={dryRun} disabled={syncing} />
								<span>Dry run (preview only, no changes)</span>
							</label>
						</div>
					</div>

					<!-- Filter Patterns -->
					<div class="option-group wide">
						<label class="option-label" for="sync-exclude-patterns">
							<Filter size={14} />
							Exclude Patterns
						</label>
						<input
							id="sync-exclude-patterns"
							type="text"
							bind:value={excludePatterns}
							placeholder="*.tmp, *.log, node_modules, .git"
							class="option-input"
							disabled={syncing}
						/>
						<span class="option-hint">Comma-separated glob patterns to exclude from sync</span>
					</div>

					<div class="option-group wide">
						<label class="option-label" for="sync-include-patterns">
							<Filter size={14} />
							Include Patterns
						</label>
						<input
							id="sync-include-patterns"
							type="text"
							bind:value={includePatterns}
							placeholder="*.js, *.ts, src/**"
							class="option-input"
							disabled={syncing}
						/>
						<span class="option-hint">Comma-separated glob patterns to include (empty = all)</span>
					</div>
				</div>
			</div>
		{/if}

		<div class="setup-actions">
			<div class="action-left">
				<label class="checkbox-label">
					<input type="checkbox" bind:checked={compareContent} disabled={syncing} />
					<span>Compare file contents</span>
				</label>
				<div class="action-hints">
					{#if verifyAfterCopy}
						<span class="hint-badge verify">
							<Shield size={12} />
							Verify
						</span>
					{/if}
					{#if backupBeforeOverwrite}
						<span class="hint-badge backup">
							<Archive size={12} />
							Backup
						</span>
					{/if}
					{#if excludePatterns || includePatterns}
						<span class="hint-badge filter">
							<Filter size={12} />
							Filters
						</span>
					{/if}
					{#if dryRun}
						<span class="hint-badge dryrun">
							<Eye size={12} />
							Dry run
						</span>
					{/if}
				</div>
			</div>

			{#if !plan}
				<button
					class="btn btn-primary"
					on:click={previewSync}
					disabled={planning || !leftPath || !rightPath}
				>
					{#if planning}
						<Loader2 size={18} class="animate-spin" />
						<span>Analyzing...</span>
					{:else}
						<RefreshCw size={18} />
						<span>Preview Sync</span>
					{/if}
				</button>
			{:else}
				<div class="action-buttons">
					<button class="btn btn-ghost" on:click={resetSync} disabled={syncing}>
						Reset
					</button>
					<button
						class="btn btn-sync"
						on:click={executeSync}
						disabled={syncing || activeItems.length === 0}
					>
						{#if syncing}
							<Loader2 size={18} class="animate-spin" />
							<span>Syncing...</span>
						{:else}
							<Play size={18} />
							<span>Start Sync</span>
						{/if}
					</button>
				</div>
			{/if}
		</div>
	</div>

	{#if error}
		<div class="error-banner">
			<AlertTriangle size={18} />
			<span>{error}</span>
		</div>
	{/if}

	{#if syncing || progress}
		<!-- Progress Panel -->
		<div class="progress-panel glass-panel">
			<div class="progress-header">
				<span class="ghost-icon">👻</span>
				<span class="progress-title">
					{#if progress?.completed}
						Sync Complete!
					{:else if progress?.cancelled}
						Sync Cancelled
					{:else}
						Syncing Files...
					{/if}
				</span>
				{#if syncing && !progress?.completed}
					<button class="btn btn-danger" on:click={cancelSync}>
						<X size={16} />
						Cancel
					</button>
				{/if}
			</div>

			<div class="progress-bar">
				<div class="progress-bar-fill" style="width: {progressPercent}%"></div>
			</div>

			<div class="progress-stats">
				<span>{progress?.files_processed || 0} / {progress?.files_total || 0} files</span>
				<span>{formatSize(progress?.bytes_processed || 0)} / {formatSize(progress?.bytes_total || 0)}</span>
			</div>

			{#if progress?.current_file}
				<div class="current-file">
					<span class="text-gray-500">Current:</span>
					<span>{progress.current_file}</span>
				</div>
			{/if}

			{#if progress?.errors && progress.errors.length > 0}
				<div class="error-list">
					<h4 class="text-red-400">Errors ({progress.errors.length}):</h4>
					{#each progress.errors.slice(0, 5) as err}
						<div class="error-item">{err}</div>
					{/each}
				</div>
			{/if}
		</div>
	{/if}

	{#if plan && !syncing && !progress?.completed}
		<!-- Plan Summary -->
		<div class="plan-summary">
			<div class="summary-card copy">
				<Copy size={20} />
				<span class="summary-value">{plan.total_copy}</span>
				<span class="summary-label">Copy</span>
			</div>
			<div class="summary-card update">
				<RefreshCw size={20} />
				<span class="summary-value">{plan.total_update}</span>
				<span class="summary-label">Update</span>
			</div>
			<div class="summary-card delete">
				<Trash2 size={20} />
				<span class="summary-value">{plan.total_delete}</span>
				<span class="summary-label">Delete</span>
			</div>
			<div class="summary-card skip">
				<Ban size={20} />
				<span class="summary-value">{plan.total_skip}</span>
				<span class="summary-label">Skip</span>
			</div>
			<div class="summary-card conflict">
				<AlertTriangle size={20} />
				<span class="summary-value">{plan.total_conflicts}</span>
				<span class="summary-label">Conflicts</span>
			</div>
			<div class="summary-card size">
				<Folder size={20} />
				<span class="summary-value">{formatSize(plan.total_size)}</span>
				<span class="summary-label">Total Size</span>
			</div>
		</div>

		<!-- Sync Items -->
		<div class="sync-items glass-panel">
			<div class="items-header">
				<span>Sync Preview ({activeItems.length} actions)</span>
			</div>

			<div class="items-list">
				{#each plan.items as item}
					{@const config = actionConfig[item.action]}
					<div class="item-row" class:skip={item.action === 'Skip'}>
						<span class="item-action action-{config?.color || 'gray'}">
							{#if config}
								<svelte:component this={config.icon} size={14} />
							{/if}
							{config?.label || item.action}
						</span>
						<span class="item-name">
							{#if item.is_dir}
								<Folder size={14} class="text-neon-cyan" />
							{/if}
							{item.name}
						</span>
						<span class="item-size">{formatSize(item.size)}</span>
						<span class="item-message">{item.status_message}</span>
					</div>
				{/each}
			</div>
		</div>
	{:else if !planning && !plan && !syncing}
		<div class="empty-state">
			<FolderSync size={64} class="text-gray-600" />
			<h3>Ready to Sync</h3>
			<p>Select source and target folders (local or remote), choose sync direction</p>
			<div class="empty-tips">
				<div class="tip">
					<span class="tip-icon">📤</span>
					<span>Push local changes to remote server</span>
				</div>
				<div class="tip">
					<span class="tip-icon">📥</span>
					<span>Pull remote changes to local</span>
				</div>
				<div class="tip">
					<span class="tip-icon">🔄</span>
					<span>Bidirectional sync keeps both sides updated</span>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.sync-view {
		display: flex;
		flex-direction: column;
		height: 100%;
		padding: 1rem;
		gap: 1rem;
		overflow: hidden;
	}

	.setup-panel {
		padding: 1.25rem;
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid var(--dark-600);
	}

	.panel-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 1rem;
		font-weight: 600;
	}

	.remote-badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.75rem;
		background: rgba(0, 255, 136, 0.15);
		border: 1px solid var(--neon-green);
		border-radius: 4px;
		font-size: 0.75rem;
		color: var(--neon-green);
	}

	.setup-row {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
	}

	.path-group {
		flex: 1;
	}

	.sync-icon {
		padding-top: 1.75rem;
	}

	.direction-selector {
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.direction-label {
		font-size: 0.75rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.5rem;
		display: block;
	}

	.direction-options {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.direction-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		font-size: 0.8125rem;
		font-family: inherit;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.direction-btn:hover { border-color: var(--neon-cyan); color: var(--neon-cyan); }
	.direction-btn.cyan.active { border-color: var(--neon-cyan); color: var(--neon-cyan); background: rgba(0, 255, 255, 0.1); }
	.direction-btn.magenta.active { border-color: var(--neon-magenta); color: var(--neon-magenta); background: rgba(255, 0, 255, 0.1); }
	.direction-btn.green.active { border-color: var(--neon-green); color: var(--neon-green); background: rgba(0, 255, 136, 0.1); }
	.direction-btn.orange.active { border-color: var(--neon-orange); color: var(--neon-orange); background: rgba(255, 102, 0, 0.1); }

	.setup-actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.action-buttons {
		display: flex;
		gap: 0.5rem;
	}

	.checkbox-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		color: #888;
		cursor: pointer;
	}

	.checkbox-label input {
		width: 16px;
		height: 16px;
		accent-color: var(--neon-cyan);
	}

	.error-banner {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		background: rgba(255, 102, 0, 0.15);
		border: 1px solid var(--neon-orange);
		border-radius: 6px;
		color: var(--neon-orange);
		font-size: 0.875rem;
	}

	.progress-panel {
		padding: 1.25rem;
	}

	.progress-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 1rem;
	}

	.ghost-icon {
		font-size: 1.5rem;
		filter: drop-shadow(0 0 8px var(--neon-green));
		animation: ghost-bounce 2s ease-in-out infinite;
	}

	@keyframes ghost-bounce {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-5px); }
	}

	.progress-title {
		flex: 1;
		font-size: 1.125rem;
		font-weight: 600;
		color: var(--neon-green);
	}

	.progress-bar {
		height: 8px;
		background: var(--dark-600);
		border-radius: 4px;
		overflow: hidden;
	}

	.progress-bar-fill {
		height: 100%;
		background: linear-gradient(90deg, var(--neon-cyan), var(--neon-green));
		border-radius: 4px;
		transition: width 0.3s ease;
		box-shadow: 0 0 10px var(--neon-cyan);
	}

	.progress-stats {
		display: flex;
		justify-content: space-between;
		margin-top: 0.75rem;
		font-size: 0.8125rem;
		color: #888;
	}

	.current-file {
		margin-top: 0.75rem;
		padding: 0.5rem;
		background: var(--dark-700);
		border-radius: 4px;
		font-size: 0.8125rem;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.error-list {
		margin-top: 1rem;
		padding: 0.75rem;
		background: rgba(255, 0, 0, 0.1);
		border-radius: 6px;
	}

	.error-item {
		font-size: 0.75rem;
		color: #ff6666;
		margin-top: 0.25rem;
	}

	.plan-summary {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		gap: 0.75rem;
	}

	.summary-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 0.75rem;
		background: var(--dark-700);
		border-radius: 8px;
		gap: 0.25rem;
	}

	.summary-card.copy { color: var(--neon-cyan); }
	.summary-card.update { color: var(--neon-yellow); }
	.summary-card.delete { color: var(--neon-orange); }
	.summary-card.skip { color: #666; }
	.summary-card.conflict { color: var(--neon-orange); }
	.summary-card.size { color: var(--neon-green); }

	.summary-value {
		font-size: 1.25rem;
		font-weight: 700;
	}

	.summary-label {
		font-size: 0.7rem;
		color: #888;
		text-transform: uppercase;
	}

	.sync-items {
		flex: 1;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.items-header {
		padding: 0.75rem 1rem;
		border-bottom: 1px solid var(--dark-600);
		font-size: 0.875rem;
		font-weight: 600;
	}

	.items-list {
		flex: 1;
		overflow-y: auto;
	}

	.item-row {
		display: grid;
		grid-template-columns: 100px 1fr 80px 1fr;
		gap: 1rem;
		padding: 0.5rem 1rem;
		font-size: 0.8125rem;
		border-bottom: 1px solid var(--dark-700);
	}

	.item-row.skip {
		opacity: 0.4;
	}

	.item-action {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
	}

	.action-cyan { color: var(--neon-cyan); }
	.action-yellow { color: var(--neon-yellow); }
	.action-red { color: var(--neon-orange); }
	.action-gray { color: #666; }
	.action-orange { color: var(--neon-orange); }

	.item-name {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.item-size {
		text-align: right;
		color: #666;
	}

	.item-message {
		color: #888;
		font-size: 0.75rem;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		flex: 1;
		gap: 1rem;
		color: #666;
	}

	.empty-state h3 {
		font-size: 1.25rem;
		color: #888;
	}

	.empty-state p {
		font-size: 0.875rem;
	}

	.empty-tips {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		margin-top: 1rem;
	}

	.tip {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: #666;
	}

	.tip-icon {
		font-size: 1rem;
	}

	.btn-sync {
		background: linear-gradient(135deg, var(--neon-green), var(--neon-cyan));
		border: none;
		color: var(--dark-900);
		font-weight: 600;
	}

	.btn-sync:hover {
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.4);
	}

	.btn-danger {
		background: rgba(255, 102, 0, 0.2);
		border: 1px solid var(--neon-orange);
		color: var(--neon-orange);
	}

	.btn-danger:hover {
		background: rgba(255, 102, 0, 0.3);
	}

	/* Advanced Options Styles */
	.options-toggle {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.75rem 1rem;
		margin-top: 1rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		font-size: 0.875rem;
		font-family: inherit;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.options-toggle:hover {
		border-color: var(--neon-green);
		color: var(--neon-green);
	}

	.options-toggle.expanded {
		border-color: var(--neon-green);
		color: var(--neon-green);
		border-bottom-left-radius: 0;
		border-bottom-right-radius: 0;
	}

	.toggle-chevron {
		margin-left: auto;
		transition: transform 0.2s ease;
		display: flex;
		align-items: center;
	}

	.toggle-chevron.rotated {
		transform: rotate(90deg);
	}

	.advanced-options {
		padding: 1rem;
		background: var(--dark-750);
		border: 1px solid var(--dark-500);
		border-top: none;
		border-radius: 0 0 6px 6px;
	}

	.options-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 1rem;
	}

	.option-group {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
	}

	.option-group.wide {
		grid-column: span 2;
	}

	.option-label {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
		font-weight: 600;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.option-input {
		padding: 0.5rem 0.75rem;
		background: var(--dark-800);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #fff;
		font-size: 0.875rem;
		font-family: inherit;
		transition: border-color 0.2s ease;
	}

	.option-input:focus {
		outline: none;
		border-color: var(--neon-green);
	}

	.option-input:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.option-hint {
		font-size: 0.7rem;
		color: #666;
	}

	.checkbox-group {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.checkbox-option {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: #888;
		cursor: pointer;
	}

	.checkbox-option input {
		width: 16px;
		height: 16px;
		accent-color: var(--neon-green);
	}

	.checkbox-option.warning {
		color: var(--neon-yellow);
	}

	.action-left {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.action-hints {
		display: flex;
		gap: 0.5rem;
		align-items: center;
	}

	.hint-badge {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		font-size: 0.7rem;
	}

	.hint-badge.verify {
		background: rgba(0, 255, 136, 0.1);
		color: var(--neon-green);
	}

	.hint-badge.backup {
		background: rgba(0, 255, 255, 0.1);
		color: var(--neon-cyan);
	}

	.hint-badge.filter {
		background: rgba(255, 255, 0, 0.1);
		color: var(--neon-yellow);
	}

	.hint-badge.dryrun {
		background: rgba(255, 0, 255, 0.1);
		color: var(--neon-magenta);
	}
</style>
