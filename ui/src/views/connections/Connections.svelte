<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Plus from '@lucide/svelte/icons/plus';
  import { chooseConfigurations } from '$lib/files.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import Page from '../../ui/Page.svelte';
  import AddDevice from './AddDevice.svelte';
  import Devices from './Devices.svelte';
  import Lab from './Lab.svelte';
  import Stored from './Stored.svelte';

  let adding = $state(false);
  const part = $derived(router.part);

  $effect(() => {
    if (router.values.add) {
      adding = true;
      router.set({ add: null });
    }
  });
</script>

<Page
  title="Connections"
  about="Devices, files and the lab"
  tabs={{
    at: part,
    base: 'connections',
    tabs: [
      { id: '', name: 'Devices and files', count: workspace.sources.length },
      { id: 'stored', name: 'Stored configurations' },
      { id: 'lab', name: 'Lab' },
    ],
  }}
>
  {#snippet actions()}
    <Button icon={FolderOpen} onclick={() => void chooseConfigurations()}>Open a file</Button>
    <Button kind="main" icon={Plus} onclick={() => (adding = true)}>Connect a device</Button>
  {/snippet}
  {#if part === 'stored'}<Stored />
  {:else if part === 'lab'}<Lab />
  {:else}<Devices add={() => (adding = true)} />
  {/if}
</Page>

<AddDevice bind:open={adding} />
