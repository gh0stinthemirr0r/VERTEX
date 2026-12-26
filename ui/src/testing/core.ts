// Stands in for the application behind the interface, for tests of components.
// A test says what each request is answered with, and sees what was asked.

import { vi } from 'vitest';
import type { AppEvent } from '$lib/contract';

// The real one, because the module itself is replaced in tests.
const { RpcFault } = await vi.importActual<typeof import('$lib/platform')>('$lib/platform');

type Answer = (params: never) => unknown;

const answers = new Map<string, Answer>();

export const core = {
  /** Every request so far, without those that only cancel others. */
  asked: [] as { method: string; params: unknown }[],

  answer(all: Record<string, Answer | object | string | number | null>) {
    for (const [method, a] of Object.entries(all)) {
      answers.set(method, typeof a === 'function' ? (a as Answer) : () => a);
    }
  },

  of: (method: string) => core.asked.filter((a) => a.method === method).map((a) => a.params),

  reset() {
    answers.clear();
    core.asked.length = 0;
  },

  /** Tells the interface something, as the application does on its own. */
  tell: (() => undefined) as (e: AppEvent) => void,

  /** Takes the place of `listen` in `$lib/platform`. */
  async listen(heard: (e: AppEvent) => void) {
    core.tell = heard;
  },

  /** Takes the place of `send` in `$lib/platform`. */
  async send(method: string, params: unknown): Promise<unknown> {
    if (method === 'app.cancel') return {};
    // As it travels to the application.
    core.asked.push({ method, params: JSON.parse(JSON.stringify(params)) as unknown });
    const a = answers.get(method);
    if (!a) throw fault(`No answer to ${method} in this test`);
    return a(params as never);
  },
};

export const fault = (message: string, kind = 'internal') =>
  new RpcFault({ kind, message, fingerprint: null, certificate: null } as ConstructorParameters<
    typeof RpcFault
  >[0]);
