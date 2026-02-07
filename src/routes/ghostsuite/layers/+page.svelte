<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '$lib/api/ghostsuite';
	import type { LayerInfo, LayersTestResult, LayersTestSummary, LayersTestStatus } from '$lib/api/ghostsuite';

	let layersInfo: LayerInfo[] = [];
	let results: LayersTestResult[] = [];
	let summary: LayersTestSummary | null = null;
	let isRunning = false;
	let selectedLayers: number[] = [];
	let error: string | null = null;
	let expandedResults: Set<number> = new Set();

	const layerColors: Record<number, string> = {
		1: '#ff4466', 2: '#ff6644', 3: '#ffaa00', 4: '#00ff88', 5: '#00ffff', 6: '#66aaff', 7: '#aa66ff'
	};

	onMount(async () => {
		try {
			layersInfo = await api.layers.getLayersInfo();
			selectedLayers = layersInfo.map((l) => l.number);
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to load layer info'; }
	});

	function toggleLayer(layer: number) {
		if (selectedLayers.includes(layer)) { selectedLayers = selectedLayers.filter((l) => l !== layer); }
		else { selectedLayers = [...selectedLayers, layer].sort(); }
	}

	function selectAll() { selectedLayers = layersInfo.map((l) => l.number); }
	function deselectAll() { selectedLayers = []; }

	async function runTests() {
		if (selectedLayers.length === 0) { error = 'Please select at least one layer to test'; return; }
		error = null; isRunning = true; results = []; summary = null; expandedResults = new Set();
		try {
			const response = await api.layers.runTests({ layers: selectedLayers });
			results = response.results; summary = response.summary;
			results.forEach((r, i) => { if (r.status === 'failed' || r.status === 'warning') expandedResults.add(i); });
			expandedResults = expandedResults;
		} catch (e) { error = e instanceof Error ? e.message : 'Test execution failed'; }
		finally { isRunning = false; }
	}

	async function runSingleLayer(layer: number) {
		error = null; isRunning = true; results = []; summary = null; expandedResults = new Set();
		try { const response = await api.layers.runSingleLayer(layer); results = response.results; summary = response.summary; }
		catch (e) { error = e instanceof Error ? e.message : 'Test execution failed'; }
		finally { isRunning = false; }
	}

	function toggleResult(index: number) { if (expandedResults.has(index)) expandedResults.delete(index); else expandedResults.add(index); expandedResults = expandedResults; }

	function getStatusColor(status: LayersTestStatus): string {
		switch (status) { case 'passed': return '#00ff88'; case 'failed': return '#ff4466'; case 'warning': return '#ffaa00'; case 'skipped': return '#666'; default: return '#888'; }
	}

	function getStatusIcon(status: LayersTestStatus): string {
		switch (status) { case 'passed': return '✓'; case 'failed': return '✗'; case 'warning': return '⚠'; case 'skipped': return '○'; default: return '?'; }
	}

	function getLayerName(layerNum: number): string { const layer = layersInfo.find((l) => l.number === layerNum); return layer ? layer.name : `Layer ${layerNum}`; }
	function formatDuration(ms: number): string { if (ms < 1000) return `${ms}ms`; return `${(ms / 1000).toFixed(2)}s`; }
</script>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="layer-pulses">{#each Array(7) as _, i}<div class="layer-pulse" style="--layer-index: {i}; --layer-color: {layerColors[i + 1]}"></div>{/each}</div>
		<div class="data-flows">{#each Array(10) as _, i}<div class="data-flow" style="--flow-index: {i}"></div>{/each}</div>
	</div>

	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
			<div class="title-group">
				<div class="layers-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs><linearGradient id="layersGrad" x1="0%" y1="0%" x2="0%" y2="100%"><stop offset="0%" style="stop-color:#aa66ff"/><stop offset="50%" style="stop-color:#00ffff"/><stop offset="100%" style="stop-color:#00ff88"/></linearGradient></defs>
						{#each Array(7) as _, i}
							<rect x="{15 + i * 2}" y="{15 + i * 10}" width="{70 - i * 4}" height="8" rx="2" fill="url(#layersGrad)" opacity="{1 - i * 0.1}">
								<animate attributeName="opacity" values="{1 - i * 0.1};{0.5 - i * 0.05};{1 - i * 0.1}" dur="{1.5 + i * 0.2}s" repeatCount="indefinite"/>
							</rect>
						{/each}
					</svg>
				</div>
				<div class="title-text"><h1 class="page-title">LAYERS</h1><span class="page-subtitle">OSI DIAGNOSTIC • 7 LAYER NETWORK ANALYSIS</span></div>
			</div>
			<button class="run-btn" on:click={runTests} disabled={isRunning || selectedLayers.length === 0}>
				{#if isRunning}<span class="spinner"></span> SCANNING...{:else}🔬 RUN DIAGNOSTICS{/if}
			</button>
		</div>
		<div class="header-border"></div>
	</header>

	{#if error}<div class="alert alert-error"><span class="alert-icon">⚠️</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>✕</button></div>{/if}

	<div class="main-content">
		<aside class="layers-sidebar">
			<div class="sidebar-header">
				<h3>🔢 SELECT LAYERS</h3>
				<div class="selection-actions"><button class="link-btn" on:click={selectAll}>ALL</button><span>/</span><button class="link-btn" on:click={deselectAll}>NONE</button></div>
			</div>
			<div class="layer-list">
				{#each layersInfo as layer, i}
					<div class="layer-item" class:selected={selectedLayers.includes(layer.number)} on:click={() => toggleLayer(layer.number)} on:keypress={(e) => e.key === 'Enter' && toggleLayer(layer.number)} role="checkbox" aria-checked={selectedLayers.includes(layer.number)} tabindex="0" style="--layer-color: {layerColors[layer.number]}; --item-index: {i}">
						<div class="layer-checkbox">{#if selectedLayers.includes(layer.number)}<span class="check">✓</span>{/if}</div>
						<div class="layer-info">
							<div class="layer-header"><span class="layer-number">L{layer.number}</span><span class="layer-name">{layer.name}</span></div>
							<div class="layer-description">{layer.description}</div>
						</div>
						<button class="play-btn" title="Run only this layer" on:click|stopPropagation={() => runSingleLayer(layer.number)} disabled={isRunning}>▶</button>
					</div>
				{/each}
			</div>
		</aside>

		<main class="results-panel">
			{#if isRunning}
				<div class="loading-state">
					<div class="scan-animation">
						<div class="scan-ring"></div>
						<div class="scan-ring delay-1"></div>
						<div class="scan-ring delay-2"></div>
						<span class="scan-icon">📡</span>
					</div>
					<p>Running network diagnostics across {selectedLayers.length} layer{selectedLayers.length !== 1 ? 's' : ''}...</p>
				</div>
			{:else if summary}
				<div class="summary-card">
					<h3>📊 TEST SUMMARY</h3>
					<div class="summary-stats">
						<div class="stat passed"><span class="stat-value">{summary.passed}</span><span class="stat-label">PASSED</span></div>
						<div class="stat failed"><span class="stat-value">{summary.failed}</span><span class="stat-label">FAILED</span></div>
						<div class="stat warnings"><span class="stat-value">{summary.warnings}</span><span class="stat-label">WARNINGS</span></div>
						<div class="stat skipped"><span class="stat-value">{summary.skipped}</span><span class="stat-label">SKIPPED</span></div>
						<div class="stat duration"><span class="stat-value">{formatDuration(summary.duration_ms)}</span><span class="stat-label">DURATION</span></div>
					</div>
				</div>

				<div class="results-list">
					{#each results as result, index}
						<div class="result-item" class:expanded={expandedResults.has(index)} style="--result-index: {index}; --layer-color: {layerColors[result.layer]}">
							<div class="result-header" on:click={() => toggleResult(index)} on:keypress={(e) => e.key === 'Enter' && toggleResult(index)} role="button" tabindex="0">
								<div class="result-status" style="color: {getStatusColor(result.status)}; text-shadow: 0 0 10px {getStatusColor(result.status)}">{getStatusIcon(result.status)}</div>
								<div class="result-info"><span class="result-layer">L{result.layer} — {getLayerName(result.layer)}</span><span class="result-name">{result.name}</span></div>
								<div class="result-metrics">
									{#if result.metrics.duration_ms > 0}<span class="metric">{formatDuration(result.metrics.duration_ms)}</span>{/if}
									{#if result.metrics.latency_ms > 0}<span class="metric latency">{result.metrics.latency_ms}ms</span>{/if}
								</div>
								<div class="expand-icon">{expandedResults.has(index) ? '▼' : '▶'}</div>
							</div>
							{#if expandedResults.has(index)}
								<div class="result-details">
									<div class="detail-row"><span class="detail-label">STATUS</span><span class="detail-value" style="color: {getStatusColor(result.status)}">{result.status.toUpperCase()}</span></div>
									<div class="detail-row"><span class="detail-label">MESSAGE</span><span class="detail-value">{result.message}</span></div>
									{#if result.metrics.packet_loss_pct > 0}<div class="detail-row"><span class="detail-label">PACKET LOSS</span><span class="detail-value loss">{result.metrics.packet_loss_pct}%</span></div>{/if}
									{#if result.metrics.response_time_ms > 0}<div class="detail-row"><span class="detail-label">RESPONSE</span><span class="detail-value">{result.metrics.response_time_ms}ms</span></div>{/if}
									{#if result.diagnostics}<div class="diagnostics"><span class="detail-label">DIAGNOSTICS</span><pre>{JSON.stringify(result.diagnostics, null, 2)}</pre></div>{/if}
								</div>
							{/if}
						</div>
					{/each}
				</div>
			{:else}
				<div class="empty-state">
					<div class="osi-stack">
						{#each [7, 6, 5, 4, 3, 2, 1] as num, i}
							<div class="osi-layer" style="--layer-color: {layerColors[num]}; --stack-index: {i}">
								<span class="osi-num">L{num}</span>
								<span class="osi-name">{['Physical', 'Data Link', 'Network', 'Transport', 'Session', 'Presentation', 'Application'][num - 1]}</span>
							</div>
						{/each}
					</div>
					<h3>READY TO DIAGNOSE</h3>
					<p>Select OSI layers and click "Run Diagnostics" to test network connectivity</p>
					<div class="layer-hints">
						<div class="hint"><span class="hint-layers">L1-L2</span> Physical & Data Link — Interface status, MAC, MTU</div>
						<div class="hint"><span class="hint-layers">L3</span> Network — IP config, ping, DNS, routing</div>
						<div class="hint"><span class="hint-layers">L4</span> Transport — TCP/UDP connectivity, ports</div>
						<div class="hint"><span class="hint-layers">L5-L6</span> Session & Presentation — TLS/SSL, persistence</div>
						<div class="hint"><span class="hint-layers">L7</span> Application — HTTP requests, certificates</div>
					</div>
				</div>
			{/if}
		</main>
	</div>
</div>

<style>
	.page { display: flex; flex-direction: column; height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; overflow: hidden; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(170, 102, 255, 0.02) 100%); background-size: 50px 50px; }
	.layer-pulses { position: absolute; inset: 0; }
	.layer-pulse { position: absolute; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, var(--layer-color), transparent); top: calc(var(--layer-index) * 14% + 5%); animation: layerPulse 3s ease-in-out infinite; animation-delay: calc(var(--layer-index) * 0.3s); opacity: 0.3; }
	@keyframes layerPulse { 0%, 100% { opacity: 0.1; transform: scaleX(0.5); } 50% { opacity: 0.5; transform: scaleX(1); } }
	.data-flows { position: absolute; inset: 0; }
	.data-flow { position: absolute; width: 3px; height: 3px; background: #00ffff; border-radius: 50%; left: calc(var(--flow-index) * 10% + 5%); animation: dataFlow 4s linear infinite; animation-delay: calc(var(--flow-index) * 0.4s); }
	@keyframes dataFlow { 0% { top: 100%; opacity: 0; } 10% { opacity: 1; } 90% { opacity: 1; } 100% { top: 0%; opacity: 0; } }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #aa66ff, #00ffff, #00ff88, #00ffff, #aa66ff, transparent); box-shadow: 0 0 20px rgba(170, 102, 255, 0.5); }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 0.75rem 1.5rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(170, 102, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; background: rgba(170, 102, 255, 0.05); border: 1px solid rgba(170, 102, 255, 0.2); border-radius: 6px; color: #aa66ff; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(170, 102, 255, 0.15); border-color: #aa66ff; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.layers-icon { width: 40px; height: 40px; }
	.layers-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 8px rgba(170, 102, 255, 0.6)); }
	.page-title { font-size: 1.3rem; font-weight: 900; letter-spacing: 3px; margin: 0; background: linear-gradient(135deg, #aa66ff, #00ffff, #00ff88); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.run-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1.2rem; background: linear-gradient(135deg, #aa66ff, #00ffff); border: none; border-radius: 8px; color: #000; font-family: inherit; font-size: 0.7rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.run-btn:hover:not(:disabled) { box-shadow: 0 0 25px rgba(170, 102, 255, 0.5); }
	.run-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.spinner { width: 14px; height: 14px; border: 2px solid rgba(0, 0, 0, 0.3); border-top-color: #000; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 0 1.5rem; border-radius: 6px; font-size: 0.8rem; }
	.alert-error { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); }
	.alert-error .alert-text { color: #ff6b6b; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.main-content { display: flex; flex: 1; overflow: hidden; position: relative; z-index: 10; }

	.layers-sidebar { width: 320px; background: rgba(10, 10, 20, 0.9); border-right: 1px solid rgba(170, 102, 255, 0.2); display: flex; flex-direction: column; overflow: hidden; }
	.sidebar-header { display: flex; justify-content: space-between; align-items: center; padding: 1rem; border-bottom: 1px solid rgba(170, 102, 255, 0.1); }
	.sidebar-header h3 { margin: 0; font-size: 0.7rem; letter-spacing: 1px; color: #aa66ff; }
	.selection-actions { display: flex; gap: 0.3rem; font-size: 0.65rem; color: #666; }
	.link-btn { background: none; border: none; color: #00ffff; cursor: pointer; padding: 0; font-size: 0.65rem; letter-spacing: 1px; }
	.link-btn:hover { text-decoration: underline; }

	.layer-list { flex: 1; overflow-y: auto; padding: 0.5rem; }
	.layer-item { display: flex; align-items: flex-start; gap: 0.75rem; padding: 0.75rem; border-radius: 8px; cursor: pointer; transition: all 0.3s ease; margin-bottom: 0.5rem; border: 1px solid transparent; background: rgba(0, 0, 0, 0.2); animation: itemFade 0.3s ease-out forwards; animation-delay: calc(var(--item-index) * 0.05s); opacity: 0; }
	@keyframes itemFade { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.layer-item:hover { background: rgba(var(--layer-color), 0.05); border-color: rgba(255, 255, 255, 0.05); }
	.layer-item.selected { background: rgba(0, 255, 255, 0.05); border-color: var(--layer-color); box-shadow: inset 3px 0 0 var(--layer-color); }
	.layer-checkbox { width: 18px; height: 18px; border: 2px solid #444; border-radius: 4px; display: flex; align-items: center; justify-content: center; flex-shrink: 0; margin-top: 2px; transition: all 0.2s ease; }
	.layer-item.selected .layer-checkbox { background: var(--layer-color); border-color: var(--layer-color); }
	.check { color: #000; font-size: 0.7rem; font-weight: bold; }
	.layer-info { flex: 1; min-width: 0; }
	.layer-header { display: flex; align-items: center; gap: 0.5rem; }
	.layer-number { font-weight: 700; color: var(--layer-color); font-size: 0.75rem; text-shadow: 0 0 10px var(--layer-color); }
	.layer-name { font-weight: 600; color: #fff; font-size: 0.8rem; }
	.layer-description { font-size: 0.65rem; color: #666; margin-top: 0.25rem; }
	.play-btn { background: rgba(0, 0, 0, 0.3); border: 1px solid #333; border-radius: 4px; padding: 0.25rem 0.5rem; cursor: pointer; color: #666; font-size: 0.65rem; transition: all 0.2s ease; }
	.play-btn:hover:not(:disabled) { background: var(--layer-color); color: #000; border-color: var(--layer-color); }
	.play-btn:disabled { opacity: 0.3; cursor: not-allowed; }

	.results-panel { flex: 1; overflow-y: auto; padding: 1.5rem; }

	.loading-state { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 1.5rem; }
	.scan-animation { position: relative; width: 100px; height: 100px; display: flex; align-items: center; justify-content: center; }
	.scan-ring { position: absolute; inset: 0; border: 2px solid transparent; border-top-color: #00ffff; border-radius: 50%; animation: scanSpin 1.5s linear infinite; }
	.scan-ring.delay-1 { inset: 10px; border-top-color: #aa66ff; animation-delay: 0.2s; animation-duration: 1.2s; }
	.scan-ring.delay-2 { inset: 20px; border-top-color: #00ff88; animation-delay: 0.4s; animation-duration: 0.9s; }
	@keyframes scanSpin { to { transform: rotate(360deg); } }
	.scan-icon { font-size: 2rem; }
	.loading-state p { color: #666; font-size: 0.8rem; letter-spacing: 1px; }

	.summary-card { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(170, 102, 255, 0.2); border-radius: 12px; padding: 1.25rem; margin-bottom: 1.5rem; }
	.summary-card h3 { margin: 0 0 1rem; font-size: 0.75rem; letter-spacing: 2px; color: #aa66ff; }
	.summary-stats { display: flex; gap: 2rem; flex-wrap: wrap; }
	.stat { text-align: center; }
	.stat-value { display: block; font-size: 1.5rem; font-weight: 700; }
	.stat-label { font-size: 0.55rem; letter-spacing: 1px; color: #555; }
	.stat.passed .stat-value { color: #00ff88; text-shadow: 0 0 15px rgba(0, 255, 136, 0.5); }
	.stat.failed .stat-value { color: #ff4466; text-shadow: 0 0 15px rgba(255, 68, 102, 0.5); }
	.stat.warnings .stat-value { color: #ffaa00; text-shadow: 0 0 15px rgba(255, 170, 0, 0.5); }
	.stat.skipped .stat-value { color: #666; }
	.stat.duration .stat-value { color: #00ffff; text-shadow: 0 0 15px rgba(0, 255, 255, 0.5); }

	.results-list { display: flex; flex-direction: column; gap: 0.5rem; }
	.result-item { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px; overflow: hidden; animation: resultFade 0.3s ease-out forwards; animation-delay: calc(var(--result-index) * 0.05s); opacity: 0; border-left: 3px solid var(--layer-color); }
	@keyframes resultFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.result-header { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1rem; cursor: pointer; transition: background 0.2s ease; }
	.result-header:hover { background: rgba(255, 255, 255, 0.02); }
	.result-status { font-size: 1.2rem; font-weight: bold; width: 24px; text-align: center; }
	.result-info { flex: 1; }
	.result-layer { font-size: 0.6rem; letter-spacing: 1px; color: var(--layer-color); display: block; }
	.result-name { font-weight: 600; font-size: 0.85rem; }
	.result-metrics { display: flex; gap: 0.5rem; }
	.metric { font-size: 0.65rem; color: #666; background: rgba(0, 0, 0, 0.3); padding: 0.2rem 0.5rem; border-radius: 4px; }
	.metric.latency { color: #00ffff; }
	.expand-icon { color: #444; font-size: 0.65rem; }
	.result-details { padding: 1rem; background: rgba(0, 0, 0, 0.3); border-top: 1px solid rgba(255, 255, 255, 0.05); }
	.detail-row { display: flex; gap: 1rem; margin-bottom: 0.5rem; font-size: 0.75rem; }
	.detail-label { color: #555; min-width: 100px; font-size: 0.6rem; letter-spacing: 1px; }
	.detail-value { flex: 1; }
	.detail-value.loss { color: #ff4466; }
	.diagnostics { margin-top: 1rem; }
	.diagnostics pre { background: rgba(0, 0, 0, 0.5); padding: 1rem; border-radius: 6px; overflow-x: auto; font-size: 0.7rem; margin: 0.5rem 0 0; color: #00ffff; font-family: 'Share Tech Mono', monospace; }

	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; text-align: center; color: #555; }
	.osi-stack { display: flex; flex-direction: column; gap: 0.3rem; margin-bottom: 2rem; }
	.osi-layer { display: flex; align-items: center; gap: 0.75rem; padding: 0.5rem 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--layer-color); border-radius: 6px; animation: stackFade 0.4s ease-out forwards; animation-delay: calc(var(--stack-index) * 0.1s); opacity: 0; min-width: 200px; }
	@keyframes stackFade { from { opacity: 0; transform: translateX(-20px); } to { opacity: 1; transform: translateX(0); } }
	.osi-num { font-weight: 700; color: var(--layer-color); font-size: 0.7rem; text-shadow: 0 0 8px var(--layer-color); }
	.osi-name { font-size: 0.75rem; color: #888; }
	.empty-state h3 { margin: 0 0 0.5rem; color: #aa66ff; font-size: 1rem; letter-spacing: 2px; }
	.empty-state > p { font-size: 0.75rem; margin: 0 0 1.5rem; }
	.layer-hints { text-align: left; }
	.hint { margin: 0.5rem 0; font-size: 0.7rem; color: #666; }
	.hint-layers { color: #00ffff; font-weight: 600; margin-right: 0.5rem; }

	@media (max-width: 768px) {
		.header-content { padding: 0.5rem 1rem; flex-wrap: wrap; }
		.main-content { flex-direction: column; }
		.layers-sidebar { width: 100%; max-height: 40vh; border-right: none; border-bottom: 1px solid rgba(170, 102, 255, 0.2); }
		.results-panel { padding: 1rem; }
	}
</style>
