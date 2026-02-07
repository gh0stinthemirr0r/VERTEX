<script lang="ts">
	import { onMount } from 'svelte';

	// Types
	interface DonutSegment {
		id: string;
		label: string;
		value: number;
		color: string;
	}

	interface Props {
		segments?: DonutSegment[];
		size?: number;
		thickness?: number;
		showLegend?: boolean;
		showCenter?: boolean;
		centerLabel?: string;
		centerValue?: string;
		animated?: boolean;
		onSegmentClick?: (segment: DonutSegment) => void;
	}

	let {
		segments = [],
		size = 200,
		thickness = 24,
		showLegend = true,
		showCenter = true,
		centerLabel = 'Total',
		centerValue,
		animated = true,
		onSegmentClick
	}: Props = $props();

	// State
	let hoveredSegment = $state<string | null>(null);
	let mounted = $state(false);

	// Constants
	const center = size / 2;
	const radius = (size - thickness) / 2;

	// Computed
	let total = $derived(() => segments.reduce((sum, s) => sum + s.value, 0));

	let computedCenterValue = $derived(() => {
		if (centerValue) return centerValue;
		return total().toLocaleString();
	});

	// Calculate segment paths
	function calculateSegments() {
		let currentAngle = -90; // Start from top
		const totalValue = total();

		return segments.map((segment) => {
			const angle = totalValue > 0 ? (segment.value / totalValue) * 360 : 0;
			const startAngle = currentAngle;
			const endAngle = currentAngle + angle;
			currentAngle = endAngle;

			// Convert to radians
			const startRad = (startAngle * Math.PI) / 180;
			const endRad = (endAngle * Math.PI) / 180;

			// Calculate arc
			const largeArc = angle > 180 ? 1 : 0;

			const x1 = center + radius * Math.cos(startRad);
			const y1 = center + radius * Math.sin(startRad);
			const x2 = center + radius * Math.cos(endRad);
			const y2 = center + radius * Math.sin(endRad);

			// For very small segments, use a line
			if (angle < 0.5) {
				return {
					...segment,
					path: '',
					percentage: 0,
					startAngle,
					endAngle
				};
			}

			const path = [
				`M ${x1} ${y1}`,
				`A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2}`
			].join(' ');

			return {
				...segment,
				path,
				percentage: totalValue > 0 ? (segment.value / totalValue) * 100 : 0,
				startAngle,
				endAngle
			};
		});
	}

	let computedSegments = $derived(calculateSegments());

	// Handlers
	function handleSegmentHover(segmentId: string | null) {
		hoveredSegment = segmentId;
	}

	function handleSegmentClick(segment: DonutSegment) {
		onSegmentClick?.(segment);
	}

	onMount(() => {
		mounted = true;
	});
</script>

<div class="donut-chart" style="width: {size}px">
	<svg width={size} height={size} viewBox="0 0 {size} {size}">
		<!-- Background circle -->
		<circle
			cx={center}
			cy={center}
			r={radius}
			fill="none"
			stroke="rgba(255, 255, 255, 0.05)"
			stroke-width={thickness}
		/>

		<!-- Segments -->
		<g class="segments">
			{#each computedSegments as segment, i (segment.id)}
				{#if segment.path}
					<path
						d={segment.path}
						fill="none"
						stroke={segment.color}
						stroke-width={hoveredSegment === segment.id ? thickness + 4 : thickness}
						stroke-linecap="round"
						class="segment"
						class:animated={animated && mounted}
						class:hovered={hoveredSegment === segment.id}
						style="
							animation-delay: {i * 100}ms;
							filter: {hoveredSegment === segment.id ? `drop-shadow(0 0 8px ${segment.color})` : 'none'};
						"
						onmouseenter={() => handleSegmentHover(segment.id)}
						onmouseleave={() => handleSegmentHover(null)}
						onclick={() => handleSegmentClick(segment)}
					/>
				{/if}
			{/each}
		</g>

		<!-- Center content -->
		{#if showCenter}
			<g class="center-content">
				<circle
					cx={center}
					cy={center}
					r={radius - thickness / 2 - 8}
					fill="rgba(10, 15, 30, 0.8)"
				/>
				<text
					x={center}
					y={center - 8}
					text-anchor="middle"
					dominant-baseline="middle"
					fill="rgba(255, 255, 255, 0.5)"
					font-size="11"
				>
					{centerLabel}
				</text>
				<text
					x={center}
					y={center + 12}
					text-anchor="middle"
					dominant-baseline="middle"
					fill="white"
					font-size="20"
					font-weight="700"
					font-family="JetBrains Mono, monospace"
				>
					{computedCenterValue()}
				</text>
			</g>
		{/if}
	</svg>

	<!-- Tooltip -->
	{#if hoveredSegment}
		{@const segment = computedSegments.find(s => s.id === hoveredSegment)}
		{#if segment}
			<div class="donut-tooltip">
				<span class="tooltip-color" style="background: {segment.color}"></span>
				<span class="tooltip-label">{segment.label}</span>
				<span class="tooltip-value">{segment.value.toLocaleString()}</span>
				<span class="tooltip-pct">({segment.percentage.toFixed(1)}%)</span>
			</div>
		{/if}
	{/if}

	<!-- Legend -->
	{#if showLegend}
		<div class="donut-legend">
			{#each computedSegments as segment (segment.id)}
				<button
					class="legend-item"
					class:active={hoveredSegment === segment.id}
					onmouseenter={() => handleSegmentHover(segment.id)}
					onmouseleave={() => handleSegmentHover(null)}
					onclick={() => handleSegmentClick(segment)}
				>
					<span class="legend-color" style="background: {segment.color}"></span>
					<span class="legend-label">{segment.label}</span>
					<span class="legend-value">{segment.percentage.toFixed(1)}%</span>
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.donut-chart {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
	}

	svg {
		display: block;
		overflow: visible;
	}

	.segment {
		cursor: pointer;
		transition: stroke-width 0.2s ease, filter 0.2s ease;
	}

	.segment.animated {
		stroke-dasharray: 1000;
		stroke-dashoffset: 1000;
		animation: segmentReveal 1s ease-out forwards;
	}

	@keyframes segmentReveal {
		to {
			stroke-dashoffset: 0;
		}
	}

	.segment.hovered {
		stroke-opacity: 1;
	}

	/* Tooltip */
	.donut-tooltip {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		white-space: nowrap;
		pointer-events: none;
		z-index: 10;
	}

	.tooltip-color {
		width: 10px;
		height: 10px;
		border-radius: 2px;
		flex-shrink: 0;
	}

	.tooltip-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.8);
	}

	.tooltip-value {
		font-size: 0.75rem;
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
		color: white;
	}

	.tooltip-pct {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Legend */
	.donut-legend {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 0.5rem;
		max-width: 100%;
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 4px;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.legend-item:hover,
	.legend-item.active {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(255, 255, 255, 0.1);
	}

	.legend-color {
		width: 8px;
		height: 8px;
		border-radius: 2px;
		flex-shrink: 0;
	}

	.legend-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.legend-value {
		font-size: 0.625rem;
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.5);
	}
</style>
