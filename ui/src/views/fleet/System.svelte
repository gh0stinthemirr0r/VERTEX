<script lang="ts">
  // What the device is made of: hardware, storage, licences, jobs, its pair.
  import type { Facts, JobStatus, License } from '$lib/contract';
  import { decimal, plural, shareTold, words, type Tone } from '$lib/format';
  import type { Column } from '$lib/rows.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Lines from '../../ui/Facts.svelte';
  import Meter from '../../ui/Meter.svelte';
  import Section from '../../ui/Section.svelte';
  import Table from '../../ui/Table.svelte';

  let { facts: f }: { facts: Facts } = $props();

  const heat = (percent: number): Tone => (percent >= 90 ? 'bad' : percent >= 75 ? 'warn' : 'plain');
  const processors = $derived.by(() => {
    const all = new Map<string, number[]>();
    for (const c of f.dataPlane?.cores ?? [])
      all.set(c.processor, [...(all.get(c.processor) ?? []), c.load[0] ?? 0]);
    return [...all];
  });
  const sensors = $derived([...(f.sensors ?? [])].sort((a, b) => Number(b.alarm) - Number(a.alarm)));

  const left = (l: License) => (l.expired ? -1 : (l.daysLeft ?? 100_000));
  const licenses: Column<License>[] = [
    { id: 'feature', name: 'Licence', width: 200, grow: 2, text: (l) => l.feature },
    { id: 'expires', name: 'Until', width: 130, text: (l) => l.expires ?? 'no end' },
    { id: 'left', name: 'Left', width: 110, text: (l) => l.daysLeft, sort: left },
  ];
  /** Panorama says OK of a job even if a firewall did not take what was sent. */
  const ended = (j: JobStatus) =>
    !j.done ? `${j.progress}%` : j.result === 'OK' && !j.ok ? 'PARTLY' : j.result;
  const jobs: Column<JobStatus>[] = [
    { id: 'id', name: 'Job', width: 60, end: true, text: (j) => String(j.id), sort: (j) => j.id },
    { id: 'kind', name: 'What', width: 80, grow: 1, text: (j) => j.kind },
    { id: 'result', name: 'Result', width: 70, text: ended },
    { id: 'user', name: 'By', width: 80, grow: 1, text: (j) => j.user },
    { id: 'queued', name: 'Started', width: 140, text: (j) => j.queued },
    {
      id: 'details',
      name: 'Said',
      width: 120,
      grow: 3,
      text: (j) => [...j.details, ...j.devices.filter((d) => d.result !== 'OK').map(shareTold)].join(' '),
    },
  ];
</script>

{#snippet meter(name: string, percent: number, more = '')}
  <div class="py-1">
    <div class="flex justify-between text-sm">
      <span>{name}</span><span class="num text-soft">{decimal(percent, 0)}% {more}</span>
    </div>
    <Meter share={percent / 100} tone={heat(percent)} label={name} />
  </div>
{/snippet}

<div class="scroll grid min-h-0 flex-1 content-start @4xl:grid-cols-2">
  <div class="@4xl:border-r @4xl:border-line">
    {#if f.pair?.enabled}
      <Section title="Pair">
        <Lines
          facts={[
            ['This half', `${f.pair.state}, ${f.pair.mode}`],
            ['The other half', f.pair.peerState],
            ['Its address', f.pair.peerAddress, true],
            ['Configuration', f.pair.sync],
            ['Priority', f.pair.priority],
            ['Takes over again', f.pair.preemptive ? 'yes, once it is back' : 'no'],
            ['Last reason', f.pair.lastReason],
          ]}
        />
        <div class="mt-2 flex flex-wrap gap-1.5">
          {#each [...f.pair.links, ...f.pair.monitored] as l (l.name)}
            <Badge tone={l.up ? 'good' : 'bad'}>{l.name} {l.up ? 'up' : 'down'}</Badge>
          {/each}
        </div>
      </Section>
    {/if}
    {#if f.management}
      <Section title="Management plane">
        {@render meter('Processor', f.management.cpu)}
        {@render meter(
          'Memory',
          f.management.memory,
          `of ${decimal(f.management.memoryTotalMb / 1024, 0)} GB`,
        )}
        {@render meter('Swap', f.management.swap)}
      </Section>
    {/if}
    {#if processors.length}
      <Section title="Data plane">
        {#each processors as [name, loads] (name)}
          <div class="py-1">
            <div class="flex justify-between text-sm">
              <span>{name}, {plural(loads.length, 'core')}</span>
              <span class="num text-soft">
                {decimal(loads.reduce((a, b) => a + b, 0) / Math.max(1, loads.length), 0)}% on average
              </span>
            </div>
            <div class="mt-1 grid grid-cols-[repeat(auto-fill,minmax(3.5rem,1fr))] gap-x-2 gap-y-1.5">
              {#each loads as load, i (i)}
                <Meter share={load / 100} tone={heat(load)} label="Core {i}, {load} percent" />
              {/each}
            </div>
          </div>
        {/each}
        <div class="mt-2">
          {@render meter('Sessions in use', f.dataPlane?.sessions[0] ?? 0)}
          {@render meter('Packet buffers', f.dataPlane?.buffers[0] ?? 0)}
          {@render meter('Packet descriptors', f.dataPlane?.descriptors[0] ?? 0)}
        </div>
      </Section>
    {/if}
    {#if f.partitions?.length}
      <Section title="Storage">
        {#each f.partitions as p (p.mount)}{@render meter(p.mount, p.percent, `of ${p.size}`)}{/each}
      </Section>
    {/if}
  </div>
  <div>
    {#if f.licenses?.length}
      <Section title="Licences" note={f.licenses.length}>
        <Table
          name="licenses"
          label="Licences"
          rows={[...f.licenses].sort((a, b) => left(a) - left(b))}
          columns={licenses}
          id={(l) => l.feature}
          cells={{ left: remaining }}
          most={12}
        />
      </Section>
    {/if}
    {#if sensors.length}
      <Section title="Hardware" note={sensors.some((s) => s.alarm) ? 'alarm' : 'no alarm'}>
        <div class="grid gap-x-6 @2xl:grid-cols-2">
          {#each sensors as s (`${s.kind} ${s.name}`)}
            <div class="flex items-center justify-between gap-2 border-b border-line py-1 text-sm">
              <span class="min-w-0 truncate">{s.name}</span>
              {#if s.alarm}<Badge tone="bad">Alarm</Badge>
              {:else}<span class="num text-soft">
                  {s.value === null ? 'no alarm' : `${decimal(s.value)} ${s.unit}`}
                </span>{/if}
            </div>
          {/each}
        </div>
      </Section>
    {/if}
    {#if f.time || f.panorama?.length || f.agents?.length}
      <Section title="Services it relies on">
        {#each f.time?.servers ?? [] as t (t.name)}
          {@render service(
            `Time server ${t.name}`,
            t.reachable,
            f.time?.source === t.name ? 'in use' : t.status,
          )}
        {/each}
        {#each f.panorama ?? [] as p (p.server)}
          {@render service(`Panorama ${p.server}`, p.connected, p.connected ? 'connected' : 'not connected')}
        {/each}
        {#each f.agents ?? [] as a (a.name)}
          {@render service(`User-ID agent ${a.name}`, /conn/.test(a.state) && !/not/.test(a.state), a.state)}
        {/each}
      </Section>
    {/if}
    {#if f.jobs?.length}
      <Section title="Latest jobs" note={f.jobs.length}>
        <Table
          name="jobs"
          label="Jobs"
          rows={f.jobs}
          columns={jobs}
          id={(j) => String(j.id)}
          cells={{ result }}
          most={8}
        />
      </Section>
    {/if}
    {#if Object.keys(f.missing).length}
      <Section title="Could not be read" note={Object.keys(f.missing).length} open={false}>
        {#each Object.entries(f.missing) as [part, why] (part)}
          <div class="text-sm">
            <span class="font-medium">{words(part)}</span> <span class="text-soft">{why}</span>
          </div>
        {/each}
      </Section>
    {/if}
  </div>
</div>

{#snippet service(name: string, good: boolean, state: string)}
  <div class="flex items-center justify-between gap-2 border-b border-line py-1 text-sm last:border-b-0">
    <span class="min-w-0 truncate">{name}</span><Badge tone={good ? 'good' : 'bad'}>{state}</Badge>
  </div>
{/snippet}
{#snippet remaining(l: License)}
  {#if l.expired}<Badge tone="bad">Expired</Badge>
  {:else if l.daysLeft === null}<span class="text-faint">for good</span>
  {:else}<Badge tone={l.daysLeft < 30 ? 'bad' : l.daysLeft < 90 ? 'warn' : 'plain'}>
      {plural(l.daysLeft, 'day')}
    </Badge>{/if}
{/snippet}
{#snippet result(j: JobStatus)}
  <Badge tone={!j.done ? 'note' : j.ok ? 'good' : 'bad'}>{ended(j)}</Badge>
{/snippet}
