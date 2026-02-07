<script lang="ts">
	import type { ComponentType } from 'svelte';
	import { TrendingUp, TrendingDown, Minus, ArrowUpRight, ArrowDownRight } from 'lucide-svelte';

	interface Props {
		label: string;
		value: string | number;
		icon?: ComponentType;
		color?: 'cyan' | 'green' | 'red' | 'yellow' | 'violet' | 'electric';
		variant?: 'default' | 'glass' | 'outline' | 'solid';
		size?: 'sm' | 'md' | 'lg';
		trend?: 'up' | 'down' | 'neutral';
		trendValue?: string;
		subtitle?: string;
		loading?: boolean;
		pulse?: boolean;
		href?: string;
		onclick?: () => void;
	}

	let {
		label,
		value,
		icon,
		color = 'cyan',
		variant = 'default',
		size = 'md',
		trend,
		trendValue,
		subtitle,
		loading = false,
		pulse = false,
		href,
		onclick
	}: Props = $props();

	const colorConfig: Record<string, { primary: string; bg: string; glow: string }> = {
		cyan: { primary: '#00f5ff', bg: 'rgba(0, 245, 255, 0.12)', glow: 'rgba(0, 245, 255, 0.4)' },
		green: { primary: '#00ffaa', bg: 'rgba(0, 255, 170, 0.12)', glow: 'rgba(0, 255, 170, 0.4)' },
		red: { primary: '#ff3366', bg: 'rgba(255, 51, 102, 0.12)', glow: 'rgba(255, 51, 102, 0.4)' },
		yellow: { primary: '#ffaa00', bg: 'rgba(255, 170, 0, 0.12)', glow: 'rgba(255, 170, 0, 0.4)' },
		violet: { primary: '#bf00ff', bg: 'rgba(191, 0, 255, 0.12)', glow: 'rgba(191, 0, 255, 0.4)' },
		electric: { primary: '#00ffaa', bg: 'rgba(0, 255, 170, 0.12)', glow: 'rgba(0, 255, 170, 0.4)' }
	};

	const config = $derived(colorConfig[color]);
	const isInteractive = $derived(!!href || !!onclick);

	function getTrendIcon(t: string | undefined) {
		if (t === 'up') return TrendingUp;
		if (t === 'down') return TrendingDown;
		return Minus;
	}
</script>

{#if href}
	<a
		{href}
		class="stat-card stat-card--{variant} stat-card--{size}"
		class:interactive={isInteractive}
		class:pulse
		class:loading
		style="
			--stat-primary: {config.primary};
			--stat-bg: {config.bg};
			--stat-glow: {config.glow};
		"
	>
		<div class="card-inner">
			{#if icon}
				<div class="stat-icon">
					<svelte:component this={icon} size={size === 'lg' ? 28 : size === 'sm' ? 20 : 24} strokeWidth={1.5} />
					<div class="icon-glow"></div>
				</div>
			{/if}

			<div class="stat-content">
				<span class="stat-value" class:loading>
					{#if loading}
						<span class="skeleton"></span>
					{:else}
						{value}
					{/if}
				</span>
				<span class="stat-label">{label}</span>
				{#if subtitle}
					<span class="stat-subtitle">{subtitle}</span>
				{/if}
			</div>

			{#if trend && trendValue && !loading}
				<div class="stat-trend" class:up={trend === 'up'} class:down={trend === 'down'}>
					<svelte:component this={getTrendIcon(trend)} size={14} strokeWidth={2} />
					<span class="trend-value">{trendValue}</span>
				</div>
			{/if}

			{#if isInteractive}
				<div class="card-arrow">
					<ArrowUpRight size={18} strokeWidth={1.5} />
				</div>
			{/if}
		</div>

		<!-- Decorative Elements -->
		<div class="card-accent"></div>
		<div class="card-glow"></div>
		{#if pulse}
			<div class="pulse-indicator"></div>
		{/if}
	</a>
{:else}
	<div
		class="stat-card stat-card--{variant} stat-card--{size}"
		class:interactive={isInteractive}
		class:pulse
		class:loading
		style="
			--stat-primary: {config.primary};
			--stat-bg: {config.bg};
			--stat-glow: {config.glow};
		"
		role={onclick ? 'button' : undefined}
		tabindex={onclick ? 0 : undefined}
		onclick={onclick}
		onkeydown={(e) => e.key === 'Enter' && onclick?.()}
	>
		<div class="card-inner">
			{#if icon}
				<div class="stat-icon">
					<svelte:component this={icon} size={size === 'lg' ? 28 : size === 'sm' ? 20 : 24} strokeWidth={1.5} />
					<div class="icon-glow"></div>
				</div>
			{/if}

			<div class="stat-content">
				<span class="stat-value" class:loading>
					{#if loading}
						<span class="skeleton"></span>
					{:else}
						{value}
					{/if}
				</span>
				<span class="stat-label">{label}</span>
				{#if subtitle}
					<span class="stat-subtitle">{subtitle}</span>
				{/if}
			</div>

			{#if trend && trendValue && !loading}
				<div class="stat-trend" class:up={trend === 'up'} class:down={trend === 'down'}>
					<svelte:component this={getTrendIcon(trend)} size={14} strokeWidth={2} />
					<span class="trend-value">{trendValue}</span>
				</div>
			{/if}

			{#if isInteractive}
				<div class="card-arrow">
					<ArrowUpRight size={18} strokeWidth={1.5} />
				</div>
			{/if}
		</div>

		<!-- Decorative Elements -->
		<div class="card-accent"></div>
		<div class="card-glow"></div>
		{#if pulse}
			<div class="pulse-indicator"></div>
		{/if}
	</div>
{/if}

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Base Card
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stat-card {
		position: relative;
		display: block;
		text-decoration: none;
		border-radius: var(--radius-xl, 1rem);
		overflow: hidden;
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1);
	}

	.stat-card--default {
		background: rgba(10, 15, 30, 0.8);
		border: 1px solid rgba(255, 255, 255, 0.08);
	}

	.stat-card--glass {
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		backdrop-filter: blur(12px);
		-webkit-backdrop-filter: blur(12px);
	}

	.stat-card--outline {
		background: transparent;
		border: 1px solid var(--stat-primary);
	}

	.stat-card--solid {
		background: var(--stat-bg);
		border: 1px solid var(--stat-primary);
	}

	.stat-card:hover {
		border-color: var(--stat-primary);
		transform: translateY(-2px);
	}

	.stat-card:hover .card-glow {
		opacity: 1;
	}

	.stat-card:hover .card-arrow {
		opacity: 1;
		transform: translate(0, 0);
	}

	.stat-card.interactive {
		cursor: pointer;
	}

	.stat-card.interactive:active {
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Sizes
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stat-card--sm .card-inner {
		padding: var(--space-3, 0.75rem) var(--space-4, 1rem);
		gap: var(--space-3, 0.75rem);
	}

	.stat-card--md .card-inner {
		padding: var(--space-4, 1rem) var(--space-5, 1.25rem);
		gap: var(--space-4, 1rem);
	}

	.stat-card--lg .card-inner {
		padding: var(--space-5, 1.25rem) var(--space-6, 1.5rem);
		gap: var(--space-5, 1.25rem);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Inner Layout
	   ═══════════════════════════════════════════════════════════════════════════ */

	.card-inner {
		position: relative;
		display: flex;
		align-items: center;
		z-index: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Icon
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stat-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		color: var(--stat-primary);
	}

	.stat-card--sm .stat-icon {
		width: 40px;
		height: 40px;
		background: var(--stat-bg);
		border-radius: var(--radius-md, 0.375rem);
	}

	.stat-card--md .stat-icon {
		width: 52px;
		height: 52px;
		background: var(--stat-bg);
		border-radius: var(--radius-lg, 0.5rem);
	}

	.stat-card--lg .stat-icon {
		width: 64px;
		height: 64px;
		background: var(--stat-bg);
		border-radius: var(--radius-lg, 0.5rem);
	}

	.icon-glow {
		position: absolute;
		inset: 0;
		background: var(--stat-primary);
		border-radius: inherit;
		filter: blur(12px);
		opacity: 0.2;
		z-index: -1;
		transition: opacity 0.3s ease;
	}

	.stat-card:hover .icon-glow {
		opacity: 0.35;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stat-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.stat-value {
		font-weight: 700;
		color: var(--text-primary, #f1f5f9);
		line-height: 1.2;
		font-variant-numeric: tabular-nums;
	}

	.stat-card--sm .stat-value { font-size: var(--text-xl, 1.25rem); }
	.stat-card--md .stat-value { font-size: var(--text-2xl, 1.5rem); }
	.stat-card--lg .stat-value { font-size: var(--text-3xl, 1.875rem); }

	.stat-label {
		font-weight: 500;
		color: var(--text-tertiary, #64748b);
	}

	.stat-card--sm .stat-label { font-size: var(--text-xs, 0.75rem); }
	.stat-card--md .stat-label { font-size: var(--text-sm, 0.875rem); }
	.stat-card--lg .stat-label { font-size: var(--text-base, 1rem); }

	.stat-subtitle {
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
		opacity: 0.7;
		margin-top: 2px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Trend
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stat-trend {
		display: flex;
		align-items: center;
		gap: var(--space-1, 0.25rem);
		padding: var(--space-1, 0.25rem) var(--space-2, 0.5rem);
		background: rgba(255, 255, 255, 0.05);
		border-radius: var(--radius-md, 0.375rem);
		font-size: var(--text-xs, 0.75rem);
		font-weight: 600;
		color: var(--text-tertiary, #64748b);
	}

	.stat-trend.up {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}

	.stat-trend.down {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.1);
	}

	.trend-value {
		font-variant-numeric: tabular-nums;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Arrow
	   ═══════════════════════════════════════════════════════════════════════════ */

	.card-arrow {
		position: absolute;
		top: 8px;
		right: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 255, 255, 0.05);
		border-radius: var(--radius-md, 0.375rem);
		color: var(--text-tertiary, #64748b);
		opacity: 0;
		transform: translate(-4px, 4px);
		transition: all 0.3s ease;
	}

	.stat-card:hover .card-arrow {
		color: var(--stat-primary);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Decorative
	   ═══════════════════════════════════════════════════════════════════════════ */

	.card-accent {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, 
			var(--stat-primary) 0%, 
			transparent 100%
		);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.stat-card:hover .card-accent {
		opacity: 1;
	}

	.card-glow {
		position: absolute;
		top: 0;
		right: 0;
		width: 120px;
		height: 120px;
		background: radial-gradient(circle, var(--stat-glow) 0%, transparent 70%);
		opacity: 0;
		transition: opacity 0.3s ease;
		pointer-events: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Pulse Indicator
	   ═══════════════════════════════════════════════════════════════════════════ */

	.pulse-indicator {
		position: absolute;
		top: 12px;
		right: 12px;
		width: 8px;
		height: 8px;
		background: var(--stat-primary);
		border-radius: 50%;
		box-shadow: 0 0 8px var(--stat-primary);
	}

	.stat-card.pulse .pulse-indicator {
		animation: pulseGlow 1.5s ease-in-out infinite;
	}

	@keyframes pulseGlow {
		0%, 100% {
			opacity: 1;
			box-shadow: 0 0 0 0 var(--stat-glow);
		}
		50% {
			opacity: 0.7;
			box-shadow: 0 0 0 8px transparent;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Loading State
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stat-card.loading {
		pointer-events: none;
	}

	.skeleton {
		display: inline-block;
		width: 80px;
		height: 1.2em;
		background: linear-gradient(
			90deg,
			rgba(255, 255, 255, 0.05) 0%,
			rgba(255, 255, 255, 0.1) 50%,
			rgba(255, 255, 255, 0.05) 100%
		);
		background-size: 200% 100%;
		border-radius: var(--radius-sm, 0.25rem);
		animation: shimmer 1.5s infinite;
	}

	@keyframes shimmer {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.stat-card,
		.card-arrow,
		.card-accent,
		.card-glow,
		.icon-glow {
			transition: none;
		}

		.stat-card.pulse .pulse-indicator,
		.skeleton {
			animation: none;
		}

		.stat-card:hover {
			transform: none;
		}
	}
</style>