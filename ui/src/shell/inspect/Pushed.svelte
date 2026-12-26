<script lang="ts">
  // What a firewall has from Panorama, and the way to where it is written.
  import type { On, RuleLink } from '$lib/contract';
  import { inspector } from '$lib/inspector.svelte';
  import { action } from '$lib/query.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';

  let { on, rule }: { on: On; rule?: RuleLink } = $props();

  /** Known only where the firewall is asked through its Panorama. */
  const panorama = $derived(workspace.sources.find((s) => s.id === on.source)?.parent);
  const named = action('policy.named');
  async function open({ policy, name }: RuleLink) {
    const vsys = on.target?.type === 'scope' && on.target.name !== 'shared' ? on.target.name : null;
    const found = await named.run({ source: on.source, kind: policy, name, ...(vsys ? { vsys } : {}) });
    if (!found) return;
    if (found.on.source === panorama) inspector.rule(found.on, found.rule);
    else toast.note(`Panorama has no rule ‘${name}’ for this firewall any more`);
  }
</script>

<p class="text m-0 border-b border-line px-3 py-2 text-sm text-soft">
  It comes from Panorama and can only be changed there.
  {#if rule && panorama}
    <button type="button" class="link" disabled={named.busy} onclick={() => void open(rule)}>
      Open it in {workspace.sourceName(panorama)}
    </button>
  {/if}
</p>
