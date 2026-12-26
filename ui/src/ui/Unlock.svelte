<script lang="ts">
  // The way into a locked vault, wherever something needs it.
  import KeyRound from '@lucide/svelte/icons/key-round';
  import type { VaultStep } from '$lib/contract';
  import { action } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from './Button.svelte';

  let { onopen }: { onopen?: () => void } = $props();

  const vault = $derived(workspace.vault);
  const change = action('vault.change', { quiet: true });
  let password = $state('');

  async function open(step: VaultStep) {
    const now = await change.run(step);
    password = '';
    if (!now) return;
    workspace.vault = now;
    onopen?.();
  }
</script>

<div class="flex max-w-sm flex-col gap-2">
  {#if !vault || vault.hasPassword}
    <form
      class="flex gap-2"
      onsubmit={(e) => {
        e.preventDefault();
        void open({ type: 'unlock', password });
      }}
    >
      <input
        class="field"
        type="password"
        placeholder="Vault password"
        aria-label="Vault password"
        bind:value={password}
      />
      <Button type="submit" kind="main" busy={change.busy} disabled={!password}>Unlock</Button>
    </form>
  {/if}
  {#if vault?.hasSystem}
    <div>
      <Button
        icon={KeyRound}
        busy={change.busy && !password}
        onclick={() => void open({ type: 'unlockWithSystem' })}
      >
        Unlock with {workspace.info?.system === 'windows' ? 'Windows' : 'the keyring'}
      </Button>
    </div>
  {/if}
  {#if change.error}<p class="m-0 text-sm text-bad" role="alert">{change.error.message}</p>{/if}
</div>
