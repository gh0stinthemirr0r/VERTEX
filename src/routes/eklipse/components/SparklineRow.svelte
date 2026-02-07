<script lang="ts">
	import { fade } from 'svelte/transition';
	import TrendArrow from './TrendArrow.svelte';

	// Props
	interface Props {
		label: string;
		value: number;
		unit?: string;
		data?: number[];
		trend?: number;
		warningThreshold?: number;
		criticalThreshold?: number;
		maxPoints?: number;
		height?: number;
		showTrend?: boolean;
		onClick?: () => void;
	}

	let {
		label,
		value,
		unit = '',
		data = [],
		trend = 0,
		warningThreshold,
		criticalThreshold,
		maxPoints = 30,
		height = 24,
		showTrend = true,
		onClick
	}: Props = $props();

	// Limit data points
	let displayData = $derived(data.slice(-maxPoints));

	// Calculate min/max for scaling
	let minValue = $derived(Math.min(...displayData, 0));
	let maxValue = $derived(Math.max(...displayData, 100));
	let range = $derived(maxValue - minValue || 1);

	// Generate SVG path
	let pathD = $derived(() => {
		if (displayData.length < 2) return '';

		const width = 80;
		const xStep = width / (displayData.length - 1);

		const points = displayData.map((v, i) => {
			const x = i * xStep;
			const y = height - ((v - minValue) / range) * height;
			return `${x},${y}`;
		});

		return `M ${points.join(' L ')}`;
	});

	// Get fill path (closed polygon for gradient fill)
	let fillPathD = $derived(() => {
		if (displayData.length < 2) return '';

		const width = 80;
		const xStep = width / (displayData.length - 1);

		const points = displayData.map((v, i) => {
			const x = i * xStep;
			const y = height - ((v - minValue) / range) * height;
			return `${x},${y}`;
		});

		return `M 0,${height} L ${points.join(' L ')} L ${width},${height} Z`;
	});

	// Determine color based on current value
	let color = $derived(() => {
		if (criticalThreshold !== undefined && value >= criticalThreshold) {
			return 'var(--color-critical, #ff4757)';
		}
		if (warningThreshold !== undefined && value >= warningThreshold) {
			return 'var(--color-warning, #ffa502)';
		}
		return 'var(--color-success, #00ff88)';
	});

	// Format value
	function formatValue(v: number): string {
		if (v >= 1000000) return `${(v / 1000000).toFixed(1)}M`;
		if (v >= 1000) return `${(v / 1000).toFixed(1)}K`;
		if (v < 10) return v.toFixed(1);
		return Math.round(v).toString();
	}
</script>

<button
	class="sparkline-row"
	class:clickable={!!onClick}
	onclick={() => onClick?.()}
	disabled={!onClick}
	transition:fade={{ duration: 150 }}
>
	<span class="row-label">{label}</span>

	<div class="sparkline-container">
		<svg
			viewBox="0 0 80 {height}"
			preserveAspectRatio="none"
			class="sparkline-svg"
		>
			<!-- Gradient definition -->
			<defs>
				<linearGradient id="sparkline-gradient-{label.replace(/\s/g, '')}" x1="0" y1="0" x2="0" y2="1">
					<stop offset="0%" stop-color={color()} stop-opacity="0.3" />
					<stop offset="100%" stop-color={color()} stop-opacity="0" />
				</linearGradient>
			</defs>

			<!-- Threshold lines -->
			{#if warningThreshold !== undefined}
				{@const y = height - ((warningThreshold - minValue) / range) * height}
				<line
					x1="0"
					y1={y}
					x2="80"
					y2={y}
					stroke="var(--color-warning, #ffa502)"
					stroke-opacity="0.3"
					stroke-dasharray="2,2"
				/>
			{/if}

			{#if criticalThreshold !== undefined}
				{@const y = height - ((criticalThreshold - minValue) / range) * height}
				<line
					x1="0"
					y1={y}
					x2="80"
					y2={y}
					stroke="var(--color-critical, #ff4757)"
					stroke-opacity="0.3"
					stroke-dasharray="2,2"
				/>
			{/if}

			<!-- Fill area -->
			{#if fillPathD()}
				<path
					d={fillPathD()}
					fill="url(#sparkline-gradient-{label.replace(/\s/g, '')})"
				/>
			{/if}

			<!-- Line -->
			{#if pathD()}
				<path
					d={pathD()}
					fill="none"
					stroke={color()}
					stroke-width="1.5"
					stroke-linecap="round"
					stroke-linejoin="round"
					class="sparkline-path"
				/>
			{/if}

			<!-- Current value dot -->
			{#if displayData.length > 0}
				{@const lastY = height - ((displayData[displayData.length - 1] - minValue) / range) * height}
				<circle
					cx="80"
					cy={lastY}
					r="2.5"
					fill={color()}
					class="current-dot"
				/>
			{/if}
		</svg>
	</div>

	<span class="row-value" style="color: {color()}">
		{formatValue(value)}{unit}
	</span>

	{#if showTrend && trend !== 0}
		<span class="row-trend">
			<TrendArrow
				value={trend}
				size="sm"
				showValue={false}
				invertColors={warningThreshold !== undefined}
			/>
		</span>
	{/if}
</button>

<style>
	.sparkline-row {
		display: grid;
		grid-template-columns: 1fr 80px auto auto;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid transparent;
		border-radius: 6px;
		text-align: left;
		cursor: default;
		transition: all 0.2s ease;
	}

	.sparkline-row.clickable {
		cursor: pointer;
	}

	.sparkline-row.clickable:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(255, 255, 255, 0.1);
	}

	.row-label {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.8);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.sparkline-container {
		width: 80px;
		height: 24px;
	}

	.sparkline-svg {
		width: 100%;
		height: 100%;
	}

	.sparkline-path {
		transition: stroke 0.3s ease;
	}

	.current-dot {
		filter: drop-shadow(0 0 3px currentColor);
	}

	.row-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		min-width: 60px;
		text-align: right;
	}

	.row-trend {
		display: flex;
		align-items: center;
		min-width: 24px;
	}
</style>
