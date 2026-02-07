<script lang="ts">
	// Props
	interface Props {
		value: number;
		max?: number;
		size?: number;
		thickness?: number;
		startAngle?: number;
		endAngle?: number;
		color?: string;
		bgColor?: string;
		gradientColors?: string[];
		showValue?: boolean;
		showLabel?: boolean;
		label?: string;
		unit?: string;
		thresholds?: { value: number; color: string }[];
	}

	let {
		value,
		max = 100,
		size = 100,
		thickness = 8,
		startAngle = -135,
		endAngle = 135,
		color = '#00f0ff',
		bgColor = 'rgba(255,255,255,0.1)',
		gradientColors,
		showValue = true,
		showLabel = false,
		label = '',
		unit = '%',
		thresholds
	}: Props = $props();

	// Generate unique ID for gradient
	const gradientId = `radial-gradient-${Math.random().toString(36).substr(2, 9)}`;

	// Calculate percentage
	let percentage = $derived(() => Math.min(100, Math.max(0, (value / max) * 100)));

	// Determine color based on thresholds
	let activeColor = $derived(() => {
		if (gradientColors) return `url(#${gradientId})`;
		if (!thresholds || thresholds.length === 0) return color;

		const sorted = [...thresholds].sort((a, b) => b.value - a.value);
		for (const t of sorted) {
			if (percentage() >= t.value) {
				return t.color;
			}
		}
		return color;
	});

	// Arc calculations
	let center = $derived(() => size / 2);
	let radius = $derived(() => (size - thickness) / 2);

	// Convert angles to radians and calculate arc
	function polarToCartesian(cx: number, cy: number, r: number, angle: number) {
		const rad = (angle - 90) * (Math.PI / 180);
		return {
			x: cx + r * Math.cos(rad),
			y: cy + r * Math.sin(rad)
		};
	}

	function describeArc(cx: number, cy: number, r: number, start: number, end: number) {
		const startPoint = polarToCartesian(cx, cy, r, start);
		const endPoint = polarToCartesian(cx, cy, r, end);
		const largeArc = end - start > 180 ? 1 : 0;
		return `M ${startPoint.x} ${startPoint.y} A ${r} ${r} 0 ${largeArc} 1 ${endPoint.x} ${endPoint.y}`;
	}

	// Background arc (full range)
	let bgArc = $derived(() => describeArc(center(), center(), radius(), startAngle, endAngle));

	// Value arc
	let valueAngle = $derived(() => {
		const range = endAngle - startAngle;
		return startAngle + (percentage() / 100) * range;
	});

	let valueArc = $derived(() => {
		if (percentage() <= 0) return '';
		return describeArc(center(), center(), radius(), startAngle, valueAngle());
	});
</script>

<div class="radial-progress" style="width: {size}px; height: {size}px;">
	<svg width={size} height={size} viewBox="0 0 {size} {size}">
		{#if gradientColors}
			<defs>
				<linearGradient id={gradientId} x1="0%" y1="0%" x2="100%" y2="0%">
					{#each gradientColors as gc, i}
						<stop offset="{(i / (gradientColors.length - 1)) * 100}%" stop-color={gc} />
					{/each}
				</linearGradient>
			</defs>
		{/if}

		<!-- Background arc -->
		<path
			d={bgArc()}
			fill="none"
			stroke={bgColor}
			stroke-width={thickness}
			stroke-linecap="round"
			class="progress-bg"
		/>

		<!-- Value arc -->
		{#if valueArc()}
			<path
				d={valueArc()}
				fill="none"
				stroke={activeColor()}
				stroke-width={thickness}
				stroke-linecap="round"
				class="progress-value"
			/>
		{/if}
	</svg>

	<div class="progress-center">
		{#if showValue}
			<span class="progress-number" style="color: {gradientColors ? color : activeColor()}">{Math.round(value)}</span>
			{#if unit}
				<span class="progress-unit">{unit}</span>
			{/if}
		{/if}
		{#if showLabel && label}
			<span class="progress-label">{label}</span>
		{/if}
	</div>
</div>

<style>
	.radial-progress {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.radial-progress svg {
		position: absolute;
		top: 0;
		left: 0;
	}

	.progress-bg {
		opacity: 0.3;
	}

	.progress-value {
		transition: stroke-dashoffset 0.5s ease-out, stroke 0.3s ease;
	}

	.progress-center {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		z-index: 1;
	}

	.progress-number {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.25rem;
		font-weight: 700;
		line-height: 1;
	}

	.progress-unit {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		margin-top: 0.125rem;
	}

	.progress-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		margin-top: 0.25rem;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}
</style>
