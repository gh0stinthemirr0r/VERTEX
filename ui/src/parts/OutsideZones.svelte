<script lang="ts">
  // Which zones lead outside. The configuration usually tells; where it does
  // not, or is wrong, somebody can say so.
  import type { On } from '$lib/contract';
  import { attempt } from '$lib/query.svelte';
  import Popover from '../ui/Popover.svelte';
  import Switch from '../ui/Switch.svelte';

  interface Props {
    on: On;
    zones: string[];
    external: string[];
    /** Called when the answer is another one now. */
    onchange: () => void;
    label?: string;
    main?: boolean;
  }
  let { on, zones, external, onchange, label = 'Change', main = false }: Props = $props();

  let open = $state(false);

  async function say(zone: string, outside: boolean) {
    const done = await attempt('policy.outside', { source: on.source, zones: [{ zone, outside }] });
    if (done) onchange();
  }
</script>

<Popover bind:open label="Zones that lead outside" class="w-72">
  {#snippet trigger({ toggle })}
    <button
      type="button"
      class={main ? 'btn btn-main' : 'link'}
      onclick={toggle}
      aria-haspopup="dialog"
      aria-expanded={open}
    >
      {label}
    </button>
  {/snippet}
  {#snippet children()}
    <div class="flex flex-col gap-2.5 p-3 text-left">
      <p class="m-0 text-xs text-soft">
        A zone leads outside when a default route or a provider is behind it, or its name says so. What you
        say here counts more, everywhere in this configuration.
      </p>
      <div class="scroll flex max-h-72 flex-col gap-2">
        {#each zones as z (z)}
          <Switch checked={external.includes(z)} onchange={(yes) => say(z, yes)}>
            <span class="font-mono text-xs">{z}</span>
          </Switch>
        {:else}
          <span class="text-sm text-soft">There are no zones here.</span>
        {/each}
      </div>
    </div>
  {/snippet}
</Popover>
