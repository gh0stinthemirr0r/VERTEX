<script lang="ts">
  // A device or file by its sign, and whether it answers.
  import FileText from '@lucide/svelte/icons/file-text';
  import Layers from '@lucide/svelte/icons/layers';
  import BrickWall from '@lucide/svelte/icons/brick-wall';
  import type { Source } from '$lib/contract';
  import { tip } from '../ui/tip.svelte';

  let { source, size = 15 }: { source: Source; size?: number } = $props();
  const icons = { firewall: BrickWall, panorama: Layers, file: FileText };
  const Icon = $derived(icons[source.kind]);
  const reachable = $derived(source.kind === 'file' ? null : source.state.reachable);
</script>

<span
  class="relative inline-flex shrink-0 text-soft"
  {@attach tip(reachable === false ? source.state.problem || 'Does not answer' : '')}
>
  <Icon {size} />
  {#if reachable !== null}
    <span
      class="absolute -right-0.5 -bottom-0.5 size-1.5 rounded-full ring-2 ring-panel {reachable
        ? 'bg-good'
        : 'bg-bad'}"
    ></span>
  {/if}
</span>
