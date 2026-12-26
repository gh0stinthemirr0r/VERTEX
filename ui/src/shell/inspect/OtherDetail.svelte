<script lang="ts">
  // A rule that is not about security, such as NAT or decryption.
  import ListFilter from '@lucide/svelte/icons/list-filter';
  import type { On, RuleLink } from '$lib/contract';
  import { policyName, ruleKey, sectionName, sentence } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Unfold from '../../parts/Unfold.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Section from '../../ui/Section.svelte';
  import Configured from './Configured.svelte';
  import Field from './Field.svelte';
  import Head from './Head.svelte';
  import Matches from './Matches.svelte';
  import Pushed from './Pushed.svelte';
  import Users from './Users.svelte';

  let { on, rule }: { on: On; rule: RuleLink } = $props();

  const detail = query('policy.otherRule', () => ({ on, kind: rule.policy, at: rule.at }));

  $effect(() => {
    const row = detail.data?.row;
    if (row?.rule.name !== rule.name) return;
    trail.add({
      kind: 'rule',
      title: rule.name,
      text: `${policyName[rule.policy]} rule. ${row.does.join('. ')}`,
      path: 'policy/other',
      values: { kind: rule.policy, rule: ruleKey(rule.at) },
      on,
    });
  });
</script>

<Loaded of={detail}>
  {#snippet children(d)}
    {const r = $derived(d.row)}
    <!-- An address that stands there as such has been said. -->
    {const named = $derived(d.becomes.filter((b) => b.object || b.problem))}
    <Head
      title={r.rule.name}
      about="{policyName[rule.policy]} rule {r.position + 1}, {r.scope}, {sectionName[
        r.section
      ].toLowerCase()}"
    >
      {#snippet badges()}
        {#if r.disabled}<Badge>Off</Badge>{/if}
        {#each r.tags as t (t)}<Badge>{t}</Badge>{/each}
      {/snippet}
      {#snippet actions()}
        <Button
          small
          icon={ListFilter}
          onclick={() =>
            router.go('policy/other', {
              kind: rule.policy,
              rule: ruleKey(rule.at),
              ...workspace.link(on),
            })}
        >
          In the list
        </Button>
      {/snippet}
    </Head>
    {#if d.written.pushed}<Pushed {on} {rule} />{/if}
    {#if r.description}<p class="text m-0 border-b border-line p-3">{r.description}</p>{/if}
    <Section title="What it does">
      {#each r.does as does, i (i)}<div class="text">{does}</div>{/each}
      {#if named.length}<div class="mt-1.5"><Unfold items={named} {on} /></div>{/if}
    </Section>
    <Section title="What it matches">
      <div class="flex flex-col gap-2.5">
        <Field name="From" items={d.source} zones={d.from} not={r.negateSource} {on} />
        <Field name="To" items={d.destination} zones={d.to} not={r.negateDestination} {on} />
        {#if d.applications.length}<Field name="Applications" items={d.applications} {on} />{/if}
        {#if d.services.length}<Field name="Services" items={d.services} {on} />{/if}
        <Users users={d.users} />
        {#if d.categories.some((c) => c.name !== 'any')}
          <Field name="URL categories" items={d.categories} {on} />
        {/if}
        {#if r.onlyIf.length}
          <div>
            <div class="label">Only if</div>
            {#each r.onlyIf as only, i (i)}<div class="text">{sentence(only)}</div>{/each}
          </div>
        {/if}
      </div>
    </Section>
    <Matches hits={d.hitsByDevice} uncounted={d.uncounted} />
    <Configured written={d.written} />
  {/snippet}
</Loaded>
