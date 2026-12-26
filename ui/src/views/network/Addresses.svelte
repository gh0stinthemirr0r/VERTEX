<script lang="ts">
  // Every network that interfaces, routes, objects or an imported list know,
  // one inside the other, and where they collide.
  import FileUp from '@lucide/svelte/icons/file-up';
  import type { KnownNetwork } from '$lib/contract';
  import { count, plural } from '$lib/format';
  import { contains, finder, parseNet } from '$lib/ip';
  import { fileName, pickFiles } from '$lib/platform';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Section from '../../ui/Section.svelte';
  import Table from '../../ui/Table.svelte';

  const sources = $derived(workspace.sources.filter((s) => !s.parent && s.snapshot).map((s) => s.id));
  const plan = query('network.plan', () => (sources.length ? sources : null));
  const find = $derived(router.values.q ?? '');
  const fits = $derived(finder(find));
  let kind = $state<'all' | 'used' | 'trouble' | 'unused'>('all');
  const only = {
    all: '',
    used: 'only connected ones',
    trouble: 'only with remarks',
    unused: 'only planned ones that are not in use',
  };

  const all = $derived(plan.data?.networks ?? []);
  const used = (n: KnownNetwork) => n.interfaces.length > 0;
  const kinds = $derived({
    all: all.length,
    used: all.filter(used).length,
    trouble: all.filter((n) => n.remarks.length).length,
    unused: all.filter((n) => n.planned && !used(n) && !n.routes.length).length,
  });
  const rows = $derived(
    all.filter(
      (n) =>
        (kind === 'all' ||
          (kind === 'used' && used(n)) ||
          (kind === 'trouble' && n.remarks.length > 0) ||
          (kind === 'unused' && n.planned && !used(n) && !n.routes.length)) &&
        fits([n.network, ...n.names, ...n.interfaces, ...n.routes, ...n.objects].join(' '), [n.network]),
    ),
  );
  let selected = $state<string | null>(null);
  let sort = $state<Sort | null>(null);
  const one = $derived(all.find((n) => n.network === selected));
  /** Indented only while the list is whole, because the outer ones are missing otherwise. */
  const whole = $derived(kind === 'all' && !find);
  const inside = $derived.by(() => {
    const outer = one && parseNet(one.network);
    if (!outer) return [];
    return all.filter((n) => {
      const net = n.depth === one.depth + 1 ? parseNet(n.network) : null;
      return !!net && contains(outer, net);
    });
  });
  const share = $derived(
    one && one.size > 0 ? Math.min(1, inside.reduce((sum, n) => sum + n.size, 0) / one.size) : 0,
  );

  const columns: Column<KnownNetwork>[] = [
    { id: 'network', name: 'Network', width: 230, grow: 1, mono: true, text: (n) => n.network },
    { id: 'names', name: 'Name', width: 180, grow: 1, text: (n) => n.names.join(', ') },
    {
      id: 'size',
      name: 'Addresses',
      width: 110,
      end: true,
      text: (n) => (n.size > 1e12 ? '' : count(n.size)),
      exact: { text: (n) => String(BigInt(n.size)) },
      sort: (n) => n.size,
    },
    { id: 'interfaces', name: 'Connected to', width: 260, grow: 2, text: (n) => n.interfaces.join(', ') },
    { id: 'routes', name: 'Routed by', width: 220, grow: 2, text: (n) => n.routes.join(', ') },
    { id: 'objects', name: 'Objects', width: 190, grow: 1, text: (n) => n.objects.join(', ') },
    { id: 'remarks', name: 'Remarks', width: 210, grow: 1, text: (n) => n.remarks.join(', ') },
  ];
  const reading = action('network.importPlan');
  const clearing = action('network.clearPlan');
  async function read() {
    const [file] = await pickFiles([{ name: 'Lists', extensions: ['csv', 'txt', 'tsv'] }]);
    if (!file) return;
    const got = await reading.run(file);
    if (!got) return;
    plan.refresh();
    toast.good(`Read ${fileName(file)}: ${plural(got.total, 'network')}, ${count(got.added)} of them new`);
  }
  async function clear() {
    const yes = await confirm.ask({
      title: 'Forget the imported list?',
      text: `The ${plural(plan.data?.planned ?? 0, 'network')} of the list are removed here. The file they came from is not touched.`,
      yes: 'Forget the list',
      danger: true,
    });
    if (yes && (await clearing.run({}))) plan.refresh();
  }
</script>

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
  <input
    class="field w-72"
    placeholder="An address, a network or a name"
    aria-label="Find a network"
    spellcheck="false"
    bind:value={() => find, (v) => router.set({ q: v || null })}
  />
  <Choice
    label="Show"
    bind:value={kind}
    options={[
      { value: 'all', name: 'All', count: kinds.all },
      { value: 'used', name: 'Connected', count: kinds.used },
      { value: 'trouble', name: 'With remarks', count: kinds.trouble },
      ...(plan.data?.planned
        ? [{ value: 'unused' as const, name: 'Planned, not in use', count: kinds.unused }]
        : []),
    ]}
  />
  <span class="flex-1"></span>
  {#if plan.data?.planned}
    <Button kind="quiet" onclick={() => void clear()}>Forget the list</Button>
  {/if}
  <Button
    icon={FileUp}
    busy={reading.busy}
    hint="A CSV file from any address management, with a column called network, subnet or prefix"
    onclick={() => void read()}
  >
    Import a list
  </Button>
  <Export
    name="address-plan"
    subject={(data) => ({
      type: 'given',
      document: asDocument(
        'Address plan',
        narrowed(plural(sources.length, 'configuration'), find, only[kind]),
        workspace.fromLab(...sources),
        columns,
        rows,
        { data, sort },
      ),
    })}
  />
</div>

{#if !sources.length}
  <Empty
    title="No configuration is open"
    text="Networks are read from interfaces, routes and address objects."
  />
{:else if plan.error}<div class="p-4"><FaultNote fault={plan.error} retry={plan.refresh} /></div>
{:else}
  {#if reading.result?.skipped.length}
    <div class="px-4 pt-3">
      <Notice tone="warn" title="Some lines could not be read">
        <ul class="m-0 max-h-32 list-none overflow-auto p-0 font-mono text-xs">
          {#each reading.result.skipped as line, i (i)}<li>{line}</li>{/each}
        </ul>
      </Notice>
    </div>
  {/if}
  <div class="panes">
    <div class="flex min-h-60 min-w-0 flex-1 flex-col">
      <Table
        name="addresses"
        label="Networks"
        {rows}
        {columns}
        id={(n) => n.network}
        bind:sort
        cells={{ network, remarks }}
        {selected}
        onselect={(n) => (selected = n.network)}
        onopen={(n) => router.go('policy', { q: `addr:${n.network}` })}
      >
        {#snippet empty()}
          <Empty title={plan.loading ? 'Collecting networks' : 'No network matches'} />
        {/snippet}
      </Table>
      <div class="num border-t border-line px-4 py-1.5 text-xs text-soft">
        {plural(rows.length, 'network')}{#if plan.data?.conflicts}, {plural(
            plan.data.conflicts,
            'overlap',
          )}{/if}{#if plan.data?.unplanned},
          {count(plan.data.unplanned)} not in the imported list{/if}
      </div>
    </div>
    {#if one}
      <aside
        class="scroll shrink-0 border-t border-line @4xl:w-96 @4xl:border-t-0 @4xl:border-l"
        aria-label={one.network}
      >
        <Section title={one.network}>
          <Facts
            facts={[
              ['Name', one.names.join(', ')],
              ['Addresses', one.size > 1e12 ? '' : count(one.size)],
              ['Imported list', plan.data?.planned ? (one.planned ? 'has it' : 'does not have it') : ''],
              ['Objects', one.objects.join(', ')],
            ]}
          />
          {#if inside.length}
            <p class="mt-3 mb-1 text-sm">
              {plural(inside.length, 'network')} inside, {Math.round(share * 100)}% of it
            </p>
            <div
              class="flex h-2 gap-px overflow-hidden rounded-sm bg-raised"
              role="img"
              aria-label="{Math.round(share * 100)}% divided up"
            >
              {#each inside as n (n.network)}
                <span class="bg-accent" style:width="{Math.max(0.4, (n.size / one.size) * 100)}%"></span>
              {/each}
            </div>
          {/if}
          <button
            type="button"
            class="link mt-3 block text-sm"
            onclick={() => router.go('policy', { q: `addr:${one.network}` })}
          >
            Rules that concern it
          </button>
        </Section>
        {#each [['Connected to', one.interfaces], ['Routed by', one.routes], ['Remarks', one.remarks], ['Inside it', inside.map((n) => n.network)]] as const as [title, list] (title)}
          {#if list.length}
            <Section {title} note={list.length > 1 ? String(list.length) : ''}>
              <ul class="m-0 list-none p-0 text-sm {title === 'Inside it' ? 'font-mono text-xs' : ''}">
                {#each list as l (l)}<li class="py-0.5">{l}</li>{/each}
              </ul>
            </Section>
          {/if}
        {/each}
      </aside>
    {/if}
  </div>
{/if}

{#snippet network(n: KnownNetwork)}
  <span
    class="truncate font-mono text-xs {used(n) || n.planned ? '' : 'text-soft'}"
    style:padding-left="{whole ? Math.min(n.depth, 8) * 14 : 0}px"
  >
    {n.network}
  </span>
{/snippet}
{#snippet remarks(n: KnownNetwork)}
  {#if n.remarks.length}
    <Badge tone={n.remarks.some((r) => r.startsWith('overlaps')) ? 'warn' : 'note'}>{n.remarks[0]}</Badge>
    {#if n.remarks.length > 1}<span class="text-xs text-soft">+{n.remarks.length - 1}</span>{/if}
  {/if}
{/snippet}
