<script lang="ts">
	import type { Severity, SessionStatus } from '$api/types';
	import { 
		AlertCircle, AlertTriangle, Info, CheckCircle, XCircle,
		Play, Check, X, Loader2, Clock
	} from 'lucide-svelte';

	interface Props {
		severity?: Severity;
		status?: SessionStatus;
		label?: string;
		size?: 'xs' | 'sm' | 'md' | 'lg';
		variant?: 'default' | 'outline' | 'solid' | 'glass';
		pulse?: boolean;
		showIcon?: boolean;
		rounded?: boolean;
		glow?: boolean;
	}

	let {
		severity,
		status,
		label,
		size = 'md',
		variant = 'default',
		pulse = false,
		showIcon = false,
		rounded = true,
		glow = false
	}: Props = $props();

	const displayLabel = $derived(label ?? severity ?? status ?? 'Unknown');

	const colorClass = $derived(() => {
		if (severity) {
			switch (severity) {
				case 'Critical': return 'critical';
				case 'High': return 'high';
				case 'Medium': return 'medium';
				case 'Low': return 'low';
				case 'Info': return 'info';
			}
		}
		if (status) {
			switch (status) {
				case 'Running': return 'running';
				case 'Completed': return 'completed';
				case 'Failed': return 'failed';
				case 'Cancelled': return 'cancelled';
				case 'Pending': return 'pending';
				case 'Queued': return 'queued';
				default: return 'default';
			}
		}
		return 'default';
	});

	const iconComponent = $derived(() => {
		if (severity) {
			switch (severity) {
				case 'Critical': return AlertCircle;
				case 'High': return AlertTriangle;
				case 'Medium': return AlertTriangle;
				case 'Low': return Info;
				case 'Info': return Info;
			}
		}
		if (status) {
			switch (status) {
				case 'Running': return Loader2;
				case 'Completed': return CheckCircle;
				case 'Failed': return XCircle;
				case 'Cancelled': return X;
				case 'Pending': return Clock;
				case 'Queued': return Clock;
			}
		}
		return null;
	});

	const iconSize = $derived(() => {
		switch (size) {
			case 'xs': return 10;
			case 'sm': return 12;
			case 'md': return 14;
			case 'lg': return 16;
			default: return 14;
		}
	});
</script>

<span
	class="status-badge status-badge--{size} status-badge--{colorClass()} status-badge--{variant}"
	class:pulse
	class:rounded
	class:glow
	class:has-icon={showIcon}
>
	{#if pulse && !showIcon}
		<span class="pulse-dot"></span>
	{/if}
	
	{#if showIcon && iconComponent()}
		<span class="badge-icon" class:spinning={status === 'Running'}>
			<svelte:component this={iconComponent()} size={iconSize()} strokeWidth={2.5} />
		</span>
	{/if}
	
	<span class="badge-text">{displayLabel}</span>
	
	{#if glow}
		<span class="glow-effect"></span>
	{/if}
</span>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Base Badge
	   ═══════════════════════════════════════════════════════════════════════════ */

	.status-badge {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: var(--space-1-5, 0.375rem);
		font-family: var(--font-sans, system-ui, sans-serif);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		white-space: nowrap;
		overflow: hidden;
		transition: all 0.3s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.status-badge.rounded {
		border-radius: var(--radius-full, 9999px);
	}

	.status-badge:not(.rounded) {
		border-radius: var(--radius-md, 0.375rem);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Sizes
	   ═══════════════════════════════════════════════════════════════════════════ */

	.status-badge--xs {
		padding: 2px 6px;
		font-size: 0.625rem;
		gap: var(--space-1, 0.25rem);
	}

	.status-badge--sm {
		padding: var(--space-1, 0.25rem) var(--space-2, 0.5rem);
		font-size: 0.6875rem;
	}

	.status-badge--md {
		padding: var(--space-1, 0.25rem) var(--space-3, 0.75rem);
		font-size: var(--text-xs, 0.75rem);
	}

	.status-badge--lg {
		padding: var(--space-2, 0.5rem) var(--space-4, 1rem);
		font-size: var(--text-sm, 0.875rem);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Severity Colors
	   ═══════════════════════════════════════════════════════════════════════════ */

	/* Critical */
	.status-badge--critical {
		--badge-color: #ff3366;
		--badge-bg: rgba(255, 51, 102, 0.15);
		--badge-glow: rgba(255, 51, 102, 0.4);
	}

	/* High */
	.status-badge--high {
		--badge-color: #ff6b35;
		--badge-bg: rgba(255, 107, 53, 0.15);
		--badge-glow: rgba(255, 107, 53, 0.4);
	}

	/* Medium */
	.status-badge--medium {
		--badge-color: #ffaa00;
		--badge-bg: rgba(255, 170, 0, 0.15);
		--badge-glow: rgba(255, 170, 0, 0.4);
	}

	/* Low */
	.status-badge--low {
		--badge-color: #00ffaa;
		--badge-bg: rgba(0, 255, 170, 0.15);
		--badge-glow: rgba(0, 255, 170, 0.4);
	}

	/* Info */
	.status-badge--info {
		--badge-color: #00f5ff;
		--badge-bg: rgba(0, 245, 255, 0.15);
		--badge-glow: rgba(0, 245, 255, 0.4);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Status Colors
	   ═══════════════════════════════════════════════════════════════════════════ */

	/* Running */
	.status-badge--running {
		--badge-color: #00ff88;
		--badge-bg: rgba(0, 255, 136, 0.15);
		--badge-glow: rgba(0, 255, 136, 0.4);
	}

	/* Completed */
	.status-badge--completed {
		--badge-color: #00f5ff;
		--badge-bg: rgba(0, 245, 255, 0.15);
		--badge-glow: rgba(0, 245, 255, 0.4);
	}

	/* Failed */
	.status-badge--failed {
		--badge-color: #ff3366;
		--badge-bg: rgba(255, 51, 102, 0.15);
		--badge-glow: rgba(255, 51, 102, 0.4);
	}

	/* Cancelled */
	.status-badge--cancelled {
		--badge-color: #bf00ff;
		--badge-bg: rgba(191, 0, 255, 0.15);
		--badge-glow: rgba(191, 0, 255, 0.4);
	}

	/* Pending */
	.status-badge--pending {
		--badge-color: #ffaa00;
		--badge-bg: rgba(255, 170, 0, 0.15);
		--badge-glow: rgba(255, 170, 0, 0.4);
	}

	/* Queued */
	.status-badge--queued {
		--badge-color: #64748b;
		--badge-bg: rgba(100, 116, 139, 0.15);
		--badge-glow: rgba(100, 116, 139, 0.4);
	}

	/* Default */
	.status-badge--default {
		--badge-color: var(--text-secondary, #94a3b8);
		--badge-bg: var(--bg-tertiary, rgba(255, 255, 255, 0.05));
		--badge-glow: rgba(148, 163, 184, 0.3);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Variants
	   ═══════════════════════════════════════════════════════════════════════════ */

	/* Default */
	.status-badge--default-variant,
	.status-badge:not(.status-badge--outline):not(.status-badge--solid):not(.status-badge--glass) {
		background: var(--badge-bg);
		color: var(--badge-color);
		border: 1px solid var(--badge-color);
	}

	/* Outline */
	.status-badge--outline {
		background: transparent;
		color: var(--badge-color);
		border: 1px solid var(--badge-color);
	}

	/* Solid */
	.status-badge--solid {
		background: var(--badge-color);
		color: var(--bg-primary, #0a0e1a);
		border: 1px solid transparent;
	}

	/* Glass */
	.status-badge--glass {
		background: var(--badge-bg);
		color: var(--badge-color);
		border: 1px solid color-mix(in srgb, var(--badge-color) 30%, transparent);
		backdrop-filter: blur(8px);
		-webkit-backdrop-filter: blur(8px);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Glow Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.status-badge.glow {
		box-shadow: 0 0 15px var(--badge-glow);
	}

	.glow-effect {
		position: absolute;
		inset: -2px;
		background: var(--badge-color);
		border-radius: inherit;
		filter: blur(8px);
		opacity: 0.3;
		z-index: -1;
		animation: glowPulse 2s ease-in-out infinite;
	}

	@keyframes glowPulse {
		0%, 100% { opacity: 0.2; }
		50% { opacity: 0.4; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Icon
	   ═══════════════════════════════════════════════════════════════════════════ */

	.badge-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.badge-icon.spinning {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.badge-text {
		line-height: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Pulse Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.pulse-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--badge-color);
		flex-shrink: 0;
	}

	.status-badge--xs .pulse-dot { width: 4px; height: 4px; }
	.status-badge--sm .pulse-dot { width: 5px; height: 5px; }
	.status-badge--lg .pulse-dot { width: 8px; height: 8px; }

	.status-badge.pulse .pulse-dot {
		animation: pulseDot 1.5s ease-in-out infinite;
	}

	@keyframes pulseDot {
		0%, 100% { 
			opacity: 1; 
			transform: scale(1);
			box-shadow: 0 0 0 0 var(--badge-glow);
		}
		50% { 
			opacity: 0.7; 
			transform: scale(0.85);
			box-shadow: 0 0 0 4px transparent;
		}
	}

	/* Pulse animation on entire badge (when has icon) */
	.status-badge.pulse.has-icon {
		animation: badgePulse 2s ease-in-out infinite;
	}

	@keyframes badgePulse {
		0%, 100% { 
			box-shadow: 0 0 0 0 var(--badge-glow);
		}
		50% { 
			box-shadow: 0 0 0 4px transparent;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Hover States
	   ═══════════════════════════════════════════════════════════════════════════ */

	.status-badge:hover {
		transform: translateY(-1px);
	}

	.status-badge.glow:hover {
		box-shadow: 0 0 25px var(--badge-glow);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.status-badge {
			transition: none;
		}

		.status-badge.pulse .pulse-dot,
		.status-badge.pulse.has-icon,
		.badge-icon.spinning,
		.glow-effect {
			animation: none;
		}

		.status-badge:hover {
			transform: none;
		}
	}
</style>