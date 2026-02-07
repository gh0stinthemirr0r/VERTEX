<script lang="ts">
	import { TrendingUp, TrendingDown, Minus, ArrowUp, ArrowDown, ChevronsUp, ChevronsDown } from 'lucide-svelte';

	// Props
	interface Props {
		value: number;
		threshold?: number;
		highThreshold?: number;
		showValue?: boolean;
		unit?: string;
		size?: 'sm' | 'md' | 'lg';
		invertColors?: boolean;
		format?: 'auto' | 'percent' | 'absolute';
	}

	let {
		value,
		threshold = 1,
		highThreshold = 5,
		showValue = true,
		unit = '',
		size = 'md',
		invertColors = false,
		format = 'auto'
	}: Props = $props();

	// Size configuration
	const sizeConfig = {
		sm: { icon: 12, font: '0.6875rem' },
		md: { icon: 16, font: '0.8125rem' },
		lg: { icon: 20, font: '1rem' }
	};

	// Computed values
	let config = $derived(sizeConfig[size]);

	let direction = $derived(() => {
		if (Math.abs(value) < threshold) return 'stable';
		if (value > 0) return value > highThreshold ? 'high_up' : 'up';
		return value < -highThreshold ? 'high_down' : 'down';
	});

	let icon = $derived(() => {
		switch (direction()) {
			case 'high_up': return ChevronsUp;
			case 'up': return TrendingUp;
			case 'high_down': return ChevronsDown;
			case 'down': return TrendingDown;
			default: return Minus;
		}
	});

	let color = $derived(() => {
		const isUp = direction().includes('up');
		const isDown = direction().includes('down');
		const isStable = direction() === 'stable';

		if (isStable) return 'var(--color-muted, rgba(255,255,255,0.5))';

		// For metrics where up is bad (like CPU, memory), invert colors
		if (invertColors) {
			if (isUp) return 'var(--color-warning, #ffa502)';
			if (isDown) return 'var(--color-success, #00ff88)';
		} else {
			if (isUp) return 'var(--color-success, #00ff88)';
			if (isDown) return 'var(--color-warning, #ffa502)';
		}
		return 'var(--color-muted, rgba(255,255,255,0.5))';
	});

	let formattedValue = $derived(() => {
		const absValue = Math.abs(value);
		const sign = value >= 0 ? '+' : '-';

		if (format === 'percent' || (format === 'auto' && absValue < 100)) {
			return `${sign}${absValue.toFixed(1)}${unit || '%'}`;
		}
		if (absValue >= 1000000) {
			return `${sign}${(absValue / 1000000).toFixed(1)}M${unit}`;
		}
		if (absValue >= 1000) {
			return `${sign}${(absValue / 1000).toFixed(1)}K${unit}`;
		}
		return `${sign}${absValue.toFixed(1)}${unit}`;
	});

	let animationClass = $derived(() => {
		if (direction() === 'stable') return '';
		if (direction().includes('high')) return 'pulse';
		return 'bounce';
	});
</script>

<span
	class="trend-arrow {size} {animationClass()}"
	style="--trend-color: {color()}"
	title="{formattedValue()} change"
>
	<svelte:component this={icon()} size={config.icon} />
	{#if showValue}
		<span class="trend-value" style="font-size: {config.font}">
			{formattedValue()}
		</span>
	{/if}
</span>

<style>
	.trend-arrow {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		color: var(--trend-color);
		transition: color 0.3s ease;
	}

	.trend-arrow.sm {
		gap: 0.125rem;
	}

	.trend-arrow.lg {
		gap: 0.375rem;
	}

	.trend-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
	}

	/* Animations */
	.bounce :global(svg) {
		animation: bounce 0.5s ease-in-out;
	}

	.pulse :global(svg) {
		animation: pulse 1s ease-in-out infinite;
	}

	@keyframes bounce {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-3px); }
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.6; }
	}
</style>
