<script lang="ts">
  // Sessions a firewall holds right now.
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { SessionState } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { bytes, count, plural, protocol } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Export from '../../parts/Export.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';

  // Conditions by the names the firewall gives them.
  const terms = [
    { id: 'source', name: 'Source', wide: true },
    { id: 'destination', name: 'Destination', wide: true },
    { id: 'destination-port', name: 'Port' },
    { id: 'application', name: 'Application' },
    { id: 'from', name: 'From zone' },
    { id: 'to', name: 'To zone' },
    { id: 'rule', name: 'Rule', wide: true },
    { id: 'source-user', name: 'User' },
  ] as const;
  // In the address they carry a prefix, since `source` already names the firewall.
  const read = () => Object.fromEntries(terms.map((t) => [t.id, router.values[`is.${t.id}`] ?? '']));
  let typed = $state<Record<string, string>>(read());

  const filter = $derived(
    terms.map((t): [string, string] => [t.id, router.values[`is.${t.id}`] ?? '']).filter(([, v]) => v),
  );
  // One condition is needed, or a busy firewall answers for a long time.
  const sessions = query('sessions.list', () =>
    device.firewall ? { source: device.firewall, filter } : null,
  );
  let sort = $state<Sort | null>({ id: 'bytes', down: true });

  const columns: Column<SessionState>[] = [
    { id: 'id', name: 'Session', width: 80, end: true, text: (s) => String(s.id), sort: (s) => s.id },
    { id: 'source', name: 'Source', width: 130, grow: 1, mono: true, text: (s) => s.source },
    {
      id: 'sourcePort',
      name: 'Source port',
      width: 85,
      end: true,
      text: (s) => String(s.sourcePort),
      sort: (s) => s.sourcePort,
      hidden: true,
    },
    { id: 'destination', name: 'Destination', width: 130, grow: 1, mono: true, text: (s) => s.destination },
    {
      id: 'port',
      name: 'Port',
      width: 60,
      end: true,
      text: (s) => String(s.destinationPort),
      sort: (s) => s.destinationPort,
    },
    { id: 'protocol', name: 'Protocol', width: 80, text: (s) => protocol(s.protocol) },
    { id: 'application', name: 'Application', width: 110, grow: 1, text: (s) => s.application },
    { id: 'from', name: 'From', width: 105, text: (s) => s.from },
    { id: 'to', name: 'To', width: 105, text: (s) => s.to },
    { id: 'rule', name: 'Rule', width: 150, grow: 2, text: (s) => s.rule },
    { id: 'state', name: 'State', width: 80, text: (s) => s.state },
    {
      id: 'bytes',
      name: 'Bytes',
      width: 80,
      end: true,
      text: (s) => bytes(s.bytes),
      exact: { text: (s) => s.bytes },
      sort: (s) => s.bytes,
    },
    { id: 'started', name: 'Started', width: 190, text: (s) => s.started, hidden: true },
    {
      id: 'nat',
      name: 'Translated source',
      width: 130,
      mono: true,
      text: (s) => s.translatedSource,
      hidden: true,
    },
    {
      id: 'natTo',
      name: 'Translated destination',
      width: 150,
      mono: true,
      text: (s) => s.translatedDestination,
      hidden: true,
    },
    { id: 'in', name: 'In through', width: 110, mono: true, text: (s) => s.ingress, hidden: true },
    { id: 'out', name: 'Out through', width: 110, mono: true, text: (s) => s.egress, hidden: true },
  ];

  const fields = (s: SessionState): [string, string][] => [
    ['source', s.source],
    ['source port', String(s.sourcePort)],
    ['destination', s.destination],
    ['destination port', String(s.destinationPort)],
    ['protocol', protocol(s.protocol)],
    ['application', s.application],
    ['from zone', s.from],
    ['to zone', s.to],
    ['rule', s.rule],
    ['state', s.state],
    ['bytes', bytes(s.bytes)],
    ['started', s.started],
    ['translated source', s.translatedSource ?? ''],
    ['translated destination', s.translatedDestination ?? ''],
    ['in through', s.ingress],
    ['out through', s.egress],
    ['session', String(s.id)],
  ];
  const total = $derived((sessions.data ?? []).reduce((a, s) => a + s.bytes, 0));
  /** As many as a firewall lists at a time, so there may be others. */
  const full = $derived((sessions.data?.length ?? 0) >= 1024);
  const named = $derived(
    terms.map((t) => [t.name.toLowerCase(), router.values[`is.${t.id}`]]).filter(([, v]) => v),
  );
</script>

<form
  class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2"
  onsubmit={(e) => {
    e.preventDefault();
    const next = Object.fromEntries(terms.map((t) => [`is.${t.id}`, typed[t.id]?.trim() || null]));
    if (terms.every((t) => (next[`is.${t.id}`] ?? '') === (router.values[`is.${t.id}`] ?? '')))
      sessions.refresh();
    else router.set(next);
  }}
>
  <DevicePicker single label="Firewall" bind:chosen={() => [device.firewall], ([id]) => device.choose(id)} />
  {#each terms as t (t.id)}
    <input
      class="field {'wide' in t ? 'w-32' : 'w-24'}"
      placeholder={t.name}
      aria-label={t.name}
      bind:value={typed[t.id]}
    />
  {/each}
  <Button type="submit" kind="main" icon={RefreshCw} busy={sessions.loading}>Read</Button>
  {#if filter.length}
    <Button
      onclick={() => {
        typed = {};
        router.set(Object.fromEntries(terms.map((t) => [`is.${t.id}`, null])));
      }}
    >
      No filter
    </Button>
  {/if}
  <span class="flex-1"></span>
  <Export
    name="{workspace.sourceName(device.firewall)}-sessions"
    subject={(data) => ({
      type: 'given',
      document: asDocument(
        'Sessions',
        narrowed(workspace.sourceName(device.firewall), '', ...named.map(([n, v]) => `${n} ${v}`)),
        workspace.fromLab(device.firewall),
        columns,
        sessions.data ?? [],
        {
          data,
          sort,
          missing: full && `A firewall lists ${count(1024)} sessions at a time, so there may be more.`,
        },
      ),
    })}
  />
</form>
{#if sessions.error}
  <div class="p-4"><FaultNote fault={sessions.error} retry={sessions.refresh} /></div>
{:else}
  <Table
    name="sessions"
    label="Sessions"
    rows={sessions.data ?? []}
    {columns}
    id={(s) => String(s.id)}
    bind:sort
    onselect={(s) =>
      inspector.show(
        {
          kind: 'record',
          title: `${s.source} → ${s.destination}`,
          subtitle: `Session ${s.id} on ${workspace.sourceName(device.firewall)}`,
          fields: fields(s),
          source: device.firewall,
        },
        true,
      )}
  >
    {#snippet empty()}
      <Empty
        title={sessions.loading ? 'Reading the session table' : 'No session'}
        text={sessions.loading ? undefined : 'Nothing like this goes through the firewall right now.'}
      />
    {/snippet}
  </Table>
  <div class="flex gap-3 border-t border-line px-4 py-1.5 text-xs text-soft">
    <span class="num">{plural(sessions.data?.length ?? 0, 'session')}</span>
    <span class="num">{bytes(total)}</span>
    {#if full}
      <span>A firewall lists {count(1024)} at a time. Name an address to see all of its sessions.</span>
    {/if}
  </div>
{/if}
