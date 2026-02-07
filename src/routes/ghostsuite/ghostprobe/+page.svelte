<script lang="ts">
	import { api } from '$lib/api/ghostsuite';
	import type { QuickPingResponse, TracerouteConfig, TracerouteResult, MtuConfig, MtuResult, PortTestConfig, PortTestResult, HopResult, MtuMethod } from '$lib/api/ghostsuite';

	// Tab state
	let activeTab: 'ping' | 'traceroute' | 'mtu' | 'ports' = 'ping';

	// Loading/Error states
	let pingLoading = false, traceLoading = false, mtuLoading = false, portsLoading = false;
	let pingError = '', traceError = '', mtuError = '', portsError = '';

	// Ping state
	let pingTarget = '', pingCount = 4;
	let pingResult: QuickPingResponse | null = null;

	// Traceroute state
	let traceTarget = '', traceMaxHops = 30, traceTimeout = 3000;
	let traceResult: TracerouteResult | null = null;

	// MTU state
	let mtuTarget = '', mtuMin = 576, mtuMax = 1500, mtuMethod: MtuMethod = 'binary_search';
	let mtuResult: MtuResult | null = null;

	// Port test state
	let portTarget = '', portInput = '22,80,443', portTcp = true, portUdp = false, portBanner = true;
	let portResult: PortTestResult | null = null;

	const tabIcons: Record<string, string> = { ping: '📡', traceroute: '🛤️', mtu: '📏', ports: '🔌' };

	async function runPing() {
		if (!pingTarget.trim()) { pingError = 'Enter a target'; return; }
		pingLoading = true; pingError = ''; pingResult = null;
		try { pingResult = await api.ghostprobe.quickPing(pingTarget.trim(), pingCount); }
		catch (e) { pingError = e instanceof Error ? e.message : 'Ping failed'; }
		finally { pingLoading = false; }
	}

	async function runTraceroute() {
		if (!traceTarget.trim()) { traceError = 'Enter a target'; return; }
		traceLoading = true; traceError = ''; traceResult = null;
		try { traceResult = await api.ghostprobe.traceroute({ target: traceTarget.trim(), max_hops: traceMaxHops, queries_per_hop: 3, timeout_ms: traceTimeout, interval_ms: 1000, packet_size: 64, continuous: false }); }
		catch (e) { traceError = e instanceof Error ? e.message : 'Traceroute failed'; }
		finally { traceLoading = false; }
	}

	async function runMtuDiscovery() {
		if (!mtuTarget.trim()) { mtuError = 'Enter a target'; return; }
		mtuLoading = true; mtuError = ''; mtuResult = null;
		try { mtuResult = await api.ghostprobe.discoverMtu({ target: mtuTarget.trim(), min_mtu: mtuMin, max_mtu: mtuMax, timeout_ms: 3000, method: mtuMethod }); }
		catch (e) { mtuError = e instanceof Error ? e.message : 'MTU discovery failed'; }
		finally { mtuLoading = false; }
	}

	async function runPortTest() {
		if (!portTarget.trim()) { portsError = 'Enter a target'; return; }
		if (!portTcp && !portUdp) { portsError = 'Select TCP or UDP'; return; }
		const ports = portInput.split(',').map(p => parseInt(p.trim())).filter(p => !isNaN(p) && p > 0 && p < 65536);
		if (ports.length === 0) { portsError = 'Enter valid ports'; return; }
		portsLoading = true; portsError = ''; portResult = null;
		try { portResult = await api.ghostprobe.testPorts({ target: portTarget.trim(), ports, tcp: portTcp, udp: portUdp, timeout_ms: 3000, banner_grab: portBanner }); }
		catch (e) { portsError = e instanceof Error ? e.message : 'Port test failed'; }
		finally { portsLoading = false; }
	}

	function formatLatency(ms: number | null | undefined): string { return ms == null ? '*' : `${ms.toFixed(1)}ms`; }
	function getPortStatusColor(status: string): string { const c: Record<string, string> = { open: '#00ff88', closed: '#ff4466', filtered: '#ffaa00', open_filtered: '#ffaa00' }; return c[status] || '#666'; }
	function getHopDisplay(hop: HopResult): string { return hop.ip || '*'; }
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="pulse-rings">
			{#each Array(5) as _, i}<div class="ring" style="--ring-index: {i}"></div>{/each}
		</div>
		<div class="signal-dots">
			{#each Array(12) as _, i}<div class="dot" style="--dot-index: {i}"></div>{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
			<div class="title-group">
				<div class="probe-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="probeGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="2s" repeatCount="indefinite"/></stop>
								<stop offset="100%" style="stop-color:#00ff88"><animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="2s" repeatCount="indefinite"/></stop>
							</linearGradient>
						</defs>
						<circle cx="50" cy="50" r="40" fill="none" stroke="url(#probeGrad)" stroke-width="2" opacity="0.3"/>
						<circle cx="50" cy="50" r="30" fill="none" stroke="url(#probeGrad)" stroke-width="2" opacity="0.5"/>
						<circle cx="50" cy="50" r="20" fill="none" stroke="url(#probeGrad)" stroke-width="2" opacity="0.7"/>
						<circle cx="50" cy="50" r="8" fill="url(#probeGrad)"><animate attributeName="r" values="6;10;6" dur="1.5s" repeatCount="indefinite"/></circle>
						<line x1="50" y1="10" x2="50" y2="25" stroke="url(#probeGrad)" stroke-width="2"/>
						<line x1="50" y1="75" x2="50" y2="90" stroke="url(#probeGrad)" stroke-width="2"/>
						<line x1="10" y1="50" x2="25" y2="50" stroke="url(#probeGrad)" stroke-width="2"/>
						<line x1="75" y1="50" x2="90" y2="50" stroke="url(#probeGrad)" stroke-width="2"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST PROBE</h1>
					<span class="page-subtitle">NETWORK PROBING & DIAGNOSTICS</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['ping', 'traceroute', 'mtu', 'ports'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => activeTab = tab}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'mtu' ? 'MTU DISCOVERY' : tab === 'ports' ? 'PORT TEST' : tab.toUpperCase()}</span>
				<div class="tab-glow"></div>
			</button>
		{/each}
	</nav>

	<div class="content">
		<!-- Ping Tab -->
		{#if activeTab === 'ping'}
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">📡</span><h3>QUICK PING</h3></div>
				<div class="form-content">
					<div class="form-row">
						<div class="form-group flex-1"><label>TARGET</label><input type="text" class="cyber-input" bind:value={pingTarget} placeholder="hostname or IP" on:keydown={(e) => e.key === 'Enter' && runPing()} /></div>
						<div class="form-group"><label>COUNT</label><input type="number" class="cyber-input small" bind:value={pingCount} min="1" max="100" /></div>
						<div class="form-group"><button class="action-btn" on:click={runPing} disabled={pingLoading}>{pingLoading ? '⏳ PINGING...' : '▶ PING'}</button></div>
					</div>
					{#if pingError}<div class="error-msg">{pingError}</div>{/if}
				</div>
			</div>

			{#if pingResult}
				<div class="panel result-panel">
					<div class="panel-header"><span class="panel-icon">📊</span><h3>RESULTS</h3></div>
					<div class="result-summary">
						<div class="summary-item"><span class="label">TARGET</span><span class="value mono">{pingResult.target}</span></div>
						<div class="summary-item"><span class="label">RESOLVED</span><span class="value mono">{pingResult.resolved_ip}</span></div>
						<div class="summary-item"><span class="label">STATUS</span><span class="value" class:success={pingResult.reachable} class:failure={!pingResult.reachable}>{pingResult.reachable ? '✓ REACHABLE' : '✗ UNREACHABLE'}</span></div>
					</div>

					{#if pingResult.latency}
						<div class="stats-grid">
							<div class="stat-card" style="--stat-color: #00ff88"><div class="stat-glow"></div><span class="stat-value">{pingResult.latency.min.toFixed(1)}ms</span><span class="stat-label">MIN</span></div>
							<div class="stat-card" style="--stat-color: #00ffff"><div class="stat-glow"></div><span class="stat-value">{pingResult.latency.avg.toFixed(1)}ms</span><span class="stat-label">AVG</span></div>
							<div class="stat-card" style="--stat-color: #ff00ff"><div class="stat-glow"></div><span class="stat-value">{pingResult.latency.max.toFixed(1)}ms</span><span class="stat-label">MAX</span></div>
							<div class="stat-card" style="--stat-color: #ffaa00"><div class="stat-glow"></div><span class="stat-value">{pingResult.latency.jitter.toFixed(1)}ms</span><span class="stat-label">JITTER</span></div>
						</div>
					{/if}

					{#if pingResult.loss}
						<div class="loss-bar"><span class="loss-info">Packets: {pingResult.loss.sent} sent, {pingResult.loss.received} received, {pingResult.loss.lost} lost</span><span class="loss-percent" class:high-loss={pingResult.loss.loss_percent > 10}>{pingResult.loss.loss_percent.toFixed(1)}% loss</span></div>
					{/if}

					<table class="cyber-table">
						<thead><tr><th>SEQ</th><th>STATUS</th><th>RTT</th><th>TTL</th></tr></thead>
						<tbody>
							{#each pingResult.responses as response, i}
								<tr class:timeout={response.status === 'timeout'} style="--row-index: {i}">
									<td>{response.seq + 1}</td>
									<td class="status" class:success={response.status === 'success'} class:timeout={response.status === 'timeout'}>{response.status.toUpperCase()}</td>
									<td class="rtt">{formatLatency(response.rtt_ms)}</td>
									<td>{response.ttl ?? '*'}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}

		<!-- Traceroute Tab -->
		{:else if activeTab === 'traceroute'}
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">🛤️</span><h3>TRACEROUTE</h3></div>
				<div class="form-content">
					<div class="form-row">
						<div class="form-group flex-1"><label>TARGET</label><input type="text" class="cyber-input" bind:value={traceTarget} placeholder="hostname or IP" on:keydown={(e) => e.key === 'Enter' && runTraceroute()} /></div>
						<div class="form-group"><label>MAX HOPS</label><input type="number" class="cyber-input small" bind:value={traceMaxHops} min="1" max="64" /></div>
						<div class="form-group"><label>TIMEOUT</label><input type="number" class="cyber-input small" bind:value={traceTimeout} min="100" max="10000" step="100" /></div>
						<div class="form-group"><button class="action-btn" on:click={runTraceroute} disabled={traceLoading}>{traceLoading ? '⏳ TRACING...' : '▶ TRACE'}</button></div>
					</div>
					{#if traceError}<div class="error-msg">{traceError}</div>{/if}
				</div>
			</div>

			{#if traceResult}
				<div class="panel result-panel">
					<div class="panel-header"><span class="panel-icon">🗺️</span><h3>TRACE TO {traceResult.target.original} ({traceResult.target.resolved_ip})</h3></div>
					<table class="cyber-table">
						<thead><tr><th>HOP</th><th>ADDRESS</th><th>MIN</th><th>AVG</th><th>MAX</th><th>LOSS</th></tr></thead>
						<tbody>
							{#each traceResult.hops as hop, i}
								<tr class:target-hop={hop.is_target} style="--row-index: {i}">
									<td class="hop-num">{hop.ttl}</td>
									<td class="hop-addr">{getHopDisplay(hop)}{#if hop.is_target}<span class="target-badge">TARGET</span>{/if}</td>
									<td class="rtt">{hop.latency.samples.length > 0 ? formatLatency(hop.latency.min) : '*'}</td>
									<td class="rtt">{hop.latency.samples.length > 0 ? formatLatency(hop.latency.avg) : '*'}</td>
									<td class="rtt">{hop.latency.samples.length > 0 ? formatLatency(hop.latency.max) : '*'}</td>
									<td class:high-loss={hop.loss.loss_percent > 10}>{hop.loss.loss_percent.toFixed(0)}%</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}

		<!-- MTU Tab -->
		{:else if activeTab === 'mtu'}
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">📏</span><h3>PATH MTU DISCOVERY</h3></div>
				<div class="form-content">
					<div class="form-row">
						<div class="form-group flex-1"><label>TARGET</label><input type="text" class="cyber-input" bind:value={mtuTarget} placeholder="hostname or IP" on:keydown={(e) => e.key === 'Enter' && runMtuDiscovery()} /></div>
						<div class="form-group"><label>MIN MTU</label><input type="number" class="cyber-input small" bind:value={mtuMin} min="68" max="1500" /></div>
						<div class="form-group"><label>MAX MTU</label><input type="number" class="cyber-input small" bind:value={mtuMax} min="576" max="9000" /></div>
						<div class="form-group"><label>METHOD</label><select class="cyber-select" bind:value={mtuMethod}><option value="binary_search">Binary Search</option><option value="linear_down">Linear Down</option><option value="linear_up">Linear Up</option></select></div>
						<div class="form-group"><button class="action-btn" on:click={runMtuDiscovery} disabled={mtuLoading}>{mtuLoading ? '⏳ DISCOVERING...' : '▶ DISCOVER'}</button></div>
					</div>
					{#if mtuError}<div class="error-msg">{mtuError}</div>{/if}
				</div>
			</div>

			{#if mtuResult}
				<div class="panel result-panel">
					<div class="panel-header"><span class="panel-icon">📊</span><h3>MTU RESULTS</h3></div>
					<div class="mtu-display">
						<span class="mtu-label">DISCOVERED MTU</span>
						<span class="mtu-value">{mtuResult.discovered_mtu ?? '?'}<span class="mtu-unit">bytes</span></span>
					</div>
					<div class="mtu-meta"><span>Target: {mtuResult.target.original} ({mtuResult.target.resolved_ip})</span><span>Probes: {mtuResult.probes.length}</span></div>
					<h4 class="section-title">PROBE RESULTS</h4>
					<div class="probe-grid">
						{#each mtuResult.probes as probe, i}
							<div class="probe-item" class:success={probe.success} class:failure={!probe.success} style="--probe-index: {i}">
								<span class="probe-size">{probe.size}</span>
								<span class="probe-status">{probe.success ? '✓' : '✗'}</span>
							</div>
						{/each}
					</div>
				</div>
			{/if}

		<!-- Port Test Tab -->
		{:else if activeTab === 'ports'}
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">🔌</span><h3>PORT TEST</h3></div>
				<div class="form-content">
					<div class="form-row">
						<div class="form-group flex-1"><label>TARGET</label><input type="text" class="cyber-input" bind:value={portTarget} placeholder="hostname or IP" on:keydown={(e) => e.key === 'Enter' && runPortTest()} /></div>
						<div class="form-group flex-1"><label>PORTS</label><input type="text" class="cyber-input" bind:value={portInput} placeholder="22,80,443" /></div>
					</div>
					<div class="form-row options-row">
						<label class="checkbox-label"><input type="checkbox" bind:checked={portTcp} /><span>TCP</span></label>
						<label class="checkbox-label"><input type="checkbox" bind:checked={portUdp} /><span>UDP</span></label>
						<label class="checkbox-label"><input type="checkbox" bind:checked={portBanner} /><span>Banner Grab</span></label>
						<button class="action-btn" on:click={runPortTest} disabled={portsLoading}>{portsLoading ? '⏳ TESTING...' : '▶ TEST PORTS'}</button>
					</div>
					{#if portsError}<div class="error-msg">{portsError}</div>{/if}
				</div>
			</div>

			{#if portResult}
				<div class="panel result-panel">
					<div class="panel-header"><span class="panel-icon">📊</span><h3>PORT RESULTS FOR {portResult.target.original}</h3></div>
					<div class="port-summary">
						<span class="port-count open">{portResult.probes.filter(p => p.status === 'open').length} OPEN</span>
						<span class="port-count closed">{portResult.probes.filter(p => p.status === 'closed').length} CLOSED</span>
						<span class="port-count filtered">{portResult.probes.filter(p => p.status === 'filtered' || p.status === 'open_filtered').length} FILTERED</span>
					</div>
					<table class="cyber-table">
						<thead><tr><th>PORT</th><th>PROTO</th><th>STATUS</th><th>SERVICE</th><th>RTT</th><th>BANNER</th></tr></thead>
						<tbody>
							{#each portResult.probes as probe, i}
								<tr style="--row-index: {i}">
									<td class="port-num">{probe.port}</td>
									<td class="proto">{probe.protocol.toUpperCase()}</td>
									<td><span class="port-status" style="--status-color: {getPortStatusColor(probe.status)}">{probe.status.toUpperCase()}</span></td>
									<td class="service">{probe.service ?? '-'}</td>
									<td class="rtt">{probe.rtt_ms ? `${probe.rtt_ms.toFixed(1)}ms` : '-'}</td>
									<td class="banner" title={probe.banner ?? ''}>{probe.banner ? (probe.banner.length > 40 ? probe.banner.slice(0, 40) + '...' : probe.banner) : '-'}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		{/if}
	</div>
</div>

<style>
	/* Base */
	.page { min-height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

	/* Cyber Background */
	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%); background-size: 50px 50px; }
	.pulse-rings { position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); }
	.ring { position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); border: 1px solid rgba(0, 255, 255, 0.15); border-radius: 50%; width: calc(150px + var(--ring-index) * 120px); height: calc(150px + var(--ring-index) * 120px); animation: ringPulse 3s ease-out infinite; animation-delay: calc(var(--ring-index) * 0.4s); }
	@keyframes ringPulse { 0% { transform: translate(-50%, -50%) scale(0.8); opacity: 0.5; } 100% { transform: translate(-50%, -50%) scale(1.2); opacity: 0; } }
	.signal-dots { position: absolute; inset: 0; }
	.dot { position: absolute; width: 4px; height: 4px; background: #00ff88; border-radius: 50%; left: calc(var(--dot-index) * 8% + 5%); top: calc(50% + sin(var(--dot-index)) * 20%); animation: dotBlink 2s ease-in-out infinite; animation-delay: calc(var(--dot-index) * 0.15s); }
	@keyframes dotBlink { 0%, 100% { opacity: 0.2; transform: scale(1); } 50% { opacity: 0.8; transform: scale(1.5); } }

	/* Header */
	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ffff, #00ff88, #00ffff, transparent); box-shadow: 0 0 20px #00ffff; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 1rem 2rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 255, 0.05); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #00ffff; text-decoration: none; font-size: 0.75rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 255, 0.15); border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.3); }
	.title-group { display: flex; align-items: center; gap: 1rem; }
	.probe-icon { width: 45px; height: 45px; }
	.probe-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6)); }
	.page-title { font-size: 1.5rem; font-weight: 900; letter-spacing: 4px; margin: 0; background: linear-gradient(135deg, #00ffff, #00ff88); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.55rem; letter-spacing: 3px; color: #666; display: block; margin-top: 2px; }

	/* Tabs */
	.tabs { display: flex; gap: 0.25rem; padding: 0 2rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1.25rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.tab:hover { color: #888; }
	.tab.active { color: #00ffff; text-shadow: 0 0 10px #00ffff; }
	.tab-icon { font-size: 1rem; }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ffff; box-shadow: 0 0 10px #00ffff; opacity: 0; transition: opacity 0.3s ease; }
	.tab.active .tab-glow { opacity: 1; }

	/* Content */
	.content { padding: 1.5rem 2rem; position: relative; z-index: 10; }

	/* Panels */
	.panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 12px; overflow: hidden; margin-bottom: 1.5rem; }
	.panel-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 255, 0.05); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.panel-header h3 { flex: 1; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; margin: 0; }
	.panel-icon { font-size: 1rem; }

	/* Forms */
	.form-content { padding: 1.25rem; }
	.form-row { display: flex; gap: 1rem; align-items: flex-end; flex-wrap: wrap; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group.flex-1 { flex: 1; min-width: 200px; }
	.form-group label { font-size: 0.6rem; letter-spacing: 2px; color: #666; }
	.cyber-input, .cyber-select { padding: 0.65rem 0.9rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.9rem; outline: none; transition: all 0.3s ease; }
	.cyber-input.small { width: 90px; }
	.cyber-input:focus, .cyber-select:focus { border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.2); }
	.cyber-select { cursor: pointer; }
	.cyber-select option { background: #0a0a15; }
	.options-row { margin-top: 0.75rem; }
	.checkbox-label { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; font-size: 0.8rem; color: #888; }
	.checkbox-label input { accent-color: #00ffff; }
	.action-btn { padding: 0.65rem 1.5rem; background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(0, 255, 136, 0.2)); border: 1px solid #00ffff; border-radius: 6px; color: #00ffff; font-family: inherit; font-size: 0.75rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; white-space: nowrap; }
	.action-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(0, 255, 136, 0.3)); box-shadow: 0 0 20px rgba(0, 255, 255, 0.3); }
	.action-btn:disabled { opacity: 0.6; cursor: not-allowed; }
	.error-msg { margin-top: 1rem; padding: 0.75rem; background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); border-radius: 6px; color: #ff6b6b; font-size: 0.8rem; }

	/* Result Summary */
	.result-summary { display: flex; flex-wrap: wrap; gap: 1.5rem; padding: 1rem 1.25rem; border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.summary-item { display: flex; flex-direction: column; gap: 0.25rem; }
	.summary-item .label { font-size: 0.55rem; letter-spacing: 1px; color: #555; }
	.summary-item .value { font-size: 0.9rem; color: #e0e0e0; }
	.summary-item .value.mono { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.summary-item .value.success { color: #00ff88; }
	.summary-item .value.failure { color: #ff4466; }

	/* Stats Grid */
	.stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 1rem; padding: 1rem 1.25rem; }
	.stat-card { position: relative; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px; padding: 0.75rem; text-align: center; }
	.stat-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: var(--stat-color); box-shadow: 0 0 10px var(--stat-color); border-radius: 8px 8px 0 0; }
	.stat-value { font-size: 1.25rem; font-weight: 700; color: var(--stat-color); display: block; }
	.stat-label { font-size: 0.55rem; letter-spacing: 1px; color: #555; display: block; margin-top: 0.25rem; }

	/* Loss Bar */
	.loss-bar { display: flex; justify-content: space-between; padding: 0.75rem 1.25rem; background: rgba(0, 0, 0, 0.2); }
	.loss-info { color: #888; font-size: 0.8rem; }
	.loss-percent { color: #00ff88; font-weight: 600; }
	.loss-percent.high-loss { color: #ff4466; }

	/* Tables */
	.cyber-table { width: 100%; border-collapse: collapse; font-size: 0.8rem; }
	.cyber-table th { padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.4); text-align: left; font-size: 0.6rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; border-bottom: 1px solid rgba(0, 255, 255, 0.2); }
	.cyber-table td { padding: 0.6rem 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); font-family: 'Share Tech Mono', monospace; }
	.cyber-table tbody tr { transition: background 0.2s ease; animation: rowFade 0.3s ease-out forwards; animation-delay: calc(var(--row-index) * 0.03s); opacity: 0; }
	@keyframes rowFade { from { opacity: 0; } to { opacity: 1; } }
	.cyber-table tbody tr:hover { background: rgba(0, 255, 255, 0.05); }
	.cyber-table tbody tr.target-hop { background: rgba(0, 255, 136, 0.1); }
	.cyber-table tbody tr.timeout td { color: #555; }
	.status.success { color: #00ff88; }
	.status.timeout { color: #ff4466; }
	.rtt { color: #00ffff; }
	.hop-num { color: #ff00ff; font-weight: 600; }
	.hop-addr { color: #00ffff; }
	.target-badge { display: inline-flex; margin-left: 0.5rem; padding: 0.15rem 0.4rem; background: rgba(0, 255, 136, 0.2); border: 1px solid #00ff88; border-radius: 4px; font-size: 0.55rem; font-weight: 700; color: #00ff88; letter-spacing: 1px; }
	.high-loss { color: #ff4466; }

	/* MTU Display */
	.mtu-display { display: flex; flex-direction: column; align-items: center; padding: 1.5rem; background: rgba(0, 255, 136, 0.05); border-bottom: 1px solid rgba(0, 255, 136, 0.1); }
	.mtu-label { font-size: 0.6rem; letter-spacing: 2px; color: #666; margin-bottom: 0.5rem; }
	.mtu-value { font-size: 2.5rem; font-weight: 900; color: #00ff88; text-shadow: 0 0 30px rgba(0, 255, 136, 0.5); }
	.mtu-unit { font-size: 0.8rem; margin-left: 0.5rem; color: #666; }
	.mtu-meta { display: flex; justify-content: center; gap: 2rem; padding: 0.75rem; color: #555; font-size: 0.75rem; }
	.section-title { font-size: 0.65rem; letter-spacing: 2px; color: #666; margin: 0; padding: 0.75rem 1.25rem 0.5rem; }
	.probe-grid { display: flex; flex-wrap: wrap; gap: 0.5rem; padding: 0 1.25rem 1.25rem; }
	.probe-item { display: flex; flex-direction: column; align-items: center; padding: 0.5rem 0.75rem; background: rgba(0, 0, 0, 0.3); border-radius: 6px; min-width: 55px; animation: probeFade 0.2s ease-out forwards; animation-delay: calc(var(--probe-index) * 0.02s); opacity: 0; }
	@keyframes probeFade { from { opacity: 0; transform: scale(0.9); } to { opacity: 1; transform: scale(1); } }
	.probe-item.success { border: 1px solid rgba(0, 255, 136, 0.3); }
	.probe-item.failure { border: 1px solid rgba(255, 68, 102, 0.3); }
	.probe-size { font-family: 'Share Tech Mono', monospace; font-size: 0.8rem; color: #e0e0e0; }
	.probe-status { font-size: 0.7rem; margin-top: 0.25rem; }
	.probe-item.success .probe-status { color: #00ff88; }
	.probe-item.failure .probe-status { color: #ff4466; }

	/* Port Summary */
	.port-summary { display: flex; gap: 1.5rem; padding: 1rem 1.25rem; border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.port-count { font-weight: 700; font-size: 0.85rem; }
	.port-count.open { color: #00ff88; }
	.port-count.closed { color: #ff4466; }
	.port-count.filtered { color: #ffaa00; }
	.port-num { color: #ff00ff; font-weight: 600; }
	.proto { color: #888; }
	.port-status { display: inline-flex; padding: 0.15rem 0.4rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--status-color); border-radius: 4px; font-size: 0.6rem; font-weight: 600; color: var(--status-color); letter-spacing: 1px; }
	.service { color: #00ffff; }
	.banner { color: #666; font-size: 0.7rem; max-width: 200px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

	/* Responsive */
	@media (max-width: 900px) { .stats-grid { grid-template-columns: repeat(2, 1fr); } }
	@media (max-width: 768px) {
		.header-content { padding: 1rem; }
		.content { padding: 1rem; }
		.tabs { padding: 0 1rem; }
		.tab { padding: 0.6rem 0.75rem; }
		.tab-text { display: none; }
		.form-row { flex-direction: column; }
		.form-group.flex-1 { min-width: 100%; }
		.action-btn { width: 100%; }
	}
</style>
