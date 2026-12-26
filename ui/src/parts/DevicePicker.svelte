<script lang="ts">
  // One or several devices that can be asked something.
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import type { Source } from '$lib/contract';
  import { plural } from '$lib/format';
  import { workspace } from '$lib/workspace.svelte';
  import Check from '../ui/Check.svelte';
  import Popover from '../ui/Popover.svelte';
  import SourceMark from './SourceMark.svelte';

  interface Props {
    chosen: string[];
    /** Only one. */
    single?: boolean;
    /** Which can be chosen. Firewalls when left out. */
    of?: Source[];
    label?: string;
    onchange?: () => void;
  }
  let { chosen = $bindable(), single = false, of, label = 'Devices', onchange }: Props = $props();

  let open = $state(false);
  let find = $state('');
  const all = $derived(of ?? workspace.firewalls);
  const shown = $derived(
    all.filter((s) =>
      [s.name, s.model, ...s.groups].join(' ').toLowerCase().includes(find.trim().toLowerCase()),
    ),
  );
  const groups = $derived([...new Set(all.flatMap((s) => s.groups))].sort());
  const name = $derived.by(() => {
    if (!chosen.length) return single ? 'Choose a device' : 'Choose devices';
    if (chosen.length === 1) return workspace.sourceName(chosen[0] ?? '');
    return chosen.length === all.length ? `All ${chosen.length} devices` : plural(chosen.length, 'device');
  });

  function set(next: string[]) {
    chosen = next;
    onchange?.();
  }
  const group = (g: string) => all.filter((s) => s.groups.includes(g)).map((s) => s.id);
  const whole = (g: string) => group(g).every((id) => chosen.includes(id));
  /** Adds a group, or leaves it out when all of it is chosen already. */
  function toggleGroup(g: string) {
    const ids = group(g);
    set(whole(g) ? chosen.filter((c) => !ids.includes(c)) : [...new Set([...chosen, ...ids])]);
  }
  const toggle = (id: string, on: boolean) => set(on ? [...chosen, id] : chosen.filter((c) => c !== id));
</script>

<Popover bind:open {label} class="w-80">
  {#snippet trigger({ toggle: turn })}
    <button
      type="button"
      class="btn max-w-72 justify-between bg-canvas"
      onclick={turn}
      aria-haspopup="dialog"
      aria-expanded={open}
    >
      <span class="truncate">{name}</span><ChevronDown size={14} class="shrink-0 text-faint" />
    </button>
  {/snippet}
  {#snippet children(close)}
    <div class="flex max-h-96 flex-col">
      <div class="flex flex-col gap-2 border-b border-line p-2">
        <input class="field" placeholder="Find" aria-label="Find a device" bind:value={find} />
        {#if !single}
          <div class="flex flex-wrap gap-x-3 gap-y-1 text-xs">
            <button
              type="button"
              class="link"
              onclick={() => set([...new Set([...chosen, ...shown.map((s) => s.id)])])}
            >
              All
            </button>
            <button type="button" class="link" onclick={() => set([])}>None</button>
            {#each groups as g (g)}
              <button
                type="button"
                class={['link', whole(g) && 'font-semibold']}
                aria-pressed={whole(g)}
                onclick={() => toggleGroup(g)}
              >
                {g}
              </button>
            {/each}
          </div>
        {/if}
      </div>
      <div class="scroll flex-1 p-1">
        {#each shown as s (s.id)}
          {#if single}
            <button
              type="button"
              class="flex h-7 w-full items-center gap-2 rounded-md px-2 text-left {chosen.includes(s.id)
                ? 'bg-accent-wash'
                : 'hover:bg-hover'}"
              onclick={() => {
                set([s.id]);
                close();
              }}
            >
              <SourceMark source={s} size={14} /><span class="flex-1 truncate">{s.name}</span>
              <span class="text-2xs text-faint">{s.model}</span>
            </button>
          {:else}
            <div class="flex h-7 items-center gap-2 rounded-md px-2 hover:bg-hover">
              <Check checked={chosen.includes(s.id)} onchange={(on) => toggle(s.id, on)}>
                <SourceMark source={s} size={14} /><span class="truncate">{s.name}</span>
              </Check>
              <span class="ml-auto shrink-0 text-2xs text-faint">{s.role ?? ''} {s.model}</span>
            </div>
          {/if}
        {:else}
          <p class="m-0 p-2 text-soft">{all.length ? 'Nothing has that name.' : 'No device is connected.'}</p>
        {/each}
      </div>
    </div>
  {/snippet}
</Popover>
