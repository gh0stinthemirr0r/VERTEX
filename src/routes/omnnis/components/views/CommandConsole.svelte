<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { OMNNIS_TOKENS } from '$lib/types/omnnis';
	import type { ConsoleEntry, QuickCommand } from '$lib/types/omnnis';
	import { highlightPanOsOutput, analyzeSeverity } from '$lib/utils/panos-syntax';
	import {
		Terminal,
		Send,
		Trash2,
		Copy,
		ChevronRight,
		Clock
	} from 'lucide-svelte';

	interface Props {
		compact?: boolean;
		sessionId?: string;
	}

	let { compact = false, sessionId }: Props = $props();

	let command = $state('');
	let history = $state<ConsoleEntry[]>([]);
	let historyIndex = $state(-1);
	let inputRef: HTMLInputElement;
	let outputRef: HTMLDivElement;

	// Quick commands for sidebar
	const quickCommands: QuickCommand[] = [
		{ label: 'SysInfo', icon: 'Cpu', cmd: 'show system info', category: 'system' },
		{ label: 'Sessions', icon: 'Network', cmd: 'show session info', category: 'session' },
		{ label: 'Resources', icon: 'Activity', cmd: 'show system resources', category: 'system' },
		{ label: 'PBP', icon: 'Shield', cmd: 'show session packet-buffer-protection', category: 'session' },
		{ label: 'Counters', icon: 'BarChart', cmd: 'show counter global filter delta yes', category: 'counters' },
	];

	// Mock PAN-OS responses for demonstration
	const MOCK_RESPONSES: Record<string, string> = {
		'show system info': `hostname: PA-3260-prod
model: PA-3260
serial: 00123456789
sw-version: 10.2.3
app-version: 8745-8456
threat-version: 8745-8456 (2024/01/15)
wildfire-version: 824135-829572
url-filtering-version: 20240115.20219
uptime: 45 days, 12:34:56
family: 3200`,
		'show session info': `--------------------------------------------------------------------------------
Session Info:
--------------------------------------------------------------------------------
num-active:                   125432
num-max:                      500000
num-tcp:                      98234
num-udp:                      25198
num-icmp:                     2000
pkt-buf-prot:                 no
throughput:                   1234567 kbps
cps:                          1523
new-session-rate:             1523/s`,
		'show system resources': `Resource utilization:
--------------------------------------------------------------------------------
CPU Management Plane:         42.5%
CPU Data Plane:               28.3%
Memory:                       68.2%
Disk:                         45.8%
Load Average:                 1.23 1.45 1.67
Swap:                         0.0%`,
		'show counter global filter delta yes': `Global counters:
--------------------------------------------------------------------------------
name                          value      rate     severity
flow_no_rule_drop            1234        12       drop
flow_action_drop             567         5        drop
pktbuf_pkt_drop              0           0        drop
pbp_tot_pkts_dropped         0           0        drop
tcp_drop_out_of_wnd          89          1        drop
session_install_error        0           0        error
flow_dos_pps_ratelimit       0           0        drop`
	};

	function getMockResponse(cmd: string): string {
		// Check for exact match first
		if (MOCK_RESPONSES[cmd]) {
			return MOCK_RESPONSES[cmd];
		}
		// Check for partial match
		for (const [key, value] of Object.entries(MOCK_RESPONSES)) {
			if (cmd.startsWith(key)) {
				return value;
			}
		}
		return `Command executed: ${cmd}\n\nNo mock response available for this command.`;
	}

	async function executeCommand(cmd: string) {
		if (!cmd.trim()) return;

		const startTime = Date.now();

		// Add to history
		const entry: ConsoleEntry = {
			timestamp: new Date().toISOString(),
			command: cmd,
			alias: cmd.split(' ').slice(0, 2).join('_'),
			rawOutput: 'Executing command...',
			duration: 0,
			parsedMetrics: [],
			delta: [],
			severity: 'normal'
		};

		history = [...history, entry];
		command = '';
		historyIndex = -1;

		// Scroll to bottom
		await tick();
		if (outputRef) {
			outputRef.scrollTop = outputRef.scrollHeight;
		}

		const idx = history.length - 1;

		// Execute via Tauri backend if sessionId available, otherwise use mock
		if (sessionId) {
			try {
				const result = await invoke<{ output: string; success: boolean }>('omnnis_exec_command', {
					sessionId,
					command: cmd
				});
				const duration = Date.now() - startTime;
				const severity = analyzeSeverity(result.output);
				history[idx] = {
					...history[idx],
					rawOutput: result.output,
					duration,
					severity
				};
			} catch (err) {
				const duration = Date.now() - startTime;
				history[idx] = {
					...history[idx],
					rawOutput: `Error: ${err}`,
					duration,
					severity: 'error'
				};
			}
		} else {
			// Fallback to mock for preview/demo mode
			setTimeout(() => {
				const mockOutput = getMockResponse(cmd);
				const severity = analyzeSeverity(mockOutput);
				history[idx] = {
					...history[idx],
					rawOutput: mockOutput,
					duration: Math.floor(Math.random() * 500) + 100,
					severity
				};
			}, 500);
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			executeCommand(command);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			if (historyIndex < history.length - 1) {
				historyIndex++;
				command = history[history.length - 1 - historyIndex]?.command || '';
			}
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			if (historyIndex > 0) {
				historyIndex--;
				command = history[history.length - 1 - historyIndex]?.command || '';
			} else {
				historyIndex = -1;
				command = '';
			}
		}
	}

	function clearHistory() {
		history = [];
	}

	function copyOutput(text: string) {
		navigator.clipboard.writeText(text);
	}

	function formatTimestamp(ts: string): string {
		return new Date(ts).toLocaleTimeString('en-US', {
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit'
		});
	}

	onMount(() => {
		if (!compact && inputRef) {
			inputRef.focus();
		}
	});
</script>

<div class="command-console" class:compact>
	<div class="console-header">
		<div class="header-title">
			<Terminal size={16} />
			<span>SSH Console</span>
		</div>
		{#if !compact}
			<div class="header-actions">
				<button class="action-btn" onclick={clearHistory} title="Clear History">
					<Trash2 size={14} />
				</button>
			</div>
		{/if}
	</div>

	{#if !compact}
		<div class="quick-commands">
			{#each quickCommands as qc}
				<button class="quick-cmd" onclick={() => executeCommand(qc.cmd)} title={qc.cmd}>
					{qc.label}
				</button>
			{/each}
		</div>
	{/if}

	<div class="console-output" bind:this={outputRef}>
		{#if history.length === 0}
			<div class="empty-state">
				<Terminal size={32} />
				<p>No commands executed yet</p>
				<p class="hint">Type a command or use quick commands above</p>
			</div>
		{:else}
			{#each history as entry}
				<div class="output-entry" class:severity-warning={entry.severity === 'warning'} class:severity-error={entry.severity === 'error'}>
					<div class="entry-header">
						<span class="timestamp">
							<Clock size={12} />
							{formatTimestamp(entry.timestamp)}
						</span>
						<span class="command-text">
							<ChevronRight size={12} />
							{entry.command}
						</span>
						<button class="copy-btn" onclick={() => copyOutput(entry.rawOutput)} title="Copy Output">
							<Copy size={12} />
						</button>
					</div>
					<pre class="output-text">{@html highlightPanOsOutput(entry.rawOutput)}</pre>
					{#if entry.duration > 0}
						<span class="duration">{entry.duration}ms</span>
					{/if}
				</div>
			{/each}
		{/if}
	</div>

	<div class="console-input">
		<span class="prompt">$</span>
		<input
			type="text"
			bind:value={command}
			bind:this={inputRef}
			onkeydown={handleKeydown}
			placeholder={compact ? "Command..." : "Enter PAN-OS command..."}
			spellcheck="false"
			autocomplete="off"
		/>
		<button class="send-btn" onclick={() => executeCommand(command)} disabled={!command.trim()}>
			<Send size={16} />
		</button>
	</div>
</div>

<style>
	.command-console {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 8px;
		overflow: hidden;
	}

	.command-console.compact {
		max-height: 300px;
	}

	.console-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.8125rem;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.7);
	}

	.header-title :global(svg) {
		color: #00E5FF;
	}

	.header-actions {
		display: flex;
		gap: 0.5rem;
	}

	.action-btn {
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

	.action-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.quick-commands {
		display: flex;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.1);
		overflow-x: auto;
	}

	.quick-cmd {
		padding: 0.375rem 0.75rem;
		background: rgba(0, 229, 255, 0.1);
		border: 1px solid rgba(0, 229, 255, 0.2);
		border-radius: 4px;
		color: #00E5FF;
		font-size: 0.75rem;
		font-family: 'JetBrains Mono', monospace;
		white-space: nowrap;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.quick-cmd:hover {
		background: rgba(0, 229, 255, 0.2);
		border-color: rgba(0, 229, 255, 0.4);
	}

	.console-output {
		flex: 1;
		overflow-y: auto;
		padding: 1rem;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.75rem;
	}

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
	}

	.empty-state .hint {
		font-size: 0.6875rem;
	}

	.output-entry {
		margin-bottom: 1rem;
		padding-bottom: 1rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.output-entry:last-child {
		border-bottom: none;
	}

	.output-entry.severity-warning .output-text {
		border-left: 3px solid #FFD740;
	}

	.output-entry.severity-error .output-text {
		border-left: 3px solid #FF1744;
	}

	.entry-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.5rem;
	}

	.timestamp {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		color: rgba(255, 255, 255, 0.3);
		font-size: 0.6875rem;
	}

	.command-text {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		color: #00E5FF;
		font-weight: 500;
	}

	.copy-btn {
		margin-left: auto;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.3);
		cursor: pointer;
		opacity: 0;
		transition: all 0.15s ease;
	}

	.output-entry:hover .copy-btn {
		opacity: 1;
	}

	.copy-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
	}

	.output-text {
		margin: 0;
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.8);
		white-space: pre-wrap;
		word-break: break-word;
		line-height: 1.5;
	}

	.duration {
		display: inline-block;
		margin-top: 0.5rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.3);
	}

	.console-input {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.prompt {
		color: #00E5FF;
		font-family: 'JetBrains Mono', monospace;
		font-weight: 600;
	}

	.console-input input {
		flex: 1;
		background: transparent;
		border: none;
		color: #fff;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.8125rem;
		outline: none;
	}

	.console-input input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.send-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: rgba(0, 229, 255, 0.2);
		border: none;
		border-radius: 6px;
		color: #00E5FF;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.send-btn:hover:not(:disabled) {
		background: rgba(0, 229, 255, 0.3);
	}

	.send-btn:disabled {
		opacity: 0.3;
		cursor: not-allowed;
	}
</style>
