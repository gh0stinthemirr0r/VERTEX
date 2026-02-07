<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { ResourceSnapshot, SessionMetrics, PbpStatus, FiresightAlert } from '$lib/types/firesight';
	import { FIRESIGHT_TOKENS } from '$lib/types/firesight';
	import { Activity, Users, Cpu, HardDrive, Shield, TrendingUp, TrendingDown, Minus } from 'lucide-svelte';

	// Props
	interface Props {
		resources: ResourceSnapshot | null;
		sessions: SessionMetrics | null;
		pbp: PbpStatus | null;
		alerts: FiresightAlert[];
		resourceHistory?: ResourceSnapshot[];
	}

	let { resources, sessions, pbp, alerts, resourceHistory = [] }: Props = $props();

	// Computed values
	let avgDpCpu = $derived(() => {
		if (!resources?.dp_cpu || resources.dp_cpu.length === 0) return 0;
		const sum = resources.dp_cpu.reduce((acc, dp) => acc + dp.utilization_pct, 0);
		return sum / resources.dp_cpu.length;
	});

	let sessionTrend = $derived(() => {
		if (!sessions) return 0;
		// Simplified trend calculation
		return sessions.cps > 100 ? 1 : sessions.cps < -50 ? -1 : 0;
	});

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

	// Generate sparkline points from history
	function generateSparklinePath(data: number[], width: number, height: number): string {
		if (data.length < 2) return '';
		const max = Math.max(...data, 1);
		const min = Math.min(...data, 0);
		const range = max - min || 1;
		const xStep = width / (data.length - 1);

		const points = data.map((v, i) => {
			const x = i * xStep;
			const y = height - ((v - min) / range) * height;
			return `${x},${y}`;
		});

		return `M ${points.join(' L ')}`;
	}

	// Extract CPU history from resource history
	let cpuHistory = $derived(() => {
		return resourceHistory.slice(-30).map(r => r.mp_cpu);
	});

	let memoryHistory = $derived(() => {
		return resourceHistory.slice(-30).map(r => r.memory_used_pct);
	});

	let pbpHistory = $derived(() => {
		return resourceHistory.slice(-30).map(r => r.packet_buffer_pct);
	});
</script>

<div class="overview-tab" transition:fade={{ duration: 150 }}>
	<!-- Quick Stats Grid -->
	<div class="stats-grid">
		<!-- CPU Card -->
		<div class="stat-card">
			<div class="stat-header">
				<Cpu size={18} style="color: {getHealthColor(avgDpCpu())}" />
				<span class="stat-title">Dataplane CPU</span>
			</div>
			<div class="stat-value" style="color: {getHealthColor(avgDpCpu())}">
				{formatPercent(avgDpCpu())}
			</div>
			<div class="stat-sparkline">
				<svg viewBox="0 0 100 30" preserveAspectRatio="none">
					<path
						d={generateSparklinePath(cpuHistory(), 100, 30)}
						fill="none"
						stroke={getHealthColor(avgDpCpu())}
						stroke-width="1.5"
						stroke-linecap="round"
					/>
				</svg>
			</div>
			<div class="stat-detail">
				{#if resources?.dp_cpu}
					{resources.dp_cpu.length} cores active
				{:else}
					--
				{/if}
			</div>
		</div>

		<!-- Memory Card -->
		<div class="stat-card">
			<div class="stat-header">
				<HardDrive size={18} style="color: {getHealthColor(resources?.memory_used_pct || 0, 75, 90)}" />
				<span class="stat-title">Memory</span>
			</div>
			<div class="stat-value" style="color: {getHealthColor(resources?.memory_used_pct || 0, 75, 90)}">
				{formatPercent(resources?.memory_used_pct)}
			</div>
			<div class="stat-sparkline">
				<svg viewBox="0 0 100 30" preserveAspectRatio="none">
					<path
						d={generateSparklinePath(memoryHistory(), 100, 30)}
						fill="none"
						stroke={getHealthColor(resources?.memory_used_pct || 0, 75, 90)}
						stroke-width="1.5"
						stroke-linecap="round"
					/>
				</svg>
			</div>
			<div class="stat-detail">
				{#if resources}
					{formatNumber(resources.memory_used_mb)} / {formatNumber(resources.memory_total_mb)} MB
				{:else}
					--
				{/if}
			</div>
		</div>

		<!-- Sessions Card -->
		<div class="stat-card">
			<div class="stat-header">
				<Users size={18} />
				<span class="stat-title">Sessions</span>
				{#if sessionTrend() > 0}
					<TrendingUp size={14} class="trend-up" />
				{:else if sessionTrend() < 0}
					<TrendingDown size={14} class="trend-down" />
				{:else}
					<Minus size={14} class="trend-stable" />
				{/if}
			</div>
			<div class="stat-value">
				{formatNumber(sessions?.active_sessions)}
			</div>
			<div class="stat-progress">
				<div
					class="progress-bar"
					style="width: {sessions?.utilization_pct || 0}%; background: {getHealthColor(sessions?.utilization_pct || 0, 70, 90)}"
				></div>
			</div>
			<div class="stat-detail">
				{formatPercent(sessions?.utilization_pct)} of {formatNumber(sessions?.max_sessions)}
			</div>
		</div>

		<!-- Packet Buffer Card -->
		<div class="stat-card" class:alert={pbp?.globally_activated}>
			<div class="stat-header">
				<Shield size={18} style="color: {getHealthColor(resources?.packet_buffer_pct || 0, 40, 60)}" />
				<span class="stat-title">Packet Buffer</span>
				{#if pbp?.globally_activated}
					<span class="alert-badge">PBP ACTIVE</span>
				{/if}
			</div>
			<div class="stat-value" style="color: {getHealthColor(resources?.packet_buffer_pct || 0, 40, 60)}">
				{formatPercent(resources?.packet_buffer_pct)}
			</div>
			<div class="stat-sparkline">
				<svg viewBox="0 0 100 30" preserveAspectRatio="none">
					<path
						d={generateSparklinePath(pbpHistory(), 100, 30)}
						fill="none"
						stroke={getHealthColor(resources?.packet_buffer_pct || 0, 40, 60)}
						stroke-width="1.5"
						stroke-linecap="round"
					/>
				</svg>
			</div>
			<div class="stat-detail">
				{#if pbp?.activated_zones && pbp.activated_zones.length > 0}
					{pbp.activated_zones.length} zone(s) activated
				{:else}
					Normal operation
				{/if}
			</div>
		</div>
	</div>

	<!-- Charts Row -->
	<div class="charts-row">
		<!-- CPU Trend Chart -->
		<div class="chart-card">
			<h3>CPU Utilization Trend</h3>
			<div class="chart-area">
				{#if resources?.dp_cpu && resources.dp_cpu.length > 0}
					<div class="dp-bars">
						{#each resources.dp_cpu as dp}
							<div class="dp-bar">
								<div class="bar-label">DP{dp.dp_id}</div>
								<div class="bar-track">
									<div
										class="bar-fill"
										style="height: {dp.utilization_pct}%; background: {getHealthColor(dp.utilization_pct)}"
									></div>
								</div>
								<div class="bar-value">{dp.utilization_pct.toFixed(0)}%</div>
							</div>
						{/each}
					</div>
				{:else}
					<div class="chart-placeholder">No CPU data available</div>
				{/if}
			</div>
		</div>

		<!-- Session Rate Chart -->
		<div class="chart-card">
			<h3>Session Metrics</h3>
			<div class="chart-area">
				<div class="session-metrics">
					<div class="session-metric">
						<span class="metric-label">TCP Active</span>
						<span class="metric-value">{formatNumber(sessions?.tcp_active)}</span>
					</div>
					<div class="session-metric">
						<span class="metric-label">UDP Active</span>
						<span class="metric-value">{formatNumber(sessions?.udp_active)}</span>
					</div>
					<div class="session-metric">
						<span class="metric-label">ICMP Active</span>
						<span class="metric-value">{formatNumber(sessions?.icmp_active)}</span>
					</div>
					<div class="session-metric">
						<span class="metric-label">CPS</span>
						<span class="metric-value highlight">{formatNumber(sessions?.cps, 1)}/s</span>
					</div>
					<div class="session-metric">
						<span class="metric-label">Half-Open</span>
						<span class="metric-value" class:warning={sessions && sessions.tcp_halfopen > 1000}>
							{formatNumber(sessions?.tcp_halfopen)}
						</span>
					</div>
					<div class="session-metric">
						<span class="metric-label">Aged Out</span>
						<span class="metric-value">{formatNumber(sessions?.aged_out)}</span>
					</div>
				</div>
			</div>
		</div>
	</div>

	<!-- Alerts Summary Row -->
	{#if alerts.length > 0}
		<div class="alerts-summary">
			<h3>Active Alerts ({alerts.length})</h3>
			<div class="alerts-list">
				{#each alerts.slice(0, 3) as alert}
					<div class="alert-card" class:critical={alert.severity === 'critical'} class:warning={alert.severity === 'warning'}>
						<span class="alert-signal">{alert.signal_name}</span>
						<span class="alert-metric">{alert.metric_name}: {alert.metric_value.toFixed(1)}</span>
						<span class="alert-message">{alert.message}</span>
					</div>
				{/each}
				{#if alerts.length > 3}
					<div class="alerts-more">+{alerts.length - 3} more alerts</div>
				{/if}
			</div>
		</div>
	{/if}

	<!-- PBP Zones (if active) -->
	{#if pbp?.activated_zones && pbp.activated_zones.length > 0}
		<div class="pbp-zones">
			<h3>PBP Zone Status</h3>
			<div class="zones-grid">
				{#each pbp.activated_zones as zone}
					<div class="zone-card" class:activated={zone.activated}>
						<span class="zone-name">{zone.zone_name}</span>
						<span class="zone-util">{zone.utilization_pct.toFixed(1)}%</span>
						<div class="zone-bar">
							<div
								class="zone-fill"
								style="width: {zone.utilization_pct}%"
							></div>
							<div
								class="zone-threshold"
								style="left: {zone.activation_threshold}%"
							></div>
						</div>
					</div>
				{/each}
			</div>
		</div>
	{/if}
</div>

<style>
	.overview-tab {
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
		height: 100%;
		overflow-y: auto;
	}

	/* Stats Grid */
	.stats-grid {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 1rem;
	}

	.stat-card {
		background: rgba(15, 23, 42, 0.6);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		padding: 1rem;
		transition: all 0.2s ease;
	}

	.stat-card:hover {
		border-color: rgba(100, 116, 139, 0.4);
		background: rgba(15, 23, 42, 0.8);
	}

	.stat-card.alert {
		border-color: rgba(255, 51, 102, 0.5);
		background: rgba(255, 51, 102, 0.1);
	}

	.stat-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.5rem;
	}

	.stat-title {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.alert-badge {
		margin-left: auto;
		padding: 0.125rem 0.5rem;
		background: rgba(255, 51, 102, 0.2);
		border-radius: 100px;
		font-size: 0.625rem;
		font-weight: 600;
		color: #ff3366;
		animation: pulse 1s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.6; }
	}

	.stat-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.75rem;
		font-weight: 700;
		color: #00f0ff;
		margin-bottom: 0.5rem;
	}

	.stat-sparkline {
		height: 30px;
		margin-bottom: 0.5rem;
	}

	.stat-sparkline svg {
		width: 100%;
		height: 100%;
	}

	.stat-progress {
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		margin-bottom: 0.5rem;
		overflow: hidden;
	}

	.progress-bar {
		height: 100%;
		border-radius: 2px;
		transition: width 0.3s ease;
	}

	.stat-detail {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.trend-up { color: #ff3366; }
	.trend-down { color: #00ff88; }
	.trend-stable { color: rgba(255, 255, 255, 0.4); }

	/* Charts Row */
	.charts-row {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 1rem;
	}

	.chart-card {
		background: rgba(15, 23, 42, 0.6);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		padding: 1rem;
	}

	.chart-card h3 {
		margin: 0 0 1rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	.chart-area {
		min-height: 150px;
	}

	.chart-placeholder {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 150px;
		color: rgba(255, 255, 255, 0.3);
		font-size: 0.875rem;
	}

	/* DP Bars */
	.dp-bars {
		display: flex;
		gap: 0.5rem;
		height: 150px;
		align-items: flex-end;
	}

	.dp-bar {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
	}

	.bar-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.bar-track {
		width: 100%;
		height: 100px;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 4px;
		display: flex;
		align-items: flex-end;
		overflow: hidden;
	}

	.bar-fill {
		width: 100%;
		border-radius: 4px;
		transition: height 0.3s ease;
	}

	.bar-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.7);
	}

	/* Session Metrics */
	.session-metrics {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.75rem;
	}

	.session-metric {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
	}

	.session-metric .metric-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.session-metric .metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	.session-metric .metric-value.highlight {
		color: #00f0ff;
	}

	.session-metric .metric-value.warning {
		color: #ffa502;
	}

	/* Alerts Summary */
	.alerts-summary {
		background: rgba(15, 23, 42, 0.6);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		padding: 1rem;
	}

	.alerts-summary h3 {
		margin: 0 0 1rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	.alerts-list {
		display: flex;
		gap: 0.75rem;
	}

	.alert-card {
		flex: 1;
		padding: 0.75rem;
		background: rgba(255, 184, 0, 0.1);
		border: 1px solid rgba(255, 184, 0, 0.2);
		border-radius: 8px;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.alert-card.critical {
		background: rgba(255, 51, 102, 0.1);
		border-color: rgba(255, 51, 102, 0.2);
	}

	.alert-card.warning {
		background: rgba(255, 184, 0, 0.1);
		border-color: rgba(255, 184, 0, 0.2);
	}

	.alert-signal {
		font-size: 0.75rem;
		font-weight: 600;
		color: #ffb800;
	}

	.alert-card.critical .alert-signal {
		color: #ff3366;
	}

	.alert-metric {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.alert-message {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.alerts-more {
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0.75rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* PBP Zones */
	.pbp-zones {
		background: rgba(255, 51, 102, 0.05);
		border: 1px solid rgba(255, 51, 102, 0.2);
		border-radius: 12px;
		padding: 1rem;
	}

	.pbp-zones h3 {
		margin: 0 0 1rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: #ff3366;
	}

	.zones-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 0.75rem;
	}

	.zone-card {
		padding: 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
	}

	.zone-card.activated {
		background: rgba(255, 51, 102, 0.1);
	}

	.zone-name {
		display: block;
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
		margin-bottom: 0.25rem;
	}

	.zone-util {
		display: block;
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		color: #ff3366;
		margin-bottom: 0.5rem;
	}

	.zone-bar {
		position: relative;
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: visible;
	}

	.zone-fill {
		height: 100%;
		background: #ff3366;
		border-radius: 2px;
	}

	.zone-threshold {
		position: absolute;
		top: -2px;
		width: 2px;
		height: 8px;
		background: #ffa502;
	}

	@media (max-width: 1200px) {
		.stats-grid {
			grid-template-columns: repeat(2, 1fr);
		}
	}

	@media (max-width: 768px) {
		.stats-grid {
			grid-template-columns: 1fr;
		}
		.charts-row {
			grid-template-columns: 1fr;
		}
	}
</style>
