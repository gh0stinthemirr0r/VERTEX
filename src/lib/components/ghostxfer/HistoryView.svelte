<script lang="ts">
	import { onMount, createEventDispatcher } from 'svelte';
	import {
		Clock, Folder, Check, X, AlertTriangle, Trash2, RefreshCw,
		Play, Server, HardDrive, ArrowRight, ArrowLeft, ArrowLeftRight,
		Copy, Loader2, ChevronRight, FileText, AlertCircle, Download
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { historyStore, syncStore, appStore } from './stores';
	import type { TransferSession, TransferError, QuickRestartConfig } from './stores';
	import TransferReportModal from './TransferReportModal.svelte';

	const dispatch = createEventDispatcher();

	let loading = false;
	let selectedId: string | null = null;
	let showDeleteConfirm = false;
	let showClearConfirm = false;
	let showExportModal = false;

	$: sessions = $historyStore.sessions;
	$: selectedSession = $historyStore.selectedSession;
	$: sessionErrors = $historyStore.selectedSessionErrors;

	onMount(() => {
		loadHistory();
	});

	async function loadHistory() {
		loading = true;
		historyStore.setError(null);

		try {
			const result = await invoke<TransferSession[]>('get_transfer_history', {
				limit: 100,
				offset: 0
			});
			historyStore.setSessions(result);
		} catch (e) {
			historyStore.setError(String(e));
		} finally {
			loading = false;
		}
	}

	async function selectSession(session: TransferSession) {
		selectedId = session.id;
		historyStore.setSelectedSession(session);

		// Load errors for this session
		try {
			const errors = await invoke<TransferError[]>('get_session_errors', {
				sessionId: session.id
			});
			historyStore.setSelectedSessionErrors(errors);
		} catch (e) {
			console.error('Failed to load session errors:', e);
			historyStore.setSelectedSessionErrors([]);
		}
	}

	async function deleteSession(id: string) {
		try {
			await invoke('delete_transfer_session', { id });
			historyStore.removeSession(id);
			showDeleteConfirm = false;
		} catch (e) {
			console.error('Failed to delete session:', e);
		}
	}

	async function clearAllHistory() {
		try {
			await invoke('clear_transfer_history');
			historyStore.clear();
			showClearConfirm = false;
		} catch (e) {
			console.error('Failed to clear history:', e);
		}
	}

	async function quickRestart(sessionId: string) {
		try {
			const config = await invoke<QuickRestartConfig | null>('get_quick_restart_config', {
				sessionId
			});

			if (config) {
				// Populate sync store with the configuration
				syncStore.setLeftPath(config.source_path, null);
				syncStore.setRightPath(config.target_path, null);
				syncStore.setDirection(config.sync_direction);

				// Navigate to sync view
				appStore.setView('sync');

				// Dispatch event for parent to handle if needed
				dispatch('quickRestart', config);
			}
		} catch (e) {
			console.error('Failed to get restart config:', e);
		}
	}

	function formatDate(dateStr: string): string {
		const date = new Date(dateStr);
		return date.toLocaleDateString('en-US', {
			month: 'short',
			day: 'numeric',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function formatSize(bytes: number): string {
		if (bytes === 0) return '0 B';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	function getStatusColor(status: string): string {
		switch (status) {
			case 'completed': return 'green';
			case 'completed_with_errors': return 'yellow';
			case 'failed': return 'red';
			case 'cancelled': return 'orange';
			case 'running': return 'cyan';
			default: return 'gray';
		}
	}

	function getStatusIcon(status: string) {
		switch (status) {
			case 'completed': return Check;
			case 'completed_with_errors': return AlertTriangle;
			case 'failed': return X;
			case 'cancelled': return X;
			case 'running': return Loader2;
			default: return Clock;
		}
	}

	function getDirectionIcon(direction: string) {
		switch (direction) {
			case 'left_to_right': return ArrowRight;
			case 'right_to_left': return ArrowLeft;
			case 'bidirectional': return ArrowLeftRight;
			case 'mirror': return Copy;
			default: return ArrowRight;
		}
	}

	function getDirectionLabel(direction: string): string {
		switch (direction) {
			case 'left_to_right': return 'Source to Target';
			case 'right_to_left': return 'Target to Source';
			case 'bidirectional': return 'Bidirectional';
			case 'mirror': return 'Mirror';
			default: return direction;
		}
	}

	function formatPath(path: string, maxLen: number = 40): string {
		if (path.length <= maxLen) return path;
		return '...' + path.slice(-maxLen + 3);
	}

	function isRemote(type: string): boolean {
		return type !== 'local';
	}
</script>

<div class="history-view">
	<!-- Left Panel: Session List -->
	<div class="sessions-panel glass-panel">
		<div class="panel-header">
			<div class="panel-title">
				<Clock size={20} class="neon-text-cyan" />
				<span>Transfer History</span>
			</div>
			<div class="header-actions">
				<button class="icon-btn" on:click={loadHistory} title="Refresh">
					<span class:animate-spin={loading}>
						<RefreshCw size={16} />
					</span>
				</button>
				{#if sessions.length > 0}
					<button class="icon-btn" on:click={() => showExportModal = true} title="Export Report">
						<Download size={16} />
					</button>
					<button class="icon-btn danger" on:click={() => showClearConfirm = true} title="Clear All">
						<Trash2 size={16} />
					</button>
				{/if}
			</div>
		</div>

		<div class="sessions-list">
			{#if loading && sessions.length === 0}
				<div class="loading-state">
					<Loader2 size={32} class="animate-spin neon-text-cyan" />
					<span>Loading history...</span>
				</div>
			{:else if sessions.length === 0}
				<div class="empty-state">
					<Clock size={48} class="text-gray-600" />
					<p>No transfer history</p>
					<p class="text-sm">Complete a sync operation to see it here</p>
				</div>
			{:else}
				{#each sessions as session (session.id)}
					{@const statusColor = getStatusColor(session.status)}
					{@const StatusIcon = getStatusIcon(session.status)}
					{@const DirectionIcon = getDirectionIcon(session.sync_direction)}
					<button
						class="session-item"
						class:selected={selectedId === session.id}
						on:click={() => selectSession(session)}
					>
						<div class="session-header">
							<span class="session-date">{formatDate(session.created_at)}</span>
							<span class="status-badge {statusColor}">
								<svelte:component this={StatusIcon} size={12} />
								{session.status.replace('_', ' ')}
							</span>
						</div>

						<div class="session-paths">
							<div class="path-line">
								{#if isRemote(session.source_type)}
									<Server size={12} class="neon-text-magenta" />
								{:else}
									<HardDrive size={12} class="neon-text-cyan" />
								{/if}
								<span class="path-text" title={session.source_path}>
									{formatPath(session.source_path, 30)}
								</span>
							</div>
							<div class="direction-indicator">
								<svelte:component this={DirectionIcon} size={14} class="neon-text-green" />
							</div>
							<div class="path-line">
								{#if isRemote(session.target_type)}
									<Server size={12} class="neon-text-magenta" />
								{:else}
									<HardDrive size={12} class="neon-text-cyan" />
								{/if}
								<span class="path-text" title={session.target_path}>
									{formatPath(session.target_path, 30)}
								</span>
							</div>
						</div>

						<div class="session-stats">
							<span class="stat">
								<FileText size={12} />
								{session.files_processed} files
							</span>
							<span class="stat">
								<Folder size={12} />
								{formatSize(session.bytes_processed)}
							</span>
							{#if session.error_count > 0}
								<span class="stat error">
									<AlertCircle size={12} />
									{session.error_count} errors
								</span>
							{/if}
						</div>

						<ChevronRight size={16} class="chevron" />
					</button>
				{/each}
			{/if}
		</div>
	</div>

	<!-- Right Panel: Session Details -->
	<div class="details-panel glass-panel">
		{#if selectedSession}
			{@const statusColor = getStatusColor(selectedSession.status)}
			{@const StatusIcon = getStatusIcon(selectedSession.status)}
			{@const DirectionIcon = getDirectionIcon(selectedSession.sync_direction)}

			<div class="panel-header">
				<div class="panel-title">
					<FileText size={20} class="neon-text-green" />
					<span>Session Details</span>
				</div>
				<div class="header-actions">
					<button
						class="btn btn-primary"
						on:click={() => quickRestart(selectedSession.id)}
						title="Quick Restart"
					>
						<Play size={16} />
						<span>Quick Restart</span>
					</button>
					<button
						class="icon-btn danger"
						on:click={() => showDeleteConfirm = true}
						title="Delete Session"
					>
						<Trash2 size={16} />
					</button>
				</div>
			</div>

			<div class="details-content">
				<!-- Status Banner -->
				<div class="status-banner {statusColor}">
					<svelte:component this={StatusIcon} size={20} />
					<span class="status-text">{selectedSession.status.replace('_', ' ')}</span>
					<span class="status-date">{formatDate(selectedSession.created_at)}</span>
				</div>

				<!-- Source & Target -->
				<div class="endpoint-section">
					<div class="endpoint source">
						<div class="endpoint-header">
							{#if isRemote(selectedSession.source_type)}
								<Server size={16} class="neon-text-magenta" />
								<span class="endpoint-type">Remote Source ({selectedSession.source_type.toUpperCase()})</span>
							{:else}
								<HardDrive size={16} class="neon-text-cyan" />
								<span class="endpoint-type">Local Source</span>
							{/if}
						</div>
						<div class="endpoint-path">{selectedSession.source_path}</div>
						{#if isRemote(selectedSession.source_type) && selectedSession.source_host}
							<div class="endpoint-info">
								{selectedSession.source_username}@{selectedSession.source_host}:{selectedSession.source_port}
							</div>
						{/if}
					</div>

					<div class="direction-badge">
						<svelte:component this={DirectionIcon} size={20} />
						<span>{getDirectionLabel(selectedSession.sync_direction)}</span>
					</div>

					<div class="endpoint target">
						<div class="endpoint-header">
							{#if isRemote(selectedSession.target_type)}
								<Server size={16} class="neon-text-magenta" />
								<span class="endpoint-type">Remote Target ({selectedSession.target_type.toUpperCase()})</span>
							{:else}
								<HardDrive size={16} class="neon-text-cyan" />
								<span class="endpoint-type">Local Target</span>
							{/if}
						</div>
						<div class="endpoint-path">{selectedSession.target_path}</div>
						{#if isRemote(selectedSession.target_type) && selectedSession.target_host}
							<div class="endpoint-info">
								{selectedSession.target_username}@{selectedSession.target_host}:{selectedSession.target_port}
							</div>
						{/if}
					</div>
				</div>

				<!-- Statistics Grid -->
				<div class="stats-section">
					<h3>Statistics</h3>
					<div class="stats-grid">
						<div class="stat-card">
							<span class="stat-value">{selectedSession.files_total}</span>
							<span class="stat-label">Total Files</span>
						</div>
						<div class="stat-card">
							<span class="stat-value">{selectedSession.files_processed}</span>
							<span class="stat-label">Processed</span>
						</div>
						<div class="stat-card cyan">
							<span class="stat-value">{selectedSession.files_copied}</span>
							<span class="stat-label">Copied</span>
						</div>
						<div class="stat-card yellow">
							<span class="stat-value">{selectedSession.files_updated}</span>
							<span class="stat-label">Updated</span>
						</div>
						<div class="stat-card orange">
							<span class="stat-value">{selectedSession.files_deleted}</span>
							<span class="stat-label">Deleted</span>
						</div>
						<div class="stat-card gray">
							<span class="stat-value">{selectedSession.files_skipped}</span>
							<span class="stat-label">Skipped</span>
						</div>
					</div>

					<div class="size-stats">
						<div class="size-stat">
							<span class="label">Total Size:</span>
							<span class="value">{formatSize(selectedSession.bytes_total)}</span>
						</div>
						<div class="size-stat">
							<span class="label">Transferred:</span>
							<span class="value">{formatSize(selectedSession.bytes_processed)}</span>
						</div>
					</div>
				</div>

				<!-- Errors Section -->
				{#if sessionErrors.length > 0}
					<div class="errors-section">
						<h3>
							<AlertTriangle size={16} class="text-red-400" />
							Errors ({sessionErrors.length})
						</h3>
						<div class="errors-list">
							{#each sessionErrors as error}
								<div class="error-item">
									<span class="error-time">{formatDate(error.timestamp)}</span>
									{#if error.file_path}
										<span class="error-path">{error.file_path}</span>
									{/if}
									<span class="error-message">{error.error_message}</span>
								</div>
							{/each}
						</div>
					</div>
				{/if}

				<!-- Settings -->
				<div class="settings-section">
					<h3>Settings</h3>
					<div class="settings-list">
						<div class="setting-item">
							<span class="setting-label">Compare Content:</span>
							<span class="setting-value">{selectedSession.compare_content ? 'Yes' : 'No'}</span>
						</div>
						{#if selectedSession.completed_at}
							<div class="setting-item">
								<span class="setting-label">Completed:</span>
								<span class="setting-value">{formatDate(selectedSession.completed_at)}</span>
							</div>
						{/if}
					</div>
				</div>
			</div>
		{:else}
			<div class="empty-details">
				<Clock size={64} class="text-gray-600" />
				<h3>Select a Session</h3>
				<p>Click on a session from the list to view details</p>
			</div>
		{/if}
	</div>
</div>

<!-- Delete Confirmation Modal -->
{#if showDeleteConfirm && selectedSession}
	<div class="modal-overlay" on:click={() => showDeleteConfirm = false}>
		<div class="modal-content" on:click|stopPropagation>
			<h3>Delete Session?</h3>
			<p>This will permanently delete this transfer session and its error logs.</p>
			<div class="modal-actions">
				<button class="btn btn-ghost" on:click={() => showDeleteConfirm = false}>Cancel</button>
				<button class="btn btn-danger" on:click={() => deleteSession(selectedSession.id)}>Delete</button>
			</div>
		</div>
	</div>
{/if}

<!-- Clear All Confirmation Modal -->
{#if showClearConfirm}
	<div class="modal-overlay" on:click={() => showClearConfirm = false}>
		<div class="modal-content" on:click|stopPropagation>
			<h3>Clear All History?</h3>
			<p>This will permanently delete all transfer sessions and cannot be undone.</p>
			<div class="modal-actions">
				<button class="btn btn-ghost" on:click={() => showClearConfirm = false}>Cancel</button>
				<button class="btn btn-danger" on:click={clearAllHistory}>Clear All</button>
			</div>
		</div>
	</div>
{/if}

<!-- Export Report Modal -->
<TransferReportModal bind:show={showExportModal} on:close={() => showExportModal = false} />

<style>
	.history-view {
		display: grid;
		grid-template-columns: 400px 1fr;
		height: 100%;
		padding: 1rem;
		gap: 1rem;
		overflow: hidden;
	}

	.sessions-panel, .details-panel {
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem;
		border-bottom: 1px solid var(--dark-600);
	}

	.panel-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 1rem;
		font-weight: 600;
	}

	.header-actions {
		display: flex;
		gap: 0.5rem;
	}

	.icon-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.icon-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.icon-btn.danger:hover {
		color: var(--neon-orange);
		border-color: var(--neon-orange);
	}

	.sessions-list {
		flex: 1;
		overflow-y: auto;
		padding: 0.5rem;
	}

	.session-item {
		display: block;
		width: 100%;
		padding: 0.875rem;
		margin-bottom: 0.5rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
		position: relative;
	}

	.session-item:hover {
		border-color: var(--neon-cyan);
		background: var(--dark-600);
	}

	.session-item.selected {
		border-color: var(--neon-cyan);
		background: rgba(0, 255, 255, 0.1);
	}

	.session-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 0.5rem;
	}

	.session-date {
		font-size: 0.75rem;
		color: #888;
	}

	.status-badge {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.125rem 0.5rem;
		border-radius: 4px;
		font-size: 0.625rem;
		text-transform: uppercase;
		font-weight: 600;
	}

	.status-badge.green { background: rgba(0, 255, 136, 0.2); color: var(--neon-green); }
	.status-badge.yellow { background: rgba(255, 255, 0, 0.2); color: var(--neon-yellow); }
	.status-badge.red { background: rgba(255, 0, 0, 0.2); color: #ff6666; }
	.status-badge.orange { background: rgba(255, 102, 0, 0.2); color: var(--neon-orange); }
	.status-badge.cyan { background: rgba(0, 255, 255, 0.2); color: var(--neon-cyan); }
	.status-badge.gray { background: rgba(128, 128, 128, 0.2); color: #888; }

	.session-paths {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		margin-bottom: 0.5rem;
	}

	.path-line {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
	}

	.path-text {
		color: #b8b8b8;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.direction-indicator {
		padding-left: 1rem;
	}

	.session-stats {
		display: flex;
		gap: 0.75rem;
	}

	.stat {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.6875rem;
		color: #666;
	}

	.stat.error {
		color: var(--neon-orange);
	}

	.chevron {
		position: absolute;
		right: 0.75rem;
		top: 50%;
		transform: translateY(-50%);
		color: #555;
	}

	.loading-state, .empty-state, .empty-details {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.75rem;
		color: #666;
		text-align: center;
	}

	.empty-state p, .empty-details p {
		font-size: 0.875rem;
	}

	.empty-details h3 {
		font-size: 1.125rem;
		color: #888;
	}

	.details-content {
		flex: 1;
		overflow-y: auto;
		padding: 1rem;
	}

	.status-banner {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.875rem 1rem;
		border-radius: 8px;
		margin-bottom: 1.25rem;
	}

	.status-banner.green { background: rgba(0, 255, 136, 0.15); color: var(--neon-green); }
	.status-banner.yellow { background: rgba(255, 255, 0, 0.15); color: var(--neon-yellow); }
	.status-banner.red { background: rgba(255, 0, 0, 0.15); color: #ff6666; }
	.status-banner.orange { background: rgba(255, 102, 0, 0.15); color: var(--neon-orange); }
	.status-banner.cyan { background: rgba(0, 255, 255, 0.15); color: var(--neon-cyan); }

	.status-text {
		font-weight: 600;
		text-transform: capitalize;
	}

	.status-date {
		margin-left: auto;
		font-size: 0.75rem;
		opacity: 0.8;
	}

	.endpoint-section {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		margin-bottom: 1.5rem;
	}

	.endpoint {
		padding: 0.875rem;
		background: var(--dark-700);
		border-radius: 8px;
		border: 1px solid var(--dark-600);
	}

	.endpoint-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.5rem;
	}

	.endpoint-type {
		font-size: 0.75rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.endpoint-path {
		font-size: 0.875rem;
		color: #b8b8b8;
		word-break: break-all;
	}

	.endpoint-info {
		font-size: 0.75rem;
		color: #666;
		margin-top: 0.375rem;
	}

	.direction-badge {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 0.5rem;
		color: var(--neon-green);
		font-size: 0.75rem;
	}

	.stats-section, .errors-section, .settings-section {
		margin-bottom: 1.5rem;
	}

	.stats-section h3, .errors-section h3, .settings-section h3 {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--neon-cyan);
		margin-bottom: 0.75rem;
	}

	.stats-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.75rem;
	}

	.stat-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 0.75rem;
		background: var(--dark-700);
		border-radius: 6px;
		text-align: center;
	}

	.stat-card.cyan { color: var(--neon-cyan); }
	.stat-card.yellow { color: var(--neon-yellow); }
	.stat-card.orange { color: var(--neon-orange); }
	.stat-card.gray { color: #666; }

	.stat-value {
		font-size: 1.25rem;
		font-weight: 700;
	}

	.stat-label {
		font-size: 0.6875rem;
		color: #888;
		text-transform: uppercase;
	}

	.size-stats {
		display: flex;
		gap: 1.5rem;
		margin-top: 0.75rem;
		padding-top: 0.75rem;
		border-top: 1px solid var(--dark-600);
	}

	.size-stat {
		display: flex;
		gap: 0.5rem;
	}

	.size-stat .label {
		color: #666;
		font-size: 0.8125rem;
	}

	.size-stat .value {
		color: var(--neon-green);
		font-weight: 600;
		font-size: 0.8125rem;
	}

	.errors-list {
		max-height: 200px;
		overflow-y: auto;
		background: rgba(255, 0, 0, 0.05);
		border-radius: 6px;
		padding: 0.5rem;
	}

	.error-item {
		padding: 0.5rem;
		border-bottom: 1px solid var(--dark-600);
		font-size: 0.75rem;
	}

	.error-item:last-child {
		border-bottom: none;
	}

	.error-time {
		display: block;
		color: #666;
		margin-bottom: 0.25rem;
	}

	.error-path {
		display: block;
		color: var(--neon-orange);
		margin-bottom: 0.25rem;
	}

	.error-message {
		display: block;
		color: #ff6666;
	}

	.settings-list {
		background: var(--dark-700);
		border-radius: 6px;
		padding: 0.75rem;
	}

	.setting-item {
		display: flex;
		justify-content: space-between;
		padding: 0.375rem 0;
		font-size: 0.8125rem;
	}

	.setting-label {
		color: #888;
	}

	.setting-value {
		color: #b8b8b8;
	}

	.btn-primary {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 1rem;
		background: linear-gradient(135deg, var(--neon-green), var(--neon-cyan));
		border: none;
		border-radius: 6px;
		color: var(--dark-900);
		font-size: 0.8125rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-primary:hover {
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.4);
	}

	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	.modal-content {
		background: var(--dark-800);
		border: 1px solid var(--dark-600);
		border-radius: 12px;
		padding: 1.5rem;
		max-width: 400px;
		text-align: center;
	}

	.modal-content h3 {
		font-size: 1.125rem;
		margin-bottom: 0.75rem;
	}

	.modal-content p {
		color: #888;
		font-size: 0.875rem;
		margin-bottom: 1.25rem;
	}

	.modal-actions {
		display: flex;
		justify-content: center;
		gap: 0.75rem;
	}

	.btn-ghost {
		padding: 0.5rem 1rem;
		background: transparent;
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-ghost:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.btn-danger {
		padding: 0.5rem 1rem;
		background: rgba(255, 102, 0, 0.2);
		border: 1px solid var(--neon-orange);
		border-radius: 6px;
		color: var(--neon-orange);
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-danger:hover {
		background: rgba(255, 102, 0, 0.3);
	}

	.text-sm {
		font-size: 0.75rem;
	}

	.animate-spin {
		display: inline-flex;
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	@media (max-width: 900px) {
		.history-view {
			grid-template-columns: 1fr;
			grid-template-rows: 1fr 1fr;
		}

		.stats-grid {
			grid-template-columns: repeat(2, 1fr);
		}
	}
</style>
