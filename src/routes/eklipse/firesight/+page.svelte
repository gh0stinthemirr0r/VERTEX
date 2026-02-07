<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { fade, fly, slide } from 'svelte/transition';

	// Types
	import type {
		FiresightSnapshot,
		FirewallListEntry,
		FiresightScenario,
		FiresightTab,
		FiresightResponse,
		LoopStatus,
		FiresightAlert,
		FiresightPrediction,
		ResourceSnapshot,
		CounterMetric
	} from '$lib/types/firesight';
	import { DEFAULT_TABS, BUILTIN_SCENARIOS, FIRESIGHT_TOKENS } from '$lib/types/firesight';

	// Tab Components
	import {
		OverviewTab,
		CountersTab,
		ResourcesTab,
		SessionsTab,
		ThreatsTab,
		LogsTab,
		InterfacesTab,
		HaTab,
		GlobalProtectTab,
		VpnTab,
		ConsoleTab,
		PredictionsTab
	} from './components/tabs';

	// Lucide Icons
	import {
		Flame,
		Settings,
		Bell,
		Play,
		Pause,
		RefreshCw,
		ChevronDown,
		AlertTriangle,
		CheckCircle,
		XCircle,
		Wifi,
		WifiOff,
		Cpu,
		HardDrive,
		Users,
		Activity,
		Shield,
		LayoutDashboard,
		ListOrdered,
		Terminal,
		FileText,
		Network,
		RefreshCcw,
		Globe,
		Lock,
		Zap,
		TrendingUp,
		TrendingDown,
		Minus
	} from 'lucide-svelte';

	// State
	let selectedFirewall = $state<string | null>(null);
	let firewalls = $state<FirewallListEntry[]>([]);
	let scenarios = $state<FiresightScenario[]>([]);
	let activeScenario = $state<string>('general_health');
	let activeTab = $state<FiresightTab>('overview');
	let snapshot = $state<FiresightSnapshot | null>(null);
	let loopStatus = $state<LoopStatus | null>(null);
	let alerts = $state<FiresightAlert[]>([]);
	let predictions = $state<FiresightPrediction[]>([]);
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let isLogPanelExpanded = $state(true);
	let showFirewallSelector = $state(false);
	let showScenarioSelector = $state(false);
	let pollInterval: ReturnType<typeof setInterval> | null = null;

	// History tracking for charts
	let resourceHistory = $state<ResourceSnapshot[]>([]);
	const MAX_HISTORY_LENGTH = 120; // 10 minutes at 5s intervals

	// Computed
	let connectionStatus = $derived.by(() => {
		if (!snapshot) return 'disconnected';
		const conn = snapshot.connection;
		if (!conn) return 'disconnected';
		if (conn.circuit_breaker_open) return 'disconnected';
		if (conn.api_healthy && conn.ssh_healthy) return 'connected';
		if (conn.api_healthy || conn.ssh_healthy) return 'degraded';
		return 'disconnected';
	});

	let activeScenarioData = $derived(scenarios.find((s) => s.id === activeScenario));
	let activeScenarioName = $derived(activeScenarioData?.name ?? 'General Health');
	let activeScenarioIcon = $derived(activeScenarioData?.icon ?? '🔍');

	// Lifecycle
	onMount(async () => {
		await loadInitialData();
		startPolling();
	});

	onDestroy(() => {
		stopPolling();
	});

	// Data loading
	async function loadInitialData() {
		isLoading = true;
		error = null;

		try {
			// Load firewalls list
			const fwResponse = await invoke<FiresightResponse<FirewallListEntry[]>>(
				'firesight_get_firewalls'
			);
			if (fwResponse.success && fwResponse.data) {
				firewalls = fwResponse.data;
				if (firewalls.length > 0 && !selectedFirewall) {
					selectedFirewall = firewalls[0].id;
				}
			}

			// Load scenarios
			const scenarioResponse =
				await invoke<FiresightResponse<FiresightScenario[]>>('firesight_get_scenarios');
			if (scenarioResponse.success && scenarioResponse.data) {
				scenarios = scenarioResponse.data;
			}

			// Load initial snapshot if firewall selected
			if (selectedFirewall) {
				await loadSnapshot();
			}
		} catch (e) {
			error = `Failed to load initial data: ${e}`;
			console.error('FIRESIGHT load error:', e);
		} finally {
			isLoading = false;
		}
	}

	async function loadSnapshot() {
		if (!selectedFirewall) return;

		try {
			const response = await invoke<FiresightResponse<FiresightSnapshot>>('firesight_get_snapshot', {
				firewallId: selectedFirewall
			});

			if (response.success && response.data) {
				snapshot = response.data;
				loopStatus = response.data.loop_status;
				alerts = response.data.active_alerts;
				predictions = response.data.predictions;

				// Track resource history for charts
				if (response.data.resources) {
					resourceHistory = [...resourceHistory, response.data.resources].slice(-MAX_HISTORY_LENGTH);
				}
			}
		} catch (e) {
			console.error('Failed to load snapshot:', e);
		}
	}

	// Polling
	function startPolling() {
		stopPolling();
		pollInterval = setInterval(loadSnapshot, 5000);
	}

	function stopPolling() {
		if (pollInterval) {
			clearInterval(pollInterval);
			pollInterval = null;
		}
	}

	// Actions
	async function selectFirewall(id: string) {
		selectedFirewall = id;
		showFirewallSelector = false;
		await loadSnapshot();
	}

	async function selectScenario(id: string) {
		activeScenario = id;
		showScenarioSelector = false;

		if (selectedFirewall) {
			try {
				await invoke('firesight_change_scenario', {
					firewallId: selectedFirewall,
					scenarioId: id
				});
			} catch (e) {
				console.error('Failed to change scenario:', e);
			}
		}
	}

	async function toggleLoop() {
		if (!selectedFirewall) return;

		try {
			if (loopStatus?.running) {
				await invoke('firesight_pause_loop', { firewallId: selectedFirewall });
			} else {
				await invoke('firesight_resume_loop', { firewallId: selectedFirewall });
			}
			await loadSnapshot();
		} catch (e) {
			console.error('Failed to toggle loop:', e);
		}
	}

	async function triggerPoll() {
		if (!selectedFirewall) return;

		try {
			await invoke('firesight_trigger_poll', { firewallId: selectedFirewall });
			await loadSnapshot();
		} catch (e) {
			console.error('Failed to trigger poll:', e);
		}
	}

	// Tab icons mapping
	const tabIcons: Record<FiresightTab, typeof LayoutDashboard> = {
		overview: LayoutDashboard,
		counters: ListOrdered,
		resources: Cpu,
		sessions: Users,
		threats: Shield,
		logs: FileText,
		interfaces: Network,
		ha: RefreshCcw,
		globalprotect: Globe,
		vpn: Lock,
		console: Terminal
	};

	// Format helpers
	function formatNumber(n: number | undefined, decimals = 0): string {
		if (n === undefined) return '--';
		if (n >= 1000000) return `${(n / 1000000).toFixed(1)}M`;
		if (n >= 1000) return `${(n / 1000).toFixed(1)}K`;
		return n.toFixed(decimals);
	}

	function formatPercent(n: number | undefined): string {
		if (n === undefined) return '--%';
		return `${n.toFixed(1)}%`;
	}

	function getHealthColor(value: number, warning = 70, critical = 85): string {
		if (value >= critical) return FIRESIGHT_TOKENS.colors.neonRed;
		if (value >= warning) return FIRESIGHT_TOKENS.colors.neonAmber;
		return FIRESIGHT_TOKENS.colors.neonGreen;
	}
</script>

<div class="firesight-container">
	<!-- Header Bar -->
	<header class="firesight-header">
		<div class="header-left">
			<div class="logo">
				<span class="logo-text">Eklipse</span>
			</div>

			<!-- Firewall Selector -->
			<div class="selector-wrapper">
				<button
					class="selector-button"
					onclick={() => (showFirewallSelector = !showFirewallSelector)}
				>
					<span class="selector-label"
						>{selectedFirewall
							? firewalls.find((f) => f.id === selectedFirewall)?.hostname || selectedFirewall
							: 'Select Firewall'}</span
					>
					<ChevronDown size={16} />
				</button>

				{#if showFirewallSelector}
					<div class="selector-dropdown" transition:slide={{ duration: 150 }}>
						{#each firewalls as fw}
							<button
								class="dropdown-item"
								class:active={fw.id === selectedFirewall}
								onclick={() => selectFirewall(fw.id)}
							>
								<span class="fw-hostname">{fw.hostname}</span>
								<span class="fw-model">{fw.model}</span>
							</button>
						{/each}
						{#if firewalls.length === 0}
							<div class="dropdown-empty">No firewalls configured</div>
						{/if}
					</div>
				{/if}
			</div>

			<!-- Scenario Selector -->
			<div class="selector-wrapper">
				<button
					class="selector-button scenario"
					onclick={() => (showScenarioSelector = !showScenarioSelector)}
				>
					<span class="scenario-icon">{activeScenarioIcon}</span>
					<span class="selector-label">{activeScenarioName}</span>
					<ChevronDown size={16} />
				</button>

				{#if showScenarioSelector}
					<div class="selector-dropdown" transition:slide={{ duration: 150 }}>
						{#each scenarios as scenario}
							<button
								class="dropdown-item"
								class:active={scenario.id === activeScenario}
								onclick={() => selectScenario(scenario.id)}
							>
								<span class="scenario-icon">{scenario.icon}</span>
								<span>{scenario.name}</span>
							</button>
						{/each}
					</div>
				{/if}
			</div>
		</div>

		<div class="header-right">
			<!-- Connection Status -->
			<div class="connection-status" class:connected={connectionStatus === 'connected'}>
				{#if connectionStatus === 'connected'}
					<Wifi size={16} />
					<span>Live</span>
				{:else if connectionStatus === 'degraded'}
					<Wifi size={16} class="warning" />
					<span>Degraded</span>
				{:else}
					<WifiOff size={16} />
					<span>Offline</span>
				{/if}
			</div>

			<!-- Loop Controls -->
			<div class="loop-controls">
				<button class="icon-button" onclick={toggleLoop} title={loopStatus?.running ? 'Pause' : 'Resume'}>
					{#if loopStatus?.running}
						<Pause size={18} />
					{:else}
						<Play size={18} />
					{/if}
				</button>
				<button class="icon-button" onclick={triggerPoll} title="Force Poll">
					<RefreshCw size={18} />
				</button>
			</div>

			<!-- Alert Badge -->
			<button class="alert-badge" class:has-alerts={alerts.length > 0}>
				<Bell size={18} />
				{#if alerts.length > 0}
					<span class="badge-count">{alerts.length}</span>
				{/if}
			</button>

			<!-- Settings -->
			<button class="icon-button">
				<Settings size={18} />
			</button>
		</div>
	</header>

	<!-- Hero Metrics Bar -->
	<div class="hero-metrics-bar">
		<!-- Health -->
		<div class="hero-metric">
			<div class="metric-icon">
				<Activity size={20} style="color: {getHealthColor(snapshot?.resources?.mp_cpu || 0)}" />
			</div>
			<div class="metric-content">
				<span class="metric-value" style="color: {getHealthColor(snapshot?.resources?.mp_cpu || 0)}"
					>{formatPercent(100 - (snapshot?.resources?.mp_cpu || 0))}</span
				>
				<span class="metric-label">Health</span>
			</div>
		</div>

		<!-- Sessions -->
		<div class="hero-metric">
			<div class="metric-icon">
				<Users size={20} />
			</div>
			<div class="metric-content">
				<span class="metric-value">{formatNumber(snapshot?.sessions?.active_sessions)}</span>
				<span class="metric-label">Sessions</span>
				{#if snapshot?.sessions?.cps}
					<span class="metric-sub">+{formatNumber(snapshot.sessions.cps, 1)}/s</span>
				{/if}
			</div>
		</div>

		<!-- CPU -->
		<div class="hero-metric">
			<div class="metric-icon">
				<Cpu
					size={20}
					style="color: {getHealthColor(snapshot?.resources?.mp_cpu || 0)}"
				/>
			</div>
			<div class="metric-content">
				<span
					class="metric-value"
					style="color: {getHealthColor(snapshot?.resources?.mp_cpu || 0)}"
					>{formatPercent(snapshot?.resources?.mp_cpu)}</span
				>
				<span class="metric-label">CPU</span>
				<span class="metric-sub">DP-Avg</span>
			</div>
		</div>

		<!-- Memory -->
		<div class="hero-metric">
			<div class="metric-icon">
				<HardDrive
					size={20}
					style="color: {getHealthColor(snapshot?.resources?.memory_used_pct || 0, 75, 90)}"
				/>
			</div>
			<div class="metric-content">
				<span
					class="metric-value"
					style="color: {getHealthColor(snapshot?.resources?.memory_used_pct || 0, 75, 90)}"
					>{formatPercent(snapshot?.resources?.memory_used_pct)}</span
				>
				<span class="metric-label">Memory</span>
			</div>
		</div>

		<!-- Packet Buffer -->
		<div class="hero-metric">
			<div class="metric-icon">
				<Shield
					size={20}
					style="color: {getHealthColor(snapshot?.resources?.packet_buffer_pct || 0, 40, 60)}"
				/>
			</div>
			<div class="metric-content">
				<span
					class="metric-value"
					style="color: {getHealthColor(snapshot?.resources?.packet_buffer_pct || 0, 40, 60)}"
					>{formatPercent(snapshot?.resources?.packet_buffer_pct)}</span
				>
				<span class="metric-label">Pkt Buf</span>
				{#if snapshot?.pbp?.globally_activated}
					<span class="metric-alert">PBP ACTIVE</span>
				{:else}
					<span class="metric-sub">Normal</span>
				{/if}
			</div>
		</div>
	</div>

	<!-- Tab Navigation -->
	<nav class="tab-navigation">
		{#each DEFAULT_TABS as tab}
			{@const TabIcon = tabIcons[tab.id]}
			<button
				class="tab-button"
				class:active={activeTab === tab.id}
				onclick={() => (activeTab = tab.id)}
			>
				<TabIcon size={16} />
				<span>{tab.label}</span>
			</button>
		{/each}
	</nav>

	<!-- Main Content Area -->
	<div class="main-layout">
		<!-- Content Panel -->
		<main class="content-panel">
			{#if isLoading}
				<div class="loading-state">
					<RefreshCw size={32} class="spin" />
					<span>Loading Eklipse data...</span>
				</div>
			{:else if error}
				<div class="error-state">
					<AlertTriangle size={32} />
					<span>{error}</span>
					<button class="retry-button" onclick={loadInitialData}>Retry</button>
				</div>
			{:else if !selectedFirewall}
				<div class="empty-state">
					<div class="welcome-icon">
						<div class="welcome-ring"></div>
						<div class="welcome-ring inner"></div>
					</div>
					<h2 class="welcome-title">Welcome to <span class="eklipse-text">Eklipse</span></h2>
					<p>Select a firewall to begin monitoring</p>
				</div>
			{:else}
				<!-- Tab Content -->
				<div class="tab-content" transition:fade={{ duration: 150 }}>
					{#if activeTab === 'overview'}
						<OverviewTab
							resources={snapshot?.resources || null}
							sessions={snapshot?.sessions || null}
							pbp={snapshot?.pbp || null}
							alerts={alerts}
							resourceHistory={resourceHistory}
						/>
					{:else if activeTab === 'counters'}
						<CountersTab
							counters={snapshot?.counters || []}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'resources'}
						<ResourcesTab
							resources={snapshot?.resources || null}
							resourceHistory={resourceHistory}
						/>
					{:else if activeTab === 'sessions'}
						<SessionsTab
							sessions={snapshot?.sessions || null}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'threats'}
						<ThreatsTab
							alerts={alerts}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'logs'}
						<LogsTab
							logs={snapshot?.logs || []}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'interfaces'}
						<InterfacesTab
							interfaces={snapshot?.interfaces || []}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'ha'}
						<HaTab
							haState={snapshot?.ha || null}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'globalprotect'}
						<GlobalProtectTab
							gpStats={snapshot?.gp_gateway || null}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'vpn'}
						<VpnTab
							tunnels={snapshot?.ipsec_tunnels || []}
							onRefresh={loadSnapshot}
						/>
					{:else if activeTab === 'console'}
						<ConsoleTab
							firewallId={selectedFirewall || ''}
						/>
					{/if}
				</div>
			{/if}
		</main>

		<!-- Side Panel (Alerts & Predictions) -->
		<aside class="side-panel">
			<div class="panel-section alerts-section">
				<h3>
					<AlertTriangle size={16} />
					Active Alerts
					{#if alerts.length > 0}
						<span class="count">{alerts.length}</span>
					{/if}
				</h3>
				<div class="panel-content">
					{#if alerts.length === 0}
						<div class="empty-panel">
							<CheckCircle size={24} />
							<span>No active alerts</span>
						</div>
					{:else}
						{#each alerts.slice(0, 5) as alert}
							<div class="alert-item" class:critical={alert.severity === 'critical'}>
								<span class="alert-signal">{alert.signal_name}</span>
								<span class="alert-message">{alert.message}</span>
							</div>
						{/each}
					{/if}
				</div>
			</div>

			<div class="panel-section predictions-section">
				<h3>
					<Zap size={16} />
					Predictions
				</h3>
				<div class="panel-content">
					{#if predictions.length === 0}
						<div class="empty-panel">
							<TrendingUp size={24} />
							<span>All metrics stable</span>
						</div>
					{:else}
						{#each predictions as pred}
							<div class="prediction-item">
								<span class="pred-metric">{pred.metric_name}</span>
								<span class="pred-eta">
									{#if pred.eta_seconds}
										~{Math.round(pred.eta_seconds / 60)}m
									{:else}
										Stable
									{/if}
								</span>
								{#if pred.trend === 'rising'}
									<TrendingUp size={14} class="trend-up" />
								{:else if pred.trend === 'falling'}
									<TrendingDown size={14} class="trend-down" />
								{:else}
									<Minus size={14} class="trend-stable" />
								{/if}
							</div>
						{/each}
					{/if}
				</div>
			</div>
		</aside>
	</div>

	<!-- Log Stream Dock -->
	<div class="log-dock" class:expanded={isLogPanelExpanded}>
		<div class="dock-header" onclick={() => (isLogPanelExpanded = !isLogPanelExpanded)}>
			<span class="dock-title">Log Stream</span>
			<div class="dock-controls">
				<span class="loop-indicator">
					{#if loopStatus?.running}
						<span class="pulse"></span>
						Next: {loopStatus?.next_poll_in_secs}s
					{:else}
						Paused
					{/if}
				</span>
				<span class="chevron" class:rotated={!isLogPanelExpanded}>
					<ChevronDown size={16} />
				</span>
			</div>
		</div>
		{#if isLogPanelExpanded}
			<div class="dock-content" transition:slide={{ duration: 200 }}>
				<div class="log-placeholder">
					<FileText size={32} />
					<span>Log stream will appear here</span>
				</div>
			</div>
		{/if}
	</div>
</div>

<style>
	.firesight-container {
		display: flex;
		flex-direction: column;
		height: 100vh;
		background: var(--bg-primary, #0a0e1a);
		color: var(--text-primary, #f0f4ff);
		font-family: var(--font-sans, 'Ubuntu Sans NF', sans-serif);
		overflow: hidden;
	}

	/* Header */
	.firesight-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1.5rem;
		background: var(--glass-bg, rgba(10, 15, 30, 0.65));
		border-bottom: 1px solid var(--border-primary, rgba(0, 245, 255, 0.2));
		backdrop-filter: blur(var(--glass-blur, 20px));
		position: relative;
		overflow: hidden;
	}

	/* Racing light effect on header */
	.firesight-header::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: 0;
		width: 100%;
		height: 1px;
		background: linear-gradient(
			90deg,
			transparent 0%,
			var(--neon-cyan, #00f5ff) 20%,
			var(--neon-violet, #bf00ff) 50%,
			var(--neon-cyan, #00f5ff) 80%,
			transparent 100%
		);
		background-size: 200% 100%;
		animation: racing-light 3s linear infinite;
	}

	@keyframes racing-light {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}

	.header-left,
	.header-right {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.logo {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.logo-icon {
		color: var(--neon-cyan, #00f5ff);
	}

	.logo-text {
		font-family: var(--font-display, 'Hasklug NF', sans-serif);
		font-size: 1.25rem;
		font-weight: 700;
		background: linear-gradient(
			90deg,
			var(--neon-cyan, #00f5ff) 0%,
			var(--neon-violet, #bf00ff) 25%,
			#E040FB 50%,
			var(--neon-violet, #bf00ff) 75%,
			var(--neon-cyan, #00f5ff) 100%
		);
		background-size: 300% 100%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		animation: text-shimmer 12s linear infinite;
	}

	@keyframes text-shimmer {
		0% { background-position: 100% 50%; }
		100% { background-position: -100% 50%; }
	}

	/* Selectors */
	.selector-wrapper {
		position: relative;
	}

	.selector-button {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: var(--bg-hover, rgba(0, 245, 255, 0.05));
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-md, 8px);
		color: var(--text-primary, #f0f4ff);
		font-size: 0.875rem;
		cursor: pointer;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.selector-button:hover {
		background: var(--bg-active, rgba(0, 245, 255, 0.1));
		border-color: var(--border-primary, rgba(0, 245, 255, 0.2));
	}

	.selector-button.scenario {
		background: rgba(191, 0, 255, 0.1);
		border-color: rgba(191, 0, 255, 0.3);
	}

	.scenario-icon {
		font-size: 1rem;
	}

	.selector-dropdown {
		position: absolute;
		top: 100%;
		left: 0;
		min-width: 200px;
		margin-top: 0.25rem;
		padding: 0.5rem;
		background: var(--bg-overlay, rgba(10, 14, 26, 0.95));
		border: 1px solid var(--border-primary, rgba(0, 245, 255, 0.2));
		border-radius: var(--radius-md, 8px);
		z-index: 1000;
		backdrop-filter: blur(var(--glass-blur, 20px));
		box-shadow: var(--shadow-lg, 0 8px 16px rgba(0, 0, 0, 0.35));
	}

	.dropdown-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: none;
		border: none;
		border-radius: var(--radius-sm, 6px);
		color: var(--text-secondary, #a0aec0);
		font-size: 0.875rem;
		cursor: pointer;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.dropdown-item:hover {
		background: var(--bg-hover, rgba(0, 245, 255, 0.05));
		color: var(--text-primary, #f0f4ff);
	}

	.dropdown-item.active {
		background: var(--bg-selected, rgba(0, 245, 255, 0.15));
		color: var(--neon-cyan, #00f5ff);
	}

	.fw-model {
		margin-left: auto;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.dropdown-empty {
		padding: 1rem;
		text-align: center;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.875rem;
	}

	/* Connection Status */
	.connection-status {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.75rem;
		background: var(--color-error-bg, rgba(255, 51, 102, 0.1));
		border: 1px solid var(--color-error-border, rgba(255, 51, 102, 0.3));
		border-radius: var(--radius-full, 100px);
		font-size: 0.75rem;
		color: var(--color-error, #ff3366);
	}

	.connection-status.connected {
		background: var(--color-success-bg, rgba(0, 255, 170, 0.1));
		border-color: var(--color-success-border, rgba(0, 255, 170, 0.3));
		color: var(--color-success, #00ffaa);
	}

	.connection-status .warning {
		color: var(--color-warning, #ffaa00);
	}

	/* Icon Buttons */
	.icon-button {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: var(--bg-hover, rgba(0, 245, 255, 0.05));
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-md, 8px);
		color: var(--text-secondary, #a0aec0);
		cursor: pointer;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.icon-button:hover {
		background: var(--bg-active, rgba(0, 245, 255, 0.1));
		border-color: var(--border-primary, rgba(0, 245, 255, 0.2));
		color: var(--neon-cyan, #00f5ff);
	}

	/* Alert Badge */
	.alert-badge {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: var(--bg-hover, rgba(0, 245, 255, 0.05));
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-md, 8px);
		color: var(--text-secondary, #a0aec0);
		cursor: pointer;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.alert-badge.has-alerts {
		background: var(--color-error-bg, rgba(255, 51, 102, 0.1));
		border-color: var(--color-error-border, rgba(255, 51, 102, 0.3));
		color: var(--color-error, #ff3366);
	}

	.badge-count {
		position: absolute;
		top: -4px;
		right: -4px;
		min-width: 18px;
		height: 18px;
		padding: 0 4px;
		background: var(--color-error, #ff3366);
		border-radius: var(--radius-full, 9px);
		font-size: 0.625rem;
		font-weight: 600;
		color: var(--text-inverse, #0a0e1a);
		display: flex;
		align-items: center;
		justify-content: center;
	}

	/* Hero Metrics Bar */
	.hero-metrics-bar {
		display: flex;
		gap: 1rem;
		padding: 1rem 1.5rem;
		background: var(--bg-secondary, #0f1424);
		border-bottom: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
	}

	.hero-metric {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		background: var(--glass-bg, rgba(10, 15, 30, 0.65));
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg, 12px);
		flex: 1;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.hero-metric:hover {
		background: var(--bg-hover, rgba(0, 245, 255, 0.05));
		border-color: var(--border-primary, rgba(0, 245, 255, 0.2));
		box-shadow: var(--shadow-neon-cyan-sm, 0 0 10px rgba(0, 245, 255, 0.4));
	}

	/* Racing light effect on metric cards */
	.hero-metric {
		position: relative;
		overflow: hidden;
	}

	.hero-metric::before {
		content: '';
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 2px;
		background: linear-gradient(
			90deg,
			transparent,
			var(--neon-cyan, #00f5ff),
			transparent
		);
		animation: metric-scan 4s ease-in-out infinite;
		opacity: 0;
	}

	.hero-metric:hover::before {
		opacity: 1;
	}

	@keyframes metric-scan {
		0% { left: -100%; }
		100% { left: 100%; }
	}

	.metric-icon {
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.metric-content {
		display: flex;
		flex-direction: column;
	}

	.metric-value {
		font-family: var(--font-mono, 'JetBrains Mono NF', monospace);
		font-size: 1.25rem;
		font-weight: 600;
		color: var(--neon-cyan, #00f5ff);
	}

	.metric-label {
		font-size: 0.6875rem;
		color: var(--text-tertiary, #64748b);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.metric-sub {
		font-size: 0.625rem;
		color: var(--text-muted, #475569);
	}

	.metric-alert {
		font-size: 0.625rem;
		color: var(--color-error, #ff3366);
		font-weight: 600;
		animation: pulse 1s ease-in-out infinite;
	}

	@keyframes pulse {
		0%,
		100% {
			opacity: 1;
		}
		50% {
			opacity: 0.5;
		}
	}

	/* Tab Navigation */
	.tab-navigation {
		display: flex;
		gap: 0.25rem;
		padding: 0.5rem 1.5rem;
		background: var(--bg-tertiary, #141a2e);
		border-bottom: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		overflow-x: auto;
	}

	.tab-button {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.875rem;
		background: none;
		border: none;
		border-radius: var(--radius-sm, 6px);
		color: var(--text-tertiary, #64748b);
		font-size: 0.8125rem;
		cursor: pointer;
		white-space: nowrap;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.tab-button:hover {
		background: var(--bg-hover, rgba(0, 245, 255, 0.05));
		color: var(--text-primary, #f0f4ff);
	}

	.tab-button.active {
		background: var(--bg-selected, rgba(0, 245, 255, 0.15));
		color: var(--neon-cyan, #00f5ff);
	}

	/* Main Layout */
	.main-layout {
		display: flex;
		flex: 1;
		overflow: hidden;
	}

	.content-panel {
		flex: 1;
		padding: 1.5rem;
		overflow-y: auto;
	}

	/* Side Panel */
	.side-panel {
		width: 280px;
		background: var(--bg-secondary, #0f1424);
		border-left: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		display: flex;
		flex-direction: column;
		overflow: hidden;
		position: relative;
	}

	/* Racing light on side panel */
	.side-panel::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		width: 1px;
		height: 100%;
		background: linear-gradient(
			180deg,
			transparent 0%,
			var(--neon-violet, #bf00ff) 30%,
			var(--neon-cyan, #00f5ff) 70%,
			transparent 100%
		);
		background-size: 100% 300%;
		animation: vertical-racing 5s ease-in-out infinite;
	}

	@keyframes vertical-racing {
		0%, 100% { background-position: 0 0; }
		50% { background-position: 0 100%; }
	}

	.panel-section {
		display: flex;
		flex-direction: column;
		flex: 1;
		overflow: hidden;
	}

	.panel-section h3 {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		margin: 0;
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--text-secondary, #a0aec0);
		text-transform: uppercase;
		letter-spacing: var(--tracking-wider, 0.05em);
		border-bottom: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
	}

	.panel-section .count {
		margin-left: auto;
		padding: 0.125rem 0.5rem;
		background: var(--color-error-bg, rgba(255, 51, 102, 0.1));
		border-radius: var(--radius-full, 100px);
		font-size: 0.625rem;
		color: var(--color-error, #ff3366);
	}

	.panel-content {
		flex: 1;
		padding: 0.5rem;
		overflow-y: auto;
	}

	.empty-panel {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 2rem;
		color: var(--text-muted, #475569);
		font-size: 0.8125rem;
	}

	.alert-item {
		padding: 0.75rem;
		background: var(--color-warning-bg, rgba(255, 170, 0, 0.1));
		border: 1px solid var(--color-warning-border, rgba(255, 170, 0, 0.3));
		border-radius: var(--radius-md, 8px);
		margin-bottom: 0.5rem;
	}

	.alert-item.critical {
		background: var(--color-error-bg, rgba(255, 51, 102, 0.1));
		border-color: var(--color-error-border, rgba(255, 51, 102, 0.3));
	}

	.alert-signal {
		display: block;
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--color-warning, #ffaa00);
		margin-bottom: 0.25rem;
	}

	.alert-item.critical .alert-signal {
		color: var(--color-error, #ff3366);
	}

	.alert-message {
		font-size: 0.75rem;
		color: var(--text-secondary, #a0aec0);
	}

	.prediction-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(191, 0, 255, 0.1);
		border: 1px solid rgba(191, 0, 255, 0.2);
		border-radius: var(--radius-sm, 6px);
		margin-bottom: 0.375rem;
		font-size: 0.75rem;
	}

	.pred-metric {
		flex: 1;
		color: var(--text-secondary, #a0aec0);
	}

	.pred-eta {
		color: var(--neon-violet, #bf00ff);
		font-family: var(--font-mono, 'JetBrains Mono NF', monospace);
	}

	.trend-up {
		color: var(--color-error, #ff3366);
	}

	.trend-down {
		color: var(--color-success, #00ffaa);
	}

	.trend-stable {
		color: var(--text-muted, #475569);
	}

	/* Log Dock */
	.log-dock {
		background: var(--bg-secondary, #0f1424);
		border-top: 1px solid var(--border-primary, rgba(0, 245, 255, 0.2));
		position: relative;
		overflow: hidden;
	}

	/* Racing light on log dock */
	.log-dock::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		height: 1px;
		background: linear-gradient(
			90deg,
			transparent 0%,
			var(--neon-cyan, #00f5ff) 50%,
			transparent 100%
		);
		background-size: 200% 100%;
		animation: racing-light 4s linear infinite reverse;
	}

	.dock-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1rem;
		cursor: pointer;
		user-select: none;
	}

	.dock-title {
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--text-secondary, #a0aec0);
		text-transform: uppercase;
		letter-spacing: var(--tracking-wider, 0.05em);
	}

	.dock-controls {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.loop-indicator {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.6875rem;
		color: var(--text-muted, #475569);
	}

	.loop-indicator .pulse {
		width: 6px;
		height: 6px;
		background: var(--color-success, #00ffaa);
		border-radius: 50%;
		animation: pulse 1s ease-in-out infinite;
		box-shadow: 0 0 8px var(--color-success, #00ffaa);
	}

	.dock-controls .chevron {
		display: inline-flex;
		color: var(--text-tertiary, #64748b);
		transition: transform var(--duration-fast, 150ms) var(--ease-out);
	}

	.dock-controls .chevron.rotated {
		transform: rotate(180deg);
	}

	.dock-content {
		height: 150px;
		overflow: hidden;
		background: var(--bg-primary, #0a0e1a);
	}

	.log-placeholder {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.5rem;
		color: var(--text-muted, #475569);
		font-size: 0.8125rem;
	}

	/* States */
	.loading-state,
	.error-state,
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 1rem;
		color: var(--text-tertiary, #64748b);
	}

	.loading-state :global(.spin) {
		color: var(--neon-cyan, #00f5ff);
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	.error-state {
		color: var(--color-error, #ff3366);
	}

	.retry-button {
		padding: 0.5rem 1rem;
		background: var(--color-error-bg, rgba(255, 51, 102, 0.1));
		border: 1px solid var(--color-error-border, rgba(255, 51, 102, 0.3));
		border-radius: var(--radius-sm, 6px);
		color: var(--color-error, #ff3366);
		cursor: pointer;
		transition: all var(--duration-fast, 150ms) var(--ease-out);
	}

	.retry-button:hover {
		background: rgba(255, 51, 102, 0.2);
	}

	.empty-state h2 {
		margin: 0;
		font-size: 1.5rem;
		font-family: var(--font-display, 'Hasklug NF', sans-serif);
		color: var(--text-primary, #f0f4ff);
	}

	.empty-state p {
		margin: 0;
		color: var(--text-tertiary, #64748b);
	}

	/* Welcome Icon */
	.welcome-icon {
		position: relative;
		width: 80px;
		height: 80px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.welcome-ring {
		position: absolute;
		width: 80px;
		height: 80px;
		border-radius: 50%;
		border: 2px solid transparent;
		background: linear-gradient(135deg, var(--neon-cyan, #00f5ff), var(--neon-violet, #bf00ff), #E040FB) border-box;
		-webkit-mask: linear-gradient(#fff 0 0) padding-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		animation: ring-rotate 8s linear infinite;
	}

	.welcome-ring.inner {
		width: 55px;
		height: 55px;
		animation-direction: reverse;
		animation-duration: 6s;
	}

	@keyframes ring-rotate {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	/* Welcome Title with Color-changing Eklipse */
	.welcome-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.eklipse-text {
		background: linear-gradient(
			90deg,
			var(--neon-cyan, #00f5ff) 0%,
			var(--neon-violet, #bf00ff) 25%,
			#E040FB 50%,
			var(--neon-violet, #bf00ff) 75%,
			var(--neon-cyan, #00f5ff) 100%
		);
		background-size: 300% 100%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		animation: text-shimmer 12s linear infinite;
	}

	/* Tab Content */
	.tab-content {
		height: 100%;
	}

	.overview-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 1rem;
		height: 100%;
	}

	.chart-card {
		background: var(--glass-bg, rgba(10, 15, 30, 0.65));
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg, 12px);
		padding: 1rem;
		backdrop-filter: blur(var(--glass-blur-light, 10px));
	}

	.chart-card h3 {
		margin: 0 0 0.75rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--text-primary, #f0f4ff);
	}

	.chart-placeholder {
		display: flex;
		align-items: center;
		justify-content: center;
		height: calc(100% - 2rem);
		background: var(--bg-tertiary, #141a2e);
		border-radius: var(--radius-md, 8px);
		color: var(--text-muted, #475569);
		font-size: 0.8125rem;
	}

	.tab-placeholder {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 1rem;
		color: var(--text-muted, #475569);
	}

	.tab-placeholder h3 {
		margin: 0;
		color: var(--text-secondary, #a0aec0);
	}

	.tab-placeholder p {
		margin: 0;
		font-size: 0.875rem;
	}

	.tab-placeholder.console {
		background: var(--bg-primary, #0a0e1a);
		border-radius: var(--radius-md, 8px);
	}

	/* Loop controls */
	.loop-controls {
		display: flex;
		gap: 0.25rem;
	}

	/* Scrollbar styling */
	.content-panel::-webkit-scrollbar,
	.panel-content::-webkit-scrollbar {
		width: 6px;
	}

	.content-panel::-webkit-scrollbar-track,
	.panel-content::-webkit-scrollbar-track {
		background: var(--bg-secondary, #0f1424);
	}

	.content-panel::-webkit-scrollbar-thumb,
	.panel-content::-webkit-scrollbar-thumb {
		background: linear-gradient(180deg, var(--neon-cyan, #00f5ff), var(--neon-violet, #bf00ff));
		border-radius: 3px;
	}
</style>
