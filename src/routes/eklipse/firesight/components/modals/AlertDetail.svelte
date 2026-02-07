<script lang="ts">
	import { fade, scale } from 'svelte/transition';
	import type { FiresightAlert } from '$lib/types/firesight';
	import { ALERT_COLORS } from '$lib/types/firesight';
	import { X, AlertTriangle, CheckCircle, Clock, Activity, Lightbulb } from 'lucide-svelte';

	interface Props {
		alert: FiresightAlert;
		onClose: () => void;
		onAcknowledge?: (alertId: string) => void;
	}

	let { alert, onClose, onAcknowledge }: Props = $props();

	function formatTimestamp(ts: string): string {
		return new Date(ts).toLocaleString();
	}

	function getSeverityIcon(severity: string) {
		switch (severity) {
			case 'critical': return AlertTriangle;
			case 'warning': return AlertTriangle;
			case 'prediction': return Activity;
			default: return CheckCircle;
		}
	}

	function handleAcknowledge() {
		if (onAcknowledge) {
			onAcknowledge(alert.id);
		}
	}

	function handleBackdropClick(e: MouseEvent) {
		if (e.target === e.currentTarget) {
			onClose();
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			onClose();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div
	class="modal-backdrop"
	onclick={handleBackdropClick}
	transition:fade={{ duration: 150 }}
	role="dialog"
	aria-modal="true"
>
	<div class="modal-content" transition:scale={{ duration: 200, start: 0.95 }}>
		<!-- Header -->
		<div class="modal-header" style="--severity-color: {ALERT_COLORS[alert.severity]}">
			<div class="header-icon">
				<svelte:component this={getSeverityIcon(alert.severity)} size={24} />
			</div>
			<div class="header-content">
				<h2>{alert.signal_name}</h2>
				<span class="severity-badge">{alert.severity.toUpperCase()}</span>
			</div>
			<button class="close-btn" onclick={onClose}>
				<X size={20} />
			</button>
		</div>

		<!-- Body -->
		<div class="modal-body">
			<!-- Message -->
			<div class="alert-message">
				{alert.message}
			</div>

			<!-- Metrics -->
			<div class="metrics-section">
				<h3>Metric Details</h3>
				<div class="metrics-grid">
					<div class="metric-item">
						<span class="metric-label">Metric</span>
						<span class="metric-value">{alert.metric_name}</span>
					</div>
					<div class="metric-item">
						<span class="metric-label">Current Value</span>
						<span class="metric-value current">{alert.metric_value.toFixed(2)}</span>
					</div>
					<div class="metric-item">
						<span class="metric-label">Threshold</span>
						<span class="metric-value threshold">{alert.threshold.toFixed(2)}</span>
					</div>
					{#if alert.prediction_eta_secs}
						<div class="metric-item">
							<span class="metric-label">ETA to Threshold</span>
							<span class="metric-value eta">
								{Math.floor(alert.prediction_eta_secs / 60)}m {alert.prediction_eta_secs % 60}s
							</span>
						</div>
					{/if}
				</div>
			</div>

			<!-- Timeline -->
			<div class="timeline-section">
				<h3>Timeline</h3>
				<div class="timeline">
					<div class="timeline-item">
						<Clock size={14} />
						<span class="timeline-label">Created</span>
						<span class="timeline-value">{formatTimestamp(alert.created_at)}</span>
					</div>
					{#if alert.acknowledged_at}
						<div class="timeline-item acknowledged">
							<CheckCircle size={14} />
							<span class="timeline-label">Acknowledged</span>
							<span class="timeline-value">{formatTimestamp(alert.acknowledged_at)}</span>
						</div>
					{/if}
					{#if alert.resolved_at}
						<div class="timeline-item resolved">
							<CheckCircle size={14} />
							<span class="timeline-label">Resolved</span>
							<span class="timeline-value">{formatTimestamp(alert.resolved_at)}</span>
						</div>
					{/if}
				</div>
			</div>

			<!-- Recommended Action -->
			{#if alert.recommended_action}
				<div class="action-section">
					<h3>
						<Lightbulb size={16} />
						Recommended Action
					</h3>
					<div class="action-content">
						{alert.recommended_action}
					</div>
				</div>
			{/if}

			<!-- Notes -->
			{#if alert.notes}
				<div class="notes-section">
					<h3>Notes</h3>
					<div class="notes-content">
						{alert.notes}
					</div>
				</div>
			{/if}

			<!-- Context -->
			<div class="context-section">
				<div class="context-item">
					<span class="context-label">Alert ID</span>
					<span class="context-value mono">{alert.id}</span>
				</div>
				<div class="context-item">
					<span class="context-label">Firewall</span>
					<span class="context-value mono">{alert.firewall_id}</span>
				</div>
				<div class="context-item">
					<span class="context-label">Scenario</span>
					<span class="context-value">{alert.scenario}</span>
				</div>
			</div>
		</div>

		<!-- Footer -->
		<div class="modal-footer">
			{#if !alert.acknowledged_at && onAcknowledge}
				<button class="btn btn-primary" onclick={handleAcknowledge}>
					<CheckCircle size={16} />
					Acknowledge Alert
				</button>
			{/if}
			<button class="btn btn-secondary" onclick={onClose}>
				Close
			</button>
		</div>
	</div>
</div>

<style>
	.modal-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
		padding: 2rem;
	}

	.modal-content {
		background: #0f172a;
		border: 1px solid rgba(100, 116, 139, 0.3);
		border-radius: 16px;
		width: 100%;
		max-width: 560px;
		max-height: 90vh;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.modal-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem 1.5rem;
		border-bottom: 1px solid rgba(100, 116, 139, 0.2);
		background: rgba(var(--severity-color), 0.05);
	}

	.header-icon {
		width: 48px;
		height: 48px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 12px;
		color: var(--severity-color);
	}

	.header-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.header-content h2 {
		margin: 0;
		font-size: 1.125rem;
		font-weight: 600;
		color: #fff;
	}

	.severity-badge {
		display: inline-flex;
		width: fit-content;
		padding: 0.125rem 0.5rem;
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 700;
		letter-spacing: 0.05em;
		color: var(--severity-color);
		background: rgba(255, 255, 255, 0.05);
	}

	.close-btn {
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 255, 255, 0.05);
		border: none;
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.modal-body {
		flex: 1;
		overflow-y: auto;
		padding: 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
	}

	.alert-message {
		font-size: 0.9375rem;
		line-height: 1.6;
		color: rgba(255, 255, 255, 0.8);
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
		border-left: 3px solid var(--severity-color, #00f0ff);
	}

	.metrics-section h3,
	.timeline-section h3,
	.action-section h3,
	.notes-section h3 {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin: 0 0 0.75rem;
		font-size: 0.8125rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.6);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.metrics-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 0.75rem;
	}

	.metric-item {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
	}

	.metric-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.metric-value.current { color: #00f0ff; }
	.metric-value.threshold { color: #ffa502; }
	.metric-value.eta { color: #ff3366; }

	.timeline {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.timeline-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.timeline-item.acknowledged { color: #00f0ff; }
	.timeline-item.resolved { color: #00ff88; }

	.timeline-label {
		width: 100px;
	}

	.timeline-value {
		font-family: 'JetBrains Mono', monospace;
		color: #fff;
	}

	.action-content,
	.notes-content {
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
		font-size: 0.875rem;
		line-height: 1.5;
		color: rgba(255, 255, 255, 0.7);
	}

	.action-content {
		border-left: 3px solid #00ff88;
	}

	.context-section {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding-top: 1rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.context-item {
		display: flex;
		justify-content: space-between;
		font-size: 0.75rem;
	}

	.context-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.context-value {
		color: rgba(255, 255, 255, 0.7);
	}

	.context-value.mono {
		font-family: 'JetBrains Mono', monospace;
	}

	.modal-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.75rem;
		padding: 1rem 1.5rem;
		border-top: 1px solid rgba(100, 116, 139, 0.2);
	}

	.btn {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 1rem;
		border: none;
		border-radius: 8px;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-primary {
		background: rgba(0, 240, 255, 0.1);
		color: #00f0ff;
		border: 1px solid rgba(0, 240, 255, 0.3);
	}

	.btn-primary:hover {
		background: rgba(0, 240, 255, 0.2);
	}

	.btn-secondary {
		background: rgba(255, 255, 255, 0.05);
		color: rgba(255, 255, 255, 0.7);
	}

	.btn-secondary:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}
</style>
