<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { fade } from 'svelte/transition';
	import {
		BarChart3, TrendingUp, Download, Maximize2, RefreshCw,
		Clock, ZoomIn, ZoomOut, Settings, Eye, EyeOff
	} from 'lucide-svelte';

	// Types
	interface DataPoint {
		timestamp: Date;
		value: number;
	}

	interface Series {
		id: string;
		label: string;
		color: string;
		data: DataPoint[];
		enabled: boolean;
		unit?: string;
		threshold?: { warning: number; critical: number };
	}

	// Props
	interface Props {
		series: Series[];
		timeRange?: '5m' | '15m' | '1h' | '4h' | '12h' | '24h';
		showAnomalies?: boolean;
		showPredictions?: boolean;
		showThresholds?: boolean;
		onSeriesToggle?: (seriesId: string) => void;
		onTimeRangeChange?: (range: string) => void;
	}

	let {
		series = [],
		timeRange = '15m',
		showAnomalies = true,
		showPredictions = false,
		showThresholds = true,
		onSeriesToggle,
		onTimeRangeChange
	}: Props = $props();

	// State
	let canvas: HTMLCanvasElement;
	let container: HTMLDivElement;
	let containerWidth = $state(0);
	let containerHeight = $state(0);
	let hoveredPoint = $state<{ series: string; value: number; time: Date; x: number; y: number } | null>(null);
	let selectedTimeRange = $state(timeRange);

	// Time range options
	const timeRanges = [
		{ value: '5m', label: '5 min' },
		{ value: '15m', label: '15 min' },
		{ value: '1h', label: '1 hour' },
		{ value: '4h', label: '4 hours' },
		{ value: '12h', label: '12 hours' },
		{ value: '24h', label: '24 hours' },
	];

	// Chart configuration
	const chartPadding = { top: 20, right: 60, bottom: 40, left: 60 };

	// Computed chart dimensions
	let chartWidth = $derived(containerWidth - chartPadding.left - chartPadding.right);
	let chartHeight = $derived(containerHeight - chartPadding.top - chartPadding.bottom);

	// Get time bounds based on selected range
	function getTimeBounds(): { start: Date; end: Date } {
		const end = new Date();
		const start = new Date();

		switch (selectedTimeRange) {
			case '5m': start.setMinutes(end.getMinutes() - 5); break;
			case '15m': start.setMinutes(end.getMinutes() - 15); break;
			case '1h': start.setHours(end.getHours() - 1); break;
			case '4h': start.setHours(end.getHours() - 4); break;
			case '12h': start.setHours(end.getHours() - 12); break;
			case '24h': start.setDate(end.getDate() - 1); break;
		}

		return { start, end };
	}

	// Get value bounds from all enabled series
	function getValueBounds(): { min: number; max: number } {
		const enabledSeries = series.filter(s => s.enabled);
		if (enabledSeries.length === 0) return { min: 0, max: 100 };

		let min = Infinity;
		let max = -Infinity;

		enabledSeries.forEach(s => {
			s.data.forEach(d => {
				if (d.value < min) min = d.value;
				if (d.value > max) max = d.value;
			});

			// Include thresholds in bounds if shown
			if (showThresholds && s.threshold) {
				if (s.threshold.critical > max) max = s.threshold.critical;
			}
		});

		// Add padding
		const range = max - min || 1;
		return { min: Math.max(0, min - range * 0.1), max: max + range * 0.1 };
	}

	// Scale functions
	function scaleX(date: Date): number {
		const { start, end } = getTimeBounds();
		const totalMs = end.getTime() - start.getTime();
		const dateMs = date.getTime() - start.getTime();
		return chartPadding.left + (dateMs / totalMs) * chartWidth;
	}

	function scaleY(value: number): number {
		const { min, max } = getValueBounds();
		const range = max - min || 1;
		return chartPadding.top + chartHeight - ((value - min) / range) * chartHeight;
	}

	// Generate SVG path for a series
	function getSeriesPath(data: DataPoint[]): string {
		if (data.length < 2) return '';

		const { start, end } = getTimeBounds();
		const filtered = data.filter(d => d.timestamp >= start && d.timestamp <= end);

		if (filtered.length < 2) return '';

		return filtered.map((d, i) => {
			const x = scaleX(d.timestamp);
			const y = scaleY(d.value);
			return `${i === 0 ? 'M' : 'L'}${x},${y}`;
		}).join(' ');
	}

	// Generate area fill path
	function getAreaPath(data: DataPoint[]): string {
		const linePath = getSeriesPath(data);
		if (!linePath) return '';

		const { start, end } = getTimeBounds();
		const filtered = data.filter(d => d.timestamp >= start && d.timestamp <= end);

		if (filtered.length < 2) return '';

		const firstX = scaleX(filtered[0].timestamp);
		const lastX = scaleX(filtered[filtered.length - 1].timestamp);
		const bottomY = chartPadding.top + chartHeight;

		return `${linePath} L${lastX},${bottomY} L${firstX},${bottomY} Z`;
	}

	// Generate Y-axis ticks
	function getYTicks(): { value: number; y: number }[] {
		const { min, max } = getValueBounds();
		const tickCount = 5;
		const step = (max - min) / (tickCount - 1);

		return Array.from({ length: tickCount }, (_, i) => {
			const value = min + step * i;
			return { value, y: scaleY(value) };
		});
	}

	// Generate X-axis ticks
	function getXTicks(): { time: Date; x: number; label: string }[] {
		const { start, end } = getTimeBounds();
		const tickCount = 6;
		const step = (end.getTime() - start.getTime()) / (tickCount - 1);

		return Array.from({ length: tickCount }, (_, i) => {
			const time = new Date(start.getTime() + step * i);
			return {
				time,
				x: scaleX(time),
				label: time.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', hour12: false })
			};
		});
	}

	// Handle mouse move for tooltip
	function handleMouseMove(event: MouseEvent) {
		if (!container) return;

		const rect = container.getBoundingClientRect();
		const x = event.clientX - rect.left;
		const y = event.clientY - rect.top;

		// Find nearest point
		const { start, end } = getTimeBounds();
		const timeMs = start.getTime() + ((x - chartPadding.left) / chartWidth) * (end.getTime() - start.getTime());

		let nearest: { series: string; value: number; time: Date; x: number; y: number; dist: number } | null = null;

		series.filter(s => s.enabled).forEach(s => {
			s.data.forEach(d => {
				const px = scaleX(d.timestamp);
				const py = scaleY(d.value);
				const dist = Math.sqrt(Math.pow(x - px, 2) + Math.pow(y - py, 2));

				if (dist < 30 && (!nearest || dist < nearest.dist)) {
					nearest = { series: s.label, value: d.value, time: d.timestamp, x: px, y: py, dist };
				}
			});
		});

		hoveredPoint = nearest ? { series: nearest.series, value: nearest.value, time: nearest.time, x: nearest.x, y: nearest.y } : null;
	}

	function toggleSeries(seriesId: string) {
		if (onSeriesToggle) {
			onSeriesToggle(seriesId);
		}
	}

	function handleTimeRangeChange(range: string) {
		selectedTimeRange = range as typeof timeRange;
		if (onTimeRangeChange) {
			onTimeRangeChange(range);
		}
	}

	// Resize observer
	onMount(() => {
		const observer = new ResizeObserver(entries => {
			containerWidth = entries[0].contentRect.width;
			containerHeight = entries[0].contentRect.height;
		});
		observer.observe(container);
		return () => observer.disconnect();
	});

	function formatValue(value: number): string {
		if (value >= 1000000) return (value / 1000000).toFixed(1) + 'M';
		if (value >= 1000) return (value / 1000).toFixed(1) + 'K';
		return value.toFixed(1);
	}
</script>

<div class="time-series-panel">
	<!-- Header -->
	<div class="panel-toolbar">
		<div class="toolbar-left">
			<BarChart3 size={16} />
			<span class="toolbar-title">Time Series</span>
		</div>

		<div class="toolbar-center">
			<!-- Time Range Selector -->
			<div class="time-range-selector">
				{#each timeRanges as range}
					<button
						class="time-btn"
						class:active={selectedTimeRange === range.value}
						onclick={() => handleTimeRangeChange(range.value)}
					>
						{range.label}
					</button>
				{/each}
			</div>
		</div>

		<div class="toolbar-right">
			<button class="tool-btn" title="Refresh">
				<RefreshCw size={14} />
			</button>
			<button class="tool-btn" title="Export">
				<Download size={14} />
			</button>
		</div>
	</div>

	<!-- Chart Container -->
	<div
		class="chart-container"
		bind:this={container}
		onmousemove={handleMouseMove}
		onmouseleave={() => hoveredPoint = null}
	>
		{#if containerWidth > 0 && containerHeight > 0}
			<svg width={containerWidth} height={containerHeight}>
				<!-- Grid Lines -->
				<g class="grid">
					{#each getYTicks() as tick}
						<line
							x1={chartPadding.left}
							y1={tick.y}
							x2={chartPadding.left + chartWidth}
							y2={tick.y}
							stroke="rgba(255,255,255,0.05)"
							stroke-dasharray="4 4"
						/>
					{/each}
					{#each getXTicks() as tick}
						<line
							x1={tick.x}
							y1={chartPadding.top}
							x2={tick.x}
							y2={chartPadding.top + chartHeight}
							stroke="rgba(255,255,255,0.05)"
							stroke-dasharray="4 4"
						/>
					{/each}
				</g>

				<!-- Threshold Lines -->
				{#if showThresholds}
					{#each series.filter(s => s.enabled && s.threshold) as s}
						<line
							x1={chartPadding.left}
							y1={scaleY(s.threshold!.warning)}
							x2={chartPadding.left + chartWidth}
							y2={scaleY(s.threshold!.warning)}
							stroke="#ffaa00"
							stroke-width="1"
							stroke-dasharray="8 4"
							opacity="0.5"
						/>
						<line
							x1={chartPadding.left}
							y1={scaleY(s.threshold!.critical)}
							x2={chartPadding.left + chartWidth}
							y2={scaleY(s.threshold!.critical)}
							stroke="#ff3366"
							stroke-width="1"
							stroke-dasharray="8 4"
							opacity="0.5"
						/>
					{/each}
				{/if}

				<!-- Data Series -->
				{#each series.filter(s => s.enabled) as s}
					<!-- Area fill -->
					<path
						d={getAreaPath(s.data)}
						fill={s.color}
						opacity="0.1"
					/>
					<!-- Line -->
					<path
						d={getSeriesPath(s.data)}
						fill="none"
						stroke={s.color}
						stroke-width="2"
						stroke-linecap="round"
						stroke-linejoin="round"
					/>
					<!-- Data points -->
					{#each s.data.filter(d => {
						const { start, end } = getTimeBounds();
						return d.timestamp >= start && d.timestamp <= end;
					}) as point}
						<circle
							cx={scaleX(point.timestamp)}
							cy={scaleY(point.value)}
							r="3"
							fill={s.color}
							opacity="0.8"
						/>
					{/each}
				{/each}

				<!-- Y-Axis Labels -->
				{#each getYTicks() as tick}
					<text
						x={chartPadding.left - 8}
						y={tick.y + 4}
						text-anchor="end"
						fill="rgba(255,255,255,0.4)"
						font-size="10"
						font-family="JetBrains Mono, monospace"
					>
						{formatValue(tick.value)}
					</text>
				{/each}

				<!-- X-Axis Labels -->
				{#each getXTicks() as tick}
					<text
						x={tick.x}
						y={chartPadding.top + chartHeight + 20}
						text-anchor="middle"
						fill="rgba(255,255,255,0.4)"
						font-size="10"
						font-family="JetBrains Mono, monospace"
					>
						{tick.label}
					</text>
				{/each}

				<!-- Hover Point -->
				{#if hoveredPoint}
					<circle
						cx={hoveredPoint.x}
						cy={hoveredPoint.y}
						r="6"
						fill="#00ff88"
						stroke="white"
						stroke-width="2"
					/>
					<line
						x1={hoveredPoint.x}
						y1={chartPadding.top}
						x2={hoveredPoint.x}
						y2={chartPadding.top + chartHeight}
						stroke="#00ff88"
						stroke-width="1"
						stroke-dasharray="4 4"
						opacity="0.5"
					/>
				{/if}
			</svg>

			<!-- Tooltip -->
			{#if hoveredPoint}
				<div
					class="chart-tooltip"
					style="left: {hoveredPoint.x}px; top: {hoveredPoint.y - 10}px;"
					transition:fade={{ duration: 100 }}
				>
					<div class="tooltip-series">{hoveredPoint.series}</div>
					<div class="tooltip-value">{formatValue(hoveredPoint.value)}</div>
					<div class="tooltip-time">
						{hoveredPoint.time.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false })}
					</div>
				</div>
			{/if}
		{/if}
	</div>

	<!-- Legend -->
	<div class="chart-legend">
		{#each series as s}
			<button
				class="legend-item"
				class:disabled={!s.enabled}
				onclick={() => toggleSeries(s.id)}
			>
				<span class="legend-color" style="background: {s.color}"></span>
				<span class="legend-label">{s.label}</span>
				{#if s.enabled}
					<Eye size={12} />
				{:else}
					<EyeOff size={12} />
				{/if}
			</button>
		{/each}
	</div>
</div>

<style>
	.time-series-panel {
		display: flex;
		flex-direction: column;
		height: 100%;
	}

	/* Toolbar */
	.panel-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0.75rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		flex-shrink: 0;
	}

	.toolbar-left,
	.toolbar-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.toolbar-left {
		color: #00c8ff;
	}

	.toolbar-title {
		font-size: 0.75rem;
		font-weight: 600;
	}

	.toolbar-center {
		display: flex;
		align-items: center;
	}

	/* Time Range Selector */
	.time-range-selector {
		display: flex;
		gap: 0.25rem;
		background: rgba(0, 0, 0, 0.2);
		padding: 0.25rem;
		border-radius: 6px;
	}

	.time-btn {
		padding: 0.25rem 0.5rem;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.625rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.time-btn:hover {
		background: rgba(255, 255, 255, 0.05);
		color: white;
	}

	.time-btn.active {
		background: rgba(0, 200, 255, 0.2);
		color: #00c8ff;
	}

	/* Tool Buttons */
	.tool-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.tool-btn:hover {
		background: rgba(0, 200, 255, 0.1);
		border-color: rgba(0, 200, 255, 0.3);
		color: #00c8ff;
	}

	/* Chart Container */
	.chart-container {
		flex: 1;
		position: relative;
		min-height: 200px;
	}

	.chart-container svg {
		display: block;
	}

	/* Tooltip */
	.chart-tooltip {
		position: absolute;
		transform: translate(-50%, -100%);
		background: rgba(10, 15, 30, 0.95);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		padding: 0.5rem 0.75rem;
		pointer-events: none;
		z-index: 10;
	}

	.tooltip-series {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		margin-bottom: 0.25rem;
	}

	.tooltip-value {
		font-size: 1rem;
		font-weight: 700;
		color: #00ff88;
		font-family: 'JetBrains Mono', monospace;
	}

	.tooltip-time {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		margin-top: 0.25rem;
	}

	/* Legend */
	.chart-legend {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		border-top: 1px solid rgba(255, 255, 255, 0.05);
		flex-shrink: 0;
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		background: rgba(0, 0, 0, 0.2);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		color: white;
		font-size: 0.625rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.legend-item:hover {
		border-color: rgba(255, 255, 255, 0.2);
	}

	.legend-item.disabled {
		opacity: 0.4;
	}

	.legend-color {
		width: 10px;
		height: 10px;
		border-radius: 2px;
	}

	.legend-label {
		color: rgba(255, 255, 255, 0.7);
	}
</style>
