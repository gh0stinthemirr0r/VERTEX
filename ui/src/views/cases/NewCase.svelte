<script lang="ts">
  // Starts a case, with what is in the trail if that belongs to it.
  import { freshCase } from '$lib/cases';
  import { plural } from '$lib/format';
  import { RpcFault } from '$lib/platform';
  import { call } from '$lib/rpc';
  import { router } from '$lib/router.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { trail } from '$lib/trail.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Field from '../../ui/Field.svelte';

  let { open = $bindable() }: { open: boolean } = $props();

  let title = $state('');
  let reference = $state('');
  let contact = $state('');
  let along = $state(true);
  let busy = $state(false);

  async function create() {
    busy = true;
    try {
      const fresh = { ...freshCase(title.trim()), reference: reference.trim(), contact: contact.trim() };
      const made = along && trail.items.length ? await trail.save(fresh) : await call('cases.save', fresh);
      open = false;
      title = reference = contact = '';
      router.go(`cases/${made.id}`);
    } catch (e) {
      toast.fault(RpcFault.from(e));
    } finally {
      busy = false;
    }
  }
</script>

<Dialog bind:open title="New case" onsubmit={() => void create()}>
  <Field label="What is it about?">
    <input class="field" required bind:value={title} placeholder="Branch 2 cannot reach the portal" />
  </Field>
  <div class="grid grid-cols-2 gap-3">
    <Field label="Ticket number"><input class="field" bind:value={reference} /></Field>
    <Field label="Contact"><input class="field" bind:value={contact} /></Field>
  </div>
  {#if trail.items.length}
    <Check bind:checked={along}>Take over the {plural(trail.items.length, 'step')} of the trail</Check>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (open = false)}>Cancel</Button>
    <Button type="submit" kind="main" {busy} disabled={!title.trim()}>Create</Button>
  {/snippet}
</Dialog>
