<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, scale } from 'svelte/transition';
	import { cubicOut, backOut } from 'svelte/easing';
	import { 
		X, Play, RefreshCw, Terminal, AlertTriangle, CheckCircle, Clock,
		ChevronRight, Zap, Activity, FileText, Eye
	} from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import ProgressBar from '$components/atoms/ProgressBar.svelte';
	import type { BucketInfo, CommandResult, Finding } from '$api/types';
	import { diagnosticsState } from '$state/diagnostics.svelte';
	import { findingsState } from '$state/findings.svelte';

	interface Props {
		isOpen: boolean;
		bucket: BucketInfo | null;
		onClose: () => void;
		onRun?: (bucketType: string) => void;
	}

	let { isOpen, bucket, onClose, onRun }: Props = $props();

	let activeTab = $state<'overview' | 'commands' | 'findings' | 'output'>('overview');
	let isRunning = $state(false);
	let modalReady = $state(false);

	$effect(() => {
		if (isOpen) {
			modalReady = false;
			setTimeout(() => modalReady = true, 50);
			document.body.style.overflow = 'hidden';
		} else {
			document.body.style.overflow = '';
		}
	});

	const bucketStatus = $derived(
		bucket ? diagnosticsState.bucketStatuses.get(bucket.bucket_type) : undefined
	);

	const bucketFindings = $derived(
		bucket ? findingsState.findings.filter(f => f.bucket === bucket.bucket_type) : []
	);

	const commandResults = $derived(
		bucket ? diagnosticsState.commandResults.filter(r => r.bucket_type === bucket.bucket_type) : []
	);

	const criticalCount = $derived(
		bucketFindings.filter(f => f.severity === 'Critical').length
	);

	function getTierColor(tier: number): string {
		const colors: Record<number, string> = {
			1: '#00f5ff', 2: '#00e5ff', 3: '#00d4ff', 4: '#00c3ff',
			5: '#00b2ff', 6: '#00a1ff', 7: '#0090ff', 8: '#007fff'
		};
		return colors[tier] || '#00f5ff';
	}

	async function runBucket() {
		if (!bucket) return;
		isRunning = true;
		try {
			onRun?.(bucket.bucket_type);
		} finally {
			isRunning = false;
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') onClose();
	}

	function handleOverlayClick(event: MouseEvent) {
		if (event.target === event.currentTarget) onClose();
	}

	const tabs = [
		{ id: 'overview' as const, label: 'Overview', icon: Activity },
		{ id: 'commands' as const, label: 'Commands', icon: Terminal, count: bucket?.commands.length },
		{ id: 'findings' as const, label: 'Findings', icon: AlertTriangle, count: bucketFindings.length },
		{ id: 'output' as const, label: 'Output', icon: Eye }
	];
</script>

<svelte:window on:keydown={handleKeydown} />

{#if isOpen && bucket}
	<div
		class="modal-overlay"
		class:ready={modalReady}
		onclick={handleOverlayClick}
		role="dialog"
		aria-modal="true"
		tabindex="-1"
		transition:fade={{ duration: 200 }}
	>
		<div class="ambient-layer">
			<div class="ambient-orb orb-1" style="--orb-color: {getTierColor(bucket.tier)}"></div>
			<div class="ambient-orb orb-2"></div>
		</div>

		<div class="modal-content glass-panel" onclick={(e) => e.stopPropagation()} transition:fly={{ y: 30, duration: 300, easing: backOut }}>
			<div class="racing-light-top"></div>

			<header class="modal-header" style="--tier-color: {getTierColor(bucket.tier)}">
				<div class="header-left">
					<div class="tier-badge">
						<span class="tier-number">T{bucket.tier}</span>
						<div class="tier-glow"></div>
					</div>
					<div class="header-text">
						<GlowText as="h2" color="cyan" size="lg">{bucket.name}</GlowText>
						<span class="tier-name">{bucket.tier_name}</span>
					</div>
				</div>
				<div class="header-right">
					{#if bucketStatus}
						<StatusBadge status={bucketStatus === 'completed' ? 'Completed' : bucketStatus === 'running' ? 'Running' : 'Pending'} size="sm" pulse={bucketStatus === 'running'} showIcon />
					{/if}
					<button class="close-btn" onclick={onClose} aria-label="Close modal"><X size={20} strokeWidth={1.5} /></button>
				</div>
			</header>

			<nav class="modal-tabs" role="tablist">
				{#each tabs as tab, i}
					<button class="tab" class:active={activeTab === tab.id} onclick={() => activeTab = tab.id} role="tab" style="animation-delay: {i * 50}ms">
						<svelte:component this={tab.icon} size={16} strokeWidth={1.5} />
						<span class="tab-label">{tab.label}</span>
						{#if tab.count !== undefined}<span class="tab-count">{tab.count}</span>{/if}
						{#if activeTab === tab.id}<div class="tab-indicator"></div>{/if}
					</button>
				{/each}
			</nav>

			<div class="modal-body" role="tabpanel">
				{#if activeTab === 'overview'}
					<div class="overview-content" in:fly={{ x: 20, duration: 200, delay: 50 }}>
						<div class="stats-grid">
							<div class="stat-card" style="--stat-color: #00f5ff">
								<div class="stat-icon"><Terminal size={22} strokeWidth={1.5} /></div>
								<div class="stat-info"><span class="stat-value">{bucket.commands.length}</span><span class="stat-label">Commands</span></div>
							</div>
							<div class="stat-card" style="--stat-color: {criticalCount > 0 ? '#ff3366' : '#ffaa00'}">
								<div class="stat-icon"><AlertTriangle size={22} strokeWidth={1.5} /></div>
								<div class="stat-info"><span class="stat-value">{bucketFindings.length}</span><span class="stat-label">Findings</span></div>
								{#if criticalCount > 0}<div class="stat-alert"></div>{/if}
							</div>
							<div class="stat-card" style="--stat-color: #bf00ff">
								<div class="stat-icon"><Clock size={22} strokeWidth={1.5} /></div>
								<div class="stat-info"><span class="stat-value">~30s</span><span class="stat-label">Duration</span></div>
							</div>
							<div class="stat-card" style="--stat-color: #00ffaa">
								<div class="stat-icon"><CheckCircle size={22} strokeWidth={1.5} /></div>
								<div class="stat-info"><span class="stat-value">{commandResults.filter(r => r.success).length}/{commandResults.length || bucket.commands.length}</span><span class="stat-label">Success</span></div>
							</div>
						</div>

						{#if bucketStatus === 'running'}
							<div class="progress-section glass-inner">
								<div class="progress-header">
									<div class="progress-title"><Zap size={16} class="pulse-icon" /><span>Running diagnostics...</span></div>
									<span class="progress-percent">{Math.round((commandResults.length / bucket.commands.length) * 100)}%</span>
								</div>
								<ProgressBar value={commandResults.length} max={bucket.commands.length} color="gradient" size="md" animated />
							</div>
						{/if}

						<div class="description-section">
							<h4 class="section-title"><FileText size={16} />Description</h4>
							<p class="description-text">This diagnostic bucket collects and analyzes data related to <strong>{bucket.tier_name.toLowerCase()}</strong>. It executes {bucket.commands.length} commands to assess the health and configuration of the firewall.</p>
						</div>

						<div class="findings-preview-section">
							<h4 class="section-title"><AlertTriangle size={16} />Recent Findings</h4>
							{#if bucketFindings.length > 0}
								<div class="findings-preview-list">
									{#each bucketFindings.slice(0, 3) as finding, i}
										<div class="finding-preview-card" style="animation-delay: {i * 100}ms">
											<StatusBadge severity={finding.severity} size="sm" />
											<span class="finding-preview-title">{finding.title}</span>
											<ChevronRight size={16} class="finding-arrow" />
										</div>
									{/each}
									{#if bucketFindings.length > 3}
										<button class="view-all-btn" onclick={() => activeTab = 'findings'}>View all {bucketFindings.length} findings<ChevronRight size={16} /></button>
									{/if}
								</div>
							{:else}
								<div class="no-findings glass-inner"><CheckCircle size={24} /><span>No findings detected yet</span></div>
							{/if}
						</div>
					</div>

				{:else if activeTab === 'commands'}
					<div class="commands-content" in:fly={{ x: 20, duration: 200, delay: 50 }}>
						<div class="commands-list">
							{#each bucket.commands as command, index}
								{@const result = commandResults.find(r => r.command === command)}
								<div class="command-item" class:completed={result?.success} class:failed={result && !result.success} class:running={bucketStatus === 'running' && !result} style="animation-delay: {index * 30}ms">
									<div class="command-index">
										{#if result?.success}<CheckCircle size={16} />
										{:else if result && !result.success}<AlertTriangle size={16} />
										{:else if bucketStatus === 'running' && !result}<RefreshCw size={16} class="spinning" />
										{:else}<span>{index + 1}</span>{/if}
									</div>
									<div class="command-info">
										<code class="command-text">{command}</code>
										{#if result}
											<div class="command-meta">
												{#if result.success}<span class="meta-success">Completed in {result.duration_ms}ms</span>
												{:else}<span class="meta-error">{result.error || 'Command failed'}</span>{/if}
											</div>
										{/if}
									</div>
								</div>
							{/each}
						</div>
					</div>

				{:else if activeTab === 'findings'}
					<div class="findings-content" in:fly={{ x: 20, duration: 200, delay: 50 }}>
						{#if bucketFindings.length > 0}
							<div class="findings-list">
								{#each bucketFindings as finding, i}
									<article class="finding-card" class:critical={finding.severity === 'Critical'} class:high={finding.severity === 'High'} style="animation-delay: {i * 50}ms">
										<header class="finding-card-header">
											<StatusBadge severity={finding.severity} size="sm" showIcon />
											<time class="finding-time">{new Date(finding.timestamp).toLocaleTimeString()}</time>
										</header>
										<h4 class="finding-card-title">{finding.title}</h4>
										<p class="finding-card-desc">{finding.description}</p>
										{#if finding.recommendation}
											<div class="finding-recommendations">
												<span class="rec-label">Recommendation</span>
												<p class="rec-text">{finding.recommendation}</p>
											</div>
										{/if}
									</article>
								{/each}
							</div>
						{:else}
							<div class="empty-state"><div class="empty-icon"><CheckCircle size={56} strokeWidth={1} /></div><h3>No Findings</h3><p>No issues detected in this bucket</p></div>
						{/if}
					</div>

				{:else if activeTab === 'output'}
					<div class="output-content" in:fly={{ x: 20, duration: 200, delay: 50 }}>
						{#if commandResults.length > 0}
							<div class="output-viewer">
								{#each commandResults as result, i}
									<div class="output-block" style="animation-delay: {i * 50}ms">
										<header class="output-header">
											<code class="output-command">{result.command}</code>
											<div class="output-meta">
												<span class="output-duration">{result.duration_ms}ms</span>
												{#if result.success}<CheckCircle size={14} class="text-green" />{:else}<AlertTriangle size={14} class="text-red" />{/if}
											</div>
										</header>
										<pre class="output-text">{result.raw_output || 'No output'}</pre>
									</div>
								{/each}
							</div>
						{:else}
							<div class="empty-state"><div class="empty-icon"><Terminal size={56} strokeWidth={1} /></div><h3>No Output Yet</h3><p>Run the bucket to see command output</p></div>
						{/if}
					</div>
				{/if}
			</div>

			<footer class="modal-footer">
				<NeonButton variant="ghost" onclick={onClose}>Close</NeonButton>
				<NeonButton variant="primary" onclick={runBucket} loading={isRunning || bucketStatus === 'running'} disabled={bucketStatus === 'running'}>
					{#if bucketStatus === 'running'}<RefreshCw size={18} class="spinning" />Running...
					{:else if bucketStatus === 'completed'}<RefreshCw size={18} />Re-run Bucket
					{:else}<Play size={18} />Run Bucket{/if}
				</NeonButton>
			</footer>

			<div class="racing-light-bottom"></div>
		</div>
	</div>
{/if}

<style>
	.modal-overlay{position:fixed;inset:0;background:rgba(5,10,20,0.85);backdrop-filter:blur(8px);-webkit-backdrop-filter:blur(8px);display:flex;align-items:center;justify-content:center;z-index:1000;padding:var(--space-4);opacity:0;transition:opacity 0.2s ease}.modal-overlay.ready{opacity:1}
	.ambient-layer{position:fixed;inset:0;pointer-events:none;overflow:hidden}.ambient-orb{position:absolute;border-radius:50%;filter:blur(100px);opacity:0.3}.orb-1{width:400px;height:400px;background:radial-gradient(circle,var(--orb-color,#00f5ff) 0%,transparent 70%);top:10%;right:20%;animation:orbFloat 8s ease-in-out infinite}.orb-2{width:300px;height:300px;background:radial-gradient(circle,#bf00ff 0%,transparent 70%);bottom:20%;left:20%;animation:orbFloat 10s ease-in-out infinite reverse}@keyframes orbFloat{0%,100%{transform:translate(0,0) scale(1);opacity:0.2}50%{transform:translate(30px,-20px) scale(1.1);opacity:0.35}}
	.modal-content{position:relative;width:100%;max-width:720px;max-height:85vh;background:rgba(10,15,30,0.9);border:1px solid rgba(0,245,255,0.2);border-radius:var(--radius-xl,1rem);display:flex;flex-direction:column;overflow:hidden;box-shadow:0 0 40px rgba(0,245,255,0.15),0 25px 50px rgba(0,0,0,0.5)}.glass-panel::before{content:'';position:absolute;top:0;left:0;right:0;height:1px;background:linear-gradient(90deg,transparent 0%,rgba(0,245,255,0.5) 30%,rgba(191,0,255,0.5) 70%,transparent 100%)}
	.racing-light-top,.racing-light-bottom{position:absolute;left:0;right:0;height:2px;overflow:hidden}.racing-light-top{top:0}.racing-light-bottom{bottom:0}.racing-light-top::after,.racing-light-bottom::after{content:'';position:absolute;width:40%;height:100%;background:linear-gradient(90deg,transparent 0%,var(--neon-cyan,#00f5ff) 50%,transparent 100%);box-shadow:0 0 15px var(--neon-cyan,#00f5ff);animation:racingLight 4s ease-in-out infinite}.racing-light-bottom::after{animation-delay:-2s;background:linear-gradient(90deg,transparent 0%,var(--neon-violet,#bf00ff) 50%,transparent 100%);box-shadow:0 0 15px var(--neon-violet,#bf00ff)}@keyframes racingLight{0%,100%{left:-40%;opacity:0}10%,90%{opacity:1}50%{left:100%}}
	.modal-header{display:flex;align-items:center;justify-content:space-between;padding:var(--space-5);background:linear-gradient(90deg,color-mix(in srgb,var(--tier-color) 8%,transparent) 0%,transparent 100%);border-bottom:1px solid rgba(255,255,255,0.05)}.header-left{display:flex;align-items:center;gap:var(--space-4)}.tier-badge{position:relative;display:flex;align-items:center;justify-content:center;width:52px;height:52px;background:color-mix(in srgb,var(--tier-color) 15%,transparent);border:2px solid var(--tier-color);border-radius:var(--radius-lg)}.tier-number{font-size:var(--text-lg);font-weight:700;color:var(--tier-color);z-index:1}.tier-glow{position:absolute;inset:-4px;background:var(--tier-color);border-radius:inherit;filter:blur(12px);opacity:0.3;z-index:0}.header-text{display:flex;flex-direction:column;gap:var(--space-1)}.tier-name{font-size:var(--text-sm);color:var(--text-tertiary,#64748b)}.header-right{display:flex;align-items:center;gap:var(--space-3)}.close-btn{display:flex;align-items:center;justify-content:center;width:36px;height:36px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.1);border-radius:var(--radius-md);color:var(--text-tertiary,#64748b);cursor:pointer;transition:all 0.2s ease}.close-btn:hover{background:rgba(255,51,102,0.1);border-color:#ff3366;color:#ff3366}
	.modal-tabs{display:flex;border-bottom:1px solid rgba(255,255,255,0.05);background:rgba(0,0,0,0.2)}.tab{position:relative;flex:1;display:flex;align-items:center;justify-content:center;gap:var(--space-2);padding:var(--space-3) var(--space-4);background:transparent;border:none;color:var(--text-tertiary,#64748b);font-size:var(--text-sm);font-weight:500;cursor:pointer;transition:all 0.2s ease;opacity:0;animation:tabFadeIn 0.3s ease forwards}@keyframes tabFadeIn{to{opacity:1}}.tab:hover{color:var(--text-primary,#f1f5f9);background:rgba(0,245,255,0.03)}.tab.active{color:var(--neon-cyan,#00f5ff)}.tab-count{display:flex;align-items:center;justify-content:center;min-width:20px;height:20px;padding:0 6px;background:rgba(0,245,255,0.1);border-radius:var(--radius-full);font-size:0.65rem;font-weight:600}.tab.active .tab-count{background:rgba(0,245,255,0.2)}.tab-indicator{position:absolute;bottom:0;left:0;right:0;height:2px;background:var(--neon-cyan,#00f5ff);box-shadow:0 0 10px var(--neon-cyan,#00f5ff)}
	.modal-body{flex:1;padding:var(--space-5);overflow-y:auto;overflow-x:hidden}.glass-inner{background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg)}
	.overview-content{display:flex;flex-direction:column;gap:var(--space-5)}.stats-grid{display:grid;grid-template-columns:repeat(4,1fr);gap:var(--space-3)}.stat-card{position:relative;display:flex;flex-direction:column;align-items:center;gap:var(--space-2);padding:var(--space-4);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg);transition:all 0.3s ease;overflow:hidden}.stat-card:hover{border-color:color-mix(in srgb,var(--stat-color) 40%,transparent);transform:translateY(-2px)}.stat-icon{display:flex;align-items:center;justify-content:center;width:44px;height:44px;background:color-mix(in srgb,var(--stat-color) 15%,transparent);border-radius:var(--radius-md);color:var(--stat-color)}.stat-info{text-align:center}.stat-value{display:block;font-size:var(--text-xl);font-weight:700;color:var(--text-primary,#f1f5f9)}.stat-label{font-size:var(--text-xs);color:var(--text-tertiary,#64748b)}.stat-alert{position:absolute;top:8px;right:8px;width:8px;height:8px;background:#ff3366;border-radius:50%;animation:alertPulse 1.5s ease-in-out infinite}@keyframes alertPulse{0%,100%{opacity:1;box-shadow:0 0 0 0 rgba(255,51,102,0.5)}50%{opacity:0.7;box-shadow:0 0 0 6px rgba(255,51,102,0)}}
	.progress-section{padding:var(--space-4)}.progress-header{display:flex;align-items:center;justify-content:space-between;margin-bottom:var(--space-3)}.progress-title{display:flex;align-items:center;gap:var(--space-2);font-size:var(--text-sm);color:var(--text-secondary,#94a3b8)}:global(.pulse-icon){color:var(--neon-cyan,#00f5ff);animation:iconPulse 1s ease-in-out infinite}@keyframes iconPulse{0%,100%{opacity:1}50%{opacity:0.4}}.progress-percent{font-size:var(--text-sm);font-weight:600;color:var(--neon-cyan,#00f5ff)}
	.description-section{display:flex;flex-direction:column;gap:var(--space-2)}.section-title{display:flex;align-items:center;gap:var(--space-2);font-size:var(--text-xs);font-weight:600;text-transform:uppercase;letter-spacing:0.08em;color:var(--neon-cyan,#00f5ff);margin:0}.description-text{font-size:var(--text-sm);color:var(--text-secondary,#94a3b8);line-height:1.6;margin:0}.description-text strong{color:var(--text-primary,#f1f5f9)}
	.findings-preview-section{display:flex;flex-direction:column;gap:var(--space-3)}.findings-preview-list{display:flex;flex-direction:column;gap:var(--space-2)}.finding-preview-card{display:flex;align-items:center;gap:var(--space-3);padding:var(--space-3);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-md);transition:all 0.2s ease;opacity:0;animation:cardSlideIn 0.3s ease forwards}@keyframes cardSlideIn{from{opacity:0;transform:translateX(-10px)}to{opacity:1;transform:translateX(0)}}.finding-preview-card:hover{background:rgba(255,255,255,0.04);border-color:rgba(0,245,255,0.2)}.finding-preview-title{flex:1;font-size:var(--text-sm);color:var(--text-primary,#f1f5f9)}:global(.finding-arrow){color:var(--text-tertiary,#64748b);transition:transform 0.2s ease}.finding-preview-card:hover :global(.finding-arrow){transform:translateX(4px);color:var(--neon-cyan,#00f5ff)}.view-all-btn{display:flex;align-items:center;justify-content:center;gap:var(--space-2);padding:var(--space-3);background:transparent;border:1px dashed rgba(0,245,255,0.3);border-radius:var(--radius-md);color:var(--neon-cyan,#00f5ff);font-size:var(--text-sm);cursor:pointer;transition:all 0.2s ease}.view-all-btn:hover{background:rgba(0,245,255,0.05);border-style:solid}.no-findings{display:flex;align-items:center;justify-content:center;gap:var(--space-3);padding:var(--space-4);color:var(--text-tertiary,#64748b);font-size:var(--text-sm)}.no-findings :global(svg){color:#00ffaa}
	.commands-list{display:flex;flex-direction:column;gap:var(--space-2)}.command-item{display:flex;align-items:flex-start;gap:var(--space-3);padding:var(--space-3);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-md);transition:all 0.2s ease;opacity:0;animation:cardSlideIn 0.2s ease forwards}.command-item.completed{border-color:rgba(0,255,170,0.3)}.command-item.failed{border-color:rgba(255,51,102,0.3)}.command-item.running{border-color:rgba(0,245,255,0.3);background:rgba(0,245,255,0.03)}.command-index{display:flex;align-items:center;justify-content:center;width:28px;height:28px;background:rgba(255,255,255,0.05);border-radius:var(--radius-sm);font-size:var(--text-xs);font-weight:600;color:var(--text-tertiary,#64748b);flex-shrink:0}.command-item.completed .command-index{background:rgba(0,255,170,0.15);color:#00ffaa}.command-item.failed .command-index{background:rgba(255,51,102,0.15);color:#ff3366}.command-item.running .command-index{background:rgba(0,245,255,0.15);color:var(--neon-cyan,#00f5ff)}.command-info{flex:1;min-width:0}.command-text{display:block;font-size:var(--text-sm);font-family:var(--font-mono,monospace);color:#00ffaa;word-break:break-all}.command-meta{margin-top:var(--space-1);font-size:var(--text-xs)}.meta-success{color:#00ffaa}.meta-error{color:#ff3366}.spinning{animation:spin 1s linear infinite}@keyframes spin{to{transform:rotate(360deg)}}
	.findings-list{display:flex;flex-direction:column;gap:var(--space-4)}.finding-card{padding:var(--space-4);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg);transition:all 0.2s ease;opacity:0;animation:cardSlideIn 0.3s ease forwards}.finding-card.critical{border-color:rgba(255,51,102,0.3);background:rgba(255,51,102,0.03)}.finding-card.high{border-color:rgba(255,107,53,0.3)}.finding-card-header{display:flex;align-items:center;justify-content:space-between;margin-bottom:var(--space-3)}.finding-time{font-size:var(--text-xs);color:var(--text-tertiary,#64748b);font-family:var(--font-mono,monospace)}.finding-card-title{font-size:var(--text-base);font-weight:600;color:var(--text-primary,#f1f5f9);margin:0 0 var(--space-2)}.finding-card-desc{font-size:var(--text-sm);color:var(--text-secondary,#94a3b8);line-height:1.5;margin:0 0 var(--space-3)}.finding-recommendations{padding-top:var(--space-3);border-top:1px solid rgba(255,255,255,0.05)}.rec-label{font-size:var(--text-xs);font-weight:600;text-transform:uppercase;letter-spacing:0.05em;color:var(--text-tertiary,#64748b)}.rec-list{margin:var(--space-2) 0 0;padding-left:var(--space-4)}.rec-list li{font-size:var(--text-sm);color:var(--text-secondary,#94a3b8);margin-bottom:var(--space-1)}
	.output-viewer{display:flex;flex-direction:column;gap:var(--space-4)}.output-block{background:rgba(0,0,0,0.3);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg);overflow:hidden;opacity:0;animation:cardSlideIn 0.3s ease forwards}.output-header{display:flex;align-items:center;justify-content:space-between;padding:var(--space-3);background:rgba(255,255,255,0.02);border-bottom:1px solid rgba(255,255,255,0.05)}.output-command{font-size:var(--text-sm);font-family:var(--font-mono,monospace);color:#00ffaa}.output-meta{display:flex;align-items:center;gap:var(--space-2)}.output-duration{font-size:var(--text-xs);color:var(--text-tertiary,#64748b);font-family:var(--font-mono,monospace)}.text-green{color:#00ffaa}.text-red{color:#ff3366}.output-text{margin:0;padding:var(--space-4);font-size:var(--text-xs);font-family:var(--font-mono,monospace);color:var(--text-secondary,#94a3b8);white-space:pre-wrap;word-break:break-word;max-height:200px;overflow-y:auto}
	.empty-state{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:var(--space-4);padding:var(--space-12);text-align:center}.empty-icon{color:var(--text-tertiary,#64748b);opacity:0.5}.empty-state h3{font-size:var(--text-lg);font-weight:600;color:var(--text-secondary,#94a3b8);margin:0}.empty-state p{font-size:var(--text-sm);color:var(--text-tertiary,#64748b);margin:0}
	.modal-footer{display:flex;justify-content:flex-end;gap:var(--space-3);padding:var(--space-4) var(--space-5);background:rgba(0,0,0,0.2);border-top:1px solid rgba(255,255,255,0.05)}
	@media(max-width:768px){.modal-content{max-height:95vh}.stats-grid{grid-template-columns:repeat(2,1fr)}.tab-label{display:none}.header-left{gap:var(--space-3)}.tier-badge{width:44px;height:44px}}
	@media(prefers-reduced-motion:reduce){.modal-overlay,.tab,.stat-card,.command-item,.finding-card,.finding-preview-card,.output-block{animation:none;opacity:1}.ambient-orb,.racing-light-top::after,.racing-light-bottom::after,.stat-alert,:global(.pulse-icon),.spinning{animation:none}}
</style>