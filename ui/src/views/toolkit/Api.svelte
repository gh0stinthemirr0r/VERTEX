<script lang="ts">
  // The XML API by hand, for scripts that are to be written and answers that puzzle.
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import { device } from '$lib/device.svelte';
  import { count } from '$lib/format';
  import { action, attempt } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DevicePicker from '../../parts/DevicePicker.svelte';
  import Button from '../../ui/Button.svelte';
  import Code from '../../ui/Code.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Field from '../../ui/Field.svelte';

  const system = "/config/devices/entry[@name='localhost.localdomain']";
  const samples: { name: string; form: [string, string][] }[] = [
    {
      name: 'Operational command',
      form: [
        ['type', 'op'],
        ['cmd', '<show><system><info/></system></show>'],
      ],
    },
    {
      name: 'Read the configuration',
      form: [
        ['type', 'config'],
        ['action', 'get'],
        ['xpath', `${system}/deviceconfig/system`],
      ],
    },
    {
      name: 'Read what is running',
      form: [
        ['type', 'config'],
        ['action', 'show'],
        ['xpath', '/config/shared'],
      ],
    },
    {
      name: 'What can stand here',
      form: [
        ['type', 'config'],
        ['action', 'complete'],
        ['xpath', `${system}/vsys`],
      ],
    },
    {
      name: 'Search a log',
      form: [
        ['type', 'log'],
        ['log-type', 'traffic'],
        ['query', '( action eq deny )'],
        ['nlogs', '20'],
      ],
    },
    {
      name: 'State of a job',
      form: [
        ['type', 'op'],
        ['cmd', '<show><jobs><all/></jobs></show>'],
      ],
    },
    {
      name: 'Address object: create or change',
      form: [
        ['type', 'config'],
        ['action', 'set'],
        ['xpath', `${system}/vsys/entry[@name='vsys1']/address/entry[@name='NEW']`],
        ['element', '<ip-netmask>192.0.2.10/32</ip-netmask>'],
      ],
    },
    {
      name: 'User mapping: add',
      form: [
        ['type', 'user-id'],
        [
          'cmd',
          '<uid-message><version>2.0</version><type>update</type><payload><login><entry name="example\\anna" ip="192.0.2.10" timeout="60"/></login></payload></uid-message>',
        ],
      ],
    },
  ];

  let sample = $state(0);
  let form = $state<[string, string][]>(structuredClone(samples[0]?.form ?? []));
  let line = $state('');
  const send = action('api.raw', { quiet: true });

  const devices = $derived(workspace.sources.filter((s) => !!s.address));
  const at = $derived(
    devices.some((s) => s.id === device.firewall) ? device.firewall : (devices[0]?.id ?? ''),
  );
  const given = $derived(form.map(([k, v]) => [k.trim(), v.trim()] as [string, string]).filter(([k]) => k));

  function take(i: number) {
    sample = i;
    form = structuredClone(samples[i]?.form ?? []);
    send.clear();
  }
  async function translate(e: Event) {
    e.preventDefault();
    if (!line.trim()) return;
    const cmd = await attempt('commands.translate', line.trim());
    if (cmd)
      form = [
        ['type', 'op'],
        ['cmd', cmd],
      ];
  }
  async function go() {
    const request = { source: at, form: given, agreed: false };
    const reply = await send.run(request);
    if (reply || send.error?.kind !== 'unconfirmed') return;
    const yes = await confirm.ask({
      title: `Send this to ${workspace.sourceName(at)}?`,
      text: 'The request can change something on the device. It is written into the activity log.',
      details: given.map(([k, v]) => `${k}=${v}`),
      yes: 'Send it',
      danger: true,
    });
    if (yes) await send.run({ ...request, agreed: true });
    else send.clear();
  }

  const host = $derived(workspace.sources.find((s) => s.id === at)?.address || 'firewall');
  const quoted = (s: string) => `'${s.replaceAll("'", `'\\''`)}'`;
  /** For a script. The key stays out of it. */
  const curl = $derived(
    [
      `curl --silent --header "X-PAN-KEY: $PAN_KEY" https://${host}/api/`,
      ...given.map(([k, v]) => `--data-urlencode ${quoted(`${k}=${v}`)}`),
    ].join(' \\\n  '),
  );
</script>

{#if !devices.length}
  <Empty title="No device to ask" text="Requests to the API need a connection to a firewall or Panorama." />
{:else}
  <div
    class="grid min-h-0 flex-1 grid-rows-[auto_1fr] @4xl:grid-cols-[minmax(22rem,2fr)_3fr] @4xl:grid-rows-1"
  >
    <div class="scroll flex min-h-0 flex-col gap-4 border-line p-4 @4xl:border-r">
      <Field label="Device" group>
        <DevicePicker
          single
          of={devices}
          label="Device"
          bind:chosen={() => (at ? [at] : []), ([id]) => device.choose(id)}
        />
      </Field>
      <Field label="Begin with">
        <select class="field" bind:value={() => sample, take}>
          {#each samples as s, i (s.name)}<option value={i}>{s.name}</option>{/each}
        </select>
      </Field>
      <form class="flex items-end gap-2" onsubmit={translate}>
        <Field label="Or from a command" class="flex-1">
          <input
            class="field font-mono"
            placeholder="show routing route"
            spellcheck="false"
            bind:value={line}
          />
        </Field>
        <Button type="submit" disabled={!line.trim()}>Translate</Button>
      </form>
      <div class="flex flex-col gap-2">
        <span class="label">Parameters</span>
        {#each form as pair, i (i)}
          <div class="grid grid-cols-[7rem_minmax(0,1fr)_1.75rem] items-start gap-2">
            <input
              class="field font-mono text-xs"
              aria-label="Name"
              spellcheck="false"
              bind:value={pair[0]}
            />
            <textarea
              class="field grow-text font-mono text-xs"
              rows={Math.min(8, Math.max(1, Math.ceil(pair[1].length / 32)))}
              aria-label="Value of {pair[0]}"
              spellcheck="false"
              bind:value={pair[1]}></textarea>
            <Button
              kind="quiet"
              small
              icon={X}
              hint="Leave out"
              onclick={() => (form = form.filter((_, k) => k !== i))}
            />
          </div>
        {/each}
        <div><Button small icon={Plus} onclick={() => form.push(['', ''])}>One more</Button></div>
      </div>
      <div class="flex flex-wrap items-center gap-2">
        <Button kind="main" busy={send.busy} disabled={!given.length} onclick={go}>Send</Button>
        <Copy text={() => curl} name="Copy for curl" small={false} kind="plain" />
      </div>
      <p class="text m-0 text-xs text-soft">
        The key is added on the way and never shown. Anything that can change something is asked about first.
      </p>
    </div>
    <div class="flex min-h-0 min-w-0 flex-col p-4">
      {#if send.error && send.error.kind !== 'unconfirmed'}<FaultNote fault={send.error} />
      {:else if send.result}
        <p class="num mt-0 mb-2 text-sm text-soft">
          {count(send.result.xml.length)} characters in {Math.round(send.result.milliseconds)} ms
        </p>
        <Code text={send.result.xml} language="xml" label="Answer" most="calc(100vh - 13rem)" />
      {:else}
        <Empty title="The answer appears here" text="As the device writes it, one element on each line." />
      {/if}
    </div>
  </div>
{/if}
