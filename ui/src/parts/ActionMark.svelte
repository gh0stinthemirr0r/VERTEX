<script lang="ts">
  // Allowed or blocked, by a sign and a word and only then by a colour.
  import Ban from '@lucide/svelte/icons/ban';
  import Check from '@lucide/svelte/icons/check';
  import type { Action } from '$lib/contract';
  import { actionName } from '$lib/format';

  let { action, muted = false }: { action: Action | null | undefined; muted?: boolean } = $props();
  const allow = $derived(action === 'allow');
</script>

{#if action}
  <span
    class="inline-flex shrink-0 items-center gap-1 text-xs font-medium whitespace-nowrap {muted
      ? 'text-faint'
      : allow
        ? 'text-good'
        : 'text-bad'}"
  >
    {#if allow}<Check size={13} strokeWidth={2.5} />{:else}<Ban size={12} strokeWidth={2.5} />{/if}
    {actionName[action]}
  </span>
{:else}
  <span class="text-xs text-faint">–</span>
{/if}
