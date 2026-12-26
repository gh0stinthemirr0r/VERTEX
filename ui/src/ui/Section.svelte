<script lang="ts">
  import type { Snippet } from 'svelte';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import { count } from '$lib/format';

  interface Props {
    title: string;
    /** Next to the title, such as how many there are. */
    note?: string | number | null;
    open?: boolean;
    actions?: Snippet;
    children: Snippet;
  }
  let { title, note, open = $bindable(true), actions, children }: Props = $props();
</script>

<section class="border-b border-line last:border-b-0">
  <div class="flex h-9 items-center gap-2 pr-2">
    <button
      type="button"
      class="flex h-full min-w-0 flex-1 items-center gap-1.5 px-3 text-left"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      <ChevronRight size={14} class="shrink-0 text-faint transition-transform {open ? 'rotate-90' : ''}" />
      <span class="truncate text-sm font-semibold">{title}</span>
      {#if note !== undefined && note !== null && note !== ''}<span class="num text-xs text-faint">
          {typeof note === 'number' ? count(note) : note}
        </span>{/if}
    </button>
    {@render actions?.()}
  </div>
  {#if open}<div class="px-3 pb-3">{@render children()}</div>{/if}
</section>
