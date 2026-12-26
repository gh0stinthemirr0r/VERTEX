import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { core } from '../testing/core';
import { confirm } from '../ui/confirm.svelte';
import { prefs } from './prefs.svelte';
import { betweenParts, likeProgram, mayEnd } from './program';

let stop = () => {};
beforeEach(() => {
  stop = likeProgram();
  prefs.set('scale', 1);
});
afterEach(() => {
  stop();
  vi.restoreAllMocks();
  document.body.replaceChildren();
});

function press(key: string, more: KeyboardEventInit = {}, at: Element = document.body): boolean {
  const e = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...more });
  return !at.dispatchEvent(e);
}

test('keys change the size in steps and stop at the ends', () => {
  expect(press('+', { ctrlKey: true })).toBe(true);
  expect(prefs.get('scale')).toBe(1.1);
  for (let i = 0; i < 9; i++) press('=', { ctrlKey: true });
  expect(prefs.get('scale')).toBe(1.5);
  press('0', { ctrlKey: true });
  expect(prefs.get('scale')).toBe(1);
  for (let i = 0; i < 9; i++) press('-', { metaKey: true });
  expect(prefs.get('scale')).toBe(0.9);
  expect(press('-')).toBe(false);
});

test('the way back works everywhere but in a console', () => {
  const back = vi.spyOn(history, 'back').mockImplementation(() => undefined);
  const console = document.createElement('div');
  console.className = 'xterm';
  document.body.append(console);
  expect(press('ArrowLeft', { altKey: true }, console)).toBe(false);
  expect(back).not.toHaveBeenCalled();
  expect(press('ArrowLeft', { altKey: true })).toBe(true);
  expect(back).toHaveBeenCalledOnce();
});

test('F6 goes from one part of the window to the next', () => {
  const end = betweenParts();
  document.body.innerHTML = `
    <nav data-part><a href="#a">a</a><a href="#b" aria-current="page">b</a></nav>
    <main data-part><button disabled>c</button><button>d</button><button>e</button></main>
    <aside data-part><p>Nothing to reach</p></aside>
    <footer data-part><button>f</button></footer>`;
  const at = () => document.activeElement?.textContent;
  expect(press('F6')).toBe(true);
  expect(at()).toBe('d');
  document.querySelectorAll<HTMLElement>('main button')[2]?.focus();
  press('F6');
  expect(at()).toBe('f');
  press('F6');
  expect(at()).toBe('b');
  press('F6', { shiftKey: true });
  expect(at()).toBe('f');
  // Back to where somebody was, and not to the beginning.
  press('F6', { shiftKey: true });
  expect(at()).toBe('e');
  document.body.append(Object.assign(document.createElement('dialog'), { open: true }));
  press('F6');
  expect(at()).toBe('e');
  end();
  expect(press('F6')).toBe(false);
});

test('the menu is only for text', () => {
  const field = document.createElement('input');
  document.body.append(field);
  const menu = (at: Element) =>
    at.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
  expect(menu(document.body)).toBe(false);
  expect(menu(field)).toBe(true);
});

test('only what would be cut off is worth a question', async () => {
  core.answer({ 'app.unfinished': [] });
  expect(await mayEnd('Close?', 'Close it')).toBe(true);
  expect(confirm.question).toBeUndefined();

  core.answer({ 'app.unfinished': ['A console is open'] });
  const first = mayEnd('Close?', 'Close it');
  await vi.waitFor(() => expect(confirm.question?.details).toEqual(['A console is open']));
  // Whoever is impatient is not asked twice.
  expect(await mayEnd('Close?', 'Close it')).toBe(false);
  confirm.reply(true);
  expect(await first).toBe(true);

  // A program in trouble can be closed.
  core.answer({
    'app.unfinished': () => {
      throw new Error('gone');
    },
  });
  expect(await mayEnd('Close?', 'Close it')).toBe(true);
});
