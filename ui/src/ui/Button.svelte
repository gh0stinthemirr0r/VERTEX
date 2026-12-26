<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Spinner from './Spinner.svelte';
  import { tip } from './tip.svelte';

  interface Props extends HTMLButtonAttributes {
    kind?: 'plain' | 'main' | 'quiet' | 'danger';
    small?: boolean;
    icon?: Component<{ size?: number | string }>;
    /** Shown instead of the icon while something is going on. */
    busy?: boolean;
    /** Says more when the pointer rests on it, or names a button without text. */
    hint?: string;
    pressed?: boolean;
    children?: Snippet;
  }

  let {
    kind = 'plain',
    small,
    icon: Icon,
    busy,
    hint,
    pressed,
    children,
    disabled,
    class: more,
    ...rest
  }: Props = $props();
</script>

<button
  type="button"
  class={[
    'btn',
    kind === 'main' && 'btn-main',
    kind === 'quiet' && 'btn-quiet',
    kind === 'danger' && 'btn-danger',
    small && 'btn-small',
    !children && 'btn-icon',
    pressed && 'bg-accent-wash! text-accent!',
    more,
  ]}
  disabled={disabled || busy}
  aria-label={children ? undefined : hint}
  aria-pressed={pressed}
  {@attach tip(hint)}
  {...rest}
>
  {#if busy}
    <Spinner size={small ? 12 : 14} />
  {:else if Icon}
    <Icon size={small ? 13 : 15} />
  {/if}
  {@render children?.()}
</button>
