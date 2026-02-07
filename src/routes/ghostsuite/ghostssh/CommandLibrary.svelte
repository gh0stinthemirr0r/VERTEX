<!--
  PAN-OS Command Library
  Searchable, categorized command reference for GhostSSH
-->
<script lang="ts">
	import { slide, fade } from 'svelte/transition';
	import {
		COMMAND_CATEGORIES,
		PANOS_COMMANDS,
		searchCommands,
		getCommandsByCategory,
		type PanosCommand,
		type CommandCategory
	} from '$lib/data/panos-commands';

	interface Props {
		onInsertCommand?: (command: string) => void;
		isOpen?: boolean;
		onClose?: () => void;
	}

	let { onInsertCommand, isOpen = true, onClose }: Props = $props();

	let searchQuery = $state('');
	let selectedCategory = $state<string | null>(null);
	let expandedCategories = $state<Set<string>>(new Set());
	let copiedId = $state<string | null>(null);

	// Computed filtered commands
	let filteredCommands = $derived.by(() => {
		if (searchQuery.trim()) {
			return searchCommands(searchQuery, selectedCategory || undefined);
		}
		if (selectedCategory) {
			return getCommandsByCategory(selectedCategory);
		}
		return [];
	});

	// Group commands by category for display
	let groupedCommands = $derived.by(() => {
		const groups: Map<string, PanosCommand[]> = new Map();

		if (searchQuery.trim() && !selectedCategory) {
			// Group search results by category
			for (const cmd of filteredCommands) {
				if (!groups.has(cmd.category)) {
					groups.set(cmd.category, []);
				}
				groups.get(cmd.category)!.push(cmd);
			}
		} else if (selectedCategory) {
			groups.set(selectedCategory, filteredCommands);
		}

		return groups;
	});

	function toggleCategory(catId: string) {
		if (selectedCategory === catId) {
			selectedCategory = null;
		} else {
			selectedCategory = catId;
		}
	}

	function getCategoryById(id: string): CommandCategory | undefined {
		return COMMAND_CATEGORIES.find(c => c.id === id);
	}

	function copyCommand(cmd: PanosCommand) {
		navigator.clipboard.writeText(cmd.command);
		copiedId = cmd.id;
		setTimeout(() => {
			if (copiedId === cmd.id) copiedId = null;
		}, 2000);
	}

	function insertCommand(cmd: PanosCommand) {
		onInsertCommand?.(cmd.command);
	}

	function getRiskColor(risk?: string): string {
		switch (risk) {
			case 'high': return '#ff0055';
			case 'moderate': return '#ffcc00';
			default: return '#00ff88';
		}
	}

	function getModeIcon(mode: string): string {
		switch (mode) {
			case 'operational': return '>';
			case 'configuration': return '#';
			default: return '*';
		}
	}

	// Count commands per category
	function getCategoryCount(catId: string): number {
		return PANOS_COMMANDS.filter(c => c.category === catId).length;
	}
</script>

{#if isOpen}
	<div class="command-library" transition:slide={{ duration: 200 }}>
		<div class="library-header">
			<div class="header-title">
				<span class="icon">📚</span>
				<h3>PAN-OS Command Library</h3>
				<span class="command-count">{PANOS_COMMANDS.length} commands</span>
			</div>
			{#if onClose}
				<button class="close-btn" onclick={() => onClose?.()}>×</button>
			{/if}
		</div>

		<div class="search-bar">
			<span class="search-icon">🔍</span>
			<input
				type="text"
				placeholder="Search commands, keywords, or tags..."
				bind:value={searchQuery}
			/>
			{#if searchQuery}
				<button class="clear-btn" onclick={() => searchQuery = ''}>×</button>
			{/if}
		</div>

		<div class="library-content">
			<!-- Category List -->
			<div class="category-list">
				<button
					class="category-item"
					class:active={selectedCategory === null && !searchQuery}
					onclick={() => { selectedCategory = null; searchQuery = ''; }}
				>
					<span class="cat-icon">📋</span>
					<span class="cat-name">All Categories</span>
				</button>

				{#each COMMAND_CATEGORIES as cat}
					<button
						class="category-item"
						class:active={selectedCategory === cat.id}
						onclick={() => toggleCategory(cat.id)}
					>
						<span class="cat-icon">{cat.icon}</span>
						<span class="cat-name">{cat.name}</span>
						<span class="cat-count">{getCategoryCount(cat.id)}</span>
					</button>
				{/each}
			</div>

			<!-- Command Results -->
			<div class="command-results">
				{#if !searchQuery && !selectedCategory}
					<!-- Welcome state -->
					<div class="welcome-state">
						<div class="welcome-icon">📚</div>
						<h4>PAN-OS Command Reference</h4>
						<p>Select a category or search for commands</p>
						<div class="quick-tips">
							<div class="tip">
								<span class="tip-icon">💡</span>
								<span>Type keywords like "session", "bgp", or "commit"</span>
							</div>
							<div class="tip">
								<span class="tip-icon">🏷️</span>
								<span>Search by tags: "vpn", "ha", "logs"</span>
							</div>
							<div class="tip">
								<span class="tip-icon">📋</span>
								<span>Click a command to copy, double-click to insert</span>
							</div>
						</div>
					</div>
				{:else if filteredCommands.length === 0}
					<!-- No results -->
					<div class="no-results">
						<span class="no-results-icon">🔍</span>
						<p>No commands found for "{searchQuery}"</p>
						<button class="clear-search" onclick={() => searchQuery = ''}>Clear search</button>
					</div>
				{:else}
					<!-- Results header -->
					<div class="results-header">
						<span class="results-count">{filteredCommands.length} command{filteredCommands.length !== 1 ? 's' : ''}</span>
						{#if selectedCategory}
							{@const cat = getCategoryById(selectedCategory)}
							{#if cat}
								<span class="results-category">{cat.icon} {cat.name}</span>
							{/if}
						{/if}
					</div>

					<!-- Grouped results -->
					{#if searchQuery && !selectedCategory}
						{#each [...groupedCommands.entries()] as [catId, commands]}
							{@const cat = getCategoryById(catId)}
							{#if cat}
								<div class="result-group" transition:slide={{ duration: 150 }}>
									<div class="group-header">
										<span class="group-icon">{cat.icon}</span>
										<span class="group-name">{cat.name}</span>
										<span class="group-count">{commands.length}</span>
									</div>
									<div class="command-list">
										{#each commands as cmd (cmd.id)}
											<div
												class="command-item"
												onclick={() => copyCommand(cmd)}
												ondblclick={() => insertCommand(cmd)}
												role="button"
												tabindex="0"
												transition:fade={{ duration: 100 }}
											>
												<div class="cmd-main">
													<span class="cmd-mode" title={cmd.mode}>{getModeIcon(cmd.mode)}</span>
													<code class="cmd-text">{cmd.command}</code>
													{#if copiedId === cmd.id}
														<span class="copied-badge" transition:fade>Copied!</span>
													{/if}
												</div>
												<div class="cmd-meta">
													<span class="cmd-desc">{cmd.description}</span>
													{#if cmd.risk && cmd.risk !== 'safe'}
														<span class="cmd-risk" style="color: {getRiskColor(cmd.risk)}">
															{cmd.risk === 'high' ? '⚠️' : '⚡'} {cmd.risk}
														</span>
													{/if}
												</div>
												{#if cmd.tags && cmd.tags.length > 0}
													<div class="cmd-tags">
														{#each cmd.tags.slice(0, 4) as tag}
															<span class="tag">{tag}</span>
														{/each}
													</div>
												{/if}
											</div>
										{/each}
									</div>
								</div>
							{/if}
						{/each}
					{:else}
						<!-- Single category list -->
						<div class="command-list">
							{#each filteredCommands as cmd (cmd.id)}
								<div
									class="command-item"
									onclick={() => copyCommand(cmd)}
									ondblclick={() => insertCommand(cmd)}
									role="button"
									tabindex="0"
									transition:fade={{ duration: 100 }}
								>
									<div class="cmd-main">
										<span class="cmd-mode" title={cmd.mode}>{getModeIcon(cmd.mode)}</span>
										<code class="cmd-text">{cmd.command}</code>
										{#if copiedId === cmd.id}
											<span class="copied-badge" transition:fade>Copied!</span>
										{/if}
									</div>
									<div class="cmd-meta">
										<span class="cmd-desc">{cmd.description}</span>
										{#if cmd.risk && cmd.risk !== 'safe'}
											<span class="cmd-risk" style="color: {getRiskColor(cmd.risk)}">
												{cmd.risk === 'high' ? '⚠️' : '⚡'} {cmd.risk}
											</span>
										{/if}
									</div>
									{#if cmd.tags && cmd.tags.length > 0}
										<div class="cmd-tags">
											{#each cmd.tags.slice(0, 4) as tag}
												<span class="tag">{tag}</span>
											{/each}
										</div>
									{/if}
								</div>
							{/each}
						</div>
					{/if}
				{/if}
			</div>
		</div>

		<div class="library-footer">
			<span class="legend-item"><span class="mode-badge">{'>'}</span> Operational</span>
			<span class="legend-item"><span class="mode-badge">#</span> Configuration</span>
			<span class="legend-item"><span class="mode-badge">*</span> Both</span>
		</div>
	</div>
{/if}

<style>
	.command-library {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: rgba(5, 5, 15, 0.98);
		border-left: 1px solid rgba(0, 255, 136, 0.2);
		font-family: 'Share Tech Mono', 'Fira Code', monospace;
	}

	.library-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(0, 255, 136, 0.05);
		border-bottom: 1px solid rgba(0, 255, 136, 0.2);
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.header-title .icon {
		font-size: 1.25rem;
	}

	.header-title h3 {
		margin: 0;
		font-size: 0.85rem;
		font-weight: 600;
		color: #00ff88;
		letter-spacing: 1px;
	}

	.command-count {
		font-size: 0.6rem;
		padding: 0.15rem 0.4rem;
		background: rgba(0, 255, 136, 0.15);
		border-radius: 4px;
		color: #00ff88;
	}

	.close-btn {
		background: none;
		border: none;
		color: #666;
		font-size: 1.5rem;
		cursor: pointer;
		padding: 0;
		line-height: 1;
		transition: color 0.2s;
	}

	.close-btn:hover {
		color: #ff0055;
	}

	.search-bar {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
	}

	.search-icon {
		font-size: 0.9rem;
		opacity: 0.5;
	}

	.search-bar input {
		flex: 1;
		background: transparent;
		border: none;
		color: #00ff88;
		font-family: inherit;
		font-size: 0.8rem;
		outline: none;
	}

	.search-bar input::placeholder {
		color: #444;
	}

	.clear-btn {
		background: none;
		border: none;
		color: #666;
		font-size: 1rem;
		cursor: pointer;
		padding: 0 0.25rem;
	}

	.clear-btn:hover {
		color: #00ff88;
	}

	.library-content {
		display: flex;
		flex: 1;
		overflow: hidden;
	}

	.category-list {
		width: 180px;
		overflow-y: auto;
		border-right: 1px solid rgba(0, 255, 136, 0.1);
		padding: 0.5rem;
	}

	.category-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.5rem 0.6rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 6px;
		color: #888;
		font-family: inherit;
		font-size: 0.7rem;
		cursor: pointer;
		transition: all 0.15s ease;
		text-align: left;
		margin-bottom: 2px;
	}

	.category-item:hover {
		background: rgba(0, 255, 136, 0.05);
		color: #00ff88;
	}

	.category-item.active {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.cat-icon {
		font-size: 0.9rem;
		width: 1.2rem;
		text-align: center;
	}

	.cat-name {
		flex: 1;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.cat-count {
		font-size: 0.55rem;
		padding: 0.1rem 0.3rem;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 4px;
		color: #666;
	}

	.category-item.active .cat-count {
		background: rgba(0, 255, 136, 0.2);
		color: #00ff88;
	}

	.command-results {
		flex: 1;
		overflow-y: auto;
		padding: 0.75rem;
	}

	.welcome-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		text-align: center;
		color: #555;
	}

	.welcome-icon {
		font-size: 3rem;
		margin-bottom: 1rem;
		opacity: 0.5;
	}

	.welcome-state h4 {
		margin: 0 0 0.5rem;
		font-size: 1rem;
		color: #888;
	}

	.welcome-state p {
		margin: 0 0 1.5rem;
		font-size: 0.75rem;
	}

	.quick-tips {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		text-align: left;
	}

	.tip {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.7rem;
		color: #666;
	}

	.tip-icon {
		font-size: 0.9rem;
	}

	.no-results {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		text-align: center;
		color: #555;
	}

	.no-results-icon {
		font-size: 2rem;
		margin-bottom: 0.75rem;
		opacity: 0.5;
	}

	.no-results p {
		margin: 0 0 1rem;
		font-size: 0.8rem;
	}

	.clear-search {
		padding: 0.4rem 0.8rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 4px;
		color: #00ff88;
		font-family: inherit;
		font-size: 0.7rem;
		cursor: pointer;
		transition: all 0.2s;
	}

	.clear-search:hover {
		background: rgba(0, 255, 136, 0.2);
	}

	.results-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.75rem;
		padding-bottom: 0.5rem;
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
	}

	.results-count {
		font-size: 0.7rem;
		color: #888;
	}

	.results-category {
		font-size: 0.7rem;
		color: #00ff88;
	}

	.result-group {
		margin-bottom: 1rem;
	}

	.group-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.4rem 0;
		margin-bottom: 0.5rem;
		border-bottom: 1px dashed rgba(0, 255, 136, 0.15);
	}

	.group-icon {
		font-size: 0.9rem;
	}

	.group-name {
		flex: 1;
		font-size: 0.75rem;
		font-weight: 600;
		color: #00d4ff;
	}

	.group-count {
		font-size: 0.6rem;
		padding: 0.1rem 0.3rem;
		background: rgba(0, 212, 255, 0.15);
		border-radius: 4px;
		color: #00d4ff;
	}

	.command-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.command-item {
		padding: 0.6rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 6px;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.command-item:hover {
		background: rgba(0, 255, 136, 0.05);
		border-color: rgba(0, 255, 136, 0.2);
	}

	.cmd-main {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.3rem;
	}

	.cmd-mode {
		font-size: 0.7rem;
		font-weight: 700;
		color: #00d4ff;
		opacity: 0.7;
	}

	.cmd-text {
		flex: 1;
		font-size: 0.75rem;
		color: #00ff88;
		word-break: break-all;
	}

	.copied-badge {
		font-size: 0.6rem;
		padding: 0.15rem 0.4rem;
		background: #00ff88;
		border-radius: 4px;
		color: #000;
		font-weight: 600;
	}

	.cmd-meta {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.3rem;
	}

	.cmd-desc {
		flex: 1;
		font-size: 0.65rem;
		color: #888;
	}

	.cmd-risk {
		font-size: 0.55rem;
		font-weight: 600;
		text-transform: uppercase;
	}

	.cmd-tags {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
	}

	.tag {
		font-size: 0.5rem;
		padding: 0.1rem 0.3rem;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 3px;
		color: #666;
	}

	.library-footer {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1rem;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.3);
		border-top: 1px solid rgba(0, 255, 136, 0.1);
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.3rem;
		font-size: 0.55rem;
		color: #666;
	}

	.mode-badge {
		width: 1rem;
		height: 1rem;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 212, 255, 0.15);
		border-radius: 3px;
		color: #00d4ff;
		font-size: 0.6rem;
		font-weight: 700;
	}

	/* Scrollbar styling */
	.category-list::-webkit-scrollbar,
	.command-results::-webkit-scrollbar {
		width: 6px;
	}

	.category-list::-webkit-scrollbar-track,
	.command-results::-webkit-scrollbar-track {
		background: transparent;
	}

	.category-list::-webkit-scrollbar-thumb,
	.command-results::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.2);
		border-radius: 3px;
	}

	.category-list::-webkit-scrollbar-thumb:hover,
	.command-results::-webkit-scrollbar-thumb:hover {
		background: rgba(0, 255, 136, 0.4);
	}
</style>
