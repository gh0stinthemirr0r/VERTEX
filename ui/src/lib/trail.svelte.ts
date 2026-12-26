// What somebody has looked at on the way to an answer. It can be walked back,
// and kept as a case.

import { untrack } from 'svelte';
import type { Case, CaseItem, On } from './contract';
import { call } from './rpc';
import { href, type Values } from './router.svelte';
import { workspace } from './workspace.svelte';

export interface Step {
  kind: string;
  title: string;
  /** What it showed, in words. */
  text: string;
  path: string;
  values?: Values;
  /** The place it belongs to, if that is not the open one. */
  on?: On;
  /** Whether it was seen on a simulated device. Left out, the place tells. */
  lab?: boolean;
}

/** The sources a step leads to. */
function leadsTo(link: string): string[] {
  const v = new URLSearchParams(link.split('?')[1]);
  // Both sides of a comparison name a configuration and a place after the source.
  const of = ['s', 'source', 'device', 'before', 'after'].map((k) => v.get(k)?.split(':')[0]);
  // The source of a packet is an address, and one like fe80::1 starts almost the same.
  return of.filter((id): id is string => /^[cf][0-9a-f]{11,16}(\/|$)/.test(id ?? ''));
}

/** Whether what a step leads to is still there. */
export const stillThere = (i: CaseItem) =>
  leadsTo(i.link).every((id) => workspace.sources.some((s) => s.id === id));

class Trail {
  items = $state.raw<CaseItem[]>([]);
  #timer: ReturnType<typeof setTimeout> | undefined;

  async load() {
    const kept = await call('app.preference', 'trail').catch(() => undefined);
    if (kept?.value) this.items = JSON.parse(kept.value) as CaseItem[];
  }

  /** Notes a step. The same thing in the same place again takes over from the last time. */
  add = ({ kind, title, text, path, values, on, lab }: Step) => {
    // Views note what they show in effects, which must not run again for it.
    untrack(() => {
      const place = workspace.link(on);
      lab ??= on ? workspace.fromLab(on.source) : workspace.isLab;
      const link = href(path, { ...values, ...place });
      const here = (i: CaseItem) => {
        const v = new URLSearchParams(i.link.split('?')[1]);
        return Object.entries(place).every(([k, x]) => (v.get(k) ?? '') === String(x ?? ''));
      };
      const same = (i: CaseItem) => i.link === link || (i.kind === kind && i.title === title && here(i));
      const before = this.items.find(same);
      if (before && before === this.items.at(-1) && before.text === text && before.link === link) return;
      const item = { at: Date.now(), kind, title, text, note: before?.note ?? '', link, lab };
      this.items = [...this.items.filter((i) => !same(i)), item].slice(-60);
      this.#keep();
    });
  };

  remove = (item: CaseItem) => {
    this.items = this.items.filter((i) => i !== item);
    this.#keep();
  };

  note = (item: CaseItem, note: string) => {
    this.items = this.items.map((i) => (i === item ? { ...i, note } : i));
    this.#keep();
  };

  clear = () => {
    this.items = [];
    this.#keep();
  };

  /** Drops steps through a lab that is gone. */
  prune() {
    const running = workspace.sources.some((s) => s.lab);
    const left = this.items.filter((i) => !i.lab || (running && stillThere(i)));
    if (left.length === this.items.length) return;
    this.items = left;
    this.#keep();
  }

  /** Keeps the steps, in a new case or added to one there is. */
  async save(into: Case): Promise<Case> {
    const { items } = this;
    const saved = into.id
      ? await call('cases.add', { case: into.id, items })
      : await call('cases.save', { ...into, items });
    this.items = [];
    this.#keep();
    return saved;
  }

  #keep() {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      const value = JSON.stringify(this.items);
      void call('app.setPreference', { name: 'trail', value }).catch(() => undefined);
    }, 500);
  }
}

export const trail = new Trail();
