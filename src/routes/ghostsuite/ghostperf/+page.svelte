<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '$lib/api/ghostsuite';
	import type { GhostPerfTestConfig, GhostPerfTestResult, GhostPerfServerConfig, GhostPerfServerStatus, GhostPerfAgent, GhostPerfQoSProfile, GhostPerfBaseline, GhostPerfProtocol } from '$lib/api/ghostsuite';

	// UI State
	let activeTab: 'test' | 'server' | 'agents' | 'results' | 'baselines' | 'qos' = 'test';
	let loading = false;
	let error = '';

	// Test form
	let testConfig: GhostPerfTestConfig | null = null;
	let testTarget = '127.0.0.1';
	let testPort = 5201;
	let isRunningTest = false;
	let currentResult: GhostPerfTestResult | null = null;

	// Server
	let serverConfig: GhostPerfServerConfig | null = null;
	let serverStatus: GhostPerfServerStatus | null = null;
	let serverProtocol: GhostPerfProtocol = 'Tcp';

	// Agents
	let agents: GhostPerfAgent[] = [];
	let newAgentName = '';
	let newAgentAddress = '';
	let newAgentPort = 5201;
	let newAgentLocation = '';

	// Results
	let results: GhostPerfTestResult[] = [];
	let selectedResult: GhostPerfTestResult | null = null;

	// Baselines
	let baselines: GhostPerfBaseline[] = [];
	let selectedBaseline: GhostPerfBaseline | null = null;

	// QoS
	let qosProfiles: GhostPerfQoSProfile[] = [];
	let selectedQoSProfile: GhostPerfQoSProfile | null = null;

	const tabIcons: Record<string, string> = { test: '🚀', server: '🖥️', agents: '📡', results: '📊', baselines: '📈', qos: '🎯' };

	onMount(async () => { await Promise.all([loadDefaults(), loadServerStatus(), loadResults(), loadAgents(), loadBaselines(), loadQoSProfiles()]); });

	async function loadDefaults() { try { testConfig = await api.ghostperf.getDefaultConfig(); serverConfig = await api.ghostperf.getDefaultServerConfig(); } catch (e) { console.error(e); } }
	async function loadServerStatus() { try { serverStatus = await api.ghostperf.getServerStatus(); } catch (e) { console.error(e); } }
	async function loadResults() { try { results = await api.ghostperf.getResults(50); } catch (e) { console.error(e); } }
	async function loadAgents() { try { agents = await api.ghostperf.getAgents(); } catch (e) { console.error(e); } }
	async function loadBaselines() { try { baselines = await api.ghostperf.getBaselines(); } catch (e) { console.error(e); } }
	async function loadQoSProfiles() { try { qosProfiles = await api.ghostperf.getQoSProfiles(); } catch (e) { console.error(e); } }

	async function runTest() {
		if (!testConfig) return;
		isRunningTest = true; error = ''; currentResult = null;
		try { testConfig.target = { type: 'Server', address: testTarget, port: testPort }; currentResult = await api.ghostperf.runTest(testConfig); await loadResults(); }
		catch (e: any) { error = e.message || 'Test failed'; } finally { isRunningTest = false; }
	}

	async function startServer() { if (!serverConfig) return; loading = true; error = ''; try { await api.ghostperf.startServer(serverConfig, serverProtocol); await loadServerStatus(); } catch (e: any) { error = e.message; } finally { loading = false; } }
	async function stopServer() { loading = true; error = ''; try { await api.ghostperf.stopServer(); await loadServerStatus(); } catch (e: any) { error = e.message; } finally { loading = false; } }

	async function addAgent() {
		if (!newAgentName || !newAgentAddress) return;
		loading = true; error = '';
		try { await api.ghostperf.addAgent(newAgentName, newAgentAddress, newAgentPort, newAgentLocation || undefined); newAgentName = ''; newAgentAddress = ''; newAgentPort = 5201; newAgentLocation = ''; await loadAgents(); }
		catch (e: any) { error = e.message; } finally { loading = false; }
	}

	async function deleteAgent(id: string) { if (!confirm('Delete?')) return; try { await api.ghostperf.deleteAgent(id); await loadAgents(); } catch (e: any) { error = e.message; } }
	async function pingAgent(id: string) { try { const online = await api.ghostperf.pingAgent(id); await loadAgents(); alert(online ? 'Agent ONLINE' : 'Agent OFFLINE'); } catch (e: any) { error = e.message; } }
	async function deleteResult(id: string) { if (!confirm('Delete?')) return; try { await api.ghostperf.deleteResult(id); await loadResults(); if (selectedResult?.id === id) selectedResult = null; } catch (e: any) { error = e.message; } }
	async function deleteBaseline(id: string) { if (!confirm('Delete?')) return; try { await api.ghostperf.deleteBaseline(id); await loadBaselines(); if (selectedBaseline?.id === id) selectedBaseline = null; } catch (e: any) { error = e.message; } }

	function formatBandwidth(bps: number): string { if (bps >= 1e9) return `${(bps / 1e9).toFixed(2)} Gbps`; if (bps >= 1e6) return `${(bps / 1e6).toFixed(2)} Mbps`; if (bps >= 1e3) return `${(bps / 1e3).toFixed(2)} Kbps`; return `${bps.toFixed(0)} bps`; }
	function formatBytes(bytes: number): string { if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(2)} GB`; if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(2)} MB`; if (bytes >= 1e3) return `${(bytes / 1e3).toFixed(2)} KB`; return `${bytes} B`; }
	function formatDuration(secs: number): string { if (secs < 60) return `${secs.toFixed(1)}s`; if (secs < 3600) return `${Math.floor(secs / 60)}m ${(secs % 60).toFixed(0)}s`; return `${Math.floor(secs / 3600)}h ${Math.floor((secs % 3600) / 60)}m`; }
	function getStatusColor(status: string): string { const c: Record<string, string> = { Completed: '#00ff88', Running: '#00ffff', Failed: '#ff4466', Pending: '#ffaa00' }; return c[status] || '#666'; }
	function getAgentStatusColor(status: string): string { const c: Record<string, string> = { Online: '#00ff88', Offline: '#666', Busy: '#ffaa00', Error: '#ff4466' }; return c[status] || '#666'; }
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="speed-waves">
			{#each Array(6) as _, i}<div class="wave" style="--wave-index: {i}"></div>{/each}
		</div>
		<div class="data-particles">
			{#each Array(15) as _, i}<div class="particle" style="--p-index: {i}"></div>{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
			<div class="title-group">
				<div class="perf-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="perfGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="2s" repeatCount="indefinite"/></stop>
								<stop offset="100%" style="stop-color:#00ff88"><animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="2s" repeatCount="indefinite"/></stop>
							</linearGradient>
						</defs>
						<path d="M50 15 L85 50 L50 85 L15 50 Z" fill="none" stroke="url(#perfGrad)" stroke-width="3"/>
						<circle cx="50" cy="50" r="20" fill="none" stroke="url(#perfGrad)" stroke-width="2" opacity="0.5"/>
						<line x1="50" y1="30" x2="50" y2="50" stroke="url(#perfGrad)" stroke-width="3" stroke-linecap="round">
							<animateTransform attributeName="transform" type="rotate" from="0 50 50" to="360 50 50" dur="3s" repeatCount="indefinite"/>
						</line>
						<circle cx="50" cy="50" r="5" fill="url(#perfGrad)"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST PERF</h1>
					<span class="page-subtitle">BANDWIDTH & PERFORMANCE TESTING</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['test', 'server', 'agents', 'results', 'baselines', 'qos'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => activeTab = tab}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'qos' ? 'QOS' : tab.toUpperCase()}</span>
				<div class="tab-glow"></div>
			</button>
		{/each}
	</nav>

	<!-- Error -->
	{#if error}
		<div class="error-banner">
			<div class="error-pulse"></div>
			<span class="error-icon">⚠️</span>
			<span class="error-text">{error}</span>
			<button class="error-close" on:click={() => error = ''}>✕</button>
		</div>
	{/if}

	<div class="content">
		<!-- Run Test Tab -->
		{#if activeTab === 'test'}
			<div class="test-panel">
				<div class="panel">
					<div class="panel-header"><span class="panel-icon">🎯</span><h3>TEST CONFIGURATION</h3></div>
					{#if testConfig}
						<div class="form-grid">
							<div class="form-group"><label>TARGET HOST</label><input type="text" class="cyber-input" bind:value={testTarget} placeholder="IP or hostname" /></div>
							<div class="form-group"><label>PORT</label><input type="number" class="cyber-input" bind:value={testPort} /></div>
							<div class="form-group"><label>PROTOCOL</label><select class="cyber-select" bind:value={testConfig.protocol}><option value="Tcp">TCP</option><option value="Udp">UDP</option></select></div>
							<div class="form-group"><label>TEST TYPE</label><select class="cyber-select" bind:value={testConfig.test_type}><option value="Throughput">Throughput</option><option value="Latency">Latency</option><option value="Jitter">Jitter</option><option value="PacketLoss">Packet Loss</option><option value="QoS">QoS</option><option value="Comprehensive">Comprehensive</option></select></div>
							<div class="form-group"><label>DURATION (SEC)</label><input type="number" class="cyber-input" bind:value={testConfig.duration_secs} /></div>
							<div class="form-group"><label>STREAMS</label><input type="number" class="cyber-input" bind:value={testConfig.streams} /></div>
							<div class="form-group"><label>DIRECTION</label><select class="cyber-select" bind:value={testConfig.direction}><option value="Upload">Upload</option><option value="Download">Download</option><option value="Bidirectional">Bidirectional</option></select></div>
							<div class="form-group"><label>BUFFER SIZE</label><input type="number" class="cyber-input" bind:value={testConfig.buffer_size} /></div>
							{#if testConfig.protocol === 'Udp'}<div class="form-group"><label>UDP PACKET SIZE</label><input type="number" class="cyber-input" bind:value={testConfig.udp_packet_size} /></div>{/if}
							<div class="form-group"><label>TOS/DSCP</label><input type="number" class="cyber-input" bind:value={testConfig.tos} /></div>
						</div>
						<div class="form-actions">
							<button class="run-btn" on:click={runTest} disabled={isRunningTest}>
								{#if isRunningTest}<span class="spinner"></span> RUNNING...{:else}▶ RUN TEST{/if}
							</button>
						</div>
					{/if}
				</div>

				{#if currentResult}
					<div class="panel result-panel">
						<div class="panel-header"><span class="panel-icon">📊</span><h3>TEST RESULT</h3></div>
						<div class="stats-grid">
							<div class="stat-card" style="--stat-color: {getStatusColor(currentResult.status)}"><div class="stat-glow"></div><span class="stat-label">STATUS</span><span class="stat-value">{currentResult.status}</span></div>
							<div class="stat-card" style="--stat-color: #00ffff"><div class="stat-glow"></div><span class="stat-label">BANDWIDTH</span><span class="stat-value">{formatBandwidth(currentResult.summary.bits_per_second_send)}</span></div>
							<div class="stat-card" style="--stat-color: #ff00ff"><div class="stat-glow"></div><span class="stat-label">DATA SENT</span><span class="stat-value">{formatBytes(currentResult.summary.bytes_sent)}</span></div>
							<div class="stat-card" style="--stat-color: #ffaa00"><div class="stat-glow"></div><span class="stat-label">DURATION</span><span class="stat-value">{formatDuration(currentResult.duration_secs)}</span></div>
							{#if currentResult.summary.jitter_ms !== undefined}<div class="stat-card" style="--stat-color: #aa66ff"><div class="stat-glow"></div><span class="stat-label">JITTER</span><span class="stat-value">{currentResult.summary.jitter_ms.toFixed(2)} ms</span></div>{/if}
							{#if currentResult.summary.loss_percent !== undefined}<div class="stat-card" style="--stat-color: #ff4466"><div class="stat-glow"></div><span class="stat-label">LOSS</span><span class="stat-value">{currentResult.summary.loss_percent.toFixed(2)}%</span></div>{/if}
							{#if currentResult.summary.retransmits !== undefined}<div class="stat-card" style="--stat-color: #ff6600"><div class="stat-glow"></div><span class="stat-label">RETRANS</span><span class="stat-value">{currentResult.summary.retransmits}</span></div>{/if}
						</div>
						{#if currentResult.intervals.length > 0}
							<h4 class="section-title">INTERVALS</h4>
							<div class="table-wrap">
								<table class="cyber-table">
									<thead><tr><th>TIME</th><th>BANDWIDTH</th><th>TRANSFERRED</th>{#if currentResult.config.protocol === 'Udp'}<th>JITTER</th><th>LOST</th>{/if}</tr></thead>
									<tbody>
										{#each currentResult.intervals as interval, i}
											<tr style="--row-index: {i}"><td>{interval.start_secs.toFixed(1)}-{interval.end_secs.toFixed(1)}s</td><td class="bw">{formatBandwidth(interval.bits_per_second)}</td><td>{formatBytes(interval.bytes_transferred)}</td>{#if currentResult.config.protocol === 'Udp'}<td>{interval.jitter_ms?.toFixed(2) ?? '-'} ms</td><td>{interval.packets_lost ?? 0}</td>{/if}</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				{/if}
			</div>

		<!-- Server Tab -->
		{:else if activeTab === 'server'}
			<div class="server-panel">
				<div class="panel">
					<div class="panel-header"><span class="panel-icon">🖥️</span><h3>SERVER STATUS</h3></div>
					{#if serverStatus}
						<div class="server-status-display">
							<div class="status-indicator" class:running={serverStatus.running}>
								<div class="status-dot"></div>
								<span class="status-text">{serverStatus.running ? `RUNNING (${serverStatus.protocol})` : 'STOPPED'}</span>
							</div>
						</div>
					{/if}
				</div>
				{#if serverConfig}
					<div class="panel">
						<div class="panel-header"><span class="panel-icon">⚙️</span><h3>SERVER CONFIG</h3></div>
						<div class="form-grid">
							<div class="form-group"><label>BIND ADDRESS</label><input type="text" class="cyber-input" bind:value={serverConfig.bind_address} /></div>
							<div class="form-group"><label>PORT</label><input type="number" class="cyber-input" bind:value={serverConfig.port} /></div>
							<div class="form-group"><label>PROTOCOL</label><select class="cyber-select" bind:value={serverProtocol}><option value="Tcp">TCP</option><option value="Udp">UDP</option></select></div>
							<div class="form-group"><label>MAX STREAMS</label><input type="number" class="cyber-input" bind:value={serverConfig.max_streams} /></div>
							<div class="form-group"><label>IDLE TIMEOUT</label><input type="number" class="cyber-input" bind:value={serverConfig.idle_timeout_secs} /></div>
						</div>
						<div class="form-actions">
							{#if serverStatus?.running}
								<button class="stop-btn" on:click={stopServer} disabled={loading}>⏹ STOP SERVER</button>
							{:else}
								<button class="start-btn" on:click={startServer} disabled={loading}>▶ START SERVER</button>
							{/if}
						</div>
					</div>
				{/if}
			</div>

		<!-- Agents Tab -->
		{:else if activeTab === 'agents'}
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">➕</span><h3>ADD AGENT</h3></div>
				<div class="agent-form">
					<input type="text" class="cyber-input" bind:value={newAgentName} placeholder="Name" />
					<input type="text" class="cyber-input" bind:value={newAgentAddress} placeholder="Address" />
					<input type="number" class="cyber-input" bind:value={newAgentPort} placeholder="Port" />
					<input type="text" class="cyber-input" bind:value={newAgentLocation} placeholder="Location" />
					<button class="add-btn" on:click={addAgent} disabled={loading}>+ ADD</button>
				</div>
			</div>
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">📡</span><h3>AGENTS ({agents.length})</h3></div>
				{#if agents.length === 0}<div class="empty-state"><span class="empty-icon">📡</span><span>No agents registered</span></div>
				{:else}
					<table class="cyber-table">
						<thead><tr><th>NAME</th><th>ADDRESS</th><th>STATUS</th><th>LOCATION</th><th>LAST SEEN</th><th>ACTIONS</th></tr></thead>
						<tbody>
							{#each agents as agent, i}
								<tr style="--row-index: {i}">
									<td class="name">{agent.name}</td>
									<td class="addr">{agent.address}:{agent.port}</td>
									<td><span class="status-badge" style="--status-color: {getAgentStatusColor(agent.status)}">{agent.status}</span></td>
									<td>{agent.location || '-'}</td>
									<td class="time">{new Date(agent.last_seen).toLocaleString()}</td>
									<td class="actions"><button class="action-btn ping" on:click={() => pingAgent(agent.id)}>PING</button><button class="action-btn delete" on:click={() => deleteAgent(agent.id)}>🗑️</button></td>
								</tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</div>

		<!-- Results Tab -->
		{:else if activeTab === 'results'}
			<div class="split-panel">
				<div class="panel">
					<div class="panel-header"><span class="panel-icon">📊</span><h3>RESULTS ({results.length})</h3></div>
					{#if results.length === 0}<div class="empty-state"><span class="empty-icon">📊</span><span>No results yet</span></div>
					{:else}
						<table class="cyber-table">
							<thead><tr><th>DATE</th><th>NAME</th><th>PROTO</th><th>STATUS</th><th>BANDWIDTH</th><th>DURATION</th><th></th></tr></thead>
							<tbody>
								{#each results as result, i}
									<tr class:selected={selectedResult?.id === result.id} style="--row-index: {i}" on:click={() => selectedResult = result}>
										<td class="time">{new Date(result.started_at).toLocaleString()}</td>
										<td>{result.config.name}</td>
										<td><span class="proto-badge">{result.config.protocol}</span></td>
										<td><span class="status-badge" style="--status-color: {getStatusColor(result.status)}">{result.status}</span></td>
										<td class="bw">{formatBandwidth(result.summary.bits_per_second_send)}</td>
										<td>{formatDuration(result.duration_secs)}</td>
										<td><button class="action-btn delete" on:click|stopPropagation={() => deleteResult(result.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					{/if}
				</div>
				{#if selectedResult}
					<div class="panel detail-panel">
						<div class="panel-header"><span class="panel-icon">🔍</span><h3>DETAILS</h3></div>
						<div class="detail-grid">
							<div><span class="label">ID</span><span class="value mono">{selectedResult.id}</span></div>
							<div><span class="label">TYPE</span><span class="value">{selectedResult.config.test_type}</span></div>
							<div><span class="label">PROTO</span><span class="value">{selectedResult.config.protocol}</span></div>
							<div><span class="label">STREAMS</span><span class="value">{selectedResult.config.streams}</span></div>
							<div><span class="label">BUFFER</span><span class="value">{formatBytes(selectedResult.config.buffer_size)}</span></div>
							<div><span class="label">TOS</span><span class="value">{selectedResult.config.tos}</span></div>
						</div>
						<h4 class="section-title">SUMMARY</h4>
						<div class="stats-grid mini">
							<div class="stat-card mini" style="--stat-color: #00ffff"><span class="stat-label">SEND RATE</span><span class="stat-value">{formatBandwidth(selectedResult.summary.bits_per_second_send)}</span></div>
							<div class="stat-card mini" style="--stat-color: #ff00ff"><span class="stat-label">BYTES</span><span class="stat-value">{formatBytes(selectedResult.summary.bytes_sent)}</span></div>
							{#if selectedResult.summary.jitter_ms !== undefined}<div class="stat-card mini" style="--stat-color: #aa66ff"><span class="stat-label">JITTER</span><span class="stat-value">{selectedResult.summary.jitter_ms.toFixed(2)} ms</span></div>{/if}
							{#if selectedResult.summary.loss_percent !== undefined}<div class="stat-card mini" style="--stat-color: #ff4466"><span class="stat-label">LOSS</span><span class="stat-value">{selectedResult.summary.loss_percent.toFixed(2)}%</span></div>{/if}
						</div>
					</div>
				{/if}
			</div>

		<!-- Baselines Tab -->
		{:else if activeTab === 'baselines'}
			<div class="split-panel">
				<div class="panel">
					<div class="panel-header"><span class="panel-icon">📈</span><h3>BASELINES ({baselines.length})</h3></div>
					{#if baselines.length === 0}<div class="empty-state"><span class="empty-icon">📈</span><span>No baselines</span></div>
					{:else}
						<table class="cyber-table">
							<thead><tr><th>NAME</th><th>SRC</th><th>DST</th><th>PROTO</th><th>AVG</th><th>SAMPLES</th><th></th></tr></thead>
							<tbody>
								{#each baselines as baseline, i}
									<tr class:selected={selectedBaseline?.id === baseline.id} style="--row-index: {i}" on:click={() => selectedBaseline = baseline}>
										<td>{baseline.name}</td>
										<td class="addr">{baseline.source}</td>
										<td class="addr">{baseline.destination}</td>
										<td><span class="proto-badge">{baseline.protocol}</span></td>
										<td class="bw">{baseline.throughput_avg_mbps.toFixed(2)} Mbps</td>
										<td>{baseline.samples}</td>
										<td><button class="action-btn delete" on:click|stopPropagation={() => deleteBaseline(baseline.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					{/if}
				</div>
				{#if selectedBaseline}
					<div class="panel detail-panel">
						<div class="panel-header"><span class="panel-icon">📈</span><h3>{selectedBaseline.name}</h3></div>
						<div class="stats-grid">
							<div class="stat-card" style="--stat-color: #00ff88"><div class="stat-glow"></div><span class="stat-label">AVG</span><span class="stat-value">{selectedBaseline.throughput_avg_mbps.toFixed(2)} Mbps</span></div>
							<div class="stat-card" style="--stat-color: #00aaff"><div class="stat-glow"></div><span class="stat-label">MIN</span><span class="stat-value">{selectedBaseline.throughput_min_mbps.toFixed(2)} Mbps</span></div>
							<div class="stat-card" style="--stat-color: #ffaa00"><div class="stat-glow"></div><span class="stat-label">MAX</span><span class="stat-value">{selectedBaseline.throughput_max_mbps.toFixed(2)} Mbps</span></div>
							<div class="stat-card" style="--stat-color: #ff00ff"><div class="stat-glow"></div><span class="stat-label">STD DEV</span><span class="stat-value">{selectedBaseline.throughput_stddev.toFixed(2)} Mbps</span></div>
							{#if selectedBaseline.latency_avg_ms}<div class="stat-card" style="--stat-color: #aa66ff"><div class="stat-glow"></div><span class="stat-label">LATENCY</span><span class="stat-value">{selectedBaseline.latency_avg_ms.toFixed(2)} ms</span></div>{/if}
							{#if selectedBaseline.jitter_avg_ms}<div class="stat-card" style="--stat-color: #66ffaa"><div class="stat-glow"></div><span class="stat-label">JITTER</span><span class="stat-value">{selectedBaseline.jitter_avg_ms.toFixed(2)} ms</span></div>{/if}
						</div>
					</div>
				{/if}
			</div>

		<!-- QoS Tab -->
		{:else if activeTab === 'qos'}
			<div class="panel">
				<div class="panel-header"><span class="panel-icon">🎯</span><h3>QOS PROFILES</h3></div>
				<div class="qos-grid">
					{#each qosProfiles as profile, i}
						<div class="qos-card" class:selected={selectedQoSProfile?.name === profile.name} style="--card-index: {i}" on:click={() => selectedQoSProfile = profile}>
							<h4>{profile.name}</h4>
							<div class="qos-info">
								<span class="qos-item"><span class="qos-label">DSCP</span><span class="qos-value">{profile.dscp}</span></span>
								{#if profile.expected_min_bandwidth_mbps}<span class="qos-item"><span class="qos-label">MIN BW</span><span class="qos-value">{profile.expected_min_bandwidth_mbps} Mbps</span></span>{/if}
								{#if profile.expected_max_latency_ms}<span class="qos-item"><span class="qos-label">MAX LAT</span><span class="qos-value">{profile.expected_max_latency_ms} ms</span></span>{/if}
								{#if profile.expected_max_jitter_ms}<span class="qos-item"><span class="qos-label">MAX JIT</span><span class="qos-value">{profile.expected_max_jitter_ms} ms</span></span>{/if}
								{#if profile.expected_max_loss_percent}<span class="qos-item"><span class="qos-label">MAX LOSS</span><span class="qos-value">{profile.expected_max_loss_percent}%</span></span>{/if}
							</div>
						</div>
					{/each}
				</div>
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
	.speed-waves { position: absolute; inset: 0; }
	.wave { position: absolute; left: 50%; top: 50%; width: calc(100px + var(--wave-index) * 100px); height: calc(100px + var(--wave-index) * 100px); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 50%; transform: translate(-50%, -50%); animation: waveExpand 4s ease-out infinite; animation-delay: calc(var(--wave-index) * 0.5s); }
	@keyframes waveExpand { 0% { transform: translate(-50%, -50%) scale(0.5); opacity: 0.5; } 100% { transform: translate(-50%, -50%) scale(2); opacity: 0; } }
	.data-particles { position: absolute; inset: 0; }
	.particle { position: absolute; width: 3px; height: 3px; background: #00ff88; border-radius: 50%; left: calc(var(--p-index) * 6% + 5%); animation: particleFloat 6s ease-in-out infinite; animation-delay: calc(var(--p-index) * 0.3s); }
	@keyframes particleFloat { 0%, 100% { top: 100%; opacity: 0; } 50% { top: 0%; opacity: 0.6; } }

	/* Header */
	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ffff, #00ff88, #00ffff, transparent); box-shadow: 0 0 20px #00ffff; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 1rem 2rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 255, 0.05); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #00ffff; text-decoration: none; font-size: 0.75rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 255, 0.15); border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.3); }
	.title-group { display: flex; align-items: center; gap: 1rem; }
	.perf-icon { width: 45px; height: 45px; }
	.perf-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6)); }
	.page-title { font-size: 1.5rem; font-weight: 900; letter-spacing: 4px; margin: 0; background: linear-gradient(135deg, #00ffff, #00ff88); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.55rem; letter-spacing: 3px; color: #666; display: block; margin-top: 2px; }

	/* Tabs */
	.tabs { display: flex; gap: 0.25rem; padding: 0 2rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(0, 255, 255, 0.1); overflow-x: auto; }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; white-space: nowrap; }
	.tab:hover { color: #888; }
	.tab.active { color: #00ffff; text-shadow: 0 0 10px #00ffff; }
	.tab-icon { font-size: 0.9rem; }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ffff; box-shadow: 0 0 10px #00ffff; opacity: 0; transition: opacity 0.3s ease; }
	.tab.active .tab-glow { opacity: 1; }

	/* Error */
	.error-banner { position: relative; display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 2rem; margin: 1rem 2rem 0; background: rgba(255, 50, 50, 0.1); border: 1px solid rgba(255, 50, 50, 0.3); border-radius: 8px; }
	.error-pulse { position: absolute; left: 0; top: 0; bottom: 0; width: 3px; background: #ff3232; border-radius: 8px 0 0 8px; animation: pulse 1s infinite; }
	@keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
	.error-text { flex: 1; color: #ff6b6b; font-size: 0.85rem; }
	.error-close { background: transparent; border: none; color: #ff6b6b; font-size: 1.2rem; cursor: pointer; }

	/* Content */
	.content { padding: 1.5rem 2rem; position: relative; z-index: 10; }

	/* Panels */
	.panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 12px; overflow: hidden; margin-bottom: 1.5rem; }
	.panel-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 255, 0.05); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.panel-header h3 { flex: 1; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; margin: 0; }
	.panel-icon { font-size: 1rem; }

	/* Forms */
	.form-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 1rem; padding: 1.25rem; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group label { font-size: 0.6rem; letter-spacing: 2px; color: #666; }
	.cyber-input, .cyber-select { padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.9rem; outline: none; transition: all 0.3s ease; }
	.cyber-input:focus, .cyber-select:focus { border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.2); }
	.cyber-select { cursor: pointer; }
	.cyber-select option { background: #0a0a15; }
	.form-actions { padding: 0 1.25rem 1.25rem; }
	.agent-form { display: flex; gap: 0.75rem; padding: 1.25rem; flex-wrap: wrap; }
	.agent-form .cyber-input { flex: 1; min-width: 120px; }

	/* Buttons */
	.run-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 2rem; background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(0, 255, 136, 0.2)); border: 2px solid #00ffff; border-radius: 8px; color: #00ffff; font-family: inherit; font-size: 0.85rem; font-weight: 700; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.run-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(0, 255, 136, 0.3)); box-shadow: 0 0 30px rgba(0, 255, 255, 0.4); }
	.run-btn:disabled { opacity: 0.6; cursor: not-allowed; }
	.start-btn { padding: 0.6rem 1.5rem; background: rgba(0, 255, 136, 0.15); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.start-btn:hover:not(:disabled) { background: rgba(0, 255, 136, 0.25); box-shadow: 0 0 15px rgba(0, 255, 136, 0.3); }
	.stop-btn { padding: 0.6rem 1.5rem; background: rgba(255, 68, 102, 0.15); border: 1px solid #ff4466; border-radius: 6px; color: #ff4466; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.stop-btn:hover:not(:disabled) { background: rgba(255, 68, 102, 0.25); box-shadow: 0 0 15px rgba(255, 68, 102, 0.3); }
	.add-btn { padding: 0.6rem 1.25rem; background: rgba(0, 255, 136, 0.15); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.75rem; font-weight: 600; cursor: pointer; transition: all 0.3s ease; }
	.add-btn:hover:not(:disabled) { background: rgba(0, 255, 136, 0.25); }
	.spinner { width: 14px; height: 14px; border: 2px solid rgba(0, 255, 255, 0.3); border-top-color: #00ffff; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	/* Server Status */
	.server-status-display { padding: 1.25rem; }
	.status-indicator { display: flex; align-items: center; gap: 0.75rem; font-size: 1rem; letter-spacing: 1px; }
	.status-dot { width: 14px; height: 14px; border-radius: 50%; background: #666; }
	.status-indicator.running .status-dot { background: #00ff88; box-shadow: 0 0 15px #00ff88; animation: dotPulse 1.5s infinite; }
	@keyframes dotPulse { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.2); } }
	.status-text { color: #888; }
	.status-indicator.running .status-text { color: #00ff88; }

	/* Stats Grid */
	.stats-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 1rem; padding: 1.25rem; }
	.stats-grid.mini { padding: 0.75rem; gap: 0.75rem; }
	.stat-card { position: relative; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 10px; padding: 1rem; text-align: center; overflow: hidden; }
	.stat-card.mini { padding: 0.75rem; }
	.stat-glow { position: absolute; top: 0; left: 0; right: 0; height: 3px; background: var(--stat-color); box-shadow: 0 0 10px var(--stat-color); }
	.stat-label { font-size: 0.55rem; letter-spacing: 1px; color: #666; display: block; }
	.stat-value { font-size: 1.25rem; font-weight: 700; color: var(--stat-color); display: block; margin-top: 0.25rem; }
	.stat-card.mini .stat-value { font-size: 1rem; }

	/* Tables */
	.table-wrap { max-height: 300px; overflow-y: auto; }
	.cyber-table { width: 100%; border-collapse: collapse; font-size: 0.8rem; }
	.cyber-table th { position: sticky; top: 0; background: rgba(0, 0, 0, 0.9); padding: 0.75rem 1rem; text-align: left; font-size: 0.6rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; border-bottom: 1px solid rgba(0, 255, 255, 0.2); }
	.cyber-table td { padding: 0.6rem 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); font-family: 'Share Tech Mono', monospace; }
	.cyber-table tbody tr { transition: background 0.2s ease; animation: rowFade 0.3s ease-out forwards; animation-delay: calc(var(--row-index) * 0.02s); opacity: 0; }
	@keyframes rowFade { from { opacity: 0; } to { opacity: 1; } }
	.cyber-table tbody tr:hover { background: rgba(0, 255, 255, 0.05); }
	.cyber-table tbody tr.selected { background: rgba(0, 255, 255, 0.1); outline: 1px solid rgba(0, 255, 255, 0.3); }
	.name { color: #fff; font-weight: 500; }
	.addr { color: #00ffff; }
	.bw { color: #00ff88; font-weight: 600; }
	.time { color: #666; font-size: 0.75rem; }
	.actions { display: flex; gap: 0.5rem; }
	.action-btn { padding: 0.3rem 0.6rem; border-radius: 4px; font-family: inherit; font-size: 0.65rem; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.action-btn.ping { background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); color: #00ffff; }
	.action-btn.ping:hover { background: rgba(0, 255, 255, 0.2); }
	.action-btn.delete { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); color: #ff4466; }
	.action-btn.delete:hover { background: rgba(255, 68, 102, 0.2); }

	/* Badges */
	.status-badge { display: inline-flex; padding: 0.2rem 0.5rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--status-color); border-radius: 4px; font-size: 0.6rem; font-weight: 600; color: var(--status-color); letter-spacing: 1px; }
	.proto-badge { display: inline-flex; padding: 0.15rem 0.4rem; background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 4px; font-size: 0.6rem; color: #00ffff; }

	/* Split Panel */
	.split-panel { display: grid; grid-template-columns: 1fr 1fr; gap: 1.5rem; }
	.detail-panel { height: fit-content; }
	.detail-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.5rem; padding: 1rem 1.25rem; font-size: 0.8rem; }
	.detail-grid .label { color: #555; }
	.detail-grid .value { color: #e0e0e0; }
	.detail-grid .value.mono { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.section-title { font-size: 0.7rem; letter-spacing: 2px; color: #666; margin: 0; padding: 0 1.25rem 0.5rem; }

	/* QoS */
	.qos-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: 1rem; padding: 1.25rem; }
	.qos-card { background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 10px; padding: 1rem; cursor: pointer; transition: all 0.3s ease; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.qos-card:hover { border-color: rgba(0, 255, 255, 0.3); background: rgba(0, 255, 255, 0.05); }
	.qos-card.selected { border-color: #00ffff; background: rgba(0, 255, 255, 0.1); box-shadow: 0 0 20px rgba(0, 255, 255, 0.2); }
	.qos-card h4 { margin: 0 0 0.75rem; color: #00ffff; font-size: 0.9rem; letter-spacing: 1px; }
	.qos-info { display: flex; flex-direction: column; gap: 0.4rem; }
	.qos-item { display: flex; justify-content: space-between; font-size: 0.75rem; }
	.qos-label { color: #555; }
	.qos-value { color: #00ff88; }

	/* Empty State */
	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 2rem; gap: 0.5rem; color: #444; }
	.empty-icon { font-size: 2rem; opacity: 0.5; }

	/* Responsive */
	@media (max-width: 1200px) { .split-panel { grid-template-columns: 1fr; } }
	@media (max-width: 768px) {
		.header-content { padding: 1rem; }
		.content { padding: 1rem; }
		.tabs { padding: 0 1rem; }
		.tab { padding: 0.6rem 0.75rem; }
		.tab-text { display: none; }
		.form-grid { grid-template-columns: 1fr; }
		.stats-grid { grid-template-columns: repeat(2, 1fr); }
	}
</style>
