<script lang="ts">
  import PanelLeft from '@lucide/svelte/icons/panel-left';
  import { prefs } from '$lib/prefs.svelte';
  import { href, router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../ui/Button.svelte';
  import { tip } from '../ui/tip.svelte';
  import { groups, last, type Place } from './nav';

  const narrow = $derived(prefs.get('narrowRail'));
  const critical = $derived(workspace.alerts.filter((a) => a.alert.severity === 'critical').length);
</script>

{#snippet entry(p: Place)}
  {const here = $derived(router.place === p.id)}
  {const Icon = $derived(p.icon)}
  <a
    href={href(p.id)}
    aria-current={here ? 'page' : undefined}
    aria-label={narrow ? p.name : undefined}
    class="relative flex h-8 cursor-default items-center gap-2.5 rounded-md px-2 text-sm transition-colors {narrow
      ? 'justify-center'
      : ''} {here ? 'bg-accent-wash font-medium text-ink' : 'text-soft hover:bg-raised hover:text-ink'}"
    {@attach tip(narrow ? p.name : '')}
  >
    <span class={here ? 'text-accent' : ''}><Icon size={16} /></span>
    {#if !narrow}<span class="flex-1 truncate">{p.name}</span>{/if}
    {#if p.id === 'observe' && workspace.alerts.length}
      <span
        class="num rounded-sm px-1 text-2xs font-semibold {critical
          ? 'bg-bad-wash text-bad'
          : 'bg-warn-wash text-warn'} {narrow ? 'absolute top-0 right-0' : ''}"
      >
        {workspace.alerts.length}
      </span>
    {/if}
  </a>
{/snippet}

<nav
  class="flex shrink-0 flex-col border-r border-line bg-panel p-2 {narrow ? 'w-13' : 'w-46'}"
  aria-label="Workspaces"
  data-part
>
  <div class="scroll flex flex-1 flex-col gap-3">
    {#each groups as g (g.name)}
      <div class="flex flex-col gap-px">
        {#if g.name && !narrow}<div class="px-2 pb-0.5 text-2xs font-medium text-faint">{g.name}</div>{/if}
        {#each g.places as p (p.id)}{@render entry(p)}{/each}
      </div>
    {/each}
  </div>
  <div class="mt-2 flex flex-col gap-px border-t border-line pt-2">
    {#each last as p (p.id)}{@render entry(p)}{/each}
    <div class="mt-1 {narrow ? 'self-center' : ''}">
      <Button
        kind="quiet"
        small
        icon={PanelLeft}
        hint={narrow ? 'Show names' : 'Only symbols'}
        onclick={() => prefs.set('narrowRail', !narrow)}
      />
    </div>
  </div>
</nav>
