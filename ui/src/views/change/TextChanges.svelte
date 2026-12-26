<script lang="ts">
  // Differences in the text of two configurations. The order of things that
  // have no order, and settings that say nothing, do not count.
  import type { ConfigChange, Edit } from '$lib/contract';
  import { count, sentence, type Tone } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import type { Column } from '$lib/rows.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Table from '../../ui/Table.svelte';

  let { changes, more }: { changes: ConfigChange[]; more: number } = $props();

  type Row = ConfigChange & { id: string };
  let area = $state('');
  let find = $state('');
  let chosen = $state<string | null>(null);

  const areas = $derived.by(() => {
    const n = new Map<string, number>();
    for (const c of changes) n.set(c.area, (n.get(c.area) ?? 0) + 1);
    return [...n].sort((a, b) => b[1] - a[1]);
  });
  /** Its own name first, then where it is: the end of a long path says most. */
  function named(c: ConfigChange): [string, string] {
    const steps = c.owner.split(' › ');
    return [steps.at(-1) ?? '', steps.slice(0, -1).join(' › ')];
  }
  const text = (c: ConfigChange) =>
    c.added.length || c.removed.length
      ? [...c.added.map((v) => `+ ${v}`), ...c.removed.map((v) => `− ${v}`)].join('   ')
      : [c.before, c.after].filter((v) => v !== null).join('  →  ');
  const rows = $derived<Row[]>(
    changes
      .map((c, i) => ({ ...c, id: String(i) }))
      .filter((c) => !area || c.area === area)
      .filter((c) => {
        const wanted = find.trim().toLowerCase();
        return !wanted || `${c.owner} ${c.field} ${text(c)}`.toLowerCase().includes(wanted);
      }),
  );

  const tones: Record<Edit, Tone> = { added: 'good', removed: 'bad', changed: 'note', moved: 'plain' };
  const columns: Column<Row>[] = [
    { id: 'edit', name: 'What', width: 80, text: (c) => sentence(c.edit) },
    { id: 'area', name: 'Area', width: 90, text: (c) => sentence(c.area) },
    { id: 'owner', name: 'Name', width: 230, grow: 2, text: (c) => c.owner },
    { id: 'field', name: 'Part', width: 130, text: (c) => c.field },
    { id: 'text', name: 'Difference', width: 260, grow: 3, mono: true, text },
  ];

  function show(c: Row) {
    chosen = c.id;
    inspector.show({
      kind: 'record',
      title: c.owner || sentence(c.area),
      subtitle: `${sentence(c.edit)}${c.field ? `, ${c.field}` : ''}`,
      fields: [
        ['Area', sentence(c.area)],
        ['Part', c.field],
        ['Before', c.before ?? ''],
        ['After', c.after ?? ''],
        ['Added', c.added.join('\n')],
        ['Removed', c.removed.join('\n')],
        ['Line before', c.lineBefore === null ? '' : String(c.lineBefore)],
        ['Line after', c.lineAfter === null ? '' : String(c.lineAfter)],
      ],
    });
  }
</script>

<div class="flex flex-col gap-2">
  <div class="flex flex-wrap items-center gap-1.5">
    <input class="field w-52" placeholder="Find" aria-label="Find a difference" bind:value={find} />
    {#each areas as [a, n] (a)}
      <button
        type="button"
        class="btn btn-small {area === a ? 'border-accent bg-accent-wash' : ''}"
        aria-pressed={area === a}
        onclick={() => (area = area === a ? '' : a)}
      >
        {sentence(a)} <span class="num text-faint">{count(n)}</span>
      </button>
    {/each}
  </div>
  <Table
    name="differences"
    label="Differences in the text"
    {rows}
    {columns}
    id={(c) => c.id}
    selected={chosen}
    onselect={show}
    most={14}
    cells={{ edit: what, owner }}
  />
  {#if more}<p class="m-0 text-xs text-soft">{count(more)} more differences are not listed.</p>{/if}
</div>

{#snippet owner(c: Row)}
  {const [name, where] = $derived(named(c))}
  <span class="truncate" title={c.owner}>
    {name} <span class="text-xs text-faint">{where}</span>
  </span>
{/snippet}
{#snippet what(c: Row)}<Badge tone={tones[c.edit]}>{sentence(c.edit)}</Badge>{/snippet}
