<script lang="ts">
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Download from '@lucide/svelte/icons/download';
  import File from '@lucide/svelte/icons/file';
  import Folder from '@lucide/svelte/icons/folder';
  import FolderPlus from '@lucide/svelte/icons/folder-plus';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Upload from '@lucide/svelte/icons/upload';
  import type { RemoteFile } from '$lib/contract';
  import { bytes, moment } from '$lib/format';
  import { fileName, isDesktop, pickFiles, pickFolder, reveal } from '$lib/platform';
  import { remote } from '$lib/remote.svelte';
  import type { Column } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Field from '../../ui/Field.svelte';
  import Progress from '../../ui/Progress.svelte';
  import Table from '../../ui/Table.svelte';
  import Connect from './Connect.svelte';
  import SignIn from './SignIn.svelte';

  let connecting = $state(false);
  let here = $state(workspace.info?.downloads ?? '');
  let selected = $state<string | null>(null);
  const one = $derived(remote.files.find((f) => f.name === selected));

  /** `/var/log` as the root and every folder on the way. */
  const steps = $derived.by(() => {
    const names = remote.folder.split('/').filter(Boolean);
    return [
      { name: '/', path: '/' },
      ...names.map((name, i) => ({ name, path: `/${names.slice(0, i + 1).join('/')}` })),
    ];
  });

  const columns: Column<RemoteFile>[] = [
    { id: 'name', name: 'Name', width: 320, grow: 3, text: (f) => f.name },
    {
      id: 'size',
      name: 'Size',
      width: 100,
      end: true,
      text: (f) => (f.folder ? '' : bytes(f.size)),
      sort: (f) => f.size,
    },
    {
      id: 'modified',
      name: 'Changed',
      width: 170,
      text: (f) => (f.modified ? moment(f.modified * 1000) : ''),
      sort: (f) => f.modified,
    },
    { id: 'rights', name: 'Rights', width: 110, mono: true, text: (f) => f.rights },
  ];

  async function go(folder: string) {
    selected = null;
    await remote.go(folder);
  }
  async function fetch(f: RemoteFile) {
    if (f.folder) return go(remote.path(f.name));
    const done = await remote.do({ type: 'fetch', path: remote.path(f.name), to: here });
    const saved = done?.saved;
    if (saved)
      toast.good(
        `Saved as ${saved}`,
        isDesktop ? { action: { name: 'Show', run: () => void reveal(saved) } } : {},
      );
  }
  async function send() {
    for (const file of await pickFiles([], true)) {
      const name = fileName(file);
      if (remote.files.some((f) => f.name === name)) {
        const yes = await confirm.ask({
          title: `Replace ${name}?`,
          text: `There is already a file with this name in ${remote.folder} of ${remote.title}.`,
          yes: 'Replace it',
          danger: true,
        });
        if (!yes) continue;
      }
      if (!(await remote.do({ type: 'send', file, path: remote.path(name) }))) return;
      toast.good(`Sent ${name}`);
    }
  }
  async function remove(f: RemoteFile) {
    const yes = await confirm.ask({
      title: `Delete ${f.name}?`,
      text: `It is deleted on ${remote.title}, and cannot be brought back.`,
      details: [remote.path(f.name)],
      yes: 'Delete',
      danger: true,
    });
    if (yes && (await remote.do({ type: 'remove', path: remote.path(f.name), folder: f.folder })))
      selected = null;
  }

  // A name for a new folder, or another one for a file.
  let naming = $state(false);
  let from = $state<string | null>(null);
  let name = $state('');
  function ask(old: string | null) {
    [from, name, naming] = [old, old ?? '', true];
  }
  async function named() {
    const to = name.trim();
    if (!to || to.includes('/')) return;
    naming = false;
    await remote.do(
      from === null
        ? { type: 'makeFolder', path: remote.path(to) }
        : { type: 'rename', from: remote.path(from), to: remote.path(to) },
    );
    selected = to;
  }
</script>

{#if remote.fault && remote.place}
  <div class="scroll min-h-0 flex-1">
    <SignIn
      fault={remote.fault}
      place={remote.place}
      title={remote.title}
      retry={(place) => void remote.open(place, remote.title)}
      close={() => remote.close()}
    />
  </div>
{:else if !remote.id}
  <Empty
    title={remote.opening ? `Connecting to ${remote.title}…` : 'Files on another machine'}
    text="Over SFTP, for example with a jump host or a file server. Firewalls have no such service. They send their files to the drop box."
  >
    <Button kind="main" busy={remote.opening} onclick={() => (connecting = true)}>Connect</Button>
  </Empty>
{:else}
  <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
    <span class="text-sm font-semibold">{remote.title}</span>
    <nav class="flex min-w-0 flex-1 flex-wrap items-center font-mono text-xs" aria-label="Folder">
      {#each steps as s, i (s.path)}
        <button type="button" class="rounded-sm px-1 py-0.5 hover:bg-hover" onclick={() => go(s.path)}>
          {s.name}
        </button>{#if i > 0 && i < steps.length - 1}<span class="text-faint">/</span>{/if}
      {/each}
    </nav>
    <Button small icon={ArrowUp} hint="One folder up" onclick={() => go(steps.at(-2)?.path ?? '/')} />
    <Button small icon={RefreshCw} hint="Look again" onclick={() => go(remote.folder)} />
    <Button small icon={FolderPlus} onclick={() => ask(null)}>New folder</Button>
    <Button small icon={Upload} onclick={send}>Send files</Button>
    <Button small onclick={() => remote.close()}>Disconnect</Button>
  </div>
  <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2 text-sm">
    {#if one}
      <Button small kind="main" icon={Download} onclick={() => fetch(one)}>
        {one.folder ? 'Open' : 'Fetch'}
      </Button>
      <Button small onclick={() => ask(one.name)}>Rename</Button>
      <Button small kind="danger" onclick={() => remove(one)}>Delete</Button>
    {:else}<span class="text-soft">Choose a file. A double click fetches it.</span>{/if}
    <span class="flex-1"></span>
    <label class="flex items-center gap-2 text-soft">
      Fetched files go to
      <input class="field h-7 w-72 font-mono text-xs" spellcheck="false" bind:value={here} />
    </label>
    {#if isDesktop}<Button small onclick={async () => (here = (await pickFolder()) ?? here)}>
        Choose…
      </Button>{/if}
  </div>
  {#if remote.busy && remote.progress}
    <div class="border-b border-line px-4 py-2"><Progress of={remote.progress} stop={remote.stop} /></div>
  {/if}
  <Table
    name="remote-files"
    label="Files in {remote.folder}"
    rows={remote.files}
    {columns}
    id={(f) => f.name}
    cells={{ name: line }}
    {selected}
    onselect={(f) => (selected = f.name)}
    onopen={(f) => void fetch(f)}
  >
    {#snippet empty()}<Empty title="This folder is empty" />{/snippet}
  </Table>
{/if}

{#snippet line(f: RemoteFile)}
  {const Icon = $derived(f.folder ? Folder : File)}
  <Icon size={14} class="shrink-0 {f.folder ? 'text-accent' : 'text-faint'}" /><span
    class="truncate"
    data-cut=""
  >
    {f.name}
  </span>
{/snippet}

<Connect
  bind:open={connecting}
  title="Files on another machine"
  yes="Connect"
  machines
  given={remote.place}
  go={(place, title) => void remote.open(place, title)}
/>

<Dialog
  bind:open={naming}
  title={from === null ? 'New folder' : `Rename ${from}`}
  width="26rem"
  onsubmit={named}
>
  <Field label="Name" error={name.includes('/') ? 'A name cannot contain a slash.' : null}>
    <input class="field" spellcheck="false" bind:value={name} />
  </Field>
  {#snippet actions()}
    <Button onclick={() => (naming = false)}>Cancel</Button>
    <Button type="submit" kind="main" disabled={!name.trim() || name.includes('/')}>
      {from === null ? 'Create' : 'Rename'}
    </Button>
  {/snippet}
</Dialog>
