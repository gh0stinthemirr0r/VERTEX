<script lang="ts">
	import {
		Copy, Folder, FolderSync, Trash2, AlertTriangle, Check, X, Loader2,
		Play, RefreshCw, Ban, Shield, Settings, Filter, Clock, HardDrive,
		CheckCircle, XCircle, AlertCircle, FileWarning, Undo2
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import PathSelector from './PathSelector.svelte';

	// Types
	interface MirrorItem {
		relative_path: string;
		name: string;
		is_dir: boolean;
		action: string;
		source_path: string | null;
		target_path: string | null;
		size: number;
		status_message: string;
		source_hash: string | null;
		target_hash: string | null;
		source_modified: string | null;
		target_modified: string | null;
	}

	interface MirrorPlan {
		items: MirrorItem[];
		files_to_copy: number;
		files_to_update: number;
		files_to_delete: number;
		dirs_to_create: number;
		dirs_to_remove: number;
		files_identical: number;
		bytes_to_transfer: number;
		bytes_to_free: number;
		source_path: string;
		target_path: string;
		is_dry_run: boolean;
		warnings: string[];
	}

	interface MirrorOperationResult {
		relative_path: string;
		action: string;
		success: boolean;
		error: string | null;
		verified: boolean | null;
		bytes_processed: number;
		duration_ms: number;
	}

	interface MirrorProgress {
		current_file: string;
		current_action: string;
		total_items: number;
		items_processed: number;
		bytes_total: number;
		bytes_processed: number;
		files_copied: number;
		files_updated: number;
		files_deleted: number;
		files_skipped: number;
		verification_failures: number;
		errors: MirrorOperationResult[];
		completed: boolean;
		cancelled: boolean;
		summary: string;
	}

	interface MirrorOptions {
		source_path: string;
		target_path: string;
		verify_content: boolean;
		verify_after_copy: boolean;
		use_recycle_bin: boolean;
		preserve_timestamps: boolean;
		exclude_patterns: string[];
		include_patterns: string[];
		backup_before_overwrite: boolean;
		backup_path: string | null;
		max_retries: number;
		dry_run: boolean;
	}

	// State
	let sourcePath = '';
	let targetPath = '';
	let sourceConnectionId: string | null = null;
	let targetConnectionId: string | null = null;

	// Options
	let verifyContent = false;
	let verifyAfterCopy = true;
	let useRecycleBin = true;
	let preserveTimestamps = true;
	let backupBeforeOverwrite = false;
	let maxRetries = 3;

	// Filters
	let excludePatterns = '';
	let includePatterns = '';
	let showAdvanced = false;

	// Validation result type
	interface ValidationResult {
		valid: boolean;
		errors: string[];
		warnings: string[];
	}

	// Operation state
	let planning = false;
	let mirroring = false;
	let verifying = false;
	let validating = false;
	let plan: MirrorPlan | null = null;
	let progress: MirrorProgress | null = null;
	let validationResult: ValidationResult | null = null;
	let error = '';

	// Tab for item list filter
	let activeTab: 'all' | 'actions' | 'deletions' | 'warnings' = 'actions';

	function handleSourceChange(e: CustomEvent) {
		sourcePath = e.detail.path;
		sourceConnectionId = e.detail.connectionId;
	}

	function handleTargetChange(e: CustomEvent) {
		targetPath = e.detail.path;
		targetConnectionId = e.detail.connectionId;
	}

	function buildOptions(): MirrorOptions {
		return {
			source_path: sourcePath,
			target_path: targetPath,
			verify_content: verifyContent,
			verify_after_copy: verifyAfterCopy,
			use_recycle_bin: useRecycleBin,
			preserve_timestamps: preserveTimestamps,
			exclude_patterns: excludePatterns.split('\n').map(p => p.trim()).filter(p => p),
			include_patterns: includePatterns.split('\n').map(p => p.trim()).filter(p => p),
			backup_before_overwrite: backupBeforeOverwrite,
			backup_path: null,
			max_retries: maxRetries,
			dry_run: false
		};
	}

	async function previewMirror() {
		if (!sourcePath || !targetPath) {
			error = 'Please select both source and target folders';
			return;
		}

		planning = true;
		error = '';
		plan = null;
		progress = null;

		try {
			plan = await invoke('get_mirror_preview', { options: buildOptions() });
		} catch (e) {
			error = String(e);
		} finally {
			planning = false;
		}
	}

	async function executeMirror() {
		if (!plan) return;

		// Run preflight validation first
		validating = true;
		error = '';
		validationResult = null;

		try {
			validationResult = await invoke('preflight_check', {
				sourcePath: sourcePath,
				targetPath: targetPath,
				estimatedBytes: plan.bytes_to_transfer
			});

			// If validation failed, stop here
			if (!validationResult || !validationResult.valid) {
				validating = false;
				return;
			}
		} catch (e) {
			error = `Validation failed: ${e}`;
			validating = false;
			return;
		}

		validating = false;

		// Show confirmation for deletions
		if (plan.files_to_delete > 0) {
			const confirmed = confirm(
				`Warning: This mirror operation will DELETE ${plan.files_to_delete} files ` +
				`and ${plan.dirs_to_remove} directories from the target.\n\n` +
				`${useRecycleBin ? 'Files will be moved to the Recycle Bin.' : 'Files will be PERMANENTLY deleted.'}\n\n` +
				`Are you sure you want to proceed?`
			);
			if (!confirmed) return;
		}

		// Show validation warnings if any
		if (validationResult && validationResult.warnings.length > 0) {
			const proceedWithWarnings = confirm(
				`Validation warnings:\n\n${validationResult.warnings.join('\n')}\n\nDo you want to proceed anyway?`
			);
			if (!proceedWithWarnings) return;
		}

		mirroring = true;
		error = '';
		progress = null;

		try {
			progress = await invoke('execute_mirror', { options: buildOptions() });
		} catch (e) {
			error = String(e);
		} finally {
			mirroring = false;
		}
	}

	async function verifyMirrorIntegrity() {
		if (!sourcePath || !targetPath) {
			error = 'Please select both source and target folders';
			return;
		}

		verifying = true;
		error = '';
		progress = null;

		try {
			progress = await invoke('verify_mirror', {
				sourcePath: sourcePath,
				targetPath: targetPath
			});
		} catch (e) {
			error = String(e);
		} finally {
			verifying = false;
		}
	}

	async function cancelMirror() {
		try {
			await invoke('cancel_mirror');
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

	function resetMirror() {
		plan = null;
		progress = null;
		error = '';
		validationResult = null;
	}

	const actionConfig: Record<string, { icon: any; color: string; label: string }> = {
		'Copy': { icon: Copy, color: 'cyan', label: 'Copy' },
		'Update': { icon: RefreshCw, color: 'yellow', label: 'Update' },
		'Delete': { icon: Trash2, color: 'red', label: 'Delete' },
		'CreateDir': { icon: Folder, color: 'cyan', label: 'Create Dir' },
		'RemoveDir': { icon: Trash2, color: 'red', label: 'Remove Dir' },
		'Skip': { icon: Ban, color: 'gray', label: 'Skip' },
		'Verify': { icon: Shield, color: 'green', label: 'Verify' },
	};

	$: filteredItems = plan?.items.filter(item => {
		switch (activeTab) {
			case 'actions':
				return item.action !== 'Skip';
			case 'deletions':
				return item.action === 'Delete' || item.action === 'RemoveDir';
			case 'warnings':
				return false; // Warnings are shown separately
			default:
				return true;
		}
	}) || [];

	$: hasDestructiveActions = plan && (plan.files_to_delete > 0 || plan.dirs_to_remove > 0);
	$: progressPercent = progress ? (progress.items_processed / progress.total_items) * 100 : 0;
	$: isComplete = progress?.completed || progress?.cancelled;
</script>

<div class="mirror-view">
	<!-- Header Panel -->
	<div class="setup-panel glass-panel">
		<div class="panel-header">
			<div class="panel-title">
				<FolderSync size={20} class="neon-text-cyan" />
				<span>Mirror Directory</span>
			</div>
		</div>

		<div class="setup-row">
			<div class="path-group">
				<PathSelector
					label="Source (Master)"
					labelColor="cyan"
					bind:path={sourcePath}
					bind:connectionId={sourceConnectionId}
					on:change={handleSourceChange}
					disabled={mirroring || verifying}
				/>
			</div>

			<div class="mirror-arrow">
				<div class="arrow-line"></div>
				<FolderSync size={24} class="neon-text-green animate-pulse-glow" />
				<div class="arrow-line"></div>
			</div>

			<div class="path-group">
				<PathSelector
					label="Target (Mirror)"
					labelColor="magenta"
					bind:path={targetPath}
					bind:connectionId={targetConnectionId}
					on:change={handleTargetChange}
					disabled={mirroring || verifying}
				/>
			</div>
		</div>

		<!-- Options Section -->
		<div class="options-section">
			<div class="options-row">
				<label class="checkbox-label" title="Compare file contents using SHA-256 hash (slower but more accurate)">
					<input type="checkbox" bind:checked={verifyContent} disabled={mirroring || verifying} />
					<span>Compare contents</span>
				</label>
				<label class="checkbox-label" title="Verify copied files by comparing hashes after transfer">
					<input type="checkbox" bind:checked={verifyAfterCopy} disabled={mirroring || verifying} />
					<span>Verify after copy</span>
				</label>
				<label class="checkbox-label" title="Move deleted files to Recycle Bin instead of permanent delete">
					<input type="checkbox" bind:checked={useRecycleBin} disabled={mirroring || verifying} />
					<span>Use Recycle Bin</span>
				</label>
				<label class="checkbox-label" title="Preserve original file timestamps">
					<input type="checkbox" bind:checked={preserveTimestamps} disabled={mirroring || verifying} />
					<span>Preserve timestamps</span>
				</label>
				<label class="checkbox-label" title="Create backup of files before overwriting">
					<input type="checkbox" bind:checked={backupBeforeOverwrite} disabled={mirroring || verifying} />
					<span>Backup before overwrite</span>
				</label>
			</div>

			<button
				class="btn btn-ghost btn-sm"
				on:click={() => showAdvanced = !showAdvanced}
				disabled={mirroring || verifying}
			>
				<Settings size={14} />
				<span>{showAdvanced ? 'Hide' : 'Show'} Advanced Options</span>
			</button>

			{#if showAdvanced}
				<div class="advanced-options">
					<div class="filter-group">
						<label class="filter-label">
							<Filter size={14} />
							<span>Exclude Patterns (one per line, e.g., *.tmp, .git/**)</span>
						</label>
						<textarea
							bind:value={excludePatterns}
							placeholder="*.tmp&#10;*.log&#10;.git/**&#10;node_modules/**"
							disabled={mirroring || verifying}
							rows="3"
						></textarea>
					</div>
					<div class="filter-group">
						<label class="filter-label">
							<Filter size={14} />
							<span>Include Patterns (empty = all files)</span>
						</label>
						<textarea
							bind:value={includePatterns}
							placeholder="*.js&#10;*.ts&#10;src/**"
							disabled={mirroring || verifying}
							rows="3"
						></textarea>
					</div>
					<div class="retry-group">
						<label>
							<span>Max Retries:</span>
							<input
								type="number"
								bind:value={maxRetries}
								min="1"
								max="10"
								disabled={mirroring || verifying}
							/>
						</label>
					</div>
				</div>
			{/if}
		</div>

		<!-- Action Buttons -->
		<div class="setup-actions">
			{#if !plan}
				<button
					class="btn btn-primary"
					on:click={previewMirror}
					disabled={planning || !sourcePath || !targetPath}
				>
					{#if planning}
						<Loader2 size={18} class="animate-spin" />
						<span>Analyzing...</span>
					{:else}
						<RefreshCw size={18} />
						<span>Preview Mirror</span>
					{/if}
				</button>
			{:else if !isComplete}
				<div class="action-buttons">
					<button class="btn btn-ghost" on:click={resetMirror} disabled={mirroring}>
						<Undo2 size={16} />
						Reset
					</button>
					<button
						class="btn btn-verify"
						on:click={verifyMirrorIntegrity}
						disabled={mirroring || verifying}
					>
						<Shield size={18} />
						<span>Verify Integrity</span>
					</button>
					<button
						class="btn btn-mirror"
						class:btn-danger={hasDestructiveActions}
						on:click={executeMirror}
						disabled={mirroring || verifying || validating}
					>
						{#if validating}
							<Loader2 size={18} class="animate-spin" />
							<span>Validating...</span>
						{:else if mirroring}
							<Loader2 size={18} class="animate-spin" />
							<span>Mirroring...</span>
						{:else}
							<Play size={18} />
							<span>Execute Mirror</span>
							{#if hasDestructiveActions}
								<span class="delete-count">({plan.files_to_delete + plan.dirs_to_remove} deletions)</span>
							{/if}
						{/if}
					</button>
				</div>
			{:else}
				<button class="btn btn-primary" on:click={resetMirror}>
					<RefreshCw size={18} />
					<span>New Mirror</span>
				</button>
			{/if}
		</div>
	</div>

	{#if error}
		<div class="error-banner">
			<AlertTriangle size={18} />
			<span>{error}</span>
		</div>
	{/if}

	{#if validationResult && !validationResult.valid}
		<div class="validation-errors glass-panel">
			<div class="validation-header">
				<XCircle size={18} class="text-red-400" />
				<span>Validation Failed</span>
			</div>
			<div class="validation-list">
				{#each validationResult.errors as err}
					<div class="validation-item error">
						<XCircle size={14} />
						<span>{err}</span>
					</div>
				{/each}
				{#each validationResult.warnings as warn}
					<div class="validation-item warning">
						<AlertTriangle size={14} />
						<span>{warn}</span>
					</div>
				{/each}
			</div>
		</div>
	{/if}

	{#if mirroring || verifying || (progress && !progress.completed)}
		<!-- Progress Panel -->
		<div class="progress-panel glass-panel">
			<div class="progress-header">
				<span class="ghost-icon">👻</span>
				<span class="progress-title">
					{#if verifying}
						Verifying Mirror Integrity...
					{:else if progress?.completed}
						Mirror Complete!
					{:else if progress?.cancelled}
						Mirror Cancelled
					{:else}
						Mirroring Files...
					{/if}
				</span>
				{#if (mirroring || verifying) && !progress?.completed}
					<button class="btn btn-danger" on:click={cancelMirror}>
						<X size={16} />
						Cancel
					</button>
				{/if}
			</div>

			<div class="progress-bar">
				<div class="progress-bar-fill" style="width: {progressPercent}%"></div>
			</div>

			<div class="progress-stats">
				<span>{progress?.items_processed || 0} / {progress?.total_items || 0} items</span>
				<span>{formatSize(progress?.bytes_processed || 0)} / {formatSize(progress?.bytes_total || 0)}</span>
			</div>

			{#if progress?.current_file}
				<div class="current-file">
					<span class="text-gray-500">{progress.current_action}:</span>
					<span>{progress.current_file}</span>
				</div>
			{/if}

			<div class="progress-breakdown">
				<div class="stat-item copied">
					<CheckCircle size={16} />
					<span>{progress?.files_copied || 0} copied</span>
				</div>
				<div class="stat-item updated">
					<RefreshCw size={16} />
					<span>{progress?.files_updated || 0} updated</span>
				</div>
				<div class="stat-item deleted">
					<Trash2 size={16} />
					<span>{progress?.files_deleted || 0} deleted</span>
				</div>
				<div class="stat-item skipped">
					<Ban size={16} />
					<span>{progress?.files_skipped || 0} skipped</span>
				</div>
				{#if (progress?.verification_failures || 0) > 0}
					<div class="stat-item failed">
						<XCircle size={16} />
						<span>{progress?.verification_failures} verification failures</span>
					</div>
				{/if}
			</div>

			{#if progress?.errors && progress.errors.length > 0}
				<div class="error-list">
					<h4 class="text-red-400">Errors ({progress.errors.length}):</h4>
					{#each progress.errors.slice(0, 5) as err}
						<div class="error-item">
							<XCircle size={14} />
							<span>{err.relative_path}: {err.error}</span>
						</div>
					{/each}
					{#if progress.errors.length > 5}
						<div class="error-more">... and {progress.errors.length - 5} more errors</div>
					{/if}
				</div>
			{/if}

			{#if progress?.summary}
				<div class="progress-summary">{progress.summary}</div>
			{/if}
		</div>
	{/if}

	{#if plan && !mirroring && !verifying && !isComplete}
		<!-- Plan Summary -->
		<div class="plan-summary">
			<div class="summary-card copy">
				<Copy size={20} />
				<span class="summary-value">{plan.files_to_copy}</span>
				<span class="summary-label">Copy</span>
			</div>
			<div class="summary-card update">
				<RefreshCw size={20} />
				<span class="summary-value">{plan.files_to_update}</span>
				<span class="summary-label">Update</span>
			</div>
			<div class="summary-card delete" class:highlight={plan.files_to_delete > 0}>
				<Trash2 size={20} />
				<span class="summary-value">{plan.files_to_delete}</span>
				<span class="summary-label">Delete</span>
			</div>
			<div class="summary-card dirs">
				<Folder size={20} />
				<span class="summary-value">+{plan.dirs_to_create} / -{plan.dirs_to_remove}</span>
				<span class="summary-label">Directories</span>
			</div>
			<div class="summary-card identical">
				<Check size={20} />
				<span class="summary-value">{plan.files_identical}</span>
				<span class="summary-label">Identical</span>
			</div>
			<div class="summary-card size">
				<HardDrive size={20} />
				<span class="summary-value">{formatSize(plan.bytes_to_transfer)}</span>
				<span class="summary-label">Transfer</span>
			</div>
		</div>

		<!-- Warnings -->
		{#if plan.warnings.length > 0}
			<div class="warnings-panel glass-panel">
				<div class="warnings-header">
					<AlertCircle size={18} class="text-yellow-400" />
					<span>Warnings ({plan.warnings.length})</span>
				</div>
				<div class="warnings-list">
					{#each plan.warnings.slice(0, 10) as warning}
						<div class="warning-item">
							<FileWarning size={14} />
							<span>{warning}</span>
						</div>
					{/each}
					{#if plan.warnings.length > 10}
						<div class="warning-more">... and {plan.warnings.length - 10} more warnings</div>
					{/if}
				</div>
			</div>
		{/if}

		<!-- Deletion Warning -->
		{#if hasDestructiveActions}
			<div class="deletion-warning glass-panel">
				<div class="warning-icon">
					<AlertTriangle size={24} />
				</div>
				<div class="warning-content">
					<h4>Destructive Operations Pending</h4>
					<p>
						This mirror operation will <strong>DELETE {plan.files_to_delete} files</strong> and
						<strong>remove {plan.dirs_to_remove} directories</strong> from the target
						that don't exist in the source.
					</p>
					<p class="recycle-note">
						{#if useRecycleBin}
							<CheckCircle size={14} class="text-green-400" />
							Files will be moved to the Recycle Bin and can be restored.
						{:else}
							<XCircle size={14} class="text-red-400" />
							Files will be PERMANENTLY deleted. Consider enabling "Use Recycle Bin".
						{/if}
					</p>
				</div>
			</div>
		{/if}

		<!-- Tab Navigation -->
		<div class="tab-nav">
			<button
				class="tab-btn"
				class:active={activeTab === 'actions'}
				on:click={() => activeTab = 'actions'}
			>
				Actions ({plan.items.filter(i => i.action !== 'Skip').length})
			</button>
			<button
				class="tab-btn"
				class:active={activeTab === 'deletions'}
				on:click={() => activeTab = 'deletions'}
			>
				Deletions ({plan.files_to_delete + plan.dirs_to_remove})
			</button>
			<button
				class="tab-btn"
				class:active={activeTab === 'all'}
				on:click={() => activeTab = 'all'}
			>
				All Items ({plan.items.length})
			</button>
		</div>

		<!-- Items List -->
		<div class="mirror-items glass-panel">
			<div class="items-header">
				<span>Mirror Preview ({filteredItems.length} items)</span>
			</div>

			<div class="items-list">
				{#each filteredItems as item}
					{@const config = actionConfig[item.action]}
					<div class="item-row" class:skip={item.action === 'Skip'} class:delete={item.action === 'Delete' || item.action === 'RemoveDir'}>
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
						<span class="item-path" title={item.relative_path}>{item.relative_path}</span>
						<span class="item-size">{formatSize(item.size)}</span>
						<span class="item-message">{item.status_message}</span>
					</div>
				{/each}
			</div>
		</div>
	{:else if !planning && !plan && !mirroring && !verifying}
		<div class="empty-state">
			<FolderSync size={64} class="text-gray-600" />
			<h3>Mirror Directory</h3>
			<p>Make the target an exact copy of the source</p>
			<div class="feature-list">
				<div class="feature">
					<Shield size={18} class="text-neon-cyan" />
					<span>Verify file integrity after transfer</span>
				</div>
				<div class="feature">
					<Trash2 size={18} class="text-neon-orange" />
					<span>Safe deletion with Recycle Bin support</span>
				</div>
				<div class="feature">
					<Filter size={18} class="text-neon-magenta" />
					<span>Exclude/include patterns for filtering</span>
				</div>
				<div class="feature">
					<Clock size={18} class="text-neon-green" />
					<span>Preserve timestamps and retry on failure</span>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.mirror-view {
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

	.header-badges {
		display: flex;
		gap: 0.5rem;
	}

	.badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.75rem;
		border-radius: 4px;
		font-size: 0.75rem;
	}

	.badge-info {
		background: rgba(0, 255, 255, 0.15);
		border: 1px solid var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.setup-row {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
	}

	.path-group {
		flex: 1;
	}

	.mirror-arrow {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding-top: 1.5rem;
		gap: 0.25rem;
	}

	.arrow-line {
		width: 2px;
		height: 12px;
		background: linear-gradient(to bottom, transparent, var(--neon-green));
	}

	.options-section {
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.options-row {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		margin-bottom: 0.75rem;
	}

	.checkbox-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: #888;
		cursor: pointer;
	}

	.checkbox-label:hover {
		color: var(--neon-cyan);
	}

	.checkbox-label input {
		width: 16px;
		height: 16px;
		accent-color: var(--neon-cyan);
	}

	.advanced-options {
		margin-top: 1rem;
		padding: 1rem;
		background: var(--dark-700);
		border-radius: 6px;
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.filter-group {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.filter-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
		color: #888;
	}

	.filter-group textarea {
		background: var(--dark-800);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		padding: 0.5rem;
		font-family: monospace;
		font-size: 0.8125rem;
		color: #ccc;
		resize: vertical;
	}

	.filter-group textarea:focus {
		outline: none;
		border-color: var(--neon-cyan);
	}

	.retry-group label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: #888;
	}

	.retry-group input {
		width: 60px;
		background: var(--dark-800);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		padding: 0.375rem;
		color: #ccc;
	}

	.setup-actions {
		display: flex;
		justify-content: flex-end;
		align-items: center;
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.action-buttons {
		display: flex;
		gap: 0.5rem;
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

	.progress-breakdown {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.stat-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.8125rem;
	}

	.stat-item.copied { color: var(--neon-cyan); }
	.stat-item.updated { color: var(--neon-yellow); }
	.stat-item.deleted { color: var(--neon-orange); }
	.stat-item.skipped { color: #666; }
	.stat-item.failed { color: #ff4444; }

	.error-list {
		margin-top: 1rem;
		padding: 0.75rem;
		background: rgba(255, 0, 0, 0.1);
		border-radius: 6px;
	}

	.error-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
		color: #ff6666;
		margin-top: 0.25rem;
	}

	.error-more {
		font-size: 0.75rem;
		color: #888;
		margin-top: 0.5rem;
	}

	.progress-summary {
		margin-top: 1rem;
		padding: 0.75rem;
		background: var(--dark-700);
		border-radius: 6px;
		font-size: 0.875rem;
		color: var(--neon-green);
		text-align: center;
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
	.summary-card.delete.highlight {
		background: rgba(255, 102, 0, 0.2);
		border: 1px solid var(--neon-orange);
	}
	.summary-card.dirs { color: var(--neon-magenta); }
	.summary-card.identical { color: #666; }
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

	.warnings-panel {
		padding: 1rem;
		background: rgba(255, 200, 0, 0.1);
		border: 1px solid rgba(255, 200, 0, 0.3);
	}

	.warnings-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.75rem;
		font-weight: 600;
		color: var(--neon-yellow);
	}

	.warnings-list {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.warning-item {
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: #ccc;
	}

	.warning-more {
		font-size: 0.75rem;
		color: #888;
		margin-top: 0.5rem;
	}

	.deletion-warning {
		display: flex;
		gap: 1rem;
		padding: 1rem;
		background: rgba(255, 102, 0, 0.15);
		border: 1px solid var(--neon-orange);
	}

	.warning-icon {
		color: var(--neon-orange);
	}

	.warning-content h4 {
		margin: 0 0 0.5rem;
		color: var(--neon-orange);
		font-size: 0.9375rem;
	}

	.warning-content p {
		margin: 0 0 0.5rem;
		font-size: 0.8125rem;
		color: #ccc;
	}

	.recycle-note {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.tab-nav {
		display: flex;
		gap: 0.5rem;
	}

	.tab-btn {
		padding: 0.5rem 1rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px 6px 0 0;
		color: #888;
		font-size: 0.8125rem;
		font-family: inherit;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.tab-btn:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.tab-btn.active {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
		background: var(--dark-800);
		border-bottom-color: var(--dark-800);
	}

	.mirror-items {
		flex: 1;
		overflow: hidden;
		display: flex;
		flex-direction: column;
		border-radius: 0 6px 6px 6px;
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
		grid-template-columns: 100px 1fr 1fr 80px 1fr;
		gap: 1rem;
		padding: 0.5rem 1rem;
		font-size: 0.8125rem;
		border-bottom: 1px solid var(--dark-700);
	}

	.item-row.skip {
		opacity: 0.4;
	}

	.item-row.delete {
		background: rgba(255, 102, 0, 0.05);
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
	.action-green { color: var(--neon-green); }

	.item-name {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.item-path {
		color: #666;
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

	.feature-list {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		margin-top: 1rem;
	}

	.feature {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 0.875rem;
		color: #888;
	}

	.btn-mirror {
		background: linear-gradient(135deg, var(--neon-cyan), var(--neon-green));
		border: none;
		color: var(--dark-900);
		font-weight: 600;
	}

	.btn-mirror:hover {
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.4);
	}

	.btn-mirror.btn-danger {
		background: linear-gradient(135deg, var(--neon-orange), #ff4444);
	}

	.btn-mirror.btn-danger:hover {
		box-shadow: 0 0 20px rgba(255, 102, 0, 0.4);
	}

	.delete-count {
		font-size: 0.75rem;
		opacity: 0.8;
	}

	.btn-verify {
		background: rgba(0, 255, 136, 0.2);
		border: 1px solid var(--neon-green);
		color: var(--neon-green);
	}

	.btn-verify:hover {
		background: rgba(0, 255, 136, 0.3);
	}

	.btn-danger {
		background: rgba(255, 102, 0, 0.2);
		border: 1px solid var(--neon-orange);
		color: var(--neon-orange);
	}

	.btn-danger:hover {
		background: rgba(255, 102, 0, 0.3);
	}

	.btn-sm {
		padding: 0.375rem 0.75rem;
		font-size: 0.75rem;
	}

	/* Validation Styles */
	.validation-errors {
		padding: 1rem;
		background: rgba(255, 68, 68, 0.1);
		border: 1px solid rgba(255, 68, 68, 0.5);
	}

	.validation-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.75rem;
		font-weight: 600;
		color: #ff4444;
	}

	.validation-list {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
	}

	.validation-item {
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		font-size: 0.8125rem;
	}

	.validation-item.error {
		color: #ff6666;
	}

	.validation-item.warning {
		color: var(--neon-yellow);
	}
</style>
