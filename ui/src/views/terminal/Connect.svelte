<script lang="ts">
  // Where a console or a file connection should lead.
  import { untrack } from 'svelte';
  import type { Proof, TerminalPlace } from '$lib/contract';
  import { pickText } from '$lib/platform';
  import { prefs, type KnownHost } from '$lib/prefs.svelte';
  import { query } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Field from '../../ui/Field.svelte';

  interface Props {
    open: boolean;
    title: string;
    yes: string;
    /** Only other machines: neither firewalls nor serial lines have files to offer. */
    machines?: boolean;
    /** Filled in from the start. */
    given?: TerminalPlace | undefined;
    go: (place: TerminalPlace, title: string) => void;
  }
  let { open = $bindable(), title, yes, machines = false, given, go }: Props = $props();

  type Kind = TerminalPlace['type'];
  let kind = $state<Kind>('device');
  let chosen = $state<string[]>([]);
  let host = $state('');
  let port = $state(22);
  let user = $state('');
  let how = $state<Proof['type']>('password');
  let password = $state('');
  let key = $state('');
  let passphrase = $state('');
  let old = $state(false);
  let known = $state<string | null>(null);
  let line = $state('');
  let speed = $state(9600);

  const devices = $derived(workspace.sources.filter((s) => s.kind !== 'file'));
  const lines = query('terminal.serialPorts', () => (open && kind === 'serial' ? {} : null));
  $effect(() => {
    if (!line && !lines.loading && lines.data?.[0]) line = lines.data[0].name;
  });
  $effect(() => {
    if (!open) return;
    // Sources that come and go must not change what somebody has chosen.
    kind = given?.type ?? (!machines && untrack(() => devices.length) ? 'device' : 'host');
    if (given?.type === 'host') take({ ...given, known: given.known ?? '' });
  });

  function take(h: KnownHost) {
    [host, port, user, old, known] = [h.host, h.port, h.user, h.oldAlgorithms, h.known || null];
    password = '';
  }
  const ready = $derived(
    kind === 'device' ? chosen.length > 0 : kind === 'host' ? !!host.trim() && !!user.trim() : !!line,
  );

  function done() {
    if (!ready) return;
    open = false;
    const [one = ''] = chosen;
    if (kind === 'device') return go({ type: 'device', source: one }, workspace.sourceName(one));
    if (kind === 'serial') return go({ type: 'serial', port: line, speed }, line);
    const proof: Proof =
      how === 'password'
        ? { type: 'password', password }
        : { type: 'key', text: key, passphrase: passphrase || null };
    const [h, u] = [host.trim(), user.trim()];
    // The key of the host is only known if it is still the same host.
    const same = prefs.get('hosts').find((k) => k.host === h && k.port === port);
    go(
      { type: 'host', host: h, port, user: u, proof, known: same?.known || known, oldAlgorithms: old },
      `${u}@${h}`,
    );
    password = passphrase = key = '';
  }
</script>

<Dialog bind:open {title} onsubmit={done}>
  {#if !machines}
    <Choice
      label="Where to"
      bind:value={kind}
      options={[
        { value: 'device', name: 'A connected device' },
        { value: 'host', name: 'Another machine' },
        { value: 'serial', name: 'A serial line' },
      ]}
    />
  {/if}
  {#if kind === 'device'}
    <Field label="Device" hint="Its console sign-in comes from the vault." group>
      <DevicePicker single of={devices} label="Device" bind:chosen />
    </Field>
  {:else if kind === 'host'}
    {#if prefs.get('hosts').length}
      <div class="flex flex-wrap items-center gap-1.5">
        <span class="label mr-1">Used before</span>
        {#each prefs.get('hosts').slice(0, 6) as h (`${h.user}@${h.host}:${h.port}`)}
          <Button small onclick={() => take(h)}>{h.user}@{h.host}{h.port === 22 ? '' : `:${h.port}`}</Button>
        {/each}
      </div>
    {/if}
    <div class="grid grid-cols-[1fr_6rem] gap-3">
      <Field label="Name or address">
        <input
          class="field font-mono"
          spellcheck="false"
          bind:value={() => host, (v) => ((host = v), (known = null))}
        />
      </Field>
      <Field label="Port">
        <input class="field num" type="number" min="1" max="65535" bind:value={port} />
      </Field>
    </div>
    <Field label="User">
      <input class="field" autocomplete="off" spellcheck="false" bind:value={user} />
    </Field>
    <Choice
      label="Sign in with"
      bind:value={how}
      options={[
        { value: 'password', name: 'Password' },
        { value: 'key', name: 'Private key' },
      ]}
    />
    {#if how === 'password'}
      <Field label="Password">
        <input class="field" type="password" autocomplete="off" bind:value={password} />
      </Field>
    {:else}
      <Field label="Private key">
        <textarea
          class="field h-24 resize-y font-mono text-xs"
          placeholder="-----BEGIN OPENSSH PRIVATE KEY-----"
          spellcheck="false"
          bind:value={key}></textarea>
      </Field>
      <div class="flex items-end gap-3">
        <Button onclick={async () => (key = (await pickText('')) ?? key)}>Open a file</Button>
        <Field label="Password of the key" class="flex-1">
          <input class="field" type="password" autocomplete="off" bind:value={passphrase} />
        </Field>
      </div>
    {/if}
    <Check bind:checked={old}>Also allow algorithms that only old devices need</Check>
    <p class="m-0 text-xs text-soft">
      Host, user and host key are remembered, passwords and private keys are not.
    </p>
  {:else}
    <div class="grid grid-cols-[1fr_9rem] gap-3">
      <Field
        label="Line"
        hint={lines.data && !lines.data.length ? 'No serial adapter was found.' : undefined}
      >
        <select class="field" bind:value={line}>
          {#each lines.data ?? [] as l (l.name)}
            <option value={l.name}>{l.name}{l.description ? `, ${l.description}` : ''}</option>
          {/each}
        </select>
      </Field>
      <Field label="Speed">
        <select class="field" bind:value={speed}>
          {#each [9600, 19200, 38400, 57600, 115200] as s (s)}<option value={s}>{s}</option>{/each}
        </select>
      </Field>
    </div>
    <p class="m-0 text-xs text-soft">Firewalls use 9600 with 8 data bits, no parity and one stop bit.</p>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (open = false)}>Cancel</Button>
    <Button type="submit" kind="main" disabled={!ready}>{yes}</Button>
  {/snippet}
</Dialog>
