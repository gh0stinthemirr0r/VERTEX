<script lang="ts">
  // Listens for what firewalls send, for when nothing else collects it.
  import Radio from '@lucide/svelte/icons/radio';
  import type { SyslogMessage } from '$lib/contract';
  import { clock, count, plural, sentence } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { inShort } from '$lib/logs';
  import { action, query } from '$lib/query.svelte';
  import { onEvent } from '$lib/rpc';
  import type { Column } from '$lib/rows.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Section from '../../ui/Section.svelte';
  import Table from '../../ui/Table.svelte';

  const status = query('syslog.status', () => ({}));
  const start = action('syslog.start', { quiet: true });
  const stop = action('syslog.stop');
  const clear = action('syslog.clear');
  let address = $state('0.0.0.0:514');
  let search = $state('');
  let kind = $state('');
  let still = $state(false);

  const most = 2000;
  const messages = query('syslog.messages', () => (status.data ? { search, kind, limit: most } : null));
  // Many arrive at once, so they are read together.
  $effect(() => {
    let waiting: ReturnType<typeof setTimeout> | undefined;
    const off = onEvent('syslog', () => {
      waiting ??= setTimeout(() => {
        waiting = undefined;
        status.refresh();
        if (!still) messages.refresh();
      }, 700);
    });
    return () => {
      off();
      clearTimeout(waiting);
    };
  });

  const names = ['Emergency', 'Alert', 'Critical', 'Error', 'Warning', 'Notice', 'Information', 'Debug'];
  const tone = (s: number) => (s <= 3 ? 'bad' : s === 4 ? 'warn' : 'plain');
  const columns: Column<SyslogMessage>[] = [
    { id: 'at', name: 'Time', width: 80, text: (m) => clock(m.at), sort: (m) => m.at },
    {
      id: 'severity',
      name: 'Severity',
      width: 90,
      text: (m) => names[m.severity] ?? '',
      sort: (m) => m.severity,
    },
    { id: 'host', name: 'From', width: 130, text: (m) => m.host || m.from },
    { id: 'kind', name: 'Kind', width: 90, text: (m) => sentence(m.kind) },
    { id: 'text', name: 'Message', width: 300, grow: 1, text: (m) => inShort(m.kind, m.fields) || m.text },
    { id: 'raw', name: 'As it was sent', width: 400, mono: true, text: (m) => m.text, hidden: true },
  ];
</script>

{#if !status.data}
  <div class="scroll min-h-0 flex-1">
    <div class="mx-auto flex w-full max-w-2xl flex-col gap-4 p-6">
      <Empty
        icon={Radio}
        title="Receive syslog here"
        text="VERTEX listens on this computer and reads the logs that firewalls send, over UDP and TCP."
      />
      <form
        class="card flex flex-col gap-3 p-4"
        onsubmit={async (e) => {
          e.preventDefault();
          if (await start.run({ address: address.trim(), keep: 100_000 })) status.refresh();
        }}
      >
        <Field
          label="Listen on"
          hint="0.0.0.0 receives from the whole network, 127.0.0.1 only from this computer. The usual port is 514."
        >
          <input class="field w-56 font-mono" bind:value={address} spellcheck="false" />
        </Field>
        {#if start.error}<FaultNote fault={start.error} />{/if}
        <div><Button type="submit" kind="main" busy={start.busy}>Start listening</Button></div>
      </form>
      <p class="text m-0 text-sm text-soft">
        On the firewall, add this computer as a server under Device, Server Profiles, Syslog, and use that
        profile in a log forwarding profile and under Device, Log Settings.
      </p>
    </div>
  </div>
{:else}
  {const s = $derived(status.data)}
  <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
    <Badge tone="good" icon={Radio}>Listening on {s.address}</Badge>
    <input
      class="field w-64"
      placeholder="Find in messages"
      aria-label="Find in messages"
      bind:value={search}
    />
    <select class="field w-auto" aria-label="Kind" bind:value={kind}>
      <option value="">Every kind</option>
      {#each s.kinds as [name, n] (name)}
        <option value={name}>{sentence(name) || 'Other'} ({count(n)})</option>
      {/each}
    </select>
    <span class="flex-1"></span>
    <Button small pressed={still} onclick={() => (still = !still)}>{still ? 'Go on' : 'Hold still'}</Button>
    <Button
      small
      onclick={async () => {
        await clear.run({});
        status.refresh();
        messages.refresh();
      }}
    >
      Clear
    </Button>
    <Export name="syslog" small subject={() => ({ type: 'syslog', search, kind })} />
    <Button
      small
      busy={stop.busy}
      onclick={async () => {
        await stop.run({});
        status.refresh();
      }}
    >
      Stop
    </Button>
  </div>
  <div class="flex min-h-0 flex-1">
    <div class="flex min-w-0 flex-1 flex-col">
      <Table
        name="syslog"
        label="Syslog messages"
        rows={messages.data ?? []}
        {columns}
        id={(m) => String(m.number)}
        cells={{ severity }}
        onselect={(m) =>
          inspector.show(
            {
              kind: 'record',
              title: `${sentence(m.kind || 'message')} from ${m.host || m.from}`,
              subtitle: `${clock(m.at)}, ${names[m.severity] ?? ''}`,
              fields: m.fields.length ? m.fields : [['message', m.text]],
            },
            true,
          )}
      >
        {#snippet empty()}
          {#if s.received && (search || kind)}<Empty title="No message fits" />
          {:else}<Empty
              title="Nothing has arrived"
              text="Messages appear here as soon as a firewall sends one."
            />{/if}
        {/snippet}
      </Table>
      {#if (messages.data?.length ?? 0) >= most}
        <div class="border-t border-line px-4 py-1.5 text-xs text-soft">
          These are the newest {count(most)} that fit. A file for Excel, CSV or JSON has all of them.
        </div>
      {/if}
    </div>
    <aside class="scroll hidden w-64 shrink-0 border-l border-line @4xl:block" aria-label="Senders">
      <Section title="Senders" note={s.senders.length}>
        {#each s.senders as [from, n] (from)}
          <div class="flex justify-between gap-2 border-b border-line py-1 text-sm last:border-b-0">
            <span class="truncate font-mono text-xs">{from}</span><span class="num text-soft">
              {count(n)}
            </span>
          </div>
        {:else}<p class="m-0 text-sm text-soft">Nobody yet.</p>{/each}
      </Section>
      <p class="px-3 text-xs text-faint">
        {plural(s.received, 'message')} received, the newest {count(s.kept)} are kept.
      </p>
    </aside>
  </div>
{/if}

{#snippet severity(m: SyslogMessage)}
  <Badge tone={tone(m.severity)}>{names[m.severity] ?? m.severity}</Badge>
{/snippet}
