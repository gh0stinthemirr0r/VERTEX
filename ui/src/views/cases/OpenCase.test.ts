import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, expect, it } from 'vitest';
import { freshCase } from '$lib/cases';
import type { Case, CaseItem } from '$lib/contract';
import { core, fault } from '../../testing/core';
import OpenCase from './OpenCase.svelte';

const step = (title: string, at: number): CaseItem => ({
  at,
  kind: 'trace',
  title,
  text: '',
  note: '',
  link: `#/trace?q=${title}`,
  lab: false,
});
const titles = () => stored.items.map((i) => i.title);

let stored: Case;
function put(c: Case) {
  stored = { ...c, changedAt: stored.changedAt + 1 };
  core.tell({ type: 'cases', id: stored.id, changedAt: stored.changedAt });
  return structuredClone(stored);
}
/** As the application does it. */
function save(c: Case) {
  if (c.changedAt !== stored.changedAt) throw fault('Changed elsewhere', 'outdated');
  return put(c);
}

beforeEach(() => {
  stored = { ...freshCase('Slow'), id: 'e1', changedAt: 1, items: [step('first', 1)] };
  core.answer({ 'cases.get': () => structuredClone(stored), 'cases.save': save });
});

it('keeps a step that is added elsewhere while somebody writes', async () => {
  render(OpenCase, { id: 'e1' });
  await fireEvent.input(await screen.findByLabelText('Summary'), { target: { value: 'A cable' } });
  put({ ...stored, items: [...stored.items, step('second', 2)] });
  await screen.findByText('second');
  await waitFor(() => expect(stored.summary).toBe('A cable'));
  expect(titles()).toEqual(['first', 'second']);
});

it('does not bring back a step that is removed during a slow save', async () => {
  let arrive = (): void => undefined;
  const way = new Promise<void>((done) => (arrive = done));
  core.answer({ 'cases.save': (c: Case) => way.then(() => save(c)) });
  render(OpenCase, { id: 'e1' });
  await fireEvent.input(await screen.findByLabelText('Summary'), { target: { value: 'A cable' } });
  await waitFor(() => expect(core.of('cases.save')).toHaveLength(1), { timeout: 2000 });
  await fireEvent.click(screen.getByRole('button', { name: 'Remove this step' }));
  arrive();
  await waitFor(() => expect(titles()).toEqual([]), { timeout: 2000 });
  expect(screen.queryByText('first')).toBeNull();
  expect(stored.summary).toBe('A cable');
});

it('shows what was changed elsewhere when nobody writes', async () => {
  render(OpenCase, { id: 'e1' });
  const title = await screen.findByLabelText<HTMLInputElement>('Title');
  put({ ...stored, title: 'Slow in the morning' });
  await waitFor(() => expect(title.isConnected ? title.value : '').toBe('Slow in the morning'));
  expect(core.of('cases.save')).toEqual([]);
});
