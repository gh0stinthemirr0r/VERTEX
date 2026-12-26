<script lang="ts">
  // What a change does to traffic, by the rules responsible before and after.
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import type { On, PolicyChange } from '$lib/contract';
  import { count, effectName, effectTone } from '$lib/format';
  import Badge from '../ui/Badge.svelte';
  import Grow from '../ui/Grow.svelte';
  import ActionMark from './ActionMark.svelte';
  import RegionLine from './RegionLine.svelte';
  import RuleName from './RuleName.svelte';

  interface Props {
    change: PolicyChange;
    /** Where the rules before and after can be looked up. */
    before?: On | null;
    after?: On | null;
  }
  let { change, before = null, after = null }: Props = $props();
</script>

<ol class="m-0 flex list-none flex-col p-0">
  <Grow items={change.rows} first={20} as="li">
    {#snippet children(r)}
      <li class="flex flex-col gap-1 border-b border-line py-2 last:border-b-0">
        <div class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-sm">
          <Badge tone={effectTone[r.kind]}>{effectName[r.kind]}</Badge>
          <ActionMark action={r.beforeAction} muted />
          <span class="min-w-0 truncate"><RuleName rule={r.before} name={r.beforeName} on={before} /></span>
          <ArrowRight size={13} class="shrink-0 text-faint" />
          <ActionMark action={r.afterAction} />
          <span class="min-w-0 truncate font-medium">
            <RuleName rule={r.after} name={r.afterName} on={after} />
          </span>
        </div>
        {#each r.regions as region, k (k)}<RegionLine {region} after={r.regions[k - 1]} />{/each}
        {#if r.more}<div class="text-xs text-faint">and {count(r.more)} more parts</div>{/if}
      </li>
    {/snippet}
  </Grow>
</ol>
{#if !change.complete}
  <p class="m-0 pt-2 text-xs text-soft">
    There is more than fits here. The most serious differences come first.
  </p>
{/if}
