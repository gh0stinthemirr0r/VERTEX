// The device a page is about: the one in its address, the one chosen last, or
// the one whose configuration is open.

import { untrack } from 'svelte';
import { router } from './router.svelte';
import { workspace } from './workspace.svelte';

class Device {
  #last = $state('');

  /** Panorama forwards nothing itself: the firewall of its open device group that does. */
  #here = $derived.by(() => {
    const live = workspace.live;
    if (live?.kind !== 'panorama') return live?.id;
    const target = workspace.target;
    if (target?.type === 'device')
      return workspace.firewalls.find((f) => f.parent === live.id && f.serial === target.serial)?.id;
    const scopes = workspace.outline?.scopes ?? [];
    const within = (name: string | null): boolean =>
      !!name && (name === target?.name || within(scopes.find((s) => s.name === name)?.parent ?? null));
    const below = workspace.firewalls.filter((f) => f.parent === live.id && f.groups.some(within));
    return (below.find((f) => f.role === 'active') ?? below[0])?.id;
  });

  id = $derived.by(() => {
    const known = (id: string | undefined) => !!id && workspace.devices.some((d) => d.id === id);
    const wanted = [router.values.source, this.#last, this.#here];
    return wanted.find(known) ?? workspace.firewalls[0]?.id ?? '';
  });
  /** The same, but never Panorama. */
  firewall = $derived(
    workspace.firewalls.some((f) => f.id === this.id) ? this.id : (workspace.firewalls[0]?.id ?? ''),
  );

  choose = (id: string | undefined) => {
    if (!id) return;
    this.#last = id;
    router.set({ source: id });
  };

  /** Remembers the device of an address for the pages after it. Called by pages. */
  follow() {
    $effect(() => {
      const id = router.values.source;
      if (id) untrack(() => (this.#last = id));
    });
  }
}

export const device = new Device();
