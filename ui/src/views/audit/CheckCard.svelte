<script lang="ts">
  // One check that failed: why it matters, what to do, and every finding.
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import type { CheckResult, Finding, On, Severity } from '$lib/contract';
  import { firstOf, plural, sentence, severityTone, today } from '$lib/format';
  import { action } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import ObjectName from '../../parts/ObjectName.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Code from '../../ui/Code.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Fold from '../../ui/Fold.svelte';
  import Grow from '../../ui/Grow.svelte';

  interface Props {
    result: CheckResult;
    /** Names of what the findings are about. */
    subjects: string[];
    worst: Severity | undefined;
    on: On;
    open: boolean;
    onaccepted: () => void;
  }
  let { result: r, subjects, worst, on, open, onaccepted }: Props = $props();

  let element = $state<HTMLElement>();
  $effect(() => {
    if (open) element?.scrollIntoView({ block: 'nearest' });
  });

  interface Row {
    finding: Finding;
    /** Which findings it stands for, and the firewall of each. */
    of: number[];
    firewalls: string[];
  }
  /** What is the same on several firewalls stands in one row. */
  const rows = $derived.by<Row[]>(() => {
    const out: Row[] = [];
    const known = new Map<string, Row>();
    for (const [i, finding] of r.findings.entries()) {
      const s = finding.subject;
      const firewall = s.type === 'setting' ? s.firewall : null;
      const key = s.type === 'setting' && [s.path, finding.severity, finding.detail, ...finding.commands];
      const same = firewall && key && known.get(JSON.stringify(key));
      if (same) {
        same.of.push(i);
        same.firewalls.push(firewall);
        continue;
      }
      const row = { finding, of: [i], firewalls: firewall ? [firewall] : [] };
      out.push(row);
      if (firewall) known.set(JSON.stringify(key), row);
    }
    return out;
  });

  /** A template is changed once, for all its firewalls. */
  const commands = $derived([...new Set(r.findings.flatMap((f) => f.commands))]);

  let chosen = $state.raw(new Set<number>());
  let accepting = $state(false);
  let reason = $state('');
  let until = $state('');
  const accept = action('audit.accept', { quiet: true });

  const tick = (of: number[], yes: boolean) => {
    const next = new Set(chosen);
    for (const i of of) {
      if (yes) next.add(i);
      else next.delete(i);
    }
    chosen = next;
  };

  async function save() {
    const done = await accept.run({
      source: on.source,
      check: r.check.id,
      subjects: [...chosen].map((i) => subjects[i] ?? '').filter(Boolean),
      reason: reason.trim(),
      ...(until ? { until } : {}),
    });
    if (!done) return;
    accepting = false;
    chosen = new Set();
    reason = '';
    onaccepted();
  }
</script>

<article class="border-b border-line" bind:this={element}>
  <button
    type="button"
    class="flex w-full items-center gap-2.5 px-3 py-2.5 text-left hover:bg-hover"
    aria-expanded={open}
    onclick={() => router.set({ check: open ? null : r.check.id })}
  >
    <ChevronRight size={14} class="shrink-0 text-faint transition-transform {open ? 'rotate-90' : ''}" />
    <span class="w-18 shrink-0">
      {#if worst}<Badge tone={severityTone[worst]}>{sentence(worst)}</Badge>{/if}
    </span>
    <span class="min-w-0 flex-1 truncate font-medium">{r.check.title}</span>
    <span class="text-xs text-faint">{sentence(r.check.area)}</span>
    <span class="num min-w-24 shrink-0 text-right text-sm text-soft">
      {plural(r.findings.length, 'finding')}
    </span>
  </button>
  {#if open}
    <div class="flex flex-col gap-3 pr-4 pb-4 pl-9">
      <div class="text flex flex-col gap-1 text-sm">
        <p class="m-0">{r.check.why}</p>
        <p class="m-0"><span class="font-medium">What to do:</span> {r.check.fix}</p>
        {#if r.check.references.length}
          <p class="m-0 text-xs text-faint">
            {r.check.references.map((x) => `${x.framework} ${x.control}`).join(', ')}
          </p>
        {/if}
      </div>
      <div class="card divide-y divide-line">
        <Grow items={rows} first={40}>
          {#snippet children({ finding: f, of, firewalls })}
            {const subject = $derived(subjects[of[0] ?? 0] ?? 'finding')}
            {const some = $derived(of.filter((i) => chosen.has(i)).length)}
            <div class="flex items-start gap-2.5 px-3 py-2 text-sm">
              <span class="pt-0.5">
                <Check
                  checked={some === of.length}
                  partly={some > 0 && some < of.length}
                  name="Choose {subject}{of.length > 1 ? ` and ${of.length - 1} more` : ''}"
                  onchange={(y) => tick(of, y)}
                />
              </span>
              <div class="min-w-0 flex-1">
                <div class="font-medium">
                  {#if f.subject.type === 'rule'}<RuleName rule={f.subject.rule} {on} />
                  {:else if f.subject.type === 'object'}<ObjectName object={f.subject.object} {on} />
                  {:else if f.subject.type === 'setting'}
                    <span class="font-mono text-xs break-words">{f.subject.path}</span>
                    {#if f.subject.line}<span class="num text-xs text-faint">line {f.subject.line}</span>{/if}
                  {:else}The policy as a whole{/if}
                </div>
                <div class="text-soft">{f.detail}</div>
                {#if firewalls.length === 1}<div class="text-xs text-faint">{firewalls[0]}</div>
                {:else if firewalls.length}
                  <Fold>
                    {#snippet line()}
                      <span class="min-w-0 truncate text-xs text-faint">{firstOf(firewalls, 6)}</span>
                    {/snippet}
                    <div class="mt-1 flex flex-wrap gap-x-4 gap-y-1">
                      {#each firewalls as name, k (name)}
                        {const i = $derived(of[k] ?? 0)}
                        <Check checked={chosen.has(i)} onchange={(y) => tick([i], y)}>{name}</Check>
                      {/each}
                    </div>
                  </Fold>
                {/if}
                {#if f.commands.length}
                  <Fold class="mt-1">
                    {#snippet line()}
                      <span class="text-xs text-accent">
                        {plural(f.commands.length, 'command')} to fix it
                      </span>
                    {/snippet}
                    <div class="mt-1">
                      <Code text={f.commands.join('\n')} language="set" label="Commands" most="12rem" />
                    </div>
                  </Fold>
                {/if}
              </div>
              {#if f.pushed}<span class="shrink-0 text-xs text-faint">from Panorama</span>{/if}
              {#if f.severity !== worst}<Badge tone={severityTone[f.severity]}>
                  {sentence(f.severity)}
                </Badge>{/if}
            </div>
          {/snippet}
        </Grow>
      </div>
      {#if r.findings.some((f) => f.pushed)}
        <p class="m-0 text-xs text-soft">
          What this firewall has from Panorama can only be changed there. Open the same rules in Panorama for
          the commands.
        </p>
      {/if}
      {#if r.unknown.length}
        <p class="m-0 text-xs text-soft">
          No template sets this for {firstOf(r.unknown, 6)}. They may have it themselves.
        </p>
      {/if}
      {#if r.note}<p class="m-0 text-xs text-soft">{r.note}</p>{/if}
      <div class="flex flex-wrap items-center gap-2">
        <Button
          small
          disabled={chosen.size === 0}
          hint="Take the chosen findings out of the score, with a reason"
          onclick={() => (accepting = true)}
        >
          Accept {chosen.size ? plural(chosen.size, 'finding') : 'findings'}
        </Button>
        {#if chosen.size < r.findings.length}
          <Button small kind="quiet" onclick={() => (chosen = new Set(r.findings.keys()))}>Choose all</Button>
        {:else}
          <Button small kind="quiet" onclick={() => (chosen = new Set())}>Choose none</Button>
        {/if}
      </div>
      {#if commands.length > 1}
        <Fold>
          {#snippet line()}
            <span class="text-sm text-accent">All {commands.length} commands together</span>
          {/snippet}
          <div class="mt-1.5"><Code text={commands.join('\n')} language="set" label="All commands" /></div>
        </Fold>
      {/if}
    </div>
  {/if}
</article>

<Dialog
  bind:open={accepting}
  title="Accept {plural(chosen.size, 'finding')}"
  about="They no longer count for the score of {workspace.sourceName(
    on.source,
  )}. The reason stays with them, and in the activity log."
  onsubmit={save}
>
  <div class="flex flex-col gap-3">
    <Field label="Reason"><textarea class="field h-20 py-1.5" bind:value={reason} required></textarea></Field>
    <Field label="Until" hint="Empty for no end. After this day they count again.">
      <input type="date" class="field w-44" bind:value={until} min={today()} />
    </Field>
    {#if accept.error}<FaultNote fault={accept.error} />{/if}
  </div>
  {#snippet actions()}
    <Button onclick={() => (accepting = false)}>Cancel</Button>
    <Button kind="main" type="submit" busy={accept.busy} disabled={!reason.trim()}>Accept</Button>
  {/snippet}
</Dialog>
