<script lang="ts">
	import type { Component } from 'svelte';

	// Props
	interface Props {
		title: string;
		value: string | number;
		subtitle?: string;
		icon?: Component;
		color?: string;
		trend?: 'up' | 'down' | 'neutral';
		trendValue?: string;
		size?: 'sm' | 'md' | 'lg';
		variant?: 'default' | 'outlined' | 'filled';
	}

	let {
		title,
		value,
		subtitle,
		icon,
		color = '#00f0ff',
		trend,
		trendValue,
		size = 'md',
		variant = 'default'
	}: Props = $props();

	// Size classes
	let sizeClass = $derived(() => {
		switch (size) {
			case 'sm': return 'metric-sm';
			case 'lg': return 'metric-lg';
			default: return 'metric-md';
		}
	});

	// Trend colors
	let trendColor = $derived(() => {
		switch (trend) {
			case 'up': return '#00ff88';
			case 'down': return '#ff3366';
			default: return 'rgba(255,255,255,0.5)';
		}
	});
</script>

<div
	class="metric-card {sizeClass()} {variant}"
	style="--metric-color: {color}"
>
	{#if icon}
		<div class="metric-icon">
			<svelte:component this={icon} size={size === 'lg' ? 24 : size === 'sm' ? 16 : 20} />
		</div>
	{/if}

	<div class="metric-content">
		<span class="metric-title">{title}</span>
		<div class="metric-value-row">
			<span class="metric-value">{value}</span>
			{#if trend && trendValue}
				<span class="metric-trend" style="color: {trendColor()}">
					{trend === 'up' ? '↑' : trend === 'down' ? '↓' : '→'}
					{trendValue}
				</span>
			{/if}
		</div>
		{#if subtitle}
			<span class="metric-subtitle">{subtitle}</span>
		{/if}
	</div>
</div>

<style>
	.metric-card {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		transition: all 0.2s ease;
	}

	.metric-card:hover {
		border-color: rgba(100, 116, 139, 0.3);
		background: rgba(15, 23, 42, 0.5);
	}

	.metric-card.outlined {
		background: transparent;
		border-color: var(--metric-color);
		border-opacity: 0.3;
	}

	.metric-card.filled {
		background: color-mix(in srgb, var(--metric-color) 10%, transparent);
		border-color: color-mix(in srgb, var(--metric-color) 30%, transparent);
	}

	/* Size variants */
	.metric-sm {
		padding: 0.75rem;
	}

	.metric-sm .metric-title {
		font-size: 0.6875rem;
	}

	.metric-sm .metric-value {
		font-size: 1rem;
	}

	.metric-md .metric-title {
		font-size: 0.75rem;
	}

	.metric-md .metric-value {
		font-size: 1.25rem;
	}

	.metric-lg {
		padding: 1.25rem;
	}

	.metric-lg .metric-title {
		font-size: 0.875rem;
	}

	.metric-lg .metric-value {
		font-size: 1.75rem;
	}

	.metric-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 10px;
		color: var(--metric-color);
		flex-shrink: 0;
	}

	.metric-sm .metric-icon {
		width: 32px;
		height: 32px;
		border-radius: 8px;
	}

	.metric-lg .metric-icon {
		width: 48px;
		height: 48px;
		border-radius: 12px;
	}

	.metric-content {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		min-width: 0;
	}

	.metric-title {
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.03em;
	}

	.metric-value-row {
		display: flex;
		align-items: baseline;
		gap: 0.5rem;
	}

	.metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 700;
		color: #fff;
		line-height: 1.2;
	}

	.metric-trend {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		font-weight: 500;
	}

	.metric-subtitle {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}
</style>
