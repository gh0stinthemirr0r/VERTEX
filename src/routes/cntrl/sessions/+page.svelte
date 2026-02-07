<script lang="ts">
	/**
	 * W6 · Sessions & Flows — live traffic and policy matching.
	 *
	 * Absorbs Session Oracle, Policy Enumeration, and the PA half of Path
	 * (docs/07-pa-suite-consolidation.md W6).
	 *
	 * The pairing is deliberate: "which sessions are running" and "which rule
	 * would match this packet" are the same investigation from opposite ends.
	 * Previously they lived in separate tools, so confirming that an observed
	 * session matched the rule you expected meant re-entering the 5-tuple by
	 * hand in a different page. Here, any session row can be pushed straight
	 * into the Policy Match lens.
	 */
	import { onMount } from 'svelte';
	import {
		Waypoints,
		Search,
		Grid3x3,
		Target,
		Filter,
		AlertTriangle,
		Save,
		Trash2,
		ArrowRight
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('sessions');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensError = $state<string | null>(null);
	let lensLoading = $state(false);

	let devices = $state<any[]>([]);
	let selectedSerial = $state('');

	// Sessions lens
	let sessionFilter = $state('');
	let sessions = $state<any[]>([]);
	let analytics = $state<any>(null);
	let savedFilters = $state<any[]>([]);
	let newFilterName = $state('');

	// Policy match lens — the 5-tuple under test
	let probe = $state({
		source: '',
		destination: '',
		destinationPort: '443',
		protocol: 'tcp',
		application: 'any'
	});
	let matchResult = $state<any>(null);
	let natResult = $state<any>(null);
	let probing = $state(false);

	const lenses: Lens[] = $derived([
		{ id: 'sessions', label: 'Sessions', icon: Search, badge: sessions.length || null },
		{ id: 'matrix', label: 'Flow Matrix', icon: Grid3x3 },
		{ id: 'match', label: 'Policy Match', icon: Target },
		{ id: 'filters', label: 'Saved Filters', icon: Filter, badge: savedFilters.length || null }
	]);

	// ── Loading ──────────────────────────────────────────────────────────────

	async function loadSessions() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();
			const conn = { connectionId: $activeConnection?.id };

			if (devices.length === 0) {
				devices = (await apiClient.invoke<any[]>('cntrl_get_managed_firewalls', conn)) ?? [];
				if (!selectedSerial && devices.length > 0) selectedSerial = devices[0]?.serial ?? '';
			}

			const res = await apiClient.invoke<any>('cntrl_search_sessions', {
				...conn,
				deviceSerial: selectedSerial || undefined,
				filter: sessionFilter.trim() || undefined
			});
			sessions = Array.isArray(res) ? res : (res?.sessions ?? []);
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
			sessions = [];
		} finally {
			loading = false;
		}
	}

	async function ensureLensData(lens: string) {
		const conn = { connectionId: $activeConnection?.id };
		lensError = null;
		try {
			lensLoading = true;
			if (lens === 'matrix' && !analytics) {
				analytics = await apiClient.invoke('cntrl_analyze_sessions', {
					...conn,
					deviceSerial: selectedSerial || undefined
				});
			}
			if (lens === 'filters' && savedFilters.length === 0) {
				const res = await apiClient.invoke<any>('cntrl_get_session_filters', conn);
				savedFilters = Array.isArray(res) ? res : (res?.filters ?? []);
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

	// ── Saved filters ────────────────────────────────────────────────────────

	async function saveCurrentFilter() {
		if (!sessionFilter.trim() || !newFilterName.trim()) return;
		try {
			await apiClient.invoke('cntrl_save_session_filter', {
				connectionId: $activeConnection?.id,
				filter: { name: newFilterName.trim(), query: sessionFilter.trim() }
			});
			newFilterName = '';
			savedFilters = [];
			await ensureLensData('filters');
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	async function deleteFilter(id: string) {
		try {
			await apiClient.invoke('cntrl_delete_session_filter', {
				connectionId: $activeConnection?.id,
				id
			});
			savedFilters = savedFilters.filter((f) => f.id !== id);
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	function applyFilter(f: any) {
		sessionFilter = f.query ?? '';
		activeLens = 'sessions';
		void loadSessions();
	}

	// ── Policy match ─────────────────────────────────────────────────────────

	/** Push a session's 5-tuple into the probe and switch lens. */
	function traceSession(s: any) {
		probe = {
			source: s.source ?? s.src ?? '',
			destination: s.destination ?? s.dst ?? '',
			destinationPort: String(s.dport ?? s.dstport ?? '443'),
			protocol: String(s.protocol ?? s.proto ?? 'tcp').toLowerCase(),
			application: s.application ?? s.app ?? 'any'
		};
		activeLens = 'match';
	}

	async function runProbe() {
		if (!probe.source || !probe.destination) {
			lensError = 'Source and destination are required.';
			return;
		}
		probing = true;
		lensError = null;
		matchResult = null;
		natResult = null;
		try {
			const conn = { connectionId: $activeConnection?.id };
			// Security match and NAT translation are separate evaluations on
			// PAN-OS; showing both is what makes a "why didn't this work"
			// investigation conclusive.
			const [sec, nat] = await Promise.allSettled([
				apiClient.invoke<any>('cntrl_enumerate_security_path', {
					...conn,
					deviceSerial: selectedSerial || undefined,
					source: probe.source,
					destination: probe.destination,
					destinationPort: Number(probe.destinationPort) || undefined,
					protocol: probe.protocol,
					application: probe.application
				}),
				apiClient.invoke<any>('cntrl_enumerate_nat_path', {
					...conn,
					deviceSerial: selectedSerial || undefined,
					source: probe.source,
					destination: probe.destination,
					destinationPort: Number(probe.destinationPort) || undefined,
					protocol: probe.protocol
				})
			]);
			matchResult = sec.status === 'fulfilled' ? sec.value : null;
			natResult = nat.status === 'fulfilled' ? nat.value : null;
			if (sec.status === 'rejected') {
				lensError = sec.reason instanceof Error ? sec.reason.message : String(sec.reason);
			}
		} finally {
			probing = false;
		}
	}

	onMount(() => {
		void loadSessions();
	});

	function cell(v: unknown): string {
		if (v == null) return '—';
		if (typeof v === 'object') return JSON.stringify(v).slice(0, 50);
		return String(v);
	}

	function actionClass(a: unknown): string {
		const v = String(a ?? '').toLowerCase();
		if (v.includes('deny') || v.includes('drop') || v.includes('block')) return 'bad';
		if (v.includes('allow')) return 'ok';
		return '';
	}
</script>

<WorkspaceShell
	title="Sessions & Flows"
	subtitle="Live sessions, flow analytics, and policy match testing"
	accent="var(--neon-cyan-bright)"
	icon={Waypoints}
	{lenses}
	bind:activeLens
	{onLensChange}
	{loading}
	{error}
	empty={!loading && !error && activeLens === 'sessions' && sessions.length === 0}
	emptyMessage="No sessions matched. Try clearing the filter or selecting another device."
	onRefresh={loadSessions}
>
	{#snippet toolbar()}
		<div class="toolbar">
			<label class="field">
				<span>Device</span>
				<select bind:value={selectedSerial} onchange={loadSessions}>
					<option value="">All</option>
					{#each devices as d (d.serial)}
						<option value={d.serial}>{d.hostname ?? d.serial}</option>
					{/each}
				</select>
			</label>
			{#if activeLens === 'sessions'}
				<label class="field search">
					<Search size={14} />
					<input
						placeholder="Session filter, e.g. source 10.1.1.5"
						bind:value={sessionFilter}
						onkeydown={(e) => e.key === 'Enter' && loadSessions()}
					/>
				</label>
			{/if}
			<span class="muted">{sessions.length} sessions</span>
			{#if lensLoading}<span class="muted">Loading…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="notice error"><AlertTriangle size={15} /> {lensError}</div>
	{/if}

	<!-- ── Sessions ─────────────────────────────────────────────────────── -->
	{#if activeLens === 'sessions'}
		<section class="panel">
			<h2>Active Sessions <span class="count">{sessions.length}</span></h2>
			{#if sessions.length}
				<div class="table-wrap">
					<table>
						<thead>
							<tr>
								<th>ID</th><th>Source</th><th>Destination</th><th>App</th>
								<th>State</th><th>Rule</th><th></th>
							</tr>
						</thead>
						<tbody>
							{#each sessions.slice(0, 400) as s}
								<tr>
									<td class="mono dim">{cell(s.id ?? s.session_id)}</td>
									<td class="mono">{cell(s.source ?? s.src)}:{cell(s.sport ?? s.srcport)}</td>
									<td class="mono">{cell(s.destination ?? s.dst)}:{cell(s.dport ?? s.dstport)}</td>
									<td>{cell(s.application ?? s.app)}</td>
									<td>{cell(s.state)}</td>
									<td>{cell(s.rule)}</td>
									<td>
										<button class="link" onclick={() => traceSession(s)} title="Test this flow against policy">
											Trace <ArrowRight size={12} />
										</button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
					{#if sessions.length > 400}
						<p class="muted">Showing first 400 of {sessions.length}.</p>
					{/if}
				</div>
			{/if}
		</section>
	{/if}

	<!-- ── Flow Matrix ──────────────────────────────────────────────────── -->
	{#if activeLens === 'matrix'}
		{#if analytics}
			<div class="stat-grid">
				<StatCard label="Total Sessions" value={analytics.total_sessions ?? sessions.length} color="cyan" />
				<StatCard label="Unique Sources" value={analytics.unique_sources ?? '—'} color="violet" />
				<StatCard label="Unique Destinations" value={analytics.unique_destinations ?? '—'} color="green" />
				<StatCard label="Applications" value={analytics.unique_applications ?? '—'} color="yellow" />
			</div>

			{#each [['Top Talkers', analytics.top_talkers ?? analytics.top_sources], ['Top Destinations', analytics.top_destinations], ['Top Applications', analytics.top_applications]] as [heading, rows]}
				{#if rows?.length}
					<section class="panel">
						<h2>{heading}</h2>
						<div class="table-wrap">
							<table>
								<thead><tr><th>Value</th><th>Sessions</th></tr></thead>
								<tbody>
									{#each rows.slice(0, 50) as r}
										<tr>
											<td class="mono">{Array.isArray(r) ? r[0] : (r.value ?? r.name ?? '—')}</td>
											<td>{Array.isArray(r) ? r[1] : (r.count ?? 0)}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</section>
				{/if}
			{/each}

			{#if analytics.zone_matrix ?? analytics.flow_matrix}
				<section class="panel">
					<h2>Zone Flow Matrix</h2>
					<div class="kv-grid">
						{#each Object.entries(analytics.zone_matrix ?? analytics.flow_matrix ?? {}) as [pair, count]}
							<div class="kv"><span>{pair}</span><strong>{count}</strong></div>
						{/each}
					</div>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="muted">Open this lens to load session analytics.</p>
		{/if}
	{/if}

	<!-- ── Policy Match ─────────────────────────────────────────────────── -->
	{#if activeLens === 'match'}
		<p class="lens-intro">
			Evaluates a 5-tuple against the security rulebase <em>and</em> NAT policy. Both matter —
			an allowed flow that fails in practice is usually a NAT translation, not a security rule.
		</p>

		<section class="panel">
			<h2>Flow Under Test</h2>
			<div class="probe-grid">
				<label class="field col"><span>Source</span><input bind:value={probe.source} placeholder="10.1.1.5" /></label>
				<label class="field col"><span>Destination</span><input bind:value={probe.destination} placeholder="10.2.2.10" /></label>
				<label class="field col"><span>Dest Port</span><input bind:value={probe.destinationPort} placeholder="443" /></label>
				<label class="field col">
					<span>Protocol</span>
					<select bind:value={probe.protocol}>
						<option value="tcp">TCP</option>
						<option value="udp">UDP</option>
						<option value="icmp">ICMP</option>
					</select>
				</label>
				<label class="field col"><span>Application</span><input bind:value={probe.application} placeholder="any" /></label>
			</div>
			<button class="primary" onclick={runProbe} disabled={probing}>
				{probing ? 'Evaluating…' : 'Evaluate Flow'}
			</button>
		</section>

		{#if matchResult}
			<section class="panel">
				<h2>Security Policy Match</h2>
				{#if matchResult.matched_rule || matchResult.rule}
					<div class="match-card {actionClass(matchResult.action)}">
						<div>
							<strong>{matchResult.matched_rule ?? matchResult.rule}</strong>
							<p>
								Action <span class="action {actionClass(matchResult.action)}">{matchResult.action ?? '—'}</span>
								{#if matchResult.rule_index != null}· position {matchResult.rule_index}{/if}
							</p>
						</div>
					</div>
				{:else}
					<p class="muted">No matching rule — traffic would hit the implicit default.</p>
				{/if}

				{#if matchResult.evaluated_rules?.length}
					<h3>Evaluation Trace</h3>
					<div class="table-wrap">
						<table>
							<thead><tr><th>#</th><th>Rule</th><th>Result</th><th>Reason</th></tr></thead>
							<tbody>
								{#each matchResult.evaluated_rules.slice(0, 100) as r, i}
									<tr>
										<td class="dim">{i + 1}</td>
										<td>{r.name ?? r.rule_name ?? '—'}</td>
										<td><span class="action {r.matched ? 'ok' : ''}">{r.matched ? 'match' : 'skip'}</span></td>
										<td class="detail">{r.reason ?? '—'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{/if}

		{#if natResult}
			<section class="panel">
				<h2>NAT Translation</h2>
				{#if natResult.matched_rule || natResult.translations?.length}
					<div class="kv-grid">
						{#if natResult.matched_rule}
							<div class="kv"><span>NAT rule</span><strong>{natResult.matched_rule}</strong></div>
						{/if}
						{#each Object.entries(natResult.translation ?? {}) as [k, v]}
							<div class="kv"><span>{k.replace(/_/g, ' ')}</span><strong>{cell(v)}</strong></div>
						{/each}
					</div>
				{:else}
					<p class="muted">No NAT rule matches this flow — traffic passes untranslated.</p>
				{/if}
			</section>
		{/if}
	{/if}

	<!-- ── Saved Filters ────────────────────────────────────────────────── -->
	{#if activeLens === 'filters'}
		<section class="panel">
			<h2>Save Current Filter</h2>
			<div class="row">
				<input class="grow" placeholder="Filter name" bind:value={newFilterName} />
				<code class="current">{sessionFilter || '(no filter set)'}</code>
				<button class="primary" onclick={saveCurrentFilter} disabled={!sessionFilter.trim() || !newFilterName.trim()}>
					<Save size={14} /> Save
				</button>
			</div>
		</section>

		<section class="panel">
			<h2>Saved Filters <span class="count">{savedFilters.length}</span></h2>
			{#if savedFilters.length}
				<div class="table-wrap">
					<table>
						<thead><tr><th>Name</th><th>Query</th><th>Created</th><th></th></tr></thead>
						<tbody>
							{#each savedFilters as f (f.id)}
								<tr>
									<td>{f.name ?? '—'}</td>
									<td class="mono">{f.query ?? '—'}</td>
									<td class="dim">{f.created_at ?? '—'}</td>
									<td class="actions">
										<button class="link" onclick={() => applyFilter(f)}>Apply</button>
										<button class="link danger" onclick={() => deleteFilter(f.id)}><Trash2 size={12} /></button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else}
				<p class="muted">No saved filters yet.</p>
			{/if}
		</section>
	{/if}
</WorkspaceShell>

<style>
	.toolbar,
	.row {
		display: flex;
		align-items: center;
		gap: 0.8rem;
		flex-wrap: wrap;
	}
	.field {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.85rem;
		color: rgba(226, 232, 240, 0.7);
	}
	.field.col {
		flex-direction: column;
		align-items: flex-start;
		gap: 0.25rem;
	}
	.field select,
	.field input,
	.row input {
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
	.grow {
		flex: 1;
		min-width: 180px;
	}
	.current {
		padding: 0.3rem 0.6rem;
		border-radius: 6px;
		font-size: 0.78rem;
		color: rgba(226, 232, 240, 0.6);
		background: rgba(148, 163, 184, 0.08);
	}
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
	button:hover:not(:disabled) {
		color: #fff;
		border-color: var(--neon-cyan-pure);
	}
	button.primary {
		margin-top: 0.9rem;
		color: var(--neon-cyan-pure);
		border-color: color-mix(in srgb, var(--neon-cyan-pure) 45%, transparent);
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
		color: var(--neon-cyan-pure);
	}
	button.link.danger {
		color: #ff3366;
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
	.probe-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
		gap: 0.8rem;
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
	.panel h3 {
		margin: 1.25rem 0 0.7rem;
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
		white-space: nowrap;
	}
	.mono {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, monospace;
		font-size: 0.78rem;
	}
	.dim {
		color: rgba(226, 232, 240, 0.4);
	}
	.detail {
		max-width: 40ch;
		white-space: normal;
	}
	.actions {
		display: flex;
		gap: 0.3rem;
	}

	.action {
		padding: 0.1rem 0.45rem;
		border-radius: 5px;
		font-size: 0.73rem;
	}
	.action.ok {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}
	.action.bad {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.1);
	}

	.match-card {
		display: flex;
		gap: 0.7rem;
		padding: 0.85rem 1rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border-left: 3px solid rgba(148, 163, 184, 0.4);
	}
	.match-card.ok {
		border-left-color: #00ffaa;
	}
	.match-card.bad {
		border-left-color: #ff3366;
	}
	.match-card strong {
		font-size: 0.95rem;
		color: #e2e8f0;
	}
	.match-card p {
		margin: 0.3rem 0 0;
		font-size: 0.82rem;
		color: rgba(226, 232, 240, 0.65);
	}

	.kv-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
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
		text-transform: capitalize;
	}
	.kv strong {
		color: #e2e8f0;
	}
</style>
