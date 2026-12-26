<script lang="ts">
  import { onMount } from 'svelte';
  import Bell from '@lucide/svelte/icons/bell';
  import Copy from '@lucide/svelte/icons/copy';
  import Lock from '@lucide/svelte/icons/lock';
  import LockOpen from '@lucide/svelte/icons/lock-open';
  import Minus from '@lucide/svelte/icons/minus';
  import Moon from '@lucide/svelte/icons/moon';
  import Square from '@lucide/svelte/icons/square';
  import Sun from '@lucide/svelte/icons/sun';
  import X from '@lucide/svelte/icons/x';
  import { alertTone, ago } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { isDesktop, isMac, onMaximized, windowStep } from '$lib/platform';
  import { prefs } from '$lib/prefs.svelte';
  import { attempt } from '$lib/query.svelte';
  import { href, router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';
  import Popover from '../ui/Popover.svelte';
  import { tip } from '../ui/tip.svelte';
  import Unlock from '../ui/Unlock.svelte';
  import Context from './Context.svelte';
  import Mark from './Mark.svelte';
  import Omnibox from './Omnibox.svelte';

  let bell = $state(false);
  let unlocking = $state(false);
  const locked = $derived(workspace.vault?.state === 'locked');

  let whole = $state(false);
  const own = isDesktop && !isMac;
  onMount(() => (own ? onMaximized((is) => (whole = is)) : undefined));

  const windowButtons = $derived([
    { step: 'minimize' as const, name: 'Minimise', icon: Minus },
    {
      step: 'toggleMaximize' as const,
      name: whole ? 'Make smaller' : 'Maximise',
      icon: whole ? Copy : Square,
    },
    { step: 'close' as const, name: 'Close', icon: X },
  ]);
</script>

<header
  class="flex h-11 shrink-0 items-center gap-2 border-b border-line bg-panel pl-3 {isDesktop && isMac
    ? 'pl-20'
    : ''} {own ? '' : 'pr-3'}"
  data-tauri-drag-region
  data-part
>
  <a
    href={href('overview')}
    class="flex cursor-default items-center gap-2 pr-1"
    aria-label="VERTEX, overview"
  >
    <Mark size={18} />
    <span class="text-sm font-semibold tracking-wide">VERTEX</span>
  </a>
  <div class="h-4 w-px bg-line"></div>
  <Context />
  <div class="flex min-w-24 flex-1 justify-center px-2" data-tauri-drag-region><Omnibox /></div>

  <div class="flex items-center gap-0.5">
    <Popover bind:open={bell} label="Alerts" align="end" class="w-96">
      {#snippet trigger({ toggle })}
        <span class="relative">
          <Button kind="quiet" icon={Bell} hint="Alerts" onclick={toggle} />
          {#if workspace.alerts.length}
            <span
              class="pointer-events-none absolute top-0.5 right-0.5 size-2 rounded-full bg-bad ring-2 ring-panel"
            ></span>
          {/if}
        </span>
      {/snippet}
      {#snippet children(close)}
        <div class="flex max-h-96 flex-col">
          <div class="scroll flex-1 p-1">
            {#each workspace.alerts as a (`${a.source} ${a.alert.signature} ${a.alert.subject}`)}
              <button
                type="button"
                class="flex w-full items-start gap-2 rounded-md px-2 py-1.5 text-left hover:bg-hover"
                onclick={() => {
                  inspector.show({ kind: 'alert', source: a.source, name: a.name, alert: a.alert }, true);
                  close();
                }}
              >
                <Badge tone={alertTone[a.alert.severity]}>{a.alert.severity}</Badge>
                <span class="min-w-0 flex-1">
                  <span class="block">{a.alert.title}</span>
                  <span class="text-xs text-faint">
                    {a.name}{a.alert.subject ? `, ${a.alert.subject}` : ''}, {ago(a.alert.since)}
                  </span>
                </span>
              </button>
            {:else}
              <p class="m-0 p-3 text-soft">{workspace.calm.text}</p>
            {/each}
          </div>
          <div class="border-t border-line p-2">
            <button
              type="button"
              class="link text-xs"
              onclick={() => {
                router.go(workspace.watched.length ? 'observe/alerts' : 'observe');
                close();
              }}
            >
              {workspace.watched.length ? 'All alerts' : 'Choose devices to watch'}
            </button>
          </div>
        </div>
      {/snippet}
    </Popover>
    {#if locked}
      <Popover bind:open={unlocking} label="Unlock the vault" align="end" class="w-80">
        {#snippet trigger({ toggle })}
          <Button kind="quiet" icon={Lock} class="text-warn!" hint="The vault is locked" onclick={toggle} />
        {/snippet}
        {#snippet children(close)}
          <div class="flex flex-col gap-2 p-3 text-sm">
            <span class="text-soft">Devices cannot be asked anything until the vault is open.</span>
            <Unlock onopen={close} />
          </div>
        {/snippet}
      </Popover>
    {:else if workspace.vault && workspace.vault.state !== 'new'}
      <Button
        kind="quiet"
        icon={LockOpen}
        hint="Lock the vault now"
        onclick={() => void attempt('vault.change', { type: 'lock' })}
      />
    {/if}
    <Button
      kind="quiet"
      icon={prefs.dark ? Sun : Moon}
      hint={prefs.dark ? 'Light theme' : 'Dark theme'}
      onclick={() => prefs.set('theme', prefs.dark ? 'light' : 'dark')}
    />
  </div>

  {#if own}
    <div class="ml-1 flex h-full">
      {#each windowButtons as b (b.step)}
        {const Icon = $derived(b.icon)}
        <button
          type="button"
          class="flex h-full w-11 items-center justify-center text-soft hover:text-ink {b.step === 'close'
            ? 'hover:bg-bad hover:text-canvas!'
            : 'hover:bg-hover'}"
          aria-label={b.name}
          tabindex="-1"
          onclick={() => void windowStep(b.step)}
          {@attach tip(b.name)}
        >
          <Icon size={b.step === 'toggleMaximize' ? 12 : 15} />
        </button>
      {/each}
    </div>
  {/if}
</header>
