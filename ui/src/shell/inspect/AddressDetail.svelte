<script lang="ts">
  import Route from '@lucide/svelte/icons/route';
  import type { Holder, On } from '$lib/contract';
  import { count, plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import ObjectName from '../../parts/ObjectName.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Grow from '../../ui/Grow.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Section from '../../ui/Section.svelte';
  import Head from './Head.svelte';

  let { on, address }: { on: On; address: string } = $props();
  const found = query('objects.whereIs', () => ({ on, address }));

  $effect(() => {
    const d = found.data;
    if (!d) return;
    const place = d.places[0];
    const where = !place
      ? 'No firewall has a route to it'
      : place.byDefault
        ? 'Only default routes lead to it'
        : `On ${place.device}, ${place.zone ? `zone ${place.zone}` : 'no zone'}`;
    const rules = d.asSource.length + d.asDestination.length + d.inPart.length;
    trail.add({
      kind: 'address',
      title: address,
      text: `${where}. ${plural(d.objects.length + d.moreObjects, 'object')}, ${plural(rules, 'rule')}.`,
      path: 'network/addresses',
      values: { q: address },
      on,
    });
  });
</script>

{#snippet holders(list: Holder[], more: number)}
  <Grow items={list} first={40}>
    {#snippet children(o)}
      <div class="flex min-w-0 items-baseline gap-2">
        <ObjectName object={o.object} {on} />
        <span class="min-w-0 flex-1 truncate font-mono text-xs text-faint">{o.value}</span>
        <span class="num shrink-0 text-xs text-faint">{o.uses ? plural(o.uses, 'use') : 'unused'}</span>
      </div>
    {/snippet}
  </Grow>
  {#if more}<p class="m-0 text-xs text-faint">and {count(more)} more with more addresses</p>{/if}
{/snippet}

<Loaded of={found}>
  {#snippet children(d)}
    <Head title={d.address} mono>
      {#snippet actions()}
        <Button
          small
          icon={Route}
          onclick={() => router.go('trace', { source: address.split('/')[0], ...workspace.link(on) })}
        >
          Trace from it
        </Button>
        <Button
          small
          icon={Route}
          onclick={() => router.go('trace', { destination: address.split('/')[0], ...workspace.link(on) })}
        >
          Trace to it
        </Button>
        <Button
          small
          onclick={() => router.go('policy/ask', { host: address.split('/')[0], ...workspace.link(on) })}
        >
          What it may reach
        </Button>
      {/snippet}
    </Head>
    <Section title="Where it is" note={d.places.length + d.morePlaces || ''}>
      {#if !d.places.length}
        <p class="m-0 text-soft">No firewall in this configuration has a route to it.</p>
      {:else if d.places[0]?.byDefault}
        <p class="m-0 mb-1 text-soft">No firewall knows it. This is where their default routes lead:</p>
      {/if}
      <Grow items={d.places} first={12}>
        {#snippet children(p)}
          <div class="border-b border-line py-1.5 first:pt-0 last:border-b-0">
            <div class="flex flex-wrap items-center gap-1.5">
              <span class="font-medium">{p.device}</span>
              {#if p.zone}<span class="tag">{p.zone}</span>{/if}
              {#if p.own}<Badge tone="note">Its own address</Badge>{/if}
            </div>
            <div class="text text-xs text-soft">
              {p.network}, {p.how}{p.interface ? ` on ${p.interface}` : ''}{p.gateway
                ? ` through ${p.gateway}`
                : ''}, router {p.router}
            </div>
          </div>
        {/snippet}
      </Grow>
      {#if d.morePlaces}<p class="m-0 text-xs text-faint">and {count(d.morePlaces)} more</p>{/if}
    </Section>
    <Section title="Objects that contain it" note={d.objects.length + d.moreObjects || ''}>
      {#if d.objects.length}{@render holders(d.objects, d.moreObjects)}
      {:else}<p class="m-0 text-soft">
          {d.several ? 'No object contains all of it.' : 'No object names it or contains it.'}
        </p>{/if}
    </Section>
    {#if d.parts.length}
      <Section
        title="Objects with a part of it"
        note={d.parts.length + d.moreParts}
        open={d.parts.length <= 40}
      >
        {@render holders(d.parts, d.moreParts)}
      </Section>
    {/if}
    {#each [['Rules with it as source', d.asSource], ['Rules with it as destination', d.asDestination], ['Rules that name a part of it', d.inPart]] as const as [name, rules] (name)}
      {#if d.several || rules !== d.inPart}
        <Section title={name} note={rules.length || ''} open={rules.length <= 25}>
          <Grow items={rules} first={100}>
            {#snippet children(r)}<div><RuleName rule={r} {on} /></div>{/snippet}
          </Grow>
          {#if !rules.length}<p class="m-0 text-soft">None names it.</p>{/if}
        </Section>
      {/if}
    {/each}
    {#if d.byAny}<p class="m-0 p-3 text-xs text-faint">
        {count(d.byAny)} more {d.byAny === 1 ? 'rule matches' : 'rules match'} it because they match every address.
      </p>{/if}
  {/snippet}
</Loaded>
