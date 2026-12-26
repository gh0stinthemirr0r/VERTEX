<script lang="ts">
  // How something is written in the configuration.
  import type { AsWritten } from '$lib/contract';
  import Choice from '../../ui/Choice.svelte';
  import Code from '../../ui/Code.svelte';
  import Section from '../../ui/Section.svelte';

  let { written: w, open = false }: { written: AsWritten; open?: boolean } = $props();

  let chosen = $state<'xml' | 'set'>('set');
  /** What comes from Panorama has no commands here. */
  const form = $derived(w.commands.length ? chosen : 'xml');
</script>

<Section title="As configured" {open}>
  {#if w.xml}
    {#if w.commands.length}
      <div class="mb-2">
        <Choice
          label="Form"
          bind:value={chosen}
          options={[
            { value: 'set', name: 'Commands' },
            { value: 'xml', name: 'XML' },
          ]}
        />
      </div>
    {/if}
    <Code text={form === 'xml' ? w.xml : w.commands.join('\n')} language={form} label="Configuration" />
  {:else}
    <p class="text m-0">Built into PAN-OS and not written in this configuration.</p>
  {/if}
</Section>
