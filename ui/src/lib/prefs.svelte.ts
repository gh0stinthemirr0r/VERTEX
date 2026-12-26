// How somebody likes the window. Kept by the application, with a copy in the
// browser so that the right colours are there from the first moment.

import { call } from './rpc';

export type Theme = 'dark' | 'light' | 'system';

/** A machine somebody had a console or files of. */
export interface KnownHost {
  host: string;
  port: number;
  user: string;
  /** The key that was accepted. */
  known: string;
  oldAlgorithms: boolean;
}

interface Stored {
  theme: Theme;
  /** 1 is the usual size. */
  scale: number;
  dense: boolean;
  narrowRail: boolean;
  inspectorWidth: number;
  /** Widths and hidden columns, by the name of the table. */
  tables: Record<string, { widths?: Record<string, number>; hidden?: string[] }>;
  /** Tips that were closed. */
  known: string[];
  hosts: KnownHost[];
}

const usual: Stored = {
  theme: 'dark',
  scale: 1,
  dense: false,
  narrowRail: false,
  inspectorWidth: 400,
  tables: {},
  known: [],
  hosts: [],
};

const mirror = 'vertex-window';

class Prefs {
  #all = $state<Stored>({ ...usual, ...this.#mirrored() });
  #timer: ReturnType<typeof setTimeout> | undefined;

  #mirrored(): Partial<Stored> {
    try {
      return JSON.parse(localStorage.getItem(mirror) ?? '{}') as Partial<Stored>;
    } catch {
      return {};
    }
  }

  async load() {
    this.apply();
    matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => this.apply());
    const kept = await call('app.preference', 'window').catch(() => undefined);
    if (kept?.value) this.#all = { ...usual, ...(JSON.parse(kept.value) as Partial<Stored>) };
    this.apply();
  }

  get<K extends keyof Stored>(name: K): Stored[K] {
    return this.#all[name];
  }

  set<K extends keyof Stored>(name: K, value: Stored[K]) {
    this.#all[name] = value;
    this.apply();
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      const all = JSON.stringify(this.#all);
      localStorage.setItem(mirror, all);
      void call('app.setPreference', { name: 'window', value: all }).catch(() => undefined);
    }, 300);
  }

  get dark(): boolean {
    const t = this.#all.theme;
    return t === 'dark' || (t === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);
  }

  apply() {
    const html = document.documentElement;
    html.dataset.theme = this.dark ? 'dark' : 'light';
    html.style.setProperty('--scale', String(this.#all.scale));
  }

  /** Whether a tip was closed for good. */
  knows(tip: string): boolean {
    return this.#all.known.includes(tip);
  }

  learn(tip: string) {
    if (!this.knows(tip)) this.set('known', [...this.#all.known, tip]);
  }
}

/** How large everything can be. */
export const scales = [0.9, 1, 1.1, 1.25, 1.5];

export const prefs = new Prefs();
