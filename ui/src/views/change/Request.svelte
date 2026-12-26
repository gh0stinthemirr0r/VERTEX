<script lang="ts">
  // Somebody needs something to work. Finds out what stands in the way, the
  // smallest rule that changes it, and everything else that rule would do.
  import { untrack } from 'svelte';
  import KeyRound from '@lucide/svelte/icons/key-round';
  import type {
    Action,
    Block,
    Document,
    Extension,
    On,
    Proposal,
    TrafficQuestion,
    Wish,
  } from '$lib/contract';
  import { plural, sectionName } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { call } from '$lib/rpc';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DecidedList from '../../parts/DecidedList.svelte';
  import Export from '../../parts/Export.svelte';
  import Operations from '../../parts/Operations.svelte';
  import Question, { fromValues, isEmpty, nothing, toValues } from '../../parts/Question.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Tokens from '../../parts/Tokens.svelte';
  import TrafficChange from '../../parts/TrafficChange.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Field from '../../ui/Field.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Section from '../../ui/Section.svelte';
  import Replay from './Replay.svelte';

  let { on }: { on: On } = $props();

  const list = (text?: string) => (text ?? '').split('|').filter(Boolean);

  let question = $state(nothing());
  let act = $state<'allow' | 'deny'>('allow');
  let name = $state('');
  let description = $state('');
  let tags = $state<string[]>([]);
  let profiles = $state<string[]>([]);
  let forwarding = $state<string[]>([]);
  let found = $state('');
  let searching = $state(false);

  $effect(() => {
    const v = router.values;
    untrack(() => {
      question = fromValues(v);
      act = v.action === 'deny' ? 'deny' : 'allow';
      name = v.name ?? '';
      description = v.description ?? '';
      tags = list(v.tags);
      profiles = list(v.profiles);
      forwarding = list(v.forwarding);
    });
  });

  /** A name for the rule until somebody gives a better one. */
  function suggest(q: TrafficQuestion): string {
    const what = q.applications[0] ?? q.services[0]?.replace('/', ' ') ?? 'Access';
    const from = q.source[0] ?? q.from[0];
    const to = q.destination[0] ?? q.to[0];
    const text = [what, from && `from ${from}`, to && `to ${to}`].filter(Boolean).join(' ');
    return text
      .replace(/[^\w .-]+/g, '-')
      .slice(0, 63)
      .replace(/^[^\w]+/, '');
  }

  const asked = $derived(fromValues(router.values));
  const wish = $derived<Wish | null>(
    isEmpty(asked)
      ? null
      : {
          on,
          question: asked,
          action: (router.values.action === 'deny' ? 'deny' : 'allow') satisfies Action,
          name: router.values.name || suggest(asked),
          description: router.values.description ?? '',
          tags: list(router.values.tags),
          ...(router.values.profiles ? { profileGroup: router.values.profiles } : {}),
          ...(router.values.forwarding ? { logForwarding: router.values.forwarding } : {}),
        },
  );
  const proposal = query('change.propose', () => wish);

  /** The way that is tried with real sessions: the new rule, or one that is extended. */
  let way = $state('');
  const extended = (p: Proposal): Extension | undefined => p.extend.find((x) => x.rule.name === way);
  $effect(() => {
    void proposal.data;
    way = '';
  });

  async function ask() {
    found = '';
    const q = $state.snapshot(question);
    searching = true;
    // A rule without zones applies to more than anybody meant.
    const { source, destination } = q;
    if ((!q.from.length && source.length) || (!q.to.length && destination.length)) {
      const zones = await call('policy.zonesBehind', { on, source, destination }).catch(() => null);
      if (!q.from.length) q.from = zones?.from ?? [];
      if (!q.to.length) q.to = zones?.to ?? [];
    }
    searching = false;
    const added = [
      q.from.length > question.from.length ? `from ${q.from.join(', ')}` : '',
      q.to.length > question.to.length ? `to ${q.to.join(', ')}` : '',
    ].filter(Boolean);
    router.set({
      ...toValues(q),
      forged: null,
      action: act === 'deny' ? 'deny' : null,
      name,
      description,
      tags: tags.join('|'),
      profiles: profiles[0],
      forwarding: forwarding[0],
    });
    if (added.length) found = `Zones ${added.join(' and ')} were filled in from the routes.`;
  }

  const verb = $derived(router.values.action === 'deny' ? 'blocked' : 'allowed');
  const other = $derived(verb === 'allowed' ? 'blocked' : 'allowed');
  const headline = (p: Proposal) =>
    p.state === 'already'
      ? `This is ${verb} already`
      : p.state === 'partly'
        ? `Part of this is ${verb} already`
        : `This is ${other} today`;

  $effect(() => {
    const p = proposal.data;
    const w = wish;
    if (!p || !w) return;
    trail.add({
      kind: 'request',
      title: `Request: ${w.name}`,
      text: `${headline(p)}. ${p.state === 'already' ? '' : `A rule goes into ${p.scope}.`}`,
      path: 'change/request',
      values: { ...router.values },
    });
  });

  const either = (l: string[]) => l.join(', ') || 'any';
  function document(p: Proposal, w: Wish): Document {
    const blocks: Block[] = [
      {
        type: 'facts',
        items: [
          ['Rule', w.name],
          ['Reason', w.description ?? ''],
          ['Action', w.action],
          ['From', `${either(w.question.from)}, ${either(w.question.source)}`],
          ['To', `${either(w.question.to)}, ${either(w.question.destination)}`],
          ['Applications', either(w.question.applications)],
          ['Services', either(w.question.services)],
          ['Users', either(w.question.users)],
          [
            'Goes into',
            `${p.scope}, ${sectionName[p.section]}${p.before ? `, before ${p.before.name}` : ''}`,
          ],
        ],
      },
      { type: 'callout', tone: p.state === 'already' ? 'good' : 'note', title: headline(p), text: '' },
      ...(p.advice.length
        ? ([
            { type: 'heading', level: 2, text: 'To consider' },
            { type: 'list', items: p.advice.map((a) => a.text) },
          ] satisfies Block[])
        : []),
    ];
    if (p.operations.length) {
      blocks.push(
        { type: 'heading', level: 2, text: 'Commands' },
        { type: 'code', text: p.operations.map((o) => o.command).join('\n') },
        { type: 'heading', level: 2, text: 'Commands that undo it' },
        { type: 'code', text: p.undo.map((o) => o.command).join('\n') },
      );
    }
    const simulated = workspace.isLab;
    return { title: 'Access request', subtitle: workspace.place, made: '', note: '', simulated, blocks };
  }
</script>

<div class="panes panes-early">
  <form
    class="scroll flex shrink-0 flex-col gap-3 border-b border-line p-4 @2xl:w-72 @4xl:w-88 @2xl:border-r @2xl:border-b-0"
    onsubmit={(e) => {
      e.preventDefault();
      void ask();
    }}
  >
    <Choice
      label="What should happen"
      bind:value={act}
      options={[
        { value: 'allow', name: 'Allow' },
        { value: 'deny', name: 'Block' },
      ]}
    />
    <Question
      bind:question
      wide={false}
      except={false}
      noService={act === 'allow' && question.applications.length ? 'application-default' : 'any'}
    />
    <Field label="Name of the rule">
      <input class="field" maxlength="63" placeholder={suggest(question)} bind:value={name} />
    </Field>
    <Field label="Reason" hint="Goes into the description, such as a ticket number">
      <input class="field" bind:value={description} />
    </Field>
    <div class="grid grid-cols-2 gap-3">
      <Field label="Security profiles" group>
        <Tokens
          label="Security profiles"
          field="profileGroup"
          single
          placeholder="none"
          bind:values={profiles}
        />
      </Field>
      <Field label="Log forwarding" group>
        <Tokens
          label="Log forwarding"
          field="logForwarding"
          single
          placeholder="none"
          bind:values={forwarding}
        />
      </Field>
    </div>
    <Field label="Tags" group>
      <Tokens label="Tags" field="tag" placeholder="none" bind:values={tags} />
    </Field>
    <div>
      <Button kind="main" type="submit" busy={searching || proposal.loading} disabled={isEmpty(question)}>
        Work out the rule
      </Button>
    </div>
  </form>

  <div class="scroll min-w-0 flex-1">
    {#if !wish}
      <Empty
        icon={KeyRound}
        title="What has to work?"
        text="Say who needs to reach what. You get the smallest rule for it, where it belongs, and everything else it would change."
      />
    {:else}
      <Loaded of={proposal} lines={8}>
        {#snippet children(p)}
          <div
            class="flex flex-wrap items-center gap-x-4 gap-y-1 border-b border-line px-4 py-3 {p.state ===
            'already'
              ? 'bg-good-wash'
              : 'bg-note-wash'}"
          >
            <span class="text-lg font-semibold {p.state === 'already' ? 'text-good' : 'text-note'}">
              {headline(p)}
            </span>
            <span class="text-sm">
              {#if p.state === 'already'}No rule is needed.
              {:else}
                A rule goes into {p.scope}, {sectionName[p.section].toLowerCase()}{#if p.before}, before
                  <RuleName rule={p.before} {on} />{:else}, at the end{/if}.
              {/if}
            </span>
            <span class="flex-1"></span>
            <Export
              small
              name="request-{wish.name}"
              subject={() => ({ type: 'given', document: document(p, wish) })}
            />
          </div>
          {#if found}<p class="m-0 border-b border-line px-4 py-2 text-sm text-soft">{found}</p>{/if}

          {#if p.advice.length}
            <div class="flex flex-col gap-2 border-b border-line p-4">
              {#each p.advice as a, i (i)}<Notice tone={a.serious ? 'warn' : 'plain'}>{a.text}</Notice>{/each}
            </div>
          {/if}

          <Section
            title="What happens to it today"
            note={plural(p.today.decided.length, 'rule')}
            open={p.state !== 'missing'}
          >
            <DecidedList decided={p.today.decided} {on} first={12} />
          </Section>

          {#if p.state !== 'already'}
            <Section title="A new rule" note={wish.name}>
              {#if p.effect.equivalent}
                <p class="m-0 mb-2 text-sm text-soft">
                  It would change nothing, because rules before it decide everything it could match.
                </p>
              {:else}
                <div class="label">What it changes, exactly</div>
                <TrafficChange change={p.effect} before={on} />
              {/if}
              <div class="mt-3">
                <Operations
                  title={wish.name}
                  operations={p.operations}
                  undo={p.undo.map((o) => o.command)}
                  snapshot={on.snapshot ?? workspace.outline?.snapshot.id ?? 0}
                  source={on.source}
                />
              </div>
            </Section>
            {#each p.extend as x, i (i)}
              {const breaks = $derived(x.advice.some((a) => a.serious))}
              <Section
                title="Or extend {x.rule.name}"
                note="{x.field}: {x.values.join(', ')}{breaks ? ', which goes against a guardrail' : ''}"
                open={false}
              >
                <p class="m-0 mb-1 text-sm">
                  <RuleName rule={x.rule} {on} /> would do the same with {x.values.join(', ')} added to its {x.field}.
                </p>
                {#if x.advice.length}
                  <div class="my-2 flex flex-col gap-2">
                    {#each x.advice as a, k (k)}
                      <Notice tone={a.serious ? 'warn' : 'plain'}>{a.text}</Notice>
                    {/each}
                  </div>
                {/if}
                <TrafficChange change={x.effect} before={on} />
                <div class="mt-3">
                  <Operations
                    title="{x.rule.name}: {x.field}"
                    operations={x.operations}
                    undo={x.undo.map((o) => o.command)}
                    snapshot={on.snapshot ?? workspace.outline?.snapshot.id ?? 0}
                    source={on.source}
                  />
                </div>
              </Section>
            {/each}
            <Section title="Try it with real sessions" open={false}>
              {const x = $derived(extended(p))}
              {#if p.extend.length}
                <div class="mb-3 max-w-96">
                  <Field label="What to try">
                    <select class="field" bind:value={way}>
                      <option value="">The new rule {wish.name}</option>
                      {#each p.extend as e (e.rule.name)}
                        <option value={e.rule.name}>{e.rule.name}, extended</option>
                      {/each}
                    </select>
                  </Field>
                </div>
              {/if}
              <Replay
                trial={{ type: 'wish', wish, extend: x?.rule.at ?? null }}
                places={[on]}
                filter={x?.log ?? p.log}
              />
            </Section>
          {/if}
        {/snippet}
      </Loaded>
    {/if}
  </div>
</div>
