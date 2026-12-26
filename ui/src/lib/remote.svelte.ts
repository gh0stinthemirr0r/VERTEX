// Files on another machine. The connection stays while something else is looked at.

import type { FileStep, RemoteFile, TerminalPlace } from './contract';
import { action } from './query.svelte';
import { call, RpcFault } from './rpc';
import { rememberHost } from './terminals.svelte';

class Remote {
  id = $state('');
  title = $state('');
  place = $state.raw<TerminalPlace>();
  opening = $state(false);
  fault = $state.raw<RpcFault>();
  folder = $state('/');
  files = $state.raw<RemoteFile[]>([]);
  readonly #step = action('remote.step');

  get busy() {
    return this.#step.busy;
  }
  get progress() {
    return this.#step.progress;
  }
  stop = () => this.#step.stop();

  async open(place: TerminalPlace, title: string) {
    this.close();
    this.place = place;
    this.title = title;
    this.opening = true;
    try {
      const { id, home } = await call('remote.open', place);
      this.id = id;
      if (place.type === 'host') {
        const { host, port, user, known, oldAlgorithms } = place;
        rememberHost({ host, port, user, known: known ?? '', oldAlgorithms });
        this.place = { ...place, proof: { type: 'password', password: '' } };
      }
      await this.go(home);
    } catch (e) {
      this.fault = RpcFault.from(e);
    } finally {
      this.opening = false;
    }
  }

  close() {
    if (this.id) void call('remote.close', this.id).catch(() => undefined);
    this.id = '';
    this.fault = undefined;
    this.files = [];
    this.folder = '/';
  }

  path = (name: string) => `${this.folder === '/' ? '' : this.folder}/${name}`;

  async go(folder: string) {
    if (await this.do({ type: 'list', folder })) this.folder = folder;
  }

  /** Does something and shows the folder afterwards. Says where a fetched file went. */
  async do(step: FileStep): Promise<{ saved: string | null } | undefined> {
    const now = await this.#step.run({ id: this.id, step });
    if (!now) return undefined;
    this.files = now.files;
    return { saved: now.saved };
  }
}

export const remote = new Remote();
