<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { api, type GhostFlowDashboard, type GhostFlowTopTalker, type GhostFlowTopApplication, type GhostFlowTopConversation, type GhostFlowTopPort, type GhostFlowAnomaly, type GhostFlowCollectorInfo, type GhostFlowBandwidthStats } from '$lib/api/ghostsuite';

	// State
	let activeTab: 'dashboard' | 'collectors' | 'toptalkers' | 'applications' | 'conversations' | 'ports' | 'anomalies' = 'dashboard';
	let loading = false;
	let error = '';
	let refreshInterval: ReturnType<typeof setInterval>;

	// Dashboard data
	let dashboard: GhostFlowDashboard | null = null;
	let collectors: GhostFlowCollectorInfo[] = [];
	let topSources: GhostFlowTopTalker[] = [];
	let topDestinations: GhostFlowTopTalker[] = [];
	let topApplications: GhostFlowTopApplication[] = [];
	let topConversations: GhostFlowTopConversation[] = [];
	let topPorts: GhostFlowTopPort[] = [];
	let anomalies: GhostFlowAnomaly[] = [];

	// Collector form
	let newCollectorName = '';
	let newCollectorPort = 2055;
	let newCollectorProtocols: string[] = ['NetFlowV5', 'NetFlowV9'];

	// Load functions
	async function loadDashboard() {
		try {
			dashboard = await api.ghostflow.getDashboard();
		} catch (e) {
			console.error('Failed to load dashboard:', e);
		}
	}

	async function loadCollectors() {
		try {
			collectors = await api.ghostflow.listCollectors();
		} catch (e) {
			console.error('Failed to load collectors:', e);
		}
	}

	async function loadTopSources() {
		try {
			topSources = await api.ghostflow.getTopSources(20);
		} catch (e) {
			console.error('Failed to load top sources:', e);
		}
	}

	async function loadTopDestinations() {
		try {
			topDestinations = await api.ghostflow.getTopDestinations(20);
		} catch (e) {
			console.error('Failed to load top destinations:', e);
		}
	}

	async function loadTopApplications() {
		try {
			topApplications = await api.ghostflow.getTopApplications(20);
		} catch (e) {
			console.error('Failed to load top applications:', e);
		}
	}

	async function loadTopConversations() {
		try {
			topConversations = await api.ghostflow.getTopConversations(20);
		} catch (e) {
			console.error('Failed to load top conversations:', e);
		}
	}

	async function loadTopPorts() {
		try {
			topPorts = await api.ghostflow.getTopPorts(20);
		} catch (e) {
			console.error('Failed to load top ports:', e);
		}
	}

	async function loadAnomalies() {
		try {
			anomalies = await api.ghostflow.getAnomalies();
		} catch (e) {
			console.error('Failed to load anomalies:', e);
		}
	}

	async function loadAll() {
		loading = true;
		error = '';
		try {
			await Promise.all([loadDashboard(), loadCollectors()]);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load data';
		} finally {
			loading = false;
		}
	}

	// Collector actions
	async function createCollector() {
		if (!newCollectorName) return;
		loading = true;
		try {
			await api.ghostflow.createCollector({
				id: crypto.randomUUID(),
				name: newCollectorName,
				bind_address: '0.0.0.0',
				port: newCollectorPort,
				protocols: newCollectorProtocols as any[],
				enabled: true,
				buffer_size: 65535
			});
			newCollectorName = '';
			newCollectorPort = 2055;
			await loadCollectors();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to create collector';
		} finally {
			loading = false;
		}
	}

	async function startCollector(id: string) {
		try {
			await api.ghostflow.startCollector(id);
			await loadCollectors();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to start collector';
		}
	}

	async function stopCollector(id: string) {
		try {
			await api.ghostflow.stopCollector(id);
			await loadCollectors();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to stop collector';
		}
	}

	async function deleteCollector(id: string) {
		if (!confirm('Delete this collector?')) return;
		try {
			await api.ghostflow.deleteCollector(id);
			await loadCollectors();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete collector';
		}
	}

	async function resolveAnomaly(id: string) {
		try {
			await api.ghostflow.resolveAnomaly(id);
			await loadAnomalies();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to resolve anomaly';
		}
	}

	// Format helpers
	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const k = 1024;
		const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(k));
		return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
	}

	function formatNumber(n: number): string {
		return n.toLocaleString();
	}

	function formatProtocol(proto: number): string {
		switch (proto) {
			case 1: return 'ICMP';
			case 6: return 'TCP';
			case 17: return 'UDP';
			case 47: return 'GRE';
			case 50: return 'ESP';
			default: return proto.toString();
		}
	}

	// Tab change handler
	async function handleTabChange(tab: typeof activeTab) {
		activeTab = tab;
		switch (tab) {
			case 'toptalkers':
				await Promise.all([loadTopSources(), loadTopDestinations()]);
				break;
			case 'applications':
				await loadTopApplications();
				break;
			case 'conversations':
				await loadTopConversations();
				break;
			case 'ports':
				await loadTopPorts();
				break;
			case 'anomalies':
				await loadAnomalies();
				break;
		}
	}

	const tabIcons: Record<string, string> = {
		dashboard: '📊',
		collectors: '📡',
		toptalkers: '🔝',
		applications: '📱',
		conversations: '💬',
		ports: '🔌',
		anomalies: '⚠️'
	};

	onMount(() => {
		loadAll();
		refreshInterval = setInterval(loadDashboard, 30000);
	});

	onDestroy(() => {
		if (refreshInterval) clearInterval(refreshInterval);
	});
</script>

<svelte:head>
	<title>GhostFlow - NetFlow/sFlow Analyzer</title>
</svelte:head>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="flow-streams">
			{#each Array(20) as _, i}
				<div class="flow-particle" style="--particle-index: {i}"></div>
			{/each}
		</div>
		<div class="network-nodes">
			{#each Array(8) as _, i}
				<div class="node" style="--node-index: {i}"></div>
			{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link">
				<span class="back-arrow">←</span>
				<span class="back-text">BACK</span>
			</a>
			<div class="title-group">
				<div class="flow-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="flowGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff">
									<animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="3s" repeatCount="indefinite"/>
								</stop>
								<stop offset="100%" style="stop-color:#ff00ff">
									<animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="3s" repeatCount="indefinite"/>
								</stop>
							</linearGradient>
						</defs>
						<!-- Flow arrows -->
						<path d="M10 50 L40 50 L35 40 M40 50 L35 60" fill="none" stroke="url(#flowGrad)" stroke-width="4" stroke-linecap="round"/>
						<path d="M60 50 L90 50 L85 40 M90 50 L85 60" fill="none" stroke="url(#flowGrad)" stroke-width="4" stroke-linecap="round"/>
						<path d="M50 10 L50 40 L40 35 M50 40 L60 35" fill="none" stroke="url(#flowGrad)" stroke-width="4" stroke-linecap="round"/>
						<path d="M50 60 L50 90 L40 85 M50 90 L60 85" fill="none" stroke="url(#flowGrad)" stroke-width="4" stroke-linecap="round"/>
						<!-- Center node -->
						<circle cx="50" cy="50" r="12" fill="url(#flowGrad)"/>
						<circle cx="50" cy="50" r="6" fill="#0a0a0f"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST FLOW</h1>
					<span class="page-subtitle">NETFLOW / SFLOW NETWORK TRAFFIC ANALYZER</span>
				</div>
			</div>
			<button class="refresh-btn" on:click={loadAll} disabled={loading}>
				{#if loading}
					<span class="btn-spinner"></span>
				{:else}
					<span class="refresh-icon">🔄</span>
				{/if}
				<span>{loading ? 'LOADING...' : 'REFRESH'}</span>
			</button>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['dashboard', 'collectors', 'toptalkers', 'applications', 'conversations', 'ports', 'anomalies'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => handleTabChange(tab)}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'toptalkers' ? 'TOP TALKERS' : tab.toUpperCase()}</span>
				{#if tab === 'anomalies' && (dashboard?.active_anomalies ?? 0) > 0}
					<span class="tab-badge">{dashboard?.active_anomalies}</span>
				{/if}
				<div class="tab-glow"></div>
			</button>
		{/each}
	</nav>

	<!-- Error Display -->
	{#if error}
		<div class="error-banner">
			<div class="error-pulse"></div>
			<span class="error-icon">⚠️</span>
			<span class="error-text">{error}</span>
			<button class="error-close" on:click={() => error = ''}>✕</button>
		</div>
	{/if}

	<!-- Content -->
	<div class="content">
		<!-- Dashboard Tab -->
		{#if activeTab === 'dashboard'}
			<div class="dashboard">
				<!-- Stats Grid -->
				<div class="stats-grid">
					<div class="stat-card" style="--stat-color: #00ffff; --stat-index: 0">
						<div class="stat-glow"></div>
						<div class="stat-icon">📊</div>
						<div class="stat-value">{formatNumber(dashboard?.total_flows ?? 0)}</div>
						<div class="stat-label">TOTAL FLOWS</div>
					</div>
					<div class="stat-card" style="--stat-color: #00ff88; --stat-index: 1">
						<div class="stat-glow"></div>
						<div class="stat-icon">💾</div>
						<div class="stat-value">{formatBytes(dashboard?.total_bytes ?? 0)}</div>
						<div class="stat-label">TOTAL BYTES</div>
					</div>
					<div class="stat-card" style="--stat-color: #ff00ff; --stat-index: 2">
						<div class="stat-glow"></div>
						<div class="stat-icon">📤</div>
						<div class="stat-value">{formatNumber(dashboard?.unique_sources ?? 0)}</div>
						<div class="stat-label">UNIQUE SOURCES</div>
					</div>
					<div class="stat-card" style="--stat-color: #ffaa00; --stat-index: 3">
						<div class="stat-glow"></div>
						<div class="stat-icon">📡</div>
						<div class="stat-value">{dashboard?.active_collectors ?? 0}</div>
						<div class="stat-label">ACTIVE COLLECTORS</div>
						{#if (dashboard?.active_collectors ?? 0) > 0}
							<div class="stat-pulse"></div>
						{/if}
					</div>
				</div>

				<!-- Anomalies Banner -->
				{#if (dashboard?.active_anomalies ?? 0) > 0}
					<div class="anomaly-banner">
						<div class="anomaly-pulse"></div>
						<div class="anomaly-content">
							<span class="anomaly-icon">🚨</span>
							<span class="anomaly-count">{dashboard?.active_anomalies}</span>
							<span class="anomaly-text">ACTIVE ANOMALIES DETECTED</span>
						</div>
						<button class="anomaly-btn" on:click={() => handleTabChange('anomalies')}>
							VIEW ANOMALIES
						</button>
					</div>
				{/if}

				<!-- Top Sources & Destinations -->
				<div class="traffic-grid">
					<div class="traffic-panel sources">
						<div class="panel-header">
							<span class="panel-icon">📤</span>
							<h3 class="panel-title">TOP SOURCES</h3>
						</div>
						<div class="traffic-list">
							{#each (dashboard?.top_sources ?? []).slice(0, 5) as source, i}
								<div class="traffic-item" style="--item-index: {i}">
									<div class="traffic-rank">{i + 1}</div>
									<span class="traffic-ip">{source.address}</span>
									<span class="traffic-bytes">{formatBytes(source.bytes_out)}</span>
									<div class="traffic-bar">
										<div class="bar-fill" style="width: {Math.min(100, (source.bytes_out / (dashboard?.top_sources?.[0]?.bytes_out || 1)) * 100)}%"></div>
									</div>
								</div>
							{:else}
								<div class="empty-state">No data yet</div>
							{/each}
						</div>
					</div>
					<div class="traffic-panel destinations">
						<div class="panel-header">
							<span class="panel-icon">📥</span>
							<h3 class="panel-title">TOP DESTINATIONS</h3>
						</div>
						<div class="traffic-list">
							{#each (dashboard?.top_destinations ?? []).slice(0, 5) as dest, i}
								<div class="traffic-item" style="--item-index: {i}">
									<div class="traffic-rank">{i + 1}</div>
									<span class="traffic-ip">{dest.address}</span>
									<span class="traffic-bytes">{formatBytes(dest.bytes_in)}</span>
									<div class="traffic-bar dest">
										<div class="bar-fill" style="width: {Math.min(100, (dest.bytes_in / (dashboard?.top_destinations?.[0]?.bytes_in || 1)) * 100)}%"></div>
									</div>
								</div>
							{:else}
								<div class="empty-state">No data yet</div>
							{/each}
						</div>
					</div>
				</div>

				<!-- Top Applications -->
				<div class="panel apps-panel">
					<div class="panel-header">
						<span class="panel-icon">📱</span>
						<h3 class="panel-title">TOP APPLICATIONS</h3>
					</div>
					<div class="apps-grid">
						{#each (dashboard?.top_applications ?? []).slice(0, 6) as app, i}
							<div class="app-card" style="--card-index: {i}">
								<div class="app-name">{app.application.name}</div>
								<div class="app-category">{app.application.category}</div>
								<div class="app-bytes">{formatBytes(app.bytes)}</div>
								<div class="app-glow"></div>
							</div>
						{:else}
							<div class="empty-state full">No data yet</div>
						{/each}
					</div>
				</div>
			</div>

		<!-- Collectors Tab -->
		{:else if activeTab === 'collectors'}
			<div class="collectors-view">
				<!-- Add Collector Form -->
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">➕</span>
						<h3 class="panel-title">ADD COLLECTOR</h3>
					</div>
					<div class="form-row">
						<div class="form-group">
							<label class="form-label">NAME</label>
							<input type="text" class="cyber-input" bind:value={newCollectorName} placeholder="Collector name" />
						</div>
						<div class="form-group port-group">
							<label class="form-label">PORT</label>
							<input type="number" class="cyber-input" bind:value={newCollectorPort} />
						</div>
						<button class="add-btn" on:click={createCollector} disabled={!newCollectorName || loading}>
							<span>ADD</span>
						</button>
					</div>
				</div>

				<!-- Collectors Table -->
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr>
									<th>NAME</th>
									<th>PORT</th>
									<th>PROTOCOLS</th>
									<th>STATUS</th>
									<th>FLOWS</th>
									<th>ACTIONS</th>
								</tr>
							</thead>
							<tbody>
								{#each collectors as collector, i}
									<tr style="--row-index: {i}">
										<td class="name-cell">{collector.config.name}</td>
										<td class="port-cell">{collector.config.port}</td>
										<td class="proto-cell">
											{#each collector.config.protocols as proto}
												<span class="proto-badge">{proto}</span>
											{/each}
										</td>
										<td>
											<span class="status-badge" class:running={collector.running}>
												<span class="status-dot"></span>
												{collector.running ? 'RUNNING' : 'STOPPED'}
											</span>
										</td>
										<td class="flows-cell">{formatNumber(collector.flows_received)}</td>
										<td class="actions-cell">
											{#if collector.running}
												<button class="action-btn stop" on:click={() => stopCollector(collector.config.id)}>⏹️</button>
											{:else}
												<button class="action-btn start" on:click={() => startCollector(collector.config.id)}>▶️</button>
											{/if}
											<button class="action-btn delete" on:click={() => deleteCollector(collector.config.id)}>🗑️</button>
										</td>
									</tr>
								{:else}
									<tr>
										<td colspan="6" class="empty-cell">No collectors configured</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			</div>

		<!-- Top Talkers Tab -->
		{:else if activeTab === 'toptalkers'}
			<div class="talkers-grid">
				<div class="panel">
					<div class="panel-header">
						<span class="panel-icon">📤</span>
						<h3 class="panel-title">TOP SOURCES</h3>
					</div>
					<div class="talkers-list">
						{#each topSources as source, i}
							<div class="talker-item" style="--item-index: {i}">
								<div class="talker-rank">{i + 1}</div>
								<div class="talker-info">
									<span class="talker-ip">{source.address}</span>
									<span class="talker-meta">{formatNumber(source.flows)} flows • {formatNumber(source.packets_out)} packets</span>
								</div>
								<div class="talker-bytes">{formatBytes(source.bytes_out)}</div>
							</div>
						{:else}
							<div class="empty-state">No data yet</div>
						{/each}
					</div>
				</div>
				<div class="panel">
					<div class="panel-header">
						<span class="panel-icon">📥</span>
						<h3 class="panel-title">TOP DESTINATIONS</h3>
					</div>
					<div class="talkers-list">
						{#each topDestinations as dest, i}
							<div class="talker-item dest" style="--item-index: {i}">
								<div class="talker-rank">{i + 1}</div>
								<div class="talker-info">
									<span class="talker-ip">{dest.address}</span>
									<span class="talker-meta">{formatNumber(dest.flows)} flows • {formatNumber(dest.packets_in)} packets</span>
								</div>
								<div class="talker-bytes">{formatBytes(dest.bytes_in)}</div>
							</div>
						{:else}
							<div class="empty-state">No data yet</div>
						{/each}
					</div>
				</div>
			</div>

		<!-- Applications Tab -->
		{:else if activeTab === 'applications'}
			<div class="panel">
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>APPLICATION</th>
								<th>CATEGORY</th>
								<th>RISK</th>
								<th>BYTES</th>
								<th>PACKETS</th>
								<th>FLOWS</th>
								<th>HOSTS</th>
							</tr>
						</thead>
						<tbody>
							{#each topApplications as app, i}
								<tr style="--row-index: {i}">
									<td class="app-name-cell">{app.application.name}</td>
									<td class="category-cell">{app.application.category}</td>
									<td>
										<span class="risk-badge risk-{app.application.risk_level.toLowerCase()}">
											{app.application.risk_level}
										</span>
									</td>
									<td class="bytes-cell">{formatBytes(app.bytes)}</td>
									<td>{formatNumber(app.packets)}</td>
									<td>{formatNumber(app.flows)}</td>
									<td>{formatNumber(app.unique_hosts)}</td>
								</tr>
							{:else}
								<tr>
									<td colspan="7" class="empty-cell">No data yet</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>

		<!-- Conversations Tab -->
		{:else if activeTab === 'conversations'}
			<div class="panel">
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>SOURCE</th>
								<th>DESTINATION</th>
								<th>APPLICATIONS</th>
								<th>BYTES</th>
								<th>PACKETS</th>
								<th>FLOWS</th>
							</tr>
						</thead>
						<tbody>
							{#each topConversations as conv, i}
								<tr style="--row-index: {i}">
									<td class="ip-cell">{conv.src_addr}</td>
									<td class="ip-cell">{conv.dst_addr}</td>
									<td class="apps-cell">{conv.applications.join(', ') || 'Unknown'}</td>
									<td class="bytes-cell">{formatBytes(conv.bytes)}</td>
									<td>{formatNumber(conv.packets)}</td>
									<td>{formatNumber(conv.flows)}</td>
								</tr>
							{:else}
								<tr>
									<td colspan="6" class="empty-cell">No data yet</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>

		<!-- Ports Tab -->
		{:else if activeTab === 'ports'}
			<div class="panel">
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>PORT</th>
								<th>PROTOCOL</th>
								<th>APPLICATION</th>
								<th>BYTES</th>
								<th>PACKETS</th>
								<th>FLOWS</th>
							</tr>
						</thead>
						<tbody>
							{#each topPorts as port, i}
								<tr style="--row-index: {i}">
									<td class="port-num-cell">{port.port}</td>
									<td>
										<span class="proto-badge">{formatProtocol(port.protocol)}</span>
									</td>
									<td>{port.application || 'Unknown'}</td>
									<td class="bytes-cell">{formatBytes(port.bytes)}</td>
									<td>{formatNumber(port.packets)}</td>
									<td>{formatNumber(port.flows)}</td>
								</tr>
							{:else}
								<tr>
									<td colspan="6" class="empty-cell">No data yet</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>

		<!-- Anomalies Tab -->
		{:else if activeTab === 'anomalies'}
			<div class="panel">
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>TYPE</th>
								<th>SEVERITY</th>
								<th>DESCRIPTION</th>
								<th>DETECTED</th>
								<th>STATUS</th>
								<th>ACTIONS</th>
							</tr>
						</thead>
						<tbody>
							{#each anomalies as anomaly, i}
								<tr style="--row-index: {i}" class:anomaly-active={!anomaly.resolved}>
									<td class="type-cell">{anomaly.anomaly_type}</td>
									<td>
										<span class="severity-badge severity-{anomaly.severity.toLowerCase()}">
											{anomaly.severity}
										</span>
									</td>
									<td class="desc-cell">{anomaly.description}</td>
									<td class="date-cell">{new Date(anomaly.detected_at).toLocaleString()}</td>
									<td>
										<span class="resolve-badge" class:resolved={anomaly.resolved}>
											{anomaly.resolved ? '✓ RESOLVED' : '⚡ ACTIVE'}
										</span>
									</td>
									<td class="actions-cell">
										{#if !anomaly.resolved}
											<button class="resolve-btn" on:click={() => resolveAnomaly(anomaly.id)}>
												RESOLVE
											</button>
										{/if}
									</td>
								</tr>
							{:else}
								<tr>
									<td colspan="6" class="empty-cell success">No anomalies detected ✓</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>
		{/if}
	</div>
</div>

<style>
	/* Base Page */
	.page {
		min-height: 100vh;
		position: relative;
		font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace;
		background: #030308;
		color: #e0e0e0;
	}

	/* Cyber Background */
	.cyber-bg {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 0;
	}

	.grid-lines {
		position: absolute;
		inset: 0;
		background: 
			linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%),
			linear-gradient(0deg, transparent 98%, rgba(255, 0, 255, 0.02) 100%);
		background-size: 50px 50px;
	}

	.flow-streams {
		position: absolute;
		inset: 0;
		overflow: hidden;
	}

	.flow-particle {
		position: absolute;
		width: 4px;
		height: 4px;
		background: #00ffff;
		border-radius: 50%;
		box-shadow: 0 0 10px #00ffff;
		left: calc(var(--particle-index) * 5%);
		animation: particleFlow 6s linear infinite;
		animation-delay: calc(var(--particle-index) * 0.3s);
	}

	@keyframes particleFlow {
		0% { top: -10px; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { top: 100%; opacity: 0; }
	}

	.network-nodes {
		position: absolute;
		inset: 0;
	}

	.node {
		position: absolute;
		width: 8px;
		height: 8px;
		background: rgba(255, 0, 255, 0.5);
		border-radius: 50%;
		left: calc(var(--node-index) * 12% + 5%);
		top: calc(var(--node-index) * 10% + 10%);
		animation: nodePulse 3s ease-in-out infinite;
		animation-delay: calc(var(--node-index) * 0.3s);
	}

	@keyframes nodePulse {
		0%, 100% { transform: scale(1); opacity: 0.3; }
		50% { transform: scale(1.5); opacity: 0.8; }
	}

	/* Header */
	.page-header {
		position: sticky;
		top: 0;
		z-index: 100;
		background: rgba(10, 10, 20, 0.95);
		backdrop-filter: blur(10px);
	}

	.header-glow {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00ffff, #ff00ff, #00ffff, transparent);
		box-shadow: 0 0 20px #00ffff;
	}

	.header-content {
		display: flex;
		align-items: center;
		gap: 1.5rem;
		padding: 1rem 2rem;
	}

	.header-border {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3), transparent);
	}

	.back-link {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 255, 255, 0.05);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 6px;
		color: #00ffff;
		text-decoration: none;
		font-size: 0.75rem;
		letter-spacing: 1px;
		transition: all 0.3s ease;
	}

	.back-link:hover {
		background: rgba(0, 255, 255, 0.15);
		border-color: #00ffff;
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.3);
	}

	.title-group {
		display: flex;
		align-items: center;
		gap: 1rem;
		flex: 1;
	}

	.flow-icon {
		width: 45px;
		height: 45px;
	}

	.flow-icon svg {
		width: 100%;
		height: 100%;
		filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6));
	}

	.page-title {
		font-size: 1.5rem;
		font-weight: 900;
		letter-spacing: 4px;
		margin: 0;
		background: linear-gradient(135deg, #00ffff, #ff00ff);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.page-subtitle {
		font-size: 0.55rem;
		letter-spacing: 3px;
		color: #666;
		display: block;
		margin-top: 2px;
	}

	.refresh-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		color: #00ff88;
		font-family: inherit;
		font-size: 0.7rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.refresh-btn:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.3);
	}

	.refresh-btn:disabled { opacity: 0.6; cursor: not-allowed; }

	.btn-spinner {
		width: 14px;
		height: 14px;
		border: 2px solid rgba(0, 255, 136, 0.3);
		border-top-color: #00ff88;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin { to { transform: rotate(360deg); } }

	/* Tabs */
	.tabs {
		display: flex;
		gap: 0.25rem;
		padding: 0 2rem;
		background: rgba(10, 10, 20, 0.8);
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
		overflow-x: auto;
	}

	.tab {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1rem;
		background: transparent;
		border: none;
		color: #555;
		font-family: inherit;
		font-size: 0.7rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
		white-space: nowrap;
	}

	.tab:hover { color: #888; }
	.tab.active { color: #00ffff; text-shadow: 0 0 10px #00ffff; }

	.tab-icon { font-size: 0.9rem; }

	.tab-badge {
		padding: 0.15rem 0.4rem;
		background: #ff4466;
		border-radius: 10px;
		font-size: 0.6rem;
		color: #fff;
		animation: badgePulse 1s ease-in-out infinite;
	}

	@keyframes badgePulse {
		0%, 100% { transform: scale(1); }
		50% { transform: scale(1.1); }
	}

	.tab-glow {
		position: absolute;
		bottom: -1px;
		left: 0;
		right: 0;
		height: 2px;
		background: #00ffff;
		box-shadow: 0 0 10px #00ffff;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.tab.active .tab-glow { opacity: 1; }

	/* Error Banner */
	.error-banner {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 2rem;
		margin: 1rem 2rem 0;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.3);
		border-radius: 8px;
	}

	.error-pulse {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: #ff3232;
		border-radius: 8px 0 0 8px;
		animation: errorPulse 1s ease-in-out infinite;
	}

	@keyframes errorPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.error-icon { font-size: 1rem; }
	.error-text { flex: 1; color: #ff6b6b; font-size: 0.85rem; }
	.error-close { background: transparent; border: none; color: #ff6b6b; font-size: 1.2rem; cursor: pointer; }

	/* Content */
	.content {
		padding: 1.5rem 2rem;
		position: relative;
		z-index: 10;
	}

	/* Stats Grid */
	.stats-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 1rem;
		margin-bottom: 1.5rem;
	}

	.stat-card {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 12px;
		padding: 1.25rem;
		animation: cardFade 0.4s ease-out forwards;
		animation-delay: calc(var(--stat-index) * 0.1s);
		opacity: 0;
		overflow: hidden;
	}

	@keyframes cardFade {
		from { opacity: 0; transform: translateY(15px); }
		to { opacity: 1; transform: translateY(0); }
	}

	.stat-glow {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 3px;
		background: var(--stat-color);
		box-shadow: 0 0 15px var(--stat-color);
	}

	.stat-icon {
		position: absolute;
		top: 1rem;
		right: 1rem;
		font-size: 1.5rem;
		opacity: 0.3;
	}

	.stat-value {
		font-size: 1.75rem;
		font-weight: 900;
		color: var(--stat-color);
		text-shadow: 0 0 20px var(--stat-color);
		margin-bottom: 0.25rem;
	}

	.stat-label {
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
	}

	.stat-pulse {
		position: absolute;
		bottom: 0.75rem;
		right: 0.75rem;
		width: 8px;
		height: 8px;
		background: var(--stat-color);
		border-radius: 50%;
		animation: statPulse 1s ease-in-out infinite;
	}

	@keyframes statPulse {
		0%, 100% { transform: scale(1); box-shadow: 0 0 0 0 var(--stat-color); }
		50% { transform: scale(1.2); box-shadow: 0 0 10px var(--stat-color); }
	}

	/* Anomaly Banner */
	.anomaly-banner {
		position: relative;
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1rem 1.5rem;
		margin-bottom: 1.5rem;
		background: rgba(255, 68, 102, 0.1);
		border: 1px solid rgba(255, 68, 102, 0.3);
		border-radius: 12px;
		overflow: hidden;
	}

	.anomaly-pulse {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 4px;
		background: #ff4466;
		animation: anomalyPulse 0.5s ease-in-out infinite;
	}

	@keyframes anomalyPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	.anomaly-content {
		flex: 1;
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.anomaly-icon { font-size: 1.5rem; }

	.anomaly-count {
		font-size: 1.5rem;
		font-weight: 900;
		color: #ff4466;
	}

	.anomaly-text {
		font-size: 0.8rem;
		letter-spacing: 2px;
		color: #ff8899;
	}

	.anomaly-btn {
		padding: 0.5rem 1rem;
		background: rgba(255, 68, 102, 0.2);
		border: 1px solid #ff4466;
		border-radius: 6px;
		color: #ff4466;
		font-family: inherit;
		font-size: 0.7rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.anomaly-btn:hover {
		background: rgba(255, 68, 102, 0.3);
		box-shadow: 0 0 15px rgba(255, 68, 102, 0.3);
	}

	/* Traffic Grid */
	.traffic-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
		gap: 1.5rem;
		margin-bottom: 1.5rem;
	}

	.traffic-panel {
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 12px;
		overflow: hidden;
	}

	.traffic-panel.destinations {
		border-color: rgba(255, 0, 255, 0.1);
	}

	/* Panel Header */
	.panel-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 1rem 1.25rem;
		background: rgba(0, 255, 255, 0.05);
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.traffic-panel.destinations .panel-header {
		background: rgba(255, 0, 255, 0.05);
		border-bottom-color: rgba(255, 0, 255, 0.1);
	}

	.panel-icon { font-size: 1rem; }

	.panel-title {
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ffff;
		margin: 0;
	}

	.traffic-panel.destinations .panel-title {
		color: #ff00ff;
	}

	/* Traffic List */
	.traffic-list {
		padding: 0.5rem;
	}

	.traffic-item {
		display: grid;
		grid-template-columns: 30px 1fr auto 100px;
		gap: 0.75rem;
		align-items: center;
		padding: 0.75rem;
		border-radius: 8px;
		animation: itemFade 0.3s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.05s);
		opacity: 0;
	}

	@keyframes itemFade {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.traffic-item:hover {
		background: rgba(0, 255, 255, 0.05);
	}

	.traffic-rank {
		width: 24px;
		height: 24px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 255, 255, 0.1);
		border-radius: 50%;
		font-size: 0.7rem;
		font-weight: 700;
		color: #00ffff;
	}

	.traffic-ip {
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.9rem;
		color: #e0e0e0;
	}

	.traffic-bytes {
		font-size: 0.85rem;
		color: #00ff88;
		text-align: right;
	}

	.traffic-bar {
		height: 6px;
		background: rgba(0, 255, 255, 0.1);
		border-radius: 3px;
		overflow: hidden;
	}

	.traffic-bar.dest {
		background: rgba(255, 0, 255, 0.1);
	}

	.bar-fill {
		height: 100%;
		background: linear-gradient(90deg, #00ffff, #00ff88);
		border-radius: 3px;
		transition: width 0.5s ease;
	}

	.traffic-bar.dest .bar-fill {
		background: linear-gradient(90deg, #ff00ff, #ff66aa);
	}

	/* Panel / Table styles */
	.panel {
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 12px;
		overflow: hidden;
		margin-bottom: 1.5rem;
	}

	.table-container {
		overflow-x: auto;
	}

	.cyber-table {
		width: 100%;
		border-collapse: collapse;
	}

	.cyber-table th {
		padding: 0.75rem 1rem;
		background: rgba(0, 255, 255, 0.05);
		text-align: left;
		font-size: 0.65rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ffff;
		border-bottom: 1px solid rgba(0, 255, 255, 0.2);
	}

	.cyber-table td {
		padding: 0.75rem 1rem;
		font-size: 0.85rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.03);
	}

	.cyber-table tbody tr {
		transition: background 0.2s ease;
		animation: rowFade 0.3s ease-out forwards;
		animation-delay: calc(var(--row-index) * 0.03s);
		opacity: 0;
	}

	@keyframes rowFade {
		from { opacity: 0; }
		to { opacity: 1; }
	}

	.cyber-table tbody tr:hover {
		background: rgba(0, 255, 255, 0.05);
	}

	.cyber-table tbody tr.anomaly-active {
		background: rgba(255, 68, 102, 0.05);
	}

	/* Cell styles */
	.name-cell { color: #fff; font-weight: 600; }
	.port-cell { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.ip-cell { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.port-num-cell { font-family: 'Share Tech Mono', monospace; color: #ff00ff; font-weight: 700; }
	.bytes-cell { color: #00ff88; font-weight: 600; }
	.flows-cell { color: #ffaa00; }
	.category-cell { color: #888; }
	.app-name-cell { color: #fff; font-weight: 500; }
	.type-cell { color: #ff00ff; font-weight: 600; }
	.desc-cell { color: #888; max-width: 300px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.date-cell { font-size: 0.75rem; color: #666; }
	.empty-cell { text-align: center; color: #444; padding: 2rem !important; }
	.empty-cell.success { color: #00ff88; }

	.proto-cell {
		display: flex;
		gap: 0.25rem;
		flex-wrap: wrap;
	}

	.proto-badge {
		padding: 0.2rem 0.5rem;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 4px;
		font-size: 0.65rem;
		color: #00ffff;
	}

	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.25rem 0.6rem;
		background: rgba(100, 100, 100, 0.2);
		border-radius: 4px;
		font-size: 0.65rem;
		letter-spacing: 1px;
		color: #888;
	}

	.status-badge.running {
		background: rgba(0, 255, 136, 0.15);
		color: #00ff88;
	}

	.status-dot {
		width: 6px;
		height: 6px;
		background: #666;
		border-radius: 50%;
	}

	.status-badge.running .status-dot {
		background: #00ff88;
		box-shadow: 0 0 8px #00ff88;
		animation: dotPulse 1s ease-in-out infinite;
	}

	@keyframes dotPulse {
		0%, 100% { transform: scale(1); }
		50% { transform: scale(1.3); }
	}

	.risk-badge {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.65rem;
		font-weight: 700;
		letter-spacing: 1px;
	}

	.risk-critical { background: rgba(255, 50, 50, 0.2); color: #ff4444; }
	.risk-high { background: rgba(255, 100, 50, 0.2); color: #ff6644; }
	.risk-medium { background: rgba(255, 170, 0, 0.2); color: #ffaa00; }
	.risk-low { background: rgba(0, 255, 136, 0.2); color: #00ff88; }

	.severity-badge {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.65rem;
		font-weight: 700;
	}

	.severity-critical { background: rgba(255, 50, 50, 0.2); color: #ff4444; }
	.severity-warning { background: rgba(255, 170, 0, 0.2); color: #ffaa00; }
	.severity-info { background: rgba(0, 170, 255, 0.2); color: #00aaff; }

	.resolve-badge {
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		font-size: 0.65rem;
		font-weight: 600;
		background: rgba(255, 170, 0, 0.15);
		color: #ffaa00;
	}

	.resolve-badge.resolved {
		background: rgba(0, 255, 136, 0.15);
		color: #00ff88;
	}

	.actions-cell {
		display: flex;
		gap: 0.5rem;
		justify-content: flex-end;
	}

	.action-btn {
		width: 32px;
		height: 32px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		font-size: 1rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn.start { border-color: rgba(0, 255, 136, 0.3); }
	.action-btn.start:hover { background: rgba(0, 255, 136, 0.15); box-shadow: 0 0 10px rgba(0, 255, 136, 0.3); }
	.action-btn.stop { border-color: rgba(255, 170, 0, 0.3); }
	.action-btn.stop:hover { background: rgba(255, 170, 0, 0.15); box-shadow: 0 0 10px rgba(255, 170, 0, 0.3); }
	.action-btn.delete { border-color: rgba(255, 68, 102, 0.3); }
	.action-btn.delete:hover { background: rgba(255, 68, 102, 0.15); box-shadow: 0 0 10px rgba(255, 68, 102, 0.3); }

	.resolve-btn {
		padding: 0.4rem 0.8rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 4px;
		color: #00ff88;
		font-family: inherit;
		font-size: 0.65rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.resolve-btn:hover {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.3);
	}

	/* Apps Panel */
	.apps-panel .panel-header {
		background: rgba(255, 0, 255, 0.05);
		border-bottom-color: rgba(255, 0, 255, 0.1);
	}

	.apps-panel .panel-title {
		color: #ff00ff;
	}

	.apps-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
		padding: 1rem;
	}

	.app-card {
		position: relative;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(255, 0, 255, 0.1);
		border-radius: 10px;
		padding: 1rem;
		animation: cardFade 0.3s ease-out forwards;
		animation-delay: calc(var(--card-index) * 0.05s);
		opacity: 0;
		overflow: hidden;
	}

	.app-card:hover {
		border-color: rgba(255, 0, 255, 0.3);
	}

	.app-name {
		font-weight: 600;
		color: #fff;
		margin-bottom: 0.25rem;
	}

	.app-category {
		font-size: 0.75rem;
		color: #666;
		margin-bottom: 0.5rem;
	}

	.app-bytes {
		font-size: 0.9rem;
		color: #00ff88;
		font-weight: 600;
	}

	.app-glow {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: linear-gradient(180deg, #ff00ff, #00ffff);
		opacity: 0;
		transition: opacity 0.2s ease;
	}

	.app-card:hover .app-glow {
		opacity: 1;
	}

	/* Form Panel */
	.form-panel {
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 12px;
		margin-bottom: 1.5rem;
		overflow: hidden;
	}

	.form-panel .panel-header {
		background: rgba(0, 255, 136, 0.05);
		border-bottom-color: rgba(0, 255, 136, 0.1);
	}

	.form-panel .panel-title {
		color: #00ff88;
	}

	.form-row {
		display: flex;
		gap: 1rem;
		padding: 1rem 1.25rem;
		align-items: flex-end;
		flex-wrap: wrap;
	}

	.form-group {
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
		flex: 1;
		min-width: 200px;
	}

	.port-group {
		flex: 0;
		min-width: 100px;
	}

	.form-label {
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
	}

	.cyber-input {
		padding: 0.6rem 0.8rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 6px;
		color: #e0e0e0;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.9rem;
		outline: none;
		transition: all 0.2s ease;
	}

	.cyber-input:focus {
		border-color: #00ff88;
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.2);
	}

	.add-btn {
		padding: 0.6rem 1.5rem;
		background: rgba(0, 255, 136, 0.15);
		border: 1px solid #00ff88;
		border-radius: 6px;
		color: #00ff88;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.add-btn:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.25);
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.4);
	}

	.add-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	/* Talkers Grid */
	.talkers-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
		gap: 1.5rem;
	}

	.talkers-list {
		padding: 0.5rem;
	}

	.talker-item {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.75rem 1rem;
		border-radius: 8px;
		animation: itemFade 0.3s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.03s);
		opacity: 0;
		border-left: 3px solid transparent;
		transition: all 0.2s ease;
	}

	.talker-item:hover {
		background: rgba(0, 255, 255, 0.05);
		border-left-color: #00ffff;
	}

	.talker-item.dest:hover {
		background: rgba(255, 0, 255, 0.05);
		border-left-color: #ff00ff;
	}

	.talker-rank {
		width: 28px;
		height: 28px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 50%;
		font-size: 0.75rem;
		font-weight: 700;
		color: #00ffff;
	}

	.talker-item.dest .talker-rank {
		background: rgba(255, 0, 255, 0.1);
		border-color: rgba(255, 0, 255, 0.3);
		color: #ff00ff;
	}

	.talker-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
	}

	.talker-ip {
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.9rem;
		color: #fff;
	}

	.talker-meta {
		font-size: 0.7rem;
		color: #555;
	}

	.talker-bytes {
		font-size: 1rem;
		font-weight: 700;
		color: #00ff88;
	}

	/* Empty State */
	.empty-state {
		text-align: center;
		padding: 2rem;
		color: #444;
		letter-spacing: 2px;
	}

	.empty-state.full {
		grid-column: 1 / -1;
	}

	/* Responsive */
	@media (max-width: 768px) {
		.header-content {
			flex-wrap: wrap;
			padding: 1rem;
		}

		.title-group {
			order: -1;
			width: 100%;
			margin-bottom: 0.5rem;
		}

		.content {
			padding: 1rem;
		}

		.tabs {
			padding: 0 1rem;
		}

		.tab {
			padding: 0.6rem 0.75rem;
		}

		.tab-text {
			display: none;
		}

		.stats-grid {
			grid-template-columns: repeat(2, 1fr);
		}

		.traffic-grid, .talkers-grid {
			grid-template-columns: 1fr;
		}

		.traffic-item {
			grid-template-columns: 30px 1fr;
			gap: 0.5rem;
		}

		.traffic-bytes, .traffic-bar {
			grid-column: 2;
		}

		.form-row {
			flex-direction: column;
		}

		.form-group, .port-group {
			width: 100%;
			min-width: unset;
		}

		.add-btn {
			width: 100%;
		}
	}
</style>
