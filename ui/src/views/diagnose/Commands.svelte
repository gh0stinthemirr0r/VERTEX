<script lang="ts">
  // The same commands on many devices, with the answers next to each other.
  import Play from '@lucide/svelte/icons/play';
  import { untrack } from 'svelte';
  import type { CommandInfo, Printout } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { plural, topic } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Code from '../../ui/Code.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Fold from '../../ui/Fold.svelte';
  import Progress from '../../ui/Progress.svelte';
  import { tip } from '../../ui/tip.svelte';
  import { toRead, toSift } from './printouts';

  const library = query('commands.list', () => ({}));
  let typed = $state('');
  let chosen = $state<string[]>([]);
  $effect(() => {
    const { command, sources } = router.values;
    untrack(() => {
      if (command) typed = command;
      const asked = (sources ?? '').split('|').filter(Boolean);
      if (asked.length) chosen = asked;
      else if (!chosen.length && device.id) chosen = [device.id];
    });
  });

  let find = $state('');
  const words = $derived(find.toLowerCase().split(/\s+/).filter(Boolean));
  const areas = $derived.by(() => {
    const all = new Map<string, CommandInfo[]>();
    for (const c of library.data ?? []) {
      const text = `${c.command} ${c.text} ${c.area}`.toLowerCase();
      if (words.every((w) => text.includes(w))) all.set(c.area, [...(all.get(c.area) ?? []), c]);
    }
    return [...all];
  });
  const commands = $derived(
    typed
      .split('\n')
      .map((c) => c.trim())
      .filter(Boolean),
  );
  const blanks = $derived(commands.filter((c) => /<[^>]+>/.test(c)));
  /** Commands that only look, by how they begin. */
  const looks = /^(show|test|ping|traceroute|less|tail|grep|find|diff|debug \S.* (show|status|stats)\b)/;
  const known = $derived(new Map((library.data ?? []).map((c) => [c.command, c])));
  const changing = $derived(commands.filter((c) => known.get(c)?.changes ?? !looks.test(c)));

  function add(c: string) {
    typed = [...commands.filter((x) => x !== c), c].join('\n');
  }

  const run = action('commands.run', { quiet: true });
  // In the order of the devices, not in the order they answered.
  const order = $derived(new Map(workspace.devices.map((d, i) => [d.id, i])));
  const answers = $derived<Printout[]>(
    [...(run.items.length ? run.items : (run.result ?? []))].sort(
      (a, b) => (order.get(a.source) ?? 0) - (order.get(b.source) ?? 0),
    ),
  );
  let view = $state<'device' | 'answer'>('device');
  let shown = $state('');
  const open = $derived(answers.find((a) => a.source === shown) ?? answers[0]);
  // The first answer stays open while others come in before it.
  $effect(() => {
    if (!shown && run.items[0]) shown = run.items[0].source;
  });

  async function start() {
    if (changing.length) {
      const yes = await confirm.ask({
        title: `Run this on ${plural(chosen.length, 'device')}?`,
        text: 'These commands can change something:',
        details: [...changing, '', ...chosen.map((c) => workspace.sourceName(c))],
        yes: 'Run them',
        danger: true,
      });
      if (!yes) return;
    }
    shown = '';
    await run.run({ sources: chosen, commands });
  }

  interface Group {
    text: string;
    who: string[];
    problem: boolean;
  }
  /** Who said the same, the largest group first. */
  const groups = $derived(
    commands.map((command) => {
      const by = new Map<string, Group>();
      for (const a of answers) {
        const o = a.outputs.find((x) => x.command === command);
        const text = o ? (o.error ?? o.text) : (a.problem ?? 'No answer');
        const g = by.get(text) ?? { text, who: [], problem: !o || !!o.error };
        g.who.push(workspace.called(a));
        by.set(text, g);
      }
      return { command, groups: [...by.values()].sort((a, b) => b.who.length - a.who.length) };
    }),
  );
  const other = (text: string, first: string) => {
    const usual = new Set(first.split('\n'));
    return text.split('\n').map((line) => ({ line, odd: !usual.has(line) }));
  };
</script>

<div class="panes panes-early">
  <div
    class="flex min-h-0 shrink-0 flex-col border-b border-line @2xl:w-72 @4xl:w-96 @2xl:border-r @2xl:border-b-0"
  >
    <form
      class="flex flex-col gap-2 border-b border-line p-3"
      onsubmit={(e) => {
        e.preventDefault();
        void start();
      }}
    >
      <textarea
        class="field h-28 resize-y py-1.5 font-mono text-xs"
        placeholder="show system info"
        aria-label="Commands, one per line"
        spellcheck="false"
        bind:value={typed}
        onkeydown={(e) => {
          if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && commands.length && chosen.length) void start();
        }}></textarea>
      {#if blanks.length}<p class="m-0 text-xs text-warn">Fill in what is in angle brackets first.</p>{/if}
      <div class="flex items-center gap-2">
        <DevicePicker of={workspace.devices} bind:chosen />
        <span class="flex-1"></span>
        <Button
          type="submit"
          kind="main"
          icon={Play}
          busy={run.busy}
          disabled={!commands.length || !chosen.length || blanks.length > 0}
        >
          Run
        </Button>
      </div>
    </form>
    <div class="flex min-h-0 flex-1 flex-col">
      <div class="p-3 pb-2">
        <input
          class="field"
          placeholder="Find a command by what it shows"
          aria-label="Find a command"
          bind:value={find}
        />
      </div>
      <div class="scroll max-h-72 min-h-0 flex-1 px-3 pb-3 @2xl:max-h-none">
        {#each areas as [area, list] (area)}
          <Fold open={words.length > 0}>
            {#snippet line()}
              <span class="py-1 text-sm font-medium">{topic(area)}</span>
              <span class="num text-xs text-faint">{list.length}</span>
            {/snippet}
            {#each list as c (c.command)}
              <button
                type="button"
                class="block w-full rounded-md px-2 py-1 text-left hover:bg-hover"
                onclick={() => add(c.command)}
              >
                <span class="flex items-center gap-1.5">
                  <span class="min-w-0 truncate font-mono text-xs">{c.command}</span>
                  {#if c.changes}<Badge tone="warn">changes</Badge>{/if}
                  {#if c.console}<Badge hint="It cannot be asked through the API">console only</Badge>{/if}
                </span>
                <span class="block text-xs text-soft">{c.text}</span>
              </button>
            {/each}
          </Fold>
        {/each}
      </div>
    </div>
  </div>
  <div class="flex min-h-96 min-w-0 flex-1 flex-col @2xl:min-h-0">
    {#if run.busy}<div class="border-b border-line px-4 py-2">
        <Progress of={run.progress} stop={run.stop} />
      </div>{/if}
    {#if run.error}<div class="p-4"><FaultNote fault={run.error} retry={() => void start()} /></div>{/if}
    {#if answers.length}
      <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
        <Choice
          label="Arrange"
          bind:value={view}
          options={[
            { value: 'device', name: 'By device' },
            { value: 'answer', name: 'Same and different' },
          ]}
        />
        <span class="flex-1"></span>
        <Export
          name="commands"
          subject={(data) => ({
            type: 'given',
            document: {
              title: 'Command results',
              subtitle: commands.join(', '),
              made: '',
              note: '',
              simulated: workspace.fromLab(...answers.map((a) => a.source)),
              blocks: (data ? toSift : toRead)(answers, workspace.called),
            },
          })}
        />
      </div>
      {#if view === 'device'}
        <div class="flex flex-wrap gap-1 border-b border-line px-4 py-2">
          {#each answers as a (a.source)}
            <button
              type="button"
              class="btn btn-small {open?.source === a.source ? 'border-accent bg-accent-wash' : ''}"
              aria-pressed={open?.source === a.source}
              onclick={() => (shown = a.source)}
              {@attach tip(a.problem ?? '')}
            >
              {workspace.called(a)}
              {#if a.problem || a.outputs.some((o) => o.error)}<span class="text-bad">!</span>{/if}
            </button>
          {/each}
        </div>
        <div class="scroll min-h-0 flex-1 p-4">
          {#if open?.problem}<p class="m-0 mb-3 text-sm text-bad">{open.problem}</p>{/if}
          {#each open?.outputs ?? [] as o, i (i)}
            <h2 class="m-0 mb-1 font-mono text-xs font-semibold">{o.command}</h2>
            <div class="mb-4">
              {#if o.console}
                <p class="m-0 text-sm text-soft">
                  This command exists only at the console.
                  <button
                    type="button"
                    class="link"
                    onclick={() => router.go('terminal', { device: open?.source })}
                  >
                    Open a console
                  </button>
                </p>
              {:else if o.error}<p class="m-0 text-sm text-bad">{o.error}</p>
              {:else}<Code text={o.text || 'The answer is empty.'} label={o.command} most="38rem" />{/if}
            </div>
          {/each}
        </div>
      {:else}
        <div class="scroll min-h-0 flex-1 p-4">
          {#each groups as g (g.command)}
            <h2 class="m-0 mb-1 flex items-center gap-2 text-sm">
              <span class="font-mono text-xs font-semibold">{g.command}</span>
              {#if g.groups.length === 1}<Badge tone="good">All the same</Badge>
              {:else}<Badge tone="note">{plural(g.groups.length, 'different answer')}</Badge>{/if}
            </h2>
            {#each g.groups as x, i (i)}
              <Fold class="mb-2" open={g.groups.length > 1 && i < 3}>
                {#snippet line()}
                  <span class="shrink-0 text-sm font-medium">{plural(x.who.length, 'device')}</span>
                  <span class="truncate text-sm text-soft">{x.who.join(', ')}</span>
                {/snippet}
                <pre
                  class="mt-1 mb-0 max-h-96 overflow-auto rounded-md border border-line bg-canvas p-2.5 font-mono text-xs leading-relaxed {x.problem
                    ? 'text-bad'
                    : ''}">{#each other(x.text, i ? (g.groups[0]?.text ?? '') : x.text) as l, k (k)}<div
                      class={l.odd ? 'bg-warn-wash' : ''}>{l.line || ' '}</div>{/each}</pre>
              </Fold>
            {/each}
          {/each}
          <p class="text m-0 text-xs text-faint">
            Marked lines do not occur in the answer that most devices gave.
          </p>
        </div>
      {/if}
    {:else if !run.busy}
      <Empty
        icon={Play}
        title="Ask one device or all of them"
        text="Commands are asked through the API and answered in parallel. Choose from the list, or write your own, one per line."
      />
    {/if}
  </div>
</div>
