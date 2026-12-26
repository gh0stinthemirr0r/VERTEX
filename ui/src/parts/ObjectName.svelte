<script lang="ts">
  import type { ObjectLink, On } from '$lib/contract';
  import { inspector } from '$lib/inspector.svelte';
  import { workspace } from '$lib/workspace.svelte';

  let { object, on = workspace.on }: { object: ObjectLink; on?: On | null } = $props();
</script>

{#if on}
  <button
    type="button"
    class="link max-w-full truncate text-left"
    onclick={() => inspector.object(on, object)}
  >
    {object.name}
  </button>
{:else}
  <span class="truncate">{object.name}</span>
{/if}
