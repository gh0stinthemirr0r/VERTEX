<script lang="ts">
	import { OMNNIS_TOKENS, type ViewType, type LayoutConfig, type LayoutPanel } from '$lib/types/omnnis';
	import { Layout, Maximize2, Minimize2, Grid2x2, Rows, Columns } from 'lucide-svelte';

	// Import all view components
	import MetricDashboard from './views/MetricDashboard.svelte';
	import CommandConsole from './views/CommandConsole.svelte';
	import AlertFeed from './views/AlertFeed.svelte';
	import ResourceGauges from './views/ResourceGauges.svelte';
	import TimeSeriesChart from './views/TimeSeriesChart.svelte';
	import MetricMatrix from './views/MetricMatrix.svelte';
	import CounterInspector from './views/CounterInspector.svelte';
	import HaStatus from './views/HaStatus.svelte';
	import InterfaceMap from './views/InterfaceMap.svelte';
	import LogStream from './views/LogStream.svelte';

	type LayoutMode = 'single' | 'split-h' | 'split-v' | 'quad' | 'console-dashboard';

	interface Props {
		activeScenario?: string;
		initialLayout?: LayoutMode;
		warnings?: any[];
	}

	let { activeScenario = 'general_health', initialLayout = 'console-dashboard', warnings = [] }: Props = $props();

	let currentLayout = $state<LayoutMode>(initialLayout);
	let maximizedPanel = $state<number | null>(null);

	// Active views in each panel slot
	let panelViews = $state<ViewType[]>([
		'metric-dashboard',
		'command-console',
		'timeseries-chart',
		'resource-gauges'
	]);

	// View component mapping
	const VIEW_COMPONENTS: Record<ViewType, any> = {
		'command-console': CommandConsole,
		'metric-dashboard': MetricDashboard,
		'timeseries-chart': TimeSeriesChart,
		'counter-table': CounterInspector,
		'resource-gauges': ResourceGauges,
		'threat-feed': AlertFeed,
		'ha-status': HaStatus,
		'interface-grid': InterfaceMap,
		'alert-feed': AlertFeed,
		'topology': MetricDashboard, // Placeholder
		'log-viewer': LogStream,
		'prediction-panel': TimeSeriesChart, // Placeholder
		'heatmap': MetricMatrix,
		'correlation-graph': MetricMatrix, // Placeholder
	};

	// View labels
	const VIEW_LABELS: Record<ViewType, string> = {
		'command-console': 'Console',
		'metric-dashboard': 'Dashboard',
		'timeseries-chart': 'Charts',
		'counter-table': 'Counters',
		'resource-gauges': 'Gauges',
		'threat-feed': 'Threats',
		'ha-status': 'HA Status',
		'interface-grid': 'Interfaces',
		'alert-feed': 'Alerts',
		'topology': 'Topology',
		'log-viewer': 'Logs',
		'prediction-panel': 'Predictions',
		'heatmap': 'Heatmap',
		'correlation-graph': 'Correlations',
	};

	// Available views for selection
	const AVAILABLE_VIEWS: ViewType[] = [
		'metric-dashboard',
		'command-console',
		'timeseries-chart',
		'resource-gauges',
		'counter-table',
		'log-viewer',
		'ha-status',
		'interface-grid',
		'alert-feed',
		'heatmap',
	];

	// Layout configurations
	const LAYOUTS: { mode: LayoutMode; label: string; icon: typeof Layout }[] = [
		{ mode: 'single', label: 'Single', icon: Maximize2 },
		{ mode: 'split-h', label: 'Split Horizontal', icon: Rows },
		{ mode: 'split-v', label: 'Split Vertical', icon: Columns },
		{ mode: 'quad', label: 'Quad', icon: Grid2x2 },
		{ mode: 'console-dashboard', label: 'Dashboard + Console', icon: Layout },
	];

	// Get panel count based on layout
	function getPanelCount(layout: LayoutMode): number {
		switch (layout) {
			case 'single': return 1;
			case 'split-h':
			case 'split-v':
			case 'console-dashboard':
				return 2;
			case 'quad': return 4;
			default: return 1;
		}
	}

	// Get CSS grid template based on layout
	function getGridTemplate(layout: LayoutMode): string {
		switch (layout) {
			case 'single':
				return 'grid-template-columns: 1fr; grid-template-rows: 1fr;';
			case 'split-h':
				return 'grid-template-columns: 1fr; grid-template-rows: 1fr 1fr;';
			case 'split-v':
				return 'grid-template-columns: 1fr 1fr; grid-template-rows: 1fr;';
			case 'quad':
				return 'grid-template-columns: 1fr 1fr; grid-template-rows: 1fr 1fr;';
			case 'console-dashboard':
				return 'grid-template-columns: 1fr 300px; grid-template-rows: 1fr 250px;';
			default:
				return 'grid-template-columns: 1fr; grid-template-rows: 1fr;';
		}
	}

	// Get panel styles based on layout and index
	function getPanelStyle(layout: LayoutMode, index: number): string {
		if (layout === 'console-dashboard') {
			if (index === 0) return 'grid-column: 1; grid-row: 1;';
			if (index === 1) return 'grid-column: 2; grid-row: 1 / span 2;';
			if (index === 2) return 'grid-column: 1; grid-row: 2;';
		}
		return '';
	}

	// Change view in a panel
	function changeView(panelIndex: number, view: ViewType) {
		panelViews[panelIndex] = view;
	}

	// Toggle maximize panel
	function toggleMaximize(panelIndex: number) {
		if (maximizedPanel === panelIndex) {
			maximizedPanel = null;
		} else {
			maximizedPanel = panelIndex;
		}
	}

	// Get props for view component
	function getViewProps(view: ViewType): Record<string, any> {
		switch (view) {
			case 'metric-dashboard':
				return { scenario: activeScenario };
			case 'alert-feed':
			case 'threat-feed':
				return { warnings };
			default:
				return {};
		}
	}

	let showViewSelector = $state<number | null>(null);
</script>

<div class="view-composer">
	<!-- Layout Controls -->
	<div class="composer-toolbar">
		<div class="layout-selector">
			{#each LAYOUTS as layout}
				<button
					class="layout-btn"
					class:active={currentLayout === layout.mode}
					onclick={() => currentLayout = layout.mode}
					title={layout.label}
				>
					<svelte:component this={layout.icon} size={14} />
				</button>
			{/each}
		</div>
	</div>

	<!-- Panel Grid -->
	<div
		class="panel-grid"
		class:maximized={maximizedPanel !== null}
		style={getGridTemplate(currentLayout)}
	>
		{#each Array(getPanelCount(currentLayout)) as _, panelIndex}
			{@const view = panelViews[panelIndex] || 'metric-dashboard'}
			{@const isMaximized = maximizedPanel === panelIndex}
			{@const isHidden = maximizedPanel !== null && maximizedPanel !== panelIndex}

			<div
				class="panel"
				class:maximized={isMaximized}
				class:hidden={isHidden}
				style={getPanelStyle(currentLayout, panelIndex)}
			>
				<div class="panel-header">
					<button
						class="view-selector-btn"
						onclick={() => showViewSelector = showViewSelector === panelIndex ? null : panelIndex}
					>
						<span>{VIEW_LABELS[view]}</span>
						<span class="dropdown-arrow">▼</span>
					</button>

					{#if showViewSelector === panelIndex}
						<div class="view-dropdown">
							{#each AVAILABLE_VIEWS as v}
								<button
									class="view-option"
									class:selected={view === v}
									onclick={() => { changeView(panelIndex, v); showViewSelector = null; }}
								>
									{VIEW_LABELS[v]}
								</button>
							{/each}
						</div>
					{/if}

					<button
						class="panel-btn"
						onclick={() => toggleMaximize(panelIndex)}
						title={isMaximized ? 'Restore' : 'Maximize'}
					>
						{#if isMaximized}
							<Minimize2 size={12} />
						{:else}
							<Maximize2 size={12} />
						{/if}
					</button>
				</div>

				<div class="panel-content">
					<svelte:component
						this={VIEW_COMPONENTS[view]}
						{...getViewProps(view)}
					/>
				</div>
			</div>
		{/each}
	</div>
</div>

<style>
	.view-composer {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 0.5rem;
	}

	.composer-toolbar {
		display: flex;
		justify-content: flex-end;
		padding: 0 0.5rem;
	}

	.layout-selector {
		display: flex;
		gap: 0.25rem;
		padding: 0.25rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 8px;
	}

	.layout-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.layout-btn:hover {
		background: rgba(255, 255, 255, 0.08);
		color: rgba(255, 255, 255, 0.8);
	}

	.layout-btn.active {
		background: rgba(0, 229, 255, 0.1);
		color: #00E5FF;
	}

	.panel-grid {
		display: grid;
		gap: 0.5rem;
		flex: 1;
		min-height: 0;
		transition: all 0.3s ease;
	}

	.panel {
		display: flex;
		flex-direction: column;
		background: rgba(17, 24, 39, 0.6);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 12px;
		overflow: hidden;
		transition: all 0.3s ease;
	}

	.panel.hidden {
		display: none;
	}

	.panel.maximized {
		position: absolute;
		inset: 0;
		z-index: 100;
		border-radius: 0;
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.375rem 0.5rem;
		background: rgba(0, 0, 0, 0.2);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		position: relative;
	}

	.view-selector-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.7);
		font-size: 0.6875rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.view-selector-btn:hover {
		background: rgba(255, 255, 255, 0.08);
	}

	.dropdown-arrow {
		font-size: 0.5rem;
		opacity: 0.5;
	}

	.view-dropdown {
		position: absolute;
		top: 100%;
		left: 0.5rem;
		margin-top: 0.25rem;
		min-width: 150px;
		background: rgba(17, 24, 39, 0.98);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
		z-index: 1000;
		overflow: hidden;
	}

	.view-option {
		display: block;
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: none;
		color: rgba(255, 255, 255, 0.7);
		font-size: 0.75rem;
		text-align: left;
		cursor: pointer;
		transition: all 0.1s ease;
	}

	.view-option:hover {
		background: rgba(255, 255, 255, 0.05);
		color: #fff;
	}

	.view-option.selected {
		background: rgba(0, 229, 255, 0.1);
		color: #00E5FF;
	}

	.panel-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.panel-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.panel-content {
		flex: 1;
		min-height: 0;
		overflow: hidden;
	}
</style>
