<script lang="ts">
  // From this computer: does something answer, which way, and on which ports?
  import type { Hop, OpenPort } from '$lib/contract';
  import { count, plural } from '$lib/format';
  import { action } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import type { Column } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Progress from '../../ui/Progress.svelte';
  import Table from '../../ui/Table.svelte';
  import { tip } from '../../ui/tip.svelte';

  type View = 'ping' | 'route' | 'ports' | 'wake';
  const view = $derived<View>(
    (['route', 'ports', 'wake'] as const).find((v) => v === router.values.view) ?? 'ping',
  );
  let host = $state(router.values.host ?? '');
  let port = $state(router.values.port ?? '');
  let times = $state(20);
  let ports = $state('');
  let patience = $state(800);
  let mac = $state('');
  let broadcast = $state('');

  const ping = action('tools.ping', { quiet: true });
  const route = action('tools.route', { quiet: true });
  const scan = action('tools.scan', { quiet: true });
  const wake = action('tools.wake');

  function go(e: Event) {
    e.preventDefault();
    const h = host.trim();
    if (view === 'wake') {
      void wake.run({ mac: mac.trim(), broadcast: broadcast.trim() }).then((done) => {
        if (done) toast.good(`Sent to ${mac.trim()}. Whether it wakes up is not reported.`);
      });
      return;
    }
    if (!h) return;
    router.set({ host: h, port: view === 'ping' && port ? port : null });
    if (view === 'ping') void ping.run({ host: h, count: times, ...(port ? { port: Number(port) } : {}) });
    else if (view === 'route') void route.run(h);
    else void scan.run({ hosts: h, ports, timeoutMs: patience });
  }
  const running = $derived(
    view === 'ping' ? ping : view === 'route' ? route : view === 'ports' ? scan : wake,
  );

  const going = $derived(
    view === 'ping' ? { done: ping.items.length, total: times, note: '' } : running.progress,
  );

  const slowest = $derived(Math.max(1, ...ping.items.map((r) => r.milliseconds ?? 0)));
  const ms = (n: number | null | undefined) =>
    n === null || n === undefined ? '' : `${n.toFixed(n < 10 ? 1 : 0)} ms`;

  const open = $derived(scan.result?.open ?? scan.items);
  const columns: Column<OpenPort>[] = [
    { id: 'address', name: 'Address', width: 150, mono: true, text: (p) => p.address },
    { id: 'port', name: 'Port', width: 70, end: true, text: (p) => String(p.port), sort: (p) => p.port },
    { id: 'service', name: 'Usual service', width: 140, text: (p) => p.service },
    {
      id: 'time',
      name: 'Answered in',
      width: 100,
      end: true,
      text: (p) => ms(p.milliseconds),
      sort: (p) => p.milliseconds,
    },
    { id: 'greeting', name: 'What it says', width: 300, grow: 3, mono: true, text: (p) => p.greeting },
  ];
  const loss = (h: Hop) =>
    h.milliseconds.filter((m) => m === null).length / Math.max(1, h.milliseconds.length);
</script>

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
  <Choice
    label="Tool"
    value={view}
    onchange={(v) => router.set({ view: v === 'ping' ? null : v })}
    options={[
      { value: 'ping', name: 'Ping' },
      { value: 'route', name: 'Route' },
      { value: 'ports', name: 'Open ports' },
      { value: 'wake', name: 'Wake up' },
    ]}
  />
</div>

<form class="flex flex-wrap items-end gap-3 border-b border-line px-4 py-3" onsubmit={go}>
  {#if view === 'wake'}
    <Field label="Hardware address">
      <input class="field w-48 font-mono" placeholder="00:1b:17:aa:bb:cc" bind:value={mac} />
    </Field>
    <Field label="Broadcast address">
      <input class="field w-44 font-mono" placeholder="255.255.255.255" bind:value={broadcast} />
    </Field>
  {:else}
    <Field label={view === 'ports' ? 'Hosts, networks or ranges' : 'Host'} class="min-w-56 flex-1">
      <input
        class="field font-mono"
        placeholder={view === 'ports' ? '10.20.10.0/28, web.example.com' : '10.20.10.5'}
        spellcheck="false"
        bind:value={host}
      />
    </Field>
  {/if}
  {#if view === 'ping'}
    <Field label="TCP port">
      <input class="field w-24" placeholder="ICMP" inputmode="numeric" bind:value={port} />
    </Field>
    <Field label="Times">
      <input class="field num w-20" type="number" min="1" max="1000" bind:value={times} />
    </Field>
  {:else if view === 'ports'}
    <Field label="Ports" class="min-w-40 flex-1">
      <input class="field font-mono" placeholder="the common ones" bind:value={ports} />
    </Field>
    <Field label="Wait for">
      <select class="field w-28" bind:value={patience}>
        <option value={300}>0.3 s</option>
        <option value={800}>0.8 s</option>
        <option value={2000}>2 s</option>
      </select>
    </Field>
  {/if}
  <Button
    type="submit"
    kind="main"
    busy={running.busy}
    disabled={view === 'wake' ? !mac.trim() : !host.trim()}
  >
    {view === 'ports' ? 'Look' : view === 'wake' ? 'Send' : 'Start'}
  </Button>
</form>

{#if running.error}<div class="p-4"><FaultNote fault={running.error} /></div>{/if}
{#if running.busy}<div class="px-4 pt-3"><Progress of={going} stop={running.stop} /></div>{/if}

{#if view === 'ping'}
  {#if ping.items.length || ping.result}
    <div class="scroll min-h-0 flex-1 p-4">
      {#if ping.result}
        {const r = $derived(ping.result)}
        <div class="mb-4 flex flex-wrap gap-x-8 gap-y-2">
          {#each [['Lost', `${r.loss.toFixed(r.loss % 1 ? 1 : 0)}%`], ['Fastest', ms(r.fastest)], ['Median', ms(r.median)], ['Slowest', ms(r.slowest)], ['Jitter', ms(r.jitter)]] as const as [name, value] (name)}
            <div>
              <div class="text-xs text-soft">{name}</div>
              <div class="num text-lg font-semibold {name === 'Lost' && r.loss > 0 ? 'text-warn' : ''}">
                {value || '–'}
              </div>
            </div>
          {/each}
          <div>
            <div class="text-xs text-soft">Answered</div>
            <div class="num text-lg font-semibold">{r.received} of {r.sent}</div>
          </div>
        </div>
      {/if}
      <div
        class="flex h-28 items-end gap-0.5 border-b border-line"
        role="img"
        aria-label="{ping.items.length} replies, the slowest took {ms(slowest)}"
      >
        {#each ping.items as r (r.number)}
          <span
            class="max-w-6 min-w-0.5 flex-1 rounded-t-sm {r.milliseconds === null ? 'bg-bad' : 'bg-accent'}"
            style:height="{r.milliseconds === null ? 100 : Math.max(3, (r.milliseconds / slowest) * 100)}%"
            style:opacity={r.milliseconds === null ? 0.35 : 1}
            {@attach tip(
              `${r.number}: ${r.milliseconds === null ? r.note || 'no answer' : ms(r.milliseconds)}`,
            )}
          ></span>
        {/each}
      </div>
      <p class="mt-2 text-xs text-soft">
        One bar for each try, up to {ms(slowest)}. A pale red one got no answer.
        {#if ping.items.at(-1)?.note}The last one: {ping.items.at(-1)?.note}{/if}
      </p>
    </div>
  {:else if !ping.busy}
    <Empty
      title="Does it answer?"
      text="With a port, connections are timed. That also works where a firewall drops echo requests."
    />
  {/if}
{:else if view === 'route'}
  {#if route.items.length}
    <div class="scroll min-h-0 flex-1 px-4 py-2">
      <table class="w-full max-w-4xl text-sm">
        <thead class="text-left text-xs text-soft">
          <tr>
            <th class="w-10 py-1.5 font-normal">Hop</th>
            <th class="font-normal">Address</th>
            <th class="font-normal">Name</th>
            <th class="text-right font-normal">Tries</th>
          </tr>
        </thead>
        <tbody>
          {#each route.items as h (h.number)}
            <tr class="border-t border-line">
              <td class="num py-1.5 text-faint">{h.number}</td>
              <td class="font-mono text-xs">{h.address ?? 'no answer'}</td>
              <td>
                <span class="flex items-center gap-2">
                  {h.name ?? ''}{#if h.target}<Badge tone="good">there</Badge>{/if}
                </span>
              </td>
              <td class="num text-right {loss(h) > 0 && loss(h) < 1 ? 'text-warn' : ''}">
                <span class="inline-flex gap-4">
                  {#each h.milliseconds as m, i (i)}<span class="w-14">
                      {m === null ? '*' : ms(m)}
                    </span>{/each}
                </span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if route.result && !route.result.at(-1)?.target}
        <p class="text mt-3 text-sm text-soft">
          The last hop is not the target. Something after it does not answer, or drops the packets.
        </p>
      {/if}
    </div>
  {:else if !route.busy}
    <Empty
      title="Which way does it go?"
      text="Every router on the way is asked. The way back can be another one."
    />
  {/if}
{:else if view === 'ports'}
  {#if scan.items.length || scan.result}
    {#if scan.result}
      <p class="text m-0 border-b border-line px-4 py-2 text-sm">
        {plural(scan.result.open.length, 'open port')} on {plural(scan.result.hosts, 'host')}.
        {count(scan.result.closed)} refused, {count(scan.result.silent)} silent, as behind a firewall that drops.
        It took
        {scan.result.seconds.toFixed(1)} s.
      </p>
    {/if}
    <Table name="ports" label="Open ports" rows={open} {columns} id={(p) => `${p.address}:${p.port}`} />
  {:else if !scan.busy}
    <Empty
      title="Which ports are open?"
      text="Connections are opened and closed again, nothing else. Only look at networks you are responsible for. It is written into the activity log."
    />
  {/if}
{:else}
  <Empty
    title="Wake up a computer"
    text="Sends a magic packet. It only reaches computers in networks that a broadcast from here gets to."
  />
{/if}
