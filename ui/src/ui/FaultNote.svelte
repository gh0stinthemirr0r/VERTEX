<script lang="ts">
  import type { RpcFault } from '$lib/rpc';
  import Button from './Button.svelte';
  import Notice from './Notice.svelte';
  import Unlock from './Unlock.svelte';

  let { fault, retry }: { fault: RpcFault; retry?: () => void } = $props();

  const titles: Partial<Record<RpcFault['kind'], string>> = {
    locked: 'The vault is locked',
    unreachable: 'No answer',
    credentials: 'Not accepted',
    readOnly: 'This connection may only read',
    unconfirmed: 'Not confirmed',
    internal: 'Something went wrong in VERTEX',
  };
  const locked = $derived(fault.kind === 'locked');
</script>

<Notice tone={locked ? 'note' : 'bad'} title={titles[fault.kind]}>
  {#if locked}
    What this needs to sign in is kept there.
    <div class="mt-2"><Unlock onopen={retry} /></div>
  {:else}{fault.message}{/if}
  {#snippet actions()}
    {#if retry && !locked}<Button small onclick={retry}>Try again</Button>{/if}
  {/snippet}
</Notice>
