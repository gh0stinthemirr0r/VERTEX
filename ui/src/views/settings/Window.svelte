<script lang="ts">
  // How the window looks. Every change is seen at once and kept.
  import Monitor from '@lucide/svelte/icons/monitor';
  import Moon from '@lucide/svelte/icons/moon';
  import Sun from '@lucide/svelte/icons/sun';
  import { isMac } from '$lib/platform';
  import { prefs, scales, type Theme } from '$lib/prefs.svelte';
  import { toast } from '$lib/toasts.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Line from './Line.svelte';

  const changed = $derived(Object.keys(prefs.get('tables')).length);

  const ctrl = isMac ? '⌘' : 'Ctrl';
  const keys: [press: string[], what: string][] = [
    [[`${ctrl} K`], 'Find anything'],
    [['F6', 'Shift F6'], 'To the next part of the window and back, also out of a console'],
    [['Alt ←', 'Alt →'], 'Back and forward'],
    [[`${ctrl} +`, `${ctrl} −`, `${ctrl} 0`], 'Larger, smaller, as it was'],
    [
      ['↑', '↓', 'Enter'],
      'Go through a table and open a row. From the first row ↑ leads to the headings, where Enter sorts.',
    ],
    [['Shift ←', 'Shift →'], 'On a heading: make its column narrower or wider'],
    [[`${ctrl} Shift F`], 'Find in a console'],
    [['Esc'], 'Close what is open at the right'],
  ];
</script>

<div class="scroll min-h-0 flex-1">
  <div class="max-w-3xl px-4 py-2">
    <Line title="Theme">
      <Choice
        value={prefs.get('theme')}
        label="Theme"
        options={[
          { value: 'dark' as Theme, name: 'Dark', icon: Moon },
          { value: 'light' as Theme, name: 'Light', icon: Sun },
          { value: 'system' as Theme, name: 'As this computer', icon: Monitor },
        ]}
        onchange={(v) => prefs.set('theme', v)}
      />
    </Line>
    <Line title="Size" text="Of text and everything around it">
      <Choice
        value={prefs.get('scale')}
        label="Size"
        options={scales.map((v) => ({ value: v, name: `${Math.round(v * 100)}%` }))}
        onchange={(v) => prefs.set('scale', v)}
      />
    </Line>
    <Line title="Close rows" text="More rows of a table fit on the screen">
      <Switch checked={prefs.get('dense')} onchange={(on) => prefs.set('dense', on)}>
        <span class="sr-only">Close rows</span>
      </Switch>
    </Line>
    <Line title="Narrow navigation" text="Only symbols on the left side of the window">
      <Switch checked={prefs.get('narrowRail')} onchange={(on) => prefs.set('narrowRail', on)}>
        <span class="sr-only">Narrow navigation</span>
      </Switch>
    </Line>
    <Line title="Tables" text="Widths and hidden columns go back to how they were at first">
      <Button
        disabled={!changed}
        onclick={() => {
          prefs.set('tables', {});
          toast.good('All tables look as they did at first');
        }}
      >
        Reset
      </Button>
    </Line>
    <h2 class="heading mt-5 mb-2 text-sm">Keys</h2>
    <dl class="m-0 mb-4 grid grid-cols-[12rem_minmax(0,1fr)] items-baseline gap-y-2 text-sm">
      {#each keys as [press, what] (what)}
        <dt class="flex flex-wrap gap-1">
          {#each press as k (k)}<kbd class="kbd">{k}</kbd>{/each}
        </dt>
        <dd class="m-0 text-soft">{what}</dd>
      {/each}
    </dl>
  </div>
</div>
