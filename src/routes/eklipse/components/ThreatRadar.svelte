<script lang="ts">
	import { onMount } from 'svelte';

	// Types
	interface ThreatCategory {
		id: string;
		label: string;
		value: number;
		maxValue?: number;
		color?: string;
	}

	interface Props {
		categories?: ThreatCategory[];
		size?: number;
		showLabels?: boolean;
		showValues?: boolean;
		animated?: boolean;
		fillOpacity?: number;
	}

	let {
		categories = [],
		size = 300,
		showLabels = true,
		showValues = true,
		animated = true,
		fillOpacity = 0.3
	}: Props = $props();

	// State
	let mounted = $state(false);
	let hoveredCategory = $state<string | null>(null);

	// Constants
	const center = size / 2;
	const maxRadius = (size / 2) - 40;
	const levels = 5;

	// Default threat categories if none provided
	let defaultCategories: ThreatCategory[] = [
		{ id: 'malware', label: 'Malware', value: 0, color: '#ff3366' },
		{ id: 'spyware', label: 'Spyware', value: 0, color: '#ff6b9d' },
		{ id: 'vulnerability', label: 'Vulnerability', value: 0, color: '#ff8800' },
		{ id: 'virus', label: 'Virus', value: 0, color: '#ffaa00' },
		{ id: 'wildfire', label: 'WildFire', value: 0, color: '#a855f7' },
		{ id: 'url', label: 'URL Filtering', value: 0, color: '#00c8ff' },
		{ id: 'flood', label: 'Flood', value: 0, color: '#00ff88' },
		{ id: 'scan', label: 'Scan', value: 0, color: '#48dbfb' },
	];

	let data = $derived(() => {
		return categories.length > 0 ? categories : defaultCategories;
	});

	// Calculate max value across all categories
	let globalMax = $derived(() => {
		const values = data().map(c => c.maxValue || c.value);
		return Math.max(...values, 100);
	});

	// Calculate angle for each category
	function getAngle(index: number): number {
		return (Math.PI * 2 * index) / data().length - Math.PI / 2;
	}

	// Get point coordinates
	function getPoint(index: number, value: number, max: number): { x: number, y: number } {
		const angle = getAngle(index);
		const radius = (value / max) * maxRadius;
		return {
			x: center + radius * Math.cos(angle),
			y: center + radius * Math.sin(angle)
		};
	}

	// Generate polygon path for data
	function generateDataPath(): string {
		const points = data().map((cat, i) => {
			const max = cat.maxValue || globalMax();
			const point = getPoint(i, cat.value, max);
			return `${point.x},${point.y}`;
		});
		return `M ${points.join(' L ')} Z`;
	}

	// Generate level ring path
	function generateLevelPath(level: number): string {
		const radius = (level / levels) * maxRadius;
		const points = data().map((_, i) => {
			const angle = getAngle(i);
			return `${center + radius * Math.cos(angle)},${center + radius * Math.sin(angle)}`;
		});
		return `M ${points.join(' L ')} Z`;
	}

	// Get label position
	function getLabelPosition(index: number): { x: number, y: number, anchor: string } {
		const angle = getAngle(index);
		const radius = maxRadius + 25;
		const x = center + radius * Math.cos(angle);
		const y = center + radius * Math.sin(angle);

		let anchor = 'middle';
		if (Math.cos(angle) > 0.3) anchor = 'start';
		else if (Math.cos(angle) < -0.3) anchor = 'end';

		return { x, y, anchor };
	}

	// Get severity color based on value percentage
	function getSeverityColor(value: number, max: number): string {
		const percentage = (value / max) * 100;
		if (percentage >= 80) return '#ff3366';
		if (percentage >= 60) return '#ff8800';
		if (percentage >= 40) return '#ffaa00';
		if (percentage >= 20) return '#00c8ff';
		return '#00ff88';
	}

	onMount(() => {
		mounted = true;
	});
</script>

<div class="threat-radar">
	<svg width={size} height={size} viewBox="0 0 {size} {size}">
		<!-- Background levels -->
		<g class="levels">
			{#each Array(levels) as _, i}
				<path
					d={generateLevelPath(i + 1)}
					fill="none"
					stroke="rgba(255, 255, 255, 0.1)"
					stroke-width="1"
				/>
			{/each}
		</g>

		<!-- Axis lines -->
		<g class="axes">
			{#each data() as _, i}
				{@const angle = getAngle(i)}
				<line
					x1={center}
					y1={center}
					x2={center + maxRadius * Math.cos(angle)}
					y2={center + maxRadius * Math.sin(angle)}
					stroke="rgba(255, 255, 255, 0.1)"
					stroke-width="1"
				/>
			{/each}
		</g>

		<!-- Data polygon -->
		<path
			d={generateDataPath()}
			fill="url(#radarGradient)"
			fill-opacity={fillOpacity}
			stroke="#00ff88"
			stroke-width="2"
			class="data-polygon"
			class:animated={animated && mounted}
		/>

		<!-- Data points -->
		<g class="data-points">
			{#each data() as cat, i}
				{@const max = cat.maxValue || globalMax()}
				{@const point = getPoint(i, cat.value, max)}
				{@const color = cat.color || getSeverityColor(cat.value, max)}
				<circle
					cx={point.x}
					cy={point.y}
					r={hoveredCategory === cat.id ? 8 : 5}
					fill={color}
					stroke="white"
					stroke-width="2"
					class="data-point"
					class:animated={animated && mounted}
					style="animation-delay: {i * 100}ms"
					onmouseenter={() => hoveredCategory = cat.id}
					onmouseleave={() => hoveredCategory = null}
				/>
			{/each}
		</g>

		<!-- Labels -->
		{#if showLabels}
			<g class="labels">
				{#each data() as cat, i}
					{@const pos = getLabelPosition(i)}
					{@const color = cat.color || '#ffffff'}
					<text
						x={pos.x}
						y={pos.y}
						text-anchor={pos.anchor}
						dominant-baseline="middle"
						fill={hoveredCategory === cat.id ? color : 'rgba(255, 255, 255, 0.7)'}
						font-size="11"
						font-weight={hoveredCategory === cat.id ? '600' : '400'}
						class="label"
					>
						{cat.label}
					</text>
					{#if showValues}
						<text
							x={pos.x}
							y={pos.y + 14}
							text-anchor={pos.anchor}
							dominant-baseline="middle"
							fill={hoveredCategory === cat.id ? color : 'rgba(255, 255, 255, 0.4)'}
							font-size="10"
							font-family="JetBrains Mono, monospace"
							class="value"
						>
							{cat.value}
						</text>
					{/if}
				{/each}
			</g>
		{/if}

		<!-- Gradient definition -->
		<defs>
			<radialGradient id="radarGradient" cx="50%" cy="50%" r="50%">
				<stop offset="0%" stop-color="#00ff88" stop-opacity="0.8" />
				<stop offset="50%" stop-color="#00c8ff" stop-opacity="0.5" />
				<stop offset="100%" stop-color="#a855f7" stop-opacity="0.3" />
			</radialGradient>
		</defs>
	</svg>

	<!-- Hover tooltip -->
	{#if hoveredCategory}
		{@const cat = data().find(c => c.id === hoveredCategory)}
		{#if cat}
			<div class="radar-tooltip">
				<div class="tooltip-label" style="color: {cat.color || '#00ff88'}">{cat.label}</div>
				<div class="tooltip-value">{cat.value}</div>
				{#if cat.maxValue}
					<div class="tooltip-percentage">
						{((cat.value / cat.maxValue) * 100).toFixed(1)}%
					</div>
				{/if}
			</div>
		{/if}
	{/if}

	<!-- Legend -->
	<div class="radar-legend">
		<div class="legend-title">Threat Categories</div>
		<div class="legend-grid">
			{#each data() as cat}
				{@const color = cat.color || getSeverityColor(cat.value, cat.maxValue || globalMax())}
				<div
					class="legend-item"
					class:active={hoveredCategory === cat.id}
					onmouseenter={() => hoveredCategory = cat.id}
					onmouseleave={() => hoveredCategory = null}
				>
					<span class="legend-dot" style="background: {color}"></span>
					<span class="legend-label">{cat.label}</span>
					<span class="legend-value">{cat.value}</span>
				</div>
			{/each}
		</div>
	</div>
</div>

<style>
	.threat-radar {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
		padding: 1rem;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.15);
		border-radius: 12px;
	}

	svg {
		display: block;
	}

	.data-polygon {
		transition: fill-opacity 0.3s ease;
	}

	.data-polygon.animated {
		animation: polygonReveal 1s ease-out forwards;
		stroke-dasharray: 1000;
		stroke-dashoffset: 1000;
	}

	@keyframes polygonReveal {
		to {
			stroke-dashoffset: 0;
		}
	}

	.data-point {
		cursor: pointer;
		transition: r 0.2s ease, filter 0.2s ease;
	}

	.data-point:hover {
		filter: drop-shadow(0 0 8px currentColor);
	}

	.data-point.animated {
		animation: pointPop 0.4s ease-out forwards;
		opacity: 0;
		transform-origin: center;
	}

	@keyframes pointPop {
		0% {
			opacity: 0;
			transform: scale(0);
		}
		70% {
			transform: scale(1.2);
		}
		100% {
			opacity: 1;
			transform: scale(1);
		}
	}

	.label {
		transition: fill 0.2s ease, font-weight 0.2s ease;
	}

	/* Tooltip */
	.radar-tooltip {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		padding: 0.75rem 1rem;
		text-align: center;
		pointer-events: none;
		z-index: 10;
	}

	.tooltip-label {
		font-size: 0.875rem;
		font-weight: 600;
		margin-bottom: 0.25rem;
	}

	.tooltip-value {
		font-size: 1.5rem;
		font-family: 'JetBrains Mono', monospace;
		font-weight: 700;
		color: white;
	}

	.tooltip-percentage {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		margin-top: 0.25rem;
	}

	/* Legend */
	.radar-legend {
		width: 100%;
		max-width: 400px;
	}

	.legend-title {
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.5rem;
		text-align: center;
	}

	.legend-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 0.375rem;
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.375rem 0.5rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 4px;
		cursor: pointer;
		transition: background 0.2s ease;
	}

	.legend-item:hover,
	.legend-item.active {
		background: rgba(0, 255, 136, 0.1);
	}

	.legend-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex-shrink: 0;
	}

	.legend-label {
		flex: 1;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.legend-value {
		font-size: 0.75rem;
		font-family: 'JetBrains Mono', monospace;
		color: white;
		font-weight: 600;
	}
</style>
