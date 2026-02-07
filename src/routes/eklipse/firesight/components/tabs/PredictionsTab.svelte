<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { FiresightPrediction, TrendDirection, PredictionMethod } from '$lib/types/firesight';
	import { TrendingUp, TrendingDown, Minus, AlertTriangle, Clock, Activity, Target, BarChart3 } from 'lucide-svelte';

	// Props
	interface Props {
		predictions: FiresightPrediction[];
		onRefresh?: () => void;
	}

	let { predictions, onRefresh }: Props = $props();

	// State
	let sortBy = $state<'time' | 'confidence' | 'severity'>('severity');
	let filterMethod = $state<'all' | PredictionMethod>('all');

	// Filtered and sorted predictions
	let filteredPredictions = $derived(() => {
		let result = [...predictions];

		if (filterMethod !== 'all') {
			result = result.filter(p => p.method === filterMethod);
		}

		result.sort((a, b) => {
			switch (sortBy) {
				case 'time':
					return (a.eta_seconds || Infinity) - (b.eta_seconds || Infinity);
				case 'confidence':
					return b.confidence - a.confidence;
				case 'severity':
					const severityOrder = { critical: 4, high: 3, medium: 2, low: 1 };
					return (severityOrder[getSeverity(b)] || 0) - (severityOrder[getSeverity(a)] || 0);
				default:
					return 0;
			}
		});

		return result;
	});

	// Get unique methods
	let methods = $derived(() => {
		const m = new Set(predictions.map(p => p.method));
		return Array.from(m);
	});

	function getTrendIcon(trend: TrendDirection) {
		switch (trend) {
			case 'rising': return TrendingUp;
			case 'falling': return TrendingDown;
			case 'volatile': return Activity;
			default: return Minus;
		}
	}

	function getTrendColor(trend: TrendDirection): string {
		switch (trend) {
			case 'rising': return '#ff3366';
			case 'falling': return '#00ff88';
			case 'volatile': return '#ffa502';
			default: return 'rgba(255,255,255,0.5)';
		}
	}

	function getSeverity(p: FiresightPrediction): 'critical' | 'high' | 'medium' | 'low' {
		if (!p.eta_seconds) return 'low';
		if (p.eta_seconds < 300) return 'critical'; // < 5 min
		if (p.eta_seconds < 900) return 'high'; // < 15 min
		if (p.eta_seconds < 3600) return 'medium'; // < 1 hour
		return 'low';
	}

	function getSeverityColor(severity: string): string {
		switch (severity) {
			case 'critical': return '#ff0000';
			case 'high': return '#ff3366';
			case 'medium': return '#ffa502';
			default: return '#00f0ff';
		}
	}

	function formatTimeToThreshold(seconds?: number): string {
		if (!seconds) return '--';
		if (seconds < 60) return `${seconds}s`;
		if (seconds < 3600) return `${Math.floor(seconds / 60)}m`;
		if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m`;
		return `${Math.floor(seconds / 86400)}d`;
	}

	function formatMethod(method: PredictionMethod): string {
		switch (method) {
			case 'linear_regression': return 'Linear Regression';
			case 'exponential_moving_average': return 'Exp Moving Avg';
			case 'rate_of_change': return 'Rate of Change';
			case 'standard_deviation_band': return 'Std Dev Band';
			case 'seasonal_decomposition': return 'Seasonal';
			default: return method;
		}
	}
</script>

<div class="predictions-tab" transition:fade={{ duration: 150 }}>
	<!-- Summary -->
	<div class="summary-bar">
		<div class="summary-item critical">
			<AlertTriangle size={16} />
			<span class="summary-value">{predictions.filter(p => getSeverity(p) === 'critical').length}</span>
			<span class="summary-label">Critical</span>
		</div>
		<div class="summary-item high">
			<Clock size={16} />
			<span class="summary-value">{predictions.filter(p => getSeverity(p) === 'high').length}</span>
			<span class="summary-label">High</span>
		</div>
		<div class="summary-item medium">
			<Activity size={16} />
			<span class="summary-value">{predictions.filter(p => getSeverity(p) === 'medium').length}</span>
			<span class="summary-label">Medium</span>
		</div>
		<div class="summary-item total">
			<Target size={16} />
			<span class="summary-value">{predictions.length}</span>
			<span class="summary-label">Total</span>
		</div>
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<select bind:value={sortBy}>
			<option value="severity">Sort by Severity</option>
			<option value="time">Sort by Time to Threshold</option>
			<option value="confidence">Sort by Confidence</option>
		</select>

		<select bind:value={filterMethod}>
			<option value="all">All Methods</option>
			{#each methods() as method}
				<option value={method}>{formatMethod(method)}</option>
			{/each}
		</select>
	</div>

	<!-- Predictions List -->
	<div class="predictions-list">
		{#if filteredPredictions().length === 0}
			<div class="empty-state">
				<BarChart3 size={32} />
				<span>No predictions available</span>
				<span class="empty-sub">Predictions are generated as metrics approach thresholds</span>
			</div>
		{:else}
			{#each filteredPredictions() as prediction (prediction.metric_name)}
				{@const severity = getSeverity(prediction)}
				{@const TrendIcon = getTrendIcon(prediction.trend)}
				<div
					class="prediction-card"
					style="--severity-color: {getSeverityColor(severity)}"
					transition:fade={{ duration: 100 }}
				>
					<div class="prediction-header">
						<div class="metric-info">
							<span class="metric-name">{prediction.metric_name}</span>
							<span class="method-badge">{formatMethod(prediction.method)}</span>
						</div>
						<div class="trend-indicator" style="color: {getTrendColor(prediction.trend)}">
							<TrendIcon size={18} />
						</div>
					</div>

					<div class="prediction-body">
						<div class="value-section">
							<div class="value-item">
								<span class="value-label">Current</span>
								<span class="value-number">{prediction.current_value.toFixed(2)}</span>
							</div>
							<div class="value-arrow">→</div>
							<div class="value-item">
								<span class="value-label">Projected</span>
								<span class="value-number predicted">{prediction.projected_value.toFixed(2)}</span>
							</div>
							<div class="value-item threshold">
								<span class="value-label">Threshold</span>
								<span class="value-number">{prediction.threshold.toFixed(2)}</span>
							</div>
						</div>

						<div class="time-section">
							{#if prediction.eta_seconds}
								<div class="time-to-threshold" class:critical={severity === 'critical'} class:high={severity === 'high'}>
									<Clock size={14} />
									<span class="time-value">{formatTimeToThreshold(prediction.eta_seconds)}</span>
									<span class="time-label">until threshold</span>
								</div>
							{:else}
								<div class="time-safe">
									<span>Not approaching threshold</span>
								</div>
							{/if}
						</div>
					</div>

					<div class="prediction-footer">
						<div class="confidence-bar">
							<span class="confidence-label">Confidence</span>
							<div class="confidence-track">
								<div class="confidence-fill" style="width: {prediction.confidence * 100}%"></div>
							</div>
							<span class="confidence-value">{(prediction.confidence * 100).toFixed(0)}%</span>
						</div>

						<div class="trend-info">
							<span class="trend-label">Trend:</span>
							<span class="trend-value" style="color: {getTrendColor(prediction.trend)}">
								{prediction.trend}
							</span>
						</div>
					</div>
				</div>
			{/each}
		{/if}
	</div>
</div>

<style>
	.predictions-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 1rem;
	}

	/* Summary Bar */
	.summary-bar {
		display: flex;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.summary-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 10px;
	}

	.summary-item.critical {
		color: #ff0000;
		background: rgba(255, 0, 0, 0.05);
		border-color: rgba(255, 0, 0, 0.2);
	}

	.summary-item.high {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.05);
		border-color: rgba(255, 51, 102, 0.2);
	}

	.summary-item.medium {
		color: #ffa502;
		background: rgba(255, 165, 2, 0.05);
		border-color: rgba(255, 165, 2, 0.2);
	}

	.summary-item.total {
		color: #00f0ff;
	}

	.summary-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.125rem;
		font-weight: 600;
		color: #fff;
	}

	.summary-label {
		font-size: 0.75rem;
		opacity: 0.7;
	}

	/* Toolbar */
	.toolbar {
		display: flex;
		gap: 0.75rem;
	}

	.toolbar select {
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.8125rem;
		cursor: pointer;
	}

	/* Predictions List */
	.predictions-list {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		overflow-y: auto;
	}

	.empty-state {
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

	.prediction-card {
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-left: 3px solid var(--severity-color);
		border-radius: 12px;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.prediction-header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
	}

	.metric-info {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.metric-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.method-badge {
		padding: 0.125rem 0.5rem;
		background: rgba(138, 43, 226, 0.1);
		border: 1px solid rgba(138, 43, 226, 0.3);
		border-radius: 100px;
		font-size: 0.625rem;
		color: #8a2be2;
		width: fit-content;
	}

	.trend-indicator {
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 8px;
	}

	.prediction-body {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.value-section {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.value-item {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.value-item.threshold {
		margin-left: auto;
		text-align: right;
	}

	.value-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.value-number {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		font-weight: 600;
		color: #fff;
	}

	.value-number.predicted {
		color: #00f0ff;
	}

	.value-arrow {
		color: rgba(255, 255, 255, 0.3);
		font-size: 1.25rem;
	}

	.time-section {
		padding: 0.5rem 0;
	}

	.time-to-threshold {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 165, 2, 0.1);
		border: 1px solid rgba(255, 165, 2, 0.3);
		border-radius: 8px;
		color: #ffa502;
	}

	.time-to-threshold.critical {
		background: rgba(255, 0, 0, 0.1);
		border-color: rgba(255, 0, 0, 0.3);
		color: #ff0000;
	}

	.time-to-threshold.high {
		background: rgba(255, 51, 102, 0.1);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	.time-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		font-weight: 700;
		color: inherit;
	}

	.time-label {
		font-size: 0.75rem;
		opacity: 0.8;
	}

	.time-safe {
		font-size: 0.75rem;
		color: #00ff88;
	}

	.prediction-footer {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding-top: 0.75rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.confidence-bar {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex: 1;
	}

	.confidence-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.confidence-track {
		flex: 1;
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: hidden;
	}

	.confidence-fill {
		height: 100%;
		background: linear-gradient(90deg, #00f0ff, #00ff88);
		border-radius: 2px;
		transition: width 0.3s ease;
	}

	.confidence-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		min-width: 32px;
		text-align: right;
	}

	.rate-change {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
	}

	.rate-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.rate-value {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.6);
	}

	.rate-value.positive {
		color: #ff3366;
	}

	.rate-value.negative {
		color: #00ff88;
	}

	.trend-info {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
	}

	.trend-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.trend-value {
		font-family: 'JetBrains Mono', monospace;
		text-transform: capitalize;
	}
</style>
