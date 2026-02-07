<script lang="ts">
	/**
	 * W8 · Config History — snapshots, diffs, drift, and rollback.
	 *
	 * Absorbs Panorama Timewarp and the PA half of Change Replay
	 * (docs/07-pa-suite-consolidation.md W8), backed by `pa/timewarp.rs`
	 * (2,650 LOC) and the snapshot-management commands added alongside it.
	 *
	 * Rollback is planning-only here. `cntrl_generate_rollback_plan` produces
	 * the ordered steps; executing them is a Policy Forge action, deliberately
	 * kept out of a history/inspection surface.
	 */
	import { onMount } from 'svelte';
	import {
		History,
		Camera,
		GitCompare,
		Undo2,
		Activity,
		AlertTriangle,
		Lock,
		LockOpen,
		Star,
		Download,
		MessageSquarePlus
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('snapshots');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensError = $state<string | null>(null);
	let busy = $state(false);
	let notice = $state<string | null>(null);

	let snapshots = $state<any[]>([]);

	// Capture
	let newName = $state('');
	let newDescription = $state('');

	// Compare
	let compareA = $state('');
	let compareB = $state('');
	let diff = $state<any>(null);

	// Drift + rollback
	let driftBaseline = $state('');
	let driftReport = $state<any>(null);
	let rollbackTarget = $state('');
	let rollbackPlan = $state<any>(null);

	// Annotation
	let annotateFor = $state('');
	let annotationText = $state('');

	const lenses: Lens[] = $derived([
		{ id: 'snapshots', label: 'Snapshots', icon: Camera, badge: snapshots.length || null },
		{ id: 'compare', label: 'Compare', icon: GitCompare },
		{ id: 'drift', label: 'Drift', icon: Activity },
		{ id: 'rollback', label: 'Rollback Plan', icon: Undo2 }
	]);

	// ── Loading ──────────────────────────────────────────────────────────────

	async function loadSnapshots() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();
			const res = await apiClient.invoke<any>('cntrl_get_config_snapshots', {
				connectionId: $activeConnection?.id
			});
			snapshots = Array.isArray(res) ? res : (res?.snapshots ?? res?.entries ?? []);
			// Default the compare/drift selectors to the two most recent.
			if (snapshots.length >= 2) {
				compareA ||= snapshots[snapshots.length - 2]?.id ?? '';
				compareB ||= snapshots[snapshots.length - 1]?.id ?? '';
			}
			if (snapshots.length >= 1) {
				driftBaseline ||= snapshots[0]?.id ?? '';
				rollbackTarget ||= snapshots[0]?.id ?? '';
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	async function captureSnapshot() {
		if (!newName.trim()) return;
		busy = true;
		notice = null;
		lensError = null;
		try {
			const res = await apiClient.invoke<any>('cntrl_create_config_snapshot', {
				connectionId: $activeConnection?.id,
				name: newName.trim(),
				description: newDescription.trim() || undefined
			});
			notice = `Captured "${newName}" (${res?.rule_count ?? 0} rules).`;
			newName = '';
			newDescription = '';
			await loadSnapshots();
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function runCompare() {
		if (!compareA || !compareB || compareA === compareB) {
			lensError = 'Select two different snapshots to compare.';
			return;
		}
		busy = true;
		lensError = null;
		diff = null;
		try {
			diff = await apiClient.invoke('cntrl_compare_configs', {
				connectionId: $activeConnection?.id,
				version1: compareA,
				version2: compareB
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function runDrift() {
		if (!driftBaseline) return;
		busy = true;
		lensError = null;
		driftReport = null;
		try {
			driftReport = await apiClient.invoke('cntrl_detect_config_drift', {
				connectionId: $activeConnection?.id,
				id: driftBaseline
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	async function planRollback() {
		if (!rollbackTarget) return;
		busy = true;
		lensError = null;
		rollbackPlan = null;
		try {
			rollbackPlan = await apiClient.invoke('cntrl_generate_rollback_plan', {
				connectionId: $activeConnection?.id,
				targetId: rollbackTarget,
				strategy: 'full'
			});
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	// ── Snapshot actions ─────────────────────────────────────────────────────

	async function toggleLock(s: any) {
		try {
			await apiClient.invoke('cntrl_lock_config_snapshot', {
				connectionId: $activeConnection?.id,
				id: s.id,
				locked: !isLocked(s),
				reason: !isLocked(s) ? 'Locked from Config History' : undefined
			});
			await loadSnapshots();
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	async function setBaseline(s: any) {
		try {
			await apiClient.invoke('cntrl_set_baseline_snapshot', {
				connectionId: $activeConnection?.id,
				id: s.id
			});
			driftBaseline = s.id;
			notice = `"${s.name ?? s.id}" is now the drift baseline.`;
			await loadSnapshots();
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	async function exportSnapshot(s: any) {
		try {
			const res = await apiClient.invoke<any>('cntrl_export_config_snapshot', {
				connectionId: $activeConnection?.id,
				id: s.id
			});
			const blob = new Blob([res?.content ?? ''], { type: 'application/json' });
			const url = URL.createObjectURL(blob);
			const a = document.createElement('a');
			a.href = url;
			a.download = `snapshot-${s.name ?? s.id}.json`;
			a.click();
			URL.revokeObjectURL(url);
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	async function addAnnotation() {
		if (!annotateFor || !annotationText.trim()) return;
		try {
			await apiClient.invoke('cntrl_annotate_config_snapshot', {
				connectionId: $activeConnection?.id,
				id: annotateFor,
				annotation: annotationText.trim()
			});
			annotationText = '';
			annotateFor = '';
			await loadSnapshots();
		} catch (e) {
			lensError = e instanceof Error ? e.message : String(e);
		}
	}

	function isLocked(s: any): boolean {
		return Boolean(s?.metadata?.locked ?? s?.locked);
	}

	function isBaseline(s: any): boolean {
		return String(s?.metadata?.custom_fields?.baseline ?? '') === 'true';
	}

	function label(s: any): string {
		return s?.name ?? s?.metadata?.created_by ?? s?.id ?? 'snapshot';
	}

	onMount(() => {
		void loadSnapshots();
	});

	function count(v: unknown): number {
		return Array.isArray(v) ? v.length : 0;
	}
</script>

<WorkspaceShell
	title="Config History"
	subtitle="Configuration snapshots, diffs, drift detection, and rollback planning"
	accent="var(--neon-violet-bright)"
	icon={History}
	{lenses}
	{loading}
	{error}
	bind:activeLens
	empty={!loading && !error && snapshots.length === 0}
	emptyMessage="No snapshots captured yet. Take one from the Snapshots lens to start tracking config history."
	onRefresh={loadSnapshots}
>
	{#snippet toolbar()}
		<div class="toolbar">
			<span class="muted">{snapshots.length} snapshots</span>
			{#if busy}<span class="muted">Working…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="notice error"><AlertTriangle size={15} /> {lensError}</div>
	{/if}
	{#if notice}
		<div class="notice"><Camera size={15} /> {notice}</div>
	{/if}

	<!-- ── Snapshots ────────────────────────────────────────────────────── -->
	{#if activeLens === 'snapshots'}
		<section class="panel">
			<h2>Capture Snapshot</h2>
			<div class="row">
				<input class="grow" placeholder="Snapshot name" bind:value={newName} />
				<input class="grow" placeholder="Description (optional)" bind:value={newDescription} />
				<button class="primary" onclick={captureSnapshot} disabled={busy || !newName.trim()}>
					<Camera size={14} /> Capture
				</button>
			</div>
		</section>

		<section class="panel">
			<h2>Snapshots <span class="count">{snapshots.length}</span></h2>
			{#if snapshots.length}
				<div class="table-wrap">
					<table>
						<thead>
							<tr><th>Name</th><th>Captured</th><th>Rules</th><th>Flags</th><th>Actions</th></tr>
						</thead>
						<tbody>
							{#each snapshots.slice().reverse() as s (s.id)}
								<tr>
									<td>{label(s)}</td>
									<td class="mono dim">{s.created_at ?? s.timestamp ?? '—'}</td>
									<td>{s.rule_count ?? (count(s.config_data?.rules) || '—')}</td>
									<td class="flags">
										{#if isLocked(s)}<span class="flag lock"><Lock size={11} /> locked</span>{/if}
										{#if isBaseline(s)}<span class="flag base"><Star size={11} /> baseline</span>{/if}
									</td>
									<td class="actions">
										<button class="link" onclick={() => toggleLock(s)}>
											{#if isLocked(s)}<LockOpen size={12} /> Unlock{:else}<Lock size={12} /> Lock{/if}
										</button>
										<button class="link" onclick={() => setBaseline(s)}><Star size={12} /> Baseline</button>
										<button class="link" onclick={() => exportSnapshot(s)}><Download size={12} /> Export</button>
										<button class="link" onclick={() => (annotateFor = s.id)}>
											<MessageSquarePlus size={12} /> Note
										</button>
									</td>
								</tr>
								{#if annotateFor === s.id}
									<tr class="annotate-row">
										<td colspan="5">
											<div class="row">
												<input
													class="grow"
													placeholder="Annotation — e.g. pre-change baseline for CR-1234"
													bind:value={annotationText}
													onkeydown={(e) => e.key === 'Enter' && addAnnotation()}
												/>
												<button class="primary" onclick={addAnnotation}>Add</button>
												<button onclick={() => (annotateFor = '')}>Cancel</button>
											</div>
										</td>
									</tr>
								{/if}
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</section>
	{/if}

	<!-- ── Compare ──────────────────────────────────────────────────────── -->
	{#if activeLens === 'compare'}
		<section class="panel">
			<h2>Compare Snapshots</h2>
			<div class="row">
				<label class="field"><span>From</span>
					<select bind:value={compareA}>
						{#each snapshots as s (s.id)}<option value={s.id}>{label(s)}</option>{/each}
					</select>
				</label>
				<GitCompare size={16} />
				<label class="field"><span>To</span>
					<select bind:value={compareB}>
						{#each snapshots as s (s.id)}<option value={s.id}>{label(s)}</option>{/each}
					</select>
				</label>
				<button class="primary" onclick={runCompare} disabled={busy}>Compare</button>
			</div>
		</section>

		{#if diff}
			<div class="stat-grid">
				<StatCard label="Rules Added" value={count(diff.rule_changes?.added_rules)} color="green" />
				<StatCard label="Rules Removed" value={count(diff.rule_changes?.removed_rules)} color="red" />
				<StatCard label="Rules Modified" value={count(diff.rule_changes?.modified_rules)} color="yellow" />
				<StatCard label="Object Changes" value={count(diff.object_changes?.changes)} color="violet" />
			</div>

			{#each [['Added', diff.rule_changes?.added_rules, 'green'], ['Removed', diff.rule_changes?.removed_rules, 'red'], ['Modified', diff.rule_changes?.modified_rules, 'yellow']] as [heading, rows, tone]}
				{#if rows?.length}
					<section class="panel">
						<h2>{heading} Rules <span class="count">{rows.length}</span></h2>
						<ul class="changes">
							{#each rows.slice(0, 100) as r}
								<li class="change {tone}">
									<strong>{r.name ?? r.rule_name ?? '—'}</strong>
									{#if r.action}<span class="muted">· {r.action}</span>{/if}
								</li>
							{/each}
						</ul>
					</section>
				{/if}
			{/each}
		{/if}
	{/if}

	<!-- ── Drift ────────────────────────────────────────────────────────── -->
	{#if activeLens === 'drift'}
		<p class="lens-intro">
			Compares a baseline snapshot against the most recent one for the same connection, using
			the Timewarp engine's drift detection.
		</p>
		<section class="panel">
			<h2>Drift From Baseline</h2>
			<div class="row">
				<label class="field"><span>Baseline</span>
					<select bind:value={driftBaseline}>
						{#each snapshots as s (s.id)}<option value={s.id}>{label(s)}</option>{/each}
					</select>
				</label>
				<button class="primary" onclick={runDrift} disabled={busy}>Detect Drift</button>
			</div>
		</section>

		{#if driftReport}
			{#if driftReport.message}
				<div class="notice">{driftReport.message}</div>
			{/if}
			{#if driftReport.drift_items?.length || driftReport.drifts?.length}
				{@const items = driftReport.drift_items ?? driftReport.drifts ?? []}
				<section class="panel">
					<h2>Drift Items <span class="count">{items.length}</span></h2>
					<div class="table-wrap">
						<table>
							<thead><tr><th>Category</th><th>Item</th><th>Type</th><th>Severity</th><th>Description</th></tr></thead>
							<tbody>
								{#each items.slice(0, 200) as d}
									<tr>
										<td><span class="flag">{d.category ?? '—'}</span></td>
										<td>{d.item_name ?? '—'}</td>
										<td>{d.drift_type ?? '—'}</td>
										<td><span class="flag {String(d.severity ?? '').toLowerCase()}">{d.severity ?? '—'}</span></td>
										<td class="detail">{d.description ?? '—'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</section>
			{:else if !driftReport.message}
				<p class="muted">No drift detected from this baseline.</p>
			{/if}
		{/if}
	{/if}

	<!-- ── Rollback plan ────────────────────────────────────────────────── -->
	{#if activeLens === 'rollback'}
		<p class="lens-intro">
			Generates the ordered steps to return the running configuration to a chosen snapshot.
			<strong>This plans only — nothing is applied.</strong> Execution belongs in Policy Forge,
			behind its change workflow.
		</p>
		<section class="panel">
			<h2>Plan Rollback</h2>
			<div class="row">
				<label class="field"><span>Target snapshot</span>
					<select bind:value={rollbackTarget}>
						{#each snapshots as s (s.id)}<option value={s.id}>{label(s)}</option>{/each}
					</select>
				</label>
				<button class="primary" onclick={planRollback} disabled={busy}>
					<Undo2 size={14} /> Generate Plan
				</button>
			</div>
		</section>

		{#if rollbackPlan}
			<div class="stat-grid">
				<StatCard label="Steps" value={count(rollbackPlan.steps)} color="cyan" />
				<StatCard label="Strategy" value={rollbackPlan.strategy ?? 'Full'} color="violet" />
				<StatCard label="Risk" value={rollbackPlan.risk_level ?? '—'} color="yellow" />
			</div>
			{#if rollbackPlan.steps?.length}
				<section class="panel">
					<h2>Plan Steps</h2>
					<ol class="steps">
						{#each rollbackPlan.steps as s}
							<li>
								<strong>{s.name ?? 'Step'}</strong>
								<p>{s.description ?? ''}</p>
								{#if s.target}<span class="muted mono">{s.target}</span>{/if}
							</li>
						{/each}
					</ol>
				</section>
			{/if}
		{/if}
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
	.field select,
	.row input {
		padding: 0.4rem 0.7rem;
		border-radius: 8px;
		color: #e2e8f0;
		background: var(--glass-bg);
		border: 1px solid var(--glass-border);
		font-size: 0.85rem;
	}
	.grow {
		flex: 1;
		min-width: 170px;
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
		border-color: var(--neon-violet-pure);
	}
	button.primary {
		color: var(--neon-violet-pure);
		border-color: color-mix(in srgb, var(--neon-violet-pure) 45%, transparent);
	}
	button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
	button.link {
		padding: 0.2rem 0.5rem;
		font-size: 0.75rem;
		background: transparent;
		border-color: transparent;
		color: rgba(226, 232, 240, 0.7);
	}
	button.link:hover {
		color: var(--neon-violet-pure);
	}

	.notice {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding: 0.6rem 0.9rem;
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
	tr.annotate-row td {
		background: rgba(148, 163, 184, 0.04);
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
	}
	.actions,
	.flags {
		display: flex;
		gap: 0.3rem;
		flex-wrap: wrap;
	}

	.flag {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.1rem 0.45rem;
		border-radius: 5px;
		font-size: 0.72rem;
		color: #94a3b8;
		background: rgba(148, 163, 184, 0.1);
	}
	.flag.lock {
		color: #ffaa00;
		background: rgba(255, 170, 0, 0.1);
	}
	.flag.base {
		color: #00ffaa;
		background: rgba(0, 255, 170, 0.1);
	}
	.flag.critical,
	.flag.high {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.1);
	}
	.flag.medium {
		color: #ffaa00;
		background: rgba(255, 170, 0, 0.1);
	}

	.changes {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
	}
	.change {
		padding: 0.45rem 0.7rem;
		border-radius: 8px;
		font-size: 0.83rem;
		background: rgba(148, 163, 184, 0.05);
		border-left: 2px solid rgba(148, 163, 184, 0.3);
	}
	.change.green {
		border-left-color: #00ffaa;
	}
	.change.red {
		border-left-color: #ff3366;
	}
	.change.yellow {
		border-left-color: #ffaa00;
	}
	.change strong {
		color: #e2e8f0;
	}

	.steps {
		margin: 0;
		padding-left: 1.2rem;
		display: flex;
		flex-direction: column;
		gap: 0.7rem;
	}
	.steps li {
		font-size: 0.85rem;
		color: #cbd5e1;
	}
	.steps strong {
		color: #e2e8f0;
	}
	.steps p {
		margin: 0.2rem 0;
		font-size: 0.8rem;
		color: rgba(226, 232, 240, 0.6);
	}
</style>
