// ═══════════════════════════════════════════════════════════════════════════════
// Execution State Management with Svelte 5 Runes
// ═══════════════════════════════════════════════════════════════════════════════

import type {
	BucketInfo,
	BucketType,
	CommandResult,
	Scenario,
	ScenarioStep,
	Finding,
	Severity
} from '$api/types';

/**
 * Execution mode
 */
export type ExecutionMode = 'bucket' | 'scenario' | 'manual';

/**
 * Command status in execution
 */
export type CommandStatus = 'pending' | 'running' | 'completed' | 'failed' | 'skipped';

/**
 * Log entry for terminal output
 */
export interface LogEntry {
	id: string;
	timestamp: Date;
	type: 'info' | 'command' | 'output' | 'error' | 'warning' | 'success' | 'analysis';
	message: string;
	command?: string;
	duration?: number;
	metadata?: Record<string, unknown>;
}

/**
 * Executed command with output
 */
export interface ExecutedCommand {
	id: string;
	command: string;
	status: CommandStatus;
	startedAt?: Date;
	completedAt?: Date;
	durationMs?: number;
	rawOutput?: string;
	parsedOutput?: unknown;
	error?: string;
	findings?: Finding[];
	highlights?: OutputHighlight[];
}

/**
 * Syntax highlight for output
 */
export interface OutputHighlight {
	startIndex: number;
	endIndex: number;
	type: 'key-value' | 'number' | 'warning' | 'error' | 'success' | 'ip-address' | 'timestamp' | 'counter';
	label?: string;
}

/**
 * Execution state using Svelte 5 runes
 */
class ExecutionState {
	// State
	isOpen = $state(false);
	mode = $state<ExecutionMode | null>(null);

	// Current execution target
	currentBucket = $state<BucketInfo | null>(null);
	currentScenario = $state<Scenario | null>(null);
	currentStepIndex = $state(0);

	// Execution status
	isExecuting = $state(false);
	isPaused = $state(false);
	executionStartedAt = $state<Date | null>(null);

	// Commands and outputs
	executedCommands = $state<ExecutedCommand[]>([]);
	selectedCommandId = $state<string | null>(null);

	// Terminal logs
	logs = $state<LogEntry[]>([]);

	// Manual console history
	commandHistory = $state<string[]>([]);
	historyIndex = $state(-1);

	// Derived
	selectedCommand = $derived(
		this.selectedCommandId
			? this.executedCommands.find(c => c.id === this.selectedCommandId)
			: null
	);

	totalCommands = $derived(
		this.mode === 'bucket' && this.currentBucket
			? this.currentBucket.commands.length
			: this.mode === 'scenario' && this.currentScenario
			? this.currentScenario.diagnostic_steps.reduce((acc, step) => acc + step.commands.length, 0)
			: 0
	);

	completedCommands = $derived(
		this.executedCommands.filter(c => c.status === 'completed' || c.status === 'failed').length
	);

	progress = $derived(
		this.totalCommands > 0 ? (this.completedCommands / this.totalCommands) * 100 : 0
	);

	currentStep = $derived(
		this.mode === 'scenario' && this.currentScenario
			? this.currentScenario.diagnostic_steps[this.currentStepIndex]
			: null
	);

	findingsCount = $derived(
		this.executedCommands.reduce((acc, cmd) => acc + (cmd.findings?.length || 0), 0)
	);

	criticalFindings = $derived(
		this.executedCommands.reduce((acc, cmd) =>
			acc + (cmd.findings?.filter(f => f.severity === 'Critical').length || 0), 0)
	);

	/**
	 * Open sidebar for bucket execution
	 */
	openForBucket(bucket: BucketInfo) {
		this.isOpen = true;
		this.mode = 'bucket';
		this.currentBucket = bucket;
		this.currentScenario = null;
		this.reset();
		this.addLog('info', `Starting diagnostic bucket: ${bucket.name}`);
	}

	/**
	 * Open sidebar for scenario execution
	 */
	openForScenario(scenario: Scenario) {
		this.isOpen = true;
		this.mode = 'scenario';
		this.currentScenario = scenario;
		this.currentBucket = null;
		this.currentStepIndex = 0;
		this.reset();
		this.addLog('info', `Starting scenario: ${scenario.name}`);
	}

	/**
	 * Open sidebar for manual command execution
	 */
	openManual() {
		this.isOpen = true;
		this.mode = 'manual';
		this.currentBucket = null;
		this.currentScenario = null;
		this.addLog('info', 'Manual command mode activated');
	}

	/**
	 * Close sidebar
	 */
	close() {
		this.isOpen = false;
	}

	/**
	 * Toggle sidebar
	 */
	toggle() {
		this.isOpen = !this.isOpen;
	}

	/**
	 * Reset execution state
	 */
	reset() {
		this.executedCommands = [];
		this.selectedCommandId = null;
		this.logs = [];
		this.isExecuting = false;
		this.isPaused = false;
		this.executionStartedAt = null;
		this.currentStepIndex = 0;
	}

	/**
	 * Start execution
	 */
	startExecution() {
		this.isExecuting = true;
		this.isPaused = false;
		this.executionStartedAt = new Date();
		this.addLog('info', 'Execution started');
	}

	/**
	 * Pause execution
	 */
	pauseExecution() {
		this.isPaused = true;
		this.addLog('warning', 'Execution paused');
	}

	/**
	 * Resume execution
	 */
	resumeExecution() {
		this.isPaused = false;
		this.addLog('info', 'Execution resumed');
	}

	/**
	 * Stop execution
	 */
	stopExecution() {
		this.isExecuting = false;
		this.isPaused = false;
		this.addLog('warning', 'Execution stopped');
	}

	/**
	 * Complete execution
	 */
	completeExecution() {
		this.isExecuting = false;
		this.isPaused = false;
		const duration = this.executionStartedAt
			? Math.round((Date.now() - this.executionStartedAt.getTime()) / 1000)
			: 0;
		this.addLog('success', `Execution completed in ${duration}s`);
	}

	/**
	 * Add a command to execution queue
	 */
	addCommand(command: string): string {
		const id = `cmd-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`;
		const executedCommand: ExecutedCommand = {
			id,
			command,
			status: 'pending',
		};
		this.executedCommands = [...this.executedCommands, executedCommand];
		return id;
	}

	/**
	 * Start executing a command
	 */
	startCommand(id: string) {
		this.executedCommands = this.executedCommands.map(cmd =>
			cmd.id === id
				? { ...cmd, status: 'running' as CommandStatus, startedAt: new Date() }
				: cmd
		);
		const cmd = this.executedCommands.find(c => c.id === id);
		if (cmd) {
			this.addLog('command', cmd.command);
		}
	}

	/**
	 * Complete a command with output
	 */
	completeCommand(
		id: string,
		output: string,
		findings?: Finding[],
		highlights?: OutputHighlight[]
	) {
		const now = new Date();
		this.executedCommands = this.executedCommands.map(cmd => {
			if (cmd.id !== id) return cmd;
			const durationMs = cmd.startedAt ? now.getTime() - cmd.startedAt.getTime() : 0;
			return {
				...cmd,
				status: 'completed' as CommandStatus,
				completedAt: now,
				durationMs,
				rawOutput: output,
				findings,
				highlights,
			};
		});

		const cmd = this.executedCommands.find(c => c.id === id);
		if (cmd) {
			this.addLog('output', output.slice(0, 200) + (output.length > 200 ? '...' : ''));
			if (findings && findings.length > 0) {
				this.addLog('analysis', `Found ${findings.length} findings`);
			}
		}
	}

	/**
	 * Fail a command
	 */
	failCommand(id: string, error: string) {
		const now = new Date();
		this.executedCommands = this.executedCommands.map(cmd => {
			if (cmd.id !== id) return cmd;
			const durationMs = cmd.startedAt ? now.getTime() - cmd.startedAt.getTime() : 0;
			return {
				...cmd,
				status: 'failed' as CommandStatus,
				completedAt: now,
				durationMs,
				error,
			};
		});
		this.addLog('error', `Command failed: ${error}`);
	}

	/**
	 * Skip a command
	 */
	skipCommand(id: string, reason?: string) {
		this.executedCommands = this.executedCommands.map(cmd =>
			cmd.id === id
				? { ...cmd, status: 'skipped' as CommandStatus, error: reason }
				: cmd
		);
		this.addLog('warning', `Command skipped${reason ? `: ${reason}` : ''}`);
	}

	/**
	 * Select a command to view details
	 */
	selectCommand(id: string | null) {
		this.selectedCommandId = id;
	}

	/**
	 * Move to next scenario step
	 */
	nextStep() {
		if (this.currentScenario && this.currentStepIndex < this.currentScenario.diagnostic_steps.length - 1) {
			this.currentStepIndex++;
			this.addLog('info', `Moving to step ${this.currentStepIndex + 1}: ${this.currentStep?.name}`);
		}
	}

	/**
	 * Move to previous scenario step
	 */
	previousStep() {
		if (this.currentStepIndex > 0) {
			this.currentStepIndex--;
			this.addLog('info', `Moving back to step ${this.currentStepIndex + 1}: ${this.currentStep?.name}`);
		}
	}

	/**
	 * Maximum number of log entries to retain (prevents memory leaks)
	 */
	private static readonly MAX_LOG_ENTRIES = 1000;

	/**
	 * Add log entry with automatic rotation
	 */
	addLog(type: LogEntry['type'], message: string, metadata?: Record<string, unknown>) {
		const entry: LogEntry = {
			id: `log-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`,
			timestamp: new Date(),
			type,
			message,
			metadata,
		};
		// Keep only the last MAX_LOG_ENTRIES to prevent memory issues
		const newLogs = [...this.logs, entry];
		this.logs = newLogs.length > ExecutionState.MAX_LOG_ENTRIES
			? newLogs.slice(-ExecutionState.MAX_LOG_ENTRIES)
			: newLogs;
	}

	/**
	 * Clear logs
	 */
	clearLogs() {
		this.logs = [];
	}

	/**
	 * Add command to history
	 */
	addToHistory(command: string) {
		if (command.trim() && command !== this.commandHistory[0]) {
			this.commandHistory = [command, ...this.commandHistory.slice(0, 99)];
		}
		this.historyIndex = -1;
	}

	/**
	 * Navigate history up
	 */
	historyUp(): string {
		if (this.commandHistory.length === 0) return '';
		if (this.historyIndex < this.commandHistory.length - 1) {
			this.historyIndex++;
		}
		return this.commandHistory[this.historyIndex] || '';
	}

	/**
	 * Navigate history down
	 */
	historyDown(): string {
		if (this.historyIndex > 0) {
			this.historyIndex--;
			return this.commandHistory[this.historyIndex] || '';
		}
		this.historyIndex = -1;
		return '';
	}

	/**
	 * Get highlights for common PA-OS patterns
	 */
	static getOutputHighlights(output: string): OutputHighlight[] {
		const highlights: OutputHighlight[] = [];

		// IP addresses
		const ipRegex = /\b(?:\d{1,3}\.){3}\d{1,3}(?:\/\d{1,2})?\b/g;
		let match;
		while ((match = ipRegex.exec(output)) !== null) {
			highlights.push({
				startIndex: match.index,
				endIndex: match.index + match[0].length,
				type: 'ip-address',
			});
		}

		// Numbers with units (bytes, packets, etc.)
		const counterRegex = /\b\d+(?:,\d{3})*(?:\.\d+)?(?:\s*(?:bytes?|packets?|sessions?|MB|GB|KB|ms|sec|min|%|bps|Mbps|Gbps))\b/gi;
		while ((match = counterRegex.exec(output)) !== null) {
			highlights.push({
				startIndex: match.index,
				endIndex: match.index + match[0].length,
				type: 'counter',
			});
		}

		// Timestamps
		const timestampRegex = /\b\d{4}[-/]\d{2}[-/]\d{2}[T\s]\d{2}:\d{2}(?::\d{2})?\b/g;
		while ((match = timestampRegex.exec(output)) !== null) {
			highlights.push({
				startIndex: match.index,
				endIndex: match.index + match[0].length,
				type: 'timestamp',
			});
		}

		// Error keywords
		const errorRegex = /\b(?:error|fail(?:ed|ure)?|critical|down|disconnected|timeout|denied|blocked)\b/gi;
		while ((match = errorRegex.exec(output)) !== null) {
			highlights.push({
				startIndex: match.index,
				endIndex: match.index + match[0].length,
				type: 'error',
			});
		}

		// Warning keywords
		const warningRegex = /\b(?:warn(?:ing)?|caution|degraded|high|exceeded|threshold)\b/gi;
		while ((match = warningRegex.exec(output)) !== null) {
			highlights.push({
				startIndex: match.index,
				endIndex: match.index + match[0].length,
				type: 'warning',
			});
		}

		// Success keywords
		const successRegex = /\b(?:success(?:ful)?|complete(?:d)?|active|up|connected|established|allowed)\b/gi;
		while ((match = successRegex.exec(output)) !== null) {
			highlights.push({
				startIndex: match.index,
				endIndex: match.index + match[0].length,
				type: 'success',
			});
		}

		return highlights;
	}
}

export const executionState = new ExecutionState();

// Export the static helper for direct access
export const getOutputHighlights = ExecutionState.getOutputHighlights;
