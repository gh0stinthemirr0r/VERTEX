// Where things go on the map. Firewalls are placed by the connections between
// them, and what belongs to one firewall alone is arranged around it.

import {
  forceCollide,
  forceLink,
  forceManyBody,
  forceSimulation,
  forceX,
  forceY,
  type SimulationLinkDatum,
  type SimulationNodeDatum,
} from 'd3-force';
import type { LinkKind, Topology, TopologyLink, TopologyNode } from '$lib/contract';

export interface Spot extends SimulationNodeDatum {
  id: string;
  node: TopologyNode;
  x: number;
  y: number;
  /** The firewall it hangs on, if it is only one. */
  home: string | null;
  width: number;
  height: number;
}

export interface Line {
  id: string;
  from: Spot;
  to: Spot;
  links: TopologyLink[];
  kind: LinkKind;
}

export interface Drawing {
  spots: Spot[];
  lines: Line[];
}

export interface Shown {
  /** Networks that only one firewall has. */
  own: boolean;
  tunnels: boolean;
  bgp: boolean;
  /** What is outside: providers and peers. */
  outside: boolean;
}

const wide = (n: TopologyNode) => {
  if (n.kind === 'firewall') return Math.max(120, n.name.length * 7.4 + 34);
  return Math.max(84, Math.max(n.name.length * 7.4, n.detail.length * 4.6) + 24);
};

/** What of the whole picture is wanted. */
export function choose(t: Topology, shown: Shown): Topology {
  const users = new Map<string, Set<string>>();
  for (const l of t.links) {
    for (const [a, b] of [
      [l.from, l.to],
      [l.to, l.from],
    ] as const) {
      if (!users.has(a)) users.set(a, new Set());
      users.get(a)?.add(b);
    }
  }
  const keep = new Set(
    t.nodes
      .filter((n) => {
        if (n.kind === 'network') return shown.own || (users.get(n.id)?.size ?? 0) > 1;
        return n.kind !== 'outside' || shown.outside;
      })
      .map((n) => n.id),
  );
  const links = t.links.filter(
    (l) =>
      keep.has(l.from) &&
      keep.has(l.to) &&
      (l.kind !== 'tunnel' || shown.tunnels) &&
      (l.kind !== 'bgp' || shown.bgp),
  );
  // Peers that nothing shown leads to would float about.
  const linked = new Set(links.flatMap((l) => [l.from, l.to]));
  return {
    nodes: t.nodes.filter((n) => keep.has(n.id) && (n.kind !== 'outside' || linked.has(n.id))),
    links,
  };
}

/** Several links between the same two are drawn as one line. */
const strength: Record<LinkKind, number> = { tunnel: 3, bgp: 2, interface: 1, default: 0 };

export function arrange(t: Topology): Drawing {
  const spots = new Map<string, Spot>();
  const near = new Map<string, Set<string>>();
  for (const l of t.links) {
    for (const [a, b] of [
      [l.from, l.to],
      [l.to, l.from],
    ] as const) {
      if (!near.has(a)) near.set(a, new Set());
      near.get(a)?.add(b);
    }
  }
  // Firewalls start on a circle, in the order of their names, so that the
  // picture is the same every time.
  const firewalls = t.nodes
    .filter((n) => n.kind === 'firewall')
    .toSorted((a, b) => a.name.localeCompare(b.name));
  const radius = 90 + firewalls.length * 46;
  firewalls.forEach((n, i) => {
    const turn = (i / Math.max(1, firewalls.length)) * Math.PI * 2 - Math.PI / 2;
    spots.set(n.id, {
      id: n.id,
      node: n,
      home: null,
      x: Math.cos(turn) * radius,
      y: Math.sin(turn) * radius * 0.7,
      width: wide(n),
      height: 40,
    });
  });
  const around = new Map<string, number>();
  for (const n of t.nodes) {
    if (n.kind === 'firewall') continue;
    const owners = [...(near.get(n.id) ?? [])].filter((o) => spots.has(o)).sort();
    const first = spots.get(owners[0] ?? '');
    const k = around.get(owners[0] ?? '') ?? 0;
    around.set(owners[0] ?? '', k + 1);
    const turn = k * 2.399963; // The golden angle spreads them evenly.
    spots.set(n.id, {
      id: n.id,
      node: n,
      home: owners.length === 1 ? (owners[0] ?? null) : null,
      x: (first?.x ?? 0) + Math.cos(turn) * 90,
      y: (first?.y ?? 0) + Math.sin(turn) * 70,
      width: wide(n),
      height: 30,
    });
  }

  const lines = new Map<string, Line>();
  for (const l of t.links) {
    const [a, b] = [spots.get(l.from), spots.get(l.to)];
    if (!a || !b) continue;
    const id = [l.from, l.to].sort().join(' ');
    const known = lines.get(id);
    if (!known) lines.set(id, { id, from: a, to: b, links: [l], kind: l.kind });
    else {
      known.links.push(l);
      if (strength[l.kind] > strength[known.kind]) known.kind = l.kind;
    }
  }

  const all = [...spots.values()];
  const drawing = { spots: all, lines: [...lines.values()] };
  const force = forceSimulation(all)
    .force(
      'link',
      forceLink<Spot, SimulationLinkDatum<Spot>>(drawing.lines.map((l) => ({ source: l.from, target: l.to })))
        .distance((l) => ((l.source as Spot).home || (l.target as Spot).home ? 96 : 200))
        .strength((l) => ((l.source as Spot).home || (l.target as Spot).home ? 0.7 : 0.25)),
    )
    .force(
      'apart',
      forceManyBody<Spot>()
        .strength((s) => (s.node.kind === 'firewall' ? -1500 : -260))
        .distanceMax(700),
    )
    .force('room', forceCollide<Spot>((s) => s.width / 2 + 5).strength(0.75))
    .force('x', forceX<Spot>(0).strength(0.03))
    .force('y', forceY<Spot>(0).strength(0.075))
    .stop();
  force.tick(320);
  return drawing;
}

/** The rectangle around everything, with a margin. */
export function extent(spots: Spot[], margin = 40): { x: number; y: number; width: number; height: number } {
  if (!spots.length) return { x: -200, y: -120, width: 400, height: 240 };
  const left = Math.min(...spots.map((s) => s.x - s.width / 2)) - margin;
  const top = Math.min(...spots.map((s) => s.y - s.height / 2)) - margin;
  const right = Math.max(...spots.map((s) => s.x + s.width / 2)) + margin;
  const bottom = Math.max(...spots.map((s) => s.y + s.height / 2)) + margin;
  return { x: left, y: top, width: right - left, height: bottom - top };
}
