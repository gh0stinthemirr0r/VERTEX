<script lang="ts">
	/**
	 * W9 · Identity — User-ID mappings, agents, groups, and policy dependency.
	 *
	 * The last of the nine workspaces (docs/07-pa-suite-consolidation.md W9), and
	 * the only one whose backend did not exist in any form. Three router paths
	 * previously mapped to `cntrl_get_zones` with a `() => []` normalizer, so
	 * User-ID looked implemented and simply returned nothing (docs/06 A4.5).
	 *
	 * The workspace is organised around one operational question: **are
	 * user-based rules actually matching?** A disconnected agent or a stale
	 * mapping table causes rules with `source-user` to silently stop matching,
	 * and traffic falls through to whatever rule sits below. The Dependent Rules
	 * lens names exactly which rules are exposed to that.
	 */
	import { onMount } from 'svelte';
	import {
		Users,
		Network,
		UsersRound,
		FileWarning,
		AlertTriangle,
		CheckCircle2,
		XCircle,
		Search
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('mappings');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensError = $state<string | null>(null);
	let lensLoading = $state(false);

	let deviceGroups = $state<string[]>([]);
	let deviceGroup = $state('');
	let filter = $state('');

	let mappings = $state<any>(null);
	let agents = $state<any>(null);
	let groups = $state<any>(null);
	let stats = $state<any>(null);
	let dependent = $state<any>(null);

	const mappingRows = $derived(() => {
		const all = mappings?.mappings ?? [];
		if (!filter.trim()) return all;
		const q = filter.toLowerCase();
		return all.filter((m: any) => JSON.stringify(m).toLowerCase().includes(q));
	});

	const lenses: Lens[] = $derived([
		{ id: 'mappings', label: 'User Mappings', icon: Network, badge: mappings?.total ?? null },
		{ id: 'agents', label: 'Agents', icon: Users, badge: agents?.total ?? null },
		{ id: 'groups', label: 'Group Mapping', icon: UsersRound, badge: groups?.total ?? null },
		{
			id: 'dependency',
			label: 'Dependent Rules',
			icon: FileWarning,
			badge: dependent?.dependent_count ?? null
		}
	]);

	/** Agent health drives the banner — it is the usual root cause. */
	const agentHealth = $derived(() => {
		if (!agents) return null;
		if (agents.agentless) return 'agentless';
		if (agents.disconnected > 0) return 'degraded';
		return 'healthy';
	});

	// ── Loading ──────────────────────────────────────────────────────────────

	async function load() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();
			const conn = { connectionId: $activeConnection?.id };

			if (deviceGroups.length === 0) {
				const dgs = (await apiClient.get<string[]>('/api/pa/device-groups')) ?? [];
				deviceGroups = ['Shared', ...dgs.filter((d) => d !== 'Shared')];
				if (!deviceGroup) deviceGroup = deviceGroups[0] ?? 'Shared';
			}

			// Mappings, agents and stats are all cheap and mutually informative —
			// agent health is meaningless without a mapping count beside it.
			const [m, a, s] = await Promise.allSettled([
				apiClient.invoke<any>('cntrl_userid_mappings', conn),
				apiClient.invoke<any>('cntrl_userid_agents', conn),
				apiClient.invoke<any>('cntrl_userid_stats', conn)
			]);
			mappings = m.status === 'fulfilled' ? m.value : null;
			agents = a.status === 'fulfilled' ? a.value : null;
			stats = s.status === 'fulfilled' ? s.value : null;

			if (m.status === 'rejected') {
				error = m.reason instanceof Error ? m.reason.message : String(m.reason);
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	async function ensureLensData(lens: string) {
		const conn = { connectionId: $activeConnection?.id };
		lensError = null;
		try {
			lensLoading = true;
			if (lens === 'groups' && !groups) {
				groups = await apiClient.invoke('cntrl_userid_groups', conn);
			}
			if (lens === 'dependency' && !dependent) {
				dependent = await apiClient.invoke('cntrl_userid_dependent_rules', {
					...conn,
					deviceGroup
				});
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
		dependent = null;
		if (activeLens === 'dependency') await ensureLensData('dependency');
	}

	onMount(() => {
		void load();
	});

	function agentUp(a: any): boolean {
		const s = String(a?.status ?? a?.state ?? '').toLowerCase();
		return s.includes('conn') && !s.includes('not');
	}

	function cell(v: unknown): string {
		if (v == null) return '—';
		if (typeof v === 'object') return JSON.stringify(v).slice(0, 50);
		return String(v);
	}
</script>

<WorkspaceShell
	title="Identity"
	subtitle="User-ID mappings, agent health, group mapping, and rule dependency"
	accent="var(--neon-violet-pure)"
	icon={Users}
	{lenses}
	bind:activeLens
	{onLensChange}
	{loading}
	{error}
	empty={!loading && !error && !mappings && !agents}
	emptyMessage="No User-ID data available. User-ID may not be configured on this deployment."
	onRefresh={load}
>
	{#snippet toolbar()}
		<div class="toolbar">
			{#if activeLens === 'dependency'}
				<label class="field">
					<span>Device Group</span>
					<select bind:value={deviceGroup} onchange={onGroupChange}>
						{#each deviceGroups as dg (dg)}<option value={dg}>{dg}</option>{/each}
					</select>
				</label>
			{/if}
			{#if activeLens === 'mappings'}
				<label class="field search">
					<Search size={14} />
					<input placeholder="Filter by IP, user or domain…" bind:value={filter} />
				</label>
			{/if}
			{#if stats}
				<span class="pill">{stats.active_users ?? 0} active users</span>
			{/if}
			{#if lensLoading}<span class="muted">Loading…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="notice error"><AlertTriangle size={15} /> {lensError}</div>
	{/if}

	<!-- Agent health banner — shown on every lens, since it explains most
	     "user rules not matching" symptoms regardless of where you are. -->
	{#if agentHealth() === 'degraded'}
		<div class="notice warn">
			<AlertTriangle size={15} />
			{agents.disconnected} of {agents.total} User-ID agents disconnected. Rules with a
			<code>source-user</code> may stop matching while mappings go stale.
		</div>
	{:else if agentHealth() === 'agentless'}
		<div class="notice">
			<AlertTriangle size={15} />
			No User-ID agents configured. Mappings may still arrive via syslog, captive portal, or the
			XML API — check the mapping sources below.
		</div>
	{/if}

	<!-- ── User Mappings ────────────────────────────────────────────────── -->
	{#if activeLens === 'mappings'}
		<div class="stat-grid">
			<StatCard label="Total Mappings" value={mappings?.total ?? 0} color="cyan" />
			<StatCard label="Active Users" value={stats?.active_users ?? 0} color="green" />
			<StatCard label="Sources" value={Object.keys(mappings?.by_source ?? {}).length} color="violet" />
			<StatCard label="Domains" value={Object.keys(mappings?.by_domain ?? {}).length} color="yellow" />
		</div>

		{#if mappings?.by_source && Object.keys(mappings.by_source).length}
			<section class="panel">
				<h2>Mapping Sources</h2>
				<p class="hint">
					Sources expire differently — a captive-portal mapping is short-lived, an agent
					mapping persists. A table dominated by one short-lived source is fragile.
				</p>
				<div class="kv-grid">
					{#each Object.entries(mappings.by_source) as [src, n]}
						<div class="kv"><span>{src}</span><strong>{n}</strong></div>
					{/each}
				</div>
			</section>
		{/if}

		<section class="panel">
			<h2>IP → User <span class="count">{mappingRows().length}</span></h2>
			{#if mappingRows().length}
				<div class="table-wrap">
					<table>
						<thead><tr><th>IP</th><th>User</th><th>Source</th><th>Timeout</th></tr></thead>
						<tbody>
							{#each mappingRows().slice(0, 400) as m}
								<tr>
									<td class="mono">{cell(m.ip)}</td>
									<td>{cell(m.user)}</td>
									<td><span class="tag">{cell(m.type ?? m.source)}</span></td>
									<td class="dim">{cell(m.timeout ?? m.idle_timeout)}</td>
								</tr>
							{/each}
						</tbody>
					</table>
					{#if mappingRows().length > 400}
						<p class="hint">Showing first 400 of {mappingRows().length}.</p>
					{/if}
				</div>
			{:else}
				<p class="muted">No mappings match the current filter.</p>
			{/if}
		</section>
	{/if}

	<!-- ── Agents ───────────────────────────────────────────────────────── -->
	{#if activeLens === 'agents'}
		<div class="stat-grid">
			<StatCard label="Agents" value={agents?.total ?? 0} color="cyan" />
			<StatCard label="Connected" value={agents?.connected ?? 0} color="green" />
			<StatCard
				label="Disconnected"
				value={agents?.disconnected ?? 0}
				color={(agents?.disconnected ?? 0) > 0 ? 'red' : 'green'}
			/>
		</div>

		<section class="panel">
			<h2>User-ID Agents</h2>
			{#if agents?.agents?.length}
				<div class="agent-grid">
					{#each agents.agents as a}
						<div class="agent {agentUp(a) ? 'ok' : 'bad'}">
							{#if agentUp(a)}<CheckCircle2 size={16} />{:else}<XCircle size={16} />{/if}
							<div>
								<strong>{cell(a.name ?? a.host ?? a['@name'])}</strong>
								<p>{cell(a.status ?? a.state)}{a.version ? ` · v${a.version}` : ''}</p>
								{#if a.host}<p class="mono dim">{cell(a.host)}:{cell(a.port ?? '5007')}</p>{/if}
							</div>
						</div>
					{/each}
				</div>
			{:else}
				<p class="muted">
					No User-ID agents configured. This is a valid deployment — User-ID can be fed by
					syslog, captive portal, GlobalProtect, or the XML API directly.
				</p>
			{/if}
		</section>
	{/if}

	<!-- ── Group Mapping ────────────────────────────────────────────────── -->
	{#if activeLens === 'groups'}
		{#if groups}
			<div class="stat-grid">
				<StatCard label="Mapped Groups" value={groups.total ?? 0} color="violet" />
			</div>
			<section class="panel">
				<h2>Directory Groups <span class="count">{groups.total ?? 0}</span></h2>
				{#if groups.groups?.length}
					<div class="table-wrap">
						<table>
							<thead><tr><th>Group</th><th>Members</th><th>Last Update</th></tr></thead>
							<tbody>
								{#each groups.groups.slice(0, 300) as g}
									<tr>
										<td>{cell(g.name ?? g['@name'] ?? g.group)}</td>
										<td>{cell(g.count ?? g.members)}</td>
										<td class="dim">{cell(g.last_update ?? g.updated)}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{:else}
					<p class="muted">No group mappings returned. Group mapping may not be configured.</p>
				{/if}
			</section>
		{:else if !lensLoading}
			<p class="muted">Open this lens to load group mappings.</p>
		{/if}
	{/if}

	<!-- ── Dependent Rules ──────────────────────────────────────────────── -->
	{#if activeLens === 'dependency'}
		<p class="lens-intro">
			Security rules that name specific users or groups in <code>source-user</code>. These are the
			rules that stop matching when User-ID degrades — traffic falls through to whatever rule sits
			below them, which is rarely what was intended.
		</p>

		{#if dependent}
			<div class="stat-grid">
				<StatCard label="Dependent Rules" value={dependent.dependent_count ?? 0} color="yellow" />
				<StatCard label="Total Rules" value={dependent.total_rules ?? 0} color="cyan" />
				<StatCard
					label="Exposure"
					value={dependent.total_rules
						? `${Math.round((dependent.dependent_count / dependent.total_rules) * 100)}%`
						: '—'}
					color="violet"
				/>
			</div>

			<section class="panel">
				<h2>User-Dependent Rules <span class="count">{dependent.dependent_count ?? 0}</span></h2>
				{#if dependent.rules?.length}
					<div class="table-wrap">
						<table>
							<thead><tr><th>Rule</th><th>Source Users</th><th>Action</th><th>State</th></tr></thead>
							<tbody>
								{#each dependent.rules as r}
									<tr class:disabled={r.disabled}>
										<td>{r.name}</td>
										<td class="users">
											{#each r.source_users.slice(0, 4) as u}<span class="tag">{u}</span>{/each}
											{#if r.source_users.length > 4}
												<span class="dim">+{r.source_users.length - 4}</span>
											{/if}
										</td>
										<td>
											<span class="action {r.action === 'allow' ? 'ok' : 'bad'}">{r.action}</span>
										</td>
										<td class="dim">{r.disabled ? 'disabled' : 'enabled'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{:else}
					<p class="muted">
						No rules in this device group depend on User-ID. Agent health has no policy impact here.
					</p>
				{/if}
			</section>
		{:else if !lensLoading}
			<p class="muted">Open this lens to analyse User-ID rule dependency.</p>
		{/if}
	{/if}
</WorkspaceShell>

<style>
	.toolbar {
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
		min-width: 220px;
	}
	.field.search input {
		flex: 1;
	}
	.pill {
		padding: 0.28rem 0.7rem;
		border-radius: 999px;
		font-size: 0.78rem;
		color: var(--neon-violet-pure);
		background: rgba(191, 0, 255, 0.1);
		border: 1px solid rgba(191, 0, 255, 0.25);
	}
	.muted,
	.hint {
		font-size: 0.8rem;
		color: rgba(226, 232, 240, 0.5);
	}
	.hint {
		margin: 0 0 0.9rem;
		max-width: 72ch;
	}
	.lens-intro {
		margin: 0 0 1rem;
		max-width: 76ch;
		font-size: 0.85rem;
		color: rgba(226, 232, 240, 0.65);
	}
	code {
		padding: 0.05rem 0.3rem;
		border-radius: 4px;
		font-size: 0.8rem;
		background: rgba(148, 163, 184, 0.12);
	}

	.notice {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding: 0.65rem 0.9rem;
		border-radius: 9px;
		font-size: 0.84rem;
		color: rgba(226, 232, 240, 0.78);
		background: rgba(148, 163, 184, 0.07);
		border: 1px solid var(--glass-border);
	}
	.notice.error {
		color: #fca5a5;
		background: rgba(239, 68, 68, 0.08);
		border-color: rgba(239, 68, 68, 0.25);
	}
	.notice.warn {
		color: #ffcc66;
		background: rgba(255, 170, 0, 0.08);
		border-color: rgba(255, 170, 0, 0.25);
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
	tr.disabled td {
		opacity: 0.45;
	}
	.mono {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, monospace;
		font-size: 0.78rem;
	}
	.dim {
		color: rgba(226, 232, 240, 0.4);
	}
	.users {
		display: flex;
		gap: 0.3rem;
		flex-wrap: wrap;
		align-items: center;
	}

	.tag,
	.action {
		padding: 0.1rem 0.45rem;
		border-radius: 5px;
		font-size: 0.73rem;
		white-space: nowrap;
	}
	.tag {
		color: #a5b4fc;
		background: rgba(99, 102, 241, 0.12);
	}
	.action.ok {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}
	.action.bad {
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

	.agent-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
		gap: 0.7rem;
	}
	.agent {
		display: flex;
		gap: 0.65rem;
		padding: 0.75rem 0.9rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border: 1px solid var(--glass-border);
	}
	.agent.ok {
		color: #00ffaa;
	}
	.agent.bad {
		color: #ff3366;
		border-color: rgba(255, 51, 102, 0.3);
	}
	.agent strong {
		font-size: 0.87rem;
		color: #e2e8f0;
	}
	.agent p {
		margin: 0.18rem 0 0;
		font-size: 0.78rem;
		color: rgba(226, 232, 240, 0.6);
	}
</style>
