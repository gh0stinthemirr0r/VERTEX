<script lang="ts">
  import { router } from '$lib/router.svelte';
  import { places } from '../../shell/nav';
  import Page from '../../ui/Page.svelte';
  import Api from './Api.svelte';
  import Certificates from './Certificates.svelte';
  import Dns from './Dns.svelte';
  import Encode from './Encode.svelte';
  import Networks from './Networks.svelte';
  import Reach from './Reach.svelte';
  import Snmp from './Snmp.svelte';

  const parts = places.find((p) => p.id === 'toolkit')?.parts ?? [];
</script>

<Page title="Toolkit" tabs={{ at: router.part, base: 'toolkit', tabs: parts }}>
  {#if router.part === 'dns'}<Dns />
  {:else if router.part === 'reach'}<Reach />
  {:else if router.part === 'certificates'}<Certificates />
  {:else if router.part === 'snmp'}<Snmp />
  {:else if router.part === 'encode'}<Encode />
  {:else if router.part === 'api'}<Api />
  {:else}<Networks />{/if}
</Page>
