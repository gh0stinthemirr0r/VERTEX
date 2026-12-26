<script lang="ts">
  // Every pair of zones at a glance. A cell tells how much may pass, and
  // opens into the rules that say so.
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import Globe from '@lucide/svelte/icons/globe';
  import type { On, Openness, ZonePair } from '$lib/contract';
  import { plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { asDocument, type Column } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DecidedList from '../../parts/DecidedList.svelte';
  import Export from '../../parts/Export.svelte';
  import OutsideZones from '../../parts/OutsideZones.svelte';
  import { nothing } from '../../parts/Question.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import { tip } from '../../ui/tip.svelte';

  let { on }: { on: On } = $props();

  const matrix = query('policy.matrix', () => on);

  const from = $derived(router.values.from ?? '');
  const to = $derived(router.values.to ?? '');
  const between = query('policy.ask', () =>
    from && to ? { on, question: { ...nothing(), from: [from], to: [to] } } : null,
  );

  const levels: Record<Openness, { name: string; about: string; fill: string }> = {
    closed: { name: 'Closed', about: 'nothing may pass', fill: 'bg-ramp-0' },
    narrow: { name: 'Narrow', about: 'named addresses or applications only', fill: 'bg-ramp-1' },
    broad: { name: 'Broad', about: 'any address or any application', fill: 'bg-ramp-2' },
    open: { name: 'Open', about: 'everything may pass', fill: 'bg-ramp-3' },
  };

  const row = (zones: number, pairs: ZonePair[], i: number) => pairs.slice(i * zones, (i + 1) * zones);
  const say = (p: ZonePair) =>
    `${p.from} to ${p.to}: ${levels[p.openness].name.toLowerCase()}` +
    (p.rules.length ? `, ${plural(p.rules.length, 'rule')}` : '') +
    (p.uninspected ? ', partly not inspected' : '');

  const columns: Column<ZonePair>[] = [
    { id: 'from', name: 'From', width: 100, text: (p) => p.from },
    { id: 'to', name: 'To', width: 100, text: (p) => p.to },
    { id: 'openness', name: 'Open', width: 80, text: (p) => levels[p.openness].name },
    { id: 'rules', name: 'Rules', width: 60, end: true, text: (p) => p.rules.length },
    {
      id: 'inspected',
      name: 'Inspected',
      width: 80,
      text: (p) => (p.rules.length ? (p.uninspected ? 'partly not' : 'yes') : ''),
    },
  ];
  /** Too many to read, but good to look up. */
  const numbers: Column<ZonePair> = {
    id: 'numbers',
    name: 'Rule numbers',
    width: 200,
    text: (p) => p.rules.map((i) => i + 1).join(', '),
  };

  // Arrow keys move through the cells, as in a spreadsheet.
  function keys(e: KeyboardEvent) {
    const step = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] }[e.key];
    const cell = (e.target as HTMLElement).closest<HTMLElement>('[data-row]');
    if (!step || !cell) return;
    e.preventDefault();
    const [r, c] = [Number(cell.dataset.row) + step[0]!, Number(cell.dataset.column) + step[1]!];
    (e.currentTarget as HTMLElement)
      .querySelector<HTMLElement>(`[data-row="${r}"][data-column="${c}"]`)
      ?.focus();
  }
</script>

<div class="scroll min-h-0 flex-1">
  <Loaded of={matrix} lines={8}>
    {#snippet children(m)}
      {#if m.zones.length === 0}
        <Empty title="No zones" text="The rules name no zones, and there is no network to read them from." />
      {:else}
        <div
          class="flex flex-wrap items-center gap-x-4 gap-y-1.5 border-b border-line px-4 py-2.5 text-xs text-soft"
        >
          {#each Object.values(levels) as l (l.name)}
            <span class="flex items-center gap-1.5">
              <span class="size-3 rounded-xs {l.fill}"></span><span class="font-medium text-ink">
                {l.name}
              </span>{l.about}
            </span>
          {/each}
          <span class="flex items-center gap-1.5"><EyeOff size={12} />partly not inspected</span>
          <span class="flex items-center gap-1.5">
            <Globe size={12} />leads outside
            <OutsideZones
              {on}
              zones={m.zones}
              external={m.external}
              onchange={matrix.refresh}
              label="change"
            />
          </span>
          <span class="flex-1"></span>
          <Export
            name="{workspace.place}-zones"
            subject={(data) => ({
              type: 'given',
              document: asDocument(
                'Zones',
                workspace.place,
                workspace.isLab,
                data ? [...columns, numbers] : columns,
                m.pairs,
                {
                  data,
                  missing:
                    m.pairs.some((p) => !p.complete) &&
                    'The policy is too large to go through every case. Between some zones more may pass than is said here.',
                },
              ),
            })}
          />
        </div>
        <div class="overflow-x-auto p-4">
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <table
            class="border-separate border-spacing-0.5"
            onkeydown={keys}
            aria-label="What may pass between zones"
          >
            <thead>
              <tr>
                <th class="label pr-3 text-right align-bottom font-normal">From ↓ &nbsp; To →</th>
                {#each m.zones as z (z)}
                  <th scope="col" class="h-24 w-9 align-bottom font-normal">
                    <div class="flex h-24 w-9 items-end justify-center">
                      <span
                        class="flex rotate-180 items-center gap-1 text-xs whitespace-nowrap [writing-mode:vertical-rl] {z ===
                        to
                          ? 'font-semibold text-ink'
                          : 'text-soft'}"
                      >
                        {#if m.external.includes(z)}<Globe size={11} />{/if}{z}
                      </span>
                    </div>
                  </th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each m.zones as z, r (z)}
                <tr>
                  <th
                    scope="row"
                    class="pr-3 text-right text-xs font-normal whitespace-nowrap {z === from
                      ? 'font-semibold text-ink'
                      : 'text-soft'}"
                  >
                    <span class="inline-flex items-center gap-1">
                      {z}{#if m.external.includes(z)}<Globe size={11} />{/if}
                    </span>
                  </th>
                  {#each row(m.zones.length, m.pairs, r) as p, c (p.to)}
                    {const chosen = $derived(p.from === from && p.to === to)}
                    <td class="p-0">
                      <button
                        type="button"
                        data-row={r}
                        data-column={c}
                        tabindex={chosen || (!from && r === 0 && c === 0) ? 0 : -1}
                        aria-label={say(p)}
                        aria-pressed={chosen}
                        class="grid size-9 place-items-center rounded-sm {levels[p.openness].fill} {chosen
                          ? 'ring-2 ring-accent ring-offset-1 ring-offset-canvas'
                          : 'hover:ring-1 hover:ring-edge'}"
                        onclick={() => router.set({ from: p.from, to: p.to })}
                        {@attach tip(say(p))}
                      >
                        {#if p.uninspected}<EyeOff
                            size={13}
                            class={p.openness === 'narrow' ? 'text-ink' : 'text-canvas'}
                          />{/if}
                      </button>
                    </td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
        {#if from && to}
          <section class="border-t border-line px-4 py-3">
            <h2 class="heading mb-1 flex items-center gap-2">
              {from} to {to}
              {#each m.pairs.filter((p) => p.from === from && p.to === to) as p (p.to)}
                <Badge>{levels[p.openness].name}</Badge>
              {/each}
            </h2>
            <Loaded of={between}>
              {#snippet children(a)}
                <DecidedList decided={a.decided} {on} />
                {#if !a.complete}<p class="mt-2 text-xs text-soft">There is more than is listed here.</p>{/if}
              {/snippet}
            </Loaded>
          </section>
        {:else}
          <p class="m-0 px-4 pb-4 text-sm text-soft">
            Choose a cell to see which rules decide between two zones. Only addresses that live behind a zone
            count, as far as interfaces and routes tell.
          </p>
        {/if}
      {/if}
    {/snippet}
  </Loaded>
</div>
