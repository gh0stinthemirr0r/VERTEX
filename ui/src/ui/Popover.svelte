<script lang="ts">
  // Something that opens next to a button and closes by itself.
  import type { Snippet } from 'svelte';

  interface Props {
    open: boolean;
    /** What it belongs to. */
    trigger: Snippet<[{ open: boolean; toggle: () => void }]>;
    children: Snippet<[() => void]>;
    align?: 'start' | 'end';
    /** Fills the width of what it belongs to. */
    wide?: boolean;
    label: string;
    class?: string;
    /** Keeps the focus where it is, for lists under an input. */
    passive?: boolean;
  }
  let {
    open = $bindable(),
    trigger,
    children,
    align = 'start',
    wide = false,
    label,
    class: more = '',
    passive = false,
  }: Props = $props();

  let anchor = $state<HTMLElement>();
  let panel = $state<HTMLElement>();
  let place = $state('');

  const close = () => {
    open = false;
  };

  function put() {
    if (!anchor || !panel) return;
    const a = anchor.getBoundingClientRect();
    const height = panel.scrollHeight;
    const below = innerHeight - a.bottom - 12;
    const above = a.top - 12;
    const up = height > below && above > below;
    const width = wide ? a.width : panel.offsetWidth;
    const left = align === 'end' ? a.right - width : a.left;
    const x = Math.min(Math.max(8, left), innerWidth - width - 8);
    place = [
      `left:${x}px`,
      up ? `bottom:${innerHeight - a.top + 4}px` : `top:${a.bottom + 4}px`,
      `max-height:${up ? above : below}px`,
      wide ? `width:${width}px` : '',
    ].join(';');
  }

  $effect(() => {
    if (!open || !panel) return;
    panel.showPopover();
    put();
    if (!passive) (panel.querySelector<HTMLElement>('[autofocus],input,button,a') ?? panel).focus();
    const away = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!panel?.contains(t) && !anchor?.contains(t)) close();
    };
    const watch = new ResizeObserver(put);
    watch.observe(panel);
    addEventListener('pointerdown', away, true);
    addEventListener('resize', put);
    return () => {
      watch.disconnect();
      removeEventListener('pointerdown', away, true);
      removeEventListener('resize', put);
    };
  });

  function keys(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !open) return;
    e.stopPropagation();
    close();
    if (!passive) anchor?.querySelector<HTMLElement>('button,input')?.focus();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={anchor}
  class="contents-anchor relative inline-flex min-w-0 {wide ? 'w-full' : ''}"
  onkeydown={keys}
>
  {@render trigger({ open, toggle: () => (open = !open) })}
  {#if open}
    <div
      bind:this={panel}
      popover="manual"
      role="dialog"
      aria-label={label}
      tabindex="-1"
      class="fixed m-0 animate-[rise_0.1s_ease-out] overflow-auto rounded-lg border border-edge bg-panel p-0 text-ink shadow-float outline-none {more}"
      style={place}
    >
      {@render children(close)}
    </div>
  {/if}
</div>
