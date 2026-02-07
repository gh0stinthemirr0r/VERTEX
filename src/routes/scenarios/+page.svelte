<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, slide, scale } from 'svelte/transition';
	import { cubicOut, backOut, quintOut } from 'svelte/easing';
	import {
		Search, Play, ChevronRight, X, Layers, Clock, GitBranch,
		AlertTriangle, Zap, ListChecks, Target, Loader2, Workflow,
		CheckCircle2, Timer, Gauge, Terminal, ChevronDown
	} from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import { getScenarioGroups, getGroupScenarios, getScenario } from '$api/commands';
	import { executionState } from '$state/execution.svelte';
	import type { ScenarioGroupSummary, ScenarioSummary, Scenario } from '$api/types';

	let scenarioGroups = $state<ScenarioGroupSummary[]>([]);
	let selectedGroup = $state<ScenarioGroupSummary | null>(null);
	let groupScenarios = $state<ScenarioSummary[]>([]);
	let selectedScenario = $state<Scenario | null>(null);
	let loadingDetails = $state(false);
	let loadingScenarios = $state(false);
	let searchQuery = $state('');
	let loading = $state(false);
	let pageReady = $state(false);
	let showPanel = $state(false);

	onMount(async () => {
		setTimeout(() => pageReady = true, 100);
		
		loading = true;
		try {
			scenarioGroups = await getScenarioGroups();
		} catch (e) {
			console.error('Failed to load scenario groups:', e);
		}
		loading = false;
	});

	async function selectGroup(group: ScenarioGroupSummary) {
		if (selectedGroup?.id === group.id) return;
		
		selectedGroup = group;
		loadingScenarios = true;
		groupScenarios = [];
		
		try {
			groupScenarios = await getGroupScenarios(group.id);
		} catch (e) {
			console.error('Failed to load scenarios for group:', e);
			groupScenarios = [];
		}
		loadingScenarios = false;
	}

	const complexityConfig = {
		Low: { color: '#00ffaa', icon: CheckCircle2, label: 'Simple' },
		Medium: { color: '#ffaa00', icon: Gauge, label: 'Moderate' },
		High: { color: '#ff3366', icon: AlertTriangle, label: 'Complex' }
	};

	function getComplexityConfig(complexity: string) {
		return complexityConfig[complexity as keyof typeof complexityConfig] || complexityConfig.Low;
	}

	function formatDuration(seconds: number): string {
		if (seconds < 60) return `${seconds}s`;
		const mins = Math.round(seconds / 60);
		return mins < 60 ? `${mins}m` : `${Math.floor(mins / 60)}h ${mins % 60}m`;
	}

	async function viewScenarioDetails(scenario: ScenarioSummary) {
		loadingDetails = true;
		showPanel = true;
		
		try {
			selectedScenario = await getScenario(scenario.id);
		} catch (e) {
			console.error('Failed to load scenario details:', e);
			selectedScenario = null;
		}
		loadingDetails = false;
	}

	function closeScenarioDetails() {
		showPanel = false;
		setTimeout(() => {
			selectedScenario = null;
		}, 300);
	}

	// Filtered groups based on search
	let filteredGroups = $derived(
		searchQuery 
			? scenarioGroups.filter(g => 
				g.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
				g.description?.toLowerCase().includes(searchQuery.toLowerCase())
			)
			: scenarioGroups
	);

	// Total scenario count
	let totalScenarios = $derived(
		scenarioGroups.reduce((sum, g) => sum + g.scenario_count, 0)
	);
</script>

<div class="scenarios-page" class:ready={pageReady}>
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
				<div class="icon-wrapper pulse-glow">
					<Workflow size={28} strokeWidth={1.5} />
				</div>
				<div class="title-content">
					<GlowText as="h1" color="cyan" size="2xl">Scenarios</GlowText>
					<p class="subtitle">
						<span class="stat-highlight">{totalScenarios}+</span> Automated Troubleshooting Scenarios
					</p>
				</div>
			</div>
		</div>
		
		<div class="header-right">
			<div class="search-container glass-input">
				<Search size={18} />
				<input
					type="text"
					placeholder="Search scenarios..."
					bind:value={searchQuery}
				/>
				{#if searchQuery}
					<button class="search-clear" onclick={() => searchQuery = ''}>
						<X size={16} />
					</button>
				{/if}
			</div>
		</div>
	</header>

	<!-- Main Content -->
	<div class="main-content" class:panel-open={showPanel}>
		<!-- Groups Panel -->
		<section class="groups-panel glass-panel">
			<div class="panel-header">
				<div class="panel-title-row">
					<Layers size={18} />
					<h2>Scenario Groups</h2>
				</div>
				<span class="group-count-badge">{filteredGroups.length}</span>
			</div>

			<div class="groups-list">
				{#if loading}
					<div class="loading-state">
						<Loader2 size={24} class="spin" />
						<span>Loading groups...</span>
					</div>
				{:else if filteredGroups.length === 0}
					<div class="empty-groups">
						<Search size={32} />
						<span>No groups found</span>
					</div>
				{:else}
					{#each filteredGroups as group, i (group.id)}
						<button
							class="group-card"
							class:selected={selectedGroup?.id === group.id}
							style="
								--group-color: {group.color};
								animation-delay: {i * 40}ms;
							"
							onclick={() => selectGroup(group)}
							in:fly={{ x: -20, duration: 300, delay: i * 40, easing: cubicOut }}
						>
							<div class="group-color-bar"></div>
							<div class="group-content">
								<span class="group-name">{group.name}</span>
								<span class="group-count">{group.scenario_count} scenarios</span>
							</div>
							<div class="group-arrow" class:active={selectedGroup?.id === group.id}>
								<ChevronRight size={16} />
							</div>
							{#if selectedGroup?.id === group.id}
								<div class="selected-indicator"></div>
							{/if}
						</button>
					{/each}
				{/if}
			</div>
		</section>

		<!-- Scenarios Panel -->
		<section class="scenarios-panel glass-panel">
			{#if selectedGroup}
				<div class="panel-header">
					<div class="panel-title-row">
						<div 
							class="group-icon" 
							style="--group-color: {selectedGroup.color}"
						>
							<GitBranch size={18} />
						</div>
						<div class="panel-title-content">
							<h2>{selectedGroup.name}</h2>
							{#if selectedGroup.description}
								<p class="panel-description">{selectedGroup.description}</p>
							{/if}
						</div>
					</div>
					<span class="scenarios-count">{groupScenarios.length} scenarios</span>
				</div>

				<div class="scenarios-list">
					{#if loadingScenarios}
						<div class="loading-state large">
							<Loader2 size={32} class="spin" />
							<span>Loading scenarios...</span>
						</div>
					{:else if groupScenarios.length === 0}
						<div class="empty-scenarios">
							<ListChecks size={48} />
							<h3>No Scenarios</h3>
							<p>This group doesn't have any scenarios yet</p>
						</div>
					{:else}
						{#each groupScenarios as scenario, i (scenario.id)}
							{@const complexity = getComplexityConfig(scenario.complexity)}
							<div 
								class="scenario-card"
								style="--complexity-color: {complexity.color};"
								in:fly={{ y: 20, duration: 300, delay: i * 50, easing: cubicOut }}
							>
								<div class="scenario-header">
									<h3 class="scenario-name">{scenario.name}</h3>
									<div 
										class="complexity-badge"
										style="--badge-color: {complexity.color};"
									>
										<svelte:component this={complexity.icon} size={12} />
										{scenario.complexity}
									</div>
								</div>

								<p class="scenario-description">{scenario.description}</p>

								<div class="scenario-stats">
									<div class="stat-item">
										<Target size={14} />
										<span><strong>{scenario.symptom_count}</strong> symptoms</span>
									</div>
									<div class="stat-item">
										<ListChecks size={14} />
										<span><strong>{scenario.step_count}</strong> steps</span>
									</div>
									<div class="stat-item">
										<Timer size={14} />
										<span>~{formatDuration(scenario.estimated_duration_seconds)}</span>
									</div>
								</div>

								<div class="scenario-actions">
									<NeonButton
										variant="secondary"
										size="sm"
										onclick={() => viewScenarioDetails(scenario)}
									>
										View Details
									</NeonButton>
									<NeonButton variant="primary" size="sm" onclick={async () => {
										const fullScenario = await getScenario(scenario.id);
										if (fullScenario) {
											executionState.openForScenario(fullScenario);
											executionState.startExecution();
										}
									}}>
										<Play size={14} />
										Run
									</NeonButton>
								</div>

								<!-- Complexity Edge -->
								<div class="complexity-edge"></div>
							</div>
						{/each}
					{/if}
				</div>
			{:else}
				<div class="empty-state" in:fade={{ duration: 300 }}>
					<div class="empty-icon-wrapper">
						<Workflow size={64} strokeWidth={1} />
						<div class="empty-glow"></div>
					</div>
					<h3>Select a Scenario Group</h3>
					<p>Choose a group from the left panel to view available scenarios</p>
					<div class="empty-hint">
						<ChevronDown size={20} class="bounce" />
					</div>
				</div>
			{/if}
		</section>

		<!-- Detail Panel -->
		{#if showPanel}
			<aside 
				class="detail-panel glass-panel"
				transition:fly={{ x: 400, duration: 400, easing: backOut }}
			>
				{#if loadingDetails}
					<div class="panel-loading">
						<Loader2 size={32} class="spin" />
						<span>Loading scenario details...</span>
					</div>
				{:else if selectedScenario}
					{@const complexity = getComplexityConfig(selectedScenario.complexity)}
					
					<!-- Panel Header -->
					<div class="detail-header">
						<div class="detail-title-row">
							<div 
								class="complexity-icon"
								style="--complexity-color: {complexity.color};"
							>
								<svelte:component this={complexity.icon} size={20} />
							</div>
							<h2>{selectedScenario.name}</h2>
						</div>
						<button class="close-btn" onclick={closeScenarioDetails}>
							<X size={18} />
						</button>
					</div>

					<!-- Panel Body -->
					<div class="detail-body">
						<!-- Complexity & Stats -->
						<div class="detail-section stats-section">
							<div class="stats-grid">
								<div class="stat-card">
									<div class="stat-icon" style="--stat-color: {complexity.color};">
										<svelte:component this={complexity.icon} size={18} />
									</div>
									<div class="stat-info">
										<span class="stat-value" style="color: {complexity.color};">
											{selectedScenario.complexity}
										</span>
										<span class="stat-label">Complexity</span>
									</div>
								</div>
								<div class="stat-card">
									<div class="stat-icon" style="--stat-color: var(--neon-cyan);">
										<Target size={18} />
									</div>
									<div class="stat-info">
										<span class="stat-value">{selectedScenario.symptoms.length}</span>
										<span class="stat-label">Symptoms</span>
									</div>
								</div>
								<div class="stat-card">
									<div class="stat-icon" style="--stat-color: var(--neon-violet);">
										<ListChecks size={18} />
									</div>
									<div class="stat-info">
										<span class="stat-value">{selectedScenario.diagnostic_steps.length}</span>
										<span class="stat-label">Steps</span>
									</div>
								</div>
								<div class="stat-card">
									<div class="stat-icon" style="--stat-color: #ffaa00;">
										<Timer size={18} />
									</div>
									<div class="stat-info">
										<span class="stat-value">{formatDuration(selectedScenario.estimated_duration_seconds)}</span>
										<span class="stat-label">Est. Time</span>
									</div>
								</div>
							</div>
						</div>

						<!-- Description -->
						<div class="detail-section">
							<div class="section-header">
								<span class="section-title">Description</span>
							</div>
							<p class="detail-description">{selectedScenario.description}</p>
						</div>

						<!-- Symptoms -->
						{#if selectedScenario.symptoms.length > 0}
							<div class="detail-section">
								<div class="section-header">
									<Target size={16} />
									<span class="section-title">Symptoms</span>
									<span class="section-count">{selectedScenario.symptoms.length}</span>
								</div>
								<ul class="symptom-list stagger-fade-in">
									{#each selectedScenario.symptoms as symptom, i}
										<li style="animation-delay: {i * 50}ms">
											<span class="symptom-marker"></span>
											<span>{symptom}</span>
										</li>
									{/each}
								</ul>
							</div>
						{/if}

						<!-- Diagnostic Steps -->
						<div class="detail-section">
							<div class="section-header">
								<Terminal size={16} />
								<span class="section-title">Diagnostic Steps</span>
								<span class="section-count">{selectedScenario.diagnostic_steps.length}</span>
							</div>
							<div class="steps-list">
								{#each selectedScenario.diagnostic_steps as step, i}
									<div 
										class="step-card"
										style="animation-delay: {i * 75}ms"
									>
										<div class="step-header">
											<span class="step-number">{step.order}</span>
											<span class="step-name">{step.name}</span>
										</div>
										<p class="step-description">{step.description}</p>
										{#if step.commands.length > 0}
											<div class="step-commands">
												{#each step.commands as command}
													<code class="command-item">
														<span class="command-prompt">$</span>
														{command}
													</code>
												{/each}
											</div>
										{/if}
									</div>
								{/each}
							</div>
						</div>
					</div>

					<!-- Panel Footer -->
					<div class="detail-footer">
						<NeonButton variant="primary" fullWidth onclick={() => {
							if (selectedScenario) {
								executionState.openForScenario(selectedScenario);
								executionState.startExecution();
								closeScenarioDetails();
							}
						}}>
							<Play size={16} />
							Run Scenario
						</NeonButton>
					</div>
				{/if}
			</aside>
		{/if}
	</div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Page Container
	   ═══════════════════════════════════════════════════════════════════════════ */
	
	.scenarios-page {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
		min-height: 100%;
		opacity: 0;
		transform: translateY(20px);
		transition: all 0.6s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.scenarios-page.ready {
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
		opacity: 0.25;
		animation: ambientDrift 15s ease-in-out infinite;
	}

	.orb-1 {
		width: 600px;
		height: 600px;
		background: radial-gradient(circle, var(--neon-cyan, #00f5ff) 0%, transparent 70%);
		top: -200px;
		left: -200px;
	}

	.orb-2 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--neon-violet, #bf00ff) 0%, transparent 70%);
		bottom: -100px;
		right: -100px;
		animation-delay: -5s;
	}

	.orb-3 {
		width: 300px;
		height: 300px;
		background: radial-gradient(circle, #00ffaa 0%, transparent 70%);
		top: 40%;
		right: 30%;
		opacity: 0.15;
		animation-delay: -10s;
	}

	@keyframes ambientDrift {
		0%, 100% { 
			transform: translate(0, 0) scale(1);
			opacity: 0.2;
		}
		33% {
			transform: translate(30px, -20px) scale(1.05);
			opacity: 0.3;
		}
		66% {
			transform: translate(-20px, 30px) scale(0.95);
			opacity: 0.25;
		}
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image: 
			linear-gradient(rgba(0, 245, 255, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 245, 255, 0.02) 1px, transparent 1px);
		background-size: 60px 60px;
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
	}

	.pulse-glow {
		animation: pulseGlow 3s ease-in-out infinite;
	}

	@keyframes pulseGlow {
		0%, 100% {
			box-shadow: 0 0 20px rgba(0, 245, 255, 0.2);
		}
		50% {
			box-shadow: 0 0 35px rgba(0, 245, 255, 0.4);
		}
	}

	.title-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.subtitle {
		color: var(--text-tertiary, #64748b);
		font-size: var(--text-sm);
		margin: 0;
	}

	.stat-highlight {
		color: var(--neon-cyan, #00f5ff);
		font-weight: 600;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.search-container {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3) var(--space-4);
		background: var(--bg-secondary, #0f1424);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg);
		color: var(--text-tertiary);
		min-width: 280px;
		transition: all 0.3s ease;
	}

	.search-container:focus-within {
		border-color: var(--neon-cyan);
		box-shadow: 0 0 0 3px rgba(0, 245, 255, 0.15);
	}

	.search-container input {
		flex: 1;
		background: transparent;
		border: none;
		color: var(--text-primary);
		font-size: var(--text-sm);
	}

	.search-container input:focus {
		outline: none;
	}

	.search-container input::placeholder {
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
		background: rgba(255, 51, 102, 0.15);
		color: #ff3366;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Main Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.main-content {
		display: flex;
		gap: var(--space-6);
		min-height: 600px;
		position: relative;
	}

	.main-content.panel-open .scenarios-panel {
		margin-right: calc(420px + var(--space-6));
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Groups Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.groups-panel {
		width: 320px;
		flex-shrink: 0;
		display: flex;
		flex-direction: column;
		max-height: calc(100vh - 200px);
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-4) var(--space-5);
		border-bottom: 1px solid var(--glass-border);
	}

	.panel-title-row {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--neon-cyan);
	}

	.panel-title-row h2 {
		font-size: var(--text-base);
		font-weight: 600;
		margin: 0;
		color: var(--text-primary);
	}

	.group-count-badge {
		display: flex;
		align-items: center;
		justify-content: center;
		min-width: 28px;
		height: 28px;
		padding: 0 var(--space-2);
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.2);
		border-radius: var(--radius-full);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.groups-list {
		flex: 1;
		padding: var(--space-3);
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		overflow-y: auto;
	}

	.group-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-4) var(--space-4);
		background: var(--bg-secondary, #0f1424);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg);
		cursor: pointer;
		text-align: left;
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
		opacity: 0;
		animation: fadeInLeft 0.4s var(--ease-luxury) forwards;
		min-height: 56px;
	}

	@keyframes fadeInLeft {
		from {
			opacity: 0;
			transform: translateX(-15px);
		}
		to {
			opacity: 1;
			transform: translateX(0);
		}
	}

	.group-card:hover {
		border-color: var(--group-color);
		transform: translateX(4px);
		box-shadow: 0 0 20px color-mix(in srgb, var(--group-color) 20%, transparent);
	}

	.group-card.selected {
		border-color: var(--group-color);
		background: color-mix(in srgb, var(--group-color) 8%, var(--bg-secondary, #0f1424));
	}

	.group-color-bar {
		width: 4px;
		height: 40px;
		background: var(--group-color);
		border-radius: var(--radius-full);
		flex-shrink: 0;
		transition: all 0.3s ease;
	}

	.group-card:hover .group-color-bar,
	.group-card.selected .group-color-bar {
		box-shadow: 0 0 10px var(--group-color);
	}

	.group-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
		min-width: 0;
	}

	.group-name {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.group-count {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		line-height: 1.4;
		white-space: nowrap;
	}

	.group-arrow {
		color: var(--text-tertiary);
		transition: all 0.3s ease;
	}

	.group-arrow.active {
		color: var(--group-color);
		transform: translateX(2px);
	}

	.selected-indicator {
		position: absolute;
		right: 0;
		top: 50%;
		transform: translateY(-50%);
		width: 3px;
		height: 60%;
		background: var(--group-color);
		border-radius: var(--radius-full) 0 0 var(--radius-full);
		box-shadow: 0 0 10px var(--group-color);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Scenarios Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.scenarios-panel {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-width: 0;
		transition: margin-right 0.4s var(--ease-luxury);
	}

	.scenarios-panel .panel-header {
		padding: var(--space-5);
	}

	.scenarios-panel .panel-title-row {
		flex: 1;
		gap: var(--space-3);
	}

	.group-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: color-mix(in srgb, var(--group-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--group-color) 30%, transparent);
		border-radius: var(--radius-md);
		color: var(--group-color);
		flex-shrink: 0;
	}

	.panel-title-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
		min-width: 0;
	}

	.panel-title-content h2 {
		font-size: var(--text-lg);
		font-weight: 600;
		margin: 0;
		color: var(--text-primary);
	}

	.panel-description {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
		line-height: 1.4;
	}

	.scenarios-count {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		flex-shrink: 0;
	}

	.scenarios-list {
		flex: 1;
		padding: var(--space-4);
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
		overflow-y: auto;
	}

	/* Scenario Card */
	.scenario-card {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		padding: var(--space-5);
		background: var(--bg-secondary, #0f1424);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg);
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
	}

	.scenario-card:hover {
		border-color: var(--neon-cyan);
		transform: translateY(-2px);
		box-shadow: 
			0 8px 30px rgba(0, 0, 0, 0.2),
			0 0 20px rgba(0, 245, 255, 0.1);
	}

	.complexity-edge {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: var(--complexity-color);
		border-radius: var(--radius-full) 0 0 var(--radius-full);
		opacity: 0.6;
		transition: opacity 0.3s ease;
	}

	.scenario-card:hover .complexity-edge {
		opacity: 1;
		box-shadow: 0 0 10px var(--complexity-color);
	}

	.scenario-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: var(--space-3);
	}

	.scenario-name {
		font-size: var(--text-base);
		font-weight: 600;
		color: var(--text-primary);
		margin: 0;
		line-height: 1.4;
	}

	.complexity-badge {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		background: color-mix(in srgb, var(--badge-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--badge-color) 30%, transparent);
		border-radius: var(--radius-full);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--badge-color);
		text-transform: uppercase;
		letter-spacing: 0.03em;
		flex-shrink: 0;
	}

	.scenario-description {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		margin: 0;
		line-height: 1.6;
	}

	.scenario-stats {
		display: flex;
		gap: var(--space-4);
		flex-wrap: wrap;
	}

	.stat-item {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.stat-item strong {
		color: var(--text-secondary);
		font-weight: 600;
	}

	.scenario-actions {
		display: flex;
		gap: var(--space-2);
		justify-content: flex-end;
		margin-top: var(--space-2);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Empty & Loading States
	   ═══════════════════════════════════════════════════════════════════════════ */

	.loading-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-3);
		padding: var(--space-8);
		color: var(--text-tertiary);
	}

	.loading-state.large {
		padding: var(--space-16);
	}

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
		color: var(--neon-cyan);
		opacity: 0.5;
	}

	.empty-glow {
		position: absolute;
		inset: -30px;
		background: radial-gradient(circle, rgba(0, 245, 255, 0.2) 0%, transparent 70%);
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
		max-width: 300px;
	}

	.empty-hint {
		margin-top: var(--space-4);
		color: var(--neon-cyan);
		opacity: 0.5;
	}

	.empty-groups,
	.empty-scenarios {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-3);
		padding: var(--space-8);
		color: var(--text-tertiary);
		text-align: center;
	}

	.empty-scenarios h3 {
		font-size: var(--text-lg);
		font-weight: 600;
		color: var(--text-secondary);
		margin: 0;
	}

	.empty-scenarios p {
		font-size: var(--text-sm);
		margin: 0;
	}

	/* Bounce animation */
	:global(.bounce) {
		animation: bounce 2s ease-in-out infinite;
	}

	@keyframes bounce {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(8px); }
	}

	/* Spin animation */
	:global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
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
			0 0 40px rgba(0, 245, 255, 0.1);
	}

	.panel-loading {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-4);
		padding: var(--space-16);
		color: var(--text-tertiary);
	}

	.detail-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: var(--space-3);
		padding: var(--space-5);
		border-bottom: 1px solid var(--glass-border);
	}

	.detail-title-row {
		display: flex;
		align-items: flex-start;
		gap: var(--space-3);
		flex: 1;
		min-width: 0;
	}

	.complexity-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		background: color-mix(in srgb, var(--complexity-color) 15%, transparent);
		border: 1px solid var(--complexity-color);
		border-radius: var(--radius-md);
		color: var(--complexity-color);
		flex-shrink: 0;
		box-shadow: 0 0 20px color-mix(in srgb, var(--complexity-color) 30%, transparent);
	}

	.detail-header h2 {
		font-size: var(--text-lg);
		font-weight: 600;
		color: var(--text-primary);
		margin: 0;
		line-height: 1.3;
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
		flex-shrink: 0;
	}

	.close-btn:hover {
		background: rgba(255, 51, 102, 0.1);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	.detail-body {
		flex: 1;
		padding: var(--space-5);
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: var(--space-5);
	}

	/* Stats Grid */
	.stats-section {
		padding: 0;
	}

	.stats-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: var(--space-3);
	}

	.stat-card {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
	}

	.stat-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: color-mix(in srgb, var(--stat-color, var(--neon-cyan)) 15%, transparent);
		border-radius: var(--radius-sm);
		color: var(--stat-color, var(--neon-cyan));
		flex-shrink: 0;
	}

	.stat-info {
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
	}

	.stat-value {
		font-size: var(--text-base);
		font-weight: 700;
		color: var(--neon-cyan);
		line-height: 1;
	}

	.stat-label {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	/* Detail Sections */
	.detail-section {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.section-header {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--neon-cyan);
	}

	.section-title {
		font-size: var(--text-sm);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.03em;
		color: var(--text-secondary);
	}

	.section-count {
		margin-left: auto;
		padding: var(--space-0-5) var(--space-2);
		background: rgba(0, 245, 255, 0.1);
		border-radius: var(--radius-full);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--neon-cyan);
	}

	.detail-description {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		line-height: 1.7;
		margin: 0;
	}

	/* Symptom List */
	.symptom-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.symptom-list li {
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		background: rgba(255, 170, 0, 0.05);
		border: 1px solid rgba(255, 170, 0, 0.1);
		border-radius: var(--radius-md);
		font-size: var(--text-sm);
		color: var(--text-secondary);
		opacity: 0;
		animation: fadeInUp 0.3s var(--ease-luxury) forwards;
	}

	@keyframes fadeInUp {
		from {
			opacity: 0;
			transform: translateY(8px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.symptom-marker {
		width: 6px;
		height: 6px;
		background: #ffaa00;
		border-radius: 50%;
		margin-top: 6px;
		flex-shrink: 0;
		box-shadow: 0 0 8px #ffaa00;
	}

	/* Steps List */
	.steps-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.step-card {
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-lg);
		padding: var(--space-4);
		opacity: 0;
		animation: fadeInUp 0.3s var(--ease-luxury) forwards;
	}

	.step-header {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		margin-bottom: var(--space-2);
	}

	.step-number {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		background: linear-gradient(135deg, var(--neon-cyan), var(--neon-violet));
		border-radius: 50%;
		font-size: var(--text-xs);
		font-weight: 700;
		color: var(--bg-primary);
		flex-shrink: 0;
	}

	.step-name {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.step-description {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		margin: 0 0 var(--space-3);
		line-height: 1.5;
	}

	.step-commands {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.command-item {
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		font-size: var(--text-xs);
		color: var(--neon-electric, #00ffaa);
		background: var(--bg-tertiary, #141a2e);
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-md);
		font-family: var(--font-mono);
		word-break: break-all;
		line-height: 1.5;
	}

	.command-prompt {
		color: var(--neon-cyan);
		font-weight: 600;
		flex-shrink: 0;
	}

	/* Panel Footer */
	.detail-footer {
		padding: var(--space-4);
		border-top: 1px solid var(--glass-border);
		background: rgba(0, 0, 0, 0.2);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Racing Trail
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
		.main-content.panel-open .scenarios-panel {
			margin-right: 0;
		}

		.detail-panel {
			width: 100%;
			max-width: 450px;
		}
	}

	@media (max-width: 1200px) {
		.main-content {
			flex-direction: column;
		}

		.groups-panel {
			width: 100%;
			max-height: 300px;
		}

		.groups-list {
			flex-direction: row;
			flex-wrap: wrap;
		}

		.group-card {
			flex: 1 1 calc(50% - var(--space-2));
			min-width: 200px;
		}
	}

	@media (max-width: 768px) {
		.page-header {
			flex-direction: column;
			align-items: flex-start;
			gap: var(--space-4);
		}

		.search-container {
			width: 100%;
			min-width: auto;
		}

		.group-card {
			flex: 1 1 100%;
		}

		.detail-panel {
			top: 0;
			right: 0;
			max-height: 100vh;
			border-radius: 0;
		}

		.stats-grid {
			grid-template-columns: 1fr;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.scenarios-page,
		.group-card,
		.scenario-card,
		.step-card,
		.symptom-list li {
			opacity: 1;
			transform: none;
			animation: none;
		}

		.ambient-orb,
		.racing-trail::after,
		.pulse-glow,
		:global(.spin),
		:global(.bounce) {
			animation: none;
		}
	}
</style>