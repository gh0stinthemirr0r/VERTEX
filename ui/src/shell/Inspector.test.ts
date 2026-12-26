import { render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import { beforeEach, expect, it } from 'vitest';
import { inspector } from '$lib/inspector.svelte';
import { router } from '$lib/router.svelte';
import { workspace } from '$lib/workspace.svelte';
import Inspector from './Inspector.svelte';

const entry = {
  kind: 'record',
  title: 'Traffic from hq-fw-a',
  subtitle: '14:57:38',
  fields: [
    ['src', '10.1.1.7'],
    ['dst', '8.8.8.8'],
    ['dport', '443'],
  ] as [string, string][],
} as const;

/** Waits until the address has been read and drawn. */
const settle = async () => {
  await new Promise((r) => setTimeout(r, 20));
  await tick();
};

beforeEach(async () => {
  router.start((values) => workspace.follow(values));
  location.hash = '#/observe/syslog';
  await settle();
  inspector.close();
});

it('leaves the details behind when somebody goes to another workspace', async () => {
  render(Inspector);
  inspector.show({ ...entry, fields: [...entry.fields] }, true);
  await tick();
  expect(screen.getByText('Traffic from hq-fw-a')).toBeTruthy();

  location.hash = '#/observe/logs';
  await settle();
  expect(inspector.subject).toBeTruthy();

  location.hash = '#/network';
  await settle();
  expect(inspector.subject).toBeUndefined();
});

it('takes them along on a step that begins in the details', async () => {
  render(Inspector);
  inspector.show({ ...entry, fields: [...entry.fields] }, true);
  await tick();
  screen.getByText('Trace this session').click();
  await settle();
  expect(router.place).toBe('trace');
  expect(router.values).toMatchObject({ source: '10.1.1.7', destination: '8.8.8.8', port: '443' });
  expect(inspector.subject).toBeTruthy();
});
