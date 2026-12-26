<script lang="ts">
  // The frame of a workspace: what it is, its parts, and what can be done.
  import type { ComponentProps, Snippet } from 'svelte';
  import Tabs from './Tabs.svelte';

  interface Props {
    title: string;
    about?: string;
    tabs?: ComponentProps<typeof Tabs>;
    actions?: Snippet;
    children: Snippet;
  }
  let { title, about, tabs, actions, children }: Props = $props();
</script>

<section class="flex h-full min-w-0 flex-col" aria-label={title}>
  <header class="shrink-0 border-b border-line px-4 {tabs ? 'pt-3' : 'py-3'}">
    <div class="flex min-h-7 flex-wrap items-center gap-x-3 gap-y-2">
      <h1 class="m-0 text-xl font-semibold tracking-tight">{title}</h1>
      {#if about}<span class="min-w-0 flex-1 truncate text-soft">{about}</span>{:else}<span class="flex-1"
        ></span>{/if}
      {#if actions}<div class="flex flex-wrap items-center gap-2">{@render actions()}</div>{/if}
    </div>
    {#if tabs}<div class="mt-1.5"><Tabs {...tabs} /></div>{/if}
  </header>
  <div class="@container flex min-h-0 flex-1 flex-col">{@render children()}</div>
</section>
