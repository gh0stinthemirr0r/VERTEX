<script lang="ts">
	import { onMount, onDestroy, tick } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import {
		Terminal, Send, Trash2, Copy, Pin, PinOff,
		ChevronUp, ChevronDown, History, Command
	} from 'lucide-svelte';

	// Types
	interface ConsoleOutput {
		id: string;
		command: string;
		output: string;
		timestamp: Date;
		isAutomated: boolean;
		isPinned: boolean;
	}

	// Props
	interface Props {
		outputs?: ConsoleOutput[];
		connected?: boolean;
		hostname?: string;
		onCommand?: (command: string) => void;
		maxOutputs?: number;
	}

	let {
		outputs = [],
		connected = false,
		hostname = 'firewall',
		onCommand,
		maxOutputs = 100
	}: Props = $props();

	// State
	let commandInput = $state('');
	let outputContainer: HTMLDivElement;
	let inputElement: HTMLInputElement;
	let commandHistory = $state<string[]>([]);
	let historyIndex = $state(-1);
	let showAutocomplete = $state(false);
	let autoScrollEnabled = $state(true);
	let isHovered = $state(false);

	// Common PAN-OS commands for autocomplete
	const commonCommands = [
		'show system info',
		'show session info',
		'show session meter',
		'show session packet-buffer-protection',
		'show counter global',
		'show counter global filter delta yes',
		'show running resource-monitor minute last 5',
		'show running resource-monitor ingress-backlogs',
		'show high-availability state',
		'show high-availability session-sync',
		'show interface all',
		'show log system last 50',
		'show log threat last 50',
		'show global-protect-gateway current-user',
		'show routing route',
		'show arp all',
		'show jobs all',
		'debug dataplane show ssl-decrypt memory',
		'debug dataplane pool statistics',
	];

	// Filtered autocomplete suggestions
	let suggestions = $derived(() => {
		if (!commandInput) return [];
		const input = commandInput.toLowerCase();
		return commonCommands.filter(c => c.toLowerCase().startsWith(input)).slice(0, 5);
	});

	// Syntax highlighting for PAN-OS output
	function highlightOutput(text: string): string {
		return text
			// Commands and keywords
			.replace(/\b(show|set|debug|less|test|clear|request|configure)\b/gi, '<span class="keyword">$1</span>')
			// Numbers and values
			.replace(/(\d+(\.\d+)?(%|ms|MB|GB|Kbps|Mbps|Gbps)?)/g, '<span class="number">$1</span>')
			// IP addresses
			.replace(/\b(\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}(\/\d{1,2})?)\b/g, '<span class="ip">$1</span>')
			// Interface names
			.replace(/\b(ethernet\d+\/\d+(\.\d+)?|ae\d+(\.\d+)?|loopback\.\d+|tunnel\.\d+|vlan\.\d+)\b/gi, '<span class="interface">$1</span>')
			// Status indicators
			.replace(/\b(up|active|enabled|yes|true|synchronized|ok)\b/gi, '<span class="status-good">$1</span>')
			.replace(/\b(down|passive|disabled|no|false|error|fail|critical)\b/gi, '<span class="status-bad">$1</span>')
			.replace(/\b(warning|pending|tentative|unknown)\b/gi, '<span class="status-warn">$1</span>')
			// Timestamps
			.replace(/(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}|\d{2}:\d{2}:\d{2})/g, '<span class="timestamp">$1</span>');
	}

	function sendCommand() {
		if (!commandInput.trim() || !connected) return;

		const cmd = commandInput.trim();

		// Add to history (avoid duplicates)
		if (commandHistory[commandHistory.length - 1] !== cmd) {
			commandHistory = [...commandHistory, cmd];
		}
		historyIndex = -1;

		if (onCommand) {
			onCommand(cmd);
		}

		commandInput = '';
		showAutocomplete = false;
	}

	function handleKeyDown(event: KeyboardEvent) {
		if (event.key === 'Enter') {
			event.preventDefault();
			sendCommand();
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			navigateHistory(-1);
		} else if (event.key === 'ArrowDown') {
			event.preventDefault();
			navigateHistory(1);
		} else if (event.key === 'Tab' && suggestions().length > 0) {
			event.preventDefault();
			commandInput = suggestions()[0];
			showAutocomplete = false;
		} else if (event.key === 'Escape') {
			showAutocomplete = false;
		}
	}

	function navigateHistory(direction: number) {
		if (commandHistory.length === 0) return;

		const newIndex = historyIndex === -1
			? (direction === -1 ? commandHistory.length - 1 : 0)
			: Math.max(0, Math.min(commandHistory.length - 1, historyIndex + direction));

		historyIndex = newIndex;
		commandInput = commandHistory[newIndex] || '';
	}

	function selectSuggestion(cmd: string) {
		commandInput = cmd;
		showAutocomplete = false;
		inputElement?.focus();
	}

	function togglePin(outputId: string) {
		// Would emit event to parent to toggle pin
		console.log('Toggle pin:', outputId);
	}

	function copyOutput(text: string) {
		navigator.clipboard.writeText(text);
	}

	function clearConsole() {
		// Would emit event to parent to clear
		console.log('Clear console');
	}

	// Auto-scroll effect
	$effect(() => {
		if (autoScrollEnabled && !isHovered && outputContainer && outputs.length > 0) {
			tick().then(() => {
				outputContainer.scrollTop = outputContainer.scrollHeight;
			});
		}
	});

	// Focus input on mount
	onMount(() => {
		inputElement?.focus();
	});
</script>

<div class="live-console">
	<!-- Console Header -->
	<div class="console-header">
		<div class="header-left">
			<Terminal size={16} />
			<span class="console-title">SSH Console</span>
			<span class="connection-status" class:connected>
				{connected ? 'Connected' : 'Disconnected'}
			</span>
		</div>

		<div class="header-right">
			<button class="header-btn" title="Command History">
				<History size={14} />
			</button>
			<button class="header-btn" onclick={clearConsole} title="Clear">
				<Trash2 size={14} />
			</button>
		</div>
	</div>

	<!-- Output Area -->
	<div
		class="console-output"
		bind:this={outputContainer}
		onmouseenter={() => isHovered = true}
		onmouseleave={() => isHovered = false}
	>
		{#each outputs as output (output.id)}
			<div
				class="output-block"
				class:automated={output.isAutomated}
				class:pinned={output.isPinned}
				transition:fly={{ y: 20, duration: 150 }}
			>
				<div class="output-header">
					<span class="output-prompt">
						{output.isAutomated ? '[AUTO]' : ''} admin@{hostname}>
					</span>
					<span class="output-command">{output.command}</span>
					<span class="output-time">
						{output.timestamp.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false })}
					</span>
					<div class="output-actions">
						<button class="action-btn" onclick={() => copyOutput(output.output)} title="Copy">
							<Copy size={12} />
						</button>
						<button class="action-btn" onclick={() => togglePin(output.id)} title={output.isPinned ? 'Unpin' : 'Pin'}>
							{#if output.isPinned}
								<PinOff size={12} />
							{:else}
								<Pin size={12} />
							{/if}
						</button>
					</div>
				</div>
				<pre class="output-content">{@html highlightOutput(output.output)}</pre>
			</div>
		{/each}

		{#if outputs.length === 0}
			<div class="empty-state">
				<Terminal size={32} />
				<p>No command output yet</p>
				<p class="hint">Type a command below or wait for automated polling</p>
			</div>
		{/if}
	</div>

	<!-- Command Input -->
	<div class="console-input">
		<span class="input-prompt">admin@{hostname}></span>
		<div class="input-wrapper">
			<input
				type="text"
				bind:this={inputElement}
				bind:value={commandInput}
				onkeydown={handleKeyDown}
				onfocus={() => showAutocomplete = true}
				placeholder={connected ? 'Enter command...' : 'Not connected'}
				disabled={!connected}
			/>

			<!-- Autocomplete Dropdown -->
			{#if showAutocomplete && suggestions().length > 0}
				<div class="autocomplete" transition:fade={{ duration: 100 }}>
					{#each suggestions() as suggestion}
						<button
							class="suggestion"
							onclick={() => selectSuggestion(suggestion)}
						>
							<Command size={12} />
							{suggestion}
						</button>
					{/each}
				</div>
			{/if}
		</div>
		<button
			class="send-btn"
			onclick={sendCommand}
			disabled={!connected || !commandInput.trim()}
		>
			<Send size={16} />
		</button>
	</div>
</div>

<style>
	.live-console {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(0, 0, 0, 0.3);
		font-family: 'JetBrains Mono', 'Fira Code', monospace;
	}

	/* Header */
	.console-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
		flex-shrink: 0;
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #00ff88;
	}

	.console-title {
		font-size: 0.75rem;
		font-weight: 600;
	}

	.connection-status {
		padding: 0.125rem 0.5rem;
		background: rgba(255, 51, 102, 0.1);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: 4px;
		font-size: 0.625rem;
		color: #ff3366;
	}

	.connection-status.connected {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.header-right {
		display: flex;
		gap: 0.25rem;
	}

	.header-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.header-btn:hover {
		background: rgba(0, 255, 136, 0.1);
		color: #00ff88;
	}

	/* Output Area */
	.console-output {
		flex: 1;
		overflow-y: auto;
		padding: 0.5rem;
	}

	.console-output::-webkit-scrollbar {
		width: 6px;
	}

	.console-output::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
	}

	.console-output::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 3px;
	}

	/* Output Block */
	.output-block {
		margin-bottom: 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 6px;
		overflow: hidden;
	}

	.output-block.automated {
		border-left: 2px solid rgba(0, 200, 255, 0.3);
	}

	.output-block.pinned {
		border-color: rgba(255, 170, 0, 0.3);
		background: rgba(255, 170, 0, 0.05);
	}

	.output-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.375rem 0.5rem;
		background: rgba(0, 255, 136, 0.05);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.output-prompt {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.output-command {
		flex: 1;
		font-size: 0.75rem;
		color: #00ff88;
		font-weight: 500;
	}

	.output-time {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.output-actions {
		display: flex;
		gap: 0.25rem;
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.output-block:hover .output-actions {
		opacity: 1;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: transparent;
		border: none;
		border-radius: 3px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.action-btn:hover {
		background: rgba(0, 255, 136, 0.1);
		color: #00ff88;
	}

	.output-content {
		margin: 0;
		padding: 0.5rem;
		font-size: 0.6875rem;
		line-height: 1.5;
		color: rgba(255, 255, 255, 0.8);
		white-space: pre-wrap;
		word-break: break-all;
		overflow-x: auto;
	}

	/* Syntax Highlighting */
	.output-content :global(.keyword) {
		color: #00c8ff;
		font-weight: 500;
	}

	.output-content :global(.number) {
		color: #ffaa00;
	}

	.output-content :global(.ip) {
		color: #00ff88;
	}

	.output-content :global(.interface) {
		color: #bf7fff;
	}

	.output-content :global(.status-good) {
		color: #00ff88;
		font-weight: 500;
	}

	.output-content :global(.status-bad) {
		color: #ff3366;
		font-weight: 500;
		background: rgba(255, 51, 102, 0.1);
		padding: 0 0.25rem;
		border-radius: 2px;
	}

	.output-content :global(.status-warn) {
		color: #ffaa00;
	}

	.output-content :global(.timestamp) {
		color: rgba(255, 255, 255, 0.4);
	}

	/* Empty State */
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

	.empty-state p {
		margin: 0;
		font-size: 0.875rem;
	}

	.empty-state .hint {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.2);
	}

	/* Input Area */
	.console-input {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border-top: 1px solid rgba(0, 255, 136, 0.1);
		flex-shrink: 0;
	}

	.input-prompt {
		font-size: 0.75rem;
		color: #00ff88;
		white-space: nowrap;
	}

	.input-wrapper {
		flex: 1;
		position: relative;
	}

	.console-input input {
		width: 100%;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 4px;
		color: white;
		font-size: 0.75rem;
		font-family: inherit;
		outline: none;
		transition: border-color 0.15s ease;
	}

	.console-input input:focus {
		border-color: #00ff88;
	}

	.console-input input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.console-input input:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	/* Autocomplete */
	.autocomplete {
		position: absolute;
		bottom: 100%;
		left: 0;
		right: 0;
		margin-bottom: 4px;
		background: rgba(10, 15, 30, 0.95);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 6px;
		overflow: hidden;
		z-index: 100;
	}

	.suggestion {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: none;
		color: rgba(255, 255, 255, 0.7);
		font-size: 0.75rem;
		font-family: inherit;
		text-align: left;
		cursor: pointer;
		transition: all 0.1s ease;
	}

	.suggestion:hover {
		background: rgba(0, 255, 136, 0.1);
		color: white;
	}

	.suggestion:first-child {
		background: rgba(0, 255, 136, 0.05);
	}

	/* Send Button */
	.send-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		color: #00ff88;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.send-btn:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.2);
		border-color: #00ff88;
	}

	.send-btn:disabled {
		opacity: 0.3;
		cursor: not-allowed;
	}
</style>
