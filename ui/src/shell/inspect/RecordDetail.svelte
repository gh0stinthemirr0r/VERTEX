<script lang="ts">
  // One entry of a log, a session or anything else made of names and values.
  import Route from '@lucide/svelte/icons/route';
  import type { PolicyKind } from '$lib/contract';
  import { sentence } from '$lib/format';
  import { logField } from '$lib/logs';
  import { action } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import { inspector } from '$lib/inspector.svelte';
  import Button from '../../ui/Button.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Head from './Head.svelte';

  interface Props {
    title: string;
    subtitle: string;
    fields: [string, string][];
    source?: string;
  }
  let { title, subtitle, fields, source }: Props = $props();
  let find = $state('');

  const value = (...names: string[]) =>
    names.map((n) => fields.find(([k]) => k === n)?.[1]).find(Boolean) ?? '';
  const src = $derived(value('src', 'source'));
  const dst = $derived(value('dst', 'destination'));
  const port = $derived(value('dport', 'destination port'));
  const app = $derived(value('app', 'application'));
  const proto = $derived(value('proto', 'protocol'));
  /** By the name people use, or the one that a filter for logs needs. */
  const shown = $derived(
    fields
      .filter(([, v]) => v !== '')
      .map(([k, v]) => ({ k, v, name: sentence(logField(k)) }))
      .filter(({ k, v, name }) => `${name} ${k} ${v}`.toLowerCase().includes(find.toLowerCase())),
  );
  /** The firewall that says all this, in a message by its serial number. */
  const firewall = $derived(
    source ?? workspace.sources.find((s) => s.serial && s.serial === value('serial'))?.id,
  );
  const on = $derived(workspace.around(firewall, value('vsys') || undefined));
  const named = action('policy.named');
  const rules: Record<string, PolicyKind> = { rule: 'security', policy_name: 'decryption' };
  async function openRule(kind: PolicyKind, name: string) {
    if (!firewall) return;
    const vsys = value('vsys');
    const found = await named.run({ source: firewall, kind, name, ...(vsys ? { vsys } : {}) });
    if (found) inspector.rule(found.on, found.rule);
  }
  const isAddress = (v: string) => /^\d+\.\d+\.\d+\.\d+$|^[\da-f]*:[\da-f:]+$/i.test(v);
</script>

<Head {title} about={subtitle}>
  {#snippet actions()}
    {#if src && dst}
      <Button
        small
        icon={Route}
        onclick={() =>
          router.go('trace', {
            source: src,
            destination: dst,
            port: port === '0' ? '' : port,
            app,
            protocol: proto,
            device: firewall,
            ...workspace.link(on),
          })}
      >
        Trace this session
      </Button>
    {/if}
    <Copy name="Copy" kind="plain" text={() => fields.map(([k, v]) => `${k}: ${v}`).join('\n')} />
  {/snippet}
</Head>
<div class="p-3">
  <input class="field mb-2" placeholder="Find a field" aria-label="Find a field" bind:value={find} />
  <dl class="m-0 grid grid-cols-[9rem_minmax(0,1fr)] gap-x-3 gap-y-0.5 text-sm">
    {#each shown as { k, v, name }, i (i)}
      <dt class="truncate text-soft" title={k === name ? undefined : k}>{name}</dt>
      <dd class="m-0 font-mono text-xs leading-5 break-words">
        {#if isAddress(v) && on}
          <button type="button" class="link" onclick={() => inspector.address(on, v)}>{v}</button>
        {:else if rules[k] && firewall}
          {const kind = $derived(rules[k])}
          <button type="button" class="link" disabled={named.busy} onclick={() => void openRule(kind, v)}>
            {v}
          </button>
        {:else}{v}{/if}
      </dd>
    {/each}
  </dl>
</div>
