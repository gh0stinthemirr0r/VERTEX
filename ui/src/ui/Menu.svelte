<script lang="ts" module>
  import type { Component } from 'svelte';

  export interface Entry {
    name: string;
    icon?: Component<{ size?: number | string }>;
    hint?: string;
    danger?: boolean;
    disabled?: boolean;
    /** Draws a line above it. */
    apart?: boolean;
    run: () => void;
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import Popover from './Popover.svelte';

  interface Props {
    entries: Entry[];
    label: string;
    align?: 'start' | 'end';
    trigger: Snippet<[{ open: boolean; toggle: () => void }]>;
  }
  let { entries, label, align = 'end', trigger }: Props = $props();
  let open = $state(false);

  function move(e: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const all = [
      ...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[role=menuitem]:not(:disabled)'),
    ];
    const at = all.indexOf(document.activeElement as HTMLElement);
    all[(at + step + all.length) % all.length]?.focus();
  }
</script>

<Popover bind:open {label} {align} {trigger}>
  {#snippet children(close)}
    <div class="flex min-w-44 flex-col p-1" role="menu" tabindex="-1" onkeydown={move}>
      {#each entries as e (e.name)}
        {#if e.apart}<div class="my-1 h-px bg-line"></div>{/if}
        <button
          type="button"
          role="menuitem"
          disabled={e.disabled}
          class="flex items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-hover focus:bg-hover focus:outline-none disabled:opacity-45 {e.danger
            ? 'text-bad'
            : ''}"
          onclick={() => {
            close();
            e.run();
          }}
        >
          <span class="w-4 shrink-0 text-faint">
            {#if e.icon}{const Icon = $derived(e.icon)}<Icon size={14} />{/if}
          </span>
          <span class="flex-1">{e.name}</span>
          {#if e.hint}<span class="text-xs text-faint">{e.hint}</span>{/if}
        </button>
      {/each}
    </div>
  {/snippet}
</Popover>
