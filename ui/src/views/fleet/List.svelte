<script lang="ts">
  // Every device in a line: what it is, whether it answers and how it is.
  import HeartPulse from '@lucide/svelte/icons/heart-pulse';
  import Server from '@lucide/svelte/icons/server';
  import type { Health, Source } from '$lib/contract';
  import { byGrade, fleet, gradeRank, unread } from '$lib/fleet.svelte';
  import { ago, plural } from '$lib/format';
  import { attempt } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import type { Column, Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import SourceMark from '../../parts/SourceMark.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Page from '../../ui/Page.svelte';
  import Progress from '../../ui/Progress.svelte';
  import Table from '../../ui/Table.svelte';

  interface Row {
    source: Source;
    health: Health[] | null;
    worst: Health | null;
    problem: string;
    at: number;
    alerts: number;
    /** It is watched, but has not said anything. */
    unheard: boolean;
    /** How much of its state could not be read. */
    unread: number;
  }

  let find = $state('');
  let only = $state<'all' | 'attention' | 'silent' | 'unknown'>('all');
  let sort = $state<Sort | null>({ id: 'health', down: true });
  let ticked = $state(new Set<string>());

  const rows = $derived<Row[]>(
    workspace.devices.map((source) => {
      const l = fleet.looked[source.id];
      const health = l?.check.facts ? l.check.health : null;
      const bad = byGrade(health ?? []).find((h) => h.grade === 'bad' || h.grade === 'attention');
      return {
        source,
        health,
        worst: bad ?? null,
        problem: l?.check.problem ?? (source.state.reachable === false ? source.state.problem : ''),
        at: l?.at ?? 0,
        alerts: workspace.watched.find((w) => w.source === source.id)?.alerts.length ?? 0,
        unheard: workspace.unheard.some((w) => w.source === source.id),
        unread: unread(l?.check).length,
      };
    }),
  );
  const kinds = $derived([
    { id: 'all', name: 'All', rows },
    { id: 'attention', name: 'Need attention', rows: rows.filter((r) => r.worst || r.alerts) },
    { id: 'silent', name: 'No answer', rows: rows.filter((r) => r.problem) },
    { id: 'unknown', name: 'Not checked', rows: rows.filter((r) => !r.health && !r.problem) },
  ] as const);
  const shown = $derived(
    (kinds.find((k) => k.id === only)?.rows ?? rows).filter((r) =>
      [r.source.name, r.source.model, r.source.version, r.source.address, ...r.source.groups]
        .join(' ')
        .toLowerCase()
        .includes(find.trim().toLowerCase()),
    ),
  );
  const chosen = $derived(ticked.size ? [...ticked] : shown.map((r) => r.source.id));

  const number = (h: Health[] | null, grade: 'bad' | 'attention') =>
    (h ?? []).filter((x) => x.grade === grade).length;
  const rank = (r: Row) =>
    r.problem ? 1000 : r.worst ? gradeRank(r.worst.grade) * 100 + (r.health?.length ?? 0) : r.health ? 1 : 0;
  const said = (r: Row) =>
    r.problem
      ? 'No answer'
      : !r.health
        ? ''
        : [
            number(r.health, 'bad') ? plural(number(r.health, 'bad'), 'problem') : '',
            number(r.health, 'attention') ? plural(number(r.health, 'attention'), 'warning') : '',
          ]
            .filter(Boolean)
            .join(', ') || (r.unread ? 'Partly checked' : 'In order');

  const columns: Column<Row>[] = [
    { id: 'name', name: 'Device', width: 160, grow: 1, text: (r) => r.source.name },
    { id: 'health', name: 'Health', width: 140, text: said, sort: rank },
    {
      id: 'what',
      name: 'Most important',
      width: 200,
      grow: 3,
      text: (r) => (r.problem ? r.problem : r.worst ? `${r.worst.title}: ${r.worst.summary}` : ''),
    },
    { id: 'group', name: 'Device group', width: 120, grow: 1, text: (r) => r.source.groups.join(', ') },
    { id: 'model', name: 'Model', width: 90, text: (r) => r.source.model },
    { id: 'version', name: 'PAN-OS', width: 80, text: (r) => r.source.version },
    { id: 'role', name: 'Pair', width: 80, text: (r) => r.source.role },
    { id: 'policy', name: 'Policy', width: 90, text: (r) => r.source.policyStatus },
    { id: 'content', name: 'Content', width: 100, text: (r) => r.source.applications, hidden: true },
    { id: 'address', name: 'Address', width: 120, mono: true, text: (r) => r.source.address, hidden: true },
    { id: 'serial', name: 'Serial', width: 130, mono: true, text: (r) => r.source.serial, hidden: true },
    { id: 'live', name: 'Watched', width: 90, text: (r) => (r.source.watched ? r.alerts : null) },
    { id: 'at', name: 'Checked', width: 100, text: (r) => (r.at ? ago(r.at) : ''), sort: (r) => r.at },
  ];

  async function watch(on: boolean) {
    await attempt('observe.switch', { sources: chosen, on });
    await workspace.reload();
  }
</script>

<Page title="Fleet" about={plural(workspace.devices.length, 'device')}>
  {#snippet actions()}
    {#if workspace.devices.length}
      <Export name="fleet" subject={() => ({ type: 'fleet', sources: chosen })} />
      <Button kind="main" icon={HeartPulse} busy={fleet.busy} onclick={() => void fleet.check(chosen)}>
        {ticked.size ? `Check ${plural(ticked.size, 'device')}` : 'Check health'}
      </Button>
    {/if}
  {/snippet}
  {#if !workspace.devices.length}
    <Empty
      icon={Server}
      title="No device is connected"
      text="Connect Panorama to see every firewall it manages, or a firewall on its own."
    >
      <Button kind="main" onclick={() => router.go('connections', { add: true })}>Connect a device</Button>
    </Empty>
  {:else}
    <div class="flex flex-wrap items-center gap-1.5 border-b border-line px-4 py-2">
      <input class="field w-56" placeholder="Find" aria-label="Find a device" bind:value={find} />
      {#each kinds as k (k.id)}
        <button
          type="button"
          class="btn btn-small {only === k.id ? 'border-accent bg-accent-wash' : ''}"
          aria-pressed={only === k.id}
          onclick={() => (only = k.id)}
        >
          {k.name} <span class="num text-faint">{k.rows.length}</span>
        </button>
      {/each}
      <span class="flex-1"></span>
      {#if ticked.size}
        <Button small onclick={() => void watch(true)}>Watch them</Button>
        <Button small onclick={() => void watch(false)}>Stop watching</Button>
      {/if}
    </div>
    {#if fleet.busy}
      <div class="border-b border-line px-4 py-2"><Progress of={fleet.progress} stop={fleet.stop} /></div>
    {/if}
    <Table
      name="fleet"
      label="Devices"
      rows={shown}
      {columns}
      id={(r) => r.source.id}
      bind:sort
      {ticked}
      ontick={(ids, on) => {
        const next = new Set(ticked);
        for (const id of ids)
          if (on) next.add(id);
          else next.delete(id);
        ticked = next;
      }}
      leaves
      onselect={(r) => router.go('fleet', { device: r.source.id })}
      cells={{ name: nameCell, health: healthCell, policy: policyCell, live: liveCell }}
      height={34}
    />
  {/if}
</Page>

{#snippet nameCell(r: Row)}
  <span class="flex min-w-0 items-center gap-2">
    <SourceMark source={r.source} /><span class="truncate font-medium">{workspace.plainName(r.source)}</span>
    {#if r.source.lab}<Badge tone="warn">LAB</Badge>{/if}
  </span>
{/snippet}
{#snippet healthCell(r: Row)}
  {#if r.problem}<Badge tone="bad">No answer</Badge>
  {:else if r.health}
    {const [bad, warn] = $derived([number(r.health, 'bad'), number(r.health, 'attention')])}
    <span class="flex gap-1">
      {#if bad}<Badge tone="bad">{plural(bad, 'problem')}</Badge>{/if}
      {#if warn}<Badge tone="warn">{plural(warn, 'warning')}</Badge>{/if}
      {#if bad || warn}{:else if r.unread}
        <Badge hint="{plural(r.unread, 'thing')} could not be read">Partly checked</Badge>
      {:else}<Badge tone="good">In order</Badge>{/if}
    </span>
  {:else}<span class="text-xs text-faint">Not checked</span>{/if}
{/snippet}
{#snippet policyCell(r: Row)}
  {#if r.source.policyStatus && r.source.policyStatus !== 'In Sync'}
    <Badge tone="warn">{r.source.policyStatus}</Badge>
  {:else}<span class="text-soft">{r.source.policyStatus ?? ''}</span>{/if}
{/snippet}
{#snippet liveCell(r: Row)}
  {#if !r.source.watched}<span class="text-xs text-faint">–</span>
  {:else if r.alerts}<Badge tone="warn">{plural(r.alerts, 'alert')}</Badge>
  {:else if r.unheard}<span class="text-xs text-soft">Not read</span>
  {:else}<span class="text-xs text-good">Calm</span>{/if}
{/snippet}
