<script lang="ts">
  // The filter of the rule list. It understands what rules mean: an address
  // finds the rules it matches, not only those that spell it out.
  import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
  import ListFilter from '@lucide/svelte/icons/list-filter';
  import X from '@lucide/svelte/icons/x';
  import type { RpcFault } from '$lib/platform';
  import { query } from '$lib/query.svelte';
  import Button from '../../ui/Button.svelte';
  import Popover from '../../ui/Popover.svelte';

  interface Props {
    value: string;
    error?: RpcFault;
    onchange: (text: string) => void;
  }
  let { value, error, onchange }: Props = $props();

  let text = $state('');
  let help = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const fields = query('policy.filterHelp', () => (help ? {} : null));

  // The address of the view is what counts. Typing changes it after a moment.
  $effect(() => {
    text = value;
  });
  function typed() {
    clearTimeout(timer);
    timer = setTimeout(() => onchange(text.trim()), 180);
  }
  function put(t: string) {
    text = t;
    onchange(t);
  }

  const examples = [
    ['guest', 'the word anywhere in the rule'],
    ['dst:10.20.40.10 port:445', 'rules that match this address and port'],
    ['src<=10.0.0.0/8', 'sources that lie entirely inside this network'],
    ['action:allow profile:none', 'allows without inspection'],
    ['is:shadowed OR hits=0', 'rules that do nothing'],
    ['-tag:keep disabled:yes', 'switched off, and not tagged keep'],
  ] as const;
</script>

<div class="min-w-60 flex-1">
  <div class="relative">
    <ListFilter size={13} class="pointer-events-none absolute top-2 left-2 text-faint" />
    <input
      class="field pr-14 pl-7 font-mono text-xs {error ? 'border-bad!' : ''}"
      placeholder="Filter: dst:10.20.40.10 port:445 action:allow"
      aria-label="Filter rules"
      aria-invalid={!!error}
      bind:value={text}
      oninput={typed}
      onkeydown={(e) => {
        if (e.key === 'Enter') put(text.trim());
        else if (e.key === 'Escape' && text) {
          e.stopPropagation();
          put('');
        }
      }}
      autocomplete="off"
      spellcheck="false"
    />
    <div class="absolute top-0.5 right-0.5 flex">
      {#if text}<Button small kind="quiet" icon={X} hint="Clear" onclick={() => put('')} />{/if}
      <Popover bind:open={help} label="How to filter" align="end" class="w-[30rem] max-w-[90vw]">
        {#snippet trigger({ toggle })}<Button
            small
            kind="quiet"
            icon={CircleQuestionMark}
            hint="How to filter"
            onclick={toggle}
          />{/snippet}
        {#snippet children(close)}
          <div class="scroll max-h-[60vh] p-3">
            <div class="label mb-1">Examples</div>
            {#each examples as [filter, about] (filter)}
              <button
                type="button"
                class="flex w-full items-baseline gap-3 rounded-sm px-1.5 py-1 text-left hover:bg-hover"
                onclick={() => {
                  put(filter);
                  close();
                }}
              >
                <code class="shrink-0 text-xs text-accent">{filter}</code><span
                  class="truncate text-xs text-soft"
                >
                  {about}
                </span>
              </button>
            {/each}
            <p class="my-2 text-xs text-soft">
              <code>:</code> matches, <code>=</code> is exactly, <code>&lt;=</code> lies inside,
              <code>-</code>
              before a word turns it around. Join with <code>OR</code> and brackets.
            </p>
            <div class="label mb-1">Fields</div>
            <dl class="m-0 grid grid-cols-[8rem_1fr] gap-y-0.5 text-xs">
              {#each fields.data ?? [] as f (f.name)}
                <dt class="font-mono">{f.name}</dt>
                <dd class="m-0 text-soft">
                  {f.about}{#if f.aliases.length}<span class="text-faint">
                      (also {f.aliases.join(', ')})
                    </span>{/if}
                </dd>
              {/each}
            </dl>
          </div>
        {/snippet}
      </Popover>
    </div>
  </div>
  {#if error}<div class="mt-0.5 text-xs text-bad">{error.message}</div>{/if}
</div>
