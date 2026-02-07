<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';

	// Types
	interface FileEntry {
		name: string;
		path: string;
		entry_type: 'file' | 'directory' | 'symlink' | 'unknown';
		size: number;
		modified: string | null;
		created: string | null;
		is_hidden: boolean;
		is_symlink: boolean;
		symlink_target: string | null;
		permissions: string | null;
	}

	interface DirectoryListing {
		path: string;
		parent: string | null;
		entries: FileEntry[];
	}

	interface SpaceInfo {
		total: number;
		free: number;
		used: number;
		path: string;
	}

	// State
	let currentPath = '';
	let entries: FileEntry[] = [];
	let parentPath: string | null = null;
	let selectedEntries: Set<string> = new Set();
	let loading = false;
	let error = '';
	let showHidden = false;
	let spaceInfo: SpaceInfo | null = null;

	// View/sort options
	let sortBy: 'name' | 'size' | 'modified' | 'type' = 'name';
	let sortDesc = false;

	// Modal states
	let showNewFolderModal = false;
	let showNewFileModal = false;
	let showRenameModal = false;
	let showDeleteModal = false;

	let newItemName = '';
	let renameFrom = '';
	let renameTo = '';

	onMount(async () => {
		await loadHome();
	});

	async function loadHome() {
		try {
			const homePath = await invoke<string>('explorer_get_home');
			await navigate(homePath);
		} catch (e: any) {
			// Fallback to common paths if the backend command isn't implemented
			const isWindows = navigator.userAgent.includes('Windows');
			const fallbackPath = isWindows ? 'C:\\' : '/';
			error = 'File explorer backend not implemented. Showing root directory.';
			currentPath = fallbackPath;
		}
	}

	async function navigate(path: string) {
		loading = true;
		error = '';
		selectedEntries.clear();
		selectedEntries = selectedEntries;

		try {
			const listing = await invoke<DirectoryListing>('explorer_list_directory', {
				path,
				showHidden: showHidden
			});
			currentPath = listing.path;
			parentPath = listing.parent;
			entries = sortEntries(listing.entries);

			// Load space info
			loadSpaceInfo(path);
		} catch (e: any) {
			error = e.message || 'File explorer backend not implemented';
			// Set current path anyway so user sees something
			currentPath = path;
			entries = [];
		} finally {
			loading = false;
		}
	}

	async function loadSpaceInfo(path: string) {
		try {
			spaceInfo = await invoke<SpaceInfo>('explorer_get_space_info', { path });
		} catch (e) {
			console.error('Failed to load space info:', e);
			spaceInfo = null;
		}
	}

	function sortEntries(items: FileEntry[]): FileEntry[] {
		return [...items].sort((a, b) => {
			// Always sort directories first
			if (a.entry_type === 'directory' && b.entry_type !== 'directory') return -1;
			if (a.entry_type !== 'directory' && b.entry_type === 'directory') return 1;

			let result = 0;
			switch (sortBy) {
				case 'name':
					result = a.name.toLowerCase().localeCompare(b.name.toLowerCase());
					break;
				case 'size':
					result = a.size - b.size;
					break;
				case 'modified':
					const aTime = a.modified ? new Date(a.modified).getTime() : 0;
					const bTime = b.modified ? new Date(b.modified).getTime() : 0;
					result = aTime - bTime;
					break;
				case 'type':
					const aExt = a.name.split('.').pop() || '';
					const bExt = b.name.split('.').pop() || '';
					result = aExt.localeCompare(bExt);
					break;
			}
			return sortDesc ? -result : result;
		});
	}

	function handleSort(field: typeof sortBy) {
		if (sortBy === field) {
			sortDesc = !sortDesc;
		} else {
			sortBy = field;
			sortDesc = false;
		}
		entries = sortEntries(entries);
	}

	function handleEntryClick(entry: FileEntry, event: MouseEvent) {
		if (event.ctrlKey || event.metaKey) {
			if (selectedEntries.has(entry.path)) {
				selectedEntries.delete(entry.path);
			} else {
				selectedEntries.add(entry.path);
			}
			selectedEntries = selectedEntries;
		} else if (event.shiftKey && selectedEntries.size > 0) {
			// Range selection
			const lastSelected = Array.from(selectedEntries).pop()!;
			const lastIndex = entries.findIndex(e => e.path === lastSelected);
			const currentIndex = entries.findIndex(e => e.path === entry.path);
			const [start, end] = lastIndex < currentIndex ? [lastIndex, currentIndex] : [currentIndex, lastIndex];
			for (let i = start; i <= end; i++) {
				selectedEntries.add(entries[i].path);
			}
			selectedEntries = selectedEntries;
		} else {
			selectedEntries.clear();
			selectedEntries.add(entry.path);
			selectedEntries = selectedEntries;
		}
	}

	function handleEntryDoubleClick(entry: FileEntry) {
		if (entry.entry_type === 'directory') {
			navigate(entry.path);
		} else {
			// TODO: Open file preview or download
		}
	}

	function goUp() {
		if (parentPath) {
			navigate(parentPath);
		}
	}

	function refresh() {
		navigate(currentPath);
	}

	function toggleHidden() {
		showHidden = !showHidden;
		navigate(currentPath);
	}

	// Modals
	function openNewFolder() {
		newItemName = '';
		showNewFolderModal = true;
	}

	function openNewFile() {
		newItemName = '';
		showNewFileModal = true;
	}

	function openRename() {
		if (selectedEntries.size !== 1) return;
		const entry = entries.find(e => selectedEntries.has(e.path));
		if (entry) {
			renameFrom = entry.path;
			renameTo = entry.name;
			showRenameModal = true;
		}
	}

	function openDelete() {
		if (selectedEntries.size === 0) return;
		showDeleteModal = true;
	}

	async function createFolder() {
		if (!newItemName) return;

		try {
			const sep = currentPath.includes('\\') ? '\\' : '/';
			const path = `${currentPath}${currentPath.endsWith('/') || currentPath.endsWith('\\') ? '' : sep}${newItemName}`;
			await invoke('explorer_create_directory', { path });
			showNewFolderModal = false;
			refresh();
		} catch (e: any) {
			error = e.message || 'Failed to create folder';
		}
	}

	async function createFile() {
		if (!newItemName) return;

		try {
			const sep = currentPath.includes('\\') ? '\\' : '/';
			const path = `${currentPath}${currentPath.endsWith('/') || currentPath.endsWith('\\') ? '' : sep}${newItemName}`;
			await invoke('explorer_create_file', { path });
			showNewFileModal = false;
			refresh();
		} catch (e: any) {
			error = e.message || 'Failed to create file';
		}
	}

	async function rename() {
		if (!renameTo || renameFrom === renameTo) return;

		try {
			const sep = renameFrom.includes('\\') ? '\\' : '/';
			const newPath = renameFrom.substring(0, renameFrom.lastIndexOf(sep) + 1) + renameTo;
			await invoke('explorer_rename', { oldPath: renameFrom, newPath });
			showRenameModal = false;
			refresh();
		} catch (e: any) {
			error = e.message || 'Failed to rename';
		}
	}

	async function deleteSelected() {
		try {
			const paths = Array.from(selectedEntries);
			await invoke('explorer_delete', { paths, toTrash: false });
			showDeleteModal = false;
			selectedEntries.clear();
			selectedEntries = selectedEntries;
			refresh();
		} catch (e: any) {
			error = e.message || 'Failed to delete';
		}
	}

	// Helpers
	function formatSize(bytes: number): string {
		if (bytes === 0) return '-';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(i > 0 ? 1 : 0)} ${units[i]}`;
	}

	function formatDate(dateStr: string | null): string {
		if (!dateStr) return '-';
		const date = new Date(dateStr);
		return date.toLocaleDateString() + ' ' + date.toLocaleTimeString();
	}

	function getIcon(entry: FileEntry): string {
		if (entry.entry_type === 'directory') return '📁';
		if (entry.is_symlink) return '🔗';

		const ext = entry.name.split('.').pop()?.toLowerCase() || '';
		const iconMap: Record<string, string> = {
			txt: '📄', md: '📄', log: '📄',
			js: '📜', ts: '📜', py: '📜', rs: '📜', go: '📜', java: '📜', cpp: '📜', c: '📜', h: '📜',
			json: '📋', xml: '📋', yaml: '📋', yml: '📋', toml: '📋',
			html: '🌐', css: '🎨', scss: '🎨',
			jpg: '🖼️', jpeg: '🖼️', png: '🖼️', gif: '🖼️', svg: '🖼️', ico: '🖼️',
			mp3: '🎵', wav: '🎵', flac: '🎵',
			mp4: '🎬', avi: '🎬', mkv: '🎬',
			zip: '📦', tar: '📦', gz: '📦', rar: '📦', '7z': '📦',
			pdf: '📕', doc: '📘', docx: '📘', xls: '📗', xlsx: '📗',
			exe: '⚙️', dll: '⚙️', so: '⚙️',
			sh: '🔧', bat: '🔧', ps1: '🔧',
		};

		return iconMap[ext] || '📄';
	}

	function getUsedPercent(): number {
		if (!spaceInfo) return 0;
		return (spaceInfo.used / spaceInfo.total) * 100;
	}
</script>

<div class="explorer">
	<!-- Animated Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="scan-line"></div>
	</div>

	<!-- Header with Ghost Branding -->
	<div class="explorer-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<div class="title-section">
				<div class="ghost-icon">
					<svg viewBox="0 0 200 240" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="explorerGhost" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff">
									<animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="3s" repeatCount="indefinite"/>
								</stop>
								<stop offset="100%" style="stop-color:#ff00ff">
									<animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="3s" repeatCount="indefinite"/>
								</stop>
							</linearGradient>
						</defs>
						<path d="M100 20 C140 20 170 50 170 90 L170 160 C170 165 172 175 160 175 C148 175 150 160 140 160 C130 160 132 175 120 175 C108 175 110 160 100 160 C90 160 92 175 80 175 C68 175 70 160 60 160 C50 160 52 175 40 175 C28 175 30 165 30 160 L30 90 C30 50 60 20 100 20 Z" fill="url(#explorerGhost)"/>
						<ellipse cx="75" cy="85" rx="12" ry="15" fill="#0a0a0f"/>
						<ellipse cx="125" cy="85" rx="12" ry="15" fill="#0a0a0f"/>
						<ellipse cx="72" cy="82" rx="5" ry="6" fill="#00ffff">
							<animate attributeName="fill" values="#00ffff;#ff00ff;#00ffff" dur="2s" repeatCount="indefinite"/>
						</ellipse>
						<ellipse cx="122" cy="82" rx="5" ry="6" fill="#ff00ff">
							<animate attributeName="fill" values="#ff00ff;#00ffff;#ff00ff" dur="2s" repeatCount="indefinite"/>
						</ellipse>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="explorer-title" data-text="GHOST EXPLORER">GHOST EXPLORER</h1>
					<span class="explorer-subtitle">FILE SYSTEM INTERFACE</span>
				</div>
			</div>
			<div class="header-stats">
				{#if spaceInfo}
					<div class="storage-meter">
						<div class="storage-label">
							<span class="storage-icon">💾</span>
							<span class="storage-text">STORAGE</span>
						</div>
						<div class="storage-bar">
							<div class="storage-fill" style="width: {getUsedPercent()}%"></div>
							<div class="storage-glow" style="width: {getUsedPercent()}%"></div>
						</div>
						<div class="storage-info">
							<span class="storage-used">{formatSize(spaceInfo.used)}</span>
							<span class="storage-divider">/</span>
							<span class="storage-total">{formatSize(spaceInfo.total)}</span>
						</div>
					</div>
				{/if}
			</div>
		</div>
		<div class="header-border"></div>
	</div>

	<!-- Toolbar -->
	<div class="toolbar">
		<div class="toolbar-glow"></div>
		<div class="nav-buttons">
			<button class="cyber-btn nav-btn" on:click={goUp} disabled={!parentPath} title="Go up">
				<span class="btn-icon">⬆</span>
				<span class="btn-label">UP</span>
				<div class="btn-border"></div>
			</button>
			<button class="cyber-btn nav-btn" on:click={loadHome} title="Home">
				<span class="btn-icon">🏠</span>
				<span class="btn-label">HOME</span>
				<div class="btn-border"></div>
			</button>
			<button class="cyber-btn nav-btn" on:click={refresh} title="Refresh">
				<span class="btn-icon">🔄</span>
				<span class="btn-label">SYNC</span>
				<div class="btn-border"></div>
			</button>
		</div>

		<div class="path-bar">
			<div class="path-icon">📍</div>
			<input 
				type="text" 
				bind:value={currentPath} 
				on:keypress={(e) => e.key === 'Enter' && navigate(currentPath)}
				placeholder="Enter path..."
			/>
			<div class="path-scanner"></div>
		</div>

		<button 
			class="cyber-btn toggle-btn" 
			class:active={showHidden}
			on:click={toggleHidden} 
			title="Toggle hidden files"
		>
			<span class="btn-icon">👁</span>
			<span class="btn-label">HIDDEN</span>
			<div class="btn-border"></div>
		</button>
	</div>

	<!-- Action Bar -->
	<div class="action-bar">
		<div class="action-glow"></div>
		<div class="action-buttons">
			<button class="cyber-btn action-btn create-btn" on:click={openNewFolder}>
				<span class="btn-icon">📁</span>
				<span class="btn-text">NEW FOLDER</span>
				<div class="btn-shine"></div>
			</button>
			<button class="cyber-btn action-btn create-btn" on:click={openNewFile}>
				<span class="btn-icon">📄</span>
				<span class="btn-text">NEW FILE</span>
				<div class="btn-shine"></div>
			</button>
			<button 
				class="cyber-btn action-btn edit-btn" 
				on:click={openRename} 
				disabled={selectedEntries.size !== 1}
			>
				<span class="btn-icon">✏️</span>
				<span class="btn-text">RENAME</span>
				<div class="btn-shine"></div>
			</button>
			<button 
				class="cyber-btn action-btn danger-btn" 
				on:click={openDelete} 
				disabled={selectedEntries.size === 0}
			>
				<span class="btn-icon">🗑️</span>
				<span class="btn-text">DELETE</span>
				<div class="btn-shine"></div>
			</button>
		</div>
		<div class="selection-info">
			{#if selectedEntries.size > 0}
				<span class="selection-count">{selectedEntries.size}</span>
				<span class="selection-label">SELECTED</span>
			{/if}
		</div>
	</div>

	<!-- Error Message -->
	{#if error}
		<div class="error-banner">
			<div class="error-icon">⚠️</div>
			<div class="error-text">{error}</div>
			<button class="error-close" on:click={() => error = ''}>✕</button>
			<div class="error-pulse"></div>
		</div>
	{/if}

	<!-- File List -->
	<div class="file-list-container">
		<table class="file-list">
			<thead>
				<tr>
					<th class="col-icon">
						<span class="th-content">📊</span>
					</th>
					<th class="col-name sortable" on:click={() => handleSort('name')}>
						<span class="th-content">
							NAME
							<span class="sort-indicator">{sortBy === 'name' ? (sortDesc ? '▼' : '▲') : ''}</span>
						</span>
						<div class="th-glow"></div>
					</th>
					<th class="col-size sortable" on:click={() => handleSort('size')}>
						<span class="th-content">
							SIZE
							<span class="sort-indicator">{sortBy === 'size' ? (sortDesc ? '▼' : '▲') : ''}</span>
						</span>
						<div class="th-glow"></div>
					</th>
					<th class="col-modified sortable" on:click={() => handleSort('modified')}>
						<span class="th-content">
							MODIFIED
							<span class="sort-indicator">{sortBy === 'modified' ? (sortDesc ? '▼' : '▲') : ''}</span>
						</span>
						<div class="th-glow"></div>
					</th>
					<th class="col-type sortable" on:click={() => handleSort('type')}>
						<span class="th-content">
							TYPE
							<span class="sort-indicator">{sortBy === 'type' ? (sortDesc ? '▼' : '▲') : ''}</span>
						</span>
						<div class="th-glow"></div>
					</th>
				</tr>
			</thead>
			<tbody>
				{#if loading}
					<tr class="loading-row">
						<td colspan="5">
							<div class="loading-content">
								<div class="loading-spinner"></div>
								<span class="loading-text">SCANNING DIRECTORY...</span>
							</div>
						</td>
					</tr>
				{:else if entries.length === 0}
					<tr class="empty-row">
						<td colspan="5">
							<div class="empty-content">
								<span class="empty-icon">📂</span>
								<span class="empty-text">DIRECTORY EMPTY</span>
							</div>
						</td>
					</tr>
				{:else}
					{#each entries as entry, index}
						<tr
							class="file-row"
							class:selected={selectedEntries.has(entry.path)}
							class:hidden-file={entry.is_hidden}
							class:directory={entry.entry_type === 'directory'}
							style="--row-index: {index}"
							on:click={(e) => handleEntryClick(entry, e)}
							on:dblclick={() => handleEntryDoubleClick(entry)}
						>
							<td class="col-icon">
								<span class="file-icon">{getIcon(entry)}</span>
							</td>
							<td class="col-name">
								<span class="file-name">{entry.name}</span>
								{#if entry.is_symlink && entry.symlink_target}
									<span class="symlink-target">→ {entry.symlink_target}</span>
								{/if}
							</td>
							<td class="col-size">
								<span class="file-size">{entry.entry_type === 'directory' ? '-' : formatSize(entry.size)}</span>
							</td>
							<td class="col-modified">
								<span class="file-date">{formatDate(entry.modified)}</span>
							</td>
							<td class="col-type">
								<span class="file-type">{entry.entry_type === 'directory' ? 'FOLDER' : entry.name.split('.').pop()?.toUpperCase() || 'FILE'}</span>
							</td>
						</tr>
					{/each}
				{/if}
			</tbody>
		</table>
	</div>

	<!-- Status Bar -->
	<div class="status-bar">
		<div class="status-glow"></div>
		<div class="status-content">
			<div class="status-left">
				<span class="status-icon">📊</span>
				<span class="status-count">{entries.length}</span>
				<span class="status-label">ITEMS</span>
			</div>
			<div class="status-center">
				<span class="status-path">{currentPath}</span>
			</div>
			<div class="status-right">
				<span class="status-indicator"></span>
				<span class="status-text">SYSTEM READY</span>
			</div>
		</div>
	</div>
</div>

<!-- New Folder Modal -->
{#if showNewFolderModal}
	<div class="modal-overlay" on:click={() => showNewFolderModal = false}>
		<div class="cyber-modal" on:click|stopPropagation>
			<div class="modal-glow"></div>
			<div class="modal-header">
				<span class="modal-icon">📁</span>
				<h3 class="modal-title">CREATE NEW FOLDER</h3>
			</div>
			<div class="modal-body">
				<div class="input-group">
					<label class="input-label">FOLDER NAME</label>
					<input 
						type="text" 
						class="cyber-input"
						bind:value={newItemName} 
						placeholder="Enter folder name..." 
						autofocus 
					/>
				</div>
			</div>
			<div class="modal-actions">
				<button class="cyber-btn modal-btn cancel-btn" on:click={() => showNewFolderModal = false}>
					<span>CANCEL</span>
				</button>
				<button class="cyber-btn modal-btn confirm-btn" on:click={createFolder}>
					<span>CREATE</span>
				</button>
			</div>
			<div class="modal-border"></div>
			<div class="modal-corners">
				<div class="corner tl"></div>
				<div class="corner tr"></div>
				<div class="corner bl"></div>
				<div class="corner br"></div>
			</div>
		</div>
	</div>
{/if}

<!-- New File Modal -->
{#if showNewFileModal}
	<div class="modal-overlay" on:click={() => showNewFileModal = false}>
		<div class="cyber-modal" on:click|stopPropagation>
			<div class="modal-glow"></div>
			<div class="modal-header">
				<span class="modal-icon">📄</span>
				<h3 class="modal-title">CREATE NEW FILE</h3>
			</div>
			<div class="modal-body">
				<div class="input-group">
					<label class="input-label">FILE NAME</label>
					<input 
						type="text" 
						class="cyber-input"
						bind:value={newItemName} 
						placeholder="Enter file name..." 
						autofocus 
					/>
				</div>
			</div>
			<div class="modal-actions">
				<button class="cyber-btn modal-btn cancel-btn" on:click={() => showNewFileModal = false}>
					<span>CANCEL</span>
				</button>
				<button class="cyber-btn modal-btn confirm-btn" on:click={createFile}>
					<span>CREATE</span>
				</button>
			</div>
			<div class="modal-border"></div>
			<div class="modal-corners">
				<div class="corner tl"></div>
				<div class="corner tr"></div>
				<div class="corner bl"></div>
				<div class="corner br"></div>
			</div>
		</div>
	</div>
{/if}

<!-- Rename Modal -->
{#if showRenameModal}
	<div class="modal-overlay" on:click={() => showRenameModal = false}>
		<div class="cyber-modal" on:click|stopPropagation>
			<div class="modal-glow"></div>
			<div class="modal-header">
				<span class="modal-icon">✏️</span>
				<h3 class="modal-title">RENAME ITEM</h3>
			</div>
			<div class="modal-body">
				<div class="input-group">
					<label class="input-label">NEW NAME</label>
					<input 
						type="text" 
						class="cyber-input"
						bind:value={renameTo} 
						placeholder="Enter new name..." 
						autofocus 
					/>
				</div>
			</div>
			<div class="modal-actions">
				<button class="cyber-btn modal-btn cancel-btn" on:click={() => showRenameModal = false}>
					<span>CANCEL</span>
				</button>
				<button class="cyber-btn modal-btn confirm-btn" on:click={rename}>
					<span>RENAME</span>
				</button>
			</div>
			<div class="modal-border"></div>
			<div class="modal-corners">
				<div class="corner tl"></div>
				<div class="corner tr"></div>
				<div class="corner bl"></div>
				<div class="corner br"></div>
			</div>
		</div>
	</div>
{/if}

<!-- Delete Confirmation Modal -->
{#if showDeleteModal}
	<div class="modal-overlay" on:click={() => showDeleteModal = false}>
		<div class="cyber-modal danger" on:click|stopPropagation>
			<div class="modal-glow danger"></div>
			<div class="modal-header">
				<span class="modal-icon">⚠️</span>
				<h3 class="modal-title">CONFIRM DELETION</h3>
			</div>
			<div class="modal-body">
				<p class="delete-message">
					You are about to delete <span class="delete-count">{selectedEntries.size}</span> item(s).
				</p>
				<p class="delete-warning">
					<span class="warning-icon">⚡</span>
					THIS ACTION CANNOT BE UNDONE
				</p>
			</div>
			<div class="modal-actions">
				<button class="cyber-btn modal-btn cancel-btn" on:click={() => showDeleteModal = false}>
					<span>CANCEL</span>
				</button>
				<button class="cyber-btn modal-btn danger-btn" on:click={deleteSelected}>
					<span>DELETE</span>
				</button>
			</div>
			<div class="modal-border danger"></div>
			<div class="modal-corners danger">
				<div class="corner tl"></div>
				<div class="corner tr"></div>
				<div class="corner bl"></div>
				<div class="corner br"></div>
			</div>
		</div>
	</div>
{/if}

<style>
	/* Base Explorer */
	.explorer {
		display: flex;
		flex-direction: column;
		height: 100vh;
		background: #030308;
		position: relative;
		overflow: hidden;
		font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace;
	}

	/* Cyber Background */
	.cyber-bg {
		position: absolute;
		inset: 0;
		pointer-events: none;
		z-index: 0;
	}

	.grid-lines {
		position: absolute;
		inset: 0;
		background: 
			linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.03) 100%),
			linear-gradient(0deg, transparent 98%, rgba(0, 255, 255, 0.03) 100%);
		background-size: 40px 40px;
		animation: gridShift 20s linear infinite;
	}

	@keyframes gridShift {
		0% { background-position: 0 0; }
		100% { background-position: 40px 40px; }
	}

	.scan-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 4px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.5), transparent);
		animation: scanMove 4s linear infinite;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.5);
	}

	@keyframes scanMove {
		0% { top: -4px; }
		100% { top: 100%; }
	}

	/* Explorer Header */
	.explorer-header {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		backdrop-filter: blur(10px);
		z-index: 10;
	}

	.header-glow {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00ffff, #ff00ff, #00ffff, transparent);
		box-shadow: 0 0 20px #00ffff;
	}

	.header-content {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.5rem;
	}

	.header-border {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3), transparent);
	}

	.title-section {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.ghost-icon {
		width: 40px;
		height: 48px;
		animation: ghostBob 3s ease-in-out infinite;
	}

	.ghost-icon svg {
		width: 100%;
		height: 100%;
		filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6));
	}

	@keyframes ghostBob {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-5px); }
	}

	.title-text {
		display: flex;
		flex-direction: column;
	}

	.explorer-title {
		font-size: 1.5rem;
		font-weight: 900;
		letter-spacing: 4px;
		margin: 0;
		background: linear-gradient(135deg, #00ffff, #ff00ff);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		text-shadow: none;
		position: relative;
	}

	.explorer-subtitle {
		font-size: 0.65rem;
		letter-spacing: 4px;
		color: #666;
		margin-top: 2px;
	}

	/* Storage Meter */
	.storage-meter {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 255, 255, 0.05);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 8px;
	}

	.storage-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.storage-icon {
		font-size: 1rem;
	}

	.storage-text {
		font-size: 0.7rem;
		letter-spacing: 2px;
		color: #00ffff;
	}

	.storage-bar {
		width: 150px;
		height: 8px;
		background: rgba(0, 0, 0, 0.5);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 4px;
		overflow: hidden;
		position: relative;
	}

	.storage-fill {
		height: 100%;
		background: linear-gradient(90deg, #00ffff, #ff00ff);
		border-radius: 3px;
		transition: width 0.5s ease;
	}

	.storage-glow {
		position: absolute;
		top: 0;
		left: 0;
		height: 100%;
		background: linear-gradient(90deg, #00ffff, #ff00ff);
		border-radius: 3px;
		filter: blur(4px);
		opacity: 0.5;
	}

	.storage-info {
		font-size: 0.75rem;
		color: #888;
		font-family: 'Share Tech Mono', monospace;
	}

	.storage-used {
		color: #00ffff;
	}

	.storage-divider {
		color: #444;
		margin: 0 0.25rem;
	}

	.storage-total {
		color: #666;
	}

	/* Toolbar */
	.toolbar {
		position: relative;
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.75rem 1.5rem;
		background: rgba(15, 15, 25, 0.9);
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
		z-index: 10;
	}

	.toolbar-glow {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.2), transparent);
	}

	.nav-buttons {
		display: flex;
		gap: 0.5rem;
	}

	/* Cyber Buttons */
	.cyber-btn {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 255, 255, 0.05);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 6px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
		overflow: hidden;
	}

	.cyber-btn:hover:not(:disabled) {
		background: rgba(0, 255, 255, 0.15);
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.3), inset 0 0 20px rgba(0, 255, 255, 0.05);
		transform: translateY(-2px);
	}

	.cyber-btn:disabled {
		opacity: 0.3;
		cursor: not-allowed;
	}

	.cyber-btn .btn-icon {
		font-size: 1rem;
	}

	.cyber-btn .btn-label {
		font-size: 0.65rem;
		letter-spacing: 1px;
	}

	.cyber-btn .btn-border {
		position: absolute;
		inset: 0;
		border-radius: 6px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.5), rgba(255, 0, 255, 0.5));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.cyber-btn:hover:not(:disabled) .btn-border {
		opacity: 1;
	}

	.cyber-btn.active {
		background: rgba(0, 255, 255, 0.2);
		border-color: #00ffff;
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.3);
	}

	/* Path Bar */
	.path-bar {
		flex: 1;
		position: relative;
		display: flex;
		align-items: center;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 6px;
		overflow: hidden;
	}

	.path-icon {
		padding: 0 0.75rem;
		font-size: 1rem;
	}

	.path-bar input {
		flex: 1;
		padding: 0.6rem 0.75rem 0.6rem 0;
		background: transparent;
		border: none;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.85rem;
		outline: none;
	}

	.path-bar input::placeholder {
		color: #444;
	}

	.path-bar:focus-within {
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.2);
	}

	.path-scanner {
		position: absolute;
		top: 0;
		left: 0;
		width: 100px;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.1), transparent);
		animation: pathScan 3s ease-in-out infinite;
	}

	@keyframes pathScan {
		0%, 100% { transform: translateX(-100px); }
		50% { transform: translateX(calc(100% + 100px)); }
	}

	/* Toggle Button */
	.toggle-btn {
		min-width: 100px;
	}

	/* Action Bar */
	.action-bar {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1.5rem;
		background: rgba(10, 10, 18, 0.9);
		border-bottom: 1px solid rgba(255, 0, 255, 0.1);
		z-index: 10;
	}

	.action-glow {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(255, 0, 255, 0.2), transparent);
	}

	.action-buttons {
		display: flex;
		gap: 0.5rem;
	}

	.action-btn {
		padding: 0.4rem 0.75rem;
	}

	.action-btn .btn-text {
		font-size: 0.7rem;
		letter-spacing: 1px;
	}

	.action-btn .btn-shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.2), transparent);
		transition: left 0.5s ease;
	}

	.action-btn:hover:not(:disabled) .btn-shine {
		left: 100%;
	}

	.create-btn {
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.create-btn:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.15);
		border-color: #00ff88;
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.3);
	}

	.edit-btn {
		border-color: rgba(255, 200, 0, 0.3);
		color: #ffc800;
	}

	.edit-btn:hover:not(:disabled) {
		background: rgba(255, 200, 0, 0.15);
		border-color: #ffc800;
		box-shadow: 0 0 20px rgba(255, 200, 0, 0.3);
	}

	.danger-btn {
		border-color: rgba(255, 50, 50, 0.3);
		color: #ff3232;
	}

	.danger-btn:hover:not(:disabled) {
		background: rgba(255, 50, 50, 0.15);
		border-color: #ff3232;
		box-shadow: 0 0 20px rgba(255, 50, 50, 0.3);
	}

	.selection-info {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.selection-count {
		font-size: 1.2rem;
		font-weight: 700;
		color: #ff00ff;
		text-shadow: 0 0 10px #ff00ff;
	}

	.selection-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
	}

	/* Error Banner */
	.error-banner {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1.5rem;
		background: rgba(255, 50, 50, 0.1);
		border-bottom: 1px solid rgba(255, 50, 50, 0.3);
		animation: errorSlide 0.3s ease-out;
	}

	@keyframes errorSlide {
		from { transform: translateY(-100%); opacity: 0; }
		to { transform: translateY(0); opacity: 1; }
	}

	.error-icon {
		font-size: 1.2rem;
	}

	.error-text {
		flex: 1;
		color: #ff6b6b;
		font-size: 0.85rem;
	}

	.error-close {
		background: transparent;
		border: none;
		color: #ff6b6b;
		font-size: 1rem;
		cursor: pointer;
		padding: 0.25rem;
		opacity: 0.7;
		transition: opacity 0.2s;
	}

	.error-close:hover {
		opacity: 1;
	}

	.error-pulse {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: #ff3232;
		animation: errorPulse 1s ease-in-out infinite;
	}

	@keyframes errorPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	/* File List */
	.file-list-container {
		flex: 1;
		overflow: auto;
		position: relative;
		z-index: 5;
	}

	.file-list {
		width: 100%;
		border-collapse: collapse;
	}

	/* Table Header */
	.file-list thead {
		position: sticky;
		top: 0;
		z-index: 10;
	}

	.file-list th {
		padding: 0.75rem 1rem;
		background: rgba(15, 15, 25, 0.95);
		border-bottom: 2px solid rgba(0, 255, 255, 0.2);
		text-align: left;
		font-size: 0.7rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ffff;
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
		position: relative;
		user-select: none;
	}

	.file-list th.sortable {
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.file-list th.sortable:hover {
		background: rgba(0, 255, 255, 0.1);
	}

	.file-list th.sortable:hover .th-glow {
		opacity: 1;
	}

	.th-content {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.th-glow {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00ffff, transparent);
		opacity: 0;
		transition: opacity 0.2s ease;
	}

	.sort-indicator {
		color: #ff00ff;
		text-shadow: 0 0 5px #ff00ff;
	}

	/* Table Body */
	.file-list td {
		padding: 0.6rem 1rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.03);
		font-size: 0.85rem;
		position: relative;
	}

	.file-row {
		position: relative;
		transition: all 0.2s ease;
		animation: rowFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--row-index) * 0.02s);
		opacity: 0;
	}

	@keyframes rowFadeIn {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.file-row:hover {
		background: rgba(0, 255, 255, 0.05);
	}

	.file-row:hover .row-glow {
		opacity: 1;
	}

	.file-row.selected {
		background: rgba(255, 0, 255, 0.1);
	}

	.file-row.selected .row-border {
		opacity: 1;
	}

	.file-row.hidden-file {
		opacity: 0.5;
	}

	.file-row.directory .file-name {
		color: #00ffff;
		font-weight: 600;
	}

	.row-glow {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: linear-gradient(180deg, #00ffff, #ff00ff);
		opacity: 0;
		transition: opacity 0.2s ease;
		box-shadow: 0 0 10px #00ffff;
	}

	.row-border {
		position: absolute;
		inset: 0;
		border: 1px solid rgba(255, 0, 255, 0.3);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.2s ease;
	}

	/* File Columns */
	.col-icon {
		width: 3rem;
		text-align: center;
	}

	.file-icon {
		font-size: 1.2rem;
		filter: drop-shadow(0 0 5px rgba(255, 255, 255, 0.2));
		transition: transform 0.2s ease;
	}

	.file-row:hover .file-icon {
		transform: scale(1.15);
	}

	.col-name {
		min-width: 200px;
	}

	.file-name {
		color: #e0e0e0;
		transition: color 0.2s ease;
	}

	.file-row:hover .file-name {
		color: #fff;
		text-shadow: 0 0 5px rgba(255, 255, 255, 0.3);
	}

	.symlink-target {
		margin-left: 0.75rem;
		font-size: 0.75rem;
		color: #666;
		font-style: italic;
	}

	.col-size {
		width: 100px;
		text-align: right;
	}

	.file-size {
		color: #888;
		font-family: 'Share Tech Mono', monospace;
	}

	.col-modified {
		width: 180px;
	}

	.file-date {
		color: #666;
		font-size: 0.8rem;
	}

	.col-type {
		width: 100px;
	}

	.file-type {
		font-size: 0.7rem;
		letter-spacing: 1px;
		color: #555;
		padding: 0.2rem 0.5rem;
		background: rgba(255, 255, 255, 0.03);
		border-radius: 4px;
	}

	/* Loading & Empty States */
	.loading-row td,
	.empty-row td {
		padding: 3rem !important;
	}

	.loading-content,
	.empty-content {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
	}

	.loading-spinner {
		width: 40px;
		height: 40px;
		border: 3px solid rgba(0, 255, 255, 0.1);
		border-top-color: #00ffff;
		border-radius: 50%;
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.loading-text {
		font-size: 0.8rem;
		letter-spacing: 3px;
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
		animation: loadingPulse 1.5s ease-in-out infinite;
	}

	@keyframes loadingPulse {
		0%, 100% { opacity: 0.5; }
		50% { opacity: 1; }
	}

	.empty-icon {
		font-size: 3rem;
		opacity: 0.3;
	}

	.empty-text {
		font-size: 0.85rem;
		letter-spacing: 3px;
		color: #444;
	}

	/* Status Bar */
	.status-bar {
		position: relative;
		background: rgba(10, 10, 20, 0.95);
		border-top: 1px solid rgba(0, 255, 255, 0.1);
		z-index: 10;
	}

	.status-glow {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent);
	}

	.status-content {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1.5rem;
	}

	.status-left {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.status-icon {
		font-size: 0.9rem;
	}

	.status-count {
		font-size: 1rem;
		font-weight: 700;
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
	}

	.status-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
	}

	.status-center {
		flex: 1;
		text-align: center;
	}

	.status-path {
		font-size: 0.75rem;
		color: #444;
		font-family: 'Share Tech Mono', monospace;
	}

	.status-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.status-indicator {
		width: 8px;
		height: 8px;
		background: #00ff88;
		border-radius: 50%;
		animation: statusBlink 2s ease-in-out infinite;
		box-shadow: 0 0 10px #00ff88;
	}

	@keyframes statusBlink {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.status-text {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #00ff88;
	}

	/* Modal Overlay */
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.85);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
		backdrop-filter: blur(5px);
		animation: overlayFade 0.2s ease-out;
	}

	@keyframes overlayFade {
		from { opacity: 0; }
		to { opacity: 1; }
	}

	/* Cyber Modal */
	.cyber-modal {
		position: relative;
		background: rgba(15, 15, 25, 0.95);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 12px;
		padding: 1.5rem;
		min-width: 380px;
		max-width: 480px;
		animation: modalSlide 0.3s ease-out;
	}

	@keyframes modalSlide {
		from { 
			opacity: 0;
			transform: translateY(-20px) scale(0.95);
		}
		to { 
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}

	.cyber-modal.danger {
		border-color: rgba(255, 50, 50, 0.3);
	}

	.modal-glow {
		position: absolute;
		inset: -1px;
		border-radius: 12px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(255, 0, 255, 0.2));
		filter: blur(20px);
		z-index: -1;
	}

	.modal-glow.danger {
		background: rgba(255, 50, 50, 0.3);
	}

	.modal-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 1.5rem;
	}

	.modal-icon {
		font-size: 1.5rem;
	}

	.modal-title {
		font-size: 1rem;
		font-weight: 700;
		letter-spacing: 3px;
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
		margin: 0;
	}

	.cyber-modal.danger .modal-title {
		color: #ff6b6b;
		text-shadow: 0 0 10px #ff6b6b;
	}

	.modal-body {
		margin-bottom: 1.5rem;
	}

	.input-group {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.input-label {
		font-size: 0.7rem;
		letter-spacing: 2px;
		color: #666;
	}

	.cyber-input {
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 6px;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.9rem;
		outline: none;
		transition: all 0.2s ease;
	}

	.cyber-input:focus {
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.2);
	}

	.cyber-input::placeholder {
		color: #444;
	}

	.delete-message {
		color: #888;
		margin: 0 0 1rem;
		font-size: 0.9rem;
	}

	.delete-count {
		color: #ff6b6b;
		font-weight: 700;
	}

	.delete-warning {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #ff6b6b;
		font-size: 0.8rem;
		letter-spacing: 1px;
		padding: 0.75rem;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.2);
		border-radius: 6px;
		margin: 0;
	}

	.warning-icon {
		font-size: 1rem;
		animation: warningPulse 1s ease-in-out infinite;
	}

	@keyframes warningPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.modal-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.75rem;
	}

	.modal-btn {
		padding: 0.6rem 1.25rem;
		font-size: 0.8rem;
		letter-spacing: 2px;
	}

	.cancel-btn {
		background: transparent;
		border-color: rgba(255, 255, 255, 0.2);
		color: #888;
	}

	.cancel-btn:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(255, 255, 255, 0.3);
		color: #fff;
	}

	.confirm-btn {
		background: rgba(0, 255, 255, 0.1);
		border-color: #00ffff;
		color: #00ffff;
	}

	.confirm-btn:hover {
		background: rgba(0, 255, 255, 0.2);
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.4);
	}

	.modal-btn.danger-btn {
		background: rgba(255, 50, 50, 0.1);
		border-color: #ff3232;
		color: #ff6b6b;
	}

	.modal-btn.danger-btn:hover {
		background: rgba(255, 50, 50, 0.2);
		box-shadow: 0 0 20px rgba(255, 50, 50, 0.4);
	}

	.modal-border {
		position: absolute;
		inset: 0;
		border-radius: 12px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.5), rgba(255, 0, 255, 0.5));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
		animation: borderRotate 4s linear infinite;
	}

	.modal-border.danger {
		background: linear-gradient(135deg, rgba(255, 50, 50, 0.5), rgba(255, 150, 50, 0.5));
	}

	@keyframes borderRotate {
		0% { background-position: 0% 50%; }
		100% { background-position: 200% 50%; }
	}

	.modal-corners {
		position: absolute;
		inset: 0;
		pointer-events: none;
	}

	.modal-corners .corner {
		position: absolute;
		width: 20px;
		height: 20px;
	}

	.modal-corners .corner.tl {
		top: -1px;
		left: -1px;
		border-top: 2px solid #00ffff;
		border-left: 2px solid #00ffff;
		border-top-left-radius: 12px;
	}

	.modal-corners .corner.tr {
		top: -1px;
		right: -1px;
		border-top: 2px solid #ff00ff;
		border-right: 2px solid #ff00ff;
		border-top-right-radius: 12px;
	}

	.modal-corners .corner.bl {
		bottom: -1px;
		left: -1px;
		border-bottom: 2px solid #ff00ff;
		border-left: 2px solid #ff00ff;
		border-bottom-left-radius: 12px;
	}

	.modal-corners .corner.br {
		bottom: -1px;
		right: -1px;
		border-bottom: 2px solid #00ffff;
		border-right: 2px solid #00ffff;
		border-bottom-right-radius: 12px;
	}

	.modal-corners.danger .corner {
		border-color: #ff3232;
	}

	/* Responsive */
	@media (max-width: 768px) {
		.header-content {
			flex-direction: column;
			gap: 1rem;
		}

		.storage-meter {
			width: 100%;
			justify-content: center;
		}

		.toolbar {
			flex-wrap: wrap;
			gap: 0.5rem;
		}

		.path-bar {
			order: -1;
			width: 100%;
		}

		.action-bar {
			flex-direction: column;
			gap: 0.75rem;
		}

		.action-buttons {
			width: 100%;
			justify-content: center;
			flex-wrap: wrap;
		}

		.cyber-modal {
			min-width: auto;
			margin: 1rem;
			width: calc(100% - 2rem);
		}

		.col-modified,
		.col-type {
			display: none;
		}
	}
</style>
