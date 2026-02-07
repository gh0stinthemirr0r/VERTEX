<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, scale } from 'svelte/transition';
	import { cubicOut, backOut } from 'svelte/easing';
	import {
		Activity, Wifi, AlertTriangle, CheckCircle, TrendingUp, Server, Clock,
		Zap, Shield, BarChart3, Radio, ArrowUpRight, Sparkles, Key, Ghost,
		LayoutDashboard, Globe, Cpu, HardDrive, Network, RefreshCw, ExternalLink,
		Monitor, Database, Lock, Unlock, Eye, Terminal, Map, FileText, Grid3x3,
		WifiOff, ChevronRight, Play, Settings, Search, History, Link, Unlink
	} from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import { FirewallConstellation } from '$components/organisms';
	import { panoramaState } from '$state/panorama.svelte';
	import { pagenState } from '$state/pagen.svelte';
	import { navigationState } from '$state/navigation.svelte';
	import { sessionState } from '$state/session.svelte';
	import { goto } from '$app/navigation';

	let pageReady = $state(false);
	let currentTime = $state('');
	let currentDate = $state('');
	let isRefreshing = $state(false);

	// Compute connection health based on PA-GEN and Panorama state
	const connectionHealth = $derived.by(() => {
		// Check PA-GEN connections first
		const hasConnections = pagenState.connectionCount > 0;
		const hasPanorama = panoramaState.isConfigured;

		if (!hasConnections && !hasPanorama) {
			return { score: 0, status: 'Not Configured', color: '#6b7280' };
		}

		if (panoramaState.isLoading) return { score: 50, status: 'Connecting...', color: '#ffaa00' };
		if (panoramaState.error) return { score: 25, status: 'Error', color: '#ff3366' };

		// If we have PA-GEN connections but no Panorama, show partial status
		if (hasConnections && !hasPanorama) {
			const healthyCount = pagenState.healthyConnections.length;
			if (healthyCount > 0) {
				return { score: 75, status: `${pagenState.connectionCount} Connections`, color: '#00f5ff' };
			}
			return { score: 50, status: `${pagenState.connectionCount} Connections`, color: '#ffaa00' };
		}

		// Panorama is configured
		if (panoramaState.totalCount === 0) return { score: 75, status: 'Connected', color: '#00f5ff' };

		const connectedRatio = panoramaState.connectedCount / panoramaState.totalCount;
		if (connectedRatio >= 0.9) return { score: 100, status: 'Healthy', color: '#00ffaa' };
		if (connectedRatio >= 0.7) return { score: 85, status: 'Good', color: '#00f5ff' };
		if (connectedRatio >= 0.5) return { score: 60, status: 'Degraded', color: '#ffaa00' };
		return { score: 40, status: 'Critical', color: '#ff3366' };
	});

	onMount(async () => {
		setTimeout(() => pageReady = true, 100);
		updateDateTime();
		const interval = setInterval(updateDateTime, 1000);

		// Initialize PA-GEN state first (loads saved connections)
		await pagenState.initialize();

		// Load Panorama config (this will auto-configure from PA-GEN if needed)
		await panoramaState.loadConfig();

		navigationState.load();
		return () => clearInterval(interval);
	});

	function updateDateTime() {
		const now = new Date();
		currentTime = now.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: true });
		currentDate = now.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' });
	}

	async function refreshPanorama() {
		isRefreshing = true;
		try {
			await panoramaState.fetchFirewalls(true);
		} finally {
			isRefreshing = false;
		}
	}

	// Quick action cards - Core platforms & tools
	const quickActions = [
		{ href: '/eklipse/firesight', icon: Radio, label: 'Eklipse', description: 'Firewall Intelligence', color: '#00ff88', gradient: 'linear-gradient(135deg, rgba(0, 255, 136, 0.2), rgba(0, 212, 255, 0.1))' },
		{ href: '/omnis', icon: Eye, label: 'Omnis', description: 'Predictive Monitoring', color: '#00E5FF', gradient: 'linear-gradient(135deg, rgba(0, 229, 255, 0.2), rgba(179, 136, 255, 0.1))' },
		{ href: '/diagnostics', icon: BarChart3, label: 'PA-DIAG', description: 'Firewall Health Analysis', color: '#bf00ff', gradient: 'linear-gradient(135deg, rgba(191, 0, 255, 0.2), rgba(0, 245, 255, 0.1))' },
		{ href: '/ghostsuite', icon: Ghost, label: 'Ghost', description: 'Network Admin Toolkit', color: '#00ffaa', gradient: 'linear-gradient(135deg, rgba(0, 255, 170, 0.2), rgba(0, 245, 255, 0.1))' },
		{ href: '/zone-mapr', icon: Map, label: 'Zone Mapr', description: 'Security Zone Visualization', color: '#ffd700', gradient: 'linear-gradient(135deg, rgba(255, 215, 0, 0.2), rgba(255, 170, 0, 0.1))' },
		{ href: '/scenarios', icon: Zap, label: 'Scenarios', description: 'Automated Workflows', color: '#ffaa00', gradient: 'linear-gradient(135deg, rgba(255, 170, 0, 0.2), rgba(255, 51, 102, 0.1))' },
		{ href: '/cntrl', icon: LayoutDashboard, label: 'CNTRL', description: 'Enterprise Operations Suite', color: '#bf00ff', gradient: 'linear-gradient(135deg, rgba(191, 0, 255, 0.2), rgba(0, 245, 255, 0.1))' },
	];

	function getFirewallStatusColor(fw: any): string {
		if (!fw.connected) return '#6b7280';
		if (fw.ha_state === 'active') return '#00ffaa';
		if (fw.ha_state === 'passive') return '#ffd700';
		return '#00f5ff';
	}
</script>

<div class="dashboard" class:ready={pageReady}>
	<!-- Ambient Background with Racing Lights -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="ambient-orb orb-3"></div>
		<div class="grid-overlay"></div>
		<!-- Racing Light Trails -->
		<div class="racing-trail trail-1"></div>
		<div class="racing-trail trail-2"></div>
		<div class="racing-trail trail-3"></div>
		<div class="racing-trail trail-4"></div>
	</div>

	<!-- Main Header -->
	<header class="dashboard-header">
		<div class="header-content">
			<div class="header-left">
				<div class="title-block">
					<div class="vortex-logo">
						<div class="logo-glow"></div>
						<img src="/icon.png" alt="VERTEX" class="logo-image" />
					</div>
					<div class="title-text">
						<h1 class="main-title">VERTEX</h1>
						<p class="sub-title">Command Center</p>
					</div>
				</div>
			</div>
			<div class="header-center">
				<div class="datetime-display">
					<div class="time-block">
						<Clock size={18} />
						<span class="time-text">{currentTime}</span>
					</div>
					<span class="date-text">{currentDate}</span>
				</div>
			</div>
			<div class="header-right">
				<div class="connection-indicator" class:connected={panoramaState.isConfigured} class:error={panoramaState.error}>
					{#if panoramaState.isConfigured}
						<Link size={16} />
						<span>Panorama Connected</span>
					{:else}
						<Unlink size={16} />
						<span>Not Connected</span>
					{/if}
				</div>
			</div>
		</div>
		<div class="header-racing-bar"></div>
	</header>

	<!-- Primary Stats Row -->
	<div class="stats-row">
		<div class="stat-card" style="--accent: #00f5ff">
			<div class="stat-icon"><Monitor size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{panoramaState.totalCount}</span>
				<span class="stat-label">Managed Firewalls</span>
			</div>
			<div class="stat-glow"></div>
		</div>
		<div class="stat-card" style="--accent: #00ffaa">
			<div class="stat-icon"><Wifi size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{panoramaState.connectedCount}</span>
				<span class="stat-label">Connected</span>
			</div>
			<div class="stat-glow"></div>
		</div>
		<div class="stat-card" class:alert={panoramaState.totalCount - panoramaState.connectedCount > 0} style="--accent: {panoramaState.totalCount - panoramaState.connectedCount > 0 ? '#ff3366' : '#6b7280'}">
			<div class="stat-icon"><WifiOff size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{panoramaState.totalCount - panoramaState.connectedCount}</span>
				<span class="stat-label">Disconnected</span>
			</div>
			{#if panoramaState.totalCount - panoramaState.connectedCount > 0}
				<div class="alert-pulse"></div>
			{/if}
			<div class="stat-glow"></div>
		</div>
		<div class="stat-card" style="--accent: {connectionHealth.color}">
			<div class="stat-icon"><Activity size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{connectionHealth.status}</span>
				<span class="stat-label">System Status</span>
			</div>
			<div class="stat-glow"></div>
		</div>
	</div>

	<!-- Main Dashboard Grid -->
	<div class="dashboard-grid">
		<!-- Left Column: Quick Actions -->
		<div class="grid-column left-column">
			<!-- Platform Quick Access -->
			<section class="panel platforms-panel">
				<div class="panel-header">
					<div class="panel-icon"><Zap size={20} /></div>
					<h2>Platform Quick Access</h2>
				</div>
				<div class="platform-cards">
					{#each quickActions as action, i}
						<a href={action.href} class="platform-card" style="--card-color: {action.color}; --card-gradient: {action.gradient}; animation-delay: {i * 100}ms">
							<div class="card-icon">
								<svelte:component this={action.icon} size={28} strokeWidth={1.5} />
							</div>
							<div class="card-content">
								<span class="card-title">{action.label}</span>
								<span class="card-desc">{action.description}</span>
							</div>
							<div class="card-arrow"><ChevronRight size={20} /></div>
							<div class="card-shine"></div>
						</a>
					{/each}
				</div>
			</section>

			<!-- Last Accessed -->
			<section class="panel tools-panel">
				<div class="panel-header">
					<div class="panel-icon"><History size={20} /></div>
					<h2>Last Accessed</h2>
				</div>
				{#if navigationState.hasRecent}
					<div class="recent-list">
						{#each navigationState.getRecent('/') as page, i}
							<a href={page.href} class="recent-item" style="animation-delay: {i * 50}ms">
								<span class="recent-label">{page.label}</span>
								<span class="recent-time">{navigationState.formatRelativeTime(page.timestamp)}</span>
							</a>
						{/each}
					</div>
				{:else}
					<div class="empty-recent">
						<History size={24} />
						<span>No recent activity</span>
						<span class="empty-hint">Pages you visit will appear here</span>
					</div>
				{/if}
			</section>
		</div>

		<!-- Center Column: Firewall Constellation (Large) -->
		<div class="grid-column center-column">
			<!-- Firewall Constellation Visualization -->
			<section class="constellation-panel">
				<div class="constellation-wrapper">
					<FirewallConstellation />
				</div>
				<!-- Floating controls overlay -->
				<div class="constellation-overlay">
					{#if panoramaState.isConfigured}
						<button class="refresh-btn floating" onclick={refreshPanorama} disabled={isRefreshing}>
							<span class:spin={isRefreshing}>
								<RefreshCw size={16} />
							</span>
						</button>
					{:else}
						<NeonButton variant="primary" onclick={() => goto('/pa-gen')}>
							<Key size={16} />
							Connect Panorama
						</NeonButton>
					{/if}
				</div>
			</section>
		</div>

		<!-- Right Column: Connections & Monitoring -->
		<div class="grid-column right-column">
			<!-- API Connections Monitor -->
			<section class="panel connections-panel">
				<div class="panel-header">
					<div class="panel-icon"><Key size={20} /></div>
					<h2>API Connections</h2>
					<a href="/pa-gen" class="panel-action">
						<Settings size={14} />
						Manage
					</a>
				</div>
				<div class="connection-status">
					<div class="connection-item" class:active={panoramaState.isConfigured}>
						<div class="conn-icon" style="--conn-color: {panoramaState.isConfigured ? '#00ffaa' : '#6b7280'}">
							{#if panoramaState.isConfigured}
								<Unlock size={16} />
							{:else}
								<Lock size={16} />
							{/if}
						</div>
						<div class="conn-info">
							<span class="conn-name">Panorama API</span>
							<span class="conn-status">{panoramaState.isConfigured ? 'Connected' : 'Not Configured'}</span>
						</div>
						<div class="conn-indicator" class:active={panoramaState.isConfigured}></div>
					</div>
					<div class="connection-item">
						<div class="conn-icon" style="--conn-color: #6b7280">
							<Database size={16} />
						</div>
						<div class="conn-info">
							<span class="conn-name">Strata Cloud</span>
							<span class="conn-status">Not Configured</span>
						</div>
						<div class="conn-indicator"></div>
					</div>
				</div>
			</section>

			<!-- Panorama Monitor -->
			<section class="panel panorama-panel">
				<div class="panel-header">
					<div class="panel-icon"><Monitor size={20} /></div>
					<h2>Panorama Status</h2>
					{#if panoramaState.isConfigured}
						<span class="firewall-count">{panoramaState.connectedCount}/{panoramaState.totalCount}</span>
					{/if}
				</div>
				{#if panoramaState.isConfigured}
					<div class="panorama-content">
						{#if panoramaState.isLoading}
							<div class="loading-state">
								<RefreshCw size={20} class="spin" />
								<span>Loading firewalls...</span>
							</div>
						{:else if panoramaState.firewalls.length > 0}
							<div class="firewall-list">
								{#each panoramaState.firewalls.slice(0, 6) as fw}
									<a href="https://{fw.ip_address}/" target="_blank" rel="noopener" class="firewall-item" class:connected={fw.connected}>
										<div class="fw-status" style="--status-color: {getFirewallStatusColor(fw)}">
											{#if fw.connected}
												<Wifi size={12} />
											{:else}
												<WifiOff size={12} />
											{/if}
										</div>
										<div class="fw-info">
											<span class="fw-name">{fw.hostname}</span>
											<span class="fw-meta">{fw.model}</span>
										</div>
										{#if fw.ha_state}
											<span class="ha-badge" class:active={fw.ha_state === 'active'}>{fw.ha_state}</span>
										{/if}
									</a>
								{/each}
							</div>
							{#if panoramaState.firewalls.length > 6}
								<a href="/pa-gen" class="view-all-link">
									<span>View all {panoramaState.firewalls.length} firewalls</span>
									<ArrowUpRight size={14} />
								</a>
							{/if}
						{:else}
							<div class="empty-state">
								<Shield size={24} />
								<span>No managed firewalls</span>
							</div>
						{/if}
					</div>
				{:else}
					<div class="panorama-unconfigured">
						<div class="unconfig-icon">
							<Globe size={32} />
						</div>
						<p>Configure Panorama API key to monitor managed firewalls</p>
						<a href="/pa-gen" class="config-link">
							<Key size={14} />
							<span>Configure Connection</span>
						</a>
					</div>
				{/if}
			</section>

			<!-- Session Info -->
			<section class="panel session-panel">
				<div class="panel-header">
					<div class="panel-icon"><Server size={20} /></div>
					<h2>Active Sessions</h2>
				</div>
				{#if sessionState.sessionList.length > 0}
					<div class="session-list">
						{#each sessionState.sessionList.slice(0, 4) as session}
							<div class="session-item">
								<div class="session-status-dot"></div>
								<div class="session-info">
									<span class="session-name">{session.firewall_name || 'Firewall'}</span>
									<span class="session-host">{session.firewall_host}</span>
								</div>
							</div>
						{/each}
					</div>
				{:else}
					<div class="no-sessions">
						<Server size={24} />
						<span>No active sessions</span>
						<span class="empty-hint">Connect to a firewall to start</span>
					</div>
				{/if}
			</section>
		</div>
	</div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Dashboard Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dashboard {
		position: relative;
		min-height: 100%;
		padding: var(--space-6);
		opacity: 0;
		transition: opacity 0.5s ease;
	}

	.dashboard.ready {
		opacity: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ambient Background with Racing Lights
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 0;
		overflow: hidden;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(120px);
		opacity: 0.4;
	}

	.orb-1 {
		width: 600px;
		height: 600px;
		background: radial-gradient(circle, color-mix(in srgb, var(--neon-violet) 30%, transparent) 0%, transparent 70%);
		top: -200px;
		left: -200px;
		animation: orbFloat 20s ease-in-out infinite;
	}

	.orb-2 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, color-mix(in srgb, var(--neon-cyan) 25%, transparent) 0%, transparent 70%);
		bottom: -150px;
		right: -150px;
		animation: orbFloat 25s ease-in-out infinite reverse;
	}

	.orb-3 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, color-mix(in srgb, var(--neon-electric) 20%, transparent) 0%, transparent 70%);
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		animation: orbPulse 15s ease-in-out infinite;
	}

	@keyframes orbFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		50% { transform: translate(30px, 20px) scale(1.1); }
	}

	@keyframes orbPulse {
		0%, 100% { opacity: 0.2; transform: translate(-50%, -50%) scale(1); }
		50% { opacity: 0.4; transform: translate(-50%, -50%) scale(1.2); }
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(color-mix(in srgb, var(--neon-cyan) 2%, transparent) 1px, transparent 1px),
			linear-gradient(90deg, color-mix(in srgb, var(--neon-cyan) 2%, transparent) 1px, transparent 1px);
		background-size: 50px 50px;
	}

	/* Racing Light Trails */
	.racing-trail {
		position: absolute;
		height: 2px;
		pointer-events: none;
	}

	.trail-1 {
		top: 20%;
		left: 0;
		right: 0;
		background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--neon-cyan) 50%, transparent), transparent);
		animation: raceHorizontal 8s linear infinite;
	}

	.trail-2 {
		top: 60%;
		left: 0;
		right: 0;
		background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--neon-violet) 50%, transparent), transparent);
		animation: raceHorizontal 10s linear infinite 2s;
	}

	.trail-3 {
		width: 2px;
		height: 100%;
		top: 0;
		left: 30%;
		background: linear-gradient(180deg, transparent, color-mix(in srgb, var(--neon-electric) 40%, transparent), transparent);
		animation: raceVertical 12s linear infinite 1s;
	}

	.trail-4 {
		width: 2px;
		height: 100%;
		top: 0;
		right: 25%;
		background: linear-gradient(180deg, transparent, color-mix(in srgb, var(--neon-cyan) 40%, transparent), transparent);
		animation: raceVertical 9s linear infinite 3s;
	}

	@keyframes raceHorizontal {
		0% { transform: translateX(-100%); opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { transform: translateX(100%); opacity: 0; }
	}

	@keyframes raceVertical {
		0% { transform: translateY(-100%); opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { transform: translateY(100%); opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dashboard-header {
		position: relative;
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid color-mix(in srgb, var(--neon-cyan) 15%, transparent);
		border-radius: var(--radius-xl);
		margin-bottom: var(--space-6);
		overflow: hidden;
	}

	.header-content {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-4) var(--space-6);
		position: relative;
		z-index: 1;
	}

	.header-left {
		display: flex;
		align-items: center;
	}

	.title-block {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.vortex-logo {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 56px;
		height: 56px;
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--neon-cyan) 20%, transparent) 0%,
			color-mix(in srgb, var(--neon-violet) 15%, transparent) 100%
		);
		border: 1px solid color-mix(in srgb, var(--neon-cyan) 30%, transparent);
		border-radius: var(--radius-lg);
		overflow: hidden;
	}

	.logo-glow {
		position: absolute;
		inset: -8px;
		background: radial-gradient(circle, color-mix(in srgb, var(--neon-violet) 30%, transparent) 0%, transparent 70%);
		border-radius: 50%;
		animation: logoGlow 3s ease-in-out infinite;
	}

	.logo-image {
		width: 100%;
		height: 100%;
		object-fit: cover;
		position: relative;
		z-index: 1;
		border-radius: var(--radius-lg);
		filter: drop-shadow(0 0 8px color-mix(in srgb, var(--neon-violet) 50%, transparent));
	}

	@keyframes logoGlow {
		0%, 100% { opacity: 0.5; transform: scale(1); }
		50% { opacity: 0.8; transform: scale(1.1); }
	}

	.title-text {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.main-title {
		font-size: 1.75rem;
		font-weight: 800;
		letter-spacing: 0.15em;
		background: linear-gradient(90deg,
			var(--neon-violet) 0%,
			var(--neon-cyan) 25%,
			var(--neon-violet) 50%,
			var(--neon-cyan) 75%,
			var(--neon-violet) 100%
		);
		background-size: 200% 100%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		margin: 0;
		animation: vortexTitleShift 6s ease-in-out infinite;
	}

	@keyframes vortexTitleShift {
		0%, 100% {
			background-position: 0% 50%;
		}
		50% {
			background-position: 100% 50%;
		}
	}

	.sub-title {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		letter-spacing: 0.05em;
		margin: 0;
	}

	.header-center {
		position: absolute;
		left: 50%;
		transform: translateX(-50%);
	}

	.datetime-display {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2px;
	}

	.time-block {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--neon-cyan);
	}

	.time-text {
		font-size: var(--text-lg);
		font-weight: 600;
		font-family: 'JetBrains Mono', monospace;
		letter-spacing: 0.05em;
	}

	.date-text {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.header-racing-bar {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		overflow: hidden;
	}

	.header-racing-bar::before {
		content: '';
		position: absolute;
		width: 200px;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--neon-cyan), transparent);
		animation: headerRace 4s linear infinite;
	}

	.header-racing-bar::after {
		content: '';
		position: absolute;
		width: 150px;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--neon-violet), transparent);
		animation: headerRace 4s linear infinite 2s;
	}

	@keyframes headerRace {
		0% { left: -200px; }
		100% { left: 100%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Stats Row
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stats-row {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: var(--space-4);
		margin-bottom: var(--space-6);
	}

	.stat-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4) var(--space-5);
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid var(--border-subtle);
		border-radius: var(--radius-lg);
		overflow: hidden;
		transition: all 0.3s ease;
	}

	.stat-card:hover {
		border-color: color-mix(in srgb, var(--accent) 40%, transparent);
		transform: translateY(-2px);
	}

	.stat-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: color-mix(in srgb, var(--accent) 15%, transparent);
		border-radius: var(--radius-md);
		color: var(--accent);
	}

	.stat-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.stat-value {
		font-size: 1.5rem;
		font-weight: 700;
		color: var(--text-primary);
	}

	.stat-label {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.stat-glow {
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		height: 3px;
		background: linear-gradient(90deg, transparent, var(--accent), transparent);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.stat-card:hover .stat-glow {
		opacity: 1;
	}

	.stat-card.alert {
		border-color: rgba(255, 51, 102, 0.3);
	}

	.alert-pulse {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 10px;
		height: 10px;
		background: #ff3366;
		border-radius: 50%;
		animation: alertPulse 1.5s ease-in-out infinite;
	}

	@keyframes alertPulse {
		0%, 100% { opacity: 1; transform: scale(1); box-shadow: 0 0 0 0 rgba(255, 51, 102, 0.5); }
		50% { opacity: 0.8; transform: scale(1.2); box-shadow: 0 0 10px 5px rgba(255, 51, 102, 0); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Dashboard Grid
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dashboard-grid {
		display: grid;
		grid-template-columns: 1fr 1.8fr 1fr;
		gap: var(--space-5);
		align-items: start;
	}

	.center-column {
		min-height: 650px;
	}

	.grid-column {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Panel Base Styles
	   ═══════════════════════════════════════════════════════════════════════════ */

	.panel {
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid var(--border-subtle);
		border-radius: var(--radius-xl);
		padding: var(--space-5);
		position: relative;
		overflow: hidden;
	}

	.panel::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--neon-cyan) 30%, transparent), transparent);
	}

	.panel-header {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		margin-bottom: var(--space-4);
	}

	.panel-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: var(--bg-hover);
		border-radius: var(--radius-md);
		color: var(--neon-cyan);
	}

	.panel-header h2 {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-violet);
		text-shadow: 0 0 10px color-mix(in srgb, var(--neon-violet) 40%, transparent);
		margin: 0;
		flex: 1;
		position: relative;
		overflow: hidden;
	}

	.panel-header h2::after {
		content: '';
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			color-mix(in srgb, var(--neon-cyan) 60%, transparent) 50%,
			transparent 100%
		);
		animation: headerShimmer 5s ease-in-out infinite;
	}

	@keyframes headerShimmer {
		0%, 85% {
			left: -100%;
			opacity: 0;
		}
		90% {
			opacity: 1;
		}
		95% {
			opacity: 1;
		}
		100% {
			left: 100%;
			opacity: 0;
		}
	}

	.panel-action {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		background: rgba(255, 255, 255, 0.05);
		border-radius: var(--radius-sm);
		color: var(--text-tertiary);
		font-size: var(--text-xs);
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.panel-action:hover {
		background: var(--bg-hover);
		color: var(--neon-cyan);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Platform Cards
	   ═══════════════════════════════════════════════════════════════════════════ */

	.platform-cards {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.platform-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4);
		background: var(--card-gradient);
		border: 1px solid color-mix(in srgb, var(--card-color) 30%, transparent);
		border-radius: var(--radius-lg);
		text-decoration: none;
		overflow: hidden;
		transition: all 0.3s ease;
		opacity: 0;
		animation: cardSlideIn 0.4s ease forwards;
	}

	@keyframes cardSlideIn {
		from { opacity: 0; transform: translateX(-20px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.platform-card:hover {
		border-color: var(--card-color);
		transform: translateX(4px);
		box-shadow: 0 0 30px color-mix(in srgb, var(--card-color) 20%, transparent);
	}

	.card-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: color-mix(in srgb, var(--card-color) 20%, transparent);
		border-radius: var(--radius-md);
		color: var(--card-color);
		flex-shrink: 0;
	}

	.card-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.card-title {
		font-size: var(--text-base);
		font-weight: 600;
		color: var(--card-color);
	}

	.card-desc {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.card-arrow {
		color: var(--text-tertiary);
		transition: all 0.2s ease;
	}

	.platform-card:hover .card-arrow {
		color: var(--card-color);
		transform: translateX(4px);
	}

	.card-shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 50%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.05), transparent);
		transition: left 0.5s ease;
	}

	.platform-card:hover .card-shine {
		left: 100%;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Last Accessed / Recent Pages
	   ═══════════════════════════════════════════════════════════════════════════ */

	.recent-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.recent-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-3);
		padding: var(--space-3);
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		text-decoration: none;
		transition: all 0.2s ease;
		opacity: 0;
		animation: recentFadeIn 0.3s ease forwards;
	}

	@keyframes recentFadeIn {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.recent-item:hover {
		background: var(--bg-hover);
		border-color: color-mix(in srgb, var(--neon-cyan) 20%, transparent);
	}

	.recent-label {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.recent-item:hover .recent-label {
		color: var(--neon-cyan);
	}

	.recent-time {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		white-space: nowrap;
	}

	.empty-recent,
	.no-sessions {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-6);
		color: var(--text-tertiary);
		text-align: center;
	}

	.empty-hint {
		font-size: var(--text-xs);
		opacity: 0.7;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Session List
	   ═══════════════════════════════════════════════════════════════════════════ */

	.session-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.session-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		background: rgba(255, 255, 255, 0.03);
		border-radius: var(--radius-md);
	}

	.session-status-dot {
		width: 8px;
		height: 8px;
		background: var(--neon-electric);
		border-radius: 50%;
		box-shadow: 0 0 8px var(--neon-electric);
		flex-shrink: 0;
	}

	.session-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.session-name {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.session-host {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		font-family: 'JetBrains Mono', monospace;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header Connection Indicator
	   ═══════════════════════════════════════════════════════════════════════════ */

	.connection-indicator {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-4);
		background: rgba(107, 114, 128, 0.2);
		border: 1px solid rgba(107, 114, 128, 0.3);
		border-radius: var(--radius-full);
		color: #6b7280;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.connection-indicator.connected {
		background: color-mix(in srgb, var(--neon-electric) 15%, transparent);
		border-color: color-mix(in srgb, var(--neon-electric) 30%, transparent);
		color: var(--neon-electric);
	}

	.connection-indicator.error {
		background: rgba(255, 51, 102, 0.15);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Panorama Status Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.refresh-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-sm);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.refresh-btn:hover:not(:disabled) {
		background: var(--bg-hover);
		border-color: color-mix(in srgb, var(--neon-cyan) 30%, transparent);
		color: var(--neon-cyan);
	}

	.refresh-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.refresh-btn .spin {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	/* Constellation Panel - Art Installation Style */
	.constellation-panel {
		position: relative;
		height: 100%;
		min-height: 650px;
		border-radius: var(--radius-xl);
		overflow: hidden;
		border: 1px solid rgba(0, 245, 255, 0.15);
		box-shadow:
			0 0 60px rgba(0, 245, 255, 0.1),
			0 0 120px rgba(191, 0, 255, 0.05),
			inset 0 0 60px rgba(0, 0, 0, 0.5);
	}

	.constellation-wrapper {
		position: absolute;
		inset: 0;
	}

	.constellation-overlay {
		position: absolute;
		top: 20px;
		right: 20px;
		z-index: 10;
	}

	.refresh-btn.floating {
		width: 44px;
		height: 44px;
		background: rgba(0, 0, 0, 0.6);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: 50%;
		color: rgba(0, 245, 255, 0.8);
		cursor: pointer;
		transition: all 0.3s ease;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.refresh-btn.floating:hover:not(:disabled) {
		background: rgba(0, 245, 255, 0.15);
		border-color: rgba(0, 245, 255, 0.6);
		color: #00f5ff;
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.3);
	}

	.refresh-btn.floating:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Connections Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.connection-status {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.connection-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: var(--radius-md);
		transition: all 0.2s ease;
	}

	.connection-item.active {
		border-color: color-mix(in srgb, var(--neon-electric) 20%, transparent);
	}

	.conn-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: color-mix(in srgb, var(--conn-color) 15%, transparent);
		border-radius: var(--radius-sm);
		color: var(--conn-color);
	}

	.conn-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.conn-name {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.conn-status {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.conn-indicator {
		width: 8px;
		height: 8px;
		background: #6b7280;
		border-radius: 50%;
	}

	.conn-indicator.active {
		background: var(--neon-electric);
		box-shadow: 0 0 8px var(--neon-electric);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Panorama Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.firewall-count {
		padding: var(--space-1) var(--space-2);
		background: var(--bg-hover);
		border: 1px solid color-mix(in srgb, var(--neon-cyan) 20%, transparent);
		border-radius: var(--radius-full);
		font-size: 10px;
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.panorama-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.loading-state {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-2);
		padding: var(--space-4);
		color: var(--text-tertiary);
		font-size: var(--text-sm);
	}

	.loading-state :global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.firewall-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.firewall-item {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.firewall-item:hover {
		background: var(--bg-hover);
		border-color: color-mix(in srgb, var(--neon-cyan) 20%, transparent);
	}

	.firewall-item:not(.connected) {
		opacity: 0.5;
	}

	.fw-status {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: color-mix(in srgb, var(--status-color) 20%, transparent);
		border-radius: var(--radius-sm);
		color: var(--status-color);
	}

	.fw-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 1px;
		min-width: 0;
	}

	.fw-name {
		font-size: var(--text-xs);
		font-weight: 500;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.fw-meta {
		font-size: 10px;
		color: var(--text-tertiary);
	}

	.ha-badge {
		padding: 1px 4px;
		background: rgba(255, 215, 0, 0.2);
		border-radius: 3px;
		font-size: 8px;
		font-weight: 600;
		color: #ffd700;
		text-transform: uppercase;
	}

	.ha-badge.active {
		background: color-mix(in srgb, var(--neon-electric) 20%, transparent);
		color: var(--neon-electric);
	}

	.view-all-link {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-1);
		padding: var(--space-2);
		background: color-mix(in srgb, var(--neon-cyan) 5%, transparent);
		border: 1px solid color-mix(in srgb, var(--neon-cyan) 15%, transparent);
		border-radius: var(--radius-md);
		color: var(--neon-cyan);
		font-size: var(--text-xs);
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.view-all-link:hover {
		background: var(--bg-hover);
		border-color: color-mix(in srgb, var(--neon-cyan) 30%, transparent);
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-4);
		color: var(--text-tertiary);
		font-size: var(--text-sm);
	}

	.panorama-unconfigured {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-6);
		text-align: center;
	}

	.unconfig-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 64px;
		height: 64px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px dashed rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-lg);
		color: var(--text-tertiary);
	}

	.panorama-unconfigured p {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		max-width: 200px;
		margin: 0;
	}

	.config-link {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-4);
		background: color-mix(in srgb, var(--neon-electric) 10%, transparent);
		border: 1px solid color-mix(in srgb, var(--neon-electric) 30%, transparent);
		border-radius: var(--radius-md);
		color: var(--neon-electric);
		font-size: var(--text-xs);
		font-weight: 500;
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.config-link:hover {
		background: color-mix(in srgb, var(--neon-electric) 20%, transparent);
		border-color: color-mix(in srgb, var(--neon-electric) 50%, transparent);
	}


	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1600px) {
		.dashboard-grid {
			grid-template-columns: 1fr 1.5fr 1fr;
		}
	}

	@media (max-width: 1400px) {
		.dashboard-grid {
			grid-template-columns: 1fr;
		}

		.center-column {
			order: -1;
			min-height: 550px;
		}

		.left-column,
		.right-column {
			display: grid;
			grid-template-columns: repeat(2, 1fr);
			gap: var(--space-4);
		}
	}

	@media (max-width: 1000px) {
		.left-column,
		.right-column {
			grid-template-columns: 1fr;
		}

		.stats-row {
			grid-template-columns: repeat(2, 1fr);
		}

		.header-center {
			display: none;
		}

		.center-column {
			min-height: 450px;
		}
	}

	@media (max-width: 640px) {
		.dashboard {
			padding: var(--space-4);
		}

		.stats-row {
			grid-template-columns: 1fr;
		}

		.center-column {
			min-height: 400px;
		}
	}
</style>
