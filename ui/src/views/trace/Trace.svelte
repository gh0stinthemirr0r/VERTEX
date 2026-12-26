<script lang="ts">
  import ArrowRightLeft from '@lucide/svelte/icons/arrow-right-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import RouteIcon from '@lucide/svelte/icons/route';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import type { On, Packet } from '$lib/contract';
  import { flow, outcomeTone, plural } from '$lib/format';
  import { attempt, query } from '$lib/query.svelte';
  import { router } from '$lib/router.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Export from '../../parts/Export.svelte';
  import Open from '../../parts/Open.svelte';
  import { nothing, toValues } from '../../parts/Question.svelte';
  import Tokens from '../../parts/Tokens.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Button from '../../ui/Button.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import Field from '../../ui/Field.svelte';
  import Loaded from '../../ui/Loaded.svelte';
  import Page from '../../ui/Page.svelte';
  import Switch from '../../ui/Switch.svelte';
  import { tip } from '../../ui/tip.svelte';
  import { firewallsOf } from '$lib/through';
  import TraceView from './TraceView.svelte';

  const v = $derived(router.values);

  // ------------------------------------------------------------- the form ---

  let source = $state<string[]>([]);
  let destination = $state<string[]>([]);
  let app = $state<string[]>([]);
  let user = $state<string[]>([]);
  let from = $state<string[]>([]);
  let to = $state<string[]>([]);
  let port = $state('');
  let protocol = $state('6');
  let category = $state('');
  let more = $state(false);

  const numbers: Record<string, string> = {
    tcp: '6',
    udp: '17',
    icmp: '1',
    sctp: '132',
    gre: '47',
    esp: '50',
  };
  const one = (s: string | null | undefined) => (s ? [s] : []);
  $effect(() => {
    source = one(v.source);
    destination = one(v.destination);
    app = one(v.app);
    user = one(v.user);
    from = one(v.from);
    to = one(v.to);
    port = v.port ?? '';
    protocol = numbers[v.protocol?.toLowerCase() ?? ''] ?? v.protocol ?? '6';
    category = v.category ?? '';
    if (v.user || v.from || v.to || v.category) more = true;
  });

  // One line, as written in the search field, becomes the fields.
  $effect(() => {
    const line = v.q;
    if (!line) return;
    void attempt('app.search', { text: line }).then((found) => {
      const hit = found?.find((s) => s.type === 'flow');
      if (hit?.type === 'flow') ask(hit.packet);
      else router.set({ q: null });
    });
  });

  function ask(p: Packet) {
    router.set({
      q: null,
      source: p.source,
      destination: p.destination,
      port: p.port ? String(p.port) : null,
      protocol: p.protocol === 6 ? null : String(p.protocol),
      app: p.application,
      user: p.user,
      category: p.category,
      from: p.from,
      to: p.to,
    });
  }

  const typed = (): Packet => ({
    source: source[0] ?? '',
    destination: destination[0] ?? '',
    protocol: Number(protocol) || 6,
    port: Number(port) || 0,
    application: app[0] ?? null,
    user: user[0] ?? null,
    category: category.trim() || null,
    from: from[0] ?? null,
    to: to[0] ?? null,
  });

  /** The session the address of this page names. */
  const packet = $derived<Packet | null>(
    v.source && v.destination && !v.q
      ? {
          source: v.source,
          destination: v.destination,
          protocol: Number(numbers[v.protocol?.toLowerCase() ?? ''] ?? v.protocol ?? 6) || 6,
          port: Number(v.port) || 0,
          application: v.app || null,
          user: v.user || null,
          category: v.category || null,
          from: v.from || null,
          to: v.to || null,
        }
      : null,
  );

  // ------------------------------------------------------------- where to ---

  const firewalls = $derived(firewallsOf(workspace.outline, workspace.target));
  const groups = $derived(new Set(firewalls.map((f) => f.group)).size);
  const mode = $derived<'one' | 'path'>(
    v.mode === 'one' || v.mode === 'path' ? v.mode : groups > 1 ? 'path' : 'one',
  );
  /** A log entry names its device by its source, a link by its serial number. */
  const through = $derived.by(() => {
    const serial = v.device?.split('/').at(-1);
    const byDevice = firewalls.find((f) => f.serial === serial);
    const active = firewalls.find((f) =>
      workspace.sources.some((s) => s.serial === f.serial && s.role === 'active'),
    );
    return firewalls.find((f) => f.id === v.through) ?? byDevice ?? active ?? firewalls[0];
  });
  const place = $derived<On | null>(
    workspace.on
      ? through
        ? { ...workspace.on, target: { type: 'device', serial: through.serial, vsys: through.vsys } }
        : workspace.on
      : null,
  );
  const live = $derived(v.live === 'yes' && !!workspace.live);
  const askRoutes = $derived(workspace.live ? () => router.set({ live: 'yes' }) : undefined);

  const single = query('trace.packet', () =>
    packet && place && mode === 'one' ? { on: place, packet, liveRoutes: live } : null,
  );
  const path = query('trace.path', () =>
    packet && workspace.on && mode === 'path' ? { on: workspace.on, packet, liveRoutes: live } : null,
  );
  let hop = $state(0);
  // Where it stops is what people came for.
  $effect(() => {
    const p = path.data;
    hop = p && p.outcome !== 'allowed' ? p.hops.length - 1 : 0;
  });

  const values = $derived(
    Object.fromEntries(Object.entries(v).filter(([k]) => !['at', 'on', 'q'].includes(k))),
  );
  $effect(() => {
    const summary =
      mode === 'one' ? single.data?.trace.summary : path.data ? `${path.data.ending}` : undefined;
    if (summary && packet) {
      trail.add({ kind: 'trace', title: flow(packet), text: summary, path: 'trace', values });
    }
  });

  const seen = $derived(
    packet && mode === 'path' && path.data
      ? path.data.hops.map((h) => {
          const f =
            firewalls.find((x) => x.serial === h.serial) ??
            workspace.outline?.devices.find((d) => d.serial === h.serial);
          return { ...h, name: f?.name || h.device };
        })
      : [],
  );
  /** Goes on to a request for this session, in the place whose policy refuses it. */
  function request(p: Packet, serial?: string, vsys?: string) {
    const at = workspace.target;
    const d = workspace.outline?.devices.find((x) => x.serial === serial);
    const group = d?.systems.find(([name]) => name === vsys)?.[1];
    const there = at?.type === 'device' ? at.serial === serial && at.vsys === vsys : at?.name === group;
    const other =
      group && !there && workspace.on
        ? workspace.link({ ...workspace.on, target: { type: 'scope', name: group } })
        : {};
    const kind = { 6: 'tcp', 17: 'udp', 132: 'sctp' }[p.protocol];
    router.go('change/request', {
      ...other,
      ...toValues({
        ...nothing(),
        from: one(p.from),
        to: one(p.to),
        source: [p.source],
        destination: [p.destination],
        applications: one(p.application),
        services: kind && p.port ? [`${kind}/${p.port}`] : [],
        users: one(p.user),
      }),
    });
  }

  const sourceOf = (serial: string) =>
    workspace.sources.find((s) => s.serial === serial && s.id.includes('/'))?.id ?? null;
</script>

<Page title="Trace" about={workspace.on ? workspace.place : undefined}>
  <Open>
    {#snippet children(on)}
      <form
        class="flex shrink-0 flex-col gap-3 border-b border-line p-4"
        onsubmit={(e) => {
          e.preventDefault();
          ask(typed());
        }}
      >
        <div
          class="grid grid-cols-2 items-end gap-3 @4xl:grid-cols-[1.4fr_auto_1.4fr_6rem_6.5rem_1.2fr_auto]"
        >
          <Field label="From" group>
            <Tokens label="From" field="address" single placeholder="10.10.20.15" bind:values={source} />
          </Field>
          <Button
            kind="quiet"
            class="hidden @4xl:inline-flex"
            icon={ArrowRightLeft}
            hint="Swap the two ends"
            onclick={() => ([source, destination] = [destination, source])}
          />
          <Field label="To" group>
            <Tokens label="To" field="address" single placeholder="10.20.40.10" bind:values={destination} />
          </Field>
          <Field label="Port">
            <input
              class="field num"
              inputmode="numeric"
              placeholder="443"
              bind:value={port}
              disabled={['1', '47', '50'].includes(protocol)}
            />
          </Field>
          <Field label="Protocol">
            <select class="field" bind:value={protocol}>
              <option value="6">TCP</option>
              <option value="17">UDP</option>
              <option value="1">ICMP</option>
              <option value="132">SCTP</option>
              <option value="47">GRE</option>
              <option value="50">ESP</option>
              {#if !['6', '17', '1', '132', '47', '50'].includes(protocol)}<option value={protocol}>
                  {protocol}
                </option>{/if}
            </select>
          </Field>
          <Field label="Application" group>
            <Tokens
              label="Application"
              field="application"
              single
              placeholder="from the port"
              bind:values={app}
            />
          </Field>
          <Button kind="main" type="submit" icon={RouteIcon} busy={single.loading || path.loading}>
            Trace
          </Button>
        </div>
        {#if more}
          <div class="grid grid-cols-2 gap-3 @4xl:grid-cols-4">
            <Field label="User" group><Tokens label="User" field="user" single bind:values={user} /></Field>
            <Field label="URL category">
              <input class="field" placeholder="any" bind:value={category} />
            </Field>
            <Field label="Zone it comes from" group>
              <Tokens
                label="Zone it comes from"
                field="zone"
                single
                placeholder="from the routes"
                bind:values={from}
              />
            </Field>
            <Field label="Zone it goes to" group>
              <Tokens
                label="Zone it goes to"
                field="zone"
                single
                placeholder="from the routes"
                bind:values={to}
              />
            </Field>
          </div>
        {/if}
        <div class="flex flex-wrap items-center gap-3">
          <Choice
            label="How far to follow"
            value={mode}
            options={[
              { value: 'one', name: 'One firewall' },
              { value: 'path', name: 'The whole way' },
            ]}
            onchange={(m) => router.set({ mode: m })}
          />
          {#if mode === 'one' && firewalls.length > 1}
            <label class="flex items-center gap-2 text-sm">
              <span class="text-soft">through</span>
              <select
                class="field w-auto"
                value={through?.id}
                onchange={(e) => router.set({ through: e.currentTarget.value })}
              >
                {#each firewalls as f (f.id)}<option value={f.id}>{f.name}</option>{/each}
              </select>
            </label>
          {/if}
          {#if workspace.live && (mode === 'path' || through)}
            <Switch checked={live} onchange={(x) => router.set({ live: x ? 'yes' : null })}>
              {mode === 'path' ? 'Use the routing tables they have now' : 'Use the routing table it has now'}
            </Switch>
          {/if}
          <Button small kind="quiet" icon={SlidersHorizontal} pressed={more} onclick={() => (more = !more)}>
            User, URL and zones
          </Button>
          <span class="flex-1"></span>
          {#if packet && (single.data || path.data)}
            {const asked = $derived(packet)}
            <Export
              small
              name="trace-{packet.source}-{packet.destination}"
              subject={() =>
                mode === 'path'
                  ? { type: 'path', request: { on, packet: asked, liveRoutes: live } }
                  : place && { type: 'trace', request: { on: place, packet: asked, liveRoutes: live } }}
            />
          {/if}
        </div>
      </form>

      <div class="scroll min-h-0 flex-1">
        {#if !packet}
          <Empty
            icon={RouteIcon}
            title="Follow one session through the firewall"
            text="You see every decision on the way: the route, translation, the rule that decides, and the rules that almost did."
          />
        {:else if mode === 'one'}
          <Loaded of={single} lines={8}>
            {#snippet children(t)}
              <TraceView
                trace={t.trace}
                on={place ?? on}
                device={t.device}
                liveRoutes={t.liveRoutes}
                onagain={ask}
                onlive={live ? undefined : askRoutes}
                onrequest={() => request(t.trace.packet, through?.serial, through?.vsys)}
              />
            {/snippet}
          </Loaded>
        {:else}
          <Loaded of={path} lines={8}>
            {#snippet children(p)}
              <div class="border-b border-line px-4 py-3">
                <div class="flex flex-wrap items-center gap-1.5">
                  <span class="font-mono text-xs">{packet.source}</span>
                  {#each seen as h, i (i)}
                    {#if h.gap}
                      <span class="flex items-center gap-1 text-warn" {@attach tip(h.gap)}>
                        <Ellipsis size={14} /><span class="sr-only">{h.gap}</span>
                      </span>
                    {/if}
                    <ChevronRight size={14} class="text-faint" />
                    <button
                      type="button"
                      class="flex items-center gap-2 rounded-md border px-2.5 py-1 text-sm {i === hop
                        ? 'border-accent bg-accent-wash font-medium'
                        : 'border-line bg-panel hover:bg-raised'}"
                      aria-pressed={i === hop}
                      onclick={() => (hop = i)}
                    >
                      {h.name}
                      <Badge tone={outcomeTone[h.trace.outcome]}>{h.trace.outcome}</Badge>
                    </button>
                  {/each}
                  <ChevronRight size={14} class="text-faint" />
                  <span class="font-mono text-xs {p.outcome === 'allowed' ? '' : 'text-faint line-through'}">
                    {packet.destination}
                  </span>
                </div>
                <p class="mt-2 mb-0 text-sm text-soft">
                  {plural(p.hops.length, 'firewall')} on the way. {p.ending}
                  {#each seen.filter((h) => h.gap) as h (h.serial)}<span class="text-warn">
                      {h.gap}
                    </span>{/each}
                  {#if live}{#each seen.filter((h) => !h.liveRoutes && sourceOf(h.serial)) as h (h.serial)}
                      <span class="text-warn">
                        {h.name} did not tell its routes, so the configured ones count.
                      </span>
                    {/each}{/if}
                </p>
              </div>
              {const h = $derived(seen[hop])}
              {#if h}
                <TraceView
                  trace={h.trace}
                  on={{ ...on, target: { type: 'device', serial: h.serial, vsys: h.vsys } }}
                  device={sourceOf(h.serial)}
                  liveRoutes={h.liveRoutes}
                  onagain={ask}
                  onlive={live ? undefined : askRoutes}
                  onrequest={() => request(h.trace.packet, h.serial, h.vsys)}
                />
              {/if}
            {/snippet}
          </Loaded>
        {/if}
      </div>
    {/snippet}
  </Open>
</Page>
