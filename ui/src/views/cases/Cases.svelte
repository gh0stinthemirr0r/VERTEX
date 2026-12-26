<script lang="ts">
  // Investigations worth keeping: what was looked at, what it showed, and
  // what somebody made of it.
  import BookOpenCheck from '@lucide/svelte/icons/book-open-check';
  import Plus from '@lucide/svelte/icons/plus';
  import type { Case } from '$lib/contract';
  import { ago, plural } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { href, router } from '$lib/router.svelte';
  import { onEvent } from '$lib/rpc';
  import { trail } from '$lib/trail.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Page from '../../ui/Page.svelte';
  import NewCase from './NewCase.svelte';
  import OpenCase from './OpenCase.svelte';

  const cases = query('cases.list', () => ({}));
  $effect(() => onEvent('cases', () => cases.refresh()));
  const all = $derived(cases.data ?? []);
  const id = $derived(router.part);

  let adding = $state(false);
  let search = $state('');
  let which = $state<'open' | 'solved' | 'all'>('open');

  const says = (c: Case) =>
    [c.title, c.reference, c.contact, c.summary, ...c.items.flatMap((i) => [i.title, i.text, i.note])]
      .join('\n')
      .toLowerCase();
  const shown = $derived.by(() => {
    const words = search.toLowerCase().split(/\s+/).filter(Boolean);
    return all.filter((c) => {
      if (which !== 'all' && c.state !== which && c.id !== id) return false;
      const text = words.length ? says(c) : '';
      return words.every((w) => text.includes(w));
    });
  });
  const of = (s: Case['state']) => all.filter((c) => c.state === s).length;
</script>

<Page title="Cases">
  {#snippet actions()}
    <Button kind={all.length ? 'plain' : 'main'} icon={Plus} onclick={() => (adding = true)}>New case</Button>
  {/snippet}
  {#if cases.error}
    <div class="p-4"><FaultNote fault={cases.error} retry={cases.refresh} /></div>
  {:else if cases.data && !all.length}
    <Empty
      icon={BookOpenCheck}
      title="Nothing is kept yet"
      text="Whatever you look at is collected in the trail at the bottom of the window. Kept as a case, every step can be opened again as it was, with your notes, files and a report."
    >
      {#if trail.items.length}
        <Button onclick={() => (adding = true)}>
          Keep the {plural(trail.items.length, 'step')} of the trail
        </Button>
      {/if}
    </Empty>
  {:else}
    <div class="panes panes-early">
      <div
        class="flex max-h-64 shrink-0 flex-col border-b border-line @2xl:max-h-none @2xl:w-64 @4xl:w-80 @2xl:border-r @2xl:border-b-0"
      >
        <div class="flex flex-col gap-2 border-b border-line px-4 py-2.5">
          <input
            class="field"
            type="search"
            placeholder="Search"
            aria-label="Search cases"
            bind:value={search}
          />
          <Choice
            bind:value={which}
            label="Which cases"
            options={[
              { value: 'open', name: 'Open', count: of('open') },
              { value: 'solved', name: 'Solved', count: of('solved') },
              { value: 'all', name: 'All', count: all.length },
            ]}
          />
        </div>
        <nav class="scroll min-h-0 flex-1" aria-label="Cases">
          {#each shown as c (c.id)}
            <a
              href={href(`cases/${c.id}`)}
              aria-current={c.id === id ? 'page' : undefined}
              class="block cursor-default border-b border-line px-4 py-2.5 {c.id === id
                ? 'bg-accent-wash'
                : 'hover:bg-hover'}"
            >
              <span class="flex items-center gap-2">
                <span class="min-w-0 flex-1 truncate font-medium">{c.title}</span>
                {#if c.items.some((i) => i.lab)}<Badge tone="warn">LAB</Badge>{/if}
                {#if c.state === 'solved'}<Badge tone="good">Solved</Badge>{/if}
              </span>
              <span class="flex gap-2 text-xs text-soft">
                <span class="min-w-0 flex-1 truncate">
                  {[c.reference, plural(c.items.length, 'step')].filter(Boolean).join(', ')}
                </span>
                <span class="shrink-0 text-faint">{ago(c.changedAt)}</span>
              </span>
            </a>
          {:else}
            <p class="m-0 px-4 py-3 text-sm text-soft">
              {search ? 'No case has these words.' : `No case is ${which}.`}
            </p>
          {/each}
        </nav>
      </div>
      <div class="min-h-0 min-w-0 flex-1">
        {#if id}
          {#key id}<OpenCase {id} />{/key}
        {:else}
          <Empty title="Choose a case" />
        {/if}
      </div>
    </div>
  {/if}
</Page>

<NewCase bind:open={adding} />
