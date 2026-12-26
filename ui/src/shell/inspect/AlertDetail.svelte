<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import type { Alert } from '$lib/contract';
  import { ago, alertTone, duration, moment } from '$lib/format';
  import { seen } from '$lib/metrics';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Code from '../../ui/Code.svelte';
  import Section from '../../ui/Section.svelte';
  import Head from './Head.svelte';

  interface Props {
    source: string;
    name: string;
    alert: Alert;
    cleared?: number | null;
  }
  let { source, name, alert: a, cleared }: Props = $props();

  $effect(() => {
    trail.add({
      kind: 'alert',
      title: a.title,
      text: `${name}${a.subject ? `, ${a.subject}` : ''}: ${a.evidence.map(seen).join('. ')}`,
      path: 'observe',
      values: { source, at: a.since },
      lab: workspace.fromLab(source),
    });
  });
</script>

<Head title={a.title} about="{name}{a.subject ? `, ${a.subject}` : ''}">
  {#snippet badges()}
    <Badge tone={alertTone[a.severity]}>{a.severity}</Badge>
    <span class="text-xs text-soft">
      {cleared
        ? `lasted ${duration((cleared - a.since) / 1000)}, until ${moment(cleared)}`
        : `since ${moment(a.since)}, ${ago(a.since)}`}
    </span>
  {/snippet}
  {#snippet actions()}
    <Button small onclick={() => router.go('observe', { source, at: a.since })}>
      Measurements around it
    </Button>
    {#if a.runbook}<Button
        small
        kind="main"
        icon={BookOpen}
        onclick={() => router.go('diagnose', { id: a.runbook, source })}
      >
        Find the cause
      </Button>{/if}
  {/snippet}
</Head>
<Section title="What it means"><p class="text m-0">{a.meaning}</p></Section>
<Section title="What was seen">
  <ul class="text m-0 list-disc pl-4">
    {#each a.evidence as e, i (i)}<li>{seen(e)}</li>{/each}
  </ul>
</Section>
<Section title="What to do">
  <ol class="text m-0 list-decimal pl-5">
    {#each a.advice as t, i (i)}<li class="mb-1">{t}</li>{/each}
  </ol>
</Section>
{#if a.commands.length}
  <Section title="Commands that show more">
    <Code text={a.commands.join('\n')} language="set" label="Commands" />
    <div class="mt-2">
      <Button
        small
        onclick={() => router.go('diagnose/commands', { command: a.commands.join('\n'), sources: source })}
      >
        Run them
      </Button>
    </div>
  </Section>
{/if}
