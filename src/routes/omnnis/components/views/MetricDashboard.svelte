<script lang="ts">
	import { onMount } from 'svelte';
	import { SCENARIO_CONFIGS, OMNNIS_TOKENS } from '$lib/types/omnnis';
	import type { MetricSnapshot, TrendDirection, ScenarioConfig } from '$lib/types/omnnis';
	import {
		TrendingUp,
		TrendingDown,
		Minus,
		Cpu,
		MemoryStick,
		Network,
		Activity,
		Shield,
		Gauge
	} from 'lucide-svelte';

	// Internal metric type for display (simplified from backend type)
	interface DisplayMetric {
		name: string;
		category: string;
		value: number | string | boolean;
		unit: string;
		timestamp: string;
		trend?: TrendDirection;
		delta?: { direction: 'up' | 'down' | 'unchanged'; value: number; percent?: number };
		warningLevel?: 'normal' | 'warning' | 'critical';
	}

	interface Props {
		scenario: string;
		metricsData?: DisplayMetric[];
	}

	let { scenario, metricsData }: Props = $props();

	// Get scenario config
	let scenarioConfig = $derived(SCENARIO_CONFIGS.find(s => s.id === scenario) || SCENARIO_CONFIGS[0]);

	// Default mock metrics data - used when no live data provided
	const defaultMetrics: DisplayMetric[] = [
		{
			name: 'mp_cpu',
			category: 'performance',
			value: 42.5,
			unit: '%',
			timestamp: new Date().toISOString(),
			trend: 'rising',
			delta: { direction: 'up', value: 2.3, percent: 5.7 },
			warningLevel: 'normal'
		},
		{
			name: 'session_count',
			category: 'session',
			value: 125432,
			unit: '',
			timestamp: new Date().toISOString(),
			trend: 'stable',
			delta: { direction: 'up', value: 1250, percent: 1.0 },
			warningLevel: 'normal'
		},
		{
			name: 'memory_pct',
			category: 'performance',
			value: 68.2,
			unit: '%',
			timestamp: new Date().toISOString(),
			trend: 'rising',
			delta: { direction: 'up', value: 1.5, percent: 2.2 },
			warningLevel: 'warning'
		}
	];

	// Use provided metrics or default to mocks
	let metrics = $derived(metricsData && metricsData.length > 0 ? metricsData : defaultMetrics);

	function getMetricIcon(name: string) {
		switch (name) {
			case 'mp_cpu':
			case 'dp_cpu_avg':
				return Cpu;
			case 'memory_pct':
				return MemoryStick;
			case 'session_count':
			case 'active_sessions':
				return Network;
			case 'pbp_active':
				return Shield;
			case 'session_utilization_pct':
				return Gauge;
			default:
				return Activity;
		}
	}

	function getTrendIcon(trend: TrendDirection | undefined) {
		switch (trend) {
			case 'rising':
				return TrendingUp;
			case 'falling':
				return TrendingDown;
			default:
				return Minus;
		}
	}

	function getTrendColor(trend: TrendDirection | undefined): string {
		switch (trend) {
			case 'rising':
				return OMNNIS_TOKENS.colors.neonRed;
			case 'falling':
				return OMNNIS_TOKENS.colors.neonGreen;
			default:
				return OMNNIS_TOKENS.colors.statusUnknown;
		}
	}

	function getWarningColor(level: string | undefined): string {
		switch (level) {
			case 'critical':
			case 'emergency':
				return OMNNIS_TOKENS.colors.neonRed;
			case 'warning':
				return OMNNIS_TOKENS.colors.neonGold;
			case 'advisory':
				return OMNNIS_TOKENS.colors.neonCyan;
			default:
				return OMNNIS_TOKENS.colors.neonGreen;
		}
	}

	function formatValue(value: number | string | boolean, unit: string): string {
		if (typeof value === 'boolean') {
			return value ? 'Yes' : 'No';
		}
		if (typeof value === 'number') {
			if (unit === '%') {
				return value.toFixed(1) + '%';
			}
			if (value >= 1000000) {
				return (value / 1000000).toFixed(2) + 'M';
			}
			if (value >= 1000) {
				return (value / 1000).toFixed(1) + 'K';
			}
			return value.toLocaleString();
		}
		return String(value);
	}
</script>

<div class="metric-dashboard">
	<div class="dashboard-header">
		<h2>{scenarioConfig.name}</h2>
		<span class="subtitle">{scenarioConfig.description}</span>
	</div>

	<div class="metrics-grid">
		{#each metrics as metric}
			<div class="metric-card" style="--warning-color: {getWarningColor(metric.warningLevel)}">
				<div class="metric-header">
					<div class="metric-icon">
						<svelte:component this={getMetricIcon(metric.name)} size={20} />
					</div>
					<span class="metric-label">
						{scenarioConfig.dashboardMetrics?.find(m => m.name === metric.name)?.label || metric.name}
					</span>
				</div>

				<div class="metric-value">
					<span class="value">{formatValue(metric.value, metric.unit)}</span>
					{#if metric.trend}
						<div class="trend" style="color: {getTrendColor(metric.trend)}">
							<svelte:component this={getTrendIcon(metric.trend)} size={16} />
						</div>
					{/if}
				</div>

				{#if metric.delta}
					<div class="metric-delta" class:positive={metric.delta.direction === 'up'} class:negative={metric.delta.direction === 'down'}>
						{metric.delta.direction === 'up' ? '+' : '-'}{metric.delta.percent?.toFixed(1)}%
					</div>
				{/if}

				<div class="metric-bar">
					<div
						class="bar-fill"
						style="width: {typeof metric.value === 'number' ? Math.min(metric.value, 100) : 0}%; background: var(--warning-color)"
					></div>
				</div>
			</div>
		{/each}
	</div>
</div>

<style>
	.metric-dashboard {
		padding: 1rem;
		height: 100%;
		display: flex;
		flex-direction: column;
	}

	.dashboard-header {
		margin-bottom: 1rem;
	}

	.dashboard-header h2 {
		font-size: 1rem;
		font-weight: 600;
		color: #fff;
		margin: 0 0 0.25rem 0;
	}

	.subtitle {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.metrics-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
		flex: 1;
	}

	.metric-card {
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 12px;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		position: relative;
		overflow: hidden;
	}

	.metric-card::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: var(--warning-color, #00E5FF);
		opacity: 0.5;
	}

	.metric-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.metric-icon {
		color: var(--warning-color, #00E5FF);
		opacity: 0.8;
	}

	.metric-label {
		font-size: 0.75rem;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.6);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.metric-value {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.75rem;
		font-weight: 600;
		color: #fff;
	}

	.trend {
		display: flex;
		align-items: center;
	}

	.metric-delta {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
	}

	.metric-delta.positive {
		color: #FF1744;
	}

	.metric-delta.negative {
		color: #00E676;
	}

	.metric-bar {
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: hidden;
	}

	.bar-fill {
		height: 100%;
		border-radius: 2px;
		transition: width 0.3s ease;
	}
</style>
