<script lang="ts">
  import ListFilter from '@lucide/svelte/icons/list-filter';
  import Route from '@lucide/svelte/icons/route';
  import Shrink from '@lucide/svelte/icons/shrink';
  import type { EffectChange, Narrowed, On, Overlap, RuleLink } from '$lib/contract';
  import {
    count,
    names,
    plural,
    ruleKey,
    sectionName,
    verdictAbout,
    verdictName,
    verdictTone,
    words,
  } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import ActionMark from '../../parts/ActionMark.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Code from '../../ui/Code.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Progress from '../../ui/Progress.svelte';
  import Section from '../../ui/Section.svelte';
  import Configured from './Configured.svelte';
  import Field from './Field.svelte';
  import Head from './Head.svelte';
  import Matches from './Matches.svelte';
  import Pushed from './Pushed.svelte';
  import Users from './Users.svelte';

  let { on, rule }: { on: On; rule: RuleLink } = $props();

  const detail = query('policy.rule', () => ({ on, at: rule.at }));
  /** Only a device has logs. It need not be the one that is open. */
  const device = $derived(workspace.sources.find((s) => s.id === on.source && s.kind !== 'file'));
  const tighten = action('policy.tighten', { quiet: true });

  $effect(() => {
    const d = detail.data;
    if (!d || d.row.name !== rule.name) return;
    trail.add({
      kind: 'rule',
      title: rule.name,
      text: `${d.row.action === 'allow' ? 'Allows' : 'Blocks'} ${names(d.row.source)} to ${names(d.row.destination)}, ${names(d.row.applications)} on ${names(d.row.services)}. ${d.explanation}`,
      path: 'policy',
      values: { rule: ruleKey(rule.at) },
      on,
    });
  });
  /** Fields of the narrower rule that somebody ticked or left out. */
  let chosen = $state<Record<string, boolean>>({});
  const taken = (f: Narrowed) => chosen[f.field] ?? !f.caution;
  $effect(() => {
    void rule.at;
    tighten.clear();
    chosen = {};
  });

  const overlaps: Record<Overlap, string> = {
    equal: 'matches exactly the same',
    inside: 'covers all of it',
    contains: 'lies inside of it',
    partial: 'matches part of it',
  };
  /** What the other one does, by what this one does differently. */
  const effects: Record<EffectChange, string> = {
    opened: 'and blocks what this one allows',
    closed: 'and allows what this one blocks',
    inspection: 'with another inspection',
    blockStyle: 'and blocks in another way',
    handling: 'and marks or handles it in another way',
    logging: 'with other logging',
  };
</script>

<Loaded of={detail}>
  {#snippet children(d)}
    {const r = $derived(d.row)}
    <Head title={r.name} about="Rule {r.position + 1}, {r.scope}, {sectionName[r.section].toLowerCase()}">
      {#snippet badges()}
        <ActionMark action={r.action} />
        {#if r.disabled}<Badge>Off</Badge>{/if}
        {#if r.verdict && !r.disabled}
          <Badge
            tone={r.verdict === 'needed' ? 'good' : verdictTone[r.verdict]}
            hint={verdictAbout[r.verdict]}
          >
            {verdictName[r.verdict]}
          </Badge>
        {/if}
        {#if r.zones !== 'universal'}<Badge>{words(r.zones)}</Badge>{/if}
        {#each r.tags as t (t)}<Badge>{t}</Badge>{/each}
      {/snippet}
      {#snippet actions()}
        <Button
          small
          icon={ListFilter}
          onclick={() => router.go('policy', { rule: ruleKey(rule.at), ...workspace.link(on) })}
        >
          In the list
        </Button>
        <Button
          small
          icon={Route}
          onclick={() =>
            router.go('trace', {
              source:
                d.sourceAddresses[0]?.split(/[/-]/)[0] === 'any'
                  ? ''
                  : d.sourceAddresses[0]?.split(/[/-]/)[0],
              destination:
                d.destinationAddresses[0]?.split(/[/-]/)[0] === 'any'
                  ? ''
                  : d.destinationAddresses[0]?.split(/[/-]/)[0],
              app: r.applications.first[0] === 'any' ? '' : r.applications.first[0],
              ...workspace.link(on),
            })}
        >
          Trace through it
        </Button>
        <!-- Built-in rules take no such limits, and others need the logs of all who have them. -->
        {#if device && r.action === 'allow' && !r.disabled && r.section !== 'default' && !d.written.pushed}
          <Button
            small
            icon={Shrink}
            busy={tighten.busy}
            hint="Suggest a narrower rule from the sessions it let through"
            onclick={() => void tighten.run({ on, at: rule.at, sessions: 5000 })}
          >
            Narrow it down
          </Button>
        {/if}
      {/snippet}
    </Head>

    {#if d.written.pushed}<Pushed {on} {rule} />{/if}
    <div class="border-b border-line p-3"><p class="text m-0 text-sm">{d.explanation}</p></div>

    {#if tighten.busy || tighten.error || tighten.result}
      <Section title="A narrower rule">
        {#if tighten.busy}<Progress of={tighten.progress} stop={tighten.stop} />{/if}
        {#if tighten.error}<FaultNote fault={tighten.error} />{/if}
        {#if tighten.result}
          {const t = $derived(tighten.result)}
          {#if t.missing.length}<Notice tone="warn">No logs from {t.missing.join(', ')}</Notice>{/if}
          {#if t.tightening?.fields.length}
            {const fields = $derived(t.tightening.fields)}
            {const commands = $derived(fields.filter(taken).flatMap((f) => f.commands))}
            <p class="m-0 mb-2 text-soft">
              From {plural(t.sessions, 'session')}{t.firewalls.length > 1
                ? ` through ${t.firewalls.length} firewalls`
                : ''} between {t.oldest} and {t.newest}. The narrower rule would still allow {t.tightening
                .stillAllowed === t.sessions
                ? 'every one of them'
                : `${fields.every(taken) ? '' : 'at least '}${count(t.tightening.stillAllowed)} of them`}.
            </p>
            {#each fields as f (f.field)}
              <div class="mb-2">
                <Check
                  name="Narrow the {f.field}"
                  bind:checked={() => taken(f), (on) => (chosen[f.field] = on)}
                >
                  <span class="label">
                    {words(f.field)} <span class="font-normal text-faint">now {f.now.join(', ')}</span>
                  </span>
                </Check>
                {#if f.caution}<div class="text mb-1 text-xs text-warn">{f.caution}</div>{/if}
                {#each f.proposed.slice(0, 20) as p (p.value)}
                  <div class="flex items-baseline gap-2 text-sm">
                    <span class="text font-mono text-xs">{p.value}</span>
                    <span class="num text-xs text-faint">
                      {plural(p.sessions, 'session')}{p.note ? `, ${p.note}` : ''}
                    </span>
                  </div>
                {/each}
                {#if f.proposed.length > 20}
                  <div class="text-xs text-faint">
                    and {count(f.proposed.length - 20)} more, which are all in the commands
                  </div>
                {/if}
              </div>
            {/each}
            {#each t.tightening.untouched as u, i (i)}<div class="text-xs text-soft">{u}</div>{/each}
            <div class="mt-2">
              {#if commands.length}
                <Code text={commands.join('\n')} language="set" label="Commands" />
              {:else}
                <p class="m-0 text-soft">Tick what should become narrower to get the commands.</p>
              {/if}
            </div>
          {:else}
            <p class="m-0 text-soft">
              {#if !t.sessions}
                No session in the logs went through this rule.
              {:else if t.tightening?.untouched.length}
                Its traffic does not lead to a narrower rule. {t.tightening.untouched.join(' ')}
              {:else}
                VERTEX makes a field narrower if it says ‘any’. This rule has none, but its networks and
                groups may still be wider than its traffic.
              {/if}
            </p>
          {/if}
        {/if}
      </Section>
    {/if}

    <Section title="What it matches">
      <div class="flex flex-col gap-2.5">
        <Field name="From" items={d.source} zones={d.from} not={r.negateSource} {on} />
        <Field name="To" items={d.destination} zones={d.to} not={r.negateDestination} {on} />
        <Field name="Applications" items={d.applications} {on} />
        <Field name="Services" items={d.services} {on} />
        <Users users={d.users} />
        {#if d.categories.some((c) => c.name !== 'any')}
          <Field name="URL categories" items={d.categories} {on} />
        {/if}
      </div>
    </Section>

    <Section title="What it does">
      <Facts
        facts={[
          [
            'Inspection',
            r.inspection.length ? r.inspection.join(', ') : r.action === 'allow' ? 'None' : null,
          ],
          [
            'Log',
            [r.logStart && 'at the start', r.logEnd && 'at the end'].filter(Boolean).join(' and ') ||
              'nothing',
          ],
          ['Forwards logs to', r.logForwarding],
          ['Only while', d.schedule],
          ['Device posture', [...d.sourceHip, ...d.destinationHip].filter((h) => h !== 'any').join(', ')],
          [d.limitInverted ? 'Not on' : 'Only on', d.limitedTo.join(', ')],
          ['Only if', d.limits.join(' and ')],
          ['Also set', d.options.join(', ')],
          ['Group', d.groupTag],
          ['Description', r.description],
          ['UUID', d.uuid, true],
          ['Line', d.line],
        ]}
      />
    </Section>

    {#if d.others.length}
      <Section title="Rules that meet it" note={d.others.length + d.moreOthers} open={d.others.length <= 8}>
        <ul class="m-0 flex list-none flex-col gap-1 p-0">
          {#each d.others as o (o.position)}
            <li class="text-sm">
              <span class="num mr-1 inline-block w-6 text-right text-xs text-faint">{o.position + 1}</span>
              <RuleName rule={o.rule} name={o.name} {on} />
              <span class="text-xs text-soft">
                {overlaps[o.overlap]}{o.differs ? ` ${effects[o.differs]}` : ''}
              </span>
            </li>
          {/each}
        </ul>
        {#if d.moreOthers}<p class="m-0 mt-1 text-xs text-faint">and {count(d.moreOthers)} more</p>{/if}
      </Section>
    {/if}

    <Matches hits={d.hitsByDevice} uncounted={d.uncounted} />

    <Section
      title="Addresses it covers"
      open={false}
      note="{d.sourceAddresses.length} to {d.destinationAddresses.length}"
    >
      <div class="grid grid-cols-2 gap-3">
        <Code text={d.sourceAddresses.join('\n')} most="14rem" label="Source addresses" />
        <Code text={d.destinationAddresses.join('\n')} most="14rem" label="Destination addresses" />
      </div>
    </Section>

    <Configured written={d.written} />
  {/snippet}
</Loaded>
