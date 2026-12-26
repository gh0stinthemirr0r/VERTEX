<script lang="ts">
  // One watched device over time. Marking a time in any chart tells what else
  // was different then.
  import Activity from '@lucide/svelte/icons/activity';
  import type { Explanation, MetricNow } from '$lib/contract';
  import { clock, count, decimal, duration, firstOf, moment, plural, words } from '$lib/format';
  import { metricName, metricSay, stateTone } from '$lib/metrics';
  import { attempt, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { onEvent, RpcFault } from '$lib/rpc';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import AlertsOf from '../../parts/AlertsOf.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Chart from '../../ui/Chart.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Section from '../../ui/Section.svelte';
  import Spinner from '../../ui/Spinner.svelte';

  const watched = $derived(workspace.watched);
  const source = $derived(
    watched.find((w) => w.source === router.values.source)?.source ?? watched[0]?.source ?? '',
  );
  /** Somebody asked for a device that nobody watches yet. */
  const wanted = $derived(
    router.values.source && !watched.some((w) => w.source === router.values.source)
      ? workspace.sources.find((s) => s.id === router.values.source)
      : undefined,
  );

  const spans = [
    { value: 900, name: '15 min' },
    { value: 3600, name: '1 hour' },
    { value: 21_600, name: '6 hours' },
    { value: 86_400, name: '1 day' },
    { value: 604_800, name: '1 week' },
  ];
  const span = $derived(Number(router.values.span) || 900);
  const at = $derived(Number(router.values.at) || 0);
  let now = $state(Date.now());
  const to = $derived(at ? Math.min(now, at + span * 500) : now);
  // A watch that has just begun fills the charts from where it began.
  const began = $derived(watched.find((w) => w.source === source)?.since ?? 0);
  const from = $derived(at ? to - span * 1000 : Math.max(to - span * 1000, Math.min(began, to - 180_000)));

  const watching = query('observe.state', () => source || null);
  $effect(() =>
    onEvent('reading', (e) => {
      if (e.source !== source) return;
      now = Date.now();
      watching.refresh();
    }),
  );
  const current = $derived(new Map((watching.data?.metrics ?? []).map((m) => [m.name, m])));

  let chosen = $state('');
  const ports = $derived(
    [...current.keys()].filter((m) => m.startsWith('interface.in:')).map((m) => m.slice(13)),
  );
  // The interface that is busiest when a device is opened stays, although
  // another one may be busier a moment later.
  const first = new Map<string, string>();
  const port = $derived.by(() => {
    if (ports.includes(chosen)) return chosen;
    const device = watching.data?.source ?? '';
    const before = first.get(device);
    if (before && ports.includes(before)) return before;
    const busiest = [...ports].sort((a, b) => traffic(b) - traffic(a))[0] ?? '';
    first.set(device, busiest);
    return busiest;
  });
  function traffic(name: string): number {
    return (
      (current.get(`interface.in:${name}`)?.value ?? 0) + (current.get(`interface.out:${name}`)?.value ?? 0)
    );
  }

  interface Panel {
    id: string;
    title: string;
    metrics: string[];
    /** Names of the lines, where there are several. */
    names?: string[];
    most?: number;
  }
  const panels = $derived.by<Panel[]>(() => {
    const out: Panel[] = [];
    const add = (id: string, title: string, lines: [string, string][], most?: number) => {
      const there = lines.filter(([m]) => current.has(m));
      if (there.length)
        out.push({ id, title, metrics: there.map(([m]) => m), names: there.map(([, n]) => n), most });
    };
    add('sessions', 'Sessions', [['sessions', 'Sessions']]);
    add('new', 'New sessions each second', [['sessions.new', 'New sessions']]);
    add('traffic', 'Throughput', [['traffic', 'Throughput']]);
    add(
      'cpu',
      'Processors',
      [
        ['cpu.data', 'Data plane'],
        ['cpu.data.max', 'Busiest core'],
        ['cpu.management', 'Management plane'],
      ],
      100,
    );
    add(
      'buffers',
      'Packet buffers in use',
      [
        ['buffers', 'Buffers'],
        ['descriptors', 'Descriptors'],
      ],
      20,
    );
    add(
      'memory',
      'Memory of the management plane',
      [
        ['memory', 'Memory'],
        ['swap', 'Swap'],
      ],
      100,
    );
    if (port)
      add('port', port, [
        [`interface.in:${port}`, 'Received'],
        [`interface.out:${port}`, 'Sent'],
      ]);
    // The reasons that matter most now, always in the same order.
    const drops = [...current.values()].filter((m) => m.name.startsWith('drops:') && m.value > 0);
    const top = drops
      .sort((a, b) => b.value - a.value)
      .slice(0, 4)
      .map((m) => m.name)
      .sort();
    add(
      'drops',
      'Dropped packets by reason',
      top.map((m) => [m, m.slice(6)]),
    );
    return out;
  });
  const series = query('observe.series', () =>
    source && panels.length
      ? { source, metrics: panels.flatMap((p) => p.metrics), from, to, points: 240 }
      : null,
  );
  const lines = (p: Panel) =>
    p.metrics.map((m, i) => ({
      name: p.names?.[i] ?? metricName(m),
      points: (series.data?.find((s) => s.metric === m)?.points ?? []).map((b): [number, number] => [
        b.at,
        b.mean,
      ]),
    }));

  // What was different while something happened.
  let marked = $state.raw<{ from: number; to: number } | null>(null);
  let everything = $state(false);
  const why = query('observe.explain', () => (marked && source ? { source, ...marked } : null));
  $effect(() => {
    void source;
    marked = null;
  });
  function mark(start: number, end: number) {
    marked = { from: start, to: end };
    everything = false;
  }
  const text = (e: Explanation) =>
    [
      firstOf(
        e.shifts.map((s) => {
          const say = metricSay(s.metric);
          return `${metricName(s.metric)} ${say(s.shift.before)} → ${say(s.shift.during)}`;
        }),
        12,
      ),
      ...e.changes.map(([name, , value]) => `${metricName(name)} became ${value}`),
    ]
      .filter(Boolean)
      .join(', ');

  const line = $derived(watched.find((w) => w.source === source));
  /** It is asked, but does not answer. */
  const away = $derived(watching.data?.states.some((s) => s.name === 'reachable' && s.value === 'no'));
  const unread = $derived(Object.entries(watching.data?.missing ?? {}));
  const problem = $derived(workspace.sources.find((s) => s.id === source)?.state.problem);
  /** Until when it is known how things are. */
  const known = $derived((line?.held || away) && watching.data?.heard ? watching.data.heard : now);
  const unusual = (p: Panel): MetricNow | undefined =>
    p.metrics.map((m) => current.get(m)).find((m) => Math.abs(m?.deviation ?? 0) >= 4);
  const states = $derived(
    [...(watching.data?.states ?? [])].sort(
      (a, b) =>
        Number(stateTone(b.value) === 'bad') - Number(stateTone(a.value) === 'bad') ||
        b.changes - a.changes ||
        a.name.localeCompare(b.name),
    ),
  );

  async function watch(ids: string[]) {
    const before = watched.map((w) => w.source);
    const on = ids.filter((i) => !before.includes(i));
    const off = before.filter((i) => !ids.includes(i));
    if (on.length) await attempt('observe.switch', { sources: on, on: true });
    if (off.length) await attempt('observe.switch', { sources: off, on: false });
    await workspace.reload();
  }
  function keep() {
    if (!marked || !why.data) return;
    trail.add({
      kind: 'measurement',
      title: `${workspace.sourceName(source)}, ${moment(marked.from)}`,
      text: text(why.data),
      path: 'observe',
      values: { source, at: Math.round((marked.from + marked.to) / 2), span },
      lab: workspace.fromLab(source),
    });
  }
</script>

{#snippet picker()}
  <DevicePicker
    label="Watched devices"
    of={workspace.devices}
    bind:chosen={() => watched.map((w) => w.source), (ids) => void watch(ids)}
  />
{/snippet}

{#if !watched.length || wanted}
  <Empty
    icon={Activity}
    title={wanted ? `${wanted.name} is not being watched` : 'No device is being watched'}
    text="A watched device is read every few seconds. What was measured stays on this computer, so that you can see what is normal and what changed."
  >
    {#if wanted}
      <Button kind="main" onclick={() => void watch([...watched.map((w) => w.source), wanted.id])}>
        Watch {wanted.name}
      </Button>
    {:else}
      <Button kind="main" onclick={() => void watch(workspace.devices.map((d) => d.id))}>
        Watch {workspace.devices.length === 1 ? 'it' : `all ${workspace.devices.length}`}
      </Button>
    {/if}
    {@render picker()}
  </Empty>
{:else}
  <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
    <div class="flex min-w-0 flex-1 flex-wrap items-center gap-1" role="group" aria-label="Device">
      {#each watched as w (w.source)}
        <button
          type="button"
          class="btn btn-small {source === w.source ? 'border-accent bg-accent-wash' : ''}"
          aria-pressed={source === w.source}
          onclick={() => router.set({ source: w.source })}
        >
          {workspace.called(w)}
          {#if w.alerts.length}<span class="num text-warn">{w.alerts.length}</span>{/if}
        </button>
      {/each}
    </div>
    {#if at}
      <Button small onclick={() => router.set({ at: null })}>Back to now</Button>
    {/if}
    <Choice label="Time" value={span} options={spans} onchange={(v) => router.set({ span: v })} />
    {@render picker()}
  </div>
  <div class="panes panes-early">
    <div class="scroll min-w-0 flex-1 p-4">
      {#if watching.error}<FaultNote fault={watching.error} retry={watching.refresh} />{/if}
      {#if line?.held}
        <div class="mb-3"><FaultNote fault={RpcFault.from(line.held)} /></div>
      {:else if away}
        <div class="mb-3">
          <Notice tone="warn" title="{workspace.sourceName(source)} does not answer">
            {problem ? `${problem}. ` : ''}{line?.heard && watching.data?.heard
              ? `The values are from ${moment(watching.data.heard)}.`
              : 'It has not said anything yet.'}
          </Notice>
        </div>
      {/if}
      {#if marked}
        <section class="card mb-3 border-accent p-3" aria-label="What was different">
          <div class="flex flex-wrap items-center gap-2">
            <h2 class="heading m-0 text-sm">
              {clock(marked.from)} to {clock(marked.to)}, compared with the time before
            </h2>
            <span class="flex-1"></span>
            <Button small disabled={!why.data} onclick={keep}>Keep in the trail</Button>
            <Button small onclick={() => (marked = null)}>Close</Button>
          </div>
          {#if why.data}
            {const w = $derived(why.data)}
            {#if !w.shifts.length && !w.changes.length}
              <p class="m-0 mt-2 text-sm text-soft">Nothing else was different then.</p>
            {:else}
              <div class="mt-2 grid gap-x-6 @3xl:grid-cols-2">
                {#each w.shifts.slice(0, everything ? undefined : 12) as s (s.metric)}
                  {const say = $derived(metricSay(s.metric))}
                  <div class="flex items-baseline gap-2 border-b border-line py-1 text-sm">
                    <span class="min-w-0 flex-1 truncate">{metricName(s.metric)}</span>
                    <span class="num text-soft">{say(s.shift.before)}</span>
                    <span class="text-faint" aria-label="then">→</span>
                    <span class="num font-semibold">{say(s.shift.during)}</span>
                  </div>
                {/each}
                {#each w.changes as [name, when, value], i (i)}
                  <div class="flex items-baseline gap-2 border-b border-line py-1 text-sm">
                    <span class="min-w-0 flex-1 truncate">{metricName(name)}</span>
                    <span class="num text-soft">{clock(when)}</span>
                    <Badge tone={stateTone(value)}>{value}</Badge>
                  </div>
                {/each}
              </div>
              {#if w.shifts.length > 12 && !everything}
                <button type="button" class="link mt-2 text-sm" onclick={() => (everything = true)}>
                  Show {plural(w.shifts.length - 12, 'smaller difference')}
                </button>
              {/if}
            {/if}
          {:else if why.error}<FaultNote fault={why.error} />
          {:else}<Spinner />{/if}
        </section>
      {/if}
      <div class="grid gap-3 @5xl:grid-cols-2">
        {#each panels as p (p.id)}
          {const say = $derived(metricSay(p.metrics[0] ?? ''))}
          {const odd = $derived(unusual(p))}
          <section class="card min-w-0 p-3" aria-label={p.title}>
            <div class="mb-1 flex h-7 items-center gap-2">
              {#if p.id === 'port'}
                <select
                  class="field w-44 font-mono text-xs"
                  aria-label="Interface"
                  value={port}
                  onchange={(e) => (chosen = e.currentTarget.value)}
                >
                  {#each ports as i (i)}<option value={i}>{i}</option>{/each}
                </select>
              {:else}<h2 class="m-0 truncate text-sm font-semibold">{p.title}</h2>{/if}
              <span class="flex-1"></span>
              {#if odd}
                <Badge
                  tone="warn"
                  hint="{metricName(odd.name)} is {decimal(
                    Math.abs(odd.deviation ?? 0),
                  )} times further from its usual value than it normally moves"
                >
                  {(odd.deviation ?? 0) > 0 ? 'Higher than usual' : 'Lower than usual'}
                </Badge>
              {/if}
              {#if p.metrics.length === 1}
                <span class="num text-lg leading-none font-semibold">
                  {say(current.get(p.metrics[0] ?? '')?.value ?? 0)}
                </span>
              {/if}
            </div>
            <Chart
              lines={lines(p)}
              label="{p.title} of {workspace.sourceName(source)}"
              {say}
              most={p.most}
              {from}
              {to}
              onspan={mark}
              busy={!series.data}
            />
          </section>
        {:else}
          {#if !line?.held && !away}
            <p class="m-0 text-sm text-soft">The first measurements arrive in a few seconds.</p>
          {/if}
        {/each}
      </div>
      {#if panels.length}
        <p class="mt-3 mb-0 text-xs text-faint">
          Drag over a time in any chart to see what else was different then.
        </p>
      {/if}
    </div>
    <aside
      class="scroll shrink-0 border-t border-line @2xl:w-64 @4xl:w-80 @2xl:border-t-0 @2xl:border-l"
      aria-label="Alerts and states"
    >
      <AlertsOf {source} />
      {#if watching.data?.limits.length}
        <Section title="Where this is heading">
          {#each watching.data.limits as l (l.metric)}
            {const say = $derived(metricSay(l.metric))}
            <p class="text m-0 border-b border-line py-1.5 text-sm last:border-b-0">
              <span class="font-medium">{metricName(l.metric)}</span> is at {say(l.outlook.now)} and reaches
              {say(l.outlook.limit)} in about
              <strong>{duration((l.outlook.at - now) / 1000)}</strong>
              <span class="text-soft">
                ({duration((l.outlook.earliest - now) / 1000)} to {l.outlook.latest
                  ? duration((l.outlook.latest - now) / 1000)
                  : 'much later'})
              </span>
            </p>
          {/each}
        </Section>
      {/if}
      <Section title="States" note={states.length}>
        {#each states as s (s.name)}
          {const until = $derived(s.name === 'reachable' ? now : known)}
          <div class="flex items-center gap-2 border-b border-line py-1 text-sm last:border-b-0">
            <div class="min-w-0 flex-1">
              <div class="truncate">{metricName(s.name)}</div>
              <div class="text-xs text-faint">
                for {duration((until - s.since) / 1000)}{s.changes
                  ? `, changed ${plural(s.changes, 'time')}`
                  : ''}
              </div>
            </div>
            <Badge tone={stateTone(s.value)}>{s.value}</Badge>
          </div>
        {:else}
          <p class="m-0 text-sm text-soft">Nothing yet.</p>
        {/each}
      </Section>
      {#if unread.length}
        <Section title="Not answered" note={unread.length} open={false}>
          {#each unread as [part, reason] (part)}
            <div class="border-b border-line py-1 text-sm last:border-b-0">
              <div class="font-medium">{words(part)}</div>
              <div class="text text-soft">{reason}</div>
            </div>
          {/each}
        </Section>
      {/if}
      {#if watching.data}
        <p class="px-3 py-2 text-xs text-faint">
          {count(watching.data.metrics.length)} measurements, watched for {duration(
            (now - watching.data.since) / 1000,
          )}
        </p>
      {/if}
    </aside>
  </div>
{/if}
