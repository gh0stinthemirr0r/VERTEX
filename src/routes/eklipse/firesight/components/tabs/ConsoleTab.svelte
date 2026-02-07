<script lang="ts">
	import { fade } from 'svelte/transition';
	import { Terminal, Play, Square, Trash2, Download, Copy, CheckCircle, Clock, AlertCircle } from 'lucide-svelte';
	import { onMount } from 'svelte';

	// Props
	interface Props {
		firewallId: string;
		onExecuteCommand?: (command: string) => Promise<string>;
	}

	let { firewallId, onExecuteCommand }: Props = $props();

	// State
	let commandInput = $state('');
	let commandHistory = $state<CommandEntry[]>([]);
	let historyIndex = $state(-1);
	let isExecuting = $state(false);
	let outputEl: HTMLDivElement;
	let inputEl: HTMLInputElement;

	interface CommandEntry {
		id: string;
		command: string;
		output: string;
		timestamp: Date;
		duration: number;
		success: boolean;
	}

	// Common PAN-OS commands for quick access
	const quickCommands = [
		{ label: 'show system info', cmd: 'show system info' },
		{ label: 'show running resource', cmd: 'show running resource-monitor' },
		{ label: 'show session info', cmd: 'show session info' },
		{ label: 'show counter global', cmd: 'show counter global' },
		{ label: 'show high-availability', cmd: 'show high-availability all' },
		{ label: 'show interface all', cmd: 'show interface all' },
		{ label: 'show routing route', cmd: 'show routing route' },
		{ label: 'show vpn ipsec-sa', cmd: 'show vpn ipsec-sa' },
	];

	// Command history navigation
	const previousCommands = $derived(() => {
		return commandHistory.map(h => h.command);
	});

	function handleKeyDown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey) {
			e.preventDefault();
			executeCommand();
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			navigateHistory(-1);
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			navigateHistory(1);
		} else if (e.key === 'c' && e.ctrlKey && isExecuting) {
			// Cancel would go here if we implement cancellation
		}
	}

	function navigateHistory(direction: number) {
		const cmds = previousCommands();
		if (cmds.length === 0) return;

		let newIndex = historyIndex + direction;
		if (newIndex < -1) newIndex = -1;
		if (newIndex >= cmds.length) newIndex = cmds.length - 1;

		historyIndex = newIndex;
		if (newIndex === -1) {
			commandInput = '';
		} else {
			commandInput = cmds[cmds.length - 1 - newIndex];
		}
	}

	async function executeCommand() {
		const cmd = commandInput.trim();
		if (!cmd || isExecuting) return;

		isExecuting = true;
		const startTime = Date.now();
		const entryId = crypto.randomUUID();

		// Add placeholder entry
		const entry: CommandEntry = {
			id: entryId,
			command: cmd,
			output: '',
			timestamp: new Date(),
			duration: 0,
			success: true,
		};

		commandHistory = [...commandHistory, entry];
		commandInput = '';
		historyIndex = -1;

		try {
			let output = '';
			if (onExecuteCommand) {
				output = await onExecuteCommand(cmd);
			} else {
				// Simulated response for demo
				output = `[Demo Mode] Command executed: ${cmd}\n\nNo active SSH connection.`;
			}

			const duration = Date.now() - startTime;

			// Update entry with result
			commandHistory = commandHistory.map(h =>
				h.id === entryId ? { ...h, output, duration, success: true } : h
			);
		} catch (err) {
			const duration = Date.now() - startTime;
			const errorMsg = err instanceof Error ? err.message : 'Unknown error';

			commandHistory = commandHistory.map(h =>
				h.id === entryId ? { ...h, output: `Error: ${errorMsg}`, duration, success: false } : h
			);
		} finally {
			isExecuting = false;
			scrollToBottom();
		}
	}

	function runQuickCommand(cmd: string) {
		commandInput = cmd;
		executeCommand();
	}

	function clearHistory() {
		commandHistory = [];
	}

	function copyOutput(output: string) {
		navigator.clipboard.writeText(output);
	}

	function exportSession() {
		const content = commandHistory.map(h => {
			const header = `\n${'='.repeat(60)}\n[${h.timestamp.toISOString()}] ${h.command}\n${'='.repeat(60)}\n`;
			return header + h.output;
		}).join('\n');

		const blob = new Blob([content], { type: 'text/plain' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = `console_session_${new Date().toISOString().split('T')[0]}.txt`;
		a.click();
		URL.revokeObjectURL(url);
	}

	function scrollToBottom() {
		if (outputEl) {
			setTimeout(() => {
				outputEl.scrollTop = outputEl.scrollHeight;
			}, 50);
		}
	}

	function formatDuration(ms: number): string {
		if (ms < 1000) return `${ms}ms`;
		return `${(ms / 1000).toFixed(2)}s`;
	}

	onMount(() => {
		inputEl?.focus();
	});
</script>

<div class="console-tab" transition:fade={{ duration: 150 }}>
	<!-- Quick Commands -->
	<div class="quick-commands">
		<span class="quick-label">Quick:</span>
		{#each quickCommands as qc}
			<button
				class="quick-btn"
				onclick={() => runQuickCommand(qc.cmd)}
				disabled={isExecuting}
			>
				{qc.label}
			</button>
		{/each}
	</div>

	<!-- Terminal Output -->
	<div class="terminal-output" bind:this={outputEl}>
		{#if commandHistory.length === 0}
			<div class="welcome-message">
				<Terminal size={32} />
				<h3>Eklipse Console</h3>
				<p>Execute PAN-OS operational commands on {firewallId}</p>
				<p class="hint">Type a command or use the quick commands above</p>
			</div>
		{:else}
			{#each commandHistory as entry (entry.id)}
				<div class="command-block" class:error={!entry.success} transition:fade={{ duration: 100 }}>
					<div class="command-header">
						<span class="prompt">{firewallId}#</span>
						<span class="command-text">{entry.command}</span>
						<div class="command-meta">
							{#if entry.duration > 0}
								<span class="duration">
									<Clock size={10} />
									{formatDuration(entry.duration)}
								</span>
							{/if}
							{#if entry.success}
								<CheckCircle size={12} class="success-icon" />
							{:else}
								<AlertCircle size={12} class="error-icon" />
							{/if}
							<button class="copy-btn" onclick={() => copyOutput(entry.output)} title="Copy output">
								<Copy size={12} />
							</button>
						</div>
					</div>
					{#if entry.output}
						<pre class="command-output">{entry.output}</pre>
					{:else if isExecuting && entry === commandHistory[commandHistory.length - 1]}
						<div class="executing">
							<span class="spinner"></span>
							<span>Executing...</span>
						</div>
					{/if}
				</div>
			{/each}
		{/if}
	</div>

	<!-- Command Input -->
	<div class="command-input-area">
		<div class="input-row">
			<span class="prompt">{firewallId}#</span>
			<input
				type="text"
				bind:value={commandInput}
				bind:this={inputEl}
				onkeydown={handleKeyDown}
				placeholder="Enter PAN-OS command..."
				disabled={isExecuting}
				class="command-input"
			/>
			<button
				class="execute-btn"
				onclick={executeCommand}
				disabled={!commandInput.trim() || isExecuting}
			>
				{#if isExecuting}
					<span class="spinner small"></span>
				{:else}
					<Play size={16} />
				{/if}
			</button>
		</div>
		<div class="input-actions">
			<span class="hint">↑↓ Navigate history • Enter to execute</span>
			<div class="action-btns">
				<button class="action-btn" onclick={clearHistory} title="Clear history" disabled={commandHistory.length === 0}>
					<Trash2 size={14} />
				</button>
				<button class="action-btn" onclick={exportSession} title="Export session" disabled={commandHistory.length === 0}>
					<Download size={14} />
				</button>
			</div>
		</div>
	</div>
</div>

<style>
	.console-tab {
		display: flex;
		flex-direction: column;
		height: 100%;
		gap: 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 12px;
		padding: 1rem;
	}

	/* Quick Commands */
	.quick-commands {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid rgba(100, 116, 139, 0.2);
	}

	.quick-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.quick-btn {
		padding: 0.25rem 0.5rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.quick-btn:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.quick-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	/* Terminal Output */
	.terminal-output {
		flex: 1;
		overflow-y: auto;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		line-height: 1.5;
	}

	.welcome-message {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		text-align: center;
		color: rgba(255, 255, 255, 0.3);
		gap: 0.5rem;
	}

	.welcome-message h3 {
		margin: 0;
		font-size: 1.25rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.welcome-message p {
		margin: 0;
		font-size: 0.875rem;
	}

	.welcome-message .hint {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.2);
	}

	.command-block {
		margin-bottom: 1rem;
	}

	.command-block.error .command-output {
		color: #ff3366;
	}

	.command-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.375rem 0;
		border-bottom: 1px solid rgba(100, 116, 139, 0.1);
	}

	.prompt {
		color: #00ff88;
		font-weight: 600;
	}

	.command-text {
		color: #fff;
		flex: 1;
	}

	.command-meta {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.duration {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.4);
	}

	:global(.success-icon) {
		color: #00ff88;
	}

	:global(.error-icon) {
		color: #ff3366;
	}

	.copy-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: none;
		border: none;
		color: rgba(255, 255, 255, 0.3);
		cursor: pointer;
		border-radius: 4px;
		transition: all 0.2s ease;
	}

	.copy-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.command-output {
		margin: 0.5rem 0 0 0;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.8);
		white-space: pre-wrap;
		word-break: break-all;
		font-size: 0.75rem;
	}

	.executing {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem;
		color: #00f0ff;
		font-size: 0.75rem;
	}

	.spinner {
		width: 16px;
		height: 16px;
		border: 2px solid rgba(0, 240, 255, 0.2);
		border-top-color: #00f0ff;
		border-radius: 50%;
		animation: spin 1s linear infinite;
	}

	.spinner.small {
		width: 14px;
		height: 14px;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* Command Input */
	.command-input-area {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding-top: 0.75rem;
		border-top: 1px solid rgba(100, 116, 139, 0.2);
	}

	.input-row {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 8px;
	}

	.input-row:focus-within {
		border-color: rgba(0, 240, 255, 0.5);
	}

	.command-input {
		flex: 1;
		background: none;
		border: none;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		color: #fff;
		outline: none;
	}

	.command-input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.command-input:disabled {
		opacity: 0.5;
	}

	.execute-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		color: #00ff88;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.execute-btn:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.2);
	}

	.execute-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.input-actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}

	.input-actions .hint {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.action-btns {
		display: flex;
		gap: 0.375rem;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.action-btn:disabled {
		opacity: 0.3;
		cursor: not-allowed;
	}
</style>
