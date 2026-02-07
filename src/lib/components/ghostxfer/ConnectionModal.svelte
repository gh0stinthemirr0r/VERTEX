<script lang="ts">
	import { createEventDispatcher, onMount } from 'svelte';
	import { X, Server, Key, User, Lock, Loader2, Check, AlertTriangle, Save } from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import type { SavedSession } from './stores';

	export let side: 'left' | 'right' = 'left';
	export let prefillSession: SavedSession | null = null;

	const dispatch = createEventDispatcher();

	let connectionType = 'sftp';
	let host = '';
	let port = 22;
	let username = '';
	let password = '';
	let privateKeyPath = '';
	let usePrivateKey = false;
	let saveSession = false;
	let sessionName = '';

	let connecting = false;
	let error = '';
	let success = false;

	onMount(() => {
		if (prefillSession) {
			connectionType = prefillSession.protocol;
			host = prefillSession.host;
			port = prefillSession.port;
			username = prefillSession.username;
			privateKeyPath = prefillSession.private_key_path || '';
			usePrivateKey = !!prefillSession.private_key_path;
			sessionName = prefillSession.name;
		}
	});

	async function connect() {
		if (!host || !username) {
			error = 'Host and username are required';
			return;
		}

		connecting = true;
		error = '';

		try {
			// Save session if checkbox is checked
			if (saveSession && sessionName) {
				await invoke('save_session', {
					request: {
						name: sessionName,
						protocol: connectionType,
						host,
						port,
						username,
						default_remote_path: null,
						private_key_path: usePrivateKey ? privateKeyPath : null
					}
				});
			}

			// Dispatch connect event instead of connecting directly
			// This allows the parent component to handle the connection
			dispatch('connect', {
				protocol: connectionType,
				host,
				port,
				username,
				password: usePrivateKey ? null : password,
				privateKeyPath: usePrivateKey ? privateKeyPath : null
			});

			success = true;
			setTimeout(() => dispatch('close'), 1500);
		} catch (e) {
			error = String(e);
			connecting = false;
		}
	}

	function close() {
		dispatch('close');
	}
</script>

<div class="modal-overlay" on:click|self={close}>
	<div class="modal-content glass-panel">
		<div class="modal-header">
			<div class="header-title">
				<Server size={20} class="neon-text-magenta" />
				<span>Remote Connection</span>
			</div>
			<button class="close-btn" on:click={close}>
				<X size={20} />
			</button>
		</div>

		{#if success}
			<div class="success-state">
				<div class="success-icon">
					<Check size={48} />
				</div>
				<h3>Connected Successfully!</h3>
				<p>Ready to browse remote files</p>
			</div>
		{:else}
			<div class="modal-body">
				<!-- Connection Type -->
				<div class="form-group">
					<label>Protocol</label>
					<div class="protocol-buttons">
						<button
							class="protocol-btn"
							class:active={connectionType === 'sftp'}
							on:click={() => { connectionType = 'sftp'; port = 22; }}
						>
							<Lock size={16} />
							SFTP
						</button>
						<button
							class="protocol-btn"
							class:active={connectionType === 'ftp'}
							on:click={() => { connectionType = 'ftp'; port = 21; }}
						>
							<Server size={16} />
							FTP
						</button>
					</div>
				</div>

				<!-- Host & Port -->
				<div class="form-row">
					<div class="form-group flex-1">
						<label>Host</label>
						<input
							type="text"
							class="input-field"
							placeholder="hostname or IP"
							bind:value={host}
						/>
					</div>
					<div class="form-group port-field">
						<label>Port</label>
						<input
							type="number"
							class="input-field"
							bind:value={port}
						/>
					</div>
				</div>

				<!-- Username -->
				<div class="form-group">
					<label>Username</label>
					<div class="input-with-icon">
						<User size={16} />
						<input
							type="text"
							class="input-field"
							placeholder="username"
							bind:value={username}
						/>
					</div>
				</div>

				<!-- Auth Method -->
				{#if connectionType === 'sftp'}
					<div class="form-group">
						<label class="checkbox-label">
							<input type="checkbox" bind:checked={usePrivateKey} />
							<span>Use private key authentication</span>
						</label>
					</div>
				{/if}

				{#if usePrivateKey && connectionType === 'sftp'}
					<div class="form-group">
						<label>Private Key Path</label>
						<div class="input-with-icon">
							<Key size={16} />
							<input
								type="text"
								class="input-field"
								placeholder="~/.ssh/id_rsa"
								bind:value={privateKeyPath}
							/>
						</div>
					</div>

					<div class="form-group">
						<label>Key Passphrase (optional)</label>
						<div class="input-with-icon">
							<Lock size={16} />
							<input
								type="password"
								class="input-field"
								placeholder="passphrase"
								bind:value={password}
							/>
						</div>
					</div>
				{:else}
					<div class="form-group">
						<label>Password</label>
						<div class="input-with-icon">
							<Lock size={16} />
							<input
								type="password"
								class="input-field"
								placeholder="password"
								bind:value={password}
							/>
						</div>
					</div>
				{/if}

				<!-- Save Session Option -->
				{#if !prefillSession}
					<div class="form-group save-session-group">
						<label class="checkbox-label">
							<input type="checkbox" bind:checked={saveSession} />
							<Save size={14} />
							<span>Save this session for quick reconnect</span>
						</label>
						{#if saveSession}
							<input
								type="text"
								class="input-field session-name-input"
								placeholder="Session name (e.g., My Server)"
								bind:value={sessionName}
							/>
						{/if}
					</div>
				{/if}

				{#if error}
					<div class="error-message">
						<AlertTriangle size={16} />
						<span>{error}</span>
					</div>
				{/if}
			</div>

			<div class="modal-footer">
				<button class="btn btn-ghost" on:click={close}>Cancel</button>
				<button
					class="btn btn-primary"
					on:click={connect}
					disabled={connecting || !host || !username}
				>
					{#if connecting}
						<Loader2 size={16} class="animate-spin" />
						<span>Connecting...</span>
					{:else}
						<Server size={16} />
						<span>Connect</span>
					{/if}
				</button>
			</div>
		{/if}
	</div>
</div>

<style>
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 100;
		animation: fadeIn 0.2s ease;
	}

	@keyframes fadeIn {
		from { opacity: 0; }
		to { opacity: 1; }
	}

	.modal-content {
		width: 100%;
		max-width: 480px;
		animation: slideUp 0.3s ease;
	}

	@keyframes slideUp {
		from {
			opacity: 0;
			transform: translateY(20px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.25rem;
		border-bottom: 1px solid var(--dark-600);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 1.125rem;
		font-weight: 600;
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: var(--dark-600);
		color: #fff;
	}

	.modal-body {
		padding: 1.25rem;
	}

	.form-group {
		margin-bottom: 1rem;
	}

	.form-group label {
		display: block;
		font-size: 0.75rem;
		font-weight: 500;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.375rem;
	}

	.form-row {
		display: flex;
		gap: 0.75rem;
	}

	.flex-1 {
		flex: 1;
	}

	.port-field {
		width: 100px;
	}

	.input-with-icon {
		position: relative;
		display: flex;
		align-items: center;
	}

	.input-with-icon > :global(svg) {
		position: absolute;
		left: 0.75rem;
		color: #666;
	}

	.input-with-icon .input-field {
		padding-left: 2.5rem;
	}

	.protocol-buttons {
		display: flex;
		gap: 0.5rem;
	}

	.protocol-btn {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 0.625rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		font-family: inherit;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.protocol-btn:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.protocol-btn.active {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
		background: rgba(0, 255, 255, 0.1);
	}

	.checkbox-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		color: #b8b8b8;
		cursor: pointer;
	}

	.checkbox-label input {
		width: 16px;
		height: 16px;
		accent-color: var(--neon-cyan);
	}

	.error-message {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem;
		background: rgba(255, 102, 0, 0.15);
		border: 1px solid var(--neon-orange);
		border-radius: 6px;
		color: var(--neon-orange);
		font-size: 0.8125rem;
	}

	.modal-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.75rem;
		padding: 1rem 1.25rem;
		border-top: 1px solid var(--dark-600);
	}

	.success-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 3rem;
		gap: 1rem;
		text-align: center;
	}

	.success-icon {
		width: 80px;
		height: 80px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 255, 136, 0.2);
		border-radius: 50%;
		color: var(--neon-green);
		animation: pulse-glow 1s ease-in-out infinite;
	}

	.success-state h3 {
		font-size: 1.25rem;
		color: var(--neon-green);
	}

	.success-state p {
		color: #888;
	}

	.save-session-group {
		padding-top: 0.5rem;
		border-top: 1px solid var(--dark-600);
		margin-top: 0.5rem;
	}

	.save-session-group .checkbox-label {
		gap: 0.375rem;
	}

	.session-name-input {
		margin-top: 0.5rem;
	}
</style>
