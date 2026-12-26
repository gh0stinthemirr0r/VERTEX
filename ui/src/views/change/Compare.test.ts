import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, expect, it } from 'vitest';
import type { Compared, Snapshot, Source } from '$lib/contract';
import { router } from '$lib/router.svelte';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../../testing/core';
import Compare from './Compare.svelte';

const state = (id: number): Snapshot => ({
  id,
  source: 'c1',
  takenAt: id * 60_000,
  seenAt: id * 60_000,
  hash: '',
  size: 1,
  reason: 'by hand',
  note: '',
  pinned: false,
});
const alike: Compared = {
  before: state(1),
  after: state(2),
  beforeName: 'hq',
  afterName: 'hq',
  changes: [],
  more: 0,
  policies: [],
  also: [],
  lists: [],
  guards: [],
  gone: [],
  new: [],
};

/** Which configurations are stored, the newest first. */
async function store(...ids: number[]) {
  const all = ids.map(state);
  core.answer({
    'snapshots.list': all,
    'sources.list': [{ id: 'c1', name: 'hq', snapshot: all[0] } as Source],
    'policy.outline': { kind: 'firewall', scopes: [], devices: [], first: null },
    'change.compare': alike,
  });
  await workspace.reload();
}

/** What was compared last. */
const compared = () => {
  const last = core.of('change.compare').at(-1) as
    Record<'before' | 'after', { snapshot: number }> | undefined;
  return last && [last.before.snapshot, last.after.snapshot];
};

beforeEach(async () => {
  router.values = {};
  await store(1);
  workspace.sourceId = 'c1';
});

it('goes on as soon as there is a second configuration', async () => {
  render(Compare);
  await screen.findByText(/Only one is stored/);
  expect(compared()).toBeUndefined();
  // It was not chosen by anybody, so it is not kept as a choice.
  expect(router.values).toEqual({});
  await store(2, 1);
  await waitFor(() => expect(compared()).toEqual([1, 2]));
  expect(screen.queryByText(/Only one is stored/)).toBeNull();
});

it('starts with the newest, not with what was the newest last time', async () => {
  await store(2, 1);
  render(Compare);
  await waitFor(() => expect(compared()).toEqual([1, 2]));
  cleanup();
  router.values = {};
  await store(3, 2, 1);
  render(Compare);
  await waitFor(() => expect(compared()).toEqual([2, 3]));
  expect(core.of('change.compare')).toHaveLength(2);
});

it('leaves a choice alone, and does not claim that there is nothing else', async () => {
  await store(3, 2, 1);
  router.values = { before: 'c1:3', after: 'c1:3' };
  render(Compare);
  await screen.findByText(/Choose another time/);
  await store(4, 3, 2, 1);
  await waitFor(() => expect(screen.getAllByRole('option', { name: /newest/ })).toHaveLength(2));
  expect(compared()).toBeUndefined();
});
