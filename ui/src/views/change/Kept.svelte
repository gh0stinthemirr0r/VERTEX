<script lang="ts">
  // The state of devices before some work, held against the state after it:
  // neighbours, tunnels, routes, interfaces, licences and more.
  import Camera from '@lucide/svelte/icons/camera';
  import GitCompare from '@lucide/svelte/icons/git-compare';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { AlertSeverity, ComparedFacts, Keepsake } from '$lib/contract';
  import { ago, alertTone, moment, plural, sentence, words } from '$lib/format';
  import { action, attempt } from '$lib/query.svelte';
  import { call, RpcFault } from '$lib/rpc';
  import { toast } from '$lib/toasts.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Section from '../../ui/Section.svelte';
  import Spinner from '../../ui/Spinner.svelte';

  const kept = action('device.kept');
  const load = () => void kept.run(null);
  $effect(load);

  let chosen = $state<string[]>([]);
  let label = $state('');
  let keeping = $state(false);

  async function keep() {
    keeping = true;
    const said = label.trim() || 'Before the change';
    const done = await Promise.allSettled(
      chosen.map((source) => call('device.keep', { source, label: said })),
    );
    keeping = false;
    // Now it can still be put right.
    const partly = done.flatMap((d) => {
      const lacks = d.status === 'fulfilled' ? Object.entries(d.value.facts.missing) : [];
      return d.status === 'fulfilled' && lacks.length
        ? [
            `${workspace.called(d.value)}: ${lacks.map(([part, why]) => `${words(part)} (${why})`).join(', ')}`,
          ]
        : [];
    });
    if (partly.length)
      toast.warn(`${plural(partly.length, 'device')} did not tell everything`, { detail: partly.join('\n') });
    const failed = done.flatMap((d, i) =>
      d.status === 'rejected'
        ? [`${workspace.sourceName(chosen[i] ?? '')}: ${RpcFault.from(d.reason).message}`]
        : [],
    );
    if (failed.length)
      toast.bad(`No state from ${plural(failed.length, 'device')}`, { detail: failed.join('\n') });
    if (failed.length < done.length)
      toast.good(`Kept the state of ${plural(done.length - failed.length, 'device')}`);
    load();
  }

  /** What was kept together belongs together. */
  interface Group {
    key: string;
    label: string;
    at: number;
    items: Keepsake[];
  }
  const groups = $derived.by(() => {
    const out: Group[] = [];
    for (const k of [...(kept.result ?? [])].sort((a, b) => b.at - a.at)) {
      const g = out.find(
        (x) =>
          x.label === k.label &&
          Math.abs(x.at - k.at) < 15 * 60_000 &&
          !x.items.some((i) => i.source === k.source),
      );
      if (g) g.items.push(k);
      else out.push({ key: k.id, label: k.label, at: k.at, items: [k] });
    }
    return out;
  });

  let open = $state<Group | null>(null);
  let against = $state('');
  let busy = $state(false);
  let results = $state.raw<{ of: Keepsake; found: ComparedFacts | RpcFault }[]>([]);
  let turn = 0;

  async function compare(g: Group, with_: string) {
    open = g;
    against = with_;
    busy = true;
    const mine = ++turn;
    const other = groups.find((x) => x.key === with_);
    const all = await Promise.all(
      g.items.map(async (of) => {
        const after = other?.items.find((i) => i.source === of.source)?.id;
        if (other && !after) {
          const message = `Its state was not kept in ‘${other.label}’.`;
          return { of, found: RpcFault.from({ kind: 'missing', message }) };
        }
        const found = await call('device.compareKept', { before: of.id, ...(after ? { after } : {}) }).catch(
          (e) => RpcFault.from(e),
        );
        return { of, found };
      }),
    );
    if (mine !== turn) return;
    busy = false;
    results = all;
    const lost = results.reduce((n, r) => n + serious(r.found), 0);
    const known = results.filter((r) => !(r.found instanceof RpcFault)).length;
    const unknown = results.length - known;
    trail.add({
      kind: 'facts',
      title: `${g.label} and ${other ? other.label : 'now'}`,
      text: [
        known &&
          `${lost ? plural(lost, 'serious difference') : 'No serious difference'} on ${plural(known, 'device')}.`,
        unknown && `${plural(unknown, 'device')} could not be compared.`,
      ]
        .filter(Boolean)
        .join(' '),
      path: 'change/kept',
      lab: workspace.fromLab(...results.map((r) => r.of.source)),
    });
  }

  const differences = (f: ComparedFacts | RpcFault) => (f instanceof RpcFault ? [] : f.differences);
  const serious = (f: ComparedFacts | RpcFault) =>
    differences(f).filter((d) => d.severity !== 'notice').length;
  /** What is not known comes before what has not changed. */
  const weight = (f: ComparedFacts | RpcFault) => (f instanceof RpcFault ? 0.5 : serious(f));
  const counts = (f: ComparedFacts | RpcFault) =>
    (['critical', 'warning', 'notice'] as AlertSeverity[])
      .map((s) => [s, differences(f).filter((d) => d.severity === s).length] as const)
      .filter(([, n]) => n);

  async function drop(g: Group) {
    const yes = await confirm.ask({
      title: `Delete ‘${g.label}’?`,
      text: `The state of ${plural(g.items.length, 'device')} from ${moment(g.at)} cannot be compared any more.`,
      yes: 'Delete',
      danger: true,
    });
    if (!yes) return;
    for (const i of g.items) await attempt('device.dropKept', i.id);
    if (open?.key === g.key) {
      open = null;
      results = [];
    }
    load();
  }
</script>

<form
  class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2.5"
  onsubmit={(e) => {
    e.preventDefault();
    void keep();
  }}
>
  <DevicePicker bind:chosen label="Devices to keep the state of" />
  <input
    class="field w-64"
    placeholder="Before the change"
    aria-label="What it is kept for"
    bind:value={label}
  />
  <Button type="submit" kind="main" icon={Camera} busy={keeping} disabled={!chosen.length}>
    Keep the state now
  </Button>
</form>

{#if kept.result && !groups.length}
  <Empty
    icon={Camera}
    title="Is everything as it was before?"
    text="Keep the state of the devices before an upgrade or a change. Afterwards you see what is missing: a neighbour, a tunnel, a route, an interface."
  />
{:else}
  <div class="panes panes-early">
    <div class="scroll shrink-0 border-b border-line @2xl:w-72 @4xl:w-88 @2xl:border-r @2xl:border-b-0">
      {#each groups as g (g.key)}
        <div class="border-b border-line px-4 py-3 {open?.key === g.key ? 'bg-accent-wash' : ''}">
          <div class="flex items-start gap-2">
            <div class="min-w-0 flex-1">
              <div class="truncate font-medium">{g.label}</div>
              <div class="text-xs text-soft">{moment(g.at)}, {ago(g.at)}</div>
            </div>
            <Button small kind="quiet" icon={Trash2} hint="Delete" onclick={() => void drop(g)} />
          </div>
          <div class="mt-0.5 mb-2 text-sm text-soft">
            {g.items.length > 3 ? plural(g.items.length, 'device') : g.items.map(workspace.called).join(', ')}
          </div>
          <Button small icon={GitCompare} onclick={() => void compare(g, '')}>Compare with now</Button>
        </div>
      {/each}
    </div>
    <div class="scroll min-w-0 flex-1">
      {#if open}
        {const g = $derived(open)}
        <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2.5">
          <span class="heading">{g.label}</span>
          <span class="text-soft">and</span>
          <select
            class="field w-64"
            aria-label="Compare with"
            value={against}
            onchange={(e) => void compare(g, e.currentTarget.value)}
          >
            <option value="">now</option>
            {#each groups.filter((x) => x.key !== g.key) as x (x.key)}
              <option value={x.key}>{x.label}, {moment(x.at)}</option>
            {/each}
          </select>
          {#if busy}<Spinner size={14} />{/if}
        </div>
        {#each [...results].sort((a, b) => weight(b.found) - weight(a.found)) as r (r.of.id)}
          {const f = $derived(r.found)}
          <Section title={workspace.called(r.of)} open={differences(f).length > 0 || f instanceof RpcFault}>
            {#snippet actions()}
              {#each counts(f) as [s, n] (s)}<Badge tone={alertTone[s]}>
                  {plural(n, s, s === 'critical' ? s : undefined)}
                </Badge>{/each}
              {#if f instanceof RpcFault}
                <Badge tone="bad">{f.kind === 'missing' ? 'Not compared' : 'No answer'}</Badge>
              {:else}
                {#if !f.differences.length}<Badge tone="good">Nothing has changed</Badge>{/if}
                <Export
                  small
                  name="{workspace.called(r.of)}-before-and-after"
                  lab={workspace.fromLab(f.before.source, f.after.source)}
                  subject={() => ({
                    type: 'facts',
                    request: { before: r.of.id, ...(f.after.id ? { after: f.after.id } : {}) },
                  })}
                />
              {/if}
            {/snippet}
            {#if f instanceof RpcFault}<FaultNote fault={f} />
            {:else}
              {#each f.differences as d, i (i)}
                <div class="flex gap-3 border-b border-line py-2 text-sm last:border-b-0">
                  <span class="w-20 shrink-0">
                    <Badge tone={alertTone[d.severity]}>{sentence(d.severity)}</Badge>
                  </span>
                  <div class="min-w-0 flex-1">
                    <div class="font-medium">{d.title}</div>
                    {#if d.before || d.after}
                      <div class="text text-soft">{d.before || 'nothing'} → {d.after || 'nothing'}</div>
                    {/if}
                    {#each d.details as x, k (k)}<div class="text font-mono text-xs text-soft">
                        {x}
                      </div>{/each}
                  </div>
                  <span class="shrink-0 text-xs text-faint">{sentence(d.area)}</span>
                </div>
              {:else}<p class="m-0 text-sm text-soft">Everything is as it was.</p>{/each}
            {/if}
          </Section>
        {/each}
      {:else}
        <Empty
          icon={GitCompare}
          title="Choose what to compare"
          text="Differences appear here, the serious ones first."
        />
      {/if}
    </div>
  </div>
{/if}
