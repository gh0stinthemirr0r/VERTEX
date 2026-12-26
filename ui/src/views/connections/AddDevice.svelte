<script lang="ts">
  // Connects a firewall or Panorama. An unknown certificate is shown to be
  // compared before anything secret is sent.
  import ShieldQuestion from '@lucide/svelte/icons/shield-question-mark';
  import type { Access, Certificate, Login, TrustChoice } from '$lib/contract';
  import { plural } from '$lib/format';
  import { action } from '$lib/query.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Facts from '../../ui/Facts.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Switch from '../../ui/Switch.svelte';

  let { open = $bindable() }: { open: boolean } = $props();

  let name = $state('');
  let address = $state('');
  let how = $state<'password' | 'key'>('password');
  let user = $state('');
  let password = $state('');
  let remember = $state(true);
  let key = $state('');
  let access = $state<Access>('readOnly');
  let pem = $state('');
  let useAuthority = $state(false);
  let certificate = $state.raw<Certificate>();

  const add = action('connections.add', { quiet: true });

  function clear() {
    name = address = user = password = key = pem = '';
    certificate = undefined;
    add.clear();
  }

  async function connect(trust?: TrustChoice) {
    const login: Login =
      how === 'key'
        ? { type: 'key', key: key.trim() }
        : { type: 'password', user: user.trim(), password, remember };
    const chosen: TrustChoice =
      trust ?? (useAuthority && pem.trim() ? { type: 'authority', pem } : { type: 'system' });
    const done = await add.run({ name: name.trim(), address: address.trim(), trust: chosen, login, access });
    if (!done) {
      certificate = add.error?.kind === 'untrusted' ? (add.error.certificate ?? undefined) : undefined;
      return;
    }
    open = false;
    clear();
    await workspace.reload();
    toast.good(
      done.panorama
        ? `${done.name} is connected, with ${plural(done.devices.length, 'firewall')}`
        : `${done.name} is connected`,
    );
    void workspace.open(done.id);
  }

  const complete = $derived(!!address.trim() && (how === 'key' ? !!key.trim() : !!user.trim() && !!password));
</script>

<Dialog
  bind:open
  title={certificate ? 'Is this the device?' : 'Connect a device'}
  about={certificate ? undefined : 'A firewall, or Panorama with every firewall it manages'}
  onclose={clear}
  onsubmit={() =>
    void connect(certificate ? { type: 'pinned', fingerprint: certificate.fingerprint } : undefined)}
>
  {#if certificate}
    <Notice tone="warn" title="This computer does not know its certificate">
      That is usual for firewalls with their own certificate. Compare the fingerprint before you go on.
      Nothing secret has been sent yet.
    </Notice>
    <Facts
      names="7rem"
      facts={[
        ['Fingerprint', certificate.fingerprint, true],
        ['Issued to', certificate.subject],
        ['Issued by', certificate.selfSigned ? 'itself' : certificate.issuer],
        ['Names', certificate.names.join(', ')],
        ['Valid', `${certificate.notBefore} to ${certificate.notAfter}`],
      ]}
    />
    <p class="m-0 text-xs text-faint">
      From now on only this certificate is accepted for {address}. You are asked again when it changes.
    </p>
  {:else}
    <Field label="Address" hint="Name or address of the management interface, with a port if it is not 443">
      <!-- svelte-ignore a11y_autofocus -->
      <input
        class="field"
        bind:value={address}
        placeholder="firewall.example.com"
        autocomplete="off"
        spellcheck="false"
        autofocus
      />
    </Field>
    <Field label="Name" hint="Its own name is used when this is empty">
      <input class="field" bind:value={name} autocomplete="off" />
    </Field>
    <Field label="Sign in with" group>
      <Choice
        label="Sign in with"
        bind:value={how}
        options={[
          { value: 'password', name: 'User and password' },
          { value: 'key', name: 'API key' },
        ]}
      />
    </Field>
    {#if how === 'key'}
      <Field label="API key">
        <input class="field" type="password" bind:value={key} autocomplete="off" />
      </Field>
    {:else}
      <div class="grid grid-cols-2 gap-3">
        <Field label="User">
          <input class="field" bind:value={user} autocomplete="off" spellcheck="false" />
        </Field>
        <Field label="Password">
          <input class="field" type="password" bind:value={password} autocomplete="off" />
        </Field>
      </div>
      <Switch bind:checked={remember} hint="Without it, only the API key made with it is kept">
        Keep the password for the console
      </Switch>
    {/if}
    <Field
      label="Access"
      hint={access === 'full'
        ? 'Changes are still asked for one by one.'
        : 'VERTEX refuses every request that could change something. At a console, the rights of its user count.'}
      group
    >
      <Choice
        label="Access"
        bind:value={access}
        options={[
          { value: 'readOnly', name: 'Read only' },
          { value: 'full', name: 'May change things' },
        ]}
      />
    </Field>
    <Switch bind:checked={useAuthority} hint="For devices whose certificate comes from a private authority">
      Trust a certificate authority of my own
    </Switch>
    {#if useAuthority}
      <Field label="Its certificate">
        <textarea class="field" rows="4" bind:value={pem} placeholder="-----BEGIN CERTIFICATE-----"
        ></textarea>
      </Field>
    {/if}
    {#if add.error && add.error.kind !== 'untrusted'}<FaultNote fault={add.error} />{/if}
  {/if}
  {#snippet actions()}
    {#if certificate}
      <Button onclick={() => (certificate = undefined)}>Back</Button>
      <Button type="submit" kind="main" icon={ShieldQuestion} busy={add.busy}>
        Yes, trust this certificate
      </Button>
    {:else}
      <Button onclick={() => (open = false)}>Cancel</Button>
      <Button type="submit" kind="main" busy={add.busy} disabled={!complete}>Connect</Button>
    {/if}
  {/snippet}
</Dialog>
