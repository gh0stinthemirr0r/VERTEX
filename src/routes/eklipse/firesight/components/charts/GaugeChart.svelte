<script lang="ts">
	// Props
	interface Props {
		value: number;
		max?: number;
		size?: number;
		strokeWidth?: number;
		color?: string;
		bgColor?: string;
		showValue?: boolean;
		showLabel?: boolean;
		label?: string;
		unit?: string;
		thresholds?: { value: number; color: string }[];
	}

	let {
		value,
		max = 100,
		size = 120,
		strokeWidth = 10,
		color = '#00f0ff',
		bgColor = 'rgba(255,255,255,0.1)',
		showValue = true,
		showLabel = true,
		label = '',
		unit = '%',
		thresholds
	}: Props = $props();

	// Calculate percentage
	let percentage = $derived(() => Math.min(100, Math.max(0, (value / max) * 100)));

	// Determine color based on thresholds
	let activeColor = $derived(() => {
		if (!thresholds || thresholds.length === 0) return color;

		// Sort thresholds by value descending
		const sorted = [...thresholds].sort((a, b) => b.value - a.value);

		for (const t of sorted) {
			if (percentage() >= t.value) {
				return t.color;
			}
		}

		return color;
	});

	// SVG calculations
	let radius = $derived(() => (size - strokeWidth) / 2);
	let circumference = $derived(() => 2 * Math.PI * radius());
	let dashOffset = $derived(() => circumference() - (percentage() / 100) * circumference());
</script>

<div class="gauge-chart" style="width: {size}px; height: {size}px;">
	<svg width={size} height={size} viewBox="0 0 {size} {size}">
		<!-- Background circle -->
		<circle
			cx={size / 2}
			cy={size / 2}
			r={radius()}
			fill="none"
			stroke={bgColor}
			stroke-width={strokeWidth}
			class="gauge-bg"
		/>
		<!-- Value circle -->
		<circle
			cx={size / 2}
			cy={size / 2}
			r={radius()}
			fill="none"
			stroke={activeColor()}
			stroke-width={strokeWidth}
			stroke-linecap="round"
			stroke-dasharray={circumference()}
			stroke-dashoffset={dashOffset()}
			transform="rotate(-90 {size / 2} {size / 2})"
			class="gauge-value"
		/>
	</svg>

	<div class="gauge-center">
		{#if showValue}
			<span class="gauge-number" style="color: {activeColor()}">{Math.round(value)}</span>
			{#if unit}
				<span class="gauge-unit">{unit}</span>
			{/if}
		{/if}
		{#if showLabel && label}
			<span class="gauge-label">{label}</span>
		{/if}
	</div>
</div>

<style>
	.gauge-chart {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.gauge-chart svg {
		transform: rotate(0deg);
	}

	.gauge-bg {
		opacity: 0.3;
	}

	.gauge-value {
		transition: stroke-dashoffset 0.5s ease-out, stroke 0.3s ease;
	}

	.gauge-center {
		position: absolute;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
	}

	.gauge-number {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.5rem;
		font-weight: 700;
		line-height: 1;
	}

	.gauge-unit {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		margin-top: 0.125rem;
	}

	.gauge-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		margin-top: 0.25rem;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}
</style>
