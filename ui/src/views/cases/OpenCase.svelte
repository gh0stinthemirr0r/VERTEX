<script lang="ts">
  // One case: what it is about, and its steps in the order they happened.
  // Everything somebody types is saved as they go.
  import { onDestroy, untrack } from 'svelte';
  import Footprints from '@lucide/svelte/icons/footprints';
  import Paperclip from '@lucide/svelte/icons/paperclip';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { lacking } from '$lib/cases';
  import type { Case, CaseItem, FileIn } from '$lib/contract';
  import { pending } from '$lib/files.svelte';
  import { date, moment, plural } from '$lib/format';
  import { pickFiles, RpcFault } from '$lib/platform';
  import { attempt } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { call, onEvent } from '$lib/rpc';
  import { toast } from '$lib/toasts.svelte';
  import { trail } from '$lib/trail.svelte';
  import Export from '../../parts/Export.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Step from './Step.svelte';

  let { id }: { id: string } = $props();

  let mine = $state<Case>();
  let fault = $state.raw<RpcFault>();
  let saving = $state(false);
  let unsaved = $state(false);
  let keeping = $state(false);
  let note = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** The newest version that anybody told about. */
  let newest = 0;

  async function load() {
    fault = undefined;
    try {
      const found = await call('cases.get', id);
      // Somebody may have started to write in the meantime.
      if (unsaved) await save();
      else mine = found;
    } catch (e) {
      fault = RpcFault.from(e);
    }
  }
  $effect(() => void untrack(load));

  /** Takes over what was added elsewhere, such as from the trail. */
  async function catchUp(version: number) {
    newest = Math.max(newest, version);
    if (saving || !mine || newest <= mine.changedAt) return;
    await (unsaved ? save() : load());
  }
  $effect(() =>
    onEvent('cases', (e) => {
      if (e.id === id && e.changedAt) void catchUp(e.changedAt);
    }),
  );

  /** Saves a moment after the last change. */
  function changed() {
    unsaved = true;
    clearTimeout(timer);
    timer = setTimeout(() => void save(), 700);
  }

  let last = Promise.resolve();
  /** One after the other, because each save builds on the one before. */
  const save = () => (last = last.then(store));

  async function store() {
    clearTimeout(timer);
    if (!mine || !unsaved || !mine.title.trim()) return;
    unsaved = false;
    saving = true;
    const sent = $state.snapshot(mine) as Case;
    let added: CaseItem[] = [];
    try {
      const saved = await call('cases.save', sent).catch(async (e: unknown) => {
        if (RpcFault.from(e).kind !== 'outdated') throw e;
        const other = await call('cases.get', id);
        added = lacking(sent, other);
        return call('cases.save', {
          ...sent,
          items: [...sent.items, ...added],
          changedAt: other.changedAt,
        });
      });
      mine.changedAt = saved.changedAt;
      if (added.length) {
        mine.items.push(...added);
        mine.items.sort((a, b) => a.at - b.at);
      }
      fault = undefined;
    } catch (e) {
      unsaved = true;
      fault = RpcFault.from(e);
    } finally {
      saving = false;
    }
    if (!fault) void catchUp(0);
  }
  onDestroy(() => void save());

  async function keep(files: FileIn[]) {
    if (!files.length || !mine) return;
    await save();
    keeping = true;
    for (const file of files) {
      const c = await attempt('cases.attach', { case: id, file });
      if (c) await catchUp(c.changedAt);
    }
    keeping = false;
  }
  $effect(() => {
    pending.taker = { text: 'It is kept in this case', take: (files) => void keep(files) };
    return () => (pending.taker = undefined);
  });

  async function addTrail() {
    if (!mine) return;
    await save();
    try {
      const n = trail.items.length;
      await catchUp((await trail.save($state.snapshot(mine) as Case)).changedAt);
      toast.good(`Added ${plural(n, 'step')}`);
    } catch (e) {
      toast.fault(RpcFault.from(e));
    }
  }

  function addNote() {
    const text = note.trim();
    if (!mine || !text) return;
    mine.items.push({ at: Date.now(), kind: 'note', title: 'Note', text, note: '', link: '', lab: false });
    note = '';
    changed();
  }

  async function drop(i: CaseItem) {
    if (!mine) return;
    if (i.file) {
      const yes = await confirm.ask({
        title: `Delete ‘${i.file.name}’?`,
        text: 'The kept copy is deleted with it, unless another case has the same file. This cannot be undone.',
        yes: 'Delete',
        danger: true,
      });
      if (!yes) return;
    }
    const at = mine.items.indexOf(i);
    const old = $state.snapshot(i) as CaseItem;
    mine.items.splice(at, 1);
    changed();
    if (i.file) return;
    toast.note('Removed a step', {
      action: {
        name: 'Undo',
        run: () => {
          mine?.items.splice(at, 0, old);
          changed();
        },
      },
    });
  }

  async function remove() {
    if (!mine) return;
    const files = mine.items.filter((i) => i.file).length;
    const yes = await confirm.ask({
      title: `Delete ‘${mine.title}’?`,
      text: `Its ${plural(mine.items.length, 'step')}${
        files ? `, among them ${plural(files, 'file')},` : ''
      } cannot be brought back.`,
      yes: 'Delete',
      danger: true,
    });
    if (!yes) return;
    clearTimeout(timer);
    unsaved = false;
    if (await attempt('cases.remove', id)) router.go('cases');
  }

  /** Whether all of it was seen in the lab. Notes and files are from people. */
  const fromLab = $derived.by(() => {
    const seen = mine?.items.filter((i) => i.lab || i.link) ?? [];
    return seen.length > 0 && seen.every((i) => i.lab);
  });

  const newDay = (all: CaseItem[], i: number) =>
    i === 0 || date(all[i]?.at ?? 0) !== date(all[i - 1]?.at ?? 0);
</script>

{#if mine}
  <div class="scroll h-full">
    <div class="mx-auto flex max-w-4xl flex-col gap-4 px-6 py-4">
      <header class="flex flex-col gap-3">
        <div class="flex flex-wrap items-start gap-2">
          <input
            class="heading -ml-2 min-w-48 flex-1 rounded-md border border-transparent bg-transparent px-2 py-0.5 text-lg hover:border-edge focus:border-accent focus:outline-none"
            aria-label="Title"
            bind:value={mine.title}
            oninput={changed}
          />
          <Choice
            bind:value={mine.state}
            label="State"
            options={[
              { value: 'open', name: 'Open' },
              { value: 'solved', name: 'Solved' },
            ]}
            onchange={changed}
          />
          <Export
            name={mine.title}
            lab={fromLab}
            subject={async () => {
              await save();
              return { type: 'case', id };
            }}
          />
          <Button kind="quiet" icon={Trash2} hint="Delete this case" onclick={() => void remove()} />
        </div>
        <div class="grid gap-3 @2xl:grid-cols-2">
          <Field label="Ticket number">
            <input class="field" bind:value={mine.reference} oninput={changed} />
          </Field>
          <Field label="Contact">
            <input class="field" bind:value={mine.contact} oninput={changed} />
          </Field>
        </div>
        <Field label="Summary">
          <textarea
            class="field grow-text font-sans! text-sm!"
            rows="2"
            placeholder="What was wrong, and what solved it"
            bind:value={mine.summary}
            oninput={changed}></textarea>
        </Field>
        <div class="text-xs text-faint" aria-live="polite">
          Opened {moment(mine.createdAt)}.
          {#if !mine.title.trim()}It needs a title to be saved.
          {:else if saving || unsaved}Saving
          {:else}Saved {moment(mine.changedAt)}.{/if}
        </div>
        {#if fault}<FaultNote {fault} retry={() => void save()} />{/if}
      </header>

      <section aria-label="Steps">
        {#each mine.items as item, i (item)}
          {#if newDay(mine.items, i)}
            <h2 class="label m-0 flex gap-3">
              <span class="flex w-3 shrink-0 justify-center">
                <span class="w-px {i ? 'bg-trail/40' : ''}"></span>
              </span>
              <span class="pt-2 pb-1">{date(item.at)}</span>
            </h2>
          {/if}
          <Step
            bind:item={mine.items[i]!}
            last={i === mine.items.length - 1}
            onchange={changed}
            ondrop={() => void drop(item)}
          />
        {:else}
          <p class="m-0 text-soft">
            There are no steps yet. Add a note or a file, or take over what you looked at from the trail.
          </p>
        {/each}
      </section>

      <form
        class="flex flex-col gap-2 border-t border-line pt-4 pb-8"
        onsubmit={(e) => {
          e.preventDefault();
          addNote();
        }}
      >
        <textarea
          class="field grow-text font-sans! text-sm!"
          rows="2"
          placeholder="What did you find out?"
          aria-label="A new note"
          bind:value={note}
          onkeydown={(e) => {
            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) addNote();
          }}></textarea>
        <div class="flex flex-wrap items-center gap-2">
          <Button type="submit" kind="main" disabled={!note.trim()} hint="Ctrl + Enter">Add note</Button>
          <Button
            icon={Paperclip}
            busy={keeping}
            hint="A copy is kept with its checksum. Files can also be dropped here."
            onclick={async () => void keep(await pickFiles([], true))}
          >
            Add files
          </Button>
          {#if trail.items.length}
            <Button icon={Footprints} onclick={() => void addTrail()}>
              Add the {plural(trail.items.length, 'step')} of the trail
            </Button>
          {/if}
        </div>
      </form>
    </div>
  </div>
{:else if fault}
  <div class="p-4"><FaultNote {fault} retry={() => void load()} /></div>
{/if}
