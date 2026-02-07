<script lang="ts">
	/**
	 * W1 · Fleet — devices, health, lifecycle, and HA.
	 *
	 * Absorbs Panorama Dashboard, Panorama Inventory, Health Monitor, PAN-OS
	 * Lifecycle, and the HA lifecycle actions, plus the PA-relevant half of
	 * Healthboard and Posture (docs/07-pa-suite-consolidation.md W1).
	 *
	 * The device list is the shared spine: it loads once and every lens is a
	 * projection of it, enriched by lens-specific analyses fetched on demand.
	 *
	 * HA actions are the only mutating operations in this workspace. They are
	 * deliberately gated behind an explicit confirmation because
	 * `cntrl_ha_make_active` suspends the *peer* — on a production pair that is
	 * a real failover, not a UI toggle.
	 */
	import { onMount } from 'svelte';
	import {
		Server,
		Activity,
		Boxes,
		GitCompareArrows,
		PackageCheck,
		AlertTriangle,
		ShieldAlert
	} from 'lucide-svelte';
	import { WorkspaceShell } from '$components/templates';
	import type { Lens } from '$components/templates';
	import StatCard from '$components/molecules/StatCard.svelte';
	import ConfirmDialog from '$components/molecules/ConfirmDialog.svelte';
	import { apiClient } from '$lib/api/client';
	import { activeConnection, connectionService } from '$lib/stores/connections';

	// ── State ────────────────────────────────────────────────────────────────
	let activeLens = $state('overview');
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lensLoading = $state(false);
	let lensError = $state<string | null>(null);

	let panorama = $state<any>(null);
	let devices = $state<any[]>([]);
	let orgHealth = $state<any>(null);
	let licenses = $state<any>(null);

	let deviceHealth = $state<Record<string, any>>({});
	let lifecycle = $state<any>(null);
	let upgrades = $state<any>(null);
	let haStatus = $state<any>(null);

	// HA confirmation
	let pendingHa = $state<{ action: string; serial: string; label: string } | null>(null);
	let haBusy = $state(false);
	let haResult = $state<string | null>(null);

	const connected = $derived(devices.filter((d) => isUp(d)).length);
	const disconnected = $derived(devices.length - connected);

	const lenses: Lens[] = $derived([
		{ id: 'overview', label: 'Overview', icon: Activity },
		{ id: 'inventory', label: 'Inventory', icon: Boxes, badge: devices.length || null },
		{ id: 'health', label: 'Health', icon: ShieldAlert },
		{ id: 'lifecycle', label: 'Lifecycle', icon: PackageCheck },
		{ id: 'ha', label: 'High Availability', icon: GitCompareArrows }
	]);

	function isUp(d: any): boolean {
		const v = String(d?.connected ?? d?.['connected'] ?? d?.state ?? '').toLowerCase();
		return v === 'yes' || v === 'true' || v === 'up' || v === 'connected';
	}

	// ── Loading ──────────────────────────────────────────────────────────────

	async function loadFleet() {
		loading = true;
		error = null;
		try {
			if (!$activeConnection) await connectionService.ensurePrimaryPanorama();
			const conn = { connectionId: $activeConnection?.id };

			// The device list is required; the enrichments are not — a Panorama
			// that cannot report licences should still render an inventory.
			devices = (await apiClient.invoke<any[]>('cntrl_get_managed_firewalls', conn)) ?? [];

			const [info, org, lic] = await Promise.allSettled([
				apiClient.invoke<any>('cntrl_get_panorama_info', conn),
				apiClient.invoke<any>('cntrl_get_org_health', conn),
				apiClient.invoke<any>('cntrl_get_license_usage', conn)
			]);
			panorama = info.status === 'fulfilled' ? info.value : null;
			orgHealth = org.status === 'fulfilled' ? org.value : null;
			licenses = lic.status === 'fulfilled' ? lic.value : null;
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
			if (lens === 'lifecycle' && !lifecycle) {
				const [lc, up] = await Promise.allSettled([
					apiClient.invoke<any>('cntrl_get_lifecycle_info', conn),
					apiClient.invoke<any>('cntrl_get_upgrade_recommendations', conn)
				]);
				lifecycle = lc.status === 'fulfilled' ? lc.value : null;
				upgrades = up.status === 'fulfilled' ? up.value : null;
			}
			if (lens === 'ha' && !haStatus) {
				haStatus = await apiClient.invoke('cntrl_get_ha_status', conn);
			}
			if (lens === 'health') {
				// Health is per-device and expensive; fetch only what is missing.
				for (const d of devices.slice(0, 25)) {
					const serial = d.serial;
					if (!serial || deviceHealth[serial]) continue;
					try {
						deviceHealth[serial] = await apiClient.invoke('cntrl_get_device_health', {
							...conn,
							deviceSerial: serial
						});
					} catch {
						deviceHealth[serial] = { error: true };
					}
				}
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

	onMount(() => {
		void loadFleet();
	});

	// ── HA actions ───────────────────────────────────────────────────────────

	const HA_COMMANDS: Record<string, string> = {
		suspend: 'cntrl_ha_suspend',
		resume: 'cntrl_ha_resume',
		failover: 'cntrl_ha_failover',
		'make-active': 'cntrl_ha_make_active'
	};

	function requestHa(action: string, serial: string, label: string) {
		pendingHa = { action, serial, label };
	}

	async function confirmHa() {
		if (!pendingHa) return;
		haBusy = true;
		haResult = null;
		try {
			const cmd = HA_COMMANDS[pendingHa.action];
			if (!cmd) throw new Error(`Unknown HA action: ${pendingHa.action}`);
			await apiClient.invoke(cmd, {
				connectionId: $activeConnection?.id,
				deviceSerial: pendingHa.serial
			});
			haResult = `${pendingHa.label} completed on ${pendingHa.serial}.`;
			haStatus = null;
			await ensureLensData('ha');
		} catch (e) {
			haResult = `Failed: ${e instanceof Error ? e.message : String(e)}`;
		} finally {
			haBusy = false;
			pendingHa = null;
		}
	}

	const haWarning = $derived(
		pendingHa?.action === 'make-active'
			? 'PAN-OS has no direct "become active" operation — this suspends the HA peer, which forces a failover to this device.'
			: pendingHa?.action === 'suspend' || pendingHa?.action === 'failover'
				? 'This suspends the device, moving traffic to its HA peer.'
				: 'This returns the device to functional state in the HA pair.'
	);
</script>

<WorkspaceShell
	title="Fleet"
	subtitle="Managed firewalls, health, software lifecycle, and high availability"
	accent="var(--neon-electric)"
	icon={Server}
	{lenses}
	bind:activeLens
	{onLensChange}
	{loading}
	{error}
	empty={!loading && !error && devices.length === 0}
	emptyMessage="No managed firewalls reported by this Panorama."
	onRefresh={loadFleet}
>
	{#snippet toolbar()}
		<div class="toolbar">
			{#if panorama}
				<span class="pill">
					{panorama.hostname ?? panorama.devicename ?? 'Panorama'}
					{#if panorama['sw-version']}· {panorama['sw-version']}{/if}
				</span>
			{/if}
			<span class="muted">{devices.length} devices · {connected} up · {disconnected} down</span>
			{#if lensLoading}<span class="muted">Loading…</span>{/if}
		</div>
	{/snippet}

	{#if lensError}
		<div class="notice error"><AlertTriangle size={15} /> {lensError}</div>
	{/if}
	{#if haResult}
		<div class="notice"><GitCompareArrows size={15} /> {haResult}</div>
	{/if}

	<!-- ── Overview ─────────────────────────────────────────────────────── -->
	{#if activeLens === 'overview'}
		<div class="stat-grid">
			<StatCard label="Managed Devices" value={devices.length} color="cyan" />
			<StatCard label="Connected" value={connected} color="green" />
			<StatCard label="Disconnected" value={disconnected} color={disconnected > 0 ? 'red' : 'green'} />
			<StatCard
				label="Licences Used"
				value={licenses ? `${licenses.used ?? 0} / ${licenses.capacity ?? 0}` : '—'}
				color="violet"
			/>
		</div>

		{#if orgHealth}
			<section class="panel">
				<h2>Organisation Health</h2>
				<div class="kv-grid">
					{#each Object.entries(orgHealth) as [k, v]}
						{#if typeof v !== 'object'}
							<div class="kv"><span>{k.replace(/_/g, ' ')}</span><strong>{v}</strong></div>
						{/if}
					{/each}
				</div>
			</section>
		{/if}

		{#if disconnected > 0}
			<section class="panel">
				<h2><AlertTriangle size={15} /> Disconnected Devices</h2>
				<ul class="findings">
					{#each devices.filter((d) => !isUp(d)) as d}
						<li class="finding bad">
							<div>
								<strong>{d.hostname ?? d.serial}</strong>
								<p>{d.serial} · {d.model ?? 'unknown model'}</p>
							</div>
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	{/if}

	<!-- ── Inventory ────────────────────────────────────────────────────── -->
	{#if activeLens === 'inventory'}
		<section class="panel">
			<h2>Managed Firewalls <span class="count">{devices.length}</span></h2>
			<div class="table-wrap">
				<table>
					<thead>
						<tr><th>Hostname</th><th>Serial</th><th>Model</th><th>PAN-OS</th><th>Device Group</th><th>State</th></tr>
					</thead>
					<tbody>
						{#each devices as d (d.serial)}
							<tr>
								<td>{d.hostname ?? '—'}</td>
								<td class="mono">{d.serial ?? '—'}</td>
								<td>{d.model ?? '—'}</td>
								<td>{d['sw-version'] ?? d.sw_version ?? '—'}</td>
								<td>{d['device-group'] ?? d.device_group ?? '—'}</td>
								<td>
									<span class="state {isUp(d) ? 'ok' : 'bad'}">{isUp(d) ? 'connected' : 'down'}</span>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</section>
	{/if}

	<!-- ── Health ───────────────────────────────────────────────────────── -->
	{#if activeLens === 'health'}
		<p class="lens-intro">
			Per-device health from the Panopticus 100-point weighted scorer. Limited to the first 25
			devices per refresh — each score is a separate device query.
		</p>
		<section class="panel">
			<h2>Device Health</h2>
			<div class="table-wrap">
				<table>
					<thead><tr><th>Device</th><th>Score</th><th>Status</th><th>Notes</th></tr></thead>
					<tbody>
						{#each devices.slice(0, 25) as d (d.serial)}
							{@const h = deviceHealth[d.serial]}
							<tr>
								<td>{d.hostname ?? d.serial}</td>
								<td>
									{#if h?.error}
										<span class="state bad">error</span>
									{:else if h?.health_score != null || h?.score != null}
										{Math.round(h.health_score ?? h.score)}%
									{:else}
										<span class="muted">—</span>
									{/if}
								</td>
								<td>{h?.status ?? '—'}</td>
								<td class="detail">{h?.summary ?? h?.message ?? '—'}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</section>
	{/if}

	<!-- ── Lifecycle ────────────────────────────────────────────────────── -->
	{#if activeLens === 'lifecycle'}
		{#if lifecycle || upgrades}
			{#if upgrades?.recommendations?.length}
				<section class="panel">
					<h2>Upgrade Recommendations</h2>
					<ul class="findings">
						{#each upgrades.recommendations as r}
							<li class="finding warn">
								<PackageCheck size={14} />
								<div>
									<strong>{r.device ?? r.serial ?? 'Device'}</strong>
									<p>{r.current_version ?? '?'} → {r.recommended_version ?? '?'} · {r.reason ?? ''}</p>
								</div>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
			{#if lifecycle}
				<section class="panel">
					<h2>Software Versions</h2>
					<div class="kv-grid">
						{#each Object.entries(lifecycle) as [k, v]}
							{#if typeof v !== 'object'}
								<div class="kv"><span>{k.replace(/_/g, ' ')}</span><strong>{v}</strong></div>
							{/if}
						{/each}
					</div>
				</section>
			{/if}
		{:else if !lensLoading}
			<p class="muted">No lifecycle data available.</p>
		{/if}
	{/if}

	<!-- ── High Availability ────────────────────────────────────────────── -->
	{#if activeLens === 'ha'}
		<p class="lens-intro">
			HA actions change live traffic paths. Each requires explicit confirmation, and
			<strong>Make Active</strong> works by suspending the peer — there is no direct
			"become active" operation in PAN-OS.
		</p>
		<section class="panel">
			<h2>HA Pairs</h2>
			{#if haStatus?.pairs?.length || haStatus?.devices?.length}
				<div class="table-wrap">
					<table>
						<thead><tr><th>Device</th><th>State</th><th>Peer</th><th>Actions</th></tr></thead>
						<tbody>
							{#each haStatus.pairs ?? haStatus.devices ?? [] as p}
								<tr>
									<td>{p.hostname ?? p.serial ?? '—'}</td>
									<td><span class="state {String(p.state ?? '').includes('active') ? 'ok' : 'warn'}">{p.state ?? '—'}</span></td>
									<td class="mono">{p.peer ?? p.peer_serial ?? '—'}</td>
									<td class="actions">
										<button onclick={() => requestHa('suspend', p.serial, 'Suspend')}>Suspend</button>
										<button onclick={() => requestHa('resume', p.serial, 'Resume')}>Resume</button>
										<button class="danger" onclick={() => requestHa('make-active', p.serial, 'Make Active')}>
											Make Active
										</button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else if !lensLoading}
				<p class="muted">No HA pairs reported.</p>
			{/if}
		</section>
	{/if}
</WorkspaceShell>

{#if pendingHa}
	<ConfirmDialog
		open={true}
		title="Confirm {pendingHa.label}"
		message="{pendingHa.label} on {pendingHa.serial}. {haWarning}"
		confirmText={haBusy ? 'Working…' : pendingHa.label}
		variant="danger"
		onConfirm={confirmHa}
		onCancel={() => (pendingHa = null)}
	/>
{/if}

<style>
	.toolbar {
		display: flex;
		align-items: center;
		gap: 1rem;
		flex-wrap: wrap;
	}
	.pill {
		padding: 0.3rem 0.75rem;
		border-radius: 999px;
		font-size: 0.8rem;
		color: var(--neon-cyan-pure);
		background: rgba(0, 245, 255, 0.08);
		border: 1px solid var(--glass-border);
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
	}
	.mono {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, monospace;
		font-size: 0.79rem;
	}
	.detail {
		max-width: 40ch;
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

	.actions {
		display: flex;
		gap: 0.35rem;
		flex-wrap: wrap;
	}
	.actions button {
		padding: 0.25rem 0.6rem;
		border-radius: 6px;
		cursor: pointer;
		font-size: 0.75rem;
		color: #cbd5e1;
		background: rgba(148, 163, 184, 0.08);
		border: 1px solid var(--glass-border);
		transition: all 0.18s var(--ease-racing);
	}
	.actions button:hover {
		color: #fff;
		border-color: var(--neon-cyan-pure);
	}
	.actions button.danger:hover {
		color: #ff3366;
		border-color: #ff3366;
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
		font-size: 0.8rem;
		color: rgba(226, 232, 240, 0.6);
	}
	.finding.bad {
		border-left-color: #ff3366;
	}
	.finding.warn {
		border-left-color: #ffaa00;
	}
</style>
