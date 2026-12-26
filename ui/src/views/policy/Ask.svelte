<script lang="ts">
  // A question about any amount of traffic, or about everything one host may
  // do. The answer covers all of it, not a sample.
  import type { Answer, On, ReportSubject } from '$lib/contract';
  import { plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DecidedList from '../../parts/DecidedList.svelte';
  import Export from '../../parts/Export.svelte';
  import Question, { fromValues, inWords, isEmpty, nothing, toValues } from '../../parts/Question.svelte';
  import Tokens from '../../parts/Tokens.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Field from '../../ui/Field.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Switch from '../../ui/Switch.svelte';

  let { on }: { on: On } = $props();

  type Mode = 'traffic' | 'host';
  const mode = $derived<Mode>(router.values.by === 'host' || router.values.host ? 'host' : 'traffic');
  let question = $state(nothing());
  let hosts = $state<string[]>([]);
  let zones = $state<string[]>([]);

  $effect(() => {
    question = fromValues(router.values);
    hosts = router.values.host ? [router.values.host] : [];
    zones = router.values.zone ? [router.values.zone] : [];
  });

  const asked = $derived(fromValues(router.values));
  const about = $derived(mode === 'traffic' && !isEmpty(asked) ? { on, question: asked } : null);
  const traffic = query('policy.ask', () => about);
  const host = $derived(router.values.host ?? '');
  const from = $derived(
    mode === 'host' && host
      ? { on, host, ...(router.values.zone ? { zone: router.values.zone } : {}) }
      : null,
  );
  const reachable = query('policy.reachable', () => from);
  const subject = (): ReportSubject | null =>
    from ? { type: 'reachable', request: from } : about && { type: 'ask', request: about };
  const answer = $derived(mode === 'host' ? reachable : traffic);
  const open = $derived(mode === 'host' ? !!host : !isEmpty(asked));

  const allowed = (a: Answer) => a.decided.filter((d) => d.action === 'allow');
  const blocked = (a: Answer) => a.decided.filter((d) => d.action !== 'allow');
  const unplaced = (a: Answer) =>
    `No route here tells where ${a.nowhere.join(' and ')} ${a.nowhere.length === 1 ? 'is' : 'are'}, so this is about every zone.`;
  /** The same words as in a file about it. What is not listed may be decided otherwise. */
  function verdict(a: Answer): string {
    if (!allowed(a).length) return a.complete ? 'None of it is allowed' : 'Nothing listed here is allowed';
    if (blocked(a).length) return 'Part of it is allowed';
    return a.complete ? 'All of it is allowed' : 'At least part of it is allowed';
  }

  $effect(() => {
    const a = answer.data;
    if (!a || answer.loading || !open) return;
    const rules = [...new Set(allowed(a).flatMap((d) => (d.rule ? [d.rule.name] : [])))].join(', ');
    // For a host only the rules that allow something were looked for.
    const text =
      mode === 'traffic'
        ? `${verdict(a)}${rules && ` by ${rules}`}.`
        : rules
          ? `${plural(allowed(a).length, 'rule allows', 'rules allow')} it something: ${rules}.`
          : 'No rule allows it anything.';
    trail.add({
      kind: 'question',
      title: mode === 'host' ? `What ${host} may reach` : inWords(asked),
      text,
      path: 'policy/ask',
      values: mode === 'host' ? { by: 'host', host, zone: router.values.zone } : toValues(asked),
    });
  });

  // The zones make the examples fit this place.
  const matrix = query('policy.matrix', () => (open ? null : on));
  const examples = $derived.by(() => {
    const known = matrix.data?.zones ?? [];
    const guest = known.find((z) => /guest/i.test(z));
    const inside = known.find((z) => /inside|trust|server/i.test(z) && !/un/i.test(z));
    return [
      ...(guest && inside
        ? [{ name: `Can ${guest} reach ${inside}?`, question: { ...nothing(), from: [guest], to: [inside] } }]
        : []),
      { name: 'Who can use remote desktop?', question: { ...nothing(), applications: ['ms-rdp'] } },
      { name: 'Who reaches 10.0.0.0/8?', question: { ...nothing(), destination: ['10.0.0.0/8'] } },
      { name: 'Who may send mail out?', question: { ...nothing(), services: ['tcp/25'] } },
    ];
  });
</script>

<div class="scroll min-h-0 flex-1">
  <form
    class="flex flex-col gap-3 border-b border-line p-4"
    onsubmit={(e) => {
      e.preventDefault();
      if (mode === 'host') router.set({ by: 'host', host: hosts[0] ?? null, zone: zones[0] ?? null });
      else router.set({ ...toValues(question), host: null, by: null });
    }}
  >
    <Choice
      label="What to ask about"
      value={mode}
      options={[
        { value: 'traffic', name: 'Traffic' },
        { value: 'host', name: 'One host' },
      ]}
      onchange={(m) =>
        router.set({ by: m === 'host' ? 'host' : null, host: null, zone: null, ...toValues(nothing()) })}
    />
    {#if mode === 'host'}
      <div class="grid max-w-3xl grid-cols-2 gap-4">
        <Field label="Address of the host" group>
          <Tokens
            label="Address of the host"
            field="address"
            single
            placeholder="10.20.0.15 or an object"
            bind:values={hosts}
          />
        </Field>
        <Field label="Its zone" hint="Worked out from the routes when empty" group>
          <Tokens label="Its zone" field="zone" single placeholder="automatic" bind:values={zones} />
        </Field>
      </div>
    {:else}
      <Question bind:question />
    {/if}
    <div class="flex items-center gap-2">
      <Button kind="main" type="submit" busy={answer.loading}>Work it out</Button>
      {#if mode === 'traffic'}
        <Switch
          checked={!question.resident}
          hint="A host can forge its source address. Normally only addresses that live behind the zones you name are counted."
          onchange={(v) => (question.resident = !v)}
        >
          Count forged addresses too
        </Switch>
      {/if}
      <span class="text-xs text-soft">Empty fields mean anything. The answer covers all of it.</span>
    </div>
  </form>

  {#if !open}
    <div class="p-4">
      {#if mode === 'traffic'}
        <div class="label mb-1.5">For example</div>
        <div class="flex flex-wrap gap-2">
          {#each examples as e (e.name)}
            <Button small onclick={() => router.set(toValues(e.question))}>{e.name}</Button>
          {/each}
        </div>
      {:else}
        <p class="m-0 text-sm text-soft">Name one host to see everything it may reach, rule by rule.</p>
      {/if}
    </div>
  {:else}
    <Loaded of={answer}>
      {#snippet children(a)}
        <div class="px-4 py-3">
          <div class="flex items-center gap-2">
            <h2 class="heading m-0">{mode === 'host' ? `What ${host} may reach` : verdict(a)}</h2>
            <span class="text-sm text-soft">
              {plural(allowed(a).length, 'rule')} allowing{mode === 'host'
                ? ''
                : `, ${plural(blocked(a).length, 'rule')} blocking`}
            </span>
            <span class="flex-1"></span>
            <Export
              name="{workspace.place}-{mode === 'host' ? `reach-of-${host}` : 'who-reaches-what'}"
              {subject}
            />
          </div>
          {#if a.nowhere.length}
            <p class="m-0 mt-1 text-sm text-soft">{unplaced(a)}</p>
          {/if}
          <DecidedList decided={a.decided} {on} />
          {#if !a.decided.length}
            <p class="m-0 mt-2 text-sm text-soft">
              {mode === 'host' ? 'No rule allows it anything.' : 'There is no such traffic.'}
            </p>
          {/if}
          {#if !a.complete}
            <p class="mt-2 text-xs text-soft">
              Too many parts to list all of them. Ask about less traffic to see the rest.
            </p>
          {/if}
        </div>
      {/snippet}
    </Loaded>
  {/if}
</div>
