<script lang="ts">
  // How a name in a rule unfolds into what it stands for.
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import type { On, Unfolded } from '$lib/contract';
  import { inspector } from '$lib/inspector.svelte';
  import Self from './Unfold.svelte';

  let { items, on, depth = 0 }: { items: Unfolded[]; on: On; depth?: number } = $props();

  let closed = $state(new Set<string>());

  const follow = (u: Unfolded) => (u.object ? inspector.object(on, u.object) : inspector.address(on, u.name));
  const linked = (u: Unfolded) => !!u.object || (/^[\d.:a-f/-]+$/i.test(u.name) && /[.:]/.test(u.name));
  const isOpen = (u: Unfolded) => (depth < 1 && u.children.length <= 12) !== closed.has(u.name);

  function toggle(u: Unfolded) {
    const next = new Set(closed);
    if (!next.delete(u.name)) next.add(u.name);
    closed = next;
  }
</script>

<ul class="m-0 list-none p-0 {depth ? 'ml-1.5 border-l border-line pl-2' : ''}">
  {#each items as u, i (i)}
    <li class="py-px">
      <div class="flex min-w-0 items-baseline gap-1">
        {#if u.children.length}
          <button
            type="button"
            class="shrink-0 self-center text-faint"
            aria-label="Members of {u.name}"
            aria-expanded={isOpen(u)}
            onclick={() => toggle(u)}
          >
            <ChevronRight size={12} class="transition-transform {isOpen(u) ? 'rotate-90' : ''}" />
          </button>
        {/if}
        {#if linked(u)}
          <button
            type="button"
            class="link truncate text-left {u.object ? 'text-sm' : 'font-mono text-xs'}"
            onclick={() => follow(u)}
          >
            {u.name}
          </button>
        {:else}
          <span class="text truncate text-sm">{u.name}</span>
        {/if}
        {#if u.problem}
          <span class="truncate text-xs text-bad">{u.problem}</span>
        {:else if u.children.length}
          <span class="num shrink-0 text-xs text-faint">{u.children.length}</span>
        {/if}
        {#if u.value && u.value !== u.name && !u.children.length}
          <span class="text truncate font-mono text-xs text-soft" data-cut="">{u.value}</span>
        {/if}
      </div>
      {#if u.children.length && isOpen(u)}<Self items={u.children} {on} depth={depth + 1} />{/if}
    </li>
  {/each}
</ul>
