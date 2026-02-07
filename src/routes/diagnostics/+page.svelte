<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, scale, slide } from 'svelte/transition';
	import { cubicOut, elasticOut, backOut } from 'svelte/easing';
	import { Play, Pause, RotateCcw, ChevronRight, Terminal, Zap, Activity, X } from 'lucide-svelte';
	import DiagnosticGrid from '$components/organisms/DiagnosticGrid.svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import ProgressBar from '$components/atoms/ProgressBar.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import { diagnosticsState } from '$state/diagnostics.svelte';
	import { sessionState } from '$state/session.svelte';
	import { executionState } from '$state/execution.svelte';
	import { listBuckets } from '$api/commands';
	import type { BucketInfo } from '$api/types';

	let selectedBucket = $state<BucketInfo | null>(null);
	let pageReady = $state(false);
	let showPanel = $state(false);

	onMount(async () => {
		// Trigger entrance animations
		setTimeout(() => pageReady = true, 100);
		
		// Load buckets from backend
		try {
			const buckets = await listBuckets();
			diagnosticsState.setBuckets(buckets);
		} catch (e) {
			console.error('Failed to load buckets:', e);
		}
	});

	function handleBucketClick(bucket: BucketInfo) {
		selectedBucket = bucket;
		showPanel = true;
		diagnosticsState.selectBucket(bucket.bucket_type);
	}

	function closePanel() {
		showPanel = false;
		setTimeout(() => selectedBucket = null, 300);
	}

	function startAllBuckets() {
		diagnosticsState.startRunAll();
		let index = 0;
		const buckets = diagnosticsState.buckets;
		const interval = setInterval(() => {
			if (index < buckets.length) {
				diagnosticsState.setBucketStatus(buckets[index].bucket_type, 'running');
				setTimeout(() => {
					diagnosticsState.setBucketStatus(buckets[index].bucket_type, 'completed');
				}, 1000);
				index++;
			} else {
				diagnosticsState.stopRunAll();
				clearInterval(interval);
			}
		}, 1500);
	}

	function resetDiagnostics() {
		diagnosticsState.resetStatuses();
		selectedBucket = null;
		showPanel = false;
	}

	// Computed values
	let progressPercent = $derived(Math.round(diagnosticsState.progress));
	let isActive = $derived(diagnosticsState.isRunningAll || diagnosticsState.completedCount > 0);
</script>

<div class="diagnostics-page" class:ready={pageReady}>
	<!-- Ambient Background Effects -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="grid-overlay"></div>
	</div>

	<!-- Header -->
	<header class="page-header glass-panel racing-trail">
		<div class="header-left">
			<div class="title-row">
				<div class="icon-wrapper pulse-neon">
					<Activity size={28} strokeWidth={1.5} />
				</div>
				<div class="title-content">
					<GlowText as="h1" color="cyan" size="2xl">Diagnostics</GlowText>
					<p class="subtitle">
						<span class="stat-highlight">{diagnosticsState.buckets.length}</span> Diagnostic Buckets across 
						<span class="stat-highlight">8</span> Tiers
					</p>
				</div>
			</div>
		</div>
		
		<div class="header-right">
			<div class="session-indicator" class:active={sessionState.hasActiveSessions}>
				<span class="indicator-dot"></span>
				<span class="indicator-text">
					{sessionState.hasActiveSessions ? 'Sessions Active' : 'No Sessions'}
				</span>
			</div>
			
			<div class="action-buttons">
				<NeonButton
					variant="secondary"
					onclick={resetDiagnostics}
					disabled={diagnosticsState.isRunningAll}
				>
					<RotateCcw size={18} />
					Reset
				</NeonButton>
				<NeonButton
					variant="primary"
					onclick={startAllBuckets}
					disabled={!sessionState.hasActiveSessions && diagnosticsState.buckets.length === 0}
					loading={diagnosticsState.isRunningAll}
				>
					{#if diagnosticsState.isRunningAll}
						<Pause size={18} />
						Running...
					{:else}
						<Play size={18} />
						Run All Buckets
					{/if}
				</NeonButton>
			</div>
		</div>
	</header>

	<!-- Progress Section -->
	{#if isActive}
		<section 
			class="progress-section glass-panel"
			transition:slide={{ duration: 400, easing: cubicOut }}
		>
			<div class="progress-header">
				<div class="progress-icon" class:spinning={diagnosticsState.isRunningAll}>
					<Zap size={20} />
				</div>
				<div class="progress-info">
					<span class="progress-label">Execution Progress</span>
					<span class="progress-stats">
						<span class="completed-count">{diagnosticsState.completedCount}</span>
						<span class="separator">/</span>
						<span class="total-count">{diagnosticsState.buckets.length}</span>
						<span class="unit">buckets</span>
					</span>
				</div>
				<div class="progress-percentage" class:complete={progressPercent === 100}>
					{progressPercent}%
				</div>
			</div>
			
			<div class="progress-bar-wrapper">
				<ProgressBar
					value={diagnosticsState.progress}
					max={100}
					color="gradient"
					size="md"
					animated={diagnosticsState.isRunningAll}
				/>
				<div class="progress-glow" style="width: {progressPercent}%"></div>
			</div>
			
			{#if diagnosticsState.isRunningAll}
				<div class="progress-status">
					<span class="status-text">Processing diagnostic buckets...</span>
					<div class="racing-dots">
						<span></span><span></span><span></span>
					</div>
				</div>
			{/if}
		</section>
	{/if}

	<!-- Main Content -->
	<div class="main-content" class:panel-open={showPanel}>
		<!-- Diagnostic Grid -->
		<section class="grid-section">
			<DiagnosticGrid onBucketClick={handleBucketClick} />
		</section>

		<!-- Detail Panel -->
		{#if showPanel && selectedBucket}
			<aside 
				class="detail-panel glass-panel"
				transition:fly={{ x: 400, duration: 400, easing: backOut }}
			>
				<!-- Panel Header -->
				<div class="panel-header">
					<div class="panel-title-row">
						<div class="bucket-icon">
							<Terminal size={20} />
						</div>
						<div class="panel-title-content">
							<h2>{selectedBucket.name}</h2>
							<span class="bucket-type">{selectedBucket.bucket_type}</span>
						</div>
					</div>
					<div class="panel-header-actions">
						<StatusBadge
							status={diagnosticsState.bucketStatuses.get(selectedBucket.bucket_type) === 'completed' 
								? 'Completed' 
								: diagnosticsState.bucketStatuses.get(selectedBucket.bucket_type) === 'running'
								? 'Running'
								: 'Pending'}
							size="sm"
						/>
						<button class="close-btn" onclick={closePanel} aria-label="Close panel">
							<X size={18} />
						</button>
					</div>
				</div>

				<!-- Panel Content -->
				<div class="panel-content">
					<!-- Tier Info Card -->
					<div class="info-card">
						<div class="info-card-header">
							<span class="info-label">Tier Classification</span>
						</div>
						<div class="tier-display">
							<span class="tier-badge">T{selectedBucket.tier}</span>
							<span class="tier-name">{selectedBucket.tier_name}</span>
						</div>
					</div>

					<!-- Commands Section -->
					<div class="commands-section">
						<div class="section-header">
							<h3>Commands</h3>
							<span class="command-count">{selectedBucket.commands.length}</span>
						</div>
						
						<ul class="command-list stagger-fade-in">
							{#each selectedBucket.commands as command, i}
								<li 
									class="command-item"
									style="animation-delay: {i * 50}ms"
								>
									<span class="command-index">{String(i + 1).padStart(2, '0')}</span>
									<code class="command-text">{command}</code>
									<button class="copy-btn" aria-label="Copy command">
										<ChevronRight size={14} />
									</button>
								</li>
							{/each}
						</ul>
					</div>
				</div>

				<!-- Panel Actions -->
				<div class="panel-actions">
					<NeonButton variant="secondary" size="sm" fullWidth onclick={() => {
						if (selectedBucket) {
							executionState.openForBucket(selectedBucket);
						}
					}}>
						<Activity size={16} />
						View Results
					</NeonButton>
					<NeonButton variant="primary" size="sm" fullWidth onclick={() => {
						if (selectedBucket) {
							executionState.openForBucket(selectedBucket);
							executionState.startExecution();

							// Simulate command execution
							selectedBucket.commands.forEach((cmd, i) => {
								setTimeout(() => {
									const cmdId = executionState.addCommand(cmd);
									executionState.startCommand(cmdId);

									setTimeout(() => {
										executionState.completeCommand(
											cmdId,
											`Simulated output for command: ${cmd}\n\nThis is a placeholder response.`,
											[]
										);

										if (i === selectedBucket!.commands.length - 1) {
											executionState.completeExecution();
											diagnosticsState.setBucketStatus(selectedBucket!.bucket_type, 'completed');
										}
									}, 500 + Math.random() * 1500);
								}, i * 800);
							});
						}
					}}>
						<Play size={16} />
						Run Bucket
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
	
	.diagnostics-page {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
		min-height: 100%;
		opacity: 0;
		transform: translateY(20px);
		transition: all 0.6s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.diagnostics-page.ready {
		opacity: 1;
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ambient Background Layer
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
		filter: blur(80px);
		opacity: 0.4;
		animation: ambientFloat 8s ease-in-out infinite;
	}

	.orb-1 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--neon-cyan, #00f5ff) 0%, transparent 70%);
		top: -100px;
		left: -100px;
		animation-delay: 0s;
	}

	.orb-2 {
		width: 300px;
		height: 300px;
		background: radial-gradient(circle, var(--neon-violet, #bf00ff) 0%, transparent 70%);
		bottom: -50px;
		right: -50px;
		animation-delay: -4s;
	}

	@keyframes ambientFloat {
		0%, 100% { 
			transform: translate(0, 0) scale(1); 
			opacity: 0.3;
		}
		50% { 
			transform: translate(30px, 20px) scale(1.1); 
			opacity: 0.5;
		}
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image: 
			linear-gradient(rgba(0, 245, 255, 0.03) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 245, 255, 0.03) 1px, transparent 1px);
		background-size: 60px 60px;
		mask-image: radial-gradient(ellipse at center, black 0%, transparent 70%);
		-webkit-mask-image: radial-gradient(ellipse at center, black 0%, transparent 70%);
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
		opacity: 0.6;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header Section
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
		border-radius: var(--radius-lg, 0.75rem);
		color: var(--neon-cyan, #00f5ff);
	}

	.pulse-neon {
		animation: iconPulse 3s ease-in-out infinite;
	}

	@keyframes iconPulse {
		0%, 100% {
			box-shadow: 
				0 0 20px rgba(0, 245, 255, 0.2),
				inset 0 0 20px rgba(0, 245, 255, 0.05);
		}
		50% {
			box-shadow: 
				0 0 30px rgba(0, 245, 255, 0.4),
				0 0 60px rgba(0, 245, 255, 0.2),
				inset 0 0 30px rgba(0, 245, 255, 0.1);
		}
	}

	.title-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.subtitle {
		color: var(--text-tertiary, #64748b);
		font-size: var(--text-sm, 0.875rem);
		margin: 0;
	}

	.stat-highlight {
		color: var(--neon-cyan, #00f5ff);
		font-weight: 600;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: var(--space-5);
	}

	.session-indicator {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-full, 9999px);
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
		transition: all 0.3s ease;
	}

	.session-indicator.active {
		border-color: rgba(0, 255, 170, 0.3);
		background: rgba(0, 255, 170, 0.05);
	}

	.session-indicator.active .indicator-text {
		color: var(--neon-electric, #00ffaa);
	}

	.indicator-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--text-tertiary, #64748b);
		transition: all 0.3s ease;
	}

	.session-indicator.active .indicator-dot {
		background: var(--neon-electric, #00ffaa);
		box-shadow: 0 0 10px var(--neon-electric, #00ffaa);
		animation: dotPulse 2s ease-in-out infinite;
	}

	@keyframes dotPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.action-buttons {
		display: flex;
		gap: var(--space-3);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Progress Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-section {
		padding: var(--space-5);
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
	}

	.progress-header {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.progress-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: linear-gradient(135deg, var(--neon-cyan, #00f5ff), var(--neon-violet, #bf00ff));
		border-radius: var(--radius-md, 0.5rem);
		color: var(--bg-primary, #0a0e1a);
	}

	.progress-icon.spinning {
		animation: spin 2s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.progress-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.progress-label {
		font-size: var(--text-sm, 0.875rem);
		color: var(--text-secondary, #a0aec0);
		font-weight: 500;
	}

	.progress-stats {
		display: flex;
		align-items: baseline;
		gap: var(--space-1);
		font-size: var(--text-sm, 0.875rem);
	}

	.completed-count {
		font-size: var(--text-xl, 1.25rem);
		font-weight: 700;
		color: var(--neon-cyan, #00f5ff);
		text-shadow: 0 0 20px rgba(0, 245, 255, 0.5);
	}

	.separator {
		color: var(--text-tertiary, #64748b);
	}

	.total-count {
		color: var(--text-secondary, #a0aec0);
		font-weight: 500;
	}

	.unit {
		color: var(--text-tertiary, #64748b);
		margin-left: var(--space-1);
	}

	.progress-percentage {
		font-size: var(--text-2xl, 1.5rem);
		font-weight: 700;
		color: var(--text-secondary, #a0aec0);
		font-variant-numeric: tabular-nums;
		transition: all 0.3s ease;
	}

	.progress-percentage.complete {
		color: var(--neon-electric, #00ffaa);
		text-shadow: 0 0 20px rgba(0, 255, 170, 0.5);
	}

	.progress-bar-wrapper {
		position: relative;
	}

	.progress-glow {
		position: absolute;
		bottom: -4px;
		left: 0;
		height: 8px;
		background: linear-gradient(90deg, var(--neon-cyan, #00f5ff), var(--neon-violet, #bf00ff));
		filter: blur(8px);
		opacity: 0.6;
		border-radius: var(--radius-full, 9999px);
		transition: width 0.5s ease;
	}

	.progress-status {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-3);
		padding-top: var(--space-2);
	}

	.status-text {
		font-size: var(--text-sm, 0.875rem);
		color: var(--text-tertiary, #64748b);
	}

	.racing-dots {
		display: flex;
		gap: var(--space-1);
	}

	.racing-dots span {
		width: 6px;
		height: 6px;
		background: var(--neon-cyan, #00f5ff);
		border-radius: 50%;
		animation: racingDot 1.4s ease-in-out infinite;
	}

	.racing-dots span:nth-child(2) { animation-delay: 0.2s; }
	.racing-dots span:nth-child(3) { animation-delay: 0.4s; }

	@keyframes racingDot {
		0%, 80%, 100% { 
			transform: scale(0.6);
			opacity: 0.4;
		}
		40% { 
			transform: scale(1);
			opacity: 1;
			box-shadow: 0 0 10px var(--neon-cyan, #00f5ff);
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Main Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.main-content {
		display: flex;
		gap: var(--space-6);
		align-items: flex-start;
		position: relative;
	}

	.grid-section {
		flex: 1;
		min-width: 0;
		transition: margin-right 0.4s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.main-content.panel-open .grid-section {
		margin-right: calc(380px + var(--space-6));
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Detail Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.detail-panel {
		position: fixed;
		top: var(--space-6);
		right: var(--space-6);
		width: 380px;
		max-height: calc(100vh - var(--space-12));
		display: flex;
		flex-direction: column;
		z-index: var(--z-modal, 500);
		box-shadow: 
			0 0 60px rgba(0, 0, 0, 0.4),
			0 0 40px rgba(0, 245, 255, 0.1);
	}

	.panel-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		padding: var(--space-5);
		border-bottom: 1px solid var(--glass-border, rgba(0, 245, 255, 0.15));
		gap: var(--space-3);
	}

	.panel-title-row {
		display: flex;
		align-items: flex-start;
		gap: var(--space-3);
		flex: 1;
		min-width: 0;
	}

	.bucket-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.2);
		border-radius: var(--radius-md, 0.5rem);
		color: var(--neon-cyan, #00f5ff);
		flex-shrink: 0;
	}

	.panel-title-content {
		flex: 1;
		min-width: 0;
	}

	.panel-title-content h2 {
		font-size: var(--text-lg, 1.125rem);
		font-weight: 600;
		color: var(--text-primary, #f0f4ff);
		margin: 0 0 var(--space-1) 0;
		line-height: 1.3;
	}

	.bucket-type {
		font-size: var(--text-xs, 0.75rem);
		color: var(--text-tertiary, #64748b);
		font-family: var(--font-mono, monospace);
	}

	.panel-header-actions {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-md, 0.5rem);
		color: var(--text-tertiary, #64748b);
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

	/* Info Card */
	.info-card {
		background: rgba(0, 245, 255, 0.03);
		border: 1px solid rgba(0, 245, 255, 0.1);
		border-radius: var(--radius-lg, 0.75rem);
		overflow: hidden;
	}

	.info-card-header {
		padding: var(--space-3) var(--space-4);
		background: rgba(0, 245, 255, 0.05);
		border-bottom: 1px solid rgba(0, 245, 255, 0.1);
	}

	.info-label {
		font-size: var(--text-xs, 0.75rem);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--text-tertiary, #64748b);
	}

	.tier-display {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-4);
	}

	.tier-badge {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: linear-gradient(135deg, var(--neon-cyan, #00f5ff), var(--neon-violet, #bf00ff));
		border-radius: var(--radius-md, 0.5rem);
		font-size: var(--text-lg, 1.125rem);
		font-weight: 700;
		color: var(--bg-primary, #0a0e1a);
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.3);
	}

	.tier-name {
		font-size: var(--text-base, 1rem);
		font-weight: 500;
		color: var(--text-primary, #f0f4ff);
	}

	/* Commands Section */
	.commands-section {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.section-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.section-header h3 {
		font-size: var(--text-sm, 0.875rem);
		font-weight: 600;
		color: var(--text-secondary, #a0aec0);
		margin: 0;
	}

	.command-count {
		display: flex;
		align-items: center;
		justify-content: center;
		min-width: 24px;
		height: 24px;
		padding: 0 var(--space-2);
		background: rgba(0, 245, 255, 0.1);
		border-radius: var(--radius-full, 9999px);
		font-size: var(--text-xs, 0.75rem);
		font-weight: 600;
		color: var(--neon-cyan, #00f5ff);
	}

	.command-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.command-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		background: var(--bg-secondary, #0f1424);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-md, 0.5rem);
		transition: all 0.2s ease;
		opacity: 0;
		animation: fadeInUp 0.4s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1)) forwards;
	}

	@keyframes fadeInUp {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.command-item:hover {
		border-color: rgba(0, 245, 255, 0.3);
		background: rgba(0, 245, 255, 0.05);
	}

	.command-index {
		font-size: var(--text-xs, 0.75rem);
		font-family: var(--font-mono, monospace);
		color: var(--text-tertiary, #64748b);
		font-weight: 500;
	}

	.command-text {
		flex: 1;
		font-size: var(--text-xs, 0.75rem);
		color: var(--neon-electric, #00ffaa);
		background: transparent;
		padding: 0;
		border: none;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.copy-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		color: var(--text-tertiary, #64748b);
		cursor: pointer;
		opacity: 0;
		transition: all 0.2s ease;
	}

	.command-item:hover .copy-btn {
		opacity: 1;
	}

	.copy-btn:hover {
		color: var(--neon-cyan, #00f5ff);
	}

	/* Panel Actions */
	.panel-actions {
		display: flex;
		gap: var(--space-3);
		padding: var(--space-4);
		border-top: 1px solid var(--glass-border, rgba(0, 245, 255, 0.15));
		background: rgba(0, 0, 0, 0.2);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Racing Trail Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.racing-trail {
		overflow: hidden;
	}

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
		animation: racingLightBottom 4s ease-in-out infinite;
		animation-delay: 2s;
	}

	@keyframes racingLightBottom {
		0% { left: -30%; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { left: 130%; opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive Adjustments
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1200px) {
		.main-content.panel-open .grid-section {
			margin-right: 0;
		}

		.detail-panel {
			width: 100%;
			max-width: 420px;
		}
	}

	@media (max-width: 768px) {
		.page-header {
			flex-direction: column;
			align-items: flex-start;
			gap: var(--space-4);
		}

		.header-right {
			width: 100%;
			flex-direction: column;
			gap: var(--space-3);
		}

		.action-buttons {
			width: 100%;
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
		.diagnostics-page {
			opacity: 1;
			transform: none;
			transition: none;
		}

		.ambient-orb,
		.racing-trail::after,
		.racing-dots span,
		.pulse-neon,
		.progress-icon.spinning {
			animation: none;
		}

		.command-item {
			opacity: 1;
			animation: none;
		}
	}
</style>