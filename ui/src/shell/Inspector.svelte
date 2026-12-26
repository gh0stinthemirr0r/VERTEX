<script lang="ts">
  import { untrack } from 'svelte';
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import X from '@lucide/svelte/icons/x';
  import { inspector, type Subject } from '$lib/inspector.svelte';
  import { prefs } from '$lib/prefs.svelte';
  import { router } from '$lib/router.svelte';
  import Button from '../ui/Button.svelte';
  import AddressDetail from './inspect/AddressDetail.svelte';
  import AlertDetail from './inspect/AlertDetail.svelte';
  import DeviceDetail from './inspect/DeviceDetail.svelte';
  import ObjectDetail from './inspect/ObjectDetail.svelte';
  import OtherDetail from './inspect/OtherDetail.svelte';
  import RecordDetail from './inspect/RecordDetail.svelte';
  import RuleDetail from './inspect/RuleDetail.svelte';

  const s = $derived(inspector.subject);
  const width = $derived(prefs.get('inspectorWidth'));

  const kinds: Record<Subject['kind'], string> = {
    rule: 'Rule',
    object: 'Object',
    address: 'Address',
    alert: 'Alert',
    record: 'Entry',
    device: 'Device',
  };

  // Details belong to the workspace they were opened in. A step from here to
  // another workspace takes them along, any other move leaves them behind.
  let pressed = 0;
  let place = untrack(() => router.place);
  $effect(() => {
    if (router.place === place) return;
    place = router.place;
    if (Date.now() - pressed > 1000) untrack(inspector.close);
  });

  const [least, most] = [320, 900];
  const widen = (to: number) => prefs.set('inspectorWidth', Math.round(Math.min(Math.max(least, to), most)));

  function resize(e: PointerEvent) {
    e.preventDefault();
    const start = e.clientX;
    const before = width;
    const scale = prefs.get('scale');
    const drag = (m: PointerEvent) => widen(before + (start - m.clientX) / scale);
    const done = () => {
      removeEventListener('pointermove', drag);
      removeEventListener('pointerup', done);
    };
    addEventListener('pointermove', drag);
    addEventListener('pointerup', done);
  }

  function step(e: KeyboardEvent) {
    const by = e.key === 'ArrowLeft' ? 20 : e.key === 'ArrowRight' ? -20 : 0;
    if (!by || e.altKey) return;
    e.preventDefault();
    widen(width + by);
  }

  function keys(e: KeyboardEvent) {
    if (e.key !== 'Escape' || document.querySelector('dialog[open]')) return;
    if ((e.target as Element).closest('input,textarea,[role=combobox]')) return;
    inspector.close();
  }
</script>

<svelte:window onkeydown={keys} />

{#if s}
  <aside
    class="relative flex shrink-0 flex-col border-l border-line bg-panel"
    style="width:min({width / 16}rem, 60vw)"
    aria-label="Details"
    data-part
    onclickcapture={() => (pressed = Date.now())}
  >
    <div class="flex h-9 shrink-0 items-center gap-0.5 border-b border-line px-1.5">
      <Button
        kind="quiet"
        small
        icon={ArrowLeft}
        hint="Back"
        disabled={!inspector.canGoBack}
        onclick={inspector.back}
      />
      <Button
        kind="quiet"
        small
        icon={ArrowRight}
        hint="Forward"
        disabled={!inspector.canGoOn}
        onclick={inspector.forward}
      />
      <span class="flex-1 px-1 text-xs text-faint">{kinds[s.kind]}</span>
      <Button kind="quiet" small icon={X} hint="Close" onclick={inspector.close} />
    </div>
    <div class="scroll flex-1">
      {#if s.kind === 'rule' && s.rule.policy === 'security'}<RuleDetail on={s.on} rule={s.rule} />
      {:else if s.kind === 'rule'}<OtherDetail on={s.on} rule={s.rule} />
      {:else if s.kind === 'object'}<ObjectDetail on={s.on} object={s.object} />
      {:else if s.kind === 'address'}<AddressDetail on={s.on} address={s.address} />
      {:else if s.kind === 'alert'}<AlertDetail
          source={s.source}
          name={s.name}
          alert={s.alert}
          cleared={s.cleared}
        />
      {:else if s.kind === 'record'}<RecordDetail
          title={s.title}
          subtitle={s.subtitle}
          fields={s.fields}
          source={s.source}
        />
      {:else if s.kind === 'device'}<DeviceDetail source={s.source} />
      {/if}
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      role="separator"
      aria-label="Width of the details"
      aria-orientation="vertical"
      aria-valuenow={width}
      aria-valuemin={least}
      aria-valuemax={most}
      tabindex="0"
      class="absolute inset-y-0 -left-1 z-10 w-2 cursor-col-resize hover:bg-accent/30 focus-visible:bg-accent/30"
      onpointerdown={resize}
      onkeydown={step}
    ></div>
  </aside>
{/if}
