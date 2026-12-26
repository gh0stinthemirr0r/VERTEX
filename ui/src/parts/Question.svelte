<script lang="ts" module>
  import type { TrafficQuestion } from '$lib/contract';

  export const nothing = (): TrafficQuestion => ({
    from: [],
    to: [],
    source: [],
    destination: [],
    sourceExcept: [],
    destinationExcept: [],
    applications: [],
    services: [],
    users: [],
    resident: true,
  });

  const fields = [
    'from',
    'to',
    'source',
    'destination',
    'sourceExcept',
    'destinationExcept',
    'applications',
    'services',
    'users',
  ] as const;

  /** The question as values of an address, and back. */
  export const toValues = (q: TrafficQuestion) => ({
    ...Object.fromEntries(fields.map((f) => [f, q[f].join('|')])),
    forged: q.resident ? '' : 'yes',
  });
  export const fromValues = (v: Record<string, string>): TrafficQuestion => {
    const q = nothing();
    for (const f of fields) q[f] = (v[f] ?? '').split('|').filter(Boolean);
    q.resident = v.forged !== 'yes';
    return q;
  };
  export const isEmpty = (q: TrafficQuestion) => fields.every((f) => q[f].length === 0);

  /** The question in one line. */
  export const inWords = (q: TrafficQuestion) => {
    const side = (zones: string[], addresses: string[], except: string[]) =>
      ([...zones, ...addresses].join(', ') || 'any') + (except.length ? ` except ${except.join(', ')}` : '');
    const what = [...q.applications, ...q.services, ...q.users].join(', ');
    return [
      side(q.from, q.source, q.sourceExcept),
      '->',
      side(q.to, q.destination, q.destinationExcept),
      what,
    ]
      .filter(Boolean)
      .join(' ');
  };
</script>

<script lang="ts">
  // Any amount of traffic, described the way a rule describes it.
  import { query } from '$lib/query.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Field from '../ui/Field.svelte';
  import Tokens from './Tokens.svelte';

  interface Props {
    question: TrafficQuestion;
    onchange?: () => void;
    /** Side by side when there is room. */
    wide?: boolean;
    /** Whether addresses can be left out. */
    except?: boolean;
    /** What it means when no service is named. */
    noService?: string;
  }
  let { question = $bindable(), onchange, wide = true, except = true, noService = 'any' }: Props = $props();

  // Where addresses are named but no zone, the firewall knows which one it is.
  const behind = query('policy.zonesBehind', () => {
    const source = question.from.length ? [] : [...question.source];
    const destination = question.to.length ? [] : [...question.destination];
    return workspace.on && source.length + destination.length
      ? { on: workspace.on, source, destination }
      : null;
  });

  // Exceptions are rare, so their fields come when somebody wants them.
  let asked = $state({ sourceExcept: false, destinationExcept: false });
</script>

<div class="grid gap-x-4 gap-y-2.5 {wide ? 'grid-cols-[repeat(auto-fit,minmax(15rem,1fr))]' : ''}">
  <div class="flex flex-col gap-2.5">
    <Field label="From addresses" group>
      <Tokens label="From addresses" field="address" bind:values={question.source} {onchange} />
    </Field>
    {@render exceptions('sourceExcept', 'From all of these except')}
    <Field label="From zones" group>
      <Tokens label="From zones" field="zone" bind:values={question.from} {onchange} />
    </Field>
    {@render known('from')}
  </div>
  <div class="flex flex-col gap-2.5">
    <Field label="To addresses" group>
      <Tokens label="To addresses" field="address" bind:values={question.destination} {onchange} />
    </Field>
    {@render exceptions('destinationExcept', 'To all of these except')}
    <Field label="To zones" group>
      <Tokens label="To zones" field="zone" bind:values={question.to} {onchange} />
    </Field>
    {@render known('to')}
  </div>
  <div class="flex flex-col gap-2.5">
    <Field label="Applications" group>
      <Tokens label="Applications" field="application" bind:values={question.applications} {onchange} />
    </Field>
    <Field label="Services" hint="Names, or ports such as tcp/8443" group>
      <Tokens
        label="Services"
        field="service"
        placeholder={noService}
        bind:values={question.services}
        {onchange}
      />
    </Field>
  </div>
  <div class="flex flex-col gap-2.5">
    <Field label="Users" group>
      <Tokens label="Users" field="user" bind:values={question.users} {onchange} />
    </Field>
  </div>
</div>

{#snippet known(side: 'from' | 'to')}
  {const zones = $derived(question[side].length ? [] : (behind.data?.[side] ?? []))}
  {#if zones.length > 0 && zones.length < 5}
    <div class="-mt-1.5 text-xs text-soft">
      These addresses are behind {zones.join(' or ')}.
      <button
        type="button"
        class="link"
        onclick={() => {
          question[side] = [...zones];
          onchange?.();
        }}
      >
        Fill in
      </button>
    </div>
  {/if}
{/snippet}

{#snippet exceptions(key: 'sourceExcept' | 'destinationExcept', label: string)}
  {#if question[key].length || (except && asked[key])}
    <Field {label} group>
      <Tokens {label} field="address" placeholder="none" bind:values={question[key]} {onchange} />
    </Field>
  {:else if except}
    <button type="button" class="link -mt-1.5 self-start text-xs" onclick={() => (asked[key] = true)}>
      Leave some out
    </button>
  {/if}
{/snippet}
