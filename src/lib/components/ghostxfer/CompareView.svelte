<script lang="ts">
	import { onMount } from 'svelte';
	import {
		GitCompare, Folder, File, ChevronRight, RefreshCw,
		Check, X, AlertTriangle, Clock, ArrowRight, ArrowLeft,
		Equal, FolderOpen, Loader2, Wifi, Settings, Filter,
		Hash, FileText, Binary, Eye, EyeOff, Code2
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import PathSelector from './PathSelector.svelte';
	import FileDiffViewer from './FileDiffViewer.svelte';
	import { compareStore, connectionsStore } from './stores';

	interface CompareEntry {
		relative_path: string;
		name: string;
		is_dir: boolean;
		status: string;
		left: any;
		right: any;
		size_diff: number;
	}

	interface CompareStats {
		total_entries: number;
		identical: number;
		left_only: number;
		right_only: number;
		different: number;
		newer: number;
		older: number;
		total_left_size: number;
		total_right_size: number;
	}

	interface CompareResult {
		left_path: string;
		right_path: string;
		entries: CompareEntry[];
		stats: CompareStats;
	}

	// Compare method types
	type CompareMethod = 'SizeAndDate' | 'ContentHash' | 'BinaryExact';

	let leftPath = '';
	let rightPath = '';
	let leftConnectionId: string | null = null;
	let rightConnectionId: string | null = null;
	let leftType: 'local' | 'sftp' | 'ftp' | 'scp' = 'local';
	let rightType: 'local' | 'sftp' | 'ftp' | 'scp' = 'local';
	let compareContent = false;
	let comparing = false;
	let result: CompareResult | null = null;
	let error = '';
	let filterStatus = 'all';

	// Diff viewer state
	let showDiffViewer = false;
	let diffLeftPath = '';
	let diffRightPath = '';

	// Advanced options
	let showAdvancedOptions = false;
	let compareMethod: CompareMethod = 'SizeAndDate';
	let timestampToleranceSecs = 2;
	let caseInsensitive = true;
	let ignoreHidden = false;
	let excludePatterns = '';
	let includePatterns = '';
	let maxHashSizeBytes = 104857600; // 100MB default

	const statusConfig: Record<string, { icon: any; color: string; label: string }> = {
		'Identical': { icon: Equal, color: 'green', label: 'Identical' },
		'LeftOnly': { icon: ArrowRight, color: 'cyan', label: 'Source Only' },
		'RightOnly': { icon: ArrowLeft, color: 'magenta', label: 'Target Only' },
		'Different': { icon: AlertTriangle, color: 'orange', label: 'Different' },
		'Newer': { icon: Clock, color: 'yellow', label: 'Source Newer' },
		'Older': { icon: Clock, color: 'pink', label: 'Target Newer' },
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

	async function runCompare() {
		if (!leftPath || !rightPath) {
			error = 'Please select both source and target folders';
			return;
		}

		comparing = true;
		error = '';
		result = null;

		try {
			// Call the appropriate compare function based on connection types
			result = await invoke('compare_folders', {
				leftPath,
				rightPath,
				compareContent,
				leftConnectionId,
				rightConnectionId
			});
		} catch (e) {
			error = String(e);
		} finally {
			comparing = false;
		}
	}

	function formatSize(bytes: number): string {
		if (bytes === 0) return '0 B';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(Math.abs(bytes)) / Math.log(1024));
		const sign = bytes < 0 ? '-' : '';
		return `${sign}${(Math.abs(bytes) / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	function canViewDiff(entry: CompareEntry): boolean {
		// Can view diff if: not a directory, has content on both sides, and is different
		return !entry.is_dir &&
			entry.left && entry.right &&
			(entry.status === 'Different' || entry.status === 'Newer' || entry.status === 'Older');
	}

	function viewFileDiff(entry: CompareEntry) {
		if (!result) return;
		// Construct full paths
		diffLeftPath = `${result.left_path}/${entry.relative_path}`.replace(/\\/g, '/');
		diffRightPath = `${result.right_path}/${entry.relative_path}`.replace(/\\/g, '/');
		showDiffViewer = true;
	}

	$: filteredEntries = result?.entries.filter(e => {
		if (filterStatus === 'all') return true;
		return e.status === filterStatus;
	}) || [];

	$: isRemoteCompare = leftType !== 'local' || rightType !== 'local';
</script>

<div class="compare-view">
	<!-- Setup Panel -->
	<div class="setup-panel glass-panel">
		<div class="panel-header">
			<div class="panel-title">
				<GitCompare size={20} class="neon-text-cyan" />
				<span>Folder Compare</span>
			</div>
			{#if isRemoteCompare}
				<div class="remote-badge">
					<Wifi size={14} />
					<span>Remote</span>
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
					disabled={comparing}
				/>
			</div>

			<div class="compare-icon">
				<GitCompare size={24} class="neon-text-cyan animate-pulse-glow" />
			</div>

			<div class="path-group">
				<PathSelector
					label="Target"
					labelColor="magenta"
					bind:path={rightPath}
					bind:connectionId={rightConnectionId}
					on:change={handleRightChange}
					disabled={comparing}
				/>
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
					<!-- Compare Method -->
					<div class="option-group">
						<span class="option-label">Compare Method</span>
						<div class="method-selector">
							<button
								class="method-btn"
								class:active={compareMethod === 'SizeAndDate'}
								on:click={() => compareMethod = 'SizeAndDate'}
								disabled={comparing}
							>
								<Clock size={14} />
								<span>Size + Date</span>
							</button>
							<button
								class="method-btn"
								class:active={compareMethod === 'ContentHash'}
								on:click={() => compareMethod = 'ContentHash'}
								disabled={comparing}
							>
								<Hash size={14} />
								<span>Content Hash</span>
							</button>
							<button
								class="method-btn"
								class:active={compareMethod === 'BinaryExact'}
								on:click={() => compareMethod = 'BinaryExact'}
								disabled={comparing}
							>
								<Binary size={14} />
								<span>Binary Exact</span>
							</button>
						</div>
						<span class="option-hint">
							{#if compareMethod === 'SizeAndDate'}
								Fast comparison using file size and modification time
							{:else if compareMethod === 'ContentHash'}
								SHA-256 hash comparison for accurate content verification
							{:else}
								Byte-by-byte comparison for exact binary matching
							{/if}
						</span>
					</div>

					<!-- Timestamp Tolerance -->
					<div class="option-group">
						<label class="option-label" for="timestamp-tolerance">
							Timestamp Tolerance (seconds)
						</label>
						<input
							id="timestamp-tolerance"
							type="number"
							bind:value={timestampToleranceSecs}
							min="0"
							max="3600"
							class="option-input"
							disabled={comparing}
						/>
						<span class="option-hint">Ignore timestamp differences within this range</span>
					</div>

					<!-- Max Hash Size -->
					{#if compareMethod === 'ContentHash' || compareMethod === 'BinaryExact'}
						<div class="option-group">
							<label class="option-label" for="max-hash-size">
								Max File Size for Content Compare (MB)
							</label>
							<input
								id="max-hash-size"
								type="number"
								value={Math.floor(maxHashSizeBytes / 1048576)}
								on:change={(e) => maxHashSizeBytes = parseInt(e.currentTarget.value) * 1048576}
								min="1"
								max="10240"
								class="option-input"
								disabled={comparing}
							/>
							<span class="option-hint">Files larger than this will use size+date comparison</span>
						</div>
					{/if}

					<!-- Filter Patterns -->
					<div class="option-group wide">
						<label class="option-label" for="exclude-patterns">
							<Filter size={14} />
							Exclude Patterns
						</label>
						<input
							id="exclude-patterns"
							type="text"
							bind:value={excludePatterns}
							placeholder="*.tmp, *.log, node_modules, .git"
							class="option-input"
							disabled={comparing}
						/>
						<span class="option-hint">Comma-separated glob patterns to exclude</span>
					</div>

					<div class="option-group wide">
						<label class="option-label" for="include-patterns">
							<Filter size={14} />
							Include Patterns
						</label>
						<input
							id="include-patterns"
							type="text"
							bind:value={includePatterns}
							placeholder="*.js, *.ts, src/**"
							class="option-input"
							disabled={comparing}
						/>
						<span class="option-hint">Comma-separated glob patterns to include (empty = all)</span>
					</div>

					<!-- Boolean Options -->
					<div class="option-group checkbox-row">
						<label class="checkbox-option">
							<input
								type="checkbox"
								bind:checked={caseInsensitive}
								disabled={comparing}
							/>
							<span>Case-insensitive file names</span>
						</label>
						<label class="checkbox-option">
							<input
								type="checkbox"
								bind:checked={ignoreHidden}
								disabled={comparing}
							/>
							<Eye size={14} />
							<span>Ignore hidden files</span>
						</label>
					</div>
				</div>
			</div>
		{/if}

		<div class="setup-actions">
			<div class="action-hints">
				{#if compareMethod !== 'SizeAndDate'}
					<span class="hint-badge content">
						<Hash size={12} />
						Content comparison enabled
					</span>
				{/if}
				{#if excludePatterns || includePatterns}
					<span class="hint-badge filter">
						<Filter size={12} />
						Filters active
					</span>
				{/if}
			</div>

			<button
				class="btn btn-primary"
				on:click={runCompare}
				disabled={comparing || !leftPath || !rightPath}
			>
				{#if comparing}
					<Loader2 size={18} class="animate-spin" />
					<span>Comparing...</span>
				{:else}
					<GitCompare size={18} />
					<span>Compare</span>
				{/if}
			</button>
		</div>
	</div>

	{#if error}
		<div class="error-banner">
			<AlertTriangle size={18} />
			<span>{error}</span>
		</div>
	{/if}

	{#if result}
		<!-- Stats Panel -->
		<div class="stats-panel">
			<div class="stat-card">
				<span class="stat-value neon-text-green">{result.stats.identical}</span>
				<span class="stat-label">Identical</span>
			</div>
			<div class="stat-card">
				<span class="stat-value neon-text-cyan">{result.stats.left_only}</span>
				<span class="stat-label">Source Only</span>
			</div>
			<div class="stat-card">
				<span class="stat-value neon-text-magenta">{result.stats.right_only}</span>
				<span class="stat-label">Target Only</span>
			</div>
			<div class="stat-card">
				<span class="stat-value neon-text-orange">{result.stats.different}</span>
				<span class="stat-label">Different</span>
			</div>
			<div class="stat-card">
				<span class="stat-value neon-text-yellow">{result.stats.newer}</span>
				<span class="stat-label">Source Newer</span>
			</div>
			<div class="stat-card">
				<span class="stat-value" style="color: var(--neon-pink)">{result.stats.older}</span>
				<span class="stat-label">Target Newer</span>
			</div>
		</div>

		<!-- Filter Bar -->
		<div class="filter-bar">
			<button
				class="filter-btn"
				class:active={filterStatus === 'all'}
				on:click={() => filterStatus = 'all'}
			>
				All ({result.stats.total_entries})
			</button>
			{#each Object.entries(statusConfig) as [status, config]}
				<button
					class="filter-btn {config.color}"
					class:active={filterStatus === status}
					on:click={() => filterStatus = status}
				>
					<svelte:component this={config.icon} size={14} />
					{config.label}
				</button>
			{/each}
		</div>

		<!-- Results Table -->
		<div class="results-panel glass-panel">
			<div class="results-table">
				<div class="table-header">
					<span class="col-status">Status</span>
					<span class="col-name">Name</span>
					<span class="col-left">Source</span>
					<span class="col-right">Target</span>
					<span class="col-diff">Difference</span>
					<span class="col-actions">Actions</span>
				</div>

				<div class="table-body">
					{#each filteredEntries as entry}
						{@const config = statusConfig[entry.status]}
						<div class="table-row bg-status-{config?.color || 'identical'}">
							<span class="col-status status-{config?.color || 'green'}">
								{#if config}
									<svelte:component this={config.icon} size={14} />
								{/if}
								<span class="status-text">{config?.label || entry.status}</span>
							</span>
							<span class="col-name">
								{#if entry.is_dir}
									<Folder size={14} class="text-neon-cyan" />
								{:else}
									<File size={14} />
								{/if}
								{entry.name}
							</span>
							<span class="col-left">
								{#if entry.left}
									{formatSize(entry.left.size)}
								{:else}
									<span class="text-gray-600">—</span>
								{/if}
							</span>
							<span class="col-right">
								{#if entry.right}
									{formatSize(entry.right.size)}
								{:else}
									<span class="text-gray-600">—</span>
								{/if}
							</span>
							<span class="col-diff" class:positive={entry.size_diff > 0} class:negative={entry.size_diff < 0}>
								{#if entry.size_diff !== 0}
									{entry.size_diff > 0 ? '+' : ''}{formatSize(entry.size_diff)}
								{:else}
									—
								{/if}
							</span>
							<span class="col-actions">
								{#if canViewDiff(entry)}
									<button
										class="action-btn diff"
										on:click={() => viewFileDiff(entry)}
										title="View File Diff"
									>
										<Code2 size={12} />
									</button>
								{/if}
							</span>
						</div>
					{/each}
				</div>
			</div>
		</div>
	{:else if !comparing}
		<!-- Empty State -->
		<div class="empty-state">
			<GitCompare size={64} class="text-gray-600" />
			<h3>Select folders to compare</h3>
			<p>Choose source and target folders (local or remote), then click Compare</p>
			<div class="empty-tips">
				<div class="tip">
					<span class="tip-icon">💡</span>
					<span>Select Local, SFTP, SCP, or FTP for each side</span>
				</div>
				<div class="tip">
					<span class="tip-icon">🔗</span>
					<span>Compare local-to-remote or remote-to-remote</span>
				</div>
			</div>
		</div>
	{/if}
</div>

<!-- File Diff Viewer Modal -->
<FileDiffViewer
	bind:show={showDiffViewer}
	leftPath={diffLeftPath}
	rightPath={diffRightPath}
	leftLabel="Source"
	rightLabel="Target"
	on:close={() => showDiffViewer = false}
/>

<style>
	.compare-view {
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

	.compare-icon {
		padding-top: 1.75rem;
	}

	.setup-actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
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

	.stats-panel {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		gap: 0.75rem;
	}

	.stat-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 0.75rem;
		background: var(--dark-700);
		border-radius: 8px;
	}

	.stat-value {
		font-size: 1.5rem;
		font-weight: 700;
	}

	.stat-label {
		font-size: 0.75rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.filter-bar {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.filter-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		font-size: 0.75rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.filter-btn:hover,
	.filter-btn.active {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.filter-btn.green.active { border-color: var(--neon-green); color: var(--neon-green); }
	.filter-btn.cyan.active { border-color: var(--neon-cyan); color: var(--neon-cyan); }
	.filter-btn.magenta.active { border-color: var(--neon-magenta); color: var(--neon-magenta); }
	.filter-btn.orange.active { border-color: var(--neon-orange); color: var(--neon-orange); }
	.filter-btn.yellow.active { border-color: var(--neon-yellow); color: var(--neon-yellow); }
	.filter-btn.pink.active { border-color: var(--neon-pink); color: var(--neon-pink); }

	.results-panel {
		flex: 1;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.results-table {
		display: flex;
		flex-direction: column;
		height: 100%;
	}

	.table-header {
		display: grid;
		grid-template-columns: 140px 1fr 100px 100px 100px 60px;
		gap: 1rem;
		padding: 0.75rem 1rem;
		background: var(--dark-700);
		border-bottom: 1px solid var(--dark-500);
		font-size: 0.75rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: #888;
	}

	.table-body {
		flex: 1;
		overflow-y: auto;
	}

	.table-row {
		display: grid;
		grid-template-columns: 140px 1fr 100px 100px 100px 60px;
		gap: 1rem;
		padding: 0.5rem 1rem;
		font-size: 0.8125rem;
		border-bottom: 1px solid var(--dark-700);
		transition: background 0.15s ease;
	}

	.table-row:hover {
		background: rgba(255, 255, 255, 0.02);
	}

	.col-status {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	.status-text {
		font-size: 0.75rem;
	}

	.col-name {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.col-left, .col-right {
		text-align: right;
		color: #888;
	}

	.col-diff {
		text-align: right;
		color: #666;
	}

	.col-diff.positive { color: var(--neon-green); }
	.col-diff.negative { color: var(--neon-orange); }

	.col-actions {
		display: flex;
		justify-content: center;
		gap: 0.25rem;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: var(--dark-600);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
		background: rgba(0, 255, 255, 0.1);
	}

	.action-btn.diff:hover {
		color: var(--neon-yellow);
		border-color: var(--neon-yellow);
		background: rgba(255, 200, 0, 0.1);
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

	.neon-text-orange { color: var(--neon-orange); text-shadow: 0 0 5px var(--neon-orange); }
	.neon-text-yellow { color: var(--neon-yellow); text-shadow: 0 0 5px var(--neon-yellow); }
	.bg-status-orange { background: rgba(255, 102, 0, 0.08); }
	.bg-status-yellow { background: rgba(255, 255, 0, 0.05); }
	.bg-status-pink { background: rgba(255, 0, 128, 0.08); }
	.status-orange { color: var(--neon-orange); }
	.status-yellow { color: var(--neon-yellow); }
	.status-pink { color: var(--neon-pink); }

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
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.options-toggle:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.options-toggle.expanded {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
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
		margin-bottom: 1rem;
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

	.option-group.checkbox-row {
		grid-column: span 2;
		flex-direction: row;
		gap: 2rem;
		align-items: center;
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
		transition: border-color 0.2s ease;
	}

	.option-input:focus {
		outline: none;
		border-color: var(--neon-cyan);
	}

	.option-input:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.option-hint {
		font-size: 0.7rem;
		color: #666;
	}

	.method-selector {
		display: flex;
		gap: 0.5rem;
	}

	.method-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.75rem;
		background: var(--dark-800);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		font-size: 0.75rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.method-btn:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.method-btn.active {
		background: rgba(0, 255, 255, 0.1);
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.method-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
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
		accent-color: var(--neon-cyan);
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

	.hint-badge.content {
		background: rgba(0, 255, 255, 0.1);
		color: var(--neon-cyan);
	}

	.hint-badge.filter {
		background: rgba(255, 255, 0, 0.1);
		color: var(--neon-yellow);
	}
</style>
