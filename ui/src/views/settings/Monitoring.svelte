<script lang="ts">
  // How often watched devices are read, and how long everything is kept.
  import type { Settings } from '$lib/contract';
  import { plural } from '$lib/format';
  import { action, query } from '$lib/query.svelte';
  import { href } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Line from './Line.svelte';

  const settings = query('app.settings', () => ({}));
  const save = action('app.setSettings');
  const now = $derived(save.result ?? settings.data);

  function set(change: Partial<Settings>) {
    if (now) void save.run({ ...now, ...change });
  }

  const rates = [5, 10, 15, 30, 60, 120, 300];
  const days = [7, 14, 30, 60, 90, 180, 365, 730];
  /** The usual steps, with what is set now if it is none of them. */
  const steps = (usual: number[], at: number) => [...new Set([...usual, at])].sort((a, b) => a - b);
  const span = (n: number) => (n >= 365 && n % 365 === 0 ? plural(n / 365, 'year') : plural(n, 'day'));
</script>

<div class="scroll min-h-0 flex-1">
  <div class="max-w-3xl px-4 py-2">
    {#if settings.error}<FaultNote fault={settings.error} retry={settings.refresh} />{/if}
    {#if now}
      <Line
        title="Read watched devices every"
        text="Each reading takes a few short requests. Neighbours and tunnels are asked for every minute, hardware and disks every five"
      >
        <select
          class="field w-36"
          aria-label="Read watched devices every"
          value={now.everySeconds}
          onchange={(e) => set({ everySeconds: Number(e.currentTarget.value) })}
        >
          {#each steps(rates, now.everySeconds) as n (n)}
            <option value={n}>{n % 60 === 0 ? plural(n / 60, 'minute') : plural(n, 'second')}</option>
          {/each}
        </select>
      </Line>
      <Line title="Keep measurements for" text="What the charts under Observe can look back on">
        <select
          class="field w-36"
          aria-label="Keep measurements for"
          value={now.keepHistoryDays}
          onchange={(e) => set({ keepHistoryDays: Number(e.currentTarget.value) })}
        >
          {#each steps(days, now.keepHistoryDays) as n (n)}<option value={n}>{span(n)}</option>{/each}
        </select>
      </Line>
      <Line
        title="Keep configurations for"
        text="Pinned ones and the newest five of every source always stay"
      >
        <select
          class="field w-36"
          aria-label="Keep configurations for"
          value={now.keepSnapshotsDays}
          onchange={(e) => set({ keepSnapshotsDays: Number(e.currentTarget.value) })}
        >
          {#each steps(days, now.keepSnapshotsDays) as n (n)}<option value={n}>{span(n)}</option>{/each}
        </select>
      </Line>
      <Line
        title="Follow commits"
        text="Reads the configuration of a watched device whenever somebody has committed, and checks the guardrails against it"
      >
        <Switch checked={now.followCommits} onchange={(on) => set({ followCommits: on })}>
          <span class="sr-only">Follow commits</span>
        </Switch>
      </Line>
      <Line
        title="Watched devices"
        text={workspace.watched.length
          ? workspace.watched.map((w) => workspace.sourceName(w.source)).join(', ')
          : 'No device is watched'}
      >
        <a class="btn" href={href('observe')}>Choose devices</a>
      </Line>
    {/if}
  </div>
</div>
