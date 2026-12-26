<script lang="ts">
  // What was found out about a device, the worst first, with what to do.
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import CircleHelp from '@lucide/svelte/icons/circle-help';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import type { Grade, Health } from '$lib/contract';
  import { byGrade } from '$lib/fleet.svelte';
  import { topic } from '$lib/format';
  import { href } from '$lib/router.svelte';
  import Section from '../ui/Section.svelte';

  /** The device it is about, for procedures that help. */
  let { health, source }: { health: Health[]; source?: string } = $props();

  const icons = { bad: CircleAlert, attention: TriangleAlert, unknown: CircleHelp, good: CircleCheck };
  const inks: Record<Grade, string> = {
    bad: 'text-bad',
    attention: 'text-warn',
    unknown: 'text-faint',
    good: 'text-good',
  };
  const open = $derived(byGrade(health.filter((h) => h.grade === 'bad' || h.grade === 'attention')));
  const unknown = $derived(health.filter((h) => h.grade === 'unknown'));
  const good = $derived(health.filter((h) => h.grade === 'good'));
</script>

{#snippet line(h: Health)}
  {const Icon = $derived(icons[h.grade])}
  <div class="flex gap-3 border-b border-line py-2.5 last:border-b-0">
    <span class="mt-0.5 shrink-0 {inks[h.grade]}"><Icon size={16} /></span>
    <div class="text min-w-0 flex-1 text-sm">
      <div class="flex flex-wrap items-baseline gap-x-2">
        <span class="font-medium">{h.title}</span>
        {#if topic(h.area) !== h.title}<span class="text-xs text-faint">{topic(h.area)}</span>{/if}
      </div>
      <div class="text-soft">{h.summary}</div>
      {#if h.details.length}
        <ul class="m-0 mt-1 list-none p-0 font-mono text-xs">
          {#each h.details.slice(0, 8) as d, i (i)}<li>{d}</li>{/each}
          {#if h.details.length > 8}<li class="text-faint">and {h.details.length - 8} more</li>{/if}
        </ul>
      {/if}
      {#if h.advice}<div class="mt-1"><span class="font-medium">What to do:</span> {h.advice}</div>{/if}
      {#if h.runbook && source}
        <a class="link mt-1 inline-block" href={href('diagnose', { id: h.runbook, source })}>
          Go through it step by step
        </a>
      {/if}
    </div>
  </div>
{/snippet}

{#if open.length}
  <Section title="Needs attention" note={open.length}>
    {#each open as h (h.id)}{@render line(h)}{/each}
  </Section>
{/if}
{#if unknown.length}
  <Section title="Could not be told" note={unknown.length} open={!open.length}>
    {#each unknown as h (h.id)}{@render line(h)}{/each}
  </Section>
{/if}
{#if good.length}
  <Section
    title={open.length || unknown.length ? 'In order' : 'Everything is in order'}
    note={good.length}
    open={!open.length}
  >
    {#each good as h (h.id)}{@render line(h)}{/each}
  </Section>
{/if}
