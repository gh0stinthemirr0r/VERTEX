<script lang="ts">
  import type { Facts, InterfaceCounters, InterfaceState } from '$lib/contract';
  import { bytes, count } from '$lib/format';
  import type { Column, Sort } from '$lib/rows.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Table from '../../ui/Table.svelte';

  let { facts }: { facts: Facts } = $props();
  type Row = InterfaceState & { counters: InterfaceCounters | undefined };

  let find = $state('');
  let sort = $state<Sort | null>(null);
  const rows = $derived<Row[]>(
    (facts.interfaces ?? [])
      .map((i) => ({ ...i, counters: facts.traffic?.find((t) => t.name === i.name) }))
      .filter((i) =>
        [i.name, i.zone, i.address, i.router].join(' ').toLowerCase().includes(find.trim().toLowerCase()),
      ),
  );
  /** One lost packet in a thousand is worth a look. */
  const many = (i: Row, lost: number) =>
    lost * 1000 > (i.counters ? i.counters.packetsReceived + i.counters.packetsSent : 0);
  const speed = (i: Row) =>
    i.up && i.speed ? `${i.speed >= 1000 ? `${i.speed / 1000} Gbit/s` : `${i.speed} Mbit/s`}` : '';
  const columns: Column<Row>[] = [
    { id: 'name', name: 'Interface', width: 130, grow: 1, mono: true, text: (i) => i.name },
    {
      id: 'up',
      name: 'Link',
      width: 80,
      text: (i) => (i.up === null ? '' : i.up ? 'Up' : 'Down'),
      sort: (i) => (i.up === null ? 2 : i.up ? 1 : 0),
    },
    { id: 'speed', name: 'Speed', width: 100, text: speed, sort: (i) => (i.up ? (i.speed ?? 0) : 0) },
    { id: 'zone', name: 'Zone', width: 120, grow: 1, text: (i) => i.zone },
    { id: 'address', name: 'Address', width: 150, grow: 1, mono: true, text: (i) => i.address },
    {
      id: 'vlan',
      name: 'VLAN',
      width: 60,
      end: true,
      text: (i) => (i.vlan ? String(i.vlan) : ''),
      sort: (i) => i.vlan,
    },
    { id: 'router', name: 'Router', width: 100, text: (i) => i.router },
    {
      id: 'in',
      name: 'Received',
      width: 90,
      end: true,
      text: (i) => (i.counters ? bytes(i.counters.received) : ''),
      sort: (i) => i.counters?.received,
    },
    {
      id: 'out',
      name: 'Sent',
      width: 90,
      end: true,
      text: (i) => (i.counters ? bytes(i.counters.sent) : ''),
      sort: (i) => i.counters?.sent,
    },
    { id: 'errors', name: 'Errors', width: 80, end: true, text: (i) => i.counters?.errors },
    { id: 'drops', name: 'Dropped', width: 80, end: true, text: (i) => i.counters?.drops },
    { id: 'mac', name: 'MAC', width: 140, mono: true, text: (i) => i.mac, hidden: true },
  ];
</script>

<div class="flex items-center gap-2 border-b border-line px-4 py-2">
  <input class="field w-56" placeholder="Find" aria-label="Find an interface" bind:value={find} />
</div>
<Table
  name="interfaces"
  label="Interfaces"
  {rows}
  {columns}
  id={(i) => i.name}
  bind:sort
  cells={{ up: link, errors, drops }}
/>

{#snippet link(i: Row)}
  {#if i.up === null}<span class="text-xs text-faint">logical</span>
  {:else}<Badge tone={i.up ? 'good' : 'plain'}>{i.up ? 'Up' : 'Down'}</Badge>{/if}
{/snippet}
{#snippet errors(i: Row)}
  {#if i.counters}<span
      class="num {i.counters.errors ? (many(i, i.counters.errors) ? 'text-bad' : 'text-warn') : 'text-faint'}"
    >
      {count(i.counters.errors)}
    </span>{/if}
{/snippet}
{#snippet drops(i: Row)}
  {#if i.counters}<span
      class="num {i.counters.drops && many(i, i.counters.drops) ? 'text-warn' : 'text-soft'}"
    >
      {count(i.counters.drops)}
    </span>{/if}
{/snippet}
