<script lang="ts">
  // Why a connection did not come about, with the answer that it needs.
  import type { TerminalPlace } from '$lib/contract';
  import { attempt, query } from '$lib/query.svelte';
  import type { RpcFault } from '$lib/rpc';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Notice from '../../ui/Notice.svelte';

  interface Props {
    fault: RpcFault;
    place: TerminalPlace;
    title: string;
    retry: (place: TerminalPlace) => void;
    close: () => void;
  }
  let { fault, place, title, retry, close }: Props = $props();

  const asks = $derived(
    place.type !== 'serial' &&
      (fault.kind === 'credentials' || (fault.kind === 'missing' && place.type === 'device')),
  );
  const kept = query('terminal.login', () => (place.type === 'device' ? place.source : null));
  let user = $state('');
  let port = $state(22);
  let password = $state('');
  let old = $state(false);
  let busy = $state(false);
  $effect(() => {
    if (place.type === 'host') [user, port, old] = [place.user, place.port, place.oldAlgorithms];
    else if (kept.data) [user, port, old] = [kept.data.user, kept.data.port, kept.data.oldAlgorithms];
  });

  async function trust() {
    const known = fault.fingerprint;
    if (!known) return;
    if (place.type === 'host') return retry({ ...place, known });
    if (place.type !== 'device' || !kept.data) return;
    const login = { ...kept.data, source: place.source, password: '', known };
    if (await attempt('terminal.setLogin', login)) retry(place);
  }

  async function sign(e: Event) {
    e.preventDefault();
    if (place.type === 'host') return retry({ ...place, user, proof: { type: 'password', password } });
    if (place.type !== 'device') return;
    busy = true;
    const known = kept.data?.known ?? null;
    const login = { source: place.source, user, port, password, known, oldAlgorithms: old };
    const saved = await attempt('terminal.setLogin', login);
    busy = false;
    if (saved) retry(place);
  }
</script>

<div class="mx-auto flex w-full max-w-lg flex-col gap-4 p-6">
  {#if fault.kind === 'untrusted' || fault.kind === 'changed'}
    {#if fault.kind === 'changed'}
      <Notice tone="bad" title="{title} answers with another key than before">
        It may have been set up again. It may also be somebody in between who wants the password. Find out
        which before you go on.
      </Notice>
    {:else}
      <Notice tone="note" title="Is this {title}?">
        Its key has not been seen here before. Compare it with what the device itself says, for example with
        <code class="font-mono text-xs">show ssh-fingerprints format base64 hash-type sha256</code>
        on a console that you trust.
      </Notice>
    {/if}
    <div class="rounded-md border border-line bg-canvas p-3 font-mono text-xs break-all">
      {fault.fingerprint}
    </div>
    <div class="flex gap-2">
      <Button kind={fault.kind === 'changed' ? 'danger' : 'main'} onclick={trust}>
        {fault.kind === 'changed' ? 'Trust the new key' : 'Yes, trust it'}
      </Button>
      <Button onclick={close}>No, close</Button>
    </div>
  {:else if asks}
    <form class="flex flex-col gap-3" onsubmit={sign}>
      <div>
        <h2 class="heading m-0 text-md">Sign in to {title}</h2>
        <p class="text mt-1 mb-0 text-sm text-soft">
          {fault.kind === 'credentials' ? fault.message : 'The console has a sign-in of its own.'}
          {place.type === 'device' ? 'It is kept in the vault.' : 'It is not kept.'}
        </p>
      </div>
      <div class="grid grid-cols-[1fr_6rem] gap-3">
        <Field label="User"><input class="field" autocomplete="off" required bind:value={user} /></Field>
        <Field label="Port">
          <input
            class="field num"
            type="number"
            min="1"
            max="65535"
            disabled={place.type === 'host'}
            bind:value={port}
          />
        </Field>
      </div>
      <Field label="Password">
        <input class="field" type="password" autocomplete="off" required bind:value={password} />
      </Field>
      {#if place.type === 'device'}
        <Check bind:checked={old}>Also allow algorithms that only old devices need</Check>
      {/if}
      <div class="flex gap-2">
        <Button type="submit" kind="main" {busy}>Sign in</Button>
        <Button onclick={close}>Close</Button>
      </div>
    </form>
  {:else}
    <FaultNote {fault} retry={() => retry(place)} />
    <div class="flex gap-2">
      <Button kind="main" onclick={() => retry(place)}>Try again</Button>
      <Button onclick={close}>Close</Button>
    </div>
  {/if}
</div>
