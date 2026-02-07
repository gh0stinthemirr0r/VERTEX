<script lang="ts">
	import type { FiresightAlert } from '$lib/types/firesight';
	import { AlertTriangle, AlertCircle, XCircle, Info, Clock, CheckCircle } from 'lucide-svelte';

	// Props
	interface Props {
		alert: FiresightAlert;
		compact?: boolean;
		onAcknowledge?: (id: string) => void;
		onClick?: () => void;
	}

	let { alert, compact = false, onAcknowledge, onClick }: Props = $props();

	// Severity info
	let severityInfo = $derived(() => {
		switch (alert.severity) {
			case 'critical': return { color: '#ff0000', icon: XCircle };
			case 'high': return { color: '#ff3366', icon: AlertCircle };
			case 'medium': return { color: '#ffa502', icon: AlertTriangle };
			case 'low': return { color: '#00f0ff', icon: Info };
			default: return { color: 'rgba(255,255,255,0.5)', icon: Info };
		}
	});

	// Format timestamp
	function formatTime(ts: string): string {
		const date = new Date(ts);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffMins = Math.floor(diffMs / 60000);

		if (diffMins < 1) return 'Just now';
		if (diffMins < 60) return `${diffMins}m ago`;
		if (diffMins < 1440) return `${Math.floor(diffMins / 60)}h ago`;
		return `${Math.floor(diffMins / 1440)}d ago`;
	}

	function handleAcknowledge(e: Event) {
		e.stopPropagation();
		if (onAcknowledge) {
			onAcknowledge(alert.id);
		}
	}
</script>

{#if compact}
	<button
		class="alert-compact"
		style="--severity-color: {severityInfo().color}"
		class:acknowledged={alert.acknowledged}
		onclick={onClick}
	>
		<svelte:component this={severityInfo().icon} size={14} />
		<span class="alert-title">{alert.title}</span>
		<span class="alert-time">{formatTime(alert.timestamp)}</span>
	</button>
{:else}
	<div
		class="alert-card"
		style="--severity-color: {severityInfo().color}"
		class:acknowledged={alert.acknowledged}
		class:clickable={!!onClick}
		onclick={onClick}
		role={onClick ? 'button' : undefined}
		tabindex={onClick ? 0 : undefined}
	>
		<div class="alert-header">
			<div class="alert-severity">
				<svelte:component this={severityInfo().icon} size={18} />
			</div>
			<div class="alert-meta">
				<span class="severity-badge">{alert.severity.toUpperCase()}</span>
				<span class="alert-time">
					<Clock size={10} />
					{formatTime(alert.timestamp)}
				</span>
			</div>
		</div>

		<h4 class="alert-title">{alert.title}</h4>

		{#if !compact}
			<p class="alert-description">{alert.description}</p>
		{/if}

		{#if alert.source}
			<div class="alert-source">
				Source: <span>{alert.source}</span>
			</div>
		{/if}

		<div class="alert-footer">
			{#if alert.acknowledged}
				<span class="acked-badge">
					<CheckCircle size={12} />
					Acknowledged
				</span>
			{:else if onAcknowledge}
				<button class="ack-btn" onclick={handleAcknowledge}>
					<CheckCircle size={14} />
					Acknowledge
				</button>
			{/if}
		</div>
	</div>
{/if}

<style>
	/* Compact variant */
	.alert-compact {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: rgba(15, 23, 42, 0.4);
		border: none;
		border-left: 3px solid var(--severity-color);
		border-radius: 6px;
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
	}

	.alert-compact:hover {
		background: rgba(15, 23, 42, 0.6);
	}

	.alert-compact.acknowledged {
		opacity: 0.5;
	}

	.alert-compact .alert-title {
		flex: 1;
		font-size: 0.75rem;
		color: #fff;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.alert-compact .alert-time {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.alert-compact :global(svg) {
		color: var(--severity-color);
		flex-shrink: 0;
	}

	/* Full card variant */
	.alert-card {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-left: 3px solid var(--severity-color);
		border-radius: 10px;
		transition: all 0.2s ease;
	}

	.alert-card.clickable {
		cursor: pointer;
	}

	.alert-card.clickable:hover {
		background: rgba(15, 23, 42, 0.5);
		border-color: rgba(100, 116, 139, 0.3);
	}

	.alert-card.acknowledged {
		opacity: 0.6;
	}

	.alert-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
	}

	.alert-severity {
		color: var(--severity-color);
	}

	.alert-meta {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.severity-badge {
		padding: 0.125rem 0.375rem;
		background: color-mix(in srgb, var(--severity-color) 15%, transparent);
		border-radius: 4px;
		font-size: 0.5625rem;
		font-weight: 700;
		color: var(--severity-color);
		letter-spacing: 0.05em;
	}

	.alert-time {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.alert-card .alert-title {
		margin: 0;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
		line-height: 1.3;
	}

	.alert-description {
		margin: 0;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		line-height: 1.4;
	}

	.alert-source {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.alert-source span {
		color: #8a2be2;
	}

	.alert-footer {
		display: flex;
		justify-content: flex-end;
		padding-top: 0.5rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.acked-badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.6875rem;
		color: #00ff88;
	}

	.ack-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.625rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		font-size: 0.6875rem;
		color: #00ff88;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.ack-btn:hover {
		background: rgba(0, 255, 136, 0.2);
	}
</style>
