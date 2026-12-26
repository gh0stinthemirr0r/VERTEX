import { beforeEach, expect, it, vi } from 'vitest';
import type { CaseItem, Source } from './contract';
import { stillThere, trail } from './trail.svelte';
import { workspace } from './workspace.svelte';

const step = (title: string, text: string, values = {}) => ({
  kind: 'request',
  title,
  text,
  path: 'change/request',
  values,
});

beforeEach(() => {
  trail.items = [];
  vi.spyOn(workspace, 'link').mockReturnValue({ s: 'c1', n: 1, t: null });
});

it('keeps one step for one thing, with what somebody noted', () => {
  trail.add(step('Kiosk', 'Blocked', { source: '10.0.0.1' }));
  trail.note(trail.items[0]!, 'For the lobby');
  trail.add(step('Other', 'Allowed'));
  trail.add(step('Kiosk', 'Blocked', { source: '10.0.0.1', from: 'guest' }));
  expect(trail.items.map((i) => [i.title, i.note])).toEqual([
    ['Other', ''],
    ['Kiosk', 'For the lobby'],
  ]);
  expect(trail.items[1]?.link).toContain('from=guest');
});

it('keeps what was true before a change', () => {
  trail.add(step('Kiosk', 'Blocked'));
  vi.mocked(workspace.link).mockReturnValue({ s: 'c1', n: 2, t: null });
  trail.add(step('Kiosk', 'Allowed'));
  expect(trail.items.map((i) => i.text)).toEqual(['Blocked', 'Allowed']);
});

const [real, lab] = ['c1a2b3cdeadbeef00', 'c4d5e6cafe0123456'];
const source = (id: string, simulated: boolean) => ({ id, name: id, lab: simulated }) as Source;
const seen = (link: string, simulated: boolean): CaseItem => ({
  at: 1,
  kind: 'trace',
  title: link,
  text: '',
  note: '',
  link: `#/${link}`,
  lab: simulated,
});

it('forgets the steps through a lab that is gone, and no others', () => {
  const steps = [
    seen(`trace?source=10.0.0.1&s=${lab}&n=1`, true),
    seen(`fleet?device=${lab}/007`, true),
    seen(`change?before=${real}:3&after=${lab}:4:scope:Branches`, true),
    seen('toolkit/dns', true),
    // The first part of this address looks almost like an identifier.
    seen(`trace?source=fe80::1&destination=fdde::2&s=${real}`, false),
    seen('fleet?device=c1a2b3cdeadbeef99', false),
  ];
  trail.items = steps;
  workspace.sources = [source(real, false), source(lab, true), source(`${lab}/007`, true)];
  trail.prune();
  expect(trail.items).toHaveLength(6);
  workspace.sources = [source(real, false)];
  expect(steps.map(stillThere)).toEqual([false, false, false, true, true, false]);
  trail.prune();
  expect(trail.items.map((i) => i.lab)).toEqual([false, false]);
});

it('says where a step was seen', () => {
  trail.add(step('One', '', { port: 1 }));
  workspace.sources = [source(lab, true)];
  workspace.sourceId = lab;
  trail.add(step('Two', '', { port: 2 }));
  trail.add({ ...step('Three', '', { port: 3 }), lab: false });
  expect(trail.items.map((i) => i.lab)).toEqual([false, true, false]);
  workspace.sourceId = null;
});
