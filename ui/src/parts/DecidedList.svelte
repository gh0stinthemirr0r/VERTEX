<script lang="ts">
  // What happens to traffic, by the rules that decide about it.
  import type { Decided, On } from '$lib/contract';
  import { plural } from '$lib/format';
  import Badge from '../ui/Badge.svelte';
  import Grow from '../ui/Grow.svelte';
  import ActionMark from './ActionMark.svelte';
  import RegionLine from './RegionLine.svelte';
  import RuleName from './RuleName.svelte';

  interface Props {
    decided: Decided[];
    on?: On | null;
    /** Shows only so many at first, where something else follows. */
    first?: number;
  }
  let { decided, on, first }: Props = $props();
</script>

<ol class="m-0 flex list-none flex-col p-0">
  <Grow items={decided} {first} as="li">
    {#snippet children(d)}
      <li class="flex flex-col gap-1 border-b border-line py-2 last:border-b-0">
        <div class="flex min-w-0 items-center gap-2">
          <ActionMark action={d.action} />
          <span class="min-w-0 truncate font-medium">
            <RuleName rule={d.rule} {on} name="No rule matches" />
          </span>
          {#if d.position !== null}<span class="num text-xs text-faint">rule {d.position + 1}</span>{/if}
          <span class="flex-1"></span>
          {#if d.action === 'allow' && !d.inspected}<Badge
              tone="warn"
              hint="No security profile looks at this traffic"
            >
              Not inspected
            </Badge>{/if}
          {#if !d.logged}<Badge tone="warn" hint="Sessions leave no trace in the log">Not logged</Badge>{/if}
        </div>
        {#each d.regions as r, k (k)}<RegionLine region={r} after={d.regions[k - 1]} />{/each}
        {#if d.more}<div class="text-xs text-faint">and {plural(d.more, 'more part')}</div>{/if}
      </li>
    {/snippet}
  </Grow>
</ol>
