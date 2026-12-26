<script lang="ts">
  // A line without axes, for the shape of things. The numbers stand next to it.
  interface Props {
    values: number[];
    width?: number;
    height?: number;
    color?: string;
    label: string;
    /** Keeps the scale from zero to here. */
    most?: number;
  }
  let { values, width = 96, height = 22, color = 'var(--accent)', label, most }: Props = $props();

  const points = $derived.by(() => {
    if (values.length < 2) return [];
    const low = most === undefined ? Math.min(...values) : 0;
    const high = most ?? Math.max(...values);
    const span = high - low || 1;
    return values.map((v, i) => {
      const x = 2 + (i / (values.length - 1)) * (width - 5);
      return [x, height - 3 - ((v - low) / span) * (height - 6)] as const;
    });
  });
  const line = $derived(
    points.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(1)} ${y.toFixed(1)}`).join(''),
  );
  const end = $derived(points.at(-1));
</script>

<svg
  {width}
  {height}
  viewBox="0 0 {width} {height}"
  role="img"
  aria-label={label}
  class="shrink-0 overflow-visible"
>
  {#if end}
    <path d="{line}L{end[0]} {height}L2 {height}Z" fill={color} opacity="0.1" />
    <path
      d={line}
      fill="none"
      stroke={color}
      stroke-width="1.5"
      stroke-linejoin="round"
      stroke-linecap="round"
    />
    <circle cx={end[0]} cy={end[1]} r="2" fill={color} />
  {/if}
</svg>
