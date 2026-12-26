import { cleanup } from '@testing-library/svelte';
import { afterEach, vi } from 'vitest';
import { startListening } from '$lib/rpc';
import { toast } from '$lib/toasts.svelte';
import { core } from './core';

// Requests go to `core`, which answers what the test told it. There is no
// window that could close.
vi.mock('$lib/platform', async (original) => {
  const { listen, send } = (await import('./core')).core;
  const onClosing = () => () => undefined;
  return { ...(await original<typeof import('$lib/platform')>()), listen, send, onClosing };
});
startListening();

// Browsers have these, the document of the tests does not.
HTMLElement.prototype.showPopover ??= () => undefined;
HTMLElement.prototype.hidePopover ??= () => undefined;

afterEach(() => {
  cleanup();
  core.reset();
  toast.all = [];
  vi.restoreAllMocks();
});
