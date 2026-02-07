<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { ResourceSnapshot, DataplaneCpu, ProcessInfo } from '$lib/types/firesight';
	import { FIRESIGHT_TOKENS } from '$lib/types/firesight';
	import { Cpu, HardDrive, Database, Activity, Server, Layers } from 'lucide-svelte';

	// Props
	interface Props {
		resources: ResourceSnapshot | null;
		resourceHistory?: ResourceSnapshot[];
		processes?: ProcessInfo[];
	}

	let { resources, resourceHistory = [], processes = [] }: Props = $props();

	// Computed values
	let avgDpCpu = $derived(() => {
		if (!resources?.dp_cpu || resources.dp_cpu.length === 0) return 0;
		const sum = resources.dp_cpu.reduce((acc, dp) => acc + dp.utilization_pct, 0);
		return sum / resources.dp_cpu.length;
	});

	let maxDpCpu = $derived(() => {
		if (!resources?.dp_cpu || resources.dp_cpu.length === 0) return 0;
		return Math.max(...resources.dp_cpu.map(dp => dp.utilization_pct));
	});

	// History for sparklines
	let cpuHistory = $derived(() => resourceHistory.slice(-60).map(r => r.mp_cpu));
	let memHistory = $derived(() => resourceHistory.slice(-60).map(r => r.memory_used_pct));
	let pbpHistory = $derived(() => resourceHistory.slice(-60).map(r => r.packet_buffer_pct));
	let sessionHistory = $derived(() => resourceHistory.slice(-60).map(r => r.session_utilization_pct));

	// Pre-computed sparkline paths
	let cpuPaths = $derived(() => generateAreaPath(cpuHistory(), 150, 40));
	let memPaths = $derived(() => generateAreaPath(memHistory(), 120, 30));
	let pbpPaths = $derived(() => generateAreaPath(pbpHistory(), 120, 30));
	let sessionPaths = $derived(() => generateAreaPath(sessionHistory(), 120, 30));

	// Helpers
	function formatPercent(n: number | undefined): string {
		if (n === undefined) return '--%';
		return `${n.toFixed(1)}%`;
	}

	function formatBytes(mb: number | undefined): string {
		if (mb === undefined) return '--';
		if (mb >= 1024) return `${(mb / 1024).toFixed(1)} GB`;
		return `${mb} MB`;
	}

	function getHealthColor(value: number, warning = 70, critical = 85): string {
		if (value >= critical) return FIRESIGHT_TOKENS.colors.neonRed;
		if (value >= warning) return FIRESIGHT_TOKENS.colors.neonAmber;
		return FIRESIGHT_TOKENS.colors.neonGreen;
	}

	// Generate area chart path
	function generateAreaPath(data: number[], width: number, height: number): { line: string; area: string } {
		if (data.length < 2) return { line: '', area: '' };

		const max = Math.max(...data, 100);
		const min = 0;
		const range = max - min || 1;
		const xStep = width / (data.length - 1);

		const points = data.map((v, i) => {
			const x = i * xStep;
			const y = height - ((v - min) / range) * height;
			return { x, y };
		});

		const line = `M ${points.map(p => `${p.x},${p.y}`).join(' L ')}`;
		const area = `M 0,${height} L ${points.map(p => `${p.x},${p.y}`).join(' L ')} L ${width},${height} Z`;

		return { line, area };
	}

	// Top processes by CPU
	let topProcesses = $derived(() => {
		return [...processes].sort((a, b) => b.cpu_pct - a.cpu_pct).slice(0, 10);
	});
</script>

<div class="resources-tab" transition:fade={{ duration: 150 }}>
	<!-- Overview Cards -->
	<div class="overview-row">
		<!-- Management Plane CPU -->
		<div class="resource-card">
			<div class="card-header">
				<Server size={18} />
				<span>Management Plane</span>
			</div>
			<div class="card-gauge">
				<svg viewBox="0 0 120 120">
					<!-- Background arc -->
					<circle
						cx="60"
						cy="60"
						r="50"
						fill="none"
						stroke="rgba(255,255,255,0.1)"
						stroke-width="10"
						stroke-dasharray="235.6"
						stroke-dashoffset="58.9"
						transform="rotate(135 60 60)"
					/>
					<!-- Value arc -->
					<circle
						cx="60"
						cy="60"
						r="50"
						fill="none"
						stroke={getHealthColor(resources?.mp_cpu || 0)}
						stroke-width="10"
						stroke-dasharray="235.6"
						stroke-dashoffset={235.6 - ((resources?.mp_cpu || 0) / 100) * 176.7}
						stroke-linecap="round"
						transform="rotate(135 60 60)"
						style="transition: stroke-dashoffset 0.5s ease"
					/>
					<!-- Center text -->
					<text x="60" y="55" text-anchor="middle" class="gauge-value" fill={getHealthColor(resources?.mp_cpu || 0)}>
						{formatPercent(resources?.mp_cpu)}
					</text>
					<text x="60" y="75" text-anchor="middle" class="gauge-label">CPU</text>
				</svg>
			</div>
			<div class="card-sparkline">
				<svg viewBox="0 0 150 40" preserveAspectRatio="none">
					<path d={cpuPaths().area} fill="url(#cpuGradient)" opacity="0.3" />
					<path d={cpuPaths().line} fill="none" stroke={getHealthColor(resources?.mp_cpu || 0)} stroke-width="1.5" />
					<defs>
						<linearGradient id="cpuGradient" x1="0" y1="0" x2="0" y2="1">
							<stop offset="0%" stop-color={getHealthColor(resources?.mp_cpu || 0)} />
							<stop offset="100%" stop-color="transparent" />
						</linearGradient>
					</defs>
				</svg>
			</div>
		</div>

		<!-- Dataplane CPU -->
		<div class="resource-card wide">
			<div class="card-header">
				<Cpu size={18} />
				<span>Dataplane CPU</span>
				<span class="header-stat">Avg: {formatPercent(avgDpCpu())} | Max: {formatPercent(maxDpCpu())}</span>
			</div>
			<div class="dp-grid">
				{#if resources?.dp_cpu && resources.dp_cpu.length > 0}
					{#each resources.dp_cpu as dp}
						<div class="dp-core">
							<div class="core-bar">
								<div
									class="core-fill"
									style="height: {dp.utilization_pct}%; background: {getHealthColor(dp.utilization_pct)}"
								></div>
							</div>
							<span class="core-label">DP{dp.dp_id}:{dp.core_id}</span>
							<span class="core-value" style="color: {getHealthColor(dp.utilization_pct)}">
								{dp.utilization_pct.toFixed(0)}%
							</span>
						</div>
					{/each}
				{:else}
					<div class="no-data">No dataplane CPU data</div>
				{/if}
			</div>
		</div>
	</div>

	<!-- Memory & Buffers Row -->
	<div class="metrics-row">
		<!-- Memory -->
		<div class="metric-card">
			<div class="metric-header">
				<HardDrive size={16} />
				<span>Memory</span>
			</div>
			<div class="metric-main">
				<span class="metric-value" style="color: {getHealthColor(resources?.memory_used_pct || 0, 75, 90)}">
					{formatPercent(resources?.memory_used_pct)}
				</span>
				<div class="metric-bar">
					<div
						class="bar-fill"
						style="width: {resources?.memory_used_pct || 0}%; background: {getHealthColor(resources?.memory_used_pct || 0, 75, 90)}"
					></div>
				</div>
			</div>
			<div class="metric-detail">
				{formatBytes(resources?.memory_used_mb)} / {formatBytes(resources?.memory_total_mb)}
			</div>
			<div class="metric-sparkline">
				<svg viewBox="0 0 120 30" preserveAspectRatio="none">
					<path d={memPaths().area} fill="rgba(0,240,255,0.1)" />
					<path d={memPaths().line} fill="none" stroke="#00f0ff" stroke-width="1" />
				</svg>
			</div>
		</div>

		<!-- Packet Buffer -->
		<div class="metric-card">
			<div class="metric-header">
				<Layers size={16} />
				<span>Packet Buffer</span>
			</div>
			<div class="metric-main">
				<span class="metric-value" style="color: {getHealthColor(resources?.packet_buffer_pct || 0, 40, 60)}">
					{formatPercent(resources?.packet_buffer_pct)}
				</span>
				<div class="metric-bar">
					<div
						class="bar-fill"
						style="width: {resources?.packet_buffer_pct || 0}%; background: {getHealthColor(resources?.packet_buffer_pct || 0, 40, 60)}"
					></div>
					<!-- Warning threshold line -->
					<div class="threshold-line" style="left: 40%"></div>
					<!-- Critical threshold line -->
					<div class="threshold-line critical" style="left: 60%"></div>
				</div>
			</div>
			<div class="metric-detail">
				Threshold: 40% warn, 60% critical
			</div>
			<div class="metric-sparkline">
				<svg viewBox="0 0 120 30" preserveAspectRatio="none">
					<path d={pbpPaths().area} fill="rgba(0,255,136,0.1)" />
					<path d={pbpPaths().line} fill="none" stroke="#00ff88" stroke-width="1" />
				</svg>
			</div>
		</div>

		<!-- Packet Descriptors -->
		<div class="metric-card">
			<div class="metric-header">
				<Database size={16} />
				<span>Packet Descriptors</span>
			</div>
			<div class="metric-main">
				<span class="metric-value" style="color: {getHealthColor(resources?.packet_descriptor_pct || 0, 70, 85)}">
					{formatPercent(resources?.packet_descriptor_pct)}
				</span>
				<div class="metric-bar">
					<div
						class="bar-fill"
						style="width: {resources?.packet_descriptor_pct || 0}%; background: {getHealthColor(resources?.packet_descriptor_pct || 0, 70, 85)}"
					></div>
				</div>
			</div>
			<div class="metric-detail">
				On-chip descriptor pool
			</div>
		</div>

		<!-- Session Utilization -->
		<div class="metric-card">
			<div class="metric-header">
				<Activity size={16} />
				<span>Session Table</span>
			</div>
			<div class="metric-main">
				<span class="metric-value" style="color: {getHealthColor(resources?.session_utilization_pct || 0, 70, 90)}">
					{formatPercent(resources?.session_utilization_pct)}
				</span>
				<div class="metric-bar">
					<div
						class="bar-fill"
						style="width: {resources?.session_utilization_pct || 0}%; background: {getHealthColor(resources?.session_utilization_pct || 0, 70, 90)}"
					></div>
				</div>
			</div>
			<div class="metric-detail">
				{resources?.session_count?.toLocaleString() || '--'} / {resources?.session_max?.toLocaleString() || '--'}
			</div>
			<div class="metric-sparkline">
				<svg viewBox="0 0 120 30" preserveAspectRatio="none">
					<path d={sessionPaths().area} fill="rgba(168,85,247,0.1)" />
					<path d={sessionPaths().line} fill="none" stroke="#a855f7" stroke-width="1" />
				</svg>
			</div>
		</div>
	</div>

	<!-- Process Table -->
	{#if topProcesses().length > 0}
		<div class="process-section">
			<h3>Top Processes by CPU</h3>
			<div class="process-table">
				<div class="process-header">
					<span class="col-pid">PID</span>
					<span class="col-user">User</span>
					<span class="col-cpu">CPU%</span>
					<span class="col-mem">MEM%</span>
					<span class="col-cmd">Command</span>
				</div>
				{#each topProcesses() as proc}
					<div class="process-row">
						<span class="col-pid">{proc.pid}</span>
						<span class="col-user">{proc.user}</span>
						<span class="col-cpu" style="color: {getHealthColor(proc.cpu_pct, 50, 80)}">
							{proc.cpu_pct.toFixed(1)}%
						</span>
						<span class="col-mem">{proc.mem_pct.toFixed(1)}%</span>
						<span class="col-cmd">{proc.command}</span>
					</div>
				{/each}
			</div>
		</div>
	{/if}

	<!-- Additional Stats -->
	<div class="additional-stats">
		<div class="stat-item">
			<span class="stat-label">Throughput</span>
			<span class="stat-value">{((resources?.throughput_kbps || 0) / 1000).toFixed(1)} Mbps</span>
		</div>
		<div class="stat-item">
			<span class="stat-label">CPS</span>
			<span class="stat-value">{resources?.cps?.toFixed(1) || '--'}/s</span>
		</div>
		{#if resources?.swap_used_pct !== undefined}
			<div class="stat-item">
				<span class="stat-label">Swap</span>
				<span class="stat-value" style="color: {getHealthColor(resources.swap_used_pct, 20, 50)}">
					{formatPercent(resources.swap_used_pct)}
				</span>
			</div>
		{/if}
		{#if resources?.disk_used_pct !== undefined}
			<div class="stat-item">
				<span class="stat-label">Disk</span>
				<span class="stat-value" style="color: {getHealthColor(resources.disk_used_pct, 70, 85)}">
					{formatPercent(resources.disk_used_pct)}
				</span>
			</div>
		{/if}
	</div>
</div>

<style>
	.resources-tab {
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
		height: 100%;
		overflow-y: auto;
	}

	/* Overview Row */
	.overview-row {
		display: grid;
		grid-template-columns: 1fr 2fr;
		gap: 1rem;
	}

	.resource-card {
		background: rgba(15, 23, 42, 0.6);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		padding: 1rem;
	}

	.resource-card.wide {
		grid-column: span 1;
	}

	.card-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	.header-stat {
		margin-left: auto;
		font-size: 0.75rem;
		font-weight: 400;
		color: rgba(255, 255, 255, 0.5);
	}

	.card-gauge {
		display: flex;
		justify-content: center;
		margin-bottom: 0.5rem;
	}

	.card-gauge svg {
		width: 120px;
		height: 120px;
	}

	.gauge-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 18px;
		font-weight: 700;
	}

	.gauge-label {
		font-size: 10px;
		fill: rgba(255, 255, 255, 0.5);
	}

	.card-sparkline {
		height: 40px;
	}

	.card-sparkline svg {
		width: 100%;
		height: 100%;
	}

	/* DP Grid */
	.dp-grid {
		display: flex;
		gap: 0.5rem;
		min-height: 120px;
		align-items: flex-end;
	}

	.dp-core {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
	}

	.core-bar {
		width: 100%;
		height: 80px;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 4px;
		display: flex;
		align-items: flex-end;
		overflow: hidden;
	}

	.core-fill {
		width: 100%;
		border-radius: 4px;
		transition: height 0.3s ease;
	}

	.core-label {
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.core-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.625rem;
		font-weight: 600;
	}

	.no-data {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		color: rgba(255, 255, 255, 0.3);
		font-size: 0.875rem;
	}

	/* Metrics Row */
	.metrics-row {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 1rem;
	}

	.metric-card {
		background: rgba(15, 23, 42, 0.6);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		padding: 1rem;
	}

	.metric-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.75rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.metric-main {
		margin-bottom: 0.5rem;
	}

	.metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.5rem;
		font-weight: 700;
		color: #00f0ff;
	}

	.metric-bar {
		position: relative;
		height: 6px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 3px;
		margin-top: 0.5rem;
		overflow: visible;
	}

	.bar-fill {
		height: 100%;
		border-radius: 3px;
		transition: width 0.3s ease;
	}

	.threshold-line {
		position: absolute;
		top: -2px;
		width: 2px;
		height: 10px;
		background: #ffa502;
	}

	.threshold-line.critical {
		background: #ff3366;
	}

	.metric-detail {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		margin-top: 0.5rem;
	}

	.metric-sparkline {
		height: 30px;
		margin-top: 0.5rem;
	}

	.metric-sparkline svg {
		width: 100%;
		height: 100%;
	}

	/* Process Section */
	.process-section {
		background: rgba(15, 23, 42, 0.6);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		padding: 1rem;
	}

	.process-section h3 {
		margin: 0 0 1rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	.process-table {
		font-size: 0.75rem;
	}

	.process-header {
		display: grid;
		grid-template-columns: 60px 80px 60px 60px 1fr;
		gap: 0.5rem;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 6px;
		margin-bottom: 0.5rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		font-size: 0.625rem;
	}

	.process-row {
		display: grid;
		grid-template-columns: 60px 80px 60px 60px 1fr;
		gap: 0.5rem;
		padding: 0.375rem 0.5rem;
		border-bottom: 1px solid rgba(100, 116, 139, 0.1);
	}

	.col-pid {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.7);
	}

	.col-user {
		color: rgba(255, 255, 255, 0.5);
	}

	.col-cpu {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
	}

	.col-mem {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.7);
	}

	.col-cmd {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.6);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	/* Additional Stats */
	.additional-stats {
		display: flex;
		gap: 2rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border-radius: 8px;
	}

	.stat-item {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.stat-item .stat-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
	}

	.stat-item .stat-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	@media (max-width: 1200px) {
		.overview-row {
			grid-template-columns: 1fr;
		}
		.metrics-row {
			grid-template-columns: repeat(2, 1fr);
		}
	}

	@media (max-width: 768px) {
		.metrics-row {
			grid-template-columns: 1fr;
		}
	}
</style>
