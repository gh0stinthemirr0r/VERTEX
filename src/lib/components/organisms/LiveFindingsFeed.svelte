<script lang="ts">
	import { findingsState } from '$state/findings.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import type { Finding } from '$api/types';
	import { Clock, AlertTriangle, AlertCircle, Activity, ChevronRight, Zap } from 'lucide-svelte';

	interface Props {
		maxItems?: number;
		showHeader?: boolean;
		showStats?: boolean;
		variant?: 'default' | 'compact' | 'minimal';
		autoScroll?: boolean;
		onFindingClick?: (finding: Finding) => void;
	}

	let {
		maxItems = 50,
		showHeader = true,
		showStats = true,
		variant = 'default',
		autoScroll = true,
		onFindingClick
	}: Props = $props();

	let feedContainer: HTMLDivElement;

	const sortedFindings = $derived(
		findingsState.sortBySeverity(findingsState.findings).slice(0, maxItems)
	);

	const recentFindings = $derived(sortedFindings.slice(0, 3));

	function formatTime(timestamp: string): string {
		const date = new Date(timestamp);
		return date.toLocaleTimeString('en-US', {
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit'
		});
	}

	function formatRelativeTime(timestamp: string): string {
		const now = Date.now();
		const then = new Date(timestamp).getTime();
		const diff = Math.floor((now - then) / 1000);

		if (diff < 60) return `${diff}s ago`;
		if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
		return formatTime(timestamp);
	}

	function getSeverityIcon(severity: string) {
		if (severity === 'Critical') return AlertCircle;
		if (severity === 'High') return AlertTriangle;
		return AlertTriangle;
	}
</script>

<div class="findings-feed findings-feed--{variant}">
	{#if showHeader}
		<header class="feed-header">
			<div class="header-left">
				<div class="header-icon">
					<Activity size={18} strokeWidth={1.5} />
					<div class="icon-pulse"></div>
				</div>
				<h3 class="feed-title">Live Findings</h3>
			</div>

			{#if showStats}
				<div class="feed-stats">
					{#if findingsState.criticalCount > 0}
						<div class="stat-badge critical">
							<AlertCircle size={12} />
							<span>{findingsState.criticalCount}</span>
						</div>
					{/if}
					{#if findingsState.highCount > 0}
						<div class="stat-badge high">
							<AlertTriangle size={12} />
							<span>{findingsState.highCount}</span>
						</div>
					{/if}
					<div class="stat-badge total">
						<span>{findingsState.totalCount} total</span>
					</div>
				</div>
			{/if}

			<div class="header-racing-light"></div>
		</header>
	{/if}

	<div class="feed-list" bind:this={feedContainer}>
		{#each sortedFindings as finding, index (finding.id)}
			{@const isNew = recentFindings.includes(finding)}
			{@const isCritical = finding.severity === 'Critical'}
			
			<button
				class="finding-item"
				class:critical={isCritical}
				class:high={finding.severity === 'High'}
				class:new={isNew}
				style="animation-delay: {index * 40}ms"
				onclick={() => onFindingClick?.(finding)}
			>
				{#if isNew}
					<div class="new-indicator"></div>
				{/if}

				<div class="finding-header">
					<StatusBadge severity={finding.severity} size="sm" showIcon />
					<time class="finding-time">
						<Clock size={10} />
						{formatRelativeTime(finding.timestamp)}
					</time>
				</div>

				<div class="finding-content">
					<span class="finding-title">{finding.title}</span>
					<div class="finding-meta">
						<span class="finding-bucket">{finding.bucket}</span>
						<ChevronRight size={14} class="finding-arrow" />
					</div>
				</div>

				{#if isCritical}
					<div class="critical-pulse-ring"></div>
					<div class="critical-indicator">
						<Zap size={12} />
					</div>
				{/if}

				<div class="item-glow"></div>
			</button>
		{:else}
			<div class="empty-state">
				<div class="empty-icon">
					<Clock size={40} strokeWidth={1} />
					<div class="empty-pulse"></div>
				</div>
				<span class="empty-title">Waiting for findings...</span>
				<span class="empty-text">New findings will appear here in real-time</span>
			</div>
		{/each}
	</div>

	{#if sortedFindings.length > 0 && variant !== 'minimal'}
		<footer class="feed-footer">
			<div class="footer-stat">
				<span class="footer-label">Last updated</span>
				<span class="footer-value">{formatTime(sortedFindings[0]?.timestamp || new Date().toISOString())}</span>
			</div>
			<div class="footer-divider"></div>
			<div class="footer-stat">
				<span class="footer-label">Showing</span>
				<span class="footer-value">{sortedFindings.length} of {findingsState.totalCount}</span>
			</div>
		</footer>
	{/if}
</div>

<style>
	.findings-feed {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(10, 15, 30, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: var(--radius-xl, 1rem);
		overflow: hidden;
	}

	.feed-header {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-4, 1rem);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		background: rgba(0, 0, 0, 0.2);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
	}

	.header-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-md, 0.375rem);
		color: var(--neon-cyan, #00f5ff);
	}

	.icon-pulse {
		position: absolute;
		inset: -2px;
		border: 1px solid var(--neon-cyan, #00f5ff);
		border-radius: inherit;
		animation: iconPulse 2s ease-out infinite;
	}

	@keyframes iconPulse {
		0% { transform: scale(1); opacity: 0.6; }
		100% { transform: scale(1.3); opacity: 0; }
	}

	.feed-title {
		font-size: var(--text-lg, 1.125rem);
		font-weight: 600;
		color: var(--neon-cyan, #00f5ff);
		margin: 0;
		text-shadow: 0 0 20px rgba(0, 245, 255, 0.4);
	}

	.feed-stats {
		display: flex;
		align-items: center;
		gap: var(--space-2, 0.5rem);
	}

	.stat-badge {
		display: flex;
		align-items: center;
		gap: var(--space-1, 0.25rem);
		padding: var(--space-1, 0.25rem) var(--space-2, 0.5rem);
		border-radius: var(--radius-md, 0.375rem);
		font-size: var(--text-xs, 0.75rem);
		font-weight: 600;
	}

	.stat-badge.critical {
		background: rgba(255, 51, 102, 0.15);
		color: #ff3366;
		animation: criticalBadge 1.5s ease-in-out infinite;
	}

	@keyframes criticalBadge {
		0%, 100% { box-shadow: 0 0 0 0 rgba(255, 51, 102, 0.3); }
		50% { box-shadow: 0 0 8px rgba(255, 51, 102, 0.4); }
	}

	.stat-badge.high {
		background: rgba(255, 107, 53, 0.15);
		color: #ff6b35;
	}

	.stat-badge.total {
		background: rgba(255, 255, 255, 0.05);
		color: var(--text-secondary, #94a3b8);
	}

	.header-racing-light {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		overflow: hidden;
	}

	.header-racing-light::after {
		content: '';
		position: absolute;
		width: 30%;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--neon-cyan, #00f5ff), transparent);
		animation: racingLight 3s ease-in-out infinite;
	}

	@keyframes racingLight {
		0%, 100% { left: -30%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	.feed-list {
		flex: 1;
		overflow-y: auto;
		padding: var(--space-3, 0.75rem);
		display: flex;
		flex-direction: column;
		gap: var(--space-2, 0.5rem);
	}

	.feed-list::-webkit-scrollbar {
		width: 6px;
	}

	.feed-list::-webkit-scrollbar-track {
		background: rgba(255, 255, 255, 0.02);
	}

	.feed-list::-webkit-scrollbar-thumb {
		background: rgba(0, 245, 255, 0.2);
		border-radius: 3px;
	}

	.feed-list::-webkit-scrollbar-thumb:hover {
		background: rgba(0, 245, 255, 0.3);
	}

	.finding-item {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-2, 0.5rem);
		padding: var(--space-3, 0.75rem);
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: var(--radius-lg, 0.5rem);
		cursor: pointer;
		text-align: left;
		overflow: hidden;
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1);
		opacity: 0;
		animation: slideIn 0.4s ease forwards;
	}

	@keyframes slideIn {
		from { 
			opacity: 0; 
			transform: translateX(-20px); 
		}
		to { 
			opacity: 1; 
			transform: translateX(0); 
		}
	}

	.finding-item:hover {
		border-color: rgba(0, 245, 255, 0.3);
		transform: translateX(4px);
	}

	.finding-item:hover .item-glow {
		opacity: 1;
	}

	.finding-item:hover :global(.finding-arrow) {
		transform: translateX(4px);
		color: var(--neon-cyan, #00f5ff);
	}

	.finding-item.new {
		border-left: 3px solid #00ffaa;
	}

	.new-indicator {
		position: absolute;
		top: 0;
		left: 0;
		width: 3px;
		height: 100%;
		background: linear-gradient(180deg, #00ffaa, transparent);
		animation: newPulse 1.5s ease-in-out infinite;
	}

	@keyframes newPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.finding-item.critical {
		border-color: rgba(255, 51, 102, 0.3);
		background: rgba(255, 51, 102, 0.03);
	}

	.finding-item.critical:hover {
		border-color: rgba(255, 51, 102, 0.5);
	}

	.finding-item.high {
		border-color: rgba(255, 107, 53, 0.2);
	}

	.item-glow {
		position: absolute;
		top: 0;
		right: 0;
		width: 80px;
		height: 80px;
		background: radial-gradient(circle, rgba(0, 245, 255, 0.1), transparent 70%);
		opacity: 0;
		transition: opacity 0.3s ease;
		pointer-events: none;
	}

	.finding-item.critical .item-glow {
		background: radial-gradient(circle, rgba(255, 51, 102, 0.1), transparent 70%);
	}

	.finding-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.finding-time {
		display: flex;
		align-items: center;
		gap: var(--space-1, 0.25rem);
		font-size: var(--text-xs, 0.75rem);
		font-family: var(--font-mono, monospace);
		color: var(--text-tertiary, #64748b);
	}

	.finding-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1, 0.25rem);
	}

	.finding-title {
		font-size: var(--text-sm, 0.875rem);
		font-weight: 500;
		color: var(--text-primary, #f1f5f9);
		line-height: 1.4;
	}

	.finding-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.finding-bucket {
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
	}

	:global(.finding-arrow) {
		color: var(--text-tertiary, #64748b);
		transition: all 0.2s ease;
	}

	.critical-indicator {
		position: absolute;
		top: 10px;
		right: 10px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: rgba(255, 51, 102, 0.2);
		border-radius: var(--radius-sm, 0.25rem);
		color: #ff3366;
	}

	.critical-pulse-ring {
		position: absolute;
		top: 10px;
		right: 10px;
		width: 20px;
		height: 20px;
		border: 1px solid #ff3366;
		border-radius: var(--radius-sm, 0.25rem);
		animation: criticalPulse 1.5s ease-out infinite;
	}

	@keyframes criticalPulse {
		0% { transform: scale(1); opacity: 0.6; }
		100% { transform: scale(1.6); opacity: 0; }
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-3, 0.75rem);
		padding: var(--space-12, 3rem);
		text-align: center;
	}

	.empty-icon {
		position: relative;
		color: var(--neon-cyan, #00f5ff);
		opacity: 0.4;
	}

	.empty-pulse {
		position: absolute;
		inset: -10px;
		border: 1px solid var(--neon-cyan, #00f5ff);
		border-radius: 50%;
		animation: emptyPulse 2s ease-out infinite;
	}

	@keyframes emptyPulse {
		0% { transform: scale(0.8); opacity: 0.5; }
		100% { transform: scale(1.5); opacity: 0; }
	}

	.empty-title {
		font-size: var(--text-base, 1rem);
		font-weight: 500;
		color: var(--text-secondary, #94a3b8);
	}

	.empty-text {
		font-size: var(--text-sm, 0.875rem);
		color: var(--text-tertiary, #64748b);
	}

	.feed-footer {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-4, 1rem);
		padding: var(--space-3, 0.75rem);
		background: rgba(0, 0, 0, 0.2);
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.footer-stat {
		display: flex;
		align-items: center;
		gap: var(--space-2, 0.5rem);
	}

	.footer-label {
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
	}

	.footer-value {
		font-size: var(--text-xs, 0.75rem);
		font-weight: 600;
		color: var(--text-secondary, #94a3b8);
		font-family: var(--font-mono, monospace);
	}

	.footer-divider {
		width: 1px;
		height: 16px;
		background: rgba(255, 255, 255, 0.1);
	}

	.findings-feed--compact .finding-item {
		padding: var(--space-2, 0.5rem);
	}

	.findings-feed--compact .finding-title {
		font-size: var(--text-xs, 0.75rem);
	}

	.findings-feed--minimal .feed-header {
		padding: var(--space-3, 0.75rem);
	}

	.findings-feed--minimal .feed-title {
		font-size: var(--text-base, 1rem);
	}

	@media (prefers-reduced-motion: reduce) {
		.finding-item {
			animation: none;
			opacity: 1;
		}

		.icon-pulse,
		.header-racing-light::after,
		.new-indicator,
		.critical-pulse-ring,
		.empty-pulse,
		.stat-badge.critical {
			animation: none;
		}

		.finding-item:hover {
			transform: none;
		}
	}
</style>