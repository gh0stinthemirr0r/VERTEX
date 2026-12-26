<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    hint?: string;
    error?: string | null;
    /** Holds more than one control. A click on the name of a field presses the
     *  first button in it, which must not happen where buttons do something. */
    group?: boolean;
    class?: string;
    children: Snippet;
  }
  let { label, hint, error, group = false, class: more = '', children }: Props = $props();

  const id = $props.id();
  let box = $state<HTMLElement>();
</script>

{#snippet inside()}
  {@render children()}
  {#if error}<span class="text-xs text-bad">{error}</span>{:else if hint}<span class="text-xs text-faint">
      {hint}
    </span>{/if}
{/snippet}

{#if group}
  <div bind:this={box} class="flex min-w-0 flex-col gap-1 {more}" role="group" aria-labelledby={id}>
    <!-- Everybody else reaches the controls themselves. -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <span class="label" {id} onclick={() => box?.querySelector('input')?.focus()}>{label}</span>
    {@render inside()}
  </div>
{:else}
  <label class="flex min-w-0 flex-col gap-1 {more}">
    <span class="label">{label}</span>
    {@render inside()}
  </label>
{/if}
