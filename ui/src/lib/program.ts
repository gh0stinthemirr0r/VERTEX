// What people expect of a program and not of a page: a menu only where there
// is text, keys for the way back and for the size of everything, and a sign in
// the taskbar when something happens behind another window.

import { confirm } from '../ui/confirm.svelte';
import { onClosing } from './platform';
import { prefs, scales } from './prefs.svelte';
import { call } from './rpc';

const within = (at: EventTarget | null, what: string) => at instanceof Element && at.closest(what) !== null;

function menu(e: MouseEvent) {
  if (!within(e.target, 'input, textarea, .xterm') && !getSelection()?.toString()) e.preventDefault();
}

function resize(step: number) {
  const at = scales.indexOf(prefs.get('scale'));
  const next = scales[(at < 0 ? scales.indexOf(1) : at) + step];
  if (next) prefs.set('scale', next);
}

const reachable =
  'a[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex="0"]';
const left = new WeakMap<Element, HTMLElement>();

/** From one part of the window to the next, to where somebody last was in it.
 *  It is also the way out of a console, where Tab belongs to the device. */
function onward(by: 1 | -1) {
  if (document.querySelector('dialog[open]')) return;
  const parts = [...document.querySelectorAll<HTMLElement>('[data-part]')];
  const at = document.activeElement;
  const here = parts.findIndex((p) => p.contains(at));
  if (parts[here] && at instanceof HTMLElement) left.set(parts[here], at);
  const next =
    here < 0
      ? parts.filter((p) => p.tagName === 'MAIN')
      : parts.map((_, i) => parts.at((here + by * (i + 1)) % parts.length));
  for (const part of next) {
    if (!part) continue;
    const start = part.querySelector<HTMLElement>('[aria-current=page]');
    for (const e of [left.get(part), start, ...part.querySelectorAll<HTMLElement>(reachable)]) {
      if (!e || !part.contains(e)) continue;
      e.focus();
      if (document.activeElement === e) return;
    }
  }
}

/** Lets F6 do that, in the program as in a browser. Returns how to stop. */
export function betweenParts(): () => void {
  const key = (e: KeyboardEvent) => {
    if (e.key !== 'F6' || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    e.stopPropagation();
    onward(e.shiftKey ? -1 : 1);
  };
  addEventListener('keydown', key, true);
  return () => removeEventListener('keydown', key, true);
}

function keys(e: KeyboardEvent) {
  const command = e.ctrlKey || e.metaKey;
  let done = true;
  if (command && !e.altKey && (e.key === '+' || e.key === '=')) resize(1);
  else if (command && !e.altKey && e.key === '-') resize(-1);
  else if (command && !e.altKey && e.key === '0') prefs.set('scale', 1);
  else if (e.altKey && !command && !e.shiftKey && !within(e.target, '.xterm')) {
    if (e.key === 'ArrowLeft') history.back();
    else if (e.key === 'ArrowRight') history.forward();
    else done = false;
  } else done = false;
  if (!done) return;
  e.preventDefault();
  e.stopPropagation();
}

/** The two buttons at the side of a mouse. */
function sides(e: MouseEvent) {
  if (e.button !== 3 && e.button !== 4) return;
  e.preventDefault();
  if (e.type === 'mouseup') history.go(e.button === 3 ? -1 : 1);
}

let asking = false;

/** Whether the program may end. Asks if that would cut something off. */
export async function mayEnd(title: string, yes: string): Promise<boolean> {
  if (asking) return false;
  // A program that no longer answers can be closed all the same.
  const late = new Promise<string[]>((done) => setTimeout(done, 2000, []));
  const open = await Promise.race([call('app.unfinished').catch(() => []), late]);
  if (!open.length) return true;
  asking = true;
  try {
    return await confirm.ask({
      title,
      text: 'This is still going on, and would be cut off:',
      details: open,
      yes,
      danger: true,
    });
  } finally {
    asking = false;
  }
}

/** Makes the window behave like that. Returns how to stop. */
export function likeProgram(): () => void {
  const open = onClosing(() => mayEnd('Close VERTEX?', 'Close it'));
  addEventListener('contextmenu', menu);
  addEventListener('keydown', keys, true);
  addEventListener('mousedown', sides);
  addEventListener('mouseup', sides);
  return () => {
    open();
    removeEventListener('contextmenu', menu);
    removeEventListener('keydown', keys, true);
    removeEventListener('mousedown', sides);
    removeEventListener('mouseup', sides);
  };
}

/** Marks the program in the taskbar, unless somebody is looking at it. */
export async function callOver(): Promise<void> {
  if (document.hasFocus()) return;
  const { getCurrentWindow, UserAttentionType } = await import('@tauri-apps/api/window');
  await getCurrentWindow().requestUserAttention(UserAttentionType.Informational);
}
