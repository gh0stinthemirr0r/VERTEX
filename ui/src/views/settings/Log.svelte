<script lang="ts">
  // What was done with VERTEX, on which device, by whom. Entries are chained,
  // so that one that was changed or taken out afterwards is noticed.
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import type { Activity } from '$lib/contract';
  import { activityName, count, moment, plural, stamp } from '$lib/format';
  import { action } from '$lib/query.svelte';
  import { call } from '$lib/rpc';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';

  const page = 500;
  const list = action('activity.list', { quiet: true });
  const check = action('activity.check');
  let text = $state('');
  let rows = $state.raw<Activity[]>([]);
  let more = $state(false);
  let sort = $state<Sort | null>(null);

  async function read(older = false) {
    const before = older ? (rows.at(-1)?.id ?? null) : null;
    const found = await list.run({ text: text.trim(), before, limit: page });
    if (!found) return;
    rows = older ? [...rows, ...found] : found;
    more = found.length === page;
  }
  $effect(() => {
    void text;
    const timer = setTimeout(() => void read(), 180);
    return () => clearTimeout(timer);
  });

  /** Every entry that fits, not only those that were loaded for the page. */
  async function everything(): Promise<Activity[]> {
    const limit = 5000;
    const all: Activity[] = [];
    for (;;) {
      const found = await call('activity.list', {
        text: text.trim(),
        before: all.at(-1)?.id ?? null,
        limit,
      });
      all.push(...found);
      if (found.length < limit) return all;
    }
  }

  const columns: Column<Activity>[] = [
    {
      id: 'at',
      name: 'Time',
      width: 160,
      text: (a) => moment(a.at),
      exact: { text: (a) => stamp(a.at) },
      sort: (a) => a.at,
    },
    { id: 'actor', name: 'Who', width: 110, text: (a) => a.actor },
    { id: 'action', name: 'What', width: 240, text: (a) => activityName(a.action) },
    { id: 'target', name: 'On', width: 180, text: (a) => a.target },
    { id: 'detail', name: 'Details', width: 260, grow: 1, text: (a) => a.detail },
    { id: 'outcome', name: 'Result', width: 160, text: (a) => (a.outcome === 'ok' ? 'Done' : a.outcome) },
  ];
</script>

{#snippet outcome(a: Activity)}
  {#if a.outcome === 'ok'}<span class="text-soft">Done</span>
  {:else}<span class="text-bad">{a.outcome}</span>{/if}
{/snippet}
{#snippet nothing()}
  <Empty title={text ? 'No entry has these words' : 'Nothing was done yet'} />
{/snippet}

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2.5">
  <input
    class="field w-72"
    type="search"
    placeholder="Search"
    aria-label="Search the activity log"
    bind:value={text}
  />
  <Button icon={ShieldCheck} busy={check.busy} onclick={() => void check.run({})}>Check the log</Button>
  {#if check.result}
    {#if check.result.brokenAt === null}
      <Badge tone="good">All {count(check.result.entries)} entries are as they were written</Badge>
    {:else}
      <Badge tone="bad">
        Entry {count(check.result.brokenAt)} was changed, or one before it was taken out
      </Badge>
    {/if}
  {/if}
  <span class="flex-1"></span>
  <Export
    name="activity log"
    subject={async (data) => ({
      type: 'given',
      document: asDocument(
        'Activity log',
        narrowed('', text, 'what was done with VERTEX'),
        false,
        columns,
        await everything(),
        { data, sort },
      ),
    })}
  />
</div>
{#if list.error}<div class="p-4"><FaultNote fault={list.error} retry={() => void read()} /></div>{/if}
<div class="min-h-0 flex-1">
  <Table
    name="activity"
    label="Activity log"
    {rows}
    {columns}
    id={(a) => String(a.id)}
    bind:sort
    cells={{ outcome }}
    empty={nothing}
  />
</div>
<div class="flex items-center gap-3 border-t border-line px-4 py-1.5 text-xs text-soft">
  <span class="flex-1">
    {plural(rows.length, 'entry', 'entries')}{more ? ' so far' : ''}.
    {workspace.info?.sealedLog
      ? 'The key they are signed with is not in this folder.'
      : 'Without a keyring on this computer, somebody with access to the folder could forge the log.'}
  </span>
  {#if more}<Button small busy={list.busy} onclick={() => void read(true)}>Load older ones</Button>{/if}
</div>
