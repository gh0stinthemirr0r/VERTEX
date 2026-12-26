<script lang="ts">
  // The way of an investigation, from left to right.
  import Footprints from '@lucide/svelte/icons/footprints';
  import { freshCase } from '$lib/cases';
  import type { CaseItem } from '$lib/contract';
  import { ago, plural } from '$lib/format';
  import { RpcFault } from '$lib/platform';
  import { query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { toast } from '$lib/toasts.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../ui/Button.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import Field from '../ui/Field.svelte';
  import { tip } from '../ui/tip.svelte';

  let line = $state<HTMLElement>();
  let saving = $state(false);
  let title = $state('');
  let into = $state('');
  let busy = $state(false);

  const cases = query('cases.list', () => (saving ? {} : null));

  $effect(() => {
    void trail.items;
    line?.scrollTo({ left: line.scrollWidth });
  });

  const go = (i: CaseItem) => {
    location.hash = i.link;
  };

  async function save() {
    busy = true;
    try {
      const fresh = freshCase(title.trim() || (trail.items.at(-1)?.title ?? 'Investigation'));
      const saved = await trail.save(cases.data?.find((c) => c.id === into) ?? fresh);
      saving = false;
      title = '';
      toast.good(`Kept in ‘${saved.title}’`, {
        action: { name: 'Open', run: () => router.go(`cases/${saved.id}`) },
      });
    } catch (e) {
      toast.fault(RpcFault.from(e));
    } finally {
      busy = false;
    }
  }
</script>

<footer
  class="flex h-8 shrink-0 items-center gap-2 border-t border-line bg-panel pr-2 pl-3 text-xs"
  data-part
>
  <span
    class="flex items-center gap-1.5 text-trail"
    {@attach tip('Your trail: what you looked at, to walk back or to keep')}
  >
    <Footprints size={14} />
    <span class="font-medium">Trail</span>
  </span>
  <div bind:this={line} class="flex min-w-0 flex-1 items-center overflow-x-auto [scrollbar-width:none]">
    {#each trail.items as item, i (item.link)}
      {#if i}<span class="h-px w-3 shrink-0 bg-trail/50"></span>{/if}
      <button
        type="button"
        class="flex h-6 max-w-56 shrink-0 items-center gap-1.5 rounded-md px-1.5 text-soft hover:bg-trail-wash hover:text-ink"
        onclick={() => go(item)}
        {@attach tip(`${item.title}\n${item.text}\n${ago(item.at)}`)}
      >
        <span
          class="size-1.5 shrink-0 rounded-full {i === trail.items.length - 1
            ? 'bg-trail'
            : 'border border-trail'}"
        ></span>
        <span class="truncate">{item.title}</span>
        {#if item.lab && workspace.mixed}<span class="text-2xs text-warn">LAB</span>{/if}
      </button>
    {:else}
      <span class="text-faint">
        What you look at is collected here, so that you can walk back or keep it as a case.
      </span>
    {/each}
  </div>
  {#if trail.items.length}
    <Button small onclick={() => (saving = true)}>Keep as case</Button>
    <Button small kind="quiet" onclick={trail.clear}>Clear</Button>
  {/if}
  {#if workspace.info}<span class="num pl-1 text-2xs text-faint">{workspace.info.version}</span>{/if}
</footer>

<Dialog
  bind:open={saving}
  title="Keep the trail"
  about={trail.items.length === 1
    ? '1 step with what it showed'
    : `${plural(trail.items.length, 'step')} with what they showed`}
  onsubmit={() => void save()}
>
  <Field label="Add to">
    <select class="field" bind:value={into}>
      <option value="">A new case</option>
      {#each (cases.data ?? []).filter((c) => c.state === 'open') as c (c.id)}<option value={c.id}>
          {c.title}
        </option>{/each}
    </select>
  </Field>
  {#if !into}
    <Field label="Title">
      <input class="field" bind:value={title} placeholder={trail.items.at(-1)?.title ?? ''} />
    </Field>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (saving = false)}>Cancel</Button>
    <Button type="submit" kind="main" {busy}>Keep</Button>
  {/snippet}
</Dialog>
