<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { CheckCircle, AlertCircle, XCircle, Loader, WifiOff, HelpCircle } from 'lucide-svelte';

	// Props
	export type Status = 'connected' | 'connecting' | 'disconnected' | 'error' | 'warning' | 'unknown';

	interface Props {
		status: Status;
		label?: string;
		showLabel?: boolean;
		size?: 'sm' | 'md' | 'lg';
		animated?: boolean;
		tooltip?: string;
	}

	let {
		status,
		label,
		showLabel = true,
		size = 'md',
		animated = true,
		tooltip
	}: Props = $props();

	// Size configuration
	const sizeConfig = {
		sm: { icon: 12, dot: 6, font: '0.6875rem' },
		md: { icon: 16, dot: 8, font: '0.8125rem' },
		lg: { icon: 20, dot: 10, font: '0.9375rem' }
	};

	// Status configuration
	const statusConfig = {
		connected: {
			icon: CheckCircle,
			label: 'Connected',
			color: 'var(--color-success, #00ff88)',
			bgColor: 'rgba(0, 255, 136, 0.15)',
			pulse: false
		},
		connecting: {
			icon: Loader,
			label: 'Connecting',
			color: 'var(--color-info, #00d4ff)',
			bgColor: 'rgba(0, 212, 255, 0.15)',
			pulse: true
		},
		disconnected: {
			icon: WifiOff,
			label: 'Disconnected',
			color: 'var(--color-muted, rgba(255,255,255,0.4))',
			bgColor: 'rgba(255, 255, 255, 0.05)',
			pulse: false
		},
		error: {
			icon: XCircle,
			label: 'Error',
			color: 'var(--color-critical, #ff4757)',
			bgColor: 'rgba(255, 71, 87, 0.15)',
			pulse: true
		},
		warning: {
			icon: AlertCircle,
			label: 'Warning',
			color: 'var(--color-warning, #ffa502)',
			bgColor: 'rgba(255, 165, 2, 0.15)',
			pulse: false
		},
		unknown: {
			icon: HelpCircle,
			label: 'Unknown',
			color: 'var(--color-muted, rgba(255,255,255,0.4))',
			bgColor: 'rgba(255, 255, 255, 0.05)',
			pulse: false
		}
	};

	let config = $derived(sizeConfig[size]);
	let statusCfg = $derived(statusConfig[status]);
	let displayLabel = $derived(label || statusCfg.label);
</script>

<span
	class="status-indicator {size}"
	class:animated={animated && statusCfg.pulse}
	style="--status-color: {statusCfg.color}; --status-bg: {statusCfg.bgColor}"
	title={tooltip || displayLabel}
>
	<!-- Dot indicator -->
	<span class="status-dot" style="width: {config.dot}px; height: {config.dot}px;">
		{#if status === 'connecting'}
			<span class="spinner"></span>
		{/if}
	</span>

	<!-- Label -->
	{#if showLabel}
		<span class="status-label" style="font-size: {config.font}">
			{displayLabel}
		</span>
	{/if}
</span>

<style>
	.status-indicator {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		background: var(--status-bg);
		border-radius: 100px;
		color: var(--status-color);
		transition: all 0.2s ease;
	}

	.status-indicator.sm {
		gap: 0.25rem;
		padding: 0.125rem 0.375rem;
	}

	.status-indicator.lg {
		gap: 0.5rem;
		padding: 0.375rem 0.75rem;
	}

	.status-dot {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--status-color);
		border-radius: 50%;
		flex-shrink: 0;
	}

	.status-indicator.animated .status-dot {
		animation: pulse-dot 1.5s ease-in-out infinite;
	}

	@keyframes pulse-dot {
		0%, 100% {
			box-shadow: 0 0 0 0 var(--status-color);
			opacity: 1;
		}
		50% {
			box-shadow: 0 0 4px 2px color-mix(in srgb, var(--status-color) 50%, transparent);
			opacity: 0.8;
		}
	}

	.spinner {
		position: absolute;
		width: 100%;
		height: 100%;
		border: 1.5px solid transparent;
		border-top-color: var(--status-color);
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	.status-label {
		font-weight: 500;
		white-space: nowrap;
	}
</style>
