<script lang="ts">
  // What needs attention now, and what is going on around the open
  // configuration.
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import type { Component } from 'svelte';
  import Bell from '@lucide/svelte/icons/bell';
  import Fence from '@lucide/svelte/icons/fence';
  import Lock from '@lucide/svelte/icons/lock';
  import PlugZap from '@lucide/svelte/icons/plug-zap';
  import ShieldAlert from '@lucide/svelte/icons/shield-alert';
  import { activityName, ago, alertTone, count, plural, severityTone, worstOf, type Tone } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { action, query } from '$lib/query.svelte';
  import { href, router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import SourceMark from '../../parts/SourceMark.svelte';
  import VerdictBar from '../../parts/VerdictBar.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Page from '../../ui/Page.svelte';
  import Spark from '../../ui/Spark.svelte';
  import Spinner from '../../ui/Spinner.svelte';
  import Welcome from './Welcome.svelte';

  const on = $derived(workspace.on);
  const audit = query('audit.run', () => on);
  const rules = query('policy.assess', () => on);
  const guards = query('guards.check', () => (on ? { on, everywhere: true } : null));
  const exposure = query('policy.exposure', () => on);
  const activity = query('activity.list', () => ({ text: '', before: null, limit: 9 }));
  const watch = action('observe.switch');
  let everything = $state(false);

  interface Item {
    key: string;
    tone: Tone;
    mark: string;
    icon: Component<{ size?: number | string }>;
    title: string;
    where: string;
    run: () => void;
  }

  const attention = $derived.by<Item[]>(() => {
    const out: Item[] = [];
    for (const a of workspace.alerts) {
      const silent = a.alert.signature === 'unreachable';
      const why = silent && workspace.sources.find((s) => s.id === a.source)?.state.problem;
      const about = why ? (why.startsWith(a.name) ? why : `${a.name}: ${why}`) : a.name;
      out.push({
        key: `alert ${a.source} ${a.alert.signature} ${a.alert.subject}`,
        tone: alertTone[a.alert.severity],
        mark: a.alert.severity,
        icon: Bell,
        title: a.alert.title,
        where: [about, a.alert.subject, ago(a.alert.since)].filter(Boolean).join(', '),
        run: () => inspector.show({ kind: 'alert', source: a.source, name: a.name, alert: a.alert }, true),
      });
    }
    const told = new Set(
      workspace.alerts.filter((a) => a.alert.signature === 'unreachable').map((a) => a.source),
    );
    for (const s of workspace.devices.filter((d) => d.state.reachable === false && !told.has(d.id))) {
      out.push({
        key: `away ${s.id}`,
        tone: 'bad',
        mark: 'no answer',
        icon: PlugZap,
        title: `${s.name} does not answer`,
        where: s.state.problem || s.address,
        run: () => inspector.show({ kind: 'device', source: s.id }, true),
      });
    }
    const held = workspace.watched.filter((w) => w.held);
    if (held[0])
      out.push({
        key: 'held',
        tone: 'warn',
        mark: 'not read',
        icon: Lock,
        title: `${plural(held.length, 'watched device')} cannot be read`,
        where: held[0].held?.message ?? '',
        run: () => router.go('observe', { source: held[0]?.source }),
      });
    const broken = (guards.data ?? []).filter((g) => g.state === 'broken');
    for (const id of new Set(broken.map((g) => g.guard.id))) {
      const of = broken.filter((g) => g.guard.id === id);
      const first = of[0];
      if (!first) continue;
      out.push({
        key: `guard ${id}`,
        tone: 'bad',
        mark: 'broken',
        icon: Fence,
        title: first.guard.name || first.statement,
        where: `Guardrail, in ${of.map((g) => g.place).join(', ')}`,
        run: () => router.go('change/guards', { id }),
      });
    }
    const failed = (audit.data?.report.checks ?? [])
      .map((c) => ({ c, worst: worstOf(c.findings) }))
      .filter((x) => x.worst === 'critical' || x.worst === 'high')
      .sort((a, b) => Number(b.worst === 'critical') - Number(a.worst === 'critical'));
    for (const { c, worst } of failed) {
      if (!worst) continue;
      out.push({
        key: `check ${c.check.id}`,
        tone: severityTone[worst],
        mark: worst,
        icon: ShieldAlert,
        title: c.check.title,
        where: `Audit of ${workspace.place}, ${plural(c.findings.length, 'finding')}`,
        run: () => router.go('audit', { check: c.check.id }),
      });
    }
    return out;
  });

  /** Checks that Panorama alone cannot answer. */
  const unsaid = $derived((audit.data?.report.checks ?? []).filter((c) => c.unknown.length).length);
  const score = $derived(audit.data?.report.score ?? null);
  const history = $derived((audit.data?.history ?? []).map((h) => h.score).filter((s) => s !== null));
  const open = $derived((exposure.data?.exposed ?? []).filter((e) => e.anyone));
  const bare = $derived(open.filter((e) => !e.inspected).length);
  const name = $derived(workspace.source ? workspace.plainName(workspace.source) : '');
  const unwatched = $derived(workspace.firewalls.filter((s) => !s.watched));
  const alertsOf = (id: string) => workspace.alerts.filter((a) => a.source === id).length;
</script>

<Page
  title="Overview"
  about={on ? `${name}${workspace.part && workspace.part !== name ? `, ${workspace.part}` : ''}` : undefined}
>
  {#if !workspace.sources.length}
    <Welcome />
  {:else}
    <div class="scroll flex-1 p-4">
      <div class="grid grid-cols-1 items-start gap-4 @4xl:grid-cols-[minmax(0,1fr)_21rem]">
        <div class="flex min-w-0 flex-col gap-4">
          <section class="card" aria-labelledby="attention">
            <div class="flex items-center gap-2 px-3 py-2.5">
              <h2 id="attention" class="heading m-0 flex-1">Needs attention</h2>
              {#if audit.loading || guards.loading}<Spinner size={13} />{/if}
              {#if attention.length}<span class="num text-xs text-faint">{attention.length}</span>{/if}
            </div>
            <div class="border-t border-line">
              {#each [audit, guards].filter((q) => q.error) as q, i (i)}
                {#if q.error}<div class="p-3"><FaultNote fault={q.error} retry={q.refresh} /></div>{/if}
              {/each}
              {#each attention.slice(0, everything ? undefined : 12) as a (a.key)}
                {const Icon = $derived(a.icon)}
                <button
                  type="button"
                  class="flex w-full items-center gap-3 border-b border-line px-3 py-2 text-left last:border-b-0 hover:bg-raised"
                  onclick={a.run}
                >
                  <span class={a.tone === 'bad' ? 'text-bad' : a.tone === 'warn' ? 'text-warn' : 'text-soft'}>
                    <Icon size={15} />
                  </span>
                  <span class="min-w-0 flex-1">
                    <span class="block truncate font-medium">{a.title}</span>
                    <span class="block truncate text-xs text-soft">{a.where}</span>
                  </span>
                  <Badge tone={a.tone}>{a.mark}</Badge>
                </button>
              {:else}
                {#if !audit.error && !guards.error}
                  <div class="flex items-center gap-2 px-3 py-4 text-soft">
                    {#if !on}
                      Open a configuration to have it looked at.
                    {:else if audit.loading || guards.loading || workspace.unheard.length}
                      Looking…
                    {:else}
                      <CircleCheck size={16} class="shrink-0 text-good" />
                      <span>
                        Nothing serious was found in {workspace.place}.
                        {#if unsaid}
                          <a class="link" href={href('audit')}>{plural(unsaid, 'check')}</a> cannot be made with
                          what Panorama knows.
                        {/if}
                        {workspace.devices.length ? workspace.calm.text : ''}
                      </span>
                    {/if}
                  </div>
                {/if}
              {/each}
              {#if attention.length > 12 && !everything}
                <div class="px-3 py-2">
                  <Button small onclick={() => (everything = true)}>
                    Show all {count(attention.length)}
                  </Button>
                </div>
              {/if}
            </div>
          </section>

          <section class="card" aria-labelledby="devices">
            <div class="flex flex-wrap items-center gap-2 px-3 py-2.5">
              <h2 id="devices" class="heading m-0 flex-1">Devices</h2>
              {#if unwatched.length && workspace.firewalls.length}
                <Button
                  small
                  busy={watch.busy}
                  hint="Measures them every few seconds and says when something is wrong"
                  onclick={() =>
                    void watch
                      .run({ sources: unwatched.map((s) => s.id), on: true })
                      .then(() => workspace.reload())}
                >
                  Watch {unwatched.length === workspace.firewalls.length ? 'all' : `${unwatched.length} more`}
                </Button>
              {/if}
              {#if workspace.devices.length}
                <Button small onclick={() => router.go('fleet')}>Check their health</Button>
              {/if}
            </div>
            <div
              class="grid grid-cols-[repeat(auto-fill,minmax(13.5rem,1fr))] overflow-hidden rounded-b-lg border-t border-line"
            >
              {#each workspace.sources as s (s.id)}
                {const alerts = $derived(alertsOf(s.id))}
                <button
                  type="button"
                  class="-mr-px -mb-px flex items-center gap-2.5 border-r border-b border-line px-3 py-2 text-left hover:bg-raised {s.id ===
                  workspace.sourceId
                    ? 'shadow-[inset_2px_0_var(--accent)]'
                    : ''}"
                  onclick={() => inspector.show({ kind: 'device', source: s.id }, true)}
                >
                  <SourceMark source={s} />
                  <span class="min-w-0 flex-1">
                    <span class="block truncate font-medium">{s.name}</span>
                    <span class="block truncate text-xs text-faint">
                      {[s.kind === 'file' ? 'File' : s.model, s.version, s.role].filter(Boolean).join(' · ')}
                    </span>
                  </span>
                  {#if alerts}<Badge tone="bad">{alerts}</Badge>
                  {:else if s.watched}<span class="text-2xs text-faint">watched</span>
                  {/if}
                </button>
              {/each}
            </div>
          </section>
        </div>

        <div class="flex min-w-0 flex-col gap-4">
          <section class="card" aria-labelledby="configuration">
            <h2 id="configuration" class="heading m-0 px-3 py-2.5">
              {on ? workspace.place : 'Configuration'}
            </h2>
            {#if on}
              <a class="block border-t border-line px-3 py-2.5 hover:bg-raised" href={href('audit')}>
                <div class="flex items-end gap-3">
                  <div class="min-w-0 flex-1">
                    <div class="label">Audit</div>
                    <div class="flex items-baseline gap-1.5">
                      <span class="num text-2xl font-semibold">
                        {score === null ? '–' : Math.round(score)}
                      </span>
                      <span class="text-soft">of 100</span>
                    </div>
                  </div>
                  {#if history.length > 1}<Spark
                      values={history}
                      most={100}
                      width={90}
                      height={28}
                      label="Score so far"
                    />{/if}
                </div>
              </a>
              <div class="border-t border-line px-3 py-2.5">
                <Loaded of={rules} lines={2}>
                  {#snippet children(a)}
                    <a
                      class="mb-1.5 flex cursor-default items-baseline justify-between hover:text-ink"
                      href={href('policy')}
                    >
                      <span class="label">Rules</span><span class="num font-medium">{count(a.rules)}</span>
                    </a>
                    <VerdictBar assessment={a} />
                  {/snippet}
                </Loaded>
              </div>
              <a
                class="block border-t border-line px-3 py-2.5 hover:bg-raised"
                href={href('policy/exposure')}
              >
                <div class="flex items-baseline justify-between">
                  <span class="label">Reachable from outside</span>
                </div>
                {#if exposure.data}
                  <div>
                    {#if !exposure.data.external.length}Not known: no zone is known to lead outside
                    {:else if !open.length}Nothing is open to everybody
                    {:else}{plural(open.length, 'opening')} for anybody{#if bare}<span class="text-warn">
                          , {count(bare)} without inspection
                        </span>{/if}
                    {/if}
                  </div>
                {/if}
              </a>
            {:else if workspace.outlineProblem}
              <div class="p-3"><FaultNote fault={workspace.outlineProblem} /></div>
            {:else}
              <div class="flex flex-col items-start gap-2 border-t border-line p-3">
                {#if workspace.reading}
                  <span class="flex items-center gap-2 text-soft">
                    <Spinner /> Reading it from the device
                  </span>
                {:else}
                  <span class="text-soft">Which one do you want to look at?</span>
                  {#each workspace.sources.filter((s) => !s.parent).slice(0, 6) as s (s.id)}
                    <Button onclick={() => void workspace.open(s.id)}>{s.name}</Button>
                  {/each}
                {/if}
              </div>
            {/if}
          </section>

          <section class="card" aria-labelledby="recently">
            <div class="flex items-center px-3 py-2.5">
              <h2 id="recently" class="heading m-0 flex-1">Recently</h2>
              <a class="link text-xs" href={href('settings/log')}>All</a>
            </div>
            <ul class="m-0 list-none border-t border-line p-0 py-1">
              {#each activity.data ?? [] as a (a.id)}
                <li class="flex items-baseline gap-2 px-3 py-1 text-sm">
                  <span class="min-w-0 flex-1 truncate" title={a.detail}>
                    {activityName(a.action)}
                    {a.target}
                    {#if a.outcome !== 'ok'}<span class="text-bad">({a.outcome})</span>{/if}
                  </span>
                  <span class="shrink-0 text-xs text-faint">{ago(a.at)}</span>
                </li>
              {:else}
                <li class="px-3 py-2 text-soft">Nothing yet</li>
              {/each}
            </ul>
          </section>
        </div>
      </div>
    </div>
  {/if}
</Page>
