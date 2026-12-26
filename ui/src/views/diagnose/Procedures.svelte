<script lang="ts">
  // Guided ways from a symptom to its cause.
  import BookOpen from '@lucide/svelte/icons/book-open';
  import type { Runbook } from '$lib/contract';
  import { topic } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Procedure from './Procedure.svelte';

  const books = query('runbooks.list', () => ({}));
  const book = $derived(books.data?.find((b) => b.id === router.values.id));
  let find = $state('');

  const words = $derived(find.toLowerCase().split(/\s+/).filter(Boolean));
  const fits = (b: Runbook) => {
    const text = [b.title, b.area, ...b.symptoms, ...b.causes.map((c) => c.title)].join(' ').toLowerCase();
    return words.every((w) => text.includes(w));
  };
  // What a watched device complains about right now comes first.
  const urgent = $derived(
    workspace.alerts.filter((a) => a.alert.runbook).map((a) => ({ ...a, id: a.alert.runbook ?? '' })),
  );
  const areas = $derived.by(() => {
    const all = new Map<string, Runbook[]>();
    for (const b of (books.data ?? []).filter(fits)) all.set(b.area, [...(all.get(b.area) ?? []), b]);
    return [...all].sort(([a], [b]) => a.localeCompare(b));
  });
</script>

{#if book}
  {#key book.id}<Procedure {book} />{/key}
{:else}
  <Loaded of={books} lines={10}>
    {#snippet children()}
      <div class="border-b border-line px-4 py-2.5">
        <!-- svelte-ignore a11y_autofocus -->
        <input
          class="field max-w-xl"
          placeholder="What is wrong? For example: tunnel, slow, users"
          aria-label="Find a procedure"
          autofocus
          bind:value={find}
        />
      </div>
      <div class="scroll min-h-0 flex-1 p-4">
        {#if urgent.length && !words.length}
          <h2 class="heading m-0 mb-2 text-sm">For what is wrong now</h2>
          <div class="mb-5 grid grid-cols-[repeat(auto-fill,minmax(19rem,1fr))] gap-2">
            {#each urgent as u (`${u.source} ${u.alert.signature} ${u.alert.subject}`)}
              <button
                type="button"
                class="card flex items-center gap-3 p-3 text-left hover:border-edge hover:bg-raised"
                onclick={() => router.set({ id: u.id, source: u.source })}
              >
                <Badge tone={u.alert.severity === 'critical' ? 'bad' : 'warn'}>{u.name}</Badge>
                <span class="min-w-0 truncate font-medium">{u.alert.title}</span>
              </button>
            {/each}
          </div>
        {/if}
        {#each areas as [area, list] (area)}
          <h2 class="heading m-0 mb-2 text-sm">{topic(area)}</h2>
          <div class="mb-5 grid grid-cols-[repeat(auto-fill,minmax(19rem,1fr))] gap-2">
            {#each list as b (b.id)}
              <button
                type="button"
                class="card flex flex-col gap-1 p-3 text-left hover:border-edge hover:bg-raised"
                onclick={() => router.set({ id: b.id })}
              >
                <span class="font-medium">{b.title}</span>
                <span class="text-xs leading-relaxed text-soft">{b.symptoms.join('. ')}.</span>
              </button>
            {/each}
          </div>
        {:else}
          <Empty
            icon={BookOpen}
            title="No procedure mentions that"
            text="Try the symptom in other words, or look at the health of the device under Fleet."
          />
        {/each}
      </div>
    {/snippet}
  </Loaded>
{/if}
