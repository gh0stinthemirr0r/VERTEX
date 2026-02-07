<script lang="ts">
	import { OMNNIS_TOKENS, type HaRole, type HaStateInfo } from '$lib/types/omnnis';
	import { RefreshCw, CheckCircle, XCircle, AlertTriangle, Clock, ArrowLeftRight, Shield, Link2 } from 'lucide-svelte';

	interface HaEvent {
		timestamp: string;
		event: string;
		fromState: string;
		toState: string;
		reason?: string;
	}

	interface Props {
		haState?: HaStateInfo;
		haEvents?: HaEvent[];
	}

	let { haState, haEvents = [] }: Props = $props();

	function getStateColor(state: HaRole): string {
		switch (state) {
			case 'active':
			case 'active_primary':
				return OMNNIS_TOKENS.colors.neonGreen;
			case 'passive':
			case 'active_secondary':
				return OMNNIS_TOKENS.colors.neonCyan;
			case 'tentative':
			case 'initial':
				return OMNNIS_TOKENS.colors.neonGold;
			case 'suspended':
			case 'non_functional':
				return OMNNIS_TOKENS.colors.neonRed;
			default:
				return OMNNIS_TOKENS.colors.statusUnknown;
		}
	}

	function getStateBadgeClass(state: HaRole): string {
		switch (state) {
			case 'active':
			case 'active_primary':
				return 'active';
			case 'passive':
			case 'active_secondary':
				return 'passive';
			case 'tentative':
			case 'initial':
				return 'tentative';
			case 'suspended':
			case 'non_functional':
				return 'error';
			default:
				return 'unknown';
		}
	}

	function formatTimestamp(ts: string): string {
		return new Date(ts).toLocaleString();
	}

	function formatRelativeTime(ts: string): string {
		const diff = Date.now() - new Date(ts).getTime();
		const minutes = Math.floor(diff / 60000);
		const hours = Math.floor(diff / 3600000);
		const days = Math.floor(diff / 86400000);

		if (days > 0) return `${days}d ago`;
		if (hours > 0) return `${hours}h ago`;
		if (minutes > 0) return `${minutes}m ago`;
		return 'Just now';
	}
</script>

<div class="ha-status">
	<div class="ha-header">
		<div class="header-left">
			<Shield size={16} color={OMNNIS_TOKENS.colors.neonViolet} />
			<h2>HA Status</h2>
			{#if haState}
				<span class="mode-badge">{haState.mode}</span>
			{/if}
		</div>
		<button class="refresh-btn">
			<RefreshCw size={14} />
		</button>
	</div>

	<div class="ha-content">
		{#if !haState}
			<div class="empty-state">
				<Shield size={32} />
				<p>No HA data available</p>
				<span class="empty-hint">Connect to a firewall to view HA status</span>
			</div>
		{:else}
		<!-- State Visualization -->
		<div class="state-visualization">
			<div class="peer-card local">
				<div class="peer-label">Local</div>
				<div class="peer-state {getStateBadgeClass(haState.localState)}">
					<span class="state-dot"></span>
					<span class="state-text">{haState.localState.toUpperCase()}</span>
				</div>
				<div class="peer-details">
					<span class="detail-label">This Device</span>
				</div>
			</div>

			<div class="ha-links">
				<div class="link-indicator" class:up={haState.link1Status === 'up'}>
					<Link2 size={14} />
					<span>HA1</span>
				</div>
				<div class="link-arrow">
					<ArrowLeftRight size={20} />
				</div>
				<div class="link-indicator" class:up={haState.link2Status === 'up'}>
					<Link2 size={14} />
					<span>HA2</span>
				</div>
			</div>

			<div class="peer-card remote">
				<div class="peer-label">Peer</div>
				<div class="peer-state {getStateBadgeClass(haState.peerState)}">
					<span class="state-dot"></span>
					<span class="state-text">{haState.peerState.toUpperCase()}</span>
				</div>
				<div class="peer-details">
					{#if haState.peerAddress}
						<span class="detail-value">{haState.peerAddress}</span>
					{/if}
				</div>
			</div>
		</div>

		<!-- Sync Status -->
		<div class="sync-section">
			<h3>Synchronization Status</h3>
			<div class="sync-items">
				<div class="sync-item" class:synced={haState.configSynced}>
					{#if haState.configSynced}
						<CheckCircle size={16} />
					{:else}
						<XCircle size={16} />
					{/if}
					<span>Config Sync</span>
					<span class="sync-status">{haState.configSynced ? 'Synced' : 'Out of Sync'}</span>
				</div>
				<div class="sync-item" class:synced={haState.runningSynced}>
					{#if haState.runningSynced}
						<CheckCircle size={16} />
					{:else}
						<XCircle size={16} />
					{/if}
					<span>Running Config</span>
					<span class="sync-status">{haState.runningSynced ? 'Synced' : 'Out of Sync'}</span>
				</div>
			</div>
		</div>

		<!-- HA Properties -->
		<div class="properties-section">
			<h3>Properties</h3>
			<div class="property-grid">
				<div class="property">
					<span class="property-label">Preemptive</span>
					<span class="property-value" class:enabled={haState.preemptive}>
						{haState.preemptive ? 'Enabled' : 'Disabled'}
					</span>
				</div>
				<div class="property">
					<span class="property-label">HA1 Link</span>
					<span class="property-value link-status" class:up={haState.link1Status === 'up'}>
						{haState.link1Status.toUpperCase()}
					</span>
				</div>
				<div class="property">
					<span class="property-label">HA2 Link</span>
					<span class="property-value link-status" class:up={haState.link2Status === 'up'}>
						{haState.link2Status.toUpperCase()}
					</span>
				</div>
				{#if haState.lastFailover}
					<div class="property full-width">
						<span class="property-label">Last Failover</span>
						<span class="property-value">
							{formatRelativeTime(haState.lastFailover)} - {formatTimestamp(haState.lastFailover)}
						</span>
					</div>
				{/if}
			</div>
		</div>

		<!-- Event Timeline -->
		{#if haEvents.length > 0}
			<div class="timeline-section">
				<h3>Event Timeline</h3>
				<div class="timeline">
					{#each haEvents as event}
						<div class="timeline-event">
							<div class="event-marker">
								<div class="marker-dot"></div>
								<div class="marker-line"></div>
							</div>
							<div class="event-content">
								<div class="event-header">
									<span class="event-type">{event.event}</span>
									<span class="event-time">{formatRelativeTime(event.timestamp)}</span>
								</div>
								<div class="event-details">
									<span class="state-transition">
										{event.fromState} → {event.toState}
									</span>
									{#if event.reason}
										<span class="event-reason">{event.reason}</span>
									{/if}
								</div>
							</div>
						</div>
					{/each}
				</div>
			</div>
		{/if}
		{/if}
	</div>
</div>

<style>
	.ha-status {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 12px;
		overflow: hidden;
	}

	.ha-header {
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

	.mode-badge {
		padding: 0.125rem 0.5rem;
		background: rgba(179, 136, 255, 0.1);
		border: 1px solid rgba(179, 136, 255, 0.3);
		border-radius: 4px;
		font-size: 0.625rem;
		color: #B388FF;
		text-transform: uppercase;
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

	.ha-content {
		flex: 1;
		overflow-y: auto;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
	}

	/* State Visualization */
	.state-visualization {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1.5rem;
		padding: 1.5rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 12px;
	}

	.peer-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		padding: 1rem 1.5rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 12px;
		min-width: 120px;
	}

	.peer-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.1em;
	}

	.peer-state {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.375rem 0.75rem;
		border-radius: 100px;
	}

	.peer-state.active {
		background: rgba(0, 230, 118, 0.1);
		border: 1px solid rgba(0, 230, 118, 0.3);
	}
	.peer-state.active .state-dot { background: #00E676; }
	.peer-state.active .state-text { color: #00E676; }

	.peer-state.passive {
		background: rgba(0, 229, 255, 0.1);
		border: 1px solid rgba(0, 229, 255, 0.3);
	}
	.peer-state.passive .state-dot { background: #00E5FF; }
	.peer-state.passive .state-text { color: #00E5FF; }

	.peer-state.tentative {
		background: rgba(255, 215, 64, 0.1);
		border: 1px solid rgba(255, 215, 64, 0.3);
	}
	.peer-state.tentative .state-dot { background: #FFD740; }
	.peer-state.tentative .state-text { color: #FFD740; }

	.peer-state.error {
		background: rgba(255, 23, 68, 0.1);
		border: 1px solid rgba(255, 23, 68, 0.3);
	}
	.peer-state.error .state-dot { background: #FF1744; }
	.peer-state.error .state-text { color: #FF1744; }

	.state-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		animation: pulse 2s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.state-text {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		font-weight: 600;
	}

	.peer-details {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.detail-value {
		font-family: 'JetBrains Mono', monospace;
	}

	.ha-links {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
	}

	.link-indicator {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.link-indicator.up {
		color: #00E676;
	}

	.link-arrow {
		color: rgba(255, 255, 255, 0.2);
	}

	/* Sync Section */
	.sync-section h3,
	.properties-section h3,
	.timeline-section h3 {
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.6);
		margin: 0 0 0.75rem 0;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.sync-items {
		display: flex;
		gap: 1rem;
	}

	.sync-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.sync-item.synced {
		border-color: rgba(0, 230, 118, 0.2);
	}

	.sync-item.synced :global(svg) {
		color: #00E676;
	}

	.sync-item:not(.synced) :global(svg) {
		color: #FF1744;
	}

	.sync-status {
		margin-left: auto;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.625rem;
	}

	/* Properties */
	.property-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.75rem;
	}

	.property {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 0.5rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 6px;
	}

	.property.full-width {
		grid-column: 1 / -1;
	}

	.property-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.property-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.8);
	}

	.property-value.enabled {
		color: #00E676;
	}

	.property-value.link-status.up {
		color: #00E676;
	}

	.property-value.link-status:not(.up) {
		color: #FF1744;
	}

	/* Timeline */
	.timeline {
		display: flex;
		flex-direction: column;
	}

	.timeline-event {
		display: flex;
		gap: 0.75rem;
	}

	.event-marker {
		display: flex;
		flex-direction: column;
		align-items: center;
		width: 12px;
	}

	.marker-dot {
		width: 10px;
		height: 10px;
		background: #B388FF;
		border-radius: 50%;
		flex-shrink: 0;
	}

	.marker-line {
		width: 2px;
		flex: 1;
		background: rgba(179, 136, 255, 0.2);
		margin: 4px 0;
	}

	.timeline-event:last-child .marker-line {
		display: none;
	}

	.event-content {
		flex: 1;
		padding-bottom: 1rem;
	}

	.event-header {
		display: flex;
		justify-content: space-between;
		margin-bottom: 0.25rem;
	}

	.event-type {
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
	}

	.event-time {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.event-details {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		font-size: 0.6875rem;
	}

	.state-transition {
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.6);
	}

	.event-reason {
		color: rgba(255, 255, 255, 0.4);
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		min-height: 200px;
		gap: 0.75rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.empty-state p {
		margin: 0;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.empty-hint {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.3);
	}
</style>
