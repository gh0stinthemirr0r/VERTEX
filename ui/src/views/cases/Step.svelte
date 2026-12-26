<script lang="ts">
  // A step of a case: what was seen, what it showed, and what somebody noted.
  import type { Component } from 'svelte';
  import Activity from '@lucide/svelte/icons/activity';
  import Bell from '@lucide/svelte/icons/bell';
  import Box from '@lucide/svelte/icons/box';
  import Download from '@lucide/svelte/icons/download';
  import FileText from '@lucide/svelte/icons/file-text';
  import Footprints from '@lucide/svelte/icons/footprints';
  import Globe from '@lucide/svelte/icons/globe';
  import GitCompare from '@lucide/svelte/icons/git-compare';
  import MapPin from '@lucide/svelte/icons/map-pin';
  import Network from '@lucide/svelte/icons/network';
  import Eraser from '@lucide/svelte/icons/eraser';
  import MessageCircleQuestion from '@lucide/svelte/icons/message-circle-question-mark';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Route from '@lucide/svelte/icons/route';
  import ScrollText from '@lucide/svelte/icons/scroll-text';
  import Server from '@lucide/svelte/icons/server';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import Stethoscope from '@lucide/svelte/icons/stethoscope';
  import Waypoints from '@lucide/svelte/icons/waypoints';
  import X from '@lucide/svelte/icons/x';
  import type { CaseItem, KeptFile } from '$lib/contract';
  import { openFiles } from '$lib/files.svelte';
  import { bytes, clock } from '$lib/format';
  import { RpcFault, saveFile } from '$lib/platform';
  import { attempt } from '$lib/query.svelte';
  import { call } from '$lib/rpc';
  import { toast } from '$lib/toasts.svelte';
  import { stillThere } from '$lib/trail.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Copy from '../../ui/Copy.svelte';
  import { tip } from '../../ui/tip.svelte';

  interface Props {
    item: CaseItem;
    last: boolean;
    onchange: () => void;
    ondrop: () => void;
  }
  let { item = $bindable(), last, onchange, ondrop }: Props = $props();

  const icons: Record<string, Component<{ size?: number | string }>> = {
    address: MapPin,
    alert: Bell,
    audit: ShieldCheck,
    capture: Waypoints,
    cleanup: Eraser,
    comparison: GitCompare,
    device: Server,
    exposure: Globe,
    facts: GitCompare,
    file: FileText,
    measurement: Activity,
    network: Network,
    note: Pencil,
    object: Box,
    procedure: Stethoscope,
    question: MessageCircleQuestion,
    request: GitCompare,
    rule: ScrollText,
    trace: Route,
  };
  const Icon = $derived(icons[item.kind] ?? Footprints);

  let writing = $state(false);
  let busy = $state(false);
  /** What VERTEX can read itself. */
  const opens = (f: KeptFile) => /\.(xml|tgz|tar|gz|txt|pcap|pcapng|cap|pem|crt|cer|der|p7b)$/i.test(f.name);

  async function open(f: KeptFile) {
    busy = true;
    const file = await attempt('cases.openFile', f);
    busy = false;
    if (file) await openFiles([file]);
  }

  async function copy(file: KeptFile) {
    busy = true;
    try {
      const where = await saveFile(file.name, (path) =>
        call('cases.saveFile', { file, ...(path ? { path } : {}) }),
      );
      if (where) toast.good('Saved a copy');
    } catch (e) {
      toast.fault(RpcFault.from(e));
    } finally {
      busy = false;
    }
  }
</script>

<article class="group flex gap-3">
  <div class="flex w-3 shrink-0 flex-col items-center">
    <span class="mt-2 size-2.5 shrink-0 rounded-full border-2 border-trail bg-canvas"></span>
    <span class="w-px flex-1 {last ? '' : 'bg-trail/40'}"></span>
  </div>
  <div class="min-w-0 flex-1 pb-4">
    <div class="flex min-h-7 items-center gap-2">
      <span class="shrink-0 text-trail"><Icon size={15} /></span>
      {#if item.link && stillThere(item)}
        <a class="link min-w-0 truncate font-medium" href={item.link}>{item.title}</a>
      {:else}
        <span
          class="min-w-0 truncate font-medium"
          {@attach tip(item.link ? 'The device or file it was seen on is not here any more' : '')}
        >
          {item.title}
        </span>
      {/if}
      {#if item.lab}<Badge tone="warn" hint="Seen on a simulated device">LAB</Badge>{/if}
      <span class="num text-xs text-faint">{clock(item.at)}</span>
      <span class="flex-1"></span>
      {#if item.file}
        {const file = $derived(item.file)}
        {#if opens(file)}<Button small {busy} onclick={() => void open(file)}>Open</Button>{/if}
        <Button small kind="quiet" icon={Download} hint="Save a copy" onclick={() => void copy(file)} />
      {/if}
      {#if !item.note && !writing && item.kind !== 'note'}
        <Button small kind="quiet" icon={Pencil} hint="Add a note" onclick={() => (writing = true)} />
      {/if}
      <Button small kind="quiet" icon={X} hint="Remove this step" onclick={ondrop} />
    </div>
    {#if item.file}
      <div class="flex flex-wrap items-center gap-x-3 text-xs text-soft">
        <span class="num">{bytes(item.file.bytes)}</span>
        <span class="flex min-w-0 items-center gap-1">
          SHA-256 <span class="num max-w-60 truncate">{item.file.sha256}</span>
          <Copy small text={item.file.sha256} />
        </span>
      </div>
    {/if}
    {#if item.kind === 'note'}
      <textarea
        class="field grow-text -ml-2 border-transparent! bg-transparent! font-sans! text-sm! hover:border-edge! focus:border-accent!"
        rows="1"
        aria-label="Note"
        bind:value={item.text}
        oninput={onchange}></textarea>
    {:else}
      {#if item.text}<p class="text m-0 text-sm whitespace-pre-wrap text-soft">{item.text}</p>{/if}
      {#if item.note || writing}
        <!-- svelte-ignore a11y_autofocus -- somebody has just asked for it -->
        <textarea
          class="field grow-text mt-1.5 border-l-2! border-l-trail! font-sans! text-sm!"
          rows="1"
          aria-label="Note about {item.title}"
          placeholder="What does it mean?"
          autofocus={writing}
          bind:value={item.note}
          oninput={onchange}
          onblur={() => (writing = false)}></textarea>
      {/if}
    {/if}
  </div>
</article>
