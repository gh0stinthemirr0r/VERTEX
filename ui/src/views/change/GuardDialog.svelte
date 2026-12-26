<script lang="ts">
  // One statement about traffic, held against the open configuration while it
  // is being written.
  import type { Guard, GuardState, On } from '$lib/contract';
  import { guardName, guardTone } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import GuardLine from '../../parts/GuardLine.svelte';
  import Question, { isEmpty } from '../../parts/Question.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Popover from '../../ui/Popover.svelte';
  import Switch from '../../ui/Switch.svelte';

  interface Props {
    open: boolean;
    /** What to start from. */
    guard: Guard;
    on: On | null;
    onsaved: () => void;
  }
  let { open = $bindable(), guard, on, onsaved }: Props = $props();

  // svelte-ignore state_referenced_locally
  let g = $state($state.snapshot(guard) as Guard);
  let choosing = $state(false);
  const save = action('guards.save', { quiet: true });

  const scopes = $derived(
    (workspace.outline?.scopes ?? []).filter((s) => s.kind !== 'shared').map((s) => s.label ?? s.name),
  );
  const complete = $derived(!isEmpty(g.question));
  const tried = query('guards.check', () =>
    on && complete ? { on, everywhere: true, guards: [$state.snapshot(g) as Guard] } : null,
  );
  const order: GuardState[] = ['broken', 'unclear', 'holds', 'elsewhere'];
  const states = $derived(
    order
      .map((s) => [s, (tried.data ?? []).filter((r) => r.state === s)] as const)
      .filter(([, all]) => all.length),
  );
  const against = $derived((tried.data ?? []).filter((r) => r.state === 'broken' || r.state === 'unclear'));

  async function finish() {
    if (!(await save.run($state.snapshot(g) as Guard))) return;
    open = false;
    onsaved();
  }
</script>

<Dialog
  bind:open
  title={guard.id ? 'Change the guardrail' : 'New guardrail'}
  about="A statement that must stay true for all traffic, checked whenever a policy changes."
  width="60rem"
  onsubmit={() => void finish()}
>
  <Choice
    label="What must be true"
    bind:value={g.must}
    options={[
      { value: 'block', name: 'None of it may pass' },
      { value: 'allow', name: 'All of it must work' },
    ]}
  />
  <Question bind:question={g.question} />
  <div class="grid grid-cols-2 gap-4">
    <Field label="Name"><input class="field" placeholder="Visitors stay out" bind:value={g.name} /></Field>
    <Field label="Why it matters"><input class="field" bind:value={g.reason} /></Field>
  </div>
  <div class="flex flex-wrap items-center gap-x-6 gap-y-2">
    <Popover bind:open={choosing} label="Where it applies" class="w-64">
      {#snippet trigger({ toggle })}
        <Button small onclick={toggle}>
          {g.places.length ? `Only in ${g.places.join(', ')}` : 'Applies everywhere'}
        </Button>
      {/snippet}
      {#snippet children()}
        <div class="scroll flex max-h-72 flex-col gap-1.5 p-3">
          <p class="m-0 text-xs text-soft">Everywhere when nothing is chosen. Places below count too.</p>
          {#each [...new Set([...scopes, ...g.places])] as s (s)}
            <Check
              checked={g.places.includes(s)}
              onchange={(v) => (g.places = v ? [...g.places, s] : g.places.filter((x) => x !== s))}
            >
              {s}
            </Check>
          {/each}
        </div>
      {/snippet}
    </Popover>
    {#if g.must === 'block'}
      <Switch
        bind:checked={g.sameZone}
        hint="Hosts in one zone reach each other unless a rule says otherwise. This counts anyway when zones are named on both sides, or when the statement is about a single zone."
      >
        Within one zone too
      </Switch>
      <Switch
        checked={!g.question.resident}
        hint="A host can forge its source address. Normally a zone stands for the hosts that live behind it."
        onchange={(v) => (g.question.resident = !v)}
      >
        Forged addresses too
      </Switch>
    {/if}
  </div>

  {#if on && complete}
    <div class="rounded-md border border-line">
      <div class="flex min-h-9 flex-wrap items-center gap-2 px-3 py-1.5 text-sm">
        <span class="font-medium">Right now</span>
        {#each states as [s, all] (s)}
          <span class="flex items-center gap-1.5">
            <Badge tone={guardTone[s]}>{guardName[s]}</Badge>
            <span class="text-soft">{all.map((r) => r.place).join(', ')}</span>
          </span>
        {:else}
          <span class="text-soft">{tried.loading ? 'Working it out' : 'Applies nowhere here'}</span>
        {/each}
      </div>
      {#if against.length}
        <div class="scroll max-h-60 border-t border-line px-3">
          {#each against as r (r.place)}<GuardLine result={r} {on} bare />{/each}
        </div>
      {/if}
    </div>
  {/if}
  {#if tried.error}<FaultNote fault={tried.error} />{/if}
  {#if save.error}<FaultNote fault={save.error} />{/if}
  {#snippet actions()}
    <Button onclick={() => (open = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={save.busy} disabled={!complete}>Save</Button>
  {/snippet}
</Dialog>
