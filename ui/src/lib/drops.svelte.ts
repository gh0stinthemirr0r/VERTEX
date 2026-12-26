// Files that devices sent to the drop box, or fetched from it.

import type { Delivery } from './contract';
import { call, onEvent } from './rpc';

class Drops {
  /** The newest first. */
  all = $state.raw<Delivery[]>([]);

  constructor() {
    onEvent('dropbox', ({ delivery: d }) => this.#take([d]));
  }

  /** Asks for what went on before this window was here. */
  async look() {
    this.#take(await call('dropbox.deliveries', {}));
  }

  #take(news: Delivery[]) {
    const all = new Map(this.all.map((d) => [d.id, d]));
    for (const d of news) all.set(d.id, d);
    this.all = [...all.values()].sort((a, b) => b.id - a.id).slice(0, 200);
  }
}

export const drops = new Drops();
