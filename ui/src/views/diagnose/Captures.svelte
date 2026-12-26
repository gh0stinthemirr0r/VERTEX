<script lang="ts">
  // Packet captures: what went wrong in them, and every packet if need be.
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Radar from '@lucide/svelte/icons/radar';
  import X from '@lucide/svelte/icons/x';
  import { captures } from '$lib/captures.svelte';
  import { device } from '$lib/device.svelte';
  import { pending } from '$lib/files.svelte';
  import { pickFiles } from '$lib/platform';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Capture from './Capture.svelte';
  import CaptureGuide from './CaptureGuide.svelte';
  import Stages from './Stages.svelte';

  // Files that were dropped on the window or opened from a link.
  $effect(() => {
    const files = pending.captures;
    if (!files.length) return;
    pending.captures = [];
    void captures.add(files);
  });

  const comparing = $derived(router.values.view === 'stages' && captures.staged.length > 1);
  const open = async () => {
    const kinds = [{ name: 'Packet captures', extensions: ['pcap', 'pcapng', 'cap'] }];
    await captures.add(await pickFiles(kinds, true));
  };
  const show = (id: string) => {
    captures.at = id;
    router.set({ view: null });
  };

  let asking = $state(false);
  let guide = $state(false);
  let from = $state<string[]>([]);
  let chosen = $state<string[]>([]);
  const remote = query('captures.remote', () => (asking && from[0]) || null);
  $effect(() => {
    chosen = remote.data ?? [];
  });
  function ask() {
    from = device.firewall ? [device.firewall] : [];
    asking = true;
  }
  async function fetch() {
    const [source] = from;
    if (!source) return;
    asking = false;
    await captures.fetch(source, chosen);
    if (captures.staged.length > 1) router.set({ view: 'stages' });
  }
</script>

{#snippet buttons()}
  <Button icon={Radar} onclick={() => (guide = true)}>Prepare a capture</Button>
  {#if workspace.firewalls.length}
    <Button busy={captures.busy} onclick={ask}>Fetch from a firewall</Button>
  {/if}
  <Button icon={FolderOpen} busy={captures.busy} onclick={() => void open()}>Open files</Button>
{/snippet}

{#if captures.current}
  <div class="flex flex-wrap items-center gap-1.5 border-b border-line px-4 py-2">
    {#each captures.open as c (c.id)}
      {const on = $derived(!comparing && captures.current.id === c.id)}
      <span class="btn btn-small gap-1 pr-0.5 {on ? 'border-accent bg-accent-wash' : ''}">
        <button type="button" class="max-w-52 truncate" aria-pressed={on} onclick={() => show(c.id)}>
          {c.name}
        </button>
        {#if c.lab}<Badge tone="warn">LAB</Badge>{/if}
        <button
          type="button"
          class="rounded-sm p-0.5 text-faint hover:text-ink"
          aria-label="Close {c.name}"
          onclick={() => captures.close(c.id)}
        >
          <X size={12} />
        </button>
      </span>
    {/each}
    {#if captures.open.length > 1}
      <Button
        small
        pressed={comparing}
        disabled={captures.staged.length < 2}
        hint="Follows packets from where they arrive to where they leave, or are dropped"
        onclick={() => router.set({ view: comparing ? null : 'stages' })}
      >
        Compare the stages
      </Button>
    {/if}
    <span class="flex-1"></span>
    {@render buttons()}
  </div>
  {#if comparing}<Stages />
  {:else}{#key captures.current.id}<Capture capture={captures.current} />{/key}{/if}
{:else}
  <Empty
    icon={Radar}
    title="No capture is open"
    text="Drop .pcap or .pcapng files anywhere on this window. A firewall captures at four places, from where a packet arrives to where it leaves, and VERTEX can compare them."
  >
    {@render buttons()}
  </Empty>
{/if}

<Dialog bind:open={asking} title="Captures on a firewall" onsubmit={() => void fetch()}>
  <DevicePicker single label="Firewall" of={workspace.firewalls} bind:chosen={from} />
  {#if from.length}
    <Loaded of={remote} lines={4}>
      {#snippet children(names)}
        {#each names as name (name)}
          <Check
            checked={chosen.includes(name)}
            onchange={(on) => (chosen = on ? [...chosen, name] : chosen.filter((c) => c !== name))}
          >
            <span class="font-mono text-xs">{name}</span>
          </Check>
        {:else}
          <p class="text m-0 text-sm text-soft">
            This firewall has no captures. “Prepare a capture” writes the commands to make them.
          </p>
        {/each}
      {/snippet}
    </Loaded>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (asking = false)}>Cancel</Button>
    <Button type="submit" kind="main" disabled={!chosen.length}>Open</Button>
  {/snippet}
</Dialog>

<CaptureGuide bind:open={guide} />
