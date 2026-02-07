<script lang="ts">
	/**
	 * W3 · Policy Forge — authoring, simulation, and change workflow.
	 *
	 * Absorbs Policy Forge, Phantom (simulator), and Request Engine
	 * (docs/07-pa-suite-consolidation.md W3).
	 *
	 * The ordering is the point: **simulate before you commit**. Phantom
	 * evaluates a flow against the rulebase, so a rule authored here can be
	 * tested before it is pushed. Nothing in this workspace commits implicitly —
	 * create/update/delete stage candidate config, and the commit/push step is
	 * explicit and separately confirmed.
	 *
	 * The Transformation Sets lens is declared but disabled: the CNTRL frontend
	 * defined 12 REST paths for it and no backend was ever written (docs/06
	 * A4.1). Showing it greyed with a reason is honest; hiding it would lose the
	 * requirement, and enabling it would be a dead button.
	 */
	import { onMount } from 'svelte';
	import {
		Workflow,
		FilePlus2,
		Ghost,
		GitPullRequest,
		Shuffle,
		Tags,
		AlertTriangle,
		Play,
		Trash2,
		Upload
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import ConfirmDialog from '$components/molecules/ConfirmDialog.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('author');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensError = $state<string | null>(null);
	let busy = $state(false);
	let notice = $state<string | null>(null);

	let deviceGroups = $state<string[]>([]);
	let deviceGroup = $state('');

	// Author lens — the candidate rule
	let draft = $state({
		name: '',
		from: 'any',
		to: 'any',
		source: 'any',
		destination: 'any',
		application: 'any',
		service: 'application-default',
		action: 'allow',
		description: ''
	});
	let stagedRules = $state<any[]>([]);

	// Simulate lens
	let phantomStatus = $state<any>(null);
	let simFlow = $state({ source_ip: '', destination_ip: '', destination_port: '443', protocol: 'tcp', application: 'any' });
	let simResult = $state<any>(null);

	// Requests lens
	let requestText = $state('');
	let requestResult = $state<any>(null);

	// Commit confirmation
	let pendingCommit = $state(false);

	const lenses: Lens[] = $derived([
		{ id: 'author', label: 'Author', icon: FilePlus2, badge: stagedRules.length || null },
		{ id: 'simulate', label: 'Simulate', icon: Ghost },
		{ id: 'requests', label: 'Requests', icon: GitPullRequest },
		{
			id: 'transformations',
			label: 'Transformation Sets',
			icon: Shuffle,
			disabled: true,
			disabledReason:
				'No backend implemented — the CNTRL frontend defined 12 REST paths for this with no server behind them (docs/06 A4.1).'
		},
		{
			id: 'quarantine',
			label: 'Quarantine',
			icon: Tags,
			disabled: true,
			disabledReason: 'Planned: tag an address into a dynamic address group. Needs a DAG tagging command.'
		}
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

	async function ensureLensData(lens: string) {
		lensError = null;
		try {
			if (lens === 'simulate' && !phantomStatus) {
				phantomStatus = await apiClient.invoke('phantom_status', {
					connectionId: $activeConnection?.id
				});
			}
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	function onLensChange(id: string) {
		void ensureLensData(id);
	}

	// ── Authoring ────────────────────────────────────────────────────────────

	function csv(v: string): string[] {
		return v
			.split(',')
			.map((s) => s.trim())
			.filter(Boolean);
	}

	async function createRule() {
		if (!draft.name.trim()) {
			lensError = 'Rule name is required.';
			return;
		}
		busy = true;
		lensError = null;
		notice = null;
		try {
			await apiClient.invoke('cntrl_create_security_rule', {
				connectionId: $activeConnection?.id,
				deviceGroup,
				rule: {
					name: draft.name.trim(),
					from: csv(draft.from),
					to: csv(draft.to),
					source: csv(draft.source),
					destination: csv(draft.destination),
					application: csv(draft.application),
					service: csv(draft.service),
					action: draft.action,
					description: draft.description.trim() || undefined
				}
			});
			stagedRules = [...stagedRules, { ...draft, staged_at: new Date().toISOString() }];
			notice = `Rule "${draft.name}" staged in candidate config. It is not live until committed.`;
			draft = { ...draft, name: '', description: '' };
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function deleteRule(name: string) {
		busy = true;
		lensError = null;
		try {
			await apiClient.invoke('cntrl_delete_security_rule', {
				connectionId: $activeConnection?.id,
				deviceGroup,
				ruleName: name
			});
			stagedRules = stagedRules.filter((r) => r.name !== name);
			notice = `Rule "${name}" deleted from candidate config.`;
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function confirmCommit() {
		busy = true;
		lensError = null;
		try {
			await apiClient.invoke('cntrl_commit_panorama', {
				connectionId: $activeConnection?.id,
				description: `VERTEX Policy Forge — ${stagedRules.length} change(s)`
			});
			notice = 'Commit submitted to Panorama. Track progress in Panorama’s task manager.';
			stagedRules = [];
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
			pendingCommit = false;
		}
	}

	// ── Simulation ───────────────────────────────────────────────────────────

	async function runSimulation() {
		if (!simFlow.source_ip || !simFlow.destination_ip) {
			lensError = 'Source and destination are required.';
			return;
		}
		busy = true;
		lensError = null;
		simResult = null;
		try {
			simResult = await apiClient.invoke('phantom_simulate', {
				connectionId: $activeConnection?.id,
				flow: {
					source_ip: simFlow.source_ip,
					destination_ip: simFlow.destination_ip,
					destination_port: Number(simFlow.destination_port) || undefined,
					protocol: simFlow.protocol,
					application: simFlow.application
				}
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	// ── Requests ─────────────────────────────────────────────────────────────

	async function processRequest() {
		if (!requestText.trim()) return;
		busy = true;
		lensError = null;
		requestResult = null;
		try {
			requestResult = await apiClient.invoke('request_engine_process', {
				connectionId: $activeConnection?.id,
				request: requestText.trim()
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	onMount(() => {
		void loadContext();
	});

	function actionClass(a: unknown): string {
		const v = String(a ?? '').toLowerCase();
		if (v.includes('deny') || v.includes('drop')) return 'bad';
		if (v.includes('allow')) return 'ok';
		return '';
	}
</script>

<WorkspaceShell
	title="Policy Forge"
	subtitle="Author rules, simulate before commit, and process change requests"
	accent="var(--neon-electric)"
	icon={Workflow}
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
			{#if stagedRules.length}
				<span class="staged">{stagedRules.length} staged</span>
				<button class="primary" onclick={() => (pendingCommit = true)} disabled={busy}>
					<Upload size={14} /> Commit
				</button>
			{/if}
			{#if busy}<span class="muted">Working…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="notice error"><AlertTriangle size={15} /> {lensError}</div>
	{/if}
	{#if notice}
		<div class="notice">{notice}</div>
	{/if}

	<!-- ── Author ───────────────────────────────────────────────────────── -->
	{#if activeLens === 'author'}
		<p class="lens-intro">
			Rules are written to the <strong>candidate</strong> configuration. Nothing reaches a
			firewall until you commit — and the Simulate lens can evaluate a flow against the rulebase
			before you do.
		</p>

		<section class="panel">
			<h2>New Security Rule</h2>
			<div class="form-grid">
				<label class="field col"><span>Name</span><input bind:value={draft.name} placeholder="allow-app-to-db" /></label>
				<label class="field col"><span>From Zone</span><input bind:value={draft.from} /></label>
				<label class="field col"><span>To Zone</span><input bind:value={draft.to} /></label>
				<label class="field col"><span>Source</span><input bind:value={draft.source} /></label>
				<label class="field col"><span>Destination</span><input bind:value={draft.destination} /></label>
				<label class="field col"><span>Application</span><input bind:value={draft.application} /></label>
				<label class="field col"><span>Service</span><input bind:value={draft.service} /></label>
				<label class="field col">
					<span>Action</span>
					<select bind:value={draft.action}>
						<option value="allow">allow</option>
						<option value="deny">deny</option>
						<option value="drop">drop</option>
						<option value="reset-client">reset-client</option>
						<option value="reset-server">reset-server</option>
						<option value="reset-both">reset-both</option>
					</select>
				</label>
			</div>
			<label class="field col wide">
				<span>Description</span>
				<input bind:value={draft.description} placeholder="Ticket reference or purpose" />
			</label>
			<p class="hint">Comma-separated for multiple values. <code>any</code> matches everything.</p>
			<button class="primary" onclick={createRule} disabled={busy || !draft.name.trim()}>
				<FilePlus2 size={14} /> Stage Rule
			</button>
		</section>

		{#if stagedRules.length}
			<section class="panel">
				<h2>Staged This Session <span class="count">{stagedRules.length}</span></h2>
				<div class="table-wrap">
					<table>
						<thead><tr><th>Name</th><th>Source → Destination</th><th>App</th><th>Action</th><th></th></tr></thead>
						<tbody>
							{#each stagedRules as r (r.name)}
								<tr>
									<td>{r.name}</td>
									<td class="mono">{r.source} → {r.destination}</td>
									<td>{r.application}</td>
									<td><span class="action {actionClass(r.action)}">{r.action}</span></td>
									<td>
										<button class="link danger" onclick={() => deleteRule(r.name)}><Trash2 size={12} /></button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
				<p class="hint">
					This list reflects rules staged in this session only — it is not the full candidate diff.
					Use Config History to compare candidate against a snapshot.
				</p>
			</section>
		{/if}
	{/if}

	<!-- ── Simulate ─────────────────────────────────────────────────────── -->
	{#if activeLens === 'simulate'}
		{#if phantomStatus}
			<div class="stat-grid">
				<StatCard label="Config Loaded" value={phantomStatus.loaded ? 'Yes' : 'No'} color={phantomStatus.loaded ? 'green' : 'red'} />
				<StatCard label="Rules" value={phantomStatus.rule_count ?? '—'} color="cyan" />
				<StatCard label="Zones" value={phantomStatus.zone_count ?? '—'} color="violet" />
			</div>
		{/if}

		<section class="panel">
			<h2>Simulate Flow</h2>
			<div class="form-grid">
				<label class="field col"><span>Source IP</span><input bind:value={simFlow.source_ip} placeholder="10.1.1.5" /></label>
				<label class="field col"><span>Destination IP</span><input bind:value={simFlow.destination_ip} placeholder="10.2.2.10" /></label>
				<label class="field col"><span>Port</span><input bind:value={simFlow.destination_port} /></label>
				<label class="field col">
					<span>Protocol</span>
					<select bind:value={simFlow.protocol}>
						<option value="tcp">TCP</option><option value="udp">UDP</option><option value="icmp">ICMP</option>
					</select>
				</label>
				<label class="field col"><span>Application</span><input bind:value={simFlow.application} /></label>
			</div>
			<button class="primary" onclick={runSimulation} disabled={busy}>
				<Play size={14} /> {busy ? 'Simulating…' : 'Simulate'}
			</button>
		</section>

		{#if simResult}
			<section class="panel">
				<h2>Simulation Result</h2>
				<div class="result-card {actionClass(simResult.action)}">
					<strong>{simResult.matched_rule ?? simResult.rule ?? 'No matching rule'}</strong>
					<p>
						Action <span class="action {actionClass(simResult.action)}">{simResult.action ?? 'default'}</span>
						{#if simResult.from_zone}· {simResult.from_zone} → {simResult.to_zone}{/if}
					</p>
				</div>
				{#if simResult.trace?.length}
					<h3>Evaluation Trace</h3>
					<ol class="trace">
						{#each simResult.trace.slice(0, 60) as step}
							<li>{typeof step === 'string' ? step : (step.message ?? step.rule ?? '—')}</li>
						{/each}
					</ol>
				{/if}
			</section>
		{/if}
	{/if}

	<!-- ── Requests ─────────────────────────────────────────────────────── -->
	{#if activeLens === 'requests'}
		<p class="lens-intro">
			Parses a plain-language firewall request into the zones, objects, and rule shape it implies,
			resolving hostnames and mapping addresses to zones along the way.
		</p>
		<section class="panel">
			<h2>Request</h2>
			<textarea
				rows="4"
				bind:value={requestText}
				placeholder="e.g. Allow 10.1.1.0/24 to reach db-prod-01 on TCP 1433 for the billing migration"
			></textarea>
			<button class="primary" onclick={processRequest} disabled={busy || !requestText.trim()}>
				<GitPullRequest size={14} /> {busy ? 'Processing…' : 'Process Request'}
			</button>
		</section>

		{#if requestResult}
			<section class="panel">
				<h2>Parsed Result</h2>
				<div class="kv-grid">
					{#each Object.entries(requestResult) as [k, v]}
						{#if typeof v !== 'object'}
							<div class="kv"><span>{k.replace(/_/g, ' ')}</span><strong>{String(v)}</strong></div>
						{/if}
					{/each}
				</div>
				{#if requestResult.resolved_hosts?.length}
					<h3>Resolved Hosts</h3>
					<div class="table-wrap">
						<table>
							<thead><tr><th>Host</th><th>Address</th><th>Zone</th></tr></thead>
							<tbody>
								{#each requestResult.resolved_hosts as h}
									<tr>
										<td>{h.hostname ?? '—'}</td>
										<td class="mono">{h.address ?? h.ip ?? '—'}</td>
										<td>{h.zone ?? '—'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{/if}
	{/if}
</WorkspaceShell>

{#if pendingCommit}
	<ConfirmDialog
		open={true}
		title="Commit to Panorama"
		message="Commit {stagedRules.length} staged change(s) to Panorama. This writes the candidate configuration and makes it live on push. This cannot be undone from here — use Config History to plan a rollback."
		confirmText={busy ? 'Committing…' : 'Commit'}
		variant="danger"
		onConfirm={confirmCommit}
		onCancel={() => (pendingCommit = false)}
	/>
{/if}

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
	.field.col {
		flex-direction: column;
		align-items: flex-start;
		gap: 0.25rem;
	}
	.field.wide {
		margin-top: 0.8rem;
		width: 100%;
	}
	.field.wide input {
		width: 100%;
	}
	.field select,
	.field input,
	textarea {
		padding: 0.4rem 0.7rem;
		border-radius: 8px;
		color: #e2e8f0;
		background: var(--glass-bg);
		border: 1px solid var(--glass-border);
		font-size: 0.85rem;
		font-family: inherit;
	}
	textarea {
		width: 100%;
		resize: vertical;
	}
	.muted,
	.hint {
		font-size: 0.8rem;
		color: rgba(226, 232, 240, 0.5);
	}
	.hint {
		margin: 0.7rem 0 0;
	}
	.hint code {
		padding: 0.05rem 0.3rem;
		border-radius: 4px;
		background: rgba(148, 163, 184, 0.12);
	}
	.staged {
		padding: 0.25rem 0.65rem;
		border-radius: 999px;
		font-size: 0.78rem;
		color: var(--neon-electric);
		background: rgba(0, 255, 170, 0.1);
		border: 1px solid rgba(0, 255, 170, 0.3);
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
		margin-top: 0.9rem;
		color: var(--neon-electric);
		border-color: rgba(0, 255, 170, 0.4);
	}
	.toolbar button.primary {
		margin-top: 0;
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
		background: transparent;
		border-color: transparent;
		color: rgba(226, 232, 240, 0.65);
	}
	button.link.danger:hover {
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
		color: rgba(226, 232, 240, 0.8);
		background: rgba(148, 163, 184, 0.07);
		border: 1px solid var(--glass-border);
	}
	.notice.error {
		color: #fca5a5;
		background: rgba(239, 68, 68, 0.08);
		border-color: rgba(239, 68, 68, 0.25);
	}

	.stat-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
		gap: 0.9rem;
		margin-bottom: 1.5rem;
	}
	.form-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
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

	.result-card {
		padding: 0.9rem 1rem;
		border-radius: 10px;
		background: rgba(148, 163, 184, 0.05);
		border-left: 3px solid rgba(148, 163, 184, 0.4);
	}
	.result-card.ok {
		border-left-color: #00ffaa;
	}
	.result-card.bad {
		border-left-color: #ff3366;
	}
	.result-card strong {
		font-size: 0.95rem;
		color: #e2e8f0;
	}
	.result-card p {
		margin: 0.35rem 0 0;
		font-size: 0.82rem;
		color: rgba(226, 232, 240, 0.65);
	}

	.trace {
		margin: 0;
		padding-left: 1.2rem;
		font-size: 0.82rem;
		color: rgba(226, 232, 240, 0.7);
	}
	.trace li {
		margin-bottom: 0.25rem;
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
