<script lang="ts">
	import { onMount } from 'svelte';

	// Types
	interface DataPoint {
		timestamp: string | Date;
		value: number;
	}

	interface Series {
		id: string;
		label: string;
		color: string;
		data: DataPoint[];
		visible?: boolean;
	}

	interface ThresholdLine {
		value: number;
		label: string;
		color: string;
		style?: 'solid' | 'dashed';
	}

	interface Props {
		series?: Series[];
		thresholds?: ThresholdLine[];
		height?: number;
		showLegend?: boolean;
		showGrid?: boolean;
		showTooltip?: boolean;
		animated?: boolean;
		yAxisLabel?: string;
		timeFormat?: 'time' | 'date' | 'datetime';
	}

	let {
		series = [],
		thresholds = [],
		height = 200,
		showLegend = true,
		showGrid = true,
		showTooltip = true,
		animated = true,
		yAxisLabel = '',
		timeFormat = 'time'
	}: Props = $props();

	// State
	let containerWidth = $state(0);
	let container: HTMLDivElement;
	let hoveredIndex = $state<number | null>(null);
	let tooltipPos = $state({ x: 0, y: 0 });
	let mounted = $state(false);

	// Constants
	const padding = { top: 20, right: 20, bottom: 30, left: 50 };

	// Computed
	let chartWidth = $derived(containerWidth - padding.left - padding.right);
	let chartHeight = $derived(height - padding.top - padding.bottom);

	// Get all data points for axis calculations
	let allDataPoints = $derived(() => {
		return series.flatMap(s => s.data);
	});

	// Calculate Y axis bounds
	let yBounds = $derived(() => {
		const values = allDataPoints().map(d => d.value);
		const thresholdValues = thresholds.map(t => t.value);
		const allValues = [...values, ...thresholdValues];

		if (allValues.length === 0) return { min: 0, max: 100 };

		const min = Math.min(...allValues);
		const max = Math.max(...allValues);
		const range = max - min || 1;

		return {
			min: Math.max(0, min - range * 0.1),
			max: max + range * 0.1
		};
	});

	// Get visible series
	let visibleSeries = $derived(() => {
		return series.filter(s => s.visible !== false);
	});

	// Scale functions
	function scaleX(index: number, dataLength: number): number {
		if (dataLength <= 1) return padding.left + chartWidth / 2;
		return padding.left + (index / (dataLength - 1)) * chartWidth;
	}

	function scaleY(value: number): number {
		const { min, max } = yBounds();
		const range = max - min || 1;
		return padding.top + chartHeight - ((value - min) / range) * chartHeight;
	}

	// Generate path for a series
	function generatePath(data: DataPoint[]): string {
		if (data.length === 0) return '';

		let path = `M ${scaleX(0, data.length)} ${scaleY(data[0].value)}`;

		for (let i = 1; i < data.length; i++) {
			path += ` L ${scaleX(i, data.length)} ${scaleY(data[i].value)}`;
		}

		return path;
	}

	// Generate Y-axis ticks
	let yTicks = $derived(() => {
		const { min, max } = yBounds();
		const range = max - min;
		const tickCount = 5;
		const ticks: number[] = [];

		for (let i = 0; i <= tickCount; i++) {
			ticks.push(min + (range / tickCount) * i);
		}

		return ticks;
	});

	// Format value
	function formatValue(value: number): string {
		if (value >= 1000000) return (value / 1000000).toFixed(1) + 'M';
		if (value >= 1000) return (value / 1000).toFixed(1) + 'K';
		return value.toFixed(1);
	}

	// Format timestamp
	function formatTimestamp(ts: string | Date): string {
		const date = typeof ts === 'string' ? new Date(ts) : ts;

		switch (timeFormat) {
			case 'date':
				return date.toLocaleDateString();
			case 'datetime':
				return date.toLocaleString();
			default:
				return date.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit' });
		}
	}

	// Handle mouse move
	function handleMouseMove(event: MouseEvent) {
		if (!container || !showTooltip || series.length === 0) return;

		const rect = container.getBoundingClientRect();
		const x = event.clientX - rect.left - padding.left;
		const maxDataLength = Math.max(...series.map(s => s.data.length), 1);
		const index = Math.round((x / chartWidth) * (maxDataLength - 1));

		if (index >= 0 && index < maxDataLength) {
			hoveredIndex = index;
			tooltipPos = {
				x: scaleX(index, maxDataLength),
				y: event.clientY - rect.top
			};
		}
	}

	function handleMouseLeave() {
		hoveredIndex = null;
	}

	// Toggle series visibility
	function toggleSeries(seriesId: string) {
		const s = series.find(s => s.id === seriesId);
		if (s) {
			s.visible = s.visible === false ? true : false;
		}
	}

	// Resize observer
	onMount(() => {
		mounted = true;
		const observer = new ResizeObserver(entries => {
			containerWidth = entries[0].contentRect.width;
		});
		observer.observe(container);
		return () => observer.disconnect();
	});
</script>

<div class="line-chart" bind:this={container}>
	<svg
		width="100%"
		{height}
		onmousemove={handleMouseMove}
		onmouseleave={handleMouseLeave}
	>
		<!-- Grid lines -->
		{#if showGrid}
			<g class="grid">
				{#each yTicks() as tick}
					<line
						x1={padding.left}
						y1={scaleY(tick)}
						x2={containerWidth - padding.right}
						y2={scaleY(tick)}
						stroke="rgba(255, 255, 255, 0.05)"
						stroke-dasharray="4,4"
					/>
				{/each}
			</g>
		{/if}

		<!-- Y-axis labels -->
		<g class="y-axis">
			{#each yTicks() as tick}
				<text
					x={padding.left - 8}
					y={scaleY(tick)}
					text-anchor="end"
					dominant-baseline="middle"
					fill="rgba(255, 255, 255, 0.4)"
					font-size="10"
					font-family="JetBrains Mono, monospace"
				>
					{formatValue(tick)}
				</text>
			{/each}
			{#if yAxisLabel}
				<text
					x={12}
					y={height / 2}
					text-anchor="middle"
					dominant-baseline="middle"
					fill="rgba(255, 255, 255, 0.3)"
					font-size="10"
					transform="rotate(-90, 12, {height / 2})"
				>
					{yAxisLabel}
				</text>
			{/if}
		</g>

		<!-- X-axis labels -->
		<g class="x-axis">
			{#if series.length > 0 && series[0].data.length > 0}
				{@const dataLength = series[0].data.length}
				{#each series[0].data as point, i}
					{#if i % Math.ceil(dataLength / 6) === 0 || i === dataLength - 1}
						<text
							x={scaleX(i, dataLength)}
							y={height - 8}
							text-anchor="middle"
							fill="rgba(255, 255, 255, 0.4)"
							font-size="10"
							font-family="JetBrains Mono, monospace"
						>
							{formatTimestamp(point.timestamp)}
						</text>
					{/if}
				{/each}
			{/if}
		</g>

		<!-- Threshold lines -->
		<g class="thresholds">
			{#each thresholds as threshold}
				<line
					x1={padding.left}
					y1={scaleY(threshold.value)}
					x2={containerWidth - padding.right}
					y2={scaleY(threshold.value)}
					stroke={threshold.color}
					stroke-width="1"
					stroke-dasharray={threshold.style === 'dashed' ? '6,4' : 'none'}
					opacity="0.5"
				/>
				<text
					x={containerWidth - padding.right + 4}
					y={scaleY(threshold.value)}
					dominant-baseline="middle"
					fill={threshold.color}
					font-size="9"
				>
					{threshold.label}
				</text>
			{/each}
		</g>

		<!-- Series lines -->
		<g class="series-lines">
			{#each visibleSeries() as s (s.id)}
				<path
					d={generatePath(s.data)}
					fill="none"
					stroke={s.color}
					stroke-width="2"
					stroke-linecap="round"
					stroke-linejoin="round"
					class="line-path"
					class:animated={animated && mounted}
				/>
			{/each}
		</g>

		<!-- Hover indicator -->
		{#if hoveredIndex !== null}
			{@const maxLen = Math.max(...series.map(s => s.data.length), 1)}
			<line
				x1={scaleX(hoveredIndex, maxLen)}
				y1={padding.top}
				x2={scaleX(hoveredIndex, maxLen)}
				y2={height - padding.bottom}
				stroke="rgba(255, 255, 255, 0.2)"
				stroke-width="1"
				stroke-dasharray="4,4"
			/>
			{#each visibleSeries() as s}
				{#if hoveredIndex < s.data.length}
					<circle
						cx={scaleX(hoveredIndex, s.data.length)}
						cy={scaleY(s.data[hoveredIndex].value)}
						r="5"
						fill={s.color}
						stroke="white"
						stroke-width="2"
					/>
				{/if}
			{/each}
		{/if}
	</svg>

	<!-- Tooltip -->
	{#if hoveredIndex !== null && showTooltip}
		<div
			class="tooltip"
			style="left: {Math.min(tooltipPos.x, containerWidth - 160)}px; top: {Math.min(tooltipPos.y - 20, height - 100)}px"
		>
			{#if series[0]?.data[hoveredIndex]}
				<div class="tooltip-time">
					{formatTimestamp(series[0].data[hoveredIndex].timestamp)}
				</div>
			{/if}
			<div class="tooltip-values">
				{#each visibleSeries() as s}
					{#if hoveredIndex < s.data.length}
						<div class="tooltip-row">
							<span class="tooltip-color" style="background: {s.color}"></span>
							<span class="tooltip-label">{s.label}</span>
							<span class="tooltip-value">{formatValue(s.data[hoveredIndex].value)}</span>
						</div>
					{/if}
				{/each}
			</div>
		</div>
	{/if}

	<!-- Legend -->
	{#if showLegend && series.length > 1}
		<div class="legend">
			{#each series as s (s.id)}
				<button
					class="legend-item"
					class:hidden={s.visible === false}
					onclick={() => toggleSeries(s.id)}
				>
					<span class="legend-color" style="background: {s.color}"></span>
					<span class="legend-label">{s.label}</span>
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.line-chart {
		position: relative;
		width: 100%;
		background: rgba(10, 15, 30, 0.5);
		border-radius: 8px;
		overflow: hidden;
	}

	svg {
		display: block;
	}

	.line-path {
		transition: opacity 0.3s ease;
	}

	.line-path.animated {
		stroke-dasharray: 2000;
		stroke-dashoffset: 2000;
		animation: lineReveal 1.5s ease-out forwards;
	}

	@keyframes lineReveal {
		to {
			stroke-dashoffset: 0;
		}
	}

	/* Tooltip */
	.tooltip {
		position: absolute;
		transform: translateX(-50%);
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		padding: 0.75rem;
		min-width: 140px;
		pointer-events: none;
		z-index: 10;
	}

	.tooltip-time {
		font-size: 0.75rem;
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.5);
		margin-bottom: 0.5rem;
		padding-bottom: 0.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.tooltip-values {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
	}

	.tooltip-row {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.tooltip-color {
		width: 10px;
		height: 10px;
		border-radius: 2px;
		flex-shrink: 0;
	}

	.tooltip-label {
		flex: 1;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.tooltip-value {
		font-size: 0.75rem;
		font-family: 'JetBrains Mono', monospace;
		color: white;
		font-weight: 600;
	}

	/* Legend */
	.legend {
		display: flex;
		justify-content: center;
		flex-wrap: wrap;
		gap: 0.75rem;
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.2);
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.legend-item:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.legend-item.hidden {
		opacity: 0.4;
	}

	.legend-item.hidden .legend-color {
		background: rgba(255, 255, 255, 0.3) !important;
	}

	.legend-color {
		width: 12px;
		height: 3px;
		border-radius: 2px;
	}

	.legend-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
	}
</style>
