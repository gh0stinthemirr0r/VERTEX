<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    about?: string;
    mono?: boolean;
    badges?: Snippet;
    actions?: Snippet;
  }
  let { title, about, mono = false, badges, actions }: Props = $props();
</script>

<div class="border-b border-line px-3 pt-3 pb-2.5">
  <h2 class="text m-0 text-lg leading-snug font-semibold break-words {mono ? 'font-mono text-base' : ''}">
    {title}
  </h2>
  {#if about}<div class="text text-xs text-soft">{about}</div>{/if}
  {#if badges}<div class="mt-2 flex flex-wrap items-center gap-1.5">{@render badges()}</div>{/if}
  {#if actions}<div class="mt-2.5 flex flex-wrap items-center gap-1.5">{@render actions()}</div>{/if}
</div>
