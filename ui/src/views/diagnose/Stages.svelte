<script lang="ts">
  // The same packets at the four places a firewall captures at.
  import { captures, stageName } from '$lib/captures.svelte';
  import type { CaptureStage, StageCount, StageFlow, Weight } from '$lib/contract';
  import { firstOf, type Tone } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import type { Column } from '$lib/rows.svelte';
  import { trail } from '$lib/trail.svelte';
  import { weightRank } from '../../parts/Remarks.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Table from '../../ui/Table.svelte';

  const report = query('captures.stages', () =>
    captures.staged.length > 1 ? captures.staged.map((c) => ({ stage: c.stage, id: c.id })) : null,
  );
  const stages: CaptureStage[] = ['receive', 'firewall', 'transmit', 'drop'];
  const tones: Record<Weight, Tone> = { note: 'good', warning: 'warn', problem: 'bad' };
  const has = (s: CaptureStage) => report.data?.stages.includes(s) ?? false;
  const both = (n: StageCount) => `${n.there} / ${n.back}`;

  const translated = $derived(report.data?.flows.some((f) => f.translated) ?? false);
  const columns = $derived<Column<StageFlow>[]>([
    {
      id: 'verdict',
      name: 'What happens',
      width: 210,
      text: (f) => f.verdict,
      sort: (f) => weightRank[f.weight],
    },
    { id: 'protocol', name: 'Protocol', width: 70, text: (f) => f.protocol },
    { id: 'client', name: 'Client', width: 160, mono: true, text: (f) => f.client },
    { id: 'server', name: 'Server', width: 160, mono: true, text: (f) => f.server },
    ...stages.map((s): Column<StageFlow> => ({
      id: s,
      name: stageName[s],
      width: s === 'firewall' ? 105 : 80,
      end: true,
      hint: 'Packets to the server / back to the client',
      text: (f) => (has(s) ? both(f[s]) : 'no file'),
      sort: (f) => f[s].there + f[s].back,
    })),
    ...(translated
      ? [
          {
            id: 'translated',
            name: 'After translation',
            width: 170,
            grow: 1,
            mono: true,
            text: (f: StageFlow) => f.translated,
          },
        ]
      : []),
    { id: 'advice', name: 'What to look at next', width: 280, grow: 3, text: (f) => f.advice },
  ]);
  let picked = $state<string | null>(null);
  const id = (f: StageFlow) => `${f.protocol} ${f.client} ${f.server}`;
  // Without a choice, the worst one is explained. It is the first of the list.
  const one = $derived(
    report.data?.flows.find((f) => id(f) === picked) ?? report.data?.flows.find((f) => f.weight !== 'note'),
  );
  const selected = $derived(one ? id(one) : null);

  $effect(() => {
    const bad = report.data?.flows.filter((f) => f.weight === 'problem');
    if (!bad) return;
    trail.add({
      kind: 'capture',
      title: 'Compared the stages of a capture',
      text: bad.length
        ? firstOf(
            bad.map((f) => `${f.client} to ${f.server}: ${f.verdict}`),
            3,
            '. ',
          )
        : 'Every connection passes',
      path: 'diagnose/captures',
      values: { view: 'stages' },
      lab: captures.staged.every((c) => c.lab),
    });
  });
</script>

<div class="flex flex-wrap items-center gap-x-5 gap-y-2 border-b border-line px-4 py-2 text-sm">
  {#each captures.open as c (c.id)}
    <label class="flex items-center gap-2">
      <span class="max-w-52 truncate">{c.name}</span>
      <select
        class="field w-auto"
        value={c.stage}
        onchange={(e) => captures.setStage(c.id, e.currentTarget.value as CaptureStage | '')}
      >
        <option value="">leave out</option>
        {#each stages as s (s)}<option value={s}>{stageName[s]}</option>{/each}
      </select>
    </label>
  {/each}
</div>
<Loaded of={report} lines={8}>
  {#snippet children(r)}
    <div class="flex min-h-60 flex-1 flex-col">
      <Table
        name="stages"
        label="Connections through the firewall"
        rows={r.flows}
        {columns}
        {id}
        cells={{ verdict }}
        {selected}
        onselect={(f) => (picked = id(f))}
      />
    </div>
    <div class="shrink-0 border-t border-line px-4 py-2.5 text-sm">
      {#if one}
        <p class="text m-0">
          <span class="font-medium">{one.verdict}.</span>
          {one.advice}
        </p>
      {/if}
      <ul class="text m-0 list-none p-0 text-xs text-soft">
        {#each r.notes as n (n)}<li>{n}</li>{/each}
      </ul>
    </div>
  {/snippet}
</Loaded>

{#snippet verdict(f: StageFlow)}<Badge tone={tones[f.weight]}>{f.verdict}</Badge>{/snippet}
