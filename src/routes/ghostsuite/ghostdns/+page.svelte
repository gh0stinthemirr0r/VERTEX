<script lang="ts">
	import { api, type DnsRecord, type RecordType, type ResolverResult } from '$lib/api/ghostsuite';
	import { onMount } from 'svelte';

	// State
	let domain = 'google.com';
	let recordType: RecordType = 'A';
	let results: ResolverResult[] = [];
	let isLoading = false;
	let error: string | null = null;
	let activeTab: 'query' | 'reverse' | 'propagation' = 'query';

	// Reverse lookup state
	let reverseAddress = '8.8.8.8';
	let reverseResult: { hostnames: string[]; ptr_name: string; error: string | null } | null = null;

	// Propagation state
	let propagationDomain = 'google.com';
	let propagationResults: { server: string; location: string; records: string[]; time: number; error?: string }[] = [];
	let propagationPercent = 0;

	const recordTypes: RecordType[] = ['A', 'AAAA', 'CNAME', 'MX', 'TXT', 'NS', 'SOA', 'PTR', 'SRV', 'CAA'];

	const recordTypeColors: Record<string, string> = {
		'A': '#00ffff',
		'AAAA': '#00ff88',
		'CNAME': '#ff00ff',
		'MX': '#ffaa00',
		'TXT': '#aa66ff',
		'NS': '#00aaff',
		'SOA': '#ff6688',
		'PTR': '#66ffaa',
		'SRV': '#ff8866',
		'CAA': '#88ff66'
	};

	async function performQuery() {
		if (isLoading || !domain.trim()) return;

		isLoading = true;
		error = null;
		results = [];

		try {
			const queryResult = await api.ghostdns.compareResolvers(domain.trim(), recordType);
			// Backend returns array directly, not wrapped in { results: ... }
			results = Array.isArray(queryResult) ? queryResult : (queryResult as any).results || [];
		} catch (e) {
			console.error('DNS query error:', e);
			error = e instanceof Error ? e.message : (typeof e === 'string' ? e : JSON.stringify(e));
		} finally {
			isLoading = false;
		}
	}

	async function performReverseLookup() {
		if (isLoading || !reverseAddress.trim()) return;

		isLoading = true;
		error = null;
		reverseResult = null;

		try {
			const result = await api.ghostdns.reverseLookup(reverseAddress.trim());
			reverseResult = result;
		} catch (e) {
			error = e instanceof Error ? e.message : 'Reverse lookup failed';
		} finally {
			isLoading = false;
		}
	}

	async function checkPropagation() {
		if (isLoading || !propagationDomain.trim()) return;

		isLoading = true;
		error = null;
		propagationResults = [];

		try {
			const result = await api.ghostdns.checkPropagation(propagationDomain.trim(), 'A');
			propagationPercent = result.propagation_percent;
			propagationResults = result.checks.map((check: any) => ({
				server: check.server_name || check.server?.name || 'Unknown',
				location: check.server_location || check.server?.location || 'Unknown',
				records: (check.records || []).map((r: any) => getRecordValue(r)),
				time: check.response_time_ms,
				error: check.error || undefined
			}));
		} catch (e) {
			error = e instanceof Error ? e.message : 'Propagation check failed';
		} finally {
			isLoading = false;
		}
	}

	function getRecordValue(record: DnsRecord): string {
		const data = record.data;
		if (data.address) return data.address;
		if (data.target) return data.target;
		if (data.exchange) return `${data.preference} ${data.exchange}`;
		if (data.text) return data.text.join(' ');
		if (data.nameserver) return data.nameserver;
		if (data.rdata) return data.rdata;
		return JSON.stringify(data);
	}

	function getResponseCodeClass(code: string): string {
		if (code === 'NoError') return 'success';
		if (code === 'NXDomain') return 'warning';
		return 'error';
	}

	onMount(() => {
		performQuery();
	});
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="dns-flow">
			{#each Array(12) as _, i}
				<div class="flow-packet" style="--packet-index: {i}">
					<span class="packet-data">{Math.random() > 0.5 ? 'A' : 'AAAA'}</span>
				</div>
			{/each}
		</div>
		<div class="node-connections">
			{#each Array(6) as _, i}
				<div class="connection-line" style="--line-index: {i}"></div>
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
				<div class="dns-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="dnsGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff">
									<animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="3s" repeatCount="indefinite"/>
								</stop>
								<stop offset="100%" style="stop-color:#00ff88">
									<animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="3s" repeatCount="indefinite"/>
								</stop>
							</linearGradient>
						</defs>
						<!-- Globe/Network icon -->
						<circle cx="50" cy="50" r="35" fill="none" stroke="url(#dnsGrad)" stroke-width="3"/>
						<ellipse cx="50" cy="50" rx="35" ry="15" fill="none" stroke="url(#dnsGrad)" stroke-width="2"/>
						<ellipse cx="50" cy="50" rx="15" ry="35" fill="none" stroke="url(#dnsGrad)" stroke-width="2"/>
						<line x1="15" y1="50" x2="85" y2="50" stroke="url(#dnsGrad)" stroke-width="2"/>
						<!-- Nodes -->
						<circle cx="50" cy="15" r="5" fill="url(#dnsGrad)"/>
						<circle cx="50" cy="85" r="5" fill="url(#dnsGrad)"/>
						<circle cx="15" cy="50" r="5" fill="url(#dnsGrad)"/>
						<circle cx="85" cy="50" r="5" fill="url(#dnsGrad)"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST DNS</h1>
					<span class="page-subtitle">ADVANCED DNS TOOLKIT</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		<button class="tab" class:active={activeTab === 'query'} on:click={() => activeTab = 'query'}>
			<span class="tab-icon">🔍</span>
			<span class="tab-text">DNS QUERY</span>
			<div class="tab-glow"></div>
		</button>
		<button class="tab" class:active={activeTab === 'reverse'} on:click={() => activeTab = 'reverse'}>
			<span class="tab-icon">🔄</span>
			<span class="tab-text">REVERSE LOOKUP</span>
			<div class="tab-glow"></div>
		</button>
		<button class="tab" class:active={activeTab === 'propagation'} on:click={() => activeTab = 'propagation'}>
			<span class="tab-icon">🌍</span>
			<span class="tab-text">PROPAGATION</span>
			<div class="tab-glow"></div>
		</button>
	</nav>

	<!-- Error Display -->
	{#if error}
		<div class="error-banner">
			<div class="error-pulse"></div>
			<span class="error-icon">⚠️</span>
			<span class="error-text">{error}</span>
			<button class="error-close" on:click={() => error = null}>✕</button>
		</div>
	{/if}

	<!-- Content -->
	<div class="content">
		<!-- DNS Query Tab -->
		{#if activeTab === 'query'}
			<div class="panel query-panel">
				<div class="panel-glow"></div>
				<div class="panel-border"></div>
				
				<div class="panel-header">
					<span class="panel-icon">🔍</span>
					<div class="panel-title-group">
						<h2 class="panel-title">MULTI-RESOLVER DNS QUERY</h2>
						<p class="panel-desc">Query multiple public DNS resolvers and compare results</p>
					</div>
				</div>

				<div class="input-section">
					<div class="input-row">
						<div class="input-group domain-input">
							<label class="input-label">DOMAIN</label>
							<div class="input-wrapper">
								<input
									type="text"
									class="cyber-input"
									bind:value={domain}
									placeholder="e.g., google.com"
									on:keydown={(e) => e.key === 'Enter' && performQuery()}
								/>
								<div class="input-glow"></div>
							</div>
						</div>
						<div class="input-group type-input">
							<label class="input-label">RECORD TYPE</label>
							<div class="select-wrapper">
								<select class="cyber-select" bind:value={recordType}>
									{#each recordTypes as rt}
										<option value={rt}>{rt}</option>
									{/each}
								</select>
								<span class="type-indicator" style="--type-color: {recordTypeColors[recordType] || '#00ffff'}"></span>
							</div>
						</div>
						<button class="query-btn" on:click={performQuery} disabled={isLoading}>
							{#if isLoading}
								<span class="btn-spinner"></span>
								<span>QUERYING...</span>
							{:else}
								<span class="btn-icon">⚡</span>
								<span>QUERY</span>
							{/if}
							<div class="btn-shine"></div>
						</button>
					</div>
				</div>

				{#if results.length > 0}
					<div class="results-section">
						{#each results as result, i}
							<div class="resolver-card" style="--card-index: {i}">
								<div class="resolver-header">
									<div class="resolver-info">
										<span class="resolver-name">{result.resolver.name}</span>
										<span class="resolver-ip">{result.resolver.address}</span>
									</div>
									<div class="resolver-meta">
										<span class="response-code code-{getResponseCodeClass(result.response_code)}">
											{result.response_code}
										</span>
										<span class="response-time">
											<span class="time-icon">⚡</span>
											{result.response_time_ms.toFixed(0)}ms
										</span>
									</div>
								</div>

								{#if result.error}
									<div class="resolver-error">
										<span class="error-indicator">✕</span>
										{result.error}
									</div>
								{:else if result.records.length > 0}
									<div class="records-list">
										{#each result.records as record, j}
											<div class="record-item" style="--record-index: {j}">
												<span class="record-type" style="--type-color: {recordTypeColors[record.record_type] || '#00ffff'}">
													{record.record_type}
												</span>
												<span class="record-value">{getRecordValue(record)}</span>
												<span class="record-ttl">TTL: {record.ttl}</span>
											</div>
										{/each}
									</div>
								{:else}
									<div class="no-records">
										<span class="empty-icon">∅</span>
										<span>No records found</span>
									</div>
								{/if}
								
								<div class="card-edge"></div>
							</div>
						{/each}
					</div>
				{/if}
			</div>

		<!-- Reverse Lookup Tab -->
		{:else if activeTab === 'reverse'}
			<div class="panel reverse-panel">
				<div class="panel-glow"></div>
				<div class="panel-border"></div>
				
				<div class="panel-header">
					<span class="panel-icon">🔄</span>
					<div class="panel-title-group">
						<h2 class="panel-title">REVERSE DNS LOOKUP</h2>
						<p class="panel-desc">Find hostnames associated with an IP address</p>
					</div>
				</div>

				<div class="input-section">
					<div class="input-row">
						<div class="input-group ip-input">
							<label class="input-label">IP ADDRESS</label>
							<div class="input-wrapper">
								<input
									type="text"
									class="cyber-input"
									bind:value={reverseAddress}
									placeholder="e.g., 8.8.8.8"
									on:keydown={(e) => e.key === 'Enter' && performReverseLookup()}
								/>
								<div class="input-glow"></div>
							</div>
						</div>
						<button class="query-btn" on:click={performReverseLookup} disabled={isLoading}>
							{#if isLoading}
								<span class="btn-spinner"></span>
								<span>LOOKING UP...</span>
							{:else}
								<span class="btn-icon">🔄</span>
								<span>LOOKUP</span>
							{/if}
							<div class="btn-shine"></div>
						</button>
					</div>
				</div>

				{#if reverseResult}
					<div class="reverse-result-card">
						<div class="result-row">
							<span class="result-label">PTR NAME</span>
							<span class="result-value mono">{reverseResult.ptr_name}</span>
						</div>
						
						{#if reverseResult.hostnames.length > 0}
							<div class="result-row">
								<span class="result-label">HOSTNAMES</span>
								<div class="hostnames-list">
									{#each reverseResult.hostnames as hostname, i}
										<span class="hostname-chip" style="--chip-index: {i}">{hostname}</span>
									{/each}
								</div>
							</div>
						{:else if reverseResult.error}
							<div class="result-row">
								<span class="result-label">ERROR</span>
								<span class="result-value error">{reverseResult.error}</span>
							</div>
						{:else}
							<div class="result-row">
								<span class="result-label">RESULT</span>
								<span class="result-value muted">No PTR record found</span>
							</div>
						{/if}
						
						<div class="card-edge"></div>
					</div>
				{/if}
			</div>

		<!-- Propagation Tab -->
		{:else if activeTab === 'propagation'}
			<div class="panel propagation-panel">
				<div class="panel-glow"></div>
				<div class="panel-border"></div>
				
				<div class="panel-header">
					<span class="panel-icon">🌍</span>
					<div class="panel-title-group">
						<h2 class="panel-title">DNS PROPAGATION CHECK</h2>
						<p class="panel-desc">Check DNS record propagation across global servers</p>
					</div>
				</div>

				<div class="input-section">
					<div class="input-row">
						<div class="input-group domain-input">
							<label class="input-label">DOMAIN</label>
							<div class="input-wrapper">
								<input
									type="text"
									class="cyber-input"
									bind:value={propagationDomain}
									placeholder="e.g., example.com"
									on:keydown={(e) => e.key === 'Enter' && checkPropagation()}
								/>
								<div class="input-glow"></div>
							</div>
						</div>
						<button class="query-btn propagation-btn" on:click={checkPropagation} disabled={isLoading}>
							{#if isLoading}
								<span class="btn-spinner"></span>
								<span>CHECKING...</span>
							{:else}
								<span class="btn-icon">🌍</span>
								<span>CHECK PROPAGATION</span>
							{/if}
							<div class="btn-shine"></div>
						</button>
					</div>
				</div>

				{#if propagationResults.length > 0}
					<div class="propagation-summary">
						<div class="progress-container">
							<div class="progress-bar">
								<div class="progress-fill" style="width: {propagationPercent}%">
									<div class="progress-glow"></div>
								</div>
							</div>
							<div class="progress-markers">
								{#each [0, 25, 50, 75, 100] as mark}
									<span class="marker" class:reached={propagationPercent >= mark}>{mark}%</span>
								{/each}
							</div>
						</div>
						<div class="propagation-status">
							<span class="status-value" class:full={propagationPercent === 100}>{propagationPercent.toFixed(0)}%</span>
							<span class="status-label">PROPAGATED</span>
						</div>
					</div>

					<div class="propagation-results">
						{#each propagationResults as result, i}
							<div class="prop-card" class:has-error={result.error} style="--card-index: {i}">
								<div class="prop-server">
									<span class="server-icon">🖥️</span>
									<div class="server-info">
										<span class="server-name">{result.server}</span>
										<span class="server-location">📍 {result.location}</span>
									</div>
								</div>
								<div class="prop-records">
									{#if result.error}
										<span class="prop-error">✕ {result.error}</span>
									{:else if result.records.length > 0}
										{#each result.records as record}
											<span class="prop-record">{record}</span>
										{/each}
									{:else}
										<span class="prop-no-record">No record</span>
									{/if}
								</div>
								<div class="prop-time">
									<span class="time-icon">⚡</span>
									<span>{result.time.toFixed(0)}ms</span>
								</div>
								<div class="card-edge" class:error={result.error}></div>
							</div>
						{/each}
					</div>
				{/if}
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
			linear-gradient(0deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%);
		background-size: 50px 50px;
	}

	.dns-flow {
		position: absolute;
		inset: 0;
		overflow: hidden;
	}

	.flow-packet {
		position: absolute;
		width: 40px;
		height: 20px;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 4px;
		display: flex;
		align-items: center;
		justify-content: center;
		left: calc(var(--packet-index) * 8% + 2%);
		animation: packetFlow 8s linear infinite;
		animation-delay: calc(var(--packet-index) * 0.6s);
	}

	.packet-data {
		font-size: 0.6rem;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
	}

	@keyframes packetFlow {
		0% { top: -30px; opacity: 0; }
		5% { opacity: 0.6; }
		95% { opacity: 0.6; }
		100% { top: 100%; opacity: 0; }
	}

	.node-connections {
		position: absolute;
		inset: 0;
	}

	.connection-line {
		position: absolute;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.2), transparent);
		top: calc(var(--line-index) * 15% + 10%);
		left: 0;
		right: 0;
		animation: lineGlow 4s ease-in-out infinite;
		animation-delay: calc(var(--line-index) * 0.5s);
	}

	@keyframes lineGlow {
		0%, 100% { opacity: 0.2; }
		50% { opacity: 0.5; }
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
		background: linear-gradient(90deg, transparent, #00ffff, #00ff88, #00ffff, transparent);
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
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent);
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
	}

	.dns-icon {
		width: 45px;
		height: 45px;
		animation: iconRotate 20s linear infinite;
	}

	.dns-icon svg {
		width: 100%;
		height: 100%;
		filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6));
	}

	@keyframes iconRotate {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.page-title {
		font-size: 1.5rem;
		font-weight: 900;
		letter-spacing: 4px;
		margin: 0;
		background: linear-gradient(135deg, #00ffff, #00ff88);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.page-subtitle {
		font-size: 0.6rem;
		letter-spacing: 3px;
		color: #666;
		display: block;
		margin-top: 2px;
	}

	/* Tabs */
	.tabs {
		display: flex;
		gap: 0.5rem;
		padding: 0 2rem;
		background: rgba(10, 10, 20, 0.8);
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.tab {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.25rem;
		background: transparent;
		border: none;
		color: #555;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.tab:hover { color: #888; }

	.tab.active {
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
	}

	.tab-icon { font-size: 1rem; }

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
	.error-close {
		background: transparent;
		border: none;
		color: #ff6b6b;
		font-size: 1.2rem;
		cursor: pointer;
	}

	/* Content */
	.content {
		padding: 1.5rem 2rem;
		position: relative;
		z-index: 10;
	}

	/* Panels */
	.panel {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 16px;
		padding: 1.5rem;
	}

	.panel-glow {
		position: absolute;
		inset: -1px;
		border-radius: 16px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.1), rgba(0, 255, 136, 0.1));
		filter: blur(20px);
		z-index: -1;
	}

	.panel-border {
		position: absolute;
		inset: 0;
		border-radius: 16px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.4), rgba(0, 255, 136, 0.4));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
	}

	.panel-header {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
		margin-bottom: 1.5rem;
		padding-bottom: 1rem;
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.panel-icon { font-size: 1.5rem; }

	.panel-title {
		font-size: 1rem;
		font-weight: 700;
		letter-spacing: 3px;
		color: #00ffff;
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
		margin: 0;
	}

	.panel-desc {
		font-size: 0.75rem;
		color: #666;
		margin: 0.25rem 0 0;
	}

	/* Input Section */
	.input-section {
		margin-bottom: 1.5rem;
	}

	.input-row {
		display: flex;
		gap: 1rem;
		align-items: flex-end;
		flex-wrap: wrap;
	}

	.input-group {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.domain-input { flex: 1; min-width: 250px; }
	.ip-input { flex: 1; min-width: 200px; }
	.type-input { min-width: 120px; }

	.input-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
	}

	.input-wrapper {
		position: relative;
	}

	.cyber-input {
		width: 100%;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.5);
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-radius: 8px;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
		font-size: 1rem;
		outline: none;
		transition: all 0.3s ease;
	}

	.cyber-input:focus {
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.3), inset 0 0 20px rgba(0, 255, 255, 0.05);
	}

	.cyber-input::placeholder { color: #444; }

	.input-glow {
		position: absolute;
		inset: 0;
		border-radius: 8px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.1), transparent);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.input-wrapper:focus-within .input-glow { opacity: 1; }

	.select-wrapper {
		position: relative;
	}

	.cyber-select {
		width: 100%;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.5);
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-radius: 8px;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
		font-size: 1rem;
		outline: none;
		cursor: pointer;
		appearance: none;
	}

	.cyber-select:focus {
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.3);
	}

	.cyber-select option {
		background: #0a0a15;
		color: #e0e0e0;
	}

	.type-indicator {
		position: absolute;
		right: 12px;
		top: 50%;
		transform: translateY(-50%);
		width: 10px;
		height: 10px;
		background: var(--type-color);
		border-radius: 50%;
		box-shadow: 0 0 10px var(--type-color);
		pointer-events: none;
	}

	/* Query Button */
	.query-btn {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.5rem;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(0, 255, 136, 0.2));
		border: 2px solid #00ffff;
		border-radius: 8px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
		overflow: hidden;
	}

	.query-btn:hover:not(:disabled) {
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(0, 255, 136, 0.3));
		box-shadow: 0 0 30px rgba(0, 255, 255, 0.5);
		transform: translateY(-2px);
	}

	.query-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.propagation-btn {
		white-space: nowrap;
	}

	.btn-icon { font-size: 1rem; }

	.btn-spinner {
		width: 16px;
		height: 16px;
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-top-color: #00ffff;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin { to { transform: rotate(360deg); } }

	.btn-shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.3), transparent);
		transition: left 0.5s ease;
	}

	.query-btn:hover:not(:disabled) .btn-shine { left: 100%; }

	/* Resolver Cards */
	.results-section {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.resolver-card {
		position: relative;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1rem;
		animation: cardFade 0.4s ease-out forwards;
		animation-delay: calc(var(--card-index) * 0.1s);
		opacity: 0;
		overflow: hidden;
	}

	@keyframes cardFade {
		from { opacity: 0; transform: translateX(-20px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.resolver-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding-bottom: 0.75rem;
		margin-bottom: 0.75rem;
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.resolver-info {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
	}

	.resolver-name {
		font-weight: 700;
		color: #fff;
		font-size: 1rem;
	}

	.resolver-ip {
		font-size: 0.75rem;
		color: #555;
		font-family: 'Share Tech Mono', monospace;
	}

	.resolver-meta {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.response-code {
		padding: 0.3rem 0.6rem;
		border-radius: 4px;
		font-size: 0.7rem;
		font-weight: 700;
		letter-spacing: 1px;
	}

	.code-success { background: rgba(0, 255, 136, 0.2); color: #00ff88; }
	.code-warning { background: rgba(255, 170, 0, 0.2); color: #ffaa00; }
	.code-error { background: rgba(255, 68, 102, 0.2); color: #ff4466; }

	.response-time {
		display: flex;
		align-items: center;
		gap: 0.3rem;
		font-size: 0.8rem;
		color: #888;
	}

	.time-icon { font-size: 0.7rem; }

	.resolver-error {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #ff6b6b;
		font-size: 0.85rem;
	}

	.error-indicator {
		color: #ff4466;
		font-weight: bold;
	}

	/* Records List */
	.records-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.record-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 255, 255, 0.03);
		border-radius: 6px;
		animation: recordFade 0.3s ease-out forwards;
		animation-delay: calc(var(--record-index) * 0.05s);
		opacity: 0;
	}

	@keyframes recordFade {
		from { opacity: 0; transform: translateY(5px); }
		to { opacity: 1; transform: translateY(0); }
	}

	.record-type {
		padding: 0.25rem 0.5rem;
		background: rgba(0, 0, 0, 0.5);
		border: 1px solid var(--type-color);
		border-radius: 4px;
		font-size: 0.7rem;
		font-weight: 700;
		color: var(--type-color);
		min-width: 50px;
		text-align: center;
		box-shadow: 0 0 8px rgba(0, 0, 0, 0.5), inset 0 0 8px rgba(0, 0, 0, 0.3);
	}

	.record-value {
		flex: 1;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.9rem;
		color: #e0e0e0;
		word-break: break-all;
	}

	.record-ttl {
		font-size: 0.75rem;
		color: #555;
		white-space: nowrap;
	}

	.no-records {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #555;
		font-style: italic;
	}

	.empty-icon { font-size: 1rem; }

	.card-edge {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: linear-gradient(180deg, #00ffff, #00ff88);
		border-radius: 12px 0 0 12px;
	}

	.card-edge.error {
		background: linear-gradient(180deg, #ff4466, #ff6b6b);
	}

	/* Reverse Result */
	.reverse-result-card {
		position: relative;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1.25rem;
		overflow: hidden;
	}

	.result-row {
		margin-bottom: 1rem;
	}

	.result-row:last-child { margin-bottom: 0; }

	.result-label {
		display: block;
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
		margin-bottom: 0.4rem;
	}

	.result-value {
		font-size: 1rem;
		color: #e0e0e0;
	}

	.result-value.mono {
		font-family: 'Share Tech Mono', monospace;
		color: #00ffff;
	}

	.result-value.error { color: #ff6b6b; }
	.result-value.muted { color: #555; font-style: italic; }

	.hostnames-list {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.hostname-chip {
		padding: 0.4rem 0.8rem;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 20px;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.85rem;
		color: #00ffff;
		animation: chipFade 0.3s ease-out forwards;
		animation-delay: calc(var(--chip-index) * 0.1s);
		opacity: 0;
	}

	@keyframes chipFade {
		from { opacity: 0; transform: scale(0.9); }
		to { opacity: 1; transform: scale(1); }
	}

	/* Propagation */
	.propagation-summary {
		display: flex;
		align-items: center;
		gap: 2rem;
		margin-bottom: 1.5rem;
		padding: 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 12px;
	}

	.progress-container {
		flex: 1;
	}

	.progress-bar {
		height: 12px;
		background: rgba(0, 0, 0, 0.5);
		border-radius: 6px;
		overflow: hidden;
		margin-bottom: 0.5rem;
	}

	.progress-fill {
		height: 100%;
		background: linear-gradient(90deg, #00ffff, #00ff88);
		border-radius: 6px;
		position: relative;
		transition: width 0.5s ease;
	}

	.progress-glow {
		position: absolute;
		right: 0;
		top: 0;
		bottom: 0;
		width: 20px;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.5));
		animation: glowPulse 1.5s ease-in-out infinite;
	}

	@keyframes glowPulse {
		0%, 100% { opacity: 0.5; }
		50% { opacity: 1; }
	}

	.progress-markers {
		display: flex;
		justify-content: space-between;
	}

	.marker {
		font-size: 0.6rem;
		color: #444;
		transition: color 0.3s ease;
	}

	.marker.reached { color: #00ff88; }

	.propagation-status {
		text-align: center;
	}

	.status-value {
		display: block;
		font-size: 2.5rem;
		font-weight: 900;
		color: #00ffff;
		text-shadow: 0 0 20px #00ffff;
		line-height: 1;
	}

	.status-value.full { color: #00ff88; text-shadow: 0 0 20px #00ff88; }

	.status-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
	}

	/* Propagation Results */
	.propagation-results {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.prop-card {
		position: relative;
		display: grid;
		grid-template-columns: 200px 1fr 80px;
		gap: 1rem;
		padding: 1rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 10px;
		align-items: center;
		animation: cardFade 0.3s ease-out forwards;
		animation-delay: calc(var(--card-index) * 0.05s);
		opacity: 0;
		overflow: hidden;
	}

	.prop-card.has-error {
		border-color: rgba(255, 68, 102, 0.2);
	}

	.prop-server {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.server-icon { font-size: 1.25rem; }

	.server-info {
		display: flex;
		flex-direction: column;
	}

	.server-name {
		font-weight: 600;
		color: #fff;
		font-size: 0.9rem;
	}

	.server-location {
		font-size: 0.75rem;
		color: #666;
	}

	.prop-records {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.prop-record {
		padding: 0.3rem 0.6rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 4px;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		color: #00ff88;
	}

	.prop-error {
		color: #ff6b6b;
		font-size: 0.85rem;
	}

	.prop-no-record {
		color: #555;
		font-style: italic;
		font-size: 0.85rem;
	}

	.prop-time {
		display: flex;
		align-items: center;
		gap: 0.3rem;
		justify-content: flex-end;
		font-size: 0.8rem;
		color: #888;
	}

	/* Responsive */
	@media (max-width: 768px) {
		.header-content {
			padding: 1rem;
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

		.input-row {
			flex-direction: column;
		}

		.domain-input, .ip-input, .type-input {
			width: 100%;
			min-width: unset;
		}

		.query-btn {
			width: 100%;
			justify-content: center;
		}

		.resolver-header {
			flex-direction: column;
			align-items: flex-start;
			gap: 0.75rem;
		}

		.resolver-meta {
			width: 100%;
			justify-content: space-between;
		}

		.propagation-summary {
			flex-direction: column;
			gap: 1rem;
		}

		.prop-card {
			grid-template-columns: 1fr;
			gap: 0.75rem;
		}

		.prop-time {
			justify-content: flex-start;
		}
	}
</style>