import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import type { CheckResult, Finding } from '$lib/contract';
import { core } from '../../testing/core';
import CheckCard from './CheckCard.svelte';

const template = (name: string) =>
  `set template ${name} config deviceconfig system service disable-telnet yes`;
const telnet = (firewall: string, from: string): Finding => ({
  subject: { type: 'setting', path: 'deviceconfig/system/service', line: 7, firewall },
  severity: 'high',
  detail: 'Telnet is enabled on the management interface.',
  commands: [template(from)],
  pushed: false,
});
const findings = [telnet('north-1', 'North'), telnet('south', 'South'), telnet('north-2', 'North')];
const found: CheckResult = {
  check: {
    id: 'management.cleartext',
    area: 'management',
    severity: 'high',
    title: 'Management over Telnet or HTTP',
    why: 'Passwords cross the network in clear.',
    fix: 'Allow SSH and HTTPS only.',
    references: [],
  },
  state: { type: 'failed' },
  examined: 3,
  findings,
  unknown: ['west'],
  note: null,
};

function show(result: CheckResult = found) {
  const subjects = ['north-1', 'south', 'north-2'].map((f) => `setting deviceconfig/system/service on ${f}`);
  const onaccepted = () => undefined;
  render(CheckCard, { result, subjects, worst: 'high', on: { source: 'p' }, open: true, onaccepted });
  return subjects;
}

it('tells once what a template does to several firewalls', () => {
  show();
  expect(screen.getAllByText('Telnet is enabled on the management interface.')).toHaveLength(2);
  expect(screen.getByText('north-1, north-2')).toBeTruthy();
  expect(screen.getByText(/No template sets this for west\./)).toBeTruthy();
  // Each template is changed once.
  expect(screen.getByText('All 2 commands together')).toBeTruthy();
  expect(screen.queryByText('from Panorama')).toBeNull();
});

it('says what can only be changed in Panorama', () => {
  const rule = { policy: 'security', at: { scope: 1, section: 'pre', index: 0 }, name: 'Sites' } as const;
  const sent: Finding = {
    subject: { type: 'rule', rule },
    severity: 'medium',
    detail: 'It writes no log.',
    commands: [],
    pushed: true,
  };
  const note = '3 rules cannot be judged. Not counted: west.';
  show({ ...found, findings: [sent, telnet('south', 'South')], unknown: [], note });
  expect(screen.getAllByText('from Panorama')).toHaveLength(1);
  expect(screen.getByText(/can only be changed there/)).toBeTruthy();
  expect(screen.getByText(note)).toBeTruthy();
});

it('accepts a finding for the firewalls that were chosen, and no others', async () => {
  core.answer({ 'audit.accept': [] });
  const subjects = show();
  const row = screen.getByRole<HTMLInputElement>('checkbox', { name: `Choose ${subjects[0]} and 1 more` });
  await fireEvent.click(row);
  await fireEvent.click(screen.getByRole('button', { name: 'Accept 2 findings' }));
  await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  await fireEvent.click(screen.getByLabelText('north-1'));
  expect(row.checked).toBe(false);
  expect(row.indeterminate).toBe(true);
  await fireEvent.click(screen.getByRole('button', { name: 'Accept 1 finding' }));
  await fireEvent.input(screen.getByLabelText('Reason'), { target: { value: 'Replaced in March' } });
  await fireEvent.click(screen.getByRole('button', { name: 'Accept' }));
  await waitFor(() => expect(core.of('audit.accept')).toHaveLength(1));
  expect(core.of('audit.accept')[0]).toMatchObject({ source: 'p', subjects: [subjects[2]] });
});
