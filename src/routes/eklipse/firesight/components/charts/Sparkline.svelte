<script lang="ts">
	import { onMount } from 'svelte';

	// Props
	interface Props {
		data: number[];
		width?: number;
		height?: number;
		color?: string;
		fillColor?: string;
		strokeWidth?: number;
		showFill?: boolean;
		showDots?: boolean;
		animate?: boolean;
	}

	let {
		data,
		width = 100,
		height = 32,
		color = '#00f0ff',
		fillColor,
		strokeWidth = 1.5,
		showFill = false,
		showDots = false,
		animate = true
	}: Props = $props();

	let pathEl: SVGPathElement;
	let mounted = $state(false);

	// Calculate path
	let pathData = $derived(() => {
		if (!data || data.length < 2) return '';

		const min = Math.min(...data);
		const max = Math.max(...data);
		const range = max - min || 1;

		const padding = 2;
		const chartWidth = width - padding * 2;
		const chartHeight = height - padding * 2;

		const points = data.map((value, index) => {
			const x = padding + (index / (data.length - 1)) * chartWidth;
			const y = padding + chartHeight - ((value - min) / range) * chartHeight;
			return { x, y };
		});

		// Create smooth curve using bezier
		let path = `M ${points[0].x} ${points[0].y}`;

		for (let i = 0; i < points.length - 1; i++) {
			const p0 = points[i === 0 ? i : i - 1];
			const p1 = points[i];
			const p2 = points[i + 1];
			const p3 = points[i + 2 >= points.length ? i + 1 : i + 2];

			const cp1x = p1.x + (p2.x - p0.x) / 6;
			const cp1y = p1.y + (p2.y - p0.y) / 6;
			const cp2x = p2.x - (p3.x - p1.x) / 6;
			const cp2y = p2.y - (p3.y - p1.y) / 6;

			path += ` C ${cp1x} ${cp1y}, ${cp2x} ${cp2y}, ${p2.x} ${p2.y}`;
		}

		return path;
	});

	// Fill path (area under curve)
	let fillPath = $derived(() => {
		if (!showFill || !pathData()) return '';
		const padding = 2;
		const chartWidth = width - padding * 2;
		return `${pathData()} L ${padding + chartWidth} ${height - padding} L ${padding} ${height - padding} Z`;
	});

	// Dot positions
	let dots = $derived(() => {
		if (!showDots || !data || data.length < 2) return [];

		const min = Math.min(...data);
		const max = Math.max(...data);
		const range = max - min || 1;

		const padding = 2;
		const chartWidth = width - padding * 2;
		const chartHeight = height - padding * 2;

		return data.map((value, index) => ({
			x: padding + (index / (data.length - 1)) * chartWidth,
			y: padding + chartHeight - ((value - min) / range) * chartHeight,
			value
		}));
	});

	onMount(() => {
		if (animate && pathEl) {
			const length = pathEl.getTotalLength();
			pathEl.style.strokeDasharray = `${length}`;
			pathEl.style.strokeDashoffset = `${length}`;
			requestAnimationFrame(() => {
				pathEl.style.transition = 'stroke-dashoffset 0.5s ease-out';
				pathEl.style.strokeDashoffset = '0';
			});
		}
		mounted = true;
	});
</script>

<svg
	{width}
	{height}
	viewBox="0 0 {width} {height}"
	class="sparkline"
	preserveAspectRatio="none"
>
	{#if showFill && fillPath()}
		<path
			d={fillPath()}
			fill={fillColor || `${color}20`}
			class="sparkline-fill"
		/>
	{/if}
	{#if pathData()}
		<path
			bind:this={pathEl}
			d={pathData()}
			fill="none"
			stroke={color}
			stroke-width={strokeWidth}
			stroke-linecap="round"
			stroke-linejoin="round"
			class="sparkline-line"
		/>
	{/if}
	{#if showDots}
		{#each dots() as dot}
			<circle
				cx={dot.x}
				cy={dot.y}
				r="2"
				fill={color}
				class="sparkline-dot"
			/>
		{/each}
	{/if}
</svg>

<style>
	.sparkline {
		display: block;
	}

	.sparkline-fill {
		opacity: 0.3;
	}

	.sparkline-dot {
		opacity: 0.8;
	}
</style>
