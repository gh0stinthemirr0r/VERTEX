<script lang="ts">
  // Writes the commands for a capture at all four places. Which addresses the
  // packets have after translation is worked out from the open policy.
  import type { On } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Code from '../../ui/Code.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Dialog from '../../ui/Dialog.svelte';
  import Field from '../../ui/Field.svelte';

  let { open = $bindable() }: { open: boolean } = $props();

  let source = $state('');
  let destination = $state('');
  let port = $state('443');
  let protocol = $state('6');
  let offload = $state(true);
  let own = $state(false);
  let sentSource = $state('');
  let sentDestination = $state('');

  const address = /^(\d{1,3}\.){3}\d{1,3}$|^[0-9a-f:]*:[0-9a-f:]*$/i;
  const ready = $derived(address.test(source.trim()) && address.test(destination.trim()));
  /** The firewall that captures, as a place to follow the packet through. */
  const place = $derived.by((): On | null => {
    const at = workspace.sources.find((s) => s.id === device.firewall);
    if (!at) return workspace.on;
    if (!at.parent) return { source: at.id };
    const known = workspace.outline?.devices.find((d) => d.serial === at.serial);
    return {
      source: at.parent,
      target: { type: 'device', serial: at.serial, vsys: known?.systems[0]?.[0] ?? 'vsys1' },
    };
  });
  const traced = query('trace.packet', () =>
    open && ready && place
      ? {
          on: place,
          liveRoutes: false,
          packet: {
            source: source.trim(),
            destination: destination.trim(),
            protocol: Number(protocol),
            port: protocol === '1' ? 0 : Number(port) || 0,
            application: null,
            user: null,
            category: null,
            from: null,
            to: null,
          },
        }
      : null,
  );
  $effect(() => {
    const t = traced.data?.trace;
    if (own || !t) return;
    sentSource = t.sentSource === source.trim() ? '' : t.sentSource;
    sentDestination = t.sentDestination === destination.trim() ? '' : t.sentDestination;
  });

  const where = $derived(device.firewall ? workspace.sourceName(device.firewall) : workspace.place);

  const set = 'debug dataplane packet-diag set';
  const commands = $derived.by(() => {
    const [from, to] = [source.trim() || '<client>', destination.trim() || '<server>'];
    const n = Number(port);
    const there = protocol !== '1' && n ? ` destination-port ${n}` : '';
    const back = protocol !== '1' && n ? ` source-port ${n}` : '';
    // Answers arrive from the real server, for the address the client got.
    const pairs = [
      `source ${from} destination ${to}${there}`,
      `source ${sentDestination.trim() || to} destination ${sentSource.trim() || from}${back}`,
    ];
    return [
      ['Start from nothing', ['debug dataplane packet-diag clear all']],
      [
        'Which packets: requests as they arrive, and answers as they arrive',
        pairs.map((p, i) => `${set} filter index ${i + 1} match ${p} protocol ${protocol}`),
      ],
      ['Switch the filter on', [...(offload ? [`${set} filter offload no`] : []), `${set} filter on`]],
      [
        'One file for each place',
        [
          `${set} capture stage receive file rx.pcap`,
          `${set} capture stage firewall file fw.pcap`,
          `${set} capture stage transmit file tx.pcap`,
          `${set} capture stage drop file drop.pcap`,
        ],
      ],
      ['Begin, then try the connection again', [`${set} capture on`]],
      ['Why packets were dropped', ['show counter global filter packet-filter yes delta yes']],
      ['Stop. Do not forget this', [`${set} capture off`, `${set} filter off`]],
    ] as const;
  });
  const text = $derived(commands.flatMap(([, list]) => [...list]).join('\n'));
</script>

<Dialog bind:open title="Prepare a capture" width="52rem">
  <div class="grid gap-3 @lg:grid-cols-4">
    <Field label="Client">
      <input class="field font-mono" placeholder="10.10.16.20" bind:value={source} />
    </Field>
    <Field label="Server, as the client knows it">
      <input class="field font-mono" placeholder="192.0.2.80" bind:value={destination} />
    </Field>
    <Field label="Protocol">
      <select class="field" bind:value={protocol}>
        <option value="6">TCP</option>
        <option value="17">UDP</option>
        <option value="1">ICMP</option>
      </select>
    </Field>
    <Field label="Port"><input class="field" disabled={protocol === '1'} bind:value={port} /></Field>
    <Field label="Client after translation">
      <input
        class="field font-mono"
        placeholder="not translated"
        bind:value={sentSource}
        oninput={() => (own = true)}
      />
    </Field>
    <Field label="Server after translation">
      <input
        class="field font-mono"
        placeholder="not translated"
        bind:value={sentDestination}
        oninput={() => (own = true)}
      />
    </Field>
    {#if device.firewall}
      <Field label="Firewall" group>
        <DevicePicker
          single
          label="Firewall"
          bind:chosen={() => [device.firewall], ([id]) => device.choose(id)}
        />
      </Field>
    {/if}
    <div class="flex items-end pb-1.5"><Check bind:checked={offload}>Also offloaded traffic</Check></div>
  </div>
  {#if traced.data && !own}
    <p class="text m-0 text-sm text-soft">
      {#if sentSource || sentDestination}
        The addresses after translation come from the policy of {where}.
      {:else}By its policy, {where} does not translate this.{/if}
      {traced.data.trace.summary}.
    </p>
  {/if}
  <ol class="m-0 flex list-none flex-col gap-2 p-0">
    {#each commands as [title, list], i (title)}
      <li>
        <div class="mb-1 text-sm"><span class="num text-faint">{i + 1}.</span> {title}</div>
        <Code text={list.join('\n')} label={title} wrap />
      </li>
    {/each}
  </ol>
  <p class="text m-0 text-xs text-soft">
    “offload no” exists since PAN-OS 11.1. On older releases use “set session offload no”, which concerns all
    traffic and costs data plane load, and switch it on again afterwards. The files can then be fetched here.
  </p>
  {#snippet actions()}
    <Copy {text} name="Copy all of it" small={false} kind="plain" />
    <Button
      kind="main"
      disabled={!device.firewall}
      onclick={() => {
        open = false;
        router.go('terminal', { device: device.firewall });
      }}
    >
      Open a console
    </Button>
  {/snippet}
</Dialog>
