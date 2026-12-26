<script lang="ts">
  import Hash from '@lucide/svelte/icons/hash';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import type { Area, CheckResult, Severity } from '$lib/contract';
  import {
    ago,
    compare,
    count,
    firstOf,
    plural,
    sentence,
    severityRank,
    severityTone,
    worstOf,
  } from '$lib/format';
  import { saveFile } from '$lib/platform';
  import { action, attempt, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { call } from '$lib/rpc';
  import { toast } from '$lib/toasts.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import Open from '../../parts/Open.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Chart from '../../ui/Chart.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Grow from '../../ui/Grow.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Meter from '../../ui/Meter.svelte';
  import Page from '../../ui/Page.svelte';
  import Section from '../../ui/Section.svelte';
  import CheckCard from './CheckCard.svelte';

  const audit = query('audit.run', () => workspace.on);
  const counting = action('policy.readHits');

  const area = $derived((router.values.area as Area | undefined) || undefined);
  const wanted = $derived(router.values.check ?? '');

  interface Shown {
    result: CheckResult;
    subjects: string[];
    worst: Severity | undefined;
  }
  const checks = $derived<Shown[]>(
    (audit.data?.report.checks ?? []).map((result, i) => ({
      result,
      subjects: audit.data?.subjects[i] ?? [],
      worst: worstOf(result.findings),
    })),
  );
  const here = $derived(checks.filter((c) => !area || c.result.check.area === area));
  const failed = $derived(
    here
      .filter((c) => c.result.state.type === 'failed')
      .sort((a, b) => severityRank(b.worst ?? 'info') - severityRank(a.worst ?? 'info')),
  );
  const skipped = $derived(here.filter((c) => c.result.state.type === 'skipped'));
  const passed = $derived(here.filter((c) => c.result.state.type === 'passed'));

  /** Firewalls that alone know some of what is asked, with a way to ask them. */
  const alone = $derived(
    [...new Set(here.flatMap((c) => c.result.unknown))].sort(compare).map((name) => ({
      name,
      source: workspace.sources.find((s) => s.parent === workspace.sourceId && s.name === name)?.id,
    })),
  );

  const totals = $derived.by(() => {
    const n = new Map<Severity, number>();
    for (const c of checks)
      for (const f of c.result.findings) n.set(f.severity, (n.get(f.severity) ?? 0) + 1);
    return (['critical', 'high', 'medium', 'low', 'info'] as const)
      .map((s) => [s, n.get(s) ?? 0] as const)
      .filter(([, k]) => k);
  });
  const score = $derived(audit.data?.report.score ?? null);
  const history = $derived((audit.data?.history ?? []).filter((h) => h.score !== null));
  const line = $derived(history.map((h) => [h.at, h.score ?? 0] as [number, number]));

  const tone = (s: number | null) => (s === null ? 'plain' : s >= 85 ? 'good' : s >= 60 ? 'warn' : 'bad');
  const inks = { plain: 'text-soft', good: 'text-good', warn: 'text-warn', bad: 'text-bad' };

  $effect(() => {
    if (score === null || !audit.data) return;
    trail.add({
      kind: 'audit',
      title: `Audit of ${workspace.place}`,
      text: `Score ${score} of 100, ${totals.map(([s, n]) => `${count(n)} ${s}`).join(', ') || 'no findings'}.`,
      path: 'audit',
    });
  });

  async function countMatches() {
    if (!workspace.on) return;
    // Whether a rule is of any use takes all firewalls that have it.
    const done = await counting.run({ ...workspace.on, everywhere: true });
    if (!done) return;
    if (done.missing.length) toast.warn(`No counts from ${done.missing.join(', ')}`);
    audit.refresh();
  }

  async function sarif() {
    const on = workspace.on;
    if (!on) return;
    await saveFile(`${workspace.place}-audit${workspace.isLab ? '-lab' : ''}.sarif`, (path) =>
      call('reports.sarif', { on, everywhere: false, ...(path ? { path } : {}) }),
    );
  }

  async function withdraw(id: string) {
    if (await attempt('audit.withdraw', id)) audit.refresh();
  }
</script>

<Page title="Audit" about={workspace.on ? workspace.place : undefined}>
  {#snippet actions()}
    {#if audit.data}
      {#if workspace.live && !audit.data.counted}
        <Button
          icon={Hash}
          busy={counting.busy}
          hint="Ask every firewall that has these rules how often they matched, to find those nobody uses"
          onclick={() => void countMatches()}
        >
          Count matches
        </Button>
      {/if}
      <Export
        name="{workspace.place}-audit"
        subject={() => workspace.on && { type: 'audit', on: workspace.on, everywhere: false }}
        whole={{
          name: `${workspace.source?.name}-audit`,
          subject: () => workspace.on && { type: 'audit', on: workspace.on, everywhere: true },
        }}
        extra={[{ name: 'SARIF', hint: 'for code scanning in pipelines', run: () => void sarif() }]}
      />
    {/if}
  {/snippet}
  <Open>
    {#snippet children(on)}
      <Loaded of={audit} lines={10}>
        {#snippet children(a)}
          <div class="flex min-h-0 flex-1">
            <aside class="scroll w-64 shrink-0 border-r border-line" aria-label="Score">
              <div class="border-b border-line p-4">
                <div class="flex items-baseline gap-1.5">
                  <span class="num text-3xl leading-none font-semibold {inks[tone(score)]}">
                    {score ?? '–'}
                  </span>
                  <span class="text-sm text-soft">of 100</span>
                </div>
                <div class="mt-2 flex flex-wrap gap-1">
                  {#each totals as [s, n] (s)}<Badge tone={severityTone[s]}>{count(n)} {s}</Badge>{:else}<span
                      class="text-sm text-soft"
                    >
                      No findings
                    </span>{/each}
                </div>
              </div>
              <div class="py-2" role="group" aria-label="Areas">
                {#each a.report.areas as x (x.area)}
                  <button
                    type="button"
                    class="block w-full px-4 py-1.5 text-left {area === x.area
                      ? 'bg-accent-wash'
                      : 'hover:bg-hover'}"
                    aria-pressed={area === x.area}
                    onclick={() => router.set({ area: area === x.area ? null : x.area, check: null })}
                  >
                    <span class="flex items-baseline justify-between text-sm">
                      <span class={area === x.area ? 'font-medium' : ''}>{sentence(x.area)}</span>
                      <span class="num text-xs {inks[tone(x.score)]}">{x.score ?? 'not checked'}</span>
                    </span>
                    {#if x.score !== null}
                      <span class="mt-1 block">
                        <Meter share={x.score / 100} tone={tone(x.score)} label="{sentence(x.area)}, score" />
                      </span>
                    {/if}
                  </button>
                {/each}
              </div>
              {#if line.length > 1}
                <div class="border-t border-line p-3">
                  <Chart
                    label="Score over time"
                    lines={[{ name: 'Score', points: line }]}
                    height={120}
                    most={100}
                    say={(v) => String(Math.round(v))}
                  />
                </div>
              {/if}
            </aside>

            <div class="scroll min-w-0 flex-1">
              {#if failed.length === 0}
                <Empty
                  icon={passed.length ? ShieldCheck : undefined}
                  title="{passed.length ? 'Nothing to fix' : 'Nothing could be checked'}{area
                    ? ` in ${sentence(area).toLowerCase()}`
                    : ''}"
                  text={[
                    passed.length && `${plural(passed.length, 'check')} passed.`,
                    skipped.length && `${plural(skipped.length, 'check')} could not be made.`,
                  ]
                    .filter(Boolean)
                    .join(' ')}
                />
              {/if}
              {#each failed as c (c.result.check.id)}
                <CheckCard
                  result={c.result}
                  subjects={c.subjects}
                  worst={c.worst}
                  {on}
                  open={c.result.check.id === wanted}
                  onaccepted={audit.refresh}
                />
              {/each}
              {#if a.accepted.length}
                <Section title="Accepted" note={a.accepted.length} open={false}>
                  {#each a.accepted as x (x.exception.id)}
                    <div class="flex items-start gap-3 border-b border-line py-2 text-sm last:border-b-0">
                      <div class="min-w-0 flex-1">
                        <div class="font-medium">{x.checkTitle}: {x.exception.subject}</div>
                        <div class="text-soft">{x.exception.reason}</div>
                        <div class="text-xs text-faint">
                          {x.exception.by}, {ago(x.exception.at)}{x.exception.until
                            ? `, until ${x.exception.until}`
                            : ''}
                        </div>
                      </div>
                      <Button small onclick={() => void withdraw(x.exception.id)}>Count it again</Button>
                    </div>
                  {/each}
                </Section>
              {/if}
              {#if skipped.length}
                <Section title="Could not be checked" note={skipped.length} open={false}>
                  {#each skipped as c (c.result.check.id)}
                    <div class="flex flex-wrap gap-x-2 border-b border-line py-1.5 text-sm last:border-b-0">
                      <span class="font-medium">{c.result.check.title}</span>
                      <span class="text-soft">
                        {c.result.state.type === 'skipped' ? c.result.state.reason : ''}
                      </span>
                    </div>
                  {/each}
                  {#if alone.some((x) => x.source)}
                    <div class="flex flex-wrap items-center gap-1.5 pt-2">
                      <span class="text-sm text-soft">Open the firewall itself:</span>
                      <Grow items={alone.filter((x) => x.source)} first={12}>
                        {#snippet children({ name, source })}
                          <Button small onclick={() => source && void workspace.open(source)}>{name}</Button>
                        {/snippet}
                      </Grow>
                    </div>
                  {/if}
                </Section>
              {/if}
              {#if passed.length}
                <Section title="Passed" note={passed.length} open={false}>
                  {#each passed as c (c.result.check.id)}
                    <div
                      class="flex flex-wrap items-baseline gap-x-2 border-b border-line py-1.5 text-sm last:border-b-0"
                    >
                      <span class="font-medium">{c.result.check.title}</span>
                      <span class="text-xs text-faint">
                        {sentence(c.result.check.area)}, {c.result.examined
                          ? `${plural(c.result.examined, 'thing')} examined`
                          : 'nothing here that it concerns'}
                      </span>
                      {#if c.result.unknown.length}
                        <span class="text-xs text-warn">
                          not known for {firstOf(c.result.unknown, 6)}: no template sets it
                        </span>
                      {/if}
                      {#if c.result.note}<span class="text-xs text-warn">{c.result.note}</span>{/if}
                    </div>
                  {/each}
                </Section>
              {/if}
            </div>
          </div>
        {/snippet}
      </Loaded>
    {/snippet}
  </Open>
</Page>
