<script lang="ts">
  // The way of one session through one firewall, decision by decision.
  import ArrowRightLeft from '@lucide/svelte/icons/arrow-right-left';
  import Ban from '@lucide/svelte/icons/ban';
  import Check from '@lucide/svelte/icons/check';
  import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
  import FileSearch from '@lucide/svelte/icons/file-search';
  import KeyRound from '@lucide/svelte/icons/key-round';
  import Minus from '@lucide/svelte/icons/minus';
  import ShieldQuestionMark from '@lucide/svelte/icons/shield-question-mark';
  import type { LogEntry, On, Packet, StepStatus, Trace, TraceStage } from '$lib/contract';
  import { bytes, count, outcomeTone, plural, sentence, words } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { action } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import ActionMark from '../../parts/ActionMark.svelte';
  import RuleName from '../../parts/RuleName.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Code from '../../ui/Code.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Fold from '../../ui/Fold.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Section from '../../ui/Section.svelte';

  interface Props {
    trace: Trace;
    on: On;
    /** The firewall itself, if it can be asked. */
    device: string | null;
    liveRoutes: boolean;
    /** Follows another session instead. */
    onagain?: ((p: Packet) => void) | undefined;
    /** Asks for the routes the firewall has now, where that is possible. */
    onlive?: (() => void) | undefined;
    /** Goes on to a rule that lets the session through. */
    onrequest?: (() => void) | undefined;
  }
  let { trace: t, on, device, liveRoutes, onagain, onlive, onrequest }: Props = $props();

  const stages: Record<TraceStage, string> = {
    application: 'Application',
    ingress: 'Arrives',
    policyForwarding: 'Policy forwarding',
    route: 'Route',
    nat: 'NAT',
    routeAfterNat: 'Route after NAT',
    security: 'Security',
    decryption: 'Decryption',
  };
  const marks: Record<StepStatus, { icon: typeof Check; look: string; name: string }> = {
    passed: { icon: Check, look: 'bg-good-wash text-good', name: 'passed' },
    changed: { icon: ArrowRightLeft, look: 'bg-note-wash text-note', name: 'changed' },
    stopped: { icon: Ban, look: 'bg-bad-wash text-bad', name: 'stopped' },
    unclear: { icon: CircleQuestionMark, look: 'bg-warn-wash text-warn', name: 'unclear' },
    skipped: { icon: Minus, look: 'bg-raised text-faint', name: 'does not apply' },
  };
  const washes = {
    good: 'bg-good-wash',
    bad: 'bg-bad-wash',
    warn: 'bg-warn-wash',
    note: 'bg-note-wash',
    plain: 'bg-raised',
    trail: 'bg-raised',
    accent: 'bg-raised',
  };
  const inks = {
    good: 'text-good',
    bad: 'text-bad',
    warn: 'text-warn',
    note: 'text-note',
    plain: 'text-ink',
    trail: 'text-ink',
    accent: 'text-ink',
  };
  const tone = $derived(outcomeTone[t.outcome]);
  /** Only then does a rule help. */
  const refused = $derived(t.steps.some((s) => s.stage === 'security' && s.status === 'stopped'));

  const reachable = $derived(
    device ? workspace.sources.find((s) => s.id === device)?.state.reachable === true : false,
  );
  const confirm = action('trace.confirm');
  const evidence = action('trace.evidence');
  $effect(() => {
    void t;
    confirm.clear();
    evidence.clear();
  });
  const agreed = $derived(confirm.result?.checks.filter((c) => c.agrees === true).length ?? 0);

  const field = (l: LogEntry, ...names: string[]) => l.find(([k]) => names.includes(k))?.[1] ?? '';
  function open(l: LogEntry) {
    inspector.show({
      kind: 'record',
      title: field(l, 'rule') || 'Log entry',
      subtitle: field(l, 'time_generated', 'receive_time'),
      fields: l,
      ...(device ? { source: device } : {}),
    });
  }
</script>

<div class="{washes[tone]} flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3">
  <span class="text-xl font-semibold {inks[tone]}">{sentence(t.outcome)}</span>
  <span class="min-w-0 flex-1 text-sm">{t.summary}</span>
  {#if refused && onrequest}
    <Button
      small
      icon={KeyRound}
      hint="Work out the smallest rule that lets this session through"
      onclick={onrequest}
    >
      Request access
    </Button>
  {/if}
</div>

<div class="grid @4xl:grid-cols-[minmax(0,1.5fr)_minmax(18rem,1fr)]">
  <ol class="m-0 list-none border-line p-4 @4xl:border-r" aria-label="Decisions on the way">
    {#each t.steps as s, i (i)}
      {const m = $derived(marks[s.status])}
      <li class="relative flex gap-3 pb-4 last:pb-0">
        {#if i < t.steps.length - 1}<span class="absolute top-6 bottom-0 left-3 w-px bg-line"></span>{/if}
        <span class="z-1 grid size-6 shrink-0 place-items-center rounded-full {m.look}" title={m.name}>
          <m.icon size={13} />
        </span>
        <div class="min-w-0 flex-1 pt-0.5 {s.status === 'skipped' ? 'text-soft' : ''}">
          <div class="flex flex-wrap items-baseline gap-x-2">
            <span class="label w-28 shrink-0">{stages[s.stage]}</span>
            <span class="min-w-0 flex-1 text-sm font-medium">
              {#if s.rule && s.title.includes(`‘${s.rule.name}’`)}
                {const [before, after] = $derived(s.title.split(`‘${s.rule.name}’`))}
                {before}<RuleName rule={s.rule} {on} />{after}
              {:else}
                {s.title}
                {#if s.rule}<span class="ml-1 font-normal"><RuleName rule={s.rule} {on} /></span>{/if}
              {/if}
            </span>
          </div>
          {#each s.details as d, k (k)}
            <div class="pl-30 text-xs break-words text-soft">{d}</div>
          {/each}
        </div>
      </li>
    {/each}
  </ol>

  <div class="min-w-0">
    {#if t.caveats.length}
      <div class="p-3">
        <Notice tone="warn" title="What could change this">
          <ul class="m-0 list-disc pl-4">
            {#each t.caveats as c, i (i)}<li>{c}</li>{/each}
          </ul>
          {#if t.routesMissing && onlive}
            <div class="mt-2"><Button small onclick={onlive}>Use the routes it has now</Button></div>
          {/if}
        </Notice>
      </div>
    {/if}
    <Section title="The session">
      <Facts
        facts={[
          ['Comes in', [t.packet.from, t.ingress].filter(Boolean).join(', ')],
          ['Goes out', [t.packet.to, t.egress].filter(Boolean).join(', ')],
          ['Next hop', t.gateway, true],
          ['Application', t.packet.application],
          ['User', t.packet.user],
          ['URL category', t.packet.category],
          ['Sent as', t.sentSource !== t.packet.source && t.sentSource, true],
          [
            'Sent to',
            (t.sentDestination !== t.packet.destination || t.sentPort !== t.packet.port) &&
              `${t.sentDestination}${t.sentPort ? `:${t.sentPort}` : ''}`,
            true,
          ],
          ['Routes', liveRoutes ? 'as the firewall has them now' : 'as configured'],
        ]}
      />
    </Section>

    {#if t.nearMisses.length}
      <Section title="Rules that almost applied" note={t.nearMisses.length}>
        {#each t.nearMisses as n, i (i)}
          <div class="border-b border-line py-1.5 text-sm last:border-b-0">
            <div class="flex items-center gap-2">
              <ActionMark action={n.action} /><span class="min-w-0 truncate font-medium">
                <RuleName rule={n.rule} {on} />
              </span>
            </div>
            <div class="mt-0.5 text-xs text-soft">
              {words(n.field)} is <span class="font-mono text-ink">{n.got}</span>, it wants
              <span class="font-mono break-words text-ink">{n.wanted}</span>
            </div>
          </div>
        {/each}
      </Section>
    {/if}

    {#if onagain}
      <Section title="Try something else" open={false}>
        <div class="flex flex-wrap gap-2">
          <Button
            small
            onclick={() =>
              onagain({
                ...t.packet,
                source: t.packet.destination,
                destination: t.packet.source,
                from: null,
                to: null,
              })}
          >
            The other way round
          </Button>
          {#if t.sentDestination !== t.packet.destination}
            <Button
              small
              onclick={() =>
                onagain({
                  ...t.packet,
                  destination: t.sentDestination,
                  port: t.sentPort,
                  from: null,
                  to: null,
                })}
            >
              Straight to {t.sentDestination}
            </Button>
          {/if}
        </div>
      </Section>
    {/if}

    {#if device}
      <Section title="What the firewall says">
        {#if !reachable}
          <p class="m-0 text-sm text-soft">{workspace.sourceName(device)} does not answer right now.</p>
        {:else}
          <div class="flex flex-wrap gap-2">
            <Button
              small
              icon={ShieldQuestionMark}
              busy={confirm.busy}
              hint="Put the same questions to the firewall and compare the answers"
              onclick={() => void confirm.run({ device, trace: t })}
            >
              Compare with the firewall
            </Button>
            <Button
              small
              icon={FileSearch}
              busy={evidence.busy}
              hint="Look for sessions and log entries like this one"
              onclick={() => void evidence.run({ device, packet: t.packet })}
            >
              Find real sessions
            </Button>
          </div>
          {#if confirm.error}<div class="mt-2"><FaultNote fault={confirm.error} /></div>{/if}
          {#if confirm.result}
            <p class="mt-3 mb-1 text-sm">
              {agreed === confirm.result.checks.length
                ? 'It says the same.'
                : `It agrees on ${agreed} of ${confirm.result.checks.length} questions.`}
            </p>
            {#each confirm.result.checks as c, i (i)}
              <Fold open={!c.agrees} class="border-b border-line py-1.5 text-sm last:border-b-0">
                {#snippet line()}
                  <Badge tone={c.agrees === null ? 'plain' : c.agrees ? 'good' : 'bad'}>
                    {c.agrees === null ? 'No answer' : c.agrees ? 'Same' : 'Different'}
                  </Badge>
                  <span class="min-w-0 flex-1 truncate">{c.what}</span>
                {/snippet}
                <div class="mt-1.5 flex flex-col gap-1.5">
                  <Facts
                    facts={[
                      ['Worked out', c.expected, true],
                      ['It says', c.got, true],
                    ]}
                  />
                  <Code text={c.command} most="8rem" wrap label="Command" />
                </div>
              </Fold>
            {/each}
          {/if}
          {#if evidence.error}<div class="mt-2"><FaultNote fault={evidence.error} /></div>{/if}
          {#if evidence.result}
            {const e = $derived(evidence.result)}
            {#each e.problems as p, i (i)}<p class="mt-2 mb-0 text-xs text-warn">{p}</p>{/each}
            <div class="label mt-3 mb-1">{plural(e.sessions.length, 'open session')}</div>
            {#each e.sessions.slice(0, 8) as s (s.id)}
              <div class="flex items-baseline gap-2 border-b border-line py-1 text-xs last:border-b-0">
                <span class="min-w-0 flex-1 truncate font-mono">
                  {s.source}:{s.sourcePort} → {s.destination}:{s.destinationPort}
                </span>
                <span class="text-soft">{s.application}</span><span class="num text-faint">
                  {bytes(s.bytes)}
                </span>
              </div>
            {/each}
            {#if e.sessions.length > 8}
              <div class="mt-1 text-xs text-faint">and {count(e.sessions.length - 8)} more</div>
            {/if}
            <div class="label mt-3 mb-1">
              {e.older ? 'Latest log entries' : plural(e.logs.length, 'log entry', 'log entries')}
            </div>
            {#each e.logs.slice(0, 12) as l, i (i)}
              <button
                type="button"
                class="flex w-full items-baseline gap-2 border-b border-line py-1 text-left text-xs last:border-b-0 hover:bg-hover"
                onclick={() => open(l)}
              >
                <span class="num shrink-0 text-faint">{field(l, 'time_generated', 'receive_time')}</span>
                <span class="min-w-0 flex-1 truncate">{field(l, 'app')} by {field(l, 'rule')}</span>
                <span class="text-soft">{field(l, 'action')}</span>
              </button>
            {/each}
            {#if e.logs.length > 12 || e.older}
              <div class="mt-1 text-xs text-faint">
                {e.older ? 'and older ones' : `and ${count(e.logs.length - 12)} more`}
              </div>
            {/if}
            {#if e.filter}<div class="mt-2">
                <Code text={e.filter} most="6rem" wrap label="Filter for the firewall's own log" />
              </div>{/if}
          {/if}
        {/if}
      </Section>
    {/if}
  </div>
</div>
