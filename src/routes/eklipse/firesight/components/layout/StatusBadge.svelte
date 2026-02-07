<script lang="ts">
	import type { Component } from 'svelte';

	// Props
	interface Props {
		status: 'online' | 'offline' | 'warning' | 'error' | 'pending' | 'unknown';
		label?: string;
		icon?: Component;
		size?: 'xs' | 'sm' | 'md';
		showPulse?: boolean;
		variant?: 'badge' | 'dot' | 'pill';
	}

	let {
		status,
		label,
		icon,
		size = 'sm',
		showPulse = true,
		variant = 'badge'
	}: Props = $props();

	// Status colors
	let statusColor = $derived(() => {
		switch (status) {
			case 'online': return '#00ff88';
			case 'offline': return '#ff3366';
			case 'warning': return '#ffa502';
			case 'error': return '#ff0000';
			case 'pending': return '#00f0ff';
			default: return 'rgba(255,255,255,0.4)';
		}
	});

	// Default labels
	let statusLabel = $derived(() => {
		if (label) return label;
		switch (status) {
			case 'online': return 'Online';
			case 'offline': return 'Offline';
			case 'warning': return 'Warning';
			case 'error': return 'Error';
			case 'pending': return 'Pending';
			default: return 'Unknown';
		}
	});
</script>

{#if variant === 'dot'}
	<span
		class="status-dot {size}"
		style="--status-color: {statusColor()}"
		class:pulse={showPulse && (status === 'online' || status === 'pending')}
		title={statusLabel()}
	></span>
{:else if variant === 'pill'}
	<span
		class="status-pill {size}"
		style="--status-color: {statusColor()}"
	>
		<span class="pill-dot" class:pulse={showPulse && (status === 'online' || status === 'pending')}></span>
		{#if icon}
			<svelte:component this={icon} size={size === 'xs' ? 10 : size === 'sm' ? 12 : 14} />
		{/if}
		<span class="pill-label">{statusLabel()}</span>
	</span>
{:else}
	<span
		class="status-badge {size}"
		style="--status-color: {statusColor()}"
	>
		{#if icon}
			<svelte:component this={icon} size={size === 'xs' ? 10 : size === 'sm' ? 12 : 14} />
		{:else}
			<span class="badge-dot" class:pulse={showPulse && (status === 'online' || status === 'pending')}></span>
		{/if}
		<span class="badge-label">{statusLabel()}</span>
	</span>
{/if}

<style>
	/* Dot variant */
	.status-dot {
		display: inline-block;
		border-radius: 50%;
		background: var(--status-color);
	}

	.status-dot.xs {
		width: 6px;
		height: 6px;
	}

	.status-dot.sm {
		width: 8px;
		height: 8px;
	}

	.status-dot.md {
		width: 10px;
		height: 10px;
	}

	.status-dot.pulse {
		animation: pulse 2s ease-in-out infinite;
	}

	/* Badge variant */
	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		background: color-mix(in srgb, var(--status-color) 10%, transparent);
		border: 1px solid color-mix(in srgb, var(--status-color) 30%, transparent);
		border-radius: 6px;
		color: var(--status-color);
	}

	.status-badge.xs {
		padding: 0.125rem 0.375rem;
		font-size: 0.625rem;
		border-radius: 4px;
	}

	.status-badge.sm {
		font-size: 0.6875rem;
	}

	.status-badge.md {
		padding: 0.375rem 0.625rem;
		font-size: 0.75rem;
	}

	.badge-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--status-color);
	}

	.badge-dot.pulse {
		animation: pulse 2s ease-in-out infinite;
	}

	.badge-label {
		font-weight: 500;
		text-transform: uppercase;
		letter-spacing: 0.03em;
	}

	/* Pill variant */
	.status-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.625rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 100px;
		color: var(--status-color);
	}

	.status-pill.xs {
		padding: 0.125rem 0.5rem;
		font-size: 0.625rem;
	}

	.status-pill.sm {
		font-size: 0.6875rem;
	}

	.status-pill.md {
		padding: 0.375rem 0.75rem;
		font-size: 0.75rem;
	}

	.pill-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--status-color);
	}

	.pill-dot.pulse {
		animation: pulse 2s ease-in-out infinite;
	}

	.pill-label {
		font-weight: 500;
	}

	@keyframes pulse {
		0%, 100% {
			opacity: 1;
			box-shadow: 0 0 0 0 var(--status-color);
		}
		50% {
			opacity: 0.7;
			box-shadow: 0 0 0 4px transparent;
		}
	}
</style>
