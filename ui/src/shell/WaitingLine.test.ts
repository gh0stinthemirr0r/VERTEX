import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, expect, it } from 'vitest';
import type { Source } from '$lib/contract';
import { toast } from '$lib/toasts.svelte';
import { core } from '../testing/core';
import Waiting from '../testing/Waiting.svelte';

const source = {
  id: 'c1',
  name: 'panorama-01',
  kind: 'panorama',
  waiting: { title: 'Guest portal', at: Date.now(), partial: false },
} as Source;
const changes = [
  { owner: 'admin', action: 'SET', place: 'device-group Branches pre-rulebase security rules Guest-Portal' },
  { owner: 'anna', action: 'EDIT', place: 'shared address Mail' },
];
const job = { result: 'OK', done: true, ok: true, details: [], devices: [] };
const button = (name: string) => screen.getByRole('button', { name });

beforeEach(() => {
  core.answer({
    'change.pending': { any: true, changes },
    'change.discard': {},
    'change.commit': { commit: job, push: job },
    'policy.outline': {
      scopes: [
        { name: 'shared', kind: 'shared', devices: 3 },
        { name: 'Branches', kind: 'deviceGroup', devices: 2 },
        { name: 'Empty', kind: 'deviceGroup', devices: 0 },
      ],
    },
  });
});

it('shows whose changes are discarded before it happens', async () => {
  render(Waiting, { source });
  await fireEvent.click(button('Take it back'));
  const dialog = await screen.findByRole('dialog');
  within(dialog).getByText('anna: edit shared address Mail');
  expect(core.of('change.discard')).toEqual([]);
  await fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
  expect(core.of('change.discard')).toEqual([]);

  await fireEvent.click(button('Take it back'));
  await fireEvent.submit((await screen.findByRole('button', { name: 'Discard it' })).closest('form')!);
  await waitFor(() => expect(core.of('change.discard')).toEqual(['c1']));
});

it('does not offer to commit what may not be complete', () => {
  render(Waiting, { source: { ...source, waiting: { ...source.waiting!, partial: true } } });
  screen.getByText(/did not get into the candidate configuration/);
  expect(screen.queryByRole('button', { name: 'Commit' })).toBeNull();
  button('Take it back');
});

async function commitAndPush() {
  render(Waiting, { source });
  await fireEvent.click(button('Commit'));
  const dialog = await screen.findByRole('dialog');
  const group = await within(dialog).findByRole('checkbox', { name: /Branches/ });
  // Groups without a firewall are not offered, and what has changed is marked.
  expect(within(dialog).queryByRole('checkbox', { name: /Empty/ })).toBeNull();
  within(dialog).getByText('changed');
  await fireEvent.click(group);
  await fireEvent.submit(dialog.querySelector('form')!);
}
const said = (text: string) => waitFor(() => expect(toast.all.map((t) => t.text)).toContain(text));

it('commits with the description and the device groups somebody chose', async () => {
  await commitAndPush();
  await said('Committed on panorama-01 and sent to Branches');
  expect(core.of('change.commit')).toEqual([
    { source: 'c1', description: 'Guest portal', push: ['Branches'] },
  ]);
});

it('names a firewall that did not take the policy, even if Panorama calls the push fine', async () => {
  const devices = [
    { serial: '1', name: 'br1-fw', result: 'OK', details: [] },
    { serial: '2', name: 'br2-fw', result: 'FAIL', details: ['Device is not connected'] },
    { serial: '3', name: 'br3-fw', result: 'PEND', details: [] },
  ];
  core.answer({ 'change.commit': { commit: job, push: { ...job, ok: false, devices } } });
  await commitAndPush();
  await said('panorama-01 is committed, but 2 firewalls did not take the policy');
  const detail = toast.all.find((t) => t.text.includes('did not take'))?.detail;
  expect(detail).toBe('br2-fw: Device is not connected\nbr3-fw: no result yet');
});

it('does not claim to have sent anything when there was nothing to send', async () => {
  core.answer({ 'change.commit': { commit: job, push: null } });
  await commitAndPush();
  await said('Committed on panorama-01. It found nothing to send to Branches.');
});

it('says so when somebody else has settled it already', async () => {
  core.answer({ 'change.pending': { any: false, changes: [] } });
  render(Waiting, { source });
  await fireEvent.click(button('Commit'));
  await waitFor(() => expect(toast.all.map((t) => t.text).join()).toContain('Nothing is waiting'));
  expect(screen.queryByRole('dialog')).toBeNull();
});
