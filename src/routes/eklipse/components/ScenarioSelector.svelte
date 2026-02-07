<script lang="ts">
	import { fade, slide } from 'svelte/transition';
	import {
		Layers,
		Activity,
		HardDrive,
		Wifi,
		Shield,
		AlertTriangle,
		Globe,
		BarChart3,
		Network,
		ClipboardCheck,
		Settings,
		ChevronDown,
		ChevronRight,
		Zap,
		Check
	} from 'lucide-svelte';

	// Types
	type ScenarioId =
		| 'overview'
		| 'packet_buffer_crisis'
		| 'session_capacity'
		| 'ha_health'
		| 'threat_investigation'
		| 'interface_diagnostics'
		| 'global_protect'
		| 'performance_baseline'
		| 'routing_stability'
		| 'compliance_audit'
		| 'custom';

	interface ScenarioDefinition {
		id: ScenarioId;
		name: string;
		description: string;
		icon: any;
		color: string;
		focusMetrics: string[];
		pollingProfile: 'fast' | 'standard' | 'slow';
		tags: string[];
	}

	// Props
	interface Props {
		currentScenario?: ScenarioId;
		onScenarioChange?: (scenarioId: ScenarioId) => void;
		compact?: boolean;
		disabled?: boolean;
	}

	let {
		currentScenario = 'overview',
		onScenarioChange,
		compact = false,
		disabled = false
	}: Props = $props();

	// State
	let isOpen = $state(false);
	let selectedCategory = $state<string | null>(null);

	// Built-in scenarios
	const scenarios: ScenarioDefinition[] = [
		{
			id: 'overview',
			name: 'Overview',
			description: 'General system health and key metrics at a glance',
			icon: Layers,
			color: '#00ff88',
			focusMetrics: ['cpu', 'memory', 'sessions', 'throughput'],
			pollingProfile: 'standard',
			tags: ['general', 'dashboard']
		},
		{
			id: 'packet_buffer_crisis',
			name: 'Packet Buffer Crisis',
			description: 'Focus on PBP monitoring, buffer usage, and drop counters',
			icon: HardDrive,
			color: '#ff3366',
			focusMetrics: ['packet_buffer', 'drops', 'sessions', 'cpu'],
			pollingProfile: 'fast',
			tags: ['emergency', 'pbp', 'drops']
		},
		{
			id: 'session_capacity',
			name: 'Session Capacity',
			description: 'Monitor session table utilization and connection rates',
			icon: Activity,
			color: '#ff8800',
			focusMetrics: ['sessions', 'connections', 'throughput'],
			pollingProfile: 'fast',
			tags: ['capacity', 'sessions']
		},
		{
			id: 'ha_health',
			name: 'HA Health',
			description: 'High availability state, sync status, and peer monitoring',
			icon: Wifi,
			color: '#00c8ff',
			focusMetrics: ['ha_state', 'ha_sync', 'ha_peer'],
			pollingProfile: 'fast',
			tags: ['ha', 'redundancy']
		},
		{
			id: 'threat_investigation',
			name: 'Threat Investigation',
			description: 'Security events, threat logs, and attack indicators',
			icon: Shield,
			color: '#a855f7',
			focusMetrics: ['threats', 'drops', 'security_logs'],
			pollingProfile: 'fast',
			tags: ['security', 'threats']
		},
		{
			id: 'interface_diagnostics',
			name: 'Interface Diagnostics',
			description: 'Network interface status, errors, and utilization',
			icon: Network,
			color: '#14b8a6',
			focusMetrics: ['interfaces', 'throughput', 'errors'],
			pollingProfile: 'standard',
			tags: ['network', 'interfaces']
		},
		{
			id: 'global_protect',
			name: 'GlobalProtect',
			description: 'VPN gateway load, user connections, and tunnel status',
			icon: Globe,
			color: '#f59e0b',
			focusMetrics: ['gp_users', 'gp_tunnels', 'gp_auth'],
			pollingProfile: 'standard',
			tags: ['vpn', 'remote']
		},
		{
			id: 'performance_baseline',
			name: 'Performance Baseline',
			description: 'Establish normal operating baselines for comparison',
			icon: BarChart3,
			color: '#6366f1',
			focusMetrics: ['cpu', 'memory', 'throughput', 'sessions'],
			pollingProfile: 'slow',
			tags: ['baseline', 'trending']
		},
		{
			id: 'routing_stability',
			name: 'Routing Stability',
			description: 'BGP/OSPF peer status and route table changes',
			icon: AlertTriangle,
			color: '#ec4899',
			focusMetrics: ['routing', 'bgp', 'ospf'],
			pollingProfile: 'standard',
			tags: ['routing', 'network']
		},
		{
			id: 'compliance_audit',
			name: 'Compliance Audit',
			description: 'Configuration compliance and security posture',
			icon: ClipboardCheck,
			color: '#84cc16',
			focusMetrics: ['config', 'certificates', 'licenses'],
			pollingProfile: 'slow',
			tags: ['compliance', 'audit']
		},
		{
			id: 'custom',
			name: 'Custom',
			description: 'Configure your own metric focus and polling rates',
			icon: Settings,
			color: '#94a3b8',
			focusMetrics: [],
			pollingProfile: 'standard',
			tags: ['custom']
		}
	];

	// Grouped scenarios
	const scenarioGroups = [
		{
			name: 'Emergency',
			scenarios: ['packet_buffer_crisis', 'session_capacity', 'ha_health']
		},
		{
			name: 'Investigation',
			scenarios: ['threat_investigation', 'interface_diagnostics', 'routing_stability']
		},
		{
			name: 'Operations',
			scenarios: ['overview', 'global_protect', 'performance_baseline']
		},
		{
			name: 'Other',
			scenarios: ['compliance_audit', 'custom']
		}
	];

	// Computed
	let currentScenarioData = $derived(
		scenarios.find(s => s.id === currentScenario) ?? scenarios[0]
	);

	function selectScenario(scenarioId: ScenarioId) {
		if (disabled) return;
		if (onScenarioChange) {
			onScenarioChange(scenarioId);
		}
		isOpen = false;
	}

	function toggleDropdown() {
		if (!disabled) {
			isOpen = !isOpen;
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			isOpen = false;
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="scenario-selector" class:compact class:disabled class:open={isOpen}>
	<!-- Current Selection Button -->
	<button
		class="selected-scenario"
		onclick={toggleDropdown}
		{disabled}
		style="--scenario-color: {currentScenarioData.color}"
	>
		<div class="scenario-icon" style="background: {currentScenarioData.color}20; color: {currentScenarioData.color}">
			<svelte:component this={currentScenarioData.icon} size={compact ? 14 : 18} />
		</div>
		{#if !compact}
			<div class="scenario-info">
				<span class="scenario-name">{currentScenarioData.name}</span>
				<span class="scenario-hint">Scenario</span>
			</div>
		{/if}
		<div class="dropdown-arrow">
			<ChevronDown size={16} />
		</div>
	</button>

	<!-- Dropdown Menu -->
	{#if isOpen}
		<div class="dropdown-menu" transition:slide={{ duration: 150 }}>
			{#if !compact}
				<div class="dropdown-header">
					<Zap size={14} />
					<span>Select Monitoring Scenario</span>
				</div>
			{/if}

			<div class="scenarios-list">
				{#each scenarioGroups as group}
					<div class="scenario-group">
						<button
							class="group-header"
							onclick={() => selectedCategory = selectedCategory === group.name ? null : group.name}
						>
							<span>{group.name}</span>
							{#if selectedCategory === group.name}
								<ChevronDown size={14} />
							{:else}
								<ChevronRight size={14} />
							{/if}
						</button>

						{#if selectedCategory === group.name || selectedCategory === null}
							<div class="group-scenarios" transition:slide={{ duration: 100 }}>
								{#each group.scenarios as scenarioId}
									{@const scenario = scenarios.find(s => s.id === scenarioId)}
									{#if scenario}
										<button
											class="scenario-option"
											class:selected={currentScenario === scenarioId}
											onclick={() => selectScenario(scenarioId)}
											style="--option-color: {scenario.color}"
										>
											<div class="option-icon" style="color: {scenario.color}">
												<svelte:component this={scenario.icon} size={16} />
											</div>
											<div class="option-content">
												<span class="option-name">{scenario.name}</span>
												{#if !compact}
													<span class="option-desc">{scenario.description}</span>
												{/if}
											</div>
											<div class="option-meta">
												<span class="polling-badge" class:fast={scenario.pollingProfile === 'fast'}>
													{scenario.pollingProfile}
												</span>
												{#if currentScenario === scenarioId}
													<Check size={14} class="check-icon" />
												{/if}
											</div>
										</button>
									{/if}
								{/each}
							</div>
						{/if}
					</div>
				{/each}
			</div>

			<!-- Quick Info -->
			{#if currentScenarioData && !compact}
				<div class="quick-info" transition:fade>
					<div class="info-header">
						<span>Focus Metrics:</span>
					</div>
					<div class="metrics-tags">
						{#each currentScenarioData.focusMetrics as metric}
							<span class="metric-tag">{metric}</span>
						{/each}
					</div>
				</div>
			{/if}
		</div>

		<!-- Backdrop -->
		<button class="backdrop" onclick={() => isOpen = false} aria-label="Close dropdown"></button>
	{/if}
</div>

<style>
	.scenario-selector {
		position: relative;
		display: inline-block;
	}

	.scenario-selector.disabled {
		opacity: 0.5;
		pointer-events: none;
	}

	/* Selected Button */
	.selected-scenario {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 0.75rem;
		background: rgba(10, 15, 30, 0.8);
		border: 1px solid var(--scenario-color, rgba(0, 255, 136, 0.3));
		border-radius: 10px;
		cursor: pointer;
		transition: all 0.2s ease;
		min-width: 180px;
	}

	.compact .selected-scenario {
		min-width: auto;
		padding: 0.5rem;
		gap: 0.5rem;
	}

	.selected-scenario:hover {
		background: rgba(10, 15, 30, 0.95);
		border-color: var(--scenario-color);
	}

	.scenario-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: 8px;
		flex-shrink: 0;
	}

	.compact .scenario-icon {
		width: 28px;
		height: 28px;
	}

	.scenario-info {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		flex: 1;
	}

	.scenario-name {
		font-size: 0.875rem;
		font-weight: 600;
		color: white;
	}

	.scenario-hint {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.dropdown-arrow {
		color: rgba(255, 255, 255, 0.4);
		transition: transform 0.2s ease;
	}

	.open .dropdown-arrow {
		transform: rotate(180deg);
	}

	/* Dropdown Menu */
	.dropdown-menu {
		position: absolute;
		top: calc(100% + 4px);
		left: 0;
		min-width: 320px;
		background: rgba(10, 15, 30, 0.98);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(255, 255, 255, 0.15);
		border-radius: 12px;
		box-shadow: 0 10px 40px rgba(0, 0, 0, 0.5);
		overflow: hidden;
		z-index: 100;
	}

	.compact .dropdown-menu {
		min-width: 260px;
	}

	.dropdown-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 255, 136, 0.1);
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
		font-size: 0.75rem;
		font-weight: 600;
		color: #00ff88;
	}

	/* Scenarios List */
	.scenarios-list {
		max-height: 400px;
		overflow-y: auto;
		padding: 0.5rem;
	}

	.scenarios-list::-webkit-scrollbar {
		width: 6px;
	}

	.scenarios-list::-webkit-scrollbar-track {
		background: rgba(255, 255, 255, 0.05);
	}

	.scenarios-list::-webkit-scrollbar-thumb {
		background: rgba(255, 255, 255, 0.1);
		border-radius: 3px;
	}

	/* Group */
	.scenario-group {
		margin-bottom: 0.5rem;
	}

	.group-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: none;
		border: none;
		font-size: 0.6875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		cursor: pointer;
	}

	.group-header:hover {
		color: rgba(255, 255, 255, 0.6);
	}

	.group-scenarios {
		padding-left: 0.25rem;
	}

	/* Scenario Option */
	.scenario-option {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		width: 100%;
		padding: 0.75rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 8px;
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
	}

	.scenario-option:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(255, 255, 255, 0.1);
	}

	.scenario-option.selected {
		background: rgba(var(--option-color), 0.1);
		border-color: var(--option-color);
	}

	.option-icon {
		flex-shrink: 0;
		padding: 0.25rem;
	}

	.option-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.option-name {
		font-size: 0.8125rem;
		font-weight: 600;
		color: white;
	}

	.option-desc {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		line-height: 1.4;
	}

	.option-meta {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 0.25rem;
	}

	.polling-badge {
		padding: 0.125rem 0.375rem;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 3px;
		font-size: 0.5625rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
	}

	.polling-badge.fast {
		background: rgba(255, 136, 0, 0.2);
		color: #ff8800;
	}

	.scenario-option.selected :global(.check-icon) {
		color: #00ff88;
	}

	/* Quick Info */
	.quick-info {
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-top: 1px solid rgba(255, 255, 255, 0.1);
	}

	.info-header {
		font-size: 0.625rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		margin-bottom: 0.5rem;
	}

	.metrics-tags {
		display: flex;
		flex-wrap: wrap;
		gap: 0.375rem;
	}

	.metric-tag {
		padding: 0.125rem 0.5rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 4px;
		font-size: 0.625rem;
		color: #00ff88;
	}

	/* Backdrop */
	.backdrop {
		position: fixed;
		inset: 0;
		background: transparent;
		z-index: 99;
		cursor: default;
		border: none;
	}
</style>
