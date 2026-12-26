// Short messages in a corner of the window.

import type { RpcFault } from './rpc';

export type ToastTone = 'good' | 'note' | 'warn' | 'bad';

export interface Toast {
  id: number;
  tone: ToastTone;
  text: string;
  detail?: string;
  action?: { name: string; run: () => void };
}

class Toasts {
  all = $state.raw<Toast[]>([]);
  #next = 0;

  show(tone: ToastTone, text: string, more: Pick<Toast, 'detail' | 'action'> = {}) {
    // Saying the same twice helps nobody.
    if (this.all.some((t) => t.text === text && t.detail === more.detail)) return;
    const id = ++this.#next;
    this.all = [...this.all.slice(-3), { id, tone, text, ...more }];
    const stay = tone === 'bad' || more.action ? 12_000 : 4500;
    setTimeout(() => this.drop(id), stay);
  }

  good = (text: string, more?: Pick<Toast, 'detail' | 'action'>) => this.show('good', text, more);
  note = (text: string, more?: Pick<Toast, 'detail' | 'action'>) => this.show('note', text, more);
  warn = (text: string, more?: Pick<Toast, 'detail' | 'action'>) => this.show('warn', text, more);
  bad = (text: string, more?: Pick<Toast, 'detail' | 'action'>) => this.show('bad', text, more);
  fault = (f: RpcFault) => this.show('bad', f.message);

  drop = (id: number) => {
    this.all = this.all.filter((t) => t.id !== id);
  };
}

export const toast = new Toasts();
