<script lang="ts">
  // The alerts that hold on one device now, and nothing where there are none.
  import { ago, alertTone } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../ui/Badge.svelte';
  import Section from '../ui/Section.svelte';

  interface Props {
    source: string;
    /** Inside the details panel, so that the way back leads to the device. */
    onward?: boolean;
  }
  let { source, onward = false }: Props = $props();
  const alerts = $derived(workspace.alerts.filter((a) => a.source === source));
</script>

{#if alerts.length}
  <Section title="Alerts" note={alerts.length}>
    {#each alerts as { alert, name } (`${alert.signature} ${alert.subject}`)}
      <button
        type="button"
        class="-mx-1 block w-[calc(100%+0.5rem)] rounded-md px-1 py-1 text-left text-sm hover:bg-hover"
        onclick={() => inspector.show({ kind: 'alert', source, name, alert }, !onward)}
      >
        <div class="flex items-center gap-2">
          <Badge tone={alertTone[alert.severity]}>{alert.severity}</Badge>
          <span class="min-w-0 truncate font-medium">{alert.title}</span>
        </div>
        <div class="text-xs text-soft">
          {alert.subject ? `${alert.subject}, ` : ''}{ago(alert.since)}
        </div>
      </button>
    {/each}
  </Section>
{/if}
