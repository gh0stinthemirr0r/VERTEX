<script lang="ts">
  // Rules and objects that can go. The policy without them is proven to treat
  // every session as before, in this place and in every place below it.
  import Eraser from '@lucide/svelte/icons/eraser';
  import type { Cleanup, CleanupOptions, CleanupReason, CleanupRequest, On, RuleRef } from '$lib/contract';
  import { kindOf, plural, sentence, verdictAbout, type Tone } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import ObjectName from '../../parts/ObjectName.svelte';
  import Operations from '../../parts/Operations.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Grow from '../../ui/Grow.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Section from '../../ui/Section.svelte';
  import Switch from '../../ui/Switch.svelte';

  let { on }: { on: On } = $props();

  let options = $state<CleanupOptions>({
    shadowed: true,
    redundant: true,
    expired: true,
    disabled: false,
    objects: true,
    disableOnly: false,
  });
  let keep = $state<{ at: RuleRef; name: string }[]>([]);
  const everywhere = $derived(router.values.all === '1');
  const request = $derived<CleanupRequest>({
    on,
    everywhere,
    options: $state.snapshot(options),
    keep: keep.map((k) => k.at),
  });
  const cleanup = query('change.cleanup', () => request);

  const several = $derived((workspace.outline?.scopes.length ?? 0) > 1);
  const choices: [keyof CleanupOptions, string, string][] = [
    ['shadowed', 'Shadowed rules', verdictAbout.shadowed],
    ['redundant', 'Redundant rules', verdictAbout.redundant],
    ['expired', 'Expired rules', 'Their schedule has ended.'],
    ['disabled', 'Rules that are switched off', 'They do nothing, but somebody may want them back.'],
    ['objects', 'Unused objects', 'Nothing refers to them, or nothing will once these rules are gone.'],
  ];
  const tones: Record<CleanupReason, Tone> = {
    shadowed: 'bad',
    redundant: 'warn',
    expired: 'warn',
    disabled: 'plain',
  };
  const kinds = $derived.by(() => {
    const n = new Map<string, typeof objects>();
    const objects = cleanup.data?.plan.objects ?? [];
    for (const o of objects) n.set(o.kind, [...(n.get(o.kind) ?? []), o]);
    return [...n];
  });

  $effect(() => {
    const p = cleanup.data?.plan;
    if (!p) return;
    trail.add({
      kind: 'cleanup',
      title: `Clean up ${everywhere ? 'every place' : workspace.place}`,
      text: `${plural(p.rules.length, 'rule')} and ${plural(p.objects.length, 'object')} can go.`,
      path: 'change/cleanup',
      values: { all: everywhere },
    });
  });
</script>

<div class="panes panes-early">
  <aside
    class="scroll flex shrink-0 flex-col gap-3 border-b border-line p-4 @2xl:w-64 @4xl:w-72 @2xl:border-r @2xl:border-b-0"
    aria-label="What to look for"
  >
    {#if several}
      <Choice
        label="Where to look"
        value={everywhere ? 'all' : 'here'}
        options={[
          { value: 'here', name: 'Only here' },
          { value: 'all', name: 'Every place' },
        ]}
        onchange={(v) => router.set({ all: v === 'all' })}
      />
    {/if}
    <div class="label">What may go</div>
    {#each choices as [id, name, hint] (id)}
      <Switch bind:checked={options[id]} {hint}>{name}</Switch>
    {/each}
    <div class="label mt-2">How</div>
    <Switch
      bind:checked={options.disableOnly}
      hint="Easier to take back. Delete them once nobody has missed them."
    >
      Only switch rules off
    </Switch>
    {#if keep.length}
      <div class="label mt-2">Stays in any case</div>
      {#each keep as k (k.name)}
        <div class="flex items-center gap-2 text-sm">
          <span class="min-w-0 flex-1 truncate">{k.name}</span>
          <Button small kind="quiet" onclick={() => (keep = keep.filter((x) => x !== k))}>May go</Button>
        </div>
      {/each}
    {/if}
  </aside>

  <div class="scroll min-w-0 flex-1">
    <Loaded of={cleanup} lines={8}>
      {#snippet children(c)}
        {const p = $derived(c.plan)}
        {#if !p.rules.length && !p.objects.length}
          {@render elsewhere(c)}
          <div class="h-72">
            <Empty
              icon={Eraser}
              title="Nothing to clean up"
              text="No rule or object written {everywhere
                ? 'in this configuration'
                : `in ${c.scope}`} was found that can go without changing anything."
            />
          </div>
        {:else}
          <div
            class="flex flex-wrap items-center gap-x-4 gap-y-1 border-b border-line px-4 py-3 {p.proven
              ? 'bg-good-wash'
              : 'bg-warn-wash'}"
          >
            <span class="text-lg font-semibold {p.proven ? 'text-good' : 'text-warn'}">
              {plural(p.rules.length, 'rule')} and {plural(p.objects.length, 'object')} can go
            </span>
            <span class="text-sm">
              {#if p.proven}
                Proven: no session is treated differently in {p.checked.join(', ')}.
              {:else}
                This could not be proven for every session. Look at each of them.
              {/if}
            </span>
            <span class="flex-1"></span>
            <Export small name="{workspace.place}-cleanup" subject={() => ({ type: 'cleanup', request })} />
          </div>
          {@render elsewhere(c)}
        {/if}
        {#if p.rules.length}
          <Section title="Rules" note={p.rules.length}>
            <Grow items={p.rules} first={60}>
              {#snippet children(r)}
                <div class="flex items-center gap-2 border-b border-line py-1.5 text-sm last:border-b-0">
                  <span class="w-24 shrink-0">
                    <Badge tone={tones[r.reason]}>{sentence(r.reason)}</Badge>
                  </span>
                  <span class="min-w-0 flex-1 truncate font-medium"><RuleName rule={r.rule} {on} /></span>
                  {#if everywhere}<span class="shrink-0 text-xs text-soft">
                      {c.places[r.rule.at.scope]}
                    </span>{/if}
                  <Button
                    small
                    kind="quiet"
                    hint="Leave this rule out and work it out again"
                    onclick={() => (keep = [...keep, { at: r.rule.at, name: r.rule.name }])}
                  >
                    Keep
                  </Button>
                </div>
              {/snippet}
            </Grow>
          </Section>
        {/if}
        {#if p.objects.length}
          <Section title="Objects" note={p.objects.length}>
            {#each kinds as [kind, objects] (kind)}
              <div class="flex gap-3 border-b border-line py-1.5 text-sm last:border-b-0">
                <span class="w-36 shrink-0 text-soft">{sentence(kindOf({ kind }))}</span>
                <span class="flex min-w-0 flex-1 flex-wrap gap-x-3 gap-y-1">
                  {#each objects as o (`${o.scope}.${o.name}`)}<ObjectName object={o} {on} />{/each}
                </span>
              </div>
            {/each}
          </Section>
        {/if}
        {#if p.kept.length}
          <Section title="Looked as if they could go, but are needed" note={p.kept.length} open={false}>
            {#each p.kept as k (`${k.rule.at.scope}.${k.rule.at.section}.${k.rule.at.index}`)}
              <div class="flex flex-wrap gap-x-2 border-b border-line py-1.5 text-sm last:border-b-0">
                <RuleName rule={k.rule} {on} /><span class="text-soft">{k.why}</span>
              </div>
            {/each}
          </Section>
        {/if}
        {#if c.operations.length}
          <Section title="The change">
            <Operations
              title="Clean up {c.scope}"
              operations={c.operations}
              undo={p.rollback}
              snapshot={c.snapshot}
              source={on.source}
            />
          </Section>
        {/if}
      {/snippet}
    </Loaded>
  </div>
</div>

{#snippet elsewhere(c: Cleanup)}
  {const rules = $derived(c.plan.elsewhere)}
  {#if rules.length}
    <div class="border-b border-line p-4">
      <Notice
        title="{plural(rules.length, 'rule')} without effect here {rules.length === 1
          ? 'is'
          : 'are'} written in another place"
      >
        {rules.map((r) => `${r.rule.name} (${c.places[r.rule.at.scope] ?? ''})`).join(', ')}
        {#snippet actions()}
          <Button small onclick={() => router.set({ all: true })}>Look at every place</Button>
        {/snippet}
      </Notice>
    </div>
  {/if}
  {const pushed = $derived(c.plan.pushed)}
  {#if pushed.length}
    <div class="border-b border-line p-4">
      <Notice
        title="{plural(pushed.length, 'rule')} without effect here {pushed.length === 1
          ? 'comes'
          : 'come'} from Panorama"
      >
        They can only go there: {pushed.map((r) => r.rule.name).join(', ')}
      </Notice>
    </div>
  {/if}
{/snippet}
