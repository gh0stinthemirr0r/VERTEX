<script lang="ts">
  // The line above a list that a firewall was asked for: which one, what to
  // find in it, and how old it is.
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { Snippet } from 'svelte';
  import { device } from '$lib/device.svelte';
  import { clock } from '$lib/format';
  import Button from '../ui/Button.svelte';
  import DevicePicker from './DevicePicker.svelte';

  interface Props {
    of: { loading: boolean; refresh: () => void };
    /** When the answer was given, in milliseconds since 1970. */
    at?: number | null;
    find?: string;
    placeholder?: string;
    children?: Snippet;
    /** At the right end. */
    actions?: Snippet;
  }
  let { of, at = null, find = $bindable(), placeholder = 'Find', children, actions }: Props = $props();
</script>

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
  <DevicePicker
    single
    label="Firewall"
    bind:chosen={() => (device.firewall ? [device.firewall] : []), ([id]) => device.choose(id)}
  />
  {#if find !== undefined}
    <input class="field w-64" {placeholder} aria-label={placeholder} spellcheck="false" bind:value={find} />
  {/if}
  {@render children?.()}
  <span class="flex-1"></span>
  {#if at}<span class="num text-xs text-faint">as of {clock(at)}</span>{/if}
  <Button icon={RefreshCw} busy={of.loading} onclick={of.refresh}>Read again</Button>
  {@render actions?.()}
</div>
