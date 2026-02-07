<script lang="ts">
	import { diagnosticsState, type BucketStatus } from '$state/diagnostics.svelte';
	import { findingsState } from '$state/findings.svelte';
	import { TIER_CONFIG } from '$api/types';
	import type { BucketType, BucketInfo } from '$api/types';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import { Terminal, AlertTriangle, CheckCircle, Loader2, ChevronRight } from 'lucide-svelte';

	interface Props {
		onBucketClick?: (bucket: BucketInfo) => void;
		variant?: 'default' | 'compact' | 'expanded';
		collapsible?: boolean;
	}

	let { onBucketClick, variant = 'default', collapsible = false }: Props = $props();

	let collapsedTiers = $state<Set<number>>(new Set());

	const bucketsByTier = $derived(diagnosticsState.bucketsByTier);

	function getBucketStatus(bucketType: BucketType): BucketStatus {
		return diagnosticsState.bucketStatuses.get(bucketType) ?? 'idle';
	}

	function getFindingsCount(bucketType: BucketType): number {
		return findingsState.getByBucket(bucketType).length;
	}

	function getCriticalCount(bucketType: BucketType): number {
		return findingsState.getByBucket(bucketType).filter(f => f.severity === 'Critical').length;
	}

	function getTierColor(tier: number): string {
		return TIER_CONFIG[tier as keyof typeof TIER_CONFIG]?.color ?? '#00f5ff';
	}

	function getTierName(tier: number): string {
		return TIER_CONFIG[tier as keyof typeof TIER_CONFIG]?.name ?? `Tier ${tier}`;
	}

	function getTierStats(buckets: BucketInfo[]) {
		let running = 0, completed = 0, failed = 0;
		buckets.forEach(b => {
			const status = getBucketStatus(b.bucket_type);
			if (status === 'running') running++;
			else if (status === 'completed') completed++;
			else if (status === 'failed') failed++;
		});
		return { running, completed, failed };
	}

	function toggleTier(tier: number) {
		if (!collapsible) return;
		const newSet = new Set(collapsedTiers);
		if (newSet.has(tier)) newSet.delete(tier);
		else newSet.add(tier);
		collapsedTiers = newSet;
	}
</script>

<div class="diagnostic-grid diagnostic-grid--{variant}">
	{#each Array.from(bucketsByTier.entries()).sort((a, b) => a[0] - b[0]) as [tier, buckets], tierIndex}
		{@const tierColor = getTierColor(tier)}
		{@const tierStats = getTierStats(buckets)}
		{@const isCollapsed = collapsedTiers.has(tier)}
		
		<section 
			class="tier-section"
			class:collapsed={isCollapsed}
			style="--tier-color: {tierColor}; animation-delay: {tierIndex * 100}ms"
		>
			<!-- Tier Header -->
			<header 
				class="tier-header"
				class:clickable={collapsible}
				onclick={() => toggleTier(tier)}
				role={collapsible ? 'button' : undefined}
				tabindex={collapsible ? 0 : undefined}
			>
				<div class="tier-badge">
					<span class="tier-number">T{tier}</span>
					<div class="tier-glow"></div>
				</div>
				
				<div class="tier-info">
					<h3 class="tier-name">{getTierName(tier)}</h3>
					<div class="tier-meta">
						<span class="bucket-count">{buckets.length} buckets</span>
						{#if tierStats.running > 0}
							<span class="tier-stat running"><Loader2 size={12} class="spinning" /> {tierStats.running}</span>
						{/if}
						{#if tierStats.completed > 0}
							<span class="tier-stat completed"><CheckCircle size={12} /> {tierStats.completed}</span>
						{/if}
						{#if tierStats.failed > 0}
							<span class="tier-stat failed"><AlertTriangle size={12} /> {tierStats.failed}</span>
						{/if}
					</div>
				</div>

				{#if collapsible}
					<div class="tier-toggle" class:rotated={!isCollapsed}>
						<ChevronRight size={20} />
					</div>
				{/if}

				<!-- Racing light -->
				<div class="header-racing-light"></div>
			</header>

			<!-- Bucket Cards Grid -->
			{#if !isCollapsed}
				<div class="bucket-cards">
					{#each buckets as bucket, index}
						{@const status = getBucketStatus(bucket.bucket_type)}
						{@const findingsCount = getFindingsCount(bucket.bucket_type)}
						{@const criticalCount = getCriticalCount(bucket.bucket_type)}
						
						<button
							class="bucket-card"
							class:running={status === 'running'}
							class:completed={status === 'completed'}
							class:failed={status === 'failed'}
							class:selected={diagnosticsState.selectedBucket === bucket.bucket_type}
							class:has-critical={criticalCount > 0}
							style="animation-delay: {tierIndex * 100 + index * 40}ms"
							onclick={() => onBucketClick?.(bucket)}
						>
							<!-- Card Content -->
							<div class="bucket-header">
								<span class="bucket-name">{bucket.name}</span>
								<div class="status-indicator status-{status}">
									{#if status === 'running'}
										<Loader2 size={14} class="spinning" />
									{:else if status === 'completed'}
										<CheckCircle size={14} />
									{:else if status === 'failed'}
										<AlertTriangle size={14} />
									{/if}
								</div>
							</div>

							<div class="bucket-stats">
								<span class="stat-item commands">
									<Terminal size={12} />
									{bucket.commands.length}
								</span>
								{#if findingsCount > 0}
									<span class="stat-item findings" class:critical={criticalCount > 0}>
										<AlertTriangle size={12} />
										{findingsCount}
									</span>
								{/if}
							</div>

							<!-- Progress indicator -->
							{#if status === 'running'}
								<div class="running-progress">
									<div class="scan-line"></div>
								</div>
							{/if}

							<!-- Hover glow -->
							<div class="card-glow"></div>

							<!-- Critical pulse -->
							{#if criticalCount > 0}
								<div class="critical-pulse"></div>
							{/if}
						</button>
					{/each}
				</div>
			{/if}

			<!-- Section glow -->
			<div class="section-glow"></div>
		</section>
	{/each}
</div>

<style>
	.diagnostic-grid {
		display: flex;
		flex-direction: column;
		gap: var(--space-5, 1.25rem);
	}

	.tier-section {
		position: relative;
		background: rgba(10, 15, 30, 0.8);
		border: 1px solid color-mix(in srgb, var(--tier-color) 30%, transparent);
		border-radius: var(--radius-xl, 1rem);
		padding: var(--space-4, 1rem);
		overflow: hidden;
		opacity: 0;
		animation: sectionIn 0.4s ease forwards;
	}

	@keyframes sectionIn {
		from { opacity: 0; transform: translateY(20px); }
		to { opacity: 1; transform: translateY(0); }
	}

	.section-glow {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 100px;
		background: radial-gradient(ellipse at top, color-mix(in srgb, var(--tier-color) 8%, transparent), transparent);
		pointer-events: none;
	}

	.tier-header {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4, 1rem);
		padding-bottom: var(--space-4, 1rem);
		margin-bottom: var(--space-4, 1rem);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		z-index: 1;
	}

	.tier-header.clickable {
		cursor: pointer;
	}

	.tier-header.clickable:hover .tier-badge {
		transform: scale(1.05);
	}

	.tier-badge {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: var(--tier-color);
		border-radius: var(--radius-lg, 0.5rem);
		transition: transform 0.2s ease;
	}

	.tier-number {
		font-size: var(--text-sm, 0.875rem);
		font-weight: 700;
		color: var(--bg-primary, #0a0e1a);
	}

	.tier-glow {
		position: absolute;
		inset: -4px;
		background: var(--tier-color);
		border-radius: inherit;
		filter: blur(10px);
		opacity: 0.4;
		z-index: -1;
	}

	.tier-info {
		flex: 1;
		min-width: 0;
	}

	.tier-name {
		font-size: var(--text-lg, 1.125rem);
		font-weight: 600;
		color: var(--tier-color);
		margin: 0;
		text-shadow: 0 0 20px color-mix(in srgb, var(--tier-color) 50%, transparent);
	}

	.tier-meta {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
		margin-top: var(--space-1, 0.25rem);
	}

	.bucket-count {
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
	}

	.tier-stat {
		display: flex;
		align-items: center;
		gap: var(--space-1, 0.25rem);
		font-size: var(--text-xs, 0.75rem);
		padding: 2px 6px;
		border-radius: var(--radius-sm, 0.25rem);
	}

	.tier-stat.running {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}

	.tier-stat.completed {
		color: #00f5ff;
		background: rgba(0, 245, 255, 0.1);
	}

	.tier-stat.failed {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.1);
	}

	.tier-toggle {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		color: var(--text-tertiary, #64748b);
		transition: transform 0.2s ease;
	}

	.tier-toggle.rotated {
		transform: rotate(90deg);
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
		background: linear-gradient(90deg, transparent, var(--tier-color), transparent);
		animation: racingLight 3s ease-in-out infinite;
	}

	@keyframes racingLight {
		0%, 100% { left: -30%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	.bucket-cards {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
		gap: var(--space-3, 0.75rem);
		position: relative;
		z-index: 1;
	}

	.diagnostic-grid--compact .bucket-cards {
		grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
		gap: var(--space-2, 0.5rem);
	}

	.diagnostic-grid--expanded .bucket-cards {
		grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
	}

	.bucket-card {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-2, 0.5rem);
		padding: var(--space-3, 0.75rem);
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: var(--radius-lg, 0.5rem);
		cursor: pointer;
		text-align: left;
		overflow: hidden;
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1);
		opacity: 0;
		animation: cardIn 0.3s ease forwards;
	}

	@keyframes cardIn {
		from { opacity: 0; transform: translateY(10px) scale(0.98); }
		to { opacity: 1; transform: translateY(0) scale(1); }
	}

	.bucket-card:hover {
		border-color: var(--tier-color);
		transform: translateY(-3px);
	}

	.bucket-card:hover .card-glow {
		opacity: 1;
	}

	.bucket-card.selected {
		border-color: var(--neon-cyan, #00f5ff);
		background: rgba(0, 245, 255, 0.05);
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.2);
	}

	.bucket-card.running {
		border-color: rgba(0, 255, 170, 0.5);
	}

	.bucket-card.completed {
		border-color: rgba(0, 245, 255, 0.3);
	}

	.bucket-card.failed {
		border-color: rgba(255, 51, 102, 0.5);
	}

	.bucket-card.has-critical {
		animation: criticalPulse 2s ease-in-out infinite;
	}

	@keyframes criticalPulse {
		0%, 100% { box-shadow: 0 0 0 0 rgba(255, 51, 102, 0.3); }
		50% { box-shadow: 0 0 15px rgba(255, 51, 102, 0.4); }
	}

	.card-glow {
		position: absolute;
		top: 0;
		right: 0;
		width: 80px;
		height: 80px;
		background: radial-gradient(circle, color-mix(in srgb, var(--tier-color) 15%, transparent), transparent 70%);
		opacity: 0;
		transition: opacity 0.3s ease;
		pointer-events: none;
	}

	.bucket-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: var(--space-2, 0.5rem);
	}

	.bucket-name {
		font-size: var(--text-sm, 0.875rem);
		font-weight: 500;
		color: var(--text-primary, #f1f5f9);
		line-height: 1.3;
	}

	.status-indicator {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		border-radius: var(--radius-sm, 0.25rem);
		flex-shrink: 0;
	}

	.status-indicator.status-idle {
		background: rgba(255, 255, 255, 0.05);
		color: var(--text-tertiary, #64748b);
	}

	.status-indicator.status-running {
		background: rgba(0, 255, 170, 0.15);
		color: #00ffaa;
	}

	.status-indicator.status-completed {
		background: rgba(0, 245, 255, 0.15);
		color: #00f5ff;
	}

	.status-indicator.status-failed {
		background: rgba(255, 51, 102, 0.15);
		color: #ff3366;
	}

	.bucket-stats {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
	}

	.stat-item {
		display: flex;
		align-items: center;
		gap: var(--space-1, 0.25rem);
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
	}

	.stat-item.commands {
		color: var(--text-secondary, #94a3b8);
	}

	.stat-item.findings {
		color: #ffaa00;
	}

	.stat-item.findings.critical {
		color: #ff3366;
	}

	.running-progress {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: rgba(255, 255, 255, 0.05);
		overflow: hidden;
	}

	.scan-line {
		position: absolute;
		top: 0;
		left: -50%;
		width: 50%;
		height: 100%;
		background: linear-gradient(90deg, transparent, #00ffaa, transparent);
		box-shadow: 0 0 10px #00ffaa;
		animation: scanLine 1.2s ease-in-out infinite;
	}

	@keyframes scanLine {
		0% { left: -50%; }
		100% { left: 100%; }
	}

	.critical-pulse {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 6px;
		height: 6px;
		background: #ff3366;
		border-radius: 50%;
		animation: pulse 1.5s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; box-shadow: 0 0 0 0 rgba(255, 51, 102, 0.5); }
		50% { opacity: 0.7; box-shadow: 0 0 0 6px rgba(255, 51, 102, 0); }
	}

	:global(.spinning) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.tier-section.collapsed {
		padding-bottom: var(--space-4, 1rem);
	}

	.tier-section.collapsed .tier-header {
		border-bottom: none;
		margin-bottom: 0;
		padding-bottom: 0;
	}

	@media (max-width: 600px) {
		.bucket-cards {
			grid-template-columns: 1fr;
		}

		.tier-meta {
			flex-wrap: wrap;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.tier-section,
		.bucket-card {
			animation: none;
			opacity: 1;
		}

		.header-racing-light::after,
		.scan-line,
		.critical-pulse,
		:global(.spinning) {
			animation: none;
		}

		.bucket-card.has-critical {
			animation: none;
			box-shadow: 0 0 10px rgba(255, 51, 102, 0.3);
		}
	}
</style>