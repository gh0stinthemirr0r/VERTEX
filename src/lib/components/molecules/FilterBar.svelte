<script lang="ts">
	import { Search, Filter, X, SlidersHorizontal, ChevronDown } from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';

	interface FilterOption {
		value: string;
		label: string;
	}

	interface FilterConfig {
		id: string;
		label: string;
		options: FilterOption[];
		value: string;
	}

	interface Props {
		searchQuery?: string;
		searchPlaceholder?: string;
		filters?: FilterConfig[];
		variant?: 'default' | 'compact' | 'expanded';
		showFilterIcon?: boolean;
		onSearchChange?: (query: string) => void;
		onFilterChange?: (filterId: string, value: string) => void;
		onClear?: () => void;
	}

	let {
		searchQuery = '',
		searchPlaceholder = 'Search...',
		filters = [],
		variant = 'default',
		showFilterIcon = true,
		onSearchChange,
		onFilterChange,
		onClear
	}: Props = $props();

	let localQuery = $state(searchQuery);
	let isFocused = $state(false);

	const hasActiveFilters = $derived(
		localQuery.length > 0 || filters.some(f => f.value !== 'all')
	);

	const activeFilterCount = $derived(
		filters.filter(f => f.value !== 'all').length + (localQuery.length > 0 ? 1 : 0)
	);

	function handleSearch(e: Event) {
		const target = e.target as HTMLInputElement;
		localQuery = target.value;
		onSearchChange?.(localQuery);
	}

	function handleFilterChange(filterId: string, e: Event) {
		const target = e.target as HTMLSelectElement;
		onFilterChange?.(filterId, target.value);
	}

	function clearAll() {
		localQuery = '';
		onClear?.();
	}

	function clearSearch() {
		localQuery = '';
		onSearchChange?.('');
	}
</script>

<div class="filter-bar filter-bar--{variant}" class:has-active={hasActiveFilters}>
	<!-- Search Section -->
	<div class="search-section" class:focused={isFocused}>
		<div class="search-icon-wrapper">
			<Search size={18} strokeWidth={1.5} />
		</div>
		<input
			type="text"
			value={localQuery}
			placeholder={searchPlaceholder}
			oninput={handleSearch}
			onfocus={() => isFocused = true}
			onblur={() => isFocused = false}
			class="search-input"
		/>
		{#if localQuery.length > 0}
			<button class="clear-search" onclick={clearSearch} aria-label="Clear search">
				<X size={14} />
			</button>
		{/if}
		<div class="search-glow"></div>
	</div>

	<!-- Filters Section -->
	{#if filters.length > 0}
		<div class="filters-section">
			{#if showFilterIcon}
				<div class="filter-icon-wrapper">
					<SlidersHorizontal size={16} strokeWidth={1.5} />
					{#if activeFilterCount > 0}
						<span class="filter-badge">{activeFilterCount}</span>
					{/if}
				</div>
			{/if}

			<div class="filters-list">
				{#each filters as filter, i}
					<div class="filter-group" style="animation-delay: {i * 50}ms">
						<label for={filter.id} class="filter-label">{filter.label}</label>
						<div class="select-wrapper" class:active={filter.value !== 'all'}>
							<select
								id={filter.id}
								value={filter.value}
								onchange={(e) => handleFilterChange(filter.id, e)}
							>
								{#each filter.options as option}
									<option value={option.value}>{option.label}</option>
								{/each}
							</select>
							<ChevronDown size={14} class="select-arrow" />
							<div class="select-glow"></div>
						</div>
					</div>
				{/each}
			</div>
		</div>
	{/if}

	<!-- Clear All Button -->
	{#if hasActiveFilters}
		<div class="clear-section">
			<NeonButton variant="ghost" size="sm" onclick={clearAll}>
				<X size={14} />
				Clear All
			</NeonButton>
		</div>
	{/if}

	<!-- Accent Lines -->
	<div class="accent-line accent-line--top"></div>
	<div class="accent-line accent-line--bottom"></div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.filter-bar {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4, 1rem);
		padding: var(--space-3, 0.75rem) var(--space-4, 1rem);
		background: rgba(10, 15, 30, 0.8);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: var(--radius-xl, 1rem);
		backdrop-filter: blur(12px);
		-webkit-backdrop-filter: blur(12px);
		overflow: hidden;
		transition: all 0.3s ease;
	}

	.filter-bar:hover {
		border-color: rgba(0, 245, 255, 0.15);
	}

	.filter-bar.has-active {
		border-color: rgba(0, 245, 255, 0.2);
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.08);
	}

	/* Variants */
	.filter-bar--compact {
		padding: var(--space-2, 0.5rem) var(--space-3, 0.75rem);
		gap: var(--space-3, 0.75rem);
	}

	.filter-bar--expanded {
		flex-wrap: wrap;
		padding: var(--space-4, 1rem);
	}

	/* Accent Lines */
	.accent-line {
		position: absolute;
		left: 0;
		right: 0;
		height: 1px;
		pointer-events: none;
	}

	.accent-line--top {
		top: 0;
		background: linear-gradient(90deg, 
			transparent 0%, 
			rgba(0, 245, 255, 0.3) 20%, 
			rgba(191, 0, 255, 0.3) 80%, 
			transparent 100%
		);
	}

	.accent-line--bottom {
		bottom: 0;
		background: linear-gradient(90deg, 
			transparent 0%, 
			rgba(0, 245, 255, 0.1) 50%, 
			transparent 100%
		);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Search Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.search-section {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-2, 0.5rem);
		flex: 1;
		max-width: 320px;
		padding: var(--space-2, 0.5rem) var(--space-3, 0.75rem);
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: var(--radius-lg, 0.5rem);
		transition: all 0.2s ease;
	}

	.search-section:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: rgba(255, 255, 255, 0.12);
	}

	.search-section.focused {
		border-color: var(--neon-cyan, #00f5ff);
		background: rgba(0, 245, 255, 0.03);
	}

	.search-section.focused .search-glow {
		opacity: 1;
	}

	.search-icon-wrapper {
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--text-tertiary, #64748b);
		transition: color 0.2s ease;
	}

	.search-section.focused .search-icon-wrapper {
		color: var(--neon-cyan, #00f5ff);
	}

	.search-input {
		flex: 1;
		min-width: 0;
		background: transparent;
		border: none;
		color: var(--text-primary, #f1f5f9);
		font-size: var(--text-sm, 0.875rem);
		font-family: inherit;
	}

	.search-input:focus {
		outline: none;
	}

	.search-input::placeholder {
		color: var(--text-tertiary, #64748b);
	}

	.clear-search {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		background: rgba(255, 255, 255, 0.05);
		border: none;
		border-radius: var(--radius-sm, 0.25rem);
		color: var(--text-tertiary, #64748b);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.clear-search:hover {
		background: rgba(255, 51, 102, 0.15);
		color: #ff3366;
	}

	.search-glow {
		position: absolute;
		inset: -1px;
		background: var(--neon-cyan, #00f5ff);
		border-radius: inherit;
		filter: blur(8px);
		opacity: 0;
		transition: opacity 0.2s ease;
		z-index: -1;
		pointer-events: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Filters Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.filters-section {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
		padding-left: var(--space-4, 1rem);
		border-left: 1px solid rgba(255, 255, 255, 0.08);
	}

	.filter-icon-wrapper {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: rgba(255, 255, 255, 0.03);
		border-radius: var(--radius-md, 0.375rem);
		color: var(--text-tertiary, #64748b);
	}

	.filter-badge {
		position: absolute;
		top: -4px;
		right: -4px;
		display: flex;
		align-items: center;
		justify-content: center;
		min-width: 16px;
		height: 16px;
		padding: 0 4px;
		background: var(--neon-cyan, #00f5ff);
		border-radius: var(--radius-full, 9999px);
		font-size: 0.625rem;
		font-weight: 700;
		color: var(--bg-primary, #0a0e1a);
	}

	.filters-list {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
	}

	.filter-group {
		display: flex;
		align-items: center;
		gap: var(--space-2, 0.5rem);
		opacity: 0;
		animation: filterIn 0.3s ease forwards;
	}

	@keyframes filterIn {
		from { opacity: 0; transform: translateX(-8px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.filter-label {
		font-size: var(--text-xs, 0.75rem);
		font-weight: 500;
		color: var(--text-tertiary, #64748b);
		white-space: nowrap;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.select-wrapper {
		position: relative;
		display: flex;
		align-items: center;
	}

	.select-wrapper select {
		appearance: none;
		padding: var(--space-1, 0.25rem) var(--space-6, 1.5rem) var(--space-1, 0.25rem) var(--space-3, 0.75rem);
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-md, 0.375rem);
		color: var(--text-primary, #f1f5f9);
		font-size: var(--text-sm, 0.875rem);
		font-family: inherit;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.select-wrapper select:hover {
		border-color: rgba(255, 255, 255, 0.2);
	}

	.select-wrapper select:focus {
		outline: none;
		border-color: var(--neon-cyan, #00f5ff);
	}

	.select-wrapper select:focus ~ .select-glow {
		opacity: 1;
	}

	.select-wrapper.active select {
		border-color: var(--neon-cyan, #00f5ff);
		background: rgba(0, 245, 255, 0.05);
	}

	.select-wrapper :global(.select-arrow) {
		position: absolute;
		right: 8px;
		color: var(--text-tertiary, #64748b);
		pointer-events: none;
		transition: transform 0.2s ease;
	}

	.select-wrapper select:focus ~ :global(.select-arrow) {
		color: var(--neon-cyan, #00f5ff);
	}

	.select-glow {
		position: absolute;
		inset: -1px;
		background: var(--neon-cyan, #00f5ff);
		border-radius: inherit;
		filter: blur(6px);
		opacity: 0;
		transition: opacity 0.2s ease;
		z-index: -1;
		pointer-events: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Clear Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.clear-section {
		margin-left: auto;
		padding-left: var(--space-3, 0.75rem);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 900px) {
		.filter-bar {
			flex-wrap: wrap;
		}

		.search-section {
			max-width: none;
			order: 1;
		}

		.filters-section {
			order: 3;
			width: 100%;
			padding-left: 0;
			padding-top: var(--space-3, 0.75rem);
			margin-top: var(--space-3, 0.75rem);
			border-left: none;
			border-top: 1px solid rgba(255, 255, 255, 0.08);
		}

		.filters-list {
			flex-wrap: wrap;
		}

		.clear-section {
			order: 2;
			margin-left: auto;
		}
	}

	@media (max-width: 600px) {
		.filter-label {
			display: none;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.filter-bar,
		.search-section,
		.select-wrapper select,
		.filter-group {
			animation: none;
			transition: none;
		}

		.filter-group {
			opacity: 1;
		}
	}
</style>