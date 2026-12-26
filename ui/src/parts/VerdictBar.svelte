<script lang="ts">
  // How many rules are needed, and how many never decide anything.
  import type { Assessment, Verdict } from '$lib/contract';
  import { compact, count, verdictAbout, verdictName } from '$lib/format';
  import { href } from '$lib/router.svelte';
  import { tip } from '../ui/tip.svelte';

  let { assessment: a, base = 'policy' }: { assessment: Assessment; base?: string } = $props();

  const order: Verdict[] = ['needed', 'shadowed', 'redundant', 'dead', 'undecided', 'disabled'];
  const fill: Record<Verdict, string> = {
    needed: 'bg-ramp-2',
    shadowed: 'bg-bad',
    redundant: 'bg-warn',
    dead: 'bg-faint',
    undecided: 'bg-note',
    disabled: 'bg-edge',
  };
  const parts = $derived(
    order.map((v) => ({ v, n: a.verdicts.find(([k]) => k === v)?.[1] ?? 0 })).filter((p) => p.n > 0),
  );
  const filter = (v: Verdict) => (v === 'disabled' ? 'disabled=yes' : `is=${v === 'dead' ? 'inactive' : v}`);
</script>

<div>
  <div
    class="flex h-2 gap-0.5 overflow-hidden rounded-sm"
    role="img"
    aria-label={parts.map((p) => `${p.n} ${verdictName[p.v]}`).join(', ')}
  >
    {#each parts as p (p.v)}<span class="{fill[p.v]} min-w-1" style="flex:{p.n}"></span>{/each}
  </div>
  <div class="mt-1.5 flex flex-wrap gap-x-4 gap-y-1 text-xs">
    {#each parts as p (p.v)}
      <a
        class="flex cursor-default items-center gap-1.5 text-soft hover:text-ink"
        href={href(base, { q: filter(p.v) })}
        {@attach tip(verdictAbout[p.v])}
      >
        <span class="size-2 rounded-xs {fill[p.v]}"></span>
        <span class="num font-medium text-ink">{compact(p.n)}</span>
        {verdictName[p.v].toLowerCase()}
      </a>
    {/each}
    {#if a.unused}
      <a
        class="flex cursor-default items-center gap-1.5 text-soft hover:text-ink"
        href={href(base, { q: 'hits=0' })}
      >
        <span class="num font-medium text-ink">{count(a.unused)}</span> never matched
      </a>
    {/if}
  </div>
</div>
