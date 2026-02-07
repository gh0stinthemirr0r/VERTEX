<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { SessionMetrics } from '$lib/types/firesight';
	import { Activity, TrendingUp, TrendingDown, Minus, Users, Zap, Timer, AlertTriangle } from 'lucide-svelte';

	// Props
	interface Props {
		sessions: SessionMetrics | null;
		onRefresh?: () => void;
	}

	let { sessions, onRefresh }: Props = $props();

	// Calculate utilization percentage
	let utilization = $derived(() => {
		if (!sessions) return 0;
		return sessions.utilization_pct ?? Math.round((sessions.active_sessions / sessions.max_sessions) * 100);
	});

	// Determine health status
	let healthStatus = $derived(() => {
		const util = utilization();
		if (util >= 90) return { label: 'Critical', color: '#ff3366', icon: AlertTriangle };
		if (util >= 75) return { label: 'Warning', color: '#ffa502', icon: TrendingUp };
		if (util >= 50) return { label: 'Moderate', color: '#00f0ff', icon: Minus };
		return { label: 'Healthy', color: '#00ff88', icon: TrendingDown };
	});

	function formatNumber(value: number): string {
		if (value >= 1000000) return `${(value / 1000000).toFixed(2)}M`;
		if (value >= 1000) return `${(value / 1000).toFixed(1)}K`;
		return value.toLocaleString();
	}

	function formatRate(value: number): string {
		if (value >= 1000) return `${(value / 1000).toFixed(1)}K/s`;
		return `${value.toFixed(0)}/s`;
	}
</script>

<div class="sessions-tab" transition:fade={{ duration: 150 }}>
	{#if !sessions}
		<div class="empty-state">
			<Activity size={48} />
			<span>No session data available</span>
			{#if onRefresh}
				<button class="refresh-btn" onclick={onRefresh}>Refresh Data</button>
			{/if}
		</div>
	{:else}
		<!-- Session Gauge -->
		<div class="gauge-section">
			<div class="gauge-container">
				<svg viewBox="0 0 200 120" class="gauge-svg">
					<!-- Background arc -->
					<path
						d="M 20 100 A 80 80 0 0 1 180 100"
						fill="none"
						stroke="rgba(255,255,255,0.1)"
						stroke-width="16"
						stroke-linecap="round"
					/>
					<!-- Value arc -->
					<path
						d="M 20 100 A 80 80 0 0 1 180 100"
						fill="none"
						stroke="url(#sessionGradient)"
						stroke-width="16"
						stroke-linecap="round"
						stroke-dasharray="{(utilization() / 100) * 251.2} 251.2"
						class="gauge-value"
					/>
					<defs>
						<linearGradient id="sessionGradient" x1="0%" y1="0%" x2="100%" y2="0%">
							<stop offset="0%" stop-color="#00ff88" />
							<stop offset="50%" stop-color="#00f0ff" />
							<stop offset="100%" stop-color="#ff3366" />
						</linearGradient>
					</defs>
				</svg>
				<div class="gauge-center">
					<span class="gauge-value-text">{utilization()}%</span>
					<span class="gauge-label">Utilization</span>
				</div>
				<div class="gauge-status" style="--status-color: {healthStatus().color}">
					<svelte:component this={healthStatus().icon} size={14} />
					<span>{healthStatus().label}</span>
				</div>
			</div>

			<div class="session-counts">
				<div class="count-item">
					<span class="count-label">Active Sessions</span>
					<span class="count-value active">{formatNumber(sessions.active_sessions)}</span>
				</div>
				<div class="count-item">
					<span class="count-label">Maximum Capacity</span>
					<span class="count-value max">{formatNumber(sessions.max_sessions)}</span>
				</div>
				<div class="count-item">
					<span class="count-label">Available</span>
					<span class="count-value available">{formatNumber(sessions.max_sessions - sessions.active_sessions)}</span>
				</div>
			</div>
		</div>

		<!-- Session Metrics Grid -->
		<div class="metrics-grid">
			<div class="metric-card tcp">
				<div class="metric-icon">
					<Activity size={20} />
				</div>
				<div class="metric-content">
					<span class="metric-label">TCP Sessions</span>
					<span class="metric-value">{formatNumber(sessions.tcp_active)}</span>
				</div>
				<div class="metric-bar">
					<div class="metric-bar-fill" style="width: {(sessions.tcp_active / sessions.active_sessions) * 100}%"></div>
				</div>
			</div>

			<div class="metric-card udp">
				<div class="metric-icon">
					<Zap size={20} />
				</div>
				<div class="metric-content">
					<span class="metric-label">UDP Sessions</span>
					<span class="metric-value">{formatNumber(sessions.udp_active)}</span>
				</div>
				<div class="metric-bar">
					<div class="metric-bar-fill" style="width: {(sessions.udp_active / sessions.active_sessions) * 100}%"></div>
				</div>
			</div>

			<div class="metric-card icmp">
				<div class="metric-icon">
					<Activity size={20} />
				</div>
				<div class="metric-content">
					<span class="metric-label">ICMP Sessions</span>
					<span class="metric-value">{formatNumber(sessions.icmp_active)}</span>
				</div>
				<div class="metric-bar">
					<div class="metric-bar-fill" style="width: {Math.min((sessions.icmp_active / sessions.active_sessions) * 100, 100)}%"></div>
				</div>
			</div>

			<div class="metric-card other">
				<div class="metric-icon">
					<Users size={20} />
				</div>
				<div class="metric-content">
					<span class="metric-label">Other Protocols</span>
					<span class="metric-value">{formatNumber(sessions.active_sessions - sessions.tcp_active - sessions.udp_active - sessions.icmp_active)}</span>
				</div>
				<div class="metric-bar">
					<div class="metric-bar-fill" style="width: {((sessions.active_sessions - sessions.tcp_active - sessions.udp_active - sessions.icmp_active) / sessions.active_sessions) * 100}%"></div>
				</div>
			</div>
		</div>

		<!-- Rate Metrics -->
		<div class="rate-section">
			<h3 class="section-title">Session Rates</h3>
			<div class="rate-grid">
				<div class="rate-card">
					<div class="rate-icon cps">
						<TrendingUp size={24} />
					</div>
					<div class="rate-content">
						<span class="rate-value">{formatRate(sessions.cps)}</span>
						<span class="rate-label">Connections/sec</span>
					</div>
				</div>

				<div class="rate-card">
					<div class="rate-icon pps">
						<Timer size={24} />
					</div>
					<div class="rate-content">
						<span class="rate-value">{formatNumber(sessions.tcp_halfopen)}</span>
						<span class="rate-label">TCP Half-Open</span>
					</div>
				</div>

				<div class="rate-card">
					<div class="rate-icon throughput">
						<Activity size={24} />
					</div>
					<div class="rate-content">
						<span class="rate-value">{formatNumber(sessions.aged_out)}</span>
						<span class="rate-label">Aged Out</span>
					</div>
				</div>
			</div>
		</div>

		<!-- Additional Session Stats -->
		{#if sessions.discard > 0 || sessions.num_predict > 0}
			<div class="age-section">
				<h3 class="section-title">Additional Statistics</h3>
				<div class="stats-row">
					{#if sessions.discard > 0}
						<div class="age-card">
							<AlertTriangle size={24} />
							<div class="age-content">
								<span class="age-value">{formatNumber(sessions.discard)}</span>
								<span class="age-label">Discarded Sessions</span>
							</div>
						</div>
					{/if}
					{#if sessions.num_predict > 0}
						<div class="age-card">
							<Activity size={24} />
							<div class="age-content">
								<span class="age-value">{formatNumber(sessions.num_predict)}</span>
								<span class="age-label">Predicted Sessions</span>
							</div>
						</div>
					{/if}
				</div>
			</div>
		{/if}
	{/if}
</div>

<style>
	.sessions-tab {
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

	/* Gauge Section */
	.gauge-section {
		display: flex;
		gap: 2rem;
		align-items: center;
		padding: 1.5rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.gauge-container {
		position: relative;
		width: 200px;
		height: 140px;
	}

	.gauge-svg {
		width: 100%;
		height: 100%;
	}

	.gauge-value {
		transition: stroke-dasharray 0.5s ease;
	}

	.gauge-center {
		position: absolute;
		bottom: 20px;
		left: 50%;
		transform: translateX(-50%);
		text-align: center;
	}

	.gauge-value-text {
		display: block;
		font-family: 'JetBrains Mono', monospace;
		font-size: 2rem;
		font-weight: 700;
		color: #fff;
	}

	.gauge-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.gauge-status {
		position: absolute;
		bottom: -5px;
		left: 50%;
		transform: translateX(-50%);
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 100px;
		font-size: 0.6875rem;
		color: var(--status-color);
	}

	.session-counts {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.count-item {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.75rem 1rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
	}

	.count-label {
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.count-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.125rem;
		font-weight: 600;
	}

	.count-value.active { color: #00f0ff; }
	.count-value.max { color: rgba(255, 255, 255, 0.5); }
	.count-value.available { color: #00ff88; }

	/* Metrics Grid */
	.metrics-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 1rem;
	}

	.metric-card {
		padding: 1rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.metric-card .metric-icon {
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 8px;
	}

	.metric-card.tcp .metric-icon { background: rgba(0, 240, 255, 0.1); color: #00f0ff; }
	.metric-card.udp .metric-icon { background: rgba(138, 43, 226, 0.1); color: #8a2be2; }
	.metric-card.icmp .metric-icon { background: rgba(0, 255, 136, 0.1); color: #00ff88; }
	.metric-card.other .metric-icon { background: rgba(255, 165, 2, 0.1); color: #ffa502; }

	.metric-content {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.metric-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.metric-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.25rem;
		font-weight: 600;
		color: #fff;
	}

	.metric-bar {
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: hidden;
	}

	.metric-bar-fill {
		height: 100%;
		border-radius: 2px;
		transition: width 0.3s ease;
	}

	.metric-card.tcp .metric-bar-fill { background: #00f0ff; }
	.metric-card.udp .metric-bar-fill { background: #8a2be2; }
	.metric-card.icmp .metric-bar-fill { background: #00ff88; }
	.metric-card.other .metric-bar-fill { background: #ffa502; }

	/* Rate Section */
	.rate-section {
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

	.rate-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 1rem;
	}

	.rate-card {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
	}

	.rate-icon {
		width: 48px;
		height: 48px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 12px;
	}

	.rate-icon.cps { background: rgba(0, 240, 255, 0.1); color: #00f0ff; }
	.rate-icon.pps { background: rgba(138, 43, 226, 0.1); color: #8a2be2; }
	.rate-icon.throughput { background: rgba(0, 255, 136, 0.1); color: #00ff88; }

	.rate-content {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.rate-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.5rem;
		font-weight: 700;
		color: #fff;
	}

	.rate-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	/* Age Section */
	.age-section {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.stats-row {
		display: flex;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.age-card {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		color: #00f0ff;
		flex: 1;
		min-width: 200px;
	}

	.age-content {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.age-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 1.5rem;
		font-weight: 700;
		color: #fff;
	}

	.age-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	@media (max-width: 768px) {
		.gauge-section {
			flex-direction: column;
		}

		.rate-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
