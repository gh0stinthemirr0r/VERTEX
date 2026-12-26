<script lang="ts">
  import { shownTip } from './tip.svelte';

  let width = $state(0);
  let height = $state(0);

  const place = $derived.by(() => {
    const b = shownTip.box;
    if (!b) return '';
    const above = b.bottom + height + 8 > innerHeight;
    const x = Math.min(Math.max(6, b.left + b.width / 2 - width / 2), innerWidth - width - 6);
    return `left:${x}px;top:${above ? b.top - height - 6 : b.bottom + 6}px`;
  });
</script>

<svelte:window onscrollcapture={shownTip.hide} onkeydown={shownTip.hide} />

{#if shownTip.box}
  <div
    role="tooltip"
    popover="manual"
    {@attach (node) => node.showPopover()}
    bind:clientWidth={width}
    bind:clientHeight={height}
    class={[
      'pointer-events-none fixed m-0 max-w-sm rounded-md border border-edge bg-raised px-2 py-1 text-xs whitespace-pre-line text-ink shadow-float',
      !width && 'opacity-0',
    ]}
    style={place}
  >
    {shownTip.text}
  </div>
{/if}
