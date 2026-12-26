<script lang="ts">
  // What somebody outside can reach, translation included.
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import type { Exposed, On } from '$lib/contract';
  import { count, firstOf, plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import OutsideZones from '../../parts/OutsideZones.svelte';
  import RegionLine from '../../parts/RegionLine.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Grow from '../../ui/Grow.svelte';
  import Loaded from '../../ui/Loaded.svelte';

  let { on }: { on: On } = $props();

  const exposure = query('policy.exposure', () => on);
  const only = $derived(router.values.only ?? '');

  const views: { id: string; name: string; fits: (x: Exposed) => boolean }[] = [
    { id: '', name: 'Everything', fits: () => true },
    { id: 'anyone', name: 'Open to anyone', fits: (x) => x.anyone },
    { id: 'firewall', name: 'The firewall itself', fits: (x) => !!x.service },
    { id: 'listed', name: 'Listed addresses only', fits: (x) => !x.anyone },
    { id: 'uninspected', name: 'Not inspected', fits: (x) => !x.inspected },
    { id: 'unlogged', name: 'Not logged', fits: (x) => !x.logged },
  ];
  const fits = $derived(views.find((v) => v.id === only)?.fits ?? (() => true));

  $effect(() => {
    const x = exposure.data;
    if (!x?.external.length || exposure.loading) return;
    const anyone = x.exposed.filter((e) => e.anyone).length;
    trail.add({
      kind: 'exposure',
      title: `Exposure of ${workspace.place}`,
      text: x.exposed.length
        ? `${plural(x.exposed.length, 'way')} in from outside, ${anyone} open to everybody.`
        : 'Nothing can be reached from outside.',
      path: 'policy/exposure',
    });
  });
</script>

<Loaded of={exposure} lines={8}>
  {#snippet children(x)}
    <div class="flex flex-wrap items-center gap-1 border-b border-line px-4 py-2.5">
      {#each views as v (v.id)}
        {const n = $derived(x.exposed.filter(v.fits).length)}
        {#if n || !v.id || v.id === only}
          <button
            type="button"
            class="rounded-md border px-2 py-0.5 text-xs {only === v.id
              ? 'border-accent bg-accent-wash text-ink'
              : 'border-line text-soft hover:bg-raised hover:text-ink'}"
            aria-pressed={only === v.id}
            onclick={() => router.set({ only: v.id })}
          >
            {v.name} <span class="num text-faint">{count(n)}</span>
          </button>
        {/if}
      {/each}
      <span class="flex-1"></span>
      <Export
        name="{workspace.place}-exposure"
        subject={() => ({ type: 'exposure', on, everywhere: false })}
        whole={{
          name: `${workspace.source?.name}-exposure`,
          subject: () => ({ type: 'exposure', on, everywhere: true }),
        }}
      />
    </div>
    <div class="scroll min-h-0 flex-1">
      {#if x.external.length === 0}
        <Empty
          title="No zone is known to lead outside"
          text="So what can be reached from there cannot be said. None has a default route, a provider as neighbour or a name that says so."
        >
          <OutsideZones
            {on}
            zones={x.zones}
            external={x.external}
            onchange={exposure.refresh}
            label="Choose the zones that do"
            main
          />
        </Empty>
      {:else if x.exposed.length === 0}
        <Empty
          icon={ShieldCheck}
          title="Nothing can be reached from outside"
          text="No rule lets a session from {x.external.join(
            ', ',
          )} reach another zone, and the firewall itself offers nothing there."
        >
          <OutsideZones
            {on}
            zones={x.zones}
            external={x.external}
            onchange={exposure.refresh}
            label="Other zones lead outside"
          />
        </Empty>
      {:else}
        <p class="m-0 px-4 pt-3 text-sm text-soft">
          {x.external.length === 1 ? 'Zone' : 'Zones'}
          {x.external.join(', ')}
          {x.external.length === 1 ? 'leads' : 'lead'} outside (<OutsideZones
            {on}
            zones={x.zones}
            external={x.external}
            onchange={exposure.refresh}
            label="change"
          />). There {x.exposed.length === 1 ? 'is' : 'are'}
          {plural(x.exposed.length, 'way')} in, {x.exposed.filter((e) => e.anyone).length} open to everybody.
        </p>
        <ol class="m-0 list-none px-4 pb-4">
          <Grow items={x.exposed.filter(fits)} as="li">
            {#snippet children(e)}
              <li class="flex flex-col gap-1.5 border-b border-line py-3 last:border-b-0">
                <div class="flex min-w-0 flex-wrap items-center gap-2">
                  {#if e.anyone}<Badge
                      tone="warn"
                      hint={e.regions.every((r) => r.source.join() === 'any')
                        ? 'Nothing limits who may connect'
                        : 'Next to nothing limits who may connect'}
                    >
                      Anyone
                    </Badge>
                  {:else}<Badge>Listed addresses</Badge>{/if}
                  <span class="min-w-0 truncate font-medium">
                    <RuleName rule={e.rule} {on} name="No rule" />
                  </span>
                  <span class="flex-1"></span>
                  {#if e.management}<Badge tone="bad" hint="Whoever gets in can change the firewall">
                      Administration
                    </Badge>{/if}
                  {#if !e.inspected}<Badge tone="bad" hint="No security profile looks at this traffic">
                      Not inspected
                    </Badge>{/if}
                  {#if !e.logged}<Badge tone="warn" hint="Sessions leave no trace in the log">
                      Not logged
                    </Badge>{/if}
                </div>
                {#each e.regions as r, k (k)}<RegionLine region={r} after={e.regions[k - 1]} />{/each}
                {#if e.service}
                  <div class="flex flex-wrap items-center gap-1.5 text-xs text-soft">
                    <ArrowRight size={12} class="text-faint" /> answered by {e.firewalls.length
                      ? firstOf(e.firewalls, 6)
                      : 'the firewall itself'}:
                    <span class="font-medium text-ink">{e.service}</span>
                  </div>
                {:else if e.nat}
                  <div class="flex flex-wrap items-center gap-1.5 text-xs text-soft">
                    <ArrowRight size={12} class="text-faint" /> ends up at
                    <span class="font-mono">
                      {e.server.join(', ')}{e.serverPort ? `:${e.serverPort}` : ''}
                    </span>
                    through <RuleName rule={e.nat} {on} />
                  </div>
                {/if}
              </li>
            {/snippet}
          </Grow>
          {#if !x.exposed.some(fits)}
            <li class="py-6 text-center text-soft">Nothing of this kind.</li>
          {/if}
        </ol>
        {#if !x.complete}<p class="px-4 pb-4 text-xs text-soft">There is more than is listed here.</p>{/if}
      {/if}
    </div>
  {/snippet}
</Loaded>
