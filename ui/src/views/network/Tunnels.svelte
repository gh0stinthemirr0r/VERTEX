<script lang="ts">
  // Site-to-site tunnels.
  import type { TunnelState } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { duration, plural } from '$lib/format';
  import { finder } from '$lib/ip';
  import { query } from '$lib/query.svelte';
  import { href } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DeviceBar from '../../parts/DeviceBar.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';

  const facts = query('device.facts', () =>
    device.firewall ? { source: device.firewall, parts: ['tunnels'] } : null,
  );
  let find = $state('');
  let sort = $state<Sort | null>({ id: 'state', down: false });
  const fits = $derived(finder(find));
  const rows = $derived(
    (facts.data?.tunnels ?? []).filter((t) =>
      fits(`${t.name} ${t.gateway} ${t.interface ?? ''} ${t.peer} ${t.state}`, [t.peer]),
    ),
  );
  const up = (t: TunnelState) => t.state === 'active';
  /** Algorithms that should not be used for anything new. */
  const weak = (t: TunnelState) => /des|md5|null/i.test(`${t.encryption ?? ''} ${t.hash ?? ''}`);
  const columns: Column<TunnelState>[] = [
    { id: 'name', name: 'Tunnel', width: 170, grow: 1, text: (t) => t.name },
    { id: 'state', name: 'State', width: 100, text: (t) => t.state, sort: (t) => (up(t) ? 1 : 0) },
    { id: 'peer', name: 'Peer', width: 150, grow: 1, mono: true, text: (t) => t.peer },
    { id: 'gateway', name: 'Gateway', width: 150, grow: 1, text: (t) => t.gateway },
    { id: 'interface', name: 'Interface', width: 110, mono: true, text: (t) => t.interface },
    {
      id: 'monitored',
      name: 'Monitor',
      width: 90,
      text: (t) => (t.monitored === null ? 'off' : t.monitored ? 'up' : 'down'),
      hint: 'Whether the firewall checks that something at the other end answers, and whether it does',
    },
    {
      id: 'encryption',
      name: 'Encryption',
      width: 190,
      text: (t) => [t.encryption, t.hash].filter(Boolean).join(', '),
    },
    {
      id: 'lifetime',
      name: 'Rekey in',
      width: 110,
      end: true,
      text: (t) => (t.lifetime ? duration(t.lifetime) : ''),
      exact: { name: 'Seconds until rekey', text: (t) => t.lifetime },
      sort: (t) => t.lifetime,
    },
  ];
  const down = $derived(rows.filter((t) => !up(t)));
</script>

<DeviceBar of={facts} at={facts.data?.at} bind:find placeholder="An address or a word">
  {#snippet actions()}
    <Export
      name="{workspace.sourceName(device.firewall)}-tunnels"
      subject={(data) => ({
        type: 'given',
        document: asDocument(
          'VPN tunnels',
          narrowed(workspace.sourceName(device.firewall), find),
          workspace.fromLab(device.firewall),
          columns,
          rows,
          { data, sort },
        ),
      })}
    />
  {/snippet}
</DeviceBar>
{#if facts.error}<div class="p-4"><FaultNote fault={facts.error} retry={facts.refresh} /></div>
{:else}
  {#if down.length}
    <p class="text m-0 border-b border-line px-4 py-2 text-sm">
      <span class="font-medium text-bad">{plural(down.length, 'tunnel is', 'tunnels are')} not up.</span>
      <a
        class="link"
        href={href('diagnose', {
          id: 'tunnel-down',
          source: device.firewall,
          'in.gateway': down[0]?.gateway ?? '',
          'in.tunnel': down[0]?.name ?? '',
        })}
      >
        Find out why, step by step
      </a>
    </p>
  {/if}
  <Table
    name="tunnels"
    label="Tunnels"
    {rows}
    {columns}
    id={(t) => t.name}
    bind:sort
    cells={{ state: status, encryption, monitored }}
  >
    {#snippet empty()}
      <Empty title={facts.loading ? 'Reading the tunnels' : 'This firewall has no tunnels'} />
    {/snippet}
  </Table>
{/if}

{#snippet status(t: TunnelState)}
  <Badge tone={up(t) ? 'good' : t.state === 'init' ? 'warn' : 'bad'}>{t.state}</Badge>
{/snippet}
{#snippet monitored(t: TunnelState)}
  {#if t.monitored === false}<Badge tone="bad">down</Badge>
  {:else}<span class={t.monitored ? '' : 'text-faint'}>{t.monitored ? 'up' : 'off'}</span>{/if}
{/snippet}
{#snippet encryption(t: TunnelState)}
  <span class="truncate">{[t.encryption, t.hash].filter(Boolean).join(', ')}</span>
  {#if weak(t)}<Badge tone="warn" hint="This algorithm is no longer considered safe">weak</Badge>{/if}
{/snippet}
