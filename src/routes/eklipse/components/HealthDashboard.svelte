<script lang="ts">
	import { onMount } from 'svelte';
	import { fade, scale } from 'svelte/transition';
	import {
		Cpu, HardDrive, Users, Shield, Activity, Server,
		Wifi, AlertTriangle, Clock, Database, Globe, Lock,
		TrendingUp, TrendingDown, Minus, RefreshCw
	} from 'lucide-svelte';
	import MetricTile from './MetricTile.svelte';

	// Types
	interface ResourceMetrics {
		cpuManagement: number;
		cpuDataplane: number;
		memoryManagement: number;
		memoryDataplane: number;
		packetBufferUsage: number;
		sessionUtilization: number;
		activeSessions: number;
		maxSessions: number;
		throughputIn: number;
		throughputOut: number;
	}

	interface HaState {
		enabled: boolean;
		localState: string;
		peerState?: string;
		configSync?: string;
	}

	interface SystemInfo {
		hostname: string;
		model: string;
		serial: string;
		sw_version: string;
		uptime: string;
	}

	// Props
	interface Props {
		metrics: ResourceMetrics;
		systemInfo?: SystemInfo | null;
		haState?: HaState | null;
		threatCount?: number;
		dropCount?: number;
		gpUsers?: number;
		diskUsage?: number;
		scenario?: string;
		history?: Record<string, number[]>;
		onTileClick?: (metric: string) => void;
	}

	let {
		metrics,
		systemInfo = null,
		haState = null,
		threatCount = 0,
		dropCount = 0,
		gpUsers = 0,
		diskUsage = 0,
		scenario = 'all-systems',
		history = {},
		onTileClick
	}: Props = $props();

	// Metric definitions
	const tiles = [
		{
			id: 'cpu_mgmt',
			label: 'CPU Mgmt',
			icon: Cpu,
			getValue: () => metrics.cpuManagement,
			unit: '%',
			type: 'gauge' as const,
			warning: 60,
			critical: 80,
			category: 'cpu'
		},
		{
			id: 'cpu_dp',
			label: 'CPU DP',
			icon: Cpu,
			getValue: () => metrics.cpuDataplane,
			unit: '%',
			type: 'gauge' as const,
			warning: 70,
			critical: 85,
			category: 'cpu'
		},
		{
			id: 'memory_mgmt',
			label: 'Mem Mgmt',
			icon: HardDrive,
			getValue: () => metrics.memoryManagement,
			unit: '%',
			type: 'bar' as const,
			warning: 70,
			critical: 85,
			category: 'memory'
		},
		{
			id: 'memory_dp',
			label: 'Mem DP',
			icon: HardDrive,
			getValue: () => metrics.memoryDataplane,
			unit: '%',
			type: 'bar' as const,
			warning: 70,
			critical: 85,
			category: 'memory'
		},
		{
			id: 'sessions',
			label: 'Sessions',
			icon: Users,
			getValue: () => metrics.sessionUtilization,
			unit: '%',
			type: 'ring' as const,
			warning: 70,
			critical: 85,
			category: 'sessions'
		},
		{
			id: 'packet_buffer',
			label: 'Pkt Buffer',
			icon: Shield,
			getValue: () => metrics.packetBufferUsage,
			unit: '%',
			type: 'gauge' as const,
			warning: 50,
			critical: 75,
			category: 'buffers'
		},
		{
			id: 'throughput_in',
			label: 'Inbound',
			icon: TrendingDown,
			getValue: () => metrics.throughputIn / 1000,
			unit: ' Gbps',
			type: 'counter' as const,
			warning: 80,
			critical: 95,
			maxValue: 100,
			category: 'throughput'
		},
		{
			id: 'throughput_out',
			label: 'Outbound',
			icon: TrendingUp,
			getValue: () => metrics.throughputOut / 1000,
			unit: ' Gbps',
			type: 'counter' as const,
			warning: 80,
			critical: 95,
			maxValue: 100,
			category: 'throughput'
		},
		{
			id: 'threats',
			label: 'Threats',
			icon: AlertTriangle,
			getValue: () => threatCount,
			unit: '',
			type: 'counter' as const,
			warning: 10,
			critical: 50,
			maxValue: 100,
			category: 'threats'
		},
		{
			id: 'drops',
			label: 'Drops',
			icon: Activity,
			getValue: () => dropCount,
			unit: '/s',
			type: 'counter' as const,
			warning: 100,
			critical: 1000,
			maxValue: 5000,
			category: 'drops'
		},
		{
			id: 'gp_users',
			label: 'GP Users',
			icon: Globe,
			getValue: () => gpUsers,
			unit: '',
			type: 'counter' as const,
			warning: 1000,
			critical: 2000,
			maxValue: 3000,
			category: 'globalprotect'
		},
		{
			id: 'disk',
			label: 'Disk',
			icon: Database,
			getValue: () => diskUsage,
			unit: '%',
			type: 'bar' as const,
			warning: 70,
			critical: 85,
			category: 'system'
		}
	];

	// Filter tiles based on scenario
	let visibleTiles = $derived(() => {
		const scenarioFilters: Record<string, string[]> = {
			'all-systems': tiles.map(t => t.id),
			'packet-buffer': ['cpu_dp', 'packet_buffer', 'sessions', 'drops', 'throughput_in', 'throughput_out'],
			'session-exhaustion': ['sessions', 'cpu_dp', 'memory_dp', 'gp_users', 'throughput_in', 'throughput_out'],
			'ha-failover': ['cpu_mgmt', 'cpu_dp', 'memory_mgmt', 'memory_dp', 'sessions', 'disk'],
			'cpu-memory': ['cpu_mgmt', 'cpu_dp', 'memory_mgmt', 'memory_dp', 'packet_buffer', 'sessions'],
			'threat-investigation': ['threats', 'drops', 'cpu_dp', 'sessions', 'throughput_in', 'throughput_out'],
			'interface-health': ['throughput_in', 'throughput_out', 'drops', 'cpu_dp', 'packet_buffer'],
			'counter-deep-dive': ['drops', 'cpu_dp', 'packet_buffer', 'sessions', 'memory_dp']
		};

		const allowedIds = scenarioFilters[scenario] || scenarioFilters['all-systems'];
		return tiles.filter(t => allowedIds.includes(t.id));
	});

	function handleTileClick(tileId: string) {
		if (onTileClick) {
			onTileClick(tileId);
		}
	}

	function formatNumber(num: number): string {
		if (num >= 1e6) return (num / 1e6).toFixed(1) + 'M';
		if (num >= 1e3) return (num / 1e3).toFixed(1) + 'K';
		return num.toString();
	}
</script>

<div class="health-dashboard">
	<!-- System Identity Header -->
	{#if systemInfo}
		<div class="system-identity" transition:fade={{ duration: 200 }}>
			<div class="identity-icon">
				<Server size={20} />
			</div>
			<div class="identity-info">
				<span class="hostname">{systemInfo.hostname}</span>
				<span class="details">{systemInfo.model} · PAN-OS {systemInfo.sw_version}</span>
			</div>
			<div class="identity-status">
				{#if haState?.enabled}
					<span class="ha-badge" class:active={haState.localState === 'active'}>
						{haState.localState.toUpperCase()}
					</span>
				{/if}
				<span class="uptime">
					<Clock size={12} />
					{systemInfo.uptime}
				</span>
			</div>
		</div>
	{/if}

	<!-- Metric Tiles Grid -->
	<div class="tiles-grid">
		{#each visibleTiles() as tile (tile.id)}
			<div transition:scale={{ duration: 200, start: 0.9 }}>
				<MetricTile
					title={tile.label}
					value={tile.getValue()}
					unit={tile.unit}
					icon={tile.icon}
					type={tile.type}
					warningThreshold={tile.warning}
					criticalThreshold={tile.critical}
					maxValue={tile.maxValue || 100}
					sparklineData={history[tile.id] || []}
					onclick={() => handleTileClick(tile.id)}
				/>
			</div>
		{/each}
	</div>

	<!-- Session Details (when relevant) -->
	{#if scenario === 'session-exhaustion' || scenario === 'all-systems'}
		<div class="session-details" transition:fade={{ duration: 200 }}>
			<div class="detail-row">
				<span class="detail-label">Active Sessions</span>
				<span class="detail-value">{formatNumber(metrics.activeSessions)}</span>
			</div>
			<div class="detail-divider"></div>
			<div class="detail-row">
				<span class="detail-label">Max Sessions</span>
				<span class="detail-value">{formatNumber(metrics.maxSessions)}</span>
			</div>
			<div class="detail-divider"></div>
			<div class="detail-row">
				<span class="detail-label">Utilization</span>
				<span class="detail-value" class:warning={metrics.sessionUtilization >= 70} class:critical={metrics.sessionUtilization >= 85}>
					{metrics.sessionUtilization.toFixed(1)}%
				</span>
			</div>
		</div>
	{/if}

	<!-- HA Status (when enabled) -->
	{#if haState?.enabled && (scenario === 'ha-failover' || scenario === 'all-systems')}
		<div class="ha-status" transition:fade={{ duration: 200 }}>
			<div class="ha-header">
				<Server size={16} />
				<span>High Availability</span>
			</div>
			<div class="ha-content">
				<div class="ha-node local">
					<span class="node-label">Local</span>
					<span class="node-state" class:active={haState.localState === 'active'}>
						{haState.localState}
					</span>
				</div>
				{#if haState.peerState}
					<div class="ha-arrow">
						<RefreshCw size={14} />
					</div>
					<div class="ha-node peer">
						<span class="node-label">Peer</span>
						<span class="node-state" class:active={haState.peerState === 'active'}>
							{haState.peerState}
						</span>
					</div>
				{/if}
			</div>
			{#if haState.configSync}
				<div class="ha-sync">
					Config Sync: <span class:synced={haState.configSync === 'synchronized'}>{haState.configSync}</span>
				</div>
			{/if}
		</div>
	{/if}
</div>

<style>
	.health-dashboard {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 1rem;
		height: 100%;
		overflow-y: auto;
	}

	/* System Identity */
	.system-identity {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem;
		background: rgba(0, 255, 136, 0.05);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 10px;
	}

	.identity-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: rgba(0, 255, 136, 0.1);
		border-radius: 8px;
		color: #00ff88;
	}

	.identity-info {
		flex: 1;
		display: flex;
		flex-direction: column;
	}

	.hostname {
		font-weight: 600;
		color: white;
		font-size: 0.875rem;
	}

	.details {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.identity-status {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.ha-badge {
		padding: 0.25rem 0.5rem;
		background: rgba(255, 170, 0, 0.1);
		border: 1px solid rgba(255, 170, 0, 0.3);
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 700;
		color: #ffaa00;
		text-transform: uppercase;
	}

	.ha-badge.active {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.uptime {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	/* Tiles Grid */
	.tiles-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
		gap: 0.75rem;
	}

	/* Session Details */
	.session-details {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1rem;
		padding: 0.75rem;
		background: rgba(0, 200, 255, 0.05);
		border: 1px solid rgba(0, 200, 255, 0.15);
		border-radius: 10px;
	}

	.detail-row {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
	}

	.detail-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.detail-value {
		font-size: 1rem;
		font-weight: 600;
		color: white;
		font-family: 'JetBrains Mono', monospace;
	}

	.detail-value.warning {
		color: #ffaa00;
	}

	.detail-value.critical {
		color: #ff3366;
	}

	.detail-divider {
		width: 1px;
		height: 30px;
		background: rgba(255, 255, 255, 0.1);
	}

	/* HA Status */
	.ha-status {
		padding: 0.75rem;
		background: rgba(100, 100, 255, 0.05);
		border: 1px solid rgba(100, 100, 255, 0.15);
		border-radius: 10px;
	}

	.ha-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		font-size: 0.75rem;
		font-weight: 600;
	}

	.ha-content {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1rem;
	}

	.ha-node {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
	}

	.node-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.node-state {
		padding: 0.25rem 0.75rem;
		background: rgba(255, 170, 0, 0.1);
		border: 1px solid rgba(255, 170, 0, 0.3);
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 600;
		color: #ffaa00;
		text-transform: uppercase;
	}

	.node-state.active {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.ha-arrow {
		color: rgba(255, 255, 255, 0.3);
		animation: spin 2s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.ha-sync {
		margin-top: 0.75rem;
		padding-top: 0.5rem;
		border-top: 1px solid rgba(255, 255, 255, 0.05);
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		text-align: center;
	}

	.ha-sync .synced {
		color: #00ff88;
	}

	/* Scrollbar */
	.health-dashboard::-webkit-scrollbar {
		width: 6px;
	}

	.health-dashboard::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
	}

	.health-dashboard::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 3px;
	}
</style>
