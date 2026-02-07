<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import {
		AlertCircle, AlertTriangle, Info, CheckCircle, Terminal,
		Cpu, Zap, Server, Filter, Search, X
	} from 'lucide-svelte';

	// Types
	interface LogEntry {
		id: string;
		timestamp: Date;
		severity: 'info' | 'advisory' | 'warning' | 'critical' | 'emergency' | 'resolved';
		source: 'api' | 'ssh' | 'prediction' | 'system' | 'ha' | 'threat';
		message: string;
		details?: string;
		rawOutput?: string;
		relatedMetric?: string;
	}

	// Props
	interface Props {
		entries?: LogEntry[];
		maxVisible?: number;
		autoScroll?: boolean;
	}

	let { entries = [], maxVisible = 500, autoScroll = true }: Props = $props();

	// State
	let scrollContainer: HTMLDivElement;
	let isHovered = $state(false);
	let shouldAutoScroll = $state(true);
	let searchQuery = $state('');
	let activeFilter = $state<string | null>(null);
	let expandedEntryId = $state<string | null>(null);

	// Computed
	let filteredEntries = $derived(() => {
		let result = entries;

		// Apply source filter
		if (activeFilter) {
			result = result.filter(e => e.source === activeFilter);
		}

		// Apply search
		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			result = result.filter(e =>
				e.message.toLowerCase().includes(query) ||
				(e.details && e.details.toLowerCase().includes(query))
			);
		}

		return result.slice(0, maxVisible);
	});

	// Buffer status
	let bufferStatus = $derived({
		current: entries.length,
		max: maxVisible,
		percentage: Math.min((entries.length / maxVisible) * 100, 100)
	});

	// Auto-scroll effect
	$effect(() => {
		if (shouldAutoScroll && !isHovered && scrollContainer) {
			scrollContainer.scrollTop = scrollContainer.scrollHeight;
		}
	});

	// Severity icon & color mapping
	function getSeverityIcon(severity: string) {
		switch (severity) {
			case 'critical':
			case 'emergency':
				return AlertCircle;
			case 'warning':
				return AlertTriangle;
			case 'advisory':
				return Zap;
			case 'resolved':
				return CheckCircle;
			default:
				return Info;
		}
	}

	function getSeverityColor(severity: string): string {
		switch (severity) {
			case 'critical': return '#ff3366';
			case 'emergency': return '#ff0000';
			case 'warning': return '#ff8800';
			case 'advisory': return '#ffaa00';
			case 'resolved': return '#00ff88';
			default: return '#00c8ff';
		}
	}

	function getSourceIcon(source: string) {
		switch (source) {
			case 'api': return Server;
			case 'ssh': return Terminal;
			case 'prediction': return Zap;
			case 'ha': return Server;
			case 'threat': return AlertTriangle;
			default: return Cpu;
		}
	}

	function formatTime(date: Date): string {
		return date.toLocaleTimeString('en-US', { hour12: false });
	}

	function toggleFilter(source: string) {
		activeFilter = activeFilter === source ? null : source;
	}

	function toggleExpand(id: string) {
		expandedEntryId = expandedEntryId === id ? null : id;
	}
</script>

<div class="log-stream">
	<!-- Header with filters -->
	<div class="stream-header">
		<div class="header-title">
			<Terminal size={18} />
			<span>Log Stream</span>
		</div>

		<div class="header-filters">
			<button
				class="filter-btn"
				class:active={activeFilter === null}
				onclick={() => activeFilter = null}
			>
				All
			</button>
			<button
				class="filter-btn"
				class:active={activeFilter === 'api'}
				onclick={() => toggleFilter('api')}
			>
				API
			</button>
			<button
				class="filter-btn"
				class:active={activeFilter === 'ssh'}
				onclick={() => toggleFilter('ssh')}
			>
				SSH
			</button>
			<button
				class="filter-btn"
				class:active={activeFilter === 'prediction'}
				onclick={() => toggleFilter('prediction')}
			>
				Predictions
			</button>
		</div>

		<div class="search-box">
			<Search size={14} />
			<input
				type="text"
				placeholder="Filter logs..."
				bind:value={searchQuery}
			/>
			{#if searchQuery}
				<button class="clear-search" onclick={() => searchQuery = ''}>
					<X size={12} />
				</button>
			{/if}
		</div>
	</div>

	<!-- Log entries -->
	<div
		class="stream-content"
		bind:this={scrollContainer}
		onmouseenter={() => isHovered = true}
		onmouseleave={() => isHovered = false}
	>
		{#each filteredEntries() as entry (entry.id)}
			<div
				class="log-entry severity-{entry.severity}"
				class:expanded={expandedEntryId === entry.id}
				transition:fly={{ y: 20, duration: 200 }}
			>
				<button class="entry-main" onclick={() => toggleExpand(entry.id)}>
					<span class="entry-time">{formatTime(entry.timestamp)}</span>

					<span class="entry-severity" style="color: {getSeverityColor(entry.severity)}">
						<svelte:component this={getSeverityIcon(entry.severity)} size={14} />
					</span>

					<span class="entry-source">
						<svelte:component this={getSourceIcon(entry.source)} size={12} />
						{entry.source.toUpperCase()}
					</span>

					<span class="entry-message">{entry.message}</span>
				</button>

				{#if expandedEntryId === entry.id && (entry.details || entry.rawOutput)}
					<div class="entry-details" transition:fly={{ y: -10, duration: 150 }}>
						{#if entry.details}
							<div class="details-section">
								<span class="details-label">Details:</span>
								<span class="details-content">{entry.details}</span>
							</div>
						{/if}
						{#if entry.rawOutput}
							<div class="raw-output">
								<pre>{entry.rawOutput}</pre>
							</div>
						{/if}
						{#if entry.relatedMetric}
							<div class="related-metric">
								<span class="metric-label">Related Metric:</span>
								<span class="metric-value">{entry.relatedMetric}</span>
							</div>
						{/if}
					</div>
				{/if}
			</div>
		{/each}

		{#if filteredEntries().length === 0}
			<div class="no-logs">
				<Info size={24} />
				<span>No log entries</span>
			</div>
		{/if}
	</div>

	<!-- Buffer progress bar -->
	<div class="buffer-indicator">
		<div class="buffer-bar">
			<div
				class="buffer-fill"
				style="width: {bufferStatus.percentage}%"
			></div>
		</div>
		<span class="buffer-text">
			{bufferStatus.current}/{bufferStatus.max}
		</span>
		{#if bufferStatus.percentage >= 100}
			<span class="loop-indicator">LOOP</span>
		{/if}
	</div>
</div>

<style>
	.log-stream {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.15);
		border-radius: 16px;
		overflow: hidden;
	}

	/* Header */
	.stream-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.75rem 1rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
		flex-wrap: wrap;
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #00ff88;
		font-weight: 600;
		font-size: 0.875rem;
	}

	.header-filters {
		display: flex;
		gap: 0.25rem;
	}

	.filter-btn {
		padding: 0.25rem 0.625rem;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.625rem;
		font-weight: 600;
		text-transform: uppercase;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.filter-btn:hover {
		border-color: rgba(255, 255, 255, 0.4);
		color: white;
	}

	.filter-btn.active {
		background: rgba(0, 255, 136, 0.15);
		border-color: #00ff88;
		color: #00ff88;
	}

	.search-box {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.375rem 0.625rem;
		background: rgba(0, 0, 0, 0.2);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		margin-left: auto;
	}

	.search-box input {
		background: transparent;
		border: none;
		color: white;
		font-size: 0.75rem;
		width: 120px;
		outline: none;
	}

	.search-box input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.clear-search {
		display: flex;
		align-items: center;
		justify-content: center;
		background: transparent;
		border: none;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		padding: 2px;
	}

	.clear-search:hover {
		color: #ff3366;
	}

	/* Content */
	.stream-content {
		flex: 1;
		overflow-y: auto;
		padding: 0.5rem;
		font-family: 'JetBrains Mono', monospace;
	}

	.stream-content::-webkit-scrollbar {
		width: 6px;
	}

	.stream-content::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
	}

	.stream-content::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 3px;
	}

	/* Log entries */
	.log-entry {
		margin-bottom: 2px;
		border-radius: 4px;
		overflow: hidden;
	}

	.entry-main {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.375rem 0.5rem;
		background: rgba(255, 255, 255, 0.02);
		border: none;
		border-left: 2px solid transparent;
		cursor: pointer;
		text-align: left;
		transition: all 0.15s ease;
	}

	.entry-main:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.log-entry.severity-critical .entry-main,
	.log-entry.severity-emergency .entry-main {
		border-left-color: #ff3366;
		background: rgba(255, 51, 102, 0.05);
	}

	.log-entry.severity-warning .entry-main {
		border-left-color: #ff8800;
		background: rgba(255, 136, 0, 0.03);
	}

	.log-entry.severity-advisory .entry-main {
		border-left-color: #ffaa00;
	}

	.log-entry.severity-resolved .entry-main {
		border-left-color: #00ff88;
	}

	.log-entry.severity-info .entry-main {
		border-left-color: #00c8ff;
	}

	.entry-time {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		min-width: 60px;
	}

	.entry-severity {
		display: flex;
		align-items: center;
	}

	.entry-source {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
		min-width: 50px;
	}

	.entry-message {
		flex: 1;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.8);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	/* Entry details */
	.entry-details {
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.details-section {
		margin-bottom: 0.5rem;
	}

	.details-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.details-content {
		display: block;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
		margin-top: 0.25rem;
	}

	.raw-output {
		margin-top: 0.5rem;
	}

	.raw-output pre {
		margin: 0;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 4px;
		font-size: 0.625rem;
		color: #00ff88;
		overflow-x: auto;
		white-space: pre-wrap;
		word-break: break-all;
	}

	.related-metric {
		margin-top: 0.5rem;
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.metric-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.metric-value {
		font-size: 0.75rem;
		color: #00c8ff;
	}

	.no-logs {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 2rem;
		color: rgba(255, 255, 255, 0.3);
	}

	/* Buffer indicator */
	.buffer-indicator {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 1rem;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
	}

	.buffer-bar {
		flex: 1;
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: hidden;
	}

	.buffer-fill {
		height: 100%;
		background: linear-gradient(90deg, #00ff88, #00c8ff);
		transition: width 0.3s ease;
	}

	.buffer-text {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		font-family: 'JetBrains Mono', monospace;
	}

	.loop-indicator {
		padding: 0.125rem 0.375rem;
		background: rgba(0, 255, 136, 0.2);
		border-radius: 3px;
		font-size: 0.5rem;
		font-weight: 700;
		color: #00ff88;
		animation: pulse 1s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}
</style>
