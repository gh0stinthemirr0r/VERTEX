import { expect, it } from 'vitest';
import { core } from '../testing/core';
import type { Source } from './contract';
import { asDocument } from './rows.svelte';
import { toast } from './toasts.svelte';
import { workspace } from './workspace.svelte';

const source = (id: string, name: string, lab: boolean) => ({ id, name, lab }) as Source;
const [real, simulated] = [source('c1', 'edge', false), source('c2', 'hq', true)];

async function connect(...all: Source[]) {
  core.answer({ 'sources.list': all });
  await workspace.reload();
}

it('marks simulated devices as soon as real ones are there as well', async () => {
  await connect(simulated);
  expect(workspace.sourceName('c2')).toBe('hq');
  await connect(simulated, real);
  expect(workspace.sources.map((s) => s.name)).toEqual(['hq (LAB)', 'edge']);
  expect(workspace.sources.map(workspace.plainName)).toEqual(['hq', 'edge']);
  // What the application says by its own name, and what is gone.
  expect(workspace.called({ source: 'c2', name: 'hq' })).toBe('hq (LAB)');
  expect(workspace.called({ source: 'c9', name: 'old' })).toBe('old');
  // Once more changes nothing.
  await workspace.reload();
  expect(workspace.sourceName('c2')).toBe('hq (LAB)');
});

it('takes for simulated only what is so completely', async () => {
  await connect(simulated, real);
  expect(
    [['c2'], ['c1'], ['c1', 'c2'], ['c2', 'c9'], [null], []].map((ids) => !!workspace.fromLab(...ids)),
  ).toEqual([true, false, false, false, false, false]);
  const columns = [{ id: 'a', name: 'A', width: 10, text: (n: number) => `${n}` }];
  expect(asDocument('Routes', 'hq', true, columns, [1])).toMatchObject({ simulated: true });
});

it('calls a place by a name that says something elsewhere, too', async () => {
  const target = (name: string) => ({ type: 'scope', name }) as const;
  const place = (name: string) => [name, target(name)];
  const outline = { kind: 'firewall', first: target('vsys2'), scopes: [], devices: [] };
  const [edge, hq] = [real, simulated].map((s) => ({ ...s, kind: 'file', snapshot: { id: 7 } }) as Source);
  const names = async (id: string, more: object) => {
    core.answer({ 'policy.outline': { ...outline, ...more }, 'app.setPreference': {} });
    await workspace.open(id);
    return [workspace.place, workspace.part];
  };
  await connect(edge!, hq!);
  expect(await names('c1', { places: [place('vsys2')] })).toEqual(['edge', '']);
  expect(await names('c2', { places: [place('vsys1'), place('vsys2')] })).toEqual(['hq vsys2', 'vsys2']);
  const group = { kind: 'panorama', first: target('Branches'), places: [place('Branches')] };
  expect(await names('c1', group)).toEqual(['Branches', 'Branches']);
});

it('stays where it is when a link leads to something that is gone', async () => {
  const outline = { first: { type: 'scope', name: 'shared' }, scopes: [], devices: [], places: [] };
  const file = { ...real, kind: 'file', snapshot: { id: 7 } } as Source;
  core.answer({ 'policy.outline': outline, 'app.setPreference': {} });
  await connect(file);
  await workspace.open('c1');
  expect(workspace.on).toMatchObject({ source: 'c1', snapshot: 7 });
  await workspace.open('c9');
  expect(workspace.on).toMatchObject({ source: 'c1', snapshot: 7 });
  expect(toast.all.map((t) => t.text)).toEqual(['The device or file this was about is not here any more']);
  // One that has come since the list was read is found.
  core.answer({ 'sources.list': [file, { ...file, id: 'c9' }] });
  await workspace.open('c9');
  expect(workspace.on).toMatchObject({ source: 'c9' });
  expect(core.of('config.fetch')).toEqual([]);
});

it('forgets the alerts of a device that is gone', async () => {
  const line = (id: string) => ({ source: id, name: id, alerts: [{ severity: 'critical', since: 1 }] });
  core.answer({ 'observe.all': [line('c1'), line('c2')] });
  await connect({ ...real, watched: true }, { ...simulated, watched: true });
  expect(workspace.alerts.map((a) => a.name)).toEqual(['hq (LAB)', 'edge'].sort());
  core.answer({ 'observe.all': [line('c1')] });
  await connect({ ...real, watched: true });
  expect(workspace.alerts.map((a) => a.name)).toEqual(['edge']);
  // Only what has changed is asked for.
  await workspace.reload();
  expect(core.of('observe.all')).toHaveLength(2);
});

it('does not take silence for good news', async () => {
  const line = { source: 'c1', name: 'edge', heard: 5, held: null, missing: 0, alerts: [] };
  const say = async (...lines: object[]) => {
    core.answer({ 'observe.all': lines.map((l, i) => ({ ...line, source: `c${i}`, ...l })) });
    await workspace.reloadWatched();
    return workspace.calm;
  };
  expect(await say()).toEqual({ well: false, text: 'No device is being watched.' });
  expect(await say({}, {})).toEqual({ well: true, text: 'No watched device shows a known problem.' });
  expect((await say({}, { heard: null })).text).toBe('1 of 2 watched devices has not answered yet.');
  expect((await say({ heard: null })).text).toBe('The watched device has not answered yet.');
  const held = { heard: null, held: { kind: 'locked', message: 'The vault is locked' } };
  expect(await say(held, held)).toEqual({
    well: false,
    text: 'The 2 watched devices cannot be read: The vault is locked.',
  });
  // One that answers, but not everything.
  expect((await say({ missing: 2 }, {})).text).toMatch(/problem\. edge does not answer every question\.$/);
  expect((await say({ missing: 2 }, { missing: 1 })).text).toMatch(
    / 2 of them do not answer every question\.$/,
  );
});

it('asks about what a firewall said where that firewall is', async () => {
  const panorama = { ...real, kind: 'panorama', snapshot: { id: 7 } } as Source;
  const behind = (serial: string, ...groups: string[]) =>
    ({ id: `c1/${serial}`, name: serial, kind: 'firewall', parent: 'c1', serial, groups }) as Source;
  const alone = { id: 'c3', name: 'plant', kind: 'firewall', parent: null, groups: [] as string[] } as Source;
  const scope = (name: string, parent: string | null) => ({ name, parent });
  const device = (serial: string, group: string) => ({ serial, name: '', systems: [['vsys1', group]] });
  core.answer({
    'policy.outline': {
      kind: 'panorama',
      first: { type: 'scope', name: 'Offices' },
      scopes: [
        scope('shared', null),
        scope('Offices', 'shared'),
        scope('North', 'Offices'),
        scope('Mail', 'shared'),
      ],
      devices: [device('01', 'North'), device('02', 'Mail')],
      places: [],
    },
    'observe.all': [],
    'app.setPreference': {},
  });
  await connect(panorama, behind('01', 'North'), behind('02', 'Mail'), behind('03'), alone);
  await workspace.open('c1');
  // One of those that are open, by a group below it, and nobody in particular.
  expect(workspace.around('c1/01')).toEqual(workspace.on);
  expect(workspace.around(undefined)).toEqual(workspace.on);
  // One of another group, one of no group, and one that Panorama does not know.
  const target = { type: 'device', serial: '02', vsys: 'vsys2' };
  expect(workspace.around('c1/02', 'vsys2')).toEqual({ source: 'c1', target });
  expect(workspace.around('c1/03')).toEqual({ source: 'c1/03' });
  expect(workspace.around('c3')).toEqual({ source: 'c3' });
});
