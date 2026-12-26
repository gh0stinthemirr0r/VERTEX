import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { workspace } from '$lib/workspace.svelte';
import { core } from '../testing/core';
import Fields from '../testing/Fields.svelte';

const input = () => screen.getByRole<HTMLInputElement>('combobox', { name: 'From addresses' });
const values = () => screen.getByTestId('values').textContent;
const type = async (text: string) => fireEvent.input(input(), { target: { value: text } });

beforeEach(() => {
  core.answer({ 'objects.complete': [{ value: 'Web Server', note: '10.0.0.7' }] });
  vi.spyOn(workspace, 'on', 'get').mockReturnValue({ source: 'c1' });
});

it('takes the first value away only when somebody presses its cross', async () => {
  render(Fields, { values: ['10.0.0.1', '10.0.0.2'] });
  await fireEvent.click(screen.getByText('From addresses'));
  expect(values()).toBe('10.0.0.1|10.0.0.2');
  expect(document.activeElement).toBe(input());
  await fireEvent.click(screen.getByRole('button', { name: 'Remove 10.0.0.1' }));
  expect(values()).toBe('10.0.0.2');
});

it('suggests names once somebody types, and takes the chosen one', async () => {
  render(Fields);
  input().focus();
  expect(screen.queryByRole('listbox')).toBeNull();
  await type('web');
  await waitFor(() => screen.getByRole('option', { name: /Web Server/ }));
  expect(core.of('objects.complete')).toEqual([{ on: { source: 'c1' }, field: 'address', text: 'web' }]);
  await fireEvent.keyDown(input(), { key: 'ArrowDown' });
  await fireEvent.keyDown(input(), { key: 'Enter' });
  expect(values()).toBe('Web Server');
  expect(screen.queryByRole('listbox')).toBeNull();
});

it('ends an address at a space, but not a name', async () => {
  render(Fields);
  await type('Mail');
  await fireEvent.keyDown(input(), { key: ' ' });
  expect(values()).toBe('');
  await type('10.0.0.0/8');
  await fireEvent.keyDown(input(), { key: ' ' });
  await type('Mail Relay');
  await fireEvent.keyDown(input(), { key: ',' });
  expect(values()).toBe('10.0.0.0/8|Mail Relay');
  await fireEvent.keyDown(input(), { key: 'Backspace' });
  expect(values()).toBe('10.0.0.0/8');
});
