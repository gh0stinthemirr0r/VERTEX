<script lang="ts">
  // What everything is about: a source, a place in it, and which of its
  // configurations.
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { ScopeInfo, Source, TargetRef } from '$lib/contract';
  import { compact, moment, plural, when } from '$lib/format';
  import { query } from '$lib/query.svelte';
  import { href } from '$lib/router.svelte';
  import { sameTarget, workspace } from '$lib/workspace.svelte';
  import SourceMark from '../parts/SourceMark.svelte';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';
  import Popover from '../ui/Popover.svelte';
  import Spinner from '../ui/Spinner.svelte';

  let open = $state(false);
  let find = $state('');

  const fits = (s: string) => s.toLowerCase().includes(find.trim().toLowerCase());
  const tops = $derived(workspace.sources.filter((s) => !s.parent));
  const below = (s: Source) => workspace.sources.filter((c) => c.parent === s.id);
  const shown = $derived(
    tops
      .map((s) => ({ s, children: below(s).filter((c) => fits(c.name) || fits(s.name)) }))
      .filter(({ s, children }) => fits(s.name) || children.length),
  );

  const outline = $derived(workspace.outline);

  /** Scopes as a tree, each with how deep it lies. */
  const tree = $derived.by(() => {
    const all = outline?.scopes ?? [];
    const out: { scope: ScopeInfo; depth: number }[] = [];
    const add = (parent: string | null, depth: number) => {
      for (const s of all.filter((x) => x.parent === parent)) {
        out.push({ scope: s, depth });
        add(s.name, depth + 1);
      }
    };
    add(null, 0);
    return out;
  });
  const rulesOf = (s: ScopeInfo) => s.rules.reduce((n, [, c]) => n + c, 0);

  const snapshots = query('snapshots.list', () => (open && workspace.sourceId ? workspace.sourceId : null));
  const older = $derived((snapshots.data ?? []).filter((s) => s.source === workspace.sourceId));

  const targets = $derived(
    (outline?.devices ?? []).flatMap((d) =>
      d.systems.map(
        ([vsys]) => ({ type: 'device', serial: d.serial, vsys }) as Extract<TargetRef, { type: 'device' }>,
      ),
    ),
  );
</script>

{#snippet row(s: Source, depth: number)}
  {const here = $derived(s.id === workspace.sourceId)}
  <button
    type="button"
    class="flex h-7 w-full items-center gap-2 rounded-md px-2 text-left text-sm {here
      ? 'bg-accent-wash'
      : 'hover:bg-hover'}"
    style="padding-left:{0.5 + depth * 1.1}rem"
    onclick={() => void workspace.open(s.id)}
  >
    <SourceMark source={s} size={14} />
    <span class="min-w-0 flex-1 truncate">{s.name}</span>
    {#if s.role}<span class="text-2xs text-faint">{s.role}</span>{/if}
    <span class="num shrink-0 text-2xs text-faint">{s.snapshot ? when(s.snapshot.takenAt) : ''}</span>
  </button>
{/snippet}

<Popover bind:open label="What to look at" class="w-[46rem] max-w-[94vw]">
  {#snippet trigger({ toggle })}
    <button
      type="button"
      class="flex h-7 max-w-[26rem] min-w-0 items-center gap-2 rounded-md border border-transparent px-2 text-sm hover:border-edge hover:bg-raised {open
        ? 'border-edge bg-raised'
        : ''}"
      onclick={toggle}
      aria-haspopup="dialog"
      aria-expanded={open}
    >
      {#if workspace.source}
        <SourceMark source={workspace.source} />
        {const name = $derived(workspace.plainName(workspace.source))}
        <span class="truncate font-medium">{name}</span>
        {#if workspace.part && workspace.part !== name}
          <span class="text-faint">/</span><span class="truncate">{workspace.part}</span>
        {/if}
        {#if workspace.snapshot !== null && outline}
          <Badge tone="note" hint="An older configuration is open">{when(outline.snapshot.takenAt)}</Badge>
        {/if}
      {:else}
        <span class="text-soft">Choose what to look at</span>
      {/if}
      {#if workspace.isLab || (!workspace.source && workspace.fromLab(...workspace.sources.map((s) => s.id)))}
        <Badge tone="warn" hint="Simulated devices on this computer. Nothing here is real.">LAB</Badge>
      {/if}
      {#if workspace.reading}<Spinner size={12} />{:else}<ChevronDown
          size={14}
          class="shrink-0 text-faint"
        />{/if}
    </button>
  {/snippet}

  {#snippet children(close)}
    <div class="grid h-[27rem] max-h-[70vh] grid-cols-2">
      <div class="flex min-h-0 flex-col border-r border-line">
        <div class="p-2">
          <input
            class="field"
            placeholder="Find a device or file"
            aria-label="Find a device or file"
            bind:value={find}
          />
        </div>
        <div class="scroll flex-1 px-2 pb-2">
          {#each shown as { s, children } (s.id)}
            {@render row(s, 0)}
            {#each children as c (c.id)}{@render row(c, 1)}{/each}
          {:else}
            <p class="px-2 text-soft">
              {workspace.sources.length ? 'Nothing has that name.' : 'Nothing is connected yet.'}
            </p>
          {/each}
        </div>
        <div class="border-t border-line p-2">
          <a class="link text-xs" href={href('connections')} onclick={close}>
            Connect a device or open a file
          </a>
        </div>
      </div>

      <div class="flex min-h-0 flex-col">
        {#if outline}
          <div class="scroll flex-1 p-2">
            <div class="px-2 pb-1 text-2xs font-medium text-faint">
              {outline.kind === 'panorama' ? 'Device groups' : 'Virtual systems'}
            </div>
            {#each tree as { scope, depth } (scope.name)}
              {const here = $derived(sameTarget(scope.target, workspace.target))}
              <button
                type="button"
                class="flex h-7 w-full items-center gap-2 rounded-md px-2 text-left text-sm {here
                  ? 'bg-accent-wash'
                  : 'hover:bg-hover'}"
                style="padding-left:{0.5 + depth * 1}rem"
                onclick={() => {
                  workspace.aim(scope.target);
                  close();
                }}
              >
                <span class="min-w-0 flex-1 truncate">{scope.label ?? scope.name}</span>
                <span class="num shrink-0 text-2xs text-faint">
                  {[
                    rulesOf(scope) && plural(rulesOf(scope), 'rule'),
                    outline.kind === 'panorama' && scope.devices && plural(scope.devices, 'firewall'),
                  ]
                    .filter(Boolean)
                    .join(' · ')}
                </span>
              </button>
            {/each}
            {#if outline.kind === 'panorama' && targets.length}
              <div class="px-2 pt-3 pb-1 text-2xs font-medium text-faint">Firewalls</div>
              {#each targets as t (`${t.serial} ${t.vsys}`)}
                {const here = $derived(sameTarget(t, workspace.target))}
                <button
                  type="button"
                  class="flex h-7 w-full items-center gap-2 rounded-md px-2 text-left text-sm {here
                    ? 'bg-accent-wash'
                    : 'hover:bg-hover'}"
                  onclick={() => {
                    workspace.aim(t);
                    close();
                  }}
                >
                  <span class="min-w-0 flex-1 truncate">{workspace.nameOf(t)}</span>
                  <span class="text-2xs text-faint">as pushed from here</span>
                </button>
              {/each}
            {/if}
          </div>
          <div class="flex items-center gap-2 border-t border-line p-2">
            <select
              class="field"
              aria-label="Which configuration"
              value={workspace.snapshot ?? 0}
              onchange={(e) => {
                const id = Number(e.currentTarget.value);
                if (workspace.sourceId)
                  void workspace.open(workspace.sourceId, { snapshot: id || null, target: workspace.target });
              }}
            >
              {#each older as s, i (s.id)}
                <option value={i === 0 ? 0 : s.id}>
                  {i === 0 ? 'Newest, ' : ''}{moment(s.takenAt)}{s.note ? `, ${s.note}` : ''}
                </option>
              {/each}
            </select>
            {#if workspace.live}
              <Button
                icon={RefreshCw}
                busy={workspace.reading}
                hint="Read the configuration from the device now"
                onclick={() => void workspace.fetch()}
              />
            {/if}
          </div>
          <div class="num border-t border-line px-3 py-1.5 text-2xs text-faint">
            {compact(outline.lines)} lines · {outline.applications
              ? `${compact(outline.applicationCount)} applications from content ${outline.applications}`
              : `${compact(outline.applicationCount)} built-in applications`}
          </div>
        {:else if workspace.reading}
          <div class="flex flex-1 items-center justify-center gap-2 text-soft">
            <Spinner /> Reading the configuration
          </div>
        {:else}
          <p class="m-0 p-4 text-soft">Choose a device or file on the left.</p>
        {/if}
      </div>
    </div>
  {/snippet}
</Popover>
