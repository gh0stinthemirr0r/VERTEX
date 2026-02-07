<script lang="ts">
	/**
	 * W5 · Routing — the first consolidated PA workspace.
	 *
	 * Replaces the standalone Route Sentry page with eight lenses over one
	 * routing dataset (docs/07-pa-suite-consolidation.md §7). The target
	 * environment runs routing on the firewalls, so this is built as a routing
	 * product rather than a status page.
	 *
	 * Data model: the fleet analysis is loaded once per device selection and
	 * shared by every lens. Protocol detail (BGP RIB, OSPF LSDB, route policy)
	 * is fetched lazily the first time its lens is opened, then cached — those
	 * are expensive op-commands and most sessions never open all of them.
	 */
	import { onMount } from 'svelte';
	import {
		Route,
		Network,
		Share2,
		GitBranch,
		Activity,
		Waypoints,
		SlidersHorizontal,
		Gauge,
		AlertTriangle,
		CheckCircle2,
		XCircle
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('overview');
	let loading = $state(false);
	let error = $state<string | null>(null);

	let devices = $state<any[]>([]);
	let selectedSerial = $state<string>('');

	/** Fleet-wide analysis — shared by Overview, Table, Flaps, Topology. */
	let analysis = $state<any>(null);

	/** Lazily loaded, per-lens caches keyed by device serial. */
	let bgpDetail = $state<Record<string, any>>({});
	let bgpRib = $state<Record<string, any>>({});
	let ospfDetail = $state<Record<string, any>>({});
	let ospfLsdb = $state<Record<string, any>>({});
	let policy = $state<Record<string, any>>({});
	let capacity = $state<Record<string, any>>({});
	let lensLoading = $state(false);
	let lensError = $state<string | null>(null);

	const summary = $derived(analysis?.summary ?? null);
	// `$derived` is a rune, not a generic function — annotate the binding instead.
	const snapshots: any[] = $derived(analysis?.snapshots ?? []);
	const currentSnapshot = $derived(
		snapshots.find((s) => s.device_serial === selectedSerial) ?? snapshots[0] ?? null
	);

	const lenses: Lens[] = $derived([
		{ id: 'overview', label: 'Overview', icon: Gauge },
		{ id: 'table', label: 'Routing Table', icon: Route, badge: currentSnapshot?.routes?.length ?? null },
		{ id: 'bgp', label: 'BGP', icon: Share2, badge: summary?.total_bgp_neighbors ?? null },
		{ id: 'ospf', label: 'OSPF', icon: Network, badge: summary?.total_ospf_neighbors ?? null },
		{ id: 'adjacency', label: 'Adjacency', icon: Activity },
		{ id: 'policy', label: 'Route Policy', icon: SlidersHorizontal },
		{ id: 'flaps', label: 'Flaps & Drift', icon: GitBranch, badge: analysis?.flaps?.length ?? null },
		{ id: 'topology', label: 'Topology', icon: Waypoints }
	]);

	// ── Loading ──────────────────────────────────────────────────────────────

	async function loadFleet() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();

			devices = (await apiClient.get<any[]>('/api/pa/managed-devices')) ?? [];
			if (!selectedSerial && devices.length > 0) {
				selectedSerial = devices[0]?.serial ?? '';
			}

			analysis = await apiClient.invoke<any>('cntrl_route_sentry_analysis', {
				connectionId: $activeConnection?.id,
				deviceSerials: selectedSerial ? [selectedSerial] : undefined
			});

			// Partial collection failures are reported, not swallowed — a device
			// that could not be reached is materially different from one with no
			// routes configured.
			const failures = analysis?.collection_failures ?? [];
			if (failures.length > 0 && (analysis?.snapshots ?? []).length === 0) {
				error = `Routing collection failed for all ${failures.length} device(s).`;
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	/** Fetch a lens's data on first open, then serve from cache. */
	async function ensureLensData(lens: string) {
		if (!selectedSerial) return;
		const args = { connectionId: $activeConnection?.id, deviceSerial: selectedSerial };
		lensError = null;

		try {
			lensLoading = true;
			if (lens === 'bgp' || lens === 'adjacency') {
				if (!bgpDetail[selectedSerial]) {
					bgpDetail[selectedSerial] = await apiClient.invoke('routing_bgp_detail', args);
				}
				if (lens === 'bgp' && !bgpRib[selectedSerial]) {
					bgpRib[selectedSerial] = await apiClient.invoke('routing_bgp_rib', {
						...args,
						view: 'all'
					});
				}
			}
			if (lens === 'ospf' || lens === 'adjacency') {
				if (!ospfDetail[selectedSerial]) {
					ospfDetail[selectedSerial] = await apiClient.invoke('routing_ospf_detail', args);
				}
				if (lens === 'ospf' && !ospfLsdb[selectedSerial]) {
					ospfLsdb[selectedSerial] = await apiClient.invoke('routing_ospf_lsdb', args);
				}
			}
			if (lens === 'policy' && !policy[selectedSerial]) {
				const vr = currentSnapshot?.virtual_routers?.[0]?.name ?? 'default';
				policy[selectedSerial] = await apiClient.invoke('routing_policy', {
					connectionId: $activeConnection?.id,
					virtualRouter: vr
				});
			}
			if (lens === 'table' && !capacity[selectedSerial]) {
				capacity[selectedSerial] = await apiClient.invoke('routing_capacity', args);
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

	async function onDeviceChange() {
		// A different device invalidates nothing cached — caches are keyed by
		// serial — but the fleet analysis is scoped to the selection.
		await loadFleet();
		await ensureLensData(activeLens);
	}

	onMount(() => {
		void loadFleet();
	});

	// ── Formatting helpers ───────────────────────────────────────────────────
	const healthColor = (score: number) =>
		score >= 90 ? '#00ffaa' : score >= 70 ? '#ffaa00' : '#ff3366';

	function stateClass(s: string | undefined): string {
		const v = (s ?? '').toLowerCase();
		if (v.includes('establ') || v.includes('full')) return 'ok';
		if (v.includes('idle') || v.includes('down') || v.includes('active')) return 'bad';
		return 'warn';
	}
</script>

<WorkspaceShell
	title="Routing"
	subtitle="Routing tables, BGP/OSPF adjacency, route policy, and drift"
	accent="var(--neon-cyan-pure)"
	icon={Route}
	{lenses}
	bind:activeLens
	{onLensChange}
	{loading}
	{error}
	empty={!loading && !error && snapshots.length === 0}
	emptyMessage="No routing data collected. Select a device and refresh."
	onRefresh={loadFleet}
>
	{#snippet toolbar()}
		<div class="toolbar">
			<label class="field">
				<span>Device</span>
				<select bind:value={selectedSerial} onchange={onDeviceChange}>
					{#each devices as d (d.serial)}
						<option value={d.serial}>{d.hostname ?? d.serial}</option>
					{/each}
				</select>
			</label>
			{#if currentSnapshot}
				<div class="health-pill" style="--c: {healthColor(currentSnapshot.health_score)}">
					<span class="dot"></span>
					Health {Math.round(currentSnapshot.health_score)}%
				</div>
			{/if}
			{#if lensLoading}<span class="lens-loading">Loading lens…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="lens-error"><AlertTriangle size={16} /> {lensError}</div>
	{/if}

	<!-- ── Overview ─────────────────────────────────────────────────────── -->
	{#if activeLens === 'overview'}
		<div class="stat-grid">
			<StatCard label="Total Routes" value={summary?.total_routes ?? 0} color="cyan" />
			<StatCard label="BGP Established" value={summary?.bgp_established ?? 0} color="green" />
			<StatCard label="BGP Down" value={summary?.bgp_down ?? 0} color="red" />
			<StatCard label="OSPF Full" value={summary?.ospf_full ?? 0} color="green" />
			<StatCard label="Active Flaps" value={summary?.active_flaps ?? 0} color="yellow" />
			<StatCard label="Virtual Routers" value={summary?.virtual_router_count ?? 0} color="violet" />
		</div>

		{#if currentSnapshot?.issues?.length}
			<section class="panel">
				<h2>Health Issues</h2>
				<ul class="issues">
					{#each currentSnapshot.issues as issue}
						<li class="issue {issue.severity ?? 'info'}">
							<AlertTriangle size={15} />
							<div>
								<strong>{issue.category ?? 'Issue'}</strong>
								<p>{issue.description ?? issue.message ?? ''}</p>
							</div>
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	{/if}

	<!-- ── Routing Table ────────────────────────────────────────────────── -->
	{#if activeLens === 'table'}
		{#if capacity[selectedSerial]?.resource?.length}
			<section class="panel">
				<h2>Capacity</h2>
				<div class="kv-grid">
					{#each capacity[selectedSerial].resource as r}
						{#each Object.entries(r) as [k, v]}
							<div class="kv"><span>{k}</span><strong>{v}</strong></div>
						{/each}
					{/each}
				</div>
			</section>
		{/if}
		<section class="panel">
			<h2>Routes <span class="count">{currentSnapshot?.routes?.length ?? 0}</span></h2>
			<div class="table-wrap">
				<table>
					<thead>
						<tr><th>Destination</th><th>Next Hop</th><th>Interface</th><th>Protocol</th><th>Metric</th><th>VR</th></tr>
					</thead>
					<tbody>
						{#each (currentSnapshot?.routes ?? []).slice(0, 500) as r}
							<tr>
								<td class="mono">{r.destination ?? '—'}</td>
								<td class="mono">{r.nexthop ?? '—'}</td>
								<td>{r.interface ?? '—'}</td>
								<td><span class="tag">{r.protocol ?? '—'}</span></td>
								<td>{r.metric ?? '—'}</td>
								<td>{r.virtual_router ?? 'default'}</td>
							</tr>
						{/each}
					</tbody>
				</table>
				{#if (currentSnapshot?.routes?.length ?? 0) > 500}
					<p class="truncated">Showing first 500 of {currentSnapshot.routes.length} routes.</p>
				{/if}
			</div>
		</section>
	{/if}

	<!-- ── BGP ──────────────────────────────────────────────────────────── -->
	{#if activeLens === 'bgp'}
		{@const bd = bgpDetail[selectedSerial]}
		{@const rib = bgpRib[selectedSerial]}
		{#if bd}
			<div class="stat-grid">
				<StatCard label="Peers" value={bd.adjacency?.total ?? 0} color="cyan" />
				<StatCard label="Established" value={bd.adjacency?.established ?? 0} color="green" />
				<StatCard label="Down" value={bd.adjacency?.down ?? 0} color="red" />
				<StatCard label="Flapped" value={bd.adjacency?.flapped ?? 0} color="yellow" />
			</div>
			<section class="panel">
				<h2>Peers</h2>
				<div class="table-wrap">
					<table>
						<thead><tr><th>Peer</th><th>Address</th><th>State</th><th>Drops</th></tr></thead>
						<tbody>
							{#each bd.peers ?? [] as p}
								<tr>
									<td>{p.peer ?? p['peer-name'] ?? '—'}</td>
									<td class="mono">{p['peer-address'] ?? '—'}</td>
									<td><span class="state {stateClass(p.status ?? p.state)}">{p.status ?? p.state ?? '—'}</span></td>
									<td>{p['connect-drop'] ?? 0}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
			{#if rib}
				<section class="panel">
					<h2>RIB</h2>
					<div class="stat-grid">
						<StatCard label="Received (RIB-in)" value={rib.rib_in_count ?? 0} color="cyan" />
						<StatCard label="Advertised (RIB-out)" value={rib.rib_out_count ?? 0} color="violet" />
						<StatCard label="Best-path (loc-RIB)" value={rib.loc_rib_count ?? 0} color="green" />
					</div>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="hint">No BGP data. This device may not have BGP configured.</p>
		{/if}
	{/if}

	<!-- ── OSPF ─────────────────────────────────────────────────────────── -->
	{#if activeLens === 'ospf'}
		{@const od = ospfDetail[selectedSerial]}
		{@const lsdb = ospfLsdb[selectedSerial]}
		{#if od}
			<div class="stat-grid">
				<StatCard label="Interfaces" value={od.interface_count ?? 0} color="cyan" />
				<StatCard label="Areas" value={od.area_count ?? 0} color="violet" />
				<StatCard label="LSAs" value={lsdb?.lsa_count ?? 0} color="green" />
			</div>
			<section class="panel">
				<h2>Interfaces</h2>
				<div class="table-wrap">
					<table>
						<thead><tr><th>Interface</th><th>Area</th><th>State</th><th>Cost</th></tr></thead>
						<tbody>
							{#each od.interfaces ?? [] as i}
								<tr>
									<td>{i.interface ?? i.name ?? '—'}</td>
									<td class="mono">{i.area ?? '—'}</td>
									<td><span class="state {stateClass(i.status ?? i.state)}">{i.status ?? i.state ?? '—'}</span></td>
									<td>{i.cost ?? '—'}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
			{#if lsdb?.by_type}
				<section class="panel">
					<h2>Link-State Database</h2>
					<div class="kv-grid">
						{#each Object.entries(lsdb.by_type) as [type, count]}
							<div class="kv"><span>Type {type}</span><strong>{count}</strong></div>
						{/each}
					</div>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="hint">No OSPF data. This device may not have OSPF configured.</p>
		{/if}
	{/if}

	<!-- ── Adjacency ────────────────────────────────────────────────────── -->
	{#if activeLens === 'adjacency'}
		<section class="panel">
			<h2>Adjacency Status</h2>
			<div class="adj-grid">
				{#each currentSnapshot?.bgp_neighbors ?? [] as n}
					<div class="adj {stateClass(String(n.state))}">
						{#if stateClass(String(n.state)) === 'ok'}<CheckCircle2 size={16} />{:else}<XCircle size={16} />{/if}
						<div>
							<strong>BGP {n.peer}</strong>
							<p>AS {n.asn} · {n.state}{n.uptime ? ` · up ${n.uptime}` : ''}</p>
						</div>
					</div>
				{/each}
				{#each currentSnapshot?.ospf_neighbors ?? [] as n}
					<div class="adj {stateClass(String(n.state))}">
						{#if stateClass(String(n.state)) === 'ok'}<CheckCircle2 size={16} />{:else}<XCircle size={16} />{/if}
						<div>
							<strong>OSPF {n.neighbor_id}</strong>
							<p>{n.interface} · {n.state}{n.area ? ` · area ${n.area}` : ''}</p>
						</div>
					</div>
				{/each}
			</div>
			{#if !(currentSnapshot?.bgp_neighbors?.length || currentSnapshot?.ospf_neighbors?.length)}
				<p class="hint">No dynamic routing adjacencies on this device.</p>
			{/if}
		</section>
	{/if}

	<!-- ── Route Policy ─────────────────────────────────────────────────── -->
	{#if activeLens === 'policy'}
		{@const pol = policy[selectedSerial]}
		{#if pol}
			<p class="lens-intro">
				A healthy adjacency with a missing prefix is usually a redistribution profile or an
				import/export rule — not a protocol fault.
			</p>
			<div class="stat-grid">
				<StatCard label="Redistribution" value={pol.summary?.redistribution_profiles ?? 0} color="violet" />
				<StatCard label="Import Rules" value={pol.summary?.import_rules ?? 0} color="cyan" />
				<StatCard label="Export Rules" value={pol.summary?.export_rules ?? 0} color="green" />
				<StatCard label="Filter Lists" value={pol.summary?.filter_lists ?? 0} color="yellow" />
			</div>
			{#each [['Redistribution Profiles', pol.redistribution_profiles], ['BGP Import Rules', pol.bgp_import_rules], ['BGP Export Rules', pol.bgp_export_rules], ['Filter Lists', pol.filter_lists]] as [heading, rows]}
				{#if rows?.length}
					<section class="panel">
						<h2>{heading}</h2>
						<div class="table-wrap">
							<table>
								<thead><tr>{#each Object.keys(rows[0]) as k}<th>{k}</th>{/each}</tr></thead>
								<tbody>
									{#each rows as r}
										<tr>{#each Object.keys(rows[0]) as k}<td class="mono">{r[k] ?? '—'}</td>{/each}</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</section>
				{/if}
			{/each}
		{:else if !lensLoading}
			<p class="hint">No routing policy configured on this virtual router.</p>
		{/if}
	{/if}

	<!-- ── Flaps & Drift ────────────────────────────────────────────────── -->
	{#if activeLens === 'flaps'}
		<section class="panel">
			<h2>Route Flaps <span class="count">{analysis?.flaps?.length ?? 0}</span></h2>
			{#if analysis?.flaps?.length}
				<div class="table-wrap">
					<table>
						<thead><tr><th>Destination</th><th>Changes</th><th>Status</th><th>First Seen</th></tr></thead>
						<tbody>
							{#each analysis.flaps as f}
								<tr>
									<td class="mono">{f.destination ?? '—'}</td>
									<td>{f.change_count ?? f.changes?.length ?? 0}</td>
									<td><span class="tag">{f.status ?? '—'}</span></td>
									<td>{f.first_seen ?? '—'}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else}
				<p class="hint">
					No flaps detected. Flap detection compares successive collections — refresh
					periodically to build history.
				</p>
			{/if}
		</section>

		<section class="panel">
			<h2>Drift <span class="count">{analysis?.drifts?.length ?? 0}</span></h2>
			{#if analysis?.drifts?.length}
				<ul class="issues">
					{#each analysis.drifts as d}
						<li class="issue {d.severity ?? 'info'}">
							<GitBranch size={15} />
							<div>
								<strong>{d.drift_type ?? 'Drift'}</strong>
								<p>{d.description ?? ''}</p>
							</div>
						</li>
					{/each}
				</ul>
			{:else}
				<p class="hint">No drift from the golden configuration.</p>
			{/if}
		</section>
	{/if}

	<!-- ── Topology ─────────────────────────────────────────────────────── -->
	{#if activeLens === 'topology'}
		<section class="panel">
			<h2>Routing Topology</h2>
			{#if analysis?.topology?.nodes?.length}
				<div class="stat-grid">
					<StatCard label="Nodes" value={analysis.topology.nodes.length} color="cyan" />
					<StatCard label="Edges" value={analysis.topology.edges?.length ?? 0} color="violet" />
					<StatCard label="Clusters" value={analysis.topology.clusters?.length ?? 0} color="green" />
				</div>
				<div class="table-wrap">
					<table>
						<thead><tr><th>Node</th><th>Type</th><th>Health</th></tr></thead>
						<tbody>
							{#each analysis.topology.nodes as n}
								<tr>
									<td>{n.label ?? n.id}</td>
									<td><span class="tag">{n.node_type ?? '—'}</span></td>
									<td><span class="state {stateClass(String(n.health ?? ''))}">{n.health ?? '—'}</span></td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else}
				<p class="hint">No topology built yet — collect at least one routing snapshot.</p>
			{/if}
		</section>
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
	.field select {
		padding: 0.4rem 0.7rem;
		border-radius: 8px;
		color: #e2e8f0;
		background: var(--glass-bg);
		border: 1px solid var(--glass-border);
		font-size: 0.85rem;
	}
	.health-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
		padding: 0.3rem 0.75rem;
		border-radius: 999px;
		font-size: 0.8rem;
		color: var(--c);
		border: 1px solid color-mix(in srgb, var(--c) 40%, transparent);
		background: color-mix(in srgb, var(--c) 10%, transparent);
	}
	.health-pill .dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--c);
	}
	.lens-loading,
	.hint,
	.truncated {
		font-size: 0.82rem;
		color: rgba(226, 232, 240, 0.55);
	}
	.lens-intro {
		margin: 0 0 1rem;
		font-size: 0.85rem;
		color: rgba(226, 232, 240, 0.65);
		max-width: 70ch;
	}
	.lens-error {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding: 0.6rem 0.9rem;
		border-radius: 9px;
		font-size: 0.85rem;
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
	.count {
		margin-left: 0.4rem;
		font-size: 0.8rem;
		font-weight: 500;
		color: rgba(226, 232, 240, 0.5);
	}

	/* Wide tables scroll inside their own container, never the page. */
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
	}
	.mono {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, monospace;
		font-size: 0.8rem;
	}

	.tag {
		padding: 0.12rem 0.5rem;
		border-radius: 5px;
		font-size: 0.74rem;
		color: #a5b4fc;
		background: rgba(99, 102, 241, 0.12);
	}
	.state {
		padding: 0.12rem 0.5rem;
		border-radius: 5px;
		font-size: 0.74rem;
	}
	.state.ok {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}
	.state.warn {
		color: #ffaa00;
		background: rgba(255, 170, 0, 0.1);
	}
	.state.bad {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.1);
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

	.issues {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	.issue {
		display: flex;
		gap: 0.7rem;
		padding: 0.7rem 0.85rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border-left: 2px solid rgba(148, 163, 184, 0.3);
	}
	.issue p {
		margin: 0.15rem 0 0;
		font-size: 0.82rem;
		color: rgba(226, 232, 240, 0.65);
	}
	.issue strong {
		font-size: 0.85rem;
		color: #e2e8f0;
	}
	.issue.critical {
		border-left-color: #ff3366;
		color: #fca5a5;
	}
	.issue.warning {
		border-left-color: #ffaa00;
	}

	.adj-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
		gap: 0.7rem;
	}
	.adj {
		display: flex;
		gap: 0.65rem;
		padding: 0.7rem 0.85rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border: 1px solid var(--glass-border);
	}
	.adj p {
		margin: 0.15rem 0 0;
		font-size: 0.78rem;
		color: rgba(226, 232, 240, 0.6);
	}
	.adj strong {
		font-size: 0.85rem;
		color: #e2e8f0;
	}
	.adj.ok {
		color: #00ffaa;
	}
	.adj.bad {
		color: #ff3366;
	}
	.adj.warn {
		color: #ffaa00;
	}
</style>
