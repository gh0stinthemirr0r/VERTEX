import { render, screen } from '@testing-library/svelte';
import { beforeEach, expect, it } from 'vitest';
import type { OtherDetail as Detail, OtherRow, RuleLink, Unfolded } from '$lib/contract';
import { inspector } from '$lib/inspector.svelte';
import { core } from '../../testing/core';
import OtherDetail from './OtherDetail.svelte';

const rule: RuleLink = { policy: 'nat', at: { scope: 2, section: 'pre', index: 7 }, name: 'Publish' };
const of = (name: string, more: Partial<Unfolded> = {}): Unfolded => ({
  name,
  object: null,
  value: null,
  problem: null,
  children: [],
  ...more,
});

beforeEach(() => {
  const none = { first: [], count: 0 };
  const row: Partial<OtherRow> = {
    position: 7,
    rule,
    scope: 'Sites',
    section: 'pre',
    does: ['Destination becomes Server', 'Next hop 192.0.2.9'],
    onlyIf: ['it leaves through ethernet1/1'],
    negateSource: true,
    tags: [],
    users: none,
    categories: none,
  };
  const answer: Partial<Detail> = {
    row: row as OtherRow,
    from: ['outside'],
    to: ['outside'],
    source: [
      of('Partners', { object: { kind: 'address-group', scope: 3, name: '' }, children: [of('10.0.0.0/8')] }),
    ],
    destination: [
      of('Public', { object: { kind: 'address', scope: 3, name: 'Public' }, value: '203.0.113.80' }),
    ],
    applications: [],
    services: [of('any')],
    categories: [],
    users: ['any'],
    becomes: [
      of('Server', { object: { kind: 'address', scope: 3, name: '' }, value: '10.1.2.10' }),
      of('192.0.2.9'),
    ],
    hitsByDevice: [],
    uncounted: [],
    written: { xml: '', commands: [], pushed: false },
  };
  core.answer({ 'policy.otherRule': answer });
  render(OtherDetail, { on: { source: 'c1' }, rule });
});

it('tells what stands behind every name in such a rule', async () => {
  await screen.findByRole('heading', { name: 'Publish' });
  expect(screen.getByText('NAT rule 8, Sites, pre-rules')).toBeTruthy();
  for (const text of ['10.0.0.0/8', '203.0.113.80', '10.1.2.10', 'everything but'])
    expect(screen.getByText(text)).toBeTruthy();
  expect(screen.getByText('It leaves through ethernet1/1')).toBeTruthy();
  // The next hop is an address already, and nobody is left out.
  expect(screen.queryByText('192.0.2.9')).toBeNull();
  expect(screen.queryByText('Users')).toBeNull();
  expect(screen.queryByText('Applications')).toBeNull();
});

it('leads to its place in the list', async () => {
  (await screen.findByRole('button', { name: 'In the list' })).click();
  await expect.poll(() => location.hash).toBe('#/policy/other?kind=nat&rule=2.pre.7&s=c1');
});

it('opens a name as the object it stands for, whatever place is open', async () => {
  (await screen.findByRole('button', { name: 'Public' })).click();
  const object = { kind: 'address', scope: 3, name: 'Public' };
  expect(inspector.subject).toMatchObject({ kind: 'object', on: { source: 'c1' }, object });
  screen.getByRole('button', { name: '10.0.0.0/8' }).click();
  expect(inspector.subject).toMatchObject({ kind: 'address', address: '10.0.0.0/8' });
});
