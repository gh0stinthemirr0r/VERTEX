<script lang="ts">
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Open from '../../parts/Open.svelte';
  import { places } from '../../shell/nav';
  import Page from '../../ui/Page.svelte';
  import Ask from './Ask.svelte';
  import Exposure from './Exposure.svelte';
  import Objects from './Objects.svelte';
  import Other from './Other.svelte';
  import Rules from './Rules.svelte';
  import Zones from './Zones.svelte';

  const part = $derived(router.part);
  const tabs = places.find((p) => p.id === 'policy')?.parts ?? [];
</script>

<Page
  title="Policy"
  about={workspace.on ? workspace.place : undefined}
  tabs={{ at: part, base: 'policy', tabs }}
>
  <Open>
    {#snippet children(on)}
      {#if part === 'other'}<Other {on} />
      {:else if part === 'objects'}<Objects {on} />
      {:else if part === 'zones'}<Zones {on} />
      {:else if part === 'exposure'}<Exposure {on} />
      {:else if part === 'ask'}<Ask {on} />
      {:else}<Rules {on} />
      {/if}
    {/snippet}
  </Open>
</Page>
