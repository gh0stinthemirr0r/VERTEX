<script lang="ts" generics="T">
  // A long list of which no more is built than somebody looks at. It grows as
  // its end comes into view or, where something else follows, once it is asked to.
  import type { Snippet } from 'svelte';
  import { count } from '$lib/format';
  import Button from './Button.svelte';

  interface Props {
    items: readonly T[];
    children: Snippet<[T, number]>;
    /** Shows only so many until somebody wants to see all. */
    first?: number;
    /** What its end is, to fit into the list around it. */
    as?: 'div' | 'li';
  }
  let { items, children, first, as = 'div' }: Props = $props();

  const STEP = 50;
  // Another list starts from its beginning.
  let all = $derived(first === undefined || items.length <= first);
  let shown = $derived(Math.min(all ? STEP : (first ?? STEP), items.length));

  const grow = (end: Element) => {
    const watch = new IntersectionObserver(
      (seen) => {
        if (!seen.some((s) => s.isIntersecting)) return;
        shown = Math.min(shown + STEP, items.length);
        // It only tells of changes, and the end may be in view still.
        watch.unobserve(end);
        watch.observe(end);
      },
      { rootMargin: '400px' },
    );
    watch.observe(end);
    return () => watch.disconnect();
  };
</script>

{#each items.slice(0, shown) as item, i (i)}{@render children(item, i)}{/each}
{#if shown < items.length}
  {#if all}
    <svelte:element this={as} class="py-2 text-xs text-faint" {@attach grow}>
      {count(items.length - shown)} more
    </svelte:element>
  {:else}
    <svelte:element this={as} class="py-2">
      <Button small onclick={() => (all = true)}>Show all {count(items.length)}</Button>
    </svelte:element>
  {/if}
{/if}
