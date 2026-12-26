<script lang="ts">
  // What a device says about itself over SNMP, to check a monitoring system.
  import type { Digest, Privacy, SnmpInterface, SnmpTarget, SnmpValue } from '$lib/contract';
  import { bitrate, bytes, count, plural } from '$lib/format';
  import { action } from '$lib/query.svelte';
  import type { Column } from '$lib/rows.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Progress from '../../ui/Progress.svelte';
  import Table from '../../ui/Table.svelte';

  let host = $state('');
  let version = $state<'3' | '2c' | '1'>('3');
  let community = $state('');
  let user = $state('');
  let digest = $state<Digest>('sha256');
  let password = $state('');
  let privacy = $state<Privacy>('aes128');
  let privacyPassword = $state('');
  let root = $state('');
  let view = $state<'overview' | 'values'>('overview');

  const target = $derived.by((): SnmpTarget => {
    const [name = '', port] = host.trim().split(/:(?=\d+$)/);
    const secure = version === '3';
    return {
      host: name,
      port: Number(port ?? 0),
      version1: version === '1',
      community: secure ? '' : community || 'public',
      user: secure ? user.trim() : '',
      digest: secure ? digest : 'none',
      password: secure ? password : '',
      privacy: secure ? privacy : 'none',
      privacyPassword: secure ? privacyPassword : '',
    };
  });
  const overview = action('tools.snmpOverview', { quiet: true });
  const walk = action('tools.snmpWalk', { quiet: true });
  const running = $derived(view === 'overview' ? overview : walk);
  const ready = $derived(host.trim() && (version !== '3' || user.trim()));

  function ask(e: Event) {
    e.preventDefault();
    if (view === 'overview') void overview.run(target);
    else void walk.run({ target, root: root.trim() });
  }

  /** Branches that a firewall answers. */
  const branches = [
    ['1.3.6.1.2.1.1', 'System'],
    ['1.3.6.1.2.1.31.1.1', 'Interfaces, large counters'],
    ['1.3.6.1.2.1.25', 'Host resources, such as processors'],
    ['1.3.6.1.4.1.25461.2.1.2.1', 'Palo Alto Networks: system'],
    ['1.3.6.1.4.1.25461.2.1.2.3', 'Palo Alto Networks: sessions'],
    ['1.3.6.1.4.1.25461.2.1.2.5', 'Palo Alto Networks: GlobalProtect'],
  ] as const;

  const interfaces: Column<SnmpInterface>[] = [
    {
      id: 'name',
      name: 'Interface',
      width: 150,
      grow: 1,
      mono: true,
      text: (i) => i.name || String(i.index),
    },
    { id: 'link', name: 'Link', width: 90, text: (i) => (i.up ? 'up' : i.enabled ? 'down' : 'disabled') },
    {
      id: 'speed',
      name: 'Speed',
      width: 90,
      end: true,
      text: (i) => bitrate(i.megabits * 1000),
      sort: (i) => i.megabits,
    },
    { id: 'mtu', name: 'MTU', width: 70, end: true, text: (i) => String(i.mtu) },
    {
      id: 'in',
      name: 'Received',
      width: 100,
      end: true,
      text: (i) => bytes(Number(i.bytesIn)),
      sort: (i) => Number(i.bytesIn),
    },
    {
      id: 'out',
      name: 'Sent',
      width: 100,
      end: true,
      text: (i) => bytes(Number(i.bytesOut)),
      sort: (i) => Number(i.bytesOut),
    },
    {
      id: 'errors',
      name: 'Errors',
      width: 80,
      end: true,
      text: (i) => count(Number(i.errors)),
      sort: (i) => Number(i.errors),
    },
    {
      id: 'discards',
      name: 'Discards',
      width: 90,
      end: true,
      text: (i) => count(Number(i.discards)),
      sort: (i) => Number(i.discards),
    },
    { id: 'description', name: 'Description', width: 200, grow: 2, text: (i) => i.description },
  ];
  const values: Column<SnmpValue>[] = [
    { id: 'name', name: 'Name', width: 220, grow: 1, text: (v) => v.name },
    { id: 'oid', name: 'OID', width: 260, grow: 1, mono: true, text: (v) => v.oid },
    { id: 'kind', name: 'Type', width: 110, text: (v) => v.kind },
    { id: 'value', name: 'Value', width: 300, grow: 2, mono: true, text: (v) => v.value },
  ];
</script>

<form class="flex flex-wrap items-end gap-3 border-b border-line px-4 py-3" onsubmit={ask}>
  <Field label="Device" class="min-w-44 flex-1">
    <input
      class="field font-mono"
      placeholder="10.0.0.1 or 10.0.0.1:161"
      spellcheck="false"
      bind:value={host}
    />
  </Field>
  <Field label="Version">
    <select class="field w-20" bind:value={version}>
      <option value="3">3</option>
      <option value="2c">2c</option>
      <option value="1">1</option>
    </select>
  </Field>
  {#if version === '3'}
    <Field label="User"><input class="field w-32" autocomplete="off" bind:value={user} /></Field>
    <Field label="Authentication" group>
      <span class="flex gap-1">
        <select class="field w-24" aria-label="Authentication method" bind:value={digest}>
          <option value="none">none</option>
          <option value="md5">MD5</option>
          <option value="sha1">SHA-1</option>
          <option value="sha256">SHA-256</option>
          <option value="sha384">SHA-384</option>
          <option value="sha512">SHA-512</option>
        </select>
        <input
          class="field w-32"
          type="password"
          autocomplete="off"
          aria-label="Authentication password"
          disabled={digest === 'none'}
          bind:value={password}
        />
      </span>
    </Field>
    <Field label="Encryption" group>
      <span class="flex gap-1">
        <select class="field w-24" aria-label="Encryption method" bind:value={privacy}>
          <option value="none">none</option>
          <option value="des">DES</option>
          <option value="aes128">AES-128</option>
          <option value="aes192">AES-192</option>
          <option value="aes256">AES-256</option>
        </select>
        <input
          class="field w-32"
          type="password"
          autocomplete="off"
          aria-label="Encryption password"
          disabled={privacy === 'none'}
          bind:value={privacyPassword}
        />
      </span>
    </Field>
  {:else}
    <Field label="Community">
      <input
        class="field w-40"
        type="password"
        autocomplete="off"
        placeholder="public"
        bind:value={community}
      />
    </Field>
  {/if}
  <Button type="submit" kind="main" busy={running.busy} disabled={!ready}>Ask</Button>
</form>

<div class="flex flex-wrap items-center gap-3 border-b border-line px-4 py-2">
  <Choice
    label="View"
    bind:value={view}
    options={[
      { value: 'overview', name: 'Overview' },
      { value: 'values', name: 'Single values' },
    ]}
  />
  {#if view === 'values'}
    <input
      class="field max-w-96 font-mono"
      placeholder="Everything below 1.3.6.1"
      aria-label="Branch to read"
      list="snmp-branches"
      spellcheck="false"
      bind:value={root}
    />
    <datalist id="snmp-branches">
      {#each branches as [oid, about] (oid)}<option value={oid}>{about}</option>{/each}
    </datalist>
    {#if walk.result}
      <span class="num text-sm text-soft">
        {plural(walk.result.values.length, 'value')}{walk.result.cut ? ', and there are more' : ''}
      </span>
    {/if}
  {/if}
</div>

{#if running.busy}<div class="px-4 pt-3"><Progress of={running.progress} stop={running.stop} /></div>{/if}
{#if running.error}<div class="p-4"><FaultNote fault={running.error} /></div>
{:else if view === 'overview' && overview.result}
  {const o = $derived(overview.result)}
  <div class="grid gap-6 border-b border-line p-4 @3xl:grid-cols-2">
    <Facts
      facts={[
        ['Name', o.name],
        ['Description', o.description],
        ['Location', o.location],
        ['Contact', o.contact],
        ['Up for', o.uptime],
      ]}
    />
    {#if o.firewall.length}<Facts
        names="11rem"
        facts={o.firewall.map(([name, value]) => [name, value])}
      />{/if}
  </div>
  <Table
    name="snmp-interfaces"
    label="Interfaces"
    rows={o.interfaces}
    columns={interfaces}
    id={(i) => String(i.index)}
    cells={{ link }}
  />
{:else if view === 'values' && walk.result}
  <Table name="snmp-values" label="Values" rows={walk.result.values} columns={values} id={(v) => v.oid} />
{:else if !running.busy}
  <Empty
    title="Ask over SNMP"
    text="Shows what a monitoring system would get, with the same version, user and passwords. Nothing of it is stored."
  />
{/if}

{#snippet link(i: SnmpInterface)}
  <Badge tone={i.up ? 'good' : i.enabled ? 'bad' : 'plain'}>
    {i.up ? 'up' : i.enabled ? 'down' : 'disabled'}
  </Badge>
{/snippet}
