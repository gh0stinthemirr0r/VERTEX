<script lang="ts">
  // The lab: devices on this computer that behave like real ones, and things
  // that can go wrong with them.
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import type { LabTrouble, LabDevice } from '$lib/contract';
  import { duration } from '$lib/format';
  import { practice } from '$lib/lab.svelte';
  import { attempt } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import type { Column } from '$lib/rows.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Switch from '../../ui/Switch.svelte';
  import Table from '../../ui/Table.svelte';

  const start = practice();
  const lab = $derived(workspace.lab);
  let since = $state(0);

  async function stop() {
    const status = await attempt('lab.stop', {});
    if (status) workspace.lab = status;
    await workspace.reload();
  }
  async function turn(t: LabTrouble, on: boolean) {
    const status = await attempt('lab.trouble', { trouble: t.trouble, on, minutesAgo: since });
    if (status) workspace.lab = status;
  }

  const columns: Column<LabDevice>[] = [
    { id: 'name', name: 'Device', width: 130, grow: 1, text: (d) => d.name },
    { id: 'model', name: 'Model', width: 90, grow: 1, text: (d) => d.model },
    { id: 'serial', name: 'Serial', width: 130, mono: true, text: (d) => d.serial },
    { id: 'api', name: 'API', width: 150, mono: true, text: (d) => d.api },
    { id: 'console', name: 'Console', width: 150, mono: true, text: (d) => d.console },
  ];
</script>

<div class="scroll flex-1 p-4">
  {#if !lab?.running}
    <Empty
      icon={FlaskConical}
      title="A network to practise on"
      text="Panorama and nine firewalls, simulated on this computer. They answer the real API over TLS and have consoles over SSH, so everything here works on them the way it works on real devices."
    >
      <Button kind="main" busy={start.busy} onclick={() => void start.run()}>Start the lab</Button>
    </Empty>
    {#if start.error}<FaultNote fault={start.error} />{/if}
  {:else}
    <div class="flex flex-col gap-4">
      <section class="card overflow-hidden" aria-label="Lab devices">
        <div class="flex flex-wrap items-center gap-3 px-3 py-2.5">
          <span class="heading">Simulated devices</span>
          <Badge tone="warn">LAB</Badge>
          <span class="text flex-1 text-xs text-soft">
            Reachable from this computer only. User <span class="font-mono">{lab.user}</span>, password
            <span class="font-mono">{lab.password}</span>
            <Copy text={lab.password} />
          </span>
          <Button small onclick={() => void stop()}>Stop the lab</Button>
        </div>
        <div class="border-t border-line">
          <Table name="lab" label="Lab devices" rows={lab.devices} {columns} id={(d) => d.serial} most={12} />
        </div>
      </section>
      <section class="card" aria-label="Things that can go wrong">
        <div class="flex flex-wrap items-center gap-3 px-3 py-2.5">
          <div class="min-w-0 flex-1">
            <div class="heading">Let something go wrong</div>
            <div class="text-xs text-soft">
              Then find it with Observe and Diagnose, as you would on a real device.
            </div>
          </div>
          <label class="flex items-center gap-2 text-xs text-soft">
            It began
            <select class="field w-auto" bind:value={since}>
              <option value={0}>now</option>
              <option value={10}>10 minutes ago</option>
              <option value={60}>an hour ago</option>
              <option value={360}>6 hours ago</option>
            </select>
          </label>
          <Button small onclick={() => router.go('observe')}>Observe</Button>
        </div>
        <div class="grid grid-cols-[repeat(auto-fit,minmax(20rem,1fr))] border-t border-line">
          {#each lab.troubles as t (t.trouble)}
            <div class="px-3 py-2.5">
              <Switch checked={t.minutes !== null} onchange={(on) => void turn(t, on)}>
                <span class="font-medium">{t.title}</span>
                <span class="text-xs text-faint">
                  {t.device}{t.minutes !== null ? `, for ${duration(t.minutes * 60)}` : ''}
                </span>
                <span class="block text-xs text-soft">{t.about}</span>
              </Switch>
            </div>
          {/each}
        </div>
      </section>
    </div>
  {/if}
</div>
