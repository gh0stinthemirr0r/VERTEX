<script lang="ts">
  // Networks as text, one per line, to read and to take along.
  import { count, plural } from '$lib/format';
  import Copy from '../../ui/Copy.svelte';

  interface Props {
    title: string;
    list: string[];
    /** Addresses in it. */
    size?: number;
    none?: string;
  }
  let { title, list, size, none = 'None' }: Props = $props();
</script>

<section class="card flex min-w-0 flex-col" aria-label={title}>
  <div class="flex items-center gap-2 border-b border-line px-3 py-1.5">
    <h2 class="heading m-0 flex-1 text-sm">{title}</h2>
    <span class="num text-xs text-soft">
      {plural(list.length, 'network')}{#if size !== undefined && size < 1e12}, {count(size)} addresses{/if}
    </span>
    {#if list.length}<Copy text={() => list.join('\n')} />{/if}
  </div>
  {#if list.length}
    <ul class="scroll m-0 max-h-72 list-none px-3 py-2 font-mono text-xs leading-relaxed">
      {#each list.slice(0, 2000) as n, i (i)}<li>{n}</li>{/each}
    </ul>
    {#if list.length > 2000}
      <p class="m-0 border-t border-line px-3 py-1.5 text-xs text-soft">
        The first 2,000. Copying takes them all.
      </p>
    {/if}
  {:else}<p class="m-0 px-3 py-2 text-sm text-faint">{none}</p>{/if}
</section>
