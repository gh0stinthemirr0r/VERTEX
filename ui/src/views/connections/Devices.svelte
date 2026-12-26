<script lang="ts">
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import Plug from '@lucide/svelte/icons/plug';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { Access, Source } from '$lib/contract';
  import { chooseConfigurations } from '$lib/files.svelte';
  import { ago, plural } from '$lib/format';
  import { practice } from '$lib/lab.svelte';
  import { action, attempt, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import type { Column } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import SourceMark from '../../parts/SourceMark.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Menu, { type Entry } from '../../ui/Menu.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Table from '../../ui/Table.svelte';

  let { add }: { add: () => void } = $props();

  const devices = $derived(workspace.sources.filter((s) => !s.parent && s.kind !== 'file'));
  const files = $derived(workspace.sources.filter((s) => s.kind === 'file'));
  const below = (s: Source) => workspace.sources.filter((c) => c.parent === s.id);

  const lab = practice();
  let busy = $state<string | null>(null);

  async function look(s: Source) {
    busy = s.id;
    const c = await attempt('connections.refresh', s.id);
    busy = null;
    if (c) {
      await workspace.reload();
      toast.good(
        `${c.name} answers${c.devices.length ? `, with ${plural(c.devices.length, 'firewall')}` : ''}`,
      );
    }
  }

  async function read(s: Source) {
    busy = s.id;
    const f = await attempt('config.fetch', s.id);
    busy = null;
    if (f)
      toast.good(
        f.new ? `Read the configuration of ${s.name}` : `The configuration of ${s.name} has not changed`,
      );
    await workspace.reload();
  }

  async function remove(s: Source) {
    const file = s.kind === 'file';
    const yes = await confirm.ask({
      title: `Remove ${s.name}?`,
      text: file
        ? 'The copy kept here is deleted. The file it came from stays where it is.'
        : 'Its key and everything stored about it are deleted from this computer: configurations, measurements, alerts, states you kept and findings you accepted. Nothing changes on the device.',
      yes: 'Remove',
      danger: true,
    });
    if (yes && (await attempt('connections.remove', s.id))) await workspace.reload();
  }

  // Changing a connection.
  let editing = $state.raw<Source>();
  let editOpen = $state(false);
  let name = $state('');
  let access = $state<Access>('readOnly');
  const update = action('connections.update');

  function edit(s: Source) {
    editing = s;
    name = workspace.plainName(s);
    access = s.access;
    editOpen = true;
  }
  async function save() {
    if (!editing) return;
    if (await update.run({ id: editing.id, name: name.trim(), access })) {
      editOpen = false;
      await workspace.reload();
    }
  }

  // How to reach the console.
  let console = $state.raw<Source>();
  let consoleOpen = $state(false);
  let user = $state('');
  let port = $state(22);
  let password = $state('');
  let old = $state(false);
  const login = query('terminal.login', () => (consoleOpen && console ? console.id : null));
  const setLogin = action('terminal.setLogin');
  $effect(() => {
    const l = login.data;
    if (!l) return;
    user = l.user;
    port = l.port;
    old = l.oldAlgorithms;
  });
  async function saveLogin() {
    if (!console) return;
    const known = login.data?.known ?? null;
    if (await setLogin.run({ source: console.id, user, port, password, known, oldAlgorithms: old })) {
      consoleOpen = false;
      password = '';
      toast.good('Saved');
    }
  }
  function openConsole(s: Source) {
    console = s;
    user = '';
    port = 22;
    password = '';
    old = false;
    consoleOpen = true;
  }

  const entries = (s: Source): Entry[] => [
    { name: 'Read its configuration', run: () => void read(s) },
    { name: 'Health and details', run: () => router.go('fleet', { device: s.id }) },
    { name: 'Open a console', run: () => router.go('terminal', { device: s.id }) },
    { name: 'Name and access…', apart: true, run: () => edit(s) },
    { name: 'Console sign-in…', run: () => openConsole(s) },
    { name: 'Remove…', danger: true, apart: true, run: () => void remove(s) },
  ];

  const columns: Column<Source>[] = [
    { id: 'name', name: 'Firewall', width: 170, grow: 2, text: (s) => s.name },
    { id: 'model', name: 'Model', width: 90, grow: 1, text: (s) => s.model },
    { id: 'version', name: 'Version', width: 80, text: (s) => s.version },
    { id: 'role', name: 'Role', width: 80, text: (s) => s.role },
    { id: 'groups', name: 'Device group', width: 130, grow: 1, text: (s) => s.groups.join(', ') },
    { id: 'address', name: 'Address', width: 120, mono: true, text: (s) => s.address },
    { id: 'serial', name: 'Serial', width: 130, mono: true, text: (s) => s.serial, hidden: true },
    {
      id: 'state',
      name: 'State',
      width: 130,
      grow: 1,
      text: (s) =>
        s.state.reachable === false
          ? s.state.problem || 'No answer'
          : s.state.reachable
            ? 'Connected'
            : 'Not asked yet',
    },
    { id: 'policy', name: 'Policy', width: 100, text: (s) => s.policyStatus },
    { id: 'settings', name: 'Settings', width: 100, text: (s) => s.templateStatus, hidden: true },
  ];
</script>

{#snippet named(s: Source)}<SourceMark source={s} size={14} /><span class="ml-2 truncate">
    {s.name}
  </span>{/snippet}

<div class="scroll flex flex-1 flex-col gap-4 p-4">
  {#each devices as s (s.id)}
    {const children = $derived(below(s))}
    <section class="card overflow-hidden" aria-label={s.name}>
      <div class="flex flex-wrap items-center gap-3 px-3 py-2.5">
        <SourceMark source={s} size={18} />
        <div class="min-w-0 flex-1">
          <div class="flex flex-wrap items-center gap-2">
            <span class="heading">{workspace.plainName(s)}</span>
            {#if s.lab}<Badge tone="warn" hint="Simulated on this computer">LAB</Badge>{/if}
            <Badge tone={s.access === 'full' ? 'note' : 'plain'}>
              {s.access === 'full' ? 'May change things' : 'Read only'}
            </Badge>
          </div>
          <div class="text text-xs text-soft">
            {[s.kind === 'panorama' ? 'Panorama' : s.model, s.version, s.address].filter(Boolean).join(' · ')}
            {#if s.state.reachable === false}<span class="text-bad">
                · {s.state.problem || 'does not answer'}
              </span>{/if}
          </div>
        </div>
        <span class="text-xs text-faint">
          {s.snapshot ? `Configuration read ${ago(s.snapshot.seenAt)}` : 'Configuration not read yet'}
        </span>
        <Button
          small
          icon={RefreshCw}
          busy={busy === s.id}
          hint="Ask it again what it is and manages"
          onclick={() => void look(s)}
        >
          Check
        </Button>
        <Button small kind="main" onclick={() => void workspace.open(s.id).then(() => router.go('policy'))}>
          Open
        </Button>
        <Menu entries={entries(s)} label="More for {s.name}" align="end">
          {#snippet trigger({ toggle })}<Button
              small
              kind="quiet"
              icon={Ellipsis}
              hint="More"
              onclick={toggle}
            />{/snippet}
        </Menu>
      </div>
      {#if children.length}
        <div class="border-t border-line">
          <Table
            name="managed"
            label="Firewalls of {s.name}"
            rows={children}
            {columns}
            id={(c) => c.id}
            cells={{ name: named }}
            most={14}
            onopen={(c) => router.go('fleet', { device: c.id })}
          />
        </div>
      {/if}
    </section>
  {:else}
    <Empty
      icon={Plug}
      title="No device is connected"
      text="Connect Panorama and every firewall it manages comes along. A single firewall works as well."
    >
      <Button kind="main" onclick={add}>Connect a device</Button>
      <Button busy={lab.busy} onclick={() => void lab.run()}>Try it with the lab</Button>
    </Empty>
    {#if lab.error}<FaultNote fault={lab.error} />{/if}
  {/each}

  <section class="card" aria-label="Files">
    <div class="flex items-center gap-2 px-3 py-2">
      <span class="heading flex-1">Files</span>
      <Button small onclick={() => void chooseConfigurations()}>Open a file</Button>
    </div>
    {#each files as f (f.id)}
      <div class="flex items-center gap-3 border-t border-line px-3 py-2">
        <SourceMark source={f} />
        <div class="min-w-0 flex-1">
          <div class="truncate font-medium">{f.name}</div>
          <div class="text-xs text-soft">
            {[f.model, f.version].filter(Boolean).join(' · ')}
            {f.snapshot ? `opened ${ago(f.snapshot.takenAt)}` : 'without a configuration'}
          </div>
        </div>
        {#if f.snapshot}
          <Button small onclick={() => void workspace.open(f.id).then(() => router.go('policy'))}>
            Open
          </Button>
        {/if}
        {#if f.support}
          <Button small onclick={() => router.go('diagnose/bundles', { source: f.id })}>Read</Button>
        {/if}
        <Button small kind="quiet" onclick={() => void remove(f)}>Remove</Button>
      </div>
    {:else}
      <p class="m-0 border-t border-line px-3 py-3 text-soft">
        Exported configurations and tech-support files work without a connection. Drop them anywhere on this
        window.
      </p>
    {/each}
  </section>
</div>

<Dialog bind:open={editOpen} title="Name and access" onsubmit={() => void save()}>
  <Field label="Name"><input class="field" bind:value={name} /></Field>
  <Field
    label="Access"
    hint={access === 'full'
      ? 'Changes are still asked for one by one.'
      : 'VERTEX refuses every request that could change something. At a console, the rights of its user count.'}
    group
  >
    <Choice
      label="Access"
      bind:value={access}
      options={[
        { value: 'readOnly', name: 'Read only' },
        { value: 'full', name: 'May change things' },
      ]}
    />
  </Field>
  {#snippet actions()}
    <Button onclick={() => (editOpen = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={update.busy}>Save</Button>
  {/snippet}
</Dialog>

<Dialog
  bind:open={consoleOpen}
  title="Console sign-in"
  about="For the terminal and for commands the API does not offer"
  onsubmit={() => void saveLogin()}
>
  <div class="grid grid-cols-[1fr_6rem] gap-3">
    <Field label="User">
      <input class="field" bind:value={user} autocomplete="off" spellcheck="false" />
    </Field>
    <Field label="Port">
      <input class="field num" type="number" min="1" max="65535" bind:value={port} />
    </Field>
  </div>
  <Field label="Password" hint={login.data ? 'Stays as it is when empty' : 'Kept in the vault'}>
    <input class="field" type="password" bind:value={password} autocomplete="off" />
  </Field>
  <Switch bind:checked={old} hint="Only for devices that offer nothing better">
    Allow algorithms that are no longer safe
  </Switch>
  {#if login.data?.known}<p class="text m-0 text-xs text-faint">
      Accepted host key: <span class="font-mono">{login.data.known}</span>
    </p>{/if}
  {#snippet actions()}
    <Button onclick={() => (consoleOpen = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={setLogin.busy}>Save</Button>
  {/snippet}
</Dialog>
