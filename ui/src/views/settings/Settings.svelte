<script lang="ts">
  import { router } from '$lib/router.svelte';
  import { places } from '../../shell/nav';
  import Page from '../../ui/Page.svelte';
  import Data from './Data.svelte';
  import Log from './Log.svelte';
  import Monitoring from './Monitoring.svelte';
  import Security from './Security.svelte';
  import Window from './Window.svelte';

  const parts = places.find((p) => p.id === 'settings')?.parts ?? [];
</script>

<Page title="Settings" tabs={{ at: router.part, base: 'settings', tabs: parts }}>
  {#if router.part === 'monitoring'}<Monitoring />
  {:else if router.part === 'security'}<Security />
  {:else if router.part === 'log'}<Log />
  {:else if router.part === 'data'}<Data />
  {:else}<Window />{/if}
</Page>
