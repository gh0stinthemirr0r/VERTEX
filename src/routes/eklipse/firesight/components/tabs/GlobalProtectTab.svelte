<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { GpGatewayStats } from '$lib/types/firesight';
	import { Globe, Users, Shield, Activity, TrendingUp, Server, CheckCircle, Clock } from 'lucide-svelte';

	// Props
	interface Props {
		gpStats: GpGatewayStats | null;
		onRefresh?: () => void;
	}

	let { gpStats, onRefresh }: Props = $props();

	// Calculate utilization
	let utilization = $derived(() => {
		if (!gpStats || !gpStats.max_tunnels) return 0;
		return Math.round((gpStats.active_tunnels / gpStats.max_tunnels) * 100);
	});

	// Health status
	let healthStatus = $derived(() => {
		const util = utilization();
		if (util >= 90) return { label: 'Critical', color: '#ff3366' };
		if (util >= 75) return { label: 'Warning', color: '#ffa502' };
		if (util >= 50) return { label: 'Moderate', color: '#00f0ff' };
		return { label: 'Healthy', color: '#00ff88' };
	});

	function formatBandwidth(kbps: number): string {
		if (kbps >= 1000000) return `${(kbps / 1000000).toFixed(2)} Gbps`;
		if (kbps >= 1000) return `${(kbps / 1000).toFixed(2)} Mbps`;
		return `${kbps} Kbps`;
	}
</script>

<div class="gp-tab" transition:fade={{ duration: 150 }}>
	{#if !gpStats}
		<div class="empty-state">
			<Globe size={48} />
			<span>No GlobalProtect data available</span>
			<span class="empty-sub">GlobalProtect gateway may not be configured</span>
			{#if onRefresh}
				<button class="refresh-btn" onclick={onRefresh}>Check Again</button>
			{/if}
		</div>
	{:else}
		<!-- Gateway Overview -->
		<div class="gateway-overview">
			<div class="gateway-header">
				<div class="gateway-icon">
					<Globe size={32} />
				</div>
				<div class="gateway-info">
					<h2>GlobalProtect Gateway</h2>
					<div class="gateway-status">
						<CheckCircle size={14} />
						<span>Active Gateway</span>
					</div>
				</div>
			</div>

			<!-- Tunnel Gauge -->
			<div class="user-gauge">
				<div class="gauge-bar">
					<div
						class="gauge-fill"
						style="width: {utilization()}%; background: {healthStatus().color}"
					></div>
				</div>
				<div class="gauge-labels">
					<span class="gauge-current">{gpStats.active_tunnels.toLocaleString()} tunnels</span>
					<span class="gauge-max">/ {gpStats.max_tunnels?.toLocaleString() || '∞'}</span>
					<span class="gauge-percent" style="color: {healthStatus().color}">{utilization()}%</span>
				</div>
			</div>
		</div>

		<!-- Stats Grid -->
		<div class="stats-grid">
			<div class="stat-card users">
				<div class="stat-icon">
					<Users size={24} />
				</div>
				<div class="stat-content">
					<span class="stat-value">{gpStats.total_users.toLocaleString()}</span>
					<span class="stat-label">Total Users</span>
				</div>
			</div>

			<div class="stat-card tunnels">
				<div class="stat-icon">
					<Shield size={24} />
				</div>
				<div class="stat-content">
					<span class="stat-value">{gpStats.active_tunnels.toLocaleString()}</span>
					<span class="stat-label">Active Tunnels</span>
				</div>
			</div>

			<div class="stat-card bytes-in">
				<div class="stat-icon">
					<TrendingUp size={24} />
				</div>
				<div class="stat-content">
					<span class="stat-value">{formatBandwidth(gpStats.bandwidth_in_kbps)}</span>
					<span class="stat-label">Bandwidth In</span>
				</div>
			</div>

			<div class="stat-card bytes-out">
				<div class="stat-icon">
					<Activity size={24} />
				</div>
				<div class="stat-content">
					<span class="stat-value">{formatBandwidth(gpStats.bandwidth_out_kbps)}</span>
					<span class="stat-label">Bandwidth Out</span>
				</div>
			</div>
		</div>

		<!-- Failure Stats (if available) -->
		{#if gpStats.tunnel_failures_1h !== undefined || gpStats.auth_failures_1h !== undefined}
			<div class="session-section">
				<h3 class="section-title">Failure Statistics (Last Hour)</h3>
				<div class="session-grid">
					{#if gpStats.tunnel_failures_1h !== undefined}
						<div class="session-card">
							<Shield size={20} />
							<div class="session-content">
								<span class="session-value">{gpStats.tunnel_failures_1h}</span>
								<span class="session-label">Tunnel Failures</span>
							</div>
						</div>
					{/if}
					{#if gpStats.auth_failures_1h !== undefined}
						<div class="session-card">
							<Users size={20} />
							<div class="session-content">
								<span class="session-value">{gpStats.auth_failures_1h}</span>
								<span class="session-label">Auth Failures</span>
							</div>
						</div>
					{/if}
				</div>
			</div>
		{/if}

		<!-- Gateway Details -->
		<div class="details-section">
			<h3 class="section-title">Gateway Details</h3>
			<div class="details-grid">
				<div class="detail-item">
					<span class="detail-label">Max Tunnels</span>
					<span class="detail-value">{gpStats.max_tunnels.toLocaleString()}</span>
				</div>
				<div class="detail-item">
					<span class="detail-label">Last Updated</span>
					<span class="detail-value">{new Date(gpStats.timestamp).toLocaleString()}</span>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.gp-tab {
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
		height: 100%;
		overflow-y: auto;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 1rem;
		height: 100%;
		color: rgba(255, 255, 255, 0.3);
		text-align: center;
	}

	.empty-sub {
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.2);
	}

	.refresh-btn {
		padding: 0.5rem 1rem;
		background: rgba(0, 240, 255, 0.1);
		border: 1px solid rgba(0, 240, 255, 0.3);
		border-radius: 8px;
		color: #00f0ff;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.refresh-btn:hover {
		background: rgba(0, 240, 255, 0.2);
	}

	/* Gateway Overview */
	.gateway-overview {
		padding: 1.5rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 16px;
	}

	.gateway-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		margin-bottom: 1.5rem;
	}

	.gateway-icon {
		width: 56px;
		height: 56px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 240, 255, 0.1);
		border-radius: 12px;
		color: #00f0ff;
	}

	.gateway-info h2 {
		margin: 0;
		font-size: 1.25rem;
		font-weight: 600;
		color: #fff;
	}

	.gateway-status {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		margin-top: 0.25rem;
		font-size: 0.8125rem;
		color: #00ff88;
	}

	/* User Gauge */
	.user-gauge {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.gauge-bar {
		height: 12px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		overflow: hidden;
	}

	.gauge-fill {
		height: 100%;
		border-radius: 6px;
		transition: width 0.5s ease, background 0.3s ease;
	}

	.gauge-labels {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
	}

	.gauge-current {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
		color: #fff;
	}

	.gauge-max {
		color: rgba(255, 255, 255, 0.4);
	}

	.gauge-percent {
		margin-left: auto;
		font-family: 'JetBrains Mono', monospace;
		font-weight: 700;
	}

	/* Stats Grid */
	.stats-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
	}

	.stat-card {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.stat-icon {
		width: 48px;
		height: 48px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 12px;
	}

	.stat-card.users .stat-icon { background: rgba(0, 240, 255, 0.1); color: #00f0ff; }
	.stat-card.tunnels .stat-icon { background: rgba(0, 255, 136, 0.1); color: #00ff88; }
	.stat-card.bytes-in .stat-icon { background: rgba(138, 43, 226, 0.1); color: #8a2be2; }
	.stat-card.bytes-out .stat-icon { background: rgba(255, 165, 2, 0.1); color: #ffa502; }

	.stat-content {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.stat-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.5rem;
		font-weight: 700;
		color: #fff;
	}

	.stat-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Session Section */
	.session-section,
	.portal-section,
	.details-section {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.section-title {
		font-size: 0.875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.7);
		margin: 0;
	}

	.session-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 1rem;
	}

	.session-card {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		color: #00f0ff;
	}

	.session-content {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.session-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.25rem;
		font-weight: 600;
		color: #fff;
	}

	.session-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Portal Section */
	.portal-card {
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.portal-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.75rem;
		color: #8a2be2;
	}

	.portal-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.portal-stat {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding-top: 0.75rem;
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.portal-label {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.portal-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
		color: #fff;
	}

	/* Details Section */
	.details-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 1rem;
	}

	.detail-item {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.detail-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.detail-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		color: #fff;
	}

	@media (max-width: 768px) {
		.stats-grid {
			grid-template-columns: 1fr 1fr;
		}
	}
</style>
