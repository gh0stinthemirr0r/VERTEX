<script lang="ts">
	import { onMount } from 'svelte';
	import { healthState } from '$state/health.svelte';
	import { TIER_CONFIG } from '$api/types';

	interface Props {
		size?: number;
		showLabels?: boolean;
		showGrid?: boolean;
		showAxes?: boolean;
		animated?: boolean;
		glowIntensity?: 'low' | 'medium' | 'high';
		variant?: 'default' | 'minimal' | 'detailed';
	}

	let {
		size = 300,
		showLabels = true,
		showGrid = true,
		showAxes = true,
		animated = true,
		glowIntensity = 'medium',
		variant = 'default'
	}: Props = $props();

	let mounted = $state(false);

	onMount(() => {
		if (animated) setTimeout(() => mounted = true, 100);
		else mounted = true;
	});

	const center = $derived(size / 2);
	const radius = $derived(size * 0.38);
	const tiers = 8;

	const radarData = $derived(healthState.getRadarData());
	const displayData = $derived(mounted ? radarData : radarData.map(d => ({ ...d, score: 0 })));

	const polygonPoints = $derived(() => {
		return displayData.map((d, i) => {
			const angle = (Math.PI * 2 * i) / tiers - Math.PI / 2;
			const r = (d.score / 100) * radius;
			const x = center + r * Math.cos(angle);
			const y = center + r * Math.sin(angle);
			return `${x},${y}`;
		}).join(' ');
	});

	const axes = $derived(() => {
		return Array.from({ length: tiers }, (_, i) => {
			const angle = (Math.PI * 2 * i) / tiers - Math.PI / 2;
			return {
				x1: center,
				y1: center,
				x2: center + radius * Math.cos(angle),
				y2: center + radius * Math.sin(angle),
				angle,
				tier: radarData[i]
			};
		});
	});

	const gridCircles = [0.25, 0.5, 0.75, 1].map(scale => ({
		r: radius * scale,
		label: `${Math.round(scale * 100)}%`
	}));

	const labelPositions = $derived(() => {
		return radarData.map((d, i) => {
			const angle = (Math.PI * 2 * i) / tiers - Math.PI / 2;
			const labelRadius = radius + (variant === 'detailed' ? 45 : 35);
			return {
				x: center + labelRadius * Math.cos(angle),
				y: center + labelRadius * Math.sin(angle),
				tier: d.tier,
				name: d.name,
				score: d.score,
				color: d.color,
				angle: angle * (180 / Math.PI) + 90
			};
		});
	});

	const dataPoints = $derived(() => {
		return displayData.map((d, i) => {
			const angle = (Math.PI * 2 * i) / tiers - Math.PI / 2;
			const r = (d.score / 100) * radius;
			return {
				x: center + r * Math.cos(angle),
				y: center + r * Math.sin(angle),
				...d
			};
		});
	});

	const glowOpacity = $derived(
		glowIntensity === 'high' ? 0.5 :
		glowIntensity === 'low' ? 0.2 :
		0.35
	);

	function getGradeColor(score: number): string {
		if (score >= 90) return '#00ffaa';
		if (score >= 80) return '#00ff88';
		if (score >= 70) return '#00f5ff';
		if (score >= 60) return '#ffaa00';
		return '#ff3366';
	}
</script>

<div 
	class="health-radar health-radar--{variant}"
	class:animated={animated && mounted}
	style="--radar-size: {size}px"
>
	<div class="ambient-glow" style="--glow-opacity: {glowOpacity}"></div>

	<svg width={size} height={size} viewBox="0 0 {size} {size}" class="radar-svg">
		<defs>
			<radialGradient id="radarFill" cx="50%" cy="50%" r="50%">
				<stop offset="0%" stop-color="rgba(0, 245, 255, 0.1)" />
				<stop offset="100%" stop-color="rgba(0, 245, 255, 0.25)" />
			</radialGradient>

			<filter id="radarGlow" x="-50%" y="-50%" width="200%" height="200%">
				<feGaussianBlur stdDeviation="4" result="coloredBlur"/>
				<feMerge>
					<feMergeNode in="coloredBlur"/>
					<feMergeNode in="SourceGraphic"/>
				</feMerge>
			</filter>

			<linearGradient id="scanGradient" x1="0%" y1="0%" x2="100%" y2="0%">
				<stop offset="0%" stop-color="transparent" />
				<stop offset="50%" stop-color="rgba(0, 245, 255, 0.6)" />
				<stop offset="100%" stop-color="transparent" />
			</linearGradient>
		</defs>

		{#if showGrid}
			<g class="grid-layer">
				{#each gridCircles as circle, i}
					<circle
						cx={center}
						cy={center}
						r={circle.r}
						fill="none"
						stroke="rgba(255, 255, 255, 0.06)"
						stroke-width="1"
						class="grid-circle"
						style="animation-delay: {i * 100}ms"
					/>
				{/each}
			</g>
		{/if}

		{#if showAxes}
			<g class="axes-layer">
				{#each axes() as axis, i}
					<line
						x1={axis.x1}
						y1={axis.y1}
						x2={axis.x2}
						y2={axis.y2}
						stroke="rgba(255, 255, 255, 0.08)"
						stroke-width="1"
						class="axis-line"
						style="animation-delay: {i * 50}ms"
					/>
					<circle
						cx={axis.x2}
						cy={axis.y2}
						r="3"
						fill={axis.tier?.color || '#00f5ff'}
						opacity="0.5"
					/>
				{/each}
			</g>
		{/if}

		<polygon
			points={polygonPoints()}
			fill="url(#radarFill)"
			stroke="var(--neon-cyan, #00f5ff)"
			stroke-width="2"
			stroke-linejoin="round"
			class="data-polygon"
			filter="url(#radarGlow)"
		/>

		<g class="data-points-layer">
			{#each dataPoints() as point, i}
				<g class="data-point-group" style="animation-delay: {i * 80}ms">
					<circle
						cx={point.x}
						cy={point.y}
						r="12"
						fill={point.color}
						opacity="0.15"
						class="point-glow"
					/>
					<circle
						cx={point.x}
						cy={point.y}
						r="6"
						fill={point.color}
						stroke="rgba(10, 15, 30, 0.8)"
						stroke-width="2"
						class="data-point"
					/>
				</g>
			{/each}
		</g>

		{#if animated}
			<g class="scan-line-group" style="transform-origin: {center}px {center}px">
				<line
					x1={center}
					y1={center}
					x2={center + radius}
					y2={center}
					stroke="url(#scanGradient)"
					stroke-width="2"
					stroke-linecap="round"
				/>
				<circle
					cx={center + radius - 10}
					cy={center}
					r="4"
					fill="var(--neon-cyan, #00f5ff)"
				/>
			</g>
		{/if}

		<g class="center-hub">
			<circle
				cx={center}
				cy={center}
				r="38"
				fill="none"
				stroke="rgba(0, 245, 255, 0.2)"
				stroke-width="1"
			/>
			<circle
				cx={center}
				cy={center}
				r="32"
				fill="rgba(10, 15, 30, 0.9)"
				stroke="var(--neon-cyan, #00f5ff)"
				stroke-width="2"
			/>
			<text
				x={center}
				y={center + 7}
				text-anchor="middle"
				fill={getGradeColor(healthState.overallScore)}
				font-size="22"
				font-weight="700"
				class="score-text"
			>
				{Math.round(healthState.overallScore)}
			</text>
		</g>
	</svg>

	{#if showLabels}
		<div class="labels-layer">
			{#each labelPositions() as label, i}
				<div
					class="tier-label"
					style="
						left: {label.x}px;
						top: {label.y}px;
						--tier-color: {label.color};
						animation-delay: {i * 60}ms;
					"
				>
					<span class="tier-number">T{label.tier}</span>
					{#if variant === 'detailed'}
						<span class="tier-name">{label.name}</span>
					{/if}
					<span class="tier-score">{Math.round(label.score)}%</span>
				</div>
			{/each}
		</div>
	{/if}

	<div 
		class="grade-badge"
		style="--grade-color: {getGradeColor(healthState.overallScore)}"
	>
		<span class="grade-letter">{healthState.grade}</span>
		<div class="grade-glow"></div>
	</div>

	{#if animated}
		<div class="pulse-rings">
			<div class="pulse-ring ring-1"></div>
			<div class="pulse-ring ring-2"></div>
		</div>
	{/if}
</div>

<style>
	.health-radar {
		position: relative;
		display: inline-block;
		width: var(--radar-size);
		height: var(--radar-size);
	}

	.ambient-glow {
		position: absolute;
		inset: -20%;
		background: radial-gradient(circle, rgba(0, 245, 255, var(--glow-opacity)) 0%, transparent 60%);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.5s ease;
	}

	.health-radar.animated .ambient-glow {
		opacity: 1;
	}

	.radar-svg {
		position: relative;
		z-index: 1;
	}

	.grid-circle {
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.health-radar.animated .grid-circle {
		animation: fadeIn 0.4s ease forwards;
	}

	.axis-line {
		opacity: 0;
	}

	.health-radar.animated .axis-line {
		animation: fadeIn 0.3s ease forwards;
	}

	@keyframes fadeIn {
		to { opacity: 1; }
	}

	.data-polygon {
		transition: all 1s cubic-bezier(0.19, 1, 0.22, 1);
	}

	.health-radar.animated .data-polygon {
		animation: polygonGlow 2.5s ease-in-out infinite;
	}

	@keyframes polygonGlow {
		0%, 100% { 
			filter: url(#radarGlow) drop-shadow(0 0 5px rgba(0, 245, 255, 0.5));
		}
		50% { 
			filter: url(#radarGlow) drop-shadow(0 0 15px rgba(0, 245, 255, 0.8));
		}
	}

	.data-point-group {
		opacity: 0;
	}

	.health-radar.animated .data-point-group {
		animation: pointPop 0.4s ease forwards;
	}

	@keyframes pointPop {
		0% { opacity: 0; transform: scale(0); }
		70% { transform: scale(1.2); }
		100% { opacity: 1; transform: scale(1); }
	}

	.data-point {
		transition: r 0.2s ease;
		cursor: pointer;
	}

	.data-point:hover {
		r: 8;
	}

	.point-glow {
		transition: opacity 0.2s ease;
	}

	.data-point:hover + .point-glow,
	.data-point-group:hover .point-glow {
		opacity: 0.4;
	}

	.scan-line-group {
		animation: radarScan 5s linear infinite;
	}

	@keyframes radarScan {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.score-text {
		text-shadow: 0 0 15px currentColor;
	}

	.labels-layer {
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		height: 100%;
		pointer-events: none;
		z-index: 2;
	}

	.tier-label {
		position: absolute;
		transform: translate(-50%, -50%);
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2px;
		opacity: 0;
	}

	.health-radar.animated .tier-label {
		animation: labelIn 0.4s ease forwards;
	}

	@keyframes labelIn {
		from { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
		to { opacity: 1; transform: translate(-50%, -50%) scale(1); }
	}

	.tier-number {
		font-size: 0.7rem;
		font-weight: 700;
		color: var(--tier-color);
		text-shadow: 0 0 8px var(--tier-color);
	}

	.tier-name {
		font-size: 0.55rem;
		color: var(--text-tertiary, #64748b);
		max-width: 60px;
		text-align: center;
		line-height: 1.2;
	}

	.tier-score {
		font-size: 0.65rem;
		font-weight: 600;
		color: var(--text-secondary, #94a3b8);
	}

	.grade-badge {
		position: absolute;
		top: 8px;
		right: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		background: rgba(10, 15, 30, 0.9);
		border: 2px solid var(--grade-color);
		border-radius: var(--radius-lg, 0.5rem);
		z-index: 3;
	}

	.grade-letter {
		font-size: 1.25rem;
		font-weight: 800;
		color: var(--grade-color);
		text-shadow: 0 0 12px var(--grade-color);
	}

	.grade-glow {
		position: absolute;
		inset: -4px;
		background: var(--grade-color);
		border-radius: inherit;
		filter: blur(10px);
		opacity: 0.3;
		z-index: -1;
	}

	.pulse-rings {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		pointer-events: none;
		z-index: 0;
	}

	.pulse-ring {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: 50%;
		animation: pulseExpand 4s ease-out infinite;
	}

	.ring-1 {
		width: 100px;
		height: 100px;
	}

	.ring-2 {
		width: 100px;
		height: 100px;
		animation-delay: 2s;
	}

	@keyframes pulseExpand {
		0% {
			transform: translate(-50%, -50%) scale(0.5);
			opacity: 0.5;
		}
		100% {
			transform: translate(-50%, -50%) scale(3);
			opacity: 0;
		}
	}

	.health-radar--minimal .grade-badge {
		display: none;
	}

	.health-radar--minimal .tier-label {
		font-size: 0.6rem;
	}

	@media (prefers-reduced-motion: reduce) {
		.health-radar.animated .ambient-glow,
		.health-radar.animated .grid-circle,
		.health-radar.animated .axis-line,
		.health-radar.animated .data-point-group,
		.health-radar.animated .tier-label {
			animation: none;
			opacity: 1;
		}

		.health-radar.animated .data-polygon {
			animation: none;
		}

		.scan-line-group,
		.pulse-ring {
			animation: none;
			display: none;
		}
	}
</style>