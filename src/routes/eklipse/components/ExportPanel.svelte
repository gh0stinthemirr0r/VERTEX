<script lang="ts">
	import { fade, slide } from 'svelte/transition';
	import {
		Download,
		FileJson,
		FileText,
		Table,
		X,
		Clock,
		CheckCircle2,
		Loader2,
		Copy,
		Check
	} from 'lucide-svelte';

	// Types
	type ExportFormat = 'json' | 'csv' | 'text';
	type DataType = 'metrics' | 'alerts' | 'logs' | 'snapshot' | 'all';

	interface ExportOptions {
		format: ExportFormat;
		dataTypes: DataType[];
		timeRange: 'all' | '1h' | '4h' | '24h';
		includeRaw: boolean;
		prettyPrint: boolean;
	}

	// Props
	interface Props {
		isOpen?: boolean;
		onClose?: () => void;
		metrics?: any[];
		alerts?: any[];
		logs?: any[];
		snapshot?: any;
		deviceName?: string;
	}

	let {
		isOpen = false,
		onClose,
		metrics = [],
		alerts = [],
		logs = [],
		snapshot,
		deviceName = 'firewall'
	}: Props = $props();

	// State
	let options = $state<ExportOptions>({
		format: 'json',
		dataTypes: ['metrics', 'alerts'],
		timeRange: '1h',
		includeRaw: false,
		prettyPrint: true
	});
	let isExporting = $state(false);
	let exportSuccess = $state(false);
	let copied = $state(false);

	// Format icons
	const formatIcons = {
		json: FileJson,
		csv: Table,
		text: FileText
	};

	// Toggle data type selection
	function toggleDataType(type: DataType) {
		if (options.dataTypes.includes(type)) {
			options.dataTypes = options.dataTypes.filter(t => t !== type);
		} else {
			options.dataTypes = [...options.dataTypes, type];
		}
	}

	// Filter data by time range
	function filterByTimeRange<T extends { timestamp?: string | Date }>(data: T[]): T[] {
		if (options.timeRange === 'all') return data;

		const now = new Date();
		const hours = options.timeRange === '1h' ? 1 : options.timeRange === '4h' ? 4 : 24;
		const cutoff = new Date(now.getTime() - hours * 60 * 60 * 1000);

		return data.filter(item => {
			if (!item.timestamp) return true;
			const ts = new Date(item.timestamp);
			return ts >= cutoff;
		});
	}

	// Build export data
	function buildExportData(): any {
		const exportData: Record<string, any> = {
			exported_at: new Date().toISOString(),
			device: deviceName,
			time_range: options.timeRange,
		};

		if (options.dataTypes.includes('all') || options.dataTypes.includes('snapshot')) {
			exportData.snapshot = snapshot;
		}

		if (options.dataTypes.includes('all') || options.dataTypes.includes('metrics')) {
			exportData.metrics = filterByTimeRange(metrics);
		}

		if (options.dataTypes.includes('all') || options.dataTypes.includes('alerts')) {
			exportData.alerts = filterByTimeRange(alerts);
		}

		if (options.dataTypes.includes('all') || options.dataTypes.includes('logs')) {
			exportData.logs = filterByTimeRange(logs);
		}

		return exportData;
	}

	// Convert to CSV
	function toCSV(data: any): string {
		const lines: string[] = [];

		// Metrics
		if (data.metrics?.length > 0) {
			lines.push('# Metrics');
			lines.push('timestamp,category,key,value,unit');
			for (const m of data.metrics) {
				lines.push(`${m.timestamp},${m.category},${m.key},${m.value},${m.unit}`);
			}
			lines.push('');
		}

		// Alerts
		if (data.alerts?.length > 0) {
			lines.push('# Alerts');
			lines.push('timestamp,severity,title,message,metric');
			for (const a of data.alerts) {
				const msg = a.message?.replace(/"/g, '""') || '';
				lines.push(`${a.timestamp},${a.severity},"${a.title}","${msg}",${a.metric}`);
			}
			lines.push('');
		}

		// Logs
		if (data.logs?.length > 0) {
			lines.push('# Logs');
			lines.push('timestamp,severity,source,message');
			for (const l of data.logs) {
				const msg = l.message?.replace(/"/g, '""') || '';
				lines.push(`${l.timestamp},${l.severity},${l.source},"${msg}"`);
			}
		}

		return lines.join('\n');
	}

	// Convert to plain text
	function toText(data: any): string {
		const lines: string[] = [];
		lines.push(`EKLIPSE Export - ${deviceName}`);
		lines.push(`Exported: ${data.exported_at}`);
		lines.push(`Time Range: ${options.timeRange}`);
		lines.push('='.repeat(60));
		lines.push('');

		if (data.snapshot) {
			lines.push('CURRENT STATE');
			lines.push('-'.repeat(40));
			if (data.snapshot.system_info) {
				lines.push(`Hostname: ${data.snapshot.system_info.hostname}`);
				lines.push(`Model: ${data.snapshot.system_info.model}`);
				lines.push(`Version: ${data.snapshot.system_info.sw_version}`);
				lines.push(`Uptime: ${data.snapshot.system_info.uptime}`);
			}
			if (data.snapshot.resources) {
				const r = data.snapshot.resources;
				lines.push(`CPU (DP): ${r.cpu_dataplane}%`);
				lines.push(`CPU (MP): ${r.cpu_management}%`);
				lines.push(`Memory (DP): ${r.memory_dataplane}%`);
				lines.push(`Memory (MP): ${r.memory_management}%`);
				lines.push(`Sessions: ${r.active_sessions} / ${r.max_sessions}`);
			}
			lines.push('');
		}

		if (data.alerts?.length > 0) {
			lines.push('ALERTS');
			lines.push('-'.repeat(40));
			for (const a of data.alerts) {
				lines.push(`[${a.severity?.toUpperCase()}] ${a.title}`);
				lines.push(`  ${a.message}`);
				lines.push(`  Time: ${a.timestamp}`);
				lines.push('');
			}
		}

		if (data.metrics?.length > 0) {
			lines.push('METRICS SUMMARY');
			lines.push('-'.repeat(40));
			const grouped: Record<string, number[]> = {};
			for (const m of data.metrics) {
				if (!grouped[m.key]) grouped[m.key] = [];
				grouped[m.key].push(m.value);
			}
			for (const [key, values] of Object.entries(grouped)) {
				const avg = values.reduce((a, b) => a + b, 0) / values.length;
				const min = Math.min(...values);
				const max = Math.max(...values);
				lines.push(`${key}: avg=${avg.toFixed(1)}, min=${min.toFixed(1)}, max=${max.toFixed(1)}`);
			}
		}

		return lines.join('\n');
	}

	// Perform export
	async function performExport() {
		isExporting = true;
		exportSuccess = false;

		try {
			const data = buildExportData();
			let content: string;
			let mimeType: string;
			let extension: string;

			switch (options.format) {
				case 'csv':
					content = toCSV(data);
					mimeType = 'text/csv';
					extension = 'csv';
					break;
				case 'text':
					content = toText(data);
					mimeType = 'text/plain';
					extension = 'txt';
					break;
				default:
					content = options.prettyPrint
						? JSON.stringify(data, null, 2)
						: JSON.stringify(data);
					mimeType = 'application/json';
					extension = 'json';
			}

			// Create download
			const blob = new Blob([content], { type: mimeType });
			const url = URL.createObjectURL(blob);
			const timestamp = new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19);
			const filename = `eklipse-${deviceName}-${timestamp}.${extension}`;

			const a = document.createElement('a');
			a.href = url;
			a.download = filename;
			document.body.appendChild(a);
			a.click();
			document.body.removeChild(a);
			URL.revokeObjectURL(url);

			exportSuccess = true;
			setTimeout(() => {
				exportSuccess = false;
			}, 3000);
		} catch (error) {
			console.error('Export failed:', error);
		} finally {
			isExporting = false;
		}
	}

	// Copy to clipboard
	async function copyToClipboard() {
		try {
			const data = buildExportData();
			const content = options.format === 'json'
				? JSON.stringify(data, null, 2)
				: options.format === 'csv'
				? toCSV(data)
				: toText(data);

			await navigator.clipboard.writeText(content);
			copied = true;
			setTimeout(() => copied = false, 2000);
		} catch (error) {
			console.error('Copy failed:', error);
		}
	}

	// Computed values
	let dataCount = $derived(() => {
		let count = 0;
		if (options.dataTypes.includes('all')) {
			return metrics.length + alerts.length + logs.length + (snapshot ? 1 : 0);
		}
		if (options.dataTypes.includes('metrics')) count += filterByTimeRange(metrics).length;
		if (options.dataTypes.includes('alerts')) count += filterByTimeRange(alerts).length;
		if (options.dataTypes.includes('logs')) count += filterByTimeRange(logs).length;
		if (options.dataTypes.includes('snapshot') && snapshot) count += 1;
		return count;
	});
</script>

{#if isOpen}
	<div class="export-overlay" transition:fade={{ duration: 150 }}>
		<div class="export-panel" transition:slide={{ duration: 200 }}>
			<div class="panel-header">
				<div class="header-title">
					<Download size={18} />
					<span>Export Data</span>
				</div>
				<button class="close-btn" onclick={onClose}>
					<X size={18} />
				</button>
			</div>

			<div class="panel-content">
				<!-- Format Selection -->
				<div class="section">
					<label class="section-label">Export Format</label>
					<div class="format-options">
						{#each ['json', 'csv', 'text'] as format}
							<button
								class="format-btn"
								class:selected={options.format === format}
								onclick={() => options.format = format as ExportFormat}
							>
								<svelte:component this={formatIcons[format as ExportFormat]} size={16} />
								<span>{format.toUpperCase()}</span>
							</button>
						{/each}
					</div>
				</div>

				<!-- Data Type Selection -->
				<div class="section">
					<label class="section-label">Data to Export</label>
					<div class="data-options">
						{#each [
							{ id: 'snapshot', label: 'Current Snapshot', count: snapshot ? 1 : 0 },
							{ id: 'metrics', label: 'Metrics', count: metrics.length },
							{ id: 'alerts', label: 'Alerts', count: alerts.length },
							{ id: 'logs', label: 'Logs', count: logs.length },
							{ id: 'all', label: 'All Data', count: null }
						] as opt}
							<button
								class="data-btn"
								class:selected={options.dataTypes.includes(opt.id as DataType)}
								onclick={() => toggleDataType(opt.id as DataType)}
							>
								<span class="data-label">{opt.label}</span>
								{#if opt.count !== null}
									<span class="data-count">{opt.count}</span>
								{/if}
							</button>
						{/each}
					</div>
				</div>

				<!-- Time Range -->
				<div class="section">
					<label class="section-label">
						<Clock size={14} />
						Time Range
					</label>
					<div class="time-options">
						{#each [
							{ id: '1h', label: 'Last Hour' },
							{ id: '4h', label: 'Last 4 Hours' },
							{ id: '24h', label: 'Last 24 Hours' },
							{ id: 'all', label: 'All Time' }
						] as range}
							<button
								class="time-btn"
								class:selected={options.timeRange === range.id}
								onclick={() => options.timeRange = range.id as ExportOptions['timeRange']}
							>
								{range.label}
							</button>
						{/each}
					</div>
				</div>

				<!-- Options -->
				{#if options.format === 'json'}
					<div class="section">
						<label class="section-label">Options</label>
						<div class="toggle-options">
							<label class="toggle-option">
								<input type="checkbox" bind:checked={options.prettyPrint} />
								<span>Pretty print (formatted)</span>
							</label>
							<label class="toggle-option">
								<input type="checkbox" bind:checked={options.includeRaw} />
								<span>Include raw SSH output</span>
							</label>
						</div>
					</div>
				{/if}

				<!-- Summary -->
				<div class="summary">
					<span class="summary-label">Ready to export:</span>
					<span class="summary-count">{dataCount()} items</span>
				</div>
			</div>

			<div class="panel-footer">
				<button
					class="action-btn secondary"
					onclick={copyToClipboard}
					disabled={isExporting || dataCount() === 0}
				>
					{#if copied}
						<Check size={16} />
						<span>Copied!</span>
					{:else}
						<Copy size={16} />
						<span>Copy</span>
					{/if}
				</button>
				<button
					class="action-btn primary"
					onclick={performExport}
					disabled={isExporting || dataCount() === 0}
				>
					{#if isExporting}
						<Loader2 size={16} class="spinning" />
						<span>Exporting...</span>
					{:else if exportSuccess}
						<CheckCircle2 size={16} />
						<span>Downloaded!</span>
					{:else}
						<Download size={16} />
						<span>Download</span>
					{/if}
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	/* Overlay */
	.export-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.6);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	/* Panel */
	.export-panel {
		background: rgba(10, 15, 30, 0.98);
		border: 1px solid rgba(0, 200, 255, 0.3);
		border-radius: 16px;
		box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
		width: 90%;
		max-width: 480px;
		overflow: hidden;
	}

	/* Header */
	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.25rem;
		background: rgba(0, 200, 255, 0.1);
		border-bottom: 1px solid rgba(0, 200, 255, 0.2);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 1rem;
		font-weight: 600;
		color: #00c8ff;
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: white;
	}

	/* Content */
	.panel-content {
		padding: 1.25rem;
	}

	.section {
		margin-bottom: 1.25rem;
	}

	.section:last-child {
		margin-bottom: 0;
	}

	.section-label {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		margin-bottom: 0.625rem;
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
	}

	/* Format Options */
	.format-options {
		display: flex;
		gap: 0.5rem;
	}

	.format-btn {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.375rem;
		padding: 0.625rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.format-btn:hover {
		background: rgba(255, 255, 255, 0.1);
	}

	.format-btn.selected {
		background: rgba(0, 200, 255, 0.15);
		border-color: rgba(0, 200, 255, 0.5);
		color: #00c8ff;
	}

	/* Data Options */
	.data-options {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.data-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.data-btn:hover {
		background: rgba(255, 255, 255, 0.1);
	}

	.data-btn.selected {
		background: rgba(0, 255, 136, 0.15);
		border-color: rgba(0, 255, 136, 0.4);
		color: #00ff88;
	}

	.data-count {
		padding: 0.125rem 0.375rem;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 600;
	}

	.data-btn.selected .data-count {
		background: rgba(0, 255, 136, 0.2);
	}

	/* Time Options */
	.time-options {
		display: flex;
		gap: 0.375rem;
	}

	.time-btn {
		flex: 1;
		padding: 0.5rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.time-btn:hover {
		background: rgba(255, 255, 255, 0.1);
	}

	.time-btn.selected {
		background: rgba(255, 170, 0, 0.15);
		border-color: rgba(255, 170, 0, 0.4);
		color: #ffaa00;
	}

	/* Toggle Options */
	.toggle-options {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.toggle-option {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
		cursor: pointer;
	}

	.toggle-option input[type="checkbox"] {
		width: 16px;
		height: 16px;
		accent-color: #00c8ff;
	}

	/* Summary */
	.summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 8px;
		margin-top: 1rem;
	}

	.summary-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.summary-count {
		font-size: 0.875rem;
		font-weight: 600;
		color: #00c8ff;
		font-family: 'JetBrains Mono', monospace;
	}

	/* Footer */
	.panel-footer {
		display: flex;
		gap: 0.75rem;
		padding: 1rem 1.25rem;
		background: rgba(0, 0, 0, 0.2);
		border-top: 1px solid rgba(255, 255, 255, 0.1);
	}

	.action-btn {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 0.75rem;
		border: none;
		border-radius: 8px;
		font-size: 0.875rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.action-btn.secondary {
		background: rgba(255, 255, 255, 0.1);
		color: rgba(255, 255, 255, 0.7);
	}

	.action-btn.secondary:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.15);
	}

	.action-btn.primary {
		background: linear-gradient(135deg, #00c8ff, #0099cc);
		color: white;
	}

	.action-btn.primary:hover:not(:disabled) {
		background: linear-gradient(135deg, #00d4ff, #00a8dd);
	}

	:global(.action-btn .spinning) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
