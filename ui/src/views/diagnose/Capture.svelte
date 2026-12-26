<script lang="ts">
  // One capture: what stands out, its conversations and its packets.
  import type { Kept } from '$lib/captures.svelte';
  import type { Conversation, Layer, PacketLine, Weight } from '$lib/contract';
  import { bytes, count, duration, firstOf, moment, plural, type Tone } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { windowed, type Column, type Sort } from '$lib/rows.svelte';
  import { trail } from '$lib/trail.svelte';
  import Remarks, { weightInk, weightRank } from '../../parts/Remarks.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Fold from '../../ui/Fold.svelte';
  import Meter from '../../ui/Meter.svelte';
  import Section from '../../ui/Section.svelte';
  import Table from '../../ui/Table.svelte';

  let { capture }: { capture: Kept } = $props();
  const s = $derived(capture.summary);

  type View = 'conversations' | 'packets' | 'shares';
  const view = $derived<View>(
    router.values.view === 'packets' || router.values.view === 'shares'
      ? router.values.view
      : 'conversations',
  );
  const tones: Record<Weight, Tone> = { note: 'plain', warning: 'warn', problem: 'bad' };

  const all = query('captures.conversations', () => capture.id);
  let find = $state('');
  let sort = $state<Sort | null>({ id: 'outcome', down: true });
  const end = (side: { address: string; port: number }) =>
    side.port
      ? `${side.address.includes(':') ? `[${side.address}]` : side.address}:${side.port}`
      : side.address;
  const conversations = $derived(
    (all.data ?? []).filter((c) =>
      `${c.protocol} ${end(c.client)} ${end(c.server)} ${c.about} ${c.outcome} #${c.id}`
        .toLowerCase()
        .includes(find.trim().toLowerCase()),
    ),
  );
  const ms = (n: number | null) => (n === null ? '' : `${n.toFixed(n < 10 ? 1 : 0)} ms`);
  const columns: Column<Conversation>[] = [
    { id: 'id', name: 'No.', width: 50, end: true, text: (c) => c.id },
    { id: 'outcome', name: 'Outcome', width: 190, text: (c) => c.outcome, sort: (c) => weightRank[c.weight] },
    { id: 'about', name: 'About', width: 210, grow: 2, text: (c) => c.about },
    { id: 'protocol', name: 'Protocol', width: 70, text: (c) => c.protocol },
    { id: 'client', name: 'Client', width: 160, grow: 1, mono: true, text: (c) => end(c.client) },
    { id: 'server', name: 'Server', width: 160, grow: 1, mono: true, text: (c) => end(c.server) },
    {
      id: 'handshake',
      name: 'To connect',
      width: 85,
      end: true,
      hint: 'From the first packet to its answer. This is the way there and back.',
      text: (c) => ms(c.handshake),
      sort: (c) => c.handshake,
    },
    {
      id: 'response',
      name: 'To answer',
      width: 80,
      end: true,
      hint: 'From the first request to the first answer. This includes the time the server needs.',
      text: (c) => ms(c.response),
      sort: (c) => c.response,
    },
    {
      id: 'packets',
      name: 'Packets',
      width: 70,
      end: true,
      text: (c) => c.client.packets + c.server.packets,
    },
    {
      id: 'bytes',
      name: 'Bytes',
      width: 80,
      end: true,
      text: (c) => bytes(c.client.bytes + c.server.bytes),
      sort: (c) => c.client.bytes + c.server.bytes,
    },
    {
      id: 'repeated',
      name: 'Sent again',
      width: 80,
      end: true,
      text: (c) => c.client.repeated + c.server.repeated || '',
    },
  ];

  let picked = $state<number | null>(null);
  const one = $derived(all.data?.find((c) => c.id === picked));
  const said = query('captures.stream', () =>
    one && ['tcp', 'udp'].includes(one.protocol) ? { id: capture.id, number: one.id } : null,
  );

  const filter = $derived(router.values.filter ?? '');
  let typed = $state('');
  $effect(() => {
    typed = filter;
  });
  const packets = windowed(
    'captures.packets',
    () => (view === 'packets' ? { id: capture.id, filter } : null),
    (p) => ({ total: p.total, rows: p.lines }),
  );
  const packetColumns: Column<PacketLine>[] = [
    { id: 'number', name: 'No.', width: 60, end: true, text: (p) => p.number },
    { id: 'time', name: 'Seconds', width: 90, end: true, text: (p) => p.time.toFixed(6) },
    { id: 'source', name: 'From', width: 160, grow: 1, mono: true, text: (p) => p.source },
    { id: 'target', name: 'To', width: 160, grow: 1, mono: true, text: (p) => p.target },
    { id: 'protocol', name: 'Protocol', width: 70, text: (p) => p.protocol },
    { id: 'length', name: 'Length', width: 65, end: true, text: (p) => p.length },
    { id: 'summary', name: 'What it says', width: 320, grow: 3, text: (p) => p.summary },
  ];
  let number = $state<number | null>(null);
  const packet = query('captures.packet', () =>
    view === 'packets' && number !== null ? { id: capture.id, number } : null,
  );
  let layer = $state.raw<Layer>();
  const rows = $derived.by(() => {
    const hex = packet.data?.bytes ?? '';
    const list = Array.from({ length: Math.min(hex.length / 2, 4096) }, (_, i) =>
      hex.slice(i * 2, i * 2 + 2),
    );
    return Array.from({ length: Math.ceil(list.length / 16) }, (_, r) => list.slice(r * 16, r * 16 + 16));
  });
  const letter = (hex: string) => {
    const n = parseInt(hex, 16);
    return n > 31 && n < 127 ? String.fromCharCode(n) : '.';
  };

  $effect(() => {
    const worst = s.remarks.filter((r) => r.weight !== 'note').map((r) => r.text);
    trail.add({
      kind: 'capture',
      title: `Capture ${capture.name}`,
      text: worst.length ? firstOf(worst, 3, ' ') : `${plural(s.packets, 'packet')}, nothing stands out`,
      path: 'diagnose/captures',
      lab: capture.lab,
    });
  });
</script>

<div class="border-b border-line px-4 py-2.5">
  <div class="num flex flex-wrap items-baseline gap-x-4 gap-y-1 text-sm text-soft">
    <span><span class="font-semibold text-ink">{count(s.packets)}</span> packets</span>
    <span>{bytes(s.bytes)}</span>
    <span>{duration((s.last - s.first) / 1e6)} from {moment(s.first / 1000)}</span>
    <span>{plural(s.conversations, 'conversation')}</span>
  </div>
  {#if s.remarks.length}
    <ul class="scroll m-0 mt-2 flex max-h-36 list-none flex-col gap-1 p-0 text-sm">
      <Remarks remarks={s.remarks} />
    </ul>
  {/if}
</div>
<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
  <Choice
    label="Show"
    value={view}
    onchange={(v) => router.set({ view: v === 'conversations' ? null : v })}
    options={[
      { value: 'conversations', name: 'Conversations' },
      { value: 'packets', name: 'Packets' },
      { value: 'shares', name: 'Who and what' },
    ]}
  />
  {#if view === 'conversations'}
    <input class="field w-64" placeholder="Find" aria-label="Find a conversation" bind:value={find} />
  {:else if view === 'packets'}
    <form
      class="flex min-w-60 flex-1 gap-2"
      onsubmit={(e) => {
        e.preventDefault();
        router.set({ filter: typed.trim() || null });
      }}
    >
      <input
        class="field max-w-xl font-mono text-xs"
        placeholder="10.10.0.0/16 443 !udp reset"
        aria-label="Filter for packets"
        spellcheck="false"
        bind:value={typed}
      />
      <Button type="submit">Filter</Button>
    </form>
    <span class="text-xs text-soft">{plural(packets.length, 'packet')}</span>
  {/if}
</div>

{#if view === 'conversations'}
  <div class="panes">
    <div class="flex min-h-60 min-w-0 flex-1 flex-col">
      {#if all.error}<div class="p-4"><FaultNote fault={all.error} retry={all.refresh} /></div>
      {:else}
        <Table
          name="conversations"
          label="Conversations"
          rows={conversations}
          {columns}
          id={(c) => String(c.id)}
          bind:sort
          cells={{ outcome }}
          selected={picked === null ? null : String(picked)}
          onselect={(c) => (picked = c.id)}
          onopen={(c) => router.set({ view: 'packets', filter: `#${c.id}` })}
        />
      {/if}
    </div>
    {#if one}
      <aside
        class="scroll max-h-96 shrink-0 border-t border-line @4xl:max-h-none @4xl:w-96 @4xl:border-t-0 @4xl:border-l"
        aria-label="Conversation {one.id}"
      >
        <Section title="Conversation {one.id}">
          {#snippet actions()}
            <Button small onclick={() => router.set({ view: 'packets', filter: `#${one.id}` })}>
              Its packets
            </Button>
          {/snippet}
          <div class="mb-2"><Badge tone={tones[one.weight]}>{one.outcome}</Badge></div>
          <Facts
            facts={[
              ['About', one.about],
              ['Client', end(one.client), true],
              ['Server', end(one.server), true],
              ['Translation', one.translated],
              ['Lasted', duration((one.last - one.first) / 1e6)],
              ['To connect', ms(one.handshake)],
              ['To answer', ms(one.response)],
            ]}
          />
          <table class="mt-3 w-full text-sm">
            <thead class="text-left text-xs text-soft">
              <tr>
                <th class="font-normal"></th><th class="text-right font-normal">Client</th><th
                  class="text-right font-normal"
                >
                  Server
                </th>
              </tr>
            </thead>
            <tbody class="num">
              {#each [['Packets', 'packets'], ['Bytes', 'bytes'], ['Content', 'payload'], ['Sent again', 'repeated'], ['Resets', 'resets'], ['Had no room', 'full']] as const as [name, key] (key)}
                <tr>
                  <td class="py-0.5 text-soft">{name}</td>
                  <td class="text-right">{count(one.client[key])}</td>
                  <td class="text-right">{count(one.server[key])}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </Section>
        {#if said.data?.length}
          <Section title="What was said" note="readable parts">
            {#each said.data as [byClient, words], i (i)}
              <div class="mb-1.5 border-l-2 pl-2 {byClient ? 'border-accent' : 'border-trail'}">
                <div class="text-2xs text-faint">{byClient ? 'Client' : 'Server'}</div>
                <pre
                  class="m-0 max-h-60 overflow-auto font-mono text-xs break-all whitespace-pre-wrap">{words}</pre>
              </div>
            {/each}
          </Section>
        {/if}
      </aside>
    {/if}
  </div>
{:else if view === 'packets'}
  {#if packets.error}<div class="p-4"><FaultNote fault={packets.error} /></div>{/if}
  <div class="flex min-h-52 flex-1 flex-col">
    <Table
      name="packets"
      label="Packets"
      rows={packets}
      columns={packetColumns}
      id={(p) => String(p.number)}
      height={24}
      cells={{ summary }}
      selected={number === null ? null : String(number)}
      onselect={(p) => ((number = p.number), (layer = undefined))}
    />
  </div>
  {#if packet.data}
    {const d = $derived(packet.data)}
    <div class="flex h-72 shrink-0 border-t border-edge" role="region" aria-label="Packet {d.number}">
      <div class="scroll min-w-0 flex-1 p-3">
        <div class="mb-2 text-sm"><span class="num font-semibold">Packet {d.number}</span> {d.summary}</div>
        {#if d.captured < d.length}
          <p class="mt-0 text-xs text-warn">Only {d.captured} of {d.length} bytes were written down.</p>
        {/if}
        {#each d.layers as l (l.start + l.name)}
          <Fold open class="mb-1.5" onhover={() => (layer = l)}>
            {#snippet line()}
              <span
                class="min-w-0 flex-1 truncate rounded-sm px-1 text-sm font-medium {layer === l
                  ? 'bg-accent-wash'
                  : ''}"
              >
                {l.name}
              </span>
            {/snippet}
            <div class="pl-5"><Facts names="11rem" facts={l.fields.map(([n, v]) => [n, v, true])} /></div>
          </Fold>
        {/each}
      </div>
      <pre
        class="m-0 hidden shrink-0 overflow-auto border-l border-line bg-canvas p-3 font-mono text-xs leading-5 @3xl:block"
        aria-label="Bytes">{#each rows as r, i (i)}<span class="text-faint"
            >{(i * 16).toString(16).padStart(4, '0')}  </span>{#each r as b, k (k)}{const at = $derived(
              i * 16 + k,
            )}<span class={layer && at >= layer.start && at < layer.end ? 'bg-accent-wash text-accent' : ''}
              >{b}{k === 7 ? '  ' : ' '}</span
            >{/each}{' '.repeat((16 - r.length) * 3)} <span class="text-soft">{r.map(letter).join('')}</span
          >{'\n'}{/each}</pre>
    </div>
  {/if}
{:else}
  <div class="scroll grid min-h-0 flex-1 content-start gap-6 p-4 @3xl:grid-cols-2">
    {#each [['Protocols', s.protocols], ['Addresses', s.talkers]] as const as [title, list] (title)}
      {const most = $derived(Math.max(1, ...list.map(([, n]) => n)))}
      <section>
        <h2 class="heading m-0 mb-2 text-sm">{title}</h2>
        {#each list as [name, n] (name)}
          <button
            type="button"
            class="grid w-full grid-cols-[11rem_1fr_5rem] items-center gap-3 rounded-md px-1 py-1 text-left text-sm hover:bg-hover"
            onclick={() =>
              router.set({ view: 'packets', filter: name.includes(' ') ? `"${name}"` : name.toLowerCase() })}
          >
            <span class="truncate {title === 'Addresses' ? 'font-mono text-xs' : ''}">{name}</span>
            <Meter share={n / most} label="{name}: {bytes(n)}" />
            <span class="num text-right text-xs text-soft">{bytes(n)}</span>
          </button>
        {/each}
      </section>
    {/each}
  </div>
{/if}

{#snippet outcome(c: Conversation)}
  {#if c.weight === 'note'}<span class="truncate" data-cut="">{c.outcome}</span>
  {:else}<Badge tone={tones[c.weight]}>{c.outcome}</Badge>{/if}
{/snippet}
{#snippet summary(p: PacketLine)}
  <span class="truncate {p.weight ? weightInk[p.weight] : ''}" data-cut="">{p.summary}</span>
  {#if p.repeated}<Badge tone="warn">sent again</Badge>{/if}
{/snippet}
