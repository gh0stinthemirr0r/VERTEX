<script lang="ts">
  // How the firewalls hang together, drawn from what is configured on them.
  import Maximize from '@lucide/svelte/icons/maximize';
  import ZoomIn from '@lucide/svelte/icons/zoom-in';
  import ZoomOut from '@lucide/svelte/icons/zoom-out';
  import type { LinkKind, TopologyNode } from '$lib/contract';
  import { count, plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Check from '../../ui/Check.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Section from '../../ui/Section.svelte';
  import { arrange, choose, extent, type Line, type Spot } from './layout';

  const sources = $derived(workspace.sources.filter((s) => !s.parent && s.snapshot).map((s) => s.id));
  const topology = query('network.topology', () => (sources.length ? sources : null));
  const firewalls = $derived(topology.data?.nodes.filter((n) => n.kind === 'firewall').length ?? 0);
  const networks = $derived(topology.data?.nodes.filter((n) => n.kind === 'network').length ?? 0);

  // Networks that only one firewall has say little about how things hang
  // together. They are left out at first when there are many.
  let own = $state<boolean | null>(null);
  let shown = $state({ tunnels: true, bgp: true, outside: true });
  const all = $derived(own ?? networks <= 20);
  let find = $state('');

  let spots = $state<Spot[]>([]);
  let lines = $state.raw<Line[]>([]);
  let box = $state({ x: -400, y: -300, width: 800, height: 600 });
  let area = $state({ width: 0, height: 0 });
  $effect(() => {
    if (!topology.data) return;
    const d = arrange(choose(topology.data, { ...shown, own: all }));
    spots = d.spots;
    lines = d.lines;
    box = extent(d.spots);
  });
  const at = $derived(new Map(spots.map((s) => [s.id, s])));

  // The picture keeps its proportions, so a point on the screen is found by
  // the larger of both scales and the space left over at the sides.
  const scale = $derived(
    Math.max(box.width / Math.max(1, area.width), box.height / Math.max(1, area.height)),
  );
  const point = (e: { offsetX: number; offsetY: number }) => ({
    x: box.x + box.width / 2 + (e.offsetX - area.width / 2) * scale,
    y: box.y + box.height / 2 + (e.offsetY - area.height / 2) * scale,
  });
  function zoom(by: number, to = { x: box.x + box.width / 2, y: box.y + box.height / 2 }) {
    const width = Math.min(12_000, Math.max(160, box.width * by));
    const f = width / box.width;
    box = { x: to.x - (to.x - box.x) * f, y: to.y - (to.y - box.y) * f, width, height: box.height * f };
  }

  let held: { id: string | null; x: number; y: number; moved: boolean } | null = null;
  const seen = (e: PointerEvent) => {
    const r = (e.currentTarget as Element).getBoundingClientRect();
    return point({ offsetX: e.clientX - r.left, offsetY: e.clientY - r.top });
  };
  function press(e: PointerEvent) {
    if (e.button) return;
    const id = (e.target as Element).closest('[data-spot]')?.getAttribute('data-spot') ?? null;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    held = { id, ...seen(e), moved: false };
  }
  function drag(e: PointerEvent) {
    if (!held) return;
    const p = seen(e);
    const [dx, dy] = [p.x - held.x, p.y - held.y];
    if (!held.moved && Math.hypot(dx, dy) < 4 * scale) return;
    held.moved = true;
    const spot = held.id ? spots.find((s) => s.id === held?.id) : undefined;
    if (spot) {
      // What belongs to a firewall alone goes with it.
      for (const s of spots) {
        if (s !== spot && s.home !== spot.id) continue;
        s.x += dx;
        s.y += dy;
      }
      held.x = p.x;
      held.y = p.y;
    } else box = { ...box, x: box.x - dx, y: box.y - dy };
  }
  function release() {
    if (held && !held.moved) selected = held.id;
    held = null;
  }

  let selected = $state<string | null>(null);
  let over = $state<string | null>(null);
  const near = $derived.by(() => {
    const id = over ?? selected;
    if (!id) return null;
    const out = new Set([id]);
    for (const l of lines) {
      if (l.from.id === id) out.add(l.to.id);
      if (l.to.id === id) out.add(l.from.id);
    }
    return out;
  });
  const wanted = $derived(find.trim().toLowerCase());
  const fits = (n: TopologyNode) => !!wanted && `${n.name} ${n.detail}`.toLowerCase().includes(wanted);
  const pale = (id: string, n?: TopologyNode) => (wanted ? !(n && fits(n)) : near ? !near.has(id) : false);

  const one = $derived(topology.data?.nodes.find((n) => n.id === selected));
  const its = $derived(
    (topology.data?.links ?? [])
      .filter((l) => l.from === selected || l.to === selected)
      .map((l) => ({
        ...l,
        other: topology.data?.nodes.find((n) => n.id === (l.from === selected ? l.to : l.from)),
      })),
  );
  const what: Record<LinkKind, string> = {
    interface: 'Interfaces',
    tunnel: 'Tunnels',
    bgp: 'BGP',
    default: 'Everything else goes to',
  };
  const kinds: LinkKind[] = ['tunnel', 'bgp', 'default', 'interface'];

  const kindWord = { firewall: 'Firewall', network: 'Network', outside: 'Outside' };
  const cut = (text: string, most: number) => (text.length > most ? `${text.slice(0, most - 1)}…` : text);
</script>

{#if !sources.length}
  <Empty
    title="No configuration is open"
    text="The map is drawn from the interfaces, tunnels, BGP neighbours and default routes of every configuration that is open."
  />
{:else}
  <div class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-2">
    <input class="field w-56" placeholder="Find" aria-label="Find on the map" bind:value={find} />
    <Check checked={all} onchange={(on) => (own = on)}>Networks of one firewall</Check>
    <Check bind:checked={shown.tunnels}>Tunnels</Check>
    <Check bind:checked={shown.bgp}>BGP</Check>
    <Check bind:checked={shown.outside}>Outside</Check>
    <span class="flex-1"></span>
    <span class="num text-xs text-soft">{plural(firewalls, 'firewall')}, {plural(networks, 'network')}</span>
    <div class="flex">
      <Button kind="quiet" icon={ZoomIn} hint="Closer" onclick={() => zoom(0.8)} />
      <Button kind="quiet" icon={ZoomOut} hint="Further away" onclick={() => zoom(1.25)} />
      <Button kind="quiet" icon={Maximize} hint="Show all of it" onclick={() => (box = extent(spots))} />
    </div>
  </div>
  <Loaded of={topology} lines={8}>
    {#snippet children()}
      <div class="panes">
        <div
          class="relative min-h-80 min-w-0 flex-1"
          bind:clientWidth={area.width}
          bind:clientHeight={area.height}
        >
          <svg
            class="absolute inset-0 size-full touch-none cursor-grab bg-canvas select-none active:cursor-grabbing"
            viewBox="{box.x} {box.y} {box.width} {box.height}"
            role="group"
            aria-label="Map of {plural(
              firewalls,
              'firewall',
            )}. The same connections are listed when a firewall is chosen."
            onpointerdown={press}
            onpointermove={drag}
            onpointerup={release}
            onpointercancel={() => (held = null)}
            onwheel={(e) => {
              e.preventDefault();
              const r = e.currentTarget.getBoundingClientRect();
              zoom(
                e.deltaY > 0 ? 1.12 : 0.89,
                point({ offsetX: e.clientX - r.left, offsetY: e.clientY - r.top }),
              );
            }}
          >
            {#each lines as l (l.id)}
              {const a = $derived(at.get(l.from.id) ?? l.from)}
              {const b = $derived(at.get(l.to.id) ?? l.to)}
              {const on = $derived(
                !!near && (l.from.id === (over ?? selected) || l.to.id === (over ?? selected)),
              )}
              <line
                x1={a.x}
                y1={a.y}
                x2={b.x}
                y2={b.y}
                class={[
                  l.kind === 'tunnel' ? 'stroke-trail' : l.kind === 'bgp' ? 'stroke-accent' : 'stroke-edge',
                  (wanted || (near && !on)) && 'opacity-25',
                ]}
                stroke-width={l.kind === 'interface' || l.kind === 'default' ? 1 : 1.75}
                stroke-dasharray={l.kind === 'tunnel' ? '6 4' : l.kind === 'default' ? '2 3' : undefined}
              >
                <title>{l.links.map((x) => x.label).join(', ')}</title>
              </line>
              {#if on && !wanted}
                <text
                  x={(a.x + b.x) / 2}
                  y={(a.y + b.y) / 2 - 4}
                  text-anchor="middle"
                  class="pointer-events-none fill-soft stroke-canvas text-2xs"
                  stroke-width="3"
                  paint-order="stroke"
                >
                  {cut([...new Set(l.links.map((x) => x.label))].join(', '), 40)}
                </text>
              {/if}
            {/each}
            {#each spots as s (s.id)}
              {const firewall = $derived(s.node.kind === 'firewall')}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <g
                data-spot={s.id}
                role="button"
                tabindex="0"
                aria-label="{kindWord[s.node.kind]} {s.node.name}, {s.node.detail}"
                aria-pressed={selected === s.id}
                class={['cursor-pointer outline-none', pale(s.id, s.node) && 'opacity-30']}
                transform="translate({s.x - s.width / 2} {s.y - s.height / 2})"
                onpointerenter={() => (over = s.id)}
                onpointerleave={() => (over = null)}
                onkeydown={(e) => {
                  if (e.key !== 'Enter' && e.key !== ' ') return;
                  e.preventDefault();
                  selected = s.id;
                }}
              >
                <rect
                  width={s.width}
                  height={s.height}
                  rx={firewall ? 5 : s.node.kind === 'network' ? 15 : 3}
                  class={[
                    firewall ? 'fill-raised' : 'fill-panel',
                    selected === s.id ? 'stroke-accent' : firewall ? 'stroke-soft' : 'stroke-edge',
                  ]}
                  stroke-width={selected === s.id ? 2 : 1}
                  stroke-dasharray={s.node.kind === 'outside' ? '3 2' : undefined}
                />
                <text
                  x={s.width / 2}
                  y={firewall ? 17 : 13}
                  text-anchor="middle"
                  class={firewall ? 'fill-ink text-xs font-semibold' : 'fill-ink font-mono text-2xs'}
                >
                  {s.node.name}
                </text>
                <text
                  x={s.width / 2}
                  y={firewall ? 31 : 24}
                  text-anchor="middle"
                  class="fill-soft"
                  font-size="9"
                >
                  {cut(s.node.detail, firewall ? Math.floor(s.width / 5) : 30)}
                </text>
              </g>
            {/each}
          </svg>
          <ul
            class="pointer-events-none absolute bottom-3 left-4 m-0 flex list-none flex-wrap gap-x-4 p-0 text-xs text-soft"
          >
            {#each [['Interface', 'stroke-edge', '', 1], ['Tunnel', 'stroke-trail', '6 4', 1.75], ['BGP', 'stroke-accent', '', 1.75], ['Default route', 'stroke-edge', '2 3', 1]] as const as [name, ink, dash, width] (name)}
              <li class="flex items-center gap-1.5">
                <svg width="22" height="6" aria-hidden="true">
                  <line
                    x1="0"
                    y1="3"
                    x2="22"
                    y2="3"
                    class={ink}
                    stroke-dasharray={dash}
                    stroke-width={width}
                  />
                </svg>
                {name}
              </li>
            {/each}
          </ul>
        </div>
        {#if one}
          <aside
            class="scroll shrink-0 border-t border-line @4xl:w-88 @4xl:border-t-0 @4xl:border-l"
            aria-label={one.name}
          >
            <Section title={one.name}>
              {#snippet actions()}<Badge>{kindWord[one.kind]}</Badge>{/snippet}
              <p class="mt-0 mb-2 text-sm text-soft">{one.detail}</p>
              <div class="flex flex-wrap gap-x-4 gap-y-1 text-sm">
                {#each one.sources as s (s)}
                  <button type="button" class="link" onclick={() => router.go('fleet', { device: s })}>
                    {workspace.sourceName(s)}
                  </button>
                {/each}
                {#if one.sources[0]}
                  <button
                    type="button"
                    class="link"
                    onclick={() => router.go('network/routes', { source: one.sources[0] ?? '' })}
                  >
                    Routes
                  </button>
                {/if}
                {#if one.kind === 'network'}
                  <button
                    type="button"
                    class="link"
                    onclick={() => router.go('network/addresses', { q: one.name })}
                  >
                    In the address plan
                  </button>
                  <button
                    type="button"
                    class="link"
                    onclick={() => router.go('policy', { q: `addr:${one.name}` })}
                  >
                    Rules that concern it
                  </button>
                {/if}
              </div>
            </Section>
            {#each kinds as k (k)}
              {const list = $derived(its.filter((l) => l.kind === k))}
              {#if list.length}
                <Section title={what[k]} note={list.length > 1 ? count(list.length) : ''}>
                  <ul class="m-0 list-none p-0 text-sm">
                    {#each list as l, i (i)}
                      <li class="flex items-baseline gap-2 py-0.5">
                        <button
                          type="button"
                          class="link min-w-0 truncate text-left {l.other?.kind === 'firewall'
                            ? ''
                            : 'font-mono text-xs'}"
                          onclick={() => (selected = l.other?.id ?? null)}
                        >
                          {l.other?.name}
                        </button>
                        <span class="ml-auto shrink-0 text-xs text-soft">
                          {[l.label, k === 'interface' || !l.zone ? null : l.zone].filter(Boolean).join(', ')}
                          {#if k === 'interface' && l.zone}<span class="text-faint">({l.zone})</span>{/if}
                        </span>
                      </li>
                    {/each}
                  </ul>
                </Section>
              {/if}
            {/each}
          </aside>
        {/if}
      </div>
    {/snippet}
  </Loaded>
{/if}
