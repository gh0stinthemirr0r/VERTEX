<script lang="ts">
	import { createEventDispatcher, onMount, onDestroy } from 'svelte';
	import {
		Download, Upload, Trash2, Edit3, Copy, Clipboard,
		FolderPlus, RefreshCw, FileText, ExternalLink, Info
	} from 'lucide-svelte';

	export let x = 0;
	export let y = 0;
	export let visible = false;
	export let target: 'local' | 'remote' = 'local';
	export let selectedPath = '';
	export let isDirectory = false;
	export let remoteConnected = false;

	const dispatch = createEventDispatcher();

	let menuElement: HTMLElement;

	$: if (visible && menuElement) {
		// Adjust position if menu would go off screen
		const rect = menuElement.getBoundingClientRect();
		const viewportWidth = window.innerWidth;
		const viewportHeight = window.innerHeight;

		if (x + rect.width > viewportWidth) {
			x = viewportWidth - rect.width - 10;
		}
		if (y + rect.height > viewportHeight) {
			y = viewportHeight - rect.height - 10;
		}
	}

	function handleClickOutside(e: MouseEvent) {
		if (menuElement && !menuElement.contains(e.target as Node)) {
			close();
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			close();
		}
	}

	onMount(() => {
		document.addEventListener('click', handleClickOutside);
		document.addEventListener('keydown', handleKeydown);
	});

	onDestroy(() => {
		document.removeEventListener('click', handleClickOutside);
		document.removeEventListener('keydown', handleKeydown);
	});

	function close() {
		visible = false;
		dispatch('close');
	}

	function action(name: string) {
		dispatch('action', { name, target, path: selectedPath, isDirectory });
		close();
	}

	interface MenuItem {
		name: string;
		label: string;
		icon: any;
		shortcut?: string;
		disabled?: boolean;
		divider?: boolean;
		danger?: boolean;
	}

	$: menuItems = getMenuItems();

	function getMenuItems(): MenuItem[] {
		const items: MenuItem[] = [];

		if (target === 'local') {
			// Local file context menu
			if (!isDirectory && remoteConnected) {
				items.push({
					name: 'upload',
					label: 'Upload to Remote',
					icon: Upload,
					shortcut: 'F5'
				});
			}
			items.push({
				name: 'open',
				label: isDirectory ? 'Open Folder' : 'Open File',
				icon: ExternalLink
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'copy',
				label: 'Copy',
				icon: Copy,
				shortcut: 'Ctrl+C'
			});
			items.push({
				name: 'paste',
				label: 'Paste',
				icon: Clipboard,
				shortcut: 'Ctrl+V'
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'rename',
				label: 'Rename',
				icon: Edit3,
				shortcut: 'F2'
			});
			items.push({
				name: 'delete',
				label: 'Delete',
				icon: Trash2,
				shortcut: 'Del',
				danger: true
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'newFolder',
				label: 'New Folder',
				icon: FolderPlus,
				shortcut: 'F7'
			});
			items.push({
				name: 'refresh',
				label: 'Refresh',
				icon: RefreshCw,
				shortcut: 'F5'
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'properties',
				label: 'Properties',
				icon: Info
			});
		} else {
			// Remote file context menu
			if (!isDirectory) {
				items.push({
					name: 'download',
					label: 'Download to Local',
					icon: Download,
					shortcut: 'F5'
				});
			}
			items.push({
				name: 'open',
				label: isDirectory ? 'Open Folder' : 'View File',
				icon: isDirectory ? ExternalLink : FileText
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'rename',
				label: 'Rename',
				icon: Edit3,
				shortcut: 'F2'
			});
			items.push({
				name: 'delete',
				label: 'Delete',
				icon: Trash2,
				shortcut: 'Del',
				danger: true
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'newFolder',
				label: 'New Folder',
				icon: FolderPlus,
				shortcut: 'F7'
			});
			items.push({
				name: 'refresh',
				label: 'Refresh',
				icon: RefreshCw,
				shortcut: 'Ctrl+R'
			});
			items.push({ name: '', label: '', icon: null, divider: true });
			items.push({
				name: 'properties',
				label: 'Properties',
				icon: Info
			});
		}

		return items;
	}
</script>

{#if visible}
	<div
		class="context-menu"
		bind:this={menuElement}
		style="left: {x}px; top: {y}px;"
	>
		{#each menuItems as item}
			{#if item.divider}
				<div class="menu-divider"></div>
			{:else}
				<button
					class="menu-item"
					class:danger={item.danger}
					class:disabled={item.disabled}
					disabled={item.disabled}
					on:click={() => action(item.name)}
				>
					<span class="menu-icon">
						<svelte:component this={item.icon} size={14} />
					</span>
					<span class="menu-label">{item.label}</span>
					{#if item.shortcut}
						<span class="menu-shortcut">{item.shortcut}</span>
					{/if}
				</button>
			{/if}
		{/each}
	</div>
{/if}

<style>
	.context-menu {
		position: fixed;
		z-index: 9999;
		min-width: 180px;
		background: rgba(26, 26, 37, 0.98);
		border: 1px solid var(--dark-500);
		border-radius: 6px;
		box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
		padding: 0.375rem 0;
		backdrop-filter: blur(10px);
	}

	.menu-item {
		display: flex;
		align-items: center;
		gap: 0.625rem;
		width: 100%;
		padding: 0.5rem 0.875rem;
		background: transparent;
		border: none;
		color: #b8b8b8;
		font-family: inherit;
		font-size: 0.8125rem;
		text-align: left;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.menu-item:hover:not(:disabled) {
		background: rgba(0, 255, 255, 0.1);
		color: var(--neon-cyan);
	}

	.menu-item.danger:hover:not(:disabled) {
		background: rgba(255, 0, 0, 0.15);
		color: #ff6666;
	}

	.menu-item:disabled,
	.menu-item.disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.menu-icon {
		display: flex;
		align-items: center;
		color: #666;
		width: 16px;
	}

	.menu-item:hover:not(:disabled) .menu-icon {
		color: inherit;
	}

	.menu-label {
		flex: 1;
	}

	.menu-shortcut {
		font-size: 0.6875rem;
		color: #555;
		font-family: monospace;
	}

	.menu-divider {
		height: 1px;
		background: var(--dark-600);
		margin: 0.375rem 0.5rem;
	}
</style>
