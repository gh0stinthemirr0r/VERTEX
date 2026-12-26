import { render, screen } from '@testing-library/svelte';
import { afterEach, expect, it } from 'vitest';
import { inspector } from '$lib/inspector.svelte';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../../testing/core';
import DeviceDetail from './DeviceDetail.svelte';

afterEach(() => inspector.close());

const device = {
  id: 'c1/01',
  name: 'edge',
  kind: 'firewall',
  parent: 'c1',
  groups: [],
  state: { reachable: true, problem: '', at: 1 },
  watched: true,
  snapshot: null,
};
const down = {
  signature: 'tunnel',
  subject: 'Branch',
  title: 'Tunnel is down',
  severity: 'critical',
  since: 1,
};

it('tells the alerts of a device, and leads back from them', async () => {
  core.answer({
    'sources.list': [device],
    'observe.all': [{ source: device.id, name: 'edge', heard: 1, held: null, missing: 0, alerts: [down] }],
  });
  await workspace.reload();
  inspector.show({ kind: 'device', source: device.id }, true);
  render(DeviceDetail, { source: device.id });
  screen.getByRole('button', { name: /Tunnel is down/ }).click();
  expect(inspector.subject).toMatchObject({ kind: 'alert', source: device.id, alert: down });
  expect(inspector.canGoBack).toBe(true);
});

it('does not take a device nobody watches for a healthy one', async () => {
  core.answer({ 'sources.list': [{ ...device, watched: false }], 'observe.all': [] });
  await workspace.reload();
  render(DeviceDetail, { source: device.id });
  expect(await screen.findByText('none, as it is not being watched')).toBeTruthy();
});
