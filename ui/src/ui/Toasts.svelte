<script lang="ts">
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import Info from '@lucide/svelte/icons/info';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import X from '@lucide/svelte/icons/x';
  import { toast } from '$lib/toasts.svelte';
  import Button from './Button.svelte';

  const icons = { note: Info, good: CircleCheck, warn: TriangleAlert, bad: CircleAlert };
  const inks = { note: 'text-note', good: 'text-good', warn: 'text-warn', bad: 'text-bad' };
</script>

<div
  class="pointer-events-none fixed right-4 bottom-12 z-50 m-0 flex w-96 max-w-[90vw] flex-col gap-2 border-0 bg-transparent p-0"
  aria-live="polite"
>
  {#each toast.all as t (t.id)}
    {const Icon = $derived(icons[t.tone])}
    <div
      class="pointer-events-auto flex animate-[rise_0.16s_ease-out] items-start gap-2.5 rounded-lg border border-edge bg-raised py-2 pr-1.5 pl-3 shadow-float"
    >
      <Icon size={16} class="mt-0.5 shrink-0 {inks[t.tone]}" />
      <div class="text min-w-0 flex-1 text-sm">
        <div class="break-words">{t.text}</div>
        {#if t.detail}<div class="text-xs break-words text-soft">{t.detail}</div>{/if}
      </div>
      {#if t.action}
        <Button
          small
          onclick={() => {
            t.action?.run();
            toast.drop(t.id);
          }}
        >
          {t.action.name}
        </Button>
      {/if}
      <Button kind="quiet" small icon={X} hint="Close" onclick={() => toast.drop(t.id)} />
    </div>
  {/each}
</div>
