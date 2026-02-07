<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { FiresightAlert, FiresightAlertSeverity } from '$lib/types/firesight';
	import { Shield, AlertTriangle, AlertCircle, XCircle, Info, Clock, Search, Filter, CheckCircle, Eye, Zap } from 'lucide-svelte';

	// Props
	interface Props {
		alerts: FiresightAlert[];
		onAcknowledge?: (alertId: string) => void;
		onRefresh?: () => void;
	}

	let { alerts, onAcknowledge, onRefresh }: Props = $props();

	// State
	let searchQuery = $state('');
	let severityFilter = $state<'all' | FiresightAlertSeverity>('all');
	let showAcknowledged = $state(false);
	let selectedAlert = $state<FiresightAlert | null>(null);

	// Check if alert is acknowledged
	function isAcknowledged(alert: FiresightAlert): boolean {
		return alert.acknowledged_at !== undefined && alert.acknowledged_at !== null;
	}

	// Filtered alerts
	let filteredAlerts = $derived(() => {
		let result = [...alerts];

		if (!showAcknowledged) {
			result = result.filter(a => !isAcknowledged(a));
		}

		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			result = result.filter(a =>
				a.signal_name.toLowerCase().includes(query) ||
				a.message.toLowerCase().includes(query) ||
				a.scenario?.toLowerCase().includes(query)
			);
		}

		if (severityFilter !== 'all') {
			result = result.filter(a => a.severity === severityFilter);
		}

		// Sort by created_at, newest first
		result.sort((a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime());

		return result;
	});

	// Alert counts by severity
	let alertCounts = $derived(() => {
		const unacked = alerts.filter(a => !isAcknowledged(a));
		return {
			total: unacked.length,
			critical: unacked.filter(a => a.severity === 'critical').length,
			warning: unacked.filter(a => a.severity === 'warning').length,
			prediction: unacked.filter(a => a.severity === 'prediction').length,
			info: unacked.filter(a => a.severity === 'info').length,
		};
	});

	function getSeverityColor(severity: FiresightAlertSeverity): string {
		switch (severity) {
			case 'critical': return '#ff3366';
			case 'warning': return '#ffa502';
			case 'prediction': return '#a855f7';
			case 'info': return '#00f0ff';
			default: return 'rgba(255,255,255,0.5)';
		}
	}

	function getSeverityIcon(severity: FiresightAlertSeverity) {
		switch (severity) {
			case 'critical': return XCircle;
			case 'warning': return AlertTriangle;
			case 'prediction': return Zap;
			case 'info': return Info;
			default: return Info;
		}
	}

	function formatTimestamp(ts: string): string {
		const date = new Date(ts);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffMins = Math.floor(diffMs / 60000);
		const diffHours = Math.floor(diffMs / 3600000);
		const diffDays = Math.floor(diffMs / 86400000);

		if (diffMins < 1) return 'Just now';
		if (diffMins < 60) return `${diffMins}m ago`;
		if (diffHours < 24) return `${diffHours}h ago`;
		if (diffDays < 7) return `${diffDays}d ago`;
		return date.toLocaleDateString();
	}

	function handleAcknowledge(alertId: string) {
		if (onAcknowledge) {
			onAcknowledge(alertId);
		}
	}
</script>

<div class="threats-tab" transition:fade={{ duration: 150 }}>
	<!-- Severity Summary -->
	<div class="severity-summary">
		<button
			class="severity-pill"
			class:active={severityFilter === 'all'}
			onclick={() => severityFilter = 'all'}
		>
			<Shield size={14} />
			<span class="sev-count">{alertCounts().total}</span>
			<span class="sev-label">All</span>
		</button>
		<button
			class="severity-pill critical"
			class:active={severityFilter === 'critical'}
			onclick={() => severityFilter = 'critical'}
		>
			<XCircle size={14} />
			<span class="sev-count">{alertCounts().critical}</span>
		</button>
		<button
			class="severity-pill warning"
			class:active={severityFilter === 'warning'}
			onclick={() => severityFilter = 'warning'}
		>
			<AlertTriangle size={14} />
			<span class="sev-count">{alertCounts().warning}</span>
		</button>
		<button
			class="severity-pill prediction"
			class:active={severityFilter === 'prediction'}
			onclick={() => severityFilter = 'prediction'}
		>
			<Zap size={14} />
			<span class="sev-count">{alertCounts().prediction}</span>
		</button>
		<button
			class="severity-pill info"
			class:active={severityFilter === 'info'}
			onclick={() => severityFilter = 'info'}
		>
			<Info size={14} />
			<span class="sev-count">{alertCounts().info}</span>
		</button>
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<div class="search-box">
			<Search size={16} />
			<input
				type="text"
				placeholder="Search alerts..."
				bind:value={searchQuery}
			/>
		</div>

		<label class="toggle-acked">
			<input type="checkbox" bind:checked={showAcknowledged} />
			<span>Show acknowledged</span>
		</label>
	</div>

	<!-- Main Content -->
	<div class="content-area">
		<!-- Alert List -->
		<div class="alert-list">
			{#if filteredAlerts().length === 0}
				<div class="empty-state">
					<CheckCircle size={32} />
					<span>No alerts to display</span>
					<span class="empty-sub">
						{showAcknowledged ? 'All clear!' : 'No unacknowledged alerts'}
					</span>
				</div>
			{:else}
				{#each filteredAlerts() as alert (alert.id)}
					{@const SevIcon = getSeverityIcon(alert.severity)}
					<button
						class="alert-card"
						class:selected={selectedAlert?.id === alert.id}
						class:acknowledged={isAcknowledged(alert)}
						style="--severity-color: {getSeverityColor(alert.severity)}"
						onclick={() => selectedAlert = alert}
						transition:fade={{ duration: 100 }}
					>
						<div class="alert-severity">
							<SevIcon size={16} />
						</div>
						<div class="alert-content">
							<div class="alert-title">{alert.signal_name}</div>
							<div class="alert-meta">
								<span class="alert-source">{alert.scenario || 'System'}</span>
								<span class="alert-time">
									<Clock size={10} />
									{formatTimestamp(alert.created_at)}
								</span>
							</div>
						</div>
						{#if isAcknowledged(alert)}
							<div class="acked-badge">
								<CheckCircle size={12} />
							</div>
						{/if}
					</button>
				{/each}
			{/if}
		</div>

		<!-- Alert Detail -->
		{#if selectedAlert}
			{@const SevIcon = getSeverityIcon(selectedAlert.severity)}
			<div class="alert-detail" transition:fade={{ duration: 150 }}>
				<div class="detail-header" style="--severity-color: {getSeverityColor(selectedAlert.severity)}">
					<div class="detail-severity">
						<SevIcon size={20} />
						<span>{selectedAlert.severity.toUpperCase()}</span>
					</div>
					<button class="close-btn" onclick={() => selectedAlert = null}>
						<XCircle size={18} />
					</button>
				</div>

				<h2 class="detail-title">{selectedAlert.signal_name}</h2>

				<div class="detail-meta">
					<div class="meta-item">
						<span class="meta-label">Scenario</span>
						<span class="meta-value">{selectedAlert.scenario || 'System'}</span>
					</div>
					<div class="meta-item">
						<span class="meta-label">Time</span>
						<span class="meta-value">{new Date(selectedAlert.created_at).toLocaleString()}</span>
					</div>
					<div class="meta-item">
						<span class="meta-label">Alert ID</span>
						<span class="meta-value code">{selectedAlert.id}</span>
					</div>
				</div>

				<div class="detail-description">
					<h3>Message</h3>
					<p>{selectedAlert.message}</p>
				</div>

				{#if selectedAlert.metric_name}
					<div class="detail-metrics">
						<h3>Trigger Metrics</h3>
						<div class="metric-row">
							<span class="metric-name">{selectedAlert.metric_name}</span>
							<span class="metric-value">Current: {selectedAlert.metric_value.toFixed(2)}</span>
							<span class="metric-threshold">Threshold: {selectedAlert.threshold}</span>
						</div>
					</div>
				{/if}

				{#if selectedAlert.prediction_eta_secs}
					<div class="detail-prediction">
						<h3>Prediction</h3>
						<p>Threshold breach estimated in ~{Math.round(selectedAlert.prediction_eta_secs / 60)} minutes</p>
					</div>
				{/if}

				{#if selectedAlert.recommended_action}
					<div class="detail-recommendation">
						<h3>Recommended Action</h3>
						<p>{selectedAlert.recommended_action}</p>
					</div>
				{/if}

				<div class="detail-actions">
					{#if !isAcknowledged(selectedAlert) && onAcknowledge}
						<button class="action-btn primary" onclick={() => handleAcknowledge(selectedAlert!.id)}>
							<CheckCircle size={16} />
							Acknowledge
						</button>
					{:else if isAcknowledged(selectedAlert)}
						<div class="acked-info">
							<CheckCircle size={16} />
							<span>Acknowledged</span>
							{#if selectedAlert.acknowledged_at}
								<span class="acked-time">at {new Date(selectedAlert.acknowledged_at).toLocaleString()}</span>
							{/if}
						</div>
					{/if}
				</div>
			</div>
		{:else}
			<div class="no-selection">
				<Eye size={32} />
				<span>Select an alert to view details</span>
			</div>
		{/if}
	</div>

	<!-- Footer -->
	<div class="footer">
		{filteredAlerts().length} alerts • {alertCounts().total} unacknowledged
	</div>
</div>

<style>
	.threats-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 1rem;
	}

	/* Severity Summary */
	.severity-summary {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.severity-pill {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 100px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.severity-pill:hover {
		background: rgba(255, 255, 255, 0.08);
	}

	.severity-pill.active {
		background: rgba(255, 255, 255, 0.1);
		border-color: rgba(255, 255, 255, 0.2);
		color: #fff;
	}

	.severity-pill.critical { color: #ff3366; }
	.severity-pill.critical.active { background: rgba(255, 51, 102, 0.1); border-color: rgba(255, 51, 102, 0.3); }

	.severity-pill.warning { color: #ffa502; }
	.severity-pill.warning.active { background: rgba(255, 165, 2, 0.1); border-color: rgba(255, 165, 2, 0.3); }

	.severity-pill.prediction { color: #a855f7; }
	.severity-pill.prediction.active { background: rgba(168, 85, 247, 0.1); border-color: rgba(168, 85, 247, 0.3); }

	.severity-pill.info { color: #00f0ff; }
	.severity-pill.info.active { background: rgba(0, 240, 255, 0.1); border-color: rgba(0, 240, 255, 0.3); }

	.sev-count {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
	}

	.sev-label {
		color: inherit;
		opacity: 0.7;
	}

	/* Toolbar */
	.toolbar {
		display: flex;
		gap: 1rem;
		align-items: center;
	}

	.search-box {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		flex: 1;
		max-width: 280px;
		color: rgba(255, 255, 255, 0.5);
	}

	.search-box input {
		background: none;
		border: none;
		color: #fff;
		font-size: 0.8125rem;
		outline: none;
		width: 100%;
	}

	.toggle-acked {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
	}

	.toggle-acked input {
		accent-color: #00f0ff;
	}

	/* Content Area */
	.content-area {
		flex: 1;
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem;
		overflow: hidden;
	}

	/* Alert List */
	.alert-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		overflow-y: auto;
		padding-right: 0.5rem;
	}

	.empty-state,
	.no-selection {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		height: 100%;
		color: rgba(255, 255, 255, 0.3);
		text-align: center;
	}

	.empty-sub {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.2);
	}

	.alert-card {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		padding: 0.75rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-left: 3px solid var(--severity-color);
		border-radius: 8px;
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
		width: 100%;
	}

	.alert-card:hover {
		background: rgba(15, 23, 42, 0.6);
	}

	.alert-card.selected {
		background: rgba(0, 240, 255, 0.05);
		border-color: rgba(0, 240, 255, 0.3);
		border-left-color: var(--severity-color);
	}

	.alert-card.acknowledged {
		opacity: 0.5;
	}

	.alert-severity {
		color: var(--severity-color);
		flex-shrink: 0;
	}

	.alert-content {
		flex: 1;
		min-width: 0;
	}

	.alert-title {
		font-size: 0.8125rem;
		font-weight: 500;
		color: #fff;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.alert-meta {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-top: 0.25rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.alert-source {
		padding: 0.125rem 0.375rem;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 4px;
	}

	.alert-time {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}

	.acked-badge {
		color: #00ff88;
	}

	/* Alert Detail */
	.alert-detail {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		overflow-y: auto;
	}

	.detail-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}

	.detail-severity {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 8px;
		color: var(--severity-color);
		font-size: 0.75rem;
		font-weight: 700;
		letter-spacing: 0.05em;
	}

	.close-btn {
		background: none;
		border: none;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		padding: 0.25rem;
	}

	.close-btn:hover {
		color: #fff;
	}

	.detail-title {
		margin: 0;
		font-size: 1.125rem;
		font-weight: 600;
		color: #fff;
	}

	.detail-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
	}

	.meta-item {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.meta-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.meta-value {
		font-size: 0.8125rem;
		color: #fff;
	}

	.meta-value.code {
		font-family: 'JetBrains Mono', monospace;
		color: #00f0ff;
	}

	.detail-description,
	.detail-metrics,
	.detail-prediction,
	.detail-recommendation {
		padding-top: 1rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.detail-description h3,
	.detail-metrics h3,
	.detail-prediction h3,
	.detail-recommendation h3 {
		margin: 0 0 0.5rem 0;
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.detail-description p,
	.detail-prediction p,
	.detail-recommendation p {
		margin: 0;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.8);
		line-height: 1.5;
	}

	.metric-row {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		font-size: 0.8125rem;
	}

	.metric-name {
		font-family: 'JetBrains Mono', monospace;
		color: #00f0ff;
	}

	.metric-value {
		color: #fff;
	}

	.metric-threshold {
		color: rgba(255, 255, 255, 0.5);
	}

	.detail-actions {
		margin-top: auto;
		padding-top: 1rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.action-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 1rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn.primary {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.action-btn.primary:hover {
		background: rgba(0, 255, 136, 0.2);
	}

	.acked-info {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		color: #00ff88;
	}

	.acked-time {
		color: rgba(255, 255, 255, 0.4);
	}

	/* Footer */
	.footer {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		text-align: center;
	}

	@media (max-width: 900px) {
		.content-area {
			grid-template-columns: 1fr;
		}

		.alert-detail {
			position: fixed;
			inset: 0;
			z-index: 100;
			border-radius: 0;
		}
	}
</style>
