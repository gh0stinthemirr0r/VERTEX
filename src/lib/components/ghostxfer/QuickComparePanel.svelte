<script lang="ts">
	import { onMount, createEventDispatcher } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import {
		X, Check, AlertCircle, Plus, Minus, RefreshCw,
		Filter, Download, Upload, Loader2, ChevronDown
	} from 'lucide-svelte';
	import { browserStore } from './stores';

	export let localPath = '';
	export let remotePath = '/';
	export let remoteConnected = false;

	const dispatch = createEventDispatcher();

	interface CompareItem {
		path: string;
		status: 'identical' | 'different' | 'left_only' | 'right_only' | 'error';
		localSize?: number;
		remoteSize?: number;
		localModified?: string;
		remoteModified?: string;
	}

	let loading = false;
	let error = '';
	let items: CompareItem[] = [];
	let filter: 'all' | 'different' | 'left_only' | 'right_only' = 'all';
	let selectedItems: string[] = [];

	$: filteredItems = items.filter(item => {
		if (filter === 'all') return true;
		if (filter === 'different') return item.status === 'different';
		if (filter === 'left_only') return item.status === 'left_only';
		if (filter === 'right_only') return item.status === 'right_only';
		return true;
	});

	$: stats = {
		total: items.length,
		identical: items.filter(i => i.status === 'identical').length,
		different: items.filter(i => i.status === 'different').length,
		leftOnly: items.filter(i => i.status === 'left_only').length,
		rightOnly: items.filter(i => i.status === 'right_only').length,
	};

	onMount(() => {
		if (remoteConnected && localPath && remotePath) {
			runCompare();
		}
	});

	async function runCompare() {
		if (!remoteConnected || !localPath || !remotePath) {
			error = 'Both local and remote paths required';
			return;
		}

		loading = true;
		error = '';
		items = [];

		try {
			// Get local files
			const localListing = await invoke<{ entries: any[] }>('list_directory', { path: localPath });
			const localFiles = new Map(localListing.entries.map(e => [e.name, e]));

			// Get remote files
			const remoteFiles = await invoke<any[]>('list_remote_directory', { path: remotePath });
			const remoteMap = new Map(remoteFiles.map(e => [e.name, e]));

			// Compare
			const result: CompareItem[] = [];

			// Check all local files
			for (const [name, local] of localFiles) {
				const remote = remoteMap.get(name);
				if (!remote) {
					result.push({
						path: name,
						status: 'left_only',
						localSize: local.size,
						localModified: local.modified
					});
				} else if (local.is_dir !== remote.is_dir) {
					result.push({
						path: name,
						status: 'different',
						localSize: local.size,
						remoteSize: remote.size,
						localModified: local.modified,
						remoteModified: remote.modified
					});
				} else if (!local.is_dir && local.size !== remote.size) {
					result.push({
						path: name,
						status: 'different',
						localSize: local.size,
						remoteSize: remote.size,
						localModified: local.modified,
						remoteModified: remote.modified
					});
				} else {
					result.push({
						path: name,
						status: 'identical',
						localSize: local.size,
						remoteSize: remote.size
					});
				}
			}

			// Check remote-only files
			for (const [name, remote] of remoteMap) {
				if (!localFiles.has(name)) {
					result.push({
						path: name,
						status: 'right_only',
						remoteSize: remote.size,
						remoteModified: remote.modified
					});
				}
			}

			// Sort: different first, then by name
			result.sort((a, b) => {
				const order = { different: 0, left_only: 1, right_only: 2, identical: 3, error: 4 };
				const orderDiff = order[a.status] - order[b.status];
				if (orderDiff !== 0) return orderDiff;
				return a.path.localeCompare(b.path);
			});

			items = result;
			browserStore.setCompareResult(result);

		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	function handleClose() {
		dispatch('close');
	}

	function toggleItem(path: string) {
		if (selectedItems.includes(path)) {
			selectedItems = selectedItems.filter(p => p !== path);
		} else {
			selectedItems = [...selectedItems, path];
		}
	}

	function syncSelected() {
		dispatch('sync', { items: selectedItems });
	}

	function syncAll(direction: 'to_remote' | 'to_local') {
		const toSync = filteredItems.filter(i => i.status !== 'identical');
		dispatch('sync', { items: toSync.map(i => i.path), direction });
	}

	function formatSize(bytes?: number): string {
		if (bytes === undefined || bytes === 0) return '-';
		const units = ['B', 'KB', 'MB', 'GB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	function getStatusIcon(status: string) {
		switch (status) {
			case 'identical': return Check;
			case 'different': return AlertCircle;
			case 'left_only': return Plus;
			case 'right_only': return Minus;
			default: return AlertCircle;
		}
	}

	function getStatusClass(status: string): string {
		switch (status) {
			case 'identical': return 'identical';
			case 'different': return 'different';
			case 'left_only': return 'left-only';
			case 'right_only': return 'right-only';
			default: return '';
		}
	}
</script>

<div class="compare-panel">
	<div class="panel-header">
		<div class="header-left">
			<span class="panel-title">Quick Compare</span>
			<div class="stats">
				{#if !loading}
					<span class="stat identical" title="Identical">{stats.identical}</span>
					<span class="stat different" title="Different">{stats.different}</span>
					<span class="stat left-only" title="Local only">{stats.leftOnly}</span>
					<span class="stat right-only" title="Remote only">{stats.rightOnly}</span>
				{/if}
			</div>
		</div>

		<div class="header-center">
			<div class="filter-group">
				<Filter size={14} />
				<select bind:value={filter}>
					<option value="all">All ({stats.total})</option>
					<option value="different">Different ({stats.different})</option>
					<option value="left_only">Local Only ({stats.leftOnly})</option>
					<option value="right_only">Remote Only ({stats.rightOnly})</option>
				</select>
			</div>
		</div>

		<div class="header-right">
			<button class="action-btn" on:click={runCompare} title="Refresh comparison">
				<RefreshCw size={14} class={loading ? 'spin' : ''} />
			</button>
			<button class="action-btn" on:click={handleClose} title="Close">
				<X size={14} />
			</button>
		</div>
	</div>

	<div class="panel-body">
		{#if loading}
			<div class="loading-state">
				<Loader2 size={20} class="spin" />
				<span>Comparing directories...</span>
			</div>
		{:else if error}
			<div class="error-state">
				<AlertCircle size={16} />
				<span>{error}</span>
			</div>
		{:else if filteredItems.length === 0}
			<div class="empty-state">
				<Check size={24} />
				<span>
					{#if filter === 'all'}
						No files to compare
					{:else}
						No files match filter
					{/if}
				</span>
			</div>
		{:else}
			<div class="compare-list">
				{#each filteredItems as item (item.path)}
					<button
						class="compare-item {getStatusClass(item.status)}"
						class:selected={selectedItems.includes(item.path)}
						on:click={() => toggleItem(item.path)}
					>
						<span class="item-icon">
							<svelte:component this={getStatusIcon(item.status)} size={14} />
						</span>
						<span class="item-path">{item.path}</span>
						<span class="item-local-size">{formatSize(item.localSize)}</span>
						<span class="item-remote-size">{formatSize(item.remoteSize)}</span>
						<span class="item-actions">
							{#if item.status === 'left_only'}
								<button class="mini-btn upload" title="Upload to remote">
									<Upload size={12} />
								</button>
							{:else if item.status === 'right_only'}
								<button class="mini-btn download" title="Download to local">
									<Download size={12} />
								</button>
							{:else if item.status === 'different'}
								<button class="mini-btn upload" title="Upload">
									<Upload size={12} />
								</button>
								<button class="mini-btn download" title="Download">
									<Download size={12} />
								</button>
							{/if}
						</span>
					</button>
				{/each}
			</div>
		{/if}
	</div>

	{#if selectedItems.length > 0}
		<div class="panel-footer">
			<span class="selection-info">{selectedItems.length} selected</span>
			<button class="sync-btn" on:click={syncSelected}>
				Sync Selected
			</button>
		</div>
	{/if}
</div>

<style>
	.compare-panel {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(26, 26, 37, 0.98);
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0.75rem;
		background: rgba(18, 18, 26, 0.9);
		border-bottom: 1px solid var(--dark-600);
	}

	.header-left,
	.header-center,
	.header-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.panel-title {
		font-size: 0.8125rem;
		font-weight: 600;
		color: var(--neon-magenta);
	}

	.stats {
		display: flex;
		gap: 0.375rem;
	}

	.stat {
		padding: 0.125rem 0.375rem;
		border-radius: 3px;
		font-size: 0.6875rem;
		font-weight: 600;
	}

	.stat.identical {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
	}

	.stat.different {
		background: rgba(255, 200, 0, 0.15);
		color: var(--neon-yellow);
	}

	.stat.left-only {
		background: rgba(0, 255, 255, 0.15);
		color: var(--neon-cyan);
	}

	.stat.right-only {
		background: rgba(255, 0, 255, 0.15);
		color: var(--neon-magenta);
	}

	.filter-group {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		color: #666;
	}

	.filter-group select {
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		padding: 0.25rem 0.5rem;
		color: #888;
		font-family: inherit;
		font-size: 0.75rem;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #666;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.panel-body {
		flex: 1;
		overflow-y: auto;
	}

	.loading-state,
	.error-state,
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.5rem;
		color: #666;
		font-size: 0.8125rem;
	}

	.error-state {
		color: #ff6666;
	}

	.compare-list {
		display: flex;
		flex-direction: column;
	}

	.compare-item {
		display: grid;
		grid-template-columns: 24px 1fr 70px 70px 60px;
		gap: 0.5rem;
		align-items: center;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: none;
		border-bottom: 1px solid var(--dark-700);
		cursor: pointer;
		transition: background 0.15s ease;
		text-align: left;
		font-family: inherit;
	}

	.compare-item:hover {
		background: rgba(255, 255, 255, 0.03);
	}

	.compare-item.selected {
		background: rgba(0, 255, 255, 0.08);
	}

	.compare-item.identical {
		opacity: 0.5;
	}

	.compare-item.identical .item-icon {
		color: var(--neon-green);
	}

	.compare-item.different .item-icon {
		color: var(--neon-yellow);
	}

	.compare-item.left-only .item-icon {
		color: var(--neon-cyan);
	}

	.compare-item.right-only .item-icon {
		color: var(--neon-magenta);
	}

	.item-icon {
		display: flex;
		align-items: center;
	}

	.item-path {
		font-size: 0.8125rem;
		color: #b8b8b8;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.item-local-size,
	.item-remote-size {
		font-size: 0.6875rem;
		color: #666;
		text-align: right;
	}

	.item-actions {
		display: flex;
		gap: 0.25rem;
		justify-content: flex-end;
	}

	.mini-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 3px;
		color: #666;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.mini-btn.upload:hover {
		color: var(--neon-green);
		border-color: var(--neon-green);
	}

	.mini-btn.download:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.panel-footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0.75rem;
		background: rgba(18, 18, 26, 0.9);
		border-top: 1px solid var(--dark-600);
	}

	.selection-info {
		font-size: 0.75rem;
		color: #888;
	}

	.sync-btn {
		padding: 0.375rem 0.75rem;
		background: linear-gradient(135deg, var(--neon-cyan), var(--neon-green));
		border: none;
		border-radius: 4px;
		color: var(--dark-900);
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.sync-btn:hover {
		box-shadow: 0 0 12px rgba(0, 255, 255, 0.4);
	}

	:global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
