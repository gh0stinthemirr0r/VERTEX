<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronRight } from 'lucide-svelte';

	interface Props {
		children: Snippet;
		title?: string;
		subtitle?: string;
		icon?: Snippet;
		headerActions?: Snippet;
		variant?: 'default' | 'elevated' | 'bordered' | 'glow' | 'minimal';
		padding?: 'none' | 'xs' | 'sm' | 'md' | 'lg' | 'xl';
		accentColor?: 'cyan' | 'violet' | 'green' | 'red' | 'yellow' | 'none';
		collapsible?: boolean;
		defaultCollapsed?: boolean;
		hoverable?: boolean;
		class?: string;
	}

	let {
		children,
		title,
		subtitle,
		icon,
		headerActions,
		variant = 'default',
		padding = 'md',
		accentColor = 'cyan',
		collapsible = false,
		defaultCollapsed = false,
		hoverable = false,
		class: className = ''
	}: Props = $props();

	let isCollapsed = $state(defaultCollapsed);

	const accentColors = {
		cyan: { primary: '#00f5ff', glow: 'rgba(0, 245, 255, 0.15)' },
		violet: { primary: '#a855f7', glow: 'rgba(168, 85, 247, 0.15)' },
		green: { primary: '#00ffaa', glow: 'rgba(0, 255, 170, 0.15)' },
		red: { primary: '#ff3366', glow: 'rgba(255, 51, 102, 0.15)' },
		yellow: { primary: '#ffaa00', glow: 'rgba(255, 170, 0, 0.15)' },
		none: { primary: 'transparent', glow: 'transparent' }
	};

	const accent = $derived(accentColors[accentColor]);

	function toggleCollapse() {
		if (collapsible) isCollapsed = !isCollapsed;
	}
</script>

<div 
	class="glass-panel glass-panel--{variant} padding-{padding} {className}"
	class:hoverable
	class:collapsed={isCollapsed}
	style="--accent-color: {accent.primary}; --accent-glow: {accent.glow}"
>
	<!-- Top accent line -->
	{#if accentColor !== 'none'}
		<div class="panel-accent-line"></div>
	{/if}

	<!-- Header -->
	{#if title || icon || headerActions}
		<header 
			class="panel-header"
			class:clickable={collapsible}
			onclick={toggleCollapse}
			role={collapsible ? 'button' : undefined}
			tabindex={collapsible ? 0 : undefined}
			onkeydown={(e) => e.key === 'Enter' && toggleCollapse()}
		>
			<div class="header-left">
				{#if icon}
					<div class="header-icon">
						{@render icon()}
					</div>
				{/if}
				<div class="header-text">
					{#if title}
						<h2 class="panel-title">{title}</h2>
					{/if}
					{#if subtitle}
						<p class="panel-subtitle">{subtitle}</p>
					{/if}
				</div>
			</div>

			<div class="header-right">
				{#if headerActions}
					<div class="header-actions" onclick={(e) => e.stopPropagation()}>
						{@render headerActions()}
					</div>
				{/if}
				{#if collapsible}
					<div class="collapse-toggle" class:rotated={!isCollapsed}>
						<ChevronRight size={18} />
					</div>
				{/if}
			</div>

			<!-- Header racing light -->
			<div class="header-racing-light"></div>
		</header>
	{/if}

	<!-- Content -->
	{#if !isCollapsed}
		<div class="panel-content">
			{@render children()}
		</div>
	{/if}

	<!-- Corner decorations -->
	<div class="corner-decor top-left"></div>
	<div class="corner-decor top-right"></div>
	<div class="corner-decor bottom-left"></div>
	<div class="corner-decor bottom-right"></div>

	<!-- Hover glow -->
	{#if hoverable}
		<div class="hover-glow"></div>
	{/if}
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel {
		position: relative;
		background: rgba(10, 15, 30, 0.8);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: var(--radius-xl, 1rem);
		overflow: hidden;
		backdrop-filter: blur(12px);
		-webkit-backdrop-filter: blur(12px);
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Variants
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel--elevated {
		box-shadow:
			0 4px 6px -1px rgba(0, 0, 0, 0.4),
			0 2px 4px -2px rgba(0, 0, 0, 0.3),
			0 0 0 1px rgba(255, 255, 255, 0.03) inset;
	}

	.glass-panel--bordered {
		border-color: var(--accent-color);
		box-shadow: 
			0 0 20px var(--accent-glow),
			0 0 0 1px var(--accent-glow) inset;
	}

	.glass-panel--glow {
		border-color: rgba(255, 255, 255, 0.08);
		box-shadow: 
			0 0 40px var(--accent-glow),
			0 4px 20px rgba(0, 0, 0, 0.3);
	}

	.glass-panel--minimal {
		background: rgba(255, 255, 255, 0.02);
		border-color: transparent;
		backdrop-filter: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Hoverable
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel.hoverable {
		cursor: pointer;
	}

	.glass-panel.hoverable:hover {
		border-color: color-mix(in srgb, var(--accent-color) 50%, transparent);
		transform: translateY(-2px);
	}

	.glass-panel.hoverable:hover .hover-glow {
		opacity: 1;
	}

	.glass-panel.hoverable:hover .panel-accent-line {
		opacity: 1;
	}

	.hover-glow {
		position: absolute;
		top: 0;
		right: 0;
		width: 150px;
		height: 150px;
		background: radial-gradient(circle, var(--accent-glow), transparent 70%);
		opacity: 0;
		transition: opacity 0.3s ease;
		pointer-events: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Accent Line
	   ═══════════════════════════════════════════════════════════════════════════ */

	.panel-accent-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, var(--accent-color), transparent);
		opacity: 0.6;
		transition: opacity 0.3s ease;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.panel-header {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-4, 1rem);
		padding: var(--space-4, 1rem) var(--space-5, 1.25rem);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		background: rgba(0, 0, 0, 0.15);
	}

	.panel-header.clickable {
		cursor: pointer;
		user-select: none;
	}

	.panel-header.clickable:hover {
		background: rgba(0, 0, 0, 0.25);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
		min-width: 0;
	}

	.header-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: var(--accent-glow);
		border: 1px solid color-mix(in srgb, var(--accent-color) 30%, transparent);
		border-radius: var(--radius-md, 0.375rem);
		color: var(--accent-color);
		flex-shrink: 0;
	}

	.header-text {
		min-width: 0;
	}

	.panel-title {
		font-size: var(--text-lg, 1.125rem);
		font-weight: 600;
		color: var(--accent-color);
		margin: 0;
		text-shadow: 0 0 20px var(--accent-glow);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.panel-subtitle {
		font-size: var(--text-sm, 0.875rem);
		color: var(--text-tertiary, #64748b);
		margin: var(--space-1, 0.25rem) 0 0;
		line-height: 1.4;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
		flex-shrink: 0;
	}

	.header-actions {
		display: flex;
		align-items: center;
		gap: var(--space-2, 0.5rem);
	}

	.collapse-toggle {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		color: var(--text-tertiary, #64748b);
		transition: transform 0.2s ease;
	}

	.collapse-toggle.rotated {
		transform: rotate(90deg);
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
		width: 25%;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--accent-color), transparent);
		animation: racingLight 4s ease-in-out infinite;
		opacity: 0.5;
	}

	@keyframes racingLight {
		0%, 100% { left: -25%; opacity: 0; }
		10%, 90% { opacity: 0.5; }
		50% { left: 100%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.panel-content {
		position: relative;
	}

	/* Padding variants */
	.padding-none .panel-content { padding: 0; }
	.padding-xs .panel-content { padding: var(--space-2, 0.5rem); }
	.padding-sm .panel-content { padding: var(--space-3, 0.75rem); }
	.padding-md .panel-content { padding: var(--space-4, 1rem); }
	.padding-lg .panel-content { padding: var(--space-6, 1.5rem); }
	.padding-xl .panel-content { padding: var(--space-8, 2rem); }

	/* ═══════════════════════════════════════════════════════════════════════════
	   Corner Decorations
	   ═══════════════════════════════════════════════════════════════════════════ */

	.corner-decor {
		position: absolute;
		width: 8px;
		height: 8px;
		border-color: color-mix(in srgb, var(--accent-color) 30%, transparent);
		border-style: solid;
		border-width: 0;
		opacity: 0.5;
	}

	.corner-decor.top-left {
		top: 4px;
		left: 4px;
		border-top-width: 1px;
		border-left-width: 1px;
	}

	.corner-decor.top-right {
		top: 4px;
		right: 4px;
		border-top-width: 1px;
		border-right-width: 1px;
	}

	.corner-decor.bottom-left {
		bottom: 4px;
		left: 4px;
		border-bottom-width: 1px;
		border-left-width: 1px;
	}

	.corner-decor.bottom-right {
		bottom: 4px;
		right: 4px;
		border-bottom-width: 1px;
		border-right-width: 1px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Collapsed State
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel.collapsed .panel-header {
		border-bottom: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.glass-panel {
			transition: none;
		}

		.header-racing-light::after {
			animation: none;
		}

		.collapse-toggle {
			transition: none;
		}
	}
</style>