<script lang="ts">
  // Reads tech-support files: what commands printed, logs and other files.
  import FileArchive from '@lucide/svelte/icons/file-archive';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Search from '@lucide/svelte/icons/search';
  import { untrack } from 'svelte';
  import type { Found } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { bytes, count, plural } from '$lib/format';
  import { chooseConfigurations } from '$lib/files.svelte';
  import { action, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { windowed } from '$lib/rows.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import HealthList from '../../parts/HealthList.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Progress from '../../ui/Progress.svelte';
  import TextView from '../../ui/TextView.svelte';

  const files = $derived(workspace.sources.filter((s) => s.support));
  const file = $derived(files.find((f) => f.id === router.values.source) ?? files[0]);
  const info = query('bundles.open', () => file?.id ?? null);
  const health = query('bundles.health', () => file?.id ?? null);

  type List = 'commands' | 'files' | 'found';
  let list = $state<List>(untrack(() => (router.values.path ? 'files' : 'commands')));
  let find = $state('');
  let within = $state('');
  const command = $derived(router.values.command ?? '');
  const path = $derived(router.values.path ?? '');
  const line = $derived(router.values.line ? Number(router.values.line) - 1 : null);

  const fits = (s: string) => s.toLowerCase().includes(find.trim().toLowerCase());
  const commands = $derived((info.data?.commands ?? []).filter(fits));
  const paths = $derived((info.data?.files ?? []).filter((f) => fits(f.path)));

  const search = action('bundles.search', { quiet: true });
  const found = $derived.by(() => {
    const by = new Map<string, Found[]>();
    for (const f of search.result?.lines ?? []) by.set(f.path, [...(by.get(f.path) ?? []), f]);
    return [...by];
  });
  function look() {
    if (file && find.trim())
      void search.run({ source: file.id, pattern: find.trim(), within: within.trim() });
  }

  const text = windowed(
    'bundles.text',
    () => (file && (command || path) ? { source: file.id, ...(command ? { command } : { path }) } : null),
    (p) => ({ total: p.total, rows: p.lines }),
  );
  const show = (what: { command?: string; path?: string; line?: string }) =>
    router.set({ command: null, path: null, line: null, ...what, source: file?.id ?? null });

  // A firewall can also be asked for its file.
  let asking = $state(false);
  let from = $state<string[]>([]);
  const fetching = action('bundles.fetch', { quiet: true });
  async function fetch() {
    const [source] = from;
    if (!source) return;
    const got = await fetching.run(source);
    if (!got) return;
    asking = false;
    await workspace.reload();
    router.set({ source: got.id, command: null, path: null, line: null });
    toast.good(`Opened ${got.name}`);
  }

  const base = (p: string) => p.slice(p.lastIndexOf('/') + 1);
  const folder = (p: string) => p.slice(0, Math.max(0, p.lastIndexOf('/')));
</script>

{#if !file || !info}
  <Empty
    icon={FileArchive}
    title="No tech-support file is open"
    text="It holds the output of about a hundred commands, the configuration and the logs of one firewall. Drop a .tgz file anywhere on this window, or have a connected firewall make one."
  >
    <Button kind="main" icon={FolderOpen} onclick={() => void chooseConfigurations()}>Open a file</Button>
    {#if workspace.firewalls.length}
      <Button onclick={() => ((from = device.firewall ? [device.firewall] : []), (asking = true))}>
        Fetch from a firewall
      </Button>
    {/if}
  </Empty>
{:else}
  <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
    <select
      class="field w-auto max-w-80"
      aria-label="Tech-support file"
      value={file.id}
      onchange={(e) => router.set({ source: e.currentTarget.value, command: null, path: null, line: null })}
    >
      {#each files as f (f.id)}<option value={f.id}>{f.name}</option>{/each}
    </select>
    {#if file.lab}<Badge tone="warn">LAB</Badge>{/if}
    <span class="flex-1"></span>
    {#if command || path}<Button kind="quiet" onclick={() => show({})}>Summary</Button>{/if}
    {#if workspace.firewalls.length}
      <Button onclick={() => ((from = device.firewall ? [device.firewall] : []), (asking = true))}>
        Fetch from a firewall
      </Button>
    {/if}
    <Button icon={FolderOpen} onclick={() => void chooseConfigurations()}>Open a file</Button>
  </div>
  <Loaded of={info} lines={10}>
    {#snippet children(b)}
      <div class="panes panes-early">
        <div
          class="flex max-h-80 min-h-0 shrink-0 flex-col border-b border-line @2xl:max-h-none @2xl:w-72 @4xl:w-88 @2xl:border-r @2xl:border-b-0"
        >
          <form
            class="flex flex-col gap-2 border-b border-line p-3"
            onsubmit={(e) => {
              e.preventDefault();
              if (list === 'found') look();
            }}
          >
            <Choice
              label="Look in"
              bind:value={list}
              options={[
                { value: 'commands', name: 'Commands', count: b.commands.length },
                { value: 'files', name: 'Files', count: b.files.length },
                { value: 'found', name: 'Search' },
              ]}
            />
            <div class="flex gap-2">
              <input
                class="field"
                placeholder={list === 'found' ? 'error|fail|down' : 'Find by name'}
                aria-label={list === 'found' ? 'Text or pattern to search for' : 'Find by name'}
                bind:value={find}
              />
              {#if list === 'found'}
                <Button type="submit" icon={Search} busy={search.busy} disabled={!find.trim()}>Search</Button>
              {/if}
            </div>
            {#if list === 'found'}
              <input
                class="field font-mono text-xs"
                placeholder="only where the path contains, such as ikemgr"
                aria-label="Part of the path"
                bind:value={within}
              />
            {/if}
          </form>
          <div class="scroll min-h-0 flex-1 p-1.5">
            {#if list === 'commands'}
              {#each commands as c (c)}
                <button
                  type="button"
                  class="block w-full truncate rounded-md px-2 py-1 text-left font-mono text-xs {command === c
                    ? 'bg-accent-wash'
                    : 'hover:bg-hover'}"
                  onclick={() => show({ command: c })}
                >
                  {c}
                </button>
              {:else}<p class="px-2 text-sm text-soft">No command has this in its name.</p>{/each}
            {:else if list === 'files'}
              {#each paths as f (f.path)}
                <button
                  type="button"
                  class="flex w-full items-baseline gap-2 rounded-md px-2 py-1 text-left {path === f.path
                    ? 'bg-accent-wash'
                    : 'hover:bg-hover'}"
                  onclick={() => show({ path: f.path })}
                >
                  <span class="min-w-0 flex-1">
                    <span class="block truncate font-mono text-xs">{base(f.path)}</span>
                    <span class="block truncate text-xs text-faint">{folder(f.path)}</span>
                  </span>
                  {#if f.cut}<Badge hint="Only the beginning was kept">cut</Badge>{/if}
                  <span class="num text-xs text-soft">{bytes(f.size)}</span>
                </button>
              {:else}<p class="px-2 text-sm text-soft">No file has this in its name.</p>{/each}
            {:else if search.error}<div class="p-2"><FaultNote fault={search.error} /></div>
            {:else if search.result}
              <p class="m-0 px-2 py-1 text-xs text-soft">
                {#if search.result.more}
                  The first {count(search.result.lines.length)} of
                  {count(search.result.lines.length + search.result.more)} lines. Search in fewer files, or for
                  something rarer, to see the others.
                {:else}{plural(search.result.lines.length, 'line')} in {plural(found.length, 'file')}{/if}
              </p>
              {#each found as [where, hits] (where)}
                <div class="mt-1 truncate px-2 pt-1 font-mono text-xs font-semibold">{base(where)}</div>
                {#each hits.slice(0, 200) as h (h.line)}
                  <button
                    type="button"
                    class="flex w-full gap-2 rounded-md px-2 py-0.5 text-left font-mono text-xs {path ===
                      where && line === h.line - 1
                      ? 'bg-accent-wash'
                      : 'hover:bg-hover'}"
                    onclick={() => show({ path: where, line: String(h.line) })}
                  >
                    <span class="num shrink-0 text-faint">{h.line}</span>
                    <span class="min-w-0 truncate">{h.text}</span>
                  </button>
                {/each}
                {#if hits.length > 200}
                  <div class="px-2 text-xs text-faint">and {count(hits.length - 200)} more</div>
                {/if}
              {/each}
            {:else}
              <p class="text m-0 px-2 py-1 text-sm text-soft">
                Searches every file and every output at once. Patterns such as
                <span class="font-mono text-xs">error|fail</span> work too.
              </p>
            {/if}
          </div>
        </div>
        <div class="flex min-h-64 min-w-0 flex-1 flex-col">
          {#if command || path}
            <div class="flex items-center gap-2 border-b border-line px-4 py-2">
              <span class="min-w-0 truncate font-mono text-xs font-semibold">{command || path}</span>
              <span class="num text-xs text-faint">{plural(text.length, 'line')}</span>
            </div>
            {#if text.error}<div class="p-4"><FaultNote fault={text.error} /></div>
            {:else}
              <TextView
                lines={text}
                label={command || path}
                language={path.endsWith('.xml') ? 'xml' : 'text'}
                go={line}
              />
            {/if}
          {:else}
            <div class="scroll min-h-0 flex-1">
              <div class="border-b border-line p-4">
                <Facts
                  facts={[
                    ['Name', b.hostname],
                    ['Model', b.model],
                    ['Release', b.version],
                    ['Serial number', b.serial, true],
                    ['Configuration', b.hasConfiguration ? 'in the file' : 'not in the file'],
                  ]}
                />
                {#if file.snapshot && file.id !== workspace.sourceId}
                  <div class="mt-3">
                    <Button
                      small
                      onclick={() => void workspace.open(file.id).then(() => router.go('policy'))}
                    >
                      Open its policy
                    </Button>
                  </div>
                {/if}
              </div>
              <Loaded of={health} lines={6}>
                {#snippet children(all)}<HealthList health={all} />{/snippet}
              </Loaded>
            </div>
          {/if}
        </div>
      </div>
    {/snippet}
  </Loaded>
{/if}

<Dialog bind:open={asking} title="Fetch a tech-support file" onsubmit={() => void fetch()}>
  <p class="text m-0 text-sm text-soft">
    The firewall collects for several minutes, which costs some of its management processor. Traffic is not
    affected, and nothing is changed.
  </p>
  <DevicePicker single label="Firewall" of={workspace.firewalls} bind:chosen={from} />
  {#if fetching.busy}<Progress of={fetching.progress} />{/if}
  {#if fetching.error}<FaultNote fault={fetching.error} />{/if}
  {#snippet actions()}
    <Button onclick={() => (fetching.stop(), (asking = false))}>Cancel</Button>
    <Button type="submit" kind="main" busy={fetching.busy} disabled={!from.length}>Fetch it</Button>
  {/snippet}
</Dialog>
