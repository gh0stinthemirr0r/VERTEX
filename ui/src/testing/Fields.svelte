<script lang="ts">
  // Two fields as pages use them, for tests.
  import Tokens from '../parts/Tokens.svelte';
  import Field from '../ui/Field.svelte';

  let { values = $bindable([]) }: { values?: string[] } = $props();
</script>

<Field label="From addresses" group>
  <Tokens label="From addresses" field="address" bind:values />
</Field>
<Field label="Reason"><input class="field" /></Field>
<output data-testid="values">{values.join('|')}</output>
