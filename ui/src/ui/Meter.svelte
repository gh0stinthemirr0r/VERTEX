<script lang="ts">
  import type { Tone } from '$lib/format';

  /** `share` goes from 0 to 1. */
  let { share, tone = 'plain', label }: { share: number; tone?: Tone; label: string } = $props();
  const fills = { plain: 'bg-accent', note: 'bg-note', good: 'bg-good', warn: 'bg-warn', bad: 'bg-bad' };
  const percent = $derived(Math.min(100, Math.max(0, share * 100)));
</script>

<div
  class="h-1.5 w-full overflow-hidden rounded-full"
  style="background:color-mix(in srgb, var(--{tone === 'plain' ? 'accent' : tone}) 18%, var(--raised))"
  role="meter"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={Math.round(percent)}
>
  <div class="h-full rounded-full {fills[tone]}" style="width:{percent}%"></div>
</div>
