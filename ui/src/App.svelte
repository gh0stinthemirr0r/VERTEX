<script lang="ts">
  import { onMount, type Component } from 'svelte';
  import FileDown from '@lucide/svelte/icons/file-down';
  import type { FileIn } from '$lib/contract';
  import { openFiles, pending } from '$lib/files.svelte';
  import { tellNews } from '$lib/news';
  import { isDesktop, onDrop } from '$lib/platform';
  import { prefs } from '$lib/prefs.svelte';
  import { betweenParts, likeProgram } from '$lib/program';
  import { call, onEvent } from '$lib/rpc';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Failed from './shell/Failed.svelte';
  import Inspector from './shell/Inspector.svelte';
  import Rail from './shell/Rail.svelte';
  import TitleBar from './shell/TitleBar.svelte';
  import Trail from './shell/Trail.svelte';
  import Waiting from './shell/Waiting.svelte';
  import ConfirmDialog from './ui/ConfirmDialog.svelte';
  import FaultNote from './ui/FaultNote.svelte';
  import Toasts from './ui/Toasts.svelte';
  import Tooltip from './ui/Tooltip.svelte';
  import { views } from './views';

  let View = $state.raw<Component>();
  let shown = $state('');
  let failure = $state.raw<unknown>();
  let over = $state(false);

  onMount(() => {
    router.start((values) => workspace.follow(values), prepare);
    void prefs.load();
    void trail.load();
    void workspace.start();
    // The vault locks itself when nobody has touched the window for a while.
    let told = 0;
    const here = () => {
      if (Date.now() - told < 20_000) return;
      told = Date.now();
      void call('app.used').catch(() => undefined);
    };
    for (const e of ['pointermove', 'pointerdown', 'keydown', 'wheel']) {
      addEventListener(e, here, { capture: true, passive: true });
    }
    const stops = [
      betweenParts(),
      ...(isDesktop ? [likeProgram()] : []),
      onDrop(
        (is) => (over = is),
        (files: FileIn[]) => void (pending.taker?.take ?? openFiles)(files),
      ),
      onEvent('open', (e) => void openFiles(e.files.map((path) => ({ type: 'path', path })))),
      tellNews(),
    ];
    return () => stops.forEach((s) => s());
  });

  // Nothing stays of a lab that is gone, not even the way through it.
  $effect(() => {
    if (workspace.ready) trail.prune();
  });

  async function prepare(place: string): Promise<() => void> {
    try {
      const page = await (views[place] ?? views.overview)?.();
      return () => {
        failure = undefined;
        View = page?.default;
        shown = place;
      };
    } catch (e) {
      return () => {
        failure = e ?? new Error('It could not be loaded');
        shown = place;
      };
    }
  }
</script>

<div class="flex h-full flex-col">
  <TitleBar />
  <Waiting />
  <div class="flex min-h-0 flex-1">
    <Rail />
    <main class="min-w-0 flex-1 overflow-hidden" data-part data-place={shown}>
      {#if workspace.problem}
        <div class="mx-auto max-w-xl p-8">
          <FaultNote fault={workspace.problem} retry={() => void workspace.start()} />
        </div>
      {:else if failure}
        {#key shown}<Failed error={failure} reset={router.again} />{/key}
      {:else if workspace.ready && View}
        {#key shown}
          <svelte:boundary>
            <View />
            {#snippet failed(error, reset)}<Failed {error} {reset} />{/snippet}
          </svelte:boundary>
        {/key}
      {/if}
    </main>
    <Inspector />
  </div>
  <Trail />
</div>

{#if over}
  <div
    class="pointer-events-none fixed inset-3 z-50 flex flex-col items-center justify-center gap-2 rounded-lg border-2 border-dashed border-accent bg-canvas/90"
  >
    <span class="text-accent"><FileDown size={32} strokeWidth={1.5} /></span>
    <div class="heading">Drop it here</div>
    <div class="text-soft">
      {pending.taker?.text ?? 'A configuration, a tech-support file, a capture or certificates'}
    </div>
  </div>
{/if}

<ConfirmDialog />
<Toasts />
<Tooltip />
