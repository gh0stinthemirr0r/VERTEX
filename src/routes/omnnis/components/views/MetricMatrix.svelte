<script lang="ts">
	import { OMNNIS_TOKENS } from '$lib/types/omnnis';
	import { Grid3x3, RefreshCw, ZoomIn, Filter } from 'lucide-svelte';

	interface MetricCell {
		value: number;
		anomalyScore: number;
		trend: 'up' | 'down' | 'stable';
	}

	interface DeviceMetrics {
		deviceId: string;
		deviceName: string;
		metrics: Record<string, MetricCell>;
	}

	interface Props {
		devices?: DeviceMetrics[];
	}

	let { devices = [] }: Props = $props();

	// Metric categories to display
	const METRIC_ROWS = [
		{ key: 'dp_cpu_0', label: 'DP CPU Core 0', category: 'cpu' },
		{ key: 'dp_cpu_1', label: 'DP CPU Core 1', category: 'cpu' },
		{ key: 'dp_cpu_2', label: 'DP CPU Core 2', category: 'cpu' },
		{ key: 'dp_cpu_3', label: 'DP CPU Core 3', category: 'cpu' },
		{ key: 'mp_cpu', label: 'MP CPU', category: 'cpu' },
		{ key: 'memory', label: 'Memory', category: 'memory' },
		{ key: 'session_count', label: 'Session Count', category: 'session' },
		{ key: 'session_rate', label: 'Session Rate', category: 'session' },
		{ key: 'packet_buffers', label: 'Packet Buffers', category: 'buffer' },
		{ key: 'descriptors', label: 'Descriptors', category: 'buffer' },
		{ key: 'throughput', label: 'Throughput', category: 'network' },
		{ key: 'drop_rate', label: 'Drop Rate', category: 'drops' },
		{ key: 'threat_rate', label: 'Threat Rate', category: 'security' },
		{ key: 'crc_errors', label: 'CRC Errors', category: 'network' },
	];

	let displayDevices = $derived(devices);

	function getAnomalyColor(score: number): string {
		if (score < 1.0) return OMNNIS_TOKENS.colors.neonGreen;
		if (score < 2.0) return OMNNIS_TOKENS.colors.neonGold;
		if (score < 3.0) return OMNNIS_TOKENS.colors.neonOrange;
		return OMNNIS_TOKENS.colors.neonRed;
	}

	function getAnomalyIcon(score: number): string {
		if (score < 1.0) return '🟢';
		if (score < 2.0) return '🟡';
		if (score < 3.0) return '🟠';
		return '🔴';
	}

	function getAnomalyClass(score: number): string {
		if (score < 1.0) return 'normal';
		if (score < 2.0) return 'elevated';
		if (score < 3.0) return 'warning';
		return 'critical';
	}

	let selectedCategory = $state<string | null>(null);
	let hoveredCell = $state<{ device: string; metric: string } | null>(null);

	let filteredMetrics = $derived(
		selectedCategory
			? METRIC_ROWS.filter(m => m.category === selectedCategory)
			: METRIC_ROWS
	);

	const categories = [...new Set(METRIC_ROWS.map(m => m.category))];

	function formatValue(value: number, key: string): string {
		if (key.includes('rate') || key.includes('throughput')) {
			return value.toFixed(1);
		}
		return Math.round(value).toString();
	}
</script>

<div class="metric-matrix">
	<div class="matrix-header">
		<div class="header-left">
			<Grid3x3 size={16} />
			<h2>Metric Matrix</h2>
		</div>
		<div class="header-controls">
			<div class="category-filters">
				<button
					class="filter-btn"
					class:active={selectedCategory === null}
					onclick={() => selectedCategory = null}
				>
					All
				</button>
				{#each categories as cat}
					<button
						class="filter-btn"
						class:active={selectedCategory === cat}
						onclick={() => selectedCategory = cat}
					>
						{cat}
					</button>
				{/each}
			</div>
			<button class="control-btn" title="Refresh">
				<RefreshCw size={14} />
			</button>
		</div>
	</div>

	<div class="matrix-legend">
		<span class="legend-item">
			<span class="legend-dot normal"></span>
			Normal (&lt;1σ)
		</span>
		<span class="legend-item">
			<span class="legend-dot elevated"></span>
			Elevated (1-2σ)
		</span>
		<span class="legend-item">
			<span class="legend-dot warning"></span>
			Warning (2-3σ)
		</span>
		<span class="legend-item">
			<span class="legend-dot critical"></span>
			Critical (&gt;3σ)
		</span>
	</div>

	<div class="matrix-container">
		{#if displayDevices.length === 0}
			<div class="empty-state">
				<Grid3x3 size={32} />
				<p>No device metrics available</p>
				<span class="empty-hint">Connect to a firewall to view the metric matrix</span>
			</div>
		{:else}
			<table class="matrix-table">
				<thead>
					<tr>
						<th class="metric-label-col"></th>
						{#each displayDevices as device}
							<th class="device-col">{device.deviceName}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each filteredMetrics as metric}
						<tr>
							<td class="metric-label">{metric.label}</td>
							{#each displayDevices as device}
								{@const cell = device.metrics[metric.key]}
								{@const isHovered = hoveredCell?.device === device.deviceId && hoveredCell?.metric === metric.key}
								<td
									class="metric-cell {getAnomalyClass(cell?.anomalyScore ?? 0)}"
									class:hovered={isHovered}
									onmouseenter={() => hoveredCell = { device: device.deviceId, metric: metric.key }}
									onmouseleave={() => hoveredCell = null}
									style="--cell-color: {getAnomalyColor(cell?.anomalyScore ?? 0)}"
								>
									<div class="cell-content">
										<span class="cell-icon">{getAnomalyIcon(cell?.anomalyScore ?? 0)}</span>
										{#if isHovered && cell}
											<span class="cell-value">{formatValue(cell.value, metric.key)}</span>
										{/if}
									</div>
									{#if isHovered && cell}
										<div class="cell-tooltip">
											<div class="tooltip-header">{metric.label}</div>
											<div class="tooltip-row">
												<span>Value:</span>
												<span class="tooltip-value">{cell.value.toFixed(2)}</span>
											</div>
											<div class="tooltip-row">
												<span>Anomaly Score:</span>
												<span class="tooltip-value" style="color: {getAnomalyColor(cell.anomalyScore)}">
													{cell.anomalyScore.toFixed(2)}σ
												</span>
											</div>
											<div class="tooltip-row">
												<span>Trend:</span>
												<span class="tooltip-value">
													{cell.trend === 'up' ? '↑' : cell.trend === 'down' ? '↓' : '→'} {cell.trend}
												</span>
											</div>
										</div>
									{/if}
								</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>

	<!-- Summary Stats -->
	{#if displayDevices.length > 0}
		<div class="matrix-summary">
			{@const allScores = displayDevices.flatMap(d => Object.values(d.metrics).map(m => m.anomalyScore))}
			{@const criticalCount = allScores.filter(s => s >= 3).length}
			{@const warningCount = allScores.filter(s => s >= 2 && s < 3).length}
			{@const elevatedCount = allScores.filter(s => s >= 1 && s < 2).length}
			<div class="summary-item">
				<span class="summary-count critical">{criticalCount}</span>
				<span class="summary-label">Critical</span>
			</div>
			<div class="summary-item">
				<span class="summary-count warning">{warningCount}</span>
				<span class="summary-label">Warning</span>
			</div>
			<div class="summary-item">
				<span class="summary-count elevated">{elevatedCount}</span>
				<span class="summary-label">Elevated</span>
			</div>
			<div class="summary-item">
				<span class="summary-count normal">{allScores.length - criticalCount - warningCount - elevatedCount}</span>
				<span class="summary-label">Normal</span>
			</div>
		</div>
	{/if}
</div>

<style>
	.metric-matrix {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 12px;
		overflow: hidden;
	}

	.matrix-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #00E5FF;
	}

	.header-left h2 {
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.8);
		margin: 0;
	}

	.header-controls {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.category-filters {
		display: flex;
		gap: 0.25rem;
	}

	.filter-btn {
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.625rem;
		text-transform: uppercase;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.filter-btn:hover {
		background: rgba(255, 255, 255, 0.08);
		color: rgba(255, 255, 255, 0.8);
	}

	.filter-btn.active {
		background: rgba(0, 229, 255, 0.1);
		border-color: rgba(0, 229, 255, 0.3);
		color: #00E5FF;
	}

	.control-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.control-btn:hover {
		background: rgba(255, 255, 255, 0.08);
		color: #fff;
	}

	.matrix-legend {
		display: flex;
		justify-content: center;
		gap: 1rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.1);
		border-bottom: 1px solid rgba(255, 255, 255, 0.03);
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.legend-dot {
		width: 10px;
		height: 10px;
		border-radius: 50%;
	}

	.legend-dot.normal { background: #00E676; }
	.legend-dot.elevated { background: #FFD740; }
	.legend-dot.warning { background: #FF6E40; }
	.legend-dot.critical { background: #FF1744; }

	.matrix-container {
		flex: 1;
		overflow: auto;
		padding: 0.5rem;
	}

	.matrix-table {
		width: 100%;
		border-collapse: separate;
		border-spacing: 2px;
	}

	.matrix-table th {
		font-size: 0.6875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.6);
		text-align: center;
		padding: 0.5rem;
	}

	.metric-label-col {
		width: 120px;
	}

	.device-col {
		min-width: 80px;
	}

	.metric-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.6);
		text-align: right;
		padding-right: 0.75rem;
		white-space: nowrap;
	}

	.metric-cell {
		position: relative;
		text-align: center;
		padding: 0.375rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 4px;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.metric-cell.normal { background: rgba(0, 230, 118, 0.1); }
	.metric-cell.elevated { background: rgba(255, 215, 64, 0.1); }
	.metric-cell.warning { background: rgba(255, 110, 64, 0.1); }
	.metric-cell.critical {
		background: rgba(255, 23, 68, 0.15);
		animation: pulse-critical 2s ease-in-out infinite;
	}

	@keyframes pulse-critical {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.7; }
	}

	.metric-cell:hover {
		transform: scale(1.1);
		z-index: 10;
		box-shadow: 0 0 10px var(--cell-color);
	}

	.cell-content {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.125rem;
	}

	.cell-icon {
		font-size: 0.75rem;
	}

	.cell-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.8);
	}

	.cell-tooltip {
		position: absolute;
		bottom: 100%;
		left: 50%;
		transform: translateX(-50%);
		margin-bottom: 8px;
		padding: 0.5rem 0.75rem;
		background: rgba(17, 24, 39, 0.95);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		font-size: 0.6875rem;
		white-space: nowrap;
		z-index: 100;
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
	}

	.tooltip-header {
		font-weight: 600;
		color: #fff;
		margin-bottom: 0.375rem;
		padding-bottom: 0.375rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.tooltip-row {
		display: flex;
		justify-content: space-between;
		gap: 1rem;
		color: rgba(255, 255, 255, 0.6);
		padding: 0.125rem 0;
	}

	.tooltip-value {
		font-family: 'JetBrains Mono', monospace;
		color: #fff;
	}

	.matrix-summary {
		display: flex;
		justify-content: center;
		gap: 2rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.summary-item {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.125rem;
	}

	.summary-count {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.25rem;
		font-weight: 700;
	}

	.summary-count.critical { color: #FF1744; }
	.summary-count.warning { color: #FF6E40; }
	.summary-count.elevated { color: #FFD740; }
	.summary-count.normal { color: #00E676; }

	.summary-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		min-height: 200px;
		gap: 0.75rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.empty-state p {
		margin: 0;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.empty-hint {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.3);
	}
</style>
