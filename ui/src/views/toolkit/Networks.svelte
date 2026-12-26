<script lang="ts">
  // Arithmetic with networks: what one is, how lists differ, how to divide one up.
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import type { Share } from '$lib/contract';
  import { count } from '$lib/format';
  import { parseNet } from '$lib/ip';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import List from './List.svelte';

  type View = 'look' | 'compare' | 'divide';
  const view = $derived<View>(
    router.values.view === 'compare' || router.values.view === 'divide' ? router.values.view : 'look',
  );

  // --------------------------------------------------------------- look up ---
  const network = $derived(router.values.net ?? '10.20.32.0/20');
  const info = query('tools.network', () => (view === 'look' && network.trim() ? network : null));
  const prefix = $derived(parseNet(info.data?.cidr ?? '')?.length ?? 0);
  const most = $derived(info.data?.cidr.includes(':') ? 128 : 32);
  let length = $state(0);
  const into = $derived(length > prefix && length <= most ? length : Math.min(most, prefix + 2));
  const parts = query('tools.split', () =>
    info.data && into > prefix && into - prefix <= 16 ? { network: info.data.cidr, length: into } : null,
  );

  // --------------------------------------------------------------- compare ---
  let first = $state('10.0.0.0/8\n192.168.10.0/24');
  let second = $state('10.20.0.0/16\n192.168.0.0/16');
  const sets = query('tools.compareSets', () => (view === 'compare' ? { first, second } : null));

  // ---------------------------------------------------------------- divide ---
  let whole = $state('10.40.0.0/20');
  let wanted = $state<{ name: string; hosts: number }[]>([
    { name: 'Users', hosts: 900 },
    { name: 'Servers', hosts: 120 },
    { name: 'Printers', hosts: 40 },
    { name: 'Transfer', hosts: 2 },
  ]);
  const plan = query('tools.planNetworks', () =>
    view === 'divide'
      ? { network: whole, wanted: wanted.filter((w) => w.hosts > 0).map((w) => [w.name, Number(w.hosts)]) }
      : null,
  );
  const table = (all: Share[]) =>
    ['name,network,usable,wanted', ...all.map((s) => `${s.name},${s.network},${s.usable},${s.hosts}`)].join(
      '\n',
    );
  /** What part of the whole a network takes, for the bar. */
  const part = (net: string) => {
    const [a, b] = [parseNet(whole), parseNet(net)];
    return a && b ? 2 ** (a.length - b.length) : 0;
  };
</script>

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
  <Choice
    label="Tool"
    value={view}
    onchange={(v) => router.set({ view: v === 'look' ? null : v })}
    options={[
      { value: 'look', name: 'Look up and split' },
      { value: 'compare', name: 'Compare lists' },
      { value: 'divide', name: 'Divide up' },
    ]}
  />
</div>

<div class="scroll min-h-0 flex-1 p-4">
  {#if view === 'look'}
    <div class="grid gap-6 @4xl:grid-cols-2">
      <div class="flex min-w-0 flex-col gap-4">
        <Field label="Address or network" hint="10.1.2.3/20, 10.1.2.3 255.255.240.0 or 2001:db8::/48">
          <input
            class="field font-mono"
            spellcheck="false"
            bind:value={() => network, (v) => router.set({ net: v })}
          />
        </Field>
        {#if info.error}<FaultNote fault={info.error} />
        {:else if info.data}
          {const n = $derived(info.data)}
          <Facts
            facts={[
              ['Network', n.cidr, true],
              ['Address', n.address === n.cidr ? '' : n.address, true],
              ['Netmask', n.netmask, true],
              ['Wildcard', n.wildcard, true],
              ['First host', n.firstHost, true],
              ['Last host', n.lastHost, true],
              ['Broadcast', n.broadcast, true],
              ['Addresses', n.addresses < 1e12 ? count(n.addresses) : n.addresses.toExponential(2)],
              ['Usable', n.usable < 1e12 ? count(n.usable) : ''],
              ['Kind', n.scope],
              ['Reverse zone', n.reverseZone, true],
            ]}
          />
          <div class="flex flex-wrap gap-2">
            {#each [['Previous', n.previous], ['Next', n.next], ['Twice as large', n.parent]] as const as [name, to] (name)}
              {#if to}
                <Button small hint={to} onclick={() => router.set({ net: to })}>{name}</Button>
              {/if}
            {/each}
            {#if workspace.on}
              <Button small onclick={() => router.go('network/addresses', { q: n.cidr })}>
                Where is it used?
              </Button>
            {/if}
          </div>
        {/if}
      </div>
      <div class="flex min-w-0 flex-col gap-3">
        {#if info.data && prefix < most}
          <label class="flex items-center gap-2 text-sm">
            Split into
            <select class="field w-auto" bind:value={() => into, (v) => (length = v)}>
              {#each { length: Math.min(16, most - prefix) }, i}
                <option value={prefix + i + 1}>{count(2 ** (i + 1))} networks of /{prefix + i + 1}</option>
              {/each}
            </select>
          </label>
          {#if parts.error}<FaultNote fault={parts.error} />
          {:else if parts.data}<List title="Networks of /{into}" list={parts.data} />{/if}
        {/if}
      </div>
    </div>
  {:else if view === 'compare'}
    <div class="grid gap-4 @3xl:grid-cols-2">
      <Field
        label="First list"
        hint="Addresses, networks and ranges in any form, one per line or separated by commas"
      >
        <textarea class="field h-40 resize-y font-mono text-xs" spellcheck="false" bind:value={first}
        ></textarea>
      </Field>
      <Field label="Second list">
        <textarea class="field h-40 resize-y font-mono text-xs" spellcheck="false" bind:value={second}
        ></textarea>
      </Field>
    </div>
    {#if sets.error}<div class="mt-4"><FaultNote fault={sets.error} /></div>
    {:else if sets.data}
      {const s = $derived(sets.data)}
      <p class="text mt-4 mb-3 text-sm">
        {#if !s.onlyFirst.length && !s.onlySecond.length}Both lists mean exactly the same addresses.
        {:else if !s.both.length}The lists have no address in common.
        {:else if !s.onlyFirst.length}The first list lies completely inside the second one.
        {:else if !s.onlySecond.length}The second list lies completely inside the first one.
        {:else}The lists overlap in part.{/if}
      </p>
      <div class="grid gap-4 @3xl:grid-cols-2 @6xl:grid-cols-3">
        <List title="In both" list={s.both} />
        <List title="Only in the first" list={s.onlyFirst} />
        <List title="Only in the second" list={s.onlySecond} />
        <List title="In either" list={s.either} />
        <List title="First, summarised" list={s.first} size={s.firstSize} />
        <List title="Second, summarised" list={s.second} size={s.secondSize} />
      </div>
    {/if}
  {:else}
    <div class="grid gap-6 @4xl:grid-cols-[minmax(20rem,1fr)_2fr]">
      <div class="flex flex-col gap-3">
        <Field label="Network to divide">
          <input class="field font-mono" spellcheck="false" bind:value={whole} />
        </Field>
        <div class="flex flex-col gap-1.5">
          <div class="label grid grid-cols-[1fr_6rem_1.75rem] gap-2"><span>For</span><span>Hosts</span></div>
          {#each wanted as w, i (i)}
            <div class="grid grid-cols-[1fr_6rem_1.75rem] gap-2">
              <input class="field" aria-label="Name" bind:value={w.name} />
              <input class="field num" type="number" min="1" aria-label="Hosts" bind:value={w.hosts} />
              <Button
                kind="quiet"
                small
                icon={X}
                hint="Leave out"
                onclick={() => (wanted = wanted.filter((_, k) => k !== i))}
              />
            </div>
          {/each}
          <div>
            <Button small icon={Plus} onclick={() => wanted.push({ name: '', hosts: 50 })}>One more</Button>
          </div>
        </div>
      </div>
      <div class="flex min-w-0 flex-col gap-4">
        {#if plan.error}<FaultNote fault={plan.error} />
        {:else if plan.data}
          {const shares = $derived(plan.data.shares)}
          <div class="flex h-7 overflow-hidden rounded-md border border-line bg-canvas" aria-hidden="true">
            {#each shares as s, i (i)}
              <span
                class="flex items-center overflow-hidden border-r border-canvas bg-accent-wash px-1.5 text-2xs whitespace-nowrap"
                style:width="{part(s.network) * 100}%"
              >
                {part(s.network) > 0.07 ? s.name : ''}
              </span>
            {/each}
          </div>
          <section class="card" aria-label="Plan">
            <div class="flex items-center gap-2 border-b border-line px-3 py-1.5">
              <h2 class="heading m-0 flex-1 text-sm">Plan</h2>
              <Copy text={() => table(shares)} name="As CSV" />
            </div>
            <table class="w-full text-sm">
              <thead class="text-left text-xs text-soft">
                <tr>
                  <th class="px-3 py-1.5 font-normal">For</th>
                  <th class="font-normal">Network</th>
                  <th class="text-right font-normal">Wanted</th>
                  <th class="px-3 text-right font-normal">Usable</th>
                </tr>
              </thead>
              <tbody>
                {#each shares as s, i (i)}
                  <tr class="border-t border-line">
                    <td class="px-3 py-1.5">{s.name}</td>
                    <td class="font-mono text-xs">{s.network}</td>
                    <td class="num text-right">{count(s.hosts)}</td>
                    <td class="num px-3 text-right">{count(s.usable)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </section>
          <List title="Still free" list={plan.data.free} none="Everything is given away" />
        {/if}
      </div>
    </div>
  {/if}
</div>
