<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import {
		FileText, Download, X, FileJson, Table2,
		CheckCircle, Loader2, AlertCircle
	} from 'lucide-svelte';

	export let show = false;

	const dispatch = createEventDispatcher();

	interface ReportResult {
		content: string;
		filename: string;
		records_count: number;
	}

	let format: 'csv' | 'json' = 'csv';
	let includeErrors = true;
	let generating = false;
	let saving = false;
	let error = '';
	let success = '';
	let lastReport: ReportResult | null = null;

	async function generateReport() {
		generating = true;
		error = '';
		success = '';
		lastReport = null;

		try {
			const result = await invoke<ReportResult>('export_transfer_report', {
				options: {
					format,
					include_errors: includeErrors,
					session_ids: null // Export all sessions
				}
			});

			lastReport = result;
			success = `Report generated with ${result.records_count} sessions`;
		} catch (e) {
			error = String(e);
		} finally {
			generating = false;
		}
	}

	async function saveReport() {
		if (!lastReport) return;

		saving = true;
		error = '';

		try {
			const savedPath = await invoke<string | null>('save_report_to_file', {
				content: lastReport.content,
				filename: lastReport.filename
			});

			if (savedPath) {
				success = `Report saved to ${savedPath}`;
			}
		} catch (e) {
			error = String(e);
		} finally {
			saving = false;
		}
	}

	function copyToClipboard() {
		if (!lastReport) return;
		navigator.clipboard.writeText(lastReport.content);
		success = 'Report copied to clipboard!';
	}

	function close() {
		show = false;
		lastReport = null;
		error = '';
		success = '';
		dispatch('close');
	}
</script>

{#if show}
	<div class="modal-overlay" on:click={close}>
		<div class="modal" on:click|stopPropagation>
			<div class="modal-header">
				<FileText size={18} />
				<span>Export Transfer Report</span>
				<button class="close-btn" on:click={close}>
					<X size={16} />
				</button>
			</div>

			<div class="modal-body">
				<div class="option-group">
					<label class="option-label">Report Format</label>
					<div class="format-options">
						<button
							class="format-btn"
							class:selected={format === 'csv'}
							on:click={() => format = 'csv'}
						>
							<Table2 size={16} />
							<span>CSV</span>
							<span class="format-desc">Spreadsheet compatible</span>
						</button>
						<button
							class="format-btn"
							class:selected={format === 'json'}
							on:click={() => format = 'json'}
						>
							<FileJson size={16} />
							<span>JSON</span>
							<span class="format-desc">Structured data</span>
						</button>
					</div>
				</div>

				<div class="option-group">
					<label class="checkbox-option">
						<input type="checkbox" bind:checked={includeErrors} />
						<span>Include error details</span>
					</label>
				</div>

				{#if error}
					<div class="message error">
						<AlertCircle size={14} />
						<span>{error}</span>
					</div>
				{/if}

				{#if success}
					<div class="message success">
						<CheckCircle size={14} />
						<span>{success}</span>
					</div>
				{/if}

				{#if lastReport}
					<div class="preview-section">
						<div class="preview-header">
							<span>Preview ({lastReport.records_count} sessions)</span>
							<button class="copy-btn" on:click={copyToClipboard}>
								Copy to Clipboard
							</button>
						</div>
						<pre class="preview-content">{lastReport.content.slice(0, 1000)}{lastReport.content.length > 1000 ? '\n...(truncated)' : ''}</pre>
					</div>
				{/if}
			</div>

			<div class="modal-footer">
				<button class="btn btn-secondary" on:click={close}>Cancel</button>
				{#if lastReport}
					<button class="btn btn-primary" on:click={saveReport} disabled={saving}>
						{#if saving}
							<Loader2 size={14} class="animate-spin" />
							<span>Saving...</span>
						{:else}
							<Download size={14} />
							<span>Save to File</span>
						{/if}
					</button>
				{:else}
					<button class="btn btn-primary" on:click={generateReport} disabled={generating}>
						{#if generating}
							<Loader2 size={14} class="animate-spin" />
							<span>Generating...</span>
						{:else}
							<FileText size={14} />
							<span>Generate Report</span>
						{/if}
					</button>
				{/if}
			</div>
		</div>
	</div>
{/if}

<style>
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.7);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	.modal {
		background: var(--dark-800);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		width: 500px;
		max-width: 90vw;
		max-height: 80vh;
		display: flex;
		flex-direction: column;
	}

	.modal-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		border-bottom: 1px solid var(--dark-600);
		color: var(--neon-cyan);
		font-weight: 600;
	}

	.close-btn {
		margin-left: auto;
		background: none;
		border: none;
		color: #666;
		cursor: pointer;
		padding: 0.25rem;
	}

	.close-btn:hover {
		color: #fff;
	}

	.modal-body {
		padding: 1rem;
		overflow-y: auto;
		flex: 1;
	}

	.option-group {
		margin-bottom: 1rem;
	}

	.option-label {
		display: block;
		font-size: 0.75rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.5rem;
	}

	.format-options {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.5rem;
	}

	.format-btn {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
		padding: 0.75rem;
		background: var(--dark-700);
		border: 2px solid var(--dark-500);
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.format-btn:hover {
		border-color: var(--neon-cyan);
		color: #fff;
	}

	.format-btn.selected {
		border-color: var(--neon-cyan);
		background: rgba(0, 255, 255, 0.1);
		color: var(--neon-cyan);
	}

	.format-desc {
		font-size: 0.6875rem;
		color: #555;
	}

	.format-btn.selected .format-desc {
		color: rgba(0, 255, 255, 0.7);
	}

	.checkbox-option {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.875rem;
		color: #b8b8b8;
		cursor: pointer;
	}

	.checkbox-option input {
		accent-color: var(--neon-cyan);
	}

	.message {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		border-radius: 4px;
		font-size: 0.8125rem;
		margin-bottom: 0.75rem;
	}

	.message.error {
		background: rgba(255, 0, 0, 0.1);
		border: 1px solid rgba(255, 0, 0, 0.3);
		color: #ff6666;
	}

	.message.success {
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		color: var(--neon-green);
	}

	.preview-section {
		margin-top: 0.75rem;
	}

	.preview-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 0.5rem;
		font-size: 0.75rem;
		color: #888;
	}

	.copy-btn {
		padding: 0.25rem 0.5rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 3px;
		color: #888;
		font-size: 0.6875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.copy-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.preview-content {
		background: var(--dark-900);
		border: 1px solid var(--dark-600);
		border-radius: 4px;
		padding: 0.5rem;
		font-size: 0.6875rem;
		color: #888;
		max-height: 150px;
		overflow: auto;
		white-space: pre-wrap;
		font-family: monospace;
	}

	.modal-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		border-top: 1px solid var(--dark-600);
	}

	.btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 1rem;
		border-radius: 4px;
		font-family: inherit;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.btn-primary {
		background: linear-gradient(135deg, var(--neon-cyan), var(--neon-green));
		border: none;
		color: var(--dark-900);
	}

	.btn-primary:hover:not(:disabled) {
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.4);
	}

	.btn-secondary {
		background: transparent;
		border: 1px solid var(--dark-500);
		color: #888;
	}

	.btn-secondary:hover {
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	:global(.animate-spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
