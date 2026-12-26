<script lang="ts">
  import type { Snippet } from 'svelte';
  import X from '@lucide/svelte/icons/x';
  import Button from './Button.svelte';

  interface Props {
    open: boolean;
    title: string;
    about?: string;
    width?: string;
    children: Snippet;
    /** Buttons at the bottom. */
    actions?: Snippet;
    onclose?: () => void;
    /** Called by the main button, or the Enter key. */
    onsubmit?: () => void;
  }
  let {
    open = $bindable(),
    title,
    about,
    width = '34rem',
    children,
    actions,
    onclose,
    onsubmit,
  }: Props = $props();

  function close() {
    open = false;
    onclose?.();
  }
</script>

{#if open}
  <dialog
    {@attach (node) => {
      node.showModal();
      // Where somebody goes on: the first field, else the button that is safe to press.
      const next =
        node.querySelector<HTMLElement>('[autofocus]') ??
        node.querySelector<HTMLElement>('[data-body] :is(input, textarea, select):not(:disabled)') ??
        node.querySelector<HTMLElement>('footer button[type=submit]:not(.btn-danger, :disabled)') ??
        node.querySelector<HTMLElement>('footer button');
      next?.focus();
      return () => node.close();
    }}
    oncancel={(e) => {
      e.preventDefault();
      close();
    }}
    aria-label={title}
    class="m-auto max-h-[88vh] animate-[rise_0.14s_ease-out] overflow-visible rounded-lg border border-edge bg-panel p-0 text-ink shadow-float backdrop:bg-black/50"
    style="width:min({width}, 94vw)"
  >
    <form
      class="flex max-h-[88vh] flex-col"
      onsubmit={(e) => {
        e.preventDefault();
        onsubmit?.();
      }}
    >
      <header class="flex items-start gap-3 border-b border-line px-4 py-3">
        <div class="min-w-0 flex-1">
          <h2 class="m-0 text-lg font-semibold">{title}</h2>
          {#if about}<p class="m-0 text-soft">{about}</p>{/if}
        </div>
        <Button kind="quiet" small icon={X} hint="Close" onclick={close} />
      </header>
      <div class="scroll flex flex-1 flex-col gap-3 p-4" data-body>{@render children()}</div>
      {#if actions}
        <footer class="flex items-center justify-end gap-2 border-t border-line px-4 py-3">
          {@render actions()}
        </footer>
      {/if}
    </form>
  </dialog>
{/if}
