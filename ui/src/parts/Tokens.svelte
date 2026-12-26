<script lang="ts">
  // Several values in one field, with suggestions from the configuration.
  import X from '@lucide/svelte/icons/x';
  import type { CompletedField, Completion } from '$lib/contract';
  import { call } from '$lib/rpc';
  import { isComplete, several } from '$lib/several';
  import { workspace } from '$lib/workspace.svelte';
  import Popover from '../ui/Popover.svelte';

  interface Props {
    values: string[];
    field: CompletedField;
    label: string;
    placeholder?: string;
    /** Only one value. */
    single?: boolean;
    onchange?: () => void;
  }
  let { values = $bindable(), field, label, placeholder = 'any', single = false, onchange }: Props = $props();

  const id = $props.id();
  let text = $state('');
  let open = $state(false);
  let at = $state(-1);
  let found = $state.raw<Completion[]>([]);
  let input = $state<HTMLInputElement>();

  $effect(() => {
    const on = workspace.on;
    if (!open || !on) return;
    const asked = text;
    const timer = setTimeout(async () => {
      const all = await call('objects.complete', { on, field, text: asked }).catch(() => []);
      if (asked === text) {
        found = all.filter((c) => !values.includes(c.value));
        at = -1;
      }
    }, 60);
    return () => clearTimeout(timer);
  });

  function add(v: string) {
    const clean = v.trim().replace(/,$/, '');
    if (clean && clean !== 'any' && !values.includes(clean)) values = single ? [clean] : [...values, clean];
    text = '';
    if (single) open = false;
    onchange?.();
  }

  function drop(v: string) {
    values = values.filter((x) => x !== v);
    onchange?.();
    input?.focus();
  }

  function keys(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      open = true;
      const n = found.length;
      if (n) at = (at + (e.key === 'ArrowDown' ? 1 : -1) + n) % n;
    } else if (e.key === 'Enter' || (e.key === 'Tab' && at >= 0)) {
      const chosen = found[at];
      if (chosen || text.trim()) {
        e.preventDefault();
        add(chosen?.value ?? text);
        open = false;
      }
    } else if ((e.key === ',' && text.trim()) || (e.key === ' ' && isComplete(text))) {
      e.preventDefault();
      add(text);
      open = false;
    } else if (e.key === 'Backspace' && !text && values.length) {
      drop(values.at(-1) ?? '');
    }
  }

  function paste(e: ClipboardEvent) {
    const all = several(e.clipboardData?.getData('text') ?? '');
    if (all.length < 2 || single) return;
    e.preventDefault();
    values = [...new Set([...values, ...all])];
    onchange?.();
  }
</script>

<Popover bind:open {label} wide passive>
  {#snippet trigger()}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div
      class={[
        'field flex h-auto min-h-7 w-full items-center gap-1 py-0.5 focus-within:border-accent focus-within:outline-2 focus-within:-outline-offset-1 focus-within:outline-accent',
        !single && 'flex-wrap',
      ]}
      onclick={(e) => {
        input?.focus();
        if (e.target === e.currentTarget) open = true;
      }}
    >
      {#each values as v (v)}
        <span class="tag max-w-full min-w-0 pr-0.5 font-mono text-ink">
          <span class="truncate">{v}</span>
          <button
            type="button"
            class="rounded-sm text-faint hover:text-bad"
            aria-label="Remove {v}"
            onclick={() => drop(v)}
          >
            <X size={11} />
          </button>
        </span>
      {/each}
      <input
        bind:this={input}
        class="h-5 {single
          ? 'min-w-4'
          : 'min-w-12'} flex-1 border-0 bg-transparent p-0 text-sm text-ink outline-none placeholder:text-faint"
        placeholder={values.length ? '' : placeholder}
        role="combobox"
        aria-label={label}
        aria-autocomplete="list"
        aria-expanded={open}
        aria-controls="{id}-list"
        aria-activedescendant={open && at >= 0 ? `${id}-${at}` : undefined}
        bind:value={text}
        onclick={() => (open = true)}
        oninput={() => (open = true)}
        onblur={() =>
          setTimeout(() => {
            if (text.trim()) add(text);
            open = false;
          }, 150)}
        onkeydown={keys}
        onpaste={paste}
        autocomplete="off"
        spellcheck="false"
      />
    </div>
  {/snippet}
  {#snippet children()}
    <div
      id="{id}-list"
      class="flex max-h-64 flex-col overflow-auto p-1"
      role="listbox"
      aria-label="Suggestions"
    >
      {#each found as c, i (c.value)}
        <button
          type="button"
          id="{id}-{i}"
          role="option"
          aria-selected={i === at}
          tabindex="-1"
          class="flex items-baseline gap-2 rounded-sm px-2 py-1 text-left {i === at
            ? 'bg-hover'
            : 'hover:bg-hover'}"
          onpointerdown={(e) => {
            e.preventDefault();
            add(c.value);
          }}
        >
          <span class="truncate text-sm">{c.value}</span>
          <span class="ml-auto max-w-[55%] truncate text-xs text-faint">{c.note}</span>
        </button>
      {:else}
        <div class="px-2 py-1 text-xs text-faint">
          {text ? 'Nothing here has that name. Enter takes it as it is.' : 'Type to search'}
        </div>
      {/each}
    </div>
  {/snippet}
</Popover>
