<script lang="ts">
  // A change that has been worked out: read it, take it away, or put it on the
  // device. There it waits in the candidate configuration, and the line at the
  // top of the window commits it or takes it back.
  import Check from '@lucide/svelte/icons/check';
  import Upload from '@lucide/svelte/icons/upload';
  import { untrack } from 'svelte';
  import type { Operation } from '$lib/contract';
  import { plural } from '$lib/format';
  import { saveText } from '$lib/platform';
  import { action } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../ui/Button.svelte';
  import Choice from '../ui/Choice.svelte';
  import Code from '../ui/Code.svelte';
  import { confirm } from '../ui/confirm.svelte';
  import FaultNote from '../ui/FaultNote.svelte';
  import Notice from '../ui/Notice.svelte';
  import Progress from '../ui/Progress.svelte';

  interface Props {
    title: string;
    operations: Operation[];
    /** Commands that put everything back. */
    undo?: string[];
    /** The configuration it was worked out for. */
    snapshot: number;
    source: string;
  }
  let { title, operations, undo = [], snapshot, source }: Props = $props();

  let side = $state<'do' | 'undo'>('do');
  const commands = $derived(operations.map((o) => o.command).join('\n'));
  const shown = $derived(side === 'do' ? commands : undo.join('\n'));

  const device = $derived(workspace.sources.find((s) => s.id === source));
  const apply = action('change.apply', { quiet: true });
  /** It was put on the device from here. */
  let sent = $state(false);
  const newer = $derived(device?.snapshot?.id !== snapshot);
  const obstacle = $derived.by(() => {
    if (!device || device.kind === 'file')
      return 'This configuration came from a file. Copy the commands to use them.';
    if (device.access !== 'full')
      return 'This connection may only read. Its access can be changed under Connections.';
    if (device.parent)
      return 'Policy on this firewall comes from Panorama. Open Panorama to change it there.';
    if (device.waiting)
      return `‘${device.waiting.title}’ is waiting on ${device.name}. Commit it or take it back first.`;
    if (newer) return 'There is a newer configuration. Open it and work the change out again.';
    return '';
  });

  // A different change starts from the beginning.
  $effect(() => {
    void commands;
    sent = false;
    apply.clear();
  });

  // Once it is committed or taken back, what was said about it is over.
  let waited = false;
  $effect(() => {
    const waiting = !!device?.waiting;
    if (waited && !waiting) untrack(() => apply.clear());
    waited = waiting;
  });

  async function put() {
    const yes = await confirm.ask({
      title: `Change the candidate configuration of ${device?.name}?`,
      text: 'Nothing takes effect until it is committed, which is asked for separately.',
      details: operations.flatMap((o) => o.command.split('\n')),
      yes: 'Change it',
    });
    if (!yes) return;
    const done = await apply.run({ source, snapshot, title, operations });
    sent = !!done && !done.problem;
  }

  const keep = () => {
    const mark = device?.lab ? '-lab' : '';
    return saveText(`${side === 'do' ? 'change' : 'undo'}${mark}.txt`, `${shown}\n`);
  };

  /** What came of it must not stay below the edge of the window, not even when
   * the line at the top appears a moment later and moves everything down. */
  const seen = (e: HTMLElement) => {
    const show = () => e.scrollIntoView({ block: 'nearest' });
    show();
    const again = setTimeout(show, 500);
    return () => clearTimeout(again);
  };
</script>

<div class="flex flex-col gap-2">
  <div class="flex flex-wrap items-center gap-2">
    <span class="label flex-1">{plural(shown.split('\n').filter(Boolean).length, 'command')}</span>
    {#if undo.length}
      <Choice
        label="Direction"
        bind:value={side}
        options={[
          { value: 'do', name: 'Change' },
          { value: 'undo', name: 'Undo' },
        ]}
      />
    {/if}
    <Button small onclick={() => void keep()}>Save</Button>
  </div>
  <Code
    text={shown}
    language="set"
    most="18rem"
    label={side === 'do' ? 'Commands' : 'Commands that undo it'}
  />

  {#if apply.busy}<Progress of={apply.progress} />{/if}
  {#if apply.error}<div class="scroll-my-3" {@attach seen}><FaultNote fault={apply.error} /></div>{/if}
  {#if apply.result?.problem}
    <div class="scroll-my-3" {@attach seen}>
      <Notice
        tone="bad"
        title={apply.result.undone ? 'It was not changed' : 'A part of it may be on the device'}
      >
        {apply.result.problem}
      </Notice>
    </div>
  {/if}

  {#if sent && device?.waiting}
    <p class="m-0 flex scroll-my-3 items-center gap-2 text-sm" {@attach seen}>
      <span class="text-good"><Check size={16} /></span>
      It is in the candidate configuration of {device.name} and takes effect with the commit.
    </p>
  {:else if sent && newer}
    <p class="m-0 flex items-center gap-2 text-sm">
      <span class="text-good"><Check size={16} /></span>
      It is committed on {device?.name}.
    </p>
  {:else if obstacle}
    <p class="m-0 text-xs text-faint">{obstacle}</p>
  {:else}
    <div>
      <Button icon={Upload} busy={apply.busy} onclick={() => void put()}>Change {device?.name}</Button>
    </div>
  {/if}
</div>
