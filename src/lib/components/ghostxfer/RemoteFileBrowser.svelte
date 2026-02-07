<script lang="ts">
	import { createEventDispatcher, onMount } from 'svelte';
	import {
		Folder, File, RefreshCw, ArrowUp, Server, Wifi, WifiOff,
		LogOut, Loader2, Search, X
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { browserStore } from './stores';

	export let side: 'left' | 'right' = 'right';
	export let currentPath = '/';
	export let selectedItems: string[] = [];
	export let connected = false;
	export let hostInfo = '';

	interface RemoteFileEntry {
		name: string;
		path: string;
		is_dir: boolean;
		size: number;
		modified: string | null;
		permissions: string | null;
	}

	let entries: RemoteFileEntry[] = [];
	let loading = false;
	let error = '';
	let isDragOver = false;
	let dragCounter = 0;
	let searchQuery = '';
	let showSearch = false;

	const dispatch = createEventDispatcher();

	// Filter entries based on search query
	$: filteredEntries = searchQuery
		? entries.filter(e => e.name.toLowerCase().includes(searchQuery.toLowerCase()))
		: entries;

	$: if (connected && currentPath) {
		loadDirectory();
	}

	async function loadDirectory() {
		if (!connected || !currentPath) return;

		loading = true;
		error = '';

		try {
			entries = await invoke<RemoteFileEntry[]>('list_remote_directory', { path: currentPath });
			dispatch('pathChange', { path: currentPath, side });
		} catch (e) {
			error = String(e);
			entries = [];
		} finally {
			loading = false;
		}
	}

	async function navigate(entry: RemoteFileEntry) {
		if (entry.is_dir) {
			currentPath = entry.path;
			await loadDirectory();
		} else {
			// Double-click on file triggers download
			dispatch('downloadFile', { file: entry });
		}
	}

	async function goUp() {
		if (currentPath === '/') return;

		const parts = currentPath.split('/').filter(Boolean);
		parts.pop();
		currentPath = '/' + parts.join('/');
		if (!currentPath.endsWith('/') && currentPath !== '/') {
			currentPath = currentPath;
		}
		await loadDirectory();
	}

	function handlePathKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			loadDirectory();
		}
	}

	function toggleSelection(entry: RemoteFileEntry) {
		const idx = selectedItems.indexOf(entry.path);
		if (idx >= 0) {
			selectedItems = selectedItems.filter(p => p !== entry.path);
		} else {
			selectedItems = [...selectedItems, entry.path];
		}
		dispatch('selectionChange', { selected: selectedItems, side });
	}

	function handleDisconnect() {
		dispatch('disconnect');
	}

	// Drag & Drop handlers
	function handleDragStart(e: DragEvent, entry: RemoteFileEntry) {
		if (!e.dataTransfer) return;

		// Include all selected items if the dragged item is selected, otherwise just the dragged item
		const filesToDrag = selectedItems.includes(entry.path)
			? selectedItems
			: [entry.path];

		e.dataTransfer.effectAllowed = 'copy';
		e.dataTransfer.setData('application/json', JSON.stringify({
			source: 'remote',
			files: filesToDrag,
			entries: filesToDrag.map(path => {
				const e = entries.find(ent => ent.path === path);
				return e ? { path: e.path, name: e.name, is_dir: e.is_dir, size: e.size } : { path, name: path.split('/').pop(), is_dir: false, size: 0 };
			})
		}));

		// Create custom drag image
		const dragGhost = document.createElement('div');
		dragGhost.className = 'drag-ghost';
		dragGhost.textContent = filesToDrag.length > 1
			? `${filesToDrag.length} items`
			: entry.name;
		dragGhost.style.cssText = `
			position: absolute;
			top: -1000px;
			padding: 8px 12px;
			background: rgba(0, 255, 136, 0.9);
			color: #000;
			border-radius: 4px;
			font-size: 12px;
			font-weight: 600;
		`;
		document.body.appendChild(dragGhost);
		e.dataTransfer.setDragImage(dragGhost, 0, 0);
		setTimeout(() => dragGhost.remove(), 0);
	}

	function handleDragOver(e: DragEvent) {
		e.preventDefault();
		if (!e.dataTransfer || !connected) return;

		const types = e.dataTransfer.types;
		if (types.includes('application/json')) {
			e.dataTransfer.dropEffect = 'copy';
		}
	}

	function handleDragEnter(e: DragEvent) {
		e.preventDefault();
		if (!connected) return;
		dragCounter++;
		isDragOver = true;
	}

	function handleDragLeave(e: DragEvent) {
		e.preventDefault();
		dragCounter--;
		if (dragCounter === 0) {
			isDragOver = false;
		}
	}

	function handleDrop(e: DragEvent) {
		e.preventDefault();
		isDragOver = false;
		dragCounter = 0;

		if (!e.dataTransfer || !connected) return;

		try {
			const data = JSON.parse(e.dataTransfer.getData('application/json'));

			// Only handle drops from local (upload)
			if (data.source === 'local' && data.files?.length > 0) {
				dispatch('dropFiles', {
					files: data.files,
					entries: data.entries,
					targetPath: currentPath,
					action: 'upload'
				});
			}
		} catch (err) {
			console.error('Drop parse error:', err);
		}
	}

	function formatSize(bytes: number): string {
		if (bytes === 0) return '';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	function formatPermissions(perm: string | null): string {
		if (!perm) return '';
		// Convert octal to rwx format (simplified)
		return perm;
	}

	$: sideColor = side === 'left' ? 'cyan' : 'magenta';
</script>

<div class="file-browser remote" class:left={side === 'left'} class:right={side === 'right'}>
	<!-- Header -->
	<div class="browser-header">
		<div class="connection-bar">
			{#if connected}
				<div class="connection-status connected">
					<Wifi size={14} />
					<span>{hostInfo}</span>
				</div>
				<button class="disconnect-btn" on:click={handleDisconnect} title="Disconnect">
					<LogOut size={14} />
				</button>
			{:else}
				<div class="connection-status disconnected">
					<WifiOff size={14} />
					<span>Not connected</span>
				</div>
			{/if}
		</div>

		<div class="path-bar">
			<button class="path-btn" on:click={goUp} title="Go up" disabled={!connected || currentPath === '/'}>
				<ArrowUp size={16} />
			</button>
			<input
				type="text"
				class="path-input"
				bind:value={currentPath}
				on:keydown={handlePathKeydown}
				placeholder="/path/to/directory"
				disabled={!connected}
			/>
			<button class="path-btn" on:click={loadDirectory} title="Refresh" disabled={!connected}>
				<RefreshCw size={16} class={loading ? 'animate-spin' : ''} />
			</button>
			<button
				class="path-btn search-toggle"
				class:active={showSearch}
				on:click={() => { showSearch = !showSearch; if (!showSearch) searchQuery = ''; }}
				title="Search files"
				disabled={!connected}
			>
				<Search size={16} />
			</button>
		</div>

		<!-- Search bar -->
		{#if showSearch && connected}
			<div class="search-bar">
				<Search size={14} class="search-icon" />
				<input
					type="text"
					class="search-input"
					placeholder="Filter files..."
					bind:value={searchQuery}
					on:keydown={(e) => e.key === 'Escape' && (showSearch = false, searchQuery = '')}
				/>
				{#if searchQuery}
					<button class="clear-search" on:click={() => searchQuery = ''}>
						<X size={14} />
					</button>
				{/if}
				<span class="search-count">{filteredEntries.length} / {entries.length}</span>
			</div>
		{/if}
	</div>

	<!-- File list -->
	<div
		class="file-list"
		class:drag-over={isDragOver}
		role="listbox"
		aria-label="Remote files"
		on:dragover={handleDragOver}
		on:dragenter={handleDragEnter}
		on:dragleave={handleDragLeave}
		on:drop={handleDrop}
	>
		{#if !connected}
			<div class="empty-state">
				<Server size={32} />
				<span>Connect to a remote server</span>
				<span class="hint">Use the connection modal or saved sessions</span>
			</div>
		{:else if loading}
			<div class="loading-state">
				<Loader2 size={24} class="animate-spin" style="color: var(--neon-{sideColor})" />
				<span>Loading...</span>
			</div>
		{:else if error}
			<div class="error-state">
				<span class="text-red-400">{error}</span>
				<button class="retry-btn" on:click={loadDirectory}>Retry</button>
			</div>
		{:else if entries.length === 0}
			<div class="empty-state">
				<Folder size={32} />
				<span>Empty directory</span>
			</div>
		{:else if filteredEntries.length === 0}
			<div class="empty-state">
				<Search size={32} class="text-gray-600" />
				<span>No matches for "{searchQuery}"</span>
			</div>
		{:else}
			{#each filteredEntries as entry}
				<button
					class="file-row"
					class:dir={entry.is_dir}
					class:selected={selectedItems.includes(entry.path)}
					draggable={connected ? "true" : "false"}
					on:dragstart={(e) => handleDragStart(e, entry)}
					on:dblclick={() => navigate(entry)}
					on:click={() => toggleSelection(entry)}
				>
					<span class="file-icon">
						{#if entry.is_dir}
							<Folder size={16} />
						{:else}
							<File size={16} />
						{/if}
					</span>
					<span class="file-name">{entry.name}</span>
					<span class="file-perms">{formatPermissions(entry.permissions)}</span>
					<span class="file-size">{formatSize(entry.size)}</span>
					<span class="file-date">{entry.modified || ''}</span>
				</button>
			{/each}
		{/if}
	</div>

	<!-- Footer -->
	<div class="browser-footer">
		{#if connected}
			<span>
				{filteredEntries.filter(e => e.is_dir).length} folders, {filteredEntries.filter(e => !e.is_dir).length} files
				{#if searchQuery}
					<span class="filter-indicator">(filtered)</span>
				{/if}
			</span>
			{#if selectedItems.length > 0}
				<span class="selection-count">{selectedItems.length} selected</span>
			{/if}
		{:else}
			<span class="text-gray-600">REMOTE</span>
		{/if}
	</div>
</div>

<style>
	.file-browser {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: var(--dark-800);
	}

	.file-browser.left {
		--accent: var(--neon-cyan);
	}

	.file-browser.right {
		--accent: var(--neon-magenta);
	}

	.file-browser.remote {
		--accent: var(--neon-green);
	}

	.browser-header {
		padding: 0.75rem;
		border-bottom: 1px solid var(--dark-600);
	}

	.connection-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 0.5rem;
	}

	.connection-status {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 500;
	}

	.connection-status.connected {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
		border: 1px solid var(--neon-green);
	}

	.connection-status.disconnected {
		background: rgba(255, 102, 0, 0.15);
		color: var(--neon-orange);
		border: 1px solid var(--neon-orange);
	}

	.disconnect-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 0, 0, 0.15);
		border: 1px solid rgba(255, 102, 102, 0.5);
		border-radius: 4px;
		color: #ff6666;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.disconnect-btn:hover {
		background: rgba(255, 0, 0, 0.25);
		border-color: #ff6666;
	}

	.path-bar {
		display: flex;
		gap: 0.5rem;
	}

	.path-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.path-btn:hover:not(:disabled) {
		color: var(--accent);
		border-color: var(--accent);
	}

	.path-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.path-input {
		flex: 1;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		padding: 0 0.75rem;
		color: #fff;
		font-family: inherit;
		font-size: 0.8125rem;
	}

	.path-input:focus {
		outline: none;
		border-color: var(--accent);
	}

	.path-input:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.path-input::placeholder {
		color: #555;
	}

	.search-toggle.active {
		color: var(--neon-green);
		border-color: var(--neon-green);
	}

	.search-bar {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-top: 0.5rem;
		padding: 0.375rem 0.5rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
	}

	.search-bar:focus-within {
		border-color: var(--neon-green);
	}

	:global(.search-icon) {
		color: #666;
		flex-shrink: 0;
	}

	.search-input {
		flex: 1;
		background: transparent;
		border: none;
		color: #fff;
		font-family: inherit;
		font-size: 0.8125rem;
		outline: none;
	}

	.search-input::placeholder {
		color: #555;
	}

	.clear-search {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: transparent;
		border: none;
		color: #666;
		cursor: pointer;
		padding: 0;
	}

	.clear-search:hover {
		color: #fff;
	}

	.search-count {
		font-size: 0.6875rem;
		color: #555;
		white-space: nowrap;
	}

	.filter-indicator {
		color: var(--neon-green);
		font-size: 0.6875rem;
	}

	.file-list {
		flex: 1;
		overflow-y: auto;
		padding: 0.25rem;
		transition: background 0.2s ease, border-color 0.2s ease;
		border: 2px solid transparent;
	}

	.file-list.drag-over {
		background: rgba(0, 255, 136, 0.08);
		border-color: var(--neon-green);
		border-radius: 4px;
	}

	.file-row {
		display: grid;
		grid-template-columns: 24px 1fr auto auto auto;
		gap: 0.5rem;
		align-items: center;
		padding: 0.375rem 0.5rem;
		background: transparent;
		border: none;
		border-radius: 4px;
		width: 100%;
		text-align: left;
		font-family: inherit;
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.file-row:hover {
		background: rgba(0, 255, 136, 0.05);
	}

	.file-row.selected {
		background: rgba(0, 255, 136, 0.12);
		border-left: 2px solid var(--accent);
	}

	.file-row.dir {
		color: var(--neon-green);
	}

	.file-row:active {
		opacity: 0.7;
	}

	.file-row[draggable="true"] {
		cursor: grab;
	}

	.file-row[draggable="true"]:active {
		cursor: grabbing;
	}

	.file-row:not(.dir) {
		color: #b8b8b8;
	}

	.file-icon {
		display: flex;
		align-items: center;
	}

	.file-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.file-perms {
		font-size: 0.6875rem;
		color: #555;
		font-family: monospace;
		min-width: 40px;
	}

	.file-size {
		font-size: 0.75rem;
		color: #666;
		text-align: right;
		min-width: 60px;
	}

	.file-date {
		font-size: 0.75rem;
		color: #555;
		text-align: right;
		min-width: 130px;
	}

	.loading-state,
	.empty-state,
	.error-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.5rem;
		color: #666;
	}

	.empty-state .hint {
		font-size: 0.75rem;
		color: #555;
	}

	.retry-btn {
		margin-top: 0.5rem;
		padding: 0.375rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		font-family: inherit;
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.retry-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.browser-footer {
		display: flex;
		justify-content: space-between;
		padding: 0.5rem 0.75rem;
		border-top: 1px solid var(--dark-600);
		font-size: 0.75rem;
		color: #666;
	}

	.selection-count {
		color: var(--accent);
	}

	:global(.animate-spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
