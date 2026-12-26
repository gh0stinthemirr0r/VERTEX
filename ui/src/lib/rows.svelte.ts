// Rows of a table: all at hand, or fetched piece by piece while scrolling.

import { untrack } from 'svelte';
import type { Kind, Cell, Document } from './contract';
import { compare, sentence } from './format';
import { call, RpcFault, type Answer, type Method, type Params } from './rpc';

export interface Rows<T> {
  readonly length: number;
  at(i: number): T | undefined;
  /** Tells which rows are on the screen. */
  want?(from: number, to: number): void;
}

export interface Column<T> {
  id: string;
  name: string;
  /** Pixels at the usual size. */
  width: number;
  /** Share of the space that is left. */
  grow?: number;
  end?: boolean;
  mono?: boolean;
  /** What is written in it, also when sorting and exporting. */
  text: (row: T) => string | number | null | undefined;
  /** What a file gets that somebody goes on working with, where the page rounds. The name has the unit. */
  exact?: { name?: string; text: (row: T) => string | number | null | undefined };
  sort?: (row: T) => string | number | boolean | null | undefined;
  hint?: string;
  /** Not shown until somebody asks for it. */
  hidden?: boolean;
}

export interface Sort {
  id: string;
  down: boolean;
}

/** Rows in the order somebody chose. */
export function inOrder<T>(rows: T[], columns: Column<T>[], sort: Sort | null | undefined): T[] {
  const by = sort && columns.find((c) => c.id === sort.id);
  if (!by) return rows;
  const value = by.sort ?? by.text;
  const keyed = rows.map((r) => [value(r), r] as const);
  keyed.sort((a, b) => compare(a[0], b[0]) * (sort.down ? -1 : 1));
  return keyed.map(([, r]) => r);
}

/** What a list is about, and what it was narrowed to. */
export const narrowed = (about: string, find: string, ...only: (string | false | undefined)[]) =>
  [about, ...only, find.trim() && `with ‘${find.trim()}’`].filter(Boolean).join(', ');

interface Extent {
  /** The file is for a program and not for reading, so nothing in it is rounded. */
  data?: boolean;
  /** Why these are not all rows there are. */
  missing?: string | false;
  /** The order they are in on the page. */
  sort?: Sort | null;
}

/** What a table shows, as a report. `simulated` when it comes from the lab, which every file has to say. */
export function asDocument<T>(
  title: string,
  subtitle: string,
  simulated: boolean,
  columns: Column<T>[],
  rows: T[],
  { data = false, missing = false, sort }: Extent = {},
): Document {
  const kind = (c: Column<T>): Kind => (c.mono ? 'code' : c.end ? 'number' : 'text');
  const name = (c: Column<T>) => (data && c.exact?.name) || c.name || sentence(c.id);
  const cell = (c: Column<T>, r: T): Cell => ({
    text: String(((data && c.exact) || c).text(r) ?? ''),
    tone: 'plain',
  });
  return {
    title,
    subtitle,
    made: '',
    note: '',
    simulated,
    blocks: [
      ...(missing
        ? [
            {
              type: 'callout',
              tone: 'warning',
              title: 'Not everything is listed',
              text: missing,
            } as const,
          ]
        : []),
      {
        type: 'table',
        table: {
          title: '',
          columns: columns.map((c) => ({ name: name(c), kind: kind(c) })),
          rows: inOrder(rows, columns, sort).map((r) => columns.map((c) => cell(c, r))),
        },
      },
    ],
  };
}

const PIECE = 200;

/** A long list that stays with the application. Only what is on the screen is fetched. */
export class Window<M extends Method, T> implements Rows<T> {
  length = $state(0);
  /** The latest answer, for everything besides the rows. */
  page = $state.raw<Answer<M>>();
  error = $state.raw<RpcFault>();
  loading = $state(false);
  #pieces = $state.raw(new Map<number, T[]>());
  #asked = new Set<number>();
  #turn = 0;
  #params: object | null = null;
  #again = $state(0);

  constructor(
    readonly method: M,
    readonly pick: (a: Answer<M>) => { total: number; rows: T[] },
  ) {}

  at = (i: number): T | undefined => this.#pieces.get(Math.floor(i / PIECE))?.[i % PIECE];

  want = (from: number, to: number) => {
    untrack(() => {
      for (let p = Math.floor(from / PIECE); p <= Math.floor(to / PIECE); p++) void this.#fetch(p);
    });
  };

  refresh = () => {
    this.#again++;
  };

  /** @internal */
  follow(params: object | null) {
    void this.#again;
    untrack(() => {
      this.#turn++;
      this.#asked.clear();
      this.#params = params;
      if (params) void this.#fetch(0, true);
      else {
        this.#pieces = new Map();
        this.length = 0;
        this.page = undefined;
        this.error = undefined;
      }
    });
  }

  #ask(piece: number, params: object) {
    // The type of the whole is known, that of the parts is not.
    const p = { ...params, offset: piece * PIECE, limit: PIECE } as unknown as Params<M>;
    return (call as unknown as (m: M, p: Params<M>) => Promise<Answer<M>>)(this.method, p);
  }

  async #fetch(piece: number, first = false) {
    const params = this.#params;
    if (!params || this.#asked.has(piece)) return;
    this.#asked.add(piece);
    const turn = this.#turn;
    this.loading = true;
    try {
      const answer = await this.#ask(piece, params);
      if (turn !== this.#turn) return;
      const { total, rows } = this.pick(answer);
      this.#pieces = new Map(first ? [] : this.#pieces).set(piece, rows);
      this.page = answer;
      this.length = total;
      this.error = undefined;
    } catch (e) {
      if (turn === this.#turn) this.error = RpcFault.from(e);
    } finally {
      if (turn === this.#turn) this.loading = false;
    }
  }

  /** Every row, for a file. With more parameters they are asked for anew. */
  all = async (more?: object): Promise<T[]> => {
    const params = this.#params;
    if (!params) return [];
    const pieces = Array.from({ length: Math.ceil(this.length / PIECE) }, (_, i) => i);
    const answers = await Promise.all(
      pieces.map((p) => (!more && this.#pieces.get(p)) || this.#ask(p, { ...params, ...more })),
    );
    return answers.flatMap((a) => (Array.isArray(a) ? (a as T[]) : this.pick(a as Answer<M>).rows));
  };
}

/** Rows of a request that takes `offset` and `limit`. */
export function windowed<M extends Method, T>(
  method: M,
  params: () => Omit<Params<M>, 'offset' | 'limit'> | null | undefined | false,
  pick: (a: Answer<M>) => { total: number; rows: T[] },
): Window<M, T> {
  const w = new Window<M, T>(method, pick);
  $effect(() => w.follow(params() || null));
  return w;
}
