<script lang="ts">
  // Why a firewall drops packets, by its global counters.
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { Counter } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { count, moment, plural } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { query } from '$lib/query.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Table from '../../ui/Table.svelte';

  const known = query('runbooks.counters', () => ({}));
  const facts = query('device.facts', () =>
    device.firewall ? { source: device.firewall, parts: ['drops'] } : null,
  );

  type Row = Counter & { meaning: string; advice: string; moved: number | null };
  // What was counted since somebody pressed the button.
  let start = $state.raw<{ at: number; source: string; totals: Map<string, number> } | null>(null);
  const since = $derived(start?.source === device.firewall ? start : null);
  let find = $state('');
  let moving = $state(true);
  let sort = $state<Sort | null>({ id: 'rate', down: true });

  $effect(() => {
    if (!since) return;
    const again = setInterval(() => {
      if (!facts.loading) facts.refresh();
    }, 3000);
    return () => clearInterval(again);
  });

  const meanings = $derived(new Map((known.data ?? []).map((c) => [c.name, c])));
  const rows = $derived<Row[]>(
    (facts.data?.drops ?? [])
      .map((c) => ({
        ...c,
        meaning: meanings.get(c.name)?.meaning ?? c.description,
        advice: meanings.get(c.name)?.advice ?? '',
        moved: since ? c.value - (since.totals.get(c.name) ?? 0) : null,
      }))
      .filter((c) => (since ? (c.moved ?? 0) > 0 || !moving : !moving || c.rate > 0))
      .filter((c) => `${c.name} ${c.meaning}`.toLowerCase().includes(find.trim().toLowerCase())),
  );

  const columns = $derived<Column<Row>[]>([
    { id: 'name', name: 'Counter', width: 310, grow: 1, mono: true, text: (c) => c.name },
    ...(since
      ? [
          {
            id: 'moved',
            name: 'Since then',
            width: 90,
            end: true,
            text: (c: Row) => c.moved,
          } satisfies Column<Row>,
        ]
      : []),
    { id: 'rate', name: 'Per second', width: 95, end: true, text: (c) => c.rate },
    { id: 'value', name: 'Total', width: 150, end: true, text: (c) => c.value },
    { id: 'severity', name: 'Severity', width: 80, text: (c) => c.severity },
    { id: 'meaning', name: 'What it means', width: 260, grow: 3, text: (c) => c.meaning },
    { id: 'advice', name: 'What to do', width: 260, grow: 3, text: (c) => c.advice },
  ]);

  function measure() {
    start = since
      ? null
      : {
          at: Date.now(),
          source: device.firewall,
          totals: new Map((facts.data?.drops ?? []).map((c) => [c.name, c.value])),
        };
  }
</script>

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
  <DevicePicker single label="Firewall" bind:chosen={() => [device.firewall], ([id]) => device.choose(id)} />
  <input class="field w-56" placeholder="Find" aria-label="Find a counter" bind:value={find} />
  <Switch checked={moving} onchange={(on) => (moving = on)}>Only what moves</Switch>
  <span class="flex-1"></span>
  <Button
    pressed={!!since}
    disabled={!facts.data}
    hint="Counts only what happens from now on, for example while somebody tries again"
    onclick={measure}
  >
    {since ? 'Stop counting' : 'Count from now'}
  </Button>
  <Button icon={RefreshCw} busy={facts.loading && !since} onclick={facts.refresh}>Read again</Button>
  <Export
    name="{workspace.sourceName(device.firewall)}-counters"
    subject={(data) => ({
      type: 'given',
      document: asDocument(
        'Drop counters',
        narrowed(
          workspace.sourceName(device.firewall),
          find,
          moving && 'only what moves',
          since ? `counted from ${moment(since.at)}` : '',
        ),
        workspace.fromLab(device.firewall),
        columns,
        rows,
        { data, sort },
      ),
    })}
  />
</div>
{#if facts.error}<div class="p-4"><FaultNote fault={facts.error} retry={facts.refresh} /></div>
{:else}
  <Table
    name="counters"
    label="Drop counters"
    {rows}
    {columns}
    id={(c) => c.name}
    bind:sort
    cells={{ severity }}
    onselect={(c) =>
      inspector.show(
        {
          kind: 'record',
          title: c.name,
          subtitle: `Counter of ${workspace.sourceName(device.firewall)}`,
          fields: [
            ['meaning', c.meaning],
            ['what to do', c.advice],
            ['description', c.description],
            ['each second', count(c.rate)],
            ['in all', count(c.value)],
            ['severity', c.severity],
            ['category', `${c.category}, ${c.aspect}`],
          ],
        },
        true,
      )}
  >
    {#snippet empty()}
      <Empty
        title={!facts.data
          ? 'Reading the counters'
          : find.trim()
            ? 'No counter here has that in its name or meaning'
            : since
              ? 'Nothing was dropped since then'
              : moving
                ? 'Nothing is being dropped'
                : 'Nothing was ever dropped'}
      />
    {/snippet}
  </Table>
  <div class="border-t border-line px-4 py-1.5 text-xs text-soft">{plural(rows.length, 'counter')}</div>
{/if}

{#snippet severity(c: Row)}
  <Badge
    tone={c.severity === 'error' ? 'bad' : c.severity === 'warn' || c.severity === 'drop' ? 'warn' : 'plain'}
  >
    {c.severity}
  </Badge>
{/snippet}
