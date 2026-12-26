// How the devices are, as far as somebody has asked. The answers stay while
// people move between workspaces.

import { untrack } from 'svelte';
import type { DeviceCheck, Grade } from './contract';
import { action } from './query.svelte';
import { onEvent } from './rpc';
import { workspace } from './workspace.svelte';

export interface Looked {
  check: DeviceCheck;
  at: number;
}

const order: Grade[] = ['bad', 'attention', 'unknown', 'good'];

class Fleet {
  looked = $state.raw<Record<string, Looked>>({});
  #check = action('fleet.check');

  busy = $derived(this.#check.busy);
  progress = $derived(this.#check.progress);
  stop = this.#check.stop;
  /** Those that could not be asked because the vault was locked. */
  #shut = new Set<string>();

  constructor() {
    onEvent('vault', (e) => {
      if (e.status.state === 'locked' || !this.#shut.size) return;
      const again = [...this.#shut];
      this.#shut.clear();
      void this.check(again);
    });
  }

  /** Examines devices. Each answer is there as soon as it is known. */
  check = async (sources: string[]) => {
    const running = this.#check.run(sources);
    const stop = $effect.root(() => {
      $effect(() => {
        const now = Date.now();
        const news = this.#check.items.map((check) => [check.source, { check, at: now }] as const);
        if (news.length) untrack(() => this.#keep(Object.fromEntries(news)));
      });
    });
    const all = await running;
    stop();
    if (all) this.#keep(Object.fromEntries(all.map((check) => [check.source, { check, at: Date.now() }])));
  };

  #keep(news: Record<string, Looked>) {
    const next = { ...this.looked };
    for (const [id, l] of Object.entries(news)) {
      if (next[id]?.check !== l.check) next[id] = l;
      if (l.check.problem && workspace.vault?.state === 'locked') this.#shut.add(id);
    }
    this.looked = next;
  }
}

export const fleet = new Fleet();

/** The most serious first. */
export const byGrade = <T extends { grade: Grade }>(all: T[]): T[] =>
  [...all].sort((a, b) => order.indexOf(a.grade) - order.indexOf(b.grade));

/** What a device did not tell although it answers. Nobody knows whether that is in order. */
export const unread = (check: DeviceCheck | undefined): string[] => Object.keys(check?.facts?.missing ?? {});

export const gradeRank = (g: Grade) => order.length - order.indexOf(g);
