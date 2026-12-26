<script lang="ts">
  import type { Component, Snippet } from 'svelte';

  interface Props {
    icon?: Component<{ size?: number | string; strokeWidth?: number | string }>;
    title: string;
    text?: string;
    children?: Snippet;
  }
  let { icon: Icon, title, text, children }: Props = $props();
</script>

<div class="flex h-full min-h-40 flex-col items-center justify-center gap-1 p-8 text-center">
  {#if Icon}<span class="mb-2 text-faint"><Icon size={28} strokeWidth={1.5} /></span>{/if}
  <div class="heading">{title}</div>
  {#if text}<p class="m-0 max-w-md text-soft">{text}</p>{/if}
  {#if children}<div class="mt-3 flex flex-wrap items-center justify-center gap-2">
      {@render children()}
    </div>{/if}
</div>
