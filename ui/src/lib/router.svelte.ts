// Where in the application somebody is, kept in the address so that every
// view can be linked to and the back button works.

export type Values = Record<string, string | number | boolean | null | undefined>;

export function href(path: string, values: Values = {}): string {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(values)) {
    if (v !== null && v !== undefined && v !== '' && v !== false) q.set(k, v === true ? '1' : String(v));
  }
  const text = q.toString();
  return `#/${path}${text ? `?${text}` : ''}`;
}

/** Gets the page of a place ready, and returns what puts it on the screen. */
export type Prepare = (place: string) => Promise<() => void>;

function decoded(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

class Router {
  path = $state.raw<string[]>([]);
  values = $state.raw<Record<string, string>>({});
  /** Grows with every move, for views that have to start afresh. */
  moves = $state(0);
  #before: ((values: Record<string, string>) => void) | undefined;
  #prepare: Prepare | undefined;
  /** The place whose page is on the screen. */
  #shown: string | undefined;
  /** Another page is on its way there. */
  #leaving = false;
  #turn = 0;

  start(before: (values: Record<string, string>) => void, prepare?: Prepare) {
    this.#before = before;
    this.#prepare = prepare;
    addEventListener('hashchange', () => void this.#read());
    void this.#read();
  }

  /**
   * Goes where the address points. A page that has to be loaded first appears
   * together with its values. Until then the old one keeps what it has, or it
   * would take the values of the next page for its own.
   */
  async #read() {
    const turn = ++this.#turn;
    const [path = '', query = ''] = location.hash.replace(/^#\/?/, '').split('?');
    const parts = path.split('/').filter(Boolean).map(decoded);
    const values = Object.fromEntries(new URLSearchParams(query));
    const place = parts[0] ?? 'overview';
    const take = () => {
      this.#leaving = false;
      this.#before?.(values);
      this.path = parts;
      this.values = values;
      this.moves++;
    };
    if (!this.#prepare || place === this.#shown) {
      this.#shown = place;
      take();
      return;
    }
    const first = this.#shown === undefined;
    if (first) take();
    else this.#leaving = true;
    const show = await this.#prepare(place);
    if (turn !== this.#turn) return;
    this.#shown = place;
    if (!first) take();
    show();
  }

  /** Loads the page once more, after that has failed. */
  again = () => {
    this.#shown = undefined;
    void this.#read();
  };

  get place(): string {
    return this.path[0] ?? 'overview';
  }

  /** The part after the workspace, such as a tab. */
  get part(): string {
    return this.path[1] ?? '';
  }

  go = (path: string, values: Values = {}) => {
    location.hash = href(path, values);
  };

  /** Changes a value of the address without a new entry in the history. */
  set = (changed: Values) => {
    // The page that asks for it is about to go.
    if (this.#leaving) return;
    const next = href(this.path.map(encodeURIComponent).join('/'), { ...this.values, ...changed });
    if (next === location.hash) return;
    history.replaceState(null, '', next);
    this.values = Object.fromEntries(new URLSearchParams(next.split('?')[1] ?? ''));
  };
}

export const router = new Router();
