// Every workspace, loaded when it is first opened.

import type { Component } from 'svelte';

export const views: Record<string, () => Promise<{ default: Component }>> = {
  overview: () => import('./overview/Overview.svelte'),
  policy: () => import('./policy/Policy.svelte'),
  trace: () => import('./trace/Trace.svelte'),
  audit: () => import('./audit/Audit.svelte'),
  change: () => import('./change/Change.svelte'),
  fleet: () => import('./fleet/Fleet.svelte'),
  network: () => import('./network/Network.svelte'),
  observe: () => import('./observe/Observe.svelte'),
  diagnose: () => import('./diagnose/Diagnose.svelte'),
  terminal: () => import('./terminal/Terminal.svelte'),
  toolkit: () => import('./toolkit/Toolkit.svelte'),
  cases: () => import('./cases/Cases.svelte'),
  connections: () => import('./connections/Connections.svelte'),
  settings: () => import('./settings/Settings.svelte'),
};
