<script lang="ts">
  import { ago, sentence } from '$lib/format';
  import { router } from '$lib/router.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import AlertsOf from '../../parts/AlertsOf.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Facts from '../../ui/Facts.svelte';
  import Head from './Head.svelte';

  let { source }: { source: string } = $props();
  const s = $derived(workspace.sources.find((x) => x.id === source));
</script>

{#if s}
  <Head title={workspace.plainName(s)} about={[s.model, s.version].filter(Boolean).join(', ')}>
    {#snippet badges()}
      {#if s.lab}<Badge tone="warn">LAB</Badge>{/if}
      {#if s.kind !== 'file'}
        <Badge tone={s.state.reachable === false ? 'bad' : 'good'}>
          {s.state.reachable === false ? 'No answer' : 'Answers'}
        </Badge>
      {/if}
      {#if s.role}<Badge>{sentence(s.role)}</Badge>{/if}
    {/snippet}
    {#snippet actions()}
      {#if s.kind !== 'file'}
        <Button small kind="main" onclick={() => router.go('fleet', { device: s.id })}>
          Health and details
        </Button>
        <Button small onclick={() => router.go('terminal', { device: s.id })}>Console</Button>
      {/if}
      <Button small onclick={() => void workspace.open(s.id).then(() => router.go('policy'))}>
        Open its policy
      </Button>
    {/snippet}
  </Head>
  <AlertsOf source={s.id} onward />
  <div class="p-3">
    <Facts
      facts={[
        ['Problem', s.state.problem],
        ['Alerts', s.kind === 'file' || s.watched ? null : 'none, as it is not being watched'],
        ['Address', s.address, true],
        ['Serial', s.serial, true],
        ['Managed by', s.parent ? workspace.sourceName(s.parent) : null],
        ['Pair with', s.peer ? workspace.sourceName(s.peer) : null],
        ['Device groups', s.groups.join(', ')],
        ['Settings', s.templateStatus && `${s.templateStatus} with Panorama`],
        ['Policy', s.policyStatus && `${s.policyStatus} with Panorama`],
        ['Content', s.applications],
        [
          'Configuration',
          s.snapshot
            ? `read ${ago(s.snapshot.takenAt)}`
            : `not read ${s.parent ? 'from the firewall itself ' : ''}yet`,
        ],
      ]}
    />
  </div>
{/if}
