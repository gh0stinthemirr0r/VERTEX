<script lang="ts">
  // The first minute: three ways to start, and what can be asked afterwards.
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Plug from '@lucide/svelte/icons/plug';
  import { chooseConfigurations } from '$lib/files.svelte';
  import { practice } from '$lib/lab.svelte';
  import { router } from '$lib/router.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Spinner from '../../ui/Spinner.svelte';

  const lab = practice();

  const starts = $derived([
    {
      icon: Plug,
      title: 'Connect a firewall or Panorama',
      text: 'Reads the configuration over the API. Read only, unless you decide otherwise.',
      run: () => router.go('connections', { add: 1 }),
      busy: false,
    },
    {
      icon: FolderOpen,
      title: 'Open a configuration or tech-support file',
      text: 'Everything about policy works without a connection. Or drop the file here.',
      run: () => void chooseConfigurations(),
      busy: false,
    },
    {
      icon: FlaskConical,
      title: 'Practise in the lab',
      text: 'Panorama and nine firewalls, simulated on this computer, with problems worth finding.',
      run: () => void lab.run(),
      busy: lab.busy,
    },
  ]);

  const questions = [
    ['What happens to 10.1.1.5 going to 8.8.8.8 on port 443?', 'Trace'],
    ['Which rules can never match, and which can be deleted without anybody noticing?', 'Policy, Clean up'],
    ['What exactly becomes possible when this change is committed?', 'Change'],
    ['What can be reached from the internet, and does anything inspect it?', 'Exposure'],
    ['Do guests stay out of every private network, whatever anybody changes?', 'Guardrails'],
    ['Why is this firewall slow since this morning?', 'Observe, Diagnose'],
  ];
</script>

<div class="scroll flex-1">
  <div class="mx-auto flex max-w-3xl flex-col gap-8 px-6 py-12">
    <div>
      <h2 class="m-0 text-2xl font-semibold tracking-tight">Start with a configuration</h2>
      <p class="m-0 mt-1 text-base text-soft">It stays on this computer.</p>
    </div>
    <div class="card divide-y divide-line overflow-hidden">
      {#each starts as s (s.title)}
        {const Icon = $derived(s.icon)}
        <button
          type="button"
          class="group flex w-full items-center gap-4 px-4 py-4 text-left hover:bg-raised"
          disabled={s.busy}
          onclick={s.run}
        >
          <span class="text-accent"><Icon size={22} strokeWidth={1.6} /></span>
          <span class="min-w-0 flex-1">
            <span class="block text-base font-medium">{s.title}</span>
            <span class="block text-soft">{s.text}</span>
          </span>
          {#if s.busy}<Spinner size={16} />{:else}<ArrowRight
              size={16}
              class="text-faint group-hover:text-ink"
            />{/if}
        </button>
      {/each}
    </div>
    {#if lab.error}<FaultNote fault={lab.error} />{/if}
    <div>
      <h3 class="heading m-0 mb-2">Questions it answers</h3>
      <dl class="m-0 flex flex-col">
        {#each questions as [q, where] (q)}
          <div class="flex items-baseline gap-4 border-b border-line py-1.5 last:border-b-0">
            <dt class="min-w-0 flex-1">{q}</dt>
            <dd class="m-0 shrink-0 text-xs text-faint">{where}</dd>
          </div>
        {/each}
      </dl>
    </div>
  </div>
</div>
