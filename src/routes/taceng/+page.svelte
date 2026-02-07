<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, scale } from 'svelte/transition';
	import { cubicOut, backOut } from 'svelte/easing';
	import {
		Activity, Wifi, AlertTriangle, CheckCircle, TrendingUp, Server, Clock,
		Zap, Shield, BarChart3, Radio, ArrowUpRight, Sparkles,
		Grid3x3, Search, FileText, Play, RefreshCw, ChevronRight
	} from 'lucide-svelte';
	import HealthRadar from '$components/organisms/HealthRadar.svelte';
	import LiveFindingsFeed from '$components/organisms/LiveFindingsFeed.svelte';
	import StartSessionModal from '$components/modals/StartSessionModal.svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { sessionState } from '$state/session.svelte';
	import { healthState } from '$state/health.svelte';
	import { findingsState } from '$state/findings.svelte';
	import { diagnosticsState } from '$state/diagnostics.svelte';
	import { goto } from '$app/navigation';
	import { listSessions, getFindings } from '$api/commands';
	import { onFindingDetected, onHealthScoreUpdated } from '$api/events';

	let showConnectModal = $state(false);
	let pageReady = $state(false);
	let hydrating = $state(true);
	let hydrateError = $state<string | null>(null);

	/**
	 * The dashboard reads from the shared rune stores, which are otherwise only
	 * populated as a side effect of visiting /diagnostics. Navigating straight
	 * here left every panel at zero, so hydrate from the backend on mount.
	 */
	async function hydrate() {
		hydrating = true;
		hydrateError = null;
		try {
			const sessions = await listSessions();
			for (const session of sessions) {
				sessionState.setSession(session);
			}

			// Prefer a running session; otherwise fall back to the most recent.
			const active =
				sessions.find((s) => s.status === 'Running') ??
				[...sessions].sort((a, b) => b.started_at.localeCompare(a.started_at))[0];

			if (!active) return;
			sessionState.setActiveSession(active.id);

			if (active.health_score) {
				healthState.setHealthScore(active.health_score);
			}

			// `listSessions` already carries findings, but re-fetch so the feed
			// reflects anything appended since the session summary was built.
			try {
				findingsState.setFindings(await getFindings(active.id));
			} catch {
				findingsState.setFindings(active.findings ?? []);
			}
		} catch (err) {
			hydrateError = err instanceof Error ? err.message : String(err);
			console.error('[TacENG] hydration failed:', err);
		} finally {
			hydrating = false;
		}
	}

	onMount(() => {
		setTimeout(() => (pageReady = true), 100);
		void hydrate();

		// Subscribe to the live session events. NOTE: as of this writing the Rust
		// side does not emit any `session:*` events (see docs/06 A2.3), so these
		// are inert — the interval below is what actually keeps the page current.
		// They are wired anyway so the dashboard goes live for free once the
		// emitters land.
		const unlisteners = [
			onFindingDetected((e) => findingsState.addFinding(e.finding)),
			onHealthScoreUpdated((e) => healthState.setHealthScore(e.score))
		];

		const poll = setInterval(() => void hydrate(), 15_000);

		return () => {
			clearInterval(poll);
			for (const p of unlisteners) {
				void p.then((un) => un()).catch(() => {});
			}
		};
	});

	// Tactical Engineer quick actions
	const quickActions = [
		{ href: '/diagnostics', icon: Grid3x3, label: 'Diagnostics', description: 'Run health checks on connected firewalls', color: '#00f5ff' },
		{ href: '/scenarios', icon: Zap, label: 'Scenarios', description: 'Execute automated workflow scenarios', color: '#bf00ff' },
		{ href: '/findings', icon: Search, label: 'Findings', description: 'View and manage discovered issues', color: '#ffaa00' },
		{ href: '/reports', icon: FileText, label: 'Reports', description: 'Generate and export analysis reports', color: '#00ffaa' },
	];

	// Analysis tools
	const analysisTools = [
		{ href: '/iterative-analysis', icon: RefreshCw, label: 'PA-DIAG', description: 'Iterative analysis engine' },
		{ href: '/tech-analyzer', icon: FileText, label: 'Tech Analyzer', description: 'Tech support file analysis' },
	];
</script>

<div class="taceng-dashboard" class:ready={pageReady}>
	<!-- Ambient Background -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="grid-overlay"></div>
	</div>

	<!-- Header -->
	<header class="dashboard-header">
		<div class="header-content">
			<div class="header-left">
				<div class="title-block">
					<div class="taceng-logo">
						<Shield size={32} strokeWidth={1.5} />
					</div>
					<div class="title-text">
						<h1 class="main-title">Tactical Engineer</h1>
						<p class="sub-title">Firewall Diagnostics & Analysis</p>
					</div>
				</div>
			</div>
			<div class="header-right">
				<div class="session-status">
					{#if sessionState.hasActiveSessions}
						<span class="status-dot active"></span>
						<span class="status-text">Connected: {sessionState.activeSession?.firewall_name || sessionState.activeSession?.firewall_host || 'Firewall'}</span>
					{:else}
						<span class="status-dot"></span>
						<span class="status-text">No active session</span>
					{/if}
				</div>
				<NeonButton variant="primary" onclick={() => showConnectModal = true}>
					<Wifi size={18} />
					Connect Firewall
				</NeonButton>
			</div>
		</div>
	</header>

	<!-- Stats Row -->
	<div class="stats-row">
		<div class="stat-card" style="--accent: #00f5ff">
			<div class="stat-icon"><Server size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{sessionState.sessionList.length}</span>
				<span class="stat-label">Active Sessions</span>
			</div>
		</div>
		<div class="stat-card" style="--accent: #ffaa00">
			<div class="stat-icon"><AlertTriangle size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{findingsState.totalCount}</span>
				<span class="stat-label">Total Findings</span>
			</div>
		</div>
		<div class="stat-card" class:alert={findingsState.criticalCount > 0} style="--accent: #ff3366">
			<div class="stat-icon"><Shield size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{findingsState.criticalCount}</span>
				<span class="stat-label">Critical Issues</span>
			</div>
			{#if findingsState.criticalCount > 0}
				<div class="alert-pulse"></div>
			{/if}
		</div>
		<div class="stat-card" style="--accent: #00ffaa">
			<div class="stat-icon"><Activity size={24} /></div>
			<div class="stat-info">
				<span class="stat-value">{Math.round(healthState.overallScore)}%</span>
				<span class="stat-label">Health Score</span>
			</div>
		</div>
	</div>

	<!-- Main Grid -->
	<div class="dashboard-grid">
		<!-- Left Column: Quick Actions & Analysis Tools -->
		<div class="grid-column left-column">
			<!-- Quick Actions -->
			<section class="panel">
				<div class="panel-header">
					<div class="panel-icon"><Zap size={20} /></div>
					<h2>Quick Actions</h2>
				</div>
				<div class="action-cards">
					{#each quickActions as action, i}
						<a href={action.href} class="action-card" style="--action-color: {action.color}; animation-delay: {i * 100}ms">
							<div class="action-icon">
								<svelte:component this={action.icon} size={24} strokeWidth={1.5} />
							</div>
							<div class="action-content">
								<span class="action-title">{action.label}</span>
								<span class="action-desc">{action.description}</span>
							</div>
							<div class="action-arrow"><ChevronRight size={20} /></div>
						</a>
					{/each}
				</div>
			</section>

			<!-- Analysis Tools -->
			<section class="panel">
				<div class="panel-header">
					<div class="panel-icon"><BarChart3 size={20} /></div>
					<h2>Analysis Tools</h2>
				</div>
				<div class="tool-list">
					{#each analysisTools as tool, i}
						<a href={tool.href} class="tool-item" style="animation-delay: {i * 50}ms">
							<div class="tool-icon">
								<svelte:component this={tool.icon} size={20} />
							</div>
							<div class="tool-content">
								<span class="tool-name">{tool.label}</span>
								<span class="tool-desc">{tool.description}</span>
							</div>
						</a>
					{/each}
				</div>
			</section>
		</div>

		<!-- Center Column: Health Radar -->
		<div class="grid-column center-column">
			<section class="panel health-panel">
				<div class="panel-header">
					<div class="panel-icon"><Activity size={20} /></div>
					<h2>System Health</h2>
					<div class="health-grade" style="--grade-color: {healthState.gradeColor}">
						{#if healthState.overallScore >= 90}
							<CheckCircle size={16} />
						{:else if healthState.overallScore >= 70}
							<TrendingUp size={16} />
						{:else}
							<AlertTriangle size={16} />
						{/if}
						<span>Grade {healthState.grade}</span>
					</div>
				</div>
				<div class="radar-container">
					<HealthRadar size={300} showLabels={true} animated={true} />
				</div>
				<div class="tier-bars">
					{#each healthState.getRadarData() as tier, i}
						<div class="tier-bar" style="animation-delay: {i * 50}ms">
							<span class="tier-label">T{tier.tier}</span>
							<div class="tier-track">
								<div class="tier-fill" style="width: {tier.score}%; background: {tier.color}"></div>
							</div>
							<span class="tier-score" style="color: {tier.color}">{Math.round(tier.score)}%</span>
						</div>
					{/each}
				</div>
			</section>
		</div>

		<!-- Right Column: Live Findings Feed -->
		<div class="grid-column right-column">
			<section class="panel findings-panel">
				<div class="panel-header">
					<div class="panel-icon"><Radio size={20} /></div>
					<h2>Live Findings</h2>
					<a href="/findings" class="panel-action">
						View All
						<ArrowUpRight size={14} />
					</a>
				</div>
				<div class="findings-container">
					<LiveFindingsFeed maxItems={8} variant="compact" />
				</div>
			</section>

			<!-- Diagnostics Progress -->
			<section class="panel diagnostics-panel">
				<div class="panel-header">
					<div class="panel-icon"><Grid3x3 size={20} /></div>
					<h2>Diagnostics</h2>
				</div>
				<div class="diagnostics-status">
					{#if diagnosticsState.isRunningAll || diagnosticsState.runningCount > 0}
						<div class="diagnostics-running">
							<RefreshCw size={20} class="spin" />
							<span>Running diagnostics...</span>
							<span class="progress-text">{Math.round(diagnosticsState.progress)}%</span>
						</div>
					{:else if diagnosticsState.completedCount > 0}
						<div class="diagnostics-complete">
							<CheckCircle size={20} />
							<div class="complete-info">
								<span class="complete-title">{diagnosticsState.completedCount} buckets completed</span>
								{#if diagnosticsState.failedCount > 0}
									<span class="complete-time">{diagnosticsState.failedCount} failed</span>
								{/if}
							</div>
						</div>
					{:else}
						<div class="diagnostics-idle">
							<Grid3x3 size={20} />
							<span>No diagnostics run yet</span>
						</div>
					{/if}
					<NeonButton variant="ghost" onclick={() => goto('/diagnostics')}>
						<Play size={16} />
						Run Diagnostics
					</NeonButton>
				</div>
			</section>
		</div>
	</div>
</div>

<!-- Connect Modal -->
{#if showConnectModal}
	<StartSessionModal isOpen={showConnectModal} onClose={() => showConnectModal = false} />
{/if}

<style>
	/* Dashboard Container */
	.taceng-dashboard {
		position: relative;
		min-height: 100%;
		padding: var(--space-6);
		opacity: 0;
		transition: opacity 0.5s ease;
	}

	.taceng-dashboard.ready {
		opacity: 1;
	}

	/* Ambient Background */
	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 0;
		overflow: hidden;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(120px);
		opacity: 0.3;
	}

	.orb-1 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, color-mix(in srgb, var(--neon-cyan) 25%, transparent) 0%, transparent 70%);
		top: -150px;
		left: -150px;
		animation: orbFloat 20s ease-in-out infinite;
	}

	.orb-2 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, color-mix(in srgb, var(--neon-violet) 20%, transparent) 0%, transparent 70%);
		bottom: -100px;
		right: -100px;
		animation: orbFloat 25s ease-in-out infinite reverse;
	}

	@keyframes orbFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		50% { transform: translate(30px, 20px) scale(1.1); }
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(color-mix(in srgb, var(--neon-cyan) 2%, transparent) 1px, transparent 1px),
			linear-gradient(90deg, color-mix(in srgb, var(--neon-cyan) 2%, transparent) 1px, transparent 1px);
		background-size: 50px 50px;
	}

	/* Header */
	.dashboard-header {
		position: relative;
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid color-mix(in srgb, var(--neon-cyan) 15%, transparent);
		border-radius: var(--radius-xl);
		margin-bottom: var(--space-6);
		overflow: hidden;
	}

	.header-content {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-4) var(--space-6);
		position: relative;
		z-index: 1;
	}

	.header-left {
		display: flex;
		align-items: center;
	}

	.title-block {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.taceng-logo {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 52px;
		height: 52px;
		background: linear-gradient(135deg, color-mix(in srgb, var(--neon-cyan) 20%, transparent), color-mix(in srgb, var(--neon-violet) 15%, transparent));
		border: 1px solid color-mix(in srgb, var(--neon-cyan) 40%, transparent);
		border-radius: var(--radius-lg);
		color: var(--neon-cyan);
	}

	.title-text {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.main-title {
		font-size: 1.5rem;
		font-weight: 700;
		letter-spacing: 0.05em;
		background: linear-gradient(90deg,
			var(--neon-violet, #bf00ff) 0%,
			var(--neon-cyan, #00f5ff) 25%,
			var(--neon-violet, #bf00ff) 50%,
			var(--neon-cyan, #00f5ff) 75%,
			var(--neon-violet, #bf00ff) 100%
		);
		background-size: 200% 100%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		margin: 0;
		animation: titleColorShift 6s ease-in-out infinite;
	}

	@keyframes titleColorShift {
		0%, 100% {
			background-position: 0% 50%;
		}
		50% {
			background-position: 100% 50%;
		}
	}

	.sub-title {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.session-status {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid var(--border-subtle);
		border-radius: var(--radius-md);
	}

	.status-dot {
		width: 8px;
		height: 8px;
		background: #6b7280;
		border-radius: 50%;
	}

	.status-dot.active {
		background: var(--neon-electric);
		box-shadow: 0 0 8px var(--neon-electric);
	}

	.status-text {
		font-size: var(--text-xs);
		color: var(--text-secondary);
	}

	/* Stats Row */
	.stats-row {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: var(--space-4);
		margin-bottom: var(--space-6);
	}

	.stat-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4) var(--space-5);
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid var(--border-subtle);
		border-radius: var(--radius-lg);
		overflow: hidden;
		transition: all 0.3s ease;
	}

	.stat-card:hover {
		border-color: color-mix(in srgb, var(--accent) 40%, transparent);
		transform: translateY(-2px);
	}

	.stat-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: color-mix(in srgb, var(--accent) 15%, transparent);
		border-radius: var(--radius-md);
		color: var(--accent);
	}

	.stat-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.stat-value {
		font-size: 1.5rem;
		font-weight: 700;
		color: var(--text-primary);
	}

	.stat-label {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.stat-card.alert {
		border-color: rgba(255, 51, 102, 0.3);
	}

	.alert-pulse {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 10px;
		height: 10px;
		background: #ff3366;
		border-radius: 50%;
		animation: alertPulse 1.5s ease-in-out infinite;
	}

	@keyframes alertPulse {
		0%, 100% { opacity: 1; transform: scale(1); }
		50% { opacity: 0.8; transform: scale(1.2); }
	}

	/* Dashboard Grid */
	.dashboard-grid {
		display: grid;
		grid-template-columns: 1fr 1.2fr 1fr;
		gap: var(--space-5);
	}

	.grid-column {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
	}

	/* Panel Base */
	.panel {
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid var(--border-subtle);
		border-radius: var(--radius-xl);
		padding: var(--space-5);
		position: relative;
		overflow: hidden;
	}

	.panel::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--neon-cyan) 30%, transparent), transparent);
	}

	.panel-header {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		margin-bottom: var(--space-4);
	}

	.panel-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: var(--bg-hover);
		border-radius: var(--radius-md);
		color: var(--neon-cyan);
	}

	.panel-header h2 {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-violet);
		text-shadow: 0 0 10px color-mix(in srgb, var(--neon-violet) 40%, transparent);
		margin: 0;
		flex: 1;
		position: relative;
		overflow: hidden;
	}

	.panel-header h2::after {
		content: '';
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			color-mix(in srgb, var(--neon-cyan) 60%, transparent) 50%,
			transparent 100%
		);
		animation: headerShimmer 5s ease-in-out infinite;
	}

	@keyframes headerShimmer {
		0%, 85% {
			left: -100%;
			opacity: 0;
		}
		90% {
			opacity: 1;
		}
		95% {
			opacity: 1;
		}
		100% {
			left: 100%;
			opacity: 0;
		}
	}

	.panel-action {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		background: rgba(255, 255, 255, 0.05);
		border-radius: var(--radius-sm);
		color: var(--text-tertiary);
		font-size: var(--text-xs);
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.panel-action:hover {
		background: var(--bg-hover);
		color: var(--neon-cyan);
	}

	/* Action Cards */
	.action-cards {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.action-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4);
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--action-color) 10%, transparent),
			color-mix(in srgb, var(--action-color) 5%, transparent)
		);
		border: 1px solid color-mix(in srgb, var(--action-color) 25%, transparent);
		border-radius: var(--radius-lg);
		text-decoration: none;
		transition: all 0.3s ease;
		opacity: 0;
		animation: cardSlideIn 0.4s ease forwards;
	}

	@keyframes cardSlideIn {
		from { opacity: 0; transform: translateX(-20px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.action-card:hover {
		border-color: var(--action-color);
		transform: translateX(4px);
		box-shadow: 0 0 25px color-mix(in srgb, var(--action-color) 20%, transparent);
	}

	.action-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		background: color-mix(in srgb, var(--action-color) 20%, transparent);
		border-radius: var(--radius-md);
		color: var(--action-color);
		flex-shrink: 0;
	}

	.action-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.action-title {
		font-size: var(--text-base);
		font-weight: 600;
		color: var(--action-color);
	}

	.action-desc {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.action-arrow {
		color: var(--text-tertiary);
		transition: all 0.2s ease;
	}

	.action-card:hover .action-arrow {
		color: var(--action-color);
		transform: translateX(4px);
	}

	/* Tool List */
	.tool-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.tool-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		text-decoration: none;
		transition: all 0.2s ease;
		opacity: 0;
		animation: toolFadeIn 0.3s ease forwards;
	}

	@keyframes toolFadeIn {
		from { opacity: 0; transform: scale(0.95); }
		to { opacity: 1; transform: scale(1); }
	}

	.tool-item:hover {
		background: var(--bg-hover);
		border-color: color-mix(in srgb, var(--neon-cyan) 20%, transparent);
	}

	.tool-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: var(--bg-hover);
		border-radius: var(--radius-sm);
		color: var(--neon-cyan);
	}

	.tool-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.tool-name {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.tool-desc {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	/* Health Panel */
	.health-grade {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		background: color-mix(in srgb, var(--grade-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--grade-color) 30%, transparent);
		border-radius: var(--radius-full);
		color: var(--grade-color);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	.radar-container {
		display: flex;
		justify-content: center;
		padding: var(--space-4) 0;
	}

	.tier-bars {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.tier-bar {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		opacity: 0;
		animation: tierSlideIn 0.3s ease forwards;
	}

	@keyframes tierSlideIn {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.tier-label {
		width: 24px;
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-tertiary);
	}

	.tier-track {
		flex: 1;
		height: 6px;
		background: rgba(255, 255, 255, 0.05);
		border-radius: var(--radius-full);
		overflow: hidden;
	}

	.tier-fill {
		height: 100%;
		border-radius: var(--radius-full);
		transition: width 1s ease;
	}

	.tier-score {
		width: 36px;
		font-size: var(--text-xs);
		font-weight: 600;
		text-align: right;
	}

	/* Findings Panel */
	.findings-panel {
		flex: 1;
	}

	.findings-container {
		max-height: 350px;
		overflow-y: auto;
	}

	/* Diagnostics Panel */
	.diagnostics-status {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
	}

	.diagnostics-running,
	.diagnostics-complete,
	.diagnostics-idle {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-4);
		background: rgba(255, 255, 255, 0.03);
		border-radius: var(--radius-md);
	}

	.diagnostics-running {
		color: var(--neon-cyan);
	}

	.diagnostics-running :global(.spin) {
		animation: spin 1s linear infinite;
	}

	.progress-text {
		margin-left: auto;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-cyan);
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.diagnostics-complete {
		color: var(--neon-electric);
	}

	.complete-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.complete-title {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.complete-time {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.diagnostics-idle {
		color: var(--text-tertiary);
	}

	/* Responsive */
	@media (max-width: 1400px) {
		.dashboard-grid {
			grid-template-columns: 1fr 1fr;
		}

		.right-column {
			grid-column: span 2;
			display: grid;
			grid-template-columns: repeat(2, 1fr);
			gap: var(--space-4);
		}
	}

	@media (max-width: 1000px) {
		.dashboard-grid {
			grid-template-columns: 1fr;
		}

		.right-column {
			grid-column: span 1;
			grid-template-columns: 1fr;
		}

		.stats-row {
			grid-template-columns: repeat(2, 1fr);
		}
	}

	@media (max-width: 640px) {
		.taceng-dashboard {
			padding: var(--space-4);
		}

		.stats-row {
			grid-template-columns: 1fr;
		}

		.header-content {
			flex-direction: column;
			gap: var(--space-4);
			align-items: flex-start;
		}

		.header-right {
			width: 100%;
			flex-direction: column;
			align-items: stretch;
		}
	}
</style>
