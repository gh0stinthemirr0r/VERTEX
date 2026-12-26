<script lang="ts" generics="T">
  // A table for any number of rows. Only those on the screen are drawn.
  import { untrack, type Snippet } from 'svelte';
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Columns3 from '@lucide/svelte/icons/columns-3';
  import { count } from '$lib/format';
  import { prefs } from '$lib/prefs.svelte';
  import { inOrder, type Column, type Rows, type Sort } from '$lib/rows.svelte';
  import Check from './Check.svelte';
  import Popover from './Popover.svelte';
  import { tip, tipCut } from './tip.svelte';

  interface Props {
    /** Under which name widths and columns are remembered. */
    name: string;
    label: string;
    rows: Rows<T> | T[];
    columns: Column<T>[];
    id: (row: T) => string;
    /** Draws a cell in its own way, by the id of the column. */
    cells?: Partial<Record<string, Snippet<[T]>>>;
    selected?: string | null;
    onselect?: (row: T) => void;
    onopen?: (row: T) => void;
    /** Choosing a row leads to another page. Arrow keys only pass it then, and Enter chooses it. */
    leaves?: boolean;
    sort?: Sort | null;
    /** Rows that are ticked, where several can be. */
    ticked?: Set<string>;
    ontick?: (ids: string[], on: boolean) => void;
    empty?: Snippet;
    look?: (row: T) => string | undefined;
    /** A row to bring into view, by its place. */
    go?: number | null;
    /** As high as its rows instead of filling its place, up to this many. */
    most?: number;
    height?: number;
  }
  let {
    name,
    label,
    rows,
    columns,
    id,
    cells = {},
    selected = null,
    onselect,
    onopen,
    leaves = false,
    sort = $bindable(null),
    ticked,
    ontick,
    empty,
    look,
    go = null,
    most,
    height: rowHeight = 30,
  }: Props = $props();

  const uid = $props.id();
  let box = $state<HTMLElement>();
  let head = $state<HTMLElement>();
  let top = $state(0);
  let view = $state(600);
  let at = $state(-1);
  let choosing = $state(false);

  const h = $derived((prefs.get('dense') ? rowHeight - 5 : rowHeight) * prefs.get('scale'));
  const kept = $derived(prefs.get('tables')[name] ?? {});
  const hidden = $derived(new Set(kept.hidden ?? columns.filter((c) => c.hidden).map((c) => c.id)));
  const shown = $derived(columns.filter((c) => !hidden.has(c.id)));

  const source = $derived.by<Rows<T>>(() => {
    if (!Array.isArray(rows)) return rows;
    const all = inOrder(rows, columns, sort);
    return { length: all.length, at: (i) => all[i] };
  });

  const first = $derived(Math.max(0, Math.floor(top / h) - 8));
  const last = $derived(Math.min(source.length, Math.ceil((top + view) / h) + 8));
  const drawn = $derived(Array.from({ length: Math.max(0, last - first) }, (_, i) => first + i));

  const template = $derived(
    [
      ticked ? '2rem' : '',
      ...shown.map((c) => {
        const set = kept.widths?.[c.id];
        const least = `${(set ?? c.width) / 16}rem`;
        return set || !c.grow ? least : `minmax(${least}, ${c.grow}fr)`;
      }),
      '1.6rem',
    ].join(' '),
  );

  $effect(() => {
    if (last > first) source.want?.(first, last - 1);
  });

  // The place of the selected row, which may have been chosen elsewhere.
  $effect(() => {
    if (selected === null || !Array.isArray(rows)) return;
    const row = source.at(at);
    if (row && id(row) === selected) return;
    for (let i = 0; i < source.length; i++) {
      const r = source.at(i);
      if (r && id(r) === selected) {
        at = i;
        return;
      }
    }
  });

  $effect(() => {
    const to = go;
    if (to === null || to >= source.length || !box) return;
    untrack(() => {
      at = to;
      if (box) box.scrollTop = Math.max(0, to * h - box.clientHeight / 2 + h);
    });
  });

  function reveal(i: number) {
    if (!box) return;
    // The headings stay above the rows.
    if (i * h < box.scrollTop) box.scrollTop = i * h;
    else if ((i + 2) * h > box.scrollTop + box.clientHeight) box.scrollTop = (i + 2) * h - box.clientHeight;
  }

  function move(e: KeyboardEvent) {
    if ((e.target as Element).closest('input,button,a')) return;
    if (e.key === 'ArrowUp' && at <= 0) {
      e.preventDefault();
      head?.querySelector<HTMLElement>('[data-head]')?.focus();
      return;
    }
    const page = Math.max(1, Math.floor(view / h) - 2);
    const steps: Record<string, number> = {
      ArrowDown: at + 1,
      ArrowUp: at - 1,
      PageDown: at + page,
      PageUp: at - page,
      Home: 0,
      End: source.length - 1,
    };
    if (e.key in steps) {
      e.preventDefault();
      const next = Math.min(Math.max(0, steps[e.key] ?? 0), source.length - 1);
      const row = source.at(next);
      at = next;
      reveal(next);
      if (row && !leaves) onselect?.(row);
    } else if (e.key === 'Enter') {
      const row = source.at(at);
      if (row) (onopen ?? onselect)?.(row);
    } else if (e.key === ' ' && ticked) {
      const row = source.at(at);
      if (!row) return;
      e.preventDefault();
      ontick?.([id(row)], !ticked.has(id(row)));
    }
  }

  // The headings are reached from the first row. Enter sorts by one of them, and
  // with Shift the arrows make a column wider or narrower.
  function along(e: KeyboardEvent) {
    const all = [...(head?.querySelectorAll<HTMLElement>('[data-head]') ?? [])];
    const here = all.indexOf(e.target as HTMLElement);
    if (here < 0 || e.altKey) return;
    const side = e.key === 'ArrowLeft' ? -1 : e.key === 'ArrowRight' ? 1 : 0;
    if (side && e.shiftKey) {
      const c = shown.find((x) => x.id === all[here]?.dataset.head);
      if (c) widen(c, widthOf(all[here]) + side * 16);
    } else if (side) all[here + side]?.focus();
    else if (e.key === 'ArrowDown' || e.key === 'Escape') box?.focus();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  function order(c: Column<T>) {
    if (!Array.isArray(rows)) return;
    if (sort?.id !== c.id) sort = { id: c.id, down: false };
    else if (!sort.down) sort = { id: c.id, down: true };
    else sort = null;
  }

  function remember(change: { widths?: Record<string, number>; hidden?: string[] }) {
    prefs.set('tables', { ...prefs.get('tables'), [name]: { ...kept, ...change } });
  }

  const widthOf = (heading?: Element | null) =>
    (heading?.closest('[role=columnheader]')?.getBoundingClientRect().width ?? 0) / prefs.get('scale');

  function widen(c: Column<T>, to: number) {
    remember({ widths: { ...kept.widths, [c.id]: Math.max(40, Math.round(to)) } });
  }

  function resize(e: PointerEvent, c: Column<T>) {
    e.preventDefault();
    e.stopPropagation();
    const start = e.clientX;
    const width = widthOf(e.currentTarget as Element);
    const drag = (m: PointerEvent) => widen(c, width + (m.clientX - start) / prefs.get('scale'));
    const done = () => {
      removeEventListener('pointermove', drag);
      removeEventListener('pointerup', done);
    };
    addEventListener('pointermove', drag);
    addEventListener('pointerup', done);
  }

  function show(c: Column<T>, on: boolean) {
    const next = new Set(hidden);
    if (on) next.delete(c.id);
    else next.add(c.id);
    if (next.size < columns.length) remember({ hidden: [...next] });
  }

  const everything = $derived(Array.isArray(rows) ? rows : []);
  const allTicked = $derived(!!ticked && everything.length > 0 && everything.every((r) => ticked.has(id(r))));

  const auto = $derived(most ? `height:${Math.min(source.length, most) * h + h + 2}px` : '');
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  bind:this={box}
  bind:clientHeight={view}
  onscroll={(e) => (top = e.currentTarget.scrollTop)}
  role="grid"
  aria-label={label}
  aria-rowcount={source.length + 1}
  aria-activedescendant={at >= first && at < last ? `${uid}-${at}` : undefined}
  tabindex="0"
  onkeydown={move}
  class="relative overflow-auto outline-none focus-visible:ring-1 focus-visible:ring-accent focus-visible:ring-inset {most
    ? ''
    : 'min-h-0 flex-1'}"
  style={auto}
  {@attach tipCut}
>
  <div class="min-w-full" style="width:min-content">
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div
      bind:this={head}
      role="row"
      aria-rowindex={1}
      onkeydown={along}
      class="sticky top-0 z-10 grid border-b border-line bg-raised text-xs font-medium text-soft"
      style="grid-template-columns:{template};height:{h}px"
    >
      {#if ticked}
        <div class="flex items-center justify-center">
          <Check
            name="All rows"
            checked={allTicked}
            partly={!allTicked && ticked.size > 0}
            onchange={(on) => ontick?.(everything.map(id), on)}
          />
        </div>
      {/if}
      {#each shown as c (c.id)}
        <div
          role="columnheader"
          aria-sort={sort?.id === c.id ? (sort.down ? 'descending' : 'ascending') : undefined}
          class="group relative flex min-w-0 items-center"
        >
          {#if c.name && Array.isArray(rows)}
            <button
              type="button"
              tabindex="-1"
              data-head={c.id}
              class="flex h-full min-w-0 flex-1 items-center gap-1 px-2 -outline-offset-2 hover:text-ink {c.end
                ? 'justify-end'
                : ''}"
              onclick={() => order(c)}
              {@attach tip(c.hint)}
            >
              <span class="truncate">{c.name}</span>
              {#if sort?.id === c.id}{#if sort.down}<ArrowDown size={12} />{:else}<ArrowUp
                    size={12}
                  />{/if}{/if}
            </button>
          {:else if c.name}
            <span
              tabindex="-1"
              data-head={c.id}
              class="flex h-full min-w-0 flex-1 items-center px-2 -outline-offset-2 {c.end
                ? 'justify-end'
                : ''}"
              {@attach tip(c.hint)}
            >
              <span class="truncate">{c.name}</span>
            </span>
          {/if}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <span
            class="absolute top-1.5 right-0 bottom-1.5 w-1.5 cursor-col-resize border-r border-line group-hover:border-edge"
            onpointerdown={(e) => resize(e, c)}
          ></span>
        </div>
      {/each}
      <div class="sticky right-0 flex items-center justify-center bg-raised">
        <Popover bind:open={choosing} label="Columns" align="end">
          {#snippet trigger({ toggle })}
            <button
              type="button"
              tabindex="-1"
              data-head=""
              class="rounded-sm p-0.5 text-faint hover:bg-hover hover:text-ink"
              aria-label="Choose columns"
              onclick={toggle}
              {@attach tip('Choose columns')}
            >
              <Columns3 size={13} />
            </button>
          {/snippet}
          {#snippet children()}
            <div class="flex min-w-44 flex-col gap-1.5 p-3 font-normal text-ink">
              {#each columns as c (c.id)}
                <Check checked={!hidden.has(c.id)} onchange={(on) => show(c, on)}>{c.name || c.id}</Check>
              {/each}
              <button
                type="button"
                class="link mt-1 text-left text-xs"
                onclick={() => prefs.set('tables', { ...prefs.get('tables'), [name]: {} })}
              >
                Back to the usual
              </button>
            </div>
          {/snippet}
        </Popover>
      </div>
    </div>

    <div class="relative" style="height:{source.length * h}px">
      {#each drawn as i (i)}
        {const row = $derived(source.at(i))}
        {#if row !== undefined}
          {const key = $derived(id(row))}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
          <div
            id="{uid}-{i}"
            role="row"
            aria-rowindex={i + 2}
            aria-selected={selected === key}
            class="absolute inset-x-0 grid border-b border-line/60 {selected === key
              ? 'bg-accent-wash shadow-[inset_2px_0_var(--accent)]'
              : i === at
                ? 'bg-hover'
                : 'hover:bg-raised'} {look?.(row) ?? ''}"
            style="grid-template-columns:{template};height:{h}px;transform:translateY({i * h}px)"
            onclick={(e) => {
              if ((e.target as Element).closest('a,button,input,label')) return;
              at = i;
              onselect?.(row);
            }}
            ondblclick={() => onopen?.(row)}
          >
            {#if ticked}
              <div class="flex items-center justify-center">
                <Check
                  name={String(shown[0]?.text(row) ?? 'Row')}
                  checked={ticked.has(key)}
                  onchange={(on) => ontick?.([key], on)}
                />
              </div>
            {/if}
            {#each shown as c (c.id)}
              {const cell = $derived(cells[c.id])}
              <div
                role="gridcell"
                class="flex min-w-0 items-center gap-1.5 px-2 {c.end ? 'num justify-end' : ''} {c.mono
                  ? 'font-mono text-xs'
                  : ''}"
              >
                {#if cell}
                  {@render cell(row)}
                {:else}
                  {const text = $derived(c.text(row))}
                  <span class="truncate" data-cut="">
                    {typeof text === 'number' ? count(text) : (text ?? '')}
                  </span>
                {/if}
              </div>
            {/each}
          </div>
        {:else}
          <div
            class="absolute inset-x-0 flex items-center px-2"
            style="height:{h}px;transform:translateY({i * h}px)"
          >
            <div class="waiting h-3 w-1/2"></div>
          </div>
        {/if}
      {/each}
    </div>
  </div>
  {#if source.length === 0 && empty}
    <div class="sticky left-0">{@render empty()}</div>
  {/if}
</div>
