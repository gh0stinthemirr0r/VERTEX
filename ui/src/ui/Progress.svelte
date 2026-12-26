<script lang="ts">
  import type { Progress } from '$lib/rpc';
  import { count } from '$lib/format';
  import Button from './Button.svelte';

  let { of, stop }: { of: Progress | undefined; stop?: () => void } = $props();
  const share = $derived(of?.total ? Math.min(100, (of.done / of.total) * 100) : null);
</script>

<div class="flex items-center gap-3" role="status">
  <div class="h-1 flex-1 overflow-hidden rounded-full bg-raised">
    {#if share === null}
      <div class="waiting h-full w-full"></div>
    {:else}
      <div class="h-full rounded-full bg-accent transition-[width] duration-200" style="width:{share}%"></div>
    {/if}
  </div>
  <span class="num max-w-72 truncate text-xs text-soft">
    {#if of?.total}{count(of.done)} of {count(of.total)}{:else if of?.done}{count(of.done)}{/if}
    {of?.note ?? ''}
  </span>
  {#if stop}<Button small onclick={stop}>Stop</Button>{/if}
</div>
