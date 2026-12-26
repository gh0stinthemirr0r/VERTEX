<script lang="ts">
  // Logs as the firewall keeps them, in its own filter language. An entry
  // offers its values as further conditions.
  import FileSearch from '@lucide/svelte/icons/file-search';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { LogEntry, LogKind } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { bytes, count, plural } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { both, condition, field, inShort, logField, logKinds, useful } from '$lib/logs';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Export from '../../parts/Export.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Table from '../../ui/Table.svelte';

  const kind = $derived((router.values.kind as LogKind | undefined) ?? 'traffic');
  const filter = $derived(router.values.filter ?? '');
  let typed = $state('');
  $effect(() => {
    typed = filter;
  });
  let limit = $state(200);
  $effect(() => {
    void [kind, filter, device.id];
    limit = 200;
  });

  const page = query('logs.query', () =>
    device.id ? { source: device.id, query: { kind, filter, limit, skip: 0 } } : null,
  );

  // The newest entries, again and again.
  let follow = $state(false);
  $effect(() => {
    if (!follow) return;
    const again = setInterval(() => {
      if (!page.loading) page.refresh();
    }, 5000);
    return () => clearInterval(again);
  });

  interface Row {
    id: string;
    entry: LogEntry;
  }
  const rows = $derived<Row[]>(
    (page.data?.entries ?? []).map((entry, i) => ({
      id: `${field(entry, 'seqno') || i} ${field(entry, 'sessionid')} ${field(entry, 'receive_time')}`,
      entry,
    })),
  );
  const columns = $derived.by<Column<Row>[]>(() => {
    const first = page.data?.columns ?? [];
    const rest = new Set((page.data?.entries ?? []).slice(0, 100).flatMap((e) => e.map(([k]) => k)));
    for (const c of first) rest.delete(c);
    const wide = /^(opaque|misc|threatid|rule|path|cmd|eventid)$/;
    const number = /^(bytes|packets|elapsed|sessionid|.?.?.?port|repeatcnt)/;
    const address = /^(src|dst|natsrc|natdst|ip|public_ip)$/;
    const make = (name: string, hidden: boolean): Column<Row> => ({
      id: name,
      name: logField(name),
      width:
        name === 'receive_time'
          ? 152
          : wide.test(name)
            ? 180
            : number.test(name)
              ? 70
              : address.test(name)
                ? 128
                : 105,
      grow: wide.test(name) ? 2 : /^(src|dst|srcuser|app)$/.test(name) ? 1 : undefined,
      end: number.test(name),
      mono: address.test(name),
      text: (r) => {
        const v = field(r.entry, name);
        return name.startsWith('bytes') && v ? bytes(Number(v)) : v;
      },
      exact: { text: (r) => field(r.entry, name) },
      hidden,
    });
    return [...first.map((n) => make(n, false)), ...[...rest].map((n) => make(n, true))];
  });

  let selected = $state<Row | null>(null);
  let sort = $state<Sort | null>(null);
  let not = $state(false);
  const offers = $derived(
    useful
      .map((name) => [name, selected ? field(selected.entry, name) : ''] as const)
      .filter(([, v]) => v && v !== '0'),
  );

  const set = (next: string) => router.set({ filter: next.trim() || null });
  function open(r: Row) {
    selected = r;
    const at = field(r.entry, 'receive_time');
    const title =
      field(r.entry, 'src') && field(r.entry, 'dst')
        ? `${field(r.entry, 'src')} → ${field(r.entry, 'dst')}`
        : inShort(kind, r.entry) || logKinds[kind];
    inspector.show(
      {
        kind: 'record',
        title,
        subtitle: `${logKinds[kind]}, ${at}, ${workspace.sourceName(device.id)}`,
        fields: r.entry,
        source: device.id,
      },
      true,
    );
  }
  const bad = /^(deny|drop|reset-client|reset-server|reset-both|block|block-url|sinkhole|failure)/;
</script>

<form
  class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2"
  onsubmit={(e) => {
    e.preventDefault();
    if (typed.trim() === filter) page.refresh();
    else set(typed);
  }}
>
  <DevicePicker
    single
    label="Device"
    of={workspace.devices}
    bind:chosen={() => [device.id], ([id]) => device.choose(id)}
  />
  <select
    class="field w-auto"
    aria-label="Log"
    value={kind}
    onchange={(e) => router.set({ kind: e.currentTarget.value, filter: null })}
  >
    {#each Object.entries(logKinds) as [id, name] (id)}<option value={id}>{name}</option>{/each}
  </select>
  <input
    class="field min-w-60 flex-1 font-mono text-xs"
    placeholder="( addr.src in 10.1.1.0/24 ) and ( action neq allow )"
    aria-label="Filter in the firewall's language"
    spellcheck="false"
    bind:value={typed}
  />
  <Button type="submit" kind="main" icon={RefreshCw} busy={page.loading && !follow}>Read</Button>
  <Switch checked={follow} onchange={(on) => (follow = on)}>Follow</Switch>
  <Export
    name="{workspace.sourceName(device.id)}-{kind}-log"
    subject={(data) => ({
      type: 'given',
      document: asDocument(
        `${logKinds[kind]} log`,
        narrowed(workspace.sourceName(device.id), '', filter),
        workspace.fromLab(device.id),
        columns,
        rows,
        {
          data,
          sort,
          missing:
            page.data?.more &&
            `These are the newest ${plural(rows.length, 'entry', 'entries')} that fit. The log has more of them.`,
        },
      ),
    })}
  />
</form>
{#if offers.length}
  <div class="flex flex-wrap items-center gap-1.5 border-b border-line px-4 py-1.5 text-xs">
    <Choice
      label="Use values of the chosen entry"
      value={not ? 'not' : 'only'}
      options={[
        { value: 'only', name: 'Only' },
        { value: 'not', name: 'Without' },
      ]}
      onchange={(v) => (not = v === 'not')}
    />
    {#each offers as [name, value] (name)}
      <button
        type="button"
        class="rounded-md border border-line px-1.5 py-0.5 hover:bg-raised"
        onclick={() => set(both(filter, condition(name, value, not)))}
      >
        <span class="text-faint">{logField(name)}</span> <span class="font-mono">{value}</span>
      </button>
    {/each}
    {#if filter}<button type="button" class="link" onclick={() => set('')}>No filter</button>{/if}
  </div>
{/if}
{#if page.error}
  <div class="p-4"><FaultNote fault={page.error} retry={page.refresh} /></div>
{:else}
  <Table
    name="log-{kind}"
    label="{logKinds[kind]} log"
    {rows}
    {columns}
    id={(r) => r.id}
    bind:sort
    selected={selected?.id}
    onselect={open}
    cells={{ action }}
  >
    {#snippet empty()}
      {#if page.loading}<Empty title="The device is searching its log" />
      {:else}<Empty
          icon={FileSearch}
          title="No entry"
          text={filter ? 'Nothing in this log matches the filter.' : 'This log is empty.'}
        />{/if}
    {/snippet}
  </Table>
  <div class="flex items-center gap-3 border-t border-line px-4 py-1.5 text-xs text-soft">
    <span class="num">{count(rows.length)} newest</span>
    {#if page.data?.more && limit < 5000}
      <button type="button" class="link" onclick={() => (limit = Math.min(5000, limit * 5))}>
        Read more
      </button>
    {:else if page.data?.more}
      <span>There are more. A narrower filter, such as one for a time, shows them.</span>
    {/if}
    {#if page.loading}<span>Reading…</span>{/if}
  </div>
{/if}

{#snippet action(r: Row)}
  {const v = $derived(field(r.entry, 'action'))}
  <span class="text-xs font-medium {bad.test(v) ? 'text-bad' : v === 'alert' ? 'text-warn' : 'text-good'}">
    {v}
  </span>
{/snippet}
