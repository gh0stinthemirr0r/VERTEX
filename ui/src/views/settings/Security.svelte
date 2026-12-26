<script lang="ts">
  // The vault with everything secret, and machines whose keys are trusted.
  import Lock from '@lucide/svelte/icons/lock';
  import X from '@lucide/svelte/icons/x';
  import type { VaultStep } from '$lib/contract';
  import { plural } from '$lib/format';
  import { isDesktop, isMac } from '$lib/platform';
  import { prefs, type KnownHost } from '$lib/prefs.svelte';
  import { action, query } from '$lib/query.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Unlock from '../../ui/Unlock.svelte';
  import Line from './Line.svelte';

  const vault = $derived(workspace.vault);
  const change = action('vault.change', { quiet: true });
  const settings = query('app.settings', () => ({}));
  const save = action('app.setSettings');
  const idle = $derived((save.result ?? settings.data)?.lockAfterMinutes ?? 0);
  const system = $derived(
    workspace.info?.system === 'windows'
      ? 'Windows'
      : isMac && isDesktop
        ? 'your macOS keychain'
        : 'the keyring of this computer',
  );

  async function step(s: VaultStep): Promise<boolean> {
    const now = await change.run(s);
    if (now) workspace.vault = now;
    return !!now;
  }

  let setting = $state(false);
  let first = $state('');
  let second = $state('');
  const differs = $derived(second !== '' && second !== first);
  async function setPassword() {
    if (!(await step({ type: 'setPassword', password: first }))) return;
    setting = false;
    first = second = '';
    toast.good('The password is set');
  }

  async function removePassword() {
    const yes = await confirm.ask({
      title: 'Remove the password?',
      text: `The vault then opens with ${system} alone, for everybody who is signed in as you.`,
      yes: 'Remove it',
      danger: true,
    });
    if (yes) await step({ type: 'removePassword' });
  }

  async function useSystem(on: boolean) {
    const yes =
      on ||
      (await confirm.ask({
        title: 'Always ask for the password?',
        text: 'There is no way into the vault without it. If it is lost, every connection has to be set up again.',
        yes: 'Always ask',
        danger: true,
      }));
    if (yes) await step({ type: on ? 'useSystem' : 'stopUsingSystem' });
  }

  const hosts = $derived(prefs.get('hosts'));
  const forget = (h: KnownHost) =>
    prefs.set(
      'hosts',
      hosts.filter((x) => x !== h),
    );
</script>

<div class="scroll min-h-0 flex-1">
  <div class="flex max-w-3xl flex-col gap-6 px-4 py-4">
    <section aria-labelledby="vault">
      <h2 id="vault" class="heading m-0 mb-2">Vault</h2>
      {#if vault?.state === 'locked'}
        <Notice tone="note" title="The vault is locked">
          Devices cannot be asked anything until it is open. Watched devices go on being watched.
          <div class="mt-2"><Unlock onopen={() => toast.good('The vault is open')} /></div>
        </Notice>
      {:else if vault}
        <Line
          title={vault.items ? `${plural(vault.items, 'secret')} in it` : 'Nothing is stored yet'}
          text="API keys, passwords and private keys, encrypted with AES-256. They never leave this computer and never reach the window."
        >
          {#if vault.state === 'open' && (vault.hasPassword || vault.hasSystem)}
            <Button icon={Lock} onclick={() => void step({ type: 'lock' })}>Lock it now</Button>
          {/if}
        </Line>
        <Line
          title="Password"
          text={vault.hasPassword
            ? 'Opens the vault, also on another computer'
            : 'Protects the vault from others who use your account, and lets it be moved to another computer'}
        >
          {#if vault.hasPassword}
            <Button
              kind="quiet"
              disabled={!vault.hasSystem}
              hint={vault.hasSystem ? undefined : 'It is the only way to open the vault'}
              onclick={() => void removePassword()}
            >
              Remove
            </Button>
          {/if}
          <Button onclick={() => (setting = true)}>
            {vault.hasPassword ? 'Change' : 'Set a password'}
          </Button>
        </Line>
        <Line
          title="Open without asking"
          text={`With ${system}, for as long as you are signed in to this computer`}
        >
          <Switch
            checked={vault.hasSystem}
            disabled={vault.hasSystem && !vault.hasPassword}
            onchange={(on) => void useSystem(on)}
          >
            <span class="sr-only">Open without asking</span>
          </Switch>
        </Line>
        <Line title="Lock by itself" text="When nobody has touched the window for this long">
          <select
            class="field w-36"
            aria-label="Lock by itself"
            value={idle}
            onchange={(e) => {
              const now = save.result ?? settings.data;
              if (now) void save.run({ ...now, lockAfterMinutes: Number(e.currentTarget.value) });
            }}
          >
            {#each [...new Set([0, 5, 15, 30, 60, 240, idle])].sort((a, b) => a - b) as n (n)}
              <option value={n}>
                {n === 0 ? 'Never' : n % 60 === 0 ? plural(n / 60, 'hour') : plural(n, 'minute')}
              </option>
            {/each}
          </select>
        </Line>
      {/if}
      {#if change.error}<div class="mt-2"><FaultNote fault={change.error} /></div>{/if}
    </section>

    <section aria-labelledby="hosts">
      <h2 id="hosts" class="heading m-0 mb-1">Known hosts</h2>
      <p class="text mt-0 mb-2 text-sm text-soft">
        Other machines whose SSH key you accepted. Forgotten ones are asked about again. The keys of connected
        devices are kept with their connection.
      </p>
      {#each hosts as h (`${h.user}@${h.host}:${h.port}`)}
        <div class="flex items-center gap-3 border-b border-line py-2 last:border-b-0">
          <div class="min-w-0 flex-1">
            <div class="truncate font-mono text-xs">{h.user}@{h.host}{h.port === 22 ? '' : `:${h.port}`}</div>
            <div class="truncate font-mono text-2xs text-faint">{h.known}</div>
          </div>
          <Button small kind="quiet" icon={X} hint="Forget this host" onclick={() => forget(h)} />
        </div>
      {:else}
        <p class="m-0 text-sm text-faint">No other machine is known.</p>
      {/each}
    </section>
  </div>
</div>

<Dialog
  bind:open={setting}
  title={vault?.hasPassword ? 'Change the vault password' : 'Set a vault password'}
  about="Nobody can bring it back for you if it is lost."
  onsubmit={() => void setPassword()}
>
  <Field label="Password" hint="At least 10 characters">
    <input
      class="field"
      type="password"
      autocomplete="new-password"
      minlength="10"
      required
      bind:value={first}
    />
  </Field>
  <Field label="Once more" error={differs ? 'They are not the same' : null}>
    <input class="field" type="password" autocomplete="new-password" required bind:value={second} />
  </Field>
  {#if change.error && setting}<FaultNote fault={change.error} />{/if}
  {#snippet actions()}
    <Button onclick={() => (setting = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={change.busy} disabled={first.length < 10 || first !== second}>
      Set it
    </Button>
  {/snippet}
</Dialog>
