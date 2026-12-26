<script lang="ts">
  // Goes through a procedure on one device. Every piece of evidence speaks for
  // or against a cause, and the likeliest one is on the right at any time.
  import Check from '@lucide/svelte/icons/check';
  import Minus from '@lucide/svelte/icons/minus';
  import Plus from '@lucide/svelte/icons/plus';
  import { untrack } from 'svelte';
  import type { Conclusion, Runbook, StepResult } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { gradeTone, plural } from '$lib/format';
  import { router } from '$lib/router.svelte';
  import { call, RpcFault } from '$lib/rpc';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Code from '../../ui/Code.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Fold from '../../ui/Fold.svelte';
  import Meter from '../../ui/Meter.svelte';
  import Section from '../../ui/Section.svelte';
  import Spinner from '../../ui/Spinner.svelte';

  let { book }: { book: Runbook } = $props();

  let inputs = $state<Record<string, string>>(
    untrack(() => Object.fromEntries(book.inputs.map((i) => [i.id, router.values[`in.${i.id}`] ?? '']))),
  );
  let run = '';
  let at = $state(-1);
  let results = $state.raw<StepResult[]>([]);
  let conclusion = $state.raw<Conclusion>();
  let fault = $state.raw<RpcFault>();
  const busy = $derived(at >= 0);
  const ready = $derived(book.inputs.every((i) => i.optional || inputs[i.id]?.trim()));
  const most = $derived(Math.max(1, ...(conclusion?.suspects ?? []).map((s) => s.score)));

  const names = (ids: string[]) =>
    ids.map((id) => book.causes.find((c) => c.id === id)?.title ?? id).join(', ');

  async function start() {
    const mine = crypto.randomUUID();
    const source = device.id;
    run = mine;
    results = [];
    conclusion = undefined;
    fault = undefined;
    const given = Object.fromEntries(Object.entries(inputs).map(([k, v]) => [k, v.trim()]));
    try {
      for (let step = 0; step < book.steps.length; step++) {
        at = step;
        const r = await call('runbooks.step', { run: mine, source, runbook: book.id, step, inputs: given });
        if (run !== mine) return;
        results = [...results, r];
        conclusion = await call('runbooks.conclude', { runbook: book.id, results });
        if (run !== mine) return;
      }
      const first = conclusion?.suspects[0];
      trail.add({
        kind: 'procedure',
        title: `${book.title}, ${workspace.sourceName(source)}`,
        text: first
          ? `Most likely: ${first.cause.title}. ${first.evidence.join('. ')}`
          : 'No cause was found.',
        path: 'diagnose',
        values: {
          id: book.id,
          source,
          ...Object.fromEntries(Object.entries(given).map(([k, v]) => [`in.${k}`, v])),
        },
        lab: workspace.fromLab(source),
      });
    } catch (e) {
      if (run === mine) fault = RpcFault.from(e);
    }
    if (run === mine) at = -1;
  }
  function stop() {
    run = '';
    at = -1;
  }
  $effect(() => () => (run = ''));
</script>

<div class="flex flex-wrap items-start gap-x-4 gap-y-2 border-b border-line px-4 py-3">
  <div class="min-w-0 flex-1 basis-96">
    <button type="button" class="link text-xs" onclick={() => router.set({ id: null })}>
      All procedures
    </button>
    <h2 class="heading m-0 text-lg">{book.title}</h2>
    <p class="text m-0 text-sm text-soft">{book.symptoms.join('. ')}.</p>
  </div>
  <form
    class="flex flex-wrap items-end gap-2"
    onsubmit={(e) => {
      e.preventDefault();
      void start();
    }}
  >
    {#each book.inputs as i (i.id)}
      <Field label={i.optional ? `${i.label} (optional)` : i.label} class="w-40">
        <input class="field" placeholder={i.example} bind:value={inputs[i.id]} disabled={busy} />
      </Field>
    {/each}
    <DevicePicker
      single
      label="Device"
      of={workspace.devices}
      bind:chosen={() => (device.id ? [device.id] : []), ([id]) => device.choose(id)}
    />
    {#if busy}<Button onclick={stop}>Stop</Button>
    {:else}<Button type="submit" kind="main" disabled={!ready || !device.id}>
        {results.length ? 'Go through it again' : 'Start'}
      </Button>{/if}
  </form>
</div>
<div class="panes panes-early">
  <div class="scroll min-w-0 flex-1 p-4">
    {#if fault}<div class="mb-3"><FaultNote {fault} retry={() => void start()} /></div>{/if}
    <ol class="m-0 flex list-none flex-col gap-3 p-0">
      {#each book.steps as s, i (i)}
        {const r = $derived(results.find((x) => x.step === i))}
        <li class="card p-3 {at === i ? 'border-accent' : ''}">
          <div class="flex gap-3">
            <span
              class="mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-semibold {r
                ? 'bg-accent-wash text-accent'
                : 'bg-raised text-soft'}"
            >
              {#if at === i}<Spinner size={14} />{:else if r}<Check size={14} strokeWidth={2.5} />{:else}{i +
                  1}{/if}
            </span>
            <div class="min-w-0 flex-1">
              <h3 class="m-0 text-sm font-semibold">{s.title}</h3>
              <p class="text m-0 text-sm text-soft">{s.why}</p>
              {#if r}
                {#if r.hits.length}
                  <ul class="m-0 mt-2 list-none p-0 text-sm">
                    {#each r.hits as h, k (k)}
                      <li class="flex items-start gap-2 py-0.5">
                        <span class="mt-0.5 shrink-0 {h.points.length ? 'text-warn' : 'text-good'}">
                          {#if h.points.length}<Plus size={14} />{:else}<Minus size={14} />{/if}
                        </span>
                        <span class="text">
                          {h.says}.
                          <span class="text-soft">
                            {#if h.points.length}Speaks for: {names(h.points)}.{/if}
                            {#if h.against.length}Speaks against: {names(h.against)}.{/if}
                          </span>
                        </span>
                      </li>
                    {/each}
                  </ul>
                {:else}
                  <p class="m-0 mt-2 text-sm text-soft">Nothing here speaks for or against a cause.</p>
                {/if}
                {#if r.health.length}
                  <div class="mt-2 flex flex-col gap-1">
                    {#each r.health as h (h.id)}
                      <div class="flex items-baseline gap-2 text-sm">
                        <Badge tone={gradeTone[h.grade]}>{h.title}</Badge>
                        <span class="text min-w-0 text-soft">{h.summary}</span>
                      </div>
                    {/each}
                  </div>
                {/if}
                {#each r.outputs as o, k (k)}
                  <Fold class="mt-2">
                    {#snippet line()}
                      <span class="truncate font-mono text-xs text-soft">{o.command}</span>
                    {/snippet}
                    <div class="mt-1">
                      {#if o.console}
                        <p class="text m-0 text-sm text-soft">
                          This command exists only at the console.
                          <button
                            type="button"
                            class="link"
                            onclick={() => router.go('terminal', { device: device.id })}
                          >
                            Open a console
                          </button>
                        </p>
                      {:else if o.error}<p class="m-0 text-sm text-bad">{o.error}</p>
                      {:else}<Code text={o.text || 'The answer is empty.'} label={o.command} />{/if}
                    </div>
                  </Fold>
                {/each}
                {#if s.then}<p class="text m-0 mt-2 border-l-2 border-edge pl-2 text-sm text-soft">
                    {s.then}
                  </p>{/if}
              {:else if s.commands.length}
                <p class="m-0 mt-1 font-mono text-xs text-faint">{s.commands.join(', ')}</p>
              {/if}
            </div>
          </div>
        </li>
      {/each}
    </ol>
  </div>
  <aside
    class="scroll shrink-0 border-t border-line @2xl:w-72 @4xl:w-96 @2xl:border-t-0 @2xl:border-l"
    aria-label="Possible causes"
    aria-live="polite"
  >
    {#if conclusion}
      <Section title={busy ? 'So far' : 'Most likely'} note={plural(conclusion.suspects.length, 'cause')}>
        {#each conclusion.suspects as s, i (s.cause.id)}
          <div class="border-b border-line py-2.5 last:border-b-0">
            <div class="mb-1 {i === 0 ? 'text-base font-semibold' : 'text-sm font-medium'}">
              {s.cause.title}
            </div>
            <Meter share={s.score / most} label="Weight of the evidence" tone={i === 0 ? 'warn' : 'plain'} />
            <ul class="text m-0 mt-1.5 list-disc pl-4 text-sm text-soft">
              {#each s.evidence as e, k (k)}<li>{e}</li>{/each}
            </ul>
            {#if i < 2}
              <p class="text m-0 mt-1.5 text-sm">
                <span class="font-medium">What to do:</span>
                {s.cause.fix}
              </p>
            {/if}
          </div>
        {:else}
          <p class="m-0 text-sm text-soft">
            {busy
              ? 'Nothing speaks for a cause yet.'
              : 'Nothing that was read speaks for any of these causes.'}
          </p>
        {/each}
      </Section>
      {#if conclusion.unlikely.length}
        <Section title="Unlikely" note={conclusion.unlikely.length} open={false}>
          {#each conclusion.unlikely as c (c.id)}<div class="py-0.5 text-sm text-soft">{c.title}</div>{/each}
        </Section>
      {/if}
      {#if conclusion.open.length}
        <Section
          title="Not settled"
          note={conclusion.open.length}
          open={!busy && !conclusion.suspects.length}
        >
          {#each conclusion.open as c (c.id)}
            <div class="py-1 text-sm">
              <div>{c.title}</div>
              <div class="text text-xs text-soft">{c.fix}</div>
            </div>
          {/each}
        </Section>
      {/if}
    {:else}
      <Section title="What it can be" note={book.causes.length || null}>
        {#each book.causes as c (c.id)}<div class="py-0.5 text-sm">{c.title}</div>{/each}
      </Section>
      <p class="text px-3 py-3 text-xs text-faint">
        Only questions are asked. Nothing is changed on the device.
      </p>
    {/if}
  </aside>
</div>
