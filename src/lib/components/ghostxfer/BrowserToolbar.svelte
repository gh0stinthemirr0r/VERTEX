<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import {
		Upload, Download, Trash2, FolderPlus, Edit3, GitCompare,
		RefreshCw, ChevronDown, Loader2
	} from 'lucide-svelte';

	export let localSelected: string[] = [];
	export let remoteSelected: string[] = [];
	export let remoteConnected = false;
	export let transferring = false;
	export let queueCount = 0;

	const dispatch = createEventDispatcher();

	function handleUpload() {
		if (localSelected.length > 0) {
			dispatch('upload', { files: localSelected });
		}
	}

	function handleDownload() {
		if (remoteSelected.length > 0) {
			dispatch('download', { files: remoteSelected });
		}
	}

	function handleDelete() {
		dispatch('delete');
	}

	function handleNewFolder() {
		dispatch('newFolder');
	}

	function handleRename() {
		dispatch('rename');
	}

	function handleCompare() {
		dispatch('compare');
	}

	function handleRefresh() {
		dispatch('refresh');
	}

	$: canUpload = remoteConnected && localSelected.length > 0;
	$: canDownload = remoteConnected && remoteSelected.length > 0;
	$: hasSelection = localSelected.length > 0 || remoteSelected.length > 0;
</script>

<div class="browser-toolbar">
	<div class="toolbar-left">
		<button
			class="toolbar-btn upload"
			on:click={handleUpload}
			disabled={!canUpload || transferring}
			title="Upload selected files to remote"
		>
			{#if transferring}
				<Loader2 size={16} class="spin" />
			{:else}
				<Upload size={16} />
			{/if}
			<span>Upload</span>
			<span class="arrow">→</span>
		</button>

		<button
			class="toolbar-btn download"
			on:click={handleDownload}
			disabled={!canDownload || transferring}
			title="Download selected files to local"
		>
			<span class="arrow">←</span>
			<span>Download</span>
			{#if transferring}
				<Loader2 size={16} class="spin" />
			{:else}
				<Download size={16} />
			{/if}
		</button>

		<div class="toolbar-divider"></div>

		<button
			class="toolbar-btn"
			on:click={handleDelete}
			disabled={!hasSelection}
			title="Delete selected items"
		>
			<Trash2 size={16} />
			<span>Delete</span>
		</button>

		<button
			class="toolbar-btn"
			on:click={handleNewFolder}
			title="Create new folder"
		>
			<FolderPlus size={16} />
			<span>New Folder</span>
		</button>

		<button
			class="toolbar-btn"
			on:click={handleRename}
			disabled={localSelected.length !== 1 && remoteSelected.length !== 1}
			title="Rename selected item"
		>
			<Edit3 size={16} />
			<span>Rename</span>
		</button>
	</div>

	<div class="toolbar-center">
		<button
			class="toolbar-btn compare"
			on:click={handleCompare}
			disabled={!remoteConnected}
			title="Compare local and remote folders"
		>
			<GitCompare size={16} />
			<span>Compare</span>
		</button>
	</div>

	<div class="toolbar-right">
		{#if queueCount > 0}
			<div class="queue-indicator">
				<span class="queue-count">{queueCount}</span>
				<span>in queue</span>
			</div>
		{/if}

		<button
			class="toolbar-btn icon-only"
			on:click={handleRefresh}
			title="Refresh both panes"
		>
			<RefreshCw size={16} />
		</button>
	</div>
</div>

<style>
	.browser-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1rem;
		background: rgba(18, 18, 26, 0.95);
		border-top: 1px solid var(--dark-600);
		border-bottom: 1px solid var(--dark-600);
	}

	.toolbar-left,
	.toolbar-center,
	.toolbar-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.toolbar-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		font-family: inherit;
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.toolbar-btn:hover:not(:disabled) {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
		background: rgba(0, 255, 255, 0.1);
	}

	.toolbar-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.toolbar-btn.icon-only {
		padding: 0.5rem;
	}

	.toolbar-btn.upload:not(:disabled) {
		border-color: var(--neon-green);
		color: var(--neon-green);
	}

	.toolbar-btn.upload:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.15);
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.2);
	}

	.toolbar-btn.download:not(:disabled) {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.toolbar-btn.download:hover:not(:disabled) {
		background: rgba(0, 255, 255, 0.15);
		box-shadow: 0 0 10px rgba(0, 255, 255, 0.2);
	}

	.toolbar-btn.compare {
		border-color: var(--neon-magenta);
		color: var(--neon-magenta);
	}

	.toolbar-btn.compare:hover:not(:disabled) {
		background: rgba(255, 0, 255, 0.15);
		box-shadow: 0 0 10px rgba(255, 0, 255, 0.2);
	}

	.arrow {
		font-weight: bold;
		font-size: 1rem;
	}

	.toolbar-divider {
		width: 1px;
		height: 24px;
		background: var(--dark-500);
		margin: 0 0.25rem;
	}

	.queue-indicator {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.625rem;
		background: rgba(255, 200, 0, 0.15);
		border: 1px solid var(--neon-yellow);
		border-radius: 4px;
		font-size: 0.75rem;
		color: var(--neon-yellow);
	}

	.queue-count {
		font-weight: 700;
	}

	:global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	@media (max-width: 900px) {
		.toolbar-btn span:not(.arrow):not(.queue-count) {
			display: none;
		}

		.toolbar-btn {
			padding: 0.5rem;
		}
	}
</style>
