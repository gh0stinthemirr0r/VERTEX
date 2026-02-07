<script lang="ts">
	import { onMount } from 'svelte';
	import { tweened } from 'svelte/motion';
	import { cubicOut } from 'svelte/easing';

	// Props
	interface Props {
		value: number;
		min?: number;
		max?: number;
		label?: string;
		unit?: string;
		warningThreshold?: number;
		criticalThreshold?: number;
		size?: 'sm' | 'md' | 'lg';
		showTicks?: boolean;
		animated?: boolean;
	}

	let {
		value,
		min = 0,
		max = 100,
		label = '',
		unit = '%',
		warningThreshold = 70,
		criticalThreshold = 85,
		size = 'md',
		showTicks = true,
		animated = true
	}: Props = $props();

	// Animated value
	const displayValue = tweened(0, {
		duration: animated ? 800 : 0,
		easing: cubicOut
	});

	// Update display value when input changes
	$effect(() => {
		displayValue.set(value);
	});

	// Size configuration
	const sizeConfig = {
		sm: { radius: 40, strokeWidth: 6, fontSize: 14, labelSize: 10 },
		md: { radius: 60, strokeWidth: 8, fontSize: 20, labelSize: 12 },
		lg: { radius: 80, strokeWidth: 10, fontSize: 28, labelSize: 14 }
	};

	// Computed values
	let config = $derived(sizeConfig[size]);
	let normalizedValue = $derived(Math.min(Math.max((value - min) / (max - min), 0), 1));
	let displayNormalized = $derived(Math.min(Math.max(($displayValue - min) / (max - min), 0), 1));

	// Arc calculations (270 degree arc)
	let startAngle = -225; // Start from bottom-left
	let endAngle = 45; // End at bottom-right
	let totalAngle = 270;

	// Calculate arc path
	function describeArc(cx: number, cy: number, radius: number, startAngle: number, endAngle: number): string {
		const start = polarToCartesian(cx, cy, radius, endAngle);
		const end = polarToCartesian(cx, cy, radius, startAngle);
		const largeArcFlag = endAngle - startAngle <= 180 ? "0" : "1";
		return [
			"M", start.x, start.y,
			"A", radius, radius, 0, largeArcFlag, 0, end.x, end.y
		].join(" ");
	}

	function polarToCartesian(cx: number, cy: number, radius: number, angleInDegrees: number) {
		const angleInRadians = (angleInDegrees - 90) * Math.PI / 180.0;
		return {
			x: cx + (radius * Math.cos(angleInRadians)),
			y: cy + (radius * Math.sin(angleInRadians))
		};
	}

	// Calculate current angle from value
	let currentAngle = $derived(startAngle + (displayNormalized * totalAngle));

	// Get color based on value
	function getColor(val: number): string {
		if (val >= criticalThreshold) return 'var(--color-critical, #ff4757)';
		if (val >= warningThreshold) return 'var(--color-warning, #ffa502)';
		return 'var(--color-success, #00ff88)';
	}

	// Generate tick marks
	function getTicks(): { angle: number; label: string }[] {
		if (!showTicks) return [];
		const ticks = [];
		const steps = 5;
		for (let i = 0; i <= steps; i++) {
			const val = min + (i / steps) * (max - min);
			const angle = startAngle + (i / steps) * totalAngle;
			ticks.push({ angle, label: Math.round(val).toString() });
		}
		return ticks;
	}

	let ticks = $derived(getTicks());
	let currentColor = $derived(getColor(value));

	// SVG dimensions
	let svgSize = $derived(config.radius * 2 + 40);
	let center = $derived(svgSize / 2);
</script>

<div class="gauge-container" style="--gauge-size: {svgSize}px">
	<svg
		width={svgSize}
		height={svgSize}
		viewBox="0 0 {svgSize} {svgSize}"
		class="gauge-svg"
	>
		<!-- Background arc -->
		<path
			d={describeArc(center, center, config.radius, startAngle, endAngle)}
			fill="none"
			stroke="rgba(255, 255, 255, 0.1)"
			stroke-width={config.strokeWidth}
			stroke-linecap="round"
		/>

		<!-- Warning zone arc -->
		{#if warningThreshold < max}
			{@const warningAngle = startAngle + ((warningThreshold - min) / (max - min)) * totalAngle}
			<path
				d={describeArc(center, center, config.radius, warningAngle, startAngle + ((criticalThreshold - min) / (max - min)) * totalAngle)}
				fill="none"
				stroke="rgba(255, 165, 2, 0.2)"
				stroke-width={config.strokeWidth}
				stroke-linecap="round"
			/>
		{/if}

		<!-- Critical zone arc -->
		{#if criticalThreshold < max}
			{@const criticalAngle = startAngle + ((criticalThreshold - min) / (max - min)) * totalAngle}
			<path
				d={describeArc(center, center, config.radius, criticalAngle, endAngle)}
				fill="none"
				stroke="rgba(255, 71, 87, 0.2)"
				stroke-width={config.strokeWidth}
				stroke-linecap="round"
			/>
		{/if}

		<!-- Value arc -->
		<path
			d={describeArc(center, center, config.radius, startAngle, currentAngle)}
			fill="none"
			stroke={currentColor}
			stroke-width={config.strokeWidth}
			stroke-linecap="round"
			class="value-arc"
			style="--arc-color: {currentColor}"
		/>

		<!-- Tick marks -->
		{#each ticks as tick}
			{@const pos = polarToCartesian(center, center, config.radius + 12, tick.angle)}
			<text
				x={pos.x}
				y={pos.y}
				text-anchor="middle"
				dominant-baseline="middle"
				class="tick-label"
				font-size={config.labelSize * 0.8}
			>
				{tick.label}
			</text>
		{/each}

		<!-- Center value -->
		<text
			x={center}
			y={center - 5}
			text-anchor="middle"
			dominant-baseline="middle"
			class="value-text"
			font-size={config.fontSize}
			fill={currentColor}
		>
			{Math.round($displayValue)}
		</text>

		<!-- Unit -->
		<text
			x={center}
			y={center + config.fontSize * 0.6}
			text-anchor="middle"
			dominant-baseline="middle"
			class="unit-text"
			font-size={config.labelSize}
		>
			{unit}
		</text>
	</svg>

	{#if label}
		<div class="gauge-label" style="font-size: {config.labelSize}px">
			{label}
		</div>
	{/if}
</div>

<style>
	.gauge-container {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
	}

	.gauge-svg {
		filter: drop-shadow(0 0 10px rgba(0, 0, 0, 0.3));
	}

	.value-arc {
		filter: drop-shadow(0 0 4px var(--arc-color));
		transition: stroke 0.3s ease;
	}

	.value-text {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 700;
		filter: drop-shadow(0 0 3px currentColor);
	}

	.unit-text {
		fill: rgba(255, 255, 255, 0.5);
		font-weight: 500;
	}

	.tick-label {
		fill: rgba(255, 255, 255, 0.4);
		font-family: 'JetBrains Mono', monospace;
	}

	.gauge-label {
		color: rgba(255, 255, 255, 0.7);
		font-weight: 500;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}
</style>
