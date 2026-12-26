<script lang="ts" generics="V extends string | number">
  // A few exclusive options, all in view.
  import type { Component } from 'svelte';
  import { tip } from './tip.svelte';

  interface Option {
    value: V;
    name: string;
    hint?: string;
    icon?: Component<{ size?: number | string }>;
    count?: number;
  }
  interface Props {
    value: V;
    options: Option[];
    label: string;
    onchange?: (v: V) => void;
  }
  let { value = $bindable(), options, label, onchange }: Props = $props();

  function pick(v: V) {
    value = v;
    onchange?.(v);
  }

  function keys(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const i = options.findIndex((o) => o.value === value);
    const next = options[(i + step + options.length) % options.length];
    if (next) pick(next.value);
    const buttons = (e.currentTarget as HTMLElement).querySelectorAll('button');
    buttons[(i + step + options.length) % options.length]?.focus();
  }
</script>

<div
  class="inline-flex h-7 shrink-0 self-start rounded-md border border-edge bg-field p-0.5"
  role="radiogroup"
  aria-label={label}
  tabindex="-1"
  onkeydown={keys}
>
  {#each options as o (o.value)}
    <button
      type="button"
      role="radio"
      aria-checked={o.value === value}
      tabindex={o.value === value ? 0 : -1}
      class="flex items-center gap-1.5 rounded-sm px-2 text-xs font-medium whitespace-nowrap transition-colors {o.value ===
      value
        ? 'bg-hover text-ink'
        : 'text-soft hover:text-ink'}"
      onclick={() => pick(o.value)}
      {@attach tip(o.hint)}
    >
      {#if o.icon}{const Icon = $derived(o.icon)}<Icon size={13} />{/if}
      {o.name}
      {#if o.count !== undefined}<span class="num text-faint">{o.count}</span>{/if}
    </button>
  {/each}
</div>
