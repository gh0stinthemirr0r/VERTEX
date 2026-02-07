<script lang="ts">
	import { onMount } from 'svelte';
	import { api, type SnmpTarget, type SnmpQueryResult, type VarBind, type InterfaceStats, type SnmpVersion } from '$lib/api/ghostsuite';

	let mounted = false;
	let loading = false;
	let error: string | null = null;
	let success: string | null = null;

	// Target configuration
	let address = '';
	let port = 161;
	let version: SnmpVersion = 'V2c';
	let community = 'public';
	let timeoutMs = 5000;

	// Operation mode
	let activeTab: 'query' | 'walk' | 'system' | 'interfaces' = 'system';

	// Query state
	let oids = '.1.3.6.1.2.1.1.1.0';
	let queryResult: SnmpQueryResult | null = null;

	// Walk state
	let walkOid = '.1.3.6.1.2.1.1';
	let walkResults: VarBind[] = [];
	let maxWalkObjects = 100;

	// System info
	let systemInfo: SnmpQueryResult | null = null;

	// Interface stats
	let interfaces: InterfaceStats[] = [];

	// Well-known OIDs
	let wellKnownOids: [string, string][] = [];

	const tabIcons: Record<string, string> = { system: '🖥️', interfaces: '🌐', query: '🔍', walk: '🚶' };

	function buildTarget(): SnmpTarget {
		return { id: crypto.randomUUID(), name: address, address, port, version, credentials: { type: 'community', community }, timeout_ms: timeoutMs, retries: 2 };
	}

	async function runQuery() {
		if (!address) { error = 'Enter a target address'; return; }
		loading = true; error = null; success = null; queryResult = null;
		try { const oidList = oids.split(/[\n,;]/).map(o => o.trim()).filter(o => o); queryResult = await api.ghostsnmp.get(buildTarget(), oidList); success = `Query completed in ${queryResult.request_time_ms.toFixed(2)}ms`; }
		catch (e: any) { error = `Query failed: ${e.message || e}`; } finally { loading = false; }
	}

	async function runWalk() {
		if (!address) { error = 'Enter a target address'; return; }
		loading = true; error = null; success = null; walkResults = [];
		try { walkResults = await api.ghostsnmp.walk(buildTarget(), walkOid, maxWalkObjects); success = `Walk completed: ${walkResults.length} objects found`; }
		catch (e: any) { error = `Walk failed: ${e.message || e}`; } finally { loading = false; }
	}

	async function getSystemInfo() {
		if (!address) { error = 'Enter a target address'; return; }
		loading = true; error = null; success = null; systemInfo = null;
		try { systemInfo = await api.ghostsnmp.getSystemInfo(buildTarget()); success = `System info retrieved in ${systemInfo.request_time_ms.toFixed(2)}ms`; }
		catch (e: any) { error = `Failed to get system info: ${e.message || e}`; } finally { loading = false; }
	}

	async function pollInterfaces() {
		if (!address) { error = 'Enter a target address'; return; }
		loading = true; error = null; success = null; interfaces = [];
		try { interfaces = await api.ghostsnmp.pollInterfaces(buildTarget()); success = `Retrieved ${interfaces.length} interfaces`; }
		catch (e: any) { error = `Failed to poll interfaces: ${e.message || e}`; } finally { loading = false; }
	}

	function formatValue(binding: VarBind): string {
		const v = binding.value;
		switch (v.type) {
			case 'integer': return String(v.value);
			case 'display_string': return v.value;
			case 'octet_string': return v.value.map((b: number) => String.fromCharCode(b)).join('');
			case 'ip_address': return v.value;
			case 'counter32': case 'counter64': case 'gauge32': return String(v.value);
			case 'time_ticks': return `${v.value} (${(v.value / 360000).toFixed(2)} hours)`;
			case 'object_id': return '.' + v.value[0].join('.');
			case 'null': return 'NULL';
			case 'no_such_object': return 'noSuchObject';
			case 'no_such_instance': return 'noSuchInstance';
			case 'end_of_mib_view': return 'endOfMibView';
			default: return JSON.stringify(v);
		}
	}

	function formatOid(oid: { 0: number[] }): string { return '.' + oid[0].join('.'); }
	function formatSpeed(speed: number): string { if (speed >= 1e9) return `${(speed / 1e9).toFixed(1)} Gbps`; if (speed >= 1e6) return `${(speed / 1e6).toFixed(1)} Mbps`; if (speed >= 1e3) return `${(speed / 1e3).toFixed(1)} Kbps`; return `${speed} bps`; }
	function formatBytes(bytes: number): string { if (bytes >= 1073741824) return `${(bytes / 1073741824).toFixed(2)} GB`; if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(2)} MB`; if (bytes >= 1024) return `${(bytes / 1024).toFixed(2)} KB`; return `${bytes} B`; }
	function insertOid(oid: string) { oids = oid; }

	async function loadWellKnownOids() { try { wellKnownOids = await api.ghostsnmp.getWellKnownOids(); } catch (e) { console.error(e); } }

	onMount(async () => { mounted = true; await loadWellKnownOids(); });
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="broadcast-waves">
			{#each Array(6) as _, i}<div class="wave" style="--wave-index: {i}"></div>{/each}
		</div>
		<div class="signal-dots">
			{#each Array(20) as _, i}<div class="signal" style="--sig-index: {i}"></div>{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
			<div class="title-group">
				<div class="snmp-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="snmpGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="2s" repeatCount="indefinite"/></stop>
								<stop offset="100%" style="stop-color:#00ff88"><animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="2s" repeatCount="indefinite"/></stop>
							</linearGradient>
						</defs>
						<circle cx="50" cy="50" r="8" fill="url(#snmpGrad)"><animate attributeName="r" values="6;10;6" dur="1.5s" repeatCount="indefinite"/></circle>
						<circle cx="50" cy="50" r="20" fill="none" stroke="url(#snmpGrad)" stroke-width="2" opacity="0.7"><animate attributeName="r" values="18;25;18" dur="2s" repeatCount="indefinite"/></circle>
						<circle cx="50" cy="50" r="35" fill="none" stroke="url(#snmpGrad)" stroke-width="1.5" opacity="0.4"><animate attributeName="r" values="32;40;32" dur="2.5s" repeatCount="indefinite"/></circle>
						<line x1="50" y1="15" x2="50" y2="30" stroke="url(#snmpGrad)" stroke-width="2"/>
						<line x1="50" y1="70" x2="50" y2="85" stroke="url(#snmpGrad)" stroke-width="2"/>
						<line x1="15" y1="50" x2="30" y2="50" stroke="url(#snmpGrad)" stroke-width="2"/>
						<line x1="70" y1="50" x2="85" y2="50" stroke="url(#snmpGrad)" stroke-width="2"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST SNMP</h1>
					<span class="page-subtitle">SNMP SWISS ARMY KNIFE • QUERY • WALK • MONITOR</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Alerts -->
	{#if error}
		<div class="alert alert-error"><span class="alert-icon">⚠️</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>✕</button></div>
	{/if}
	{#if success}
		<div class="alert alert-success"><span class="alert-icon">✓</span><span class="alert-text">{success}</span><button class="alert-close" on:click={() => success = null}>✕</button></div>
	{/if}

	<div class="content">
		<!-- Target Config Panel -->
		<div class="panel config-panel">
			<div class="panel-header"><span class="panel-icon">🎯</span><h3>TARGET CONFIGURATION</h3></div>
			<div class="config-form">
				<div class="form-row">
					<div class="form-group flex-1"><label>TARGET ADDRESS</label><input type="text" class="cyber-input" bind:value={address} placeholder="192.168.1.1 or hostname" /></div>
					<div class="form-group small"><label>PORT</label><input type="number" class="cyber-input" bind:value={port} /></div>
				</div>
				<div class="form-row">
					<div class="form-group"><label>SNMP VERSION</label><select class="cyber-select" bind:value={version}><option value="V1">SNMPv1</option><option value="V2c">SNMPv2c</option></select></div>
					<div class="form-group flex-1"><label>COMMUNITY STRING</label><input type="text" class="cyber-input" bind:value={community} placeholder="public" /></div>
					<div class="form-group small"><label>TIMEOUT (MS)</label><input type="number" class="cyber-input" bind:value={timeoutMs} /></div>
				</div>
			</div>
		</div>

		<!-- Tabs -->
		<nav class="tabs">
			{#each ['system', 'interfaces', 'query', 'walk'] as tab}
				<button class="tab" class:active={activeTab === tab} on:click={() => activeTab = tab}>
					<span class="tab-icon">{tabIcons[tab]}</span>
					<span class="tab-text">{tab === 'system' ? 'SYSTEM INFO' : tab === 'interfaces' ? 'INTERFACES' : tab.toUpperCase()}</span>
					<div class="tab-glow"></div>
				</button>
			{/each}
		</nav>

		<!-- System Info Tab -->
		{#if activeTab === 'system'}
			<div class="panel">
				<div class="panel-header">
					<span class="panel-icon">🖥️</span><h3>SYSTEM INFORMATION</h3>
					<button class="action-btn" on:click={getSystemInfo} disabled={loading || !address}>{#if loading}<span class="spinner"></span>{:else}▶{/if} GET INFO</button>
				</div>
				{#if systemInfo}
					<div class="info-grid">
						{#each systemInfo.bindings as binding, i}
							<div class="info-card" style="--card-index: {i}">
								<div class="info-label">{binding.name || formatOid(binding.oid)}</div>
								<div class="info-value">{formatValue(binding)}</div>
							</div>
						{/each}
					</div>
				{:else}
					<div class="empty-state"><span class="empty-icon">🖥️</span><span>Enter a target and click "Get Info"</span></div>
				{/if}
			</div>
		{/if}

		<!-- Interfaces Tab -->
		{#if activeTab === 'interfaces'}
			<div class="panel">
				<div class="panel-header">
					<span class="panel-icon">🌐</span><h3>INTERFACE STATISTICS</h3>
					<button class="action-btn" on:click={pollInterfaces} disabled={loading || !address}>{#if loading}<span class="spinner"></span>{:else}🔄{/if} POLL</button>
				</div>
				{#if interfaces.length > 0}
					<div class="iface-grid">
						{#each interfaces as iface, i}
							<div class="iface-card" class:up={iface.oper_status === 'Up'} class:down={iface.oper_status === 'Down'} style="--card-index: {i}">
								<div class="iface-header">
									<span class="iface-name">{iface.description || `Interface ${iface.index}`}</span>
									<span class="iface-status" class:status-up={iface.oper_status === 'Up'}>{iface.oper_status}</span>
								</div>
								<div class="iface-details">
									<div class="detail"><span class="detail-label">SPEED</span><span class="detail-value">{formatSpeed(iface.speed)}</span></div>
									<div class="detail"><span class="detail-label">MTU</span><span class="detail-value">{iface.mtu}</span></div>
									<div class="detail"><span class="detail-label">MAC</span><span class="detail-value mono">{iface.phys_address || 'N/A'}</span></div>
								</div>
								<div class="iface-counters">
									<div class="counter in"><span class="counter-label">IN</span><span class="counter-value">{formatBytes(iface.in_octets)}</span><span class="counter-errors">{iface.in_errors} errors</span></div>
									<div class="counter out"><span class="counter-label">OUT</span><span class="counter-value">{formatBytes(iface.out_octets)}</span><span class="counter-errors">{iface.out_errors} errors</span></div>
								</div>
							</div>
						{/each}
					</div>
				{:else}
					<div class="empty-state"><span class="empty-icon">🌐</span><span>Click "Poll" to retrieve interfaces</span></div>
				{/if}
			</div>
		{/if}

		<!-- Query Tab -->
		{#if activeTab === 'query'}
			<div class="panel">
				<div class="panel-header">
					<span class="panel-icon">🔍</span><h3>SNMP GET QUERY</h3>
					<button class="action-btn" on:click={runQuery} disabled={loading || !address}>{#if loading}<span class="spinner"></span>{:else}▶{/if} RUN QUERY</button>
				</div>
				<div class="query-form">
					<div class="form-group"><label>OIDs (comma or newline separated)</label><textarea class="cyber-input textarea" bind:value={oids} rows="3" placeholder=".1.3.6.1.2.1.1.1.0"></textarea></div>
					{#if wellKnownOids.length > 0}
						<div class="quick-oids">
							<label>QUICK OIDs:</label>
							<div class="oid-buttons">{#each wellKnownOids as [name, oid]}<button class="oid-btn" on:click={() => insertOid(oid)}>{name}</button>{/each}</div>
						</div>
					{/if}
				</div>
				{#if queryResult}
					<table class="cyber-table">
						<thead><tr><th>OID</th><th>NAME</th><th>TYPE</th><th>VALUE</th></tr></thead>
						<tbody>
							{#each queryResult.bindings as binding, i}
								<tr style="--row-index: {i}"><td class="oid">{formatOid(binding.oid)}</td><td>{binding.name || '-'}</td><td><span class="type-badge">{binding.value.type}</span></td><td class="value">{formatValue(binding)}</td></tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</div>
		{/if}

		<!-- Walk Tab -->
		{#if activeTab === 'walk'}
			<div class="panel">
				<div class="panel-header">
					<span class="panel-icon">🚶</span><h3>SNMP WALK</h3>
					<button class="action-btn" on:click={runWalk} disabled={loading || !address}>{#if loading}<span class="spinner"></span>{:else}▶{/if} RUN WALK</button>
				</div>
				<div class="walk-form">
					<div class="form-row">
						<div class="form-group flex-1"><label>ROOT OID</label><input type="text" class="cyber-input" bind:value={walkOid} placeholder=".1.3.6.1.2.1.1" /></div>
						<div class="form-group small"><label>MAX OBJECTS</label><input type="number" class="cyber-input" bind:value={maxWalkObjects} /></div>
					</div>
				</div>
				{#if walkResults.length > 0}
					<div class="walk-count">{walkResults.length} objects found</div>
					<table class="cyber-table">
						<thead><tr><th>OID</th><th>NAME</th><th>TYPE</th><th>VALUE</th></tr></thead>
						<tbody>
							{#each walkResults as binding, i}
								<tr style="--row-index: {i}"><td class="oid">{formatOid(binding.oid)}</td><td>{binding.name || '-'}</td><td><span class="type-badge">{binding.value.type}</span></td><td class="value">{formatValue(binding)}</td></tr>
							{/each}
						</tbody>
					</table>
				{:else if !loading}
					<div class="empty-state small"><span class="empty-icon">🚶</span><span>Enter a root OID and click "Run Walk"</span></div>
				{/if}
			</div>
		{/if}
	</div>
</div>

<style>
	/* Base */
	.page { min-height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

	/* Cyber Background */
	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%); background-size: 50px 50px; }
	.broadcast-waves { position: absolute; top: 30%; left: 10%; }
	.wave { position: absolute; border: 1px solid rgba(0, 255, 255, 0.15); border-radius: 50%; animation: broadcast 3s ease-out infinite; animation-delay: calc(var(--wave-index) * 0.4s); }
	.wave:nth-child(odd) { border-color: rgba(0, 255, 136, 0.12); }
	@keyframes broadcast { 0% { width: 20px; height: 20px; opacity: 0.6; transform: translate(-50%, -50%); } 100% { width: 400px; height: 400px; opacity: 0; transform: translate(-50%, -50%); } }
	.signal-dots { position: absolute; inset: 0; }
	.signal { position: absolute; width: 3px; height: 3px; background: #00ff88; border-radius: 50%; left: calc(var(--sig-index) * 5% + 2%); top: calc(20% + var(--sig-index) * 3%); animation: signalBlink 2s ease-in-out infinite; animation-delay: calc(var(--sig-index) * 0.1s); }
	@keyframes signalBlink { 0%, 100% { opacity: 0.1; transform: scale(0.8); } 50% { opacity: 0.7; transform: scale(1.3); } }

	/* Header */
	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ffff, #00ff88, #00ffff, transparent); box-shadow: 0 0 20px #00ffff; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 1rem 2rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 255, 0.05); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #00ffff; text-decoration: none; font-size: 0.75rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 255, 0.15); border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.3); }
	.title-group { display: flex; align-items: center; gap: 1rem; }
	.snmp-icon { width: 45px; height: 45px; }
	.snmp-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6)); }
	.page-title { font-size: 1.5rem; font-weight: 900; letter-spacing: 4px; margin: 0; background: linear-gradient(135deg, #00ffff, #00ff88); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 3px; color: #555; display: block; margin-top: 2px; }

	/* Alerts */
	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1.25rem; margin: 1rem 2rem 0; border-radius: 8px; font-size: 0.85rem; }
	.alert-error { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); }
	.alert-error .alert-icon, .alert-error .alert-text { color: #ff6b6b; }
	.alert-success { background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.3); }
	.alert-success .alert-icon, .alert-success .alert-text { color: #00ff88; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1.2rem; cursor: pointer; opacity: 0.7; }
	.alert-close:hover { opacity: 1; }

	/* Content */
	.content { padding: 1.5rem 2rem; position: relative; z-index: 10; }

	/* Panels */
	.panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 12px; overflow: hidden; margin-bottom: 1.5rem; }
	.panel-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 255, 0.05); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.panel-header h3 { flex: 1; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; margin: 0; }
	.panel-icon { font-size: 1rem; }

	/* Forms */
	.config-form, .query-form, .walk-form { padding: 1.25rem; }
	.form-row { display: flex; gap: 1rem; margin-bottom: 1rem; }
	.form-row:last-child { margin-bottom: 0; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group.flex-1 { flex: 1; }
	.form-group.small { width: 100px; }
	.form-group label { font-size: 0.55rem; letter-spacing: 2px; color: #555; }
	.cyber-input, .cyber-select { padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; outline: none; transition: all 0.3s ease; }
	.cyber-input:focus, .cyber-select:focus { border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.2); }
	.cyber-input.textarea { resize: vertical; min-height: 60px; }
	.cyber-select { cursor: pointer; }
	.cyber-select option { background: #0a0a15; }

	/* Action Button */
	.action-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(0, 255, 136, 0.2)); border: 1px solid #00ffff; border-radius: 6px; color: #00ffff; font-family: inherit; font-size: 0.7rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.action-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(0, 255, 136, 0.3)); box-shadow: 0 0 20px rgba(0, 255, 255, 0.3); }
	.action-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.spinner { width: 12px; height: 12px; border: 2px solid rgba(0, 255, 255, 0.3); border-top-color: #00ffff; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	/* Tabs */
	.tabs { display: flex; gap: 0.25rem; margin-bottom: 1.5rem; background: rgba(10, 10, 20, 0.8); border-radius: 10px; padding: 0.25rem; }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; flex: 1; justify-content: center; padding: 0.75rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; border-radius: 8px; transition: all 0.3s ease; }
	.tab:hover { color: #888; background: rgba(0, 255, 255, 0.05); }
	.tab.active { color: #00ffff; background: rgba(0, 255, 255, 0.1); }
	.tab-icon { font-size: 1rem; }
	.tab-glow { position: absolute; bottom: 0; left: 10%; right: 10%; height: 2px; background: #00ffff; box-shadow: 0 0 10px #00ffff; opacity: 0; transition: opacity 0.3s ease; border-radius: 2px; }
	.tab.active .tab-glow { opacity: 1; }

	/* Info Grid */
	.info-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 1rem; padding: 1.25rem; }
	.info-card { background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 10px; padding: 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.info-label { font-size: 0.6rem; letter-spacing: 1px; color: #00ffff; margin-bottom: 0.5rem; text-transform: uppercase; }
	.info-value { font-size: 0.9rem; color: #e0e0e0; word-break: break-word; line-height: 1.4; }

	/* Interface Grid */
	.iface-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 1rem; padding: 1.25rem; }
	.iface-card { background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 10px; padding: 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; transition: all 0.3s ease; }
	.iface-card.up { border-left: 3px solid #00ff88; }
	.iface-card.down { border-left: 3px solid #ff4466; }
	.iface-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.75rem; }
	.iface-name { font-weight: 700; color: #fff; font-size: 0.9rem; }
	.iface-status { padding: 0.2rem 0.5rem; border-radius: 4px; font-size: 0.6rem; font-weight: 700; letter-spacing: 1px; background: rgba(255, 68, 102, 0.2); color: #ff4466; }
	.iface-status.status-up { background: rgba(0, 255, 136, 0.2); color: #00ff88; }
	.iface-details { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.5rem; margin-bottom: 0.75rem; padding-bottom: 0.75rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.detail { display: flex; flex-direction: column; gap: 0.15rem; }
	.detail-label { font-size: 0.5rem; color: #555; letter-spacing: 1px; }
	.detail-value { font-size: 0.75rem; color: #e0e0e0; }
	.detail-value.mono { font-family: 'Share Tech Mono', monospace; font-size: 0.65rem; color: #00ffff; }
	.iface-counters { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; }
	.counter { padding: 0.6rem; border-radius: 6px; display: flex; flex-direction: column; gap: 0.2rem; }
	.counter.in { background: rgba(0, 255, 255, 0.08); }
	.counter.out { background: rgba(170, 102, 255, 0.08); }
	.counter-label { font-size: 0.5rem; font-weight: 700; color: #555; letter-spacing: 1px; }
	.counter-value { font-size: 0.9rem; font-weight: 700; color: #fff; font-family: 'Share Tech Mono', monospace; }
	.counter.in .counter-value { color: #00ffff; }
	.counter.out .counter-value { color: #aa66ff; }
	.counter-errors { font-size: 0.55rem; color: #555; }

	/* Quick OIDs */
	.quick-oids { margin-top: 1rem; padding-top: 1rem; border-top: 1px solid rgba(255, 255, 255, 0.05); }
	.quick-oids label { font-size: 0.55rem; letter-spacing: 2px; color: #555; display: block; margin-bottom: 0.5rem; }
	.oid-buttons { display: flex; flex-wrap: wrap; gap: 0.5rem; }
	.oid-btn { padding: 0.35rem 0.75rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.15); border-radius: 4px; color: #888; font-size: 0.7rem; cursor: pointer; transition: all 0.2s ease; }
	.oid-btn:hover { border-color: #00ffff; color: #00ffff; }

	/* Tables */
	.cyber-table { width: 100%; border-collapse: collapse; font-size: 0.8rem; }
	.cyber-table th { padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.4); text-align: left; font-size: 0.6rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; border-bottom: 1px solid rgba(0, 255, 255, 0.2); }
	.cyber-table td { padding: 0.6rem 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); font-family: 'Share Tech Mono', monospace; }
	.cyber-table tbody tr { animation: rowFade 0.3s ease-out forwards; animation-delay: calc(var(--row-index) * 0.02s); opacity: 0; }
	@keyframes rowFade { from { opacity: 0; } to { opacity: 1; } }
	.cyber-table tbody tr:hover { background: rgba(0, 255, 255, 0.05); }
	.cyber-table .oid { color: #00ffff; font-size: 0.7rem; }
	.cyber-table .value { color: #00ff88; }
	.type-badge { display: inline-flex; padding: 0.15rem 0.4rem; background: rgba(170, 102, 255, 0.2); border: 1px solid rgba(170, 102, 255, 0.3); border-radius: 4px; font-size: 0.55rem; color: #aa66ff; letter-spacing: 1px; }
	.walk-count { padding: 0.5rem 1rem; font-size: 0.75rem; color: #00ff88; border-bottom: 1px solid rgba(0, 255, 255, 0.1); }

	/* Empty State */
	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 3rem; gap: 0.75rem; color: #444; }
	.empty-state.small { padding: 2rem; }
	.empty-icon { font-size: 2.5rem; opacity: 0.5; }

	/* Responsive */
	@media (max-width: 768px) {
		.header-content { padding: 1rem; }
		.content { padding: 1rem; }
		.form-row { flex-direction: column; }
		.form-group.small { width: 100%; }
		.tabs { flex-wrap: wrap; }
		.tab { flex: none; }
		.tab-text { display: none; }
		.iface-grid { grid-template-columns: 1fr; }
	}
</style>
