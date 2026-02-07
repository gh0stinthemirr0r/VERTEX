<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import {
		Upload, Download, X, Check, AlertCircle, Pause, Play,
		Trash2, ChevronUp, ChevronDown, Loader2, Clock
	} from 'lucide-svelte';
	import { transferStore, type TransferItem } from './stores';
	import { formatSize, formatSpeed, formatETA, formatPercent } from './format';

	export let collapsed = false;

	const dispatch = createEventDispatcher();

	$: items = $transferStore.items;
	$: activeCount = $transferStore.activeCount;
	$: completedCount = $transferStore.completedCount;
	$: failedCount = $transferStore.failedCount;
	$: hasItems = items.length > 0;

	// Calculate total progress across all active transfers
	$: totalProgress = calculateTotalProgress(items);
	$: totalSpeed = calculateTotalSpeed(items);

	function calculateTotalProgress(items: TransferItem[]): { percent: number; transferred: number; total: number } {
		const activeItems = items.filter(i => i.status === 'active' || i.status === 'queued');
		if (activeItems.length === 0) return { percent: 0, transferred: 0, total: 0 };

		const total = activeItems.reduce((sum, i) => sum + i.size, 0);
		const transferred = activeItems.reduce((sum, i) => sum + i.transferred, 0);
		const percent = total > 0 ? (transferred / total) * 100 : 0;

		return { percent, transferred, total };
	}

	function calculateTotalSpeed(items: TransferItem[]): number {
		const activeItems = items.filter(i => i.status === 'active' && i.speedBps);
		return activeItems.reduce((sum, i) => sum + (i.speedBps || 0), 0);
	}

	function toggleCollapse() {
		collapsed = !collapsed;
	}

	function cancelTransfer(id: string) {
		transferStore.updateItem(id, { status: 'cancelled' });
		dispatch('cancel', { id });
	}

	function retryTransfer(item: TransferItem) {
		dispatch('retry', { item });
	}

	function clearCompleted() {
		transferStore.clearCompleted();
	}

	function clearAll() {
		transferStore.clearAll();
	}

	function getProgress(item: TransferItem): number {
		if (item.size === 0) return 0;
		return Math.round((item.transferred / item.size) * 100);
	}

	function getItemETA(item: TransferItem): string {
		if (!item.speedBps || item.speedBps <= 0) return '';
		const remaining = item.size - item.transferred;
		return formatETA(remaining, item.speedBps);
	}
</script>

<div class="transfer-queue" class:collapsed class:empty={!hasItems}>
	<button class="queue-header" on:click={toggleCollapse}>
		<div class="header-left">
			<span class="header-title">Transfer Queue</span>
			{#if hasItems}
				<span class="header-stats">
					{#if activeCount > 0}
						<span class="stat active">{activeCount} active</span>
						{#if totalSpeed > 0}
							<span class="stat speed">{formatSpeed(totalSpeed)}</span>
						{/if}
					{/if}
					{#if completedCount > 0}
						<span class="stat completed">{completedCount} done</span>
					{/if}
					{#if failedCount > 0}
						<span class="stat failed">{failedCount} failed</span>
					{/if}
				</span>
			{/if}
		</div>
		<div class="header-right">
			{#if hasItems && !collapsed}
				<button class="clear-btn" on:click|stopPropagation={clearCompleted} title="Clear completed">
					<Check size={14} />
				</button>
				<button class="clear-btn danger" on:click|stopPropagation={clearAll} title="Clear all">
					<Trash2 size={14} />
				</button>
			{/if}
			{#if collapsed}
				<ChevronUp size={16} />
			{:else}
				<ChevronDown size={16} />
			{/if}
		</div>
	</button>

	<!-- Total progress bar when transfers are active -->
	{#if activeCount > 0 && totalProgress.total > 0}
		<div class="total-progress">
			<div class="total-progress-bar">
				<div class="total-progress-fill" style="width: {totalProgress.percent}%"></div>
			</div>
			<div class="total-progress-text">
				<span>{formatPercent(totalProgress.percent)}</span>
				<span class="total-bytes">{formatSize(totalProgress.transferred)} / {formatSize(totalProgress.total)}</span>
				{#if totalSpeed > 0}
					<span class="total-eta">
						ETA: {formatETA(totalProgress.total - totalProgress.transferred, totalSpeed)}
					</span>
				{/if}
			</div>
		</div>
	{/if}

	{#if !collapsed && hasItems}
		<div class="queue-list">
			{#each items as item (item.id)}
				<div class="queue-item" class:active={item.status === 'active'} class:completed={item.status === 'completed'} class:failed={item.status === 'failed'}>
					<div class="item-icon">
						{#if item.type === 'upload'}
							<Upload size={14} />
						{:else}
							<Download size={14} />
						{/if}
					</div>

					<div class="item-info">
						<div class="item-name">{item.fileName}</div>
						<div class="item-paths">
							{#if item.type === 'upload'}
								<span class="local-path">{item.localPath}</span>
								<span class="arrow">→</span>
								<span class="remote-path">{item.remotePath}</span>
							{:else}
								<span class="remote-path">{item.remotePath}</span>
								<span class="arrow">→</span>
								<span class="local-path">{item.localPath}</span>
							{/if}
						</div>
					</div>

					<div class="item-progress">
						{#if item.status === 'active'}
							<div class="progress-bar">
								<div class="progress-fill" style="width: {getProgress(item)}%"></div>
							</div>
							<div class="progress-text">
								<span class="progress-percent">{getProgress(item)}%</span>
								<span class="progress-bytes">{formatSize(item.transferred)} / {formatSize(item.size)}</span>
								{#if item.speedBps}
									<span class="speed">{formatSpeed(item.speedBps)}</span>
								{/if}
								{#if getItemETA(item)}
									<span class="eta">
										<Clock size={10} />
										{getItemETA(item)}
									</span>
								{/if}
							</div>
						{:else if item.status === 'queued'}
							<span class="status-text queued">
								<Loader2 size={12} class="animate-spin" />
								Queued ({formatSize(item.size)})
							</span>
						{:else if item.status === 'completed'}
							<span class="status-text completed">
								<Check size={12} />
								{formatSize(item.size)}
							</span>
						{:else if item.status === 'failed'}
							<span class="status-text failed" title={item.error}>
								<AlertCircle size={12} />
								{item.error ? (item.error.length > 30 ? item.error.slice(0, 30) + '...' : item.error) : 'Failed'}
							</span>
						{:else if item.status === 'cancelled'}
							<span class="status-text cancelled">Cancelled</span>
						{/if}
					</div>

					<div class="item-actions">
						{#if item.status === 'active' || item.status === 'queued'}
							<button class="action-btn" on:click={() => cancelTransfer(item.id)} title="Cancel">
								<X size={14} />
							</button>
						{:else if item.status === 'failed'}
							<button class="action-btn retry" on:click={() => retryTransfer(item)} title="Retry">
								<Play size={14} />
							</button>
						{/if}
					</div>
				</div>
			{/each}
		</div>
	{:else if !collapsed && !hasItems}
		<div class="queue-empty">
			<span>No transfers in queue</span>
		</div>
	{/if}
</div>

<style>
	.transfer-queue {
		background: rgba(26, 26, 37, 0.95);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		overflow: hidden;
	}

	.transfer-queue.empty {
		border-style: dashed;
	}

	.queue-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: 0.625rem 0.875rem;
		background: rgba(18, 18, 26, 0.8);
		border: none;
		cursor: pointer;
		transition: background 0.2s ease;
	}

	.queue-header:hover {
		background: rgba(0, 255, 255, 0.05);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.header-title {
		font-size: 0.8125rem;
		font-weight: 600;
		color: #888;
	}

	.header-stats {
		display: flex;
		gap: 0.5rem;
	}

	.stat {
		padding: 0.125rem 0.375rem;
		border-radius: 3px;
		font-size: 0.6875rem;
		font-weight: 500;
	}

	.stat.active {
		background: rgba(0, 255, 255, 0.15);
		color: var(--neon-cyan);
	}

	.stat.completed {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
	}

	.stat.failed {
		background: rgba(255, 0, 0, 0.15);
		color: #ff6666;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #666;
	}

	.clear-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.clear-btn:hover {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.clear-btn.danger:hover {
		color: #ff6666;
		border-color: #ff6666;
	}

	.queue-list {
		max-height: 200px;
		overflow-y: auto;
	}

	.queue-item {
		display: grid;
		grid-template-columns: 24px 1fr 160px 28px;
		gap: 0.75rem;
		align-items: center;
		padding: 0.625rem 0.875rem;
		border-top: 1px solid var(--dark-600);
		transition: background 0.2s ease;
	}

	.queue-item:hover {
		background: rgba(0, 255, 255, 0.03);
	}

	.queue-item.active {
		background: rgba(0, 255, 255, 0.05);
	}

	.queue-item.completed {
		opacity: 0.7;
	}

	.item-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		color: #666;
	}

	.queue-item.active .item-icon {
		color: var(--neon-cyan);
	}

	.item-info {
		min-width: 0;
	}

	.item-name {
		font-size: 0.8125rem;
		font-weight: 500;
		color: #fff;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.item-paths {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.6875rem;
		color: #555;
		margin-top: 0.125rem;
	}

	.item-paths .arrow {
		color: #444;
	}

	.local-path, .remote-path {
		max-width: 150px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.item-progress {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.progress-bar {
		height: 4px;
		background: var(--dark-600);
		border-radius: 2px;
		overflow: hidden;
	}

	.progress-fill {
		height: 100%;
		background: linear-gradient(90deg, var(--neon-cyan), var(--neon-green));
		transition: width 0.3s ease;
	}

	.progress-text {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.6875rem;
		color: #888;
	}

	.speed {
		color: var(--neon-green);
	}

	.status-text {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.75rem;
	}

	.status-text.queued {
		color: #666;
	}

	.status-text.completed {
		color: var(--neon-green);
	}

	.status-text.failed {
		color: #ff6666;
	}

	.status-text.cancelled {
		color: #888;
	}

	.item-actions {
		display: flex;
		justify-content: flex-end;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #666;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:hover {
		color: #ff6666;
		border-color: #ff6666;
		background: rgba(255, 0, 0, 0.1);
	}

	.action-btn.retry:hover {
		color: var(--neon-green);
		border-color: var(--neon-green);
		background: rgba(0, 255, 136, 0.1);
	}

	.queue-empty {
		padding: 1.5rem;
		text-align: center;
		color: #555;
		font-size: 0.8125rem;
	}

	/* Total Progress Styles */
	.total-progress {
		padding: 0.5rem 0.875rem;
		background: rgba(0, 255, 255, 0.05);
		border-top: 1px solid var(--dark-600);
	}

	.total-progress-bar {
		height: 6px;
		background: var(--dark-600);
		border-radius: 3px;
		overflow: hidden;
	}

	.total-progress-fill {
		height: 100%;
		background: linear-gradient(90deg, var(--neon-cyan), var(--neon-green));
		transition: width 0.3s ease;
		box-shadow: 0 0 6px var(--neon-cyan);
	}

	.total-progress-text {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-top: 0.375rem;
		font-size: 0.6875rem;
		color: #888;
	}

	.total-bytes {
		color: #666;
	}

	.total-eta {
		color: var(--neon-green);
	}

	.stat.speed {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
	}

	/* Progress text enhancements */
	.progress-percent {
		font-weight: 600;
		color: var(--neon-cyan);
		min-width: 40px;
	}

	.progress-bytes {
		color: #666;
	}

	.eta {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		color: var(--neon-yellow);
	}

	:global(.animate-spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
