<script lang="ts">
  import Funnel from '@lucide/svelte/icons/funnel';
  import Hash from '@lucide/svelte/icons/hash';
  import type { Names, On, RuleRow } from '$lib/contract';
  import {
    ago,
    compact,
    count,
    firstOf,
    limitsOf,
    names,
    plural,
    ruleAt,
    ruleKey,
    sectionName,
    verdictAbout,
    verdictName,
    verdictTone,
  } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { windowed, type Column } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import ActionMark from '../../parts/ActionMark.svelte';
  import Export from '../../parts/Export.svelte';
  import VerdictBar from '../../parts/VerdictBar.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Table from '../../ui/Table.svelte';
  import { tip } from '../../ui/tip.svelte';
  import FilterField from './FilterField.svelte';

  let { on }: { on: On } = $props();

  const filter = $derived(router.values.q ?? '');
  const list = windowed(
    'policy.rules',
    () => ({ on, ...(filter ? { filter } : {}) }),
    (p) => ({ total: p.matched, rows: p.rows }),
  );
  const assessment = query('policy.assess', () => on);
  const read = action('policy.readHits');
  const wrong = $derived(list.error?.kind === 'input' && filter ? list.error : undefined);

  const selected = $derived(
    inspector.subject?.kind === 'rule' && inspector.subject.rule.policy === 'security'
      ? ruleKey(inspector.subject.rule.at)
      : null,
  );

  // A link to one rule shows it among its neighbours.
  let go = $state<number | null>(null);
  const wanted = $derived(ruleAt(router.values.rule));
  const one = query('policy.rule', () => (wanted ? { on, at: wanted } : null));
  $effect(() => {
    const row = one.data?.row;
    if (!row?.rule) return;
    go = row.position;
    inspector.rule(on, row.rule);
  });

  function setFilter(q: string) {
    go = null;
    router.set({ q, rule: null });
  }

  async function countMatches() {
    const done = await read.run(on);
    if (!done) return;
    if (done.missing.length) toast.warn(`No counts from ${done.missing.join(', ')}`);
    else toast.good('Counted the matches of every rule');
    list.refresh();
    assessment.refresh();
  }

  async function choose(q: string) {
    const known = list.page?.counted && !list.page.uncounted.length;
    if (/hits|idle/.test(q) && workspace.live && !known) await countMatches();
    setFilter(q);
  }

  const quick = [
    ['Never decide', 'is:shadowed OR is:redundant'],
    ['Never matched', 'hits=0 disabled:no'],
    ['Idle for 90 days', 'idle>=90 disabled:no'],
    ['Without inspection', 'action:allow profile:none'],
    ['Without a log', 'log:none'],
    ['Any application', 'action:allow app=any'],
    ['Switched off', 'disabled:yes'],
  ] as const;

  const lists = (n: Names, not = false) => `${not ? 'all but ' : ''}${names(n)}`;
  const columns = $derived<Column<RuleRow>[]>([
    { id: 'n', name: '#', width: 48, end: true, text: (r) => r.position + 1 },
    { id: 'name', name: 'Rule', width: 150, grow: 2, text: (r) => r.name },
    { id: 'action', name: 'Action', width: 84, text: (r) => r.action },
    { id: 'from', name: 'From', width: 70, grow: 1, text: (r) => names(r.from) },
    { id: 'source', name: 'Source', width: 112, grow: 1.6, text: (r) => lists(r.source, r.negateSource) },
    { id: 'to', name: 'To', width: 70, grow: 1, text: (r) => names(r.to) },
    {
      id: 'destination',
      name: 'Destination',
      width: 112,
      grow: 1.6,
      text: (r) => lists(r.destination, r.negateDestination),
    },
    { id: 'apps', name: 'Applications', width: 104, grow: 1.4, text: (r) => names(r.applications) },
    { id: 'services', name: 'Services', width: 88, grow: 1, text: (r) => names(r.services) },
    { id: 'users', name: 'Users', width: 100, grow: 1, text: (r) => names(r.users), hidden: true },
    {
      id: 'categories',
      name: 'URL categories',
      width: 110,
      grow: 1,
      text: (r) => names(r.categories),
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
    {
      id: 'inspection',
      name: 'Inspection',
      width: 84,
      grow: 0.8,
      text: (r) => (r.inspection.length ? r.inspection.join(', ') : r.action === 'allow' ? 'none' : ''),
    },
    {
      id: 'log',
      name: 'Log',
      width: 80,
      text: (r) => (r.logEnd || r.logStart ? (r.logForwarding ?? 'local') : 'none'),
      hidden: true,
    },
    {
      id: 'hits',
      name: 'Matches',
      width: 66,
      end: true,
      text: (r) => (r.hits === null ? '' : compact(r.hits)),
    },
    {
      id: 'last',
      name: 'Last match',
      width: 100,
      text: (r) => (r.lastHit ? ago(r.lastHit * 1000) : r.hits === 0 ? 'never' : ''),
      hidden: !filter.includes('idle'),
    },
    {
      id: 'verdict',
      name: 'Verdict',
      width: 100,
      text: (r) => (r.verdict && r.verdict !== 'needed' ? verdictName[r.verdict] : ''),
    },
    {
      id: 'where',
      name: 'Where',
      width: 120,
      grow: 0.8,
      text: (r) => `${r.scope}, ${sectionName[r.section].toLowerCase()}`,
      hidden: true,
    },
    { id: 'tags', name: 'Tags', width: 100, grow: 0.6, text: (r) => r.tags.join(', '), hidden: true },
    {
      id: 'description',
      name: 'Description',
      width: 160,
      grow: 1.5,
      text: (r) => r.description,
      hidden: true,
    },
  ]);
</script>

{#snippet name(r: RuleRow)}
  <span class="truncate font-medium" data-cut="">{r.name}</span>
  {const only = $derived(limitsOf(r))}
  {#if only}<span class="shrink-0 text-faint" {@attach tip(`Only for ${only}`)}>
      <Funnel size={12} aria-label="Only for {only}" />
    </span>{/if}
{/snippet}
{#snippet act(r: RuleRow)}<ActionMark action={r.action} muted={r.disabled} />{/snippet}
{#snippet inspection(r: RuleRow)}
  {#if r.inspection.length}<span class="truncate text-xs text-soft" data-cut="">
      {r.inspection.join(', ')}
    </span>
  {:else if r.action === 'allow'}<span class="text-xs text-warn">none</span>{/if}
{/snippet}
{#snippet services(r: RuleRow)}
  {#if r.services.first[0] === 'application-default'}
    <span class="truncate text-soft" title="application-default">app-default</span>
  {:else}<span class="truncate" data-cut="">{names(r.services)}</span>{/if}
{/snippet}
{#snippet verdict(r: RuleRow)}
  {#if r.verdict && r.verdict !== 'needed'}<Badge
      tone={verdictTone[r.verdict]}
      hint={verdictAbout[r.verdict]}
    >
      {verdictName[r.verdict]}
    </Badge>{/if}
{/snippet}

<div class="flex shrink-0 flex-col gap-2 border-b border-line px-4 py-2.5">
  <div class="flex flex-wrap items-start gap-2">
    <FilterField value={filter} error={wrong} onchange={setFilter} />
    {#if workspace.live}
      <Button
        icon={Hash}
        busy={read.busy}
        hint="Ask every firewall how often each rule has matched"
        onclick={() => void countMatches()}
      >
        Count matches
      </Button>
    {/if}
    <Export
      name="{workspace.place}-rules"
      subject={() => ({ type: 'rules', on, everywhere: false, filter: filter || null })}
      whole={{
        name: `${workspace.source?.name}-rules`,
        subject: () => ({ type: 'rules', on, everywhere: true, filter: filter || null }),
      }}
    />
  </div>
  <div class="flex flex-wrap items-center gap-x-1 gap-y-1.5">
    {#each quick as [label, q] (q)}
      <button
        type="button"
        class="rounded-md border px-2 py-0.5 text-xs {filter === q
          ? 'border-accent bg-accent-wash text-ink'
          : 'border-line text-soft hover:bg-raised hover:text-ink'}"
        aria-pressed={filter === q}
        onclick={() => void choose(filter === q ? '' : q)}
      >
        {label}
      </button>
    {/each}
    <span class="num ml-auto text-xs text-soft">
      {#if list.page}
        {filter
          ? `${count(list.page.matched)} of ${plural(list.page.total, 'rule')}`
          : plural(list.page.total, 'rule')}{#if list.page.counted}, matches counted {ago(
            list.page.counted,
          )}{/if}
      {/if}
    </span>
  </div>
  {#if list.page?.uncounted.length}
    <p class="m-0 text-xs text-warn">
      Not counted: {firstOf(list.page.uncounted, 4)}. A rule without a number of matches may be in use there.
    </p>
  {/if}
  {#if assessment.data && !filter}<VerdictBar assessment={assessment.data} />{/if}
</div>

{#if list.error && !wrong}
  <div class="p-4"><FaultNote fault={list.error} retry={list.refresh} /></div>
{:else}
  <Table
    name="rules"
    label="Security rules"
    rows={list}
    {columns}
    {go}
    {selected}
    id={(r) => (r.rule ? ruleKey(r.rule.at) : String(r.position))}
    cells={{ name, action: act, services, inspection, verdict }}
    look={(r) => (r.disabled ? 'text-faint' : undefined)}
    onselect={(r) => r.rule && inspector.rule(on, r.rule, true)}
  >
    {#snippet empty()}
      {#if !list.loading}
        <Empty
          title={wrong
            ? 'The filter is not complete yet'
            : filter
              ? 'No rule fits'
              : 'There are no rules here'}
          text={!filter && workspace.outline?.kind === 'firewall'
            ? 'If this firewall is managed, its rules are in Panorama.'
            : undefined}
        />
      {/if}
    {/snippet}
  </Table>
{/if}
