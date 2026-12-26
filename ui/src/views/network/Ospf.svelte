<script lang="ts">
  // OSPF neighbours and the link-state database.
  import type { OspfLsa, OspfNeighbour } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { duration, plural } from '$lib/format';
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
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';

  const database = $derived(router.values.view === 'database');
  const facts = query('device.facts', () =>
    device.firewall ? { source: device.firewall, parts: ['ospf'] } : null,
  );
  const lsas = query('network.ospfDatabase', () => (database && device.firewall) || null);
  let find = $state('');
  let kind = $state('');
  let sort = $state<Sort | null>(null);
  let lsaSort = $state<Sort | null>(null);
  const fits = $derived(finder(find));

  const neighbours = $derived(
    (facts.data?.ospf ?? []).filter((n) =>
      fits(`${n.address} ${n.routerId} ${n.area} ${n.state} ${n.router}`, [n.address, n.routerId]),
    ),
  );
  /** With the other routers of a network that only two of them lead, 2-way is as it should be. */
  const well = (n: OspfNeighbour) => /full|2-?way/i.test(n.state);
  const kinds = $derived([...new Set((lsas.data ?? []).map((l) => l.kind))].sort());
  const rows = $derived(
    (lsas.data ?? []).filter(
      (l) =>
        (!kind || l.kind === kind) &&
        fits(`${l.kind} ${l.linkId} ${l.advertisedBy} ${l.area}`, [l.linkId, l.advertisedBy]),
    ),
  );

  const columns: Column<OspfNeighbour>[] = [
    { id: 'routerId', name: 'Router ID', width: 140, grow: 1, mono: true, text: (n) => n.routerId },
    { id: 'state', name: 'State', width: 110, text: (n) => n.state, sort: (n) => (well(n) ? 1 : 0) },
    { id: 'address', name: 'Address', width: 140, grow: 1, mono: true, text: (n) => n.address },
    { id: 'area', name: 'Area', width: 110, mono: true, text: (n) => n.area },
    { id: 'priority', name: 'Priority', width: 80, end: true, text: (n) => n.priority },
    {
      id: 'dead',
      name: 'Dead timer',
      width: 130,
      end: true,
      text: (n) => `${n.deadIn} s`,
      exact: { name: 'Dead timer in seconds', text: (n) => n.deadIn },
      sort: (n) => n.deadIn,
      hint: 'If nothing is heard from the neighbour for this long, it is taken for dead',
    },
    { id: 'router', name: 'Router', width: 110, text: (n) => n.router },
  ];
  const lsaColumns: Column<OspfLsa>[] = [
    { id: 'kind', name: 'Kind', width: 130, text: (l) => l.kind },
    { id: 'linkId', name: 'Link ID', width: 150, grow: 1, mono: true, text: (l) => l.linkId },
    { id: 'by', name: 'Advertised by', width: 150, grow: 1, mono: true, text: (l) => l.advertisedBy },
    { id: 'area', name: 'Area', width: 110, mono: true, text: (l) => l.area },
    {
      id: 'age',
      name: 'Age',
      width: 100,
      end: true,
      text: (l) => duration(l.age),
      exact: { name: 'Age in seconds', text: (l) => l.age },
      sort: (l) => l.age,
      hint: 'Refreshed every half hour. One that is always young keeps changing.',
    },
    { id: 'sequence', name: 'Sequence', width: 120, mono: true, text: (l) => l.sequence },
    { id: 'router', name: 'Router', width: 110, text: (l) => l.router },
  ];
  const here = $derived(workspace.sourceName(device.firewall));
</script>

<DeviceBar of={database ? lsas : facts} at={facts.data?.at} bind:find placeholder="An address or a word">
  <Choice
    label="Show"
    value={database ? 'database' : 'neighbours'}
    onchange={(v) => router.set({ view: v === 'database' ? v : null })}
    options={[
      { value: 'neighbours', name: 'Neighbours', count: facts.data?.ospf?.length },
      { value: 'database', name: 'Database' },
    ]}
  />
  {#if database}
    <select class="field w-auto" aria-label="Kind" bind:value={kind}>
      <option value="">Every kind</option>
      {#each kinds as k (k)}<option value={k}>{k}</option>{/each}
    </select>
  {/if}
  {#snippet actions()}
    <Export
      name="{here}-ospf"
      subject={(data) => {
        const lab = workspace.fromLab(device.firewall);
        const about = narrowed(here, find, database && kind && `only ${kind}`);
        return {
          type: 'given',
          document: database
            ? asDocument('OSPF database', about, lab, lsaColumns, rows, { data, sort: lsaSort })
            : asDocument('OSPF neighbours', about, lab, columns, neighbours, { data, sort }),
        };
      }}
    />
  {/snippet}
</DeviceBar>
{#if database}
  {#if lsas.error}<div class="p-4"><FaultNote fault={lsas.error} retry={lsas.refresh} /></div>
  {:else}
    <Table
      name="ospf-database"
      label="Link-state database"
      {rows}
      columns={lsaColumns}
      bind:sort={lsaSort}
      id={(l) => `${l.router} ${l.area} ${l.kind} ${l.linkId} ${l.advertisedBy}`}
    >
      {#snippet empty()}<Empty
          title={lsas.loading ? 'Reading the database' : 'The database is empty'}
        />{/snippet}
    </Table>
    <div class="num border-t border-line px-4 py-1.5 text-xs text-soft">
      {plural(rows.length, 'entry', 'entries')}
    </div>
  {/if}
{:else if facts.error}<div class="p-4"><FaultNote fault={facts.error} retry={facts.refresh} /></div>
{:else}
  <Table
    name="ospf"
    label="OSPF neighbours"
    rows={neighbours}
    {columns}
    id={(n) => `${n.router} ${n.address}`}
    bind:sort
    cells={{ state: status }}
  >
    {#snippet empty()}
      <Empty title={facts.loading ? 'Reading the neighbours' : 'This firewall has no OSPF neighbours'} />
    {/snippet}
  </Table>
  {#if neighbours.some((n) => !well(n))}
    <p class="m-0 border-t border-line px-4 py-2 text-sm">
      A neighbour does not come up.
      <a class="link" href={href('diagnose', { id: 'ospf-down', source: device.firewall })}>
        Find out why, step by step
      </a>
    </p>
  {/if}
{/if}

{#snippet status(n: OspfNeighbour)}<Badge tone={well(n) ? 'good' : 'bad'}>{n.state}</Badge>{/snippet}
