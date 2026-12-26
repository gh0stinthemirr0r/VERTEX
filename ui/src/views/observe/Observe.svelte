<script lang="ts">
  import { device } from '$lib/device.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Page from '../../ui/Page.svelte';
  import { places } from '../../shell/nav';
  import Alerts from './Alerts.svelte';
  import Live from './Live.svelte';
  import Logs from './Logs.svelte';
  import Sessions from './Sessions.svelte';
  import Syslog from './Syslog.svelte';

  const parts = places.find((p) => p.id === 'observe')?.parts ?? [];
  device.follow();
</script>

<Page title="Observe" tabs={{ at: router.part, base: 'observe', tabs: parts }}>
  {#if router.part === 'syslog'}<Syslog />
  {:else if !workspace.devices.length}
    <Empty
      title="No device is connected"
      text="Measurements, logs and sessions come from the devices themselves."
    >
      <Button kind="main" onclick={() => router.go('connections', { add: true })}>Connect a device</Button>
    </Empty>
  {:else if router.part === 'alerts'}<Alerts />
  {:else if router.part === 'logs'}<Logs />
  {:else if router.part === 'sessions'}<Sessions />
  {:else}<Live />{/if}
</Page>
