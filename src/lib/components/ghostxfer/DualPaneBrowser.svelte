<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import FileBrowser from './FileBrowser.svelte';
	import RemoteFileBrowser from './RemoteFileBrowser.svelte';
	import BrowserToolbar from './BrowserToolbar.svelte';
	import { browserStore, transferStore } from './stores';

	export let localPath = '';
	export let remotePath = '/';
	export let remoteConnected = false;
	export let remoteHost = '';
	export let remoteUsername = '';

	let localSelectedItems: string[] = [];
	let remoteSelectedItems: string[] = [];
	let localBrowser: FileBrowser;
	let remoteBrowser: RemoteFileBrowser;
	let transferring = false;

	const dispatch = createEventDispatcher();

	$: queueCount = $transferStore.items.filter(i => i.status === 'queued' || i.status === 'active').length;
	$: hostInfo = remoteConnected ? `${remoteUsername}@${remoteHost}` : '';

	function handleLocalPathChange(e: CustomEvent) {
		localPath = e.detail.path;
		browserStore.setLocalPath(localPath);
	}

	function handleRemotePathChange(e: CustomEvent) {
		remotePath = e.detail.path;
		browserStore.setRemotePath(remotePath);
	}

	function handleLocalSelectionChange(e: CustomEvent) {
		localSelectedItems = e.detail.selected;
		browserStore.setSelectedLocalFiles(localSelectedItems);
	}

	function handleRemoteSelectionChange(e: CustomEvent) {
		remoteSelectedItems = e.detail.selected;
		browserStore.setSelectedRemoteFiles(remoteSelectedItems);
	}

	function handleUpload(e: CustomEvent) {
		dispatch('upload', { files: e.detail.files, remotePath });
	}

	function handleDownload(e: CustomEvent) {
		dispatch('download', { files: e.detail.files, localPath });
	}

	function handleDelete() {
		if (localSelectedItems.length > 0) {
			dispatch('deleteLocal', { files: localSelectedItems });
		}
		if (remoteSelectedItems.length > 0) {
			dispatch('deleteRemote', { files: remoteSelectedItems });
		}
	}

	function handleNewFolder() {
		// Determine which pane has focus (simplified - use last selection)
		const target = remoteSelectedItems.length > 0 || (remoteConnected && localSelectedItems.length === 0) ? 'remote' : 'local';
		dispatch('newFolder', { target, path: target === 'remote' ? remotePath : localPath });
	}

	function handleRename() {
		if (localSelectedItems.length === 1) {
			dispatch('rename', { target: 'local', path: localSelectedItems[0] });
		} else if (remoteSelectedItems.length === 1) {
			dispatch('rename', { target: 'remote', path: remoteSelectedItems[0] });
		}
	}

	function handleCompare() {
		dispatch('compare', { localPath, remotePath });
	}

	function handleRefresh() {
		// Trigger refresh on both browsers
		dispatch('refresh');
	}

	function handleDisconnect() {
		dispatch('disconnect');
	}

	function handleDownloadFile(e: CustomEvent) {
		dispatch('downloadFile', { file: e.detail.file, localPath });
	}

	// Handle drag & drop between panes
	function handleLocalDrop(e: CustomEvent) {
		const { files, targetPath, action } = e.detail;
		if (action === 'download' && remoteConnected) {
			// Files dropped from remote to local = download
			dispatch('download', { files, localPath: targetPath });
		}
	}

	function handleRemoteDrop(e: CustomEvent) {
		const { files, targetPath, action } = e.detail;
		if (action === 'upload' && remoteConnected) {
			// Files dropped from local to remote = upload
			dispatch('upload', { files, remotePath: targetPath });
		}
	}
</script>

<div class="dual-pane-browser">
	<div class="panes-container">
		<!-- Local Pane -->
		<div class="pane local-pane">
			<div class="pane-header">
				<span class="pane-title">LOCAL</span>
			</div>
			<FileBrowser
				bind:this={localBrowser}
				side="left"
				bind:currentPath={localPath}
				bind:selectedItems={localSelectedItems}
				on:pathChange={handleLocalPathChange}
				on:selectionChange={handleLocalSelectionChange}
				on:dropFiles={handleLocalDrop}
			/>
		</div>

		<!-- Divider -->
		<div class="pane-divider"></div>

		<!-- Remote Pane -->
		<div class="pane remote-pane">
			<div class="pane-header">
				<span class="pane-title">REMOTE</span>
				{#if remoteConnected}
					<span class="pane-subtitle">{hostInfo}</span>
				{/if}
			</div>
			<RemoteFileBrowser
				bind:this={remoteBrowser}
				side="right"
				bind:currentPath={remotePath}
				bind:selectedItems={remoteSelectedItems}
				connected={remoteConnected}
				{hostInfo}
				on:pathChange={handleRemotePathChange}
				on:selectionChange={handleRemoteSelectionChange}
				on:disconnect={handleDisconnect}
				on:downloadFile={handleDownloadFile}
				on:dropFiles={handleRemoteDrop}
			/>
		</div>
	</div>

	<!-- Toolbar -->
	<BrowserToolbar
		localSelected={localSelectedItems}
		remoteSelected={remoteSelectedItems}
		{remoteConnected}
		{transferring}
		{queueCount}
		on:upload={handleUpload}
		on:download={handleDownload}
		on:delete={handleDelete}
		on:newFolder={handleNewFolder}
		on:rename={handleRename}
		on:compare={handleCompare}
		on:refresh={handleRefresh}
	/>
</div>

<style>
	.dual-pane-browser {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: var(--dark-900);
	}

	.panes-container {
		display: flex;
		flex: 1;
		min-height: 0;
	}

	.pane {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.pane-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(18, 18, 26, 0.95);
		border-bottom: 1px solid var(--dark-600);
	}

	.local-pane .pane-header {
		border-bottom-color: rgba(0, 255, 255, 0.2);
	}

	.remote-pane .pane-header {
		border-bottom-color: rgba(0, 255, 136, 0.2);
	}

	.pane-title {
		font-size: 0.6875rem;
		font-weight: 700;
		letter-spacing: 0.1em;
		text-transform: uppercase;
	}

	.local-pane .pane-title {
		color: var(--neon-cyan);
	}

	.remote-pane .pane-title {
		color: var(--neon-green);
	}

	.pane-subtitle {
		font-size: 0.6875rem;
		color: #666;
	}

	.pane-divider {
		width: 1px;
		background: var(--dark-600);
	}
</style>
