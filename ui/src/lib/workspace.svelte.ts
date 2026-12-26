// What somebody is looking at: a source, one of its configurations, and a
// place in it. Every view asks its questions about that.

import type {
  AppInfo,
  LabStatus,
  On,
  Outline,
  ScopeInfo,
  Snapshot,
  Source,
  TargetRef,
  VaultStatus,
  WatchLine,
} from './contract';
import { call, onEvent, onLost, RpcFault } from './rpc';
import type { Values } from './router.svelte';
import { firewallsOf } from './through';
import { toast } from './toasts.svelte';

export const sameTarget = (a: TargetRef | null | undefined, b: TargetRef | null | undefined) =>
  JSON.stringify(a ?? null) === JSON.stringify(b ?? null);

const targetText = (t: TargetRef) =>
  t.type === 'scope' ? `scope:${t.name}` : `device:${t.serial}:${t.vsys}`;

/** With simulated and real devices side by side, names have to tell them apart. */
const LAB = ' (LAB)';
const mixed = (all: Source[]) => all.some((s) => s.lab) && all.some((s) => !s.lab);
const named = (all: Source[]) =>
  mixed(all) ? all.map((s) => (s.lab ? { ...s, name: s.name + LAB } : s)) : all;

const known = (outline: Outline, t: TargetRef) =>
  t.type === 'scope'
    ? outline.scopes.some((s) => s.name === t.name)
    : outline.devices.some((d) => d.serial === t.serial);

function readTarget(text: string | undefined): TargetRef | null {
  const [type, ...rest] = (text ?? '').split(':');
  if (type === 'scope') return { type, name: rest.join(':') };
  if (type === 'device') return { type, serial: rest[0] ?? '', vsys: rest.slice(1).join(':') };
  return null;
}

class Workspace {
  /** Whether everything needed to draw the window is there. */
  ready = $state(false);
  problem = $state.raw<RpcFault>();
  info = $state.raw<AppInfo>();
  sources = $state.raw<Source[]>([]);
  vault = $state.raw<VaultStatus>();
  lab = $state.raw<LabStatus>();
  watched = $state.raw<WatchLine[]>([]);

  sourceId = $state<string | null>(null);
  /** The newest configuration when empty. */
  snapshot = $state<number | null>(null);
  target = $state.raw<TargetRef | null>(null);
  outline = $state.raw<Outline>();
  outlineProblem = $state.raw<RpcFault>();
  /** The configuration of the source is being read from the device. */
  reading = $state(false);
  #turn = 0;

  source = $derived(this.sources.find((s) => s.id === this.sourceId));

  /** What questions are about, or nothing while there is no configuration. */
  on = $derived.by<On | null>(() => {
    const snapshot = this.snapshot ?? this.source?.snapshot?.id;
    if (!this.sourceId || snapshot === undefined || !this.target) return null;
    return { source: this.sourceId, snapshot, target: this.target };
  });

  /** The part of a configuration that is open, where there is more than one. */
  part = $derived.by(() => {
    const t = this.target;
    if (!t || !this.outline) return '';
    return this.outline.kind === 'firewall' && this.outline.places.length < 2 ? '' : this.nameOf(t);
  });

  /** What is open, by a name that still says something in a file or a case. */
  place = $derived.by(() => {
    if (this.outline?.kind !== 'firewall') return this.part;
    const firewall = this.source ? this.plainName(this.source) : '';
    return this.target ? [firewall, this.part].filter(Boolean).join(' ') : '';
  });

  /** The scope whose rules are open, if it is one. */
  scope = $derived.by<ScopeInfo | undefined>(() =>
    this.outline?.scopes.find((s) => sameTarget(s.target, this.target)),
  );

  /** Simulated and real ones are there at the same time. */
  mixed = $derived(mixed(this.sources));

  /** The open configuration is a simulated one. */
  isLab = $derived(this.source?.lab ?? false);

  /** Devices that can be asked something, rather than files. */
  devices = $derived(this.sources.filter((s) => s.kind !== 'file'));
  firewalls = $derived(this.sources.filter((s) => s.kind === 'firewall'));

  /** The connected device the open configuration came from. */
  live = $derived(this.source && this.source.kind !== 'file' ? this.source : undefined);

  nameOf(t: TargetRef): string {
    if (t.type === 'device') {
      const device = this.outline?.devices.find((d) => d.serial === t.serial);
      const name = device?.name || t.serial;
      return (device?.systems.length ?? 0) > 1 ? `${name} ${t.vsys}` : name;
    }
    return this.outline?.scopes.find((s) => s.name === t.name)?.label ?? t.name;
  }

  /** Whether there is such a device or file. It may be newer than the list. */
  async has(id: string): Promise<boolean> {
    const there = () => this.sources.some((s) => s.id === id);
    if (!there()) await this.reload();
    return there();
  }

  sourceName(id: string): string {
    return this.sources.find((s) => s.id === id)?.name ?? id;
  }

  /** The device an answer is about, by the name everything else calls it. */
  called = (x: { source: string; name: string }) =>
    this.sources.find((s) => s.id === x.source)?.name ?? x.name;

  /** Its name alone, for where the mark of the lab stands next to it. */
  plainName = (s: Source) => (s.lab && s.name.endsWith(LAB) ? s.name.slice(0, -LAB.length) : s.name);

  /** Whether all of these are simulated. */
  fromLab = (...ids: (string | null | undefined)[]) =>
    ids.length > 0 && ids.every((id) => this.sources.find((s) => s.id === id)?.lab);

  async start() {
    try {
      const [info, vault, lab, kept] = await Promise.all([
        call('app.info'),
        call('vault.status'),
        call('lab.status'),
        call('app.preference', 'context'),
        this.reload(),
      ]);
      this.info = info;
      this.vault = vault;
      this.lab = lab;
      onEvent('sources', () => void this.reload());
      onEvent('vault', (e) => (this.vault = e.status));
      onEvent('alerts', () => void this.reloadWatched());
      onLost(() => void this.recover());
      if (kept.value && !this.sourceId) this.#restore(JSON.parse(kept.value) as Record<string, string>);
      this.ready = true;
    } catch (e) {
      this.problem = RpcFault.from(e);
    }
  }

  async recover() {
    try {
      await Promise.all([this.reload(), this.reloadWatched()]);
      this.vault = await call('vault.status');
      this.lab = await call('lab.status');
      this.problem = undefined;
    } catch (e) {
      this.problem = RpcFault.from(e);
    }
  }

  async reload() {
    const newest = () => this.source?.snapshot?.id;
    const before = newest();
    this.sources = named(await call('sources.list'));
    if (this.sourceId && !this.source) {
      this.sourceId = null;
      this.outline = undefined;
    } else if (this.sourceId && this.snapshot === null && before !== undefined && newest() !== before) {
      // Somebody committed, or read the configuration again.
      void this.#read(this.target);
    }
    // With a device, its alerts go as well.
    const ids = (all: string[]) => all.sort().join();
    const watched = ids(this.sources.filter((s) => s.watched).map((s) => s.id));
    if (watched !== ids(this.watched.map((w) => w.source))) await this.reloadWatched();
  }

  async reloadWatched() {
    this.watched = await call('observe.all');
  }

  #restore(kept: Record<string, string>) {
    if (this.sources.some((s) => s.id === kept.s && s.snapshot)) this.follow(kept);
  }

  /** Where to ask about what a firewall said: here if it is part of what is open, in its own place if not. */
  around(firewall: string | undefined, vsys = 'vsys1'): On | null {
    const s = this.sources.find((x) => x.id === firewall);
    if (!s || s.id === this.sourceId) return this.on;
    const open = s.parent === this.sourceId ? firewallsOf(this.outline, this.target) : [];
    if (open.some((f) => f.serial === s.serial)) return this.on;
    // One that belongs to no device group has only its own configuration.
    return s.parent && s.serial && s.groups.length
      ? { source: s.parent, target: { type: 'device', serial: s.serial, vsys } }
      : { source: s.id };
  }

  /** The values that lead back to exactly this place or another one, for links that are kept. */
  link(on: On | null = this.on): Values {
    return on ? { s: on.source, n: on.snapshot, t: on.target ? targetText(on.target) : null } : {};
  }

  /** Opens the place a kept link names, and takes it out of the values. */
  follow(values: Record<string, string>) {
    const { s, n, t } = values;
    delete values.s;
    delete values.n;
    delete values.t;
    if (!s) return;
    const newest = this.sources.find((x) => x.id === s)?.snapshot?.id;
    const snapshot = n && Number(n) !== newest ? Number(n) : null;
    const target = readTarget(t);
    if (s === this.sourceId && snapshot === this.snapshot) {
      if (!target || sameTarget(target, this.target)) return;
      if (this.outline && known(this.outline, target)) {
        this.aim(target);
        return;
      }
    }
    void this.open(s, { snapshot, target });
  }

  /** Opens a source. A device without a stored configuration is asked for it. */
  async open(source: string, more: { snapshot?: number | null; target?: TargetRef | null } = {}) {
    if (!this.sources.some((s) => s.id === source)) {
      // An old link may lead nowhere.
      const before = this.#turn;
      const there = await this.has(source);
      if (this.#turn !== before) return;
      if (!there) {
        toast.note('The device or file this was about is not here any more');
        return;
      }
    }
    const turn = ++this.#turn;
    this.sourceId = source;
    this.snapshot = more.snapshot ?? null;
    this.target = more.target ?? null;
    this.outline = undefined;
    this.outlineProblem = undefined;
    if (!this.source?.snapshot && this.source?.kind !== 'file') {
      await this.fetch();
      if (turn !== this.#turn) return;
    }
    await this.#read(this.target);
  }

  /** Moves to another place in the same configuration. */
  aim = (target: TargetRef) => {
    this.target = target;
    this.#keep();
  };

  async #read(target: TargetRef | null) {
    const turn = this.#turn;
    const snapshot = this.snapshot ?? this.source?.snapshot?.id;
    if (!this.sourceId || snapshot === undefined) return;
    try {
      const outline = await call('policy.outline', { source: this.sourceId, snapshot });
      if (turn !== this.#turn) return;
      this.outline = outline;
      this.outlineProblem = undefined;
      this.target = target && known(outline, target) ? target : outline.first;
      this.#keep();
    } catch (e) {
      if (turn === this.#turn) this.outlineProblem = RpcFault.from(e);
    }
  }

  #keep() {
    const kept = this.link();
    if (this.snapshot === null) delete kept.n;
    const value = JSON.stringify(Object.fromEntries(Object.entries(kept).map(([k, v]) => [k, String(v)])));
    void call('app.setPreference', { name: 'context', value }).catch(() => undefined);
  }

  /** Reads the configuration from the device. */
  fetch = async (): Promise<Snapshot | undefined> => {
    const id = this.sourceId;
    if (!id) return undefined;
    this.reading = true;
    this.outlineProblem = undefined;
    try {
      const { snapshot, new: changed } = await call('config.fetch', id);
      if (this.outline)
        toast.note(changed ? 'There is a new configuration' : 'The configuration has not changed');
      await this.reload();
      return snapshot;
    } catch (e) {
      const fault = RpcFault.from(e);
      if (this.outline) toast.fault(fault);
      else this.outlineProblem = fault;
      return undefined;
    } finally {
      this.reading = false;
    }
  };

  /** Watched devices that cannot be asked, or have not said a word yet. */
  unheard = $derived(this.watched.filter((w) => w.held || !w.heard));

  /**
   * What it means when no alert holds. Silence is only good news from devices
   * that answer.
   */
  calm = $derived.by((): { well: boolean; text: string } => {
    const all = this.watched.length;
    if (!all) return { well: false, text: 'No device is being watched.' };
    const some = (n: number) =>
      n < all
        ? `${n} of ${all} watched devices`
        : all > 1
          ? `The ${all} watched devices`
          : 'The watched device';
    const held = this.watched.filter((w) => w.held);
    if (held.length)
      return { well: false, text: `${some(held.length)} cannot be read: ${held[0]?.held?.message}.` };
    const silent = this.unheard.length;
    if (silent)
      return { well: false, text: `${some(silent)} ${silent === 1 ? 'has' : 'have'} not answered yet.` };
    const partly = this.watched.filter((w) => w.missing);
    const who =
      partly.length > 1 ? `${partly.length} of them do` : partly[0] ? `${this.called(partly[0])} does` : '';
    return {
      well: true,
      text: `No watched device shows a known problem.${who && ` ${who} not answer every question.`}`,
    };
  });

  /** Every alert that holds now, the worst first. */
  alerts = $derived.by(() => {
    const rank = { critical: 0, warning: 1, notice: 2 };
    return this.watched
      .flatMap((w) => w.alerts.map((alert) => ({ source: w.source, name: this.called(w), alert })))
      .sort((a, b) => rank[a.alert.severity] - rank[b.alert.severity] || b.alert.since - a.alert.since);
  });
}

export const workspace = new Workspace();
