<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import Columns2 from '@lucide/svelte/icons/columns-2';
  import Keyboard from '@lucide/svelte/icons/keyboard';
  import Plus from '@lucide/svelte/icons/plus';
  import Save from '@lucide/svelte/icons/save';
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import { untrack } from 'svelte';
  import type { TerminalPlace } from '$lib/contract';
  import { plural } from '$lib/format';
  import { saveText } from '$lib/platform';
  import { prefs } from '$lib/prefs.svelte';
  import { router } from '$lib/router.svelte';
  import { colours, terminals, type Console } from '$lib/terminals.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Progress from '../../ui/Progress.svelte';
  import { tip } from '../../ui/tip.svelte';
  import CommandList from './CommandList.svelte';
  import Connect from './Connect.svelte';
  import SignIn from './SignIn.svelte';

  let connecting = $state(false);
  /** The console that a new sign-in is for. */
  let again = $state.raw<Console>();
  let given = $state.raw<TerminalPlace>();
  let beside = $state(false);
  let commands = $state(false);
  let finding = $state(false);
  let find = $state('');
  let field = $state<HTMLInputElement>();

  const at = $derived(terminals.at);
  const shown = $derived(beside ? terminals.all : at ? [at] : []);

  // Links from elsewhere name a device.
  $effect(() => {
    const device = router.values.device;
    if (!device || !workspace.ready) return;
    untrack(() => {
      terminals.device(device);
      router.set({ device: null });
    });
  });
  // The colours follow the window.
  $effect(() => {
    void prefs.get('theme');
    const theme = colours();
    for (const c of terminals.all) c.screen.options.theme = theme;
  });
  $effect(() => {
    if (at?.id && !connecting) at.screen.focus();
  });
  $effect(() => field?.focus());

  function start(place?: TerminalPlace, into?: Console) {
    given = place;
    again = into;
    connecting = true;
  }
  function go(place: TerminalPlace, title: string) {
    if (again) {
      again.title = title;
      void again.open(place);
    } else terminals.open(place, title);
  }
  function reopen(c: Console) {
    // A host asks for the password again, a device has it in the vault.
    if (c.place.type === 'host') start(c.place, c);
    else void c.open();
  }
  async function close(c: Console) {
    if (c.id) {
      const yes = await confirm.ask({
        title: `Close ${c.title}?`,
        text: 'The session ends, and what it printed is gone.',
        yes: 'Close',
      });
      if (!yes) return;
    }
    terminals.close(c);
  }
  async function save(c: Console) {
    const now = new Date().toLocaleString('sv').slice(0, 16).replace(/[ :]/g, '-');
    const lab = c.place.type === 'device' && workspace.fromLab(c.place.source) ? '-lab' : '';
    const name = c.title.replaceAll(' (LAB)', '').replace(/[^\w.@-]+/g, '-');
    if (await saveText(`${name}${lab}-${now}.txt`, c.text())) toast.good('Saved');
  }
  const seek = (back = false) =>
    find && (back ? at?.search.findPrevious(find) : at?.search.findNext(find, { incremental: false }));

  function keys(e: KeyboardEvent) {
    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      finding = true;
    }
  }
  const quick = $derived(workspace.sources.filter((s) => s.kind !== 'file').slice(0, 24));
</script>

<svelte:window onkeydown={keys} />

{#if !terminals.all.length}
  {#if quick.length}
    <div class="scroll min-h-0 flex-1 p-4">
      <div class="mb-4 flex flex-wrap items-center gap-x-4 gap-y-2">
        <p class="text m-0 min-w-64 flex-1 text-sm text-soft">
          Consoles stay open while you work elsewhere in VERTEX. Several can stand side by side and be typed
          into together.
        </p>
        <Button kind="main" icon={Plus} onclick={() => start()}>Another machine or a serial line</Button>
      </div>
      <div class="grid gap-2 @2xl:grid-cols-2 @4xl:grid-cols-3 @6xl:grid-cols-4">
        {#each quick as s (s.id)}
          <button
            type="button"
            class="card flex flex-col items-start gap-0.5 px-3 py-2 text-left hover:border-edge hover:bg-hover"
            onclick={() => terminals.device(s.id)}
          >
            <span class="text-sm font-semibold">{s.name}</span>
            <span class="text-xs text-soft">{[s.model, ...s.groups].filter(Boolean).join(', ')}</span>
          </button>
        {/each}
      </div>
    </div>
  {:else}
    <Empty
      title="Open a console"
      text="To a connected device, another machine over SSH, or a serial line. Consoles stay open while you work elsewhere in VERTEX."
    >
      <Button kind="main" icon={Plus} onclick={() => start()}>New console</Button>
    </Empty>
  {/if}
{:else}
  <div class="flex items-center gap-1 border-b border-line px-2">
    <div
      class="flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto py-1"
      role="tablist"
      aria-label="Consoles"
    >
      {#each terminals.all as c (c.key)}
        <div
          class={[
            'group flex h-7 shrink-0 items-center rounded-md text-sm',
            c === at ? 'bg-raised text-ink' : 'text-soft hover:bg-hover',
          ]}
        >
          <button
            type="button"
            role="tab"
            aria-selected={c === at}
            class="flex h-full items-center gap-2 pl-2.5"
            onclick={() => terminals.choose(c)}
            onauxclick={(e) => e.button === 1 && void close(c)}
          >
            <span
              class={[
                'size-1.5 rounded-full',
                c.id ? 'bg-good' : c.opening ? 'waiting bg-note' : c.fault ? 'bg-bad' : 'bg-faint',
              ]}
              {@attach tip(c.id ? 'Connected' : c.opening ? 'Connecting' : 'Not connected')}
            ></span>
            <span class={['max-w-48 truncate', c.news && 'font-semibold text-ink']}>{c.title}</span>
          </button>
          <button
            type="button"
            class="mx-1 rounded-sm p-0.5 text-faint hover:bg-hover hover:text-ink"
            aria-label="Close {c.title}"
            onclick={() => void close(c)}
          >
            <X size={13} />
          </button>
        </div>
      {/each}
      <Button kind="quiet" small icon={Plus} hint="New console" onclick={() => start()} />
    </div>
    <div class="flex shrink-0 items-center gap-0.5">
      {#if finding}
        <form
          class="flex items-center gap-0.5"
          onsubmit={(e) => {
            e.preventDefault();
            seek(true);
          }}
        >
          <input
            bind:this={field}
            class="field h-7 w-44"
            placeholder="Find"
            aria-label="Find in this console"
            bind:value={find}
            oninput={() => seek(true)}
            onkeydown={(e) => {
              if (e.key !== 'Escape') return;
              finding = false;
              at?.screen.focus();
            }}
          />
          <Button kind="quiet" small icon={ChevronUp} hint="Further up" onclick={() => seek(true)} />
          <Button kind="quiet" small icon={ChevronDown} hint="Further down" onclick={() => seek()} />
        </form>
      {/if}
      <Button
        kind="quiet"
        small
        icon={Search}
        hint="Find (Ctrl+Shift+F)"
        pressed={finding}
        onclick={() => (finding = !finding)}
      />
      {#if at}
        <Button kind="quiet" small icon={Save} hint="Save what it printed" onclick={() => save(at)} />
      {/if}
      {#if terminals.all.length > 1}
        <Button
          kind="quiet"
          small
          icon={Columns2}
          hint="Side by side"
          pressed={beside}
          onclick={() => (beside = !beside)}
        />
        <Button
          kind="quiet"
          small
          icon={Keyboard}
          hint="Type into all of them"
          pressed={terminals.together}
          onclick={() => (terminals.together = !terminals.together)}
        />
      {/if}
      <Button
        kind="quiet"
        small
        icon={BookOpen}
        hint="Commands"
        pressed={commands}
        onclick={() => (commands = !commands)}
      />
    </div>
  </div>
  {#if terminals.together}
    <div
      class="flex items-center gap-3 border-b border-line bg-warn-wash px-4 py-1.5 text-sm text-warn"
      role="status"
    >
      <span class="flex-1">
        What you type goes to {plural(terminals.all.filter((c) => c.id).length, 'console')} at the same time.
      </span>
      <Button small onclick={() => (terminals.together = false)}>Stop</Button>
    </div>
  {/if}
  <div class="flex min-h-0 flex-1">
    <div
      class="grid min-h-0 min-w-0 flex-1 gap-px bg-line"
      style="grid-template-columns:repeat({shown.length > 1
        ? 2
        : 1},minmax(0,1fr));grid-auto-rows:minmax(0,1fr)"
    >
      {#each shown as c (c.key)}
        <section
          class="flex min-h-0 min-w-0 flex-col bg-canvas"
          aria-label={c.title}
          onfocusin={() => terminals.choose(c)}
        >
          {#if shown.length > 1}
            <div class={['px-2 py-0.5 text-xs', c === at ? 'bg-accent-wash text-ink' : 'bg-panel text-soft']}>
              {c.title}
            </div>
          {/if}
          {#if c.typing}
            <div class="border-b border-line px-3 py-1">
              <Progress of={{ ...c.typing, note: 'lines' }} stop={() => (c.typing = undefined)} />
            </div>
          {/if}
          {#if c.fault}
            <div class="scroll min-h-0 flex-1">
              <SignIn
                fault={c.fault}
                place={c.place}
                title={c.title}
                retry={(place) => void c.open(place)}
                close={() => terminals.close(c)}
              />
            </div>
          {:else}
            <div class="min-h-0 flex-1 p-1.5" {@attach c.show}></div>
            {#if c.end !== null}
              <div
                class="flex items-center gap-3 border-t border-line bg-panel px-3 py-1.5 text-sm"
                role="status"
              >
                <span class="flex-1 text-soft">{c.end || 'The session has ended'}</span>
                <Button small kind="main" onclick={() => reopen(c)}>Connect again</Button>
                <Button small onclick={() => terminals.close(c)}>Close</Button>
              </div>
            {/if}
          {/if}
        </section>
      {/each}
    </div>
    {#if commands}
      <CommandList
        put={(c) => {
          at?.send(c);
          at?.screen.focus();
        }}
      />
    {/if}
  </div>
{/if}

<Connect bind:open={connecting} title="Open a console" yes="Open" {given} {go} />
