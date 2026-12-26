import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { startListening } from '$lib/rpc';

startListening();
mount(App, { target: document.getElementById('app') ?? document.body });

// For scripts that drive the interface while it is being worked on.
if (import.meta.env.DEV) {
  const [{ workspace }, { router }] = await Promise.all([
    import('./lib/workspace.svelte'),
    import('./lib/router.svelte'),
  ]);
  Object.assign(window, { vertex: { workspace, router } });
}
