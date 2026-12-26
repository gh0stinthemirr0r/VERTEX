<script lang="ts">
  import type { Snippet } from 'svelte';
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import Info from '@lucide/svelte/icons/info';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import type { Tone } from '$lib/format';

  interface Props {
    tone?: Tone;
    title?: string;
    children?: Snippet;
    actions?: Snippet;
  }
  let { tone = 'note', title, children, actions }: Props = $props();

  const icons = { plain: Info, note: Info, good: CircleCheck, warn: TriangleAlert, bad: CircleAlert };
  const looks = {
    plain: 'border-line bg-raised text-soft',
    note: 'border-transparent bg-note-wash text-note',
    good: 'border-transparent bg-good-wash text-good',
    warn: 'border-transparent bg-warn-wash text-warn',
    bad: 'border-transparent bg-bad-wash text-bad',
  };
  const Icon = $derived(icons[tone]);
</script>

<div
  class="flex items-start gap-2.5 rounded-md border px-3 py-2 {looks[tone]}"
  role={tone === 'bad' ? 'alert' : undefined}
>
  <Icon size={16} class="mt-0.5 shrink-0" />
  <div class="text min-w-0 flex-1 text-sm text-ink">
    {#if title}<div class="font-semibold">{title}</div>{/if}
    {#if children}<div class={title ? 'text-soft' : ''}>{@render children()}</div>{/if}
  </div>
  {#if actions}<div class="flex shrink-0 items-center gap-1.5">{@render actions()}</div>{/if}
</div>
