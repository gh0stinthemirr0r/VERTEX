// Open consoles. They go on while something else is looked at.

import { FitAddon } from '@xterm/addon-fit';
import { SearchAddon } from '@xterm/addon-search';
import { Terminal as Screen, type ITheme } from '@xterm/xterm';
import '@xterm/xterm/css/xterm.css';
import type { TerminalPlace } from './contract';
import { fromBase64 } from './platform';
import { prefs, type KnownHost } from './prefs.svelte';
import { call, onEvent, RpcFault } from './rpc';
import { workspace } from './workspace.svelte';
import { confirm } from '../ui/confirm.svelte';

/** The sixteen colours that programs ask for, readable on both backgrounds. */
const sixteen = {
  dark:
    '#364469 #ff7a78 #45c98a #f0b849 #74aefc #b39bff #3cc8e6 #aeb8d1 ' +
    '#8390b0 #ff9c9a #7fe0b0 #ffd27a #a3cbff #cfc0ff #8be3f5 #ffffff',
  light:
    '#121a2e #b92a34 #0d7444 #8a5700 #1f62c4 #6545cf #08728c #596582 ' +
    '#445071 #a3123a #0a5d37 #6d4500 #184e9e #4e32ad #065a6f #121a2e',
};
const names = ['black', 'red', 'green', 'yellow', 'blue', 'magenta', 'cyan', 'white'] as const;

export function colours(): ITheme {
  const of = (name: string) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  const all = sixteen[prefs.dark ? 'dark' : 'light'].split(' ');
  const theme: ITheme = {
    background: of('--canvas'),
    foreground: of('--ink'),
    cursor: of('--accent'),
    cursorAccent: of('--canvas'),
    selectionBackground: of('--edge'),
    scrollbarSliderBackground: of('--line'),
    scrollbarSliderHoverBackground: of('--edge'),
    scrollbarSliderActiveBackground: of('--edge'),
    overviewRulerBorder: of('--canvas'),
  };
  for (const [i, n] of names.entries()) {
    theme[n] = all[i];
    theme[`bright${n.charAt(0).toUpperCase()}${n.slice(1)}` as 'brightRed'] = all[i + 8];
  }
  return theme;
}

const pause = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

/** Output that came before the answer that says whose it is. */
const early = new Map<string, Uint8Array[]>();

export class Console {
  readonly key: number;
  /** What the application calls it. Empty while nothing is connected. */
  id = $state('');
  title = $state('');
  /** How it ended, or why it did not begin. */
  end = $state<string | null>(null);
  fault = $state.raw<RpcFault>();
  opening = $state(false);
  /** Printed something while another one was looked at. */
  news = $state(false);
  /** Lines that are typed one after the other. */
  typing = $state.raw<{ done: number; total: number }>();
  place = $state.raw<TerminalPlace>({ type: 'device', source: '' });

  readonly box = document.createElement('div');
  readonly screen = new Screen({
    fontFamily: "'Atkinson Hyperlegible Mono Variable', 'Cascadia Mono', Consolas, monospace",
    fontSize: 13 * prefs.get('scale'),
    lineHeight: 1.25,
    scrollback: 50_000,
    cursorBlink: true,
    overviewRuler: { width: 10 },
    theme: colours(),
  });
  readonly #fit = new FitAddon();
  readonly search = new SearchAddon();
  #heard: (() => void) | undefined;

  constructor(key: number, place: TerminalPlace, title: string) {
    this.key = key;
    this.place = place;
    this.title = title;
    this.box.className = 'h-full w-full';
    this.box.addEventListener(
      'paste',
      (e) => {
        e.preventDefault();
        e.stopPropagation();
        void this.paste(e.clipboardData?.getData('text') ?? '');
      },
      true,
    );
    this.screen.loadAddon(this.#fit);
    this.screen.loadAddon(this.search);
    this.screen.onData((text) => {
      for (const c of terminals.together && terminals.at === this ? terminals.all : [this]) c.send(text);
    });
    this.screen.onResize(({ cols, rows }) => {
      if (this.id) void call('terminal.resize', { id: this.id, columns: cols, rows }).catch(() => undefined);
    });
    this.screen.attachCustomKeyEventHandler((e) => {
      if (e.type !== 'keydown' || !(e.ctrlKey || e.metaKey) || e.altKey) return true;
      const pressed = e.key.toLowerCase();
      // The browser pastes by itself, which arrives as an event.
      if (pressed === 'v') return false;
      if (pressed === 'c' && (e.shiftKey || e.metaKey || this.screen.hasSelection())) {
        e.preventDefault();
        void navigator.clipboard.writeText(this.screen.getSelection());
        this.screen.clearSelection();
        return false;
      }
      return !(pressed === 'f' && e.shiftKey);
    });
  }

  /** Puts it on the page. Returns what takes it away again. */
  show = (node: HTMLElement) => {
    node.append(this.box);
    if (!this.screen.element) this.screen.open(this.box);
    this.news = false;
    const fit = () => {
      if (node.clientWidth > 40 && node.clientHeight > 40) this.#fit.fit();
    };
    fit();
    const watch = new ResizeObserver(fit);
    watch.observe(node);
    return () => {
      watch.disconnect();
      this.box.remove();
    };
  };

  send(text: string) {
    if (this.id) void call('terminal.write', { id: this.id, text }).catch(() => undefined);
  }

  /** Takes what the device printed. */
  print(data: Uint8Array) {
    this.screen.write(data);
    this.#heard?.();
    if (!this.box.isConnected) this.news = true;
  }

  async open(place = this.place) {
    this.place = place;
    this.fault = undefined;
    this.end = null;
    this.opening = true;
    try {
      const { cols, rows } = this.screen;
      const opened = await call('terminal.open', { place, columns: cols, rows });
      this.id = opened.id;
      if (!this.title) this.title = opened.title;
      for (const data of early.get(opened.id) ?? []) this.print(data);
      if (place.type === 'host') {
        const { host, port, user, known, oldAlgorithms } = place;
        rememberHost({ host, port, user, known: known ?? '', oldAlgorithms });
        // The password is only needed once, so it is not kept.
        this.place = { ...place, proof: { type: 'password', password: '' } };
      }
      this.screen.focus();
    } catch (e) {
      this.fault = RpcFault.from(e);
    } finally {
      this.opening = false;
      if (!terminals.all.some((c) => c.opening)) early.clear();
    }
  }

  /** Text from the clipboard. More than one line runs at once, so that is asked about. */
  async paste(text: string) {
    const lines = text.replace(/\r\n?/g, '\n').trimEnd().split('\n');
    if (lines.length < 2) return this.screen.paste(text);
    const to = terminals.together ? terminals.all.filter((c) => c.id) : [this];
    const yes = await confirm.ask({
      title: `Type ${lines.length} lines into ${to.map((c) => c.title).join(' and ')}?`,
      text: 'Every line is run as soon as it is typed.',
      details: lines.length > 200 ? [...lines.slice(0, 200), '…'] : lines,
      yes: 'Type them',
    });
    if (yes) await Promise.all(to.map((c) => c.type(lines)));
    this.screen.focus();
  }

  /**
   * Types lines, each once the last one was answered. Firewalls lose
   * characters of a long text that arrives at once.
   */
  async type(lines: string[]) {
    for (const [i, line] of lines.entries()) {
      if (!this.id || (i > 0 && !this.typing)) break;
      this.typing = { done: i, total: lines.length };
      const answered = new Promise<void>((done) => (this.#heard = done));
      this.send(`${line}\r`);
      await Promise.race([answered, pause(700)]);
      await pause(25);
    }
    this.typing = undefined;
  }

  /** Everything that was printed, as plain text. */
  text(): string {
    const all = this.screen.buffer.normal;
    const out: string[] = [];
    for (let i = 0; i < all.length; i++) {
      const line = all.getLine(i);
      const text = line?.translateToString(true) ?? '';
      if (line?.isWrapped && out.length) out[out.length - 1] += text;
      else out.push(text);
    }
    return `${out.join('\n').trimEnd()}\n`;
  }

  ended(reason: string) {
    this.id = '';
    this.typing = undefined;
    this.end = reason;
  }

  dispose() {
    if (this.id) void call('terminal.close', this.id).catch(() => undefined);
    this.id = '';
    this.screen.dispose();
    this.box.remove();
  }
}

class Terminals {
  all = $state.raw<Console[]>([]);
  key = $state(0);
  /** What is typed goes to all of them. */
  together = $state(false);
  #next = 1;

  readonly at = $derived(this.all.find((c) => c.key === this.key) ?? this.all[0]);

  open(place: TerminalPlace, title: string): Console {
    const c = new Console(this.#next++, place, title);
    this.all = [...this.all, c];
    this.choose(c);
    void c.open();
    return c;
  }

  /** Goes to the console of a device, and opens one if there is none. */
  device(source: string) {
    const found = this.all.find((c) => c.place.type === 'device' && c.place.source === source);
    if (found) this.choose(found);
    else this.open({ type: 'device', source }, workspace.sourceName(source));
  }

  choose(c: Console) {
    this.key = c.key;
  }

  close(c: Console) {
    const i = this.all.indexOf(c);
    c.dispose();
    this.all = this.all.filter((x) => x !== c);
    const next = this.all[Math.min(i, this.all.length - 1)];
    if (this.key === c.key && next) this.choose(next);
    if (this.all.length < 2) this.together = false;
  }
}

export const terminals = new Terminals();

onEvent('terminal', (e) => {
  const data = fromBase64(e.data);
  const c = terminals.all.find((x) => x.id === e.id);
  if (c) c.print(data);
  else if (terminals.all.some((x) => x.opening)) early.set(e.id, [...(early.get(e.id) ?? []), data]);
});
onEvent('terminalClosed', (e) => terminals.all.find((x) => x.id === e.id)?.ended(e.reason));

/** Keeps a host for the next time, without its password. */
export function rememberHost(h: KnownHost) {
  const others = prefs
    .get('hosts')
    .filter((o) => o.host !== h.host || o.port !== h.port || o.user !== h.user);
  prefs.set('hosts', [h, ...others].slice(0, 20));
}
