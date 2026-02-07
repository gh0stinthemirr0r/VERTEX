<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { invoke } from '@tauri-apps/api/core';
	import type { OmnnisSession, ScenarioConfig, WarningTier, TimeSeriesData } from '$lib/types/omnnis';
	import { SCENARIOS, OMNNIS_TOKENS } from '$lib/types/omnnis';
	import ScenarioSelector from './ScenarioSelector.svelte';
	import MetricDashboard from './views/MetricDashboard.svelte';
	import CommandConsole from './views/CommandConsole.svelte';
	import AlertFeed from './views/AlertFeed.svelte';
	import ResourceGauges from './views/ResourceGauges.svelte';
	import TimeSeriesChart from './views/TimeSeriesChart.svelte';
	import {
		Eye,
		Power,
		Activity,
		AlertTriangle,
		Terminal,
		BarChart3,
		Gauge,
		Bell,
		Settings,
		Maximize2,
		Minimize2,
		ChevronDown,
		Wifi,
		WifiOff,
		Clock,
		Download
	} from 'lucide-svelte';
	import OmnnisExportModal from './OmnnisExportModal.svelte';

	interface Props {
		session: OmnnisSession;
		onDisconnect: () => void;
		onSessionUpdate?: () => void;
	}

	let { session, onDisconnect, onSessionUpdate }: Props = $props();

	// State
	let activeScenario = $state(session.activeScenario);
	let activeView = $state<'dashboard' | 'console' | 'alerts'>('dashboard');
	let showSettings = $state(false);
	let showExportModal = $state(false);
	let isFullscreen = $state(false);
	let uptime = $state(0);

	// Update uptime every second
	$effect(() => {
		const interval = setInterval(() => {
			uptime = Math.floor((Date.now() - new Date(session.startedAt).getTime()) / 1000);
		}, 1000);

		return () => clearInterval(interval);
	});

	// Computed
	let activeWarnings = $derived(session.warnings.filter(w => !w.acknowledged));
	let criticalCount = $derived(activeWarnings.filter(w => w.tier === 'critical' || w.tier === 'emergency').length);

	// Format uptime
	function formatUptime(seconds: number): string {
		const hours = Math.floor(seconds / 3600);
		const minutes = Math.floor((seconds % 3600) / 60);
		const secs = seconds % 60;

		if (hours > 0) {
			return `${hours}h ${minutes}m ${secs}s`;
		}
		if (minutes > 0) {
			return `${minutes}m ${secs}s`;
		}
		return `${secs}s`;
	}

	async function handleScenarioChange(scenarioId: string) {
		try {
			await invoke('omnnis_switch_scenario', {
				sessionId: session.id,
				scenarioId
			});
			activeScenario = scenarioId;
			onSessionUpdate?.();
		} catch (err) {
			console.error('Failed to switch scenario:', err);
		}
	}

	function handleWarningUpdate() {
		// Trigger session refresh when warnings are updated
		onSessionUpdate?.();
	}

	function getChannelStatusColor(status: string): string {
		switch (status) {
			case 'connected': return OMNNIS_TOKENS.colors.neonGreen;
			case 'connecting': return OMNNIS_TOKENS.colors.neonGold;
			case 'error': return OMNNIS_TOKENS.colors.neonRed;
			default: return OMNNIS_TOKENS.colors.statusUnknown;
		}
	}
</script>

<div class="omnnis-shell" class:fullscreen={isFullscreen}>
	<!-- Header Bar -->
	<header class="shell-header">
		<div class="header-left">
			<div class="brand">
				<Eye size={24} />
				<span class="brand-name">Omnnis</span>
			</div>

			<div class="target-info">
				<span class="target-name">{session.firewallTarget.displayName}</span>
				<span class="target-host">{session.firewallTarget.host}</span>
			</div>
		</div>

		<div class="header-center">
			<ScenarioSelector
				currentScenario={activeScenario}
				onSelect={handleScenarioChange}
			/>
		</div>

		<div class="header-right">
			<!-- Channel Status -->
			<div class="channel-status">
				<div class="channel" title="API Channel">
					<Wifi size={14} />
					<span
						class="status-dot"
						style="background: {getChannelStatusColor(session.apiChannelStatus)}"
					></span>
				</div>
				<div class="channel" title="SSH Channel">
					<Terminal size={14} />
					<span
						class="status-dot"
						style="background: {getChannelStatusColor(session.sshChannelStatus)}"
					></span>
				</div>
			</div>

			<!-- Uptime -->
			<div class="uptime">
				<Clock size={14} />
				<span>{formatUptime(uptime)}</span>
			</div>

			<!-- Warnings Indicator -->
			{#if activeWarnings.length > 0}
				<button
					class="warning-indicator"
					class:critical={criticalCount > 0}
					onclick={() => activeView = 'alerts'}
				>
					<Bell size={16} />
					<span class="warning-count">{activeWarnings.length}</span>
				</button>
			{/if}

			<!-- Export Button -->
			<button class="export-btn" onclick={() => showExportModal = true} title="Export Report">
				<Download size={16} />
				<span>Export</span>
			</button>

			<!-- Controls -->
			<div class="controls">
				<button class="control-btn" onclick={() => isFullscreen = !isFullscreen} title="Toggle Fullscreen">
					{#if isFullscreen}
						<Minimize2 size={18} />
					{:else}
						<Maximize2 size={18} />
					{/if}
				</button>
				<button class="control-btn" onclick={() => showSettings = !showSettings} title="Settings">
					<Settings size={18} />
				</button>
				<button class="control-btn danger" onclick={onDisconnect} title="Disconnect">
					<Power size={18} />
				</button>
			</div>
		</div>
	</header>

	<!-- View Tabs -->
	<nav class="view-tabs">
		<button
			class="view-tab"
			class:active={activeView === 'dashboard'}
			onclick={() => activeView = 'dashboard'}
		>
			<BarChart3 size={16} />
			<span>Dashboard</span>
		</button>
		<button
			class="view-tab"
			class:active={activeView === 'console'}
			onclick={() => activeView = 'console'}
		>
			<Terminal size={16} />
			<span>Console</span>
		</button>
		<button
			class="view-tab"
			class:active={activeView === 'alerts'}
			onclick={() => activeView = 'alerts'}
		>
			<Bell size={16} />
			<span>Alerts</span>
			{#if activeWarnings.length > 0}
				<span class="tab-badge">{activeWarnings.length}</span>
			{/if}
		</button>
	</nav>

	<!-- Main Content Area -->
	<main class="shell-content">
		{#if activeView === 'dashboard'}
			<div class="dashboard-view" transition:fade={{ duration: 150 }}>
				<div class="dashboard-grid">
					<div class="grid-item metrics">
						<MetricDashboard scenario={activeScenario} />
					</div>
					<div class="grid-item gauges">
						<ResourceGauges />
					</div>
					<div class="grid-item charts">
						<TimeSeriesChart title="Resource Trends" showPredictions={true} />
					</div>
					<div class="grid-item console-preview">
						<CommandConsole compact sessionId={session.id} />
					</div>
				</div>
			</div>
		{:else if activeView === 'console'}
			<div class="console-view" transition:fade={{ duration: 150 }}>
				<CommandConsole sessionId={session.id} />
			</div>
		{:else if activeView === 'alerts'}
			<div class="alerts-view" transition:fade={{ duration: 150 }}>
				<AlertFeed warnings={session.warnings} sessionId={session.id} onWarningUpdate={handleWarningUpdate} />
			</div>
		{/if}
	</main>

	<!-- Racing Light Effect -->
	<div class="racing-light"></div>
</div>

<!-- Export Modal -->
{#if showExportModal}
	<OmnnisExportModal
		sessionId={session.id}
		firewallHost={session.firewallTarget.host}
		firewallDisplayName={session.firewallTarget.displayName}
		activeScenario={activeScenario}
		onClose={() => showExportModal = false}
	/>
{/if}

<style>
	.omnnis-shell {
		display: flex;
		flex-direction: column;
		height: 100vh;
		background: var(--omnnis-bg-primary, #0a0e1a);
		position: relative;
		overflow: hidden;
	}

	.omnnis-shell.fullscreen {
		position: fixed;
		inset: 0;
		z-index: 9999;
	}

	/* Header */
	.shell-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(17, 24, 39, 0.8);
		border-bottom: 1px solid rgba(255, 255, 255, 0.08);
		backdrop-filter: blur(10px);
		z-index: 100;
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 1.5rem;
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #00E5FF;
	}

	.brand-name {
		font-family: 'Orbitron', sans-serif;
		font-size: 1rem;
		font-weight: 600;
		letter-spacing: 0.15em;
		background: linear-gradient(90deg, #00E5FF, #B388FF, #E040FB, #00E5FF);
		background-size: 300% 100%;
		-webkit-background-clip: text;
		background-clip: text;
		-webkit-text-fill-color: transparent;
		animation: brand-shimmer 12s linear infinite;
	}

	@keyframes brand-shimmer {
		0% { background-position: 100% 50%; }
		100% { background-position: -100% 50%; }
	}

	.target-info {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.target-name {
		font-weight: 500;
		font-size: 0.875rem;
		color: #fff;
	}

	.target-host {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.header-center {
		flex: 1;
		display: flex;
		justify-content: center;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.channel-status {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.03);
		border-radius: 8px;
	}

	.channel {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.status-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}

	.uptime {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.warning-indicator {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 215, 64, 0.1);
		border: 1px solid rgba(255, 215, 64, 0.3);
		border-radius: 8px;
		color: #FFD740;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.warning-indicator.critical {
		background: rgba(255, 23, 68, 0.1);
		border-color: rgba(255, 23, 68, 0.3);
		color: #FF1744;
		animation: pulse-warning 2s ease-in-out infinite;
	}

	@keyframes pulse-warning {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.6; }
	}

	.warning-count {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		font-weight: 600;
	}

	.export-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.875rem;
		background: linear-gradient(135deg, rgba(179, 136, 255, 0.1), rgba(224, 64, 251, 0.1));
		border: 1px solid rgba(179, 136, 255, 0.3);
		border-radius: 8px;
		color: #B388FF;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.export-btn:hover {
		background: linear-gradient(135deg, rgba(179, 136, 255, 0.2), rgba(224, 64, 251, 0.2));
		border-color: #B388FF;
		box-shadow: 0 0 20px rgba(179, 136, 255, 0.3);
	}

	.controls {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.control-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.control-btn:hover {
		background: rgba(255, 255, 255, 0.08);
		color: #fff;
	}

	.control-btn.danger:hover {
		background: rgba(255, 23, 68, 0.1);
		border-color: rgba(255, 23, 68, 0.3);
		color: #FF1744;
	}

	/* View Tabs */
	.view-tabs {
		display: flex;
		gap: 0.25rem;
		padding: 0.5rem 1rem;
		background: rgba(17, 24, 39, 0.5);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.view-tab {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 1rem;
		background: transparent;
		border: none;
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.view-tab:hover {
		background: rgba(255, 255, 255, 0.05);
		color: rgba(255, 255, 255, 0.8);
	}

	.view-tab.active {
		background: rgba(0, 229, 255, 0.1);
		color: #00E5FF;
	}

	.tab-badge {
		padding: 0.125rem 0.375rem;
		background: #FF1744;
		border-radius: 100px;
		font-size: 0.6875rem;
		font-weight: 600;
		color: #fff;
	}

	/* Main Content */
	.shell-content {
		flex: 1;
		overflow: hidden;
		padding: 1rem;
	}

	.dashboard-view,
	.console-view,
	.alerts-view {
		height: 100%;
	}

	.dashboard-grid {
		display: grid;
		grid-template-columns: 1fr 300px;
		grid-template-rows: auto 1fr auto;
		gap: 1rem;
		height: 100%;
	}

	.grid-item {
		background: rgba(17, 24, 39, 0.6);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 12px;
		overflow: hidden;
	}

	.grid-item.metrics {
		grid-column: 1;
		grid-row: 1;
	}

	.grid-item.gauges {
		grid-column: 2;
		grid-row: 1 / span 3;
	}

	.grid-item.charts {
		grid-column: 1;
		grid-row: 2;
	}

	.grid-item.console-preview {
		grid-column: 1;
		grid-row: 3;
		max-height: 250px;
	}

	/* Racing Light */
	.racing-light {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 3px;
		background: linear-gradient(90deg,
			transparent 0%,
			#00E5FF 15%,
			#B388FF 35%,
			#E040FB 50%,
			#B388FF 65%,
			#00E5FF 85%,
			transparent 100%
		);
		background-size: 200% 100%;
		animation: racing 2.5s linear infinite;
		opacity: 0.8;
		box-shadow: 0 0 10px rgba(0, 229, 255, 0.5), 0 0 20px rgba(179, 136, 255, 0.3);
	}

	.racing-light::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background: inherit;
		filter: blur(4px);
		opacity: 0.6;
	}

	@keyframes racing {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}
</style>
