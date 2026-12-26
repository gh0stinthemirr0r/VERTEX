import { cleanup, render, screen } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import type { RuleDetail as Detail, Near, RuleLink, RuleRow } from '$lib/contract';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../../testing/core';
import RuleDetail from './RuleDetail.svelte';

const link = (name: string, index: number): RuleLink => ({
  policy: 'security',
  at: { scope: 1, section: 'pre', index },
  name,
});
const near = (name: string, position: number, more: Pick<Near, 'overlap' | 'differs'>): Near => ({
  rule: link(name, position),
  name,
  position,
  ...more,
});
const any = { first: ['any'], count: 1 };

async function show(more: Partial<Detail>, of: Partial<RuleRow> = {}) {
  const row: Partial<RuleRow> = {
    position: 1,
    name: 'Web',
    scope: 'Sites',
    section: 'pre',
    action: 'allow',
    zones: 'universal',
    tags: [],
    inspection: [],
    source: any,
    destination: any,
    applications: any,
    services: any,
    ...of,
  };
  const lists = ['limitedTo', 'source', 'destination', 'applications', 'services', 'categories', 'users']
    .concat(['from', 'to', 'sourceHip', 'destinationHip', 'limits', 'options', 'sourceAddresses'])
    .concat(['destinationAddresses', 'others', 'hitsByDevice', 'uncounted'])
    .map((name) => [name, []] as const);
  const written = { xml: '<entry/>', commands: ['set web'], pushed: false };
  core.answer({ 'policy.rule': { ...Object.fromEntries(lists), row, explanation: '', written, ...more } });
  render(RuleDetail, { on: { source: 'c1' }, rule: link('Web', 1) });
  await screen.findByRole('heading', { name: 'Web' });
}

const text = async (name: string) =>
  (await screen.findByText(name)).closest('li')?.textContent.replace(/\s+/g, ' ').trim() ?? '';

it('tells which of two rules that meet allows, and which blocks', async () => {
  await show({
    others: [
      near('Quarantine', 0, { overlap: 'partial', differs: 'opened' }),
      near('Guests', 4, { overlap: 'inside', differs: 'closed' }),
    ],
  });
  expect(await text('Quarantine')).toBe('1 Quarantine matches part of it and blocks what this one allows');
  expect(await text('Guests')).toBe('5 Guests covers all of it and allows what this one blocks');
});

it('lists matches on every firewall that has the rule', async () => {
  const on = (device: string, hits: number) => ({ device, vsys: 'vsys1', hits, last: null, first: null });
  await show({ hitsByDevice: [on('north', 1200), on('south', 0)], uncounted: ['west'] });
  expect(await text('north')).toBe('north 1,200 never');
  expect(await text('south')).toBe('south 0 never');
  expect(screen.getByText(/Not counted: west\./)).toBeTruthy();
});

it('narrows down only what can be changed here', async () => {
  const live = {
    id: 'c1',
    name: 'edge',
    kind: 'firewall',
    state: { reachable: true },
    groups: [],
    snapshot: { id: 1 },
  };
  core.answer({
    'sources.list': [live],
    'observe.all': [],
    'policy.outline': { scopes: [], devices: [], first: null },
  });
  await workspace.reload();
  await workspace.open('c1');
  const narrow = () => screen.queryByRole('button', { name: 'Narrow it down' });
  await show({});
  expect(narrow()).toBeTruthy();
  cleanup();
  await show({}, { section: 'default' });
  await expect.poll(narrow).toBeNull();
  cleanup();
  await show({ written: { xml: '<entry/>', commands: [], pushed: true } });
  await expect.poll(narrow).toBeNull();
  expect(screen.getByText(/It comes from Panorama and can only be changed there/)).toBeTruthy();
  // Its commands would work nowhere, so only its text is shown.
  expect(screen.queryByText('Commands')).toBeNull();
});

it('does not call a rule narrow because it has nothing to suggest', async () => {
  const seen = { sessions: 40, oldest: null, newest: null, firewalls: ['edge'], missing: [] };
  const none = {
    rule: link('Web', 1),
    sessions: 40,
    fields: [],
    untouched: [],
    stillAllowed: 40,
  };
  await show({});
  const ask = async (answer: object) => {
    core.answer({ 'policy.tighten': answer });
    (await screen.findByRole('button', { name: 'Narrow it down' })).click();
  };
  await ask({ ...seen, tightening: none });
  expect(await screen.findByText(/may still be wider than its traffic/)).toBeTruthy();
  await ask({
    ...seen,
    tightening: { ...none, untouched: ['900 hosts were seen as source, too many to list.'] },
  });
  expect(await screen.findByText(/900 hosts were seen as source/)).toBeTruthy();
  await ask({ ...seen, sessions: 0, tightening: null });
  expect(await screen.findByText('No session in the logs went through this rule.')).toBeTruthy();
});

it('leaves the choice of what becomes narrower', async () => {
  const field = (name: string, caution: string | null) => ({
    field: name,
    now: ['any'],
    proposed: [{ value: `new-${name}`, sessions: 30, note: null }],
    caution,
    commands: [`delete rule ${name}`, `set rule ${name} new-${name}`],
  });
  const tightening = {
    rule: link('Web', 1),
    sessions: 40,
    fields: [field('service', null), field('destination', 'These are public addresses.')],
    untouched: [],
    stillAllowed: 38,
  };
  core.answer({
    'policy.tighten': {
      tightening,
      sessions: 40,
      oldest: 'then',
      newest: 'now',
      firewalls: ['a', 'b'],
      missing: [],
    },
  });
  await show({});
  (await screen.findByRole('button', { name: 'Narrow it down' })).click();
  const box = (name: string) => screen.findByRole<HTMLInputElement>('checkbox', { name });
  // What may well be wrong tomorrow is only taken if somebody says so.
  expect((await box('Narrow the service')).checked).toBe(true);
  expect((await box('Narrow the destination')).checked).toBe(false);
  expect(screen.getByText(/From 40 sessions through 2 firewalls .* at least 38 of them/)).toBeTruthy();
  const commands = () => screen.queryByLabelText('Commands')?.textContent ?? '';
  expect(commands()).toContain('set rule service');
  expect(commands()).not.toContain('destination');
  (await box('Narrow the destination')).click();
  await expect.poll(commands).toContain('set rule destination new-destination');
  expect(screen.getByText(/would still allow 38 of them/)).toBeTruthy();
  (await box('Narrow the service')).click();
  (await box('Narrow the destination')).click();
  expect(await screen.findByText(/Tick what should become narrower/)).toBeTruthy();
});
