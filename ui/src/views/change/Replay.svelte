<script lang="ts">
  // Runs sessions a firewall has logged through its rules as they are and as
  // they would be.
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import Play from '@lucide/svelte/icons/play';
  import type { On, Outline, Replay, Replayed, Source, Trial } from '$lib/contract';
  import { count, plural } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { href } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import ActionMark from '../../parts/ActionMark.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Button from '../../ui/Button.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Fold from '../../ui/Fold.svelte';
  import Grow from '../../ui/Grow.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Progress from '../../ui/Progress.svelte';

  interface Props {
    trial: Trial;
    /** Whose rules these are. The firewalls of any of them can be chosen. */
    places: On[];
    /** Which entries of the log this can concern. */
    filter?: string;
  }
  let { trial, places, filter = '' }: Props = $props();

  let chosen = $state<string[]>([]);
  let wanted = $derived(filter);
  let sessions = $state(5000);
  const replay = action('change.replay', { quiet: true });

  // An answer about something else is of no use.
  const about = $derived(JSON.stringify(trial));
  $effect(() => {
    void about;
    return replay.clear;
  });

  const ask = (on?: On) => on && { source: on.source, snapshot: on.snapshot };
  const outline = query('policy.outline', () => ask(places[0]));
  const second = query('policy.outline', () => ask(places[1]));
  /** The firewalls that get rules from a place. */
  function under(on: On | undefined, o: Outline | undefined): Source[] {
    if (!on || !o) return [];
    const own = workspace.firewalls.filter((f) => f.id === on.source || f.parent === on.source);
    // A file can say how any firewall would decide.
    const all = own.length ? own : workspace.firewalls;
    if (o.kind !== 'panorama') return all;
    const t = on.target;
    const systems = (serial: string) => o.devices.find((d) => d.serial === serial)?.systems ?? [];
    const place =
      t?.type === 'device' ? systems(t.serial).find(([vsys]) => vsys === t.vsys)?.[1] : t && t.name;
    const parents = new Map(o.scopes.map((s) => [s.name, s.parent]));
    const inside = (scope: string | null | undefined): boolean =>
      !!scope && (scope === place || inside(parents.get(scope)));
    return all.filter((f) => systems(f.serial).some(([, scope]) => !place || inside(scope)));
  }
  const devices = $derived([
    ...new Set([...under(places[0], outline.data), ...under(places[1], second.data)]),
  ]);
  $effect(() => {
    if (devices.some((d) => chosen.includes(d.id))) return;
    // The second of a pair has hardly any sessions of its own.
    const one = devices.find((d) => d.role !== 'passive') ?? devices[0];
    chosen = one ? [one.id] : [];
  });

  // What the answer is about, whatever somebody writes afterwards.
  let from = $state('');
  let asked = $state('');
  const run = () => {
    if (!chosen[0]) return;
    from = chosen[0];
    asked = wanted;
    void replay.run({ trial, device: from, filter: asked, sessions });
  };

  const sum = (list: Replayed[]) => list.reduce((n, d) => n + d.sessions, 0);
  const all = (r: Replay) => plural(r.sessions, 'logged session');
  /** What somebody asks for is meant to change something. */
  const meant = $derived(trial.type === 'wish' && trial.wish.action === 'allow');
  const title = (r: Replay) =>
    !r.sessions
      ? 'No such session was logged'
      : r.different.length
        ? `${count(sum(r.different))} of ${all(r)} would be treated differently`
        : r.perhaps.length
          ? `${count(sum(r.perhaps))} of ${all(r)} might be treated differently`
          : r.same < r.sessions
            ? `${count(r.same)} of ${all(r)} would be treated the same`
            : `${r.sessions === 1 ? 'The only' : 'All'} ${all(r)} would be treated the same`;
  const tone = (r: Replay) =>
    r.different.length && !meant
      ? 'warn'
      : r.different.length || r.perhaps.length
        ? 'note'
        : r.sessions && r.same === r.sessions && trial.type === 'between'
          ? 'good'
          : 'plain';
  /** Why this can be trusted, and where not. */
  const proof = (r: Replay) =>
    [
      r.agrees === r.sessions
        ? 'For each of them the log names the rule that is worked out here as well.'
        : `For ${count(r.agrees)} of them the log names the rule that is worked out here as well.`,
      r.unsure ? `For ${count(r.unsure)} it depends on something only the firewall knows.` : '',
      r.strange
        ? `${count(r.strange)} are between zones this configuration does not have, and are left out.`
        : '',
    ]
      .filter(Boolean)
      .join(' ');
  /** How far back that goes. */
  const reach = (r: Replay) =>
    [
      r.oldest && r.newest ? `These are from ${r.oldest} to ${r.newest}.` : '',
      r.searched === 'cut'
        ? 'The firewall did not get through its whole log in time, so there can be older ones.'
        : r.searched === 'enough'
          ? 'Older ones were not looked at.'
          : r.since
            ? `The whole log was searched. Its oldest entry is from ${r.since}.`
            : 'The whole log was searched.',
    ]
      .filter(Boolean)
      .join(' ');
</script>

{#snippet kinds(list: Replayed[])}
  <Grow items={list} first={40}>
    {#snippet children(d)}
      <div class="border-b border-line pb-2 text-sm last:border-b-0">
        <div class="flex flex-wrap items-center gap-2">
          <span class="num w-16 text-right font-medium">{count(d.sessions)}</span>
          {#if d.beforeName !== d.afterName || d.beforeAction !== d.afterAction}
            <ActionMark action={d.beforeAction} muted />{d.beforeName}
            <ArrowRight size={13} class="text-faint" />
          {/if}
          <ActionMark action={d.afterAction} /><span class="font-medium">{d.afterName}</span>
        </div>
        <div class="mt-1 flex flex-col gap-0.5 pl-18 text-xs text-soft">
          <span>
            from {plural(d.sources, 'address', 'addresses')}{d.users ? ` and ${plural(d.users, 'user')}` : ''}
            to {plural(d.destinations, 'address', 'addresses')}
          </span>
          {#each d.examples as [text, n] (text)}<span class="text font-mono">
              {text} <span class="text-faint">×{count(n)}</span>
            </span>{/each}
        </div>
      </div>
    {/snippet}
  </Grow>
{/snippet}

{#if outline.error}
  <FaultNote fault={outline.error} />
{:else if outline.data && devices.length === 0}
  <p class="m-0 text-sm text-soft">
    Connect a firewall this policy is for, and its log can be used for this.
  </p>
{:else if outline.data}
  <form
    class="flex flex-wrap items-center gap-2"
    onsubmit={(e) => {
      e.preventDefault();
      run();
    }}
  >
    <DevicePicker bind:chosen single of={devices} label="Firewall whose log to use" />
    <select class="field w-40" aria-label="How many log entries" bind:value={sessions}>
      {#each [1000, 5000, 20_000, 100_000] as n (n)}<option value={n}>{count(n)} entries</option>{/each}
    </select>
    <input
      class="field min-w-[min(100%,34rem)] flex-1 font-mono"
      placeholder="Only these, such as ( addr.src in 10.20.0.0/16 )"
      aria-label="Log filter"
      bind:value={wanted}
    />
    <Button type="submit" icon={Play} busy={replay.busy}>Replay the log</Button>
  </form>
  {#if replay.busy}<div class="mt-2"><Progress of={replay.progress} stop={replay.stop} /></div>{/if}
  {#if replay.error}<div class="mt-2"><FaultNote fault={replay.error} /></div>{/if}
  {#if replay.result && !replay.busy}
    {const r = $derived(replay.result)}
    <div class="mt-3 flex flex-col gap-3">
      <Notice tone={tone(r)} title={title(r)}>
        {reach(r)}
        {#if r.sessions}{proof(r)}{/if}
        {#snippet actions()}
          {#if r.sessions}
            <a class="link text-sm" href={href('observe/logs', { source: from, filter: asked })}>
              Look at them in the log
            </a>
          {/if}
        {/snippet}
      </Notice>
      {#if r.different.length}{@render kinds(r.different)}{/if}
      {#if r.perhaps.length}
        <div>
          <div class="label mb-0!">Perhaps different: {count(sum(r.perhaps))}</div>
          <p class="m-0 mb-2 text-sm text-soft">
            The log does not say enough about these. A session that was blocked with its first packet, for
            example, never showed what application it is.
          </p>
          {@render kinds(r.perhaps)}
        </div>
      {/if}
      {#if r.kept.length}
        <Fold open={!r.different.length && !r.perhaps.length}>
          {#snippet line()}<span class="label mb-0!">Treated as before: {count(r.same)}</span>{/snippet}
          <div class="mt-2">{@render kinds(r.kept)}</div>
        </Fold>
      {/if}
    </div>
  {/if}
{/if}
