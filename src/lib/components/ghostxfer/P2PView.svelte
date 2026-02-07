<script lang="ts">
	import {
		Wifi, WifiOff, Play, Square, Copy, Check, Eye, EyeOff,
		FolderOpen, Users, Globe, Lock, RefreshCw, Loader2,
		AlertTriangle, Server, Link, Unlink
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { open } from '@tauri-apps/plugin-dialog';
	import { p2pStore, connectionsStore } from './stores';
	import { onMount, onDestroy } from 'svelte';

	let serverPort = 2222;
	let sharedPassword = '';
	let rootPath = '';
	let showPassword = false;
	let startingServer = false;
	let stoppingServer = false;
	let error = '';
	let copied = false;

	// Peer connection
	let peerIp = '';
	let peerPort = 2222;
	let peerPassword = '';
	let connecting = false;

	// Status polling interval
	let statusInterval: ReturnType<typeof setInterval>;

	onMount(async () => {
		// Get local IP on mount
		try {
			const ip = await invoke<string>('get_local_ip');
			p2pStore.setLocalIp(ip);
		} catch (e) {
			console.error('Failed to get local IP:', e);
		}

		// Poll status every 2 seconds
		statusInterval = setInterval(async () => {
			try {
				const status = await invoke<{
					server_running: boolean;
					port: number;
					connected_clients: number;
					local_ip: string;
				}>('get_p2p_status');
				p2pStore.updateFromStatus(status);
			} catch (e) {
				console.error('Failed to get P2P status:', e);
			}
		}, 2000);
	});

	onDestroy(() => {
		if (statusInterval) {
			clearInterval(statusInterval);
		}
	});

	async function browseFolder() {
		try {
			const selected = await open({
				directory: true,
				multiple: false,
				title: 'Select folder to share'
			});
			if (selected && typeof selected === 'string') {
				rootPath = selected;
				p2pStore.setRootPath(selected);
			}
		} catch (e) {
			error = String(e);
		}
	}

	async function startServer() {
		if (!rootPath) {
			error = 'Please select a folder to share';
			return;
		}
		if (!sharedPassword) {
			error = 'Please set a shared password';
			return;
		}

		startingServer = true;
		error = '';

		try {
			const info = await invoke<{
				running: boolean;
				port: number;
				root_path: string;
				local_ip: string;
				connected_clients: number;
			}>('start_p2p_server', {
				port: serverPort,
				password: sharedPassword,
				rootPath: rootPath
			});

			p2pStore.setServerRunning(true);
			p2pStore.setLocalIp(info.local_ip);
			p2pStore.setPassword(sharedPassword);
		} catch (e) {
			error = String(e);
		} finally {
			startingServer = false;
		}
	}

	async function stopServer() {
		stoppingServer = true;
		error = '';

		try {
			await invoke('stop_p2p_server');
			p2pStore.setServerRunning(false);
		} catch (e) {
			error = String(e);
		} finally {
			stoppingServer = false;
		}
	}

	async function connectToPeer() {
		if (!peerIp || !peerPassword) {
			error = 'Please enter peer IP and password';
			return;
		}

		connecting = true;
		error = '';

		try {
			// Use existing SFTP connection with peer's embedded server
			await invoke('connect_sftp', {
				request: {
					host: peerIp,
					port: peerPort,
					username: 'ghostxfer',
					password: peerPassword,
					private_key_path: null
				}
			});

			// Add as a connection
			connectionsStore.add({
				id: `p2p-${peerIp}`,
				type: 'sftp',
				host: peerIp,
				port: peerPort,
				username: 'ghostxfer',
				connected: true,
				lastUsed: new Date()
			});

			p2pStore.setPeerIp(peerIp);
			p2pStore.setPeerPort(peerPort);
			p2pStore.setPeerConnected(true);
		} catch (e) {
			error = String(e);
		} finally {
			connecting = false;
		}
	}

	async function disconnectPeer() {
		try {
			await invoke('disconnect');
			connectionsStore.remove(`p2p-${$p2pStore.peerIp}`);
			p2pStore.setPeerConnected(false);
		} catch (e) {
			error = String(e);
		}
	}

	function copyToClipboard(text: string) {
		navigator.clipboard.writeText(text);
		copied = true;
		setTimeout(() => copied = false, 2000);
	}

	function generatePassword() {
		const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789';
		let result = '';
		for (let i = 0; i < 12; i++) {
			result += chars.charAt(Math.floor(Math.random() * chars.length));
		}
		sharedPassword = result;
	}

	$: connectionString = `${$p2pStore.localIp}:${serverPort}`;
</script>

<div class="p2p-view">
	<!-- Header -->
	<div class="view-header glass-panel">
		<div class="header-content">
			<div class="header-title">
				<Wifi size={24} class="neon-text-green" />
				<span>P2P Transfer Mode</span>
			</div>
			<p class="header-desc">Share files directly between two GHOSTXFER clients without a central server</p>
		</div>
	</div>

	{#if error}
		<div class="error-banner">
			<AlertTriangle size={18} />
			<span>{error}</span>
		</div>
	{/if}

	<div class="p2p-grid">
		<!-- Your Server Panel -->
		<div class="server-panel glass-panel">
			<div class="panel-header">
				<div class="panel-title">
					<Server size={18} />
					<span>Your Server</span>
				</div>
				<div class="status-badge" class:running={$p2pStore.serverRunning}>
					{#if $p2pStore.serverRunning}
						<span class="status-dot"></span>
						Running
					{:else}
						<WifiOff size={14} />
						Stopped
					{/if}
				</div>
			</div>

			{#if $p2pStore.serverRunning}
				<!-- Server Running State -->
				<div class="server-info">
					<div class="info-row">
						<span class="info-label">Your IP</span>
						<div class="info-value copyable" on:click={() => copyToClipboard($p2pStore.localIp)}>
							<Globe size={14} />
							<span>{$p2pStore.localIp}</span>
							{#if copied}
								<Check size={14} class="text-green" />
							{:else}
								<Copy size={14} class="copy-icon" />
							{/if}
						</div>
					</div>

					<div class="info-row">
						<span class="info-label">Port</span>
						<div class="info-value">
							<span>{$p2pStore.serverPort}</span>
						</div>
					</div>

					<div class="info-row">
						<span class="info-label">Connected Clients</span>
						<div class="info-value">
							<Users size={14} />
							<span>{$p2pStore.connectedClients}</span>
						</div>
					</div>

					<div class="info-row full">
						<span class="info-label">Share this with your peer:</span>
						<div class="share-box" on:click={() => copyToClipboard(connectionString)}>
							<code>{connectionString}</code>
							{#if copied}
								<Check size={14} class="text-green" />
							{:else}
								<Copy size={14} />
							{/if}
						</div>
					</div>
				</div>

				<button class="btn btn-danger full-width" on:click={stopServer} disabled={stoppingServer}>
					{#if stoppingServer}
						<Loader2 size={18} class="animate-spin" />
						<span>Stopping...</span>
					{:else}
						<Square size={18} />
						<span>Stop Server</span>
					{/if}
				</button>
			{:else}
				<!-- Server Setup State -->
				<div class="server-setup">
					<div class="input-group">
						<label>
							<span class="input-label">Share Folder</span>
							<div class="folder-input">
								<input
									type="text"
									bind:value={rootPath}
									placeholder="Select folder to share..."
									readonly
								/>
								<button class="btn btn-ghost" on:click={browseFolder}>
									<FolderOpen size={18} />
								</button>
							</div>
						</label>
					</div>

					<div class="input-row">
						<div class="input-group">
							<label>
								<span class="input-label">Port</span>
								<input
									type="number"
									bind:value={serverPort}
									min="1024"
									max="65535"
								/>
							</label>
						</div>
					</div>

					<div class="input-group">
						<label>
							<span class="input-label">Shared Password</span>
							<div class="password-input">
								{#if showPassword}
									<input type="text" bind:value={sharedPassword} placeholder="Enter shared password" />
								{:else}
									<input type="password" bind:value={sharedPassword} placeholder="Enter shared password" />
								{/if}
								<button class="btn btn-icon" on:click={() => showPassword = !showPassword}>
									{#if showPassword}
										<EyeOff size={16} />
									{:else}
										<Eye size={16} />
									{/if}
								</button>
								<button class="btn btn-icon" on:click={generatePassword} title="Generate password">
									<RefreshCw size={16} />
								</button>
							</div>
						</label>
					</div>
				</div>

				<button
					class="btn btn-primary full-width"
					on:click={startServer}
					disabled={startingServer || !rootPath || !sharedPassword}
				>
					{#if startingServer}
						<Loader2 size={18} class="animate-spin" />
						<span>Starting...</span>
					{:else}
						<Play size={18} />
						<span>Start Server</span>
					{/if}
				</button>
			{/if}
		</div>

		<!-- Connect to Peer Panel -->
		<div class="peer-panel glass-panel">
			<div class="panel-header">
				<div class="panel-title">
					<Link size={18} />
					<span>Connect to Peer</span>
				</div>
				{#if $p2pStore.peerConnected}
					<div class="status-badge running">
						<span class="status-dot"></span>
						Connected
					</div>
				{/if}
			</div>

			{#if $p2pStore.peerConnected}
				<!-- Connected State -->
				<div class="peer-connected">
					<div class="connected-info">
						<Globe size={32} class="neon-text-cyan" />
						<div class="connected-details">
							<span class="connected-label">Connected to</span>
							<span class="connected-ip">{$p2pStore.peerIp}:{$p2pStore.peerPort}</span>
						</div>
					</div>
					<p class="connected-hint">
						You can now use the <strong>Sync</strong> tab to transfer files.
						Select "Remote (SFTP)" and the peer connection will appear.
					</p>
				</div>

				<button class="btn btn-danger full-width" on:click={disconnectPeer}>
					<Unlink size={18} />
					<span>Disconnect</span>
				</button>
			{:else}
				<!-- Connection Setup -->
				<div class="peer-setup">
					<div class="input-group">
						<label>
							<span class="input-label">Peer IP Address</span>
							<input
								type="text"
								bind:value={peerIp}
								placeholder="192.168.1.100"
							/>
						</label>
					</div>

					<div class="input-group">
						<label>
							<span class="input-label">Port</span>
							<input
								type="number"
								bind:value={peerPort}
								min="1024"
								max="65535"
							/>
						</label>
					</div>

					<div class="input-group">
						<label>
							<span class="input-label">Shared Password</span>
							<input
								type="password"
								bind:value={peerPassword}
								placeholder="Enter peer's password"
							/>
						</label>
					</div>
				</div>

				<button
					class="btn btn-connect full-width"
					on:click={connectToPeer}
					disabled={connecting || !peerIp || !peerPassword}
				>
					{#if connecting}
						<Loader2 size={18} class="animate-spin" />
						<span>Connecting...</span>
					{:else}
						<Link size={18} />
						<span>Connect to Peer</span>
					{/if}
				</button>
			{/if}
		</div>
	</div>

	<!-- Instructions -->
	<div class="instructions glass-panel">
		<h3>How to use P2P Transfer</h3>
		<div class="steps">
			<div class="step">
				<span class="step-num">1</span>
				<div class="step-content">
					<strong>Both users</strong> open GHOSTXFER and go to the P2P tab
				</div>
			</div>
			<div class="step">
				<span class="step-num">2</span>
				<div class="step-content">
					<strong>Agree on a password</strong> - both sides must use the same password
				</div>
			</div>
			<div class="step">
				<span class="step-num">3</span>
				<div class="step-content">
					<strong>Start your server</strong> and share your IP address with your peer
				</div>
			</div>
			<div class="step">
				<span class="step-num">4</span>
				<div class="step-content">
					<strong>Connect to peer</strong> using their IP and the shared password
				</div>
			</div>
			<div class="step">
				<span class="step-num">5</span>
				<div class="step-content">
					<strong>Use Sync tab</strong> to transfer files - select "Remote (SFTP)" for the peer
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	.p2p-view {
		display: flex;
		flex-direction: column;
		height: 100%;
		padding: 1rem;
		gap: 1rem;
		overflow-y: auto;
	}

	.view-header {
		padding: 1.25rem;
	}

	.header-content {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 1.25rem;
		font-weight: 600;
	}

	.header-desc {
		color: #888;
		font-size: 0.875rem;
		margin: 0;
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

	.p2p-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem;
	}

	.server-panel,
	.peer-panel {
		padding: 1.25rem;
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid var(--dark-600);
	}

	.panel-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-weight: 600;
	}

	.status-badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.75rem;
		background: rgba(255, 102, 0, 0.15);
		border: 1px solid var(--neon-orange);
		border-radius: 4px;
		font-size: 0.75rem;
		color: var(--neon-orange);
	}

	.status-badge.running {
		background: rgba(0, 255, 136, 0.15);
		border-color: var(--neon-green);
		color: var(--neon-green);
	}

	.status-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--neon-green);
		animation: pulse 2s infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.server-info {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		flex: 1;
	}

	.info-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.info-row.full {
		flex-direction: column;
		align-items: stretch;
		gap: 0.5rem;
	}

	.info-label {
		font-size: 0.75rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.info-value {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
	}

	.info-value.copyable {
		cursor: pointer;
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		transition: background 0.2s;
	}

	.info-value.copyable:hover {
		background: var(--dark-600);
	}

	.info-value.copyable .copy-icon {
		opacity: 0;
		transition: opacity 0.2s;
	}

	.info-value.copyable:hover .copy-icon {
		opacity: 1;
	}

	.share-box {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		cursor: pointer;
		transition: all 0.2s;
	}

	.share-box:hover {
		border-color: var(--neon-cyan);
		background: var(--dark-600);
	}

	.share-box code {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		color: var(--neon-cyan);
	}

	.server-setup,
	.peer-setup {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		flex: 1;
	}

	.input-group {
		display: flex;
		flex-direction: column;
	}

	.input-group label {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
	}

	.input-label {
		font-size: 0.75rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.input-row {
		display: flex;
		gap: 1rem;
	}

	.input-row .input-group {
		flex: 1;
	}

	input[type="text"],
	input[type="number"],
	input[type="password"] {
		width: 100%;
		padding: 0.625rem 0.75rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #fff;
		font-size: 0.875rem;
		font-family: inherit;
		transition: border-color 0.2s;
	}

	input:focus {
		outline: none;
		border-color: var(--neon-cyan);
	}

	input::placeholder {
		color: #555;
	}

	.folder-input,
	.password-input {
		display: flex;
		gap: 0.5rem;
	}

	.folder-input input,
	.password-input input {
		flex: 1;
	}

	.btn-icon {
		padding: 0.625rem;
		background: var(--dark-600);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-icon:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.full-width {
		width: 100%;
	}

	.btn-connect {
		background: linear-gradient(135deg, var(--neon-cyan), var(--neon-green));
		border: none;
		color: var(--dark-900);
		font-weight: 600;
	}

	.btn-connect:hover {
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.4);
	}

	.btn-connect:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.btn-danger {
		background: rgba(255, 102, 0, 0.2);
		border: 1px solid var(--neon-orange);
		color: var(--neon-orange);
	}

	.btn-danger:hover {
		background: rgba(255, 102, 0, 0.3);
	}

	.peer-connected {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		flex: 1;
		justify-content: center;
	}

	.connected-info {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1rem;
		background: var(--dark-700);
		border-radius: 8px;
	}

	.connected-details {
		display: flex;
		flex-direction: column;
	}

	.connected-label {
		font-size: 0.75rem;
		color: #888;
	}

	.connected-ip {
		font-size: 1.125rem;
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.connected-hint {
		font-size: 0.8125rem;
		color: #888;
		line-height: 1.5;
		margin: 0;
	}

	.connected-hint strong {
		color: var(--neon-green);
	}

	.instructions {
		padding: 1.25rem;
	}

	.instructions h3 {
		font-size: 0.875rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin: 0 0 1rem 0;
	}

	.steps {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.step {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
	}

	.step-num {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: var(--neon-cyan);
		color: var(--dark-900);
		border-radius: 50%;
		font-size: 0.75rem;
		font-weight: 700;
		flex-shrink: 0;
	}

	.step-content {
		font-size: 0.875rem;
		color: #aaa;
		line-height: 1.5;
		padding-top: 2px;
	}

	.step-content strong {
		color: #fff;
	}

	.text-green {
		color: var(--neon-green);
	}
</style>
