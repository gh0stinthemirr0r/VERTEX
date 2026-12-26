<script lang="ts">
  // One field for everything: a session, an address, a rule, an object, a
  // device, a command, or a place in the application.
  import type { Component } from 'svelte';
  import BookOpen from '@lucide/svelte/icons/book-open';
  import Box from '@lucide/svelte/icons/box';
  import Briefcase from '@lucide/svelte/icons/briefcase';
  import CornerDownLeft from '@lucide/svelte/icons/corner-down-left';
  import MapPin from '@lucide/svelte/icons/map-pin';
  import Moon from '@lucide/svelte/icons/moon';
  import Route from '@lucide/svelte/icons/route';
  import ScrollText from '@lucide/svelte/icons/scroll-text';
  import Search from '@lucide/svelte/icons/search';
  import Server from '@lucide/svelte/icons/server';
  import Sun from '@lucide/svelte/icons/sun';
  import Terminal from '@lucide/svelte/icons/terminal';
  import type { Suggestion } from '$lib/contract';
  import { flow } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { isMac } from '$lib/platform';
  import { prefs } from '$lib/prefs.svelte';
  import { router } from '$lib/router.svelte';
  import { call } from '$lib/rpc';
  import { workspace } from '$lib/workspace.svelte';
  import { places } from './nav';

  interface Hit {
    key: string;
    icon: Component<{ size?: number | string }>;
    title: string;
    note: string;
    kind: string;
    mono?: boolean;
    run: () => void;
  }

  let text = $state('');
  let open = $state(false);
  let at = $state(0);
  let found = $state.raw<Suggestion[]>([]);
  let input = $state<HTMLInputElement>();
  let panel = $state<HTMLElement>();
  let box = $state.raw<DOMRect>();

  $effect(() => {
    const asked = text.trim();
    if (!open || !asked) {
      found = [];
      return;
    }
    const on = workspace.on;
    const timer = setTimeout(async () => {
      const all = await call('app.search', { text: asked, ...(on ? { on } : {}) }).catch(() => []);
      if (asked !== text.trim()) return;
      found = all;
      at = 0;
    }, 70);
    return () => clearTimeout(timer);
  });

  function hit(s: Suggestion): Hit | null {
    const on = workspace.on;
    switch (s.type) {
      case 'flow':
        return {
          key: 'flow',
          icon: Route,
          title: flow(s.packet),
          note: s.text === flow(s.packet) ? '' : s.text,
          kind: 'Trace this session',
          mono: true,
          run: () => router.go('trace', { q: text.trim() }),
        };
      case 'address':
        return {
          key: `address ${s.text}`,
          icon: MapPin,
          title: s.text,
          note: 'Where it is, which objects and rules mean it',
          kind: 'Address',
          mono: true,
          run: () =>
            on ? inspector.address(on, s.text, true) : router.go('network/addresses', { q: s.text }),
        };
      case 'rule':
        if (!on) return null;
        return {
          key: `rule ${s.position}`,
          icon: ScrollText,
          title: s.rule.name,
          note: s.note,
          kind: `Rule ${s.position + 1}`,
          run: () => inspector.rule(on, s.rule, true),
        };
      case 'object':
        if (!on) return null;
        return {
          key: `object ${s.kind} ${s.scope} ${s.name}`,
          icon: Box,
          title: s.name,
          note: s.value,
          kind: s.scopeName,
          run: () => inspector.object(on, { kind: s.kind, scope: s.scope, name: s.name }, true),
        };
      case 'device':
        return {
          key: `device ${s.source}`,
          icon: Server,
          title: workspace.called(s),
          note: s.note,
          kind: 'Device',
          run: () => router.go('fleet', { device: s.source }),
        };
      case 'command':
        return {
          key: `command ${s.command}`,
          icon: Terminal,
          title: s.command,
          note: s.text,
          kind: 'Command',
          mono: true,
          run: () => router.go('diagnose/commands', { command: s.command }),
        };
      case 'runbook':
        return {
          key: `runbook ${s.id}`,
          icon: BookOpen,
          title: s.title,
          note: s.area,
          kind: 'Procedure',
          run: () => router.go('diagnose', { id: s.id }),
        };
      case 'document':
        return {
          key: `document ${s.id}`,
          icon: Briefcase,
          title: s.title,
          note: s.excerpt,
          kind: 'Case',
          run: () => router.go(`cases/${s.id}`),
        };
    }
  }

  const steps = $derived.by<Hit[]>(() => {
    const words = text.trim().toLowerCase();
    const fits = (s: string) => s.toLowerCase().includes(words);
    const out: Hit[] = [];
    for (const p of places) {
      const parts = p.parts ?? [{ id: '', name: p.name, about: p.about }];
      for (const part of parts) {
        const title = part.id ? `${p.name}: ${part.name}` : p.name;
        const note = part.about ?? p.about;
        if (words && !fits(title) && !fits(`${part.name} ${note}`)) continue;
        if (!words && part.id) continue;
        out.push({
          key: `go ${p.id} ${part.id}`,
          icon: p.icon,
          title,
          note,
          kind: 'Go to',
          run: () => router.go(part.id ? `${p.id}/${part.id}` : p.id),
        });
      }
    }
    if (words && fits('dark light theme colours')) {
      out.push({
        key: 'theme',
        icon: prefs.dark ? Sun : Moon,
        title: prefs.dark ? 'Use the light theme' : 'Use the dark theme',
        note: '',
        kind: 'Window',
        run: () => prefs.set('theme', prefs.dark ? 'light' : 'dark'),
      });
    }
    return out.slice(0, words ? 6 : 14);
  });

  const hits = $derived([...found.map(hit).filter((h) => h !== null), ...steps]);

  function run(h: Hit | undefined) {
    if (!h) return;
    h.run();
    leave();
  }

  function leave() {
    open = false;
    text = '';
    input?.blur();
  }

  function keys(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const n = hits.length;
      if (n) at = (at + (e.key === 'ArrowDown' ? 1 : -1) + n) % n;
      panel?.querySelector(`[data-at="${at}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter') {
      e.preventDefault();
      run(hits[at]);
    } else if (e.key === 'Escape') {
      e.stopPropagation();
      if (text) text = '';
      else leave();
    }
  }

  function shortcut(e: KeyboardEvent) {
    // A console has its own use for these keys.
    if (e.target instanceof Element && e.target.closest('.xterm')) return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      input?.focus();
      input?.select();
    }
  }

  $effect(() => {
    if (!open || !panel) return;
    panel.showPopover();
    box = input?.getBoundingClientRect();
  });
</script>

<svelte:window onkeydown={shortcut} onresize={() => (box = input?.getBoundingClientRect())} />

<div class="relative w-full max-w-xl">
  <Search size={14} class="pointer-events-none absolute top-1.5 left-2 text-faint" />
  <input
    bind:this={input}
    bind:value={text}
    class="field pl-7"
    role="combobox"
    aria-expanded={open}
    aria-controls="omnibox-list"
    aria-label="Search or trace"
    placeholder="Search, or trace 10.1.1.5 -> 8.8.8.8:443 ssl"
    autocomplete="off"
    spellcheck="false"
    onfocus={() => {
      open = true;
      at = 0;
    }}
    onblur={() => setTimeout(() => (open = false), 120)}
    onkeydown={keys}
  />
  {#if !open}
    <span class="kbd pointer-events-none absolute top-[0.32rem] right-1.5">{isMac ? '⌘' : 'Ctrl'} K</span>
  {/if}
  {#if open}
    <div
      bind:this={panel}
      popover="manual"
      id="omnibox-list"
      role="listbox"
      aria-label="Suggestions"
      class="fixed m-0 max-h-[70vh] overflow-auto rounded-lg border border-edge bg-panel p-1 text-ink shadow-float"
      style={box ? `left:${box.left}px;top:${box.bottom + 5}px;width:${box.width}px` : 'visibility:hidden'}
    >
      {#each hits as h, i (h.key)}
        {const Icon = $derived(h.icon)}
        <button
          type="button"
          role="option"
          aria-selected={i === at}
          tabindex="-1"
          data-at={i}
          class="flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-left {i === at
            ? 'bg-hover'
            : ''}"
          onpointermove={() => (at = i)}
          onpointerdown={(e) => {
            e.preventDefault();
            run(h);
          }}
        >
          <span class="shrink-0 text-faint"><Icon size={15} /></span>
          <span class="max-w-[60%] shrink-0 truncate {h.mono ? 'font-mono text-xs' : ''}">{h.title}</span>
          <span class="min-w-0 flex-1 truncate text-xs text-faint">{h.note}</span>
          <span class="shrink-0 text-2xs text-soft">{h.kind}</span>
          {#if i === at}<CornerDownLeft size={12} class="shrink-0 text-faint" />{/if}
        </button>
      {:else}
        <div class="px-2 py-2 text-soft">
          Nothing fits. Try an address, a rule name, or a session like <span class="font-mono text-xs">
            10.1.1.5 -> 8.8.8.8:443 ssl
          </span>.
        </div>
      {/each}
    </div>
  {/if}
</div>
