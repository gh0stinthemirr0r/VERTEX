<script lang="ts">
	import { OMNNIS_TOKENS, type InterfaceStatus } from '$lib/types/omnnis';
	import { Wifi, WifiOff, ArrowUp, ArrowDown, AlertTriangle, RefreshCw, Activity, Server } from 'lucide-svelte';

	interface Props {
		interfaces?: InterfaceStatus[];
	}

	let { interfaces = [] }: Props = $props();

	// Mock interface data
	let mockInterfaces = $state<InterfaceStatus[]>([
		{
			name: 'ethernet1/1',
			zone: 'Untrust',
			vsys: 'vsys1',
			state: 'up',
			speed: '10Gbps',
			duplex: 'full',
			rxBytes: 1234567890,
			txBytes: 987654321,
			rxPackets: 12345678,
			txPackets: 9876543,
			rxErrors: 0,
			txErrors: 0,
			macAddress: '00:1B:17:00:01:01',
			ipAddress: '203.0.113.1/30',
		},
		{
			name: 'ethernet1/2',
			zone: 'Trust',
			vsys: 'vsys1',
			state: 'up',
			speed: '10Gbps',
			duplex: 'full',
			rxBytes: 2345678901,
			txBytes: 1098765432,
			rxPackets: 23456789,
			txPackets: 10987654,
			rxErrors: 12,
			txErrors: 0,
			macAddress: '00:1B:17:00:01:02',
			ipAddress: '10.0.0.1/24',
		},
		{
			name: 'ethernet1/3',
			zone: 'DMZ',
			vsys: 'vsys1',
			state: 'up',
			speed: '1Gbps',
			duplex: 'full',
			rxBytes: 567890123,
			txBytes: 456789012,
			rxPackets: 5678901,
			txPackets: 4567890,
			rxErrors: 0,
			txErrors: 0,
			macAddress: '00:1B:17:00:01:03',
			ipAddress: '172.16.0.1/24',
		},
		{
			name: 'ethernet1/4',
			zone: undefined,
			vsys: 'vsys1',
			state: 'down',
			speed: undefined,
			duplex: undefined,
			rxBytes: 0,
			txBytes: 0,
			rxPackets: 0,
			txPackets: 0,
			rxErrors: 0,
			txErrors: 0,
			macAddress: '00:1B:17:00:01:04',
			ipAddress: undefined,
		},
		{
			name: 'ae1',
			zone: 'Internal',
			vsys: 'vsys1',
			state: 'up',
			speed: '20Gbps',
			duplex: 'full',
			rxBytes: 3456789012,
			txBytes: 2345678901,
			rxPackets: 34567890,
			txPackets: 23456789,
			rxErrors: 5,
			txErrors: 2,
			macAddress: '00:1B:17:00:01:10',
			ipAddress: '10.1.0.1/24',
		},
		{
			name: 'loopback.1',
			zone: undefined,
			vsys: 'vsys1',
			state: 'up',
			speed: undefined,
			duplex: undefined,
			rxBytes: 123456,
			txBytes: 123456,
			rxPackets: 12345,
			txPackets: 12345,
			rxErrors: 0,
			txErrors: 0,
			macAddress: undefined,
			ipAddress: '10.255.255.1/32',
		},
	]);

	let displayInterfaces = $derived(interfaces.length > 0 ? interfaces : mockInterfaces);

	let selectedInterface = $state<string | null>(null);

	function formatBytes(bytes: number): string {
		if (bytes >= 1e12) return (bytes / 1e12).toFixed(2) + ' TB';
		if (bytes >= 1e9) return (bytes / 1e9).toFixed(2) + ' GB';
		if (bytes >= 1e6) return (bytes / 1e6).toFixed(2) + ' MB';
		if (bytes >= 1e3) return (bytes / 1e3).toFixed(2) + ' KB';
		return bytes + ' B';
	}

	function formatNumber(num: number): string {
		if (num >= 1e9) return (num / 1e9).toFixed(1) + 'B';
		if (num >= 1e6) return (num / 1e6).toFixed(1) + 'M';
		if (num >= 1e3) return (num / 1e3).toFixed(1) + 'K';
		return num.toString();
	}

	function getZoneColor(zone: string | undefined): string {
		if (!zone) return 'rgba(255, 255, 255, 0.3)';
		switch (zone.toLowerCase()) {
			case 'untrust':
			case 'external':
				return OMNNIS_TOKENS.colors.neonRed;
			case 'trust':
			case 'internal':
				return OMNNIS_TOKENS.colors.neonGreen;
			case 'dmz':
				return OMNNIS_TOKENS.colors.neonOrange;
			default:
				return OMNNIS_TOKENS.colors.neonCyan;
		}
	}

	// Calculate aggregate stats
	let aggregateStats = $derived(() => {
		const up = displayInterfaces.filter(i => i.state === 'up').length;
		const down = displayInterfaces.filter(i => i.state !== 'up').length;
		const totalRx = displayInterfaces.reduce((sum, i) => sum + i.rxBytes, 0);
		const totalTx = displayInterfaces.reduce((sum, i) => sum + i.txBytes, 0);
		const totalErrors = displayInterfaces.reduce((sum, i) => sum + i.rxErrors + i.txErrors, 0);
		return { up, down, totalRx, totalTx, totalErrors };
	});

	// Mock sparkline data generator
	function generateSparkline(): number[] {
		return Array.from({ length: 20 }, () => Math.random() * 100);
	}
</script>

<div class="interface-map">
	<div class="map-header">
		<div class="header-left">
			<Server size={16} color={OMNNIS_TOKENS.colors.neonCyan} />
			<h2>Interface Map</h2>
		</div>
		<button class="refresh-btn">
			<RefreshCw size={14} />
		</button>
	</div>

	<!-- Aggregate Stats -->
	<div class="aggregate-stats">
		<div class="stat-item">
			<Wifi size={14} color={OMNNIS_TOKENS.colors.neonGreen} />
			<span class="stat-value">{aggregateStats().up}</span>
			<span class="stat-label">Up</span>
		</div>
		<div class="stat-item">
			<WifiOff size={14} color={OMNNIS_TOKENS.colors.neonRed} />
			<span class="stat-value">{aggregateStats().down}</span>
			<span class="stat-label">Down</span>
		</div>
		<div class="stat-item">
			<ArrowDown size={14} color={OMNNIS_TOKENS.colors.neonCyan} />
			<span class="stat-value">{formatBytes(aggregateStats().totalRx)}</span>
			<span class="stat-label">RX Total</span>
		</div>
		<div class="stat-item">
			<ArrowUp size={14} color={OMNNIS_TOKENS.colors.neonViolet} />
			<span class="stat-value">{formatBytes(aggregateStats().totalTx)}</span>
			<span class="stat-label">TX Total</span>
		</div>
		{#if aggregateStats().totalErrors > 0}
			<div class="stat-item error">
				<AlertTriangle size={14} />
				<span class="stat-value">{aggregateStats().totalErrors}</span>
				<span class="stat-label">Errors</span>
			</div>
		{/if}
	</div>

	<!-- Interface Grid -->
	<div class="interface-grid">
		{#each displayInterfaces as iface}
			<button
				class="interface-card"
				class:up={iface.state === 'up'}
				class:down={iface.state !== 'up'}
				class:selected={selectedInterface === iface.name}
				class:has-errors={(iface.rxErrors + iface.txErrors) > 0}
				onclick={() => selectedInterface = selectedInterface === iface.name ? null : iface.name}
			>
				<div class="card-header">
					<span class="interface-name">{iface.name}</span>
					<span class="interface-state" class:up={iface.state === 'up'}>
						{iface.state === 'up' ? '●' : '○'} {iface.state.toUpperCase()}
					</span>
				</div>

				{#if iface.zone}
					<div class="interface-zone" style="border-color: {getZoneColor(iface.zone)}; color: {getZoneColor(iface.zone)}">
						{iface.zone}
					</div>
				{:else}
					<div class="interface-zone unassigned">Unassigned</div>
				{/if}

				{#if iface.state === 'up'}
					<div class="interface-throughput">
						<div class="throughput-row">
							<ArrowDown size={10} />
							<span class="throughput-label">RX:</span>
							<span class="throughput-value">{formatBytes(iface.rxBytes)}</span>
						</div>
						<div class="throughput-row">
							<ArrowUp size={10} />
							<span class="throughput-label">TX:</span>
							<span class="throughput-value">{formatBytes(iface.txBytes)}</span>
						</div>
					</div>

					<!-- Mini sparkline -->
					<div class="sparkline">
						{@const data = generateSparkline()}
						<svg viewBox="0 0 100 30" preserveAspectRatio="none">
							<polyline
								points={data.map((v, i) => `${i * 5},${30 - v * 0.3}`).join(' ')}
								fill="none"
								stroke={OMNNIS_TOKENS.colors.neonCyan}
								stroke-width="1.5"
							/>
						</svg>
					</div>
				{/if}

				{#if (iface.rxErrors + iface.txErrors) > 0}
					<div class="error-indicator">
						<AlertTriangle size={10} />
						<span>{iface.rxErrors + iface.txErrors} errors</span>
					</div>
				{/if}

				{#if iface.speed}
					<div class="interface-speed">{iface.speed}</div>
				{/if}
			</button>
		{/each}
	</div>

	<!-- Selected Interface Detail -->
	{#if selectedInterface}
		{@const iface = displayInterfaces.find(i => i.name === selectedInterface)}
		{#if iface}
			<div class="interface-detail">
				<div class="detail-header">
					<h3>{iface.name}</h3>
					<button class="close-btn" onclick={() => selectedInterface = null}>×</button>
				</div>
				<div class="detail-grid">
					<div class="detail-item">
						<span class="detail-label">State</span>
						<span class="detail-value" class:up={iface.state === 'up'}>{iface.state}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">Zone</span>
						<span class="detail-value">{iface.zone ?? 'N/A'}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">VSYS</span>
						<span class="detail-value">{iface.vsys ?? 'N/A'}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">Speed</span>
						<span class="detail-value">{iface.speed ?? 'N/A'}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">Duplex</span>
						<span class="detail-value">{iface.duplex ?? 'N/A'}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">MAC Address</span>
						<span class="detail-value mono">{iface.macAddress ?? 'N/A'}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">IP Address</span>
						<span class="detail-value mono">{iface.ipAddress ?? 'N/A'}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">RX Bytes</span>
						<span class="detail-value">{formatBytes(iface.rxBytes)}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">TX Bytes</span>
						<span class="detail-value">{formatBytes(iface.txBytes)}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">RX Packets</span>
						<span class="detail-value">{formatNumber(iface.rxPackets)}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">TX Packets</span>
						<span class="detail-value">{formatNumber(iface.txPackets)}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">RX Errors</span>
						<span class="detail-value" class:error={iface.rxErrors > 0}>{iface.rxErrors}</span>
					</div>
					<div class="detail-item">
						<span class="detail-label">TX Errors</span>
						<span class="detail-value" class:error={iface.txErrors > 0}>{iface.txErrors}</span>
					</div>
				</div>
			</div>
		{/if}
	{/if}
</div>

<style>
	.interface-map {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 12px;
		overflow: hidden;
	}

	.map-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.header-left h2 {
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.8);
		margin: 0;
	}

	.refresh-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.refresh-btn:hover {
		background: rgba(255, 255, 255, 0.08);
		color: #fff;
	}

	.aggregate-stats {
		display: flex;
		justify-content: center;
		gap: 1.5rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.1);
		border-bottom: 1px solid rgba(255, 255, 255, 0.03);
	}

	.stat-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	.stat-item.error {
		color: #FF1744;
	}

	.stat-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		font-weight: 600;
		color: #fff;
	}

	.stat-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.interface-grid {
		flex: 1;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
		gap: 0.5rem;
		padding: 0.75rem;
		overflow-y: auto;
	}

	.interface-card {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		padding: 0.625rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		cursor: pointer;
		transition: all 0.15s ease;
		text-align: left;
	}

	.interface-card:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.interface-card.selected {
		border-color: #00E5FF;
		background: rgba(0, 229, 255, 0.05);
	}

	.interface-card.down {
		opacity: 0.5;
	}

	.interface-card.has-errors {
		border-color: rgba(255, 23, 68, 0.3);
	}

	.card-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}

	.interface-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		font-weight: 600;
		color: #fff;
	}

	.interface-state {
		font-size: 0.5rem;
		color: #FF1744;
	}

	.interface-state.up {
		color: #00E676;
	}

	.interface-zone {
		padding: 0.125rem 0.375rem;
		border: 1px solid;
		border-radius: 4px;
		font-size: 0.5rem;
		font-weight: 500;
		text-transform: uppercase;
		align-self: flex-start;
	}

	.interface-zone.unassigned {
		color: rgba(255, 255, 255, 0.3);
		border-color: rgba(255, 255, 255, 0.1);
	}

	.interface-throughput {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.throughput-row {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.throughput-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.throughput-value {
		font-family: 'JetBrains Mono', monospace;
	}

	.sparkline {
		height: 20px;
		opacity: 0.6;
	}

	.sparkline svg {
		width: 100%;
		height: 100%;
	}

	.error-indicator {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		color: #FF1744;
		font-size: 0.5rem;
	}

	.interface-speed {
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.3);
		text-align: right;
	}

	.interface-detail {
		padding: 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.detail-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 0.75rem;
	}

	.detail-header h3 {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
		margin: 0;
	}

	.close-btn {
		width: 24px;
		height: 24px;
		background: rgba(255, 255, 255, 0.05);
		border: none;
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 1rem;
		cursor: pointer;
	}

	.close-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.detail-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
		gap: 0.5rem;
	}

	.detail-item {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.detail-label {
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.detail-value {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.9);
	}

	.detail-value.mono {
		font-family: 'JetBrains Mono', monospace;
	}

	.detail-value.up {
		color: #00E676;
	}

	.detail-value.error {
		color: #FF1744;
	}
</style>
