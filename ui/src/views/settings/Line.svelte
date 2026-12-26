<script lang="ts">
  // One setting: what it is on the left, how it is set on the right.
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    text?: string;
    children: Snippet;
  }
  let { title, text, children }: Props = $props();
</script>

<div class="flex flex-wrap items-center gap-x-6 gap-y-2 border-b border-line py-3 last:border-b-0">
  <div class="min-w-64 flex-1">
    <div class="text-sm font-medium">{title}</div>
    {#if text}<div class="text text-xs text-soft">{text}</div>{/if}
  </div>
  <div class="flex shrink-0 items-center gap-2">{@render children()}</div>
</div>
