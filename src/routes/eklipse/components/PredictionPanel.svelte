<script lang="ts">
	import { fade, slide } from 'svelte/transition';
	import {
		Brain,
		AlertTriangle,
		TrendingUp,
		Filter,
		Bell,
		BellOff,
		ChevronDown,
		ChevronUp,
		RefreshCw
	} from 'lucide-svelte';
	import PredictionCard from './PredictionCard.svelte';

	// Types
	interface PredictedOutcome {
		scenario_id: string;
		scenario_name: string;
		description: string;
		confidence: number;
		estimated_time_to_impact: string | null;
		lead_time_minutes: number | null;
		trigger_conditions: string[];
		mitigation_steps: string[];
	}

	type Severity = 'info' | 'advisory' | 'warning' | 'critical' | 'emergency';

	interface Prediction extends PredictedOutcome {
		severity: Severity;
		acknowledged?: boolean;
	}

	// Props
	interface Props {
		predictions?: Prediction[];
		onAcknowledge?: (scenarioId: string) => void;
		onDismiss?: (scenarioId: string) => void;
		onRefresh?: () => void;
		loading?: boolean;
		collapsed?: boolean;
		showFilters?: boolean;
	}

	let {
		predictions = [],
		onAcknowledge,
		onDismiss,
		onRefresh,
		loading = false,
		collapsed: initialCollapsed = false,
		showFilters: initialShowFilters = true
	}: Props = $props();

	// State
	let collapsed = $state(initialCollapsed);
	let showFilters = $state(initialShowFilters);
	let filterSeverity = $state<Severity | 'all'>('all');
	let showAcknowledged = $state(false);
	let sortBy = $state<'severity' | 'confidence' | 'time'>('severity');

	// Computed values
	let severityOrder = { 'emergency': 0, 'critical': 1, 'warning': 2, 'advisory': 3, 'info': 4 };

	let filteredPredictions = $derived(() => {
		let filtered = predictions;

		// Filter by severity
		if (filterSeverity !== 'all') {
			filtered = filtered.filter(p => p.severity === filterSeverity);
		}

		// Filter acknowledged
		if (!showAcknowledged) {
			filtered = filtered.filter(p => !p.acknowledged);
		}

		// Sort
		filtered = [...filtered].sort((a, b) => {
			if (sortBy === 'severity') {
				return (severityOrder[a.severity] ?? 5) - (severityOrder[b.severity] ?? 5);
			}
			if (sortBy === 'confidence') {
				return b.confidence - a.confidence;
			}
			if (sortBy === 'time') {
				const aTime = a.lead_time_minutes ?? Infinity;
				const bTime = b.lead_time_minutes ?? Infinity;
				return aTime - bTime;
			}
			return 0;
		});

		return filtered;
	});

	let stats = $derived(() => {
		const total = predictions.length;
		const unack = predictions.filter(p => !p.acknowledged).length;
		const critical = predictions.filter(p =>
			(p.severity === 'critical' || p.severity === 'emergency') && !p.acknowledged
		).length;
		const avgConfidence = predictions.length > 0
			? predictions.reduce((sum, p) => sum + p.confidence, 0) / predictions.length
			: 0;

		return { total, unack, critical, avgConfidence };
	});

	let urgentCount = $derived(
		predictions.filter(p =>
			(p.lead_time_minutes ?? Infinity) <= 15 && !p.acknowledged
		).length
	);
</script>

<div class="prediction-panel" class:collapsed>
	<!-- Panel Header -->
	<button class="panel-header" onclick={() => collapsed = !collapsed}>
		<div class="header-left">
			<div class="header-icon">
				<Brain size={18} />
			</div>
			<span class="header-title">Predictive Alerts</span>
			{#if stats().unack > 0}
				<div class="unack-badge" class:critical={stats().critical > 0}>
					{stats().unack}
				</div>
			{/if}
		</div>

		<div class="header-right">
			{#if urgentCount > 0}
				<div class="urgent-indicator">
					<AlertTriangle size={14} />
					<span>{urgentCount} urgent</span>
				</div>
			{/if}
			{#if stats().avgConfidence > 0}
				<div class="avg-confidence">
					<TrendingUp size={12} />
					<span>{Math.round(stats().avgConfidence * 100)}%</span>
				</div>
			{/if}
			<div class="collapse-icon">
				{#if collapsed}
					<ChevronDown size={18} />
				{:else}
					<ChevronUp size={18} />
				{/if}
			</div>
		</div>
	</button>

	{#if !collapsed}
		<div class="panel-content" transition:slide={{ duration: 200 }}>
			<!-- Toolbar -->
			<div class="toolbar">
				<div class="toolbar-left">
					<button
						class="toolbar-btn"
						class:active={showFilters}
						onclick={() => showFilters = !showFilters}
					>
						<Filter size={14} />
						<span>Filters</span>
					</button>
					<button
						class="toolbar-btn"
						class:active={showAcknowledged}
						onclick={() => showAcknowledged = !showAcknowledged}
					>
						{#if showAcknowledged}
							<Bell size={14} />
						{:else}
							<BellOff size={14} />
						{/if}
						<span>{showAcknowledged ? 'All' : 'Active'}</span>
					</button>
				</div>
				<div class="toolbar-right">
					<select class="sort-select" bind:value={sortBy}>
						<option value="severity">By Severity</option>
						<option value="confidence">By Confidence</option>
						<option value="time">By Time</option>
					</select>
					{#if onRefresh}
						<button
							class="toolbar-btn refresh"
							class:spinning={loading}
							onclick={onRefresh}
							disabled={loading}
						>
							<RefreshCw size={14} />
						</button>
					{/if}
				</div>
			</div>

			<!-- Filters -->
			{#if showFilters}
				<div class="filters-row" transition:slide={{ duration: 150 }}>
					<span class="filter-label">Severity:</span>
					<div class="filter-chips">
						<button
							class="filter-chip"
							class:active={filterSeverity === 'all'}
							onclick={() => filterSeverity = 'all'}
						>
							All
						</button>
						<button
							class="filter-chip emergency"
							class:active={filterSeverity === 'emergency'}
							onclick={() => filterSeverity = 'emergency'}
						>
							Emergency
						</button>
						<button
							class="filter-chip critical"
							class:active={filterSeverity === 'critical'}
							onclick={() => filterSeverity = 'critical'}
						>
							Critical
						</button>
						<button
							class="filter-chip warning"
							class:active={filterSeverity === 'warning'}
							onclick={() => filterSeverity = 'warning'}
						>
							Warning
						</button>
						<button
							class="filter-chip advisory"
							class:active={filterSeverity === 'advisory'}
							onclick={() => filterSeverity = 'advisory'}
						>
							Advisory
						</button>
					</div>
				</div>
			{/if}

			<!-- Predictions List -->
			<div class="predictions-list">
				{#if filteredPredictions().length === 0}
					<div class="empty-state">
						{#if predictions.length === 0}
							<Brain size={32} />
							<p>No predictions active</p>
							<span>System is operating within normal parameters</span>
						{:else}
							<Filter size={32} />
							<p>No matching predictions</p>
							<span>Adjust filters to see more results</span>
						{/if}
					</div>
				{:else}
					{#each filteredPredictions() as prediction (prediction.scenario_id)}
						<div transition:fade={{ duration: 150 }}>
							<PredictionCard
								{prediction}
								severity={prediction.severity}
								acknowledged={prediction.acknowledged}
								{onAcknowledge}
								{onDismiss}
							/>
						</div>
					{/each}
				{/if}
			</div>

			<!-- Summary Stats -->
			{#if predictions.length > 0}
				<div class="panel-footer">
					<div class="stat">
						<span class="stat-value">{stats().total}</span>
						<span class="stat-label">Total</span>
					</div>
					<div class="stat">
						<span class="stat-value" class:highlight={stats().unack > 0}>{stats().unack}</span>
						<span class="stat-label">Active</span>
					</div>
					<div class="stat">
						<span class="stat-value" class:critical={stats().critical > 0}>{stats().critical}</span>
						<span class="stat-label">Critical</span>
					</div>
					<div class="stat">
						<span class="stat-value">{Math.round(stats().avgConfidence * 100)}%</span>
						<span class="stat-label">Avg Conf.</span>
					</div>
				</div>
			{/if}
		</div>
	{/if}
</div>

<style>
	.prediction-panel {
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(138, 43, 226, 0.2);
		border-radius: 12px;
		overflow: hidden;
	}

	.prediction-panel.collapsed {
		border-color: rgba(255, 255, 255, 0.1);
	}

	/* Header */
	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: 0.875rem 1rem;
		background: rgba(138, 43, 226, 0.1);
		border: none;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.panel-header:hover {
		background: rgba(138, 43, 226, 0.15);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.header-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: rgba(138, 43, 226, 0.2);
		border-radius: 8px;
		color: #a855f7;
	}

	.header-title {
		font-size: 0.875rem;
		font-weight: 600;
		color: white;
	}

	.unack-badge {
		display: flex;
		align-items: center;
		justify-content: center;
		min-width: 20px;
		height: 20px;
		padding: 0 0.375rem;
		background: #a855f7;
		border-radius: 10px;
		font-size: 0.6875rem;
		font-weight: 700;
		color: white;
	}

	.unack-badge.critical {
		background: #ff3366;
		animation: pulseBadge 2s ease-in-out infinite;
	}

	@keyframes pulseBadge {
		0%, 100% { transform: scale(1); }
		50% { transform: scale(1.1); }
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.urgent-indicator {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		background: rgba(255, 51, 102, 0.2);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: 4px;
		font-size: 0.6875rem;
		font-weight: 600;
		color: #ff3366;
	}

	.avg-confidence {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.collapse-icon {
		color: rgba(255, 255, 255, 0.4);
	}

	/* Content */
	.panel-content {
		padding: 0.75rem;
	}

	/* Toolbar */
	.toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 0.75rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.toolbar-left,
	.toolbar-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.toolbar-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.625rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.toolbar-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: rgba(255, 255, 255, 0.8);
	}

	.toolbar-btn.active {
		background: rgba(138, 43, 226, 0.2);
		border-color: rgba(138, 43, 226, 0.4);
		color: #a855f7;
	}

	.toolbar-btn.refresh.spinning {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.sort-select {
		padding: 0.375rem 0.5rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
	}

	.sort-select option {
		background: #0a0f1e;
		color: white;
	}

	/* Filters */
	.filters-row {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.75rem;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 6px;
	}

	.filter-label {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.filter-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 0.375rem;
	}

	.filter-chip {
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.filter-chip:hover {
		background: rgba(255, 255, 255, 0.1);
	}

	.filter-chip.active {
		background: rgba(255, 255, 255, 0.15);
		border-color: rgba(255, 255, 255, 0.3);
		color: white;
	}

	.filter-chip.emergency.active {
		background: rgba(255, 0, 68, 0.2);
		border-color: rgba(255, 0, 68, 0.5);
		color: #ff0044;
	}

	.filter-chip.critical.active {
		background: rgba(255, 51, 102, 0.2);
		border-color: rgba(255, 51, 102, 0.5);
		color: #ff3366;
	}

	.filter-chip.warning.active {
		background: rgba(255, 136, 0, 0.2);
		border-color: rgba(255, 136, 0, 0.5);
		color: #ff8800;
	}

	.filter-chip.advisory.active {
		background: rgba(255, 170, 0, 0.2);
		border-color: rgba(255, 170, 0, 0.5);
		color: #ffaa00;
	}

	/* Predictions List */
	.predictions-list {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		max-height: 500px;
		overflow-y: auto;
	}

	.predictions-list::-webkit-scrollbar {
		width: 6px;
	}

	.predictions-list::-webkit-scrollbar-track {
		background: rgba(255, 255, 255, 0.05);
		border-radius: 3px;
	}

	.predictions-list::-webkit-scrollbar-thumb {
		background: rgba(138, 43, 226, 0.3);
		border-radius: 3px;
	}

	.predictions-list::-webkit-scrollbar-thumb:hover {
		background: rgba(138, 43, 226, 0.5);
	}

	/* Empty State */
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 2rem;
		text-align: center;
		color: rgba(255, 255, 255, 0.3);
	}

	.empty-state p {
		margin: 0.75rem 0 0.25rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
	}

	.empty-state span {
		font-size: 0.75rem;
	}

	/* Footer */
	.panel-footer {
		display: flex;
		justify-content: space-around;
		padding-top: 0.75rem;
		margin-top: 0.75rem;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
	}

	.stat {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.125rem;
	}

	.stat-value {
		font-size: 1rem;
		font-weight: 700;
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.7);
	}

	.stat-value.highlight {
		color: #a855f7;
	}

	.stat-value.critical {
		color: #ff3366;
	}

	.stat-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}
</style>
