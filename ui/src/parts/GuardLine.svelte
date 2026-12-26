<script lang="ts">
  // One statement, held against one place, with what goes against it.
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import type { GuardResult, On } from '$lib/contract';
  import { guardName, guardTone } from '$lib/format';
  import Badge from '../ui/Badge.svelte';
  import DecidedList from './DecidedList.svelte';

  interface Props {
    result: GuardResult;
    on?: On | null;
    /** Leave the statement out where it is clear which one is meant. */
    bare?: boolean;
  }
  let { result: r, on = null, bare = false }: Props = $props();
</script>

<div class="border-b border-line py-2 last:border-b-0">
  <div class="flex min-w-0 flex-wrap items-center gap-2 text-sm">
    {#if r.before && r.before !== r.state}
      <Badge tone={guardTone[r.before]}>{guardName[r.before]}</Badge>
      <ArrowRight size={13} class="text-faint" />
    {/if}
    <Badge tone={guardTone[r.state]}>{guardName[r.state]}</Badge>
    {#if !bare}<span class="font-medium">{r.guard.name || r.statement}</span>{/if}
    <span class={bare ? 'font-medium' : 'text-soft'}>{r.place}</span>
    {#if r.note}<span class="text-soft">{r.note}</span>{/if}
  </div>
  {#if !bare && r.guard.name && r.guard.name !== r.statement}
    <div class="text mt-0.5 font-mono text-xs text-soft">{r.statement}</div>
  {/if}
  {#if r.against.length}
    <div class="mt-1 border-l-2 border-bad pl-3">
      <DecidedList decided={r.against} on={on && { ...on, target: r.target }} first={12} />
    </div>
  {/if}
</div>
