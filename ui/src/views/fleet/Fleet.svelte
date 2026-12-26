<script lang="ts">
  import { router } from '$lib/router.svelte';
  import Device from './Device.svelte';
  import List from './List.svelte';
</script>

{#if router.values.device}
  {#key router.values.device}<Device id={router.values.device} />{/key}
{:else}
  <List />
{/if}
