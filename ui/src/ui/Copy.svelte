<script lang="ts">
  import CheckIcon from '@lucide/svelte/icons/check';
  import CopyIcon from '@lucide/svelte/icons/copy';
  import Button from './Button.svelte';

  interface Props {
    text: string | (() => string | Promise<string>);
    /** Words on the button. Only a symbol without. */
    name?: string;
    small?: boolean;
    kind?: 'plain' | 'quiet';
  }
  let { text, name, small = true, kind = 'quiet' }: Props = $props();
  let done = $state(false);

  async function copy() {
    await navigator.clipboard.writeText(typeof text === 'string' ? text : await text());
    done = true;
    setTimeout(() => (done = false), 1200);
  }
</script>

{#if name}
  <Button {small} {kind} icon={done ? CheckIcon : CopyIcon} onclick={copy}>{done ? 'Copied' : name}</Button>
{:else}
  <Button {small} {kind} icon={done ? CheckIcon : CopyIcon} hint={done ? 'Copied' : 'Copy'} onclick={copy} />
{/if}
