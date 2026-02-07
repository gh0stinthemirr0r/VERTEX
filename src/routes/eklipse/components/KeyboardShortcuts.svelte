<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { fade } from 'svelte/transition';
	import { Keyboard, X } from 'lucide-svelte';

	// Types
	interface Shortcut {
		keys: string[];
		description: string;
		category: string;
		action: () => void;
	}

	// Props
	interface Props {
		onCommand?: (command: string) => void;
		onScenarioChange?: (scenarioId: string) => void;
		onTogglePause?: () => void;
		onToggleConsole?: () => void;
		onTogglePredictions?: () => void;
		onRefresh?: () => void;
		onExport?: () => void;
		onClearAlerts?: () => void;
		disabled?: boolean;
	}

	let {
		onCommand,
		onScenarioChange,
		onTogglePause,
		onToggleConsole,
		onTogglePredictions,
		onRefresh,
		onExport,
		onClearAlerts,
		disabled = false
	}: Props = $props();

	// State
	let showHelp = $state(false);
	let lastKeys = $state<string[]>([]);
	let keyTimeout: number;

	// Define shortcuts
	const shortcuts: Shortcut[] = [
		// General
		{
			keys: ['?'],
			description: 'Show keyboard shortcuts',
			category: 'General',
			action: () => showHelp = !showHelp
		},
		{
			keys: ['Escape'],
			description: 'Close dialogs / Clear selection',
			category: 'General',
			action: () => showHelp = false
		},
		{
			keys: ['r'],
			description: 'Refresh data',
			category: 'General',
			action: () => onRefresh?.()
		},
		{
			keys: ['p'],
			description: 'Pause/Resume monitoring',
			category: 'General',
			action: () => onTogglePause?.()
		},
		{
			keys: ['e'],
			description: 'Export current data',
			category: 'General',
			action: () => onExport?.()
		},

		// Navigation
		{
			keys: ['c'],
			description: 'Toggle console panel',
			category: 'Navigation',
			action: () => onToggleConsole?.()
		},
		{
			keys: ['a'],
			description: 'Toggle predictions panel',
			category: 'Navigation',
			action: () => onTogglePredictions?.()
		},
		{
			keys: ['Ctrl', 'k'],
			description: 'Clear all acknowledged alerts',
			category: 'Navigation',
			action: () => onClearAlerts?.()
		},

		// Scenarios (number keys)
		{
			keys: ['1'],
			description: 'Overview scenario',
			category: 'Scenarios',
			action: () => onScenarioChange?.('overview')
		},
		{
			keys: ['2'],
			description: 'Packet Buffer Crisis',
			category: 'Scenarios',
			action: () => onScenarioChange?.('packet_buffer_crisis')
		},
		{
			keys: ['3'],
			description: 'Session Capacity',
			category: 'Scenarios',
			action: () => onScenarioChange?.('session_capacity')
		},
		{
			keys: ['4'],
			description: 'HA Health',
			category: 'Scenarios',
			action: () => onScenarioChange?.('ha_health')
		},
		{
			keys: ['5'],
			description: 'Threat Investigation',
			category: 'Scenarios',
			action: () => onScenarioChange?.('threat_investigation')
		},
		{
			keys: ['6'],
			description: 'Interface Diagnostics',
			category: 'Scenarios',
			action: () => onScenarioChange?.('interface_diagnostics')
		},
		{
			keys: ['7'],
			description: 'GlobalProtect',
			category: 'Scenarios',
			action: () => onScenarioChange?.('global_protect')
		},

		// Quick Commands
		{
			keys: ['s', 'i'],
			description: 'Show system info',
			category: 'Commands',
			action: () => onCommand?.('show system info')
		},
		{
			keys: ['s', 'r'],
			description: 'Show system resources',
			category: 'Commands',
			action: () => onCommand?.('show system resources')
		},
		{
			keys: ['s', 's'],
			description: 'Show session info',
			category: 'Commands',
			action: () => onCommand?.('show session info')
		},
		{
			keys: ['h', 'a'],
			description: 'Show HA state',
			category: 'Commands',
			action: () => onCommand?.('show high-availability state')
		},
		{
			keys: ['c', 'g'],
			description: 'Show counter global',
			category: 'Commands',
			action: () => onCommand?.('show counter global')
		},
	];

	// Group shortcuts by category
	let groupedShortcuts = $derived(() => {
		const groups: Record<string, Shortcut[]> = {};
		for (const shortcut of shortcuts) {
			if (!groups[shortcut.category]) {
				groups[shortcut.category] = [];
			}
			groups[shortcut.category].push(shortcut);
		}
		return groups;
	});

	// Handle keydown
	function handleKeyDown(e: KeyboardEvent) {
		if (disabled) return;

		// Don't capture when typing in inputs
		if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
			return;
		}

		// Build current key string
		const key = e.key;
		const modifiers: string[] = [];
		if (e.ctrlKey) modifiers.push('Ctrl');
		if (e.altKey) modifiers.push('Alt');
		if (e.shiftKey) modifiers.push('Shift');
		if (e.metaKey) modifiers.push('Meta');

		// Clear key timeout
		clearTimeout(keyTimeout);

		// Add to lastKeys for chord detection
		const currentKey = [...modifiers, key].join('+');
		const newLastKeys = [...lastKeys, key].slice(-2); // Keep last 2 keys
		lastKeys = newLastKeys;

		// Set timeout to reset key sequence
		keyTimeout = window.setTimeout(() => {
			lastKeys = [];
		}, 500);

		// Check for matching shortcuts
		for (const shortcut of shortcuts) {
			const shortcutKey = shortcut.keys.join('+');

			// Single key match
			if (shortcut.keys.length === 1 && shortcut.keys[0] === key) {
				e.preventDefault();
				shortcut.action();
				lastKeys = [];
				return;
			}

			// Modifier + key match
			if (shortcut.keys.length === 2 && modifiers.includes(shortcut.keys[0]) && shortcut.keys[1] === key) {
				e.preventDefault();
				shortcut.action();
				lastKeys = [];
				return;
			}

			// Two-key chord match
			if (shortcut.keys.length === 2 && newLastKeys.join('') === shortcut.keys.join('')) {
				e.preventDefault();
				shortcut.action();
				lastKeys = [];
				return;
			}
		}
	}

	// Format keys for display
	function formatKeys(keys: string[]): string {
		return keys.map(k => {
			switch (k) {
				case 'Ctrl': return '';
				case 'Alt': return '';
				case 'Shift': return '';
				case 'Meta': return '';
				case 'Escape': return 'Esc';
				default: return k.toUpperCase();
			}
		}).join(' + ');
	}

	onMount(() => {
		window.addEventListener('keydown', handleKeyDown);
	});

	onDestroy(() => {
		window.removeEventListener('keydown', handleKeyDown);
		clearTimeout(keyTimeout);
	});
</script>

<!-- Help Modal -->
{#if showHelp}
	<div class="shortcuts-overlay" transition:fade={{ duration: 150 }}>
		<div class="shortcuts-modal">
			<div class="modal-header">
				<div class="header-title">
					<Keyboard size={20} />
					<span>Keyboard Shortcuts</span>
				</div>
				<button class="close-btn" onclick={() => showHelp = false}>
					<X size={18} />
				</button>
			</div>

			<div class="modal-content">
				{#each Object.entries(groupedShortcuts()) as [category, categoryShortcuts]}
					<div class="shortcut-group">
						<h3 class="group-title">{category}</h3>
						<div class="shortcuts-list">
							{#each categoryShortcuts as shortcut}
								<div class="shortcut-row">
									<div class="shortcut-keys">
										{#each shortcut.keys as key, i}
											<kbd class="key">{formatKeys([key])}</kbd>
											{#if i < shortcut.keys.length - 1}
												<span class="key-sep">+</span>
											{/if}
										{/each}
									</div>
									<span class="shortcut-desc">{shortcut.description}</span>
								</div>
							{/each}
						</div>
					</div>
				{/each}
			</div>

			<div class="modal-footer">
				<span class="hint">Press <kbd>?</kbd> to toggle this dialog</span>
			</div>
		</div>
	</div>
{/if}

<!-- Key indicator (shows recently pressed keys) -->
{#if lastKeys.length > 0}
	<div class="key-indicator" transition:fade={{ duration: 100 }}>
		{#each lastKeys as key}
			<kbd>{key.toUpperCase()}</kbd>
		{/each}
	</div>
{/if}

<style>
	/* Overlay */
	.shortcuts-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.7);
		backdrop-filter: blur(8px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	/* Modal */
	.shortcuts-modal {
		background: rgba(10, 15, 30, 0.98);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 16px;
		box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
		max-width: 600px;
		max-height: 80vh;
		width: 90%;
		overflow: hidden;
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.25rem;
		background: rgba(0, 255, 136, 0.1);
		border-bottom: 1px solid rgba(0, 255, 136, 0.2);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 1rem;
		font-weight: 600;
		color: #00ff88;
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: white;
	}

	.modal-content {
		padding: 1.25rem;
		max-height: 60vh;
		overflow-y: auto;
	}

	.modal-content::-webkit-scrollbar {
		width: 6px;
	}

	.modal-content::-webkit-scrollbar-track {
		background: rgba(255, 255, 255, 0.05);
	}

	.modal-content::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 3px;
	}

	/* Shortcut Groups */
	.shortcut-group {
		margin-bottom: 1.5rem;
	}

	.shortcut-group:last-child {
		margin-bottom: 0;
	}

	.group-title {
		margin: 0 0 0.75rem;
		padding-bottom: 0.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.shortcuts-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.shortcut-row {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.375rem 0;
	}

	.shortcut-keys {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		min-width: 100px;
	}

	.key {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 24px;
		height: 24px;
		padding: 0 0.5rem;
		background: rgba(255, 255, 255, 0.1);
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
		font-weight: 600;
		color: white;
	}

	.key-sep {
		color: rgba(255, 255, 255, 0.3);
		font-size: 0.75rem;
	}

	.shortcut-desc {
		flex: 1;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
	}

	/* Footer */
	.modal-footer {
		padding: 0.75rem 1.25rem;
		background: rgba(0, 0, 0, 0.2);
		border-top: 1px solid rgba(255, 255, 255, 0.1);
	}

	.hint {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
	}

	.hint kbd {
		padding: 0.125rem 0.375rem;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 3px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.6875rem;
	}

	/* Key indicator */
	.key-indicator {
		position: fixed;
		bottom: 1rem;
		left: 50%;
		transform: translateX(-50%);
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.5rem 0.75rem;
		background: rgba(10, 15, 30, 0.95);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		z-index: 999;
	}

	.key-indicator kbd {
		padding: 0.25rem 0.5rem;
		background: rgba(0, 255, 136, 0.2);
		border-radius: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 0.875rem;
		font-weight: 600;
		color: #00ff88;
	}
</style>
