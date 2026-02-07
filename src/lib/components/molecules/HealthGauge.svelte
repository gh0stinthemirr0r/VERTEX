<script lang="ts">
	import { onMount } from 'svelte';

	interface Props {
		value: number;
		max?: number;
		size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
		showLabel?: boolean;
		showGrade?: boolean;
		showPercentage?: boolean;
		animated?: boolean;
		variant?: 'default' | 'thick' | 'thin' | 'dual';
		glowIntensity?: 'low' | 'medium' | 'high';
		label?: string;
	}

	let {
		value,
		max = 100,
		size = 'md',
		showLabel = true,
		showGrade = true,
		showPercentage = true,
		animated = true,
		variant = 'default',
		glowIntensity = 'medium',
		label
	}: Props = $props();

	let mounted = $state(false);

	onMount(() => {
		if (animated) {
			setTimeout(() => mounted = true, 100);
		} else {
			mounted = true;
		}
	});

	const percentage = $derived(Math.min(100, Math.max(0, (value / max) * 100)));
	const displayPercentage = $derived(mounted ? percentage : 0);

	const sizeConfig = {
		xs: { diameter: 64, stroke: 5, gradeSize: 0.28, valueSize: 0.14 },
		sm: { diameter: 88, stroke: 6, gradeSize: 0.26, valueSize: 0.13 },
		md: { diameter: 120, stroke: 8, gradeSize: 0.24, valueSize: 0.12 },
		lg: { diameter: 160, stroke: 10, gradeSize: 0.22, valueSize: 0.11 },
		xl: { diameter: 200, stroke: 12, gradeSize: 0.20, valueSize: 0.10 }
	};

	const config = $derived(sizeConfig[size]);
	const diameter = $derived(config.diameter);
	const strokeWidth = $derived(
		variant === 'thick' ? config.stroke * 1.5 :
		variant === 'thin' ? config.stroke * 0.6 :
		config.stroke
	);
	const radius = $derived((diameter - strokeWidth) / 2);
	const circumference = $derived(2 * Math.PI * radius);
	const dashOffset = $derived(circumference - (displayPercentage / 100) * circumference);

	// Inner ring for dual variant
	const innerRadius = $derived(radius - strokeWidth - 4);
	const innerCircumference = $derived(2 * Math.PI * innerRadius);
	const innerDashOffset = $derived(innerCircumference - (displayPercentage / 100) * innerCircumference);

	function getColor(pct: number): { primary: string; secondary: string; glow: string } {
		if (pct >= 90) return { primary: '#00ffaa', secondary: '#00f5ff', glow: 'rgba(0, 255, 170, VAR)' };
		if (pct >= 80) return { primary: '#00ff88', secondary: '#00f5ff', glow: 'rgba(0, 255, 136, VAR)' };
		if (pct >= 70) return { primary: '#00f5ff', secondary: '#00d4ff', glow: 'rgba(0, 245, 255, VAR)' };
		if (pct >= 60) return { primary: '#ffaa00', secondary: '#ff8800', glow: 'rgba(255, 170, 0, VAR)' };
		if (pct >= 40) return { primary: '#ff6600', secondary: '#ff4400', glow: 'rgba(255, 102, 0, VAR)' };
		return { primary: '#ff3366', secondary: '#ff0044', glow: 'rgba(255, 51, 102, VAR)' };
	}

	function getGrade(pct: number): { letter: string; label: string } {
		if (pct >= 95) return { letter: 'A+', label: 'Excellent' };
		if (pct >= 90) return { letter: 'A', label: 'Great' };
		if (pct >= 85) return { letter: 'A-', label: 'Very Good' };
		if (pct >= 80) return { letter: 'B+', label: 'Good' };
		if (pct >= 75) return { letter: 'B', label: 'Above Avg' };
		if (pct >= 70) return { letter: 'B-', label: 'Satisfactory' };
		if (pct >= 65) return { letter: 'C+', label: 'Fair' };
		if (pct >= 60) return { letter: 'C', label: 'Needs Work' };
		if (pct >= 55) return { letter: 'C-', label: 'Below Avg' };
		if (pct >= 50) return { letter: 'D', label: 'Poor' };
		return { letter: 'F', label: 'Critical' };
	}

	const colors = $derived(getColor(percentage));
	const grade = $derived(getGrade(percentage));

	const glowOpacity = $derived(
		glowIntensity === 'high' ? 0.6 :
		glowIntensity === 'low' ? 0.25 :
		0.4
	);

	const glowColor = $derived(colors.glow.replace('VAR', String(glowOpacity)));
</script>

<div 
	class="health-gauge health-gauge--{size} health-gauge--{variant}"
	class:animated={animated && mounted}
	style="
		--gauge-size: {diameter}px;
		--color-primary: {colors.primary};
		--color-secondary: {colors.secondary};
		--glow-color: {glowColor};
		--grade-size: {config.gradeSize};
		--value-size: {config.valueSize};
	"
	role="meter"
	aria-valuenow={Math.round(percentage)}
	aria-valuemin={0}
	aria-valuemax={100}
	aria-label={label || `Health: ${Math.round(percentage)}%`}
>
	<!-- Outer glow ring -->
	<div class="glow-ring"></div>

	<!-- SVG Gauge -->
	<svg
		width={diameter}
		height={diameter}
		viewBox="0 0 {diameter} {diameter}"
		class="gauge-svg"
	>
		<defs>
			<!-- Gradient for progress -->
			<linearGradient id="gaugeGradient-{size}" x1="0%" y1="0%" x2="100%" y2="100%">
				<stop offset="0%" stop-color={colors.primary} />
				<stop offset="100%" stop-color={colors.secondary} />
			</linearGradient>

			<!-- Glow filter -->
			<filter id="gaugeGlow-{size}" x="-50%" y="-50%" width="200%" height="200%">
				<feGaussianBlur stdDeviation="3" result="coloredBlur"/>
				<feMerge>
					<feMergeNode in="coloredBlur"/>
					<feMergeNode in="SourceGraphic"/>
				</feMerge>
			</filter>
		</defs>

		<!-- Background track -->
		<circle
			cx={diameter / 2}
			cy={diameter / 2}
			r={radius}
			fill="none"
			stroke="rgba(255, 255, 255, 0.05)"
			stroke-width={strokeWidth}
		/>

		<!-- Progress circle -->
		<circle
			cx={diameter / 2}
			cy={diameter / 2}
			r={radius}
			fill="none"
			stroke="url(#gaugeGradient-{size})"
			stroke-width={strokeWidth}
			stroke-linecap="round"
			stroke-dasharray={circumference}
			stroke-dashoffset={dashOffset}
			transform="rotate(-90 {diameter / 2} {diameter / 2})"
			class="progress-ring"
			filter="url(#gaugeGlow-{size})"
		/>

		<!-- Inner ring for dual variant -->
		{#if variant === 'dual'}
			<circle
				cx={diameter / 2}
				cy={diameter / 2}
				r={innerRadius}
				fill="none"
				stroke="rgba(255, 255, 255, 0.03)"
				stroke-width={strokeWidth * 0.5}
			/>
			<circle
				cx={diameter / 2}
				cy={diameter / 2}
				r={innerRadius}
				fill="none"
				stroke={colors.secondary}
				stroke-width={strokeWidth * 0.5}
				stroke-linecap="round"
				stroke-dasharray={innerCircumference}
				stroke-dashoffset={innerDashOffset}
				transform="rotate(-90 {diameter / 2} {diameter / 2})"
				class="progress-ring inner-ring"
				style="opacity: 0.5"
			/>
		{/if}

		<!-- Tick marks -->
		{#each [0, 25, 50, 75, 100] as tick}
			{@const angle = (tick / 100) * 360 - 90}
			{@const rad = angle * (Math.PI / 180)}
			{@const x1 = diameter / 2 + (radius + 3) * Math.cos(rad)}
			{@const y1 = diameter / 2 + (radius + 3) * Math.sin(rad)}
			{@const x2 = diameter / 2 + (radius + 6) * Math.cos(rad)}
			{@const y2 = diameter / 2 + (radius + 6) * Math.sin(rad)}
			<line
				{x1} {y1} {x2} {y2}
				stroke="rgba(255, 255, 255, 0.15)"
				stroke-width="1"
			/>
		{/each}
	</svg>

	<!-- Center Content -->
	<div class="gauge-content">
		{#if showLabel && showGrade}
			<span class="gauge-grade">{grade.letter}</span>
		{/if}
		{#if showLabel && showPercentage}
			<span class="gauge-value">{Math.round(displayPercentage)}%</span>
		{/if}
		{#if label}
			<span class="gauge-label">{label}</span>
		{/if}
	</div>

	<!-- Pulse effect -->
	<div class="pulse-ring"></div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.health-gauge {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: var(--gauge-size);
		height: var(--gauge-size);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Glow Ring
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glow-ring {
		position: absolute;
		inset: -8px;
		border-radius: 50%;
		background: radial-gradient(circle, var(--glow-color) 0%, transparent 70%);
		opacity: 0;
		transition: opacity 0.5s ease;
	}

	.health-gauge.animated .glow-ring {
		opacity: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   SVG
	   ═══════════════════════════════════════════════════════════════════════════ */

	.gauge-svg {
		position: absolute;
		top: 0;
		left: 0;
	}

	.progress-ring {
		transition: stroke-dashoffset 1s cubic-bezier(0.19, 1, 0.22, 1);
	}

	.health-gauge.animated .progress-ring {
		animation: ringGlow 2s ease-in-out infinite;
	}

	@keyframes ringGlow {
		0%, 100% {
			filter: url(#gaugeGlow-md) drop-shadow(0 0 4px var(--color-primary));
		}
		50% {
			filter: url(#gaugeGlow-md) drop-shadow(0 0 8px var(--color-primary));
		}
	}

	.inner-ring {
		transition: stroke-dashoffset 1.2s cubic-bezier(0.19, 1, 0.22, 1);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.gauge-content {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		z-index: 1;
	}

	.gauge-grade {
		font-size: calc(var(--gauge-size) * var(--grade-size));
		font-weight: 800;
		color: var(--color-primary);
		text-shadow: 
			0 0 10px var(--color-primary),
			0 0 20px var(--glow-color);
		line-height: 1;
		letter-spacing: -0.02em;
	}

	.gauge-value {
		font-size: calc(var(--gauge-size) * var(--value-size));
		font-weight: 600;
		color: var(--text-secondary, #94a3b8);
		margin-top: 2px;
		font-variant-numeric: tabular-nums;
	}

	.gauge-label {
		font-size: calc(var(--gauge-size) * 0.08);
		font-weight: 500;
		color: var(--text-tertiary, #64748b);
		text-transform: uppercase;
		letter-spacing: 0.1em;
		margin-top: 4px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Pulse Ring
	   ═══════════════════════════════════════════════════════════════════════════ */

	.pulse-ring {
		position: absolute;
		inset: 0;
		border: 2px solid var(--color-primary);
		border-radius: 50%;
		opacity: 0;
	}

	.health-gauge.animated .pulse-ring {
		animation: pulseExpand 3s ease-out infinite;
	}

	@keyframes pulseExpand {
		0% {
			transform: scale(0.95);
			opacity: 0.5;
		}
		100% {
			transform: scale(1.15);
			opacity: 0;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Size Variants
	   ═══════════════════════════════════════════════════════════════════════════ */

	.health-gauge--xs .gauge-label {
		display: none;
	}

	.health-gauge--xs .gauge-value {
		margin-top: 1px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.progress-ring,
		.inner-ring,
		.glow-ring {
			transition: none;
		}

		.health-gauge.animated .progress-ring,
		.health-gauge.animated .pulse-ring {
			animation: none;
		}

		.health-gauge.animated .glow-ring {
			opacity: 0.5;
		}
	}
</style>