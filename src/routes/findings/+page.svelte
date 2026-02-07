<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, slide, scale } from 'svelte/transition';
	import { cubicOut, backOut, elasticOut } from 'svelte/easing';
	import { 
		Search, Filter, Download, AlertTriangle, CheckCircle, Info, AlertCircle, 
		Shield, X, ChevronRight, Clock, Tag, Lightbulb, FileText, CheckCheck,
		SlidersHorizontal
	} from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import { findingsState } from '$state/findings.svelte';
	import type { Finding, Severity } from '$api/types';

	let searchQuery = $state('');
	let selectedSeverity = $state<Severity | 'all'>('all');
	let selectedBucket = $state<string | 'all'>('all');
	let selectedFinding = $state<Finding | null>(null);
	let pageReady = $state(false);
	let showPanel = $state(false);

	onMount(() => {
		setTimeout(() => pageReady = true, 100);
	});

	const filteredFindings = $derived(() => {
		let results = findingsState.findings;

		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			results = results.filter(f =>
				f.title.toLowerCase().includes(query) ||
				f.description.toLowerCase().includes(query) ||
				f.bucket.toLowerCase().includes(query)
			);
		}

		if (selectedSeverity !== 'all') {
			results = results.filter(f => f.severity === selectedSeverity);
		}

		if (selectedBucket !== 'all') {
			results = results.filter(f => f.bucket === selectedBucket);
		}

		return findingsState.sortBySeverity(results);
	});

	const uniqueBuckets = $derived(
		[...new Set(findingsState.findings.map(f => f.bucket))].sort()
	);

	const severityConfig: Record<Severity, { icon: typeof AlertTriangle; color: string; bgColor: string }> = {
		Critical: { icon: AlertTriangle, color: '#ff3366', bgColor: 'rgba(255, 51, 102, 0.1)' },
		High: { icon: AlertCircle, color: '#ff6b35', bgColor: 'rgba(255, 107, 53, 0.1)' },
		Medium: { icon: Info, color: '#ffaa00', bgColor: 'rgba(255, 170, 0, 0.1)' },
		Low: { icon: Info, color: '#00d4ff', bgColor: 'rgba(0, 212, 255, 0.1)' },
		Info: { icon: CheckCircle, color: '#00ffaa', bgColor: 'rgba(0, 255, 170, 0.1)' }
	};

	const severities: Severity[] = ['Critical', 'High', 'Medium', 'Low', 'Info'];

	function getSeverityCount(severity: Severity): number {
		return findingsState.findings.filter(f => f.severity === severity).length;
	}

	function formatTimestamp(timestamp: string): string {
		return new Date(timestamp).toLocaleString('en-US', {
			month: 'short',
			day: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function selectFinding(finding: Finding) {
		selectedFinding = finding;
		showPanel = true;
	}

	function closePanel() {
		showPanel = false;
		setTimeout(() => selectedFinding = null, 300);
	}

	function clearFilters() {
		selectedSeverity = 'all';
		selectedBucket = 'all';
		searchQuery = '';
	}

	let hasActiveFilters = $derived(
		selectedSeverity !== 'all' || selectedBucket !== 'all' || searchQuery.length > 0
	);
</script>

<div class="findings-page" class:ready={pageReady}>
	<!-- Ambient Background -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="ambient-orb orb-3"></div>
		<div class="grid-overlay"></div>
	</div>

	<!-- Header -->
	<header class="page-header glass-panel racing-trail">
		<div class="header-left">
			<div class="title-row">
				<div class="icon-wrapper" class:has-critical={getSeverityCount('Critical') > 0}>
					<Shield size={28} strokeWidth={1.5} />
					{#if getSeverityCount('Critical') > 0}
						<span class="critical-indicator"></span>
					{/if}
				</div>
				<div class="title-content">
					<GlowText as="h1" color="cyan" size="2xl">Findings</GlowText>
					<p class="subtitle">
						<span class="stat-highlight">{findingsState.totalCount}</span> findings detected
						{#if getSeverityCount('Critical') > 0}
							<span class="critical-alert">
								<AlertTriangle size={14} />
								{getSeverityCount('Critical')} critical
							</span>
						{/if}
					</p>
				</div>
			</div>
		</div>
		
		<div class="header-actions">
			<NeonButton variant="secondary">
				<Download size={18} />
				Export Report
			</NeonButton>
		</div>
	</header>

	<!-- Severity Stats Row -->
	<section class="stats-section">
		<div class="stats-row">
			{#each severities as severity, i}
				{@const count = getSeverityCount(severity)}
				{@const config = severityConfig[severity]}
				<button
					class="stat-card glass-panel"
					class:active={selectedSeverity === severity}
					class:has-items={count > 0}
					style="
						--severity-color: {config.color};
						--severity-bg: {config.bgColor};
						animation-delay: {i * 50}ms;
					"
					onclick={() => selectedSeverity = selectedSeverity === severity ? 'all' : severity}
				>
					<div class="stat-icon-wrapper">
						<svelte:component this={config.icon} size={22} />
					</div>
					<div class="stat-content">
						<span class="stat-value">{count}</span>
						<span class="stat-label">{severity}</span>
					</div>
					{#if selectedSeverity === severity}
						<div class="active-indicator"></div>
					{/if}
					{#if severity === 'Critical' && count > 0}
						<div class="pulse-ring"></div>
					{/if}
				</button>
			{/each}
		</div>
	</section>

	<!-- Filter Bar -->
	<section class="filter-section glass-panel">
		<div class="search-container">
			<div class="search-icon">
				<Search size={18} />
			</div>
			<input
				type="text"
				class="search-input"
				placeholder="Search findings by title, description, or bucket..."
				bind:value={searchQuery}
			/>
			{#if searchQuery}
				<button class="search-clear" onclick={() => searchQuery = ''}>
					<X size={16} />
				</button>
			{/if}
		</div>

		<div class="filter-divider"></div>

		<div class="filter-controls">
			<div class="filter-group">
				<SlidersHorizontal size={16} />
				<select bind:value={selectedBucket} class="filter-select">
					<option value="all">All Buckets</option>
					{#each uniqueBuckets as bucket}
						<option value={bucket}>{bucket}</option>
					{/each}
				</select>
			</div>

			{#if hasActiveFilters}
				<button 
					class="clear-filters-btn"
					onclick={clearFilters}
					transition:scale={{ duration: 200, easing: backOut }}
				>
					<X size={14} />
					Clear Filters
				</button>
			{/if}
		</div>

		<div class="results-count">
			<span class="count-value">{filteredFindings().length}</span>
			<span class="count-label">results</span>
		</div>
	</section>

	<!-- Main Content -->
	<div class="main-content" class:panel-open={showPanel}>
		<!-- Findings List -->
		<div class="findings-list">
			{#each filteredFindings() as finding, i (finding.id)}
				{@const config = severityConfig[finding.severity]}
				<button
					class="finding-card glass-panel"
					class:selected={selectedFinding?.id === finding.id}
					class:critical={finding.severity === 'Critical'}
					style="
						--severity-color: {config.color};
						--severity-bg: {config.bgColor};
						animation-delay: {Math.min(i * 30, 300)}ms;
					"
					onclick={() => selectFinding(finding)}
					in:fly={{ y: 20, duration: 300, delay: Math.min(i * 30, 300), easing: cubicOut }}
				>
					<!-- Severity Edge Indicator -->
					<div class="severity-edge"></div>

					<div class="finding-header">
						<StatusBadge severity={finding.severity} size="sm" />
						<span class="finding-time">
							<Clock size={12} />
							{formatTimestamp(finding.timestamp)}
						</span>
					</div>

					<h3 class="finding-title">{finding.title}</h3>
					<p class="finding-description">{finding.description}</p>

					<div class="finding-footer">
						<div class="finding-meta">
							<span class="finding-bucket">
								<Tag size={12} />
								{finding.bucket}
							</span>
							{#if finding.recommendation}
								<span class="recommendation-badge">
									<Lightbulb size={12} />
									1
								</span>
							{/if}
						</div>
						<div class="view-indicator">
							<ChevronRight size={16} />
						</div>
					</div>

					{#if finding.severity === 'Critical'}
						<div class="critical-pulse"></div>
					{/if}
				</button>
			{:else}
				<div class="empty-state" in:fade={{ duration: 300 }}>
					<div class="empty-icon-wrapper">
						<CheckCircle size={56} strokeWidth={1} />
						<div class="empty-glow"></div>
					</div>
					<h3>No Findings Match</h3>
					<p>Try adjusting your search or filter criteria</p>
					{#if hasActiveFilters}
						<NeonButton variant="secondary" size="sm" onclick={clearFilters}>
							Clear All Filters
						</NeonButton>
					{/if}
				</div>
			{/each}
		</div>

		<!-- Detail Panel -->
		{#if showPanel && selectedFinding}
			{@const config = severityConfig[selectedFinding.severity]}
			<aside 
				class="detail-panel glass-panel"
				style="--severity-color: {config.color};"
				transition:fly={{ x: 420, duration: 400, easing: backOut }}
			>
				<!-- Panel Header -->
				<div class="panel-header">
					<div class="panel-severity">
						<div class="severity-icon-large" style="--severity-color: {config.color};">
							<svelte:component this={config.icon} size={24} />
						</div>
						<StatusBadge severity={selectedFinding.severity} />
					</div>
					<button class="close-btn" onclick={closePanel} aria-label="Close panel">
						<X size={18} />
					</button>
				</div>

				<!-- Panel Content -->
				<div class="panel-content">
					<div class="content-header">
						<h2 class="detail-title">{selectedFinding.title}</h2>
						<p class="detail-description">{selectedFinding.description}</p>
					</div>

					<!-- Details Card -->
					<div class="info-card">
						<div class="info-card-header">
							<FileText size={16} />
							<span>Finding Details</span>
						</div>
						<div class="info-card-content">
							<div class="detail-row">
								<span class="label">
									<Tag size={14} />
									Bucket
								</span>
								<span class="value bucket-value">{selectedFinding.bucket}</span>
							</div>
							<div class="detail-row">
								<span class="label">
									<Clock size={14} />
									Detected
								</span>
								<span class="value">{formatTimestamp(selectedFinding.timestamp)}</span>
							</div>
							<div class="detail-row">
								<span class="label">
									<Shield size={14} />
									Finding ID
								</span>
								<span class="value mono">{selectedFinding.id}</span>
							</div>
						</div>
					</div>

					<!-- Recommendation -->
					{#if selectedFinding.recommendation}
						<div class="recommendations-card">
							<div class="recommendations-header">
								<Lightbulb size={16} />
								<span>Recommendation</span>
							</div>
							<div class="recommendations-list stagger-fade-in">
								<p class="rec-text">{selectedFinding.recommendation}</p>
							</div>
						</div>
					{/if}
				</div>

				<!-- Panel Actions -->
				<div class="panel-actions">
					<NeonButton variant="secondary" size="sm" fullWidth>
						<FileText size={16} />
						View Raw Data
					</NeonButton>
					<NeonButton variant="primary" size="sm" fullWidth>
						<CheckCheck size={16} />
						Mark Resolved
					</NeonButton>
				</div>
			</aside>
		{/if}
	</div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Page Container
	   ═══════════════════════════════════════════════════════════════════════════ */
	
	.findings-page {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
		min-height: 100%;
		opacity: 0;
		transform: translateY(20px);
		transition: all 0.6s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.findings-page.ready {
		opacity: 1;
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ambient Background
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: -1;
		overflow: hidden;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(100px);
		opacity: 0.3;
		animation: ambientDrift 12s ease-in-out infinite;
	}

	.orb-1 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, var(--neon-cyan, #00f5ff) 0%, transparent 70%);
		top: -150px;
		left: -150px;
	}

	.orb-2 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--neon-violet, #bf00ff) 0%, transparent 70%);
		bottom: -100px;
		right: -100px;
		animation-delay: -4s;
	}

	.orb-3 {
		width: 300px;
		height: 300px;
		background: radial-gradient(circle, #ff3366 0%, transparent 70%);
		top: 50%;
		right: 20%;
		opacity: 0.15;
		animation-delay: -8s;
	}

	@keyframes ambientDrift {
		0%, 100% { 
			transform: translate(0, 0) scale(1);
			opacity: 0.25;
		}
		33% {
			transform: translate(20px, -20px) scale(1.05);
			opacity: 0.35;
		}
		66% {
			transform: translate(-15px, 15px) scale(0.95);
			opacity: 0.3;
		}
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image: 
			linear-gradient(rgba(0, 245, 255, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 245, 255, 0.02) 1px, transparent 1px);
		background-size: 50px 50px;
		mask-image: radial-gradient(ellipse at center, black 0%, transparent 70%);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Glass Panel Base
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel {
		background: var(--glass-bg, rgba(10, 15, 30, 0.65));
		border: 1px solid var(--glass-border, rgba(0, 245, 255, 0.15));
		border-radius: var(--radius-xl, 1rem);
		backdrop-filter: blur(var(--glass-blur, 20px));
		-webkit-backdrop-filter: blur(var(--glass-blur, 20px));
		position: relative;
		overflow: hidden;
	}

	.glass-panel::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, 
			transparent 0%, 
			var(--neon-cyan, #00f5ff) 20%, 
			var(--neon-violet, #bf00ff) 80%, 
			transparent 100%
		);
		opacity: 0.5;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.page-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-5) var(--space-6);
		gap: var(--space-6);
	}

	.header-left {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.title-row {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.icon-wrapper {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 52px;
		height: 52px;
		background: linear-gradient(135deg, 
			rgba(0, 245, 255, 0.15) 0%, 
			rgba(191, 0, 255, 0.1) 100%
		);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-lg);
		color: var(--neon-cyan, #00f5ff);
		transition: all 0.3s ease;
	}

	.icon-wrapper.has-critical {
		border-color: rgba(255, 51, 102, 0.5);
		animation: criticalPulse 2s ease-in-out infinite;
	}

	@keyframes criticalPulse {
		0%, 100% {
			box-shadow: 0 0 20px rgba(255, 51, 102, 0.2);
		}
		50% {
			box-shadow: 0 0 40px rgba(255, 51, 102, 0.4);
		}
	}

	.critical-indicator {
		position: absolute;
		top: -4px;
		right: -4px;
		width: 14px;
		height: 14px;
		background: #ff3366;
		border: 2px solid var(--bg-primary, #0a0e1a);
		border-radius: 50%;
		animation: criticalBlink 1s ease-in-out infinite;
	}

	@keyframes criticalBlink {
		0%, 100% { opacity: 1; transform: scale(1); }
		50% { opacity: 0.6; transform: scale(1.1); }
	}

	.title-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.subtitle {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		color: var(--text-tertiary, #64748b);
		font-size: var(--text-sm);
		margin: 0;
	}

	.stat-highlight {
		color: var(--neon-cyan, #00f5ff);
		font-weight: 600;
	}

	.critical-alert {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		background: rgba(255, 51, 102, 0.15);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: var(--radius-full);
		color: #ff3366;
		font-size: var(--text-xs);
		font-weight: 600;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Stats Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.stats-section {
		display: flex;
	}

	.stats-row {
		display: flex;
		gap: var(--space-3);
		flex: 1;
	}

	.stat-card {
		flex: 1;
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-4);
		cursor: pointer;
		transition: all 0.3s var(--ease-luxury);
		opacity: 0;
		animation: fadeInUp 0.4s var(--ease-luxury) forwards;
	}

	@keyframes fadeInUp {
		from {
			opacity: 0;
			transform: translateY(15px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.stat-card:hover {
		border-color: var(--severity-color);
		transform: translateY(-2px);
		box-shadow: 0 8px 30px rgba(0, 0, 0, 0.2);
	}

	.stat-card.active {
		border-color: var(--severity-color);
		background: var(--severity-bg);
	}

	.stat-card.has-items .stat-icon-wrapper {
		color: var(--severity-color);
	}

	.stat-icon-wrapper {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		background: var(--severity-bg);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		transition: all 0.3s ease;
	}

	.stat-card.active .stat-icon-wrapper {
		color: var(--severity-color);
		box-shadow: 0 0 20px var(--severity-bg);
	}

	.stat-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
	}

	.stat-value {
		font-size: var(--text-2xl);
		font-weight: 700;
		color: var(--text-primary);
		font-variant-numeric: tabular-nums;
		line-height: 1;
	}

	.stat-card.has-items .stat-value {
		color: var(--severity-color);
	}

	.stat-label {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		font-weight: 500;
	}

	.active-indicator {
		position: absolute;
		bottom: 0;
		left: 50%;
		transform: translateX(-50%);
		width: 40%;
		height: 3px;
		background: var(--severity-color);
		border-radius: var(--radius-full) var(--radius-full) 0 0;
		box-shadow: 0 0 15px var(--severity-color);
	}

	.pulse-ring {
		position: absolute;
		inset: -2px;
		border: 2px solid var(--severity-color);
		border-radius: inherit;
		opacity: 0;
		animation: pulseRing 2s ease-out infinite;
	}

	@keyframes pulseRing {
		0% {
			transform: scale(1);
			opacity: 0.6;
		}
		100% {
			transform: scale(1.05);
			opacity: 0;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Filter Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.filter-section {
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-3) var(--space-5);
	}

	.search-container {
		flex: 1;
		display: flex;
		align-items: center;
		gap: var(--space-3);
		position: relative;
	}

	.search-icon {
		color: var(--text-tertiary);
		display: flex;
	}

	.search-input {
		flex: 1;
		background: transparent;
		border: none;
		color: var(--text-primary);
		font-size: var(--text-sm);
		padding: var(--space-2) 0;
	}

	.search-input:focus {
		outline: none;
	}

	.search-input::placeholder {
		color: var(--text-tertiary);
	}

	.search-clear {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: rgba(255, 255, 255, 0.05);
		border: none;
		border-radius: var(--radius-sm);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.search-clear:hover {
		background: rgba(255, 51, 102, 0.1);
		color: #ff3366;
	}

	.filter-divider {
		width: 1px;
		height: 32px;
		background: var(--border-secondary);
	}

	.filter-controls {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.filter-group {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--text-tertiary);
	}

	.filter-select {
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		padding: var(--space-2) var(--space-3);
		font-size: var(--text-sm);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.filter-select:hover {
		border-color: var(--neon-cyan);
	}

	.filter-select:focus {
		outline: none;
		border-color: var(--neon-cyan);
		box-shadow: 0 0 0 3px rgba(0, 245, 255, 0.15);
	}

	.clear-filters-btn {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-2) var(--space-3);
		background: rgba(255, 51, 102, 0.1);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: var(--radius-md);
		color: #ff3366;
		font-size: var(--text-sm);
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.clear-filters-btn:hover {
		background: rgba(255, 51, 102, 0.2);
		border-color: #ff3366;
	}

	.results-count {
		display: flex;
		align-items: baseline;
		gap: var(--space-1);
		padding-left: var(--space-4);
		border-left: 1px solid var(--border-secondary);
	}

	.count-value {
		font-size: var(--text-xl);
		font-weight: 700;
		color: var(--neon-cyan);
		font-variant-numeric: tabular-nums;
	}

	.count-label {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Main Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.main-content {
		display: flex;
		gap: var(--space-6);
		min-height: 500px;
		position: relative;
	}

	.main-content.panel-open .findings-list {
		margin-right: calc(420px + var(--space-6));
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Findings List
	   ═══════════════════════════════════════════════════════════════════════════ */

	.findings-list {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		transition: margin-right 0.4s var(--ease-luxury);
	}

	.finding-card {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		padding: var(--space-5);
		cursor: pointer;
		text-align: left;
		transition: all 0.3s var(--ease-luxury);
	}

	.finding-card:hover {
		border-color: var(--severity-color);
		transform: translateX(4px);
		box-shadow: 
			0 8px 30px rgba(0, 0, 0, 0.2),
			0 0 20px var(--severity-bg);
	}

	.finding-card.selected {
		border-color: var(--severity-color);
		background: var(--severity-bg);
	}

	.finding-card.critical {
		animation: criticalCardPulse 3s ease-in-out infinite;
	}

	@keyframes criticalCardPulse {
		0%, 100% {
			box-shadow: 0 0 10px rgba(255, 51, 102, 0.1);
		}
		50% {
			box-shadow: 0 0 25px rgba(255, 51, 102, 0.25);
		}
	}

	.severity-edge {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: var(--severity-color);
		border-radius: var(--radius-full) 0 0 var(--radius-full);
		opacity: 0.6;
		transition: opacity 0.3s ease;
	}

	.finding-card:hover .severity-edge {
		opacity: 1;
	}

	.finding-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.finding-time {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		font-family: var(--font-mono);
	}

	.finding-title {
		font-size: var(--text-base);
		font-weight: 600;
		color: var(--text-primary);
		margin: 0;
		line-height: 1.4;
	}

	.finding-description {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		margin: 0;
		line-height: 1.6;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.finding-footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-top: var(--space-1);
	}

	.finding-meta {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.finding-bucket {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		font-size: var(--text-xs);
		color: var(--neon-cyan);
		background: rgba(0, 245, 255, 0.1);
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-sm);
	}

	.recommendation-badge {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		font-size: var(--text-xs);
		color: var(--neon-electric, #00ffaa);
		background: rgba(0, 255, 170, 0.1);
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-sm);
	}

	.view-indicator {
		color: var(--text-tertiary);
		opacity: 0;
		transform: translateX(-5px);
		transition: all 0.3s ease;
	}

	.finding-card:hover .view-indicator {
		opacity: 1;
		transform: translateX(0);
		color: var(--severity-color);
	}

	.critical-pulse {
		position: absolute;
		top: var(--space-4);
		right: var(--space-4);
		width: 10px;
		height: 10px;
		background: #ff3366;
		border-radius: 50%;
		box-shadow: 0 0 10px #ff3366;
		animation: pulse 1.5s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { 
			opacity: 1; 
			transform: scale(1);
			box-shadow: 0 0 10px #ff3366;
		}
		50% { 
			opacity: 0.6; 
			transform: scale(1.2);
			box-shadow: 0 0 20px #ff3366;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Empty State
	   ═══════════════════════════════════════════════════════════════════════════ */

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-4);
		padding: var(--space-16);
		text-align: center;
	}

	.empty-icon-wrapper {
		position: relative;
		color: var(--neon-electric, #00ffaa);
	}

	.empty-glow {
		position: absolute;
		inset: -20px;
		background: radial-gradient(circle, rgba(0, 255, 170, 0.2) 0%, transparent 70%);
		filter: blur(20px);
	}

	.empty-state h3 {
		font-size: var(--text-xl);
		font-weight: 600;
		color: var(--text-secondary);
		margin: 0;
	}

	.empty-state p {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Detail Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.detail-panel {
		position: fixed;
		top: var(--space-6);
		right: var(--space-6);
		width: 420px;
		max-height: calc(100vh - var(--space-12));
		display: flex;
		flex-direction: column;
		z-index: var(--z-modal, 500);
		box-shadow: 
			0 0 80px rgba(0, 0, 0, 0.5),
			0 0 40px var(--severity-bg, rgba(0, 245, 255, 0.1));
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-5);
		border-bottom: 1px solid var(--glass-border);
	}

	.panel-severity {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.severity-icon-large {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: var(--severity-bg);
		border: 1px solid var(--severity-color);
		border-radius: var(--radius-md);
		color: var(--severity-color);
		box-shadow: 0 0 20px var(--severity-bg);
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: transparent;
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 51, 102, 0.1);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	.panel-content {
		flex: 1;
		padding: var(--space-5);
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: var(--space-5);
	}

	.content-header {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.detail-title {
		font-size: var(--text-xl);
		font-weight: 600;
		color: var(--text-primary);
		margin: 0;
		line-height: 1.3;
	}

	.detail-description {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		line-height: 1.7;
		margin: 0;
	}

	/* Info Card */
	.info-card {
		background: rgba(0, 0, 0, 0.2);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-lg);
		overflow: hidden;
	}

	.info-card-header {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		background: rgba(0, 245, 255, 0.05);
		border-bottom: 1px solid var(--border-secondary);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.info-card-content {
		padding: var(--space-2);
	}

	.detail-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-3);
		border-radius: var(--radius-md);
		transition: background 0.2s ease;
	}

	.detail-row:hover {
		background: rgba(0, 245, 255, 0.03);
	}

	.detail-row .label {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--text-sm);
		color: var(--text-tertiary);
	}

	.detail-row .value {
		font-size: var(--text-sm);
		color: var(--text-primary);
		font-weight: 500;
	}

	.detail-row .value.mono {
		font-family: var(--font-mono);
		font-size: var(--text-xs);
		color: var(--text-secondary);
	}

	.detail-row .value.bucket-value {
		color: var(--neon-cyan);
	}

	/* Recommendations Card */
	.recommendations-card {
		background: rgba(0, 255, 170, 0.03);
		border: 1px solid rgba(0, 255, 170, 0.15);
		border-radius: var(--radius-lg);
		overflow: hidden;
	}

	.recommendations-header {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		background: rgba(0, 255, 170, 0.05);
		border-bottom: 1px solid rgba(0, 255, 170, 0.1);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-electric, #00ffaa);
	}

	.rec-count {
		margin-left: auto;
		background: rgba(0, 255, 170, 0.15);
		padding: var(--space-0-5) var(--space-2);
		border-radius: var(--radius-full);
		font-size: var(--text-xs);
	}

	.recommendations-list {
		list-style: none;
		padding: var(--space-3);
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.recommendations-list li {
		display: flex;
		align-items: flex-start;
		gap: var(--space-3);
		padding: var(--space-3);
		background: rgba(0, 0, 0, 0.2);
		border-radius: var(--radius-md);
		opacity: 0;
		animation: fadeInUp 0.3s var(--ease-luxury) forwards;
	}

	.rec-marker {
		width: 6px;
		height: 6px;
		background: var(--neon-electric, #00ffaa);
		border-radius: 50%;
		margin-top: 6px;
		flex-shrink: 0;
		box-shadow: 0 0 8px var(--neon-electric, #00ffaa);
	}

	.rec-text {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		line-height: 1.5;
	}

	/* Panel Actions */
	.panel-actions {
		display: flex;
		gap: var(--space-3);
		padding: var(--space-4);
		border-top: 1px solid var(--glass-border);
		background: rgba(0, 0, 0, 0.2);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Racing Trail Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.racing-trail::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: -30%;
		width: 30%;
		height: 2px;
		background: linear-gradient(90deg, 
			transparent 0%, 
			var(--neon-violet, #bf00ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--neon-violet, #bf00ff);
		animation: racingLight 4s ease-in-out infinite;
		animation-delay: 2s;
	}

	@keyframes racingLight {
		0% { left: -30%; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { left: 130%; opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1400px) {
		.stats-row {
			flex-wrap: wrap;
		}
		
		.stat-card {
			flex: 1 1 calc(33.333% - var(--space-3));
			min-width: 140px;
		}
	}

	@media (max-width: 1200px) {
		.main-content.panel-open .findings-list {
			margin-right: 0;
		}

		.detail-panel {
			width: 100%;
			max-width: 450px;
		}
	}

	@media (max-width: 768px) {
		.page-header {
			flex-direction: column;
			align-items: flex-start;
			gap: var(--space-4);
		}

		.filter-section {
			flex-direction: column;
			gap: var(--space-3);
		}

		.search-container {
			width: 100%;
		}

		.filter-divider {
			display: none;
		}

		.filter-controls {
			width: 100%;
			justify-content: space-between;
		}

		.results-count {
			border-left: none;
			padding-left: 0;
		}

		.stat-card {
			flex: 1 1 calc(50% - var(--space-2));
		}

		.detail-panel {
			top: 0;
			right: 0;
			max-height: 100vh;
			border-radius: 0;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.findings-page,
		.stat-card,
		.finding-card {
			opacity: 1;
			transform: none;
			animation: none;
		}

		.ambient-orb,
		.racing-trail::after,
		.critical-indicator,
		.critical-pulse,
		.pulse-ring {
			animation: none;
		}

		.recommendations-list li {
			opacity: 1;
			animation: none;
		}
	}
</style>