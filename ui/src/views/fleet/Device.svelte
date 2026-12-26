<script lang="ts">
  // One device: how it is, what it is made of, and what it is doing.
  import { untrack } from 'svelte';
  import Camera from '@lucide/svelte/icons/camera';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import SquareTerminal from '@lucide/svelte/icons/square-terminal';
  import { fleet } from '$lib/fleet.svelte';
  import { ago, count, date, dayStart, decimal, duration, today } from '$lib/format';
  import { attempt } from '$lib/query.svelte';
  import { RpcFault } from '$lib/rpc';
  import { href, router } from '$lib/router.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import AlertsOf from '../../parts/AlertsOf.svelte';
  import HealthList from '../../parts/HealthList.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Page from '../../ui/Page.svelte';
  import Progress from '../../ui/Progress.svelte';
  import Section from '../../ui/Section.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Interfaces from './Interfaces.svelte';
  import System from './System.svelte';

  let { id }: { id: string } = $props();

  const source = $derived(workspace.sources.find((s) => s.id === id));
  const looked = $derived(fleet.looked[id]);
  const check = $derived(looked?.check);
  const facts = $derived(check?.facts);
  type View = 'health' | 'interfaces' | 'system';
  const view = $derived((router.values.view as View | undefined) ?? 'health');

  $effect(() => {
    const known = !!source;
    untrack(() => {
      // An answer that is a few minutes old still says how it is.
      if (known && Date.now() - (looked?.at ?? 0) > 5 * 60_000) void fleet.check([id]);
    });
  });

  $effect(() => {
    if (!check?.facts || !source) return;
    const bad = check.health.filter((h) => h.grade === 'bad' || h.grade === 'attention');
    trail.add({
      kind: 'device',
      title: source.name,
      text: bad.length
        ? bad.map((h) => h.title).join(', ')
        : check.health.some((h) => h.grade === 'unknown')
          ? 'Everything that could be checked is in order.'
          : 'Everything is in order.',
      path: 'fleet',
      values: { device: id },
      lab: source.lab,
    });
  });

  async function keep() {
    const kept = await attempt('device.keep', { source: id, label: 'Before the change' });
    if (kept)
      toast.good(`Kept the state of ${source?.name}`, {
        action: { name: 'Compare later', run: () => router.go('change/kept') },
      });
  }
  async function watch(on: boolean) {
    await attempt('observe.switch', { sources: [id], on });
    await workspace.reload();
  }
  async function policy() {
    if (source) await workspace.open(source.id);
    router.go('policy');
  }

  const release = $derived.by(() => {
    const r = check?.release;
    if (!r) return null;
    const last = r.extendedUntil ?? r.standardUntil;
    if (r.standardUntil >= today()) return `standard support until ${date(dayStart(r.standardUntil))}`;
    return `${last >= today() ? 'extended support until' : 'out of support since'} ${date(dayStart(last))}`;
  });
</script>

{#if !source}
  <Page title="Fleet"><Empty title="This device is not connected any more" /></Page>
{:else}
  <Page title={workspace.plainName(source)} about={[source.model, source.version].filter(Boolean).join(', ')}>
    {#snippet actions()}
      {#if source.lab}<Badge tone="warn">LAB</Badge>{/if}
      <Switch checked={source.watched} onchange={(on) => void watch(on)}>Watch</Switch>
      <Button icon={SquareTerminal} onclick={() => router.go('terminal', { device: id })}>Console</Button>
      <Button icon={Camera} hint="To compare with after a change" onclick={() => void keep()}>
        Keep the state
      </Button>
      <Button icon={RefreshCw} busy={fleet.busy} onclick={() => void fleet.check([id])}>Check again</Button>
    {/snippet}
    <div class="flex flex-wrap items-center gap-3 border-b border-line px-4 py-2">
      <a class="link text-sm" href={href('fleet')}>All devices</a>
      <Choice
        label="View"
        value={view}
        options={[
          { value: 'health', name: 'Health' },
          { value: 'interfaces', name: 'Interfaces' },
          { value: 'system', name: 'System' },
        ]}
        onchange={(v) => router.set({ view: v === 'health' ? null : v })}
      />
      <span class="flex-1"></span>
      {#if looked}<span class="text-xs text-faint">Read {ago(looked.at)}</span>{/if}
    </div>
    {#if fleet.busy && !check}
      <div class="p-4"><Progress of={fleet.progress} /></div>
    {:else if check?.problem && !facts}
      <div class="mx-auto w-full max-w-xl p-6">
        {#if workspace.vault?.state === 'locked'}
          <FaultNote fault={RpcFault.from({ kind: 'locked', message: check.problem })} />
        {:else}
          <Notice tone="bad" title="No answer">
            {check.problem}
            {#snippet actions()}
              <Button small onclick={() => router.go('connections')}>Connections</Button>
              <Button small onclick={() => void fleet.check([id])}>Try again</Button>
            {/snippet}
          </Notice>
        {/if}
      </div>
    {:else if check && facts}
      {#if view === 'interfaces'}
        <Interfaces {facts} />
      {:else if view === 'system'}
        <System {facts} />
      {:else}
        <div class="panes panes-early">
          <div class="scroll min-w-0 flex-1"><HealthList health={check.health} source={id} /></div>
          <aside
            class="scroll shrink-0 border-t border-line @2xl:w-72 @4xl:w-88 @2xl:border-t-0 @2xl:border-l"
            aria-label="At a glance"
          >
            <AlertsOf source={id} />
            <Section title="At a glance">
              <Facts
                facts={[
                  ['Running for', facts.info ? duration(facts.info.uptimeSeconds) : null],
                  ['Release', release],
                  ['Role', facts.pair?.enabled ? `${facts.pair.state}, ${facts.pair.mode}` : 'on its own'],
                  ['Pair', facts.pair?.enabled ? facts.pair.sync : null],
                  [
                    'Sessions',
                    facts.sessions && `${count(facts.sessions.active)} of ${count(facts.sessions.maximum)}`,
                  ],
                  ['New sessions', facts.sessions && `${count(facts.sessions.perSecond)} each second`],
                  ['Management plane', facts.management && `${decimal(facts.management.cpu, 0)}% busy`],
                  ['Content', facts.info?.applications],
                  ['Threats', facts.info?.threats],
                  ['Address', facts.info?.address, true],
                  ['Serial', facts.info?.serial, true],
                  ['Changes', facts.pending ? 'waiting to be committed' : null],
                ]}
              />
              {#if source.parent && source.policyStatus && source.policyStatus !== 'In Sync'}
                <div class="mt-3">
                  <Notice tone="warn" title="Policy from Panorama has not arrived">
                    {source.policyStatus}
                  </Notice>
                </div>
              {/if}
            </Section>
            <Section title="Go on with">
              <div class="flex flex-col items-start gap-1.5 text-sm">
                <button type="button" class="link" onclick={() => void policy()}>Its policy</button>
                <a class="link" href={href('network/routes', { source: id })}>Its routes and neighbours</a>
                <a class="link" href={href('observe', { source: id })}>Live measurements</a>
                <a class="link" href={href('observe/logs', { source: id })}>Its logs</a>
                <a class="link" href={href('observe/sessions', { source: id })}>Sessions going through it</a>
                <a class="link" href={href('diagnose/commands', { sources: id })}>Ask it something</a>
              </div>
            </Section>
          </aside>
        </div>
      {/if}
    {/if}
  </Page>
{/if}
