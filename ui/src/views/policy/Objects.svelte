<script lang="ts">
  import type { BrokenName, ObjectRow, On } from '$lib/contract';
  import { count, plural, words } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, narrowed, windowed, type Column } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import ObjectName from '../../parts/ObjectName.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Section from '../../ui/Section.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Table from '../../ui/Table.svelte';

  let { on }: { on: On } = $props();

  const kind = $derived(router.values.kind ?? '');
  const text = $derived(router.values.text ?? '');
  const unused = $derived(router.values.unused === 'yes');
  const everywhere = $derived(router.values.everywhere === 'yes');
  const reviewing = $derived(kind === 'review');

  const kinds = query('objects.kinds', () => ({}));
  const list = windowed(
    'objects.list',
    () =>
      reviewing ? null : { on, kinds: kind ? [kind] : [], unused, everywhere, ...(text ? { text } : {}) },
    (p) => ({ total: p.matched, rows: p.rows }),
  );
  const review = query('objects.review', () => on);

  const counts = $derived(new Map(list.page?.kinds ?? []));
  const problems = $derived((review.data?.broken.length ?? 0) + (review.data?.twins.length ?? 0));

  // A link to one object shows it on the right.
  $effect(() => {
    const [k, scope, ...name] = (router.values.object ?? '').split('.');
    if (k && scope && name.length)
      inspector.object(on, { kind: k, scope: Number(scope), name: name.join('.') });
  });

  const key = (r: ObjectRow) => `${r.object.kind}.${r.object.scope}.${r.object.name}`;
  const selected = $derived(
    inspector.subject?.kind === 'object'
      ? `${inspector.subject.object.kind}.${inspector.subject.object.scope}.${inspector.subject.object.name}`
      : null,
  );

  const columns: Column<ObjectRow>[] = [
    { id: 'name', name: 'Name', width: 180, grow: 1.2, text: (r) => r.object.name },
    { id: 'kind', name: 'Kind', width: 120, text: (r) => r.label },
    { id: 'value', name: 'Value', width: 200, grow: 2, mono: true, text: (r) => r.value },
    { id: 'uses', name: 'Uses', width: 60, end: true, text: (r) => r.uses },
    { id: 'scope', name: 'Defined in', width: 110, grow: 0.5, text: (r) => r.scopeName },
    { id: 'tags', name: 'Tags', width: 100, grow: 0.5, text: (r) => r.tags.join(', ') },
    { id: 'description', name: 'Description', width: 160, grow: 1, text: (r) => r.description, hidden: true },
  ];

  const brokenBy = $derived.by(() => {
    const all = new Map<string, BrokenName[]>();
    for (const b of review.data?.broken ?? []) all.set(b.name, [...(all.get(b.name) ?? []), b]);
    return [...all];
  });
</script>

{#snippet name(r: ObjectRow)}<span class="truncate font-medium" data-cut="">{r.object.name}</span>{/snippet}
{#snippet uses(r: ObjectRow)}
  {#if r.uses === 0}<Badge tone="warn">None</Badge>
  {:else if !r.live}<Badge hint="Only things that nothing uses refer to it">{r.uses}, idle</Badge>
  {:else}{count(r.uses)}{/if}
{/snippet}

<div class="flex min-h-0 flex-1">
  <nav class="scroll w-48 shrink-0 border-r border-line py-2" aria-label="Kinds of object">
    {#snippet entry(id: string, label: string, n: number | undefined, alarm = false)}
      <button
        type="button"
        class="flex w-full items-center gap-2 px-3 py-1 text-left text-sm {kind === id
          ? 'bg-accent-wash font-medium text-ink'
          : 'text-soft hover:bg-hover hover:text-ink'}"
        aria-current={kind === id ? 'true' : undefined}
        onclick={() => router.set({ kind: id, object: null })}
      >
        <span class="min-w-0 flex-1 truncate">{label}</span>
        {#if n}<span class="num text-xs {alarm ? 'text-warn' : 'text-faint'}">{count(n)}</span>{/if}
      </button>
    {/snippet}
    {@render entry('', 'All objects', list.page?.total)}
    {@render entry('review', 'To review', problems, true)}
    <div class="my-2 border-t border-line"></div>
    {#each kinds.data ?? [] as [slug, label] (slug)}
      {#if counts.get(slug) || kind === slug || reviewing}{@render entry(slug, label, counts.get(slug))}{/if}
    {/each}
  </nav>

  {#if reviewing}
    <div class="scroll min-w-0 flex-1">
      <Loaded of={review}>
        {#snippet children(r)}
          <Section title="Names that lead nowhere" note={r.broken.length}>
            {#if r.broken.length === 0}<p class="m-0 text-sm text-soft">Every name is defined.</p>
            {:else}
              <p class="mt-0 text-sm text-soft">A commit fails while a name leads nowhere.</p>
              {#each brokenBy as [n, by] (n)}
                <div
                  class="flex flex-wrap items-baseline gap-x-2 border-b border-line py-1.5 text-sm last:border-b-0"
                >
                  <span class="font-mono text-xs text-bad">{n}</span>
                  <span class="text-soft">in</span>
                  {#each by as b, i (i)}
                    {#if b.usedBy.type === 'rule'}<RuleName rule={b.usedBy.rule} {on} /><span
                        class="text-xs text-faint"
                      >
                        {words(b.usedBy.field)}
                      </span>
                    {:else if b.usedBy.type === 'object'}<ObjectName object={b.usedBy.object} {on} />
                    {:else}<span class="font-mono text-xs">{b.usedBy.path}</span>{/if}
                  {/each}
                </div>
              {/each}
            {/if}
          </Section>
          <Section title="Objects that mean the same" note={r.twins.length}>
            {#if r.twins.length === 0}<p class="m-0 text-sm text-soft">No two objects have the same value.</p>
            {:else}
              {#each r.twins as t, i (i)}
                <div
                  class="flex flex-wrap items-baseline gap-x-2 border-b border-line py-1.5 text-sm last:border-b-0"
                >
                  <span class="font-mono text-xs">{t.value}</span><span class="text-xs text-faint">
                    {t.label}
                  </span>
                  <span class="flex min-w-0 flex-wrap gap-x-2">
                    {#each t.objects as o (`${o.scope} ${o.name}`)}<ObjectName object={o} {on} />{/each}
                  </span>
                </div>
              {/each}
            {/if}
          </Section>
          <Section title="Objects nothing uses" note={r.unused}>
            {#if r.unused === 0}<p class="m-0 text-sm text-soft">Every object is used.</p>
            {:else}
              <p class="m-0 text-sm text-soft">
                {plural(r.unused, 'object')} of {count(r.total)} can go.
                <button type="button" class="link" onclick={() => router.set({ kind: '', unused: 'yes' })}>
                  Show them
                </button>, or let
                <button type="button" class="link" onclick={() => router.go('change/cleanup')}>
                  Clean up
                </button> work out the commands.
              </p>
            {/if}
          </Section>
        {/snippet}
      </Loaded>
    </div>
  {:else}
    <div class="flex min-w-0 flex-1 flex-col">
      <div class="flex flex-wrap items-center gap-3 border-b border-line px-4 py-2.5">
        <input
          class="field max-w-80 min-w-48 flex-1"
          placeholder="Find a name, a value, or an address it contains"
          aria-label="Find an object"
          value={text}
          oninput={(e) => router.set({ text: e.currentTarget.value })}
        />
        <Switch checked={unused} onchange={(v) => router.set({ unused: v ? 'yes' : null })}>Not used</Switch>
        {#if (workspace.outline?.scopes.length ?? 0) > 1}
          <Switch checked={everywhere} onchange={(v) => router.set({ everywhere: v ? 'yes' : null })}>
            Every device group
          </Switch>
        {/if}
        <span class="num ml-auto text-xs text-soft">
          {list.page ? plural(list.page.matched, 'object') : ''}
        </span>
        <Export
          name="{workspace.place}-objects"
          subject={async (data) => ({
            type: 'given',
            document: asDocument(
              kinds.data?.find(([slug]) => slug === kind)?.[1] ?? 'Objects',
              narrowed(
                everywhere ? 'every device group' : workspace.place,
                text,
                unused && 'only unused ones',
              ),
              workspace.isLab,
              columns,
              await list.all(data ? { whole: true } : undefined),
              { data },
            ),
          })}
        />
      </div>
      {#if list.error}
        <div class="p-4"><FaultNote fault={list.error} retry={list.refresh} /></div>
      {:else}
        <Table
          name="objects"
          label="Objects"
          rows={list}
          {columns}
          {selected}
          id={key}
          cells={{ name, uses }}
          onselect={(r) => inspector.object(on, r.object, true)}
        >
          {#snippet empty()}{#if !list.loading}<Empty
                title={text || unused ? 'No object fits' : 'There are no objects here'}
              />{/if}{/snippet}
        </Table>
      {/if}
    </div>
  {/if}
</div>
