<script lang="ts">
	import { onMount } from 'svelte';

	// Types
	interface DataSeries {
		id: string;
		label: string;
		color: string;
		data: number[];
	}

	interface Props {
		series?: DataSeries[];
		labels?: string[];
		height?: number;
		showLegend?: boolean;
		showTooltip?: boolean;
		animated?: boolean;
		stacked?: boolean;
		unit?: string;
	}

	let {
		series = [],
		labels = [],
		height = 200,
		showLegend = true,
		showTooltip = true,
		animated = true,
		stacked = true,
		unit = ''
	}: Props = $props();

	// State
	let containerWidth = $state(0);
	let container: HTMLDivElement;
	let hoveredIndex = $state<number | null>(null);
	let tooltipPos = $state({ x: 0, y: 0 });
	let mounted = $state(false);

	// Constants
	const padding = { top: 10, right: 10, bottom: 30, left: 50 };

	// Computed
	let chartWidth = $derived(containerWidth - padding.left - padding.right);
	let chartHeight = $derived(height - padding.top - padding.bottom);

	// Calculate stacked data
	let stackedData = $derived(() => {
		if (!stacked || series.length === 0) return series;

		const result: DataSeries[] = [];
		const dataLength = series[0]?.data.length || 0;

		for (let i = 0; i < series.length; i++) {
			const newData: number[] = [];
			for (let j = 0; j < dataLength; j++) {
				let sum = series[i].data[j] || 0;
				// Add all previous series values
				for (let k = 0; k < i; k++) {
					sum += series[k].data[j] || 0;
				}
				newData.push(sum);
			}
			result.push({ ...series[i], data: newData });
		}

		return result.reverse(); // Reverse for proper stacking order in SVG
	});

	// Calculate max value
	let maxValue = $derived(() => {
		if (stackedData().length === 0) return 100;
		const allValues = stackedData().flatMap(s => s.data);
		return Math.max(...allValues, 1) * 1.1; // 10% padding
	});

	// Scale functions
	function scaleX(index: number): number {
		const dataLength = series[0]?.data.length || 1;
		return padding.left + (index / (dataLength - 1)) * chartWidth;
	}

	function scaleY(value: number): number {
		return padding.top + chartHeight - (value / maxValue()) * chartHeight;
	}

	// Generate area path
	function generateAreaPath(data: number[]): string {
		if (data.length === 0) return '';

		let path = `M ${scaleX(0)} ${scaleY(data[0])}`;

		for (let i = 1; i < data.length; i++) {
			path += ` L ${scaleX(i)} ${scaleY(data[i])}`;
		}

		// Close the path at the bottom
		path += ` L ${scaleX(data.length - 1)} ${scaleY(0)}`;
		path += ` L ${scaleX(0)} ${scaleY(0)}`;
		path += ' Z';

		return path;
	}

	// Generate Y-axis ticks
	let yTicks = $derived(() => {
		const max = maxValue();
		const tickCount = 5;
		const ticks: number[] = [];
		for (let i = 0; i <= tickCount; i++) {
			ticks.push((max / tickCount) * i);
		}
		return ticks;
	});

	// Format value
	function formatValue(value: number): string {
		if (value >= 1000000) return (value / 1000000).toFixed(1) + 'M';
		if (value >= 1000) return (value / 1000).toFixed(1) + 'K';
		return value.toFixed(0);
	}

	// Handle mouse move
	function handleMouseMove(event: MouseEvent) {
		if (!container || !showTooltip) return;

		const rect = container.getBoundingClientRect();
		const x = event.clientX - rect.left - padding.left;
		const dataLength = series[0]?.data.length || 1;
		const index = Math.round((x / chartWidth) * (dataLength - 1));

		if (index >= 0 && index < dataLength) {
			hoveredIndex = index;
			tooltipPos = {
				x: scaleX(index),
				y: event.clientY - rect.top
			};
		}
	}

	function handleMouseLeave() {
		hoveredIndex = null;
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

<div class="stacked-area-chart" bind:this={container}>
	<svg
		width="100%"
		{height}
		onmousemove={handleMouseMove}
		onmouseleave={handleMouseLeave}
	>
		<!-- Background grid -->
		<g class="grid">
			{#each yTicks() as tick}
				<line
					x1={padding.left}
					y1={scaleY(tick)}
					x2={containerWidth - padding.right}
					y2={scaleY(tick)}
					stroke="rgba(255,255,255,0.05)"
					stroke-dasharray="4,4"
				/>
			{/each}
		</g>

		<!-- Y-axis labels -->
		<g class="y-axis">
			{#each yTicks() as tick}
				<text
					x={padding.left - 8}
					y={scaleY(tick)}
					text-anchor="end"
					dominant-baseline="middle"
					fill="rgba(255,255,255,0.4)"
					font-size="10"
					font-family="JetBrains Mono, monospace"
				>
					{formatValue(tick)}{unit}
				</text>
			{/each}
		</g>

		<!-- X-axis labels -->
		<g class="x-axis">
			{#each labels as label, i}
				{#if i % Math.ceil(labels.length / 6) === 0 || i === labels.length - 1}
					<text
						x={scaleX(i)}
						y={height - 8}
						text-anchor="middle"
						fill="rgba(255,255,255,0.4)"
						font-size="10"
						font-family="JetBrains Mono, monospace"
					>
						{label}
					</text>
				{/if}
			{/each}
		</g>

		<!-- Stacked areas -->
		<g class="areas">
			{#each stackedData() as s, i}
				<path
					d={generateAreaPath(s.data)}
					fill={s.color}
					fill-opacity="0.6"
					stroke={s.color}
					stroke-width="1"
					class="area-path"
					class:animated={animated && mounted}
					style="animation-delay: {i * 100}ms"
				/>
			{/each}
		</g>

		<!-- Hover indicator -->
		{#if hoveredIndex !== null}
			<line
				x1={scaleX(hoveredIndex)}
				y1={padding.top}
				x2={scaleX(hoveredIndex)}
				y2={height - padding.bottom}
				stroke="rgba(255,255,255,0.3)"
				stroke-width="1"
				stroke-dasharray="4,4"
			/>
			{#each stackedData() as s}
				<circle
					cx={scaleX(hoveredIndex)}
					cy={scaleY(s.data[hoveredIndex])}
					r="4"
					fill={s.color}
					stroke="white"
					stroke-width="2"
				/>
			{/each}
		{/if}
	</svg>

	<!-- Tooltip -->
	{#if hoveredIndex !== null && showTooltip}
		<div
			class="tooltip"
			style="left: {tooltipPos.x}px; top: {Math.min(tooltipPos.y, height - 100)}px"
		>
			{#if labels[hoveredIndex]}
				<div class="tooltip-time">{labels[hoveredIndex]}</div>
			{/if}
			<div class="tooltip-values">
				{#each series as s}
					<div class="tooltip-row">
						<span class="tooltip-color" style="background: {s.color}"></span>
						<span class="tooltip-label">{s.label}</span>
						<span class="tooltip-value">{formatValue(s.data[hoveredIndex])}{unit}</span>
					</div>
				{/each}
				{#if stacked}
					<div class="tooltip-total">
						<span>Total</span>
						<span class="tooltip-value">
							{formatValue(series.reduce((sum, s) => sum + (s.data[hoveredIndex] || 0), 0))}{unit}
						</span>
					</div>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Legend -->
	{#if showLegend}
		<div class="legend">
			{#each series as s}
				<div class="legend-item">
					<span class="legend-color" style="background: {s.color}"></span>
					<span class="legend-label">{s.label}</span>
				</div>
			{/each}
		</div>
	{/if}
</div>

<style>
	.stacked-area-chart {
		position: relative;
		width: 100%;
		background: rgba(10, 15, 30, 0.5);
		border-radius: 8px;
		overflow: hidden;
	}

	svg {
		display: block;
	}

	.area-path {
		transition: fill-opacity 0.2s ease;
	}

	.area-path:hover {
		fill-opacity: 0.8;
	}

	.area-path.animated {
		animation: areaReveal 0.8s ease-out forwards;
		opacity: 0;
	}

	@keyframes areaReveal {
		from {
			opacity: 0;
			transform: scaleY(0);
			transform-origin: bottom;
		}
		to {
			opacity: 1;
			transform: scaleY(1);
		}
	}

	/* Tooltip */
	.tooltip {
		position: absolute;
		transform: translate(-50%, -100%) translateY(-10px);
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		padding: 0.75rem;
		min-width: 150px;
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

	.tooltip-total {
		display: flex;
		justify-content: space-between;
		margin-top: 0.5rem;
		padding-top: 0.5rem;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
		font-size: 0.75rem;
		color: #00ff88;
	}

	/* Legend */
	.legend {
		display: flex;
		justify-content: center;
		flex-wrap: wrap;
		gap: 1rem;
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.2);
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	.legend-color {
		width: 12px;
		height: 12px;
		border-radius: 3px;
	}

	.legend-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
	}
</style>
