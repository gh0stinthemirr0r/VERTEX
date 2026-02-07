<script lang="ts">
	/**
	 * W4 · Impact & Exposure — what can reach what, and what breaks if this changes.
	 *
	 * Absorbs Blast Radius, Specter (object search), and the PA half of Access
	 * Auditor (docs/07-pa-suite-consolidation.md W4).
	 *
	 * These belong together because they answer the same question from different
	 * directions. Specter finds every rule referencing an object; Blast Radius
	 * traces how far traffic could travel from a zone; Unused Objects shows what
	 * can be removed without impact. Deleting an address object is safe or
	 * catastrophic depending on all three, and previously that meant three tools.
	 *
	 * Blast Radius is backed by `blast_radius.rs` (2,401 LOC) including its MITRE
	 * ATT&CK technique mapping.
	 */
	import { onMount } from 'svelte';
	import {
		Crosshair,
		Telescope,
		ShieldQuestion,
		Trash,
		Search,
		AlertTriangle,
		ArrowRight
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('blast');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensError = $state<string | null>(null);
	let busy = $state(false);

	let deviceGroups = $state<string[]>([]);
	let deviceGroup = $state('');

	// Blast radius
	let blastZone = $state('');
	let blastResult = $state<any>(null);

	// Specter
	let objectQuery = $state('');
	let searchResults = $state<any[]>([]);
	let impactResult = $state<any>(null);
	let impactFor = $state('');

	// Unused
	let unusedObjects = $state<any>(null);

	const lenses: Lens[] = $derived([
		{ id: 'blast', label: 'Blast Radius', icon: Crosshair },
		{ id: 'search', label: 'Object Search', icon: Telescope, badge: searchResults.length || null },
		{ id: 'impact', label: 'Object Impact', icon: ShieldQuestion },
		{ id: 'unused', label: 'Unused Objects', icon: Trash }
	]);

	// ── Loading ──────────────────────────────────────────────────────────────

	async function loadContext() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();
			const dgs = (await apiClient.get<string[]>('/api/pa/device-groups')) ?? [];
			deviceGroups = ['Shared', ...dgs.filter((d) => d !== 'Shared')];
			if (!deviceGroup) deviceGroup = deviceGroups[0] ?? 'Shared';
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	async function runBlastRadius() {
		busy = true;
		lensError = null;
		blastResult = null;
		try {
			blastResult = await apiClient.invoke('cntrl_analyze_blast_radius', {
				connectionId: $activeConnection?.id,
				deviceGroup,
				sourceZone: blastZone.trim() || undefined
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function searchObjects() {
		if (!objectQuery.trim()) return;
		busy = true;
		lensError = null;
		try {
			const res = await apiClient.invoke<any>('specter_search', {
				connectionId: $activeConnection?.id,
				deviceGroup,
				query: objectQuery.trim()
			});
			searchResults = Array.isArray(res) ? res : (res?.results ?? res?.objects ?? []);
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
			searchResults = [];
		} finally {
			busy = false;
		}
	}

	async function analyzeImpact(name: string) {
		impactFor = name;
		activeLens = 'impact';
		busy = true;
		lensError = null;
		impactResult = null;
		try {
			impactResult = await apiClient.invoke('specter_impact', {
				connectionId: $activeConnection?.id,
				deviceGroup,
				objectName: name
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function loadUnused() {
		busy = true;
		lensError = null;
		try {
			unusedObjects = await apiClient.invoke('specter_unused', {
				connectionId: $activeConnection?.id,
				deviceGroup
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	function onLensChange(id: string) {
		lensError = null;
		if (id === 'unused' && !unusedObjects) void loadUnused();
	}

	onMount(() => {
		void loadContext();
	});

	function count(v: unknown): number {
		return Array.isArray(v) ? v.length : 0;
	}

	function riskClass(r: unknown): string {
		const v = String(r ?? '').toLowerCase();
		if (v.includes('critical') || v.includes('high')) return 'bad';
		if (v.includes('medium')) return 'warn';
		return 'info';
	}

	const unusedList = $derived(
		Array.isArray(unusedObjects)
			? unusedObjects
			: (unusedObjects?.unused ?? unusedObjects?.objects ?? [])
	);
</script>

<WorkspaceShell
	title="Impact & Exposure"
	subtitle="Blast radius, object search, dependency impact, and unused objects"
	accent="var(--neon-magenta)"
	icon={Crosshair}
	{lenses}
	bind:activeLens
	{onLensChange}
	{loading}
	{error}
	onRefresh={loadContext}
>
	{#snippet toolbar()}
		<div class="toolbar">
			<label class="field">
				<span>Device Group</span>
				<select bind:value={deviceGroup}>
					{#each deviceGroups as dg (dg)}<option value={dg}>{dg}</option>{/each}
				</select>
			</label>
			{#if busy}<span class="muted">Analysing…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="notice error"><AlertTriangle size={15} /> {lensError}</div>
	{/if}

	<!-- ── Blast Radius ─────────────────────────────────────────────────── -->
	{#if activeLens === 'blast'}
		<p class="lens-intro">
			Traces how far traffic can travel from a zone by walking the permitted paths through the
			rulebase — multi-hop, not just directly adjacent zones — and maps the exposure to MITRE
			ATT&CK techniques.
		</p>

		<section class="panel">
			<h2>Analyse Exposure</h2>
			<div class="row">
				<label class="field">
					<span>Source zone</span>
					<input bind:value={blastZone} placeholder="untrust (blank = all zones)" />
				</label>
				<button class="primary" onclick={runBlastRadius} disabled={busy}>
					<Crosshair size={14} /> Analyse
				</button>
			</div>
		</section>

		{#if blastResult}
			<div class="stat-grid">
				<StatCard label="Reachable Zones" value={count(blastResult.reachable_zones)} color="cyan" />
				<StatCard label="Attack Paths" value={count(blastResult.attack_paths)} color="red" />
				<StatCard label="Risk Score" value={blastResult.risk_score ?? blastResult.total_risk ?? '—'} color="yellow" />
				<StatCard label="MITRE Techniques" value={count(blastResult.mitre_techniques)} color="violet" />
			</div>

			{#if blastResult.attack_paths?.length}
				<section class="panel">
					<h2>Attack Paths <span class="count">{blastResult.attack_paths.length}</span></h2>
					<ul class="paths">
						{#each blastResult.attack_paths.slice(0, 60) as p}
							<li class="path {riskClass(p.risk_level ?? p.severity)}">
								<div class="hops">
									{#each p.path ?? p.zones ?? [] as hop, i}
										<span class="hop">{hop}</span>
										{#if i < (p.path ?? p.zones ?? []).length - 1}<ArrowRight size={12} />{/if}
									{/each}
								</div>
								{#if p.rules?.length}
									<p class="via">via {p.rules.slice(0, 4).join(', ')}{p.rules.length > 4 ? '…' : ''}</p>
								{/if}
								{#if p.risk_score != null}<span class="score">risk {p.risk_score}</span>{/if}
							</li>
						{/each}
					</ul>
				</section>
			{/if}

			{#if blastResult.mitre_techniques?.length}
				<section class="panel">
					<h2>MITRE ATT&CK Techniques</h2>
					<div class="table-wrap">
						<table>
							<thead><tr><th>ID</th><th>Technique</th><th>Tactic</th></tr></thead>
							<tbody>
								{#each blastResult.mitre_techniques as t}
									<tr>
										<td class="mono">{t.id ?? t.technique_id ?? '—'}</td>
										<td>{t.name ?? t.technique ?? '—'}</td>
										<td>{t.tactic ?? '—'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</section>
			{/if}
		{/if}
	{/if}

	<!-- ── Object Search ────────────────────────────────────────────────── -->
	{#if activeLens === 'search'}
		<section class="panel">
			<h2>Find Objects</h2>
			<div class="row">
				<label class="field search">
					<Search size={14} />
					<input
						bind:value={objectQuery}
						placeholder="Address, service, group, tag or IP"
						onkeydown={(e) => e.key === 'Enter' && searchObjects()}
					/>
				</label>
				<button class="primary" onclick={searchObjects} disabled={busy || !objectQuery.trim()}>Search</button>
			</div>
		</section>

		{#if searchResults.length}
			<section class="panel">
				<h2>Results <span class="count">{searchResults.length}</span></h2>
				<div class="table-wrap">
					<table>
						<thead><tr><th>Name</th><th>Type</th><th>Value</th><th>Used By</th><th></th></tr></thead>
						<tbody>
							{#each searchResults.slice(0, 200) as o}
								<tr>
									<td>{o.name ?? o['@name'] ?? '—'}</td>
									<td><span class="tag">{o.type ?? o.object_type ?? '—'}</span></td>
									<td class="mono">{o.value ?? o.address ?? '—'}</td>
									<td>{o.reference_count ?? (count(o.references) || '—')}</td>
									<td>
										<button class="link" onclick={() => analyzeImpact(o.name ?? o['@name'])}>
											Impact <ArrowRight size={12} />
										</button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
		{/if}
	{/if}

	<!-- ── Object Impact ────────────────────────────────────────────────── -->
	{#if activeLens === 'impact'}
		<p class="lens-intro">
			Every rule, group, and policy that references an object — what would break if it changed or
			were deleted.
		</p>

		{#if impactFor}
			<section class="panel">
				<h2>Impact of <code>{impactFor}</code></h2>
				{#if impactResult}
					<div class="stat-grid">
						<StatCard label="Referencing Rules" value={count(impactResult.rules)} color="cyan" />
						<StatCard label="Parent Groups" value={count(impactResult.groups)} color="violet" />
						<StatCard label="Total References" value={impactResult.reference_count ?? count(impactResult.references)} color="yellow" />
						<StatCard
							label="Safe to Delete"
							value={impactResult.safe_to_delete ? 'Yes' : 'No'}
							color={impactResult.safe_to_delete ? 'green' : 'red'}
						/>
					</div>

					{#each [['Referencing Rules', impactResult.rules], ['Parent Groups', impactResult.groups]] as [heading, rows]}
						{#if rows?.length}
							<h3>{heading}</h3>
							<div class="table-wrap">
								<table>
									<tbody>
										{#each rows.slice(0, 150) as r}
											<tr>
												<td>{typeof r === 'string' ? r : (r.name ?? r.rule_name ?? '—')}</td>
												{#if typeof r !== 'string' && r.action}<td><span class="tag">{r.action}</span></td>{/if}
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					{/each}
				{:else if !busy}
					<p class="muted">No impact data returned.</p>
				{/if}
			</section>
		{:else}
			<p class="muted">Select an object from the Object Search lens to analyse its impact.</p>
		{/if}
	{/if}

	<!-- ── Unused Objects ───────────────────────────────────────────────── -->
	{#if activeLens === 'unused'}
		<p class="lens-intro">
			Objects with no references anywhere in the rulebase. Safe removal candidates — but confirm
			with Object Impact first, since references from other device groups may not be visible here.
		</p>
		<section class="panel">
			<h2>Unused Objects <span class="count">{unusedList.length}</span></h2>
			{#if unusedList.length}
				<div class="table-wrap">
					<table>
						<thead><tr><th>Name</th><th>Type</th><th>Value</th><th></th></tr></thead>
						<tbody>
							{#each unusedList.slice(0, 300) as o}
								<tr>
									<td>{o.name ?? o['@name'] ?? '—'}</td>
									<td><span class="tag">{o.type ?? o.object_type ?? '—'}</span></td>
									<td class="mono">{o.value ?? o.address ?? '—'}</td>
									<td>
										<button class="link" onclick={() => analyzeImpact(o.name ?? o['@name'])}>Verify</button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else if !busy}
				<p class="muted">No unused objects found.</p>
			{/if}
		</section>
	{/if}
</WorkspaceShell>

<style>
	.toolbar,
	.row {
		display: flex;
		align-items: center;
		gap: 0.85rem;
		flex-wrap: wrap;
	}
	.field {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.85rem;
		color: rgba(226, 232, 240, 0.7);
	}
	.field select,
	.field input {
		padding: 0.4rem 0.7rem;
		border-radius: 8px;
		color: #e2e8f0;
		background: var(--glass-bg);
		border: 1px solid var(--glass-border);
		font-size: 0.85rem;
	}
	.field.search {
		flex: 1;
		min-width: 240px;
	}
	.field.search input {
		flex: 1;
	}
	.muted {
		font-size: 0.8rem;
		color: rgba(226, 232, 240, 0.5);
	}
	.lens-intro {
		margin: 0 0 1rem;
		max-width: 76ch;
		font-size: 0.85rem;
		color: rgba(226, 232, 240, 0.65);
	}

	button {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.45rem 0.9rem;
		border-radius: 9px;
		cursor: pointer;
		font-size: 0.85rem;
		color: #cbd5e1;
		background: rgba(148, 163, 184, 0.08);
		border: 1px solid var(--glass-border);
		transition: all 0.18s var(--ease-racing);
	}
	button.primary {
		color: var(--neon-magenta);
		border-color: color-mix(in srgb, var(--neon-magenta) 45%, transparent);
	}
	button:hover:not(:disabled) {
		color: #fff;
	}
	button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
	button.link {
		padding: 0.2rem 0.5rem;
		font-size: 0.76rem;
		background: transparent;
		border-color: transparent;
		color: var(--neon-magenta);
	}

	.notice {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding: 0.6rem 0.9rem;
		border-radius: 9px;
		font-size: 0.84rem;
	}
	.notice.error {
		color: #fca5a5;
		background: rgba(239, 68, 68, 0.08);
		border: 1px solid rgba(239, 68, 68, 0.25);
	}

	.stat-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
		gap: 0.9rem;
		margin-bottom: 1.5rem;
	}
	.panel {
		margin-bottom: 1.75rem;
		padding: 1.25rem;
		border-radius: 14px;
		background: var(--glass-bg);
		border: 1px solid var(--glass-border);
		backdrop-filter: blur(var(--glass-blur));
	}
	.panel h2 {
		margin: 0 0 1rem;
		font-size: 1rem;
		font-weight: 600;
		color: #e2e8f0;
	}
	.panel h2 code {
		padding: 0.1rem 0.4rem;
		border-radius: 5px;
		font-size: 0.9rem;
		color: var(--neon-magenta);
		background: rgba(255, 0, 170, 0.1);
	}
	.panel h3 {
		margin: 1.2rem 0 0.6rem;
		font-size: 0.85rem;
		font-weight: 600;
		color: rgba(226, 232, 240, 0.75);
	}
	.count {
		font-size: 0.8rem;
		font-weight: 500;
		color: rgba(226, 232, 240, 0.5);
	}

	.table-wrap {
		overflow-x: auto;
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 0.83rem;
	}
	th {
		text-align: left;
		padding: 0.5rem 0.7rem;
		font-weight: 500;
		white-space: nowrap;
		color: rgba(226, 232, 240, 0.55);
		border-bottom: 1px solid var(--glass-border);
	}
	td {
		padding: 0.45rem 0.7rem;
		color: #cbd5e1;
		border-bottom: 1px solid rgba(148, 163, 184, 0.07);
	}
	.mono {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, monospace;
		font-size: 0.78rem;
	}
	.tag {
		padding: 0.1rem 0.45rem;
		border-radius: 5px;
		font-size: 0.73rem;
		color: #a5b4fc;
		background: rgba(99, 102, 241, 0.12);
	}

	.paths {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	.path {
		position: relative;
		padding: 0.75rem 0.9rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border-left: 2px solid rgba(148, 163, 184, 0.3);
	}
	.path.bad {
		border-left-color: #ff3366;
	}
	.path.warn {
		border-left-color: #ffaa00;
	}
	.hops {
		display: flex;
		align-items: center;
		gap: 0.4rem;
		flex-wrap: wrap;
	}
	.hop {
		padding: 0.15rem 0.55rem;
		border-radius: 6px;
		font-size: 0.8rem;
		color: #e2e8f0;
		background: rgba(148, 163, 184, 0.12);
	}
	.via {
		margin: 0.4rem 0 0;
		font-size: 0.78rem;
		color: rgba(226, 232, 240, 0.55);
	}
	.score {
		position: absolute;
		top: 0.75rem;
		right: 0.9rem;
		font-size: 0.75rem;
		color: rgba(226, 232, 240, 0.5);
	}
</style>
