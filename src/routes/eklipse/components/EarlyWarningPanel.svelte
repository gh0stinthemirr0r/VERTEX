<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { fade, slide, fly } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import {
		AlertTriangle,
		Clock,
		TrendingUp,
		CheckCircle,
		ChevronRight,
		XCircle,
		Activity,
		Zap,
		Timer,
		ChevronDown,
		ChevronUp
	} from 'lucide-svelte';

	// Types
	export type PredictionSeverity = 'safe' | 'advisory' | 'warning' | 'critical' | 'imminent';

	interface EarlyWarning {
		id: string;
		metricKey: string;
		metricLabel: string;
		currentValue: number;
		threshold: number;
		predictedTime: Date | null;
		timeRemainingSecs: number | null;
		trendSlope: number;
		confidence: number;
		severity: PredictionSeverity;
		unit: string;
		correlatedMetric?: string;
		correlationNote?: string;
	}

	// Props
	interface Props {
		warnings?: EarlyWarning[];
		onWarningClick?: (warning: EarlyWarning) => void;
		collapsed?: boolean;
		maxVisible?: number;
	}

	let {
		warnings = [],
		onWarningClick,
		collapsed: initialCollapsed = false,
		maxVisible = 5
	}: Props = $props();

	// State
	let collapsed = $state(initialCollapsed);
	let showAll = $state(false);
	let countdownInterval: ReturnType<typeof setInterval> | null = null;
	let now = $state(Date.now());

	// Severity configuration
	const severityConfig = {
		imminent: {
			icon: Zap,
			label: 'IMMINENT',
			timeRange: '< 2 min',
			color: 'var(--color-emergency, #ff1744)',
			bgColor: 'rgba(255, 23, 68, 0.15)',
			borderColor: 'rgba(255, 23, 68, 0.5)',
			pulse: true
		},
		critical: {
			icon: AlertTriangle,
			label: 'CRITICAL',
			timeRange: '< 10 min',
			color: 'var(--color-critical, #ff4757)',
			bgColor: 'rgba(255, 71, 87, 0.12)',
			borderColor: 'rgba(255, 71, 87, 0.4)',
			pulse: true
		},
		warning: {
			icon: Clock,
			label: 'WARNING',
			timeRange: '< 30 min',
			color: 'var(--color-warning, #ffa502)',
			bgColor: 'rgba(255, 165, 2, 0.1)',
			borderColor: 'rgba(255, 165, 2, 0.3)',
			pulse: false
		},
		advisory: {
			icon: Activity,
			label: 'ADVISORY',
			timeRange: '< 60 min',
			color: 'var(--color-info, #00d4ff)',
			bgColor: 'rgba(0, 212, 255, 0.08)',
			borderColor: 'rgba(0, 212, 255, 0.25)',
			pulse: false
		},
		safe: {
			icon: CheckCircle,
			label: 'SAFE',
			timeRange: '> 60 min',
			color: 'var(--color-success, #2ed573)',
			bgColor: 'rgba(46, 213, 115, 0.08)',
			borderColor: 'rgba(46, 213, 115, 0.25)',
			pulse: false
		}
	};

	// Computed values
	let sortedWarnings = $derived(() => {
		const severityOrder = { imminent: 0, critical: 1, warning: 2, advisory: 3, safe: 4 };
		return [...warnings]
			.filter(w => w.severity !== 'safe')
			.sort((a, b) => {
				const orderDiff = severityOrder[a.severity] - severityOrder[b.severity];
				if (orderDiff !== 0) return orderDiff;
				// Secondary sort by time remaining
				const aTime = a.timeRemainingSecs ?? Infinity;
				const bTime = b.timeRemainingSecs ?? Infinity;
				return aTime - bTime;
			});
	});

	let visibleWarnings = $derived(() => {
		const sorted = sortedWarnings();
		return showAll ? sorted : sorted.slice(0, maxVisible);
	});

	let counts = $derived(() => {
		return {
			imminent: warnings.filter(w => w.severity === 'imminent').length,
			critical: warnings.filter(w => w.severity === 'critical').length,
			warning: warnings.filter(w => w.severity === 'warning').length,
			advisory: warnings.filter(w => w.severity === 'advisory').length,
			safe: warnings.filter(w => w.severity === 'safe').length,
			total: warnings.length
		};
	});

	let safeCount = $derived(() => warnings.filter(w => w.severity === 'safe').length);

	// Format time remaining
	function formatTimeRemaining(secs: number | null): string {
		if (secs === null) return 'Unknown';
		if (secs < 60) return `${Math.round(secs)}s`;
		if (secs < 3600) {
			const mins = Math.floor(secs / 60);
			const remainingSecs = Math.round(secs % 60);
			return remainingSecs > 0 ? `${mins}m ${remainingSecs}s` : `${mins}m`;
		}
		const hours = Math.floor(secs / 3600);
		const mins = Math.floor((secs % 3600) / 60);
		return mins > 0 ? `${hours}h ${mins}m` : `${hours}h`;
	}

	// Format trend
	function formatTrend(slope: number, unit: string): string {
		const sign = slope > 0 ? '+' : '';
		if (unit === '%') {
			return `${sign}${slope.toFixed(2)}%/min`;
		}
		return `${sign}${slope.toFixed(1)}/min`;
	}

	// Format confidence
	function formatConfidence(confidence: number): string {
		return `${Math.round(confidence * 100)}%`;
	}

	// Update countdown
	onMount(() => {
		countdownInterval = setInterval(() => {
			now = Date.now();
		}, 1000);
	});

	onDestroy(() => {
		if (countdownInterval) {
			clearInterval(countdownInterval);
		}
	});
</script>

<aside class="early-warning-panel" class:collapsed>
	<!-- Header -->
	<button class="panel-header" onclick={() => collapsed = !collapsed}>
		<div class="header-title">
			<AlertTriangle size={18} class="header-icon" />
			<span>Early Warning</span>
		</div>
		<div class="header-right">
			{#if !collapsed && sortedWarnings().length > 0}
				<span class="warning-count" class:has-critical={counts().critical > 0 || counts().imminent > 0}>
					{sortedWarnings().length}
				</span>
			{/if}
			{#if collapsed}
				<ChevronRight size={16} />
			{:else}
				<ChevronDown size={16} />
			{/if}
		</div>
	</button>

	{#if !collapsed}
		<div class="panel-content" transition:slide={{ duration: 200, easing: cubicOut }}>
			<!-- Severity summary bar -->
			<div class="severity-bar">
				{#if counts().imminent > 0}
					<div class="severity-badge imminent" title="Imminent: {counts().imminent}">
						<Zap size={12} />
						<span>{counts().imminent}</span>
					</div>
				{/if}
				{#if counts().critical > 0}
					<div class="severity-badge critical" title="Critical: {counts().critical}">
						<AlertTriangle size={12} />
						<span>{counts().critical}</span>
					</div>
				{/if}
				{#if counts().warning > 0}
					<div class="severity-badge warning" title="Warning: {counts().warning}">
						<Clock size={12} />
						<span>{counts().warning}</span>
					</div>
				{/if}
				{#if counts().advisory > 0}
					<div class="severity-badge advisory" title="Advisory: {counts().advisory}">
						<Activity size={12} />
						<span>{counts().advisory}</span>
					</div>
				{/if}
			</div>

			<!-- Warning list -->
			<div class="warning-list">
				{#each visibleWarnings() as warning, i (warning.id)}
					{@const config = severityConfig[warning.severity]}
					<button
						class="warning-item"
						class:pulse={config.pulse}
						style="--severity-color: {config.color}; --severity-bg: {config.bgColor}; --severity-border: {config.borderColor};"
						onclick={() => onWarningClick?.(warning)}
						transition:fly={{ y: -10, duration: 200, delay: i * 50 }}
					>
						<div class="warning-header">
							<div class="severity-indicator">
								<svelte:component this={config.icon} size={14} />
								<span class="severity-label">{config.label}</span>
							</div>
							<div class="time-remaining">
								<Timer size={12} />
								<span class="time-value">
									~{formatTimeRemaining(warning.timeRemainingSecs)}
								</span>
							</div>
						</div>

						<div class="warning-metric">
							<span class="metric-name">{warning.metricLabel}</span>
							<span class="metric-value">
								{warning.currentValue.toFixed(1)}{warning.unit}
								<span class="metric-threshold">→ {warning.threshold}{warning.unit}</span>
							</span>
						</div>

						<div class="warning-details">
							<span class="confidence">
								Confidence: {formatConfidence(warning.confidence)}
							</span>
							<span class="trend">
								Trend: {formatTrend(warning.trendSlope, warning.unit)}
							</span>
						</div>

						{#if warning.correlatedMetric}
							<div class="correlation-note">
								<span>Correlated: {warning.correlationNote || warning.correlatedMetric}</span>
							</div>
						{/if}
					</button>
				{/each}

				{#if sortedWarnings().length === 0}
					<div class="no-warnings" transition:fade>
						<CheckCircle size={24} />
						<span>All metrics within normal parameters</span>
					</div>
				{/if}
			</div>

			<!-- Show more/less -->
			{#if sortedWarnings().length > maxVisible}
				<button class="show-more" onclick={() => showAll = !showAll}>
					{#if showAll}
						<ChevronUp size={14} />
						<span>Show less</span>
					{:else}
						<ChevronDown size={14} />
						<span>Show {sortedWarnings().length - maxVisible} more</span>
					{/if}
				</button>
			{/if}

			<!-- Safe metrics count -->
			{#if safeCount() > 0}
				<div class="safe-metrics">
					<CheckCircle size={14} />
					<span>{safeCount()} metrics normal</span>
				</div>
			{/if}
		</div>
	{/if}
</aside>

<style>
	.early-warning-panel {
		display: flex;
		flex-direction: column;
		background: rgba(10, 15, 30, 0.95);
		border: 1px solid rgba(0, 212, 255, 0.2);
		border-radius: 12px;
		overflow: hidden;
		backdrop-filter: blur(12px);
	}

	.early-warning-panel.collapsed {
		border-color: rgba(255, 255, 255, 0.1);
	}

	/* Header */
	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(0, 212, 255, 0.08);
		border: none;
		border-bottom: 1px solid rgba(0, 212, 255, 0.15);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.panel-header:hover {
		background: rgba(0, 212, 255, 0.12);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		font-weight: 600;
		color: #00d4ff;
	}

	.header-title :global(.header-icon) {
		color: #00d4ff;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.warning-count {
		padding: 0.125rem 0.5rem;
		background: rgba(255, 165, 2, 0.2);
		border-radius: 10px;
		font-size: 0.75rem;
		font-weight: 600;
		color: #ffa502;
	}

	.warning-count.has-critical {
		background: rgba(255, 71, 87, 0.2);
		color: #ff4757;
	}

	/* Panel content */
	.panel-content {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding: 0.75rem;
	}

	/* Severity bar */
	.severity-bar {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.severity-badge {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		font-size: 0.6875rem;
		font-weight: 600;
	}

	.severity-badge.imminent {
		background: rgba(255, 23, 68, 0.2);
		color: #ff1744;
	}

	.severity-badge.critical {
		background: rgba(255, 71, 87, 0.2);
		color: #ff4757;
	}

	.severity-badge.warning {
		background: rgba(255, 165, 2, 0.2);
		color: #ffa502;
	}

	.severity-badge.advisory {
		background: rgba(0, 212, 255, 0.2);
		color: #00d4ff;
	}

	/* Warning list */
	.warning-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		max-height: 400px;
		overflow-y: auto;
	}

	.warning-list::-webkit-scrollbar {
		width: 4px;
	}

	.warning-list::-webkit-scrollbar-track {
		background: rgba(255, 255, 255, 0.05);
	}

	.warning-list::-webkit-scrollbar-thumb {
		background: rgba(0, 212, 255, 0.3);
		border-radius: 2px;
	}

	/* Warning item */
	.warning-item {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		padding: 0.625rem 0.75rem;
		background: var(--severity-bg);
		border: 1px solid var(--severity-border);
		border-left: 3px solid var(--severity-color);
		border-radius: 6px;
		text-align: left;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.warning-item:hover {
		background: color-mix(in srgb, var(--severity-bg) 100%, white 5%);
		transform: translateX(2px);
	}

	.warning-item.pulse {
		animation: pulse-border 1.5s ease-in-out infinite;
	}

	@keyframes pulse-border {
		0%, 100% {
			box-shadow: 0 0 0 0 var(--severity-color);
		}
		50% {
			box-shadow: 0 0 8px 2px color-mix(in srgb, var(--severity-color) 50%, transparent);
		}
	}

	.warning-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.severity-indicator {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		color: var(--severity-color);
	}

	.severity-label {
		font-size: 0.625rem;
		font-weight: 700;
		letter-spacing: 0.05em;
	}

	.time-remaining {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		color: var(--severity-color);
	}

	.time-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		font-weight: 600;
	}

	.warning-metric {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.metric-name {
		font-size: 0.8125rem;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.9);
	}

	.metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		color: var(--severity-color);
	}

	.metric-threshold {
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.75rem;
	}

	.warning-details {
		display: flex;
		gap: 1rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.correlation-note {
		padding-top: 0.25rem;
		border-top: 1px dashed rgba(255, 255, 255, 0.1);
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		font-style: italic;
	}

	/* No warnings */
	.no-warnings {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		padding: 1.5rem;
		color: rgba(46, 213, 115, 0.8);
		text-align: center;
	}

	.no-warnings span {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Show more button */
	.show-more {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.375rem;
		padding: 0.5rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.show-more:hover {
		background: rgba(255, 255, 255, 0.1);
		color: rgba(255, 255, 255, 0.8);
	}

	/* Safe metrics */
	.safe-metrics {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 0.5rem;
		background: rgba(46, 213, 115, 0.08);
		border-radius: 4px;
		font-size: 0.75rem;
		color: rgba(46, 213, 115, 0.8);
	}
</style>
