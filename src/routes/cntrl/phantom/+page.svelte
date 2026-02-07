<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, slide } from 'svelte/transition';
	import { apiClient } from '$lib/api/client';

	let mounted = false;
	let loading = false;
	let uploading = false;
	let error: string | null = null;
	let result: any = null;
	let configLoaded = false;
	let configStats: any = null;

	let sourceIp = '';
	let destinationIp = '';
	let sourcePort = '';
	let destinationPort = '443';
	let protocol = 'tcp';
	let sourceZone: string | null = null;
	let destinationZone: string | null = null;
	let application: string | null = null;
	let sourceUser: string | null = null;
	let url: string | null = null;

	let showAdvanced = false;
	let zones: any[] = [];
	let fileInput: HTMLInputElement;

	async function checkStatus() {
		try {
			const status = await apiClient.get<any>('/api/pa/phantom/status');
			configLoaded = status.config_loaded && status.engine_ready;
			if (configLoaded) {
				await loadConfigStats();
				await loadZones();
			}
		} catch { }
	}

	async function loadConfigStats() {
		try {
			configStats = await apiClient.get<any>('/api/pa/phantom/config-stats');
		} catch { }
	}

	async function loadZones() {
		try {
			zones = await apiClient.get<any[]>('/api/pa/phantom/zones');
		} catch { }
	}

	function handleFileUpload() { fileInput?.click(); }

	async function onFileSelected(event: Event) {
		const target = event.target as HTMLInputElement;
		const file = target.files?.[0];
		if (!file) return;
		uploading = true; error = null;
		try {
			const text = await file.text();
			const config = JSON.parse(text);
			const summary = await apiClient.post<any>('/api/pa/phantom/load-config', config);
			configLoaded = true;
			configStats = summary;
			await loadZones();
		}
		catch (e: any) { error = `Failed to load configuration: ${e.message || e}`; configLoaded = false; }
		finally { uploading = false; if (fileInput) fileInput.value = ''; }
	}

	async function simulateTraffic() {
		if (!sourceIp || !destinationIp || !destinationPort) { error = 'Please fill in required fields'; return; }
		loading = true; error = null; result = null;
		try {
			const simResult = await apiClient.post<any>('/api/pa/phantom/simulate', {
				source_ip: sourceIp,
				destination_ip: destinationIp,
				destination_port: parseInt(destinationPort, 10),
				protocol,
				source_zone: sourceZone || undefined,
				destination_zone: destinationZone || undefined,
				application: application || undefined,
				source_user: sourceUser || undefined,
				url: url || undefined
			});
			result = simResult;
		}
		catch (e: any) { error = e.message || e.toString(); }
		finally { loading = false; }
	}

	function getVerdictColor(v: string): string {
		const verdict = v.toUpperCase();
		if (verdict === 'ALLOW') return '#00ff88';
		if (verdict === 'DENY' || verdict === 'DROP') return '#ff4466';
		return '#ffaa00';
	}

	function getStageColor(s: string): string {
		const colors: Record<string, string> = {
			'ZoneResolution': '#ff008c',
			'NatDestination': '#00ffd1',
			'DecryptionPolicy': '#afff00',
			'AppIdLookup': '#9945ff',
			'SecurityPolicy': '#ff0066',
			'NatSource': '#00d4ff',
			'Egress': '#ff6b00'
		};
		return colors[s] || '#888';
	}

	onMount(async () => { mounted = true; await checkStatus(); });
</script>

<svelte:head>
	<title>Phantom - Policy Simulator - VERTEX</title>
</svelte:head>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="ghost-rings">{#each Array(3) as _, i}<div class="ghost-ring" style="--ring-index: {i}"></div>{/each}</div>
		<div class="traffic-flow">{#each Array(8) as _, i}<div class="flow-particle" style="--flow-index: {i}"></div>{/each}</div>
		<div class="orbs"><div class="orb orb-pink"></div><div class="orb orb-teal"></div><div class="orb orb-lime"></div></div>
	</div>

	<input type="file" accept=".json" bind:this={fileInput} on:change={onFileSelected} style="display: none;" />

	{#if mounted}
		<header class="page-header">
			<div class="header-glow"></div>
			<div class="header-content">
				<a href="/cntrl" class="back-link">← CNTRL</a>
				<div class="title-group">
					<div class="ghost-icon">
						<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
							<defs>
								<linearGradient id="ghostGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#ff008c"/><stop offset="100%" style="stop-color:#00ffd1"/></linearGradient>
								<filter id="ghostGlow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3" result="glow"/><feMerge><feMergeNode in="glow"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
							</defs>
							<path d="M50 15 C30 15 20 35 20 50 L20 80 C20 82 22 85 25 82 C28 79 32 82 35 85 C38 88 42 85 45 82 C48 79 52 79 55 82 C58 85 62 88 65 85 C68 82 72 79 75 82 C78 85 80 82 80 80 L80 50 C80 35 70 15 50 15 Z" fill="url(#ghostGrad)" filter="url(#ghostGlow)" opacity="0.9">
								<animate attributeName="opacity" values="0.9;0.7;0.9" dur="2s" repeatCount="indefinite"/>
							</path>
							<ellipse cx="38" cy="45" rx="6" ry="8" fill="#fff"><animate attributeName="cy" values="45;43;45" dur="1.5s" repeatCount="indefinite"/></ellipse>
							<ellipse cx="62" cy="45" rx="6" ry="8" fill="#fff"><animate attributeName="cy" values="45;43;45" dur="1.5s" repeatCount="indefinite"/></ellipse>
							<ellipse cx="38" cy="46" rx="3" ry="4" fill="#000"/>
							<ellipse cx="62" cy="46" rx="3" ry="4" fill="#000"/>
						</svg>
					</div>
					<div class="title-text"><h1><span class="title-phantom">PHANTOM</span></h1><span class="page-subtitle">POLICY SIMULATOR</span></div>
				</div>
				<button class="upload-btn" on:click={handleFileUpload} disabled={uploading}>{#if uploading}<span class="spinner"></span>{:else}+{/if} {configLoaded ? 'LOAD NEW CONFIG' : 'LOAD CONFIG'}</button>
			</div>
			<div class="header-border"></div>
		</header>

		{#if error}<div class="alert alert-error" transition:fly={{ y: -20 }}><span>!</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>x</button></div>{/if}

		{#if configLoaded && configStats}
			<div class="config-status">
				<div class="status-item" style="--stat-index: 0"><span>{configStats.hostname}</span></div>
				<div class="status-item" style="--stat-index: 1"><span>{configStats.security_rules} Security Rules</span></div>
				<div class="status-item" style="--stat-index: 2"><span>{configStats.zones} Zones</span></div>
			</div>
		{:else}
			<div class="config-notice">Load a firewall configuration JSON file to begin simulation</div>
		{/if}

		<div class="layout">
			<div class="input-section">
				<div class="card">
					<div class="section-header pink"><span class="section-icon">*</span><h2>TRAFFIC FLOW INPUT</h2></div>
					<div class="form-grid">
						<div class="form-group" style="--field-index: 0"><label>SOURCE IP</label><div class="input-wrapper"><input type="text" bind:value={sourceIp} placeholder="10.1.1.50" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
						<div class="form-group" style="--field-index: 1"><label>DESTINATION IP</label><div class="input-wrapper"><input type="text" bind:value={destinationIp} placeholder="8.8.8.8" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
						<div class="form-group" style="--field-index: 2"><label>SOURCE PORT</label><div class="input-wrapper"><input type="text" bind:value={sourcePort} placeholder="54321 (ephemeral)" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
						<div class="form-group" style="--field-index: 3"><label>DESTINATION PORT</label><div class="input-wrapper"><input type="text" bind:value={destinationPort} placeholder="443" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
						<div class="form-group" style="--field-index: 4"><label>PROTOCOL</label><div class="input-wrapper"><select bind:value={protocol} disabled={loading || !configLoaded}><option value="tcp">TCP</option><option value="udp">UDP</option><option value="icmp">ICMP</option><option value="sctp">SCTP</option><option value="esp">ESP</option><option value="ah">AH</option><option value="gre">GRE</option></select><div class="input-glow"></div></div></div>
					</div>

					<button class="advanced-toggle" on:click={() => showAdvanced = !showAdvanced}>{showAdvanced ? 'v' : '>'} ADVANCED OPTIONS</button>

					{#if showAdvanced}
						<div class="advanced-options" transition:slide>
							<div class="form-grid">
								<div class="form-group"><label>SOURCE ZONE</label><div class="input-wrapper"><select bind:value={sourceZone} disabled={loading || !configLoaded}><option value={null}>Auto-detect</option>{#each zones as zone}<option value={zone.name}>{zone.name}</option>{/each}</select><div class="input-glow"></div></div></div>
								<div class="form-group"><label>DESTINATION ZONE</label><div class="input-wrapper"><select bind:value={destinationZone} disabled={loading || !configLoaded}><option value={null}>Auto-detect</option>{#each zones as zone}<option value={zone.name}>{zone.name}</option>{/each}</select><div class="input-glow"></div></div></div>
								<div class="form-group"><label>APPLICATION</label><div class="input-wrapper"><input type="text" bind:value={application} placeholder="web-browsing (optional)" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
								<div class="form-group"><label>SOURCE USER</label><div class="input-wrapper"><input type="text" bind:value={sourceUser} placeholder="DOMAIN\user (optional)" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
								<div class="form-group full-width"><label>URL</label><div class="input-wrapper"><input type="text" bind:value={url} placeholder="https://example.com (optional)" disabled={loading || !configLoaded} /><div class="input-glow"></div></div></div>
							</div>
						</div>
					{/if}

					<div class="form-actions"><button class="btn btn-simulate" on:click={simulateTraffic} disabled={loading || !configLoaded}>{#if loading}<span class="spinner"></span> SIMULATING...{:else}SIMULATE TRAFFIC{/if}</button></div>
				</div>
			</div>

			<div class="results-section">
				{#if result}
					<div class="card verdict-card" style="--verdict-color: {getVerdictColor(result.verdict)}">
						<div class="verdict-header">
							<div class="verdict-icon">{result.verdict === 'ALLOW' ? 'PASS' : 'BLOCK'}</div>
							<div class="verdict-text"><h2>VERDICT: {result.verdict}</h2><span>Simulated in {result.simulation_time_us / 1000}ms</span></div>
						</div>
						{#if result.security_result.matched && result.security_result.rule}
							<div class="rule-match"><div class="rule-header">MATCHED RULE</div><div class="rule-name">{result.security_result.rule.rule_name}</div><div class="rule-details"><span>Index: {result.security_result.rule.rule_index}</span><span>Action: {result.security_result.action}</span></div></div>
						{:else}
							<div class="rule-match no-match"><div class="rule-header">NO RULE MATCHED</div><div class="rule-name">Implicit Deny</div></div>
						{/if}
					</div>

					<div class="card">
						<div class="section-header lime"><span class="section-icon">#</span><h2>PROCESSING PATH</h2></div>
						<div class="processing-path">
							{#each result.processing_path as step, i}
								<div class="path-step" style="--step-color: {getStageColor(step.stage)}; --step-index: {i}">
									<div class="step-number">{step.order}</div>
									<div class="step-content"><div class="step-stage">{step.stage}</div><div class="step-result">{step.result}</div>{#if step.details}<div class="step-details">{step.details}</div>{/if}</div>
									{#if step.order < result.processing_path.length}<div class="step-arrow">-></div>{/if}
								</div>
							{/each}
						</div>
					</div>

					<div class="card">
						<div class="section-header teal"><span class="section-icon">@</span><h2>ZONE & NAT</h2></div>
						<div class="info-grid">
							<div class="info-item" style="--info-index: 0"><span class="info-label">Source Zone</span><span class="info-value">{result.source_zone}</span></div>
							<div class="info-item" style="--info-index: 1"><span class="info-label">Destination Zone</span><span class="info-value">{result.destination_zone}</span></div>
							{#if result.nat_result.has_snat}<div class="info-item nat" style="--info-index: 2"><span class="info-label">Source NAT</span><span class="info-value">{result.nat_result.original_source}:{result.nat_result.original_source_port} -> {result.nat_result.translated_source}:{result.nat_result.translated_source_port}</span></div>{/if}
							{#if result.nat_result.has_dnat}<div class="info-item nat" style="--info-index: 3"><span class="info-label">Destination NAT</span><span class="info-value">{result.nat_result.original_destination}:{result.nat_result.original_destination_port} -> {result.nat_result.translated_destination}:{result.nat_result.translated_destination_port}</span></div>{/if}
						</div>
					</div>

					<div class="card">
						<div class="section-header purple"><span class="section-icon">~</span><h2>APPLICATION IDENTIFICATION</h2></div>
						<div class="app-info"><div class="app-name">{result.app_id_result.application}</div><div class="app-details"><span class="app-badge confidence">Confidence: {result.app_id_result.confidence}</span><span class="app-badge category">Category: {result.app_id_result.category}</span><span class="app-badge risk">Risk: {result.app_id_result.risk}/5</span></div></div>
					</div>
				{:else}
					<div class="empty-state"><div class="empty-icon">PHANTOM</div><p>No simulation results</p><span>Enter traffic flow details and click "Simulate Traffic"</span></div>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	.page { min-height: 100vh; position: relative; font-family: 'Inter', 'Segoe UI', system-ui, sans-serif; background: #030308; color: #e0e0e0; overflow-x: hidden; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(255, 0, 140, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 255, 209, 0.02) 100%); background-size: 50px 50px; }
	.ghost-rings { position: absolute; top: 10%; left: 15%; width: 300px; height: 300px; }
	.ghost-ring { position: absolute; top: 50%; left: 50%; border-radius: 50%; border: 2px solid; transform: translate(-50%, -50%); animation: ghostRing 4s ease-out infinite; animation-delay: calc(var(--ring-index) * 1.3s); }
	.ghost-ring:nth-child(1) { border-color: rgba(255, 0, 140, 0.3); }
	.ghost-ring:nth-child(2) { border-color: rgba(0, 255, 209, 0.3); animation-delay: 1.3s; }
	.ghost-ring:nth-child(3) { border-color: rgba(175, 255, 0, 0.2); animation-delay: 2.6s; }
	@keyframes ghostRing { 0% { width: 60px; height: 60px; opacity: 0.8; } 100% { width: 300px; height: 300px; opacity: 0; } }
	.traffic-flow { position: absolute; inset: 0; overflow: hidden; }
	.flow-particle { position: absolute; width: 6px; height: 6px; background: #00ffd1; border-radius: 50%; top: calc(var(--flow-index) * 12% + 5%); animation: flowAcross 6s linear infinite; animation-delay: calc(var(--flow-index) * 0.4s); opacity: 0.4; }
	@keyframes flowAcross { 0% { left: -10px; opacity: 0; } 10% { opacity: 0.6; } 90% { opacity: 0.6; } 100% { left: 100%; opacity: 0; } }
	.orbs { position: absolute; inset: 0; }
	.orb { position: absolute; border-radius: 50%; filter: blur(100px); }
	.orb-pink { width: 400px; height: 400px; top: -150px; left: -100px; background: radial-gradient(circle, rgba(255, 0, 140, 0.2) 0%, transparent 70%); }
	.orb-teal { width: 350px; height: 350px; bottom: -100px; right: -100px; background: radial-gradient(circle, rgba(0, 255, 209, 0.15) 0%, transparent 70%); }
	.orb-lime { width: 300px; height: 300px; top: 50%; left: 50%; background: radial-gradient(circle, rgba(175, 255, 0, 0.1) 0%, transparent 70%); }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #ff008c, #00ffd1, #afff00, transparent); box-shadow: 0 0 20px rgba(255, 0, 140, 0.5); }
	.header-content { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1.5rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(255, 0, 140, 0.3), rgba(0, 255, 209, 0.3), transparent); }
	.back-link { padding: 0.4rem 0.8rem; background: rgba(255, 0, 140, 0.05); border: 1px solid rgba(255, 0, 140, 0.2); border-radius: 6px; color: #ff008c; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(255, 0, 140, 0.15); border-color: #ff008c; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.ghost-icon { width: 45px; height: 45px; animation: ghostFloat 3s ease-in-out infinite; }
	@keyframes ghostFloat { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(-5px); } }
	.ghost-icon svg { width: 100%; height: 100%; }
	h1 { font-size: 1.3rem; font-weight: 900; letter-spacing: 2px; margin: 0; }
	.title-phantom { background: linear-gradient(135deg, #00ffd1, #00cca8); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.upload-btn { display: flex; align-items: center; gap: 0.4rem; padding: 0.5rem 0.8rem; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #888; font-size: 0.6rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.upload-btn:hover:not(:disabled) { background: rgba(255, 0, 140, 0.1); border-color: #ff008c; color: #ff008c; }
	.upload-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 0 1.5rem 1rem; border-radius: 8px; font-size: 0.8rem; position: relative; z-index: 10; }
	.alert-error { background: rgba(255, 68, 68, 0.1); border: 1px solid rgba(255, 68, 68, 0.3); color: #ff6b6b; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.config-status { display: flex; gap: 1.5rem; padding: 0.75rem 1rem; margin: 0 1.5rem 1rem; background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 10px; position: relative; z-index: 10; }
	.config-notice { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1rem; margin: 0 1.5rem 1rem; background: rgba(0, 212, 255, 0.08); border: 1px solid rgba(0, 212, 255, 0.2); border-radius: 10px; color: #00d4ff; font-size: 0.75rem; position: relative; z-index: 10; }
	.status-item { display: flex; align-items: center; gap: 0.5rem; font-size: 0.75rem; color: #e0e0e0; animation: statusAppear 0.3s ease-out forwards; animation-delay: calc(var(--stat-index) * 0.1s); opacity: 0; }
	@keyframes statusAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }

	.layout { display: grid; grid-template-columns: 420px 1fr; gap: 1.5rem; padding: 0 1.5rem 1.5rem; position: relative; z-index: 10; }

	.card { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.25rem; margin-bottom: 1rem; backdrop-filter: blur(10px); }
	.section-header { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 1rem; padding-bottom: 0.75rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.section-header.pink { border-bottom-color: rgba(255, 0, 140, 0.2); }
	.section-header.pink h2 { color: #ff008c; }
	.section-header.teal { border-bottom-color: rgba(0, 255, 209, 0.2); }
	.section-header.teal h2 { color: #00ffd1; }
	.section-header.lime { border-bottom-color: rgba(175, 255, 0, 0.2); }
	.section-header.lime h2 { color: #afff00; }
	.section-header.purple { border-bottom-color: rgba(153, 69, 255, 0.2); }
	.section-header.purple h2 { color: #9945ff; }
	.section-header h2 { margin: 0; font-size: 0.65rem; font-weight: 700; letter-spacing: 2px; }
	.section-icon { font-size: 1rem; }

	.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; }
	.form-group { animation: fieldAppear 0.3s ease-out forwards; animation-delay: calc(var(--field-index, 0) * 0.05s); opacity: 0; }
	.form-group.full-width { grid-column: span 2; }
	@keyframes fieldAppear { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.form-group label { display: block; margin-bottom: 0.4rem; font-size: 0.55rem; font-weight: 600; letter-spacing: 1px; color: #666; }
	.input-wrapper { position: relative; }
	.input-wrapper input, .input-wrapper select { width: 100%; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #e0e0e0; font-family: 'JetBrains Mono', monospace; font-size: 0.8rem; outline: none; transition: all 0.3s ease; }
	.input-wrapper input::placeholder { color: #444; }
	.input-wrapper input:focus, .input-wrapper select:focus { border-color: #ff008c; }
	.input-wrapper input:disabled, .input-wrapper select:disabled { opacity: 0.5; }
	.input-glow { position: absolute; inset: 0; border-radius: 6px; pointer-events: none; opacity: 0; transition: opacity 0.3s ease; background: linear-gradient(135deg, rgba(255, 0, 140, 0.1), transparent); }
	.input-wrapper input:focus + .input-glow, .input-wrapper select:focus + .input-glow { opacity: 1; }

	.advanced-toggle { display: block; width: 100%; padding: 0.5rem; margin: 0.75rem 0; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #888; font-size: 0.6rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; text-align: left; transition: all 0.2s ease; }
	.advanced-toggle:hover { background: rgba(255, 0, 140, 0.1); border-color: rgba(255, 0, 140, 0.3); color: #ff008c; }
	.advanced-options { margin-top: 0.75rem; padding-top: 0.75rem; border-top: 1px solid rgba(255, 255, 255, 0.05); }

	.form-actions { margin-top: 1rem; }
	.btn-simulate { display: flex; align-items: center; justify-content: center; gap: 0.5rem; width: 100%; padding: 0.75rem 1rem; background: linear-gradient(135deg, #ff008c, #00ffd1); border: none; border-radius: 8px; color: #000; font-family: inherit; font-size: 0.7rem; font-weight: 800; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.btn-simulate:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 8px 30px rgba(255, 0, 140, 0.4); }
	.btn-simulate:disabled { opacity: 0.5; cursor: not-allowed; }
	.spinner { width: 14px; height: 14px; border: 2px solid rgba(0, 0, 0, 0.2); border-top-color: #000; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.verdict-card { border-color: var(--verdict-color); box-shadow: 0 0 30px color-mix(in srgb, var(--verdict-color) 20%, transparent); }
	.verdict-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem; }
	.verdict-icon { font-size: 1.5rem; font-weight: 900; color: var(--verdict-color); filter: drop-shadow(0 0 10px var(--verdict-color)); }
	.verdict-text h2 { margin: 0; font-size: 1.2rem; color: var(--verdict-color); text-shadow: 0 0 20px var(--verdict-color); }
	.verdict-text span { font-size: 0.65rem; color: #666; }
	.rule-match { padding: 0.75rem 1rem; background: rgba(0, 255, 136, 0.05); border-left: 3px solid #00ff88; border-radius: 0 8px 8px 0; }
	.rule-match.no-match { background: rgba(255, 68, 68, 0.05); border-left-color: #ff4466; }
	.rule-header { font-size: 0.6rem; color: #888; letter-spacing: 1px; margin-bottom: 0.3rem; }
	.rule-name { font-size: 1rem; font-weight: 700; color: #00ffd1; margin-bottom: 0.3rem; }
	.rule-match.no-match .rule-name { color: #ff4466; }
	.rule-details { display: flex; gap: 1rem; font-size: 0.65rem; color: #666; font-family: 'JetBrains Mono', monospace; }

	.processing-path { display: flex; flex-direction: column; gap: 0.75rem; }
	.path-step { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); border-left: 4px solid var(--step-color); border-radius: 0 8px 8px 0; animation: stepAppear 0.3s ease-out forwards; animation-delay: calc(var(--step-index) * 0.08s); opacity: 0; transition: all 0.2s ease; }
	@keyframes stepAppear { from { opacity: 0; transform: translateX(-15px); } to { opacity: 1; transform: translateX(0); } }
	.path-step:hover { background: rgba(0, 0, 0, 0.4); transform: translateX(4px); }
	.step-number { display: flex; align-items: center; justify-content: center; width: 28px; height: 28px; background: var(--step-color); color: #000; border-radius: 50%; font-weight: 800; font-size: 0.75rem; flex-shrink: 0; box-shadow: 0 0 15px var(--step-color); }
	.step-content { flex: 1; }
	.step-stage { font-size: 0.55rem; color: var(--step-color); text-transform: uppercase; letter-spacing: 1px; font-weight: 700; }
	.step-result { font-size: 0.75rem; font-weight: 600; color: #e0e0e0; }
	.step-details { font-size: 0.6rem; color: #666; margin-top: 0.2rem; font-family: 'JetBrains Mono', monospace; }
	.step-arrow { color: #444; font-size: 1rem; }

	.info-grid { display: flex; flex-direction: column; gap: 0.5rem; }
	.info-item { display: flex; justify-content: space-between; align-items: center; padding: 0.6rem 0; border-bottom: 1px solid rgba(255, 255, 255, 0.05); animation: infoAppear 0.2s ease-out forwards; animation-delay: calc(var(--info-index) * 0.06s); opacity: 0; }
	@keyframes infoAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.info-item.nat .info-value { color: #00ffd1; }
	.info-label { font-size: 0.6rem; color: #666; text-transform: uppercase; letter-spacing: 1px; }
	.info-value { font-size: 0.75rem; font-family: 'JetBrains Mono', monospace; color: #e0e0e0; }

	.app-info { padding: 1rem; background: rgba(153, 69, 255, 0.08); border-radius: 10px; border: 1px solid rgba(153, 69, 255, 0.2); }
	.app-name { font-size: 1.2rem; font-weight: 800; color: #9945ff; margin-bottom: 0.75rem; text-shadow: 0 0 20px rgba(153, 69, 255, 0.5); }
	.app-details { display: flex; flex-wrap: wrap; gap: 0.5rem; }
	.app-badge { padding: 0.3rem 0.6rem; border-radius: 12px; font-size: 0.6rem; font-weight: 600; }
	.app-badge.confidence { background: rgba(0, 255, 209, 0.15); color: #00ffd1; }
	.app-badge.category { background: rgba(0, 212, 255, 0.15); color: #00d4ff; }
	.app-badge.risk { background: rgba(255, 170, 0, 0.15); color: #ffaa00; }

	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 4rem 2rem; text-align: center; background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; }
	.empty-icon { font-size: 2rem; font-weight: 900; margin-bottom: 1rem; opacity: 0.3; animation: emptyFloat 3s ease-in-out infinite; background: linear-gradient(135deg, #ff008c, #00ffd1); -webkit-background-clip: text; -webkit-text-fill-color: transparent; }
	@keyframes emptyFloat { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(-10px); } }
	.empty-state p { margin: 0 0 0.4rem; font-size: 1rem; color: #888; }
	.empty-state span { font-size: 0.75rem; color: #555; }

	@media (max-width: 1000px) { .layout { grid-template-columns: 1fr; } }
	@media (max-width: 600px) { .header-content { flex-wrap: wrap; } .form-grid { grid-template-columns: 1fr; } .form-group.full-width { grid-column: span 1; } }
</style>
