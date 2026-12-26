<script lang="ts">
  // BGP neighbours, and what is learned from and told to each of them.
  import type { BgpPeerState, BgpRoute, BgpTable } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { count, duration, plural } from '$lib/format';
  import { finder } from '$lib/ip';
  import { query } from '$lib/query.svelte';
  import { href, router } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DeviceBar from '../../parts/DeviceBar.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Section from '../../ui/Section.svelte';
  import Table from '../../ui/Table.svelte';

  type View = 'peers' | BgpTable;
  const view = $derived<View>(
    (['local', 'received', 'advertised'] as const).find((t) => t === router.values.view) ?? 'peers',
  );
  const peer = $derived(router.values.peer ?? '');
  const facts = query('device.facts', () =>
    device.firewall ? { source: device.firewall, parts: ['bgp'] } : null,
  );
  const routes = query('network.bgpRoutes', () =>
    device.firewall && view !== 'peers' ? { source: device.firewall, table: view } : null,
  );
  let find = $state('');
  let sort = $state<Sort | null>(null);
  let routeSort = $state<Sort | null>(null);
  const fits = $derived(finder(find));

  const up = (p: BgpPeerState) => p.state.toLowerCase() === 'established';
  const peers = $derived(
    (facts.data?.bgp ?? []).filter((p) =>
      fits(`${p.name} ${p.group} ${p.address} ${p.remoteAs} ${p.router} ${p.state}`, [
        p.address.split(':')[0] ?? '',
      ]),
    ),
  );
  const one = $derived(facts.data?.bgp?.find((p) => p.name === peer));
  const rows = $derived(
    (routes.data ?? []).filter(
      (r) => (!peer || r.peer === peer) && fits(`${r.prefix} ${r.nextHop} ${r.peer} ${r.asPath}`, [r.prefix]),
    ),
  );

  const peerColumns: Column<BgpPeerState>[] = [
    { id: 'name', name: 'Neighbour', width: 160, grow: 1, text: (p) => p.name },
    { id: 'state', name: 'State', width: 110, text: (p) => p.state, sort: (p) => (up(p) ? 1 : 0) },
    {
      id: 'for',
      name: 'Up for',
      width: 110,
      end: true,
      text: (p) => duration(p.secondsInState),
      exact: { name: 'Seconds in this state', text: (p) => p.secondsInState },
      sort: (p) => p.secondsInState,
    },
    { id: 'address', name: 'Address', width: 140, grow: 1, mono: true, text: (p) => p.address },
    { id: 'as', name: 'AS', width: 80, end: true, mono: true, text: (p) => p.remoteAs },
    { id: 'received', name: 'Received', width: 80, end: true, text: (p) => p.received },
    { id: 'accepted', name: 'Accepted', width: 80, end: true, text: (p) => p.accepted },
    { id: 'advertised', name: 'Advertised', width: 90, end: true, text: (p) => p.advertised },
    {
      id: 'flaps',
      name: 'Flaps',
      width: 70,
      end: true,
      text: (p) => p.flaps,
      hint: 'How often the session has been lost since the firewall started',
    },
    { id: 'error', name: 'Last error', width: 180, grow: 1, text: (p) => p.lastError },
    { id: 'group', name: 'Group', width: 110, text: (p) => p.group, hidden: true },
    { id: 'router', name: 'Router', width: 100, text: (p) => p.router },
  ];
  const routeColumns: Column<BgpRoute>[] = [
    { id: 'prefix', name: 'Network', width: 170, grow: 1, mono: true, text: (r) => r.prefix },
    { id: 'best', name: '', width: 55, text: (r) => (r.best ? 'best' : ''), sort: (r) => r.best },
    { id: 'nextHop', name: 'Next hop', width: 140, grow: 1, mono: true, text: (r) => r.nextHop },
    { id: 'peer', name: 'Neighbour', width: 140, grow: 1, text: (r) => r.peer },
    {
      id: 'asPath',
      name: 'AS path',
      width: 170,
      grow: 1,
      mono: true,
      text: (r) => r.asPath,
      sort: (r) => r.asPath.split(' ').length,
    },
    { id: 'preference', name: 'Local pref', width: 90, end: true, text: (r) => r.localPreference },
    { id: 'med', name: 'MED', width: 65, end: true, text: (r) => r.med },
    { id: 'origin', name: 'Origin', width: 80, text: (r) => r.origin },
    { id: 'flaps', name: 'Flaps', width: 70, end: true, text: (r) => r.flaps },
    { id: 'router', name: 'Router', width: 100, text: (r) => r.router, hidden: true },
  ];
  const here = $derived(workspace.sourceName(device.firewall));
  const tables: Record<BgpTable, string> = {
    local: 'BGP routes in the local RIB',
    received: 'BGP routes received',
    advertised: 'BGP routes advertised',
  };
</script>

<DeviceBar
  of={view === 'peers' ? facts : routes}
  at={facts.data?.at}
  bind:find
  placeholder="An address, a network or a word"
>
  <Choice
    label="Show"
    value={view}
    onchange={(v) => router.set({ view: v === 'peers' ? null : v })}
    options={[
      { value: 'peers', name: 'Neighbours', count: facts.data?.bgp?.length },
      { value: 'local', name: 'Local RIB' },
      { value: 'received', name: 'Received' },
      { value: 'advertised', name: 'Advertised' },
    ]}
  />
  {#if view !== 'peers' && peer}
    <button type="button" class="tag" onclick={() => router.set({ peer: null })}>only {peer} ×</button>
  {/if}
  {#snippet actions()}
    <Export
      name="{here}-bgp"
      subject={(data) => {
        const lab = workspace.fromLab(device.firewall);
        const about = narrowed(here, find, view !== 'peers' && peer ? `only ${peer}` : '');
        return {
          type: 'given',
          document:
            view === 'peers'
              ? asDocument('BGP neighbours', about, lab, peerColumns, peers, { data, sort })
              : asDocument(tables[view], about, lab, routeColumns, rows, { data, sort: routeSort }),
        };
      }}
    />
  {/snippet}
</DeviceBar>
{#if view === 'peers'}
  {#if facts.error}<div class="p-4"><FaultNote fault={facts.error} retry={facts.refresh} /></div>
  {:else}
    <div class="panes">
      <div class="flex min-h-52 min-w-0 flex-1 flex-col">
        <Table
          name="bgp-peers"
          label="BGP neighbours"
          rows={peers}
          columns={peerColumns}
          id={(p) => `${p.router} ${p.name}`}
          bind:sort
          cells={{ state: status, flaps }}
          selected={one ? `${one.router} ${one.name}` : null}
          onselect={(p) => router.set({ peer: p.name })}
          onopen={(p) => router.set({ peer: p.name, view: 'received' })}
        >
          {#snippet empty()}
            <Empty title={facts.loading ? 'Reading the neighbours' : 'This firewall has no BGP neighbours'} />
          {/snippet}
        </Table>
      </div>
      {#if one}
        <aside
          class="scroll shrink-0 border-t border-line @4xl:w-88 @4xl:border-t-0 @4xl:border-l"
          aria-label={one.name}
        >
          <Section title={one.name}>
            <Facts
              facts={[
                ['State', `${one.state}, for ${duration(one.secondsInState)}`],
                ['Address', one.address, true],
                ['Here', one.localAddress, true],
                ['Their AS', one.remoteAs, true],
                ['Group', one.group],
                ['Router', one.router],
                ['Received', `${plural(one.received, 'network')}, ${count(one.accepted)} accepted`],
                ['Advertised', plural(one.advertised, 'network')],
                ['Flaps', one.flaps ? plural(one.flaps, 'time') : 'none since the firewall started'],
                ['Last error', one.lastError],
              ]}
            />
            <div class="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-sm">
              <button type="button" class="link" onclick={() => router.set({ view: 'received' })}>
                Routes received
              </button>
              <button type="button" class="link" onclick={() => router.set({ view: 'advertised' })}>
                Routes advertised
              </button>
            </div>
            {#if one.received > 0 && one.accepted < one.received}
              <p class="text mt-3 mb-0 text-sm text-soft">
                {plural(one.received - one.accepted, 'received route is', 'received routes are')} refused by an
                import rule.
              </p>
            {/if}
            {#if !up(one) || one.flaps > 3}
              <a
                class="link mt-3 inline-block text-sm"
                href={href('diagnose', { id: 'bgp-down', source: device.firewall })}
              >
                Find out why, step by step
              </a>
            {/if}
          </Section>
        </aside>
      {/if}
    </div>
  {/if}
{:else if routes.error}<div class="p-4"><FaultNote fault={routes.error} retry={routes.refresh} /></div>
{:else}
  <Table
    name="bgp-routes"
    label="BGP routes"
    {rows}
    columns={routeColumns}
    bind:sort={routeSort}
    id={(r) => `${r.router} ${r.prefix} ${r.peer} ${r.nextHop}`}
    cells={{ best }}
  >
    {#snippet empty()}
      <Empty title={routes.loading ? 'Reading the routes' : 'No network matches'} />
    {/snippet}
  </Table>
  <div class="num border-t border-line px-4 py-1.5 text-xs text-soft">{plural(rows.length, 'network')}</div>
{/if}

{#snippet status(p: BgpPeerState)}<Badge tone={up(p) ? 'good' : 'bad'}>{p.state}</Badge>{/snippet}
{#snippet flaps(p: BgpPeerState)}
  <span class={p.flaps > 3 ? 'font-medium text-warn' : ''}>{count(p.flaps)}</span>
{/snippet}
{#snippet best(r: BgpRoute)}{#if r.best}<Badge tone="good">best</Badge>{/if}{/snippet}
