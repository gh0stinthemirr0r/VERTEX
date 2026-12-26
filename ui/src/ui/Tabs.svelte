<script lang="ts">
  // The parts of a workspace. They are links, so each has an address.
  import { href } from '$lib/router.svelte';

  interface Tab {
    id: string;
    name: string;
    count?: number;
    alarm?: boolean;
  }
  let { tabs, at, base }: { tabs: Tab[]; at: string; base: string } = $props();
</script>

<nav class="-mb-px flex gap-1 overflow-x-auto" aria-label="Parts">
  {#each tabs as t (t.id)}
    <a
      href={href(t.id ? `${base}/${t.id}` : base)}
      aria-current={t.id === at ? 'page' : undefined}
      class="flex h-8 shrink-0 cursor-default items-center gap-1.5 border-b-2 px-2 text-sm whitespace-nowrap transition-colors {t.id ===
      at
        ? 'border-accent font-medium text-ink'
        : 'border-transparent text-soft hover:text-ink'}"
    >
      {t.name}
      {#if t.count}
        <span class="num rounded-sm px-1 text-2xs {t.alarm ? 'bg-bad-wash text-bad' : 'bg-raised text-soft'}">
          {t.count}
        </span>
      {/if}
    </a>
  {/each}
</nav>
