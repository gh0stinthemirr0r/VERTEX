import { act, fireEvent, render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Grow from './Grow.svelte';

// The end of the list comes into view when the test says so.
let seen: (() => void) | undefined;

beforeEach(() => {
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      constructor(tell: (e: { isIntersecting: boolean }[]) => void) {
        seen = () => tell([{ isIntersecting: true }]);
      }
      observe() {}
      unobserve() {}
      disconnect() {
        seen = undefined;
      }
    },
  );
});
afterEach(() => vi.unstubAllGlobals());

const children = createRawSnippet<[unknown, number]>((_, i) => ({ render: () => `<p>entry ${i()}</p>` }));
const numbers = (n: number) => Array.from({ length: n }, (_, i) => i);
const shown = () => screen.queryAllByText(/^entry/).length;

test('a long list is built as far as somebody scrolls', async () => {
  const { rerender } = render(Grow, { items: numbers(120), children });
  expect(shown()).toBe(50);
  expect(screen.getByText('70 more')).toBeTruthy();
  await act(() => seen?.());
  expect(shown()).toBe(100);
  await act(() => seen?.());
  expect(shown()).toBe(120);
  expect(screen.queryByText(/more$/)).toBeNull();
  await rerender({ items: numbers(300) });
  expect(shown()).toBe(50);
});

test('where something follows, a list grows only once it is asked to', async () => {
  render(Grow, { items: numbers(120), children, first: 12 });
  expect(shown()).toBe(12);
  await fireEvent.click(screen.getByRole('button', { name: 'Show all 120' }));
  expect(shown()).toBe(50);
  await act(() => seen?.());
  expect(shown()).toBe(100);
});

test('a short list is there as a whole', () => {
  render(Grow, { items: numbers(12), children, first: 12 });
  expect(shown()).toBe(12);
  expect(screen.queryByRole('button')).toBeNull();
});
