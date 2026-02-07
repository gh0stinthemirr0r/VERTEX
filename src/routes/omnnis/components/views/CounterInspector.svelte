<script lang="ts">
	import { OMNNIS_TOKENS, CRITICAL_COUNTERS } from '$lib/types/omnnis';
	import { AlertTriangle, AlertCircle, Info, RefreshCw, Filter, ChevronDown, ChevronRight, HelpCircle } from 'lucide-svelte';

	interface CounterEntry {
		name: string;
		value: number;
		delta: number;
		rate: number;
		severity: 'drop' | 'error' | 'warn' | 'info';
		category: string;
		description?: string;
	}

	interface Props {
		deviceName?: string;
		deltaInterval?: number;
		counters?: CounterEntry[];
	}

	let { deviceName = '', deltaInterval = 20, counters = [] }: Props = $props();

	// Counter explanations for TAC-style interpretation
	const COUNTER_EXPLANATIONS: Record<string, string> = {
		'flow_rc_discard_overload': 'Packets discarded because the firewall cannot allocate resources (session table, NAT pool, buffers). Check `show session packet-buffer-protection` and consider enabling PBP.',
		'pkt_alloc_failure': 'Memory allocation failed for packet processing. Indicates severe resource exhaustion.',
		'flow_dos_pkt_ip_blocked': 'Packets blocked due to DoS protection triggering. May indicate DDoS attack or PBP activation.',
		'tcp_drop_out_of_window': 'TCP packets dropped because sequence number outside expected window. Usually benign at low rates.',
		'flow_fwd_l3_ttl_drop': 'Packets dropped due to TTL expiration. Normal for traceroute, suspicious if high.',
		'session_allocated': 'Sessions successfully allocated. Informational counter tracking session creation.',
		'session_freed': 'Sessions freed/closed. Informational counter tracking session termination.',
		'session_installed': 'Sessions installed in hardware. Should track close to session_allocated.',
		'pktbuf_pkt_drop': 'Packets dropped due to packet buffer exhaustion. Critical - investigate immediately.',
		'pbp_tot_pkts_dropped': 'Total packets dropped by Packet Buffer Protection. Indicates PBP activation.',
		'flow_no_rule_drop': 'Packets dropped due to no matching security rule. Check security policy.',
		'flow_action_drop': 'Packets dropped by explicit deny rule action.',
		'flow_policy_deny': 'Sessions denied by security policy.',
		'resource_limit_drop': 'Drops due to resource limits being reached.',
	};

	let filterText = $state('');
	let selectedSeverity = $state<string | null>(null);
	let showOnlyDelta = $state(true);
	let expandedCounter = $state<string | null>(null);

	let filteredCounters = $derived(() => {
		let result = counters;

		// Filter by severity
		if (selectedSeverity) {
			result = result.filter(c => c.severity === selectedSeverity);
		}

		// Filter by delta > 0
		if (showOnlyDelta) {
			result = result.filter(c => c.delta > 0);
		}

		// Filter by text
		if (filterText) {
			const lower = filterText.toLowerCase();
			result = result.filter(c =>
				c.name.toLowerCase().includes(lower) ||
				c.category.toLowerCase().includes(lower)
			);
		}

		// Group by severity
		return {
			critical: result.filter(c => c.severity === 'drop' || c.severity === 'error'),
			warning: result.filter(c => c.severity === 'warn'),
			info: result.filter(c => c.severity === 'info'),
		};
	});

	function getSeverityIcon(severity: string) {
		switch (severity) {
			case 'drop':
			case 'error':
				return AlertTriangle;
			case 'warn':
				return AlertCircle;
			default:
				return Info;
		}
	}

	function getSeverityColor(severity: string): string {
		switch (severity) {
			case 'drop':
			case 'error':
				return OMNNIS_TOKENS.colors.neonRed;
			case 'warn':
				return OMNNIS_TOKENS.colors.neonGold;
			default:
				return OMNNIS_TOKENS.colors.neonCyan;
		}
	}

	function formatNumber(num: number): string {
		if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
		if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
		return num.toString();
	}

	function toggleExpand(name: string) {
		expandedCounter = expandedCounter === name ? null : name;
	}

	function isCriticalCounter(name: string): boolean {
		return CRITICAL_COUNTERS.some(c => name.includes(c) || c.includes(name));
	}
</script>

<div class="counter-inspector">
	<div class="inspector-header">
		<div class="header-left">
			<AlertTriangle size={16} color={OMNNIS_TOKENS.colors.neonOrange} />
			<h2>Counter Inspector</h2>
			<span class="device-label">{deviceName}</span>
		</div>
		<div class="delta-indicator">
			Δ Interval: {deltaInterval}s
		</div>
	</div>

	<div class="inspector-toolbar">
		<div class="filter-input">
			<Filter size={14} />
			<input
				type="text"
				placeholder="Filter counters..."
				bind:value={filterText}
			/>
		</div>
		<div class="severity-filters">
			<button
				class="sev-btn"
				class:active={selectedSeverity === null}
				onclick={() => selectedSeverity = null}
			>
				All
			</button>
			<button
				class="sev-btn critical"
				class:active={selectedSeverity === 'drop'}
				onclick={() => selectedSeverity = 'drop'}
			>
				Critical
			</button>
			<button
				class="sev-btn warning"
				class:active={selectedSeverity === 'warn'}
				onclick={() => selectedSeverity = 'warn'}
			>
				Warning
			</button>
			<button
				class="sev-btn info"
				class:active={selectedSeverity === 'info'}
				onclick={() => selectedSeverity = 'info'}
			>
				Info
			</button>
		</div>
		<label class="delta-toggle">
			<input type="checkbox" bind:checked={showOnlyDelta} />
			<span>Δ &gt; 0 only</span>
		</label>
		<button class="refresh-btn">
			<RefreshCw size={14} />
		</button>
	</div>

	<div class="counter-sections">
		<!-- Critical Section -->
		{#if filteredCounters().critical.length > 0}
			<div class="counter-section critical">
				<div class="section-header">
					<AlertTriangle size={14} />
					<span>CRITICAL COUNTERS (severity: drop/error)</span>
					<span class="section-count">{filteredCounters().critical.length}</span>
				</div>
				<div class="counter-list">
					{#each filteredCounters().critical as counter}
						<div
							class="counter-row"
							class:expanded={expandedCounter === counter.name}
							class:is-critical={isCriticalCounter(counter.name)}
						>
							<button class="counter-main" onclick={() => toggleExpand(counter.name)}>
								<span class="expand-icon">
									{#if expandedCounter === counter.name}
										<ChevronDown size={12} />
									{:else}
										<ChevronRight size={12} />
									{/if}
								</span>
								<span class="counter-name">{counter.name}</span>
								<span class="counter-delta" class:positive={counter.delta > 0}>
									Δ +{formatNumber(counter.delta)}
								</span>
								<span class="counter-rate">
									{counter.rate.toFixed(1)}/s
								</span>
								<span class="counter-total">
									Total: {formatNumber(counter.value)}
								</span>
							</button>
							{#if expandedCounter === counter.name}
								<div class="counter-explanation">
									<HelpCircle size={14} />
									<p>{COUNTER_EXPLANATIONS[counter.name] ?? 'No explanation available for this counter.'}</p>
								</div>
							{/if}
						</div>
					{/each}
				</div>
			</div>
		{/if}

		<!-- Warning Section -->
		{#if filteredCounters().warning.length > 0}
			<div class="counter-section warning">
				<div class="section-header">
					<AlertCircle size={14} />
					<span>WARNING COUNTERS (severity: warn)</span>
					<span class="section-count">{filteredCounters().warning.length}</span>
				</div>
				<div class="counter-list">
					{#each filteredCounters().warning as counter}
						<div
							class="counter-row"
							class:expanded={expandedCounter === counter.name}
						>
							<button class="counter-main" onclick={() => toggleExpand(counter.name)}>
								<span class="expand-icon">
									{#if expandedCounter === counter.name}
										<ChevronDown size={12} />
									{:else}
										<ChevronRight size={12} />
									{/if}
								</span>
								<span class="counter-name">{counter.name}</span>
								<span class="counter-delta" class:positive={counter.delta > 0}>
									Δ +{formatNumber(counter.delta)}
								</span>
								<span class="counter-rate">
									{counter.rate.toFixed(1)}/s
								</span>
								<span class="counter-total">
									Total: {formatNumber(counter.value)}
								</span>
							</button>
							{#if expandedCounter === counter.name}
								<div class="counter-explanation">
									<HelpCircle size={14} />
									<p>{COUNTER_EXPLANATIONS[counter.name] ?? 'No explanation available for this counter.'}</p>
								</div>
							{/if}
						</div>
					{/each}
				</div>
			</div>
		{/if}

		<!-- Info Section -->
		{#if filteredCounters().info.length > 0}
			<div class="counter-section info">
				<div class="section-header">
					<Info size={14} />
					<span>INFORMATIONAL (severity: info)</span>
					<span class="section-count">{filteredCounters().info.length}</span>
				</div>
				<div class="counter-list">
					{#each filteredCounters().info as counter}
						<div
							class="counter-row"
							class:expanded={expandedCounter === counter.name}
						>
							<button class="counter-main" onclick={() => toggleExpand(counter.name)}>
								<span class="expand-icon">
									{#if expandedCounter === counter.name}
										<ChevronDown size={12} />
									{:else}
										<ChevronRight size={12} />
									{/if}
								</span>
								<span class="counter-name">{counter.name}</span>
								<span class="counter-delta" class:positive={counter.delta > 0}>
									Δ +{formatNumber(counter.delta)}
								</span>
								<span class="counter-rate">
									{counter.rate.toFixed(1)}/s
								</span>
								<span class="counter-total">
									Total: {formatNumber(counter.value)}
								</span>
							</button>
							{#if expandedCounter === counter.name}
								<div class="counter-explanation">
									<HelpCircle size={14} />
									<p>{COUNTER_EXPLANATIONS[counter.name] ?? 'No explanation available for this counter.'}</p>
								</div>
							{/if}
						</div>
					{/each}
				</div>
			</div>
		{/if}

		{#if counters.length === 0}
			<div class="empty-state">
				<AlertTriangle size={32} />
				<p>No counter data available</p>
				<span class="empty-hint">Connect to a firewall to view global counters</span>
			</div>
		{:else if filteredCounters().critical.length === 0 && filteredCounters().warning.length === 0 && filteredCounters().info.length === 0}
			<div class="empty-state">
				<Info size={32} />
				<p>No counters match the current filters</p>
			</div>
		{/if}
	</div>
</div>

<style>
	.counter-inspector {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 12px;
		overflow: hidden;
	}

	.inspector-header {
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

	.device-label {
		padding: 0.125rem 0.5rem;
		background: rgba(0, 229, 255, 0.1);
		border-radius: 4px;
		font-size: 0.6875rem;
		color: #00E5FF;
		font-family: 'JetBrains Mono', monospace;
	}

	.delta-indicator {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.inspector-toolbar {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.1);
		border-bottom: 1px solid rgba(255, 255, 255, 0.03);
	}

	.filter-input {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex: 1;
		max-width: 200px;
		padding: 0.375rem 0.5rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.4);
	}

	.filter-input input {
		flex: 1;
		background: transparent;
		border: none;
		color: #fff;
		font-size: 0.75rem;
		outline: none;
	}

	.filter-input input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.severity-filters {
		display: flex;
		gap: 0.25rem;
	}

	.sev-btn {
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.625rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.sev-btn:hover { background: rgba(255, 255, 255, 0.08); }
	.sev-btn.active { border-color: currentColor; }
	.sev-btn.critical { color: #FF1744; }
	.sev-btn.critical.active { background: rgba(255, 23, 68, 0.1); }
	.sev-btn.warning { color: #FFD740; }
	.sev-btn.warning.active { background: rgba(255, 215, 64, 0.1); }
	.sev-btn.info { color: #00E5FF; }
	.sev-btn.info.active { background: rgba(0, 229, 255, 0.1); }

	.delta-toggle {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
	}

	.delta-toggle input {
		accent-color: #00E5FF;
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

	.counter-sections {
		flex: 1;
		overflow-y: auto;
		padding: 0.75rem;
	}

	.counter-section {
		margin-bottom: 1rem;
	}

	.section-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0;
		font-size: 0.6875rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
		margin-bottom: 0.5rem;
	}

	.counter-section.critical .section-header { color: #FF1744; }
	.counter-section.warning .section-header { color: #FFD740; }
	.counter-section.info .section-header { color: #00E5FF; }

	.section-count {
		margin-left: auto;
		padding: 0.125rem 0.375rem;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		font-size: 0.625rem;
	}

	.counter-list {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.counter-row {
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 6px;
		overflow: hidden;
		transition: all 0.15s ease;
	}

	.counter-row:hover {
		background: rgba(255, 255, 255, 0.04);
	}

	.counter-row.is-critical {
		border-left: 3px solid #FF1744;
	}

	.counter-main {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: none;
		color: #fff;
		font-size: 0.75rem;
		text-align: left;
		cursor: pointer;
	}

	.expand-icon {
		color: rgba(255, 255, 255, 0.4);
	}

	.counter-name {
		flex: 1;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.9);
	}

	.counter-delta {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		min-width: 70px;
	}

	.counter-delta.positive {
		color: #FF6E40;
	}

	.counter-rate {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		min-width: 60px;
	}

	.counter-total {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		min-width: 100px;
		text-align: right;
	}

	.counter-explanation {
		display: flex;
		gap: 0.5rem;
		padding: 0.75rem;
		background: rgba(0, 229, 255, 0.05);
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.counter-explanation :global(svg) {
		flex-shrink: 0;
		color: #00E5FF;
		margin-top: 0.125rem;
	}

	.counter-explanation p {
		margin: 0;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.7);
		line-height: 1.5;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		padding: 2rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.empty-state p {
		margin: 0;
		font-size: 0.875rem;
	}

	.empty-hint {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.3);
	}
</style>
