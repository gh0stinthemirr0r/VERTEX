<script lang="ts">
  // How often a rule matched on each firewall that has it.
  import type { DeviceHits } from '$lib/contract';
  import { ago, compact, firstOf } from '$lib/format';
  import Grow from '../../ui/Grow.svelte';
  import Section from '../../ui/Section.svelte';

  let { hits, uncounted }: { hits: DeviceHits[]; uncounted: string[] } = $props();
</script>

{#if hits.length}
  <Section title="Matches" note={compact(hits.reduce((n, h) => n + h.hits, 0))}>
    <ul class="m-0 list-none p-0">
      <Grow items={hits} first={12} as="li">
        {#snippet children(h)}
          <li class="num flex gap-2 text-sm">
            <span class="flex-1 truncate">{h.device}</span>
            <span>{compact(h.hits)}</span>
            <span class="w-24 text-right text-xs text-faint">{h.last ? ago(h.last * 1000) : 'never'}</span>
          </li>
        {/snippet}
      </Grow>
    </ul>
    {#if uncounted.length}
      <p class="m-0 mt-1 text-xs text-faint">
        Not counted: {firstOf(uncounted, 4)}. The rule may be in use there.
      </p>
    {/if}
  </Section>
{/if}
