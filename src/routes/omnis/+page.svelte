<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { fade, fly } from 'svelte/transition';
	import OmnisShell from './components/OmnisShell.svelte';
	import type { OmnisSession } from '$lib/types/omnis';
	import { ghostFocusSessionService } from '$lib/services/ghost/database';
	import type { FocusedSessionInfo } from '$lib/services/ghost/types';
	import {
		Eye,
		Activity,
		AlertTriangle,
		Wifi,
		WifiOff,
		Zap,
		Target
	} from 'lucide-svelte';

	// Types
	interface FirewallEntry {
		id: string;
		hostname: string;
		host: string;
		model?: string;
	}

	interface ApiResponse<T> {
		success: boolean;
		data?: T;
		error?: string;
	}

	// Backend returns snake_case, we need to map to camelCase
	interface OmnisSessionInfo {
		id: string;
		firewall_target: {
			connection_id: string;
			host: string;
			display_name: string;
			model?: string;
			serial_number?: string;
			pan_os_version?: string;
		};
		active_scenario: string;
		api_channel_status: string;
		ssh_channel_status: string;
		started_at: string;
		uptime_seconds: number;
		warnings: any[];
		active_loops: string[];
	}

	// State
	let session: OmnisSession | null = $state(null);
	let isConnecting = $state(false);
	let connectionError = $state<string | null>(null);
	let showWelcome = $state(true);
	let isLoading = $state(true);
	let sessionPollInterval: ReturnType<typeof setInterval> | null = null;

	// Connection info
	let selectedFirewall = $state<string | null>(null);
	let availableFirewalls = $state<Array<{ id: string; name: string; host: string; model?: string }>>([]);

	// Focused SSH session from GhostSSH
	let focusedSshSession = $state<FocusedSessionInfo | null>(null);

	// Convert backend session info to frontend format
	function mapSessionInfo(info: OmnisSessionInfo): OmnisSession {
		return {
			id: info.id,
			firewallTarget: {
				connectionId: info.firewall_target.connection_id,
				host: info.firewall_target.host,
				displayName: info.firewall_target.display_name,
				model: info.firewall_target.model,
				serialNumber: info.firewall_target.serial_number,
				panOsVersion: info.firewall_target.pan_os_version
			},
			activeScenario: info.active_scenario,
			apiChannelStatus: info.api_channel_status as any,
			sshChannelStatus: info.ssh_channel_status as any,
			startedAt: info.started_at,
			uptime: info.uptime_seconds,
			warnings: info.warnings || [],
			activeLoops: info.active_loops || []
		};
	}

	async function loadFirewalls() {
		isLoading = true;
		try {
			// OMNIS is SSH-based - load Panorama-managed firewalls for SSH connections
			const firewalls = await invoke<any[]>('get_managed_firewalls', { forceRefresh: false });
			availableFirewalls = (firewalls || [])
				.filter((fw: any) => fw.connected) // Only show connected firewalls
				.map((fw: any) => ({
					id: `panorama-${fw.serial}`,
					name: fw.hostname,
					host: fw.ip_address || fw.hostname,
					model: fw.model
				}));
			console.log('[OMNIS] Loaded', availableFirewalls.length, 'managed firewalls for SSH');
		} catch (err) {
			console.error('Failed to load firewalls:', err);
			availableFirewalls = [];
		} finally {
			isLoading = false;
		}
	}

	async function connect(fwId: string) {
		const fw = availableFirewalls.find(f => f.id === fwId);
		if (!fw) return;

		isConnecting = true;
		connectionError = null;

		try {
			// Start OMNIS session via Tauri command
			const sessionInfo = await invoke<OmnisSessionInfo>('omnnis_start_session', {
				connectionId: fw.id,
				host: fw.host,
				displayName: fw.name,
				scenario: 'general_health'
			});

			session = mapSessionInfo(sessionInfo);
			showWelcome = false;

			// Start polling for session updates
			startSessionPolling();
		} catch (err) {
			connectionError = err instanceof Error ? err.message : String(err);
			console.error('Failed to start Omnis session:', err);
		} finally {
			isConnecting = false;
		}
	}

	async function disconnect() {
		if (session) {
			try {
				await invoke('omnnis_stop_session', { sessionId: session.id });
			} catch (err) {
				console.error('Failed to stop session:', err);
			}
		}
		stopSessionPolling();
		session = null;
		showWelcome = true;
	}

	function startSessionPolling() {
		stopSessionPolling();
		sessionPollInterval = setInterval(async () => {
			if (session) {
				try {
					const sessionInfo = await invoke<OmnisSessionInfo>('omnnis_get_session', {
						sessionId: session.id
					});
					session = mapSessionInfo(sessionInfo);
				} catch (err) {
					console.error('Failed to poll session:', err);
				}
			}
		}, 5000);
	}

	function stopSessionPolling() {
		if (sessionPollInterval) {
			clearInterval(sessionPollInterval);
			sessionPollInterval = null;
		}
	}

	async function refreshSession() {
		if (session) {
			try {
				const sessionInfo = await invoke<OmnisSessionInfo>('omnnis_get_session', {
					sessionId: session.id
				});
				session = mapSessionInfo(sessionInfo);
			} catch (err) {
				console.error('Failed to refresh session:', err);
			}
		}
	}

	onMount(async () => {
		// Check for focused SSH session from GhostSSH
		focusedSshSession = await ghostFocusSessionService.getFocusedSession();
		console.log('[OMNIS] Focused SSH session:', focusedSshSession);
		await loadFirewalls();
	});

	onDestroy(() => {
		stopSessionPolling();
	});
</script>

<svelte:head>
	<title>Omnis | VERTEX</title>
</svelte:head>

<div class="omnis-page">
	{#if showWelcome && !session}
		<!-- Welcome/Connection Screen -->
		<div class="welcome-screen" transition:fade={{ duration: 300 }}>
			<div class="welcome-content">
				<!-- Logo and Title -->
				<div class="welcome-header">
					<div class="logo-container">
						<div class="logo-ring outer"></div>
						<div class="logo-ring middle"></div>
						<div class="logo-ring inner"></div>
						<div class="orbit-track">
							<div class="orbit-particle"></div>
							<div class="orbit-particle delay-1"></div>
							<div class="orbit-particle delay-2"></div>
						</div>
						<div class="eye-glow"></div>
						<Eye size={48} strokeWidth={1.5} />
					</div>
					<h1 class="title">Omnis</h1>
					<p class="subtitle">Predictive Firewall Intelligence</p>
					<p class="tagline">"See everything. Predict anything. Miss nothing."</p>
				</div>

				<!-- Feature Cards -->
				<div class="feature-grid">
					<div class="feature-card">
						<Zap size={24} />
						<span>Dual-Channel Telemetry</span>
					</div>
					<div class="feature-card">
						<Activity size={24} />
						<span>Predictive Analytics</span>
					</div>
					<div class="feature-card">
						<AlertTriangle size={24} />
						<span>Early Warning System</span>
					</div>
				</div>

				<!-- Connection Panel -->
				<div class="connection-panel">
					<h2>Select Firewall</h2>

					{#if connectionError}
						<div class="error-banner" transition:fly={{ y: -10, duration: 200 }}>
							<AlertTriangle size={16} />
							<span>{connectionError}</span>
						</div>
					{/if}

					{#if focusedSshSession}
						<div class="focused-banner">
							<Target size={14} />
							<span>SSH Focus: {focusedSshSession.name}</span>
						</div>
					{/if}

					<div class="firewall-list">
						{#if isLoading}
							<div class="empty-state">
								<div class="spinner"></div>
								<span>Loading firewalls...</span>
							</div>
						{:else if availableFirewalls.length === 0}
							<div class="empty-state">
								<WifiOff size={24} />
								<span>No firewalls available</span>
								<span class="empty-hint">Configure Panorama to see managed firewalls</span>
							</div>
						{:else}
							{#each availableFirewalls as fw}
								<button
									class="firewall-option"
									class:selected={selectedFirewall === fw.id}
									onclick={() => selectedFirewall = fw.id}
									disabled={isConnecting}
								>
									<div class="fw-icon">
										{#if selectedFirewall === fw.id}
											<Wifi size={20} />
										{:else}
											<WifiOff size={20} />
										{/if}
									</div>
									<div class="fw-info">
										<span class="fw-name">{fw.name}</span>
										<span class="fw-host">{fw.host}</span>
									</div>
								</button>
							{/each}
						{/if}
					</div>

					<div class="panel-footer">
						<a href="/ghostsuite/ghostssh" class="manage-link">Manage SSH Sessions in GhostSSH</a>
					</div>

					<button
						class="connect-button"
						disabled={!selectedFirewall || isConnecting}
						onclick={() => selectedFirewall && connect(selectedFirewall)}
					>
						{#if isConnecting}
							<div class="spinner"></div>
							<span>Connecting...</span>
						{:else}
							<Eye size={20} />
							<span>Launch Omnis</span>
						{/if}
					</button>
				</div>
			</div>

			<!-- Background Animation -->
			<div class="background-grid"></div>
			<div class="radial-grid"></div>
			<div class="orb orb-1"></div>
			<div class="orb orb-2"></div>
			<div class="orb orb-3"></div>
			<div class="scan-line"></div>
			<div class="racing-line top"></div>
			<div class="racing-line bottom"></div>
		</div>
	{:else if session}
		<!-- Main Omnis Shell -->
		<OmnisShell {session} onDisconnect={disconnect} onSessionUpdate={refreshSession} />
	{/if}
</div>

<style>
	.omnis-page {
		width: 100%;
		height: 100vh;
		background: var(--omnis-bg-primary, #0a0e1a);
		overflow: hidden;
	}

	/* Welcome Screen */
	.welcome-screen {
		width: 100%;
		height: 100%;
		display: flex;
		align-items: center;
		justify-content: center;
		position: relative;
		overflow: hidden;
	}

	.welcome-content {
		position: relative;
		z-index: 10;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2rem;
		padding: 2rem;
	}

	/* Logo */
	.welcome-header {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
		text-align: center;
	}

	.logo-container {
		position: relative;
		width: 140px;
		height: 140px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: #00E5FF;
	}

	.eye-glow {
		position: absolute;
		width: 60px;
		height: 60px;
		background: radial-gradient(circle, rgba(0, 229, 255, 0.4) 0%, transparent 70%);
		border-radius: 50%;
		animation: eye-pulse 2s ease-in-out infinite;
	}

	@keyframes eye-pulse {
		0%, 100% { transform: scale(1); opacity: 0.4; }
		50% { transform: scale(1.3); opacity: 0.7; }
	}

	.logo-ring {
		position: absolute;
		border-radius: 50%;
		border: 2px solid rgba(0, 229, 255, 0.3);
		animation: pulse-ring 3s ease-in-out infinite;
	}

	.logo-ring.outer {
		width: 140px;
		height: 140px;
		border-color: rgba(0, 229, 255, 0.2);
	}

	.logo-ring.middle {
		width: 110px;
		height: 110px;
		border-style: dashed;
		border-color: rgba(179, 136, 255, 0.3);
		animation: rotate-ring 20s linear infinite;
	}

	.logo-ring.inner {
		width: 80px;
		height: 80px;
		animation-delay: 0.5s;
	}

	@keyframes pulse-ring {
		0%, 100% { transform: scale(1); opacity: 0.3; }
		50% { transform: scale(1.05); opacity: 0.6; }
	}

	@keyframes rotate-ring {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.orbit-track {
		position: absolute;
		width: 130px;
		height: 130px;
		border-radius: 50%;
		animation: rotate-orbit 8s linear infinite;
	}

	.orbit-particle {
		position: absolute;
		width: 6px;
		height: 6px;
		background: #00E5FF;
		border-radius: 50%;
		top: 0;
		left: 50%;
		transform: translateX(-50%);
		box-shadow: 0 0 10px #00E5FF, 0 0 20px #00E5FF;
	}

	.orbit-particle.delay-1 {
		background: #B388FF;
		box-shadow: 0 0 10px #B388FF, 0 0 20px #B388FF;
		animation: rotate-orbit 8s linear infinite;
		animation-delay: -2.67s;
	}

	.orbit-particle.delay-2 {
		background: #E040FB;
		box-shadow: 0 0 10px #E040FB, 0 0 20px #E040FB;
		animation: rotate-orbit 8s linear infinite;
		animation-delay: -5.33s;
	}

	@keyframes rotate-orbit {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.title {
		font-family: 'Orbitron', sans-serif;
		font-size: 3rem;
		font-weight: 700;
		letter-spacing: 0.2em;
		margin: 0;
		background: linear-gradient(
			90deg,
			#00E5FF,
			#B388FF,
			#E040FB,
			#00E5FF,
			#69F0AE,
			#00E5FF
		);
		background-size: 300% 100%;
		-webkit-background-clip: text;
		background-clip: text;
		-webkit-text-fill-color: transparent;
		animation: text-shimmer 12s linear infinite;
		filter: drop-shadow(0 0 30px rgba(0, 229, 255, 0.5));
	}

	@keyframes text-shimmer {
		0% { background-position: 100% 50%; }
		100% { background-position: -100% 50%; }
	}

	.subtitle {
		font-family: 'Inter', sans-serif;
		font-size: 1rem;
		color: rgba(255, 255, 255, 0.6);
		margin: 0;
	}

	.tagline {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		color: #00E5FF;
		margin: 0;
		opacity: 0.8;
	}

	/* Feature Cards */
	.feature-grid {
		display: flex;
		gap: 1rem;
		flex-wrap: wrap;
		justify-content: center;
	}

	.feature-card {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.7);
		font-size: 0.875rem;
		transition: all 0.3s ease;
		cursor: default;
	}

	.feature-card:nth-child(1):hover {
		border-color: rgba(0, 229, 255, 0.5);
		background: rgba(0, 229, 255, 0.08);
		box-shadow: 0 0 20px rgba(0, 229, 255, 0.2);
	}

	.feature-card:nth-child(2):hover {
		border-color: rgba(179, 136, 255, 0.5);
		background: rgba(179, 136, 255, 0.08);
		box-shadow: 0 0 20px rgba(179, 136, 255, 0.2);
	}

	.feature-card:nth-child(3):hover {
		border-color: rgba(224, 64, 251, 0.5);
		background: rgba(224, 64, 251, 0.08);
		box-shadow: 0 0 20px rgba(224, 64, 251, 0.2);
	}

	.feature-card :global(svg) {
		color: #00E5FF;
		transition: all 0.3s ease;
	}

	.feature-card:nth-child(2) :global(svg) { color: #B388FF; }
	.feature-card:nth-child(3) :global(svg) { color: #E040FB; }

	/* Connection Panel */
	.connection-panel {
		width: 100%;
		max-width: 400px;
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 1.5rem;
		background: rgba(17, 24, 39, 0.8);
		border-radius: 16px;
		backdrop-filter: blur(20px);
		position: relative;
		overflow: hidden;
	}

	.connection-panel::before {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: 16px;
		padding: 1px;
		background: linear-gradient(
			135deg,
			rgba(0, 229, 255, 0.5),
			rgba(179, 136, 255, 0.3),
			rgba(224, 64, 251, 0.3),
			rgba(0, 229, 255, 0.5)
		);
		background-size: 300% 300%;
		animation: border-glow 6s ease infinite;
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
	}

	@keyframes border-glow {
		0%, 100% { background-position: 0% 50%; }
		50% { background-position: 100% 50%; }
	}

	.connection-panel h2 {
		font-size: 0.875rem;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.1em;
		margin: 0;
	}

	.error-banner {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem;
		background: rgba(255, 23, 68, 0.1);
		border: 1px solid rgba(255, 23, 68, 0.3);
		border-radius: 8px;
		color: #FF1744;
		font-size: 0.875rem;
	}

	.firewall-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.firewall-list .empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.75rem;
		padding: 2rem;
		color: rgba(255, 255, 255, 0.4);
		font-size: 0.875rem;
	}

	.firewall-option {
		display: flex;
		align-items: center;
		gap: 1rem;
		width: 100%;
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 10px;
		color: #fff;
		cursor: pointer;
		transition: all 0.3s ease;
		text-align: left;
		position: relative;
		overflow: hidden;
	}

	.firewall-option::before {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.1), transparent);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.firewall-option:hover:not(:disabled)::before {
		opacity: 1;
	}

	.firewall-option:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(0, 229, 255, 0.4);
		box-shadow: 0 0 20px rgba(0, 229, 255, 0.15);
		transform: translateX(4px);
	}

	.firewall-option.selected {
		background: rgba(0, 229, 255, 0.1);
		border-color: #00E5FF;
		box-shadow: 0 0 25px rgba(0, 229, 255, 0.25), inset 0 0 20px rgba(0, 229, 255, 0.05);
	}

	.firewall-option.selected::before {
		opacity: 1;
	}

	.firewall-option:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.fw-icon {
		color: rgba(255, 255, 255, 0.3);
	}

	.firewall-option.selected .fw-icon {
		color: #00E5FF;
	}

	.fw-info {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.fw-name {
		font-weight: 500;
		font-size: 0.9375rem;
	}

	.fw-host {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	/* Focused/Fleet Banners */
	.focused-banner,
	.fleet-banner {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 0.875rem;
		border-radius: 8px;
		font-size: 0.75rem;
		font-weight: 500;
	}

	.focused-banner {
		background: rgba(255, 170, 0, 0.1);
		border: 1px solid rgba(255, 170, 0, 0.3);
		color: #ffaa00;
	}

	.fleet-banner {
		background: rgba(0, 229, 255, 0.1);
		border: 1px solid rgba(0, 229, 255, 0.3);
		color: #00E5FF;
	}

	/* Focused device styling */
	.firewall-option.focused {
		background: rgba(255, 170, 0, 0.1);
		border-color: rgba(255, 170, 0, 0.4);
	}

	.firewall-option.focused:hover:not(:disabled) {
		background: rgba(255, 170, 0, 0.15);
		border-color: #ffaa00;
		box-shadow: 0 0 20px rgba(255, 170, 0, 0.2);
	}

	.fw-icon.focused {
		color: #ffaa00;
	}

	/* Panel footer */
	.panel-footer {
		padding-top: 0.75rem;
		border-top: 1px solid rgba(255, 255, 255, 0.08);
		text-align: center;
	}

	.manage-link,
	.configure-link {
		font-size: 0.75rem;
		color: #00E5FF;
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.manage-link:hover,
	.configure-link:hover {
		color: white;
		text-decoration: underline;
	}

	.configure-link {
		margin-top: 0.5rem;
		display: inline-block;
	}

	.connect-button {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		width: 100%;
		padding: 1rem;
		background: linear-gradient(135deg, #00E5FF 0%, #00B8D4 50%, #B388FF 100%);
		background-size: 200% 200%;
		border: none;
		border-radius: 10px;
		color: #000;
		font-weight: 600;
		font-size: 1rem;
		cursor: pointer;
		transition: all 0.3s ease;
		position: relative;
		overflow: hidden;
		animation: button-gradient 4s ease infinite;
	}

	@keyframes button-gradient {
		0%, 100% { background-position: 0% 50%; }
		50% { background-position: 100% 50%; }
	}

	.connect-button::after {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.3), transparent);
		transform: translateX(-100%);
		transition: transform 0.5s ease;
	}

	.connect-button:hover:not(:disabled)::after {
		transform: translateX(100%);
	}

	.connect-button:hover:not(:disabled) {
		transform: translateY(-3px);
		box-shadow: 0 10px 30px rgba(0, 229, 255, 0.5), 0 0 60px rgba(179, 136, 255, 0.3);
	}

	.connect-button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
		transform: none;
		box-shadow: none;
		animation: none;
	}

	.spinner {
		width: 20px;
		height: 20px;
		border: 2px solid transparent;
		border-top-color: currentColor;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* Background */
	.background-grid {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(rgba(0, 229, 255, 0.03) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 229, 255, 0.03) 1px, transparent 1px);
		background-size: 50px 50px;
		pointer-events: none;
	}

	.radial-grid {
		position: absolute;
		inset: 0;
		background:
			radial-gradient(circle at 50% 50%, transparent 0%, transparent 30%, rgba(0, 229, 255, 0.02) 30.5%, transparent 31%),
			radial-gradient(circle at 50% 50%, transparent 0%, transparent 50%, rgba(179, 136, 255, 0.02) 50.5%, transparent 51%),
			radial-gradient(circle at 50% 50%, transparent 0%, transparent 70%, rgba(224, 64, 251, 0.02) 70.5%, transparent 71%);
		pointer-events: none;
		animation: radial-pulse 8s ease-in-out infinite;
	}

	@keyframes radial-pulse {
		0%, 100% { opacity: 0.5; transform: scale(1); }
		50% { opacity: 1; transform: scale(1.05); }
	}

	.orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(80px);
		pointer-events: none;
		animation: orb-float 10s ease-in-out infinite;
	}

	.orb-1 {
		width: 400px;
		height: 400px;
		top: -100px;
		right: -100px;
		background: radial-gradient(circle, rgba(0, 229, 255, 0.15) 0%, transparent 70%);
	}

	.orb-2 {
		width: 350px;
		height: 350px;
		bottom: -100px;
		left: -50px;
		background: radial-gradient(circle, rgba(179, 136, 255, 0.12) 0%, transparent 70%);
		animation-delay: -3s;
	}

	.orb-3 {
		width: 300px;
		height: 300px;
		top: 40%;
		left: 60%;
		background: radial-gradient(circle, rgba(224, 64, 251, 0.08) 0%, transparent 70%);
		animation-delay: -6s;
	}

	@keyframes orb-float {
		0%, 100% { transform: translate(0, 0); }
		25% { transform: translate(20px, -20px); }
		50% { transform: translate(0, -30px); }
		75% { transform: translate(-20px, -10px); }
	}

	.scan-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00E5FF, transparent);
		animation: scan 4s ease-in-out infinite;
		pointer-events: none;
	}

	@keyframes scan {
		0%, 100% { top: 0; opacity: 0; }
		50% { opacity: 1; }
		100% { top: 100%; }
	}

	.racing-line {
		position: absolute;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg,
			transparent 0%,
			#00E5FF 20%,
			#B388FF 40%,
			#E040FB 60%,
			transparent 100%
		);
		background-size: 200% 100%;
		animation: racing-horizontal 3s linear infinite;
		pointer-events: none;
		opacity: 0.6;
	}

	.racing-line.top {
		top: 0;
	}

	.racing-line.bottom {
		bottom: 0;
		animation-direction: reverse;
	}

	@keyframes racing-horizontal {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}
</style>
