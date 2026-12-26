<script lang="ts">
  // Takes the place of a view that failed. The rest of the window goes on, and
  // so does the view once somebody goes elsewhere in it.
  import { untrack } from 'svelte';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import { router } from '$lib/router.svelte';
  import Button from '../ui/Button.svelte';
  import Copy from '../ui/Copy.svelte';
  import Empty from '../ui/Empty.svelte';

  let { error, reset }: { error: unknown; reset: () => void } = $props();

  const text = $derived(error instanceof Error ? error.message : String(error));
  const details = () => [text, location.hash, error instanceof Error ? (error.stack ?? '') : ''].join('\n');

  const place = () => router.path.join('/');
  const failedAt = untrack(place);
  $effect(() => {
    if (place() !== failedAt) reset();
  });
</script>

<Empty icon={TriangleAlert} title="This view failed" {text}>
  <div class="flex justify-center gap-2">
    <Button onclick={reset}>Try again</Button>
    <Copy name="Copy the details" kind="plain" small={false} text={details} />
  </div>
</Empty>
