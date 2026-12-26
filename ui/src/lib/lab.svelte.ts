// Starting the lab, from wherever somebody wants to try it.
import { action } from './query.svelte';
import { workspace } from './workspace.svelte';

/** Starts the lab and opens its Panorama, unless something else is open. */
export function practice() {
  const start = action('lab.start', { quiet: true });
  return {
    get busy() {
      return start.busy;
    },
    get error() {
      return start.error;
    },
    async run() {
      const status = await start.run({});
      if (!status) return;
      workspace.lab = status;
      await workspace.reload();
      const first = workspace.sources.find((s) => s.lab && s.kind === 'panorama');
      if (first && !workspace.sourceId) void workspace.open(first.id);
    },
  };
}
