<script lang="ts">
	import type { ChartDataPoint } from '$lib/types/firesight';

	// Props
	interface Props {
		data: ChartDataPoint[];
		width?: number;
		height?: number;
		color?: string;
		fillOpacity?: number;
		strokeWidth?: number;
		showGrid?: boolean;
		showLabels?: boolean;
		showTooltip?: boolean;
		yMin?: number;
		yMax?: number;
		formatValue?: (value: number) => string;
		formatLabel?: (timestamp: string) => string;
	}

	let {
		data,
		width = 400,
		height = 200,
		color = '#00f0ff',
		fillOpacity = 0.2,
		strokeWidth = 2,
		showGrid = true,
		showLabels = true,
		showTooltip = true,
		yMin,
		yMax,
		formatValue = (v: number) => v.toFixed(1),
		formatLabel = (ts: string) => {
			const date = new Date(ts);
			return date.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit' });
		}
	}: Props = $props();

	// Chart dimensions
	const padding = { top: 10, right: 10, bottom: showLabels ? 25 : 10, left: showLabels ? 45 : 10 };
	let chartWidth = $derived(() => width - padding.left - padding.right);
	let chartHeight = $derived(() => height - padding.top - padding.bottom);

	// Hover state
	let hoveredIndex = $state<number | null>(null);
	let mouseX = $state(0);
	let mouseY = $state(0);

	// Calculate scales
	let yExtent = $derived(() => {
		const values = data.map(d => d.value);
		const min = yMin !== undefined ? yMin : Math.min(...values);
		const max = yMax !== undefined ? yMax : Math.max(...values);
		const range = max - min || 1;
		return { min: min - range * 0.05, max: max + range * 0.05 };
	});

	// Generate path
	let linePath = $derived(() => {
		if (!data || data.length < 2) return '';

		const points = data.map((d, i) => {
			const x = padding.left + (i / (data.length - 1)) * chartWidth();
			const y = padding.top + chartHeight() - ((d.value - yExtent().min) / (yExtent().max - yExtent().min)) * chartHeight();
			return { x, y };
		});

		return points.map((p, i) => (i === 0 ? `M ${p.x} ${p.y}` : `L ${p.x} ${p.y}`)).join(' ');
	});

	// Generate area path
	let areaPath = $derived(() => {
		if (!linePath()) return '';
		const bottom = padding.top + chartHeight();
		return `${linePath()} L ${padding.left + chartWidth()} ${bottom} L ${padding.left} ${bottom} Z`;
	});

	// Grid lines
	let gridLines = $derived(() => {
		const lines = [];
		const yTicks = 5;

		for (let i = 0; i <= yTicks; i++) {
			const y = padding.top + (i / yTicks) * chartHeight();
			const value = yExtent().max - (i / yTicks) * (yExtent().max - yExtent().min);
			lines.push({ y, value });
		}

		return lines;
	});

	// X-axis labels
	let xLabels = $derived(() => {
		if (!data || data.length < 2) return [];
		const labelCount = Math.min(5, data.length);
		const step = Math.floor(data.length / (labelCount - 1));

		return Array.from({ length: labelCount }, (_, i) => {
			const index = Math.min(i * step, data.length - 1);
			const x = padding.left + (index / (data.length - 1)) * chartWidth();
			return { x, label: formatLabel(data[index].timestamp) };
		});
	});

	// Get data point at position
	function getDataAtPosition(clientX: number, rect: DOMRect) {
		const x = clientX - rect.left - padding.left;
		const index = Math.round((x / chartWidth()) * (data.length - 1));
		return Math.max(0, Math.min(data.length - 1, index));
	}

	function handleMouseMove(e: MouseEvent) {
		const rect = (e.currentTarget as SVGElement).getBoundingClientRect();
		const index = getDataAtPosition(e.clientX, rect);
		hoveredIndex = index;
		mouseX = e.clientX - rect.left;
		mouseY = e.clientY - rect.top;
	}

	function handleMouseLeave() {
		hoveredIndex = null;
	}

	// Hovered point position
	let hoveredPoint = $derived(() => {
		if (hoveredIndex === null || !data[hoveredIndex]) return null;
		const d = data[hoveredIndex];
		const x = padding.left + (hoveredIndex / (data.length - 1)) * chartWidth();
		const y = padding.top + chartHeight() - ((d.value - yExtent().min) / (yExtent().max - yExtent().min)) * chartHeight();
		return { x, y, data: d };
	});
</script>

<div class="area-chart">
	<svg
		{width}
		{height}
		viewBox="0 0 {width} {height}"
		onmousemove={handleMouseMove}
		onmouseleave={handleMouseLeave}
	>
		<!-- Grid -->
		{#if showGrid}
			<g class="grid">
				{#each gridLines() as line}
					<line
						x1={padding.left}
						y1={line.y}
						x2={padding.left + chartWidth()}
						y2={line.y}
						stroke="rgba(255,255,255,0.05)"
						stroke-dasharray="4 4"
					/>
				{/each}
			</g>
		{/if}

		<!-- Y-axis labels -->
		{#if showLabels}
			<g class="y-labels">
				{#each gridLines() as line}
					<text
						x={padding.left - 5}
						y={line.y}
						text-anchor="end"
						dominant-baseline="middle"
						fill="rgba(255,255,255,0.4)"
						font-size="10"
						font-family="JetBrains Mono, monospace"
					>
						{formatValue(line.value)}
					</text>
				{/each}
			</g>

			<!-- X-axis labels -->
			<g class="x-labels">
				{#each xLabels() as label}
					<text
						x={label.x}
						y={height - 5}
						text-anchor="middle"
						fill="rgba(255,255,255,0.4)"
						font-size="10"
						font-family="JetBrains Mono, monospace"
					>
						{label.label}
					</text>
				{/each}
			</g>
		{/if}

		<!-- Area fill -->
		{#if areaPath()}
			<path
				d={areaPath()}
				fill={color}
				fill-opacity={fillOpacity}
				class="chart-area"
			/>
		{/if}

		<!-- Line -->
		{#if linePath()}
			<path
				d={linePath()}
				fill="none"
				stroke={color}
				stroke-width={strokeWidth}
				stroke-linecap="round"
				stroke-linejoin="round"
				class="chart-line"
			/>
		{/if}

		<!-- Hover indicator -->
		{#if showTooltip && hoveredPoint()}
			<line
				x1={hoveredPoint()!.x}
				y1={padding.top}
				x2={hoveredPoint()!.x}
				y2={padding.top + chartHeight()}
				stroke="rgba(255,255,255,0.2)"
				stroke-dasharray="4 4"
			/>
			<circle
				cx={hoveredPoint()!.x}
				cy={hoveredPoint()!.y}
				r="4"
				fill={color}
				stroke="#fff"
				stroke-width="2"
			/>
		{/if}
	</svg>

	<!-- Tooltip -->
	{#if showTooltip && hoveredPoint()}
		<div
			class="tooltip"
			style="left: {Math.min(mouseX, width - 100)}px; top: {mouseY - 60}px;"
		>
			<div class="tooltip-value">{formatValue(hoveredPoint()!.data.value)}</div>
			<div class="tooltip-time">{formatLabel(hoveredPoint()!.data.timestamp)}</div>
		</div>
	{/if}
</div>

<style>
	.area-chart {
		position: relative;
	}

	.area-chart svg {
		display: block;
	}

	.chart-area {
		transition: fill-opacity 0.2s ease;
	}

	.chart-line {
		transition: stroke 0.2s ease;
	}

	.tooltip {
		position: absolute;
		padding: 0.5rem 0.75rem;
		background: rgba(15, 23, 42, 0.95);
		border: 1px solid rgba(100, 116, 139, 0.3);
		border-radius: 8px;
		pointer-events: none;
		transform: translateX(-50%);
		z-index: 10;
	}

	.tooltip-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.tooltip-time {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		margin-top: 0.125rem;
	}
</style>
