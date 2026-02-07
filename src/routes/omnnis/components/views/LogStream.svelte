<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { OMNNIS_TOKENS } from '$lib/types/omnnis';
	import { highlightPanOsOutput, analyzeSeverity } from '$lib/utils/panos-syntax';
	import {
		ScrollText,
		Filter,
		Play,
		Pause,
		Trash2,
		Download,
		AlertTriangle,
		Shield,
		Activity,
		Settings,
		ChevronDown
	} from 'lucide-svelte';

	type LogType = 'traffic' | 'threat' | 'system' | 'config' | 'auth' | 'gp';

	interface LogEntry {
		id: string;
		timestamp: string;
		type: LogType;
		severity: 'critical' | 'high' | 'medium' | 'low' | 'informational';
		deviceId: string;
		message: string;
		fields: Record<string, string>;
	}

	interface Props {
		deviceFilter?: string;
	}

	let { deviceFilter }: Props = $props();

	// State
	let logs = $state<LogEntry[]>([]);
	let filterText = $state('');
	let selectedTypes = $state<Set<LogType>>(new Set(['traffic', 'threat', 'system', 'config']));
	let selectedSeverities = $state<Set<string>>(new Set(['critical', 'high', 'medium', 'low', 'informational']));
	let isLive = $state(true);
	let autoScroll = $state(true);
	let logContainerRef: HTMLDivElement;

	// Log type configuration
	const LOG_TYPES: { type: LogType; label: string; icon: typeof Activity; color: string }[] = [
		{ type: 'traffic', label: 'Traffic', icon: Activity, color: OMNNIS_TOKENS.colors.neonCyan },
		{ type: 'threat', label: 'Threat', icon: Shield, color: OMNNIS_TOKENS.colors.neonRed },
		{ type: 'system', label: 'System', icon: Settings, color: OMNNIS_TOKENS.colors.neonViolet },
		{ type: 'config', label: 'Config', icon: Settings, color: OMNNIS_TOKENS.colors.neonGold },
	];

	// Severity colors
	function getSeverityColor(severity: string): string {
		switch (severity) {
			case 'critical': return OMNNIS_TOKENS.colors.neonRed;
			case 'high': return OMNNIS_TOKENS.colors.neonOrange;
			case 'medium': return OMNNIS_TOKENS.colors.neonGold;
			case 'low': return OMNNIS_TOKENS.colors.neonCyan;
			default: return 'rgba(255, 255, 255, 0.5)';
		}
	}

	// Generate mock log entry
	function generateMockLog(): LogEntry {
		const types: LogType[] = ['traffic', 'threat', 'system', 'config'];
		const severities = ['critical', 'high', 'medium', 'low', 'informational'] as const;
		const type = types[Math.floor(Math.random() * types.length)];
		const severity = severities[Math.floor(Math.random() * severities.length)];

		const messages: Record<LogType, string[]> = {
			traffic: [
				'Session allowed: 10.0.0.15 → 203.0.113.50:443 (ssl) Rule: Allow-Outbound',
				'Session denied: 192.168.1.100 → 10.5.0.25:22 (ssh) Rule: Deny-Internal-SSH',
				'Session end: 10.0.0.22 → 8.8.8.8:53 (dns) Bytes: 1.2KB Duration: 0.5s',
			],
			threat: [
				'Threat detected: Spyware (ID:18432) Src:192.168.1.50 Action:reset-both',
				'Vulnerability exploit blocked: CVE-2024-1234 Src:external Action:drop',
				'Suspicious file detected: WildFire verdict=malware SHA256:abc123...',
			],
			system: [
				'Configuration committed by admin user "astovall"',
				'HA state transition: passive → active (peer unreachable)',
				'Interface ethernet1/1 link state changed to UP',
				'High CPU utilization detected on dataplane (85%)',
				'Packet buffer protection activated - blocking IPs',
			],
			config: [
				'Security rule "Allow-Web" modified by admin "astovall"',
				'Address object "Server-Farm" created',
				'NAT rule "Outbound-PAT" disabled',
			],
			auth: [
				'User login successful: astovall from 10.0.0.5',
				'User login failed: unknown from 192.168.1.100',
			],
			gp: [
				'GlobalProtect user connected: jsmith from 203.0.113.100',
				'GlobalProtect tunnel established: 10.200.0.50',
			],
		};

		return {
			id: crypto.randomUUID(),
			timestamp: new Date().toISOString(),
			type,
			severity,
			deviceId: 'PA-5260-1',
			message: messages[type][Math.floor(Math.random() * messages[type].length)],
			fields: {
				src: '10.0.0.' + Math.floor(Math.random() * 255),
				dst: '203.0.113.' + Math.floor(Math.random() * 255),
				app: ['ssl', 'dns', 'ssh', 'http'][Math.floor(Math.random() * 4)],
				rule: ['Allow-Outbound', 'Deny-Internal', 'Allow-Web'][Math.floor(Math.random() * 3)],
			},
		};
	}

	// Filter logs
	let filteredLogs = $derived(() => {
		let result = logs;

		// Filter by type
		result = result.filter(log => selectedTypes.has(log.type));

		// Filter by severity
		result = result.filter(log => selectedSeverities.has(log.severity));

		// Filter by text
		if (filterText) {
			const lower = filterText.toLowerCase();
			result = result.filter(log =>
				log.message.toLowerCase().includes(lower) ||
				Object.values(log.fields).some(v => v.toLowerCase().includes(lower))
			);
		}

		// Filter by device
		if (deviceFilter) {
			result = result.filter(log => log.deviceId === deviceFilter);
		}

		return result;
	});

	// Rate indicator
	let logRate = $state(0);
	let rateClass = $derived(() => {
		if (logRate > 50) return 'high';
		if (logRate > 20) return 'medium';
		return 'normal';
	});

	// Toggle type filter
	function toggleType(type: LogType) {
		const newSet = new Set(selectedTypes);
		if (newSet.has(type)) {
			newSet.delete(type);
		} else {
			newSet.add(type);
		}
		selectedTypes = newSet;
	}

	// Toggle severity filter
	function toggleSeverity(severity: string) {
		const newSet = new Set(selectedSeverities);
		if (newSet.has(severity)) {
			newSet.delete(severity);
		} else {
			newSet.add(severity);
		}
		selectedSeverities = newSet;
	}

	// Handle scroll
	function handleScroll() {
		if (logContainerRef) {
			const { scrollTop, scrollHeight, clientHeight } = logContainerRef;
			autoScroll = scrollHeight - scrollTop - clientHeight < 50;
		}
	}

	// Resume auto-scroll
	function resumeAutoScroll() {
		autoScroll = true;
		if (logContainerRef) {
			logContainerRef.scrollTop = logContainerRef.scrollHeight;
		}
	}

	// Clear logs
	function clearLogs() {
		logs = [];
	}

	// Export logs
	function exportLogs() {
		const data = filteredLogs().map(log =>
			`${log.timestamp} [${log.type.toUpperCase()}] [${log.severity}] ${log.message}`
		).join('\n');
		const blob = new Blob([data], { type: 'text/plain' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = `omnnis-logs-${new Date().toISOString()}.txt`;
		a.click();
		URL.revokeObjectURL(url);
	}

	// Format timestamp
	function formatTime(ts: string): string {
		return new Date(ts).toLocaleTimeString('en-US', {
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit',
			fractionalSecondDigits: 3
		});
	}

	// Simulate log stream
	onMount(() => {
		// Add initial logs
		for (let i = 0; i < 20; i++) {
			logs.push(generateMockLog());
		}

		// Stream new logs
		const interval = setInterval(() => {
			if (isLive) {
				const newLog = generateMockLog();
				logs = [...logs.slice(-499), newLog];
				logRate = Math.floor(Math.random() * 30) + 10;

				if (autoScroll && logContainerRef) {
					tick().then(() => {
						logContainerRef.scrollTop = logContainerRef.scrollHeight;
					});
				}
			}
		}, 500 + Math.random() * 1000);

		return () => clearInterval(interval);
	});
</script>

<div class="log-stream">
	<div class="stream-header">
		<div class="header-left">
			<ScrollText size={16} color={OMNNIS_TOKENS.colors.neonGreen} />
			<h2>Log Stream</h2>
			<div class="rate-indicator {rateClass()}">
				{logRate}/s
			</div>
		</div>
		<div class="header-controls">
			<button
				class="control-btn"
				class:active={isLive}
				onclick={() => isLive = !isLive}
				title={isLive ? 'Pause' : 'Resume'}
			>
				{#if isLive}
					<Pause size={14} />
				{:else}
					<Play size={14} />
				{/if}
			</button>
			<button class="control-btn" onclick={clearLogs} title="Clear">
				<Trash2 size={14} />
			</button>
			<button class="control-btn" onclick={exportLogs} title="Export">
				<Download size={14} />
			</button>
		</div>
	</div>

	<div class="stream-toolbar">
		<div class="filter-input">
			<Filter size={14} />
			<input
				type="text"
				placeholder="Filter: src:10.0.0.1 AND severity:critical"
				bind:value={filterText}
			/>
		</div>
		<div class="type-filters">
			{#each LOG_TYPES as lt}
				<button
					class="type-btn"
					class:active={selectedTypes.has(lt.type)}
					style="--type-color: {lt.color}"
					onclick={() => toggleType(lt.type)}
				>
					<svelte:component this={lt.icon} size={12} />
					{lt.label}
				</button>
			{/each}
		</div>
	</div>

	<div
		class="log-container"
		bind:this={logContainerRef}
		onscroll={handleScroll}
	>
		{#each filteredLogs() as log (log.id)}
			<div class="log-entry {log.type}" style="--severity-color: {getSeverityColor(log.severity)}">
				<span class="log-time">{formatTime(log.timestamp)}</span>
				<span class="log-type">{log.type.toUpperCase()}</span>
				<span class="log-severity">{log.severity}</span>
				<span class="log-message">{@html highlightPanOsOutput(log.message)}</span>
			</div>
		{/each}

		{#if filteredLogs().length === 0}
			<div class="empty-state">
				<ScrollText size={32} />
				<p>No logs match the current filters</p>
			</div>
		{/if}
	</div>

	{#if !autoScroll}
		<button class="resume-btn" onclick={resumeAutoScroll}>
			<ChevronDown size={14} />
			Resume live stream
		</button>
	{/if}
</div>

<style>
	.log-stream {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 12px;
		overflow: hidden;
		position: relative;
	}

	.stream-header {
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

	.rate-indicator {
		padding: 0.125rem 0.5rem;
		border-radius: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.625rem;
		font-weight: 600;
	}

	.rate-indicator.normal {
		background: rgba(0, 230, 118, 0.1);
		color: #00E676;
	}

	.rate-indicator.medium {
		background: rgba(255, 215, 64, 0.1);
		color: #FFD740;
	}

	.rate-indicator.high {
		background: rgba(255, 23, 68, 0.1);
		color: #FF1744;
		animation: pulse 1s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.header-controls {
		display: flex;
		gap: 0.375rem;
	}

	.control-btn {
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

	.control-btn:hover {
		background: rgba(255, 255, 255, 0.08);
		color: #fff;
	}

	.control-btn.active {
		background: rgba(0, 230, 118, 0.1);
		border-color: rgba(0, 230, 118, 0.3);
		color: #00E676;
	}

	.stream-toolbar {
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
		max-width: 400px;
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

	.type-filters {
		display: flex;
		gap: 0.25rem;
	}

	.type-btn {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.625rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.type-btn:hover {
		background: rgba(255, 255, 255, 0.08);
	}

	.type-btn.active {
		background: color-mix(in srgb, var(--type-color) 10%, transparent);
		border-color: color-mix(in srgb, var(--type-color) 30%, transparent);
		color: var(--type-color);
	}

	.log-container {
		flex: 1;
		overflow-y: auto;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		line-height: 1.6;
	}

	.log-entry {
		display: flex;
		gap: 0.75rem;
		padding: 0.375rem 1rem;
		border-left: 2px solid var(--severity-color);
		transition: background 0.1s ease;
	}

	.log-entry:hover {
		background: rgba(255, 255, 255, 0.02);
	}

	.log-entry.threat {
		background: rgba(255, 23, 68, 0.03);
	}

	.log-time {
		color: rgba(255, 255, 255, 0.4);
		white-space: nowrap;
	}

	.log-type {
		color: var(--severity-color);
		font-weight: 600;
		width: 60px;
	}

	.log-severity {
		color: var(--severity-color);
		width: 80px;
		text-transform: uppercase;
		font-size: 0.5rem;
	}

	.log-message {
		flex: 1;
		color: rgba(255, 255, 255, 0.8);
		word-break: break-word;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.75rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.empty-state p {
		margin: 0;
		font-size: 0.875rem;
	}

	.resume-btn {
		position: absolute;
		bottom: 1rem;
		left: 50%;
		transform: translateX(-50%);
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 229, 255, 0.9);
		border: none;
		border-radius: 100px;
		color: #000;
		font-size: 0.75rem;
		font-weight: 600;
		cursor: pointer;
		box-shadow: 0 4px 12px rgba(0, 229, 255, 0.3);
		transition: all 0.15s ease;
	}

	.resume-btn:hover {
		background: #00E5FF;
		transform: translateX(-50%) translateY(-2px);
	}
</style>
