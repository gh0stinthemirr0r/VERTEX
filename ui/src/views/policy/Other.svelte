<script lang="ts">
  import Funnel from '@lucide/svelte/icons/funnel';
  import type { On, OtherRow, PolicyKind } from '$lib/contract';
  import { compact, limitsOf, names, plural, policyName, ruleAt, ruleKey, sectionName } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, narrowed, windowed, type Column } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';
  import { tip } from '../../ui/tip.svelte';

  let { on }: { on: On } = $props();

  // Every kind there is anywhere in this configuration.
  const kinds = $derived.by(() => {
    const total = new Map<PolicyKind, number>();
    for (const s of workspace.outline?.scopes ?? [])
      for (const [k, n] of s.rules) total.set(k, (total.get(k) ?? 0) + n);
    const out = [...total].filter(([k, n]) => k !== 'security' && n > 0).map(([k]) => k);
    return out.includes('nat') ? out : (['nat', ...out] as PolicyKind[]);
  });
  const kind = $derived((router.values.kind as PolicyKind) || kinds[0] || 'nat');
  const text = $derived(router.values.text ?? '');
  const list = windowed(
    'policy.other',
    () => ({ on, kind, ...(text ? { text } : {}) }),
    (p) => ({ total: p.matched, rows: p.rows }),
  );

  const selected = $derived(
    inspector.subject?.kind === 'rule' && inspector.subject.rule.policy === kind
      ? ruleKey(inspector.subject.rule.at)
      : null,
  );

  // A link to one rule shows it among its neighbours.
  let go = $state<number | null>(null);
  const wanted = $derived(ruleAt(router.values.rule));
  const one = query('policy.otherRule', () => (wanted ? { on, kind, at: wanted } : null));
  $effect(() => {
    const row = one.data?.row;
    if (!row) return;
    go = row.position;
    inspector.rule(on, row.rule);
  });

  function show(values: { kind?: PolicyKind; text?: string }) {
    go = null;
    router.set({ ...values, rule: null });
  }

  const not = (yes: boolean, s: string) => (yes ? `all but ${s}` : s);

  // Some of these hardly ever occur in one kind, and are the point of another.
  const columns = $derived<Column<OtherRow>[]>([
    { id: 'n', name: '#', width: 48, end: true, text: (r) => r.position + 1 },
    { id: 'name', name: 'Rule', width: 170, grow: 1.4, text: (r) => r.rule.name },
    { id: 'from', name: 'From', width: 100, grow: 0.8, text: (r) => names(r.from) },
    {
      id: 'source',
      name: 'Source',
      width: 130,
      grow: 1.2,
      text: (r) => not(r.negateSource, names(r.source)),
    },
    { id: 'to', name: 'To', width: 100, grow: 0.8, text: (r) => names(r.to) },
    {
      id: 'destination',
      name: 'Destination',
      width: 130,
      grow: 1.2,
      text: (r) => not(r.negateDestination, names(r.destination)),
    },
    {
      id: 'applications',
      name: 'Applications',
      width: 110,
      grow: 0.8,
      text: (r) => names(r.applications),
      hidden: !['pbf', 'qos', 'sdwan'].includes(kind),
    },
    {
      id: 'categories',
      name: 'URL categories',
      width: 130,
      grow: 1,
      text: (r) => names(r.categories),
      hidden: kind !== 'decryption',
    },
    {
      id: 'users',
      name: 'Users',
      width: 100,
      grow: 0.8,
      text: (r) => names(r.users),
      hidden: kind !== 'authentication',
    },
    {
      id: 'services',
      name: 'Services',
      width: 100,
      grow: 0.8,
      text: (r) => (r.services.count ? names(r.services) : 'any'),
    },
    { id: 'does', name: 'What it does', width: 230, grow: 2.4, text: (r) => r.does.join('. ') },
    {
      id: 'hits',
      name: 'Matches',
      width: 74,
      end: true,
      text: (r) => (r.hits === null ? '' : compact(r.hits)),
      exact: { text: (r) => r.hits },
    },
    {
      id: 'where',
      name: 'Where',
      width: 130,
      grow: 0.6,
      text: (r) => `${r.scope}, ${sectionName[r.section].toLowerCase()}`,
      hidden: true,
    },
    {
      id: 'only',
      name: 'Only if',
      width: 160,
      grow: 1,
      text: (r) => r.onlyIf.join(' and '),
      hint: 'What else has to be so, such as a schedule that is active',
      hidden: true,
    },
    { id: 'tags', name: 'Tags', width: 100, text: (r) => r.tags.join(', '), hidden: true },
    { id: 'description', name: 'Description', width: 160, grow: 1, text: (r) => r.description, hidden: true },
  ]);
</script>

{#snippet name(r: OtherRow)}
  <span class="truncate" data-cut="">{r.rule.name}</span>
  {const only = $derived(limitsOf(r))}
  {#if only}<span class="shrink-0 text-faint" {@attach tip(`Only for ${only}`)}>
      <Funnel size={12} aria-label="Only for {only}" />
    </span>{/if}
{/snippet}

<div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2.5">
  <div class="flex flex-wrap gap-1" role="group" aria-label="Kind of rule">
    {#each kinds as k (k)}
      <button
        type="button"
        class="rounded-md border px-2 py-0.5 text-xs {k === kind
          ? 'border-accent bg-accent-wash text-ink'
          : 'border-line text-soft hover:bg-raised hover:text-ink'}"
        aria-pressed={k === kind}
        onclick={() => show({ kind: k })}
      >
        {policyName[k]}
      </button>
    {/each}
  </div>
  <input
    class="field ml-auto max-w-64"
    placeholder="Find"
    aria-label="Find a rule"
    value={text}
    oninput={(e) => show({ text: e.currentTarget.value })}
  />
  <span class="num text-xs text-soft">{list.page ? plural(list.page.matched, 'rule') : ''}</span>
  <Export
    name="{workspace.place}-{kind}"
    subject={async (data) => ({
      type: 'given',
      document: asDocument(
        `${policyName[kind]} rules`,
        narrowed(workspace.place, text),
        workspace.isLab,
        columns,
        await list.all(data ? { whole: true } : undefined),
        { data },
      ),
    })}
  />
</div>
{#if list.error}
  <div class="p-4"><FaultNote fault={list.error} retry={list.refresh} /></div>
{:else}
  <Table
    name="rules-{kind}"
    label="{policyName[kind]} rules"
    rows={list}
    {columns}
    {go}
    {selected}
    id={(r) => ruleKey(r.rule.at)}
    cells={{ name }}
    look={(r) => (r.disabled ? 'text-faint' : undefined)}
    onselect={(r) => inspector.rule(on, r.rule, true)}
  >
    {#snippet empty()}{#if !list.loading}<Empty
          title={text ? 'No rule fits' : `There are no ${policyName[kind]} rules here`}
        />{/if}{/snippet}
  </Table>
{/if}
