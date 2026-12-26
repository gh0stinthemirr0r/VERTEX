import { act, fireEvent, render, screen } from '@testing-library/svelte';
import { expect, test, vi } from 'vitest';
import type { Column } from '$lib/rows.svelte';
import Table from './Table.svelte';

interface Port {
  name: string;
  number: number;
}
const rows: Port[] = [
  { name: 'https', number: 443 },
  { name: 'domain', number: 53 },
  { name: 'ssh', number: 22 },
];
const columns: Column<Port>[] = [
  { id: 'name', name: 'Name', width: 100, text: (r) => r.name },
  { id: 'number', name: 'Number', width: 60, end: true, text: (r) => r.number },
  { id: 'more', name: '', width: 40, text: () => '' },
];
const props = { name: 'ports', label: 'Ports', rows, columns, id: (r: Port) => r.name };
const press = (key: string, more: KeyboardEventInit = {}) =>
  act(() => fireEvent.keyDown(document.activeElement ?? document.body, { key, ...more }));
const names = () =>
  screen
    .getAllByRole('row')
    .slice(1)
    .map((r) => r.firstElementChild?.textContent.trim());

test('the row that arrow keys lead to is told to a screen reader', async () => {
  const onselect = vi.fn();
  render(Table<Port>, { ...props, onselect });
  const grid = screen.getByRole('grid', { name: 'Ports' });
  grid.focus();
  expect(grid.getAttribute('aria-activedescendant')).toBeNull();
  await press('ArrowDown');
  await press('ArrowDown');
  expect(onselect).toHaveBeenLastCalledWith(rows[1]);
  const row = document.getElementById(grid.getAttribute('aria-activedescendant') ?? '');
  expect(row?.textContent).toContain('domain');
  expect(row?.getAttribute('aria-rowindex')).toBe('3');
});

test('arrow keys pass a row that leads to another page, and Enter follows it', async () => {
  const onselect = vi.fn();
  render(Table<Port>, { ...props, onselect, leaves: true });
  screen.getByRole('grid', { name: 'Ports' }).focus();
  await press('ArrowDown');
  await press('ArrowDown');
  expect(onselect).not.toHaveBeenCalled();
  await press('Enter');
  expect(onselect).toHaveBeenCalledExactlyOnceWith(rows[1]);
});

test('headings are reached from the first row, and sort', async () => {
  render(Table<Port>, props);
  const grid = screen.getByRole('grid', { name: 'Ports' });
  grid.focus();
  await press('ArrowUp');
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Name' }));
  await press('ArrowRight');
  const number = screen.getByRole('button', { name: 'Number' });
  expect(document.activeElement).toBe(number);
  await act(() => number.click());
  expect(names()).toEqual(['ssh', 'domain', 'https']);
  expect(number.parentElement?.getAttribute('aria-sort')).toBe('ascending');
  // A column without a heading has nothing to press.
  await press('ArrowRight');
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Choose columns' }));
  await press('ArrowDown');
  expect(document.activeElement).toBe(grid);
});

test('a column gets wider with the keyboard', async () => {
  render(Table<Port>, { ...props, name: 'wide' });
  screen.getByRole('grid', { name: 'Ports' }).focus();
  const width = () => screen.getAllByRole('row')[0]?.style.gridTemplateColumns;
  const before = width();
  await press('ArrowUp');
  await press('ArrowRight', { shiftKey: true });
  expect(width()).not.toBe(before);
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Name' }));
});
