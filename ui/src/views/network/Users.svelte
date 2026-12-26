<script lang="ts">
  // Do rules that name users really match? And who is where.
  import { untrack } from 'svelte';
  import type { RemoteUser, UserMapping, UserRule } from '$lib/contract';
  import { device } from '$lib/device.svelte';
  import { count, duration, firstOf, moment, plural, ruleKey, stamp } from '$lib/format';
  import { inspector } from '$lib/inspector.svelte';
  import { finder } from '$lib/ip';
  import { action, query } from '$lib/query.svelte';
  import { href, router } from '$lib/router.svelte';
  import { asDocument, narrowed, type Column, type Sort } from '$lib/rows.svelte';
  import { trail } from '$lib/trail.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import DeviceBar from '../../parts/DeviceBar.svelte';
  import Export from '../../parts/Export.svelte';
  import Badge from '../../ui/Badge.svelte';
  import Choice from '../../ui/Choice.svelte';
  import Empty from '../../ui/Empty.svelte';
  import FaultNote from '../../ui/FaultNote.svelte';
  import Notice from '../../ui/Notice.svelte';
  import Spinner from '../../ui/Spinner.svelte';
  import Table from '../../ui/Table.svelte';

  type View = 'rules' | 'mapped' | 'remote';
  const live = $derived(workspace.firewalls.length > 0);
  const view = $derived<View>(
    live && (router.values.view === 'mapped' || router.values.view === 'remote')
      ? router.values.view
      : 'rules',
  );
  let find = $state('');
  let sort = $state<Sort | null>(null);
  const fits = $derived(finder(find));

  const rules = query('network.userRules', () => (view === 'rules' ? workspace.on : null));
  const agents = query('device.facts', () =>
    view !== 'remote' && device.firewall ? { source: device.firewall, parts: ['agents'] } : null,
  );
  const mapped = query('network.userMappings', () => (view === 'mapped' && device.firewall) || null);
  const remote = query('network.remoteUsers', () => (view === 'remote' && device.firewall) || null);

  const works = (state: string) => /^(conn|connected|up|ok)/i.test(state) && !/not/i.test(state);
  const lost = $derived((agents.data?.agents ?? []).filter((a) => !works(a.state)));
  const enabled = $derived((rules.data?.rules ?? []).filter((r) => !r.disabled));
  const silent = $derived(enabled.filter((r) => r.hits === 0));
  const counted = $derived(rules.data?.counted ?? false);
  // Without a match so far, but some firewall was not counted.
  const unsure = $derived(counted && rules.data?.uncounted.length ? enabled.filter((r) => !r.hits) : []);
  // Whether they match is the question of this page, so it asks by itself, once.
  const counting = action('policy.readHits', { quiet: true });
  let tried = '';
  $effect(() => {
    const on = workspace.on;
    if (view !== 'rules' || !on || !workspace.live || !enabled.length || counted) return;
    const key = JSON.stringify(on);
    if (tried === key) return;
    tried = key;
    untrack(() => void counting.run(on).then((done) => done && rules.refresh()));
  });
  const ruleRows = $derived(
    (rules.data?.rules ?? []).filter((r) =>
      fits(`${r.rule.name} ${r.users.join(' ')} ${r.from.join(' ')}`, []),
    ),
  );
  const mappedRows = $derived(
    (mapped.data ?? []).filter((m) => fits(`${m.address} ${m.user} ${m.source} ${m.vsys}`, [m.address])),
  );
  const remoteRows = $derived(
    (remote.data ?? []).filter((m) =>
      fits(`${m.user} ${m.computer} ${m.client} ${m.address} ${m.publicAddress} ${m.region ?? ''}`, [
        m.address,
        m.publicAddress,
      ]),
    ),
  );

  const ruleColumns: Column<UserRule>[] = [
    { id: 'rule', name: 'Rule', width: 220, grow: 2, text: (r) => r.rule.name },
    { id: 'users', name: 'Users', width: 220, grow: 2, text: (r) => r.users.join(', ') },
    { id: 'from', name: 'From', width: 150, grow: 1, text: (r) => r.from.join(', ') },
    {
      id: 'hits',
      name: 'Matches',
      width: 100,
      end: true,
      text: (r) => (r.hits === null ? '' : count(r.hits)),
      sort: (r) => r.hits,
      hint: 'How often the rule has matched since the counters were last reset',
    },
    {
      id: 'state',
      name: '',
      width: 110,
      text: (r) => (r.disabled ? 'disabled' : r.hits === 0 ? 'never matched' : ''),
    },
  ];
  const mappedColumns: Column<UserMapping>[] = [
    { id: 'address', name: 'Address', width: 150, grow: 1, mono: true, text: (m) => m.address },
    { id: 'user', name: 'User', width: 220, grow: 2, text: (m) => m.user },
    { id: 'source', name: 'Source', width: 120, text: (m) => m.source },
    {
      id: 'expires',
      name: 'Times out in',
      width: 120,
      end: true,
      text: (m) => duration(m.expires),
      exact: { name: 'Seconds until timeout', text: (m) => m.expires },
      sort: (m) => m.expires,
    },
    { id: 'vsys', name: 'System', width: 90, text: (m) => m.vsys },
  ];
  const remoteColumns: Column<RemoteUser>[] = [
    { id: 'user', name: 'User', width: 180, grow: 1, text: (m) => m.user },
    { id: 'computer', name: 'Computer', width: 150, grow: 1, text: (m) => m.computer },
    { id: 'address', name: 'Tunnel address', width: 130, mono: true, text: (m) => m.address },
    { id: 'public', name: 'Public address', width: 130, mono: true, text: (m) => m.publicAddress },
    { id: 'region', name: 'Region', width: 75, text: (m) => m.region },
    { id: 'client', name: 'System', width: 180, grow: 1, text: (m) => m.client },
    { id: 'version', name: 'Client', width: 90, text: (m) => m.version },
    { id: 'tunnel', name: 'Tunnel', width: 90, text: (m) => m.tunnel },
    {
      id: 'since',
      name: 'Since',
      width: 140,
      end: true,
      text: (m) => (m.since ? moment(m.since * 1000) : ''),
      exact: { text: (m) => (m.since ? stamp(m.since * 1000) : '') },
      sort: (m) => m.since,
    },
  ];
  const place = $derived(view === 'rules' ? workspace.place : workspace.sourceName(device.firewall));

  $effect(() => {
    if (!rules.data || !rules.data.rules.length) return;
    trail.add({
      kind: 'network',
      title: 'Checked rules for users',
      text: `${plural(enabled.length, 'rule')} for users in ${workspace.place}${counted && !unsure.length ? `, ${count(silent.length)} never matched` : ''}`,
      path: 'network/users',
    });
  });
</script>

{#snippet options()}
  {#if live}
    <Choice
      label="Show"
      value={view}
      onchange={(v) => router.set({ view: v === 'rules' ? null : v })}
      options={[
        { value: 'rules', name: 'User rules' },
        { value: 'mapped', name: 'User mappings' },
        { value: 'remote', name: 'GlobalProtect' },
      ]}
    />
  {/if}
{/snippet}
{#snippet save()}
  <Export
    name="users-{place}"
    subject={(data) => {
      const about = narrowed(place, find);
      const lab = view === 'rules' ? workspace.isLab : workspace.fromLab(device.firewall);
      return {
        type: 'given',
        document:
          view === 'rules'
            ? asDocument('Rules for users', about, lab, ruleColumns, ruleRows, { data, sort })
            : view === 'mapped'
              ? asDocument('Known users', about, lab, mappedColumns, mappedRows, { data, sort })
              : asDocument('Remote users', about, lab, remoteColumns, remoteRows, { data, sort }),
      };
    }}
  />
{/snippet}

{#if view === 'rules'}
  <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2">
    {@render options()}
    <input class="field w-64" placeholder="Find" aria-label="Find a rule" bind:value={find} />
    <span class="flex-1"></span>
    {@render save()}
  </div>
  {#if !workspace.on}
    <Empty
      title="No policy is open"
      text="Open a configuration at the top left to see its rules for users."
    />
  {:else if rules.error}<div class="p-4"><FaultNote fault={rules.error} retry={rules.refresh} /></div>
  {:else}
    {#if rules.data?.rules.length}
      <div class="flex flex-col gap-2 border-b border-line px-4 py-3 text-sm">
        <p class="text m-0">
          {plural(enabled.length, 'rule names', 'rules name')} users or groups in {workspace.place}{#if counted}.
            {#if silent.length}
              <span class="font-medium text-warn">{count(silent.length)} of them never matched.</span>
            {:else if unsure.length}
              {count(unsure.length)} of them did not match where matches were counted, but may be in use elsewhere.
              Not counted: {firstOf(rules.data.uncounted, 4)}.
            {:else}Every one of them matches.{/if}
          {:else if counting.busy}. Asking the firewalls how often they match <Spinner size={13} />
          {:else}. How often they match is not known for this configuration.
          {/if}
          {#if rules.data.mapped}{plural(rules.data.mapped, 'address has', 'addresses have')} a known user.{/if}
        </p>
        {#if rules.data.blindZones.length}
          <Notice
            tone="warn"
            title="Users are not looked up in {plural(rules.data.blindZones.length, 'zone')}"
          >
            Rules expect users in {rules.data.blindZones.join(', ')}, but “Enable User Identification” is off
            there. These rules can never match.
            <a class="link" href={href('policy/zones')}>Show the zones</a>
          </Notice>
        {/if}
        {#if lost.length}
          <Notice tone="bad" title="{plural(lost.length, 'User-ID agent')} cannot be reached">
            {lost.map((a) => `${a.name} (${a.host})`).join(', ')}. No new users are learned until this works
            again.
            <a class="link" href={href('diagnose', { id: 'users-unknown', source: device.firewall })}>
              Find out why
            </a>
          </Notice>
        {/if}
      </div>
    {/if}
    <Table
      name="user-rules"
      label="Rules for users"
      rows={ruleRows}
      columns={ruleColumns}
      bind:sort
      id={(r) => ruleKey(r.rule.at)}
      cells={{ state }}
      look={(r) => (r.disabled ? 'text-faint' : undefined)}
      onselect={(r) => workspace.on && inspector.rule(workspace.on, r.rule, true)}
      onopen={(r) => router.go('policy', { rule: ruleKey(r.rule.at) })}
    >
      {#snippet empty()}
        <Empty
          title={rules.loading
            ? 'Reading the rules'
            : find
              ? 'No rule matches'
              : 'No rule names users or groups'}
        />
      {/snippet}
    </Table>
  {/if}
{:else if view === 'mapped'}
  <DeviceBar of={mapped} bind:find placeholder="An address or a user">
    {@render options()}
    {#snippet actions()}{@render save()}{/snippet}
  </DeviceBar>
  {#if agents.data?.agents?.length}
    <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-2 text-sm">
      <span class="text-soft">Learned through</span>
      {#each agents.data.agents as a (a.name)}
        <Badge
          tone={works(a.state) ? 'good' : 'bad'}
          hint="{a.host}{a.version ? `, ${a.version}` : ''}: {a.state}"
        >
          {a.name}
        </Badge>
      {/each}
    </div>
  {/if}
  {#if mapped.error}<div class="p-4"><FaultNote fault={mapped.error} retry={mapped.refresh} /></div>
  {:else}
    <Table
      name="user-mappings"
      label="Known users"
      rows={mappedRows}
      columns={mappedColumns}
      bind:sort
      id={(m) => `${m.vsys} ${m.address}`}
    >
      {#snippet empty()}
        <Empty title={mapped.loading ? 'Reading the users' : 'No address has a known user'} />
      {/snippet}
    </Table>
    <div class="num border-t border-line px-4 py-1.5 text-xs text-soft">
      {plural(mappedRows.length, 'address', 'addresses')}
    </div>
  {/if}
{:else}
  <DeviceBar of={remote} bind:find placeholder="An address, a user or a computer">
    {@render options()}
    {#snippet actions()}{@render save()}{/snippet}
  </DeviceBar>
  {#if remote.error}<div class="p-4"><FaultNote fault={remote.error} retry={remote.refresh} /></div>
  {:else}
    <Table
      name="remote-users"
      label="Remote users"
      rows={remoteRows}
      columns={remoteColumns}
      bind:sort
      id={(m) => `${m.user} ${m.computer} ${m.address}`}
    >
      {#snippet empty()}
        <Empty
          title={remote.loading ? 'Reading the users' : 'Nobody is connected'}
          text={remote.loading
            ? undefined
            : 'These are people who are connected to this firewall with GlobalProtect.'}
        />
      {/snippet}
    </Table>
    <div class="num border-t border-line px-4 py-1.5 text-xs text-soft">
      {plural(remoteRows.length, 'person', 'people')}
    </div>
  {/if}
{/if}

{#snippet state(r: UserRule)}
  {#if r.disabled}<Badge>disabled</Badge>
  {:else if r.hits === 0}<Badge tone="warn">never matched</Badge>{/if}
{/snippet}
