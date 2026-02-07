<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { invoke } from '@tauri-apps/api/core';
	import { OMNNIS_TOKENS } from '$lib/types/omnnis';
	import type { EarlyWarning, WarningTier } from '$lib/types/omnnis';
	import {
		AlertTriangle,
		AlertOctagon,
		Info,
		Bell,
		Check,
		X,
		Clock,
		ChevronDown,
		ChevronUp
	} from 'lucide-svelte';

	interface Props {
		warnings: EarlyWarning[];
		sessionId: string;
		onWarningUpdate?: () => void;
	}

	let { warnings, sessionId, onWarningUpdate }: Props = $props();

	let expandedIds = $state<Set<string>>(new Set());
	let filter = $state<WarningTier | 'all'>('all');

	let filteredWarnings = $derived(
		filter === 'all'
			? warnings
			: warnings.filter(w => w.tier === filter)
	);

	let activeCount = $derived(warnings.filter(w => !w.acknowledged).length);
	let criticalCount = $derived(warnings.filter(w => w.tier === 'critical' || w.tier === 'emergency').length);

	function getTierIcon(tier: WarningTier) {
		switch (tier) {
			case 'emergency':
			case 'critical':
				return AlertOctagon;
			case 'warning':
				return AlertTriangle;
			case 'advisory':
				return Info;
			default:
				return Bell;
		}
	}

	function getTierColor(tier: WarningTier): string {
		switch (tier) {
			case 'emergency':
				return '#FF1744';
			case 'critical':
				return '#FF5252';
			case 'warning':
				return '#FFD740';
			case 'advisory':
				return '#00E5FF';
			default:
				return '#9E9E9E';
		}
	}

	function getTierLabel(tier: WarningTier): string {
		return tier.charAt(0).toUpperCase() + tier.slice(1);
	}

	function toggleExpand(id: string) {
		if (expandedIds.has(id)) {
			expandedIds.delete(id);
		} else {
			expandedIds.add(id);
		}
		expandedIds = new Set(expandedIds);
	}

	async function acknowledgeWarning(id: string) {
		try {
			await invoke('omnnis_acknowledge_warning', {
				sessionId,
				warningId: id,
				acknowledgedBy: 'user'
			});
			onWarningUpdate?.();
		} catch (err) {
			console.error('Failed to acknowledge warning:', err);
		}
	}

	async function resolveWarning(id: string) {
		try {
			await invoke('omnnis_resolve_warning', {
				sessionId,
				warningId: id
			});
			onWarningUpdate?.();
		} catch (err) {
			console.error('Failed to resolve warning:', err);
		}
	}

	function formatTime(ts: string): string {
		const date = new Date(ts);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffMins = Math.floor(diffMs / 60000);

		if (diffMins < 1) return 'Just now';
		if (diffMins < 60) return `${diffMins}m ago`;
		if (diffMins < 1440) return `${Math.floor(diffMins / 60)}h ago`;
		return date.toLocaleDateString();
	}
</script>

<div class="alert-feed">
	<div class="feed-header">
		<div class="header-title">
			<Bell size={18} />
			<span>Alert Feed</span>
			{#if activeCount > 0}
				<span class="active-badge" class:critical={criticalCount > 0}>
					{activeCount}
				</span>
			{/if}
		</div>

		<div class="filter-tabs">
			<button
				class="filter-tab"
				class:active={filter === 'all'}
				onclick={() => filter = 'all'}
			>
				All
			</button>
			<button
				class="filter-tab"
				class:active={filter === 'critical'}
				onclick={() => filter = 'critical'}
				style="--tab-color: #FF5252"
			>
				Critical
			</button>
			<button
				class="filter-tab"
				class:active={filter === 'warning'}
				onclick={() => filter = 'warning'}
				style="--tab-color: #FFD740"
			>
				Warning
			</button>
			<button
				class="filter-tab"
				class:active={filter === 'advisory'}
				onclick={() => filter = 'advisory'}
				style="--tab-color: #00E5FF"
			>
				Advisory
			</button>
		</div>
	</div>

	<div class="alerts-list">
		{#if filteredWarnings.length === 0}
			<div class="empty-state">
				<Check size={32} />
				<p>No alerts to display</p>
				<p class="hint">{filter === 'all' ? 'All systems operating normally' : `No ${filter} alerts`}</p>
			</div>
		{:else}
			{#each filteredWarnings as warning (warning.id)}
				<div
					class="alert-item"
					class:acknowledged={warning.acknowledged}
					class:expanded={expandedIds.has(warning.id)}
					style="--tier-color: {getTierColor(warning.tier)}"
					transition:fly={{ y: 20, duration: 200 }}
				>
					<div class="alert-main" onclick={() => toggleExpand(warning.id)}>
						<div class="alert-icon">
							<svelte:component this={getTierIcon(warning.tier)} size={20} />
						</div>

						<div class="alert-content">
							<div class="alert-header">
								<span class="tier-badge">{getTierLabel(warning.tier)}</span>
								<span class="metric-name">{warning.metricName}</span>
								<span class="timestamp">
									<Clock size={12} />
									{formatTime(warning.triggeredAt)}
								</span>
							</div>
							<p class="alert-message">{warning.message}</p>
						</div>

						<div class="expand-icon">
							{#if expandedIds.has(warning.id)}
								<ChevronUp size={18} />
							{:else}
								<ChevronDown size={18} />
							{/if}
						</div>
					</div>

					{#if expandedIds.has(warning.id)}
						<div class="alert-details" transition:fly={{ y: -10, duration: 150 }}>
							<div class="detail-row">
								<span class="label">Current Value:</span>
								<span class="value">{warning.currentValue}</span>
							</div>
							<div class="detail-row">
								<span class="label">Threshold:</span>
								<span class="value">{warning.threshold}</span>
							</div>
							{#if warning.recommendation}
								<div class="recommendation">
									<span class="label">Recommendation:</span>
									<p>{warning.recommendation}</p>
								</div>
							{/if}

							<div class="alert-actions">
								{#if !warning.acknowledged}
									<button class="action-btn acknowledge" onclick={() => acknowledgeWarning(warning.id)}>
										<Check size={14} />
										Acknowledge
									</button>
								{/if}
								<button class="action-btn resolve" onclick={() => resolveWarning(warning.id)}>
									<X size={14} />
									Resolve
								</button>
							</div>
						</div>
					{/if}
				</div>
			{/each}
		{/if}
	</div>
</div>

<style>
	.alert-feed {
		display: flex;
		flex-direction: column;
		height: 100%;
		padding: 1rem;
	}

	.feed-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 1rem;
		flex-wrap: wrap;
		gap: 0.75rem;
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 1rem;
		font-weight: 600;
		color: #fff;
	}

	.header-title :global(svg) {
		color: #FFD740;
	}

	.active-badge {
		padding: 0.125rem 0.5rem;
		background: #FFD740;
		border-radius: 100px;
		font-size: 0.75rem;
		font-weight: 600;
		color: #000;
	}

	.active-badge.critical {
		background: #FF1744;
		color: #fff;
	}

	.filter-tabs {
		display: flex;
		gap: 0.25rem;
		background: rgba(255, 255, 255, 0.03);
		padding: 0.25rem;
		border-radius: 8px;
	}

	.filter-tab {
		padding: 0.375rem 0.75rem;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		font-size: 0.75rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.filter-tab:hover {
		color: rgba(255, 255, 255, 0.8);
	}

	.filter-tab.active {
		background: rgba(255, 255, 255, 0.1);
		color: var(--tab-color, #fff);
	}

	.alerts-list {
		flex: 1;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		color: rgba(255, 255, 255, 0.3);
		text-align: center;
		gap: 0.5rem;
	}

	.empty-state :global(svg) {
		color: #00E676;
	}

	.empty-state p {
		margin: 0;
	}

	.empty-state .hint {
		font-size: 0.75rem;
	}

	.alert-item {
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-left: 3px solid var(--tier-color);
		border-radius: 8px;
		overflow: hidden;
		transition: all 0.2s ease;
	}

	.alert-item:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.alert-item.acknowledged {
		opacity: 0.6;
	}

	.alert-main {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		padding: 1rem;
		cursor: pointer;
	}

	.alert-icon {
		color: var(--tier-color);
		flex-shrink: 0;
	}

	.alert-content {
		flex: 1;
		min-width: 0;
	}

	.alert-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.375rem;
		flex-wrap: wrap;
	}

	.tier-badge {
		padding: 0.125rem 0.5rem;
		background: var(--tier-color);
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 600;
		color: #000;
		text-transform: uppercase;
	}

	.metric-name {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.timestamp {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
		margin-left: auto;
	}

	.alert-message {
		margin: 0;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.8);
		line-height: 1.4;
	}

	.expand-icon {
		color: rgba(255, 255, 255, 0.3);
		flex-shrink: 0;
	}

	.alert-details {
		padding: 0 1rem 1rem 3.5rem;
		border-top: 1px solid rgba(255, 255, 255, 0.05);
		background: rgba(0, 0, 0, 0.2);
	}

	.detail-row {
		display: flex;
		justify-content: space-between;
		padding: 0.5rem 0;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.detail-row .label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.detail-row .value {
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
		color: #fff;
	}

	.recommendation {
		padding: 0.75rem 0;
	}

	.recommendation .label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		display: block;
		margin-bottom: 0.25rem;
	}

	.recommendation p {
		margin: 0;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
		line-height: 1.4;
	}

	.alert-actions {
		display: flex;
		gap: 0.5rem;
		margin-top: 1rem;
	}

	.action-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.7);
		font-size: 0.75rem;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.action-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.action-btn.acknowledge:hover {
		background: rgba(0, 230, 118, 0.1);
		border-color: rgba(0, 230, 118, 0.3);
		color: #00E676;
	}

	.action-btn.resolve:hover {
		background: rgba(0, 229, 255, 0.1);
		border-color: rgba(0, 229, 255, 0.3);
		color: #00E5FF;
	}
</style>
