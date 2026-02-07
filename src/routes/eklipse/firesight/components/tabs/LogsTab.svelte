<script lang="ts">
	import { fade } from 'svelte/transition';
	import { Search, Filter, Download, RefreshCw, AlertTriangle, Info, AlertCircle, XCircle, ChevronDown, Clock } from 'lucide-svelte';

	// Props
	interface Props {
		logs: LogEntry[];
		onRefresh?: () => void;
	}

	interface LogEntry {
		timestamp: string;
		level: 'debug' | 'info' | 'warn' | 'error';
		source: string;
		message: string;
		details?: Record<string, unknown>;
	}

	let { logs, onRefresh }: Props = $props();

	// State
	let searchQuery = $state('');
	let levelFilter = $state<'all' | 'debug' | 'info' | 'warn' | 'error'>('all');
	let sourceFilter = $state<string>('all');
	let autoScroll = $state(true);
	let expandedLogs = $state<Set<number>>(new Set());

	// Get unique sources
	let sources = $derived(() => {
		const srcs = new Set(logs.map(l => l.source));
		return ['all', ...Array.from(srcs).sort()];
	});

	// Filtered logs
	let filteredLogs = $derived(() => {
		let result = [...logs];

		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			result = result.filter(l =>
				l.message.toLowerCase().includes(query) ||
				l.source.toLowerCase().includes(query)
			);
		}

		if (levelFilter !== 'all') {
			result = result.filter(l => l.level === levelFilter);
		}

		if (sourceFilter !== 'all') {
			result = result.filter(l => l.source === sourceFilter);
		}

		return result;
	});

	// Level counts
	let levelCounts = $derived(() => {
		return {
			debug: logs.filter(l => l.level === 'debug').length,
			info: logs.filter(l => l.level === 'info').length,
			warn: logs.filter(l => l.level === 'warn').length,
			error: logs.filter(l => l.level === 'error').length,
		};
	});

	function getLevelColor(level: string): string {
		switch (level) {
			case 'error': return '#ff3366';
			case 'warn': return '#ffa502';
			case 'info': return '#00f0ff';
			default: return 'rgba(255,255,255,0.4)';
		}
	}

	function getLevelIcon(level: string) {
		switch (level) {
			case 'error': return XCircle;
			case 'warn': return AlertTriangle;
			case 'info': return Info;
			default: return Info;
		}
	}

	function formatTimestamp(ts: string): string {
		const date = new Date(ts);
		return date.toLocaleTimeString('en-US', {
			hour12: false,
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit',
			fractionalSecondDigits: 3
		});
	}

	function toggleExpand(index: number) {
		const newSet = new Set(expandedLogs);
		if (newSet.has(index)) {
			newSet.delete(index);
		} else {
			newSet.add(index);
		}
		expandedLogs = newSet;
	}

	function exportLogs() {
		const data = filteredLogs().map(l => ({
			timestamp: l.timestamp,
			level: l.level,
			source: l.source,
			message: l.message
		}));

		const json = JSON.stringify(data, null, 2);
		const blob = new Blob([json], { type: 'application/json' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = `firesight_logs_${new Date().toISOString().split('T')[0]}.json`;
		a.click();
		URL.revokeObjectURL(url);
	}

	function clearFilters() {
		searchQuery = '';
		levelFilter = 'all';
		sourceFilter = 'all';
	}
</script>

<div class="logs-tab" transition:fade={{ duration: 150 }}>
	<!-- Level Stats -->
	<div class="level-stats">
		<button
			class="level-pill"
			class:active={levelFilter === 'all'}
			onclick={() => levelFilter = 'all'}
		>
			<span class="level-label">All</span>
			<span class="level-count">{logs.length}</span>
		</button>
		<button
			class="level-pill error"
			class:active={levelFilter === 'error'}
			onclick={() => levelFilter = 'error'}
		>
			<XCircle size={12} />
			<span class="level-count">{levelCounts().error}</span>
		</button>
		<button
			class="level-pill warn"
			class:active={levelFilter === 'warn'}
			onclick={() => levelFilter = 'warn'}
		>
			<AlertTriangle size={12} />
			<span class="level-count">{levelCounts().warn}</span>
		</button>
		<button
			class="level-pill info"
			class:active={levelFilter === 'info'}
			onclick={() => levelFilter = 'info'}
		>
			<Info size={12} />
			<span class="level-count">{levelCounts().info}</span>
		</button>
		<button
			class="level-pill debug"
			class:active={levelFilter === 'debug'}
			onclick={() => levelFilter = 'debug'}
		>
			<span class="level-label">DBG</span>
			<span class="level-count">{levelCounts().debug}</span>
		</button>
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<div class="search-box">
			<Search size={16} />
			<input
				type="text"
				placeholder="Search logs..."
				bind:value={searchQuery}
			/>
		</div>

		<select bind:value={sourceFilter}>
			{#each sources() as src}
				<option value={src}>{src === 'all' ? 'All Sources' : src}</option>
			{/each}
		</select>

		<button class="tool-btn" onclick={clearFilters} title="Clear Filters">
			<Filter size={16} />
		</button>

		<div class="toolbar-spacer"></div>

		<label class="auto-scroll-toggle">
			<input type="checkbox" bind:checked={autoScroll} />
			<span>Auto-scroll</span>
		</label>

		<button class="tool-btn" onclick={exportLogs} title="Export Logs">
			<Download size={16} />
		</button>

		{#if onRefresh}
			<button class="tool-btn" onclick={onRefresh} title="Refresh">
				<RefreshCw size={16} />
			</button>
		{/if}
	</div>

	<!-- Log Viewer -->
	<div class="log-viewer" class:auto-scroll={autoScroll}>
		{#if filteredLogs().length === 0}
			<div class="empty-state">
				<Clock size={32} />
				<span>No logs match your filters</span>
			</div>
		{:else}
			{#each filteredLogs() as log, index (index)}
				{@const LevelIcon = getLevelIcon(log.level)}
				<div
					class="log-entry"
					class:expanded={expandedLogs.has(index)}
					style="--level-color: {getLevelColor(log.level)}"
					transition:fade={{ duration: 100 }}
				>
					<div class="log-main" onclick={() => log.details && toggleExpand(index)}>
						<span class="log-timestamp">{formatTimestamp(log.timestamp)}</span>
						<span class="log-level">
							<LevelIcon size={12} />
						</span>
						<span class="log-source">[{log.source}]</span>
						<span class="log-message">{log.message}</span>
						{#if log.details}
							<button class="expand-btn" class:expanded={expandedLogs.has(index)}>
								<ChevronDown size={14} />
							</button>
						{/if}
					</div>
					{#if log.details && expandedLogs.has(index)}
						<div class="log-details" transition:fade={{ duration: 100 }}>
							<pre>{JSON.stringify(log.details, null, 2)}</pre>
						</div>
					{/if}
				</div>
			{/each}
		{/if}
	</div>

	<!-- Footer -->
	<div class="footer">
		<span>Showing {filteredLogs().length} of {logs.length} entries</span>
		{#if searchQuery || levelFilter !== 'all' || sourceFilter !== 'all'}
			<button class="clear-btn" onclick={clearFilters}>Clear filters</button>
		{/if}
	</div>
</div>

<style>
	.logs-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 0.75rem;
	}

	/* Level Stats */
	.level-stats {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.level-pill {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 100px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.level-pill:hover {
		background: rgba(255, 255, 255, 0.08);
	}

	.level-pill.active {
		background: rgba(255, 255, 255, 0.1);
		border-color: rgba(255, 255, 255, 0.2);
		color: #fff;
	}

	.level-pill.error { color: #ff3366; }
	.level-pill.error.active { background: rgba(255, 51, 102, 0.1); border-color: rgba(255, 51, 102, 0.3); }

	.level-pill.warn { color: #ffa502; }
	.level-pill.warn.active { background: rgba(255, 165, 2, 0.1); border-color: rgba(255, 165, 2, 0.3); }

	.level-pill.info { color: #00f0ff; }
	.level-pill.info.active { background: rgba(0, 240, 255, 0.1); border-color: rgba(0, 240, 255, 0.3); }

	.level-pill.debug { color: rgba(255, 255, 255, 0.4); }

	.level-count {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
	}

	/* Toolbar */
	.toolbar {
		display: flex;
		gap: 0.5rem;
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

	.search-box input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.toolbar select {
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.8125rem;
		cursor: pointer;
	}

	.tool-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.tool-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.toolbar-spacer {
		flex: 1;
	}

	.auto-scroll-toggle {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
	}

	.auto-scroll-toggle input {
		accent-color: #00f0ff;
	}

	/* Log Viewer */
	.log-viewer {
		flex: 1;
		display: flex;
		flex-direction: column;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 8px;
		overflow-y: auto;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
	}

	.log-viewer.auto-scroll {
		scroll-behavior: smooth;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		height: 100%;
		color: rgba(255, 255, 255, 0.3);
	}

	.log-entry {
		border-bottom: 1px solid rgba(100, 116, 139, 0.1);
		border-left: 2px solid var(--level-color);
	}

	.log-entry:last-child {
		border-bottom: none;
	}

	.log-main {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		cursor: default;
	}

	.log-entry:has(.expand-btn) .log-main {
		cursor: pointer;
	}

	.log-entry:has(.expand-btn) .log-main:hover {
		background: rgba(255, 255, 255, 0.02);
	}

	.log-timestamp {
		color: rgba(255, 255, 255, 0.4);
		white-space: nowrap;
	}

	.log-level {
		display: flex;
		align-items: center;
		color: var(--level-color);
	}

	.log-source {
		color: #8a2be2;
		white-space: nowrap;
	}

	.log-message {
		flex: 1;
		color: rgba(255, 255, 255, 0.8);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.log-entry.expanded .log-message {
		white-space: normal;
	}

	.expand-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: none;
		border: none;
		color: rgba(255, 255, 255, 0.3);
		cursor: pointer;
		transition: transform 0.2s ease;
	}

	.expand-btn.expanded {
		transform: rotate(180deg);
	}

	.log-details {
		padding: 0.5rem 0.75rem 0.75rem 1.5rem;
		background: rgba(0, 0, 0, 0.2);
	}

	.log-details pre {
		margin: 0;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.6);
		white-space: pre-wrap;
		word-break: break-all;
	}

	/* Footer */
	.footer {
		display: flex;
		justify-content: space-between;
		align-items: center;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.clear-btn {
		background: none;
		border: none;
		color: #00f0ff;
		font-size: 0.75rem;
		cursor: pointer;
		text-decoration: underline;
	}

	.clear-btn:hover {
		color: #fff;
	}
</style>
