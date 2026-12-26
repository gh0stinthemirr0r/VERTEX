<script lang="ts">
  // One configuration of one source, and a place in it. For comparing two.
  import type { On, TargetRef } from '$lib/contract';
  import { moment } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { sameTarget, workspace } from '$lib/workspace.svelte';

  interface Props {
    label: string;
    source: string;
    snapshot: number | null;
    target: TargetRef | null;
    /** Leave the place out. */
    whole?: boolean;
  }
  let {
    label,
    source = $bindable(),
    snapshot = $bindable(),
    target = $bindable(),
    whole = false,
  }: Props = $props();

  const kept = $derived(workspace.sources.filter((s) => s.snapshot));

  const snapshots = query('snapshots.list', () => {
    // There is another one after a commit.
    void workspace.sources.find((s) => s.id === source)?.snapshot?.id;
    return source || null;
  });
  const mine = $derived((snapshots.data ?? []).filter((s) => s.source === source));
  const outline = query('policy.outline', () =>
    source && snapshot !== null && !whole ? ({ source, snapshot } satisfies On) : null,
  );
  const places = $derived.by(() => {
    const o = outline.data;
    if (!o) return [];
    const scopes = o.scopes.map((s) => ({ target: s.target, name: s.label ?? s.name }));
    if (o.kind !== 'panorama') return scopes;
    const devices = o.devices.flatMap((d) =>
      d.systems.map(([vsys]) => ({
        target: { type: 'device', serial: d.serial, vsys } as TargetRef,
        name: d.systems.length > 1 ? `${d.name || d.serial} ${vsys}` : d.name || d.serial,
      })),
    );
    return [...scopes, ...devices];
  });

  // A source starts with its newest configuration.
  $effect(() => {
    const first = mine[0];
    if (first && !snapshots.loading && !mine.some((s) => s.id === snapshot)) snapshot = first.id;
  });
  $effect(() => {
    const o = outline.data;
    if (o && !places.some((p) => sameTarget(p.target, target))) target = o.first;
  });
</script>

<div class="flex min-w-0 flex-wrap items-center gap-2" role="group" aria-label={label}>
  <span class="label w-14 shrink-0">{label}</span>
  <select
    class="field min-w-40 flex-1"
    aria-label="{label}, device"
    bind:value={source}
    onchange={() => {
      snapshot = null;
      target = null;
    }}
  >
    {#if !source}<option value="">Choose</option>{/if}
    {#each kept as s (s.id)}<option value={s.id}>{s.name}</option>{/each}
  </select>
  <select class="field min-w-56 flex-[2]" aria-label="{label}, configuration" bind:value={snapshot}>
    {#each mine as s, i (s.id)}
      <option value={s.id}>
        {moment(s.takenAt)}{i === 0 ? ', newest' : ''}{s.note || s.reason ? `, ${s.note || s.reason}` : ''}
      </option>
    {/each}
  </select>
  {#if !whole}
    <select
      class="field min-w-40 flex-1"
      aria-label="{label}, place"
      value={places.findIndex((p) => sameTarget(p.target, target))}
      onchange={(e) => (target = places[Number(e.currentTarget.value)]?.target ?? null)}
    >
      {#each places as p, i (i)}<option value={i}>{p.name}</option>{/each}
    </select>
  {/if}
</div>
