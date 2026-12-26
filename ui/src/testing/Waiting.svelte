<script lang="ts">
  // The line about a waiting change with everything it needs around it.
  import type { Source } from '$lib/contract';
  import WaitingLine from '../shell/WaitingLine.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';

  let { source }: { source: Source } = $props();
</script>

<WaitingLine {source} onbusy={() => undefined} />
<ConfirmDialog />
