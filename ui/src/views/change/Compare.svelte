<script lang="ts">
  // Two configurations: what was written differently, and what that means for
  // traffic. The second is worked out for every session there can be.
  import { untrack } from 'svelte';
  import ArrowUpDown from '@lucide/svelte/icons/arrow-up-down';
  import Equal from '@lucide/svelte/icons/equal';
  import type { CompareRequest, On, TargetRef } from '$lib/contract';
  import { effectName, effectTone, plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import GuardLine from '../../parts/GuardLine.svelte';
  import PlacePicker from '../../parts/PlacePicker.svelte';
  import TrafficChange from '../../parts/TrafficChange.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Section from '../../ui/Section.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Replay from './Replay.svelte';
  import TextChanges from './TextChanges.svelte';

  interface Side {
    source: string;
    snapshot: number | null;
    target: TargetRef | null;
  }

  function write(s: Side): string {
    if (!s.source || s.snapshot === null) return '';
    const t = s.target;
    const place = !t ? [] : t.type === 'scope' ? ['scope', t.name] : ['device', t.serial, t.vsys];
    return [s.source, s.snapshot, ...place].join(':');
  }
  function read(text = ''): Side {
    const [source = '', snapshot, kind, ...rest] = text.split(':');
    const target: TargetRef | null =
      kind === 'scope'
        ? { type: 'scope', name: rest.join(':') }
        : kind === 'device'
          ? { type: 'device', serial: rest[0] ?? '', vsys: rest[1] ?? '' }
          : null;
    return { source, snapshot: snapshot ? Number(snapshot) : null, target };
  }

  let before = $state<Side>(read(router.values.before));
  let after = $state<Side>(read(router.values.after));
  const everywhere = $derived(router.values.one !== 'yes');

  const on = (s: Side): On | null =>
    s.source && s.snapshot !== null
      ? { source: s.source, snapshot: s.snapshot, ...(s.target && !everywhere ? { target: s.target } : {}) }
      : null;
  const [was, is] = $derived([on(before), on(after)]);
  const same = $derived(!!was && !!is && write(before) === write(after));

  // Without a choice: the newest configuration of what is open, and the one before it.
  // Where only one is stored, it stands on both sides. Nobody chose that, so a second
  // one takes its place there.
  let single = $state(false);
  const stored = query('snapshots.list', () => {
    const source = before.source ? (single && same ? before.source : null) : workspace.sourceId;
    void workspace.sources.find((s) => s.id === source)?.snapshot?.id;
    return source || null;
  });
  $effect(() => {
    // The answer from last time may lack the newest.
    if (stored.loading) return;
    const [newest, older] = stored.data ?? [];
    untrack(() => {
      const second = single && same && !!older;
      if (!newest || (before.source && !second)) return;
      const place = { source: newest.source, target: workspace.target };
      if (!after.source || second) after = { ...place, snapshot: newest.id };
      before = { ...place, snapshot: (older ?? newest).id };
      single = !older;
    });
  });

  // Somebody followed a link to here.
  $effect(() => {
    const [b, a] = [router.values.before, router.values.after];
    untrack(() => {
      if (b && b !== write(before)) before = read(b);
      if (a && a !== write(after)) after = read(a);
    });
  });
  // The address follows the choice.
  $effect(() => {
    const chosen = { before: write(before), after: write(after) };
    const meant = !(single && same);
    untrack(() => {
      if (meant && chosen.before && chosen.after) router.set(chosen);
    });
  });

  const request = $derived<CompareRequest | null>(
    was && is && !same && (everywhere || (before.target && after.target))
      ? { before: was, after: is, everywhere }
      : null,
  );
  const compared = query('change.compare', () => request);

  $effect(() => {
    const c = compared.data;
    if (!c) return;
    const other = c.policies.filter((p) => !p.equivalent).length;
    trail.add({
      kind: 'comparison',
      title:
        c.before.source === c.after.source
          ? `${workspace.sourceName(c.before.source)} before and after`
          : `${workspace.sourceName(c.before.source)} and ${workspace.sourceName(c.after.source)}`,
      text: other
        ? `Traffic is treated differently in ${plural(other, 'place')}.`
        : c.also.length
          ? `The security rules treat traffic as before. ${c.also.map((a) => a.what).join(', ')} differ.`
          : `${plural(c.changes.length + c.more, 'difference')} in the text, none for traffic.`,
      path: 'change',
      values: { ...router.values },
      lab: workspace.fromLab(c.before.source, c.after.source),
    });
  });
</script>

<div class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-3">
  <div class="flex min-w-0 flex-1 basis-[36rem] flex-col gap-2">
    <PlacePicker
      label="Before"
      bind:source={before.source}
      bind:snapshot={before.snapshot}
      bind:target={before.target}
      whole={everywhere}
    />
    <PlacePicker
      label="After"
      bind:source={after.source}
      bind:snapshot={after.snapshot}
      bind:target={after.target}
      whole={everywhere}
    />
  </div>
  <div class="flex flex-col items-start gap-2">
    <Switch
      checked={everywhere}
      hint="Off to choose one device group or virtual system on each side, for example to compare two sites"
      onchange={(v) => router.set({ one: v ? null : 'yes' })}
    >
      Every place
    </Switch>
    <div class="flex gap-2">
      <Button
        small
        icon={ArrowUpDown}
        onclick={() => {
          [before, after] = [after, before];
        }}
      >
        Swap
      </Button>
      {#if request}
        <Export small name="comparison" subject={() => request && { type: 'comparison', request }} />
      {/if}
    </div>
  </div>
</div>

<div class="scroll min-h-0 flex-1">
  {#if !before.source}
    <Empty
      icon={Equal}
      title="Nothing to compare yet"
      text="Choose two configurations: of one device at two times, or of two devices."
    />
  {:else if same}
    <Empty
      icon={Equal}
      title="Both sides are the same configuration"
      text={single
        ? 'Only one is stored of this device so far. A new one is kept whenever it is read and has changed.'
        : 'Choose another time or another device on one of the sides.'}
    />
  {:else}
    <Loaded of={compared} lines={8}>
      {#snippet children(c)}
        {const changed = $derived(c.policies.filter((p) => !p.equivalent))}
        {const alike = $derived(c.policies.filter((p) => p.equivalent))}
        {const kinds = $derived([...new Set(changed.flatMap((p) => p.rows.map((r) => r.kind)))])}
        {const quiet = $derived(!changed.length && !c.also.length)}
        <div
          class="flex flex-wrap items-center gap-x-4 gap-y-1 border-b border-line px-4 py-3 {quiet
            ? 'bg-good-wash'
            : 'bg-warn-wash'}"
        >
          <span class="text-lg font-semibold {quiet ? 'text-good' : 'text-warn'}">
            {#if changed.length}Traffic is treated differently
            {:else if c.also.length}The security rules treat traffic as before, but more has changed
            {:else}No difference for traffic{/if}
          </span>
          <span class="text-sm">
            {#if changed.length}
              In {changed.length} of {plural(c.policies.length, 'place')}
            {:else}
              Proven for every session in {plural(c.policies.length, 'place')}
            {/if}
          </span>
          {#each kinds as k (k)}
            <Badge tone={effectTone[k]}>
              {changed.reduce((n, p) => n + p.rows.filter((r) => r.kind === k).length, 0)}
              {effectName[k].toLowerCase()}
            </Badge>
          {/each}
        </div>

        {#if c.guards.length}
          <Section title="Guardrails" note={c.guards.length}>
            {#each c.guards as g, i (i)}<GuardLine result={g} on={is} />{/each}
          </Section>
        {/if}
        {#each changed as p (p.name)}
          <Section title="Traffic in {p.name}" note={plural(p.rows.length, 'difference')}>
            <TrafficChange
              change={p}
              before={was && { ...was, target: p.target }}
              after={is && { ...is, target: p.target }}
            />
          </Section>
        {/each}
        {#if c.also.length}
          <Section title="Changed as well, not compared session by session" note={c.also.length}>
            {#each c.also as a, i (i)}
              <div class="border-b border-line py-1.5 text-sm last:border-b-0">
                <span class="font-medium">{a.what}:</span>
                {a.names.join(', ')}{a.more ? ` and ${a.more} more` : ''}
                <span class="text-faint">in {a.places.join(', ')}</span>
              </div>
            {/each}
            <p class="m-0 mt-2 text-sm text-soft">
              These can change what happens to traffic. Follow a session on both sides to see what they do to
              it.
            </p>
          </Section>
        {/if}
        {#if changed.length && alike.length}
          <p class="m-0 border-b border-line px-4 py-2 text-sm text-soft">
            Proven to be the same for every session: {alike.map((p) => p.name).join(', ')}.
          </p>
        {/if}
        {#if c.gone.length || c.new.length}
          <p class="m-0 border-b border-line px-4 py-2 text-sm">
            {#if c.new.length}Only after: {c.new.join(', ')}.{/if}
            {#if c.gone.length}Only before: {c.gone.join(', ')}.{/if}
          </p>
        {/if}
        <Section title="Differences in the text" note={c.changes.length + c.more}>
          {#if c.changes.length}<TextChanges changes={c.changes} more={c.more} />
          {:else}<p class="m-0 text-sm text-soft">Both say the same.</p>{/if}
        </Section>
        {#if c.lists.length}
          <Section title="Lists and dynamic groups with other members" note={c.lists.length}>
            {#each c.lists as l (l.name)}
              <div class="border-b border-line py-1.5 text-sm last:border-b-0">
                <span class="font-medium">{l.name}</span>
                <span class="text font-mono text-xs">
                  {#each l.added as a (a)}<span class="ml-2 text-good">+ {a}</span>{/each}
                  {#each l.removed as a (a)}<span class="ml-2 text-bad">− {a}</span>{/each}
                </span>
              </div>
            {/each}
          </Section>
        {/if}
        {#if was && is}
          <Section title="Try it with real sessions" open={false}>
            <Replay trial={{ type: 'between', before: was, after: is }} places={[was, is]} />
          </Section>
        {/if}
      {/snippet}
    </Loaded>
  {/if}
</div>
