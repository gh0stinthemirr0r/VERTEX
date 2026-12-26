<script lang="ts">
  // One condition of a rule: its zones, and what everything it names stands for.
  import type { On, Unfolded } from '$lib/contract';
  import Unfold from '../../parts/Unfold.svelte';
  import Badge from '../../ui/Badge.svelte';

  interface Props {
    name: string;
    items: Unfolded[];
    on: On;
    zones?: string[];
    /** It matches everything but these. */
    not?: boolean;
  }
  let { name, items, on, zones = [], not = false }: Props = $props();
</script>

<div>
  <div class="mb-0.5 flex flex-wrap items-center gap-1.5">
    <span class="label">{name}</span>
    {#each zones as z (z)}<span class="tag">{z}</span>{/each}
    {#if not}<Badge tone="warn">everything but</Badge>{/if}
  </div>
  <Unfold {items} {on} />
</div>
