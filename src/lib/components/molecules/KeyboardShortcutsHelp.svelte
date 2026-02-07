<script lang="ts">
	/**
	 * VERTEX Keyboard Shortcuts Help Modal
	 *
	 * Displays all available keyboard shortcuts grouped by category.
	 */

	import { fade, scale } from 'svelte/transition';
	import { Keyboard, X } from 'lucide-svelte';
	import { showShortcutHelp, getShortcutGroups, formatShortcut } from '$lib/services/keyboard';

	function close() {
		showShortcutHelp.set(false);
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			close();
		}
	}

	$effect(() => {
		if ($showShortcutHelp) {
			window.addEventListener('keydown', handleKeydown);
			return () => window.removeEventListener('keydown', handleKeydown);
		}
	});

	const groups = $derived(getShortcutGroups());
</script>

{#if $showShortcutHelp}
	<div
		class="modal-backdrop"
		onclick={close}
		onkeydown={handleKeydown}
		role="button"
		tabindex="-1"
		transition:fade={{ duration: 200 }}
	>
		<div
			class="modal"
			onclick={(e) => e.stopPropagation()}
			onkeydown={() => {}}
			role="dialog"
			aria-modal="true"
			aria-labelledby="shortcuts-title"
			transition:scale={{ duration: 200, start: 0.95 }}
		>
			<div class="modal-header">
				<div class="header-title">
					<Keyboard size={24} />
					<h2 id="shortcuts-title">Keyboard Shortcuts</h2>
				</div>
				<button class="close-btn" onclick={close} aria-label="Close">
					<X size={20} />
				</button>
			</div>

			<div class="modal-content">
				{#each groups as group}
					<div class="shortcut-group">
						<h3 class="group-title">{group.category}</h3>
						<div class="shortcuts-list">
							{#each group.shortcuts as shortcut}
								<div class="shortcut-item">
									<span class="shortcut-description">{shortcut.description}</span>
									<kbd class="shortcut-keys">{formatShortcut(shortcut)}</kbd>
								</div>
							{/each}
						</div>
					</div>
				{/each}

				{#if groups.length === 0}
					<div class="no-shortcuts">
						<p>No shortcuts registered</p>
					</div>
				{/if}
			</div>

			<div class="modal-footer">
				<span class="hint">Press <kbd>Ctrl</kbd> + <kbd>/</kbd> to toggle this help</span>
			</div>
		</div>
	</div>
{/if}

<style>
	.modal-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.7);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 10001;
	}

	.modal {
		width: 100%;
		max-width: 600px;
		max-height: 80vh;
		background: rgba(15, 20, 35, 0.95);
		border: 1px solid rgba(0, 245, 255, 0.2);
		border-radius: 16px;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		box-shadow:
			0 20px 60px rgba(0, 0, 0, 0.5),
			0 0 60px rgba(0, 245, 255, 0.1);
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 20px 24px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 12px;
		color: var(--neon-cyan, #00f5ff);
	}

	.header-title h2 {
		font-size: 18px;
		font-weight: 600;
		margin: 0;
		color: var(--text-primary, #fff);
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: rgba(255, 51, 102, 0.2);
		border-color: rgba(255, 51, 102, 0.4);
		color: #ff3366;
	}

	.modal-content {
		flex: 1;
		overflow-y: auto;
		padding: 20px 24px;
		display: flex;
		flex-direction: column;
		gap: 24px;
	}

	.shortcut-group {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.group-title {
		font-size: 12px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.1em;
		color: var(--neon-violet, #bf00ff);
		margin: 0;
	}

	.shortcuts-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.shortcut-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 14px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		transition: all 0.2s ease;
	}

	.shortcut-item:hover {
		background: rgba(0, 245, 255, 0.05);
		border-color: rgba(0, 245, 255, 0.15);
	}

	.shortcut-description {
		font-size: 14px;
		color: var(--text-primary, #fff);
	}

	.shortcut-keys {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 4px 10px;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.15);
		border-radius: 6px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 12px;
		font-weight: 500;
		color: var(--neon-cyan, #00f5ff);
	}

	.no-shortcuts {
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 40px;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
	}

	.modal-footer {
		padding: 16px 24px;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
		display: flex;
		justify-content: center;
	}

	.hint {
		font-size: 12px;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.hint kbd {
		padding: 2px 6px;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.15);
		border-radius: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 11px;
	}
</style>
