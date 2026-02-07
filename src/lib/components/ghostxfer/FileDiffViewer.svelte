<script lang="ts">
	import { createEventDispatcher, onMount } from 'svelte';
	import {
		X, FileText, Minus, Plus, Equal, ChevronLeft, ChevronRight,
		Loader2, AlertCircle, Copy, Check
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';

	export let show = false;
	export let leftPath = '';
	export let rightPath = '';
	export let leftLabel = 'Local';
	export let rightLabel = 'Remote';

	const dispatch = createEventDispatcher();

	let leftContent = '';
	let rightContent = '';
	let loading = false;
	let error = '';
	let diffLines: DiffLine[] = [];
	let copied = false;

	interface DiffLine {
		type: 'equal' | 'added' | 'removed' | 'modified';
		leftLineNo: number | null;
		rightLineNo: number | null;
		leftText: string;
		rightText: string;
	}

	$: if (show && leftPath && rightPath) {
		loadAndCompare();
	}

	async function loadAndCompare() {
		loading = true;
		error = '';
		diffLines = [];

		try {
			// Load both files
			const [left, right] = await Promise.all([
				invoke<string>('read_file_preview', { path: leftPath, maxBytes: 512000 }),
				invoke<string>('read_file_preview', { path: rightPath, maxBytes: 512000 })
			]);

			leftContent = left;
			rightContent = right;

			// Generate diff
			diffLines = generateDiff(left, right);
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	function generateDiff(left: string, right: string): DiffLine[] {
		const leftLines = left.split('\n');
		const rightLines = right.split('\n');
		const result: DiffLine[] = [];

		// Simple line-by-line comparison using LCS-like approach
		const maxLines = Math.max(leftLines.length, rightLines.length);
		let leftIdx = 0;
		let rightIdx = 0;

		while (leftIdx < leftLines.length || rightIdx < rightLines.length) {
			const leftLine = leftIdx < leftLines.length ? leftLines[leftIdx] : null;
			const rightLine = rightIdx < rightLines.length ? rightLines[rightIdx] : null;

			if (leftLine === null && rightLine !== null) {
				// Added line
				result.push({
					type: 'added',
					leftLineNo: null,
					rightLineNo: rightIdx + 1,
					leftText: '',
					rightText: rightLine
				});
				rightIdx++;
			} else if (rightLine === null && leftLine !== null) {
				// Removed line
				result.push({
					type: 'removed',
					leftLineNo: leftIdx + 1,
					rightLineNo: null,
					leftText: leftLine,
					rightText: ''
				});
				leftIdx++;
			} else if (leftLine === rightLine) {
				// Equal line
				result.push({
					type: 'equal',
					leftLineNo: leftIdx + 1,
					rightLineNo: rightIdx + 1,
					leftText: leftLine || '',
					rightText: rightLine || ''
				});
				leftIdx++;
				rightIdx++;
			} else {
				// Look ahead to find matching lines
				let foundMatch = false;
				const lookAhead = 5;

				// Check if right line exists later in left
				for (let i = 1; i <= lookAhead && leftIdx + i < leftLines.length; i++) {
					if (leftLines[leftIdx + i] === rightLine) {
						// Insert removed lines first
						for (let j = 0; j < i; j++) {
							result.push({
								type: 'removed',
								leftLineNo: leftIdx + j + 1,
								rightLineNo: null,
								leftText: leftLines[leftIdx + j],
								rightText: ''
							});
						}
						leftIdx += i;
						foundMatch = true;
						break;
					}
				}

				if (!foundMatch) {
					// Check if left line exists later in right
					for (let i = 1; i <= lookAhead && rightIdx + i < rightLines.length; i++) {
						if (rightLines[rightIdx + i] === leftLine) {
							// Insert added lines first
							for (let j = 0; j < i; j++) {
								result.push({
									type: 'added',
									leftLineNo: null,
									rightLineNo: rightIdx + j + 1,
									leftText: '',
									rightText: rightLines[rightIdx + j]
								});
							}
							rightIdx += i;
							foundMatch = true;
							break;
						}
					}
				}

				if (!foundMatch) {
					// Modified line (changed content)
					result.push({
						type: 'modified',
						leftLineNo: leftIdx + 1,
						rightLineNo: rightIdx + 1,
						leftText: leftLine || '',
						rightText: rightLine || ''
					});
					leftIdx++;
					rightIdx++;
				}
			}
		}

		return result;
	}

	function getStats() {
		const added = diffLines.filter(l => l.type === 'added').length;
		const removed = diffLines.filter(l => l.type === 'removed').length;
		const modified = diffLines.filter(l => l.type === 'modified').length;
		const equal = diffLines.filter(l => l.type === 'equal').length;
		return { added, removed, modified, equal, total: diffLines.length };
	}

	async function copyPath(path: string) {
		await navigator.clipboard.writeText(path);
		copied = true;
		setTimeout(() => copied = false, 2000);
	}

	function close() {
		show = false;
		dispatch('close');
	}

	$: stats = getStats();
</script>

{#if show}
	<div class="diff-overlay" on:click={close}>
		<div class="diff-modal" on:click|stopPropagation>
			<div class="diff-header">
				<div class="diff-title">
					<FileText size={18} />
					<span>File Comparison</span>
				</div>
				<div class="diff-stats">
					{#if stats.added > 0}
						<span class="stat added"><Plus size={12} /> {stats.added}</span>
					{/if}
					{#if stats.removed > 0}
						<span class="stat removed"><Minus size={12} /> {stats.removed}</span>
					{/if}
					{#if stats.modified > 0}
						<span class="stat modified">~ {stats.modified}</span>
					{/if}
					{#if stats.equal > 0}
						<span class="stat equal">{stats.equal} unchanged</span>
					{/if}
				</div>
				<button class="close-btn" on:click={close}>
					<X size={18} />
				</button>
			</div>

			<div class="diff-file-headers">
				<div class="file-header left">
					<span class="file-label">{leftLabel}</span>
					<span class="file-path" title={leftPath}>{leftPath}</span>
				</div>
				<div class="file-header right">
					<span class="file-label">{rightLabel}</span>
					<span class="file-path" title={rightPath}>{rightPath}</span>
				</div>
			</div>

			<div class="diff-content">
				{#if loading}
					<div class="loading-state">
						<Loader2 size={32} class="animate-spin" />
						<span>Loading files...</span>
					</div>
				{:else if error}
					<div class="error-state">
						<AlertCircle size={32} />
						<span>{error}</span>
					</div>
				{:else if diffLines.length === 0}
					<div class="empty-state">
						<Check size={32} class="neon-green" />
						<span>Files are identical</span>
					</div>
				{:else}
					<div class="diff-table">
						{#each diffLines as line}
							<div class="diff-row {line.type}">
								<div class="line-no left">{line.leftLineNo || ''}</div>
								<div class="line-content left">
									{#if line.type === 'removed' || line.type === 'modified'}
										<span class="marker"><Minus size={10} /></span>
									{:else if line.type === 'equal'}
										<span class="marker"><Equal size={10} /></span>
									{:else}
										<span class="marker"></span>
									{/if}
									<pre>{line.leftText}</pre>
								</div>
								<div class="line-no right">{line.rightLineNo || ''}</div>
								<div class="line-content right">
									{#if line.type === 'added' || line.type === 'modified'}
										<span class="marker"><Plus size={10} /></span>
									{:else if line.type === 'equal'}
										<span class="marker"><Equal size={10} /></span>
									{:else}
										<span class="marker"></span>
									{/if}
									<pre>{line.rightText}</pre>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}

<style>
	.diff-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	.diff-modal {
		background: var(--dark-800);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		width: 95vw;
		max-width: 1400px;
		height: 85vh;
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.diff-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.75rem 1rem;
		background: rgba(18, 18, 26, 0.95);
		border-bottom: 1px solid var(--dark-600);
	}

	.diff-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: var(--neon-cyan);
		font-weight: 600;
	}

	.diff-stats {
		display: flex;
		gap: 0.75rem;
		flex: 1;
	}

	.stat {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		border-radius: 3px;
		font-size: 0.75rem;
		font-weight: 500;
	}

	.stat.added {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
	}

	.stat.removed {
		background: rgba(255, 0, 0, 0.15);
		color: #ff6666;
	}

	.stat.modified {
		background: rgba(255, 200, 0, 0.15);
		color: var(--neon-yellow);
	}

	.stat.equal {
		color: #666;
	}

	.close-btn {
		background: none;
		border: none;
		color: #666;
		cursor: pointer;
		padding: 0.25rem;
	}

	.close-btn:hover {
		color: #fff;
	}

	.diff-file-headers {
		display: grid;
		grid-template-columns: 1fr 1fr;
		border-bottom: 1px solid var(--dark-600);
	}

	.file-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: var(--dark-700);
	}

	.file-header.left {
		border-right: 1px solid var(--dark-600);
	}

	.file-label {
		font-size: 0.6875rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: #888;
	}

	.file-header.left .file-label {
		color: var(--neon-cyan);
	}

	.file-header.right .file-label {
		color: var(--neon-green);
	}

	.file-path {
		font-size: 0.75rem;
		color: #666;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: monospace;
	}

	.diff-content {
		flex: 1;
		overflow: auto;
	}

	.loading-state,
	.error-state,
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.75rem;
		color: #666;
	}

	:global(.neon-green) {
		color: var(--neon-green);
	}

	.diff-table {
		font-family: 'Consolas', 'Monaco', monospace;
		font-size: 0.75rem;
		line-height: 1.5;
	}

	.diff-row {
		display: grid;
		grid-template-columns: 40px 1fr 40px 1fr;
		border-bottom: 1px solid var(--dark-700);
	}

	.diff-row:hover {
		background: rgba(255, 255, 255, 0.02);
	}

	.diff-row.added {
		background: rgba(0, 255, 136, 0.05);
	}

	.diff-row.removed {
		background: rgba(255, 0, 0, 0.05);
	}

	.diff-row.modified {
		background: rgba(255, 200, 0, 0.05);
	}

	.line-no {
		text-align: right;
		padding: 0 0.5rem;
		color: #555;
		user-select: none;
		border-right: 1px solid var(--dark-600);
	}

	.line-no.left {
		background: rgba(0, 255, 255, 0.03);
	}

	.line-no.right {
		background: rgba(0, 255, 136, 0.03);
	}

	.line-content {
		display: flex;
		align-items: flex-start;
		padding: 0 0.5rem;
		overflow: hidden;
	}

	.line-content.left {
		border-right: 1px solid var(--dark-600);
	}

	.marker {
		width: 16px;
		flex-shrink: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		color: #666;
	}

	.diff-row.added .marker {
		color: var(--neon-green);
	}

	.diff-row.removed .marker {
		color: #ff6666;
	}

	.diff-row.modified .line-content.left .marker {
		color: #ff6666;
	}

	.diff-row.modified .line-content.right .marker {
		color: var(--neon-green);
	}

	.line-content pre {
		margin: 0;
		white-space: pre;
		color: #b8b8b8;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.diff-row.removed .line-content.left pre {
		color: #ff8888;
	}

	.diff-row.added .line-content.right pre {
		color: #88ff88;
	}

	:global(.animate-spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
