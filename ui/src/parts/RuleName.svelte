<script lang="ts">
  // A rule by its name. Following it shows the rule on the right.
  import type { On, RuleLink } from '$lib/contract';
  import { policyName } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { workspace } from '$lib/workspace.svelte';

  interface Props {
    rule: RuleLink | null | undefined;
    /** What to say when there is none. */
    name?: string;
    on?: On | null;
  }
  let { rule, name, on = workspace.on }: Props = $props();
</script>

{#if rule && on}
  <button
    type="button"
    class="link max-w-full truncate text-left"
    title={rule.policy === 'security' ? undefined : `${policyName[rule.policy]} rule`}
    onclick={() => inspector.rule(on, rule)}
  >
    {rule.name}
  </button>
{:else}
  <span class="truncate">{rule?.name ?? name ?? 'no rule'}</span>
{/if}
