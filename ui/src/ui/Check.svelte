<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    checked: boolean;
    partly?: boolean;
    disabled?: boolean;
    name?: string;
    onchange?: (on: boolean) => void;
    children?: Snippet;
  }
  let { checked = $bindable(), partly = false, disabled, name, onchange, children }: Props = $props();
</script>

<label class={['inline-flex items-center gap-2 text-sm', disabled && 'opacity-50']}>
  <input
    type="checkbox"
    class="m-0 size-3.5 shrink-0 accent-accent"
    bind:checked
    indeterminate={partly}
    {disabled}
    aria-label={name}
    onchange={(e) => onchange?.(e.currentTarget.checked)}
  />
  {@render children?.()}
</label>
