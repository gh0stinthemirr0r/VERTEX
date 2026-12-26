<script lang="ts">
  // Every configuration that is kept, with what it was read for.
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import Pin from '@lucide/svelte/icons/pin';
  import type { Snapshot } from '$lib/contract';
  import { ago, bytes, moment } from '$lib/format';
  import { saveFile, RpcFault } from '$lib/platform';
  import { action, attempt } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { call } from '$lib/rpc';
  import type { Column, Sort } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Field from '../../ui/Field.svelte';
  import Menu, { type Entry } from '../../ui/Menu.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Table from '../../ui/Table.svelte';

  let list = $state.raw<Snapshot[]>();
  let find = $state('');
  let sort = $state<Sort | null>({ id: 'taken', down: true });

  async function load() {
    list = (await attempt('snapshots.list', null)) ?? [];
  }
  $effect(() => {
    void workspace.sources;
    void load();
  });

  const shown = $derived(
    (list ?? []).filter((s) =>
      `${workspace.sourceName(s.source)} ${s.reason} ${s.note}`
        .toLowerCase()
        .includes(find.trim().toLowerCase()),
    ),
  );

  let editing = $state.raw<Snapshot>();
  let open = $state(false);
  let note = $state('');
  let pinned = $state(false);
  const describe = action('snapshots.describe');

  async function save() {
    if (editing && (await describe.run({ id: editing.id, note, pinned }))) {
      open = false;
      await load();
    }
  }
  async function write(s: Snapshot) {
    try {
      const of = workspace.sources.find((x) => x.id === s.source);
      const name = `${of ? workspace.plainName(of) : s.source}${of?.lab ? '-lab' : ''}-${s.id}.xml`;
      const where = await saveFile(name, (path) =>
        call('snapshots.export', { id: s.id, ...(path ? { path } : {}) }),
      );
      if (where) toast.good(`Saved ${where.split(/[\\/]/).pop()}`);
    } catch (e) {
      toast.fault(RpcFault.from(e));
    }
  }
  async function remove(s: Snapshot) {
    const yes = await confirm.ask({
      title: 'Delete this stored configuration?',
      text: 'Only the copy kept here is deleted. It cannot be brought back.',
      details: [`${workspace.sourceName(s.source)}, ${moment(s.takenAt)}`],
      yes: 'Delete',
      danger: true,
    });
    if (yes && (await attempt('snapshots.remove', s.id))) await load();
  }

  const entries = (s: Snapshot): Entry[] => [
    {
      name: 'Compare with the newest',
      run: () => router.go('change', { before: `${s.source}:${s.id}`, after: s.source }),
    },
    { name: 'Save as XML', run: () => void write(s) },
    {
      name: 'Note…',
      apart: true,
      run: () => {
        editing = s;
        note = s.note;
        pinned = s.pinned;
        open = true;
      },
    },
    { name: 'Delete…', danger: true, run: () => void remove(s) },
  ];

  const columns: Column<Snapshot>[] = [
    { id: 'source', name: 'Of', width: 170, grow: 1, text: (s) => workspace.sourceName(s.source) },
    { id: 'taken', name: 'Read', width: 150, text: (s) => moment(s.takenAt), sort: (s) => s.takenAt },
    {
      id: 'seen',
      name: 'Last seen unchanged',
      width: 150,
      text: (s) => ago(s.seenAt),
      sort: (s) => s.seenAt,
    },
    { id: 'reason', name: 'Why', width: 200, grow: 2, text: (s) => s.reason },
    { id: 'note', name: 'Note', width: 160, grow: 2, text: (s) => s.note },
    { id: 'size', name: 'Size', width: 80, end: true, text: (s) => bytes(s.size), sort: (s) => s.size },
    { id: 'more', name: '', width: 90, text: () => '' },
  ];
</script>

{#snippet more(s: Snapshot)}
  {#if s.pinned}<Pin size={13} class="mr-1 text-faint" />{/if}
  <Button
    small
    onclick={() => void workspace.open(s.source, { snapshot: s.id }).then(() => router.go('policy'))}
  >
    Open
  </Button>
  <Menu entries={entries(s)} label="More" align="end">
    {#snippet trigger({ toggle })}<Button
        small
        kind="quiet"
        icon={Ellipsis}
        hint="More"
        onclick={toggle}
      />{/snippet}
  </Menu>
{/snippet}

<div class="flex items-center gap-3 border-b border-line px-4 py-2">
  <input
    class="field max-w-72"
    placeholder="Find"
    aria-label="Find a stored configuration"
    bind:value={find}
  />
  <span class="text-xs text-soft">
    A configuration is kept whenever it is read and differs from the one before. Old ones are cleared, except
    where a note says to keep them.
  </span>
</div>
<Table
  name="stored"
  label="Stored configurations"
  rows={shown}
  {columns}
  id={(s) => String(s.id)}
  cells={{ more }}
  bind:sort
>
  {#snippet empty()}
    {#if list}<Empty title={find ? 'Nothing has that name' : 'No configuration is stored yet'} />{/if}
  {/snippet}
</Table>

<Dialog bind:open title="Note" onsubmit={() => void save()}>
  <Field label="What it is">
    <input class="field" bind:value={note} placeholder="Before the data centre move" />
  </Field>
  <Switch bind:checked={pinned} hint="It is not cleared with old ones">Keep it for good</Switch>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={describe.busy}>Save</Button>
  {/snippet}
</Dialog>
