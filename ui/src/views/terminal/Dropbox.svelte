<script lang="ts">
  // A place on this computer that firewalls can send files to.
  import type { Delivery, DropboxInfo } from '$lib/contract';
  import { drops } from '$lib/drops.svelte';
  import { openFiles } from '$lib/files.svelte';
  import { ago, bytes } from '$lib/format';
  import { isDesktop, pickFolder, reveal } from '$lib/platform';
  import { action, query } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Meter from '../../ui/Meter.svelte';
  import Notice from '../../ui/Notice.svelte';

  const status = query('dropbox.status', () => ({}));
  const addresses = query('dropbox.addresses', () => ({}));
  const start = action('dropbox.start', { quiet: true });
  const stop = action('dropbox.stop');
  let folder = $state(workspace.info?.downloads ?? '');
  let address = $state('');
  let port = $state(22);
  $effect(() => {
    if (!address && !addresses.loading && addresses.data?.[0]) address = addresses.data[0];
  });
  const info = $derived<DropboxInfo | null>(status.data ?? null);

  async function begin(e: Event) {
    e.preventDefault();
    if (await start.run({ folder, address, port })) status.refresh();
  }
  async function end() {
    await stop.run({});
    status.refresh();
  }
  /** What VERTEX itself can read. */
  const readable = (d: Delivery) =>
    d.state === 'complete' && !d.fetched && /\.(xml|tgz|tar|gz|pcap|pcapng|cap|pem|crt|cer)$/i.test(d.file);
  $effect(() => void drops.look().catch(() => {}));
</script>

<div class="scroll min-h-0 flex-1 p-4">
  <div class="grid gap-6 @4xl:grid-cols-[minmax(22rem,2fr)_3fr]">
    <div class="flex min-w-0 flex-col gap-4">
      {#if info}
        <Notice tone="good" title="Open for files">
          Every start has a new password. It closes when VERTEX ends.
        </Notice>
        <Facts
          facts={[
            ['Address', info.address, true],
            ['User', info.user, true],
            ['Folder', info.folder, true],
            ['Host key', info.fingerprint, true],
          ]}
        >
          <dt class="text-soft">Password</dt>
          <dd class="m-0 flex items-center gap-1 font-mono text-xs">
            {info.password}<Copy text={info.password} />
          </dd>
        </Facts>
        <div class="flex flex-wrap gap-2">
          <Button onclick={end} busy={stop.busy}>Close it</Button>
          {#if isDesktop}<Button onclick={() => void reveal(info.folder)}>Show the folder</Button>{/if}
        </div>
      {:else}
        <form class="flex flex-col gap-3" onsubmit={begin}>
          <p class="text m-0 text-sm text-soft">
            Firewalls hand out their support files, captures and configurations over SCP. This opens a small
            server for them on this computer, with a password of its own. Nobody can delete or replace
            anything in it.
          </p>
          <Field label="Folder" group>
            <span class="flex gap-2">
              <input
                class="field font-mono text-xs"
                aria-label="Folder"
                spellcheck="false"
                bind:value={folder}
              />
              {#if isDesktop}<Button onclick={async () => (folder = (await pickFolder()) ?? folder)}>
                  Choose…
                </Button>{/if}
            </span>
          </Field>
          <div class="grid grid-cols-[1fr_6rem] gap-3">
            <Field label="Address of this computer" hint="The one that the firewalls can reach">
              <input class="field font-mono" list="own-addresses" spellcheck="false" bind:value={address} />
              <datalist id="own-addresses">
                {#each addresses.data ?? [] as a (a)}<option value={a}></option>{/each}
              </datalist>
            </Field>
            <Field label="Port" hint={port === 22 ? '' : 'Needs a newer PAN-OS'}>
              <input class="field num" type="number" min="1" max="65535" bind:value={port} />
            </Field>
          </div>
          {#if start.error}
            <FaultNote fault={start.error} />
            {#if port === 22}
              <p class="text m-0 text-sm text-soft">
                If something else on this computer uses port 22, take another one, such as 2222.
              </p>
            {/if}
          {/if}
          <div>
            <Button type="submit" kind="main" busy={start.busy} disabled={!folder || !address}>
              Open it
            </Button>
          </div>
        </form>
      {/if}
    </div>
    <div class="flex min-w-0 flex-col gap-5">
      {#if info}
        <section aria-labelledby="drop-commands">
          <h2 id="drop-commands" class="heading mt-0 mb-2 text-sm">On the firewall</h2>
          <ul class="m-0 flex list-none flex-col gap-1.5 p-0">
            {#each info.commands as c (c)}
              <li class="flex items-start gap-1 rounded-md border border-line bg-canvas py-1 pr-1 pl-2.5">
                <code class="flex-1 py-1 font-mono text-xs break-all">{c}</code><Copy text={c} />
              </li>
            {/each}
          </ul>
          <p class="text mt-2 mb-0 text-xs text-soft">
            It asks whether the host key is right and then for the password, both of which are on the left.
          </p>
        </section>
      {/if}
      <section aria-labelledby="drop-files">
        <h2 id="drop-files" class="heading mt-0 mb-2 text-sm">Files</h2>
        {#if drops.all.length}
          <ul class="card m-0 list-none p-0">
            {#each drops.all as d (d.id)}
              <li
                class="flex flex-wrap items-center gap-x-3 gap-y-1 border-b border-line px-3 py-2 text-sm last:border-b-0"
              >
                <span class="min-w-0 flex-1 truncate font-semibold" title={d.file}>{d.file}</span>
                {#if d.state === 'complete'}<Badge tone="good">{d.fetched ? 'fetched' : 'received'}</Badge>
                {:else if d.state === 'failed'}<Badge tone="bad">failed</Badge>
                {:else}<span class="w-40">
                    <Meter share={d.size ? d.done / d.size : 0} label="Received" />
                  </span>{/if}
                {#if readable(d)}
                  <Button small kind="main" onclick={() => void openFiles([{ type: 'path', path: d.path }])}>
                    Open
                  </Button>
                {/if}
                <span class="w-full text-xs text-soft">
                  {d.fetched ? 'by' : 'from'}
                  {d.from}, {bytes(d.size || d.done)}, {ago(d.at)}{d.problem ? `: ${d.problem}` : ''}
                </span>
              </li>
            {/each}
          </ul>
        {:else}
          <Empty
            title="Nothing has arrived yet"
            text="Support files, captures and configurations can be opened from here."
          />
        {/if}
      </section>
    </div>
  </div>
</div>
