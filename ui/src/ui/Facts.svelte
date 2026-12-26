<script lang="ts">
  // Names and values, one below the other.
  import type { Snippet } from 'svelte';

  export type Fact = [name: string, value: string | number | null | undefined | false, mono?: boolean];
  interface Props {
    facts: Fact[];
    /** Width of the names. */
    names?: string;
    children?: Snippet;
  }
  let { facts, names = '7.5rem', children }: Props = $props();
  const there = $derived(facts.filter(([, v]) => v !== null && v !== undefined && v !== '' && v !== false));
</script>

<dl class="m-0 grid gap-x-3 gap-y-1 text-sm" style="grid-template-columns:{names} minmax(0,1fr)">
  {#each there as [name, value, mono] (name)}
    <dt class="text-soft">{name}</dt>
    <dd class="m-0 min-w-0 break-words {mono ? 'font-mono text-xs leading-5' : ''}">{value}</dd>
  {/each}
  {@render children?.()}
</dl>
