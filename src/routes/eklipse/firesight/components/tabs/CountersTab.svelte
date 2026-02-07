<script lang="ts">
	import { fade } from 'svelte/transition';
	import type { CounterMetric, CounterSeverity } from '$lib/types/firesight';
	import { Search, Filter, Download, AlertTriangle, Info, AlertCircle, XCircle } from 'lucide-svelte';

	// Props
	interface Props {
		counters: CounterMetric[];
		onRefresh?: () => void;
	}

	let { counters, onRefresh }: Props = $props();

	// State
	let searchQuery = $state('');
	let severityFilter = $state<CounterSeverity | 'all'>('all');
	let categoryFilter = $state<string>('all');
	let sortBy = $state<'value' | 'name' | 'severity'>('value');
	let sortDesc = $state(true);

	// Get unique categories
	let categories = $derived(() => {
		const cats = new Set(counters.map(c => c.category));
		return ['all', ...Array.from(cats).sort()];
	});

	// Filtered and sorted counters
	let filteredCounters = $derived(() => {
		let result = [...counters];

		// Search filter
		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			result = result.filter(c =>
				c.name.toLowerCase().includes(query) ||
				c.category.toLowerCase().includes(query) ||
				c.description?.toLowerCase().includes(query)
			);
		}

		// Severity filter
		if (severityFilter !== 'all') {
			result = result.filter(c => c.severity === severityFilter);
		}

		// Category filter
		if (categoryFilter !== 'all') {
			result = result.filter(c => c.category === categoryFilter);
		}

		// Sort
		result.sort((a, b) => {
			let cmp = 0;
			if (sortBy === 'value') {
				cmp = a.value - b.value;
			} else if (sortBy === 'name') {
				cmp = a.name.localeCompare(b.name);
			} else if (sortBy === 'severity') {
				const severityOrder = { drop: 4, error: 3, discard: 2, warning: 1, info: 0 };
				cmp = severityOrder[a.severity] - severityOrder[b.severity];
			}
			return sortDesc ? -cmp : cmp;
		});

		return result;
	});

	// Counter stats
	let stats = $derived(() => {
		return {
			total: counters.length,
			drops: counters.filter(c => c.severity === 'drop').length,
			errors: counters.filter(c => c.severity === 'error').length,
			discards: counters.filter(c => c.severity === 'discard').length,
			warnings: counters.filter(c => c.severity === 'warning').length,
		};
	});

	// Severity colors and icons
	function getSeverityColor(severity: CounterSeverity): string {
		switch (severity) {
			case 'drop': return '#ff3366';
			case 'error': return '#ff0000';
			case 'discard': return '#ff6b35';
			case 'warning': return '#ffa502';
			default: return '#00f0ff';
		}
	}

	function getSeverityIcon(severity: CounterSeverity) {
		switch (severity) {
			case 'drop': return XCircle;
			case 'error': return AlertCircle;
			case 'discard': return AlertTriangle;
			case 'warning': return AlertTriangle;
			default: return Info;
		}
	}

	function formatValue(value: number): string {
		if (value >= 1000000) return `${(value / 1000000).toFixed(2)}M`;
		if (value >= 1000) return `${(value / 1000).toFixed(2)}K`;
		return value.toLocaleString();
	}

	function exportCounters() {
		const data = filteredCounters().map(c => ({
			name: c.name,
			category: c.category,
			value: c.value,
			severity: c.severity,
			description: c.description || ''
		}));

		const csv = [
			['Name', 'Category', 'Value', 'Severity', 'Description'].join(','),
			...data.map(row => Object.values(row).join(','))
		].join('\n');

		const blob = new Blob([csv], { type: 'text/csv' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = `counters_${new Date().toISOString().split('T')[0]}.csv`;
		a.click();
		URL.revokeObjectURL(url);
	}
</script>

<div class="counters-tab" transition:fade={{ duration: 150 }}>
	<!-- Stats Bar -->
	<div class="stats-bar">
		<div class="stat-pill">
			<span class="stat-label">Total</span>
			<span class="stat-value">{stats().total}</span>
		</div>
		<div class="stat-pill drop">
			<XCircle size={14} />
			<span class="stat-value">{stats().drops}</span>
			<span class="stat-label">Drops</span>
		</div>
		<div class="stat-pill error">
			<AlertCircle size={14} />
			<span class="stat-value">{stats().errors}</span>
			<span class="stat-label">Errors</span>
		</div>
		<div class="stat-pill discard">
			<AlertTriangle size={14} />
			<span class="stat-value">{stats().discards}</span>
			<span class="stat-label">Discards</span>
		</div>
		<div class="stat-pill warning">
			<AlertTriangle size={14} />
			<span class="stat-value">{stats().warnings}</span>
			<span class="stat-label">Warnings</span>
		</div>
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<div class="search-box">
			<Search size={16} />
			<input
				type="text"
				placeholder="Search counters..."
				bind:value={searchQuery}
			/>
		</div>

		<div class="filters">
			<select bind:value={severityFilter}>
				<option value="all">All Severities</option>
				<option value="drop">Drops</option>
				<option value="error">Errors</option>
				<option value="discard">Discards</option>
				<option value="warning">Warnings</option>
				<option value="info">Info</option>
			</select>

			<select bind:value={categoryFilter}>
				{#each categories() as cat}
					<option value={cat}>{cat === 'all' ? 'All Categories' : cat}</option>
				{/each}
			</select>

			<select bind:value={sortBy}>
				<option value="value">Sort by Value</option>
				<option value="name">Sort by Name</option>
				<option value="severity">Sort by Severity</option>
			</select>

			<button class="sort-dir" onclick={() => sortDesc = !sortDesc}>
				{sortDesc ? '↓' : '↑'}
			</button>
		</div>

		<div class="actions">
			<button class="action-btn" onclick={exportCounters} title="Export CSV">
				<Download size={16} />
			</button>
			{#if onRefresh}
				<button class="action-btn" onclick={onRefresh} title="Refresh">
					<Filter size={16} />
				</button>
			{/if}
		</div>
	</div>

	<!-- Counter Table -->
	<div class="counter-table">
		<div class="table-header">
			<span class="col-severity">Sev</span>
			<span class="col-name">Counter Name</span>
			<span class="col-category">Category</span>
			<span class="col-value">Value</span>
			<span class="col-description">Description</span>
		</div>

		<div class="table-body">
			{#if filteredCounters().length === 0}
				<div class="empty-state">
					<Info size={32} />
					<span>No counters match your filters</span>
				</div>
			{:else}
				{#each filteredCounters() as counter (counter.name)}
					{@const SevIcon = getSeverityIcon(counter.severity)}
					<div
						class="table-row"
						style="--severity-color: {getSeverityColor(counter.severity)}"
						transition:fade={{ duration: 100 }}
					>
						<span class="col-severity">
							<SevIcon size={14} style="color: {getSeverityColor(counter.severity)}" />
						</span>
						<span class="col-name">{counter.name}</span>
						<span class="col-category">{counter.category}</span>
						<span class="col-value" class:high={counter.value > 1000}>
							{formatValue(counter.value)}
						</span>
						<span class="col-description">{counter.description || '--'}</span>
					</div>
				{/each}
			{/if}
		</div>
	</div>

	<!-- Showing count -->
	<div class="footer">
		Showing {filteredCounters().length} of {counters.length} counters
	</div>
</div>

<style>
	.counters-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 1rem;
	}

	/* Stats Bar */
	.stats-bar {
		display: flex;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.stat-pill {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 100px;
		font-size: 0.75rem;
	}

	.stat-pill .stat-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
		color: #fff;
	}

	.stat-pill .stat-label {
		color: rgba(255, 255, 255, 0.5);
	}

	.stat-pill.drop {
		background: rgba(255, 51, 102, 0.1);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	.stat-pill.error {
		background: rgba(255, 0, 0, 0.1);
		border-color: rgba(255, 0, 0, 0.3);
		color: #ff0000;
	}

	.stat-pill.discard {
		background: rgba(255, 107, 53, 0.1);
		border-color: rgba(255, 107, 53, 0.3);
		color: #ff6b35;
	}

	.stat-pill.warning {
		background: rgba(255, 165, 2, 0.1);
		border-color: rgba(255, 165, 2, 0.3);
		color: #ffa502;
	}

	/* Toolbar */
	.toolbar {
		display: flex;
		gap: 1rem;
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
		max-width: 300px;
	}

	.search-box input {
		background: none;
		border: none;
		color: #fff;
		font-size: 0.875rem;
		outline: none;
		width: 100%;
	}

	.search-box input::placeholder {
		color: rgba(255, 255, 255, 0.4);
	}

	.filters {
		display: flex;
		gap: 0.5rem;
	}

	.filters select {
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.8125rem;
		cursor: pointer;
	}

	.sort-dir {
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.875rem;
		cursor: pointer;
	}

	.actions {
		display: flex;
		gap: 0.5rem;
		margin-left: auto;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.7);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	/* Counter Table */
	.counter-table {
		flex: 1;
		display: flex;
		flex-direction: column;
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		overflow: hidden;
	}

	.table-header {
		display: grid;
		grid-template-columns: 50px 1fr 120px 100px 1fr;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-bottom: 1px solid rgba(100, 116, 139, 0.2);
		font-size: 0.6875rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.table-body {
		flex: 1;
		overflow-y: auto;
	}

	.table-row {
		display: grid;
		grid-template-columns: 50px 1fr 120px 100px 1fr;
		gap: 0.75rem;
		padding: 0.625rem 1rem;
		border-bottom: 1px solid rgba(100, 116, 139, 0.1);
		font-size: 0.8125rem;
		transition: background 0.15s ease;
		border-left: 3px solid var(--severity-color);
	}

	.table-row:hover {
		background: rgba(255, 255, 255, 0.02);
	}

	.col-severity {
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.col-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.9);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.col-category {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.col-value {
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.9);
		text-align: right;
	}

	.col-value.high {
		color: #ff3366;
	}

	.col-description {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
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

	/* Footer */
	.footer {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		text-align: center;
	}

	@media (max-width: 1000px) {
		.table-header,
		.table-row {
			grid-template-columns: 40px 1fr 80px;
		}

		.col-category,
		.col-description {
			display: none;
		}
	}
</style>
