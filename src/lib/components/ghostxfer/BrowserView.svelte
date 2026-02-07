<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import {
		Server, ChevronDown, Wifi, WifiOff, Loader2, X,
		FolderPlus, Edit3, Eye
	} from 'lucide-svelte';
	import DualPaneBrowser from './DualPaneBrowser.svelte';
	import TransferQueue from './TransferQueue.svelte';
	import SessionManager from './SessionManager.svelte';
	import QuickComparePanel from './QuickComparePanel.svelte';
	import ConnectionModal from './ConnectionModal.svelte';
	import WatchModePanel from './WatchModePanel.svelte';
	import { browserStore, transferStore, savedSessionsStore, type TransferItem, type SavedSession } from './stores';
	import { registerShortcut } from './keyboard';

	let showSessionPanel = false;
	let showConnectionModal = false;
	let connectionModalSession: SavedSession | null = null;
	let showComparePanel = false;
	let compareResult: any = null;
	let showWatchPanel = false;

	let localPath = '';
	let remotePath = '/';
	let remoteConnected = false;
	let remoteHost = '';
	let remoteUsername = '';
	let connecting = false;
	let error = '';

	// Dialogs
	let showNewFolderDialog = false;
	let newFolderTarget: 'local' | 'remote' = 'local';
	let newFolderPath = '';
	let newFolderName = '';

	let showRenameDialog = false;
	let renameTarget: 'local' | 'remote' = 'local';
	let renameOldPath = '';
	let renameNewName = '';

	$: queueItems = $transferStore.items;

	// Keyboard shortcuts cleanup
	let unregisterShortcuts: (() => void)[] = [];

	// Reference to dual pane browser for triggering actions
	let dualPaneBrowser: DualPaneBrowser;

	onMount(() => {
		// Subscribe to browser store
		browserStore.subscribe(state => {
			localPath = state.localPath;
			remotePath = state.remotePath;
			remoteConnected = state.remoteConnected;
			remoteHost = state.remoteHost || '';
			remoteUsername = state.remoteUsername || '';
			showComparePanel = state.showComparePanel;
			compareResult = state.compareResult;
		});

		// Register keyboard shortcuts for browser view
		unregisterShortcuts = [
			// F7 for New Folder
			registerShortcut({
				key: 'F7',
				description: 'Create new folder',
				handler: () => {
					newFolderTarget = 'local';
					newFolderPath = localPath;
					showNewFolderDialog = true;
				}
			}),
			// Ctrl+N for New Connection
			registerShortcut({
				key: 'n',
				ctrl: true,
				description: 'New connection',
				handler: () => {
					connectionModalSession = null;
					showConnectionModal = true;
				}
			}),
			// Ctrl+K for Compare
			registerShortcut({
				key: 'k',
				ctrl: true,
				description: 'Toggle compare panel',
				handler: () => {
					showComparePanel = !showComparePanel;
					browserStore.setShowComparePanel(showComparePanel);
				}
			}),
			// Ctrl+Q for Queue
			registerShortcut({
				key: 'q',
				ctrl: true,
				description: 'Toggle session panel',
				handler: () => toggleSessionPanel()
			}),
		];
	});

	onDestroy(() => {
		// Cleanup keyboard shortcuts
		unregisterShortcuts.forEach(fn => fn());
	});

	function toggleSessionPanel() {
		showSessionPanel = !showSessionPanel;
	}

	function handleSessionConnect(e: CustomEvent) {
		const { session, requirePassword } = e.detail;
		connectionModalSession = session;
		showConnectionModal = true;
	}

	async function handleConnect(e: CustomEvent) {
		const { host, port, username, password, privateKeyPath, protocol } = e.detail;

		connecting = true;
		error = '';

		try {
			if (protocol === 'sftp') {
				await invoke('connect_sftp', {
					request: {
						host,
						port,
						username,
						password: password || null,
						private_key_path: privateKeyPath || null
					}
				});
			} else {
				await invoke('connect_ftp', {
					request: { host, port, username, password }
				});
			}

			browserStore.setRemoteConnected(true, host, username);
			remotePath = connectionModalSession?.default_remote_path || '/';
			browserStore.setRemotePath(remotePath);
			showConnectionModal = false;
			connectionModalSession = null;

		} catch (e) {
			error = String(e);
		} finally {
			connecting = false;
		}
	}

	async function handleDisconnect() {
		try {
			await invoke('disconnect');
			browserStore.setRemoteConnected(false);
		} catch (e) {
			console.error('Disconnect error:', e);
		}
	}

	async function handleUpload(e: CustomEvent) {
		const { files, remotePath: targetPath } = e.detail;

		for (const localFilePath of files) {
			const fileName = localFilePath.split(/[\\/]/).pop() || 'file';
			const remoteFilePath = targetPath.endsWith('/')
				? `${targetPath}${fileName}`
				: `${targetPath}/${fileName}`;

			const item: TransferItem = {
				id: crypto.randomUUID(),
				type: 'upload',
				localPath: localFilePath,
				remotePath: remoteFilePath,
				fileName,
				size: 0,
				transferred: 0,
				status: 'queued'
			};

			transferStore.addItem(item);

			// Start transfer
			transferStore.updateItem(item.id, { status: 'active', startedAt: new Date() });

			try {
				const result = await invoke<{ id: string; status: string; bytes_transferred: number; error?: string }>('upload_file', {
					localPath: localFilePath,
					remotePath: remoteFilePath
				});

				if (result.status === 'completed') {
					transferStore.updateItem(item.id, {
						status: 'completed',
						transferred: result.bytes_transferred,
						size: result.bytes_transferred,
						completedAt: new Date()
					});
				} else {
					transferStore.updateItem(item.id, {
						status: 'failed',
						error: result.error
					});
				}
			} catch (e) {
				transferStore.updateItem(item.id, {
					status: 'failed',
					error: String(e)
				});
			}
		}
	}

	async function handleDownload(e: CustomEvent) {
		const { files, localPath: targetPath } = e.detail;

		for (const remoteFilePath of files) {
			const fileName = remoteFilePath.split('/').pop() || 'file';
			const localFilePath = `${targetPath}\\${fileName}`;

			const item: TransferItem = {
				id: crypto.randomUUID(),
				type: 'download',
				localPath: localFilePath,
				remotePath: remoteFilePath,
				fileName,
				size: 0,
				transferred: 0,
				status: 'queued'
			};

			transferStore.addItem(item);

			// Start transfer
			transferStore.updateItem(item.id, { status: 'active', startedAt: new Date() });

			try {
				const result = await invoke<{ id: string; status: string; bytes_transferred: number; error?: string }>('download_file', {
					remotePath: remoteFilePath,
					localPath: localFilePath
				});

				if (result.status === 'completed') {
					transferStore.updateItem(item.id, {
						status: 'completed',
						transferred: result.bytes_transferred,
						size: result.bytes_transferred,
						completedAt: new Date()
					});
				} else {
					transferStore.updateItem(item.id, {
						status: 'failed',
						error: result.error
					});
				}
			} catch (e) {
				transferStore.updateItem(item.id, {
					status: 'failed',
					error: String(e)
				});
			}
		}
	}

	function handleDownloadFile(e: CustomEvent) {
		handleDownload({
			detail: {
				files: [e.detail.file.path],
				localPath: e.detail.localPath
			}
		} as CustomEvent);
	}

	function handleNewFolder(e: CustomEvent) {
		newFolderTarget = e.detail.target;
		newFolderPath = e.detail.path;
		newFolderName = '';
		showNewFolderDialog = true;
	}

	async function createNewFolder() {
		if (!newFolderName) return;

		try {
			if (newFolderTarget === 'remote') {
				const fullPath = newFolderPath.endsWith('/')
					? `${newFolderPath}${newFolderName}`
					: `${newFolderPath}/${newFolderName}`;
				await invoke('create_remote_directory', { path: fullPath });
			} else {
				// Local folder creation via system
				const fullPath = `${newFolderPath}\\${newFolderName}`;
				// For now, we'd need a local mkdir command
				console.log('Would create local folder:', fullPath);
			}
			showNewFolderDialog = false;
		} catch (e) {
			error = String(e);
		}
	}

	function handleRename(e: CustomEvent) {
		renameTarget = e.detail.target;
		renameOldPath = e.detail.path;
		renameNewName = renameOldPath.split(/[\\/]/).pop() || '';
		showRenameDialog = true;
	}

	async function doRename() {
		if (!renameNewName) return;

		try {
			if (renameTarget === 'remote') {
				const parts = renameOldPath.split('/');
				parts.pop();
				const newPath = [...parts, renameNewName].join('/');
				await invoke('rename_remote', { oldPath: renameOldPath, newPath });
			}
			showRenameDialog = false;
		} catch (e) {
			error = String(e);
		}
	}

	async function handleDeleteRemote(e: CustomEvent) {
		const { files } = e.detail;
		if (!confirm(`Delete ${files.length} item(s) from remote?`)) return;

		for (const path of files) {
			try {
				// Determine if file or directory (simplified)
				await invoke('delete_remote_file', { path });
			} catch (e) {
				console.error('Delete error:', e);
			}
		}
	}

	function handleCompare(e: CustomEvent) {
		browserStore.setShowComparePanel(true);
		// Comparison will be triggered in QuickComparePanel
	}

	function closeComparePanel() {
		browserStore.setShowComparePanel(false);
		browserStore.setCompareResult(null);
	}
</script>

<div class="browser-view">
	<!-- Top Bar -->
	<div class="browser-top-bar">
		<div class="top-bar-left">
			<button class="sessions-btn" on:click={toggleSessionPanel}>
				<Server size={16} />
				<span>Sessions</span>
				<ChevronDown size={14} class={showSessionPanel ? 'rotate' : ''} />
			</button>
			<button
				class="watch-btn"
				class:active={showWatchPanel}
				on:click={() => showWatchPanel = !showWatchPanel}
				title="Watch Mode - Live file monitoring"
			>
				<Eye size={16} />
				<span>Watch</span>
			</button>
		</div>

		<div class="top-bar-center">
			{#if remoteConnected}
				<div class="connection-badge connected">
					<Wifi size={14} />
					<span>Connected to {remoteHost}</span>
				</div>
			{:else}
				<div class="connection-badge disconnected">
					<WifiOff size={14} />
					<span>Not connected</span>
				</div>
			{/if}
		</div>

		<div class="top-bar-right">
			{#if queueItems.length > 0}
				<div class="queue-badge">
					{queueItems.filter(i => i.status === 'active').length} / {queueItems.length}
				</div>
			{/if}
		</div>
	</div>

	<!-- Session Panel (collapsible) -->
	{#if showSessionPanel}
		<div class="session-panel">
			<SessionManager compact on:connect={handleSessionConnect} />
		</div>
	{/if}

	<!-- Watch Mode Panel (collapsible) -->
	{#if showWatchPanel}
		<div class="watch-panel-container">
			<WatchModePanel watchPath={localPath} compact />
		</div>
	{/if}

	<!-- Main Browser Area -->
	<div class="browser-main">
		<DualPaneBrowser
			bind:localPath
			bind:remotePath
			{remoteConnected}
			{remoteHost}
			{remoteUsername}
			on:upload={handleUpload}
			on:download={handleDownload}
			on:downloadFile={handleDownloadFile}
			on:deleteRemote={handleDeleteRemote}
			on:newFolder={handleNewFolder}
			on:rename={handleRename}
			on:compare={handleCompare}
			on:disconnect={handleDisconnect}
		/>
	</div>

	<!-- Compare Panel (if open) -->
	{#if showComparePanel}
		<div class="compare-panel-container">
			<QuickComparePanel
				{localPath}
				{remotePath}
				{remoteConnected}
				on:close={closeComparePanel}
				on:sync={(e) => console.log('Sync:', e.detail)}
			/>
		</div>
	{/if}

	<!-- Transfer Queue -->
	<div class="queue-container">
		<TransferQueue />
	</div>
</div>

<!-- Connection Modal -->
{#if showConnectionModal}
	<ConnectionModal
		side="right"
		prefillSession={connectionModalSession}
		on:close={() => { showConnectionModal = false; connectionModalSession = null; }}
		on:connect={handleConnect}
	/>
{/if}

<!-- New Folder Dialog -->
{#if showNewFolderDialog}
	<div class="dialog-overlay" on:click={() => showNewFolderDialog = false}>
		<div class="dialog" on:click|stopPropagation>
			<div class="dialog-header">
				<FolderPlus size={18} />
				<span>New Folder</span>
				<button class="close-btn" on:click={() => showNewFolderDialog = false}>
					<X size={16} />
				</button>
			</div>
			<div class="dialog-body">
				<div class="form-group">
					<label>Folder Name</label>
					<input
						type="text"
						bind:value={newFolderName}
						placeholder="New Folder"
						on:keydown={(e) => e.key === 'Enter' && createNewFolder()}
					/>
				</div>
				<p class="hint">
					Creating in: {newFolderTarget === 'remote' ? 'Remote' : 'Local'} - {newFolderPath}
				</p>
			</div>
			<div class="dialog-footer">
				<button class="btn-secondary" on:click={() => showNewFolderDialog = false}>Cancel</button>
				<button class="btn-primary" on:click={createNewFolder}>Create</button>
			</div>
		</div>
	</div>
{/if}

<!-- Rename Dialog -->
{#if showRenameDialog}
	<div class="dialog-overlay" on:click={() => showRenameDialog = false}>
		<div class="dialog" on:click|stopPropagation>
			<div class="dialog-header">
				<Edit3 size={18} />
				<span>Rename</span>
				<button class="close-btn" on:click={() => showRenameDialog = false}>
					<X size={16} />
				</button>
			</div>
			<div class="dialog-body">
				<div class="form-group">
					<label>New Name</label>
					<input
						type="text"
						bind:value={renameNewName}
						on:keydown={(e) => e.key === 'Enter' && doRename()}
					/>
				</div>
			</div>
			<div class="dialog-footer">
				<button class="btn-secondary" on:click={() => showRenameDialog = false}>Cancel</button>
				<button class="btn-primary" on:click={doRename}>Rename</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.browser-view {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: var(--dark-900);
	}

	.browser-top-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1rem;
		background: rgba(18, 18, 26, 0.95);
		border-bottom: 1px solid var(--dark-600);
	}

	.top-bar-left,
	.top-bar-center,
	.top-bar-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.sessions-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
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

	.sessions-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.watch-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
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

	.watch-btn:hover {
		color: var(--neon-green);
		border-color: var(--neon-green);
	}

	.watch-btn.active {
		color: var(--neon-green);
		border-color: var(--neon-green);
		background: rgba(0, 255, 136, 0.1);
	}

	:global(.sessions-btn .rotate) {
		transform: rotate(180deg);
	}

	.connection-badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.625rem;
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 500;
	}

	.connection-badge.connected {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
		border: 1px solid var(--neon-green);
	}

	.connection-badge.disconnected {
		background: rgba(136, 136, 136, 0.15);
		color: #888;
		border: 1px solid #666;
	}

	.queue-badge {
		padding: 0.25rem 0.5rem;
		background: rgba(255, 200, 0, 0.15);
		border: 1px solid var(--neon-yellow);
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--neon-yellow);
	}

	.session-panel {
		border-bottom: 1px solid var(--dark-600);
		max-height: 350px;
		overflow: hidden;
	}

	.watch-panel-container {
		padding: 0.5rem;
		border-bottom: 1px solid var(--dark-600);
		background: var(--dark-900);
	}

	.browser-main {
		flex: 1;
		min-height: 0;
	}

	.compare-panel-container {
		border-top: 1px solid var(--dark-600);
		max-height: 250px;
		overflow: hidden;
	}

	.queue-container {
		padding: 0.5rem;
		background: var(--dark-900);
	}

	/* Dialog Styles */
	.dialog-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.7);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	.dialog {
		background: var(--dark-800);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		min-width: 320px;
		max-width: 90vw;
	}

	.dialog-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		border-bottom: 1px solid var(--dark-600);
		color: var(--neon-cyan);
		font-weight: 600;
	}

	.dialog-header .close-btn {
		margin-left: auto;
		background: none;
		border: none;
		color: #666;
		cursor: pointer;
		padding: 0.25rem;
	}

	.dialog-header .close-btn:hover {
		color: #fff;
	}

	.dialog-body {
		padding: 1rem;
	}

	.form-group {
		margin-bottom: 0.75rem;
	}

	.form-group label {
		display: block;
		font-size: 0.75rem;
		color: #888;
		margin-bottom: 0.375rem;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.form-group input {
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #fff;
		font-family: inherit;
		font-size: 0.875rem;
	}

	.form-group input:focus {
		outline: none;
		border-color: var(--neon-cyan);
	}

	.hint {
		font-size: 0.75rem;
		color: #666;
		margin: 0;
	}

	.dialog-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.btn-primary, .btn-secondary {
		padding: 0.5rem 1rem;
		border-radius: 4px;
		font-family: inherit;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-primary {
		background: linear-gradient(135deg, var(--neon-cyan), var(--neon-green));
		border: none;
		color: var(--dark-900);
	}

	.btn-primary:hover {
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.4);
	}

	.btn-secondary {
		background: transparent;
		border: 1px solid var(--dark-500);
		color: #888;
	}

	.btn-secondary:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}
</style>
