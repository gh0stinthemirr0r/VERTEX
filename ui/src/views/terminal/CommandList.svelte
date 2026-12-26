<script lang="ts">
  // The reference next to a console. A command is typed, but never run.
  import type { CommandInfo } from '$lib/contract';
  import { query } from '$lib/query.svelte';
  import { topic } from '$lib/format';
  import Badge from '../../ui/Badge.svelte';

  let { put }: { put: (command: string) => void } = $props();

  let find = $state('');
  const library = query('commands.list', () => ({}));
  const areas = $derived.by(() => {
    const words = find.toLowerCase().split(/\s+/).filter(Boolean);
    const all = new Map<string, CommandInfo[]>();
    for (const c of library.data ?? []) {
      const text = `${c.command} ${c.text} ${c.area}`.toLowerCase();
      if (words.every((w) => text.includes(w))) all.set(c.area, [...(all.get(c.area) ?? []), c]);
    }
    return [...all];
  });
</script>

<aside class="flex w-80 shrink-0 flex-col border-l border-line bg-panel" aria-label="Commands">
  <div class="border-b border-line p-2">
    <input class="field" placeholder="Find a command" aria-label="Find a command" bind:value={find} />
  </div>
  <div class="scroll min-h-0 flex-1 pb-3">
    {#each areas as [area, list] (area)}
      <h2 class="label sticky top-0 m-0 bg-panel px-3 pt-3 pb-1">{topic(area)}</h2>
      {#each list as c (c.command)}
        <button
          type="button"
          class="flex w-full flex-col items-start gap-0.5 px-3 py-1.5 text-left hover:bg-hover"
          onclick={() => put(c.command)}
        >
          <span class="font-mono text-xs break-words">{c.command}</span>
          <span class="flex items-center gap-1.5 text-xs text-soft">
            {c.text}{#if c.changes}<Badge tone="warn">changes</Badge>{/if}
          </span>
        </button>
      {/each}
    {:else}
      {#if library.data}<p class="m-0 p-3 text-sm text-soft">Nothing like this in the reference.</p>{/if}
    {/each}
  </div>
</aside>
