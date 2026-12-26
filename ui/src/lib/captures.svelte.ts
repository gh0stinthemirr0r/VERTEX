// Packet captures that are open. They stay open while somebody looks elsewhere.

import type { CaptureStage, FileIn, OpenCapture } from './contract';
import { attempt } from './query.svelte';

export type Kept = OpenCapture & {
  /** Where in the firewall it was made, as far as its name tells. */
  stage: CaptureStage | '';
};

export const stageName: Record<CaptureStage, string> = {
  receive: 'Received',
  firewall: 'In the firewall',
  transmit: 'Sent',
  drop: 'Dropped',
};

const hints: [CaptureStage, RegExp][] = [
  ['receive', /(^|[^a-z])(rx|rcv|rec|recv|receive)/i],
  ['firewall', /(^|[^a-z])(fw|firewall)\.?p?cap|(^|[^a-z])(fw|firewall)$/i],
  ['transmit', /(^|[^a-z])(tx|trans|transmit)/i],
  ['drop', /(^|[^a-z])(drop|drp)/i],
];

export function stageOf(name: string): CaptureStage | '' {
  // The name of the device in front must not decide, as in "hq-fw-a rx.pcap".
  const file = name.slice(name.lastIndexOf(' ') + 1);
  return hints.find(([, is]) => is.test(file))?.[0] ?? '';
}

class Captures {
  open = $state.raw<Kept[]>([]);
  /** The one on the screen. */
  at = $state('');
  busy = $state(false);

  current = $derived(this.open.find((c) => c.id === this.at) ?? this.open[0]);
  staged = $derived(this.open.filter((c): c is Kept & { stage: CaptureStage } => c.stage !== ''));

  add = async (files: FileIn[]) => {
    await this.#all(files.map((f) => () => attempt('captures.open', f)));
  };

  fetch = async (source: string, names: string[]) => {
    await this.#all(names.map((name) => () => attempt('captures.fetch', { source, name })));
  };

  close = (id: string) => {
    this.open = this.open.filter((c) => c.id !== id);
    void attempt('captures.close', id);
  };

  setStage = (id: string, stage: CaptureStage | '') => {
    this.open = this.open.map((c) => (c.id === id ? { ...c, stage } : c));
  };

  async #all(work: (() => Promise<OpenCapture | undefined>)[]) {
    this.busy = true;
    try {
      const got = await Promise.all(work.map((w) => w()));
      const fresh = got.filter((c) => c !== undefined).map((c) => ({ ...c, stage: stageOf(c.name) }));
      this.open = [...this.open, ...fresh];
      if (fresh[0]) this.at = fresh[0].id;
    } finally {
      this.busy = false;
    }
  }
}

export const captures = new Captures();
