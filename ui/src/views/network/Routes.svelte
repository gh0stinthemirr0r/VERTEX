<script lang="ts">
  // The routes a firewall has right now, and which one an address takes.
  import type { RouteState } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { count, duration, plural } from '$lib/format';
  import { finder, parseNet } from '$lib/ip';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DeviceBar from '../../parts/DeviceBar.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';

  const facts = query('device.facts', () =>
    device.firewall ? { source: device.firewall, parts: ['routes'] } : null,
  );
  const all = $derived(facts.data?.routes ?? []);
  let find = $state(router.values.find ?? '');
  let kind = $state('');
  let sort = $state<Sort | null>(null);

  const kinds = $derived.by(() => {
    const n = new Map<string, number>();
    for (const r of all) n.set(r.source, (n.get(r.source) ?? 0) + 1);
    return [...n].sort(([a], [b]) => a.localeCompare(b));
  });
  const wanted = $derived(parseNet(find));
  const fits = $derived(finder(find));
  const longest = (r: RouteState) => parseNet(r.destination)?.length ?? -1;
  const rows = $derived.by(() => {
    const found = all.filter(
      (r) =>
        (!kind || r.source === kind) &&
        fits(`${r.destination} ${r.nextHop} ${r.interface ?? ''} ${r.router} ${r.source}`, [r.destination]),
    );
    // For an address the most exact route comes first, because it is the one taken.
    return wanted ? found.toSorted((a, b) => longest(b) - longest(a)) : found;
  });
  /** The route each router takes for the address that was typed. */
  const taken = $derived.by(() => {
    const out = new Set<RouteState>();
    if (wanted?.length !== wanted?.bits || !wanted) return out;
    const routers = new Set<string>();
    for (const r of rows) {
      if (!r.active || routers.has(r.router)) continue;
      routers.add(r.router);
      for (const x of rows)
        if (x.active && x.router === r.router && x.destination === r.destination) out.add(x);
    }
    return out;
  });

  const columns: Column<RouteState>[] = [
    { id: 'destination', name: 'Destination', width: 170, grow: 1, mono: true, text: (r) => r.destination },
    { id: 'nextHop', name: 'Next hop', width: 150, grow: 1, mono: true, text: (r) => r.nextHop },
    { id: 'interface', name: 'Interface', width: 130, grow: 1, mono: true, text: (r) => r.interface },
    { id: 'source', name: 'Protocol', width: 110, text: (r) => r.source },
    { id: 'metric', name: 'Metric', width: 70, end: true, text: (r) => r.metric },
    { id: 'router', name: 'Router', width: 110, grow: 0.5, text: (r) => r.router },
    {
      id: 'age',
      name: 'Age',
      width: 110,
      end: true,
      text: (r) => (r.age ? duration(r.age) : ''),
      exact: { name: 'Age in seconds', text: (r) => r.age },
      sort: (r) => r.age,
      hint: 'How long the route has been there. A young route on an old firewall is a sign of trouble.',
    },
    {
      id: 'active',
      name: 'Active',
      width: 80,
      text: (r) => (r.active ? 'yes' : 'no'),
      hint: 'A route on standby takes over when the better one goes away',
    },
  ];

  const keep = action('device.keep', { quiet: true });
  async function remember() {
    const kept = await keep.run({ source: device.firewall, label: 'Kept while looking at routes' });
    if (kept) {
      toast.good('Kept. Compare it later under Change, Before and after.', {
        action: { name: 'Show', run: () => router.go('change/kept') },
      });
    }
  }
</script>

<DeviceBar of={facts} at={facts.data?.at} bind:find placeholder="An address, a network or a word">
  <Choice
    label="Protocol"
    bind:value={kind}
    options={[
      { value: '', name: 'All', count: all.length },
      ...kinds.map(([k, n]) => ({ value: k, name: k, count: n })),
    ]}
  />
  {#snippet actions()}
    <Button
      busy={keep.busy}
      hint="Keeps routes, neighbours, tunnels and interfaces as they are, to see later what has changed"
      onclick={() => void remember()}
    >
      Keep this state
    </Button>
    <Export
      name="{workspace.sourceName(device.firewall)}-routes"
      subject={(data) => ({
        type: 'given',
        document: asDocument(
          'Routes',
          narrowed(workspace.sourceName(device.firewall), find, kind && `only ${kind}`),
          workspace.fromLab(device.firewall),
          columns,
          rows,
          { data, sort },
        ),
      })}
    />
  {/snippet}
</DeviceBar>
{#if facts.error}<div class="p-4"><FaultNote fault={facts.error} retry={facts.refresh} /></div>
{:else}
  {#if wanted && wanted.length === wanted.bits && facts.data}
    <p class="text m-0 border-b border-line px-4 py-2 text-sm">
      {#if taken.size}
        {#each [...taken] as r, i (i)}
          {i ? ' Or ' : ''}<span class="font-mono text-xs">{find.trim()}</span>
          leaves through
          <span class="font-medium">{r.interface || r.nextHop}</span>{#if r.nextHop && r.interface}{' '}to
            <span class="font-mono text-xs">{r.nextHop}</span>{/if}, by the route to
          <span class="font-mono text-xs">{r.destination}</span> in router {r.router}.
        {/each}
      {:else}No route leads to <span class="font-mono text-xs">{find.trim()}</span>. Packets to it are
        dropped.{/if}
    </p>
  {/if}
  <Table
    name="routes"
    label="Routes"
    {rows}
    {columns}
    id={(r) => `${r.router} ${r.destination} ${r.nextHop} ${r.interface ?? ''} ${r.source}`}
    bind:sort
    look={(r) => (taken.has(r) ? 'bg-accent-wash' : r.active ? undefined : 'text-soft')}
    cells={{ active }}
  >
    {#snippet empty()}
      <Empty title={facts.loading ? 'Reading the routes' : 'No route matches'} />
    {/snippet}
  </Table>
  <div class="num border-t border-line px-4 py-1.5 text-xs text-soft">
    {plural(rows.length, 'route')}{#if rows.length !== all.length}{' '}of {count(all.length)}{/if}
  </div>
{/if}

{#snippet active(r: RouteState)}
  {#if r.active}<Badge tone="good">active</Badge>{:else}<Badge>standby</Badge>{/if}
{/snippet}
