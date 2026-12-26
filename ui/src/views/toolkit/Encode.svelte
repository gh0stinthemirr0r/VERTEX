<script lang="ts">
  // One field for whatever somebody has copied. What it is gets worked out.
  import { readings, written, type Reading } from '$lib/decode';
  import Code from '../../ui/Code.svelte';
  import Copy from '../../ui/Copy.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Field from '../../ui/Field.svelte';

  let typed = $state('');
  let read = $state.raw<Reading[]>([]);
  let forms = $state.raw<[string, string][]>([]);

  $effect(() => {
    const now = typed;
    void Promise.all([readings(now), written(now)]).then(([r, w]) => {
      // Something else may have been typed since.
      if (now === typed) [read, forms] = [r, w];
    });
  });
</script>

<div class="scroll min-h-0 flex-1 p-4">
  <Field
    label="Text"
    hint="Nothing leaves this window. Tokens and SAML answers often still work, so treat them like passwords."
  >
    <textarea
      class="field h-32 resize-y font-mono text-xs"
      placeholder="A SAML answer, a token, base64, %20, 1766491200, JSON, XML…"
      spellcheck="false"
      bind:value={typed}></textarea>
  </Field>

  {#if typed.trim()}
    <div class="mt-5 grid gap-6 @5xl:grid-cols-2">
      <div class="flex min-w-0 flex-col gap-4">
        <h2 class="heading m-0 text-sm">What it says</h2>
        {#each read as r, i (i)}
          <section aria-label={r.name}>
            <div class="mb-1 flex flex-wrap items-baseline gap-x-2 text-sm">
              <span class="font-semibold">{r.name}</span>
              {#if r.note}<span class="text text-xs text-soft">{r.note}</span>{/if}
            </div>
            <Code text={r.text} language={r.language ?? 'text'} label={r.name} most="28rem" wrap />
          </section>
        {:else}
          <p class="text m-0 text-sm text-soft">This looks like ordinary text. Nothing is hidden in it.</p>
        {/each}
      </div>
      <div class="flex min-w-0 flex-col gap-2">
        <h2 class="heading m-0 mb-2 text-sm">Written in other ways</h2>
        {#each forms as [name, value] (name)}
          <div class="grid grid-cols-[7.5rem_minmax(0,1fr)_auto] items-center gap-2 text-sm">
            <span class="text-soft">{name}</span>
            <span
              class="truncate rounded-md border border-line bg-canvas px-2 py-1 font-mono text-xs"
              title={value.slice(0, 500)}
            >
              {value.slice(0, 400)}
            </span>
            <Copy text={value} />
          </div>
        {/each}
      </div>
    </div>
  {:else}
    <div>
      <Empty
        title="Paste something"
        text="It is opened if it is encoded, laid out if it is XML or JSON, and shown in the forms that other programs ask for."
      />
    </div>
  {/if}
</div>
