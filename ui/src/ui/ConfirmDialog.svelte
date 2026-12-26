<script lang="ts">
  import Button from './Button.svelte';
  import { confirm } from './confirm.svelte';
  import Dialog from './Dialog.svelte';
  import Field from './Field.svelte';

  const q = $derived(confirm.question);
  let typed = $state('');
  $effect(() => {
    void q;
    typed = '';
  });
  const ready = $derived(!q?.type || typed.trim() === q.type);
</script>

{#if q}
  <Dialog
    open
    title={q.title}
    width="30rem"
    onclose={() => confirm.reply(false)}
    onsubmit={() => ready && confirm.reply(true)}
  >
    <p class="m-0">{q.text}</p>
    {#if q.details?.length}
      <ul class="scroll m-0 max-h-52 list-none rounded-md border border-line bg-canvas p-2 font-mono text-xs">
        {#each q.details as d, i (i)}<li class="py-0.5 whitespace-pre-wrap wrap-anywhere">{d}</li>{/each}
      </ul>
    {/if}
    {#if q.type}
      <Field label="Type {q.type} to go on">
        <input class="field" bind:value={typed} autocomplete="off" />
      </Field>
    {/if}
    {#snippet actions()}
      <Button onclick={() => confirm.reply(false)}>Cancel</Button>
      <Button type="submit" kind={q.danger ? 'danger' : 'main'} disabled={!ready}>{q.yes}</Button>
    {/snippet}
  </Dialog>
{/if}
