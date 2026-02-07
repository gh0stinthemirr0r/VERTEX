<script lang="ts">
	import { fade, scale } from 'svelte/transition';
	import { X, Download, FileJson, FileText, Table } from 'lucide-svelte';

	type ExportFormat = 'json' | 'csv' | 'txt';

	interface Props {
		title?: string;
		data: unknown;
		filename?: string;
		onClose: () => void;
	}

	let { title = 'Export Data', data, filename = 'firesight-export', onClose }: Props = $props();

	let selectedFormat = $state<ExportFormat>('json');
	let includeTimestamp = $state(true);
	let prettyPrint = $state(true);

	function generateFilename(): string {
		let name = filename;
		if (includeTimestamp) {
			const now = new Date();
			const ts = now.toISOString().replace(/[:.]/g, '-').slice(0, 19);
			name = `${filename}-${ts}`;
		}
		return `${name}.${selectedFormat}`;
	}

	function convertToCSV(obj: unknown): string {
		if (Array.isArray(obj)) {
			if (obj.length === 0) return '';
			const headers = Object.keys(obj[0] as object);
			const rows = obj.map(item => {
				return headers.map(h => {
					const val = (item as Record<string, unknown>)[h];
					if (typeof val === 'object') return JSON.stringify(val);
					return String(val ?? '');
				}).join(',');
			});
			return [headers.join(','), ...rows].join('\n');
		}
		// For non-array objects, create key-value pairs
		const entries = Object.entries(obj as object);
		return ['Key,Value', ...entries.map(([k, v]) => `${k},"${JSON.stringify(v)}"`)]
			.join('\n');
	}

	function convertToText(obj: unknown): string {
		if (Array.isArray(obj)) {
			return obj.map((item, i) => {
				const lines = Object.entries(item as object)
					.map(([k, v]) => `  ${k}: ${JSON.stringify(v)}`)
					.join('\n');
				return `[${i + 1}]\n${lines}`;
			}).join('\n\n');
		}
		return Object.entries(obj as object)
			.map(([k, v]) => `${k}: ${JSON.stringify(v)}`)
			.join('\n');
	}

	function getExportContent(): string {
		switch (selectedFormat) {
			case 'json':
				return prettyPrint ? JSON.stringify(data, null, 2) : JSON.stringify(data);
			case 'csv':
				return convertToCSV(data);
			case 'txt':
				return convertToText(data);
			default:
				return JSON.stringify(data);
		}
	}

	function handleExport() {
		const content = getExportContent();
		const blob = new Blob([content], {
			type: selectedFormat === 'json' ? 'application/json' :
				selectedFormat === 'csv' ? 'text/csv' : 'text/plain'
		});
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = generateFilename();
		document.body.appendChild(a);
		a.click();
		document.body.removeChild(a);
		URL.revokeObjectURL(url);
		onClose();
	}

	function handleBackdropClick(e: MouseEvent) {
		if (e.target === e.currentTarget) {
			onClose();
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			onClose();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div
	class="modal-backdrop"
	onclick={handleBackdropClick}
	transition:fade={{ duration: 150 }}
	role="dialog"
	aria-modal="true"
>
	<div class="modal-content" transition:scale={{ duration: 200, start: 0.95 }}>
		<!-- Header -->
		<div class="modal-header">
			<div class="header-icon">
				<Download size={24} />
			</div>
			<h2>{title}</h2>
			<button class="close-btn" onclick={onClose}>
				<X size={20} />
			</button>
		</div>

		<!-- Body -->
		<div class="modal-body">
			<!-- Format Selection -->
			<div class="format-section">
				<h3>Export Format</h3>
				<div class="format-options">
					<label class="format-option" class:selected={selectedFormat === 'json'}>
						<input
							type="radio"
							name="format"
							value="json"
							bind:group={selectedFormat}
						/>
						<div class="format-icon">
							<FileJson size={24} />
						</div>
						<div class="format-info">
							<span class="format-name">JSON</span>
							<span class="format-desc">Structured data format</span>
						</div>
					</label>

					<label class="format-option" class:selected={selectedFormat === 'csv'}>
						<input
							type="radio"
							name="format"
							value="csv"
							bind:group={selectedFormat}
						/>
						<div class="format-icon">
							<Table size={24} />
						</div>
						<div class="format-info">
							<span class="format-name">CSV</span>
							<span class="format-desc">Spreadsheet compatible</span>
						</div>
					</label>

					<label class="format-option" class:selected={selectedFormat === 'txt'}>
						<input
							type="radio"
							name="format"
							value="txt"
							bind:group={selectedFormat}
						/>
						<div class="format-icon">
							<FileText size={24} />
						</div>
						<div class="format-info">
							<span class="format-name">Text</span>
							<span class="format-desc">Plain text format</span>
						</div>
					</label>
				</div>
			</div>

			<!-- Options -->
			<div class="options-section">
				<h3>Options</h3>
				<div class="options-list">
					<label class="option-item">
						<input type="checkbox" bind:checked={includeTimestamp} />
						<span>Include timestamp in filename</span>
					</label>
					{#if selectedFormat === 'json'}
						<label class="option-item">
							<input type="checkbox" bind:checked={prettyPrint} />
							<span>Pretty print (formatted)</span>
						</label>
					{/if}
				</div>
			</div>

			<!-- Preview -->
			<div class="preview-section">
				<h3>Filename Preview</h3>
				<div class="filename-preview">
					{generateFilename()}
				</div>
			</div>
		</div>

		<!-- Footer -->
		<div class="modal-footer">
			<button class="btn btn-secondary" onclick={onClose}>
				Cancel
			</button>
			<button class="btn btn-primary" onclick={handleExport}>
				<Download size={16} />
				Export
			</button>
		</div>
	</div>
</div>

<style>
	.modal-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
		padding: 2rem;
	}

	.modal-content {
		background: #0f172a;
		border: 1px solid rgba(100, 116, 139, 0.3);
		border-radius: 16px;
		width: 100%;
		max-width: 480px;
		overflow: hidden;
	}

	.modal-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem 1.5rem;
		border-bottom: 1px solid rgba(100, 116, 139, 0.2);
	}

	.header-icon {
		width: 40px;
		height: 40px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 240, 255, 0.1);
		border-radius: 10px;
		color: #00f0ff;
	}

	.modal-header h2 {
		flex: 1;
		margin: 0;
		font-size: 1.125rem;
		font-weight: 600;
		color: #fff;
	}

	.close-btn {
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 255, 255, 0.05);
		border: none;
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.modal-body {
		padding: 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
	}

	.format-section h3,
	.options-section h3,
	.preview-section h3 {
		margin: 0 0 0.75rem;
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.format-options {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.75rem;
	}

	.format-option {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.format-option input {
		display: none;
	}

	.format-option:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(100, 116, 139, 0.3);
	}

	.format-option.selected {
		background: rgba(0, 240, 255, 0.05);
		border-color: rgba(0, 240, 255, 0.3);
	}

	.format-icon {
		color: rgba(255, 255, 255, 0.4);
	}

	.format-option.selected .format-icon {
		color: #00f0ff;
	}

	.format-info {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.125rem;
	}

	.format-name {
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.format-desc {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		text-align: center;
	}

	.options-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.option-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.7);
		cursor: pointer;
	}

	.option-item input {
		width: 16px;
		height: 16px;
		accent-color: #00f0ff;
	}

	.filename-preview {
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 8px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		color: #00f0ff;
	}

	.modal-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.75rem;
		padding: 1rem 1.5rem;
		border-top: 1px solid rgba(100, 116, 139, 0.2);
	}

	.btn {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 1rem;
		border: none;
		border-radius: 8px;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-primary {
		background: rgba(0, 240, 255, 0.1);
		color: #00f0ff;
		border: 1px solid rgba(0, 240, 255, 0.3);
	}

	.btn-primary:hover {
		background: rgba(0, 240, 255, 0.2);
	}

	.btn-secondary {
		background: rgba(255, 255, 255, 0.05);
		color: rgba(255, 255, 255, 0.7);
	}

	.btn-secondary:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}
</style>
