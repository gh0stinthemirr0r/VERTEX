import { render, screen } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import type { Source, UserRule, UserRules } from '$lib/contract';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../../testing/core';
import Users from './Users.svelte';

const rule = (name: string, hits: number | null): UserRule => ({
  rule: { policy: 'security', at: { scope: 0, section: 'pre', index: 0 }, name },
  users: ['lab\\grp-sales'],
  from: ['inside'],
  hits,
  disabled: false,
});

async function show(...known: Pick<UserRules, 'rules' | 'uncounted'>[]) {
  const outline = { first: { type: 'scope', name: 'Branches' }, scopes: [], devices: [] };
  const panorama = { id: 'c1', name: 'panorama', kind: 'panorama', snapshot: { id: 7 } } as Source;
  let n = 0;
  core.answer({
    'sources.list': [panorama],
    'policy.outline': outline,
    'app.setPreference': {},
    'policy.readHits': { at: 1, missing: [] },
    'network.userRules': () => ({ ...known[n++], counted: true, mapped: 0, blindZones: [] }),
  });
  await workspace.reload();
  await workspace.open('c1');
  render(Users);
}

it('says that every rule for users matches only if that is known', async () => {
  await show({ rules: [rule('Sales', 12), rule('Support', 3)], uncounted: [] });
  expect(await screen.findByText(/Every one of them matches\./)).toBeTruthy();
});

it('names the firewalls that were not counted instead of guessing', async () => {
  await show({ rules: [rule('Sales', 12), rule('Support', null)], uncounted: ['br2-fw'] });
  expect(await screen.findByText(/1 of them did not match where matches were counted/)).toBeTruthy();
  expect(screen.getByText(/Not counted: br2-fw\./)).toBeTruthy();
  expect(screen.queryByText(/Every one of them/)).toBeNull();
  expect(screen.queryByText('never matched')).toBeNull();
});
