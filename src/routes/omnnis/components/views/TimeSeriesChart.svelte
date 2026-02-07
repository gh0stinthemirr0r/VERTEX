<script lang="ts">
	import { OMNNIS_TOKENS, type TimeSeriesData, type ChartType } from '$lib/types/omnnis';
	import { TrendingUp, TrendingDown, Minus, Clock, ZoomIn, ZoomOut, Maximize2 } from 'lucide-svelte';

	interface Props {
		data: TimeSeriesData[];
		chartType?: ChartType;
		title?: string;
		height?: number;
		showLegend?: boolean;
		showGrid?: boolean;
		showPredictions?: boolean;
		timeRange?: number; // seconds
	}

	let {
		data = [],
		chartType = 'line',
		title = 'Metrics',
		height = 200,
		showLegend = true,
		showGrid = true,
		showPredictions = true,
		timeRange = 300 // 5 minutes
	}: Props = $props();

	// Chart colors for multiple series
	const SERIES_COLORS = [
		OMNNIS_TOKENS.colors.neonCyan,
		OMNNIS_TOKENS.colors.neonViolet,
		OMNNIS_TOKENS.colors.neonGreen,
		OMNNIS_TOKENS.colors.neonOrange,
		OMNNIS_TOKENS.colors.neonMagenta,
		OMNNIS_TOKENS.colors.neonGold
	];

	// Chart dimensions
	const PADDING = { top: 20, right: 60, bottom: 30, left: 60 };
	let chartWidth = $state(600);

	// Mock time series data for demonstration
	let mockData = $state<TimeSeriesData[]>([
		{
			metricName: 'mp_cpu',
			points: generateMockPoints(60, 30, 50),
			predictionPoints: generateMockPoints(10, 45, 60, true)
		},
		{
			metricName: 'memory_pct',
			points: generateMockPoints(60, 60, 75),
			predictionPoints: generateMockPoints(10, 72, 80, true)
		},
		{
			metricName: 'session_utilization',
			points: generateMockPoints(60, 20, 40),
			predictionPoints: generateMockPoints(10, 35, 45, true)
		}
	]);

	function generateMockPoints(count: number, min: number, max: number, predicted = false) {
		const points = [];
		const now = Date.now();
		for (let i = 0; i < count; i++) {
			const offset = predicted ? i * 5000 : (count - i) * 5000;
			const timestamp = predicted ? now + offset : now - offset;
			const value = min + Math.random() * (max - min) + Math.sin(i / 5) * 5;
			points.push({
				timestamp: new Date(timestamp).toISOString(),
				value: Math.max(0, Math.min(100, value)),
				predicted
			});
		}
		return predicted ? points : points.reverse();
	}

	// Use provided data or mock data
	let chartData = $derived(data.length > 0 ? data : mockData);

	// Calculate Y-axis bounds
	let yBounds = $derived(() => {
		let min = Infinity;
		let max = -Infinity;

		for (const series of chartData) {
			for (const point of series.points) {
				min = Math.min(min, point.value);
				max = Math.max(max, point.value);
			}
			if (showPredictions && series.predictionPoints) {
				for (const point of series.predictionPoints) {
					min = Math.min(min, point.value);
					max = Math.max(max, point.value);
				}
			}
		}

		// Add padding
		const range = max - min || 1;
		return {
			min: Math.max(0, min - range * 0.1),
			max: max + range * 0.1
		};
	});

	// Calculate X-axis bounds (time)
	let xBounds = $derived(() => {
		let min = Infinity;
		let max = -Infinity;

		for (const series of chartData) {
			for (const point of series.points) {
				const time = new Date(point.timestamp).getTime();
				min = Math.min(min, time);
				max = Math.max(max, time);
			}
			if (showPredictions && series.predictionPoints) {
				for (const point of series.predictionPoints) {
					const time = new Date(point.timestamp).getTime();
					max = Math.max(max, time);
				}
			}
		}

		return { min, max };
	});

	// Scale functions
	function scaleX(timestamp: string): number {
		const time = new Date(timestamp).getTime();
		const bounds = xBounds();
		const range = bounds.max - bounds.min || 1;
		return PADDING.left + ((time - bounds.min) / range) * (chartWidth - PADDING.left - PADDING.right);
	}

	function scaleY(value: number): number {
		const bounds = yBounds();
		const range = bounds.max - bounds.min || 1;
		return height - PADDING.bottom - ((value - bounds.min) / range) * (height - PADDING.top - PADDING.bottom);
	}

	// Generate SVG path for a series
	function generatePath(points: { timestamp: string; value: number }[], area = false): string {
		if (points.length === 0) return '';

		const pathPoints = points.map((p, i) => {
			const x = scaleX(p.timestamp);
			const y = scaleY(p.value);
			return i === 0 ? `M ${x} ${y}` : `L ${x} ${y}`;
		});

		if (area && points.length > 0) {
			const lastX = scaleX(points[points.length - 1].timestamp);
			const firstX = scaleX(points[0].timestamp);
			const baseY = height - PADDING.bottom;
			return pathPoints.join(' ') + ` L ${lastX} ${baseY} L ${firstX} ${baseY} Z`;
		}

		return pathPoints.join(' ');
	}

	// Generate grid lines
	let yGridLines = $derived(() => {
		const bounds = yBounds();
		const lines = [];
		const step = (bounds.max - bounds.min) / 5;
		for (let i = 0; i <= 5; i++) {
			const value = bounds.min + step * i;
			lines.push({
				value,
				y: scaleY(value),
				label: value.toFixed(1)
			});
		}
		return lines;
	});

	let xGridLines = $derived(() => {
		const bounds = xBounds();
		const lines = [];
		const step = (bounds.max - bounds.min) / 6;
		for (let i = 0; i <= 6; i++) {
			const time = bounds.min + step * i;
			const x = PADDING.left + (i / 6) * (chartWidth - PADDING.left - PADDING.right);
			const date = new Date(time);
			lines.push({
				time,
				x,
				label: date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
			});
		}
		return lines;
	});

	// Current values tooltip
	let hoveredPoint = $state<{ seriesIndex: number; pointIndex: number } | null>(null);

	// Get latest values for each series
	let latestValues = $derived(() => {
		return chartData.map((series, i) => {
			const lastPoint = series.points[series.points.length - 1];
			const prevPoint = series.points.length > 1 ? series.points[series.points.length - 2] : null;
			const trend = prevPoint
				? lastPoint.value > prevPoint.value ? 'up'
				: lastPoint.value < prevPoint.value ? 'down'
				: 'stable'
				: 'stable';

			return {
				name: series.metricName,
				value: lastPoint?.value ?? 0,
				trend,
				color: SERIES_COLORS[i % SERIES_COLORS.length]
			};
		});
	});

	function formatMetricName(name: string): string {
		return name.replace(/_/g, ' ').replace(/\b\w/g, c => c.toUpperCase());
	}
</script>

<div class="timeseries-chart" bind:clientWidth={chartWidth}>
	<div class="chart-header">
		<h3>{title}</h3>
		<div class="chart-controls">
			<button class="control-btn" title="Zoom In">
				<ZoomIn size={14} />
			</button>
			<button class="control-btn" title="Zoom Out">
				<ZoomOut size={14} />
			</button>
			<button class="control-btn" title="Fullscreen">
				<Maximize2 size={14} />
			</button>
		</div>
	</div>

	<svg class="chart-svg" viewBox="0 0 {chartWidth} {height}" preserveAspectRatio="xMidYMid meet">
		<defs>
			{#each chartData as series, i}
				<linearGradient id="gradient-{i}" x1="0%" y1="0%" x2="0%" y2="100%">
					<stop offset="0%" stop-color={SERIES_COLORS[i % SERIES_COLORS.length]} stop-opacity="0.4" />
					<stop offset="100%" stop-color={SERIES_COLORS[i % SERIES_COLORS.length]} stop-opacity="0" />
				</linearGradient>
			{/each}
			<!-- Prediction area pattern -->
			<pattern id="prediction-pattern" patternUnits="userSpaceOnUse" width="4" height="4">
				<path d="M-1,1 l2,-2 M0,4 l4,-4 M3,5 l2,-2" stroke="rgba(255,255,255,0.1)" stroke-width="1"/>
			</pattern>
		</defs>

		<!-- Grid -->
		{#if showGrid}
			<g class="grid">
				<!-- Horizontal grid lines -->
				{#each yGridLines() as line}
					<line
						x1={PADDING.left}
						y1={line.y}
						x2={chartWidth - PADDING.right}
						y2={line.y}
						stroke="rgba(255, 255, 255, 0.05)"
						stroke-dasharray="2,2"
					/>
					<text
						x={PADDING.left - 8}
						y={line.y + 4}
						fill="rgba(255, 255, 255, 0.4)"
						font-size="10"
						text-anchor="end"
						font-family="'JetBrains Mono', monospace"
					>
						{line.label}
					</text>
				{/each}

				<!-- Vertical grid lines -->
				{#each xGridLines() as line}
					<line
						x1={line.x}
						y1={PADDING.top}
						x2={line.x}
						y2={height - PADDING.bottom}
						stroke="rgba(255, 255, 255, 0.05)"
						stroke-dasharray="2,2"
					/>
					<text
						x={line.x}
						y={height - PADDING.bottom + 16}
						fill="rgba(255, 255, 255, 0.4)"
						font-size="10"
						text-anchor="middle"
						font-family="'JetBrains Mono', monospace"
					>
						{line.label}
					</text>
				{/each}
			</g>
		{/if}

		<!-- Prediction zone background -->
		{#if showPredictions && chartData.some(s => s.predictionPoints?.length)}
			<rect
				x={scaleX(chartData[0]?.points[chartData[0]?.points.length - 1]?.timestamp ?? new Date().toISOString())}
				y={PADDING.top}
				width={chartWidth - PADDING.right - scaleX(chartData[0]?.points[chartData[0]?.points.length - 1]?.timestamp ?? new Date().toISOString())}
				height={height - PADDING.top - PADDING.bottom}
				fill="url(#prediction-pattern)"
			/>
		{/if}

		<!-- Series -->
		{#each chartData as series, i}
			{@const color = SERIES_COLORS[i % SERIES_COLORS.length]}

			<!-- Area fill -->
			{#if chartType === 'area' || chartType === 'stackedArea'}
				<path
					d={generatePath(series.points, true)}
					fill="url(#gradient-{i})"
					class="area-path"
				/>
			{/if}

			<!-- Main line -->
			<path
				d={generatePath(series.points)}
				fill="none"
				stroke={color}
				stroke-width="2"
				stroke-linecap="round"
				stroke-linejoin="round"
				class="line-path"
			/>

			<!-- Prediction line -->
			{#if showPredictions && series.predictionPoints?.length}
				<path
					d={generatePath(series.predictionPoints)}
					fill="none"
					stroke={color}
					stroke-width="2"
					stroke-linecap="round"
					stroke-linejoin="round"
					stroke-dasharray="5,5"
					opacity="0.6"
					class="prediction-path"
				/>
			{/if}

			<!-- Data points on hover -->
			{#each series.points as point, j}
				<circle
					cx={scaleX(point.timestamp)}
					cy={scaleY(point.value)}
					r="3"
					fill={color}
					opacity={hoveredPoint?.seriesIndex === i && hoveredPoint?.pointIndex === j ? 1 : 0}
					class="data-point"
				/>
			{/each}

			<!-- Latest point indicator -->
			{@const lastPoint = series.points[series.points.length - 1]}
			{#if lastPoint}
				<circle
					cx={scaleX(lastPoint.timestamp)}
					cy={scaleY(lastPoint.value)}
					r="4"
					fill={color}
					class="latest-point"
				/>
				<circle
					cx={scaleX(lastPoint.timestamp)}
					cy={scaleY(lastPoint.value)}
					r="8"
					fill={color}
					opacity="0.3"
					class="latest-point-glow"
				/>
			{/if}
		{/each}

		<!-- Axes -->
		<line
			x1={PADDING.left}
			y1={height - PADDING.bottom}
			x2={chartWidth - PADDING.right}
			y2={height - PADDING.bottom}
			stroke="rgba(255, 255, 255, 0.2)"
		/>
		<line
			x1={PADDING.left}
			y1={PADDING.top}
			x2={PADDING.left}
			y2={height - PADDING.bottom}
			stroke="rgba(255, 255, 255, 0.2)"
		/>
	</svg>

	<!-- Legend -->
	{#if showLegend}
		<div class="chart-legend">
			{#each latestValues() as item}
				<div class="legend-item">
					<div class="legend-color" style="background: {item.color}"></div>
					<span class="legend-name">{formatMetricName(item.name)}</span>
					<span class="legend-value" style="color: {item.color}">
						{item.value.toFixed(1)}
					</span>
					<span class="legend-trend">
						{#if item.trend === 'up'}
							<TrendingUp size={12} color={OMNNIS_TOKENS.colors.neonGold} />
						{:else if item.trend === 'down'}
							<TrendingDown size={12} color={OMNNIS_TOKENS.colors.neonGreen} />
						{:else}
							<Minus size={12} color="rgba(255,255,255,0.4)" />
						{/if}
					</span>
				</div>
			{/each}

			{#if showPredictions}
				<div class="legend-item prediction-indicator">
					<div class="legend-prediction-line"></div>
					<span class="legend-name">Predicted</span>
				</div>
			{/if}
		</div>
	{/if}

	<!-- Time indicator -->
	<div class="time-indicator">
		<Clock size={12} />
		<span>Last {timeRange / 60}min</span>
	</div>
</div>

<style>
	.timeseries-chart {
		display: flex;
		flex-direction: column;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 12px;
		padding: 1rem;
		position: relative;
	}

	.chart-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 0.75rem;
	}

	.chart-header h3 {
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.7);
		margin: 0;
	}

	.chart-controls {
		display: flex;
		gap: 0.25rem;
	}

	.control-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.control-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: rgba(255, 255, 255, 0.8);
	}

	.chart-svg {
		width: 100%;
		overflow: visible;
	}

	.line-path {
		filter: drop-shadow(0 0 4px currentColor);
		transition: opacity 0.2s ease;
	}

	.area-path {
		transition: opacity 0.2s ease;
	}

	.prediction-path {
		animation: dashMove 20s linear infinite;
	}

	@keyframes dashMove {
		to {
			stroke-dashoffset: -100;
		}
	}

	.data-point {
		transition: opacity 0.2s ease;
	}

	.latest-point {
		filter: drop-shadow(0 0 6px currentColor);
	}

	.latest-point-glow {
		animation: pulse 2s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 0.3; transform: scale(1); }
		50% { opacity: 0.1; transform: scale(1.5); }
	}

	.chart-legend {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		margin-top: 0.75rem;
		padding-top: 0.75rem;
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
	}

	.legend-color {
		width: 12px;
		height: 3px;
		border-radius: 1px;
	}

	.legend-name {
		color: rgba(255, 255, 255, 0.5);
	}

	.legend-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
	}

	.legend-trend {
		display: flex;
		align-items: center;
	}

	.legend-prediction-line {
		width: 16px;
		height: 2px;
		background: repeating-linear-gradient(
			90deg,
			rgba(255, 255, 255, 0.3),
			rgba(255, 255, 255, 0.3) 4px,
			transparent 4px,
			transparent 8px
		);
	}

	.prediction-indicator {
		margin-left: auto;
		opacity: 0.6;
	}

	.time-indicator {
		position: absolute;
		top: 0.75rem;
		right: 4rem;
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.3);
		font-family: 'JetBrains Mono', monospace;
	}
</style>
