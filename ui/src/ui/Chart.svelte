<script lang="ts" module>
  export interface Line {
    name: string;
    /** `[time in ms, value]`, oldest first. */
    points: [number, number][];
    /** Lowest and highest of the time each point stands for. */
    band?: [number, number][];
  }
</script>

<script lang="ts">
  // Measurements over time. A line above the pointer reads every series, and
  // dragging marks a time span.
  import uPlot from 'uplot';
  import 'uplot/dist/uPlot.min.css';
  import { clock, moment, ticks } from '$lib/format';
  import { prefs } from '$lib/prefs.svelte';

  interface Props {
    lines: Line[];
    label: string;
    /** Writes a value with its unit. */
    say: (v: number) => string;
    height?: number;
    /** A limit to draw. */
    limit?: { value: number; name: string };
    /** Ends at least here, so that small movements do not look large. */
    most?: number;
    from?: number;
    to?: number;
    /** A time span was marked. */
    onspan?: (from: number, to: number) => void;
    /** Whether the measurements are still on their way. */
    busy?: boolean;
  }
  let { lines, label, say, height = 150, limit, most, from, to, onspan, busy = false }: Props = $props();

  let box = $state<HTMLElement>();
  let width = $state(0);
  let at = $state<number | null>(null);
  let left = $state(0);
  let table = $state(false);

  const color = (i: number) => `var(--series-${(i % 8) + 1})`;

  // All series on one line of time.
  const data = $derived.by(() => {
    const times = [...new Set(lines.flatMap((l) => l.points.map(([t]) => t)))].sort((a, b) => a - b);
    const values = lines.map((l) => {
      const known = new Map(l.points);
      return times.map((t) => known.get(t) ?? null);
    });
    return [times.map((t) => t / 1000), ...values] as uPlot.AlignedData;
  });
  // One point is no line, and an axis without values says something wrong.
  const drawn = $derived(data[0].length > 1);

  function css(name: string): string {
    return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  }

  let plot: uPlot | undefined;
  const names = $derived(lines.map((l) => l.name).join('\n'));

  $effect(() => {
    void names;
    void prefs.get('theme');
    const scale = prefs.get('scale');
    if (!box || !width) return;
    const ink = css('--faint');
    const grid = css('--line');
    const font = `${11 * scale}px "Atkinson Hyperlegible Next Variable", sans-serif`;
    const edge = 8;
    const made = new uPlot(
      {
        width,
        height: height * scale,
        padding: [8, edge, 0, 0],
        legend: { show: false },
        cursor: {
          y: false,
          points: { size: 8, width: 2, stroke: () => css('--panel') },
          drag: { x: !!onspan, y: false, setScale: false },
        },
        scales: {
          x: { time: true, ...(from && to ? { range: () => [from / 1000, to / 1000] } : {}) },
          y: {
            range: (_, low, high) => {
              const top = Math.max(high ?? 0, most ?? 0, limit?.value ?? 0);
              const bottom = Math.min(0, low ?? 0);
              return [bottom, top === bottom ? bottom + 1 : top * 1.06];
            },
          },
        },
        axes: [
          {
            stroke: ink,
            font,
            grid: { show: false },
            ticks: { stroke: grid, size: 4 },
            size: 26 * scale,
            values: (u, all) => {
              const room = u.bbox.width / devicePixelRatio + edge;
              // At the right end a label may have no room.
              const fits = (n: string, t: number) => u.valToPos(t, 'x') + n.length * 3 * scale <= room;
              return ticks(all.map((t) => t * 1000)).map((n, i) => (fits(n, all[i] ?? 0) ? n : ''));
            },
          },
          {
            stroke: ink,
            font,
            grid: { stroke: grid, width: 1 },
            ticks: { show: false },
            size: 62 * scale,
            values: (_, all) => all.map((v) => say(v)),
          },
        ],
        series: [
          {},
          ...lines.map((l, i) => ({
            label: l.name,
            stroke: css(`--series-${(i % 8) + 1}`),
            width: 2,
            fill: lines.length === 1 ? `${css('--series-1')}1a` : undefined,
            points: { show: false },
            spanGaps: true,
          })),
        ],
        hooks: {
          setCursor: [
            (u) => {
              at = u.cursor.idx ?? null;
              left = (u.cursor.left ?? 0) + u.bbox.left / devicePixelRatio;
            },
          ],
          setSelect: [
            (u) => {
              if (u.select.width < 4) return;
              const a = u.posToVal(u.select.left, 'x') * 1000;
              const b = u.posToVal(u.select.left + u.select.width, 'x') * 1000;
              onspan?.(Math.round(a), Math.round(b));
            },
          ],
          draw: [
            (u) => {
              if (!limit) return;
              const y = u.valToPos(limit.value, 'y', true);
              const { ctx } = u;
              ctx.save();
              ctx.strokeStyle = css('--soft');
              ctx.lineWidth = 1.5 * devicePixelRatio;
              ctx.setLineDash([6 * devicePixelRatio, 4 * devicePixelRatio]);
              ctx.beginPath();
              ctx.moveTo(u.bbox.left, y);
              ctx.lineTo(u.bbox.left + u.bbox.width, y);
              ctx.stroke();
              ctx.fillStyle = css('--soft');
              ctx.font = `${11 * devicePixelRatio * scale}px "Atkinson Hyperlegible Next Variable", sans-serif`;
              ctx.textAlign = 'right';
              ctx.fillText(
                `${limit.name} ${say(limit.value)}`,
                u.bbox.left + u.bbox.width - 4,
                y + 13 * devicePixelRatio,
              );
              ctx.restore();
            },
          ],
        },
      },
      [[], ...lines.map(() => [])] as unknown as uPlot.AlignedData,
      box,
    );
    plot = made;
    return () => {
      plot = undefined;
      made.destroy();
    };
  });

  $effect(() => {
    void width;
    void prefs.get('theme');
    plot?.setData(data);
  });

  const reading = $derived.by(() => {
    if (at === null) return null;
    const t = data[0]?.[at];
    if (t === undefined) return null;
    return {
      t: t * 1000,
      values: lines.map((l, i) => ({ name: l.name, value: data[i + 1]?.[at ?? 0] ?? null })),
    };
  });
  const rows = $derived(
    Array.from(data[0], (t, i): (number | null)[] => [
      t * 1000,
      ...lines.map((_, k) => data[k + 1]?.[i] ?? null),
    ]),
  );
</script>

<figure class="m-0 min-w-0">
  {#if lines.length > 1}
    <figcaption class="mb-1 flex flex-wrap gap-x-3 gap-y-0.5 pl-2 text-xs text-soft">
      {#each lines as l, i (l.name)}
        <span class="flex items-center gap-1.5">
          <span class="h-0.5 w-3 rounded-full" style="background:{color(i)}"></span>{l.name}
        </span>
      {/each}
    </figcaption>
  {/if}
  <div class="relative" bind:clientWidth={width} role="img" aria-label={label}>
    <div bind:this={box} class={[!drawn && 'invisible']}></div>
    {#if !drawn && !busy}
      <p class="absolute inset-0 m-0 grid place-items-center text-xs text-faint">
        Not enough measurements yet
      </p>
    {/if}
    {#if reading}
      <div
        class="pointer-events-none absolute top-1 z-10 rounded-md border border-edge bg-raised px-2 py-1 text-xs whitespace-nowrap shadow-float"
        style={left > width / 2 ? `right:${width - left + 10}px` : `left:${left + 10}px`}
      >
        <div class="num text-faint">{clock(reading.t)}</div>
        {#each reading.values as v, i (v.name)}
          <div class="flex items-center gap-1.5">
            {#if lines.length > 1}<span class="h-0.5 w-2.5 rounded-full" style="background:{color(i)}"
              ></span>{/if}
            <strong class="num font-semibold">
              {v.value === null || v.value === undefined ? '–' : say(v.value)}
            </strong>
            {#if lines.length > 1}<span class="text-soft">{v.name}</span>{/if}
          </div>
        {/each}
      </div>
    {/if}
  </div>
  <button type="button" class="link sr-only pl-2 text-xs focus:not-sr-only" onclick={() => (table = !table)}>
    {table ? 'Hide the numbers' : 'Show the numbers'}
  </button>
  {#if table}
    <div class="scroll max-h-52 px-2">
      <table class="num w-full text-xs">
        <thead>
          <tr class="text-left text-soft">
            <th>Time</th>{#each lines as l (l.name)}<th>{l.name}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as [t, ...values], i (i)}
            <tr>
              <td>{moment(t ?? 0)}</td>{#each values as v, k (k)}<td>
                  {v === null || v === undefined ? '' : say(v)}
                </td>{/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</figure>
