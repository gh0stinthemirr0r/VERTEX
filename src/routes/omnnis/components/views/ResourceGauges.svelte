<script lang="ts">
	import { OMNNIS_TOKENS } from '$lib/types/omnnis';
	import {
		Cpu,
		MemoryStick,
		HardDrive,
		Network,
		Gauge,
		Activity
	} from 'lucide-svelte';

	interface ResourceMetric {
		name: string;
		label: string;
		value: number;
		max: number;
		unit: string;
		icon: typeof Cpu;
		warningThreshold: number;
		criticalThreshold: number;
	}

	interface Props {
		resourcesData?: ResourceMetric[];
	}

	let { resourcesData }: Props = $props();

	// Default mock data - used when no live data provided
	const defaultResources: ResourceMetric[] = [
		{
			name: 'mp_cpu',
			label: 'MP CPU',
			value: 42,
			max: 100,
			unit: '%',
			icon: Cpu,
			warningThreshold: 70,
			criticalThreshold: 85
		},
		{
			name: 'dp_cpu',
			label: 'DP CPU',
			value: 28,
			max: 100,
			unit: '%',
			icon: Activity,
			warningThreshold: 60,
			criticalThreshold: 80
		},
		{
			name: 'memory',
			label: 'Memory',
			value: 68,
			max: 100,
			unit: '%',
			icon: MemoryStick,
			warningThreshold: 75,
			criticalThreshold: 90
		},
		{
			name: 'disk',
			label: 'Disk',
			value: 45,
			max: 100,
			unit: '%',
			icon: HardDrive,
			warningThreshold: 80,
			criticalThreshold: 95
		},
		{
			name: 'sessions',
			label: 'Sessions',
			value: 125432,
			max: 500000,
			unit: '',
			icon: Network,
			warningThreshold: 350000,
			criticalThreshold: 450000
		},
		{
			name: 'session_rate',
			label: 'CPS',
			value: 1250,
			max: 5000,
			unit: '/s',
			icon: Gauge,
			warningThreshold: 3500,
			criticalThreshold: 4500
		}
	];

	// Use provided resources or default to mocks
	let resources = $derived(resourcesData && resourcesData.length > 0 ? resourcesData : defaultResources);

	function getStatusColor(resource: ResourceMetric): string {
		if (resource.value >= resource.criticalThreshold) {
			return OMNNIS_TOKENS.colors.neonRed;
		}
		if (resource.value >= resource.warningThreshold) {
			return OMNNIS_TOKENS.colors.neonGold;
		}
		return OMNNIS_TOKENS.colors.neonGreen;
	}

	function getPercentage(resource: ResourceMetric): number {
		return (resource.value / resource.max) * 100;
	}

	function formatValue(value: number): string {
		if (value >= 1000000) {
			return (value / 1000000).toFixed(1) + 'M';
		}
		if (value >= 1000) {
			return (value / 1000).toFixed(1) + 'K';
		}
		return value.toString();
	}

	// Calculate gauge arc path
	function calculateArc(percentage: number, radius: number = 45): string {
		const startAngle = -135;
		const endAngle = 135;
		const range = endAngle - startAngle;
		const angle = startAngle + (range * percentage) / 100;

		const startRad = (startAngle * Math.PI) / 180;
		const endRad = (angle * Math.PI) / 180;

		const x1 = 50 + radius * Math.cos(startRad);
		const y1 = 50 + radius * Math.sin(startRad);
		const x2 = 50 + radius * Math.cos(endRad);
		const y2 = 50 + radius * Math.sin(endRad);

		const largeArc = percentage > 50 ? 1 : 0;

		return `M ${x1} ${y1} A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2}`;
	}

	function calculateBackgroundArc(radius: number = 45): string {
		return calculateArc(100, radius);
	}
</script>

<div class="resource-gauges">
	<div class="gauges-header">
		<h2>Resource Monitor</h2>
	</div>

	<div class="gauges-grid">
		{#each resources as resource}
			<div class="gauge-card" style="--status-color: {getStatusColor(resource)}">
				<div class="gauge-visual">
					<svg viewBox="0 0 100 100" class="gauge-svg">
						<!-- Background arc -->
						<path
							d={calculateBackgroundArc()}
							fill="none"
							stroke="rgba(255, 255, 255, 0.1)"
							stroke-width="8"
							stroke-linecap="round"
						/>
						<!-- Value arc -->
						<path
							d={calculateArc(getPercentage(resource))}
							fill="none"
							stroke={getStatusColor(resource)}
							stroke-width="8"
							stroke-linecap="round"
							class="value-arc"
						/>
					</svg>
					<div class="gauge-center">
						<svelte:component this={resource.icon} size={20} />
						<span class="gauge-value">{formatValue(resource.value)}</span>
						{#if resource.unit}
							<span class="gauge-unit">{resource.unit}</span>
						{/if}
					</div>
				</div>
				<span class="gauge-label">{resource.label}</span>
			</div>
		{/each}
	</div>
</div>

<style>
	.resource-gauges {
		padding: 1rem;
		height: 100%;
		display: flex;
		flex-direction: column;
	}

	.gauges-header {
		margin-bottom: 1rem;
	}

	.gauges-header h2 {
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.7);
		margin: 0;
	}

	.gauges-grid {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		flex: 1;
		overflow-y: auto;
	}

	.gauge-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 12px;
		transition: all 0.2s ease;
	}

	.gauge-card:hover {
		background: rgba(255, 255, 255, 0.04);
		border-color: var(--status-color);
	}

	.gauge-visual {
		position: relative;
		width: 100px;
		height: 80px;
	}

	.gauge-svg {
		width: 100%;
		height: 100%;
	}

	.value-arc {
		transition: d 0.5s ease;
		filter: drop-shadow(0 0 6px var(--status-color));
	}

	.gauge-center {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -30%);
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.125rem;
		color: var(--status-color);
	}

	.gauge-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.125rem;
		font-weight: 600;
		color: #fff;
	}

	.gauge-unit {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.gauge-label {
		font-size: 0.75rem;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.6);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-top: 0.25rem;
	}

	/* Responsive adjustments */
	@media (min-height: 800px) {
		.gauges-grid {
			display: grid;
			grid-template-columns: repeat(2, 1fr);
		}
	}
</style>
