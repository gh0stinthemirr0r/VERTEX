// Answers that follow what is on the screen, and steps somebody takes.

import { untrack } from 'svelte';
import {
  call,
  onEvent,
  RpcFault,
  type Answer,
  type Item,
  type Method,
  type Params,
  type Progress,
} from './rpc';
import { toast } from './toasts.svelte';

/** Grows whenever the vault opens, so that what was refused is asked again. */
let opened = $state(0);
onEvent('vault', (e) => {
  if (e.status.state !== 'locked') opened++;
});

const remembered = new Map<string, unknown>();

function remember(key: string, value: unknown) {
  remembered.delete(key);
  remembered.set(key, value);
  if (remembered.size > 80) remembered.delete(remembered.keys().next().value ?? '');
}

/** The answer to a request, asked again whenever the request changes. */
export class Query<M extends Method> {
  data = $state.raw<Answer<M>>();
  error = $state.raw<RpcFault>();
  loading = $state(false);
  progress = $state.raw<Progress>();
  /** Parts that came in so far. */
  items = $state.raw<Item<M>[]>([]);
  #again = $state(0);
  #running?: AbortController;
  readonly #method: M;

  constructor(method: M) {
    this.#method = method;
  }

  /** Asks once more. */
  refresh = () => {
    this.#again++;
  };

  /** @internal */
  follow(params: Params<M> | null | undefined | false) {
    void this.#again;
    untrack(() => {
      if (params === null || params === undefined || params === false) {
        this.data = undefined;
        this.error = undefined;
        this.loading = false;
      } else {
        void this.#ask(params as Params<M>);
      }
    });
  }

  /** @internal */
  stop() {
    this.#running?.abort();
  }

  async #ask(params: Params<M>) {
    const mine = new AbortController();
    this.#running = mine;
    const key = `${this.#method} ${JSON.stringify(params)}`;
    if (remembered.has(key)) this.data = remembered.get(key) as Answer<M>;
    this.loading = true;
    this.progress = undefined;
    const items: Item<M>[] = [];
    const listeners = {
      signal: mine.signal,
      onItem: (i: Item<M>) => {
        items.push(i);
        this.items = [...items];
      },
      onProgress: (p: Progress) => (this.progress = p),
    };
    try {
      // The parameters are always given here, which the type cannot see.
      const answer = await (call as unknown as Loose<M>)(this.#method, params, listeners);
      if (mine.signal.aborted) return;
      remember(key, answer);
      this.data = answer;
      this.error = undefined;
      this.loading = false;
    } catch (e) {
      if (mine.signal.aborted) return;
      this.data = undefined;
      this.error = RpcFault.from(e);
      this.loading = false;
    }
  }
}

type Loose<M extends Method> = (method: M, params: Params<M>, options: object) => Promise<Answer<M>>;

/** Asks `method` for as long as a component is shown. Nothing is asked while `params` gives nothing. */
export function query<M extends Method>(
  method: M,
  params: () => Params<M> | null | undefined | false,
): Query<M> {
  const q = new Query(method);
  $effect(() => {
    q.follow(params());
    return () => q.stop();
  });
  $effect(() => {
    void opened;
    untrack(() => {
      if (q.error?.kind === 'locked') q.refresh();
    });
  });
  return q;
}

/** Something that is done when somebody asks for it. */
export class Action<M extends Method> {
  busy = $state(false);
  error = $state.raw<RpcFault>();
  result = $state.raw<Answer<M>>();
  progress = $state.raw<Progress>();
  items = $state.raw<Item<M>[]>([]);
  #running?: AbortController;
  readonly #method: M;
  readonly #quiet: boolean;

  constructor(method: M, quiet: boolean) {
    this.#method = method;
    this.#quiet = quiet;
  }

  /** Returns nothing when it failed or was stopped. */
  run = async (params: Params<M>): Promise<Answer<M> | undefined> => {
    this.#running?.abort();
    const mine = new AbortController();
    this.#running = mine;
    this.busy = true;
    this.error = undefined;
    this.progress = undefined;
    this.items = [];
    const items: Item<M>[] = [];
    try {
      const answer = await (call as unknown as Loose<M>)(this.#method, params, {
        signal: mine.signal,
        onItem: (i: Item<M>) => {
          items.push(i);
          if (!mine.signal.aborted) this.items = [...items];
        },
        onProgress: (p: Progress) => (this.progress = p),
      });
      if (this.#running !== mine) return undefined;
      this.result = answer;
      return answer;
    } catch (e) {
      const fault = RpcFault.from(e);
      if (this.#running === mine && fault.kind !== 'cancelled') {
        this.error = fault;
        if (!this.#quiet) toast.fault(fault);
      }
      return undefined;
    } finally {
      if (this.#running === mine) this.busy = false;
    }
  };

  stop = () => {
    this.#running?.abort();
    this.busy = false;
  };

  clear = () => {
    this.stop();
    this.error = undefined;
    this.result = undefined;
    this.items = [];
  };
}

/** `quiet` leaves showing the error to whoever asks. Otherwise it is said in a corner of the window. */
export function action<M extends Method>(method: M, options?: { quiet?: boolean }): Action<M> {
  return new Action(method, options?.quiet ?? false);
}

/** One request without a place on the screen of its own. Failures are said in a corner. */
export async function attempt<M extends Method>(
  method: M,
  params: Params<M>,
): Promise<Answer<M> | undefined> {
  return new Action(method, false).run(params);
}
