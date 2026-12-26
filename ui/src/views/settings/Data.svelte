<script lang="ts">
  // Where everything is, how to keep a copy of it, and what this version knows.
  import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
  import DatabaseBackup from '@lucide/svelte/icons/database-backup';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Scale from '@lucide/svelte/icons/scale';
  import type { FileIn } from '$lib/contract';
  import { bytes, count, moment, today } from '$lib/format';
  import { isDesktop, pickFiles, pickNewFile, restart, reveal } from '$lib/platform';
  import { mayEnd } from '$lib/program';
  import { action, query } from '$lib/query.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Mark from '../../shell/Mark.svelte';
  import Button from '../../ui/Button.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Progress from '../../ui/Progress.svelte';
  import TextView from '../../ui/TextView.svelte';
  import Line from './Line.svelte';

  const info = query('app.info', () => ({}));
  const back = action('app.backUp', { quiet: true });
  const restore = action('app.restore', { quiet: true });
  const keep = action('app.keepData');
  let terms = $state(false);
  const licences = query('app.licences', () => (terms ? {} : null));
  let asking = $state(false);
  let path = $state('');

  const secrets = $derived(
    !workspace.vault?.items
      ? ''
      : workspace.vault.hasPassword
        ? ' The secrets in it open with the vault password.'
        : ' Without a vault password, the secrets in it open only on this computer.',
  );

  async function backUp() {
    const name = `vertex-${today()}.tar.gz`;
    if (!isDesktop) {
      const folder = info.data?.downloads ?? '';
      const slash = folder.includes('\\') ? '\\' : '/';
      path = `${folder}${slash}${name}`;
      asking = true;
      return;
    }
    const to = await pickNewFile(name);
    if (to) await write(to);
  }

  async function write(to: string) {
    if (!(await back.run(to))) return;
    asking = false;
    toast.good(`Wrote ${to}`, isDesktop ? { action: { name: 'Show', run: () => void reveal(to) } } : {});
  }

  async function choose() {
    const [file]: FileIn[] = await pickFiles([{ name: 'Backups', extensions: ['gz'] }]);
    if (file && (await restore.run(file))) info.refresh();
  }

  async function again() {
    if (await mayEnd('Start VERTEX again?', 'Start again')) await restart();
  }

  async function keepData() {
    if (await keep.run({})) info.refresh();
  }
</script>

<div class="scroll min-h-0 flex-1">
  <div class="max-w-3xl px-4 py-2">
    <Loaded of={info}>
      {#snippet children(i)}
        <div class="flex items-center gap-3 border-b border-line py-4">
          <Mark size={36} />
          <div>
            <div class="heading">VERTEX {i.version}</div>
            <div class="text-sm text-soft">
              {count(i.checks)} checks, {count(i.signatures)} known faults, {count(i.runbooks)} procedures and
              {count(i.commands)} commands of PAN-OS are built in.
            </div>
          </div>
        </div>
        <Line title="Folder" text={i.folder}>
          <Copy text={i.folder} />
          {#if isDesktop}
            <Button icon={FolderOpen} onclick={() => void reveal(i.folder)}>Show</Button>
          {/if}
        </Line>
        <Line
          title="Backup"
          text="Everything VERTEX keeps, {bytes(i.dataBytes)} now, packed into one file.{secrets}"
        >
          <Button icon={ArchiveRestore} busy={restore.busy} onclick={() => void choose()}>Restore</Button>
          <Button icon={DatabaseBackup} busy={back.busy} onclick={() => void backUp()}>Write a backup</Button>
        </Line>
        {#if back.busy && !asking}<Progress of={back.progress} stop={back.stop} />{/if}
        {#if restore.busy}<Progress of={restore.progress} stop={restore.stop} />{/if}
        {#if back.error && !asking}<FaultNote fault={back.error} />{/if}
        {#if restore.error}<FaultNote fault={restore.error} />{/if}
        {#if i.restoring}
          <div class="my-2">
            <Notice tone="note" title="The backup of {moment(i.restoring.at)} is ready">
              It takes the place of everything here when VERTEX starts the next time. What is here now is kept
              in a folder of its own.
              {#snippet actions()}
                <Button busy={keep.busy} onclick={() => void keepData()}>Do not restore</Button>
                {#if isDesktop}<Button kind="main" onclick={() => void again()}>Start again now</Button>{/if}
              {/snippet}
            </Notice>
          </div>
        {/if}
        {#each i.replaced as folder (folder)}
          <Line
            title="Replaced by a restore"
            text="{folder
              .split(/[\\/]/)
              .pop()}, in the folder above. Delete it when nothing in it is needed any more."
          >
            {#if isDesktop}
              <Button icon={FolderOpen} onclick={() => void reveal(folder)}>Show</Button>
            {:else}
              <Copy text={folder} />
            {/if}
          </Line>
        {/each}
        <Line
          title="What leaves this computer"
          text="Only what you ask of your own devices, and what you look up under Toolkit. There is no telemetry, no account and no cloud."
        >
          <span></span>
        </Line>
        <Line
          title="Licences"
          text="VERTEX is free under the MIT licence. It contains the work of many others, under terms of their own."
        >
          <Button icon={Scale} onclick={() => (terms = true)}>Show</Button>
        </Line>
      {/snippet}
    </Loaded>
  </div>
</div>

<Dialog bind:open={terms} title="Licences" width="56rem">
  <Loaded of={licences} lines={12}>
    {#snippet children(text)}
      <div class="flex h-[60vh] flex-col"><TextView lines={text.split('\n')} label="Licences" /></div>
    {/snippet}
  </Loaded>
</Dialog>

<Dialog bind:open={asking} title="Write a backup" onsubmit={() => void write(path)}>
  <Field label="File on the computer that VERTEX runs on" hint="An existing file is never replaced">
    <input class="field font-mono" required bind:value={path} />
  </Field>
  {#if back.error}<FaultNote fault={back.error} />{/if}
  {#snippet actions()}
    <Button onclick={() => (asking = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={back.busy} disabled={!path.trim()}>Write</Button>
  {/snippet}
</Dialog>
