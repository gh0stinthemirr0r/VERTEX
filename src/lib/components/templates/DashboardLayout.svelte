<script lang="ts">
	import type { Snippet } from 'svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import { Activity, Zap } from 'lucide-svelte';

	interface Props {
		children: Snippet;
		title: string;
		subtitle?: string;
		actions?: Snippet;
		variant?: 'default' | 'compact' | 'immersive';
		showBreadcrumb?: boolean;
		breadcrumb?: string[];
		statusIndicator?: 'idle' | 'active' | 'warning' | 'critical';
	}

	let {
		children,
		title,
		subtitle,
		actions,
		variant = 'default',
		showBreadcrumb = false,
		breadcrumb = [],
		statusIndicator
	}: Props = $props();

	const statusColors = {
		idle: '#64748b',
		active: '#00ffaa',
		warning: '#ffaa00',
		critical: '#ff3366'
	};
</script>

<div class="dashboard-layout dashboard-layout--{variant}">
	<!-- Ambient background effects -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
	</div>

	<!-- Header -->
	<header class="dashboard-header">
		<!-- Top accent line -->
		<div class="header-accent-line"></div>

		<div class="header-content">
			<div class="header-left">
				{#if showBreadcrumb && breadcrumb.length > 0}
					<nav class="breadcrumb" aria-label="Breadcrumb">
						{#each breadcrumb as crumb, i}
							<span class="crumb">{crumb}</span>
							{#if i < breadcrumb.length - 1}
								<span class="crumb-separator">/</span>
							{/if}
						{/each}
					</nav>
				{/if}

				<div class="title-row">
					{#if statusIndicator}
						<div 
							class="status-indicator"
							class:active={statusIndicator === 'active'}
							class:warning={statusIndicator === 'warning'}
							class:critical={statusIndicator === 'critical'}
							style="--status-color: {statusColors[statusIndicator]}"
						>
							<Zap size={14} />
							<div class="status-pulse"></div>
						</div>
					{/if}
					<GlowText as="h1" color="cyan" size="2xl">{title}</GlowText>
				</div>

				{#if subtitle}
					<p class="subtitle">{subtitle}</p>
				{/if}
			</div>

			{#if actions}
				<div class="header-right">
					{@render actions()}
				</div>
			{/if}
		</div>

		<!-- Racing light -->
		<div class="header-racing-light"></div>
	</header>

	<!-- Main content -->
	<main class="dashboard-content">
		{@render children()}
	</main>

	<!-- Bottom ambient glow -->
	<div class="bottom-glow"></div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dashboard-layout {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-6, 1.5rem);
		min-height: 100%;
		padding: var(--space-6, 1.5rem);
		overflow: hidden;
	}

	.dashboard-layout--compact {
		gap: var(--space-4, 1rem);
		padding: var(--space-4, 1rem);
	}

	.dashboard-layout--immersive {
		padding: var(--space-8, 2rem);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ambient Layer
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: absolute;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
		z-index: 0;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(80px);
		opacity: 0.15;
	}

	.orb-1 {
		top: -100px;
		right: -50px;
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, #00f5ff, transparent 70%);
		animation: orbFloat 20s ease-in-out infinite;
	}

	.orb-2 {
		bottom: -150px;
		left: -100px;
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, #a855f7, transparent 70%);
		animation: orbFloat 25s ease-in-out infinite reverse;
	}

	@keyframes orbFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		33% { transform: translate(30px, -20px) scale(1.05); }
		66% { transform: translate(-20px, 30px) scale(0.95); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dashboard-header {
		position: relative;
		z-index: 1;
		background: rgba(10, 15, 30, 0.6);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: var(--radius-xl, 1rem);
		overflow: hidden;
		backdrop-filter: blur(12px);
		-webkit-backdrop-filter: blur(12px);
	}

	.header-accent-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00f5ff, #a855f7, transparent);
		opacity: 0.8;
	}

	.header-content {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: var(--space-4, 1rem);
		padding: var(--space-5, 1.25rem) var(--space-6, 1.5rem);
	}

	.dashboard-layout--compact .header-content {
		padding: var(--space-4, 1rem);
	}

	.header-left {
		display: flex;
		flex-direction: column;
		gap: var(--space-2, 0.5rem);
	}

	.breadcrumb {
		display: flex;
		align-items: center;
		gap: var(--space-2, 0.5rem);
		font-size: var(--text-xs, 0.75rem);
	}

	.crumb {
		color: var(--text-tertiary, #64748b);
		transition: color 0.2s ease;
	}

	.crumb:last-child {
		color: var(--text-secondary, #94a3b8);
	}

	.crumb-separator {
		color: rgba(255, 255, 255, 0.2);
	}

	.title-row {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
	}

	.status-indicator {
		display: flex;
		align-items: center;
		justify-content: center;
		position: relative;
		width: 28px;
		height: 28px;
		background: rgba(100, 116, 139, 0.15);
		border: 1px solid var(--status-color);
		border-radius: var(--radius-md, 0.375rem);
		color: var(--status-color);
	}

	.status-indicator.active,
	.status-indicator.warning,
	.status-indicator.critical {
		animation: statusGlow 2s ease-in-out infinite;
	}

	@keyframes statusGlow {
		0%, 100% { box-shadow: 0 0 0 0 rgba(var(--status-color), 0.3); }
		50% { box-shadow: 0 0 12px rgba(var(--status-color), 0.4); }
	}

	.status-pulse {
		position: absolute;
		inset: -3px;
		border: 1px solid var(--status-color);
		border-radius: inherit;
		animation: statusPulse 2s ease-out infinite;
	}

	@keyframes statusPulse {
		0% { transform: scale(1); opacity: 0.6; }
		100% { transform: scale(1.4); opacity: 0; }
	}

	.subtitle {
		color: var(--text-tertiary, #64748b);
		font-size: var(--text-sm, 0.875rem);
		margin: 0;
		max-width: 600px;
	}

	.header-right {
		display: flex;
		gap: var(--space-3, 0.75rem);
		flex-wrap: wrap;
		align-items: center;
	}

	.header-racing-light {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		overflow: hidden;
	}

	.header-racing-light::after {
		content: '';
		position: absolute;
		width: 30%;
		height: 100%;
		background: linear-gradient(90deg, transparent, #00f5ff, transparent);
		animation: racingLight 4s ease-in-out infinite;
	}

	@keyframes racingLight {
		0%, 100% { left: -30%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.dashboard-content {
		flex: 1;
		position: relative;
		z-index: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Bottom Glow
	   ═══════════════════════════════════════════════════════════════════════════ */

	.bottom-glow {
		position: fixed;
		bottom: 0;
		left: 50%;
		transform: translateX(-50%);
		width: 60%;
		height: 200px;
		background: radial-gradient(ellipse at bottom, rgba(0, 245, 255, 0.08), transparent 70%);
		pointer-events: none;
		z-index: 0;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 768px) {
		.dashboard-layout {
			padding: var(--space-4, 1rem);
		}

		.header-content {
			flex-direction: column;
			align-items: flex-start;
		}

		.header-right {
			width: 100%;
			justify-content: flex-start;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.ambient-orb,
		.header-racing-light::after,
		.status-indicator,
		.status-pulse {
			animation: none;
		}

		.status-indicator.active,
		.status-indicator.warning,
		.status-indicator.critical {
			box-shadow: 0 0 8px var(--status-color);
		}
	}
</style>