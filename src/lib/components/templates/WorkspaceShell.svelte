<script lang="ts">
	/**
	 * WorkspaceShell — the common frame for every consolidated PA workspace.
	 *
	 * The PA suite collapses ~31 CNTRL tools into 9 workspaces (see
	 * docs/07-pa-suite-consolidation.md). Each workspace owns one PAN-OS domain
	 * and presents several *lenses* over the same loaded data — Policy
	 * Intelligence, for example, shows Browse / Density / Hygiene / Hit Analysis
	 * / Shadowing / Governance without refetching the rulebase between them.
	 *
	 * This shell supplies everything those workspaces share: the header, lens
	 * tabs, connection context, refresh/export actions, and — importantly —
	 * a single consistent treatment of loading, empty, and error states. Before
	 * this, every tool rendered its own, which is a large part of why the suite
	 * felt like separate applications stitched together.
	 *
	 * Lens switching is deliberately state-only: it never navigates, so scroll
	 * position, filters, and loaded data survive the switch.
	 */
	import type { Snippet } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import { RefreshCw, AlertTriangle, Inbox } from 'lucide-svelte';
	import type { Lens } from './workspace-types';

	interface Props {
		title: string;
		subtitle?: string;
		/** Accent colour for this workspace; defaults to the VERTEX cyan. */
		accent?: string;
		icon?: any;
		lenses?: Lens[];
		activeLens?: string;
		onLensChange?: (id: string) => void;
		/** True while the workspace's primary data load is in flight. */
		loading?: boolean;
		/** Message shown in the error state; null when healthy. */
		error?: string | null;
		/** True when the load succeeded but returned nothing. */
		empty?: boolean;
		emptyMessage?: string;
		onRefresh?: () => void;
		/** Right-aligned header slot for workspace-specific controls. */
		actions?: Snippet;
		/** Optional bar under the header — filters, search, device selector. */
		toolbar?: Snippet;
		children: Snippet;
	}

	let {
		title,
		subtitle = '',
		accent = 'var(--neon-cyan-pure)',
		icon,
		lenses = [],
		activeLens = $bindable(''),
		onLensChange,
		loading = false,
		error = null,
		empty = false,
		emptyMessage = 'No data for the current selection.',
		onRefresh,
		actions,
		toolbar,
		children
	}: Props = $props();

	const Icon = $derived(icon);

	// Default to the first enabled lens when none was supplied.
	$effect(() => {
		if (!activeLens && lenses.length > 0) {
			const first = lenses.find((l) => !l.disabled);
			if (first) activeLens = first.id;
		}
	});

	function selectLens(lens: Lens) {
		if (lens.disabled || lens.id === activeLens) return;
		activeLens = lens.id;
		onLensChange?.(lens.id);
	}

	/**
	 * Roving-tabindex keyboard nav across the lens tabs, per the WAI-ARIA
	 * tabs pattern. Disabled lenses are skipped rather than focused.
	 */
	function onTabKeydown(e: KeyboardEvent, index: number) {
		const enabled = lenses.filter((l) => !l.disabled);
		if (enabled.length === 0) return;

		// `findIndex` returns -1 when the focused tab is itself disabled; treat
		// that as "before the first", so ArrowRight lands on index 0.
		const pos = enabled.findIndex((l) => l === lenses[index]);
		let target: Lens | undefined;

		if (e.key === 'ArrowRight') {
			target = enabled[(pos + 1) % enabled.length];
		} else if (e.key === 'ArrowLeft') {
			target = enabled[(pos - 1 + enabled.length) % enabled.length];
		} else if (e.key === 'Home') {
			target = enabled[0];
		} else if (e.key === 'End') {
			target = enabled[enabled.length - 1];
		} else {
			return;
		}

		if (!target) return;
		e.preventDefault();
		selectLens(target);
		document.getElementById(`lens-tab-${target.id}`)?.focus();
	}

	// Only one of these renders at a time; error takes precedence over empty.
	const showError = $derived(!loading && error !== null);
	const showEmpty = $derived(!loading && !showError && empty);
	const showContent = $derived(!loading && !showError && !showEmpty);
</script>

<div class="workspace" style="--ws-accent: {accent}">
	<header class="ws-header">
		<div class="ws-title-block">
			{#if Icon}
				<div class="ws-icon" aria-hidden="true">
					<Icon size={26} strokeWidth={1.5} />
				</div>
			{/if}
			<div>
				<h1 class="ws-title">{title}</h1>
				{#if subtitle}<p class="ws-subtitle">{subtitle}</p>{/if}
			</div>
		</div>

		<div class="ws-actions">
			{#if actions}{@render actions()}{/if}
			{#if onRefresh}
				<button
					class="ws-refresh"
					onclick={onRefresh}
					disabled={loading}
					aria-label="Refresh workspace data"
					title="Refresh"
				>
					<RefreshCw size={16} class={loading ? 'spinning' : ''} />
				</button>
			{/if}
		</div>
	</header>

	{#if lenses.length > 0}
		<div class="ws-lenses" role="tablist" aria-label="{title} views">
			{#each lenses as lens, i (lens.id)}
				{@const LensIcon = lens.icon}
				<button
					id="lens-tab-{lens.id}"
					class="ws-lens"
					class:active={activeLens === lens.id}
					role="tab"
					aria-selected={activeLens === lens.id}
					aria-controls="lens-panel"
					tabindex={activeLens === lens.id ? 0 : -1}
					disabled={lens.disabled}
					title={lens.disabled ? lens.disabledReason : undefined}
					onclick={() => selectLens(lens)}
					onkeydown={(e) => onTabKeydown(e, i)}
				>
					{#if LensIcon}<LensIcon size={15} strokeWidth={1.75} />{/if}
					<span>{lens.label}</span>
					{#if lens.badge != null && lens.badge > 0}
						<span class="ws-badge">{lens.badge > 99 ? '99+' : lens.badge}</span>
					{/if}
				</button>
			{/each}
		</div>
	{/if}

	{#if toolbar}
		<div class="ws-toolbar">{@render toolbar()}</div>
	{/if}

	<div class="ws-body" id="lens-panel" role="tabpanel" tabindex="-1">
		{#if loading}
			<div class="ws-state" in:fade={{ duration: 150 }}>
				<div class="ws-spinner" aria-hidden="true"></div>
				<p>Loading…</p>
			</div>
		{:else if showError}
			<div class="ws-state ws-state-error" in:fly={{ y: 8, duration: 200, easing: cubicOut }}>
				<AlertTriangle size={30} strokeWidth={1.5} />
				<p class="ws-state-title">Could not load this workspace</p>
				<p class="ws-state-detail">{error}</p>
				{#if onRefresh}
					<button class="ws-retry" onclick={onRefresh}>Retry</button>
				{/if}
			</div>
		{:else if showEmpty}
			<div class="ws-state" in:fade={{ duration: 150 }}>
				<Inbox size={30} strokeWidth={1.5} />
				<p class="ws-state-detail">{emptyMessage}</p>
			</div>
		{/if}

		{#if showContent}
			<div in:fade={{ duration: 180 }}>{@render children()}</div>
		{/if}
	</div>
</div>

<style>
	.workspace {
		display: flex;
		flex-direction: column;
		min-height: 100%;
		gap: 0;
	}

	/* ── Header ─────────────────────────────────────────────────────── */
	.ws-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1.5rem;
		padding: 1.5rem 2rem 1.25rem;
		flex-wrap: wrap;
	}

	.ws-title-block {
		display: flex;
		align-items: center;
		gap: 1rem;
		min-width: 0;
	}

	.ws-icon {
		display: grid;
		place-items: center;
		width: 48px;
		height: 48px;
		flex-shrink: 0;
		border-radius: 14px;
		color: var(--ws-accent);
		background: color-mix(in srgb, var(--ws-accent) 12%, transparent);
		border: 1px solid color-mix(in srgb, var(--ws-accent) 30%, transparent);
		box-shadow: var(--glow-soft) color-mix(in srgb, var(--ws-accent) 40%, transparent);
	}

	.ws-title {
		margin: 0;
		font-size: 1.5rem;
		font-weight: 600;
		letter-spacing: 0.02em;
		color: #f1f5f9;
	}

	.ws-subtitle {
		margin: 0.2rem 0 0;
		font-size: 0.875rem;
		color: rgba(226, 232, 240, 0.62);
	}

	.ws-actions {
		display: flex;
		align-items: center;
		gap: 0.6rem;
	}

	.ws-refresh {
		display: grid;
		place-items: center;
		width: 38px;
		height: 38px;
		border-radius: 10px;
		cursor: pointer;
		color: var(--ws-accent);
		background: var(--glass-bg);
		border: 1px solid var(--glass-border);
		backdrop-filter: blur(var(--glass-blur));
		transition: all 0.2s var(--ease-racing);
	}
	.ws-refresh:hover:not(:disabled) {
		border-color: color-mix(in srgb, var(--ws-accent) 55%, transparent);
		box-shadow: var(--glow-medium) color-mix(in srgb, var(--ws-accent) 35%, transparent);
	}
	.ws-refresh:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	/* ── Lens tabs ──────────────────────────────────────────────────── */
	.ws-lenses {
		display: flex;
		gap: 0.4rem;
		padding: 0 2rem;
		overflow-x: auto;
		scrollbar-width: thin;
		border-bottom: 1px solid var(--glass-border);
	}

	.ws-lens {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.7rem 1.05rem;
		white-space: nowrap;
		cursor: pointer;
		font-size: 0.875rem;
		font-weight: 500;
		color: rgba(226, 232, 240, 0.6);
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		transition: color 0.18s var(--ease-racing), border-color 0.18s var(--ease-racing);
	}
	.ws-lens:hover:not(:disabled) {
		color: #e2e8f0;
	}
	.ws-lens.active {
		color: var(--ws-accent);
		border-bottom-color: var(--ws-accent);
		text-shadow: var(--glow-soft) color-mix(in srgb, var(--ws-accent) 55%, transparent);
	}
	.ws-lens:disabled {
		opacity: 0.35;
		cursor: not-allowed;
	}
	.ws-lens:focus-visible {
		outline: 2px solid var(--ws-accent);
		outline-offset: -2px;
		border-radius: 6px 6px 0 0;
	}

	.ws-badge {
		min-width: 1.15rem;
		padding: 0.05rem 0.35rem;
		border-radius: 999px;
		font-size: 0.7rem;
		font-weight: 600;
		text-align: center;
		color: #0f172a;
		background: var(--ws-accent);
	}

	/* ── Toolbar + body ─────────────────────────────────────────────── */
	.ws-toolbar {
		padding: 0.9rem 2rem;
		border-bottom: 1px solid var(--glass-border);
	}

	.ws-body {
		flex: 1;
		padding: 1.5rem 2rem 2.5rem;
		min-width: 0;
	}

	/* ── Shared states ──────────────────────────────────────────────── */
	.ws-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		min-height: 260px;
		text-align: center;
		color: rgba(226, 232, 240, 0.55);
	}

	.ws-state-error {
		color: #fca5a5;
	}

	.ws-state-title {
		margin: 0;
		font-size: 1rem;
		font-weight: 600;
		color: #f1f5f9;
	}

	.ws-state-detail {
		margin: 0;
		max-width: 46ch;
		font-size: 0.875rem;
		line-height: 1.5;
	}

	.ws-retry {
		margin-top: 0.5rem;
		padding: 0.5rem 1.2rem;
		border-radius: 9px;
		cursor: pointer;
		font-size: 0.85rem;
		color: var(--ws-accent);
		background: var(--glass-bg);
		border: 1px solid color-mix(in srgb, var(--ws-accent) 40%, transparent);
		transition: all 0.2s var(--ease-racing);
	}
	.ws-retry:hover {
		box-shadow: var(--glow-medium) color-mix(in srgb, var(--ws-accent) 35%, transparent);
	}

	.ws-spinner {
		width: 34px;
		height: 34px;
		border-radius: 50%;
		border: 2px solid color-mix(in srgb, var(--ws-accent) 22%, transparent);
		border-top-color: var(--ws-accent);
		animation: ws-spin 0.85s linear infinite;
	}

	@keyframes ws-spin {
		to {
			transform: rotate(360deg);
		}
	}

	:global(.spinning) {
		animation: ws-spin 0.85s linear infinite;
	}

	/* Motion is decorative here — the states are all conveyed by text too. */
	@media (prefers-reduced-motion: reduce) {
		.ws-spinner,
		:global(.spinning) {
			animation: none;
		}
		.ws-lens,
		.ws-refresh,
		.ws-retry {
			transition: none;
		}
	}

	@media (max-width: 720px) {
		.ws-header {
			padding: 1.1rem 1.1rem 1rem;
		}
		.ws-lenses,
		.ws-toolbar {
			padding-inline: 1.1rem;
		}
		.ws-body {
			padding: 1.1rem 1.1rem 2rem;
		}
	}
</style>
