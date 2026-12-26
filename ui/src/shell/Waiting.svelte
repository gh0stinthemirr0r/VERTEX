<script lang="ts">
  // Changes that are on a device but not committed. They stay in sight on every
  // page until somebody commits them or takes them back.
  import { SvelteSet } from 'svelte/reactivity';
  import { workspace } from '$lib/workspace.svelte';
  import WaitingLine from './WaitingLine.svelte';

  /** Lines that still have something to show after the commit itself. */
  const busy = new SvelteSet<string>();
  const shown = $derived(workspace.sources.filter((s) => s.waiting || busy.has(s.id)));
</script>

{#each shown as s (s.id)}
  <WaitingLine source={s} onbusy={(is) => (is ? busy.add(s.id) : busy.delete(s.id))} />
{/each}
