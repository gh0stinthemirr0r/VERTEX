import { render, screen } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import type { RuleLink } from '$lib/contract';
import { inspector } from '$lib/inspector.svelte';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../../testing/core';
import Pushed from './Pushed.svelte';

const rule: RuleLink = { policy: 'nat', at: { scope: 1, section: 'pre', index: 4 }, name: 'Publish' };
const source = (id: string, name: string, parent: string | null) => ({
  id,
  name,
  parent,
  kind: parent ? 'firewall' : 'panorama',
  state: { reachable: true },
  groups: [],
});

it('leads from a firewall to where Panorama has the rule', async () => {
  const there = { source: 'c1', target: { type: 'scope', name: 'Sites' } };
  const found = { ...rule, at: { scope: 3, section: 'pre', index: 4 } };
  core.answer({
    'sources.list': [source('c1', 'panorama', null), source('c1/0123', 'edge', 'c1')],
    'observe.all': [],
    'policy.named': { on: there, rule: found },
  });
  await workspace.reload();
  render(Pushed, { on: { source: 'c1/0123', target: { type: 'scope', name: 'vsys2' } }, rule });
  (await screen.findByRole('button', { name: 'Open it in panorama' })).click();
  await expect.poll(() => inspector.subject).toMatchObject({ kind: 'rule', on: there, rule: found });
  const asked = { source: 'c1/0123', kind: 'nat', name: 'Publish', vsys: 'vsys2' };
  expect(core.of('policy.named')).toEqual([asked]);
});

it('promises no way where there is none', async () => {
  core.answer({ 'sources.list': [source('c2', 'alone', null)], 'observe.all': [] });
  await workspace.reload();
  render(Pushed, { on: { source: 'c2' }, rule });
  expect(screen.getByText(/It comes from Panorama/)).toBeTruthy();
  expect(screen.queryByRole('button')).toBeNull();
});
