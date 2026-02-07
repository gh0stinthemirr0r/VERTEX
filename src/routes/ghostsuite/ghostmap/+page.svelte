<script lang="ts">
	import { api } from '$lib/api/ghostsuite';
	import type { ScanProfile, ScanResult, ScanSummary, HostResult, MapPortResult } from '$lib/api/ghostsuite';
	import { onMount } from 'svelte';

	// Tab state
	let activeTab: 'scan' | 'results' | 'history' = 'scan';

	// Loading states
	let loading = false;
	let scanning = false;
	let loadingHistory = false;

	// Error state
	let error = '';

	// Scan form state
	let profiles: ScanProfile[] = [];
	let selectedProfile = 'quick_scan';
	let target = '';

	// Results state
	let currentResult: ScanResult | null = null;
	let selectedHost: HostResult | null = null;

	// History state
	let history: ScanSummary[] = [];

	const tabIcons: Record<string, string> = { scan: '🎯', results: '📡', history: '📜' };

	onMount(async () => {
		await loadProfiles();
		await loadHistory();
	});

	async function loadProfiles() {
		try { profiles = await api.ghostmap.getProfiles(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to load profiles'; }
	}

	async function loadHistory() {
		loadingHistory = true;
		try { history = await api.ghostmap.getHistory(20); }
		catch (e) { console.error('Failed to load history:', e); }
		finally { loadingHistory = false; }
	}

	async function startScan() {
		if (!target.trim()) { error = 'Please enter a target'; return; }
		scanning = true; error = ''; currentResult = null;
		try {
			currentResult = await api.ghostmap.quickScan(target.trim(), selectedProfile);
			activeTab = 'results';
			await loadHistory();
		} catch (e) { error = e instanceof Error ? e.message : 'Scan failed'; }
		finally { scanning = false; }
	}

	async function loadResult(scanId: string) {
		loading = true; error = '';
		try { currentResult = await api.ghostmap.getResult(scanId); selectedHost = null; activeTab = 'results'; }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to load result'; }
		finally { loading = false; }
	}

	async function deleteScan(scanId: string) {
		try {
			await api.ghostmap.deleteScan(scanId);
			await loadHistory();
			if (currentResult?.id === scanId) currentResult = null;
		} catch (e) { console.error('Failed to delete scan:', e); }
	}

	function selectHost(host: HostResult) { selectedHost = host; }

	function getStateColor(state: string): string {
		switch (state) {
			case 'open': return '#00ff88';
			case 'closed': return '#ff4466';
			case 'filtered': case 'open_filtered': return '#ffaa00';
			default: return '#666666';
		}
	}

	function formatDuration(seconds: number): string {
		if (seconds < 60) return `${seconds.toFixed(1)}s`;
		const mins = Math.floor(seconds / 60);
		const secs = seconds % 60;
		return `${mins}m ${secs.toFixed(0)}s`;
	}
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="radar-sweep"></div>
		<div class="scan-particles">
			{#each Array(12) as _, i}
				<div class="particle" style="--particle-index: {i}"></div>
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
				<div class="map-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="mapGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="3s" repeatCount="indefinite"/></stop>
								<stop offset="100%" style="stop-color:#ff00ff"><animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="3s" repeatCount="indefinite"/></stop>
							</linearGradient>
						</defs>
						<circle cx="50" cy="50" r="35" fill="none" stroke="url(#mapGrad)" stroke-width="3" opacity="0.3"/>
						<circle cx="50" cy="50" r="25" fill="none" stroke="url(#mapGrad)" stroke-width="2" opacity="0.5"/>
						<circle cx="50" cy="50" r="15" fill="none" stroke="url(#mapGrad)" stroke-width="2" opacity="0.7"/>
						<circle cx="50" cy="50" r="5" fill="url(#mapGrad)"/>
						<line x1="50" y1="10" x2="50" y2="90" stroke="url(#mapGrad)" stroke-width="1" opacity="0.3"/>
						<line x1="10" y1="50" x2="90" y2="50" stroke="url(#mapGrad)" stroke-width="1" opacity="0.3"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST MAP</h1>
					<span class="page-subtitle">NETWORK RECONNAISSANCE SCANNER</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['scan', 'results', 'history'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => activeTab = tab}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'scan' ? 'NEW SCAN' : tab.toUpperCase()}</span>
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
		<!-- Scan Tab -->
		{#if activeTab === 'scan'}
			<div class="scan-section">
				<div class="scan-form panel">
					<div class="panel-header">
						<span class="panel-icon">🎯</span>
						<h3 class="panel-title">QUICK SCAN</h3>
					</div>
					<div class="form-content">
						<div class="form-row">
							<div class="form-group target-group">
								<label>TARGET</label>
								<div class="target-input-wrapper">
									<span class="target-icon">◎</span>
									<input type="text" class="cyber-input target-input" bind:value={target} placeholder="IP, hostname, CIDR (e.g., 192.168.1.0/24)" on:keydown={(e) => e.key === 'Enter' && startScan()} />
								</div>
							</div>
							<div class="form-group profile-group">
								<label>PROFILE</label>
								<select class="cyber-select" bind:value={selectedProfile}>
									{#each profiles as profile}
										<option value={profile.id}>{profile.name}</option>
									{/each}
								</select>
							</div>
							<div class="form-group">
								<button class="scan-btn" on:click={startScan} disabled={scanning}>
									{#if scanning}
										<span class="scan-spinner"></span>
										<span>SCANNING...</span>
									{:else}
										<span class="scan-icon">▶</span>
										<span>START SCAN</span>
									{/if}
								</button>
							</div>
						</div>

						{#if selectedProfile}
							{#each profiles.filter(p => p.id === selectedProfile) as profile}
								<div class="profile-info">
									<p class="profile-desc">{profile.description}</p>
									<code class="profile-cmd">{profile.command_template}</code>
								</div>
							{/each}
						{/if}
					</div>
				</div>

				<div class="profiles-panel panel">
					<div class="panel-header">
						<span class="panel-icon">📋</span>
						<h3 class="panel-title">SCAN PROFILES</h3>
					</div>
					<div class="profiles-grid">
						{#each profiles as profile, i}
							<button class="profile-card" class:selected={selectedProfile === profile.id} style="--card-index: {i}" on:click={() => selectedProfile = profile.id}>
								<span class="profile-name">{profile.name}</span>
								<span class="profile-category">{profile.category}</span>
								<span class="profile-desc">{profile.description}</span>
							</button>
						{/each}
					</div>
				</div>
			</div>

		<!-- Results Tab -->
		{:else if activeTab === 'results'}
			{#if loading}
				<div class="loading-state">
					<div class="spinner"></div>
					<span>LOADING RESULTS...</span>
				</div>
			{:else if currentResult}
				<div class="results-section">
					<!-- Stats Bar -->
					<div class="stats-bar">
						<div class="stat-card" style="--stat-color: #00ffff; --stat-index: 0">
							<div class="stat-glow"></div>
							<div class="stat-value">{currentResult.stats.hosts_total}</div>
							<div class="stat-label">TOTAL HOSTS</div>
						</div>
						<div class="stat-card" style="--stat-color: #00ff88; --stat-index: 1">
							<div class="stat-glow"></div>
							<div class="stat-value">{currentResult.stats.hosts_up}</div>
							<div class="stat-label">HOSTS UP</div>
						</div>
						<div class="stat-card" style="--stat-color: #ff00ff; --stat-index: 2">
							<div class="stat-glow"></div>
							<div class="stat-value">{currentResult.stats.ports_open}</div>
							<div class="stat-label">OPEN PORTS</div>
						</div>
						<div class="stat-card" style="--stat-color: #ffaa00; --stat-index: 3">
							<div class="stat-glow"></div>
							<div class="stat-value">{formatDuration(currentResult.stats.elapsed_seconds)}</div>
							<div class="stat-label">DURATION</div>
						</div>
						<div class="command-display">
							<code>{currentResult.command_line}</code>
						</div>
					</div>

					<div class="results-grid">
						<!-- Hosts Panel -->
						<div class="hosts-panel panel">
							<div class="panel-header">
								<span class="panel-icon">🖥️</span>
								<h3 class="panel-title">HOSTS ({currentResult.hosts.length})</h3>
							</div>
							<div class="hosts-list">
								{#each currentResult.hosts as host, i}
									<button class="host-card" class:selected={selectedHost?.ip === host.ip} class:up={host.status.state === 'up'} class:down={host.status.state === 'down'} style="--host-index: {i}" on:click={() => selectHost(host)}>
										<div class="host-status-dot" class:up={host.status.state === 'up'}></div>
										<span class="host-ip">{host.ip}</span>
										<span class="host-state">{host.status.state.toUpperCase()}</span>
										<span class="host-ports">{host.ports.filter(p => p.state === 'open').length} open</span>
									</button>
								{/each}
							</div>
						</div>

						<!-- Ports Panel -->
						<div class="ports-panel panel">
							{#if selectedHost}
								<div class="panel-header">
									<span class="panel-icon">🔌</span>
									<h3 class="panel-title">PORTS FOR {selectedHost.ip}</h3>
								</div>
								<div class="ports-table">
									{#if selectedHost.ports.filter(p => p.state === 'open').length === 0}
										<div class="no-ports">
											<span class="no-icon">🚫</span>
											<span>No open ports found</span>
										</div>
									{:else}
										<table class="cyber-table">
											<thead>
												<tr><th>PORT</th><th>PROTOCOL</th><th>STATE</th><th>SERVICE</th><th>REASON</th></tr>
											</thead>
											<tbody>
												{#each selectedHost.ports.filter(p => p.state === 'open') as port, i}
													<tr style="--row-index: {i}">
														<td class="port-num">{port.port}</td>
														<td class="proto">{port.protocol}</td>
														<td><span class="port-state" style="--state-color: {getStateColor(port.state)}">{port.state}</span></td>
														<td class="service">{port.service?.name ?? '-'}</td>
														<td class="reason">{port.reason}</td>
													</tr>
												{/each}
											</tbody>
										</table>
									{/if}
								</div>
							{:else}
								<div class="select-host">
									<div class="select-icon">👈</div>
									<span>Select a host to view port details</span>
								</div>
							{/if}
						</div>
					</div>
				</div>
			{:else}
				<div class="no-results panel">
					<div class="no-icon">📡</div>
					<p>No scan results. Run a scan to see results here.</p>
					<button class="scan-btn" on:click={() => activeTab = 'scan'}>
						<span class="scan-icon">🎯</span>
						<span>START A SCAN</span>
					</button>
				</div>
			{/if}

		<!-- History Tab -->
		{:else if activeTab === 'history'}
			<div class="history-panel panel">
				<div class="panel-header">
					<span class="panel-icon">📜</span>
					<h3 class="panel-title">SCAN HISTORY</h3>
					<button class="refresh-btn" on:click={loadHistory} disabled={loadingHistory}>
						{#if loadingHistory}<span class="btn-spinner"></span>{:else}🔄{/if} REFRESH
					</button>
				</div>

				{#if history.length === 0}
					<div class="no-history">
						<span class="no-icon">📭</span>
						<span>No scan history yet</span>
					</div>
				{:else}
					<div class="history-table">
						<table class="cyber-table">
							<thead>
								<tr><th>STARTED</th><th>TARGET</th><th>STATUS</th><th>HOSTS</th><th>PORTS</th><th>DURATION</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each history as scan, i}
									<tr style="--row-index: {i}">
										<td class="timestamp">{new Date(scan.started_at).toLocaleString()}</td>
										<td class="target-cell" title={scan.command_line}>{scan.command_line.split(' ').pop() ?? scan.command_line}</td>
										<td><span class="status-badge status-{scan.status}">{scan.status}</span></td>
										<td class="hosts-cell">{scan.hosts_up}/{scan.hosts_total}</td>
										<td class="ports-cell">{scan.ports_open}</td>
										<td class="duration-cell">{formatDuration(scan.elapsed_seconds)}</td>
										<td class="actions">
											<button class="action-btn view" on:click={() => loadResult(scan.id)}>VIEW</button>
											<button class="action-btn delete" on:click={() => deleteScan(scan.id)}>🗑️</button>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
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
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(255, 0, 255, 0.02) 100%); background-size: 50px 50px; }
	.radar-sweep { position: absolute; top: 50%; left: 50%; width: 600px; height: 600px; transform: translate(-50%, -50%); background: conic-gradient(from 0deg, transparent 0deg, rgba(0, 255, 255, 0.1) 30deg, transparent 60deg); border-radius: 50%; animation: radarSweep 4s linear infinite; opacity: 0.5; }
	@keyframes radarSweep { from { transform: translate(-50%, -50%) rotate(0deg); } to { transform: translate(-50%, -50%) rotate(360deg); } }
	.scan-particles { position: absolute; inset: 0; }
	.particle { position: absolute; width: 4px; height: 4px; background: #00ffff; border-radius: 50%; left: calc(var(--particle-index) * 8% + 5%); top: calc(var(--particle-index) * 7% + 10%); animation: particlePulse 3s ease-in-out infinite; animation-delay: calc(var(--particle-index) * 0.2s); }
	@keyframes particlePulse { 0%, 100% { transform: scale(1); opacity: 0.3; } 50% { transform: scale(2); opacity: 0.8; } }

	/* Header */
	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ffff, #ff00ff, #00ffff, transparent); box-shadow: 0 0 20px #00ffff; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 1rem 2rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 255, 0.05); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #00ffff; text-decoration: none; font-size: 0.75rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 255, 0.15); border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.3); }
	.title-group { display: flex; align-items: center; gap: 1rem; }
	.map-icon { width: 50px; height: 50px; }
	.map-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6)); animation: iconSpin 10s linear infinite; }
	@keyframes iconSpin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
	.page-title { font-size: 1.5rem; font-weight: 900; letter-spacing: 4px; margin: 0; background: linear-gradient(135deg, #00ffff, #ff00ff); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.55rem; letter-spacing: 3px; color: #666; display: block; margin-top: 2px; }

	/* Tabs */
	.tabs { display: flex; gap: 0.25rem; padding: 0 2rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1.25rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.tab:hover { color: #888; }
	.tab.active { color: #00ffff; text-shadow: 0 0 10px #00ffff; }
	.tab-icon { font-size: 1rem; }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ffff; box-shadow: 0 0 10px #00ffff; opacity: 0; transition: opacity 0.3s ease; }
	.tab.active .tab-glow { opacity: 1; }

	/* Error */
	.error-banner { position: relative; display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 2rem; margin: 1rem 2rem 0; background: rgba(255, 50, 50, 0.1); border: 1px solid rgba(255, 50, 50, 0.3); border-radius: 8px; }
	.error-pulse { position: absolute; left: 0; top: 0; bottom: 0; width: 3px; background: #ff3232; border-radius: 8px 0 0 8px; animation: errorPulse 1s ease-in-out infinite; }
	@keyframes errorPulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
	.error-icon { font-size: 1rem; }
	.error-text { flex: 1; color: #ff6b6b; font-size: 0.85rem; }
	.error-close { background: transparent; border: none; color: #ff6b6b; font-size: 1.2rem; cursor: pointer; }

	/* Content */
	.content { padding: 1.5rem 2rem; position: relative; z-index: 10; }

	/* Panels */
	.panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 12px; overflow: hidden; }
	.panel-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 255, 0.05); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.panel-icon { font-size: 1rem; }
	.panel-title { flex: 1; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; margin: 0; }

	/* Scan Section */
	.scan-section { display: flex; flex-direction: column; gap: 1.5rem; }
	.form-content { padding: 1.25rem; }
	.form-row { display: flex; gap: 1rem; align-items: flex-end; flex-wrap: wrap; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group label { font-size: 0.6rem; letter-spacing: 2px; color: #666; }
	.target-group { flex: 1; min-width: 250px; }
	.target-input-wrapper { position: relative; }
	.target-icon { position: absolute; left: 1rem; top: 50%; transform: translateY(-50%); font-size: 1rem; color: #00ffff; }
	.cyber-input, .cyber-select { padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.4); border: 2px solid rgba(0, 255, 255, 0.3); border-radius: 8px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.95rem; outline: none; transition: all 0.3s ease; }
	.target-input { padding-left: 2.5rem; width: 100%; }
	.cyber-input:focus, .cyber-select:focus { border-color: #00ffff; box-shadow: 0 0 20px rgba(0, 255, 255, 0.3); }
	.cyber-select { cursor: pointer; min-width: 180px; }
	.cyber-select option { background: #0a0a15; }

	.scan-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1.5rem; background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(255, 0, 255, 0.2)); border: 2px solid #00ffff; border-radius: 8px; color: #00ffff; font-family: inherit; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.scan-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3)); box-shadow: 0 0 30px rgba(0, 255, 255, 0.4); transform: translateY(-2px); }
	.scan-btn:disabled { opacity: 0.6; cursor: not-allowed; }
	.scan-icon { font-size: 1rem; }
	.scan-spinner { width: 16px; height: 16px; border: 2px solid rgba(0, 255, 255, 0.3); border-top-color: #00ffff; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.profile-info { margin-top: 1rem; padding: 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 8px; }
	.profile-desc { margin: 0 0 0.5rem; color: #888; font-size: 0.85rem; }
	.profile-cmd { font-size: 0.8rem; color: #00ffff; }

	/* Profiles Grid */
	.profiles-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 1rem; padding: 1.25rem; }
	.profile-card { display: flex; flex-direction: column; padding: 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 8px; cursor: pointer; text-align: left; transition: all 0.3s ease; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.profile-card:hover { border-color: rgba(0, 255, 255, 0.3); background: rgba(0, 255, 255, 0.05); }
	.profile-card.selected { border-color: #00ffff; background: rgba(0, 255, 255, 0.1); box-shadow: 0 0 20px rgba(0, 255, 255, 0.2); }
	.profile-name { font-weight: 600; color: #fff; margin-bottom: 0.25rem; }
	.profile-category { font-size: 0.65rem; color: #ff00ff; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 0.5rem; }
	.profile-card .profile-desc { font-size: 0.75rem; color: #666; margin: 0; }

	/* Stats Bar */
	.stats-bar { display: flex; flex-wrap: wrap; gap: 1rem; align-items: center; margin-bottom: 1.5rem; }
	.stat-card { position: relative; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 10px; padding: 1rem 1.5rem; text-align: center; animation: cardFade 0.4s ease-out forwards; animation-delay: calc(var(--stat-index) * 0.1s); opacity: 0; min-width: 120px; }
	.stat-glow { position: absolute; top: 0; left: 0; right: 0; height: 3px; background: var(--stat-color); box-shadow: 0 0 15px var(--stat-color); border-radius: 10px 10px 0 0; }
	.stat-value { font-size: 1.5rem; font-weight: 900; color: var(--stat-color); text-shadow: 0 0 15px var(--stat-color); }
	.stat-label { font-size: 0.55rem; letter-spacing: 1px; color: #666; margin-top: 0.25rem; }
	.command-display { flex: 1; text-align: right; }
	.command-display code { font-size: 0.75rem; color: #555; font-family: 'Share Tech Mono', monospace; }

	/* Results Grid */
	.results-grid { display: grid; grid-template-columns: 320px 1fr; gap: 1.5rem; }

	/* Hosts Panel */
	.hosts-list { display: flex; flex-direction: column; gap: 0.5rem; padding: 0.75rem; max-height: 500px; overflow-y: auto; }
	.host-card { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 8px; cursor: pointer; text-align: left; transition: all 0.2s ease; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--host-index) * 0.03s); opacity: 0; }
	.host-card:hover { border-color: rgba(0, 255, 255, 0.3); background: rgba(0, 255, 255, 0.05); }
	.host-card.selected { border-color: #00ffff; background: rgba(0, 255, 255, 0.1); }
	.host-status-dot { width: 10px; height: 10px; border-radius: 50%; background: #666; }
	.host-status-dot.up { background: #00ff88; box-shadow: 0 0 10px #00ff88; animation: dotPulse 1.5s ease-in-out infinite; }
	@keyframes dotPulse { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.2); } }
	.host-ip { flex: 1; font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.host-state { font-size: 0.65rem; letter-spacing: 1px; padding: 0.2rem 0.5rem; border-radius: 4px; }
	.host-card.up .host-state { color: #00ff88; background: rgba(0, 255, 136, 0.1); }
	.host-card.down .host-state { color: #ff4466; background: rgba(255, 68, 102, 0.1); }
	.host-ports { font-size: 0.75rem; color: #888; }

	/* Ports Panel */
	.ports-table { padding: 0.75rem; overflow-x: auto; }
	.cyber-table { width: 100%; border-collapse: collapse; }
	.cyber-table th { padding: 0.75rem 1rem; background: rgba(0, 255, 255, 0.05); text-align: left; font-size: 0.65rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; border-bottom: 1px solid rgba(0, 255, 255, 0.2); }
	.cyber-table td { padding: 0.75rem 1rem; font-size: 0.85rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); }
	.cyber-table tbody tr { transition: background 0.2s ease; animation: rowFade 0.3s ease-out forwards; animation-delay: calc(var(--row-index) * 0.03s); opacity: 0; }
	@keyframes rowFade { from { opacity: 0; } to { opacity: 1; } }
	.cyber-table tbody tr:hover { background: rgba(0, 255, 255, 0.05); }
	.port-num { font-family: 'Share Tech Mono', monospace; color: #ff00ff; font-weight: 700; font-size: 1rem; }
	.proto { color: #888; text-transform: uppercase; }
	.port-state { display: inline-flex; padding: 0.2rem 0.5rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--state-color); border-radius: 4px; font-size: 0.65rem; font-weight: 600; color: var(--state-color); text-transform: uppercase; letter-spacing: 1px; }
	.service { color: #00ff88; }
	.reason { color: #555; font-size: 0.75rem; }

	.select-host, .no-ports { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.75rem; padding: 3rem; color: #444; }
	.select-icon, .no-icon { font-size: 2rem; opacity: 0.5; }

	/* No Results */
	.no-results { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1rem; padding: 3rem; text-align: center; }
	.no-results p { color: #666; margin: 0; }

	/* History */
	.history-table { padding: 0.75rem; overflow-x: auto; }
	.refresh-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 6px; color: #00ffff; font-family: inherit; font-size: 0.7rem; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.refresh-btn:hover:not(:disabled) { background: rgba(0, 255, 255, 0.2); }
	.btn-spinner { width: 12px; height: 12px; border: 2px solid rgba(0, 255, 255, 0.3); border-top-color: #00ffff; border-radius: 50%; animation: spin 0.8s linear infinite; }
	.timestamp { font-size: 0.8rem; color: #666; }
	.target-cell { font-family: 'Share Tech Mono', monospace; color: #00ffff; max-width: 180px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.status-badge { display: inline-flex; padding: 0.2rem 0.5rem; border-radius: 4px; font-size: 0.65rem; font-weight: 600; letter-spacing: 1px; text-transform: uppercase; }
	.status-completed { background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.3); color: #00ff88; }
	.status-running { background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); color: #00ffff; }
	.status-failed, .status-cancelled { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); color: #ff4466; }
	.hosts-cell { color: #00ff88; font-weight: 500; }
	.ports-cell { color: #ff00ff; font-weight: 500; }
	.duration-cell { color: #ffaa00; }
	.actions { display: flex; gap: 0.5rem; }
	.action-btn { padding: 0.3rem 0.6rem; border-radius: 4px; font-family: inherit; font-size: 0.65rem; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.action-btn.view { background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); color: #00ffff; }
	.action-btn.view:hover { background: rgba(0, 255, 255, 0.2); }
	.action-btn.delete { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); color: #ff4466; }
	.action-btn.delete:hover { background: rgba(255, 68, 102, 0.2); }

	.no-history { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.75rem; padding: 3rem; color: #444; }

	/* Loading */
	.loading-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 4rem; gap: 1rem; color: #666; }
	.spinner { width: 40px; height: 40px; border: 3px solid rgba(0, 255, 255, 0.2); border-top-color: #00ffff; border-radius: 50%; animation: spin 1s linear infinite; }

	/* Responsive */
	@media (max-width: 900px) {
		.results-grid { grid-template-columns: 1fr; }
		.hosts-list { max-height: 300px; }
	}
	@media (max-width: 768px) {
		.header-content { padding: 1rem; }
		.content { padding: 1rem; }
		.tabs { padding: 0 1rem; }
		.tab { padding: 0.6rem 0.75rem; }
		.tab-text { display: none; }
		.form-row { flex-direction: column; }
		.target-group, .profile-group { min-width: 100%; }
		.scan-btn { width: 100%; justify-content: center; }
		.stats-bar { justify-content: center; }
		.stat-card { min-width: 100px; }
		.command-display { display: none; }
	}
</style>
