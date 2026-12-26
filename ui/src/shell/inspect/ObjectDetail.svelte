<script lang="ts">
  import type { ObjectDetail, ObjectLink, On, UsedBy } from '$lib/contract';
  import { count, kindOf, plural, words } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { query } from '$lib/query.svelte';
  import { trail } from '$lib/trail.svelte';
  import ObjectName from '../../parts/ObjectName.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Unfold from '../../parts/Unfold.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Code from '../../ui/Code.svelte';
  import Grow from '../../ui/Grow.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Section from '../../ui/Section.svelte';
  import Configured from './Configured.svelte';
  import Head from './Head.svelte';
  import Pushed from './Pushed.svelte';

  let { on, object }: { on: On; object: ObjectLink } = $props();

  const detail = query('objects.get', () => ({ on, object }));

  $effect(() => {
    const d = detail.data;
    if (!d || d.object.name !== object.name) return;
    trail.add({
      kind: 'object',
      title: object.name,
      text: `${d.label} in ${d.scopeName}${d.value && `: ${d.value}`}. Used in ${plural(d.usedBy.length, 'place')}.`,
      path: 'policy/objects',
      values: { object: `${object.kind}.${object.scope}.${object.name}` },
      on,
    });
  });

  const byField = $derived.by(() => {
    const all = new Map<string, UsedBy[]>();
    for (const u of detail.data?.usedBy ?? []) {
      const key = u.type === 'setting' ? 'Settings' : u.type === 'object' ? 'Objects' : words(u.field);
      all.set(key, [...(all.get(key) ?? []), u]);
    }
    return [...all];
  });

  /** What it comes to, unless its value or its members say just that. */
  function sum(d: ObjectDetail): { title: string; note: string } | null {
    const members = d.unfolded.children;
    const [one, many] = d.object.kind.startsWith('application')
      ? ['application', 'applications']
      : ['address', 'addresses'];
    const size = d.coverSize === null ? '' : plural(d.coverSize, one, many);
    const note = size && d.coverMore ? `${size}, perhaps more` : size;
    if (d.object.kind === 'custom-url-category') return { title: 'Entries', note: count(d.covers.length) };
    if (d.object.kind === 'application-filter') return { title: 'Selects', note };
    if (d.object.kind === 'address-group') return { title: 'Covers', note };
    const said = new Set([d.value, ...members.flatMap((m) => [m.name, m.value])]);
    return d.covers.every((c) => said.has(c)) || !members.length ? null : { title: 'Covers', note };
  }
</script>

<Loaded of={detail}>
  {#snippet children(d)}
    <Head title={d.object.name} about="{d.label} in {d.scopeName}">
      {#snippet badges()}
        <Badge tone={d.usedBy.length ? 'plain' : 'warn'}>
          {d.usedBy.length ? `Used in ${plural(d.usedBy.length, 'place')}` : 'Nothing uses it'}
        </Badge>
        {#each d.tags as t (t)}<Badge>{t}</Badge>{/each}
      {/snippet}
    </Head>
    {#if d.written.pushed}<Pushed {on} />{/if}
    {#if d.description}<p class="text m-0 border-b border-line p-3">{d.description}</p>{/if}
    {#if d.hiddenBy}
      <div class="p-3">
        <Notice tone="warn" title="Hidden here">
          Another definition closer to the open place is used instead: <ObjectName object={d.hiddenBy} {on} />
        </Notice>
      </div>
    {/if}
    {const members = $derived(d.unfolded.children)}
    {const covers = $derived(sum(d))}
    {#if members.length}
      <Section title="Members" note={members.length}><Unfold items={members} {on} /></Section>
    {:else if d.value && covers?.title !== 'Entries'}
      <Section title="Value">
        <div class="text font-mono text-xs break-words">{d.value}</div>
      </Section>
    {/if}
    {#if covers}
      <Section title={covers.title} note={covers.note}>
        {#if d.covers.length}
          <Code text={d.covers.join('\n')} most="12rem" label={covers.title} />
        {:else}
          <p class="m-0 text-soft">
            {d.coverMore ? 'Only the firewall knows.' : 'Nothing.'}
          </p>
        {/if}
      </Section>
    {/if}
    {#if d.liveMembers}
      <Section title="On the firewall now" note={count(d.liveMembers.length)}>
        <Code text={d.liveMembers.join('\n')} most="12rem" label="Live members" />
      </Section>
    {/if}
    <Section title="Where it is used" note={d.usedBy.length}>
      {#each byField as [name, uses] (name)}
        <div class="mb-2 last:mb-0">
          <div class="label">{name}</div>
          <Grow items={uses} first={100}>
            {#snippet children(u)}
              <div class="flex min-w-0 items-baseline gap-2 text-sm">
                {#if u.type === 'rule'}
                  <RuleName rule={u.rule} {on} />
                  <span class="shrink-0 text-xs text-faint">{u.scopeName}{u.disabled ? ', off' : ''}</span>
                {:else if u.type === 'object'}
                  <ObjectName object={u.object} {on} />
                  <span class="shrink-0 text-xs text-faint">
                    {kindOf(u.object)}, {u.scopeName}
                  </span>
                {:else}
                  <span class="text truncate font-mono text-xs">{u.path}</span>
                {/if}
              </div>
            {/snippet}
          </Grow>
        </div>
      {:else}
        <p class="m-0 text-soft">No rule, object or setting refers to it.</p>
      {/each}
    </Section>
    {#if d.twins.length}
      <Section title="Same meaning" note={d.twins.length}>
        {#each d.twins as t, i (i)}<div><ObjectName object={t} {on} /></div>{/each}
      </Section>
    {/if}
    {#if /^[\d.:a-f/]+$/i.test(d.value)}
      <div class="border-b border-line p-3">
        <button type="button" class="link" onclick={() => inspector.address(on, d.value)}>
          Everything known about {d.value}
        </button>
      </div>
    {/if}
    <Configured
      written={d.written}
      open={!members.length && !['address', 'service', 'custom-url-category'].includes(object.kind)}
    />
  {/snippet}
</Loaded>
