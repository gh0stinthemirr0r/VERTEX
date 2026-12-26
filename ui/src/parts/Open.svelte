<script lang="ts">
  // Shows a view that needs a configuration, or says how to get one.
  import type { Snippet } from 'svelte';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import ScrollText from '@lucide/svelte/icons/scroll-text';
  import type { On } from '$lib/contract';
  import { chooseConfigurations } from '$lib/files.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../ui/Button.svelte';
  import Empty from '../ui/Empty.svelte';
  import FaultNote from '../ui/FaultNote.svelte';
  import Spinner from '../ui/Spinner.svelte';

  let { children }: { children: Snippet<[On]> } = $props();
  const ready = $derived(workspace.sources.filter((s) => !s.parent));
</script>

{#if workspace.on && workspace.outline}
  {@render children(workspace.on)}
{:else if workspace.outlineProblem}
  <div class="mx-auto w-full max-w-xl p-6">
    <FaultNote
      fault={workspace.outlineProblem}
      retry={() => workspace.sourceId && void workspace.open(workspace.sourceId)}
    />
  </div>
{:else if workspace.reading}
  <div class="flex flex-1 items-center justify-center gap-2 text-soft">
    <Spinner /> Reading the configuration of {workspace.source?.name}
  </div>
{:else if !workspace.sourceId}
  <Empty
    icon={ScrollText}
    title="Which configuration?"
    text="This works on the configuration of a firewall or Panorama, read from the device or from a file."
  >
    {#each ready.slice(0, 6) as s (s.id)}<Button onclick={() => void workspace.open(s.id)}>
        {s.name}
      </Button>{/each}
    <Button icon={FolderOpen} onclick={() => void chooseConfigurations()}>Open a file</Button>
    {#if !ready.length}<Button kind="main" onclick={() => router.go('connections')}>
        Connect a device
      </Button>{/if}
  </Empty>
{/if}
