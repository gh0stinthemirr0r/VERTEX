<script lang="ts">
	import { tweened } from 'svelte/motion';
	import { cubicOut } from 'svelte/easing';

	// Props
	interface Props {
		title: string;
		value: number;
		unit?: string;
		icon: any;
		type?: 'gauge' | 'bar' | 'ring' | 'counter';
		warningThreshold?: number;
		criticalThreshold?: number;
		maxValue?: number;
		sparklineData?: number[];
		enlarged?: boolean;
		onclick?: () => void;
	}

	let {
		title,
		value,
		unit = '%',
		icon,
		type = 'gauge',
		warningThreshold = 60,
		criticalThreshold = 80,
		maxValue = 100,
		sparklineData = [],
		enlarged = false,
		onclick
	}: Props = $props();

	// Animated value
	const animatedValue = tweened(0, {
		duration: 500,
		easing: cubicOut
	});

	// Update animated value when value changes
	$effect(() => {
		animatedValue.set(value);
	});

	// Severity color calculation
	function getColor(val: number): string {
		if (val >= criticalThreshold) return '#ff3366';
		if (val >= warningThreshold) return '#ffaa00';
		return '#00ff88';
	}

	let color = $derived(getColor(value));
	let glowColor = $derived(`${color}40`);

	// Sparkline path calculation
	function getSparklinePath(data: number[]): string {
		if (data.length < 2) return '';
		const width = 100;
		const height = 30;
		const max = Math.max(...data, maxValue * 0.8);
		const min = Math.min(...data, 0);
		const range = max - min || 1;

		const points = data.map((v, i) => {
			const x = (i / (data.length - 1)) * width;
			const y = height - ((v - min) / range) * height;
			return `${x},${y}`;
		});

		return `M${points.join(' L')}`;
	}

	let sparklinePath = $derived(getSparklinePath(sparklineData));
</script>

<button
	class="metric-tile"
	class:enlarged
	class:warning={value >= warningThreshold && value < criticalThreshold}
	class:critical={value >= criticalThreshold}
	style="--tile-color: {color}; --tile-glow: {glowColor}"
	{onclick}
>
	<div class="tile-header">
		<div class="tile-icon">
			<svelte:component this={icon} size={18} />
		</div>
		<span class="tile-title">{title}</span>
	</div>

	<div class="tile-content">
		{#if type === 'gauge'}
			<!-- Semi-circular gauge -->
			<div class="gauge-container">
				<svg viewBox="0 0 100 55" class="gauge-svg">
					<!-- Background arc -->
					<path
						d="M10,50 A40,40 0 0,1 90,50"
						fill="none"
						stroke="rgba(255,255,255,0.1)"
						stroke-width="8"
						stroke-linecap="round"
					/>
					<!-- Value arc -->
					<path
						d="M10,50 A40,40 0 0,1 90,50"
						fill="none"
						stroke={color}
						stroke-width="8"
						stroke-linecap="round"
						stroke-dasharray="{($animatedValue / maxValue) * 125.6} 125.6"
						style="filter: drop-shadow(0 0 4px {color})"
					/>
				</svg>
				<div class="gauge-value" style="color: {color}">
					{Math.round($animatedValue)}<span class="gauge-unit">{unit}</span>
				</div>
			</div>
		{:else if type === 'ring'}
			<!-- Full ring gauge -->
			<div class="ring-container">
				<svg viewBox="0 0 100 100" class="ring-svg">
					<circle
						cx="50" cy="50" r="40"
						fill="none"
						stroke="rgba(255,255,255,0.1)"
						stroke-width="8"
					/>
					<circle
						cx="50" cy="50" r="40"
						fill="none"
						stroke={color}
						stroke-width="8"
						stroke-dasharray="{($animatedValue / maxValue) * 251.2} 251.2"
						transform="rotate(-90 50 50)"
						style="filter: drop-shadow(0 0 4px {color})"
					/>
				</svg>
				<div class="ring-center">
					<span class="ring-value" style="color: {color}">{Math.round($animatedValue)}</span>
					<span class="ring-unit">{unit}</span>
				</div>
			</div>
		{:else if type === 'bar'}
			<!-- Horizontal bar -->
			<div class="bar-container">
				<div class="bar-value" style="color: {color}">
					{Math.round($animatedValue)}<span class="bar-unit">{unit}</span>
				</div>
				<div class="bar-track">
					<div
						class="bar-fill"
						style="width: {($animatedValue / maxValue) * 100}%; background: {color}; box-shadow: 0 0 10px {color}"
					></div>
				</div>
			</div>
		{:else if type === 'counter'}
			<!-- Counter display -->
			<div class="counter-container">
				<span class="counter-value" style="color: {color}">
					{Math.round($animatedValue).toLocaleString()}
				</span>
				<span class="counter-unit">{unit}</span>
			</div>
		{/if}
	</div>

	<!-- Sparkline -->
	{#if sparklineData.length > 1}
		<div class="sparkline-container">
			<svg viewBox="0 0 100 30" preserveAspectRatio="none" class="sparkline">
				<path
					d={sparklinePath}
					fill="none"
					stroke={color}
					stroke-width="1.5"
					opacity="0.6"
				/>
			</svg>
		</div>
	{/if}

	<!-- Glow border effect -->
	<div class="tile-glow"></div>
</button>

<style>
	.metric-tile {
		position: relative;
		display: flex;
		flex-direction: column;
		padding: 1rem;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.15);
		border-radius: 16px;
		cursor: pointer;
		transition: all 0.3s ease;
		overflow: hidden;
		min-width: 160px;
	}

	.metric-tile:hover {
		transform: translateY(-2px);
		border-color: var(--tile-color);
	}

	.metric-tile.enlarged {
		min-width: 200px;
	}

	.metric-tile.warning {
		border-color: rgba(255, 170, 0, 0.3);
	}

	.metric-tile.critical {
		border-color: rgba(255, 51, 102, 0.3);
		animation: criticalPulse 2s ease-in-out infinite;
	}

	@keyframes criticalPulse {
		0%, 100% { box-shadow: 0 0 0 0 rgba(255, 51, 102, 0); }
		50% { box-shadow: 0 0 20px 5px rgba(255, 51, 102, 0.3); }
	}

	.tile-glow {
		position: absolute;
		inset: 0;
		border-radius: 16px;
		box-shadow: inset 0 0 20px var(--tile-glow);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.metric-tile:hover .tile-glow {
		opacity: 1;
	}

	.tile-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.75rem;
	}

	.tile-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(0, 255, 136, 0.1);
		border-radius: 6px;
		color: var(--tile-color);
	}

	.tile-title {
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.7);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.tile-content {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	/* Gauge styles */
	.gauge-container {
		position: relative;
		width: 100%;
		max-width: 120px;
	}

	.gauge-svg {
		width: 100%;
		height: auto;
	}

	.gauge-value {
		position: absolute;
		bottom: 5px;
		left: 50%;
		transform: translateX(-50%);
		font-size: 1.5rem;
		font-weight: 700;
		text-shadow: 0 0 10px currentColor;
	}

	.gauge-unit {
		font-size: 0.75rem;
		font-weight: 400;
		opacity: 0.7;
	}

	/* Ring styles */
	.ring-container {
		position: relative;
		width: 80px;
		height: 80px;
	}

	.ring-svg {
		width: 100%;
		height: 100%;
	}

	.ring-center {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
	}

	.ring-value {
		font-size: 1.25rem;
		font-weight: 700;
		line-height: 1;
	}

	.ring-unit {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Bar styles */
	.bar-container {
		width: 100%;
	}

	.bar-value {
		font-size: 1.25rem;
		font-weight: 700;
		margin-bottom: 0.5rem;
	}

	.bar-unit {
		font-size: 0.75rem;
		opacity: 0.7;
	}

	.bar-track {
		width: 100%;
		height: 8px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		overflow: hidden;
	}

	.bar-fill {
		height: 100%;
		border-radius: 4px;
		transition: width 0.5s ease;
	}

	/* Counter styles */
	.counter-container {
		display: flex;
		flex-direction: column;
		align-items: center;
	}

	.counter-value {
		font-size: 1.75rem;
		font-weight: 700;
		font-family: 'JetBrains Mono', monospace;
		text-shadow: 0 0 10px currentColor;
	}

	.counter-unit {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Sparkline */
	.sparkline-container {
		height: 30px;
		margin-top: 0.75rem;
		opacity: 0.8;
	}

	.sparkline {
		width: 100%;
		height: 100%;
	}
</style>
