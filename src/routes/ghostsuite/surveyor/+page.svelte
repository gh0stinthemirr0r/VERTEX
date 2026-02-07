<!--
  ENDPOINT SURVEYOR - Port Scanning & Service Detection
  Cyberpunk Edition - Radar Scanner Theme
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { slide, fade } from 'svelte/transition';
	import { api, type SurveyorScanResult, type SurveyorScanConfig, type SurveyorScanSummary, type SurveyorQuickScanResult } from '$lib/api/ghostsuite';

	let targetInput = '';
	let targets: string[] = [];
	let config: SurveyorScanConfig | null = null;
	let results: SurveyorScanResult[] = [];
	let summary: SurveyorScanSummary | null = null;
	let quickResult: SurveyorQuickScanResult | null = null;

	let isScanning = false;
	let isQuickScanning = false;
	let activeTab: 'scan' | 'results' | 'config' = 'scan';
	let selectedResult: SurveyorScanResult | null = null;
	let error: string | null = null;
	let mounted = false;

	let portStart = 1;
	let portEnd = 1024;
	let timeoutMs = 2000;
	let concurrentScans = 100;
	let serviceDetection = true;
	let bannerGrab = true;
	let scanUdp = false;

	onMount(async () => {
		mounted = true;
		try {
			config = await api.surveyor.getConfig();
			if (config) { portStart = config.port_start; portEnd = config.port_end; timeoutMs = config.timeout_ms; concurrentScans = config.concurrent_scans; serviceDetection = config.service_detection; bannerGrab = config.banner_grab; scanUdp = config.scan_udp; }
			const prevResults = await api.surveyor.getResults();
			if (prevResults) { results = prevResults; summary = await api.surveyor.getSummary(); }
			const status = await api.surveyor.getStatus();
			isScanning = status.is_scanning;
		} catch (e) { error = e instanceof Error ? e.message : String(e); }
	});

	function addTarget() { if (targetInput.trim() && !targets.includes(targetInput.trim())) { targets = [...targets, targetInput.trim()]; targetInput = ''; } }
	function removeTarget(target: string) { targets = targets.filter(t => t !== target); }
	async function saveConfig() { try { await api.surveyor.saveConfig({ targets: [], port_start: portStart, port_end: portEnd, scan_udp: scanUdp, udp_port_start: 53, udp_port_end: 161, timeout_ms: timeoutMs, concurrent_scans: concurrentScans, service_detection: serviceDetection, banner_grab: bannerGrab, os_detection: true, excluded_ports: [] }); error = null; } catch (e) { error = e instanceof Error ? e.message : String(e); } }

	async function startScan() {
		if (targets.length === 0) { error = 'Please add at least one target'; return; }
		try { await saveConfig(); error = null; isScanning = true; results = await api.surveyor.scan({ targets, config: { targets: [], port_start: portStart, port_end: portEnd, scan_udp: scanUdp, udp_port_start: 53, udp_port_end: 161, timeout_ms: timeoutMs, concurrent_scans: concurrentScans, service_detection: serviceDetection, banner_grab: bannerGrab, os_detection: true, excluded_ports: [] } }); summary = await api.surveyor.getSummary(); isScanning = false; activeTab = 'results'; }
		catch (e) { error = e instanceof Error ? e.message : String(e); isScanning = false; }
	}

	async function quickScan() {
		if (!targetInput.trim()) { error = 'Please enter a target'; return; }
		try { error = null; isQuickScanning = true; quickResult = await api.surveyor.quickScan({ target: targetInput.trim(), timeout_ms: 2000 }); isQuickScanning = false; }
		catch (e) { error = e instanceof Error ? e.message : String(e); isQuickScanning = false; }
	}

	async function clearResults() { await api.surveyor.clearResults(); results = []; summary = null; selectedResult = null; quickResult = null; }
	function formatDuration(ms: number): string { if (ms < 1000) return `${ms}ms`; if (ms < 60000) return `${(ms / 1000).toFixed(1)}s`; return `${(ms / 60000).toFixed(1)}m`; }
</script>

<svelte:head><title>GHOSTSHELL - Surveyor</title></svelte:head>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="radar-sweep"><div class="radar-beam"></div><div class="radar-ring r1"></div><div class="radar-ring r2"></div><div class="radar-ring r3"></div></div>
		<div class="scan-particles">{#each Array(20) as _, i}<div class="scan-particle" style="--sp-index: {i}"></div>{/each}</div>
		<div class="orbs"><div class="orb orb-cyan"></div><div class="orb orb-amber"></div><div class="orb orb-green"></div></div>
	</div>

	{#if mounted}
		<header class="page-header">
			<div class="header-glow"></div>
			<div class="header-content">
				<a href="/ghostsuite" class="back-link">← BACK</a>
				<div class="title-group">
					<div class="radar-icon">
						<svg viewBox="0 0 80 80" xmlns="http://www.w3.org/2000/svg">
							<defs><linearGradient id="radarGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#00d4ff"/><stop offset="50%" style="stop-color:#ffaa00"/><stop offset="100%" style="stop-color:#00ff88"/></linearGradient></defs>
							<circle cx="40" cy="40" r="35" fill="none" stroke="url(#radarGrad)" stroke-width="2" opacity="0.3"/>
							<circle cx="40" cy="40" r="25" fill="none" stroke="url(#radarGrad)" stroke-width="2" opacity="0.5"/>
							<circle cx="40" cy="40" r="15" fill="none" stroke="url(#radarGrad)" stroke-width="2" opacity="0.7"/>
							<circle cx="40" cy="40" r="4" fill="#00ff88"/>
							<line x1="40" y1="40" x2="40" y2="5" stroke="url(#radarGrad)" stroke-width="2" transform-origin="40 40"><animateTransform attributeName="transform" type="rotate" from="0 40 40" to="360 40 40" dur="3s" repeatCount="indefinite"/></line>
						</svg>
					</div>
					<div class="title-text"><h1><span class="title-end">END</span><span class="title-point">POINT</span> <span class="title-surveyor">SURVEYOR</span></h1><span class="page-subtitle">PORT SCANNING & SERVICE DETECTION</span></div>
				</div>
				<div class="header-actions">
					{#if isScanning}<span class="status-badge scanning"><span class="pulse"></span>Scanning...</span>
					{:else if results.length > 0}<span class="status-badge ready"><span class="ready-dot"></span>{results.length} Results</span>{/if}
				</div>
			</div>
			<div class="header-border"></div>
		</header>

		<nav class="tabs-row">
			<button class="tab" class:active={activeTab === 'scan'} on:click={() => activeTab = 'scan'}><span class="tab-icon">🎯</span> Scan</button>
			<button class="tab" class:active={activeTab === 'results'} on:click={() => activeTab = 'results'}><span class="tab-icon">📊</span> Results {#if results.length > 0}<span class="tab-badge">{results.length}</span>{/if}</button>
			<button class="tab" class:active={activeTab === 'config'} on:click={() => activeTab = 'config'}><span class="tab-icon">⚙️</span> Config</button>
		</nav>

		{#if error}<div class="alert alert-error" transition:slide><span>⚠️</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>✕</button></div>{/if}

		<main class="content">
			{#if activeTab === 'scan'}
				<section class="scan-section" transition:fade>
					<div class="card target-card">
						<div class="section-header cyan"><span class="section-icon">🎯</span><h2>TARGET CONFIGURATION</h2></div>
						<div class="card-content">
							<div class="input-row">
								<div class="form-group flex-1" style="--field-index: 0"><label>TARGET (IP, HOSTNAME, OR CIDR)</label><div class="input-with-btn"><div class="input-wrapper"><input type="text" bind:value={targetInput} placeholder="e.g. 192.168.1.1 or example.com" on:keydown={(e) => e.key === 'Enter' && addTarget()} /><div class="input-glow"></div></div><button class="btn btn-ghost small" on:click={addTarget}>+ ADD</button></div></div>
								<button class="btn btn-amber" on:click={quickScan} disabled={isQuickScanning || !targetInput.trim()}>{#if isQuickScanning}<span class="spinner"></span>{:else}⚡{/if} QUICK SCAN</button>
							</div>

							{#if targets.length > 0}
								<div class="target-list" transition:slide><label>TARGETS ({targets.length})</label><div class="targets">{#each targets as target, i}<div class="target-chip" style="--chip-index: {i}"><span class="chip-icon">🖥️</span><span>{target}</span><button class="remove-btn" on:click={() => removeTarget(target)}>✕</button></div>{/each}</div></div>
							{/if}

							<div class="action-row">
								{#if isScanning}<button class="btn btn-magenta" disabled><span class="spinner"></span> RUNNING SCAN...</button>
								{:else}<button class="btn btn-cyan large" on:click={startScan} disabled={targets.length === 0}>🚀 START FULL SCAN</button>{/if}
								{#if results.length > 0}<button class="btn btn-ghost" on:click={clearResults}>🗑️ CLEAR</button>{/if}
							</div>
						</div>
					</div>

					{#if quickResult}
						<div class="card quick-result-card" transition:slide>
							<div class="quick-header"><h3>⚡ Quick Scan: {quickResult.target}</h3><span class="status-indicator" class:online={quickResult.is_online}>{quickResult.is_online ? '🟢 Online' : '🔴 Offline'}</span></div>
							<div class="quick-stats">
								<div class="stat-card" style="--stat-index: 0"><span class="stat-value">{quickResult.open_ports.length}</span><span class="stat-label">Open Ports</span></div>
								<div class="stat-card" style="--stat-index: 1"><span class="stat-value">{quickResult.scan_time_ms}ms</span><span class="stat-label">Scan Time</span></div>
							</div>
							{#if quickResult.open_ports.length > 0}
								<div class="quick-ports"><label>OPEN PORTS</label><div class="port-grid">{#each quickResult.open_ports as port, i}<div class="port-card" style="--port-index: {i}"><span class="port-number">{port.port}</span><span class="port-service">{port.service}</span><span class="port-time">{port.response_time_ms}ms</span></div>{/each}</div></div>
							{/if}
						</div>
					{/if}
				</section>

			{:else if activeTab === 'results'}
				<section class="results-section" transition:fade>
					{#if summary}
						<div class="summary-grid">
							<div class="summary-card" style="--card-index: 0"><span class="card-icon">🖥️</span><span class="summary-value">{summary.hosts_scanned}</span><span class="summary-label">Hosts Scanned</span></div>
							<div class="summary-card online" style="--card-index: 1"><span class="card-icon">🟢</span><span class="summary-value">{summary.hosts_online}</span><span class="summary-label">Hosts Online</span></div>
							<div class="summary-card" style="--card-index: 2"><span class="card-icon">🔓</span><span class="summary-value">{summary.open_tcp_ports}</span><span class="summary-label">Open TCP</span></div>
							<div class="summary-card" style="--card-index: 3"><span class="card-icon">⏱️</span><span class="summary-value">{formatDuration(summary.duration_ms)}</span><span class="summary-label">Duration</span></div>
							<div class="summary-card" style="--card-index: 4"><span class="card-icon">⚡</span><span class="summary-value">{summary.scan_rate.toFixed(1)}</span><span class="summary-label">Ports/sec</span></div>
							<div class="summary-card" style="--card-index: 5"><span class="card-icon">🔧</span><span class="summary-value">{summary.services_detected.length}</span><span class="summary-label">Services</span></div>
						</div>
					{/if}

					<div class="results-container">
						<div class="results-list">
							<div class="list-header"><span class="section-icon">📋</span><h3>SCAN RESULTS</h3></div>
							{#each results as result, i}
								<button class="result-item" class:selected={selectedResult === result} style="--result-index: {i}" on:click={() => selectedResult = result}>
									<span class="status-dot" class:online={result.is_online}></span>
									<div class="result-info"><span class="result-target">{result.target}</span>{#if result.ip_address}<span class="result-ip">{result.ip_address}</span>{/if}</div>
									<div class="result-ports"><span class="port-count">{result.open_ports.length}</span><span class="port-label">ports</span></div>
								</button>
							{/each}
							{#if results.length === 0}<div class="empty-state"><span class="empty-icon">📡</span><p>No results yet</p></div>{/if}
						</div>

						<div class="result-detail">
							{#if selectedResult}
								<div class="detail-header"><h3>{selectedResult.target}</h3><span class="status-badge-detail" class:online={selectedResult.is_online}>{selectedResult.is_online ? '🟢 Online' : '🔴 Offline'}</span></div>
								<div class="detail-info">
									{#if selectedResult.ip_address}<div class="info-row" style="--info-index: 0"><span class="info-label">IP Address</span><span class="info-value">{selectedResult.ip_address}</span></div>{/if}
									{#if selectedResult.os_hint}<div class="info-row" style="--info-index: 1"><span class="info-label">OS Hint</span><span class="info-value">{selectedResult.os_hint}</span></div>{/if}
									{#if selectedResult.ping_ms}<div class="info-row" style="--info-index: 2"><span class="info-label">Ping</span><span class="info-value">{selectedResult.ping_ms}ms</span></div>{/if}
									<div class="info-row" style="--info-index: 3"><span class="info-label">Duration</span><span class="info-value">{formatDuration(selectedResult.duration_ms)}</span></div>
								</div>
								{#if selectedResult.open_ports.length > 0}
									<div class="detail-ports"><h4>🔓 Open Ports ({selectedResult.open_ports.length})</h4><div class="ports-table"><div class="table-header"><span>Port</span><span>Service</span><span>Version</span><span>Time</span></div>{#each selectedResult.open_ports as port, i}<div class="table-row" style="--row-index: {i}"><span class="port-num">{port.port}</span><span class="port-svc">{port.service || 'Unknown'}</span><span class="port-ver">{port.version || '-'}</span><span class="port-time">{port.response_time_ms}ms</span></div>{/each}</div></div>
								{:else}<div class="empty-state"><span class="empty-icon">🔒</span><p>No open ports found</p></div>{/if}
								{#if selectedResult.error}<div class="detail-error">⚠️ {selectedResult.error}</div>{/if}
							{:else}<div class="empty-state"><span class="empty-icon">👆</span><p>Select a host to view details</p></div>{/if}
						</div>
					</div>
				</section>

			{:else if activeTab === 'config'}
				<section class="config-section" transition:fade>
					<div class="card config-card">
						<div class="section-header green"><span class="section-icon">⚙️</span><h2>SCAN CONFIGURATION</h2></div>
						<div class="card-content">
							<div class="config-grid">
								<div class="form-group" style="--config-index: 0"><label>PORT START</label><div class="input-wrapper"><input type="number" bind:value={portStart} min="1" max="65535" /><div class="input-glow"></div></div></div>
								<div class="form-group" style="--config-index: 1"><label>PORT END</label><div class="input-wrapper"><input type="number" bind:value={portEnd} min="1" max="65535" /><div class="input-glow"></div></div></div>
								<div class="form-group" style="--config-index: 2"><label>TIMEOUT (MS)</label><div class="input-wrapper"><input type="number" bind:value={timeoutMs} min="100" max="30000" /><div class="input-glow"></div></div></div>
								<div class="form-group" style="--config-index: 3"><label>CONCURRENT SCANS</label><div class="input-wrapper"><input type="number" bind:value={concurrentScans} min="1" max="1000" /><div class="input-glow"></div></div></div>
							</div>
							<div class="config-toggles">
								<label class="toggle-option" style="--toggle-index: 0"><input type="checkbox" bind:checked={serviceDetection} /><div class="toggle-content"><span class="toggle-label">🔍 Service Detection</span><span class="toggle-desc">Identify running services on open ports</span></div></label>
								<label class="toggle-option" style="--toggle-index: 1"><input type="checkbox" bind:checked={bannerGrab} /><div class="toggle-content"><span class="toggle-label">📄 Banner Grabbing</span><span class="toggle-desc">Capture service banners and version info</span></div></label>
								<label class="toggle-option" style="--toggle-index: 2"><input type="checkbox" bind:checked={scanUdp} /><div class="toggle-content"><span class="toggle-label">📶 UDP Scanning</span><span class="toggle-desc">Also scan UDP ports (slower)</span></div></label>
							</div>
							<div class="config-actions"><button class="btn btn-green" on:click={saveConfig}>💾 SAVE CONFIGURATION</button></div>
						</div>
					</div>
				</section>
			{/if}
		</main>
	{:else}
		<div class="loading-state"><div class="loading-spinner"></div><span>Initializing scanner...</span></div>
	{/if}
</div>

<style>
	.page { min-height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; overflow-x: hidden; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 212, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(255, 170, 0, 0.02) 100%); background-size: 50px 50px; }
	.radar-sweep { position: absolute; top: 50%; left: 50%; width: 400px; height: 400px; transform: translate(-50%, -50%); }
	.radar-beam { position: absolute; top: 50%; left: 50%; width: 50%; height: 2px; background: linear-gradient(90deg, rgba(0, 212, 255, 0.8), transparent); transform-origin: left center; animation: radarSweep 3s linear infinite; }
	@keyframes radarSweep { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
	.radar-ring { position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); border: 1px solid rgba(0, 212, 255, 0.15); border-radius: 50%; }
	.radar-ring.r1 { width: 150px; height: 150px; }
	.radar-ring.r2 { width: 250px; height: 250px; }
	.radar-ring.r3 { width: 350px; height: 350px; }
	.scan-particles { position: absolute; inset: 0; overflow: hidden; }
	.scan-particle { position: absolute; width: 4px; height: 4px; background: #00d4ff; border-radius: 50%; left: calc(var(--sp-index) * 5%); animation: scanFloat 5s ease-in-out infinite; animation-delay: calc(var(--sp-index) * 0.2s); opacity: 0.3; }
	@keyframes scanFloat { 0%, 100% { transform: translateY(100vh) scale(0); opacity: 0; } 50% { transform: translateY(30vh) scale(1); opacity: 0.6; } }
	.orbs { position: absolute; inset: 0; }
	.orb { position: absolute; border-radius: 50%; filter: blur(100px); }
	.orb-cyan { width: 400px; height: 400px; top: -150px; right: 10%; background: radial-gradient(circle, rgba(0, 212, 255, 0.15) 0%, transparent 70%); }
	.orb-amber { width: 350px; height: 350px; bottom: 10%; left: -50px; background: radial-gradient(circle, rgba(255, 170, 0, 0.12) 0%, transparent 70%); }
	.orb-green { width: 300px; height: 300px; top: 40%; left: 40%; background: radial-gradient(circle, rgba(0, 255, 136, 0.1) 0%, transparent 70%); }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00d4ff, #ffaa00, #00ff88, transparent); }
	.header-content { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1.5rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 212, 255, 0.3), rgba(255, 170, 0, 0.3), transparent); }
	.back-link { padding: 0.4rem 0.8rem; background: rgba(0, 212, 255, 0.05); border: 1px solid rgba(0, 212, 255, 0.2); border-radius: 6px; color: #00d4ff; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.radar-icon { width: 40px; height: 40px; filter: drop-shadow(0 0 10px rgba(0, 212, 255, 0.5)); }
	.radar-icon svg { width: 100%; height: 100%; }
	h1 { font-size: 1.2rem; font-weight: 900; letter-spacing: 2px; margin: 0; }
	.title-end { background: linear-gradient(135deg, #00d4ff, #0099cc); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.title-point { background: linear-gradient(135deg, #ffaa00, #cc8800); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.title-surveyor { background: linear-gradient(135deg, #00ff88, #00cc66); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.header-actions { display: flex; align-items: center; gap: 0.5rem; }
	.status-badge { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; border-radius: 6px; font-size: 0.65rem; font-weight: 600; }
	.status-badge.scanning { background: rgba(255, 0, 140, 0.15); color: #ff008c; border: 1px solid rgba(255, 0, 140, 0.3); }
	.status-badge.ready { background: rgba(0, 255, 136, 0.15); color: #00ff88; border: 1px solid rgba(0, 255, 136, 0.3); }
	.pulse { width: 8px; height: 8px; border-radius: 50%; background: #ff008c; animation: pulse 1s ease-in-out infinite; }
	@keyframes pulse { 0%, 100% { transform: scale(1); opacity: 1; } 50% { transform: scale(1.3); opacity: 0.5; } }
	.ready-dot { width: 6px; height: 6px; border-radius: 50%; background: #00ff88; box-shadow: 0 0 8px #00ff88; }

	.tabs-row { display: flex; gap: 0.5rem; padding: 0 1.5rem 1rem; position: relative; z-index: 10; }
	.tab { display: flex; align-items: center; gap: 0.4rem; padding: 0.5rem 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 8px; color: #888; font-size: 0.7rem; font-weight: 600; cursor: pointer; transition: all 0.2s ease; }
	.tab:hover { background: rgba(0, 212, 255, 0.1); color: #00d4ff; border-color: rgba(0, 212, 255, 0.3); }
	.tab.active { background: rgba(0, 212, 255, 0.15); border-color: #00d4ff; color: #00d4ff; }
	.tab-icon { font-size: 0.9rem; }
	.tab-badge { padding: 0.1rem 0.4rem; background: #00d4ff; border-radius: 6px; font-size: 0.55rem; color: #000; font-weight: 700; }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 0 1.5rem 1rem; border-radius: 8px; font-size: 0.75rem; position: relative; z-index: 10; }
	.alert-error { background: rgba(255, 68, 68, 0.1); border: 1px solid rgba(255, 68, 68, 0.3); color: #ff6b6b; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.content { padding: 0 1.5rem 1.5rem; position: relative; z-index: 10; }
	.card { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; margin-bottom: 1rem; backdrop-filter: blur(10px); overflow: hidden; }
	.section-header { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); }
	.section-header.cyan h2 { color: #00d4ff; }
	.section-header.green h2 { color: #00ff88; }
	.section-header h2 { margin: 0; font-size: 0.65rem; font-weight: 700; letter-spacing: 2px; }
	.section-icon { font-size: 1rem; }
	.card-content { padding: 1rem; }

	.input-row { display: flex; gap: 0.75rem; align-items: flex-end; margin-bottom: 1rem; }
	.flex-1 { flex: 1; }
	.form-group { margin-bottom: 0.75rem; animation: fieldAppear 0.2s ease-out forwards; animation-delay: calc(var(--field-index, 0) * 0.03s); opacity: 0; }
	@keyframes fieldAppear { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.form-group label { display: block; margin-bottom: 0.4rem; font-size: 0.5rem; font-weight: 600; letter-spacing: 1px; color: #555; }
	.input-wrapper { position: relative; }
	.input-wrapper input { width: 100%; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.8rem; outline: none; }
	.input-wrapper input:focus { border-color: #00d4ff; }
	.input-glow { position: absolute; inset: 0; border-radius: 6px; pointer-events: none; opacity: 0; background: linear-gradient(135deg, rgba(0, 212, 255, 0.1), transparent); }
	.input-wrapper input:focus + .input-glow { opacity: 1; }
	.input-with-btn { display: flex; gap: 0.5rem; }
	.input-with-btn .input-wrapper { flex: 1; }

	.btn { display: inline-flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; border: none; border-radius: 6px; font-family: inherit; font-size: 0.65rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; white-space: nowrap; }
	.btn-cyan { background: linear-gradient(135deg, #00d4ff, #0099cc); color: #000; }
	.btn-amber { background: linear-gradient(135deg, #ffaa00, #cc8800); color: #000; }
	.btn-magenta { background: linear-gradient(135deg, #ff008c, #cc006f); color: #fff; }
	.btn-green { background: linear-gradient(135deg, #00ff88, #00cc66); color: #000; }
	.btn-ghost { background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); color: #888; }
	.btn.small { padding: 0.5rem 0.75rem; font-size: 0.6rem; }
	.btn.large { padding: 0.75rem 1.5rem; font-size: 0.75rem; }
	.btn:hover:not(:disabled) { transform: translateY(-2px); }
	.btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.spinner { width: 12px; height: 12px; border: 2px solid rgba(0, 0, 0, 0.2); border-top-color: currentColor; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.target-list { margin-bottom: 1rem; }
	.target-list label { display: block; margin-bottom: 0.5rem; font-size: 0.5rem; font-weight: 600; letter-spacing: 1px; color: #555; }
	.targets { display: flex; flex-wrap: wrap; gap: 0.5rem; }
	.target-chip { display: flex; align-items: center; gap: 0.4rem; padding: 0.4rem 0.6rem; background: rgba(0, 212, 255, 0.1); border: 1px solid rgba(0, 212, 255, 0.3); border-radius: 6px; font-size: 0.7rem; color: #00d4ff; animation: chipAppear 0.2s ease-out forwards; animation-delay: calc(var(--chip-index) * 0.03s); opacity: 0; }
	@keyframes chipAppear { from { opacity: 0; transform: scale(0.9); } to { opacity: 1; transform: scale(1); } }
	.chip-icon { font-size: 0.8rem; }
	.remove-btn { background: transparent; border: none; color: #ff6b6b; cursor: pointer; font-size: 0.8rem; padding: 0; }

	.action-row { display: flex; gap: 0.75rem; align-items: center; }

	.quick-result-card { padding: 1rem; }
	.quick-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; }
	.quick-header h3 { margin: 0; font-size: 0.8rem; color: #ffaa00; }
	.status-indicator { font-size: 0.7rem; }
	.status-indicator.online { color: #00ff88; }
	.quick-stats { display: flex; gap: 1rem; margin-bottom: 1rem; }
	.stat-card { padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); border-radius: 8px; text-align: center; animation: statAppear 0.2s ease-out forwards; animation-delay: calc(var(--stat-index) * 0.05s); opacity: 0; }
	@keyframes statAppear { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.stat-value { display: block; font-size: 1.25rem; font-weight: 700; color: #00d4ff; }
	.stat-label { font-size: 0.5rem; color: #666; letter-spacing: 1px; }
	.quick-ports label { display: block; font-size: 0.5rem; font-weight: 600; color: #555; letter-spacing: 1px; margin-bottom: 0.5rem; }
	.port-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(100px, 1fr)); gap: 0.5rem; }
	.port-card { display: flex; flex-direction: column; gap: 0.2rem; padding: 0.6rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 170, 0, 0.2); border-radius: 6px; animation: portAppear 0.15s ease-out forwards; animation-delay: calc(var(--port-index) * 0.03s); opacity: 0; }
	@keyframes portAppear { from { opacity: 0; transform: translateY(5px); } to { opacity: 1; transform: translateY(0); } }
	.port-number { font-size: 0.9rem; font-weight: 700; color: #ffaa00; }
	.port-service { font-size: 0.6rem; color: #00d4ff; }
	.port-time { font-size: 0.5rem; color: #666; }

	.summary-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 0.75rem; margin-bottom: 1rem; }
	.summary-card { display: flex; flex-direction: column; align-items: center; padding: 1rem; background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 10px; animation: cardAppear 0.2s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; transition: all 0.2s ease; }
	@keyframes cardAppear { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
	.summary-card:hover { border-color: rgba(0, 212, 255, 0.3); transform: translateY(-2px); }
	.summary-card.online { border-color: rgba(0, 255, 136, 0.3); }
	.card-icon { font-size: 1.25rem; margin-bottom: 0.5rem; }
	.summary-value { font-size: 1.25rem; font-weight: 700; color: #00d4ff; }
	.summary-label { font-size: 0.5rem; color: #666; letter-spacing: 1px; margin-top: 0.25rem; }

	.results-container { display: grid; grid-template-columns: 280px 1fr; gap: 1rem; min-height: 350px; }
	.results-list { display: flex; flex-direction: column; gap: 0.5rem; max-height: 400px; overflow-y: auto; }
	.list-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.5rem; }
	.list-header h3 { margin: 0; font-size: 0.6rem; font-weight: 700; letter-spacing: 2px; color: #00d4ff; }
	.result-item { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem; background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px; cursor: pointer; transition: all 0.2s ease; animation: resultAppear 0.15s ease-out forwards; animation-delay: calc(var(--result-index) * 0.03s); opacity: 0; text-align: left; width: 100%; }
	@keyframes resultAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.result-item:hover { border-color: rgba(0, 212, 255, 0.3); background: rgba(0, 212, 255, 0.05); }
	.result-item.selected { border-color: #00d4ff; background: rgba(0, 212, 255, 0.1); box-shadow: 0 0 15px rgba(0, 212, 255, 0.15); }
	.status-dot { width: 8px; height: 8px; border-radius: 50%; background: #ff4466; flex-shrink: 0; }
	.status-dot.online { background: #00ff88; box-shadow: 0 0 8px rgba(0, 255, 136, 0.5); }
	.result-info { flex: 1; min-width: 0; }
	.result-target { display: block; font-size: 0.75rem; font-weight: 600; color: #e0e0e0; overflow: hidden; text-overflow: ellipsis; }
	.result-ip { display: block; font-size: 0.6rem; color: #555; font-family: 'Share Tech Mono', monospace; }
	.result-ports { text-align: right; }
	.port-count { display: block; font-size: 1rem; font-weight: 700; color: #ffaa00; }
	.port-label { font-size: 0.45rem; color: #555; letter-spacing: 1px; }

	.result-detail { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1rem; }
	.detail-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; padding-bottom: 0.75rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.detail-header h3 { margin: 0; font-size: 1rem; color: #00d4ff; }
	.status-badge-detail { padding: 0.3rem 0.6rem; font-size: 0.6rem; background: rgba(255, 68, 68, 0.15); color: #ff4466; border-radius: 4px; }
	.status-badge-detail.online { background: rgba(0, 255, 136, 0.15); color: #00ff88; }
	.detail-info { display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.75rem; margin-bottom: 1rem; }
	.info-row { display: flex; flex-direction: column; gap: 0.2rem; animation: infoAppear 0.15s ease-out forwards; animation-delay: calc(var(--info-index) * 0.05s); opacity: 0; }
	@keyframes infoAppear { from { opacity: 0; transform: translateX(-8px); } to { opacity: 1; transform: translateX(0); } }
	.info-label { font-size: 0.5rem; color: #555; letter-spacing: 1px; }
	.info-value { font-size: 0.75rem; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; }
	.detail-ports h4 { margin: 0 0 0.75rem; font-size: 0.7rem; color: #ffaa00; }
	.ports-table { background: rgba(0, 0, 0, 0.3); border-radius: 8px; overflow: hidden; }
	.table-header, .table-row { display: grid; grid-template-columns: 60px 1fr 1fr 60px; padding: 0.6rem 0.75rem; }
	.table-header { background: rgba(255, 255, 255, 0.03); font-size: 0.5rem; color: #555; letter-spacing: 1px; }
	.table-row { border-top: 1px solid rgba(255, 255, 255, 0.03); font-size: 0.7rem; animation: rowAppear 0.1s ease-out forwards; animation-delay: calc(var(--row-index) * 0.02s); opacity: 0; }
	@keyframes rowAppear { from { opacity: 0; } to { opacity: 1; } }
	.port-num { color: #ffaa00; font-weight: 700; font-family: 'Share Tech Mono', monospace; }
	.port-svc { color: #00d4ff; }
	.port-ver { color: #666; }
	.detail-error { display: flex; align-items: center; gap: 0.5rem; margin-top: 1rem; padding: 0.75rem; background: rgba(255, 68, 68, 0.1); border: 1px solid rgba(255, 68, 68, 0.3); border-radius: 6px; color: #ff6b6b; font-size: 0.7rem; }

	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 150px; color: #555; font-size: 0.75rem; gap: 0.5rem; }
	.empty-icon { font-size: 2rem; opacity: 0.5; }

	.config-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.75rem; margin-bottom: 1rem; }
	.config-grid .form-group { animation: configAppear 0.2s ease-out forwards; animation-delay: calc(var(--config-index) * 0.05s); opacity: 0; }
	@keyframes configAppear { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.config-toggles { display: flex; flex-direction: column; gap: 0.75rem; margin-bottom: 1rem; }
	.toggle-option { display: flex; align-items: flex-start; gap: 0.75rem; padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px; cursor: pointer; transition: all 0.2s ease; animation: toggleAppear 0.15s ease-out forwards; animation-delay: calc(var(--toggle-index) * 0.05s); opacity: 0; }
	@keyframes toggleAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.toggle-option:hover { background: rgba(0, 212, 255, 0.05); border-color: rgba(0, 212, 255, 0.2); }
	.toggle-option input[type="checkbox"] { width: 16px; height: 16px; accent-color: #00d4ff; margin-top: 2px; flex-shrink: 0; }
	.toggle-content { display: flex; flex-direction: column; gap: 0.2rem; }
	.toggle-label { font-size: 0.75rem; color: #e0e0e0; font-weight: 600; }
	.toggle-desc { font-size: 0.6rem; color: #555; }
	.config-actions { display: flex; gap: 0.75rem; }

	.loading-state { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100vh; gap: 1rem; color: #555; }
	.loading-spinner { width: 40px; height: 40px; border: 3px solid rgba(255, 255, 255, 0.1); border-top-color: #00d4ff; border-radius: 50%; animation: spin 1s linear infinite; }

	@media (max-width: 900px) { .results-container { grid-template-columns: 1fr; } .input-row { flex-direction: column; align-items: stretch; } .config-grid { grid-template-columns: 1fr; } }
</style>
