<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { InterfaceMetric } from '$lib/types/firesight';
	import { Network, ArrowUp, ArrowDown, Activity, AlertTriangle, CheckCircle, XCircle, Search } from 'lucide-svelte';

	// Props
	interface Props {
		interfaces: InterfaceMetric[];
		onRefresh?: () => void;
	}

	let { interfaces, onRefresh }: Props = $props();

	// State
	let searchQuery = $state('');
	let statusFilter = $state<'all' | 'up' | 'down'>('all');
	let sortBy = $state<'name' | 'rx' | 'tx' | 'errors'>('name');

	// Helper to get total errors for an interface
	function getErrors(i: InterfaceMetric): number {
		return (i.rx_errors || 0) + (i.tx_errors || 0);
	}

	// Helper to get total drops for an interface
	function getDrops(i: InterfaceMetric): number {
		return (i.rx_drops || 0) + (i.tx_drops || 0);
	}

	// Filtered interfaces
	let filteredInterfaces = $derived(() => {
		let result = [...interfaces];

		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			result = result.filter(i =>
				i.name.toLowerCase().includes(query)
			);
		}

		if (statusFilter !== 'all') {
			result = result.filter(i => i.state === statusFilter);
		}

		result.sort((a, b) => {
			switch (sortBy) {
				case 'rx': return b.rx_bytes - a.rx_bytes;
				case 'tx': return b.tx_bytes - a.tx_bytes;
				case 'errors': return (getErrors(b) + getDrops(b)) - (getErrors(a) + getDrops(a));
				default: return a.name.localeCompare(b.name);
			}
		});

		return result;
	});

	// Summary stats
	let summary = $derived(() => {
		return {
			total: interfaces.length,
			up: interfaces.filter(i => i.state === 'up').length,
			down: interfaces.filter(i => i.state === 'down').length,
			totalRx: interfaces.reduce((sum, i) => sum + i.rx_bytes, 0),
			totalTx: interfaces.reduce((sum, i) => sum + i.tx_bytes, 0),
			totalErrors: interfaces.reduce((sum, i) => sum + getErrors(i) + getDrops(i), 0),
		};
	});

	function formatBytes(bytes: number): string {
		if (bytes >= 1e12) return `${(bytes / 1e12).toFixed(2)} TB`;
		if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(2)} GB`;
		if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(2)} MB`;
		if (bytes >= 1e3) return `${(bytes / 1e3).toFixed(2)} KB`;
		return `${bytes} B`;
	}

	function formatRate(bps: number): string {
		if (bps >= 1e9) return `${(bps / 1e9).toFixed(2)} Gbps`;
		if (bps >= 1e6) return `${(bps / 1e6).toFixed(2)} Mbps`;
		if (bps >= 1e3) return `${(bps / 1e3).toFixed(2)} Kbps`;
		return `${bps} bps`;
	}
</script>

<div class="interfaces-tab" transition:fade={{ duration: 150 }}>
	<!-- Summary Cards -->
	<div class="summary-grid">
		<div class="summary-card">
			<Network size={20} />
			<div class="summary-content">
				<span class="summary-value">{summary().total}</span>
				<span class="summary-label">Total Interfaces</span>
			</div>
		</div>
		<div class="summary-card up">
			<CheckCircle size={20} />
			<div class="summary-content">
				<span class="summary-value">{summary().up}</span>
				<span class="summary-label">Up</span>
			</div>
		</div>
		<div class="summary-card down">
			<XCircle size={20} />
			<div class="summary-content">
				<span class="summary-value">{summary().down}</span>
				<span class="summary-label">Down</span>
			</div>
		</div>
		<div class="summary-card rx">
			<ArrowDown size={20} />
			<div class="summary-content">
				<span class="summary-value">{formatBytes(summary().totalRx)}</span>
				<span class="summary-label">Total RX</span>
			</div>
		</div>
		<div class="summary-card tx">
			<ArrowUp size={20} />
			<div class="summary-content">
				<span class="summary-value">{formatBytes(summary().totalTx)}</span>
				<span class="summary-label">Total TX</span>
			</div>
		</div>
		{#if summary().totalErrors > 0}
			<div class="summary-card errors">
				<AlertTriangle size={20} />
				<div class="summary-content">
					<span class="summary-value">{summary().totalErrors.toLocaleString()}</span>
					<span class="summary-label">Errors/Drops</span>
				</div>
			</div>
		{/if}
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<div class="search-box">
			<Search size={16} />
			<input
				type="text"
				placeholder="Search interfaces..."
				bind:value={searchQuery}
			/>
		</div>

		<div class="filter-group">
			<button
				class="filter-btn"
				class:active={statusFilter === 'all'}
				onclick={() => statusFilter = 'all'}
			>All</button>
			<button
				class="filter-btn up"
				class:active={statusFilter === 'up'}
				onclick={() => statusFilter = 'up'}
			>Up</button>
			<button
				class="filter-btn down"
				class:active={statusFilter === 'down'}
				onclick={() => statusFilter = 'down'}
			>Down</button>
		</div>

		<select bind:value={sortBy}>
			<option value="name">Sort by Name</option>
			<option value="rx">Sort by RX</option>
			<option value="tx">Sort by TX</option>
			<option value="errors">Sort by Errors</option>
		</select>
	</div>

	<!-- Interface Grid -->
	<div class="interface-grid">
		{#if filteredInterfaces().length === 0}
			<div class="empty-state">
				<Network size={32} />
				<span>No interfaces match your filters</span>
			</div>
		{:else}
			{#each filteredInterfaces() as iface (iface.name)}
				{@const ifaceErrors = getErrors(iface)}
				{@const ifaceDrops = getDrops(iface)}
				<div
					class="interface-card"
					class:up={iface.state === 'up'}
					class:down={iface.state === 'down'}
					transition:fade={{ duration: 100 }}
				>
					<div class="iface-header">
						<div class="iface-status" class:up={iface.state === 'up'}>
							{#if iface.state === 'up'}
								<CheckCircle size={14} />
							{:else}
								<XCircle size={14} />
							{/if}
						</div>
						<div class="iface-name">{iface.name}</div>
						{#if iface.speed}
							<div class="iface-zone">{iface.speed}</div>
						{/if}
					</div>

					<div class="iface-metrics">
						<div class="metric rx">
							<ArrowDown size={12} />
							<span class="metric-value">{formatBytes(iface.rx_bytes)}</span>
						</div>
						<div class="metric tx">
							<ArrowUp size={12} />
							<span class="metric-value">{formatBytes(iface.tx_bytes)}</span>
						</div>
					</div>

					<div class="iface-packets">
						<div class="packet-stat">
							<span class="packet-label">RX Pkts</span>
							<span class="packet-value">{iface.rx_packets.toLocaleString()}</span>
						</div>
						<div class="packet-stat">
							<span class="packet-label">TX Pkts</span>
							<span class="packet-value">{iface.tx_packets.toLocaleString()}</span>
						</div>
					</div>

					{#if ifaceErrors > 0 || ifaceDrops > 0}
						<div class="iface-errors">
							{#if ifaceErrors > 0}
								<span class="error-badge">
									<AlertTriangle size={10} />
									{ifaceErrors} errors
								</span>
							{/if}
							{#if ifaceDrops > 0}
								<span class="drop-badge">
									<XCircle size={10} />
									{ifaceDrops} drops
								</span>
							{/if}
						</div>
					{/if}

					{#if iface.crc_errors || iface.runts || iface.giants}
						<div class="iface-speed">
							<Activity size={12} />
							{#if iface.crc_errors}<span>CRC: {iface.crc_errors}</span>{/if}
							{#if iface.runts}<span>Runts: {iface.runts}</span>{/if}
							{#if iface.giants}<span>Giants: {iface.giants}</span>{/if}
						</div>
					{/if}
				</div>
			{/each}
		{/if}
	</div>

	<!-- Footer -->
	<div class="footer">
		Showing {filteredInterfaces().length} of {interfaces.length} interfaces
	</div>
</div>

<style>
	.interfaces-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 1rem;
	}

	/* Summary Grid */
	.summary-grid {
		display: flex;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.summary-card {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 10px;
		color: rgba(255, 255, 255, 0.6);
	}

	.summary-card.up { color: #00ff88; background: rgba(0, 255, 136, 0.05); border-color: rgba(0, 255, 136, 0.2); }
	.summary-card.down { color: #ff3366; background: rgba(255, 51, 102, 0.05); border-color: rgba(255, 51, 102, 0.2); }
	.summary-card.rx { color: #00f0ff; }
	.summary-card.tx { color: #8a2be2; }
	.summary-card.errors { color: #ffa502; background: rgba(255, 165, 2, 0.05); border-color: rgba(255, 165, 2, 0.2); }

	.summary-content {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.summary-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1rem;
		font-weight: 600;
		color: #fff;
	}

	.summary-label {
		font-size: 0.6875rem;
		color: inherit;
		opacity: 0.7;
	}

	/* Toolbar */
	.toolbar {
		display: flex;
		gap: 0.75rem;
		align-items: center;
		flex-wrap: wrap;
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
		max-width: 250px;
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

	.filter-group {
		display: flex;
		gap: 0.25rem;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		padding: 0.25rem;
	}

	.filter-btn {
		padding: 0.375rem 0.75rem;
		background: none;
		border: none;
		border-radius: 6px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.filter-btn:hover {
		color: #fff;
	}

	.filter-btn.active {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.filter-btn.up.active { background: rgba(0, 255, 136, 0.2); color: #00ff88; }
	.filter-btn.down.active { background: rgba(255, 51, 102, 0.2); color: #ff3366; }

	.toolbar select {
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.8125rem;
		cursor: pointer;
	}

	/* Interface Grid */
	.interface-grid {
		flex: 1;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
		gap: 1rem;
		overflow-y: auto;
		align-content: start;
	}

	.empty-state {
		grid-column: 1 / -1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		padding: 3rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.interface-card {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		transition: all 0.2s ease;
	}

	.interface-card.down {
		opacity: 0.6;
		border-color: rgba(255, 51, 102, 0.2);
	}

	.iface-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.iface-status {
		color: #ff3366;
	}

	.iface-status.up {
		color: #00ff88;
	}

	.iface-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.iface-zone {
		margin-left: auto;
		padding: 0.125rem 0.5rem;
		background: rgba(138, 43, 226, 0.1);
		border: 1px solid rgba(138, 43, 226, 0.3);
		border-radius: 100px;
		font-size: 0.625rem;
		color: #8a2be2;
	}

	.iface-metrics {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.75rem;
	}

	.metric {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.metric.rx { color: #00f0ff; }
	.metric.tx { color: #8a2be2; }

	.metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.metric-rate {
		font-size: 0.6875rem;
		opacity: 0.6;
	}

	.iface-packets {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.5rem;
		padding-top: 0.5rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.packet-stat {
		display: flex;
		justify-content: space-between;
		font-size: 0.75rem;
	}

	.packet-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.packet-value {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.7);
	}

	.iface-errors {
		display: flex;
		gap: 0.5rem;
	}

	.error-badge,
	.drop-badge {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		border-radius: 100px;
		font-size: 0.625rem;
		font-weight: 600;
	}

	.error-badge {
		background: rgba(255, 165, 2, 0.1);
		color: #ffa502;
	}

	.drop-badge {
		background: rgba(255, 51, 102, 0.1);
		color: #ff3366;
	}

	.iface-speed {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.duplex {
		opacity: 0.6;
	}

	/* Footer */
	.footer {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		text-align: center;
	}
</style>
