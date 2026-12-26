<script lang="ts">
  // Statements about traffic that must stay true, and whether they do.
  import FileText from '@lucide/svelte/icons/file-text';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import ShieldAlert from '@lucide/svelte/icons/shield-alert';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { Guard, GuardResult, GuardState } from '$lib/contract';
  import { guardName, guardTone, plural } from '$lib/format';
  import { attempt, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import GuardLine from '../../parts/GuardLine.svelte';
  import { nothing } from '../../parts/Question.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import { confirm } from '../../ui/confirm.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Spinner from '../../ui/Spinner.svelte';
  import GuardDialog from './GuardDialog.svelte';
  import GuardText from './GuardText.svelte';

  const on = $derived(workspace.on);
  const guards = query('guards.list', () => ({}));
  const checked = query('guards.check', () => (on ? { on, everywhere: true } : null));

  const order: GuardState[] = ['broken', 'unclear', 'holds', 'elsewhere'];
  interface Row {
    guard: Guard;
    results: GuardResult[];
    state: GuardState | null;
  }
  const rows = $derived<Row[]>(
    (guards.data ?? [])
      .map((guard) => {
        const results = (checked.data ?? [])
          .filter((r) => r.guard.id === guard.id)
          .sort((a, b) => order.indexOf(a.state) - order.indexOf(b.state));
        return { guard, results, state: results[0]?.state ?? null };
      })
      .sort((a, b) => order.indexOf(a.state ?? 'elsewhere') - order.indexOf(b.state ?? 'elsewhere')),
  );
  const said = (r: Row) =>
    order
      .map((s) => [s, r.results.filter((x) => x.state === s).map((x) => x.place)] as const)
      .filter(([s, all]) => all.length && s !== 'elsewhere')
      .map(([s, all]) => `${guardName[s]} in ${all.length > 4 ? `${all.length} places` : all.join(', ')}`)
      .join('. ');

  let editing = $state(false);
  let asText = $state(false);
  let draft = $state.raw<Guard>(blank());
  let opened = $state<Record<string, boolean>>({});
  const isOpen = (r: Row) => opened[r.guard.id] ?? router.values.id === r.guard.id;

  function blank(): Guard {
    return {
      id: '',
      name: '',
      reason: '',
      must: 'block',
      question: nothing(),
      places: [],
      sameZone: false,
      changedAt: 0,
    };
  }
  function edit(g: Guard) {
    draft = g;
    editing = true;
  }
  function refresh() {
    guards.refresh();
    checked.refresh();
  }

  async function remove(g: Guard) {
    const yes = await confirm.ask({
      title: `Delete ‘${g.name}’?`,
      text: 'Nothing checks this statement any more.',
      yes: 'Delete',
      danger: true,
    });
    if (yes && (await attempt('guards.remove', g.id))) refresh();
  }

  // Suggestions speak of zones that exist here.
  const matrix = query('policy.matrix', () => (on && guards.data?.length === 0 ? on : null));
  const servers = query('objects.complete', () =>
    on && guards.data?.length === 0 ? { on, field: 'address', text: 'mail' } : null,
  );
  const suggestions = $derived.by(() => {
    const zones = matrix.data?.zones ?? [];
    const outside = matrix.data?.external.length ? matrix.data.external : ['outside'];
    const guest = zones.filter((z) => /guest|visitor/i.test(z));
    const mail = (servers.data ?? []).map((s) => s.value).slice(0, 4);
    const say = (name: string, reason: string, more: Partial<Guard['question']>): Guard => ({
      ...blank(),
      name,
      reason,
      question: { ...nothing(), ...more },
    });
    return [
      ...(guest.length
        ? [
            say('Visitors stay out', 'Guest devices are not ours', {
              from: guest,
              destination: ['10.0.0.0/8', '172.16.0.0/12', '192.168.0.0/16'],
            }),
          ]
        : []),
      say('No remote access from outside', 'What automated attacks look for first', {
        from: outside,
        services: ['tcp/22', 'tcp/23', 'tcp/3389', 'tcp/5900'],
      }),
      say('No databases from outside', 'Data belongs behind an application', {
        from: outside,
        services: ['tcp/1433', 'tcp/1521', 'tcp/3306', 'tcp/5432', 'tcp/27017'],
      }),
      say('Only mail servers send mail', 'Infected hosts send spam', {
        to: outside,
        services: ['tcp/25'],
        sourceExcept: mail,
      }),
    ];
  });
</script>

<div class="flex items-center gap-2 border-b border-line px-4 py-2.5">
  <Button kind="main" icon={Plus} onclick={() => edit(blank())}>New guardrail</Button>
  <Button icon={FileText} onclick={() => (asText = true)}>As text</Button>
  <span class="flex-1"></span>
  {#if checked.loading}<Spinner size={14} />{/if}
  {#if on && rows.length}
    <Export
      name="{workspace.source?.name}-guardrails"
      subject={() => on && { type: 'guards', request: { on, everywhere: true } }}
    />
  {/if}
</div>

<div class="scroll min-h-0 flex-1">
  <Loaded of={guards}>
    {#snippet children()}
      {#if checked.error}<div class="p-4"><FaultNote fault={checked.error} /></div>{/if}
      {#each rows as r (r.guard.id)}
        <article class="border-b border-line px-4 py-3" aria-label={r.guard.name}>
          <div class="flex items-start gap-3">
            <span class="w-16 shrink-0 pt-0.5">
              {#if r.state}<Badge tone={guardTone[r.state]}>{guardName[r.state]}</Badge>{/if}
            </span>
            <div class="min-w-0 flex-1">
              <div class="font-medium">{r.guard.name}</div>
              <div class="text font-mono text-xs text-soft">{r.results[0]?.statement ?? ''}</div>
              {#if r.guard.reason}<div class="text-sm text-soft">{r.guard.reason}</div>{/if}
              {#if r.guard.places.length}
                <div class="text-xs text-faint">Only for {r.guard.places.join(', ')}</div>
              {/if}
              {#if r.results.length}
                <button
                  type="button"
                  class="link mt-1 text-sm"
                  aria-expanded={isOpen(r)}
                  onclick={() => (opened = { ...opened, [r.guard.id]: !isOpen(r) })}
                >
                  {said(r) || `Does not apply in ${plural(r.results.length, 'place')}`}
                </button>
              {:else if on && !checked.loading}
                <div class="mt-1 text-sm text-soft">Applies nowhere in this configuration</div>
              {/if}
            </div>
            <Button small kind="quiet" icon={Pencil} hint="Change" onclick={() => edit(r.guard)} />
            <Button small kind="quiet" icon={Trash2} hint="Delete" onclick={() => void remove(r.guard)} />
          </div>
          {#if isOpen(r)}
            <div class="mt-2 ml-19">
              {#each r.results as x (x.place)}<GuardLine result={x} {on} bare />{/each}
            </div>
          {/if}
        </article>
      {:else}
        <Empty
          icon={ShieldAlert}
          title="What must never happen?"
          text="Write it down once. It is proven for all traffic, held against every change before it is made, and against every new configuration."
        >
          {#each suggestions as s (s.name)}<Button onclick={() => edit(s)}>{s.name}</Button>{/each}
        </Empty>
      {/each}
      {#if rows.length && !on}
        <p class="m-0 p-4 text-sm text-soft">Open a configuration to see whether they hold.</p>
      {/if}
    {/snippet}
  </Loaded>
</div>

{#if editing}<GuardDialog bind:open={editing} guard={draft} {on} onsaved={refresh} />{/if}
{#if asText}<GuardText bind:open={asText} saved={guards.data ?? []} onsaved={refresh} />{/if}
