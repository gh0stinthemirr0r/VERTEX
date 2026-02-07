<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { IpsecTunnel } from '$lib/types/firesight';
	import { Lock, Unlock, Shield, Activity, Clock, ArrowLeftRight, Search, CheckCircle, XCircle, AlertTriangle } from 'lucide-svelte';

	// Props
	interface Props {
		tunnels: IpsecTunnel[];
		onRefresh?: () => void;
	}

	let { tunnels, onRefresh }: Props = $props();

	// State
	let searchQuery = $state('');
	let statusFilter = $state<'all' | 'active' | 'inactive'>('all');

	// Filtered tunnels
	let filteredTunnels = $derived(() => {
		let result = [...tunnels];

		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			result = result.filter(t =>
				t.tunnel_name.toLowerCase().includes(query) ||
				t.peer_ip.toLowerCase().includes(query)
			);
		}

		if (statusFilter !== 'all') {
			if (statusFilter === 'active') {
				result = result.filter(t => t.state === 'active');
			} else {
				result = result.filter(t => t.state !== 'active');
			}
		}

		return result;
	});

	// Summary stats
	let summary = $derived(() => {
		const active = tunnels.filter(t => t.state === 'active').length;
		return {
			total: tunnels.length,
			active,
			inactive: tunnels.length - active,
		};
	});

	function isActive(state: IpsecTunnel['state']): boolean {
		return state === 'active';
	}

	function getStateColor(state: IpsecTunnel['state']): string {
		if (state === 'active') return '#00ff88';
		if (state === 'init') return '#ffa502';
		return '#ff3366';
	}

	function formatBytes(bytes?: number): string {
		if (!bytes) return '--';
		if (bytes >= 1e12) return `${(bytes / 1e12).toFixed(2)} TB`;
		if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(2)} GB`;
		if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(2)} MB`;
		if (bytes >= 1e3) return `${(bytes / 1e3).toFixed(2)} KB`;
		return `${bytes} B`;
	}
</script>

<div class="vpn-tab" transition:fade={{ duration: 150 }}>
	<!-- Summary Bar -->
	<div class="summary-bar">
		<div class="summary-item">
			<Lock size={16} />
			<span class="summary-value">{summary().total}</span>
			<span class="summary-label">Total Tunnels</span>
		</div>
		<div class="summary-item active">
			<CheckCircle size={16} />
			<span class="summary-value">{summary().active}</span>
			<span class="summary-label">Active</span>
		</div>
		<div class="summary-item inactive">
			<XCircle size={16} />
			<span class="summary-value">{summary().inactive}</span>
			<span class="summary-label">Inactive</span>
		</div>
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<div class="search-box">
			<Search size={16} />
			<input
				type="text"
				placeholder="Search tunnels..."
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
				class:active={statusFilter === 'active'}
				onclick={() => statusFilter = 'active'}
			>Active</button>
			<button
				class="filter-btn down"
				class:active={statusFilter === 'inactive'}
				onclick={() => statusFilter = 'inactive'}
			>Inactive</button>
		</div>
	</div>

	<!-- Tunnel List -->
	<div class="tunnel-list">
		{#if filteredTunnels().length === 0}
			<div class="empty-state">
				<Lock size={32} />
				<span>No IPSec tunnels found</span>
			</div>
		{:else}
			{#each filteredTunnels() as tunnel (tunnel.tunnel_name)}
				<div
					class="tunnel-card"
					class:active={isActive(tunnel.state)}
					transition:fade={{ duration: 100 }}
				>
					<div class="tunnel-header">
						<div class="tunnel-status" style="color: {getStateColor(tunnel.state)}">
							{#if isActive(tunnel.state)}
								<Lock size={18} />
							{:else}
								<Unlock size={18} />
							{/if}
						</div>
						<div class="tunnel-info">
							<span class="tunnel-name">{tunnel.tunnel_name}</span>
							<span class="tunnel-state" style="color: {getStateColor(tunnel.state)}">
								{tunnel.state.toUpperCase()}
							</span>
						</div>
					</div>

					<div class="tunnel-endpoints">
						<div class="endpoint local">
							<span class="endpoint-label">Local SPI</span>
							<span class="endpoint-value">{tunnel.local_spi}</span>
						</div>
						<div class="endpoint-arrow">
							<ArrowLeftRight size={16} />
						</div>
						<div class="endpoint peer">
							<span class="endpoint-label">Peer IP</span>
							<span class="endpoint-value">{tunnel.peer_ip}</span>
						</div>
					</div>

					<div class="tunnel-details">
						<div class="detail-row">
							<div class="detail-item">
								<span class="detail-label">Remote SPI</span>
								<span class="detail-value">{tunnel.remote_spi}</span>
							</div>
							{#if tunnel.encap}
								<div class="detail-item">
									<span class="detail-label">Encapsulation</span>
									<span class="detail-value">{tunnel.encap}</span>
								</div>
							{/if}
						</div>

						{#if tunnel.bytes_in !== undefined || tunnel.bytes_out !== undefined}
							<div class="traffic-stats">
								<div class="traffic-item in">
									<Activity size={12} />
									<span class="traffic-label">In:</span>
									<span class="traffic-value">{formatBytes(tunnel.bytes_in)}</span>
								</div>
								<div class="traffic-item out">
									<Activity size={12} />
									<span class="traffic-label">Out:</span>
									<span class="traffic-value">{formatBytes(tunnel.bytes_out)}</span>
								</div>
							</div>
						{/if}
					</div>
				</div>
			{/each}
		{/if}
	</div>

	<!-- Footer -->
	<div class="footer">
		Showing {filteredTunnels().length} of {tunnels.length} tunnels
	</div>
</div>

<style>
	.vpn-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 1rem;
	}

	/* Summary Bar */
	.summary-bar {
		display: flex;
		gap: 1rem;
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
		color: rgba(255, 255, 255, 0.6);
	}

	.summary-item.active {
		color: #00ff88;
		background: rgba(0, 255, 136, 0.05);
		border-color: rgba(0, 255, 136, 0.2);
	}

	.summary-item.inactive {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.05);
		border-color: rgba(255, 51, 102, 0.2);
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
		max-width: 280px;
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

	/* Tunnel List */
	.tunnel-list {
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
		padding: 3rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.tunnel-card {
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.tunnel-card:not(.active) {
		opacity: 0.7;
		border-color: rgba(255, 51, 102, 0.2);
	}

	.tunnel-card.active {
		border-left: 3px solid #00ff88;
	}

	.tunnel-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.tunnel-status {
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 8px;
	}

	.tunnel-info {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		flex: 1;
	}

	.tunnel-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.tunnel-state {
		font-size: 0.6875rem;
		font-weight: 700;
		letter-spacing: 0.05em;
	}

	.tunnel-uptime {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.625rem;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 100px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.tunnel-endpoints {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 8px;
	}

	.endpoint {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.endpoint.peer {
		text-align: right;
	}

	.endpoint-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.endpoint-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		color: #fff;
	}

	.endpoint-arrow {
		color: rgba(255, 255, 255, 0.3);
	}

	.tunnel-proxies {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.proxies-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.proxy-badge {
		padding: 0.25rem 0.5rem;
		background: rgba(138, 43, 226, 0.1);
		border: 1px solid rgba(138, 43, 226, 0.3);
		border-radius: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: #8a2be2;
	}

	.tunnel-details {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.detail-row {
		display: flex;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.detail-item {
		display: flex;
		gap: 0.375rem;
		font-size: 0.75rem;
	}

	.detail-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.detail-value {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.7);
	}

	.traffic-stats {
		display: flex;
		gap: 1rem;
	}

	.traffic-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
	}

	.traffic-item.in { color: #00f0ff; }
	.traffic-item.out { color: #8a2be2; }

	.traffic-label {
		opacity: 0.7;
	}

	.traffic-value {
		font-family: 'JetBrains Mono', monospace;
		color: #fff;
	}

	.tunnel-rekey {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		padding-top: 0.5rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	/* Footer */
	.footer {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		text-align: center;
	}
</style>
