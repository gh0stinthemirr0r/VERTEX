<script lang="ts">
  // What is wrong now, what was wrong before, and what is being looked for.
  import { untrack } from 'svelte';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import type { PastAlert } from '$lib/contract';
  import { alertTone, count, duration, moment, plural, sentence } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { seen } from '$lib/metrics';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import type { Column, Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';
  import Unlock from '../../ui/Unlock.svelte';

  type View = 'now' | 'past' | 'known';
  const view = $derived((router.values.view as View | undefined) ?? 'now');
  // Asked again whenever an alert comes or goes.
  const past = action('observe.history', { quiet: true });
  $effect(() => {
    void workspace.watched;
    untrack(() => void past.run(null));
  });
  const signatures = query('observe.signatures', () => ({}));

  const now = $derived<PastAlert[]>(workspace.alerts.map((a) => ({ ...a, cleared: null })));
  const shown = $derived(
    view === 'now' ? now : (past.result?.alerts ?? []).filter((a) => a.cleared !== null),
  );
  let sort = $state<Sort | null>(null);

  const key = (a: PastAlert) => `${a.source} ${a.alert.signature} ${a.alert.subject} ${a.alert.since}`;
  const columns: Column<PastAlert>[] = [
    {
      id: 'severity',
      name: 'Severity',
      width: 90,
      text: (a) => a.alert.severity,
      sort: (a) => ['critical', 'warning', 'notice'].indexOf(a.alert.severity),
    },
    { id: 'device', name: 'Device', width: 130, text: workspace.called },
    { id: 'title', name: 'What', width: 220, grow: 2, text: (a) => a.alert.title },
    { id: 'subject', name: 'About', width: 130, grow: 1, text: (a) => a.alert.subject },
    {
      id: 'why',
      name: 'Seen',
      width: 200,
      grow: 3,
      text: (a) => a.alert.evidence.map(seen).join('. '),
    },
    {
      id: 'since',
      name: 'Since',
      width: 160,
      text: (a) => moment(a.alert.since),
      sort: (a) => a.alert.since,
    },
    {
      id: 'lasted',
      name: 'Lasted',
      width: 90,
      text: (a) =>
        `${duration(((a.cleared ?? Date.now()) - a.alert.since) / 1000)}${a.cleared === null ? ' so far' : ''}`,
      sort: (a) => (a.cleared ?? Date.now()) - a.alert.since,
    },
  ];
</script>

<div class="flex items-center gap-2 border-b border-line px-4 py-2">
  <Choice
    label="Which alerts"
    value={view}
    options={[
      { value: 'now', name: 'Now', count: now.length },
      { value: 'past', name: 'Earlier' },
      { value: 'known', name: 'What is looked for' },
    ]}
    onchange={(v) => router.set({ view: v === 'now' ? null : v })}
  />
  <span class="text-sm text-soft">
    {#if view === 'past' && past.result?.more}
      The latest {count(past.result.alerts.length)}. {plural(
        past.result.more,
        'older one is',
        'older ones are',
      )}
      not listed.
    {:else if now.length && workspace.unheard.length}{workspace.calm.text}
    {:else}{plural(workspace.watched.length, 'device is', 'devices are')} being watched{/if}
  </span>
</div>
{#if view === 'known'}
  <div class="scroll min-h-0 flex-1 px-4">
    {#each signatures.data ?? [] as s (s.id)}
      <div class="flex gap-3 border-b border-line py-2.5">
        <span class="w-20 shrink-0"><Badge tone={alertTone[s.severity]}>{sentence(s.severity)}</Badge></span>
        <div class="text min-w-0 text-sm">
          <div class="font-medium">{s.title}</div>
          <div class="text-soft">{s.meaning}</div>
        </div>
      </div>
    {/each}
  </div>
{:else if past.error}<div class="p-4"><FaultNote fault={past.error} retry={() => void past.run(null)} /></div>
{:else}
  <Table
    name="alerts"
    label="Alerts"
    rows={shown}
    {columns}
    id={key}
    bind:sort
    onselect={(a) =>
      inspector.show(
        { kind: 'alert', source: a.source, name: workspace.called(a), alert: a.alert, cleared: a.cleared },
        true,
      )}
    cells={{ severity }}
  >
    {#snippet empty()}
      {#if view === 'past'}
        <Empty title="No alert has ended yet" />
      {:else if !workspace.watched.length}
        <Empty title="No device is being watched" text="Alerts come from devices that are watched.">
          <Button kind="main" onclick={() => router.go('observe')}>Choose devices</Button>
        </Empty>
      {:else if workspace.calm.well}
        <Empty icon={CircleCheck} title="Nothing is wrong" text={workspace.calm.text} />
      {:else}
        <Empty title="Not known yet" text={workspace.calm.text}>
          {#if workspace.vault?.state === 'locked'}<Unlock />{/if}
        </Empty>
      {/if}
    {/snippet}
  </Table>
{/if}

{#snippet severity(a: PastAlert)}<Badge tone={alertTone[a.alert.severity]}>
    {a.alert.severity}
  </Badge>{/snippet}
