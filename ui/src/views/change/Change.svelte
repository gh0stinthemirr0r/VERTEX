<script lang="ts">
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Open from '../../parts/Open.svelte';
  import Page from '../../ui/Page.svelte';
  import { places } from '../../shell/nav';
  import Cleanup from './Cleanup.svelte';
  import Compare from './Compare.svelte';
  import Guards from './Guards.svelte';
  import Kept from './Kept.svelte';
  import Request from './Request.svelte';

  const parts = places.find((p) => p.id === 'change')?.parts ?? [];
  const about = $derived(
    ['request', 'cleanup'].includes(router.part) && workspace.on ? workspace.place : undefined,
  );
</script>

<Page title="Change" {about} tabs={{ at: router.part, base: 'change', tabs: parts }}>
  {#if router.part === 'kept'}<Kept />
  {:else if router.part === 'guards'}<Guards />
  {:else if router.part === 'request'}
    <Open>{#snippet children(on)}<Request {on} />{/snippet}</Open>
  {:else if router.part === 'cleanup'}
    <Open>{#snippet children(on)}<Cleanup {on} />{/snippet}</Open>
  {:else}<Compare />{/if}
</Page>
