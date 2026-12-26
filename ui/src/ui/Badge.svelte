<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import type { Tone } from '$lib/format';
  import { tip } from './tip.svelte';

  interface Props {
    tone?: Tone | 'trail' | 'accent';
    icon?: Component<{ size?: number | string }>;
    hint?: string;
    children: Snippet;
  }
  let { tone = 'plain', icon: Icon, hint, children }: Props = $props();

  const looks = {
    plain: 'bg-raised text-soft border-line',
    good: 'bg-good-wash text-good border-transparent',
    note: 'bg-note-wash text-note border-transparent',
    warn: 'bg-warn-wash text-warn border-transparent',
    bad: 'bg-bad-wash text-bad border-transparent',
    trail: 'bg-trail-wash text-trail border-transparent',
    accent: 'bg-accent-wash text-accent border-transparent',
  };
</script>

<span
  class="inline-flex h-[1.2rem] max-w-full shrink-0 items-center gap-1 rounded-sm border px-1.5 text-2xs font-medium whitespace-nowrap {looks[
    tone
  ]}"
  {@attach tip(hint)}
>
  {#if Icon}<Icon size={11} />{/if}
  <span class="truncate">{@render children()}</span>
</span>
