<script lang="ts" generics="M extends Method">
  import type { Snippet } from 'svelte';
  import type { Answer, Method } from '$lib/rpc';
  import type { Query } from '$lib/query.svelte';
  import FaultNote from './FaultNote.svelte';
  import Progress from './Progress.svelte';

  interface Props {
    /** What was asked. */
    of: Query<M>;
    /** Lines to show while the first answer is on its way. */
    lines?: number;
    children: Snippet<[Answer<M>]>;
  }
  let { of, lines = 5, children }: Props = $props();

  // Quick answers need no placeholder, which would only flicker.
  let slow = $state(false);
  $effect(() => {
    if (!of.loading) return void (slow = false);
    const timer = setTimeout(() => (slow = true), 180);
    return () => clearTimeout(timer);
  });
</script>

{#if of.error}
  <div class="p-3"><FaultNote fault={of.error} retry={of.refresh} /></div>
{:else if of.data !== undefined}
  {@render children(of.data)}
{:else if of.loading && slow}
  <div class="flex flex-col gap-2 p-3" aria-busy="true">
    {#if of.progress}
      <Progress of={of.progress} />
    {:else}
      {#each { length: lines }, i (i)}
        <div class="waiting h-4" style="width:{90 - ((i * 23) % 45)}%"></div>
      {/each}
    {/if}
  </div>
{/if}
