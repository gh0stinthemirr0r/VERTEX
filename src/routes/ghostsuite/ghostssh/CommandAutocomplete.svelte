<!--
  CommandAutocomplete - Predictive text for PAN-OS commands
  Shows suggestions as user types, with keyboard/mouse selection
-->
<script lang="ts">
	import { PANOS_COMMANDS, type PanosCommand } from '$lib/data/panos-commands';
	import { fade, slide } from 'svelte/transition';

	interface Props {
		inputBuffer: string;
		onSelect: (command: string) => void;
		onClose: () => void;
		visible: boolean;
	}

	let { inputBuffer, onSelect, onClose, visible }: Props = $props();

	let selectedIndex = $state(0);
	let listContainer: HTMLDivElement;

	// Filter commands based on input
	let suggestions = $derived.by(() => {
		const query = inputBuffer.trim().toLowerCase();
		if (!query || query.length < 2) return [];

		// Search through commands
		const matches = PANOS_COMMANDS.filter(cmd => {
			const cmdLower = cmd.command.toLowerCase();
			const descLower = cmd.description.toLowerCase();

			// Check if command starts with the query (highest priority)
			if (cmdLower.startsWith(query)) return true;

			// Check if any word in the command starts with query
			const words = cmdLower.split(/\s+/);
			if (words.some(word => word.startsWith(query))) return true;

			// Check if query words match command words in order
			const queryWords = query.split(/\s+/);
			let cmdIndex = 0;
			for (const qWord of queryWords) {
				let found = false;
				while (cmdIndex < words.length) {
					if (words[cmdIndex].startsWith(qWord)) {
						found = true;
						cmdIndex++;
						break;
					}
					cmdIndex++;
				}
				if (!found) return false;
			}
			return true;
		});

		// Sort by relevance
		return matches
			.sort((a, b) => {
				const aCmd = a.command.toLowerCase();
				const bCmd = b.command.toLowerCase();

				// Exact start match gets highest priority
				const aStarts = aCmd.startsWith(query) ? 0 : 1;
				const bStarts = bCmd.startsWith(query) ? 0 : 1;
				if (aStarts !== bStarts) return aStarts - bStarts;

				// Shorter commands rank higher
				return aCmd.length - bCmd.length;
			})
			.slice(0, 10); // Limit to 10 suggestions
	});

	// Reset selection when suggestions change
	$effect(() => {
		if (suggestions.length > 0) {
			selectedIndex = 0;
		}
	});

	// Scroll selected item into view
	$effect(() => {
		if (listContainer && suggestions.length > 0) {
			const selectedEl = listContainer.querySelector('.suggestion-item.selected');
			if (selectedEl) {
				selectedEl.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
			}
		}
	});

	export function handleKeyDown(e: KeyboardEvent): boolean {
		if (!visible || suggestions.length === 0) return false;

		switch (e.key) {
			case 'ArrowDown':
				e.preventDefault();
				selectedIndex = (selectedIndex + 1) % suggestions.length;
				return true;
			case 'ArrowUp':
				e.preventDefault();
				selectedIndex = (selectedIndex - 1 + suggestions.length) % suggestions.length;
				return true;
			case 'Enter':
			case 'Tab':
				if (suggestions[selectedIndex]) {
					e.preventDefault();
					selectCommand(suggestions[selectedIndex]);
					return true;
				}
				break;
			case 'Escape':
				e.preventDefault();
				onClose();
				return true;
		}
		return false;
	}

	function selectCommand(cmd: PanosCommand) {
		onSelect(cmd.command);
		onClose();
	}

	function getModeIndicator(mode: string): string {
		switch (mode) {
			case 'operational': return '>';
			case 'configuration': return '#';
			default: return '⚡';
		}
	}

	function getModeClass(mode: string): string {
		switch (mode) {
			case 'operational': return 'mode-op';
			case 'configuration': return 'mode-config';
			default: return 'mode-both';
		}
	}

	function highlightMatch(text: string, query: string): string {
		if (!query) return text;
		const queryLower = query.toLowerCase();
		const textLower = text.toLowerCase();
		const index = textLower.indexOf(queryLower);
		if (index === -1) {
			// Try to highlight individual words
			const queryWords = queryLower.split(/\s+/);
			let result = text;
			for (const word of queryWords) {
				const regex = new RegExp(`(${word})`, 'gi');
				result = result.replace(regex, '<mark>$1</mark>');
			}
			return result;
		}
		return text.slice(0, index) + '<mark>' + text.slice(index, index + query.length) + '</mark>' + text.slice(index + query.length);
	}
</script>

{#if visible && suggestions.length > 0}
	<div class="autocomplete-container" transition:fade={{ duration: 100 }}>
		<div class="autocomplete-header">
			<span class="hint">↑↓ Navigate</span>
			<span class="hint">Tab/Enter Select</span>
			<span class="hint">Esc Close</span>
		</div>
		<div class="suggestions-list" bind:this={listContainer}>
			{#each suggestions as suggestion, i}
				<button
					class="suggestion-item"
					class:selected={i === selectedIndex}
					onclick={() => selectCommand(suggestion)}
					onmouseenter={() => selectedIndex = i}
				>
					<span class="mode-badge {getModeClass(suggestion.mode)}">
						{getModeIndicator(suggestion.mode)}
					</span>
					<div class="suggestion-content">
						<span class="command-text">
							{@html highlightMatch(suggestion.command, inputBuffer)}
						</span>
						<span class="command-desc">{suggestion.description}</span>
					</div>
					{#if suggestion.risk && suggestion.risk !== 'safe'}
						<span class="risk-badge risk-{suggestion.risk}">
							{suggestion.risk === 'high' ? '⚠️' : '⚡'}
						</span>
					{/if}
				</button>
			{/each}
		</div>
		<div class="autocomplete-footer">
			<span class="match-count">{suggestions.length} match{suggestions.length !== 1 ? 'es' : ''}</span>
		</div>
	</div>
{/if}

<style>
	.autocomplete-container {
		position: absolute;
		bottom: 100%;
		left: 0;
		right: 0;
		max-height: 320px;
		background: rgba(10, 10, 20, 0.98);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-bottom: none;
		border-radius: 8px 8px 0 0;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		backdrop-filter: blur(10px);
		box-shadow: 0 -4px 20px rgba(0, 0, 0, 0.5);
		z-index: 100;
	}

	.autocomplete-header {
		display: flex;
		gap: 1rem;
		padding: 0.4rem 0.75rem;
		background: rgba(0, 255, 136, 0.05);
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
	}

	.hint {
		font-size: 0.6rem;
		color: rgba(255, 255, 255, 0.4);
		font-family: 'Share Tech Mono', monospace;
	}

	.suggestions-list {
		flex: 1;
		overflow-y: auto;
		padding: 0.25rem;
	}

	.suggestion-item {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 6px;
		cursor: pointer;
		transition: all 0.15s ease;
		text-align: left;
	}

	.suggestion-item:hover {
		background: rgba(0, 255, 136, 0.05);
	}

	.suggestion-item.selected {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
	}

	.mode-badge {
		flex-shrink: 0;
		width: 20px;
		height: 20px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 4px;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.75rem;
		font-weight: bold;
	}

	.mode-badge.mode-op {
		background: rgba(0, 255, 136, 0.15);
		color: #00ff88;
	}

	.mode-badge.mode-config {
		background: rgba(255, 204, 0, 0.15);
		color: #ffcc00;
	}

	.mode-badge.mode-both {
		background: rgba(0, 212, 255, 0.15);
		color: #00d4ff;
	}

	.suggestion-content {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
	}

	.command-text {
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		color: #00ff88;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.command-text :global(mark) {
		background: rgba(0, 212, 255, 0.3);
		color: #00d4ff;
		border-radius: 2px;
		padding: 0 2px;
	}

	.command-desc {
		font-size: 0.65rem;
		color: rgba(255, 255, 255, 0.5);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.risk-badge {
		flex-shrink: 0;
		font-size: 0.7rem;
	}

	.risk-badge.risk-moderate {
		color: #ffcc00;
	}

	.risk-badge.risk-high {
		color: #ff6b6b;
	}

	.autocomplete-footer {
		padding: 0.3rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border-top: 1px solid rgba(0, 255, 136, 0.1);
	}

	.match-count {
		font-size: 0.55rem;
		color: rgba(255, 255, 255, 0.3);
		font-family: 'Share Tech Mono', monospace;
	}

	/* Scrollbar */
	.suggestions-list::-webkit-scrollbar {
		width: 6px;
	}

	.suggestions-list::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
	}

	.suggestions-list::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 3px;
	}

	.suggestions-list::-webkit-scrollbar-thumb:hover {
		background: rgba(0, 255, 136, 0.5);
	}
</style>
