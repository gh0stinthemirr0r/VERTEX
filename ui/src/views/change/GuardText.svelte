<script lang="ts">
  // All statements as one text, the same that a pipeline reads.
  import type { Guard } from '$lib/contract';
  import { plural } from '$lib/format';
  import { pickText, RpcFault, saveText } from '$lib/platform';
  import { action } from '$lib/query.svelte';
  import { call } from '$lib/rpc';
  import { toast } from '$lib/toasts.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';

  let {
    open = $bindable(),
    saved,
    onsaved,
  }: { open: boolean; saved: Guard[]; onsaved: () => void } = $props();

  let text = $state('');
  let read = $state.raw<Guard[]>([]);
  let problem = $state('');
  const replace = action('guards.replace', { quiet: true });

  $effect(() => {
    void call('guards.write', {}).then((t) => (text = t));
  });
  $effect(() => {
    const asked = text;
    const timer = setTimeout(async () => {
      try {
        const found = await call('guards.read', asked);
        if (asked !== text) return;
        read = found;
        problem = '';
      } catch (e) {
        if (asked === text) problem = RpcFault.from(e).message;
      }
    }, 150);
    return () => clearTimeout(timer);
  });

  async function load() {
    text = (await pickText('.txt,.guards,text/plain')) ?? text;
  }

  async function finish() {
    const names = new Set(read.map((g) => g.name));
    const gone = saved.filter((g) => !names.has(g.name));
    if (gone.length) {
      const yes = await confirm.ask({
        title: `Delete ${plural(gone.length, 'guardrail')}?`,
        text: 'These are not in the text any more.',
        details: gone.map((g) => g.name),
        yes: 'Delete them',
        danger: true,
      });
      if (!yes) return;
    }
    const all = await replace.run(text);
    if (!all) return;
    open = false;
    toast.good(`${plural(all.length, 'guardrail')} saved`);
    onsaved();
  }
</script>

<Dialog
  bind:open
  title="Guardrails as text"
  about="One statement on each line. A pipeline reads the same text: vertex test firewall.xml guardrails.txt"
  width="60rem"
  onsubmit={() => void finish()}
>
  <textarea
    class="field h-72 resize-y py-2 font-mono text-xs leading-relaxed"
    aria-label="Statements"
    spellcheck="false"
    wrap="off"
    bind:value={text}></textarea>
  <div class="min-h-5 text-sm">
    {#if problem}<span class="text-bad">{problem}</span>
    {:else}<span class="text-soft">{plural(read.length, 'statement')}</span>{/if}
  </div>
  <div class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs text-soft">
    {#each [['Visitors stay out: block zone guest -> 10.0.0.0/8  # reason', 'A name before the colon, a reason after the number sign'], ['block zone outside -> any:22,3389', 'Ports behind the address, /udp for UDP'], ['block any except SRV-Mail -> zone outside any:25', 'Addresses can be left out on both sides'], ['allow user known-user zone inside -> zone outside ssl web-browsing', 'Users, zones and applications'], ['[Headquarters, Branches]', 'The lines below apply only there'], ['+same-zone  +forged', 'Count what stays within a zone, or forged sources, too']] as [form, means] (form)}
      <code class="font-mono text-ink">{form}</code><span>{means}</span>
    {/each}
  </div>
  {#if replace.error}<FaultNote fault={replace.error} />{/if}
  {#snippet actions()}
    <Button onclick={() => void load()}>Open a file</Button>
    <Button onclick={() => void saveText('guardrails.txt', text)}>Save as a file</Button>
    <span class="flex-1"></span>
    <Button onclick={() => (open = false)}>Cancel</Button>
    <Button type="submit" kind="main" busy={replace.busy} disabled={!!problem}>Save</Button>
  {/snippet}
</Dialog>
