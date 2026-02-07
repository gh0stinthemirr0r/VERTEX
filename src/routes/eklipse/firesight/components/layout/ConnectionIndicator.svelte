<script lang="ts">
	import type { FiresightConnectionStatus } from '$lib/types/firesight';
	import { Wifi, WifiOff, RefreshCw, Clock } from 'lucide-svelte';

	// Props
	interface Props {
		status: FiresightConnectionStatus | null;
		compact?: boolean;
	}

	let { status, compact = false }: Props = $props();

	// Connection health status
	let healthStatus = $derived(() => {
		if (!status) return { label: 'Unknown', color: 'rgba(255,255,255,0.4)', icon: WifiOff };
		if (!status.api_connected && !status.ssh_connected) {
			return { label: 'Disconnected', color: '#ff3366', icon: WifiOff };
		}
		if (status.api_connected && status.ssh_connected) {
			return { label: 'Connected', color: '#00ff88', icon: Wifi };
		}
		return { label: 'Partial', color: '#ffa502', icon: Wifi };
	});

	// Format timestamp
	function formatTime(ts?: string): string {
		if (!ts) return '--';
		const date = new Date(ts);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffSecs = Math.floor(diffMs / 1000);

		if (diffSecs < 60) return `${diffSecs}s ago`;
		if (diffSecs < 3600) return `${Math.floor(diffSecs / 60)}m ago`;
		return date.toLocaleTimeString();
	}
</script>

{#if compact}
	<div
		class="connection-compact"
		style="--status-color: {healthStatus().color}"
		title="{healthStatus().label} - API: {status?.api_connected ? 'Yes' : 'No'}, SSH: {status?.ssh_connected ? 'Yes' : 'No'}"
	>
		<svelte:component this={healthStatus().icon} size={14} />
		<span class="status-dot" class:pulse={status?.api_connected}></span>
	</div>
{:else}
	<div class="connection-indicator" style="--status-color: {healthStatus().color}">
		<div class="indicator-header">
			<svelte:component this={healthStatus().icon} size={16} />
			<span class="status-label">{healthStatus().label}</span>
		</div>

		<div class="channels">
			<div class="channel" class:connected={status?.api_connected}>
				<span class="channel-dot"></span>
				<span class="channel-label">API</span>
			</div>
			<div class="channel" class:connected={status?.ssh_connected}>
				<span class="channel-dot"></span>
				<span class="channel-label">SSH</span>
			</div>
		</div>

		{#if status?.last_poll_time || status?.last_error}
			<div class="indicator-footer">
				{#if status?.last_poll_time}
					<span class="last-poll">
						<RefreshCw size={10} />
						{formatTime(status.last_poll_time)}
					</span>
				{/if}
				{#if status?.last_error}
					<span class="last-error" title={status.last_error}>Error</span>
				{/if}
			</div>
		{/if}
	</div>
{/if}

<style>
	/* Compact variant */
	.connection-compact {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.625rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 100px;
		color: var(--status-color);
	}

	.connection-compact .status-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--status-color);
	}

	.connection-compact .status-dot.pulse {
		animation: pulse 2s ease-in-out infinite;
	}

	/* Full variant */
	.connection-indicator {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding: 0.75rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 10px;
		min-width: 140px;
	}

	.indicator-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: var(--status-color);
	}

	.status-label {
		font-size: 0.75rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.03em;
	}

	.channels {
		display: flex;
		gap: 0.75rem;
	}

	.channel {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.channel.connected {
		color: #00ff88;
	}

	.channel-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: currentColor;
	}

	.channel.connected .channel-dot {
		animation: pulse 2s ease-in-out infinite;
	}

	.channel-label {
		font-weight: 500;
	}

	.indicator-footer {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding-top: 0.5rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.last-poll {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}

	.last-error {
		color: #ff3366;
		font-weight: 500;
	}

	@keyframes pulse {
		0%, 100% {
			opacity: 1;
		}
		50% {
			opacity: 0.5;
		}
	}
</style>
