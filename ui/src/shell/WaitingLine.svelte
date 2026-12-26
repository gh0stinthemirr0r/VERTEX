<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import type { Source, Uncommitted } from '$lib/contract';
  import { ago, plural, shareTold } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { toast } from '$lib/toasts.svelte';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';
  import Tick from '../ui/Check.svelte';
  import { confirm } from '../ui/confirm.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import FaultNote from '../ui/FaultNote.svelte';
  import Field from '../ui/Field.svelte';
  import Progress from '../ui/Progress.svelte';

  interface Props {
    source: Source;
    onbusy: (is: boolean) => void;
  }
  let { source, onbusy }: Props = $props();

  const commit = action('change.commit', { quiet: true });
  const discard = action('change.discard');
  const look = action('change.pending');
  let committing = $state(false);
  let title = $state('');
  let push = $state<string[]>([]);
  let changes = $state.raw<Uncommitted[]>([]);

  // Which device groups there are is only needed for the dialog.
  const outline = query('policy.outline', () =>
    committing && source.kind === 'panorama' ? { source: source.id } : null,
  );
  const groups = $derived((outline.data?.scopes ?? []).filter((s) => s.kind === 'deviceGroup' && s.devices));
  const failed = $derived(commit.result?.commit?.ok === false ? commit.result.commit : undefined);

  const touched = (group: string) => changes.some((c) => `${c.place} `.startsWith(`device-group ${group} `));
  const told = (c: Uncommitted) => `${c.owner}: ${c.action.toLowerCase()} ${c.place}`;

  /** What is on the device now, or nothing when it is settled already. */
  async function current(): Promise<Uncommitted[] | undefined> {
    const now = await look.run(source.id);
    if (!now) return undefined;
    if (now.any) return now.changes;
    toast.warn(`Nothing is waiting on ${source.name} any more. Somebody else has committed or discarded it.`);
    return undefined;
  }

  async function ask() {
    const now = await current();
    if (!now) return;
    changes = now;
    title = source.waiting?.title ?? '';
    push = [];
    committing = true;
  }

  async function finish() {
    committing = false;
    onbusy(true);
    const chosen = push;
    const done = await commit.run({ source: source.id, description: title, push: chosen });
    onbusy(false);
    if (!done || done.commit?.ok === false) return;
    const to = chosen.join(', ');
    if (!chosen.length) toast.good(`Committed on ${source.name}`);
    else if (!done.push) toast.note(`Committed on ${source.name}. It found nothing to send to ${to}.`);
    else if (done.push.ok) toast.good(`Committed on ${source.name} and sent to ${to}`);
    else {
      // The job as a whole can be fine although a firewall did not take it.
      const left = done.push.devices.filter((d) => d.result !== 'OK');
      const what = left.length
        ? `${plural(left.length, 'firewall')} did not take the policy`
        : `sending policy to ${to} failed`;
      toast.bad(`${source.name} is committed, but ${what}`, {
        detail: (left.length ? left.map(shareTold) : done.push.details).join('\n') || done.push.result,
      });
    }
  }

  async function back() {
    const now = await current();
    if (!now) return;
    const yes = await confirm.ask({
      title: `Discard what is not committed on ${source.name}?`,
      text: 'The candidate configuration becomes the running one again. That includes changes others have made since.',
      details: now.map(told),
      yes: 'Discard it',
      danger: true,
    });
    if (!yes) return;
    if ((await discard.run(source.id)) === undefined) return;
    toast.good(`The candidate configuration of ${source.name} is as it was`);
  }
</script>

<section
  class="shrink-0 border-b border-line bg-warn-wash px-4 py-2"
  aria-label="Not committed on {source.name}"
>
  <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
    <span class="text-warn"><CircleAlert size={16} /></span>
    <p class="m-0 min-w-0 flex-1 text-sm">
      {#if source.waiting?.partial}
        <span class="font-medium">{source.waiting.title}</span> did not get into the candidate configuration
        of
        {source.name} completely. Take it back before anything is committed there.
      {:else if source.waiting}
        <span class="font-medium">{source.waiting.title}</span> is in the candidate configuration of
        {source.name}, not committed.
        <span class="text-faint">{ago(source.waiting.at)}</span>
      {:else}Finishing the commit on {source.name}{/if}
    </p>
    {#if source.waiting}
      <Button small icon={Undo2} busy={discard.busy} disabled={commit.busy} onclick={() => void back()}>
        Take it back
      </Button>
      {#if !source.waiting.partial}
        <Button small kind="main" icon={Check} busy={commit.busy} onclick={() => void ask()}>Commit</Button>
      {/if}
    {/if}
  </div>
  {#if commit.busy}<div class="pt-2"><Progress of={commit.progress} /></div>{/if}
  {#if commit.error}<div class="pt-2"><FaultNote fault={commit.error} /></div>{/if}
  {#if failed}
    <div class="pt-1 pl-7 text-sm">
      <span class="font-medium text-bad">The commit failed.</span>
      {#each failed.details as d, i (i)}<div>{d}</div>{/each}
    </div>
  {/if}
</section>

<Dialog
  bind:open={committing}
  title="Commit on {source.name}?"
  about="It takes effect at once for all traffic through {source.kind === 'panorama'
    ? 'the firewalls you choose'
    : 'this firewall'}."
  onsubmit={() => void finish()}
>
  {#if changes.length}
    <Field label="{plural(changes.length, 'change')} since the last commit" group>
      <ul class="scroll m-0 max-h-40 list-none rounded-md border border-line bg-canvas p-2 font-mono text-xs">
        {#each changes as c, i (i)}<li class="py-0.5 wrap-anywhere">{told(c)}</li>{/each}
      </ul>
    </Field>
  {/if}
  <Field label="Description"><input class="field" bind:value={title} /></Field>
  {#if groups.length}
    <Field label="Then send policy to" hint="Without a choice only Panorama itself is committed." group>
      <div class="flex flex-col gap-1.5">
        {#each groups as g (g.name)}
          <Tick
            checked={push.includes(g.name)}
            onchange={(on) => (push = on ? [...push, g.name] : push.filter((x) => x !== g.name))}
          >
            {g.name} <span class="text-faint">{plural(g.devices, 'firewall')}</span>
            {#if touched(g.name)}<Badge tone="accent">changed</Badge>{/if}
          </Tick>
        {/each}
      </div>
    </Field>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (committing = false)}>Not now</Button>
    <Button type="submit" kind="main">Commit</Button>
  {/snippet}
</Dialog>
