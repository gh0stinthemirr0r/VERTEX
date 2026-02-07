<script lang="ts">
	import { fade, scale } from 'svelte/transition';
	import { invoke } from '@tauri-apps/api/core';
	import { X, Download, FileCode, FileText, AlertCircle, Check, Loader2, Eye } from 'lucide-svelte';
	import { OMNNIS_TOKENS } from '$lib/types/omnnis';

	type ExportFormat = 'html' | 'log';

	interface Props {
		sessionId: string;
		firewallHost: string;
		firewallDisplayName: string;
		activeScenario: string;
		onClose: () => void;
	}

	let { sessionId, firewallHost, firewallDisplayName, activeScenario, onClose }: Props = $props();

	let selectedFormat = $state<ExportFormat>('html');
	let includeMetrics = $state(true);
	let includeWarnings = $state(true);
	let includeConsole = $state(true);
	let includeBaselines = $state(true);
	let includeTrends = $state(true);
	let maxEntries = $state(500);
	let isExporting = $state(false);
	let exportError = $state<string | null>(null);
	let exportSuccess = $state(false);

	async function handleExport() {
		isExporting = true;
		exportError = null;
		exportSuccess = false;

		try {
			const result = await invoke<{ filename: string; content: string }>('omnnis_export_report', {
				format: selectedFormat,
				sessionId: sessionId,
				options: {
					include_metrics: includeMetrics,
					include_warnings: includeWarnings,
					include_console: includeConsole,
					include_baselines: includeBaselines,
					include_trends: includeTrends,
					max_entries: maxEntries,
					time_range_start: null,
					time_range_end: null
				}
			});

			// Create a blob and trigger download
			const mimeType = selectedFormat === 'html' ? 'text/html' : 'text/plain';
			const blob = new Blob([result.content], { type: mimeType });
			const url = URL.createObjectURL(blob);
			const a = document.createElement('a');
			a.href = url;
			a.download = result.filename;
			document.body.appendChild(a);
			a.click();
			document.body.removeChild(a);
			URL.revokeObjectURL(url);

			exportSuccess = true;
			setTimeout(() => onClose(), 1500);
		} catch (err) {
			exportError = String(err);
		} finally {
			isExporting = false;
		}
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
				<Eye size={24} />
			</div>
			<div class="header-text">
				<h2>Export OMNNIS Report</h2>
				<span class="subtitle">{firewallDisplayName} ({firewallHost})</span>
			</div>
			<button class="close-btn" onclick={onClose}>
				<X size={20} />
			</button>
		</div>

		<!-- Body -->
		<div class="modal-body">
			<!-- Session Info -->
			<div class="session-info">
				<div class="info-item">
					<span class="info-label">Session</span>
					<span class="info-value">{sessionId.slice(0, 8)}...</span>
				</div>
				<div class="info-item">
					<span class="info-label">Scenario</span>
					<span class="info-value scenario">{activeScenario.replace('_', ' ')}</span>
				</div>
			</div>

			<!-- Format Selection -->
			<div class="format-section">
				<h3>Export Format</h3>
				<div class="format-options">
					<label class="format-option" class:selected={selectedFormat === 'html'}>
						<input
							type="radio"
							name="format"
							value="html"
							bind:group={selectedFormat}
						/>
						<div class="format-icon">
							<FileCode size={28} />
						</div>
						<div class="format-info">
							<span class="format-name">HTML Report</span>
							<span class="format-desc">Interactive styled report with health dial and trends</span>
						</div>
					</label>

					<label class="format-option" class:selected={selectedFormat === 'log'}>
						<input
							type="radio"
							name="format"
							value="log"
							bind:group={selectedFormat}
						/>
						<div class="format-icon">
							<FileText size={28} />
						</div>
						<div class="format-info">
							<span class="format-name">Log File</span>
							<span class="format-desc">Plain text PA-DIAG style format for documentation</span>
						</div>
					</label>
				</div>
			</div>

			<!-- Data Selection -->
			<div class="data-section">
				<h3>Include Data</h3>
				<div class="options-grid">
					<label class="option-item">
						<input type="checkbox" bind:checked={includeMetrics} />
						<span>Metrics History</span>
					</label>
					<label class="option-item">
						<input type="checkbox" bind:checked={includeWarnings} />
						<span>Early Warnings</span>
					</label>
					<label class="option-item">
						<input type="checkbox" bind:checked={includeConsole} />
						<span>Console Output</span>
					</label>
					<label class="option-item">
						<input type="checkbox" bind:checked={includeBaselines} />
						<span>Baseline Data</span>
					</label>
					<label class="option-item">
						<input type="checkbox" bind:checked={includeTrends} />
						<span>Trend Analysis</span>
					</label>
				</div>
			</div>

			<!-- Max Entries -->
			<div class="limit-section">
				<h3>Entry Limit</h3>
				<div class="limit-input">
					<input
						type="number"
						bind:value={maxEntries}
						min="10"
						max="10000"
						step="100"
					/>
					<span class="limit-label">max entries per section</span>
				</div>
			</div>

			<!-- Error/Success Messages -->
			{#if exportError}
				<div class="message error">
					<AlertCircle size={16} />
					<span>{exportError}</span>
				</div>
			{/if}

			{#if exportSuccess}
				<div class="message success">
					<Check size={16} />
					<span>OMNNIS report exported successfully!</span>
				</div>
			{/if}
		</div>

		<!-- Footer -->
		<div class="modal-footer">
			<button class="btn btn-secondary" onclick={onClose} disabled={isExporting}>
				Cancel
			</button>
			<button class="btn btn-primary" onclick={handleExport} disabled={isExporting}>
				{#if isExporting}
					<Loader2 size={16} class="spinner" />
					Generating Report...
				{:else}
					<Download size={16} />
					Export {selectedFormat.toUpperCase()}
				{/if}
			</button>
		</div>
	</div>
</div>

<!-- Racing light effect on modal -->
<div class="racing-light"></div>

<style>
	.modal-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(3, 3, 8, 0.9);
		backdrop-filter: blur(12px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
		padding: 2rem;
	}

	.modal-content {
		background: linear-gradient(135deg, rgba(10, 14, 26, 0.98) 0%, rgba(18, 18, 28, 0.98) 100%);
		border: 1px solid rgba(0, 229, 255, 0.15);
		border-radius: 20px;
		width: 100%;
		max-width: 560px;
		overflow: hidden;
		box-shadow:
			0 25px 50px rgba(0, 0, 0, 0.6),
			0 0 80px rgba(0, 229, 255, 0.08),
			0 0 120px rgba(179, 136, 255, 0.05);
		position: relative;
	}

	.modal-content::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 3px;
		background: linear-gradient(90deg, #00E5FF, #B388FF, #E040FB, #B388FF, #00E5FF);
		background-size: 300% 100%;
		animation: gradient-shift 3s ease infinite;
	}

	@keyframes gradient-shift {
		0%, 100% { background-position: 0% 50%; }
		50% { background-position: 100% 50%; }
	}

	.modal-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.03) 0%, rgba(179, 136, 255, 0.03) 100%);
	}

	.header-icon {
		width: 48px;
		height: 48px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.15) 0%, rgba(179, 136, 255, 0.15) 100%);
		border: 1px solid rgba(0, 229, 255, 0.25);
		border-radius: 14px;
		color: #00E5FF;
	}

	.header-text {
		flex: 1;
	}

	.modal-header h2 {
		margin: 0;
		font-family: 'Orbitron', sans-serif;
		font-size: 1.125rem;
		font-weight: 600;
		background: linear-gradient(90deg, #00E5FF, #B388FF);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.subtitle {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		font-family: 'JetBrains Mono', monospace;
	}

	.close-btn {
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 10px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 23, 68, 0.1);
		border-color: rgba(255, 23, 68, 0.3);
		color: #FF1744;
	}

	.modal-body {
		padding: 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
	}

	.session-info {
		display: flex;
		gap: 1rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 10px;
	}

	.info-item {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.info-label {
		font-size: 0.625rem;
		text-transform: uppercase;
		letter-spacing: 0.1em;
		color: rgba(255, 255, 255, 0.3);
	}

	.info-value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.info-value.scenario {
		text-transform: capitalize;
		color: #B388FF;
	}

	.format-section h3,
	.data-section h3,
	.limit-section h3 {
		margin: 0 0 0.75rem;
		font-size: 0.7rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.1em;
	}

	.format-options {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.75rem;
	}

	.format-option {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.75rem;
		padding: 1.25rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 14px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.format-option input {
		display: none;
	}

	.format-option:hover {
		background: rgba(255, 255, 255, 0.04);
		border-color: rgba(255, 255, 255, 0.12);
	}

	.format-option.selected {
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.08) 0%, rgba(179, 136, 255, 0.08) 100%);
		border-color: rgba(0, 229, 255, 0.4);
	}

	.format-icon {
		width: 56px;
		height: 56px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 255, 255, 0.03);
		border-radius: 14px;
		color: rgba(255, 255, 255, 0.4);
	}

	.format-option.selected .format-icon {
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.15) 0%, rgba(179, 136, 255, 0.15) 100%);
		color: #00E5FF;
	}

	.format-info {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
		text-align: center;
	}

	.format-name {
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.format-desc {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		line-height: 1.4;
	}

	.options-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 0.5rem;
	}

	.option-item {
		display: flex;
		align-items: center;
		gap: 0.625rem;
		padding: 0.625rem 0.875rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 10px;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.option-item:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.option-item input {
		width: 14px;
		height: 14px;
		accent-color: #00E5FF;
	}

	.limit-input {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.limit-input input {
		width: 100px;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		color: #fff;
		outline: none;
	}

	.limit-input input:focus {
		border-color: rgba(0, 229, 255, 0.5);
		box-shadow: 0 0 0 3px rgba(0, 229, 255, 0.1);
	}

	.limit-label {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.message {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		border-radius: 10px;
		font-size: 0.8125rem;
	}

	.message.error {
		background: rgba(255, 23, 68, 0.1);
		border: 1px solid rgba(255, 23, 68, 0.3);
		color: #FF1744;
	}

	.message.success {
		background: rgba(0, 230, 118, 0.1);
		border: 1px solid rgba(0, 230, 118, 0.3);
		color: #00E676;
	}

	.modal-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.75rem;
		padding: 1.25rem 1.5rem;
		border-top: 1px solid rgba(255, 255, 255, 0.06);
		background: rgba(0, 0, 0, 0.1);
	}

	.btn {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.5rem;
		border: none;
		border-radius: 10px;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.btn-primary {
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.15) 0%, rgba(179, 136, 255, 0.15) 100%);
		color: #00E5FF;
		border: 1px solid rgba(0, 229, 255, 0.3);
	}

	.btn-primary:hover:not(:disabled) {
		background: linear-gradient(135deg, rgba(0, 229, 255, 0.25) 0%, rgba(179, 136, 255, 0.25) 100%);
		border-color: rgba(0, 229, 255, 0.5);
		box-shadow: 0 4px 20px rgba(0, 229, 255, 0.2);
	}

	.btn-secondary {
		background: rgba(255, 255, 255, 0.05);
		color: rgba(255, 255, 255, 0.7);
		border: 1px solid rgba(255, 255, 255, 0.1);
	}

	.btn-secondary:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	:global(.spinner) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.racing-light {
		position: fixed;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg,
			transparent 0%,
			#00E5FF 15%,
			#B388FF 35%,
			#E040FB 50%,
			#B388FF 65%,
			#00E5FF 85%,
			transparent 100%
		);
		background-size: 200% 100%;
		animation: racing 2.5s linear infinite;
		opacity: 0.6;
		z-index: 1001;
	}

	@keyframes racing {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}
</style>
