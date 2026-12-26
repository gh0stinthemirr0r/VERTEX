<script lang="ts" module>
  import type { Weight } from '$lib/contract';

  export const weightInk: Record<Weight, string> = {
    note: 'text-note',
    warning: 'text-warn',
    problem: 'text-bad',
  };
  export const weightRank: Record<Weight, number> = { problem: 2, warning: 1, note: 0 };
</script>

<script lang="ts">
  // What stood out, the worst first.
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import Info from '@lucide/svelte/icons/info';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import type { Remark } from '$lib/contract';

  let { remarks }: { remarks: readonly Remark[] } = $props();
  const icons = { note: Info, warning: TriangleAlert, problem: CircleAlert };
</script>

{#each remarks.toSorted((a, b) => weightRank[b.weight] - weightRank[a.weight]) as r, i (i)}
  {const Icon = $derived(icons[r.weight])}
  <li class="flex items-start gap-2">
    <Icon size={14} class="mt-0.5 shrink-0 {weightInk[r.weight]}" aria-label={r.weight} />
    <span class="text">{r.text}</span>
  </li>
{/each}
