<script lang="ts">
	// Props
	interface BarData {
		label: string;
		value: number;
		color?: string;
	}

	interface Props {
		data: BarData[];
		width?: number;
		height?: number;
		barHeight?: number;
		gap?: number;
		maxValue?: number;
		showValues?: boolean;
		showLabels?: boolean;
		horizontal?: boolean;
		defaultColor?: string;
		formatValue?: (value: number) => string;
	}

	let {
		data,
		width = 300,
		height,
		barHeight = 24,
		gap = 8,
		maxValue,
		showValues = true,
		showLabels = true,
		horizontal = true,
		defaultColor = '#00f0ff',
		formatValue = (v: number) => v.toFixed(0)
	}: Props = $props();

	// Calculate max value
	let computedMax = $derived(() => maxValue || Math.max(...data.map(d => d.value), 1));

	// Calculate height for horizontal bars
	let computedHeight = $derived(() => {
		if (height) return height;
		return data.length * (barHeight + gap) - gap;
	});

	// Calculate bar dimensions
	let bars = $derived(() => {
		if (horizontal) {
			return data.map((d, i) => {
				const barWidth = (d.value / computedMax()) * (width - (showLabels ? 80 : 0) - (showValues ? 50 : 0));
				return {
					...d,
					x: showLabels ? 80 : 0,
					y: i * (barHeight + gap),
					width: Math.max(2, barWidth),
					height: barHeight,
					percentage: (d.value / computedMax()) * 100
				};
			});
		} else {
			const barWidth = (width - (data.length - 1) * gap) / data.length;
			return data.map((d, i) => {
				const barH = (d.value / computedMax()) * (computedHeight() - (showLabels ? 25 : 0));
				return {
					...d,
					x: i * (barWidth + gap),
					y: computedHeight() - barH - (showLabels ? 25 : 0),
					width: barWidth,
					height: barH,
					percentage: (d.value / computedMax()) * 100
				};
			});
		}
	});
</script>

<div class="bar-chart">
	<svg width={width} height={computedHeight()} viewBox="0 0 {width} {computedHeight()}">
		{#each bars() as bar, i (bar.label)}
			{#if horizontal}
				<!-- Horizontal bar -->
				<g class="bar-group" style="--bar-index: {i}">
					{#if showLabels}
						<text
							x="0"
							y={bar.y + barHeight / 2}
							dominant-baseline="middle"
							fill="rgba(255,255,255,0.6)"
							font-size="11"
							class="bar-label"
						>
							{bar.label}
						</text>
					{/if}

					<!-- Background bar -->
					<rect
						x={bar.x}
						y={bar.y}
						width={width - bar.x - (showValues ? 50 : 0)}
						height={bar.height}
						rx="4"
						fill="rgba(255,255,255,0.05)"
						class="bar-bg"
					/>

					<!-- Value bar -->
					<rect
						x={bar.x}
						y={bar.y}
						width={bar.width}
						height={bar.height}
						rx="4"
						fill={bar.color || defaultColor}
						class="bar-value"
					/>

					{#if showValues}
						<text
							x={width - 5}
							y={bar.y + barHeight / 2}
							text-anchor="end"
							dominant-baseline="middle"
							fill="rgba(255,255,255,0.8)"
							font-size="11"
							font-family="JetBrains Mono, monospace"
							class="bar-text"
						>
							{formatValue(bar.value)}
						</text>
					{/if}
				</g>
			{:else}
				<!-- Vertical bar -->
				<g class="bar-group" style="--bar-index: {i}">
					<!-- Background bar -->
					<rect
						x={bar.x}
						y="0"
						width={bar.width}
						height={computedHeight() - (showLabels ? 25 : 0)}
						rx="4"
						fill="rgba(255,255,255,0.05)"
						class="bar-bg"
					/>

					<!-- Value bar -->
					<rect
						x={bar.x}
						y={bar.y}
						width={bar.width}
						height={bar.height}
						rx="4"
						fill={bar.color || defaultColor}
						class="bar-value"
					/>

					{#if showValues}
						<text
							x={bar.x + bar.width / 2}
							y={bar.y - 5}
							text-anchor="middle"
							fill="rgba(255,255,255,0.8)"
							font-size="10"
							font-family="JetBrains Mono, monospace"
							class="bar-text"
						>
							{formatValue(bar.value)}
						</text>
					{/if}

					{#if showLabels}
						<text
							x={bar.x + bar.width / 2}
							y={computedHeight() - 5}
							text-anchor="middle"
							fill="rgba(255,255,255,0.6)"
							font-size="10"
							class="bar-label"
						>
							{bar.label}
						</text>
					{/if}
				</g>
			{/if}
		{/each}
	</svg>
</div>

<style>
	.bar-chart {
		display: block;
	}

	.bar-chart svg {
		display: block;
	}

	.bar-group {
		opacity: 0;
		animation: fadeIn 0.3s ease forwards;
		animation-delay: calc(var(--bar-index) * 0.05s);
	}

	@keyframes fadeIn {
		to {
			opacity: 1;
		}
	}

	.bar-value {
		transition: width 0.3s ease, height 0.3s ease;
	}

	.bar-bg {
		opacity: 0.5;
	}
</style>
