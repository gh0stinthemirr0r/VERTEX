<script lang="ts">
  // Certificates of a service or in a file, and what is wrong with them.
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import type { CertificateInfo, VersionInfo } from '$lib/contract';
  import { pending } from '$lib/files.svelte';
  import { date, plural } from '$lib/format';
  import { fileName, pickFiles, saveText } from '$lib/platform';
  import { action } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { toast } from '$lib/toasts.svelte';
  import Remarks from '../../parts/Remarks.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import { toBase64 } from '$lib/decode';

  let host = $state(router.values.host ?? '');
  let name = $state('');
  let versions = $state(true);
  let pasted = $state('');
  let from = $state('');

  const service = action('tools.tls', { quiet: true });
  const file = action('tools.certificates', { quiet: true });

  async function look(e?: Event) {
    e?.preventDefault();
    const m = /^(?:https?:\/\/)?(\[[^\]]+\]|[^:/\s]+|[\da-f:]+:[\da-f:]+)(?::(\d+))?(?:\/.*)?$/i.exec(
      host.trim(),
    );
    if (!m?.[1]) return;
    router.set({ host: host.trim() });
    file.clear();
    await service.run({
      host: m[1].replace(/^\[|\]$/g, ''),
      port: Number(m[2] ?? 443),
      name: name.trim(),
      versions,
    });
  }

  async function open() {
    const [one] = await pickFiles([
      { name: 'Certificates', extensions: ['pem', 'crt', 'cer', 'der', 'p7b', 'key'] },
    ]);
    if (one) pending.certificates = one;
  }
  function readPasted() {
    const data = toBase64(new TextEncoder().encode(pasted));
    service.clear();
    from = 'the pasted text';
    void file.run({ type: 'data', name: 'pasted.pem', data });
  }
  // Also what was dropped on the window.
  $effect(() => {
    const one = pending.certificates;
    if (!one) return;
    pending.certificates = null;
    from = fileName(one);
    service.clear();
    void file.run(one);
  });

  async function save(pem: string, as: string) {
    if (await saveText(as, pem)) toast.good('Saved');
  }
  function left(c: CertificateInfo): string {
    if (c.daysLeft < 0) return `ended ${plural(-c.daysLeft, 'day')} ago`;
    const years = Math.round(c.daysLeft / 365.25);
    return `${years > 3 ? plural(years, 'year') : plural(c.daysLeft, 'day')} left`;
  }
  const leftTone = (c: CertificateInfo) => (c.daysLeft < 0 ? 'bad' : c.daysLeft < 30 ? 'warn' : 'good');
  const role = (all: CertificateInfo[], i: number) => {
    const c = all[i];
    return !c?.authority ? '' : c.selfSigned ? 'root' : 'intermediate';
  };
</script>

<div class="flex flex-wrap items-end gap-3 border-b border-line px-4 py-3">
  <form class="flex min-w-0 flex-1 flex-wrap items-end gap-3" onsubmit={look}>
    <Field label="Service" class="min-w-56 flex-1">
      <input class="field font-mono" placeholder="vpn.example.com:443" spellcheck="false" bind:value={host} />
    </Field>
    <Field label="Ask for another name" class="w-52">
      <input class="field font-mono" placeholder="same as the service" spellcheck="false" bind:value={name} />
    </Field>
    <span class="pb-1.5"><Check bind:checked={versions}>Versions and ciphers</Check></span>
    <Button type="submit" kind="main" busy={service.busy} disabled={!host.trim()}>Look</Button>
  </form>
  <Button icon={FolderOpen} onclick={open}>Open a file</Button>
</div>

<div class="scroll min-h-0 flex-1 p-4">
  {#if service.error}<FaultNote fault={service.error} />
  {:else if file.error}<FaultNote fault={file.error} />
  {:else if service.result}
    {const r = $derived(service.result)}
    <div class="mb-4 flex flex-wrap items-center gap-2">
      <h2 class="heading m-0 font-mono text-md">{r.name || r.address}</h2>
      {#if r.trusted}<Badge tone="good">trusted by this computer</Badge>
      {:else}<Badge tone="bad" hint={r.distrust}>not trusted by this computer</Badge>{/if}
      <span class="text-sm text-soft">
        {r.address}, {r.version}, {r.cipher}{r.keyExchange ? `, ${r.keyExchange}` : ''}, {Math.round(
          r.milliseconds,
        )} ms
      </span>
    </div>
    {#if r.remarks.length}
      <ul class="m-0 mb-4 flex list-none flex-col gap-1 p-0 text-sm"><Remarks remarks={r.remarks} /></ul>
    {/if}
    <div class="mb-2 flex items-center gap-2">
      <h3 class="heading m-0 flex-1 text-sm">Certificates it sends</h3>
      <Button small onclick={() => save(r.chainPem, `${r.name || 'service'}.pem`)}>Save them</Button>
    </div>
    {@render list(r.chain)}
    {#if r.versions.length}{@render accepted(r.versions)}{/if}
  {:else if file.result}
    {const b = $derived(file.result)}
    <div class="mb-3 flex flex-wrap items-center gap-2">
      <h2 class="heading m-0 text-md">{from}</h2>
      <span class="text-sm text-soft">
        {plural(b.certificates.length, 'certificate')}{b.keys
          ? `, ${plural(b.keys, 'private key')}`
          : ''}{b.requests ? `, ${plural(b.requests, 'request')}` : ''}
      </span>
      <span class="flex-1"></span>
      {#if b.sorted && !b.ordered}
        {const sorted = $derived(b.sorted)}
        <Button kind="main" onclick={() => save(sorted, 'chain.pem')}>Save in the right order</Button>
      {/if}
    </div>
    {#if b.remarks.length}
      <ul class="m-0 mb-4 flex list-none flex-col gap-1 p-0 text-sm"><Remarks remarks={b.remarks} /></ul>
    {/if}
    {@render list(b.certificates)}
  {:else if service.busy || file.busy}
    <p class="waiting text-sm text-soft">Looking…</p>
  {:else}
    <div class="flex min-h-full flex-col justify-center">
      <Empty
        title="Look at a service or a file"
        text="Finds what makes an import into a firewall fail or a browser warn: a missing intermediate, the wrong order, weak keys, old versions, an end that is near."
      />
      <div class="mx-auto flex w-full max-w-2xl flex-col gap-2">
        <textarea
          class="field h-32 resize-y font-mono text-xs"
          placeholder="-----BEGIN CERTIFICATE-----"
          aria-label="Certificates as text"
          spellcheck="false"
          bind:value={pasted}></textarea>
        <div><Button disabled={!pasted.trim()} onclick={readPasted}>Read this text</Button></div>
      </div>
    </div>
  {/if}
</div>

{#snippet list(all: CertificateInfo[])}
  <ol class="m-0 flex list-none flex-col gap-3 p-0">
    {#each all as c, i (i)}
      <li class="card p-3">
        <div class="mb-2 flex flex-wrap items-center gap-2">
          <span class="heading text-sm">{c.commonName || c.subject}</span>
          {#if role(all, i)}<Badge>{role(all, i)}</Badge>{/if}
          <Badge tone={leftTone(c)}>{left(c)}</Badge>
          <span class="flex-1"></span>
          <span class="text-xs text-soft">until {date(Date.parse(c.notAfter))}</span>
        </div>
        {#if c.remarks.length}
          <ul class="m-0 mb-2 flex list-none flex-col gap-1 p-0 text-sm"><Remarks remarks={c.remarks} /></ul>
        {/if}
        <Facts
          facts={[
            ['Issued by', c.selfSigned ? 'itself' : c.issuer],
            ['Names', c.names.join(', '), true],
            ['Key', `${c.key}, signed with ${c.signature}`],
            ['Valid from', date(Date.parse(c.notBefore))],
            ['For', c.usages.join(', ')],
            ['Serial', c.serial, true],
          ]}
        >
          <dt class="text-soft">SHA-256</dt>
          <dd class="m-0 flex min-w-0 items-center gap-1 font-mono text-xs">
            <span class="truncate">{c.sha256}</span><Copy text={c.sha256} />
          </dd>
        </Facts>
      </li>
    {/each}
  </ol>
{/snippet}

{#snippet accepted(all: VersionInfo[])}
  <h3 class="heading mt-6 mb-2 text-sm">Versions and ciphers</h3>
  <div class="grid gap-3 @3xl:grid-cols-2">
    {#each all as v (v.name)}
      {const old = $derived(/SSL|1\.0|1\.1/.test(v.name))}
      <section class="card p-3" aria-label={v.name}>
        <div class="flex items-center gap-2">
          <span class="heading flex-1 text-sm">{v.name}</span>
          {#if v.accepted}<Badge tone={old ? 'bad' : 'good'}>accepted</Badge>
          {:else}<Badge tone={old ? 'good' : 'plain'}>not accepted</Badge>{/if}
        </div>
        {#if v.ciphers.length}
          <ul class="m-0 mt-2 list-none p-0 font-mono text-xs leading-5">
            {#each v.ciphers as c (c.name)}
              <li class={c.weakness ? 'text-warn' : ''}>
                {c.name}{#if c.weakness}<span class="font-sans">: {c.weakness}</span>{/if}
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    {/each}
  </div>
{/snippet}
