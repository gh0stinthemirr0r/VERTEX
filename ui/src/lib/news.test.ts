import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { core } from '../testing/core';
import type { AppEvent } from './contract';
import { inspector } from './inspector.svelte';
import { tellNews } from './news';
import { toast } from './toasts.svelte';
import { workspace } from './workspace.svelte';

let stop = () => {};
beforeEach(() => {
  workspace.sources = [];
  core.answer({ 'sources.list': [{ id: 'c1/001', name: 'edge', lab: false }] });
  stop = tellNews();
});
afterEach(() => {
  stop();
  inspector.close();
});

const alert = { id: 'flood', title: 'Flood', severity: 'critical', since: 1 };
const alerts = (source: string, ...news: object[]) =>
  core.tell({ type: 'alerts', source, news } as unknown as AppEvent);
const shown = async (count: number) => {
  await vi.waitFor(() => expect(toast.all).toHaveLength(count));
  return toast.all.map((t) => t.text);
};

it('names the device of an alert that is there before the list of devices', async () => {
  alerts('c1/001', { kind: 'raised', alert }, { kind: 'cleared', alert });
  expect(await shown(2)).toEqual(['edge: Flood', 'Over, edge: Flood']);
  toast.all[0]?.action?.run();
  expect(inspector.subject).toMatchObject({ kind: 'alert', source: 'c1/001', name: 'edge' });
  // The list is only read once.
  alerts('c1/001', { kind: 'raised', alert: { ...alert, title: 'Fan', severity: 'warning' } });
  expect((await shown(3))[2]).toBe('edge: Fan');
  expect(toast.all.map((t) => t.tone)).toEqual(['bad', 'good', 'warn']);
  expect(core.of('sources.list')).toHaveLength(1);
});

it('says nothing when only the knowledge about a device has changed', async () => {
  alerts('c1/001');
  await Promise.resolve();
  expect(toast.all).toEqual([]);
  expect(core.asked).toEqual([]);
});

it('says which guardrails a commit has broken, and of whom', async () => {
  const broken = [
    ['Guests stay out', 'Headquarters'],
    ['No clear text', 'Branches'],
  ] as [string, string][];
  const e = { type: 'guards', source: 'c1/001', name: 'edge', by: 'admin', broken } as const;
  core.tell(e);
  expect(await shown(1)).toEqual([
    'edge: a commit by admin broke ‘Guests stay out’ in Headquarters and 1 more',
  ]);
  // The list cannot be read, but the message says itself whom it is about.
  core.answer({
    'sources.list': () => {
      throw new Error('gone');
    },
  });
  core.tell({ ...e, source: 'c2', name: 'hq', by: '', broken: broken.slice(1) });
  expect((await shown(2))[1]).toBe('hq: a commit by somebody broke ‘No clear text’ in Branches');
});
