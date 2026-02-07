<script lang="ts">
	/**
	 * W2 · Policy Intelligence — the largest consolidation in the suite.
	 *
	 * Absorbs six standalone tools that all read the same security rulebase and
	 * present a different projection of it (docs/07-pa-suite-consolidation.md):
	 * Policy Browser, Policy Density, Policy Hygiene, Hitmap 360, Overlap
	 * Analysis, and Dominion.
	 *
	 * The point of merging them is context. Previously, going from "this rule is
	 * never hit" to "is it shadowed?" to "what governs it?" meant three
	 * navigations and three refetches of an identical rulebase. Here the rules
	 * load once and every lens projects that same array; only the analyses that
	 * genuinely need extra backend work are fetched, and then cached.
	 */
	import { onMount } from 'svelte';
	import {
		ShieldCheck,
		FileText,
		BarChart3,
		Sparkles,
		Layers,
		Landmark,
		Search,
		AlertTriangle,
		Flame,
		Snowflake
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('browse');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensLoading = $state(false);
	let lensError = $state<string | null>(null);

	let deviceGroups = $state<string[]>([]);
	let deviceGroup = $state('');
	let search = $state('');

	/** The shared rulebase — loaded once, projected by every lens. */
	let rules = $state<any[]>([]);

	// Per-lens analyses, cached by device group.
	let hygiene = $state<Record<string, any>>({});
	let density = $state<Record<string, any>>({});
	let hitmap = $state<Record<string, any>>({});
	let overlap = $state<Record<string, any>>({});
	let dominion = $state<Record<string, any>>({});

	const filteredRules = $derived(
		search.trim() === ''
			? rules
			: rules.filter((r) => JSON.stringify(r).toLowerCase().includes(search.toLowerCase()))
	);

	const hygieneFindings = $derived(() => {
		const h = hygiene[deviceGroup];
		if (!h?.summary) return null;
		return h.summary.total_findings ?? h.summary.total_issues ?? null;
	});

	const lenses: Lens[] = $derived([
		{ id: 'browse', label: 'Browse', icon: FileText, badge: rules.length || null },
		{ id: 'hygiene', label: 'Hygiene', icon: ShieldCheck, badge: hygieneFindings() },
		{ id: 'hits', label: 'Hit Analysis', icon: Flame },
		{ id: 'overlap', label: 'Shadowing & Overlap', icon: Layers },
		{ id: 'density', label: 'Density', icon: BarChart3 },
		{ id: 'governance', label: 'Governance', icon: Landmark }
	]);

	// ── Loading ──────────────────────────────────────────────────────────────

	async function loadRulebase() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();

			if (deviceGroups.length === 0) {
				const dgs = (await apiClient.get<string[]>('/api/pa/device-groups')) ?? [];
				deviceGroups = ['Shared', ...dgs.filter((d) => d !== 'Shared')];
				if (!deviceGroup) deviceGroup = deviceGroups[0] ?? 'Shared';
			}

			rules =
				(await apiClient.invoke<any[]>('cntrl_get_security_rules', {
					connectionId: $activeConnection?.id,
					deviceGroup
				})) ?? [];
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	/**
	 * Analyses are fetched on first open of their lens and cached per device
	 * group. Hygiene in particular walks the whole rulebase with CIDR expansion,
	 * so it is not something to run on every page load.
	 */
	async function ensureLensData(lens: string) {
		if (!deviceGroup) return;
		const base = { connectionId: $activeConnection?.id, deviceGroup };
		lensError = null;
		try {
			lensLoading = true;
			if (lens === 'hygiene' && !hygiene[deviceGroup]) {
				hygiene[deviceGroup] = await apiClient.invoke('cntrl_hygiene_analysis', {
					...base,
					analysisTypes: ['all']
				});
			}
			if (lens === 'density' && !density[deviceGroup]) {
				density[deviceGroup] = await apiClient.invoke('cntrl_get_policy_density', base);
			}
			if (lens === 'hits' && !hitmap[deviceGroup]) {
				hitmap[deviceGroup] = await apiClient.invoke('cntrl_get_hitmap_analysis', base);
			}
			if (lens === 'overlap' && !overlap[deviceGroup]) {
				overlap[deviceGroup] = await apiClient.invoke('cntrl_analyze_overlap', base);
			}
			if (lens === 'governance' && !dominion[deviceGroup]) {
				dominion[deviceGroup] = await apiClient.invoke('cntrl_analyze_dominion', base);
			}
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			lensLoading = false;
		}
	}

	function onLensChange(id: string) {
		void ensureLensData(id);
	}

	async function onGroupChange() {
		await loadRulebase();
		await ensureLensData(activeLens);
	}

	onMount(() => {
		void loadRulebase();
	});

	// ── Helpers ──────────────────────────────────────────────────────────────
	function sev(s: string | undefined): string {
		const v = (s ?? '').toLowerCase();
		if (v === 'critical' || v === 'high') return 'bad';
		if (v === 'medium' || v === 'warning') return 'warn';
		return 'info';
	}

	function ruleField(r: any, key: string): string {
		const v = r?.[key];
		if (v == null) return '—';
		if (typeof v === 'string') return v;
		const inner = v.member ?? v;
		if (Array.isArray(inner)) return inner.join(', ') || '—';
		if (typeof inner === 'string') return inner;
		return '—';
	}

	/** Findings across every hygiene report category, flattened for display. */
	const hygieneRows = $derived(() => {
		const h = hygiene[deviceGroup];
		if (!h?.reports) return [];
		const out: any[] = [];
		for (const [category, list] of Object.entries(h.reports)) {
			if (Array.isArray(list)) {
				for (const item of list) out.push({ category, ...item });
			}
		}
		return out;
	});
</script>

<WorkspaceShell
	title="Policy Intelligence"
	subtitle="One rulebase — browse, hygiene, hit analysis, shadowing, density, and governance"
	accent="var(--neon-violet-pure)"
	icon={ShieldCheck}
	{lenses}
	bind:activeLens
	{onLensChange}
	{loading}
	{error}
	empty={!loading && !error && rules.length === 0}
	emptyMessage="No security rules in this device group."
	onRefresh={loadRulebase}
>
	{#snippet toolbar()}
		<div class="toolbar">
			<label class="field">
				<span>Device Group</span>
				<select bind:value={deviceGroup} onchange={onGroupChange}>
					{#each deviceGroups as dg (dg)}
						<option value={dg}>{dg}</option>
					{/each}
				</select>
			</label>
			{#if activeLens === 'browse'}
				<label class="field search">
					<Search size={14} />
					<input placeholder="Filter rules…" bind:value={search} />
				</label>
			{/if}
			<span class="rule-count">{rules.length} rules</span>
			{#if lensLoading}<span class="muted">Analysing…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="lens-error"><AlertTriangle size={16} /> {lensError}</div>
	{/if}

	<!-- ── Browse ───────────────────────────────────────────────────────── -->
	{#if activeLens === 'browse'}
		<section class="panel">
			<h2>Security Rules <span class="count">{filteredRules.length}</span></h2>
			<div class="table-wrap">
				<table>
					<thead>
						<tr>
							<th>#</th><th>Name</th><th>From</th><th>To</th>
							<th>Source</th><th>Destination</th><th>Application</th><th>Action</th>
						</tr>
					</thead>
					<tbody>
						{#each filteredRules.slice(0, 400) as r, i}
							<tr class:disabled={r.disabled === 'yes'}>
								<td class="dim">{i + 1}</td>
								<td>{r['@name'] ?? '—'}</td>
								<td>{ruleField(r, 'from')}</td>
								<td>{ruleField(r, 'to')}</td>
								<td class="mono">{ruleField(r, 'source')}</td>
								<td class="mono">{ruleField(r, 'destination')}</td>
								<td>{ruleField(r, 'application')}</td>
								<td>
									<span class="action {r.action === 'deny' || r.action === 'drop' ? 'bad' : 'ok'}">
										{r.action ?? '—'}
									</span>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
				{#if filteredRules.length > 400}
					<p class="muted">Showing first 400 of {filteredRules.length}.</p>
				{/if}
			</div>
		</section>
	{/if}

	<!-- ── Hygiene ──────────────────────────────────────────────────────── -->
	{#if activeLens === 'hygiene'}
		{@const h = hygiene[deviceGroup]}
		{#if h}
			<p class="lens-intro">
				Backed by the full hygiene engine — CIDR-accurate overlap and shadowing, cold-rule
				detection from hit counts, naming and structure lint, lifecycle and compliance checks.
			</p>
			<div class="stat-grid">
				<StatCard label="Rules Analysed" value={h.rules_analyzed ?? 0} color="cyan" />
				<StatCard label="Findings" value={hygieneRows().length} color="yellow" />
				<StatCard
					label="Hit Data"
					value={h.hit_data_available ? 'Available' : 'Unavailable'}
					color={h.hit_data_available ? 'green' : 'red'}
				/>
				<StatCard label="Tags" value={h.unique_tags?.length ?? 0} color="violet" />
			</div>

			{#if !h.hit_data_available}
				<div class="notice">
					<Snowflake size={15} />
					No hit-count data available from this Panorama, so unused and cold-rule detection is
					inactive. Every other hygiene check is unaffected.
				</div>
			{/if}

			{#if h.warnings?.length}
				<div class="notice">
					<AlertTriangle size={15} />
					{h.warnings.join(' · ')}
				</div>
			{/if}

			<section class="panel">
				<h2>Findings <span class="count">{hygieneRows().length}</span></h2>
				{#if hygieneRows().length}
					<div class="table-wrap">
						<table>
							<thead><tr><th>Category</th><th>Rule</th><th>Severity</th><th>Detail</th></tr></thead>
							<tbody>
								{#each hygieneRows().slice(0, 300) as f}
									<tr>
										<td><span class="tag">{f.category}</span></td>
										<td>{f.rule_name ?? f.name ?? '—'}</td>
										<td><span class="sev {sev(f.severity)}">{f.severity ?? 'info'}</span></td>
										<td class="detail">{f.message ?? f.description ?? f.reason ?? '—'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{:else}
					<p class="muted">No hygiene findings for this device group.</p>
				{/if}
			</section>
		{:else if !lensLoading}
			<p class="muted">Open this lens to run the hygiene analysis.</p>
		{/if}
	{/if}

	<!-- ── Hit Analysis ─────────────────────────────────────────────────── -->
	{#if activeLens === 'hits'}
		{@const hm = hitmap[deviceGroup]}
		{#if hm}
			<div class="stat-grid">
				<StatCard label="Total Rules" value={hm.total_rules ?? rules.length} color="cyan" />
				<StatCard label="Rules Hit" value={hm.hit_rules ?? hm.active_rules ?? 0} color="green" />
				<StatCard label="Cold Rules" value={hm.cold_rules?.length ?? hm.unused_count ?? 0} color="yellow" />
			</div>
			{#if hm.cold_rules?.length}
				<section class="panel">
					<h2><Snowflake size={15} /> Cold Rules <span class="count">{hm.cold_rules.length}</span></h2>
					<div class="table-wrap">
						<table>
							<thead><tr><th>Rule</th><th>Last Hit</th><th>Hits</th></tr></thead>
							<tbody>
								{#each hm.cold_rules.slice(0, 200) as c}
									<tr>
										<td>{c.name ?? c.rule_name ?? '—'}</td>
										<td>{c.last_hit ?? 'never'}</td>
										<td>{c.hit_count ?? 0}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="muted">Open this lens to load hit analysis.</p>
		{/if}
	{/if}

	<!-- ── Shadowing & Overlap ──────────────────────────────────────────── -->
	{#if activeLens === 'overlap'}
		{@const ov = overlap[deviceGroup]}
		{#if ov}
			<p class="lens-intro">
				Shadowing uses real CIDR containment, not name equality — a rule for
				<code>10.0.0.0/8</code> shadows one for <code>10.1.2.0/24</code> below it.
			</p>
			<div class="stat-grid">
				<StatCard label="Shadowed" value={ov.shadowed?.length ?? ov.shadowed_count ?? 0} color="red" />
				<StatCard label="Redundant" value={ov.redundant?.length ?? ov.redundant_count ?? 0} color="yellow" />
				<StatCard label="Overlapping" value={ov.overlaps?.length ?? ov.overlap_count ?? 0} color="violet" />
			</div>
			{#each [['Shadowed Rules', ov.shadowed], ['Redundant Rules', ov.redundant], ['Overlaps', ov.overlaps]] as [heading, rows]}
				{#if rows?.length}
					<section class="panel">
						<h2>{heading} <span class="count">{rows.length}</span></h2>
						<div class="table-wrap">
							<table>
								<thead><tr><th>Rule</th><th>Shadowed By</th><th>Detail</th></tr></thead>
								<tbody>
									{#each rows.slice(0, 200) as row}
										<tr>
											<td>{row.rule_name ?? row.name ?? '—'}</td>
											<td>{row.shadowed_by ?? row.covering_rule ?? '—'}</td>
											<td class="detail">{row.reason ?? row.description ?? '—'}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</section>
				{/if}
			{/each}
		{:else if !lensLoading}
			<p class="muted">Open this lens to run overlap analysis.</p>
		{/if}
	{/if}

	<!-- ── Density ──────────────────────────────────────────────────────── -->
	{#if activeLens === 'density'}
		{@const d = density[deviceGroup]}
		{#if d}
			<div class="stat-grid">
				<StatCard label="Total Rules" value={d.total_rules ?? rules.length} color="cyan" />
				<StatCard label="Avg Complexity" value={d.average_complexity ?? d.avg_complexity ?? '—'} color="violet" />
				<StatCard label="Any/Any Rules" value={d.any_any_count ?? 0} color="red" />
			</div>
			{#if d.by_zone_pair || d.distribution}
				<section class="panel">
					<h2>Distribution</h2>
					<div class="kv-grid">
						{#each Object.entries(d.by_zone_pair ?? d.distribution ?? {}) as [k, v]}
							<div class="kv"><span>{k}</span><strong>{v}</strong></div>
						{/each}
					</div>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="muted">Open this lens to load density analysis.</p>
		{/if}
	{/if}

	<!-- ── Governance ───────────────────────────────────────────────────── -->
	{#if activeLens === 'governance'}
		{@const g = dominion[deviceGroup]}
		{#if g}
			<div class="stat-grid">
				<StatCard label="Compliance Score" value={g.compliance_score ?? g.posture_score ?? '—'} color="green" />
				<StatCard label="Violations" value={g.violations?.length ?? 0} color="red" />
				<StatCard label="Device Groups" value={g.device_group_count ?? 1} color="cyan" />
			</div>
			{#if g.violations?.length}
				<section class="panel">
					<h2>Policy Violations</h2>
					<ul class="findings">
						{#each g.violations.slice(0, 100) as v}
							<li class="finding {sev(v.severity)}">
								<Sparkles size={14} />
								<div>
									<strong>{v.title ?? v.rule_name ?? 'Violation'}</strong>
									<p>{v.description ?? v.message ?? ''}</p>
								</div>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="muted">Open this lens to load governance posture.</p>
		{/if}
	{/if}
</WorkspaceShell>

<style>
	.toolbar {
		display: flex;
		align-items: center;
		gap: 1rem;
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
	.field.search input {
		min-width: 210px;
	}
	.rule-count,
	.muted {
		font-size: 0.8rem;
		color: rgba(226, 232, 240, 0.5);
	}
	.lens-intro {
		margin: 0 0 1rem;
		max-width: 74ch;
		font-size: 0.85rem;
		color: rgba(226, 232, 240, 0.65);
	}
	.lens-intro code {
		padding: 0.05rem 0.3rem;
		border-radius: 4px;
		background: rgba(148, 163, 184, 0.12);
		font-size: 0.8rem;
	}
	.lens-error,
	.notice {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding: 0.6rem 0.9rem;
		border-radius: 9px;
		font-size: 0.84rem;
	}
	.lens-error {
		color: #fca5a5;
		background: rgba(239, 68, 68, 0.08);
		border: 1px solid rgba(239, 68, 68, 0.25);
	}
	.notice {
		color: rgba(226, 232, 240, 0.75);
		background: rgba(148, 163, 184, 0.07);
		border: 1px solid var(--glass-border);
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
		display: flex;
		align-items: center;
		gap: 0.45rem;
		margin: 0 0 1rem;
		font-size: 1rem;
		font-weight: 600;
		color: #e2e8f0;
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
		font-size: 0.84rem;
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
		padding: 0.5rem 0.7rem;
		color: #cbd5e1;
		border-bottom: 1px solid rgba(148, 163, 184, 0.07);
		vertical-align: top;
	}
	tr.disabled td {
		opacity: 0.45;
	}
	.mono {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, monospace;
		font-size: 0.79rem;
	}
	.dim {
		color: rgba(226, 232, 240, 0.35);
	}
	.detail {
		max-width: 42ch;
	}

	.tag,
	.sev,
	.action {
		padding: 0.12rem 0.5rem;
		border-radius: 5px;
		font-size: 0.74rem;
		white-space: nowrap;
	}
	.tag {
		color: #a5b4fc;
		background: rgba(99, 102, 241, 0.12);
	}
	.sev.bad,
	.action.bad {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.1);
	}
	.sev.warn {
		color: #ffaa00;
		background: rgba(255, 170, 0, 0.1);
	}
	.sev.info {
		color: #94a3b8;
		background: rgba(148, 163, 184, 0.1);
	}
	.action.ok {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}

	.kv-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
		gap: 0.6rem;
	}
	.kv {
		display: flex;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.5rem 0.7rem;
		border-radius: 8px;
		font-size: 0.82rem;
		background: rgba(148, 163, 184, 0.05);
	}
	.kv span {
		color: rgba(226, 232, 240, 0.55);
	}
	.kv strong {
		color: #e2e8f0;
	}

	.findings {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	.finding {
		display: flex;
		gap: 0.7rem;
		padding: 0.7rem 0.85rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border-left: 2px solid rgba(148, 163, 184, 0.3);
	}
	.finding strong {
		font-size: 0.85rem;
		color: #e2e8f0;
	}
	.finding p {
		margin: 0.15rem 0 0;
		font-size: 0.82rem;
		color: rgba(226, 232, 240, 0.65);
	}
	.finding.bad {
		border-left-color: #ff3366;
	}
	.finding.warn {
		border-left-color: #ffaa00;
	}
</style>
