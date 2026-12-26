<script lang="ts">
  import { device } from '$lib/device.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import { places } from '../../shell/nav';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Page from '../../ui/Page.svelte';
  import Addresses from './Addresses.svelte';
  import Bgp from './Bgp.svelte';
  import Map from './Map.svelte';
  import Ospf from './Ospf.svelte';
  import Routes from './Routes.svelte';
  import Tunnels from './Tunnels.svelte';
  import Users from './Users.svelte';

  const parts = places.find((p) => p.id === 'network')?.parts ?? [];
  const asks = $derived(['routes', 'bgp', 'ospf', 'tunnels'].includes(router.part));
  device.follow();
</script>

<Page title="Network" tabs={{ at: router.part, base: 'network', tabs: parts }}>
  {#if asks && !workspace.firewalls.length}
    <Empty
      title="No firewall is connected"
      text="This is read from firewalls as they are now. The map, the addresses and the rules for users also work with files."
    >
      <Button kind="main" onclick={() => router.go('connections', { add: '1' })}>Connect a firewall</Button>
    </Empty>
  {:else if router.part === 'routes'}<Routes />
  {:else if router.part === 'bgp'}<Bgp />
  {:else if router.part === 'ospf'}<Ospf />
  {:else if router.part === 'tunnels'}<Tunnels />
  {:else if router.part === 'addresses'}<Addresses />
  {:else if router.part === 'users'}<Users />
  {:else}<Map />{/if}
</Page>
