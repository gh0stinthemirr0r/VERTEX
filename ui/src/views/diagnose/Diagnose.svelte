<script lang="ts">
  import { device } from '$lib/device.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Page from '../../ui/Page.svelte';
  import { places } from '../../shell/nav';
  import Bundles from './Bundles.svelte';
  import Captures from './Captures.svelte';
  import Commands from './Commands.svelte';
  import Counters from './Counters.svelte';
  import Procedures from './Procedures.svelte';

  const parts = places.find((p) => p.id === 'diagnose')?.parts ?? [];
  device.follow();
</script>

<Page title="Diagnose" tabs={{ at: router.part, base: 'diagnose', tabs: parts }}>
  {#if router.part === 'commands'}<Commands />
  {:else if router.part === 'bundles'}<Bundles />
  {:else if router.part === 'captures'}<Captures />
  {:else if router.part === 'counters' && !workspace.firewalls.length}
    <Empty
      title="No firewall is connected"
      text="A firewall counts every packet it drops, and why. The counters are read from it directly."
    >
      <Button kind="main" onclick={() => router.go('connections', { add: true })}>Connect a firewall</Button>
    </Empty>
  {:else if router.part === 'counters'}<Counters />
  {:else}<Procedures />{/if}
</Page>
