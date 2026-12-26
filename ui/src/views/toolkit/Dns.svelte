<script lang="ts">
  // Questions to name servers, one or several at once.
  import type { DnsAnswer, DnsRecord, Transport } from '$lib/contract';
  import { duration } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Field from '../../ui/Field.svelte';
  import Notice from '../../ui/Notice.svelte';

  const kinds = [
    '',
    'A',
    'AAAA',
    'CNAME',
    'MX',
    'NS',
    'PTR',
    'SOA',
    'SRV',
    'TXT',
    'CAA',
    'DS',
    'DNSKEY',
    'HTTPS',
    'TLSA',
    'ANY',
  ];
  let name = $state(router.values.name ?? '');
  let kind = $state(router.values.kind ?? '');
  let servers = $state('');
  let transport = $state<Transport>('udp');

  const known = query('tools.dnsServers', () => ({}));
  const asked = action('tools.compareDns');
  const list = $derived(servers.split(/[\s,;]+/).filter(Boolean));

  async function ask(e?: Event) {
    e?.preventDefault();
    if (!name.trim()) return;
    router.set({ name: name.trim(), kind: kind || null });
    const to = list.length ? list : [''];
    await asked.run(to.map((server) => ({ name: name.trim(), kind, server, transport })));
  }
  if (router.values.name) void ask();

  const answers = $derived((asked.result ?? []).flatMap((o) => (o.answer ? [o.answer] : [])));
  const values = (a: DnsAnswer) =>
    a.answers
      .filter((r) => r.kind === a.kind)
      .map((r) => r.value)
      .sort()
      .join('\n');
  const differ = $derived(new Set(answers.map(values)).size > 1);
</script>

<form class="flex flex-wrap items-end gap-3 border-b border-line px-4 py-3" onsubmit={ask}>
  <Field label="Name or address" class="min-w-56 flex-1">
    <input class="field font-mono" placeholder="www.example.com" spellcheck="false" bind:value={name} />
  </Field>
  <Field label="Record">
    <select class="field w-28" bind:value={kind}>
      {#each kinds as k (k)}<option value={k}>{k || 'What fits'}</option>{/each}
    </select>
  </Field>
  <Field label="Servers" class="min-w-56 flex-1">
    <input
      class="field font-mono"
      placeholder={known.data?.length ? `${known.data[0]} (of this computer)` : 'of this computer'}
      spellcheck="false"
      list="dns-servers"
      bind:value={servers}
    />
    <datalist id="dns-servers">
      {#each known.data ?? [] as s (s)}<option value={s}></option>{/each}
    </datalist>
  </Field>
  <Field label="Over">
    <select class="field w-24" bind:value={transport}>
      <option value="udp">UDP</option>
      <option value="tcp">TCP</option>
      <option value="tls">TLS</option>
    </select>
  </Field>
  <Button type="submit" kind="main" busy={asked.busy} disabled={!name.trim()}>Ask</Button>
</form>

<div class="scroll flex min-h-0 flex-1 flex-col gap-4 p-4">
  {#if differ}
    <Notice tone="warn" title="The servers do not agree">
      This is normal while a change spreads, and for services that answer by place. Otherwise one of them has
      old data.
    </Notice>
  {/if}
  {#each asked.result ?? [] as o, i (i)}
    <section class="card" aria-label="Answer of {o.server}">
      <div class="flex flex-wrap items-center gap-2 px-3 py-2">
        <span class="heading font-mono text-sm">{o.answer?.server || o.server || 'This computer'}</span>
        {#if o.answer}
          {const a = $derived(o.answer)}
          <Badge tone={a.success ? (a.answers.length ? 'good' : 'warn') : 'bad'}>
            {a.success && !a.answers.length ? 'No such record' : a.status}
          </Badge>
          {#if a.authoritative}<Badge hint="This server is responsible for the name">
              authoritative
            </Badge>{/if}
          {#if a.repeated}<Badge hint="The answer did not fit and was asked for again over TCP">
              over TCP
            </Badge>{/if}
          <span class="flex-1"></span>
          <span class="num text-xs text-soft">
            {a.kind}, {a.milliseconds.toFixed(a.milliseconds < 10 ? 1 : 0)} ms, {a.size} bytes
          </span>
        {/if}
      </div>
      {#if o.problem}<p class="m-0 border-t border-line px-3 py-2 text-sm text-bad">{o.problem}</p>{/if}
      {#if o.answer}
        {#each [['', o.answer.answers], ['Responsible', o.answer.authorities], ['In addition', o.answer.additionals]] as const as [title, records] (title)}
          {#if records.length}
            {#if title}<div class="border-t border-line px-3 pt-2 text-xs text-soft">{title}</div>{/if}
            {@render lines(records, !title)}
          {/if}
        {/each}
      {/if}
    </section>
  {:else}
    {#if !asked.busy}
      <Empty
        title="Ask a name server"
        text="An address finds its name. Several servers, separated by commas, are asked at once and compared."
      />
    {/if}
  {/each}
</div>

{#snippet lines(records: readonly DnsRecord[], first: boolean)}
  <div
    class="grid grid-cols-[minmax(8rem,1fr)_4.5rem_6rem_2fr] gap-x-3 px-3 py-1.5 text-sm {first
      ? 'border-t border-line'
      : ''}"
  >
    {#each records as r, i (i)}
      <span class="truncate py-0.5 font-mono text-xs" title={r.name}>{r.name}</span>
      <span class="py-0.5">{r.kind}</span>
      <span class="num py-0.5 text-soft" title="May be kept for this long">{duration(r.ttl)}</span>
      <span class="py-0.5 font-mono text-xs break-all">{r.value}</span>
    {/each}
  </div>
{/snippet}
