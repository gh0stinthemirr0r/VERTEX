<script lang="ts">
  // Lines of a long text. They may still be with the application.
  import type { Rows } from '$lib/rows.svelte';
  import { looks, paint, type Language } from '$lib/highlight';
  import { prefs } from '$lib/prefs.svelte';

  interface Props {
    lines: Rows<string>;
    language?: Language;
    /** A line to show, counted from zero. */
    go?: number | null;
    marked?: (line: string) => boolean;
    label: string;
  }
  let { lines, language = 'text', go = null, marked, label }: Props = $props();

  let box = $state<HTMLElement>();
  let top = $state(0);
  let view = $state(400);
  const h = $derived(18 * prefs.get('scale'));
  const first = $derived(Math.max(0, Math.floor(top / h) - 10));
  const last = $derived(Math.min(lines.length, Math.ceil((top + view) / h) + 10));
  const digits = $derived(String(lines.length).length);

  $effect(() => {
    if (last > first) lines.want?.(first, last - 1);
  });
  $effect(() => {
    if (go !== null && box) box.scrollTop = Math.max(0, go * h - view / 3);
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  bind:this={box}
  bind:clientHeight={view}
  onscroll={(e) => (top = e.currentTarget.scrollTop)}
  class="min-h-0 flex-1 overflow-auto bg-canvas font-mono text-xs outline-none"
  role="document"
  aria-label={label}
  tabindex="0"
>
  <div class="text relative min-w-full" style="height:{lines.length * h}px;width:max-content">
    <div style="transform:translateY({first * h}px)">
      {#each { length: last - first }, i}
        {const n = $derived(first + i)}
        {const line = $derived(lines.at(n))}
        <div
          class="flex whitespace-pre {n === go
            ? 'bg-accent-wash'
            : line !== undefined && marked?.(line)
              ? 'bg-warn-wash'
              : ''}"
          style="height:{h}px;line-height:{h}px"
        >
          <span
            class="mr-3 shrink-0 border-r border-line pr-2 pl-2 text-right text-faint select-none"
            style="width:{digits + 3}ch"
          >
            {n + 1}
          </span>
          <span class="pr-6">
            {#if line === undefined}<span class="text-faint">
                …
              </span>{:else}{#each paint(line.slice(0, 2000), language) as [t, look], k (k)}{#if look}<span
                    class={looks[look]}
                  >
                    {t}
                  </span>{:else}{t}{/if}{/each}{/if}
          </span>
        </div>
      {/each}
    </div>
  </div>
</div>
