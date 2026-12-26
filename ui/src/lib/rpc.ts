// Requests to the application, checked against the generated contract.

import type { Api, AppEvent, Nothing } from './contract';
import { listen, RpcFault, send } from './platform';

export { RpcFault } from './platform';

export type Method = keyof Api;
export type Params<M extends Method> = Api[M]['params'];
export type Answer<M extends Method> = Api[M]['result'];
export type Item<M extends Method> = Api[M] extends { item: infer I } ? I : never;

export interface Progress {
  done: number;
  total: number | null;
  note: string;
}

export interface Options<M extends Method> {
  signal?: AbortSignal;
  /** Parts of the answer, as they come in. */
  onItem?: (item: Item<M>) => void;
  onProgress?: (p: Progress) => void;
}

type Listener = { onItem?: (item: never) => void; onProgress?: (p: Progress) => void };

const waiting = new Map<string, Listener>();
const heard = new Map<AppEvent['type'] | 'lost', Set<(e: never) => void>>();
let counter = 0;
const session = Math.random().toString(36).slice(2, 8);

/** Sends one request. Requests that take nothing need no second argument. */
export async function call<M extends Method>(
  method: M,
  ...[params, options]: Nothing extends Params<M>
    ? [params?: Params<M>, options?: Options<M>]
    : [params: Params<M>, options?: Options<M>]
): Promise<Answer<M>> {
  const id = `${session}-${++counter}`;
  const { signal } = options ?? {};
  if (signal?.aborted) throw cancelled();
  if (options?.onItem || options?.onProgress) waiting.set(id, options as Listener);
  const stop = () => void send('app.cancel', id, `${id}-stop`).catch(() => undefined);
  signal?.addEventListener('abort', stop, { once: true });
  try {
    const answer = (await send(method, params === undefined ? {} : params, id)) as Answer<M>;
    if (signal?.aborted) throw cancelled();
    return answer;
  } finally {
    signal?.removeEventListener('abort', stop);
    waiting.delete(id);
  }
}

const cancelled = () =>
  new RpcFault({ kind: 'cancelled', message: 'Cancelled', fingerprint: null, certificate: null });

type EventOf<T extends AppEvent['type']> = Extract<AppEvent, { type: T }>;

/** Calls `fn` whenever something of this kind happens. Returns how to stop. */
export function onEvent<T extends AppEvent['type']>(type: T, fn: (e: EventOf<T>) => void): () => void {
  return add(type, fn as (e: never) => void);
}

/** Calls `fn` when events may have been missed, so that things have to be read again. */
export function onLost(fn: () => void): () => void {
  return add('lost', fn);
}

function add(type: AppEvent['type'] | 'lost', fn: (e: never) => void): () => void {
  const all = heard.get(type) ?? new Set();
  heard.set(type, all.add(fn));
  return () => void all.delete(fn);
}

export function startListening(): void {
  void listen(
    (e) => {
      if (e.type === 'progress') waiting.get(e.call)?.onProgress?.(e);
      else if (e.type === 'item') waiting.get(e.call)?.onItem?.(e.item as never);
      else for (const fn of heard.get(e.type) ?? []) fn(e as never);
    },
    () => {
      for (const fn of heard.get('lost') ?? []) fn(undefined as never);
    },
  );
}
