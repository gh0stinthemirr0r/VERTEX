import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, expect, it } from 'vitest';
import { inspector } from '$lib/inspector.svelte';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../../testing/core';
import RecordDetail from './RecordDetail.svelte';

afterEach(() => inspector.close());

const show = (source?: string) =>
  render(RecordDetail, {
    title: '10.1.1.5 → 192.0.2.7',
    subtitle: 'Traffic',
    fields: [
      ['rule', 'Web'],
      ['vsys', 'vsys2'],
      ['app', 'ssl'],
    ],
    ...(source ? { source } : {}),
  });

it('leads from an entry to the rule it names, in the policy of its firewall', async () => {
  const rule = { policy: 'security', at: { scope: 1, section: 'pre', index: 4 }, name: 'Web' };
  const on = { source: 'c1', snapshot: 3, target: { type: 'device', serial: '0123', vsys: 'vsys2' } };
  core.answer({ 'policy.named': { on, rule } });
  show('c1/0123');
  screen.getByRole('button', { name: 'Web' }).click();
  await expect.poll(() => inspector.subject).toEqual({ kind: 'rule', on, rule });
  expect(core.of('policy.named')).toEqual([
    { source: 'c1/0123', kind: 'security', vsys: 'vsys2', name: 'Web' },
  ]);
});

it('finds a field by its plain name and by the one filters use', async () => {
  show();
  const find = screen.getByLabelText('Find a field');
  for (const [typed, left] of [
    ['virtual', ['Virtual system']],
    ['vsys', ['Virtual system']],
    ['ssl', ['Application']],
  ] as const) {
    await fireEvent.input(find, { target: { value: typed } });
    expect(screen.getAllByRole('term').map((x) => x.textContent)).toEqual(left);
  }
});

it('offers no way to a rule where nobody knows the firewall', () => {
  show();
  expect(screen.queryByRole('button', { name: 'Web' })).toBeNull();
  expect(screen.getByText('Web')).toBeTruthy();
});

it('asks about addresses, and traces, where the entry comes from', async () => {
  const alone = { id: 'c3', name: 'plant', kind: 'firewall', parent: null, serial: '03', groups: [] };
  core.answer({ 'sources.list': [alone], 'observe.all': [] });
  await workspace.reload();
  render(RecordDetail, {
    title: 'A message',
    subtitle: 'Syslog',
    fields: [
      ['serial', '03'],
      ['src', '10.1.1.5'],
      ['dst', '192.0.2.7'],
    ],
  });
  screen.getByRole('button', { name: '10.1.1.5' }).click();
  expect(inspector.subject).toEqual({ kind: 'address', on: { source: 'c3' }, address: '10.1.1.5' });
  screen.getByRole('button', { name: 'Trace this session' }).click();
  await expect.poll(() => location.hash).toContain('source=10.1.1.5');
  expect(location.hash).toContain('device=c3');
  expect(location.hash).toContain('s=c3');
});
