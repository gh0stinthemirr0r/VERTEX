<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    checked: boolean;
    disabled?: boolean;
    onchange?: (on: boolean) => void;
    children?: Snippet;
    hint?: string;
  }
  let { checked = $bindable(), disabled, onchange, children, hint }: Props = $props();
</script>

<label class={['inline-flex items-start gap-2 text-sm', disabled && 'opacity-50']}>
  <input
    type="checkbox"
    role="switch"
    class="peer sr-only"
    bind:checked
    {disabled}
    onchange={(e) => onchange?.(e.currentTarget.checked)}
  />
  <span
    class="relative mt-0.5 h-4 w-7 shrink-0 rounded-full border border-edge bg-raised transition-colors after:absolute after:top-0.5 after:left-0.5 after:size-2.5 after:rounded-full after:bg-faint after:transition-transform peer-checked:border-accent peer-checked:bg-accent peer-checked:after:translate-x-3 peer-checked:after:bg-accent-ink peer-focus-visible:outline-2 peer-focus-visible:outline-accent"
  ></span>
  {#if children}
    <span class="min-w-0">
      {@render children()}
      {#if hint}<span class="block text-xs text-faint">{hint}</span>{/if}
    </span>
  {/if}
</label>
