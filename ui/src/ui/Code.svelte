<script lang="ts">
  import { looks, paint, type Language } from '$lib/highlight';
  import Copy from './Copy.svelte';

  interface Props {
    text: string;
    language?: Language;
    /** Highest it may become before it scrolls. */
    most?: string;
    wrap?: boolean;
    label?: string;
  }
  let { text, language = 'text', most = '22rem', wrap = false, label = 'Text' }: Props = $props();
  // Colours are for reading, and nobody reads this much.
  const pieces = $derived(paint(text, text.length > 60_000 ? 'text' : language));
</script>

<div class="group relative rounded-md border border-line bg-canvas">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <pre
    class="m-0 overflow-auto p-2.5 font-mono text-xs leading-relaxed text-ink {wrap
      ? 'break-words whitespace-pre-wrap'
      : ''}"
    style="max-height:{most}"
    tabindex="0"
    aria-label={label}>{#each pieces as [t, look], i (i)}{#if look}<span class={looks[look]}>{t}</span
        >{:else}{t}{/if}{/each}</pre>
  <div
    class="absolute top-1 right-1 rounded-md bg-canvas opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
  >
    <Copy {text} />
  </div>
</div>
