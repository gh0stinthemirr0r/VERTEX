<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { X, Keyboard } from 'lucide-svelte';

	const dispatch = createEventDispatcher();

	function close() {
		dispatch('close');
	}

	// Define shortcut groups
	const shortcutGroups = [
		{
			name: 'Navigation',
			shortcuts: [
				{ keys: 'Alt+1', description: 'Go to Home' },
				{ keys: 'Alt+2', description: 'Go to Browser' },
				{ keys: 'Alt+3', description: 'Go to Compare' },
				{ keys: 'Alt+4', description: 'Go to Sync' },
				{ keys: 'Alt+5', description: 'Go to Mirror' },
				{ keys: 'Alt+6', description: 'Go to P2P' },
				{ keys: 'Alt+7', description: 'Go to History' },
			]
		},
		{
			name: 'Browser View',
			shortcuts: [
				{ keys: 'F7', description: 'Create new folder' },
				{ keys: 'Ctrl+N', description: 'New connection' },
				{ keys: 'Ctrl+K', description: 'Toggle compare panel' },
				{ keys: 'Ctrl+Q', description: 'Toggle sessions panel' },
			]
		},
		{
			name: 'General',
			shortcuts: [
				{ keys: 'Ctrl+,', description: 'Open settings' },
				{ keys: 'Escape', description: 'Close modal / Cancel' },
				{ keys: 'F5', description: 'Refresh' },
			]
		}
	];
</script>

<div class="modal-overlay" on:click|self={close}>
	<div class="modal-content glass-panel">
		<div class="modal-header">
			<div class="header-title">
				<Keyboard size={20} class="neon-text-cyan" />
				<span>Keyboard Shortcuts</span>
			</div>
			<button class="close-btn" on:click={close}>
				<X size={20} />
			</button>
		</div>

		<div class="modal-body">
			{#each shortcutGroups as group}
				<div class="shortcut-group">
					<h3 class="group-title">{group.name}</h3>
					<div class="shortcuts-list">
						{#each group.shortcuts as shortcut}
							<div class="shortcut-item">
								<span class="shortcut-keys">
									{#each shortcut.keys.split('+') as key, i}
										{#if i > 0}<span class="key-separator">+</span>{/if}
										<kbd>{key}</kbd>
									{/each}
								</span>
								<span class="shortcut-description">{shortcut.description}</span>
							</div>
						{/each}
					</div>
				</div>
			{/each}
		</div>

		<div class="modal-footer">
			<button class="btn btn-primary" on:click={close}>Close</button>
		</div>
	</div>
</div>

<style>
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 100;
		animation: fadeIn 0.2s ease;
	}

	@keyframes fadeIn {
		from { opacity: 0; }
		to { opacity: 1; }
	}

	.modal-content {
		width: 100%;
		max-width: 500px;
		max-height: 80vh;
		display: flex;
		flex-direction: column;
		animation: slideUp 0.3s ease;
	}

	@keyframes slideUp {
		from {
			opacity: 0;
			transform: translateY(20px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.25rem;
		border-bottom: 1px solid var(--dark-600);
		flex-shrink: 0;
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 1.125rem;
		font-weight: 600;
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.close-btn:hover {
		background: var(--dark-600);
		color: #fff;
	}

	.modal-body {
		padding: 1rem 1.25rem;
		overflow-y: auto;
		flex: 1;
	}

	.shortcut-group {
		margin-bottom: 1.5rem;
	}

	.shortcut-group:last-child {
		margin-bottom: 0;
	}

	.group-title {
		font-size: 0.8125rem;
		font-weight: 600;
		color: var(--neon-cyan);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.75rem;
		padding-bottom: 0.5rem;
		border-bottom: 1px solid var(--dark-600);
	}

	.shortcuts-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.shortcut-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0;
	}

	.shortcut-keys {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}

	.key-separator {
		color: #666;
		font-size: 0.75rem;
	}

	kbd {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 24px;
		padding: 0.25rem 0.5rem;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 500;
		color: #e0e0e0;
	}

	.shortcut-description {
		color: #888;
		font-size: 0.875rem;
	}

	.modal-footer {
		padding: 1rem 1.25rem;
		border-top: 1px solid var(--dark-600);
		display: flex;
		justify-content: flex-end;
		flex-shrink: 0;
	}

	.btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		border-radius: 6px;
		font-family: inherit;
		font-size: 0.875rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.btn-primary {
		background: var(--neon-cyan);
		border: 1px solid var(--neon-cyan);
		color: #000;
	}

	.btn-primary:hover {
		background: transparent;
		color: var(--neon-cyan);
	}
</style>
