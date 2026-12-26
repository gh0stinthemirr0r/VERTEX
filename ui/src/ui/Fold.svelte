<script lang="ts">
  // A line that opens to show more.
  import type { Snippet } from 'svelte';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';

  interface Props {
    open?: boolean;
    line: Snippet;
    children: Snippet;
    class?: string;
    onhover?: () => void;
  }
  let { open = false, line, children, class: extra = '', onhover }: Props = $props();
</script>

<details {open} class={extra}>
  <summary
    class="flex min-w-0 cursor-pointer list-none items-center gap-1.5 rounded-sm"
    onpointerenter={onhover}
    onfocus={onhover}
  >
    <ChevronRight
      size={14}
      class="shrink-0 text-faint transition-transform [details[open]>summary>&]:rotate-90"
    />
    {@render line()}
  </summary>
  {@render children()}
</details>
