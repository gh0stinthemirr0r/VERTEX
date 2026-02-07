<script lang="ts">
	import { fly, fade, slide } from 'svelte/transition';
	import { cubicOut, backOut } from 'svelte/easing';
	import {
		X, Play, Pause, Square, RotateCcw, ChevronRight, ChevronLeft,
		Terminal, Activity, Zap, Clock, AlertTriangle, CheckCircle2,
		XCircle, Send, Trash2, Copy, FileText, Maximize2, Minimize2,
		ChevronDown, ChevronUp
	} from 'lucide-svelte';
	import { executionState, getOutputHighlights } from '$state/execution.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import ProgressBar from '$components/atoms/ProgressBar.svelte';

	// Component state
	let activeTab = $state<'commands' | 'terminal' | 'console'>('commands');
	let consoleInput = $state('');
	let isExpanded = $state(false);
	let terminalRef = $state<HTMLDivElement | null>(null);
	let autoScroll = $state(true);

	// Auto-scroll terminal
	$effect(() => {
		if (autoScroll && terminalRef && executionState.logs.length > 0) {
			terminalRef.scrollTop = terminalRef.scrollHeight;
		}
	});

	// Format timestamp
	function formatTime(date: Date): string {
		return date.toLocaleTimeString('en-US', {
			hour12: false,
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit'
		});
	}

	// Format duration
	function formatDuration(ms: number): string {
		if (ms < 1000) return `${ms}ms`;
		if (ms < 60000) return `${(ms / 1000).toFixed(1)}s`;
		return `${Math.floor(ms / 60000)}m ${Math.round((ms % 60000) / 1000)}s`;
	}

	// Get status icon
	function getStatusIcon(status: string) {
		switch (status) {
			case 'completed': return CheckCircle2;
			case 'failed': return XCircle;
			case 'running': return Activity;
			case 'skipped': return ChevronRight;
			default: return Clock;
		}
	}

	// Get status color
	function getStatusColor(status: string): string {
		switch (status) {
			case 'completed': return 'var(--neon-electric, #00ffaa)';
			case 'failed': return '#ff3366';
			case 'running': return 'var(--neon-cyan, #00f5ff)';
			case 'skipped': return 'var(--text-tertiary)';
			default: return 'var(--text-secondary)';
		}
	}

	// Get log entry color
	function getLogColor(type: string): string {
		switch (type) {
			case 'error': return '#ff3366';
			case 'warning': return '#ffaa00';
			case 'success': return 'var(--neon-electric, #00ffaa)';
			case 'command': return 'var(--neon-cyan, #00f5ff)';
			case 'analysis': return 'var(--neon-violet, #bf00ff)';
			default: return 'var(--text-secondary)';
		}
	}

	// Handle console submit
	function handleConsoleSubmit() {
		if (!consoleInput.trim()) return;

		executionState.addToHistory(consoleInput);
		const cmdId = executionState.addCommand(consoleInput);
		executionState.startCommand(cmdId);

		// Simulate command execution (in real app, this would call the backend)
		setTimeout(() => {
			executionState.completeCommand(cmdId, `Simulated output for: ${consoleInput}`);
		}, 500 + Math.random() * 1000);

		consoleInput = '';
	}

	// Handle key navigation in console
	function handleConsoleKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey) {
			e.preventDefault();
			handleConsoleSubmit();
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			consoleInput = executionState.historyUp();
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			consoleInput = executionState.historyDown();
		}
	}

	// Copy to clipboard
	async function copyToClipboard(text: string) {
		try {
			await navigator.clipboard.writeText(text);
		} catch (e) {
			console.error('Failed to copy:', e);
		}
	}

	// Highlight output text
	function highlightOutput(output: string): string {
		const highlights = getOutputHighlights(output);
		if (highlights.length === 0) return escapeHtml(output);

		// Sort highlights by start index in reverse order
		const sorted = [...highlights].sort((a, b) => b.startIndex - a.startIndex);

		let result = output;
		for (const h of sorted) {
			const before = result.slice(0, h.startIndex);
			const match = result.slice(h.startIndex, h.endIndex);
			const after = result.slice(h.endIndex);
			const className = `highlight-${h.type}`;
			result = `${before}<span class="${className}">${escapeHtml(match)}</span>${after}`;
		}

		// Escape any remaining HTML
		return result.replace(/(?<!<span class="highlight-[^"]*">)[^<>]*(?=<|$)/g, match => escapeHtml(match));
	}

	function escapeHtml(text: string): string {
		return text
			.replace(/&/g, '&amp;')
			.replace(/</g, '&lt;')
			.replace(/>/g, '&gt;')
			.replace(/"/g, '&quot;')
			.replace(/'/g, '&#039;');
	}
</script>

{#if executionState.isOpen}
	<aside
		class="execution-sidebar glass-panel"
		class:expanded={isExpanded}
		transition:fly={{ x: 420, duration: 400, easing: backOut }}
	>
		<!-- Top Glow Line -->
		<div class="sidebar-glow-line"></div>

		<!-- Header -->
		<header class="sidebar-header">
			<div class="header-left">
				<div class="header-icon" class:executing={executionState.isExecuting}>
					{#if executionState.mode === 'bucket'}
						<Activity size={20} />
					{:else if executionState.mode === 'scenario'}
						<Zap size={20} />
					{:else}
						<Terminal size={20} />
					{/if}
				</div>
				<div class="header-text">
					<h2>
						{#if executionState.mode === 'bucket' && executionState.currentBucket}
							{executionState.currentBucket.name}
						{:else if executionState.mode === 'scenario' && executionState.currentScenario}
							{executionState.currentScenario.name}
						{:else}
							Manual Console
						{/if}
					</h2>
					<span class="header-subtitle">
						{#if executionState.mode === 'bucket' && executionState.currentBucket}
							Tier {executionState.currentBucket.tier} - {executionState.currentBucket.tier_name}
						{:else if executionState.mode === 'scenario' && executionState.currentScenario}
							{executionState.currentScenario.complexity} Complexity
						{:else}
							Interactive Command Mode
						{/if}
					</span>
				</div>
			</div>
			<div class="header-actions">
				<button
					class="icon-btn"
					onclick={() => isExpanded = !isExpanded}
					title={isExpanded ? 'Minimize' : 'Maximize'}
				>
					{#if isExpanded}
						<Minimize2 size={16} />
					{:else}
						<Maximize2 size={16} />
					{/if}
				</button>
				<button class="icon-btn close-btn" onclick={() => executionState.close()} title="Close">
					<X size={18} />
				</button>
			</div>
		</header>

		<!-- Progress Bar (when executing) -->
		{#if executionState.isExecuting || executionState.completedCommands > 0}
			<div class="progress-section" transition:slide={{ duration: 200 }}>
				<div class="progress-info">
					<span class="progress-label">
						{executionState.isExecuting ? 'Executing...' : 'Completed'}
					</span>
					<span class="progress-stats">
						{executionState.completedCommands}/{executionState.totalCommands}
					</span>
				</div>
				<ProgressBar
					value={executionState.progress}
					max={100}
					color="gradient"
					size="sm"
					animated={executionState.isExecuting}
				/>
				{#if executionState.findingsCount > 0}
					<div class="findings-summary">
						<AlertTriangle size={14} />
						<span>{executionState.findingsCount} findings</span>
						{#if executionState.criticalFindings > 0}
							<span class="critical-badge">{executionState.criticalFindings} critical</span>
						{/if}
					</div>
				{/if}
			</div>
		{/if}

		<!-- Scenario Steps (when in scenario mode) -->
		{#if executionState.mode === 'scenario' && executionState.currentScenario}
			<div class="steps-section" transition:slide={{ duration: 200 }}>
				<div class="steps-header">
					<span class="steps-label">Step {executionState.currentStepIndex + 1} of {executionState.currentScenario.diagnostic_steps.length}</span>
					<div class="step-nav">
						<button
							class="step-nav-btn"
							onclick={() => executionState.previousStep()}
							disabled={executionState.currentStepIndex === 0}
						>
							<ChevronLeft size={14} />
						</button>
						<button
							class="step-nav-btn"
							onclick={() => executionState.nextStep()}
							disabled={executionState.currentStepIndex >= executionState.currentScenario.diagnostic_steps.length - 1}
						>
							<ChevronRight size={14} />
						</button>
					</div>
				</div>
				{#if executionState.currentStep}
					<div class="current-step">
						<span class="step-name">{executionState.currentStep.name}</span>
						<p class="step-description">{executionState.currentStep.description}</p>
					</div>
				{/if}
			</div>
		{/if}

		<!-- Tab Navigation -->
		<nav class="tab-nav">
			<button
				class="tab-btn"
				class:active={activeTab === 'commands'}
				onclick={() => activeTab = 'commands'}
			>
				<FileText size={16} />
				Commands
				{#if executionState.executedCommands.length > 0}
					<span class="tab-badge">{executionState.executedCommands.length}</span>
				{/if}
			</button>
			<button
				class="tab-btn"
				class:active={activeTab === 'terminal'}
				onclick={() => activeTab = 'terminal'}
			>
				<Terminal size={16} />
				Terminal
			</button>
			<button
				class="tab-btn"
				class:active={activeTab === 'console'}
				onclick={() => activeTab = 'console'}
			>
				<Send size={16} />
				Console
			</button>
		</nav>

		<!-- Tab Content -->
		<div class="tab-content">
			<!-- Commands Tab -->
			{#if activeTab === 'commands'}
				<div class="commands-panel">
					{#if executionState.executedCommands.length === 0}
						<div class="empty-state">
							<Terminal size={32} />
							<p>No commands executed yet</p>
							<span>Start execution or use the console to run commands</span>
						</div>
					{:else}
						<div class="command-list">
							{#each executionState.executedCommands as cmd, i (cmd.id)}
								<button
									class="command-item"
									class:selected={executionState.selectedCommandId === cmd.id}
									class:running={cmd.status === 'running'}
									onclick={() => executionState.selectCommand(cmd.id)}
								>
									<div class="cmd-status" style="color: {getStatusColor(cmd.status)}">
										<svelte:component this={getStatusIcon(cmd.status)} size={16} />
									</div>
									<div class="cmd-info">
										<code class="cmd-text">{cmd.command}</code>
										{#if cmd.durationMs}
											<span class="cmd-duration">{formatDuration(cmd.durationMs)}</span>
										{/if}
									</div>
									{#if cmd.findings && cmd.findings.length > 0}
										<span class="cmd-findings">{cmd.findings.length}</span>
									{/if}
								</button>
							{/each}
						</div>

						<!-- Selected Command Detail -->
						{#if executionState.selectedCommand}
							<div class="command-detail" transition:slide={{ duration: 200 }}>
								<div class="detail-header">
									<span class="detail-title">Output</span>
									<button
										class="copy-btn"
										onclick={() => copyToClipboard(executionState.selectedCommand?.rawOutput || '')}
									>
										<Copy size={14} />
									</button>
								</div>
								<pre class="detail-output">{@html highlightOutput(executionState.selectedCommand.rawOutput || '')}</pre>

								{#if executionState.selectedCommand.findings && executionState.selectedCommand.findings.length > 0}
									<div class="detail-findings">
										<span class="findings-title">Findings ({executionState.selectedCommand.findings.length})</span>
										{#each executionState.selectedCommand.findings as finding}
											<div class="finding-item" class:critical={finding.severity === 'Critical'}>
												<StatusBadge severity={finding.severity} size="xs" />
												<span class="finding-text">{finding.title}</span>
											</div>
										{/each}
									</div>
								{/if}
							</div>
						{/if}
					{/if}
				</div>
			{/if}

			<!-- Terminal Tab -->
			{#if activeTab === 'terminal'}
				<div class="terminal-panel">
					<div class="terminal-header">
						<span class="terminal-title">Execution Log</span>
						<div class="terminal-actions">
							<label class="auto-scroll-toggle">
								<input type="checkbox" bind:checked={autoScroll} />
								Auto-scroll
							</label>
							<button class="icon-btn sm" onclick={() => executionState.clearLogs()}>
								<Trash2 size={14} />
							</button>
						</div>
					</div>
					<div class="terminal-output" bind:this={terminalRef}>
						{#each executionState.logs as log (log.id)}
							<div class="log-entry" style="--log-color: {getLogColor(log.type)}">
								<span class="log-time">{formatTime(log.timestamp)}</span>
								<span class="log-type">[{log.type.toUpperCase()}]</span>
								<span class="log-message">{log.message}</span>
							</div>
						{/each}
						{#if executionState.logs.length === 0}
							<div class="terminal-empty">
								<span>Waiting for execution output...</span>
							</div>
						{/if}
					</div>
				</div>
			{/if}

			<!-- Console Tab -->
			{#if activeTab === 'console'}
				<div class="console-panel">
					<div class="console-header">
						<span class="console-title">Command Console</span>
						<span class="console-hint">Enter commands to execute directly</span>
					</div>
					<div class="console-input-wrapper">
						<span class="console-prompt">$</span>
						<input
							type="text"
							class="console-input"
							placeholder="Enter command..."
							bind:value={consoleInput}
							onkeydown={handleConsoleKeydown}
						/>
						<button
							class="send-btn"
							onclick={handleConsoleSubmit}
							disabled={!consoleInput.trim()}
						>
							<Send size={16} />
						</button>
					</div>
					{#if executionState.commandHistory.length > 0}
						<div class="history-section">
							<span class="history-label">Recent Commands</span>
							<div class="history-list">
								{#each executionState.commandHistory.slice(0, 5) as cmd, i}
									<button
										class="history-item"
										onclick={() => consoleInput = cmd}
									>
										<code>{cmd}</code>
									</button>
								{/each}
							</div>
						</div>
					{/if}
				</div>
			{/if}
		</div>

		<!-- Footer Actions -->
		<footer class="sidebar-footer">
			{#if executionState.isExecuting}
				<NeonButton
					variant="secondary"
					size="sm"
					onclick={() => executionState.isPaused ? executionState.resumeExecution() : executionState.pauseExecution()}
				>
					{#if executionState.isPaused}
						<Play size={16} />
						Resume
					{:else}
						<Pause size={16} />
						Pause
					{/if}
				</NeonButton>
				<NeonButton
					variant="danger"
					size="sm"
					onclick={() => executionState.stopExecution()}
				>
					<Square size={16} />
					Stop
				</NeonButton>
			{:else}
				<NeonButton
					variant="secondary"
					size="sm"
					onclick={() => executionState.reset()}
				>
					<RotateCcw size={16} />
					Reset
				</NeonButton>
				<NeonButton
					variant="primary"
					size="sm"
					onclick={() => executionState.startExecution()}
				>
					<Play size={16} />
					Start
				</NeonButton>
			{/if}
		</footer>
	</aside>
{/if}

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Sidebar Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.execution-sidebar {
		position: fixed;
		top: var(--space-4);
		right: var(--space-4);
		bottom: var(--space-4);
		width: 420px;
		display: flex;
		flex-direction: column;
		z-index: var(--z-modal, 500);
		background: var(--glass-bg, rgba(10, 15, 30, 0.9));
		border: 1px solid var(--glass-border, rgba(0, 245, 255, 0.15));
		border-radius: var(--radius-xl);
		backdrop-filter: blur(20px);
		-webkit-backdrop-filter: blur(20px);
		overflow: hidden;
		box-shadow:
			0 0 60px rgba(0, 0, 0, 0.5),
			0 0 40px rgba(0, 245, 255, 0.1);
		transition: width 0.3s var(--ease-luxury);
	}

	.execution-sidebar.expanded {
		width: 600px;
	}

	.sidebar-glow-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg,
			var(--neon-cyan, #00f5ff) 0%,
			var(--neon-violet, #bf00ff) 50%,
			var(--neon-cyan, #00f5ff) 100%
		);
		opacity: 0.8;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.sidebar-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		padding: var(--space-4);
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
		background: rgba(0, 0, 0, 0.2);
	}

	.header-left {
		display: flex;
		gap: var(--space-3);
		flex: 1;
		min-width: 0;
	}

	.header-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.2);
		border-radius: var(--radius-md);
		color: var(--neon-cyan, #00f5ff);
		flex-shrink: 0;
	}

	.header-icon.executing {
		animation: iconPulse 1.5s ease-in-out infinite;
	}

	@keyframes iconPulse {
		0%, 100% { box-shadow: 0 0 10px rgba(0, 245, 255, 0.2); }
		50% { box-shadow: 0 0 20px rgba(0, 245, 255, 0.5); }
	}

	.header-text {
		flex: 1;
		min-width: 0;
	}

	.header-text h2 {
		font-size: var(--text-base);
		font-weight: 600;
		color: var(--text-primary);
		margin: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.header-subtitle {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.header-actions {
		display: flex;
		gap: var(--space-1);
	}

	.icon-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.icon-btn:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(255, 255, 255, 0.1);
		color: var(--text-secondary);
	}

	.icon-btn.close-btn:hover {
		background: rgba(255, 51, 102, 0.1);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	.icon-btn.sm {
		width: 24px;
		height: 24px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Progress Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-section {
		padding: var(--space-3) var(--space-4);
		background: rgba(0, 245, 255, 0.03);
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
	}

	.progress-info {
		display: flex;
		justify-content: space-between;
		margin-bottom: var(--space-2);
	}

	.progress-label {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.progress-stats {
		font-size: var(--text-xs);
		font-family: var(--font-mono);
		color: var(--neon-cyan);
	}

	.findings-summary {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		margin-top: var(--space-2);
		font-size: var(--text-xs);
		color: #ffaa00;
	}

	.critical-badge {
		padding: 0 var(--space-1);
		background: rgba(255, 51, 102, 0.2);
		border-radius: var(--radius-sm);
		color: #ff3366;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Steps Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.steps-section {
		padding: var(--space-3) var(--space-4);
		background: rgba(191, 0, 255, 0.03);
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
	}

	.steps-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: var(--space-2);
	}

	.steps-label {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--neon-violet);
	}

	.step-nav {
		display: flex;
		gap: var(--space-1);
	}

	.step-nav-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-sm);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.step-nav-btn:hover:not(:disabled) {
		background: rgba(191, 0, 255, 0.1);
		border-color: rgba(191, 0, 255, 0.3);
		color: var(--neon-violet);
	}

	.step-nav-btn:disabled {
		opacity: 0.3;
		cursor: not-allowed;
	}

	.current-step {
		padding: var(--space-2);
		background: rgba(0, 0, 0, 0.2);
		border-radius: var(--radius-md);
	}

	.step-name {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.step-description {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		margin: var(--space-1) 0 0;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Tab Navigation
	   ═══════════════════════════════════════════════════════════════════════════ */

	.tab-nav {
		display: flex;
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
		background: rgba(0, 0, 0, 0.1);
	}

	.tab-btn {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-2);
		padding: var(--space-3);
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		color: var(--text-tertiary);
		font-size: var(--text-xs);
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.tab-btn:hover {
		color: var(--text-secondary);
		background: rgba(255, 255, 255, 0.02);
	}

	.tab-btn.active {
		color: var(--neon-cyan);
		border-bottom-color: var(--neon-cyan);
	}

	.tab-badge {
		padding: 0 var(--space-1);
		min-width: 18px;
		height: 18px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 245, 255, 0.1);
		border-radius: var(--radius-full);
		font-size: 10px;
		color: var(--neon-cyan);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Tab Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.tab-content {
		flex: 1;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	/* Commands Panel */
	.commands-panel {
		flex: 1;
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.empty-state {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-2);
		padding: var(--space-6);
		color: var(--text-tertiary);
		text-align: center;
	}

	.empty-state p {
		font-size: var(--text-sm);
		color: var(--text-secondary);
		margin: 0;
	}

	.empty-state span {
		font-size: var(--text-xs);
	}

	.command-list {
		flex: 1;
		overflow-y: auto;
		padding: var(--space-2);
	}

	.command-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		width: 100%;
		padding: var(--space-3);
		background: transparent;
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		text-align: left;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.command-item:hover {
		background: rgba(255, 255, 255, 0.03);
		border-color: rgba(255, 255, 255, 0.06);
	}

	.command-item.selected {
		background: rgba(0, 245, 255, 0.05);
		border-color: rgba(0, 245, 255, 0.2);
	}

	.command-item.running {
		border-color: rgba(0, 245, 255, 0.3);
		animation: commandPulse 1.5s ease-in-out infinite;
	}

	@keyframes commandPulse {
		0%, 100% { background: rgba(0, 245, 255, 0.02); }
		50% { background: rgba(0, 245, 255, 0.08); }
	}

	.cmd-status {
		flex-shrink: 0;
	}

	.cmd-info {
		flex: 1;
		min-width: 0;
	}

	.cmd-text {
		display: block;
		font-size: var(--text-xs);
		color: var(--neon-electric);
		background: transparent;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.cmd-duration {
		font-size: 10px;
		color: var(--text-tertiary);
		font-family: var(--font-mono);
	}

	.cmd-findings {
		display: flex;
		align-items: center;
		justify-content: center;
		min-width: 20px;
		height: 20px;
		padding: 0 var(--space-1);
		background: rgba(255, 170, 0, 0.1);
		border-radius: var(--radius-full);
		font-size: 10px;
		font-weight: 600;
		color: #ffaa00;
	}

	/* Command Detail */
	.command-detail {
		border-top: 1px solid rgba(255, 255, 255, 0.06);
		background: rgba(0, 0, 0, 0.2);
		max-height: 40%;
		overflow-y: auto;
	}

	.detail-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: var(--space-2) var(--space-3);
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
	}

	.detail-title {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.copy-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		color: var(--text-tertiary);
		cursor: pointer;
		transition: color 0.2s ease;
	}

	.copy-btn:hover {
		color: var(--neon-cyan);
	}

	.detail-output {
		padding: var(--space-3);
		margin: 0;
		font-size: var(--text-xs);
		font-family: var(--font-mono);
		color: var(--text-secondary);
		white-space: pre-wrap;
		word-break: break-all;
		line-height: 1.6;
	}

	.detail-output :global(.highlight-ip-address) {
		color: var(--neon-cyan);
		font-weight: 500;
	}

	.detail-output :global(.highlight-counter) {
		color: var(--neon-violet);
		font-weight: 500;
	}

	.detail-output :global(.highlight-timestamp) {
		color: var(--text-tertiary);
	}

	.detail-output :global(.highlight-error) {
		color: #ff3366;
		font-weight: 600;
	}

	.detail-output :global(.highlight-warning) {
		color: #ffaa00;
		font-weight: 500;
	}

	.detail-output :global(.highlight-success) {
		color: var(--neon-electric);
		font-weight: 500;
	}

	.detail-findings {
		padding: var(--space-3);
		border-top: 1px solid rgba(255, 255, 255, 0.06);
	}

	.findings-title {
		display: block;
		font-size: var(--text-xs);
		font-weight: 600;
		color: #ffaa00;
		margin-bottom: var(--space-2);
	}

	.finding-item {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2);
		background: rgba(255, 255, 255, 0.02);
		border-radius: var(--radius-sm);
		margin-bottom: var(--space-1);
	}

	.finding-item.critical {
		background: rgba(255, 51, 102, 0.1);
	}

	.finding-text {
		font-size: var(--text-xs);
		color: var(--text-secondary);
	}

	/* Terminal Panel */
	.terminal-panel {
		flex: 1;
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.terminal-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: var(--space-2) var(--space-3);
		background: rgba(0, 0, 0, 0.3);
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
	}

	.terminal-title {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-tertiary);
	}

	.terminal-actions {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}

	.auto-scroll-toggle {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		font-size: 10px;
		color: var(--text-tertiary);
		cursor: pointer;
	}

	.auto-scroll-toggle input {
		accent-color: var(--neon-cyan);
	}

	.terminal-output {
		flex: 1;
		overflow-y: auto;
		padding: var(--space-2);
		background: rgba(0, 0, 0, 0.4);
		font-family: var(--font-mono);
	}

	.terminal-empty {
		padding: var(--space-4);
		text-align: center;
		color: var(--text-tertiary);
		font-size: var(--text-xs);
	}

	.log-entry {
		display: flex;
		gap: var(--space-2);
		padding: var(--space-1) 0;
		font-size: 11px;
		line-height: 1.4;
	}

	.log-time {
		color: var(--text-tertiary);
		flex-shrink: 0;
	}

	.log-type {
		color: var(--log-color);
		flex-shrink: 0;
		min-width: 70px;
	}

	.log-message {
		color: var(--text-secondary);
		word-break: break-all;
	}

	/* Console Panel */
	.console-panel {
		flex: 1;
		display: flex;
		flex-direction: column;
		padding: var(--space-4);
	}

	.console-header {
		margin-bottom: var(--space-4);
	}

	.console-title {
		display: block;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.console-hint {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.console-input-wrapper {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 245, 255, 0.2);
		border-radius: var(--radius-md);
		transition: all 0.2s ease;
	}

	.console-input-wrapper:focus-within {
		border-color: var(--neon-cyan);
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.2);
	}

	.console-prompt {
		color: var(--neon-cyan);
		font-family: var(--font-mono);
		font-weight: 700;
	}

	.console-input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		color: var(--text-primary);
		font-family: var(--font-mono);
		font-size: var(--text-sm);
	}

	.console-input::placeholder {
		color: var(--text-tertiary);
	}

	.send-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: rgba(0, 245, 255, 0.1);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-sm);
		color: var(--neon-cyan);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.send-btn:hover:not(:disabled) {
		background: rgba(0, 245, 255, 0.2);
	}

	.send-btn:disabled {
		opacity: 0.3;
		cursor: not-allowed;
	}

	.history-section {
		margin-top: var(--space-4);
	}

	.history-label {
		display: block;
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		margin-bottom: var(--space-2);
	}

	.history-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.history-item {
		padding: var(--space-2);
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid transparent;
		border-radius: var(--radius-sm);
		text-align: left;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.history-item:hover {
		background: rgba(0, 245, 255, 0.05);
		border-color: rgba(0, 245, 255, 0.2);
	}

	.history-item code {
		font-size: var(--text-xs);
		color: var(--text-secondary);
		background: transparent;
		padding: 0;
	}

	/* Footer */
	.sidebar-footer {
		display: flex;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		border-top: 1px solid rgba(255, 255, 255, 0.06);
		background: rgba(0, 0, 0, 0.2);
	}

	.sidebar-footer :global(button) {
		flex: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 768px) {
		.execution-sidebar {
			top: 0;
			right: 0;
			bottom: 0;
			width: 100%;
			border-radius: 0;
		}

		.execution-sidebar.expanded {
			width: 100%;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.header-icon.executing,
		.command-item.running {
			animation: none;
		}
	}
</style>
