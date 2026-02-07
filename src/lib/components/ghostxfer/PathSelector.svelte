<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import {
		Folder, FolderOpen, Server, Globe, Lock, Wifi, WifiOff,
		X, ChevronDown, HardDrive, Loader2, Check, AlertTriangle
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { connectionsStore } from './stores';

	export let label = 'Path';
	export let labelColor: 'cyan' | 'magenta' | 'green' = 'cyan';
	export let path = '';
	export let disabled = false;
	export let connectionId: string | null = null;

	const dispatch = createEventDispatcher();

	// Connection state
	type LocationType = 'local' | 'sftp' | 'ftp' | 'scp';
	let locationType: LocationType = 'local';
	let showDropdown = false;
	let showConnectionForm = false;

	// Connection form fields
	let host = '';
	let port = 22;
	let username = '';
	let password = '';
	let privateKeyPath = '';
	let usePrivateKey = false;
	let connecting = false;
	let connectionError = '';
	let isConnected = false;

	const locationOptions: { type: LocationType; label: string; icon: any; port: number }[] = [
		{ type: 'local', label: 'Local', icon: HardDrive, port: 0 },
		{ type: 'sftp', label: 'SFTP', icon: Lock, port: 22 },
		{ type: 'scp', label: 'SCP', icon: Lock, port: 22 },
		{ type: 'ftp', label: 'FTP', icon: Globe, port: 21 },
	];

	function selectLocationType(opt: typeof locationOptions[0]) {
		locationType = opt.type;
		port = opt.port;
		showDropdown = false;

		if (opt.type !== 'local') {
			showConnectionForm = true;
			isConnected = false;
			connectionId = null;
		} else {
			showConnectionForm = false;
			isConnected = false;
			connectionId = null;
		}

		dispatch('typeChange', { type: locationType });
	}

	async function browseLocal() {
		if (disabled) return;
		try {
			const folder: string | null = await invoke('browse_folder');
			if (folder) {
				path = folder;
				dispatch('change', { path, connectionId: null, type: 'local' });
			}
		} catch (e) {
			console.error('Browse failed:', e);
		}
	}

	async function connectRemote() {
		if (!host || !username) {
			connectionError = 'Host and username are required';
			return;
		}

		connecting = true;
		connectionError = '';

		try {
			const connId = await invoke('connect_sftp', {
				request: {
					host,
					port,
					username,
					password: usePrivateKey ? null : password,
					private_key_path: usePrivateKey ? privateKeyPath : null
				}
			}) as string;

			connectionId = connId;
			isConnected = true;
			showConnectionForm = false;

			// Store the connection
			connectionsStore.add({
				id: connId,
				type: locationType,
				host,
				port,
				username,
				connected: true
			});

			// Set default remote path
			if (!path) {
				path = '/';
			}

			dispatch('connected', { connectionId: connId, type: locationType, host, path });
			dispatch('change', { path, connectionId: connId, type: locationType });
		} catch (e) {
			connectionError = String(e);
		} finally {
			connecting = false;
		}
	}

	async function disconnect() {
		if (connectionId) {
			try {
				await invoke('disconnect', { connectionId });
			} catch (e) {
				console.error('Disconnect failed:', e);
			}
			connectionsStore.remove(connectionId);
		}
		connectionId = null;
		isConnected = false;
		showConnectionForm = true;
		dispatch('disconnected');
	}

	function handlePathChange() {
		dispatch('change', {
			path,
			connectionId: isConnected ? connectionId : null,
			type: locationType
		});
	}

	function closeDropdown(e: MouseEvent) {
		const target = e.target as HTMLElement;
		if (!target.closest('.location-dropdown')) {
			showDropdown = false;
		}
	}

	$: currentOption = locationOptions.find(o => o.type === locationType) || locationOptions[0];
</script>

<svelte:window on:click={closeDropdown} />

<div class="path-selector">
	<label class="path-label {labelColor}">
		<Folder size={16} />
		{label}
		{#if isConnected}
			<span class="connected-badge">
				<Wifi size={12} />
				{host}
			</span>
		{/if}
	</label>

	<div class="selector-row">
		<!-- Location Type Dropdown -->
		<div class="location-dropdown">
			<button
				class="dropdown-trigger"
				class:connected={isConnected}
				on:click|stopPropagation={() => showDropdown = !showDropdown}
				{disabled}
			>
				<svelte:component this={currentOption.icon} size={16} />
				<span>{currentOption.label}</span>
				<span class="chevron" class:open={showDropdown}>
					<ChevronDown size={14} />
				</span>
			</button>

			{#if showDropdown}
				<div class="dropdown-menu">
					{#each locationOptions as opt}
						<button
							class="dropdown-item"
							class:active={locationType === opt.type}
							on:click|stopPropagation={() => selectLocationType(opt)}
						>
							<svelte:component this={opt.icon} size={16} />
							<span>{opt.label}</span>
							{#if locationType === opt.type}
								<Check size={14} class="check-icon" />
							{/if}
						</button>
					{/each}
				</div>
			{/if}
		</div>

		<!-- Path Input -->
		<div class="path-input-wrapper">
			<input
				type="text"
				class="input-field"
				placeholder={locationType === 'local' ? 'Select or enter path...' : 'Remote path (e.g., /home/user)'}
				bind:value={path}
				on:input={handlePathChange}
				{disabled}
			/>
		</div>

		<!-- Browse/Connect Button -->
		{#if locationType === 'local'}
			<button class="btn btn-ghost" on:click={browseLocal} {disabled}>
				<FolderOpen size={16} />
			</button>
		{:else if isConnected}
			<button class="btn btn-danger-ghost" on:click={disconnect} title="Disconnect">
				<WifiOff size={16} />
			</button>
		{:else}
			<button class="btn btn-ghost" on:click={() => showConnectionForm = true} title="Configure connection">
				<Server size={16} />
			</button>
		{/if}
	</div>

	<!-- Connection Form (inline expandable) -->
	{#if showConnectionForm && locationType !== 'local'}
		<div class="connection-form">
			<div class="form-header">
				<span class="form-title">
					<Server size={16} />
					{locationType.toUpperCase()} Connection
				</span>
				<button class="close-btn" on:click={() => showConnectionForm = false}>
					<X size={16} />
				</button>
			</div>

			<div class="form-grid">
				<div class="form-group host-field">
					<label for="host-{label}">Host</label>
					<input
						id="host-{label}"
						type="text"
						class="input-field"
						placeholder="hostname or IP address"
						bind:value={host}
					/>
				</div>

				<div class="form-group port-field">
					<label for="port-{label}">Port</label>
					<input
						id="port-{label}"
						type="number"
						class="input-field"
						bind:value={port}
					/>
				</div>

				<div class="form-group">
					<label for="user-{label}">Username</label>
					<input
						id="user-{label}"
						type="text"
						class="input-field"
						placeholder="username"
						bind:value={username}
					/>
				</div>

				{#if locationType === 'sftp' || locationType === 'scp'}
					<div class="form-group auth-toggle">
						<label class="checkbox-label">
							<input type="checkbox" bind:checked={usePrivateKey} />
							<span>Use private key</span>
						</label>
					</div>
				{/if}

				{#if usePrivateKey && (locationType === 'sftp' || locationType === 'scp')}
					<div class="form-group full-width">
						<label for="key-{label}">Private Key Path</label>
						<input
							id="key-{label}"
							type="text"
							class="input-field"
							placeholder="~/.ssh/id_rsa"
							bind:value={privateKeyPath}
						/>
					</div>
					<div class="form-group full-width">
						<label for="pass-{label}">Passphrase (optional)</label>
						<input
							id="pass-{label}"
							type="password"
							class="input-field"
							placeholder="key passphrase"
							bind:value={password}
						/>
					</div>
				{:else}
					<div class="form-group full-width">
						<label for="pwd-{label}">Password</label>
						<input
							id="pwd-{label}"
							type="password"
							class="input-field"
							placeholder="password"
							bind:value={password}
						/>
					</div>
				{/if}
			</div>

			{#if connectionError}
				<div class="error-message">
					<AlertTriangle size={14} />
					<span>{connectionError}</span>
				</div>
			{/if}

			<div class="form-actions">
				<button class="btn btn-ghost" on:click={() => showConnectionForm = false}>
					Cancel
				</button>
				<button
					class="btn btn-primary"
					on:click={connectRemote}
					disabled={connecting || !host || !username}
				>
					{#if connecting}
						<Loader2 size={16} class="animate-spin" />
						<span>Connecting...</span>
					{:else}
						<Wifi size={16} />
						<span>Connect</span>
					{/if}
				</button>
			</div>
		</div>
	{/if}
</div>

<style>
	.path-selector {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.path-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.1em;
	}

	.path-label.cyan {
		color: var(--neon-cyan);
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
	}

	.path-label.magenta {
		color: var(--neon-magenta);
		text-shadow: 0 0 10px rgba(255, 0, 255, 0.5);
	}

	.path-label.green {
		color: var(--neon-green);
		text-shadow: 0 0 10px rgba(0, 255, 136, 0.5);
	}

	.connected-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.125rem 0.5rem;
		background: rgba(0, 255, 136, 0.2);
		border: 1px solid var(--neon-green);
		border-radius: 4px;
		font-size: 0.625rem;
		color: var(--neon-green);
		margin-left: 0.5rem;
	}

	.selector-row {
		display: flex;
		gap: 0.5rem;
	}

	/* Dropdown */
	.location-dropdown {
		position: relative;
	}

	.dropdown-trigger {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #b8b8b8;
		font-family: inherit;
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.2s ease;
		min-width: 100px;
	}

	.dropdown-trigger:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.dropdown-trigger.connected {
		border-color: var(--neon-green);
		color: var(--neon-green);
		background: rgba(0, 255, 136, 0.1);
	}

	.chevron {
		display: flex;
		align-items: center;
		margin-left: auto;
		transition: transform 0.2s ease;
	}

	.chevron.open {
		transform: rotate(180deg);
	}

	.dropdown-menu {
		position: absolute;
		top: 100%;
		left: 0;
		margin-top: 4px;
		min-width: 140px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		box-shadow: 0 10px 40px rgba(0, 0, 0, 0.5);
		z-index: 50;
		overflow: hidden;
	}

	.dropdown-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.625rem 0.75rem;
		background: transparent;
		border: none;
		color: #b8b8b8;
		font-family: inherit;
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.dropdown-item:hover {
		background: rgba(0, 255, 255, 0.1);
		color: var(--neon-cyan);
	}

	.dropdown-item.active {
		color: var(--neon-cyan);
	}

	.check-icon {
		margin-left: auto;
		color: var(--neon-green);
	}

	/* Path Input */
	.path-input-wrapper {
		flex: 1;
	}

	/* Connection Form */
	.connection-form {
		margin-top: 0.5rem;
		padding: 1rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 8px;
		animation: slideDown 0.2s ease;
	}

	@keyframes slideDown {
		from {
			opacity: 0;
			transform: translateY(-10px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.form-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid var(--dark-500);
	}

	.form-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: #666;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.close-btn:hover {
		background: var(--dark-600);
		color: #fff;
	}

	.form-grid {
		display: grid;
		grid-template-columns: 1fr 100px;
		gap: 0.75rem;
	}

	.form-group {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.form-group.full-width,
	.form-group.auth-toggle {
		grid-column: 1 / -1;
	}

	.form-group label {
		font-size: 0.6875rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.host-field {
		grid-column: 1;
	}

	.port-field {
		grid-column: 2;
	}

	.checkbox-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: #b8b8b8;
		cursor: pointer;
		text-transform: none;
		letter-spacing: normal;
	}

	.checkbox-label input {
		width: 14px;
		height: 14px;
		accent-color: var(--neon-cyan);
	}

	.error-message {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-top: 0.75rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 102, 0, 0.15);
		border: 1px solid var(--neon-orange);
		border-radius: 4px;
		color: var(--neon-orange);
		font-size: 0.75rem;
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-top: 1rem;
		padding-top: 0.75rem;
		border-top: 1px solid var(--dark-500);
	}

	.btn-danger-ghost {
		background: transparent;
		border: 1px solid var(--neon-orange);
		color: var(--neon-orange);
	}

	.btn-danger-ghost:hover {
		background: rgba(255, 102, 0, 0.15);
	}
</style>
