<script lang="ts">
  import { router } from '$lib/router.svelte';
  import { places } from '../../shell/nav';
  import Page from '../../ui/Page.svelte';
  import Consoles from './Consoles.svelte';
  import Dropbox from './Dropbox.svelte';
  import Files from './Files.svelte';

  const parts = places.find((p) => p.id === 'terminal')?.parts ?? [];
</script>

<Page title="Terminal" tabs={{ at: router.part, base: 'terminal', tabs: parts }}>
  {#if router.part === 'files'}<Files />
  {:else if router.part === 'dropbox'}<Dropbox />
  {:else}<Consoles />{/if}
</Page>
