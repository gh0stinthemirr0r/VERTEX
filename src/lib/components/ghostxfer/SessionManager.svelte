<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import {
		Server, Trash2, Edit3, Play, Plus, X, Key, Folder,
		Loader2, AlertCircle, Clock, Check
	} from 'lucide-svelte';
	import { savedSessionsStore, type SavedSession } from './stores';
	import { createEventDispatcher } from 'svelte';

	const dispatch = createEventDispatcher();

	export let compact = false;

	let sessions: SavedSession[] = [];
	let loading = false;
	let error = '';
	let showNewSessionForm = false;
	let editingSession: SavedSession | null = null;

	// Form fields
	let formName = '';
	let formProtocol: 'sftp' | 'ftp' = 'sftp';
	let formHost = '';
	let formPort = 22;
	let formUsername = '';
	let formDefaultPath = '';
	let formKeyPath = '';

	$: sessions = $savedSessionsStore.sessions;

	onMount(async () => {
		await loadSessions();
	});

	async function loadSessions() {
		loading = true;
		error = '';
		try {
			const result = await invoke<SavedSession[]>('get_saved_sessions');
			savedSessionsStore.setSessions(result);
		} catch (e) {
			error = String(e);
			savedSessionsStore.setError(String(e));
		} finally {
			loading = false;
		}
	}

	function resetForm() {
		formName = '';
		formProtocol = 'sftp';
		formHost = '';
		formPort = 22;
		formUsername = '';
		formDefaultPath = '';
		formKeyPath = '';
		editingSession = null;
	}

	function openNewSessionForm() {
		resetForm();
		showNewSessionForm = true;
	}

	function openEditSession(session: SavedSession) {
		formName = session.name;
		formProtocol = session.protocol as 'sftp' | 'ftp';
		formHost = session.host;
		formPort = session.port;
		formUsername = session.username;
		formDefaultPath = session.default_remote_path || '';
		formKeyPath = session.private_key_path || '';
		editingSession = session;
		showNewSessionForm = true;
	}

	async function saveSession() {
		if (!formName || !formHost || !formUsername) {
			error = 'Name, host, and username are required';
			return;
		}

		loading = true;
		error = '';

		try {
			if (editingSession) {
				// Update existing session
				const updated: SavedSession = {
					...editingSession,
					name: formName,
					protocol: formProtocol,
					host: formHost,
					port: formPort,
					username: formUsername,
					default_remote_path: formDefaultPath || null,
					private_key_path: formKeyPath || null,
				};
				await invoke('update_saved_session', { session: updated });
				savedSessionsStore.updateSession(editingSession.id, updated);
			} else {
				// Create new session
				const id = await invoke<string>('save_session', {
					request: {
						name: formName,
						protocol: formProtocol,
						host: formHost,
						port: formPort,
						username: formUsername,
						default_remote_path: formDefaultPath || null,
						private_key_path: formKeyPath || null,
					}
				});
				await loadSessions();
			}
			showNewSessionForm = false;
			resetForm();
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	async function deleteSession(session: SavedSession) {
		if (!confirm(`Delete session "${session.name}"?`)) return;

		try {
			await invoke('delete_saved_session', { id: session.id });
			savedSessionsStore.removeSession(session.id);
		} catch (e) {
			error = String(e);
		}
	}

	async function connectToSession(session: SavedSession) {
		dispatch('connect', {
			session,
			requirePassword: true
		});

		// Update last connected timestamp
		try {
			await invoke('update_session_last_connected', { id: session.id });
			savedSessionsStore.updateSession(session.id, {
				last_connected_at: new Date().toISOString()
			});
		} catch (e) {
			console.error('Failed to update last connected:', e);
		}
	}

	function formatLastConnected(dateStr: string | null): string {
		if (!dateStr) return 'Never';
		const date = new Date(dateStr);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffMins = Math.floor(diffMs / 60000);
		const diffHours = Math.floor(diffMs / 3600000);
		const diffDays = Math.floor(diffMs / 86400000);

		if (diffMins < 1) return 'Just now';
		if (diffMins < 60) return `${diffMins}m ago`;
		if (diffHours < 24) return `${diffHours}h ago`;
		if (diffDays < 7) return `${diffDays}d ago`;
		return date.toLocaleDateString();
	}
</script>

<div class="session-manager" class:compact>
	<div class="header">
		<h3>
			<Server size={18} />
			Saved Sessions
		</h3>
		<button class="btn-icon" on:click={openNewSessionForm} title="New Session">
			<Plus size={18} />
		</button>
	</div>

	{#if error}
		<div class="error-banner">
			<AlertCircle size={16} />
			<span>{error}</span>
			<button on:click={() => error = ''}>
				<X size={14} />
			</button>
		</div>
	{/if}

	{#if loading && !showNewSessionForm}
		<div class="loading">
			<Loader2 size={20} class="spin" />
			<span>Loading sessions...</span>
		</div>
	{:else if sessions.length === 0 && !showNewSessionForm}
		<div class="empty-state">
			<Server size={32} />
			<p>No saved sessions</p>
			<button class="btn-primary" on:click={openNewSessionForm}>
				<Plus size={16} />
				Add Session
			</button>
		</div>
	{:else if !showNewSessionForm}
		<div class="session-list">
			{#each sessions as session (session.id)}
				<div class="session-item">
					<div class="session-icon" class:sftp={session.protocol === 'sftp'} class:ftp={session.protocol === 'ftp'}>
						<Server size={16} />
					</div>
					<div class="session-info">
						<div class="session-name">{session.name}</div>
						<div class="session-details">
							<span class="protocol">{session.protocol.toUpperCase()}</span>
							<span class="host">{session.username}@{session.host}:{session.port}</span>
						</div>
						{#if session.last_connected_at}
							<div class="last-connected">
								<Clock size={12} />
								{formatLastConnected(session.last_connected_at)}
							</div>
						{/if}
					</div>
					<div class="session-actions">
						<button class="btn-connect" on:click={() => connectToSession(session)} title="Connect">
							<Play size={14} />
						</button>
						<button class="btn-icon-sm" on:click={() => openEditSession(session)} title="Edit">
							<Edit3 size={14} />
						</button>
						<button class="btn-icon-sm danger" on:click={() => deleteSession(session)} title="Delete">
							<Trash2 size={14} />
						</button>
					</div>
				</div>
			{/each}
		</div>
	{/if}

	{#if showNewSessionForm}
		<div class="session-form">
			<div class="form-header">
				<h4>{editingSession ? 'Edit Session' : 'New Session'}</h4>
				<button class="btn-icon" on:click={() => { showNewSessionForm = false; resetForm(); }}>
					<X size={18} />
				</button>
			</div>

			<div class="form-group">
				<label for="session-name">Session Name</label>
				<input
					id="session-name"
					type="text"
					bind:value={formName}
					placeholder="My Server"
				/>
			</div>

			<div class="form-row">
				<div class="form-group">
					<label for="protocol">Protocol</label>
					<select id="protocol" bind:value={formProtocol} on:change={() => formPort = formProtocol === 'sftp' ? 22 : 21}>
						<option value="sftp">SFTP</option>
						<option value="ftp">FTP</option>
					</select>
				</div>
				<div class="form-group">
					<label for="port">Port</label>
					<input
						id="port"
						type="number"
						bind:value={formPort}
						min="1"
						max="65535"
					/>
				</div>
			</div>

			<div class="form-group">
				<label for="host">Host</label>
				<input
					id="host"
					type="text"
					bind:value={formHost}
					placeholder="example.com or 192.168.1.1"
				/>
			</div>

			<div class="form-group">
				<label for="username">Username</label>
				<input
					id="username"
					type="text"
					bind:value={formUsername}
					placeholder="user"
				/>
			</div>

			<div class="form-group">
				<label for="default-path">
					<Folder size={14} />
					Default Remote Path (optional)
				</label>
				<input
					id="default-path"
					type="text"
					bind:value={formDefaultPath}
					placeholder="/var/www/html"
				/>
			</div>

			{#if formProtocol === 'sftp'}
				<div class="form-group">
					<label for="key-path">
						<Key size={14} />
						Private Key Path (optional)
					</label>
					<input
						id="key-path"
						type="text"
						bind:value={formKeyPath}
						placeholder="C:\Users\you\.ssh\id_rsa"
					/>
				</div>
			{/if}

			<div class="form-actions">
				<button class="btn-secondary" on:click={() => { showNewSessionForm = false; resetForm(); }}>
					Cancel
				</button>
				<button class="btn-primary" on:click={saveSession} disabled={loading}>
					{#if loading}
						<Loader2 size={16} class="spin" />
					{:else}
						<Check size={16} />
					{/if}
					{editingSession ? 'Update' : 'Save'}
				</button>
			</div>
		</div>
	{/if}
</div>

<style>
	.session-manager {
		display: flex;
		flex-direction: column;
		background: rgba(26, 26, 37, 0.95);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		overflow: hidden;
	}

	.session-manager.compact {
		max-height: 400px;
	}

	.header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(18, 18, 26, 0.8);
		border-bottom: 1px solid var(--dark-600);
	}

	.header h3 {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--neon-cyan);
		margin: 0;
	}

	.error-banner {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(255, 0, 0, 0.15);
		border-bottom: 1px solid rgba(255, 0, 0, 0.3);
		color: #ff6666;
		font-size: 0.8125rem;
	}

	.error-banner button {
		margin-left: auto;
		background: none;
		border: none;
		color: inherit;
		cursor: pointer;
		padding: 0.25rem;
	}

	.loading, .empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 2rem;
		color: #888;
		gap: 0.75rem;
	}

	.empty-state p {
		margin: 0;
		font-size: 0.875rem;
	}

	:global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.session-list {
		display: flex;
		flex-direction: column;
		overflow-y: auto;
		max-height: 300px;
	}

	.session-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		border-bottom: 1px solid var(--dark-600);
		transition: background 0.2s ease;
	}

	.session-item:hover {
		background: rgba(0, 255, 255, 0.05);
	}

	.session-icon {
		width: 32px;
		height: 32px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 6px;
		flex-shrink: 0;
	}

	.session-icon.sftp {
		background: rgba(0, 255, 255, 0.15);
		color: var(--neon-cyan);
	}

	.session-icon.ftp {
		background: rgba(255, 200, 0, 0.15);
		color: var(--neon-yellow);
	}

	.session-info {
		flex: 1;
		min-width: 0;
	}

	.session-name {
		font-weight: 600;
		color: #fff;
		font-size: 0.875rem;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.session-details {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
		color: #888;
		margin-top: 0.125rem;
	}

	.protocol {
		padding: 0.125rem 0.375rem;
		background: var(--dark-600);
		border-radius: 3px;
		font-weight: 500;
	}

	.host {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.last-connected {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.6875rem;
		color: #666;
		margin-top: 0.25rem;
	}

	.session-actions {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}

	.btn-connect {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(0, 255, 136, 0.2);
		border: 1px solid var(--neon-green);
		border-radius: 4px;
		color: var(--neon-green);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-connect:hover {
		background: rgba(0, 255, 136, 0.3);
		box-shadow: 0 0 8px rgba(0, 255, 136, 0.3);
	}

	.btn-icon, .btn-icon-sm {
		display: flex;
		align-items: center;
		justify-content: center;
		background: transparent;
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-icon {
		width: 32px;
		height: 32px;
	}

	.btn-icon-sm {
		width: 26px;
		height: 26px;
	}

	.btn-icon:hover, .btn-icon-sm:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
		background: rgba(0, 255, 255, 0.1);
	}

	.btn-icon-sm.danger:hover {
		color: #ff6666;
		border-color: #ff6666;
		background: rgba(255, 0, 0, 0.1);
	}

	/* Form Styles */
	.session-form {
		padding: 1rem;
	}

	.form-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 1rem;
	}

	.form-header h4 {
		font-size: 0.9375rem;
		font-weight: 600;
		color: #fff;
		margin: 0;
	}

	.form-group {
		margin-bottom: 0.875rem;
	}

	.form-group label {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
		color: #888;
		margin-bottom: 0.375rem;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.form-group input, .form-group select {
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: var(--dark-800);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #fff;
		font-family: inherit;
		font-size: 0.875rem;
		transition: border-color 0.2s ease;
	}

	.form-group input:focus, .form-group select:focus {
		outline: none;
		border-color: var(--neon-cyan);
	}

	.form-group input::placeholder {
		color: #555;
	}

	.form-row {
		display: grid;
		grid-template-columns: 1fr 100px;
		gap: 0.75rem;
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.btn-primary, .btn-secondary {
		display: flex;
		align-items: center;
		gap: 0.375rem;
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

	.btn-primary:hover:not(:disabled) {
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.4);
	}

	.btn-primary:disabled {
		opacity: 0.6;
		cursor: not-allowed;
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
