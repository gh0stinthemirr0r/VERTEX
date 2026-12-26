<script lang="ts">
  // Traffic of one kind, from left to right.
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import type { Region } from '$lib/contract';
  import { tip } from '../ui/tip.svelte';

  let {
    region: r,
    after,
  }: {
    region: Region;
    /** The line above, if there is one. What is the same is not said again. */
    after?: Region;
  } = $props();

  /** The first thing left out, and how many more. All of it is in the hint. */
  function brief(addresses: string[]): { text: string; all?: string } {
    const text = list(addresses);
    // Behind a comma, the exceptions are about all of them and not just the last.
    const [, what = '', comma = '', but = ''] = /^(.+?)(,?) except (.+)$/.exec(text) ?? [];
    const left = but.split(', ');
    if (left.length < 2) return { text };
    const who = what === 'any' ? 'any address' : what;
    // The last may stand for several that are not named here.
    const others = Number(/^\+(\d+) more$/.exec(left.at(-1) ?? '')?.[1] ?? 1);
    return { text: `${who}${comma} except ${left[0]} and ${left.length - 2 + others} more`, all: text };
  }

  const any = (l: string[]) => l.length === 0 || (l.length === 1 && l[0] === 'any');
  const list = (l: string[]) => l.join(', ');
  const sides = (x: Region) => [x.from, x.source, x.to, x.destination].map(list).join(' | ');
  const same = $derived(!!after && sides(after) === sides(r));
  const how = $derived(
    [any(r.applications) ? '' : list(r.applications), any(r.services) ? '' : list(r.services)]
      .filter(Boolean)
      .join(' on '),
  );
  const more = $derived(
    [
      any(r.users) ? '' : `users ${list(r.users)}`,
      any(r.categories) ? '' : `URL ${list(r.categories)}`,
      ...r.conditions,
    ].filter(Boolean),
  );
</script>

{#snippet side(zones: string[], addresses: string[])}
  <span class="min-w-0">
    {#if !any(zones)}<span class="tag mr-0.5 align-[1px]">{list(zones)}</span>{/if}
    {#if any(addresses)}<span class="text-xs">any address</span>
    {:else}
      {const b = $derived(brief(addresses))}
      <span class="font-mono text-xs break-words" {@attach tip(b.all)}>{b.text}</span>
    {/if}
  </span>
{/snippet}

<div class="text flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-0.5 text-sm">
  {#if same}
    <span class="text-faint">also</span>
  {:else}
    {@render side(r.from, r.source)}
    <ArrowRight size={13} class="shrink-0 self-center text-faint" />
    {@render side(r.to, r.destination)}
  {/if}
  <span class="text-soft">{how || 'everything'}</span>
  {#each more as m, i (i)}<span class="text-xs text-warn">{m}</span>{/each}
  {#if r.passesBy}
    <span
      class="text-xs text-faint"
      {@attach tip('Both ends are behind the same router or tunnel, which passes this on by itself.')}
    >
      does not come through here
    </span>
  {/if}
</div>
