<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { FiresightHaState, HaRole } from '$lib/types/firesight';
	import { Shield, Server, ArrowLeftRight, Clock, CheckCircle, XCircle, AlertTriangle, Activity } from 'lucide-svelte';

	// Props
	interface Props {
		haState: FiresightHaState | null;
		onRefresh?: () => void;
	}

	let { haState, onRefresh }: Props = $props();

	// Get role display info
	function getRoleInfo(role: HaRole): { label: string; color: string; icon: typeof Shield } {
		switch (role) {
			case 'active': return { label: 'ACTIVE', color: '#00ff88', icon: Shield };
			case 'passive': return { label: 'PASSIVE', color: '#00f0ff', icon: Server };
			case 'active_primary': return { label: 'ACTIVE-PRIMARY', color: '#00ff88', icon: Shield };
			case 'active_secondary': return { label: 'ACTIVE-SECONDARY', color: '#8a2be2', icon: Shield };
			case 'tentative': return { label: 'TENTATIVE', color: '#ffa502', icon: AlertTriangle };
			case 'initial': return { label: 'INITIAL', color: '#ffa502', icon: AlertTriangle };
			case 'suspended': return { label: 'SUSPENDED', color: '#ff3366', icon: XCircle };
			case 'non_functional': return { label: 'NON-FUNCTIONAL', color: '#ff0000', icon: XCircle };
			case 'standalone': return { label: 'STANDALONE', color: 'rgba(255,255,255,0.5)', icon: Server };
			case 'unknown': return { label: 'UNKNOWN', color: 'rgba(255,255,255,0.3)', icon: AlertTriangle };
			default: return { label: 'STANDALONE', color: 'rgba(255,255,255,0.5)', icon: Server };
		}
	}

	// Get sync status color
	function getSyncColor(status: string): string {
		if (status === 'synchronized' || status === 'in-sync') return '#00ff88';
		if (status === 'synchronizing') return '#00f0ff';
		return '#ff3366';
	}

	// Format uptime
	function formatUptime(seconds: number): string {
		const days = Math.floor(seconds / 86400);
		const hours = Math.floor((seconds % 86400) / 3600);
		const mins = Math.floor((seconds % 3600) / 60);

		if (days > 0) return `${days}d ${hours}h ${mins}m`;
		if (hours > 0) return `${hours}h ${mins}m`;
		return `${mins}m`;
	}

	// Format timestamp
	function formatTimestamp(ts: string): string {
		const date = new Date(ts);
		return date.toLocaleString();
	}

	// Derived role info
	let localInfo = $derived(() => haState ? getRoleInfo(haState.local_state) : getRoleInfo('unknown'));
	let peerInfo = $derived(() => haState ? getRoleInfo(haState.peer_state) : getRoleInfo('unknown'));
</script>

<div class="ha-tab" transition:fade={{ duration: 150 }}>
	{#if !haState}
		<div class="empty-state">
			<Shield size={48} />
			<span>No HA configuration detected</span>
			<span class="empty-sub">This firewall may be operating in standalone mode</span>
			{#if onRefresh}
				<button class="refresh-btn" onclick={onRefresh}>Check Again</button>
			{/if}
		</div>
	{:else if !haState.enabled}
		<div class="standalone-state">
			<div class="standalone-icon">
				<Server size={48} />
			</div>
			<h2>Standalone Mode</h2>
			<p>High Availability is not enabled on this firewall</p>
		</div>
	{:else}
		<!-- HA Overview -->
		<div class="ha-overview">
			<div class="ha-cluster">
				<!-- Local Unit -->
				<div class="ha-unit local" style="--role-color: {localInfo().color}">
					<div class="unit-badge">LOCAL</div>
					<div class="unit-icon">
						<svelte:component this={localInfo().icon} size={32} />
					</div>
					<div class="unit-role">{localInfo().label}</div>
					<div class="unit-state">{haState.local_state}</div>
				</div>

				<!-- Connection Status -->
				<div class="ha-connection">
					<div class="connection-line"></div>
					<div class="connection-status" class:synced={haState.config_synced}>
						<ArrowLeftRight size={20} />
					</div>
					<div class="connection-line"></div>
				</div>

				<!-- Peer Unit -->
				<div class="ha-unit peer" style="--role-color: {peerInfo().color}">
					<div class="unit-badge">PEER</div>
					<div class="unit-icon">
						<svelte:component this={peerInfo().icon} size={32} />
					</div>
					<div class="unit-role">{peerInfo().label}</div>
					<div class="unit-state">{haState.peer_state}</div>
				</div>
			</div>
		</div>

		<!-- HA Status Cards -->
		<div class="status-grid">
			<!-- Sync Status -->
			<div class="status-card">
				<div class="status-header">
					<Activity size={16} />
					<span>Config Sync</span>
				</div>
				<div class="status-value" style="color: {haState.config_synced ? '#00ff88' : '#ff3366'}">
					{haState.config_synced ? 'Synchronized' : 'Out of Sync'}
				</div>
			</div>

			<!-- Running Sync -->
			<div class="status-card">
				<div class="status-header">
					<Shield size={16} />
					<span>Running Sync</span>
				</div>
				<div class="status-value">
					{haState.running_sync_enabled ? haState.running_sync : 'Disabled'}
				</div>
			</div>

			<!-- Link Status -->
			<div class="status-card">
				<div class="status-header">
					<ArrowLeftRight size={16} />
					<span>HA Links</span>
				</div>
				<div class="link-status">
					{#if haState.link1_status}
						<div class="link-item">
							<span class="link-label">HA1:</span>
							<span class="link-value" class:up={haState.link1_status === 'up'}>
								{haState.link1_status}
							</span>
						</div>
					{/if}
					{#if haState.link2_status}
						<div class="link-item">
							<span class="link-label">HA2:</span>
							<span class="link-value" class:up={haState.link2_status === 'up'}>
								{haState.link2_status}
							</span>
						</div>
					{/if}
				</div>
			</div>

			<!-- Preemptive -->
			<div class="status-card">
				<div class="status-header">
					<Clock size={16} />
					<span>Preemptive</span>
				</div>
				<div class="status-value">
					{#if haState.preemptive}
						<CheckCircle size={16} class="check-icon" />
						<span>Enabled</span>
					{:else}
						<XCircle size={16} class="x-icon" />
						<span>Disabled</span>
					{/if}
				</div>
			</div>
		</div>

		<!-- Failover History -->
		{#if haState.last_failover}
			<div class="failover-section">
				<h3 class="section-title">Failover Information</h3>
				<div class="failover-card">
					<div class="failover-item">
						<span class="failover-label">Last Failover</span>
						<span class="failover-value">{formatTimestamp(haState.last_failover)}</span>
					</div>
					{#if haState.failover_reason}
						<div class="failover-item">
							<span class="failover-label">Reason</span>
							<span class="failover-value reason">{haState.failover_reason}</span>
						</div>
					{/if}
				</div>
			</div>
		{/if}

		<!-- Peer Information -->
		<div class="priority-section">
			<h3 class="section-title">Peer Configuration</h3>
			<div class="priority-grid">
				<div class="priority-card local">
					<span class="priority-label">Peer IP</span>
					<span class="priority-value mono">{haState.peer_ip}</span>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.ha-tab {
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
		height: 100%;
		overflow-y: auto;
	}

	.empty-state,
	.standalone-state {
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

	.standalone-state {
		gap: 0.5rem;
	}

	.standalone-icon {
		padding: 1.5rem;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 50%;
		color: rgba(255, 255, 255, 0.4);
	}

	.standalone-state h2 {
		margin: 0;
		font-size: 1.5rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.6);
	}

	.standalone-state p {
		margin: 0;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.3);
	}

	/* HA Overview */
	.ha-overview {
		padding: 2rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 16px;
	}

	.ha-cluster {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1rem;
	}

	.ha-unit {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		padding: 1.5rem 2rem;
		background: rgba(0, 0, 0, 0.2);
		border: 2px solid var(--role-color);
		border-radius: 16px;
		min-width: 160px;
	}

	.unit-badge {
		font-size: 0.625rem;
		font-weight: 700;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.1em;
	}

	.unit-icon {
		color: var(--role-color);
	}

	.unit-role {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 700;
		color: var(--role-color);
	}

	.unit-state {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.ha-connection {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.connection-line {
		width: 40px;
		height: 2px;
		background: rgba(255, 255, 255, 0.1);
	}

	.connection-status {
		width: 40px;
		height: 40px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 51, 102, 0.1);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: 50%;
		color: #ff3366;
		transition: all 0.3s ease;
	}

	.connection-status.synced {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	/* Status Grid */
	.status-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
	}

	.status-card {
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.status-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.75rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.status-value {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
		text-transform: uppercase;
	}

	:global(.status-value .check-icon) {
		color: #00ff88;
	}

	:global(.status-value .x-icon) {
		color: #ff3366;
	}

	.link-status {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
	}

	.link-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
	}

	.link-label {
		color: rgba(255, 255, 255, 0.5);
	}

	.link-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
		color: #ff3366;
		text-transform: uppercase;
	}

	.link-value.up {
		color: #00ff88;
	}

	/* Failover Section */
	.failover-section,
	.priority-section {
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

	.failover-card {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.failover-item {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}

	.failover-label {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.failover-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		color: #fff;
	}

	.failover-value.reason {
		color: #ffa502;
	}

	/* Priority Section */
	.priority-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 1rem;
	}

	.priority-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		padding: 1.25rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.priority-card.local {
		border-color: rgba(0, 240, 255, 0.3);
	}

	.priority-card.peer {
		border-color: rgba(138, 43, 226, 0.3);
	}

	.priority-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.priority-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.5rem;
		font-weight: 700;
		color: #fff;
	}

	.priority-value.mono {
		font-size: 1rem;
	}

	@media (max-width: 768px) {
		.ha-cluster {
			flex-direction: column;
		}

		.ha-connection {
			flex-direction: column;
		}

		.connection-line {
			width: 2px;
			height: 20px;
		}
	}
</style>
