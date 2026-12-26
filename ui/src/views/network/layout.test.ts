import { describe, expect, it } from 'vitest';
import type { Topology } from '$lib/contract';
import { arrange, choose, extent } from './layout';

const fw = (id: string) => ({ id, kind: 'firewall' as const, name: id, detail: '', sources: [id] });
const net = (id: string) => ({ id, kind: 'network' as const, name: id, detail: 'inside', sources: [] });
const link = (from: string, to: string, kind: 'interface' | 'tunnel' | 'bgp' | 'default' = 'interface') => ({
  from,
  to,
  kind,
  label: `${from}-${to}`,
  interface: null,
  zone: null,
});
const picture: Topology = {
  nodes: [
    fw('a'),
    fw('b'),
    net('shared'),
    net('own'),
    { id: 'peer', kind: 'outside', name: '192.0.2.1', detail: 'AS 64496', sources: [] },
  ],
  links: [
    link('a', 'shared'),
    link('b', 'shared'),
    link('a', 'own'),
    link('a', 'b', 'tunnel'),
    link('a', 'b', 'bgp'),
    link('b', 'peer', 'default'),
  ],
};
const everything = { own: true, tunnels: true, bgp: true, outside: true };

describe('the map', () => {
  it('leaves out what is not wanted', () => {
    const names = (t: Topology) => t.nodes.map((n) => n.id);
    expect(names(choose(picture, everything))).toEqual(['a', 'b', 'shared', 'own', 'peer']);
    expect(names(choose(picture, { ...everything, own: false }))).not.toContain('own');
    expect(names(choose(picture, { ...everything, outside: false }))).not.toContain('peer');
    expect(choose(picture, { ...everything, tunnels: false, bgp: false }).links).toHaveLength(4);
  });

  it('draws one line between two, however many links there are', () => {
    const d = arrange(picture);
    const both = d.lines.filter((l) => [l.from.id, l.to.id].sort().join() === 'a,b');
    expect(both).toHaveLength(1);
    expect(both[0]?.kind).toBe('tunnel');
    expect(both[0]?.links).toHaveLength(2);
  });

  it('is the same every time and leaves room between firewalls', () => {
    const [one, two] = [arrange(picture), arrange(picture)];
    expect(one.spots.map((s) => [s.x, s.y])).toEqual(two.spots.map((s) => [s.x, s.y]));
    const [a, b] = one.spots;
    if (!a || !b) throw new Error('two firewalls were given');
    expect(Math.hypot(a.x - b.x, a.y - b.y)).toBeGreaterThan(120);
    const box = extent(one.spots);
    for (const s of one.spots) {
      expect(s.x).toBeGreaterThan(box.x);
      expect(s.y).toBeLessThan(box.y + box.height);
    }
  });
});
