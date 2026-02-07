<script lang="ts">
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { apiClient } from '$lib/api/client';

	let mounted = false;
	let loading = false;
	let error: string | null = null;
	let status: any = null;

	let searchType: 'ip' | 'network' | 'fqdn' | 'object' | 'port' | 'zone' | 'free' = 'object';
	let searchQuery = '';
	let searchProtocol = 'tcp';
	let searchPort = 443;
	let partialMatch = true;
	let includeDisabled = true;
	let recursive = true;
	let searchResult: any = null;

	let impactObjectName = '';
	let impactResult: any = null;
	let unusedReport: any = null;
	let showUnused = false;
	let activeTab: 'search' | 'impact' | 'unused' = 'search';

	async function loadStatus() {
		try {
			status = await apiClient.get<any>('/api/pa/specter/status');
		} catch { }
	}

	async function performSearch() {
		if (!searchQuery && searchType !== 'port') { error = 'Please enter a search query'; return; }
		loading = true; error = null; searchResult = null;
		try {
			let endpoint = '/api/pa/specter/search';
			let params: any = { include_disabled: includeDisabled };

			switch (searchType) {
				case 'ip':
					params = { ...params, type: 'ip', value: searchQuery };
					break;
				case 'network':
					params = { ...params, type: 'network', value: searchQuery };
					break;
				case 'fqdn':
					params = { ...params, type: 'fqdn', value: searchQuery, partial_match: partialMatch };
					break;
				case 'object':
					params = { ...params, type: 'object', value: searchQuery, partial_match: partialMatch, recursive };
					break;
				case 'port':
					params = { ...params, type: 'port', protocol: searchProtocol, port: searchPort };
					break;
				case 'zone':
					params = { ...params, type: 'zone', value: searchQuery };
					break;
				case 'free':
					params = { ...params, type: 'free', value: searchQuery };
					break;
			}

			searchResult = await apiClient.post<any>(endpoint, params);
		} catch (e: unknown) { error = e instanceof Error ? e.message : String(e); }
		finally { loading = false; }
	}

	async function analyzeImpact() {
		if (!impactObjectName) { error = 'Please enter an object name'; return; }
		loading = true; error = null; impactResult = null;
		try {
			impactResult = await apiClient.post<any>('/api/pa/specter/impact', { object_name: impactObjectName });
		}
		catch (e: unknown) { error = e instanceof Error ? e.message : String(e); }
		finally { loading = false; }
	}

	async function findUnused() {
		loading = true; error = null;
		try {
			unusedReport = await apiClient.get<any>('/api/pa/specter/unused');
			showUnused = true;
		}
		catch (e: unknown) { error = e instanceof Error ? e.message : String(e); }
		finally { loading = false; }
	}

	function getReferenceTypeIcon(type: string): string {
		const icons: Record<string, string> = {
			'SecurityRule': 'SR',
			'NatRule': 'NAT',
			'DecryptionRule': 'DEC',
			'AddressObject': 'ADDR',
			'AddressGroup': 'AG',
			'ServiceObject': 'SVC',
			'ServiceGroup': 'SG',
			'Zone': 'ZONE'
		};
		return icons[type] || 'OBJ';
	}

	function getSeverityClass(s: string): string { return `severity-${s.toLowerCase()}`; }

	onMount(async () => { mounted = true; await loadStatus(); });
</script>

<svelte:head>
	<title>Specter - Object Search - VERTEX</title>
</svelte:head>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="spectral-waves">{#each Array(5) as _, i}<div class="spectral-wave" style="--wave-index: {i}"></div>{/each}</div>
		<div class="search-pulse"></div>
		<div class="orbs"><div class="orb orb-cyan"></div><div class="orb orb-purple"></div><div class="orb orb-amber"></div></div>
	</div>

	{#if mounted}
		<header class="page-header">
			<div class="header-glow"></div>
			<div class="header-content">
				<a href="/cntrl" class="back-link">← CNTRL</a>
				<div class="title-group">
					<div class="specter-icon">
						<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
							<defs><linearGradient id="specterGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#00d4ff"/><stop offset="50%" style="stop-color:#9945ff"/><stop offset="100%" style="stop-color:#ffcc00"/></linearGradient></defs>
							<circle cx="50" cy="40" r="25" fill="none" stroke="url(#specterGrad)" stroke-width="4"><animate attributeName="r" values="25;28;25" dur="2s" repeatCount="indefinite"/></circle>
							<line x1="50" y1="65" x2="50" y2="85" stroke="url(#specterGrad)" stroke-width="4"/>
							<line x1="35" y1="55" x2="20" y2="70" stroke="url(#specterGrad)" stroke-width="3"/>
							<line x1="65" y1="55" x2="80" y2="70" stroke="url(#specterGrad)" stroke-width="3"/>
							<circle cx="50" cy="40" r="8" fill="url(#specterGrad)" opacity="0.6"><animate attributeName="opacity" values="0.6;0.3;0.6" dur="1.5s" repeatCount="indefinite"/></circle>
						</svg>
					</div>
					<div class="title-text"><h1><span class="title-specter">SPECTER</span></h1><span class="page-subtitle">OBJECT SEARCH</span></div>
				</div>
				{#if status?.loaded}
					<div class="status-badge loaded"><span class="status-dot"></span><span>{status.hostname} | {status.object_count} objects | {status.rule_count} rules</span></div>
				{:else}
					<div class="status-badge not-loaded"><span>!</span><span>Load config from Phantom first</span></div>
				{/if}
			</div>
			<div class="header-border"></div>
		</header>

		{#if error}<div class="alert alert-error" transition:slide><span>!</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>x</button></div>{/if}

		<div class="tabs">
			<button class="tab" class:active={activeTab === 'search'} on:click={() => activeTab = 'search'}><span class="tab-icon">@</span> SEARCH</button>
			<button class="tab" class:active={activeTab === 'impact'} on:click={() => activeTab = 'impact'}><span class="tab-icon">!</span> IMPACT ANALYSIS</button>
			<button class="tab" class:active={activeTab === 'unused'} on:click={() => activeTab = 'unused'}><span class="tab-icon">X</span> UNUSED OBJECTS</button>
		</div>

		{#if activeTab === 'search'}
			<div class="content-section">
				<div class="card">
					<div class="section-header cyan"><span class="section-icon">@</span><h2>SEARCH OBJECTS & RULES</h2></div>
					<div class="search-type-grid">
						{#each [['object', 'OBJ', 'Object'], ['ip', 'IP', 'IP'], ['network', 'NET', 'Network'], ['fqdn', 'DNS', 'FQDN'], ['port', 'PRT', 'Port'], ['zone', 'ZN', 'Zone'], ['free', 'TXT', 'Free']] as [val, icon, label], i}
							<label class="search-type-btn" class:active={searchType === val} style="--type-index: {i}">
								<input type="radio" bind:group={searchType} value={val} />
								<span class="type-icon">{icon}</span>
								<span>{label}</span>
							</label>
						{/each}
					</div>
					<div class="search-form">
						{#if searchType === 'port'}
							<div class="form-row">
								<div class="form-group"><label>PROTOCOL</label><div class="input-wrapper"><select bind:value={searchProtocol}><option value="tcp">TCP</option><option value="udp">UDP</option></select><div class="input-glow"></div></div></div>
								<div class="form-group"><label>PORT</label><div class="input-wrapper"><input type="number" bind:value={searchPort} min="1" max="65535" placeholder="443" /><div class="input-glow"></div></div></div>
							</div>
						{:else}
							<div class="form-group">
								<label>{searchType === 'ip' ? 'IP ADDRESS' : searchType === 'network' ? 'NETWORK (CIDR)' : searchType === 'fqdn' ? 'FQDN' : searchType === 'object' ? 'OBJECT NAME' : searchType === 'zone' ? 'ZONE NAME' : 'SEARCH QUERY'}</label>
								<div class="input-wrapper search-input">
									<span class="search-icon">></span>
									<input type="text" bind:value={searchQuery} placeholder={searchType === 'ip' ? '10.0.0.1' : searchType === 'network' ? '10.0.0.0/24' : searchType === 'fqdn' ? 'example.com' : searchType === 'zone' ? 'Trust' : 'Search...'} on:keypress={(e) => e.key === 'Enter' && performSearch()} />
									<div class="input-glow"></div>
								</div>
							</div>
						{/if}
						<div class="search-options">
							{#if searchType === 'object' || searchType === 'fqdn' || searchType === 'free'}
								<label class="checkbox"><input type="checkbox" bind:checked={partialMatch} /><span>Partial match</span></label>
							{/if}
							{#if searchType === 'object'}
								<label class="checkbox"><input type="checkbox" bind:checked={recursive} /><span>Search groups</span></label>
							{/if}
							<label class="checkbox"><input type="checkbox" bind:checked={includeDisabled} /><span>Include disabled</span></label>
						</div>
						<button class="btn btn-primary" on:click={performSearch} disabled={loading}>{#if loading}<span class="spinner"></span>{/if} SEARCH</button>
					</div>
				</div>

				{#if searchResult}
					<div class="results-section" transition:slide>
						<div class="results-header">
							<h3>{searchResult.summary.total_references} References Found <span class="search-time">({searchResult.search_time_ms}ms)</span></h3>
							<div class="results-summary">
								<span class="summary-item active">{searchResult.summary.active_references} Active</span>
								<span class="summary-item disabled">{searchResult.summary.disabled_references} Disabled</span>
							</div>
						</div>
						{#if searchResult.direct_matches.length > 0}
							<div class="card matches-card">
								<h4>Direct Matches ({searchResult.direct_matches.length})</h4>
								<div class="matches-list">
									{#each searchResult.direct_matches as match, i}
										<div class="match-item" style="--match-index: {i}">
											<span class="match-type">{match.object_type}</span>
											<span class="match-name">{match.name}</span>
											<span class="match-value">{match.value}</span>
										</div>
									{/each}
								</div>
							</div>
						{/if}
						{#if searchResult.references.length > 0}
							<div class="card references-card">
								<h4>References</h4>
								<div class="references-list">
									{#each searchResult.references as ref, i}
										<div class="reference-item" class:disabled={ref.disabled} style="--ref-index: {i}">
											<div class="ref-header">
												<span class="ref-icon">{getReferenceTypeIcon(ref.reference_type)}</span>
												<span class="ref-type">{ref.reference_type}</span>
												<span class="ref-name">{ref.name}</span>
												{#if ref.disabled}<span class="ref-badge disabled">Disabled</span>{/if}
											</div>
											<div class="ref-details">
												<span>Field: {ref.field}</span>
												<span>Value: {ref.matched_value}</span>
												{#if ref.context.action}<span>Action: {ref.context.action}</span>{/if}
											</div>
										</div>
									{/each}
								</div>
							</div>
						{:else if searchResult.direct_matches.length === 0}
							<div class="empty-results"><span class="empty-icon">?</span><p>No results found</p></div>
						{/if}
					</div>
				{/if}
			</div>
		{/if}

		{#if activeTab === 'impact'}
			<div class="content-section">
				<div class="card">
					<div class="section-header amber"><span class="section-icon">!</span><h2>IMPACT ANALYSIS</h2></div>
					<p class="section-desc">Analyze the impact of deleting an object. Find all references and get recommendations.</p>
					<div class="form-group">
						<label>OBJECT NAME</label>
						<div class="input-wrapper">
							<input type="text" bind:value={impactObjectName} placeholder="Enter object name to analyze" on:keypress={(e) => e.key === 'Enter' && analyzeImpact()} />
							<div class="input-glow amber"></div>
						</div>
					</div>
					<button class="btn btn-amber" on:click={analyzeImpact} disabled={loading}>{#if loading}<span class="spinner"></span>{/if} ANALYZE IMPACT</button>
				</div>
				{#if impactResult}
					<div class="card impact-result {getSeverityClass(impactResult.severity)}" transition:slide>
						<div class="impact-header">
							<h3>{impactResult.object_name}</h3>
							<span class="impact-type">{impactResult.object_type}</span>
						</div>
						<div class="impact-verdict">
							{#if impactResult.safe_to_delete}
								<span class="verdict-icon safe">OK</span>
								<span class="verdict-text">Safe to Delete</span>
							{:else}
								<span class="verdict-icon unsafe">X</span>
								<span class="verdict-text">Cannot Delete</span>
							{/if}
							<span class="severity-badge {getSeverityClass(impactResult.severity)}">{impactResult.severity} Impact</span>
						</div>
						{#if impactResult.blocking_references.length > 0}
							<div class="impact-section blocking">
								<h4>Blocking References ({impactResult.blocking_references.length})</h4>
								<div class="refs-compact">
									{#each impactResult.blocking_references as ref, i}
										<div class="ref-mini" style="--ref-index: {i}">
											<span class="ref-type">{ref.reference_type}</span>
											<span class="ref-name">{ref.name}</span>
										</div>
									{/each}
								</div>
							</div>
						{/if}
						{#if impactResult.warning_references.length > 0}
							<div class="impact-section warning">
								<h4>Warning References ({impactResult.warning_references.length})</h4>
								<div class="refs-compact">
									{#each impactResult.warning_references as ref, i}
										<div class="ref-mini" style="--ref-index: {i}">
											<span class="ref-type">{ref.reference_type}</span>
											<span class="ref-name">{ref.name}</span>
										</div>
									{/each}
								</div>
							</div>
						{/if}
						<div class="recommendations">
							<h4>Recommendations</h4>
							<ul>{#each impactResult.recommendations as rec}<li>{rec}</li>{/each}</ul>
						</div>
					</div>
				{/if}
			</div>
		{/if}

		{#if activeTab === 'unused'}
			<div class="content-section">
				<div class="card">
					<div class="section-header purple"><span class="section-icon">X</span><h2>UNUSED OBJECTS</h2></div>
					<p class="section-desc">Find objects not referenced by any rules or groups. These can be safely removed.</p>
					<button class="btn btn-purple" on:click={findUnused} disabled={loading}>{#if loading}<span class="spinner"></span>{/if} FIND UNUSED</button>
				</div>
				{#if unusedReport && showUnused}
					<div class="card unused-result" transition:slide>
						<div class="unused-header">
							<h3>Unused Objects Report</h3>
							<span class="unused-total">{unusedReport.total_unused} total unused</span>
						</div>
						{#if unusedReport.unused_addresses.length > 0}
							<div class="unused-section">
								<h4>Unused Addresses ({unusedReport.unused_addresses.length})</h4>
								<div class="unused-list">{#each unusedReport.unused_addresses as obj, i}<div class="unused-item" style="--item-index: {i}">{obj.name}</div>{/each}</div>
							</div>
						{/if}
						{#if unusedReport.unused_address_groups.length > 0}
							<div class="unused-section">
								<h4>Unused Address Groups ({unusedReport.unused_address_groups.length})</h4>
								<div class="unused-list">{#each unusedReport.unused_address_groups as obj, i}<div class="unused-item" style="--item-index: {i}">{obj.name}</div>{/each}</div>
							</div>
						{/if}
						{#if unusedReport.unused_services.length > 0}
							<div class="unused-section">
								<h4>Unused Services ({unusedReport.unused_services.length})</h4>
								<div class="unused-list">{#each unusedReport.unused_services as obj, i}<div class="unused-item" style="--item-index: {i}">{obj.name}</div>{/each}</div>
							</div>
						{/if}
						{#if unusedReport.unused_service_groups.length > 0}
							<div class="unused-section">
								<h4>Unused Service Groups ({unusedReport.unused_service_groups.length})</h4>
								<div class="unused-list">{#each unusedReport.unused_service_groups as obj, i}<div class="unused-item" style="--item-index: {i}">{obj.name}</div>{/each}</div>
							</div>
						{/if}
						{#if unusedReport.total_unused === 0}
							<div class="empty-results"><span class="empty-icon">OK</span><p>No unused objects found!</p></div>
						{/if}
					</div>
				{/if}
			</div>
		{/if}
	{/if}
</div>

<style>
	.page { min-height: 100vh; position: relative; font-family: 'Inter', 'Segoe UI', system-ui, sans-serif; background: #030308; color: #e0e0e0; overflow-x: hidden; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 212, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(153, 69, 255, 0.02) 100%); background-size: 50px 50px; }
	.spectral-waves { position: absolute; top: 20%; left: 10%; width: 200px; height: 200px; }
	.spectral-wave { position: absolute; top: 50%; left: 50%; border-radius: 50%; border: 1px solid; transform: translate(-50%, -50%); animation: spectralExpand 3s ease-out infinite; animation-delay: calc(var(--wave-index) * 0.5s); }
	.spectral-wave:nth-child(odd) { border-color: rgba(0, 212, 255, 0.3); }
	.spectral-wave:nth-child(even) { border-color: rgba(153, 69, 255, 0.3); }
	@keyframes spectralExpand { 0% { width: 20px; height: 20px; opacity: 0.8; } 100% { width: 200px; height: 200px; opacity: 0; } }
	.search-pulse { position: absolute; top: 50%; right: 15%; width: 150px; height: 150px; border: 2px solid rgba(255, 204, 0, 0.2); border-radius: 50%; animation: searchPulse 2s ease-in-out infinite; }
	@keyframes searchPulse { 0%, 100% { transform: scale(1); opacity: 0.5; } 50% { transform: scale(1.2); opacity: 0.2; } }
	.orbs { position: absolute; inset: 0; }
	.orb { position: absolute; border-radius: 50%; filter: blur(100px); }
	.orb-cyan { width: 350px; height: 350px; top: -100px; left: -100px; background: radial-gradient(circle, rgba(0, 212, 255, 0.15) 0%, transparent 70%); }
	.orb-purple { width: 300px; height: 300px; bottom: -100px; right: -100px; background: radial-gradient(circle, rgba(153, 69, 255, 0.15) 0%, transparent 70%); }
	.orb-amber { width: 250px; height: 250px; top: 40%; left: 60%; background: radial-gradient(circle, rgba(255, 204, 0, 0.1) 0%, transparent 70%); }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00d4ff, #9945ff, #ffcc00, transparent); box-shadow: 0 0 20px rgba(0, 212, 255, 0.5); }
	.header-content { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1.5rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 212, 255, 0.3), rgba(153, 69, 255, 0.3), transparent); }
	.back-link { padding: 0.4rem 0.8rem; background: rgba(0, 212, 255, 0.05); border: 1px solid rgba(0, 212, 255, 0.2); border-radius: 6px; color: #00d4ff; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 212, 255, 0.15); border-color: #00d4ff; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.specter-icon { width: 40px; height: 40px; animation: specterFloat 3s ease-in-out infinite; }
	@keyframes specterFloat { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(-5px); } }
	.specter-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 8px rgba(0, 212, 255, 0.5)); }
	h1 { font-size: 1.3rem; font-weight: 900; letter-spacing: 2px; margin: 0; }
	.title-specter { background: linear-gradient(135deg, #9945ff, #7733cc); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.status-badge { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; border-radius: 8px; font-size: 0.65rem; }
	.status-badge.loaded { background: rgba(0, 255, 136, 0.1); color: #00ff88; }
	.status-badge.loaded .status-dot { width: 6px; height: 6px; background: #00ff88; border-radius: 50%; box-shadow: 0 0 8px #00ff88; animation: pulseDot 2s ease-in-out infinite; }
	@keyframes pulseDot { 0%, 100% { box-shadow: 0 0 8px #00ff88; } 50% { box-shadow: 0 0 15px #00ff88; } }
	.status-badge.not-loaded { background: rgba(255, 170, 0, 0.1); color: #ffaa00; }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 0 1.5rem 1rem; border-radius: 8px; font-size: 0.8rem; position: relative; z-index: 10; }
	.alert-error { background: rgba(255, 68, 68, 0.1); border: 1px solid rgba(255, 68, 68, 0.3); color: #ff6b6b; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.tabs { display: flex; gap: 0.5rem; padding: 0 1.5rem; margin-bottom: 1rem; position: relative; z-index: 10; }
	.tab { display: flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px 8px 0 0; color: #666; font-size: 0.7rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.tab:hover { background: rgba(0, 212, 255, 0.05); color: #888; }
	.tab.active { background: rgba(0, 212, 255, 0.1); border-color: rgba(0, 212, 255, 0.3); border-bottom-color: transparent; color: #00d4ff; }
	.tab-icon { font-size: 0.9rem; }

	.content-section { padding: 0 1.5rem 1.5rem; position: relative; z-index: 10; }
	.card { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.25rem; margin-bottom: 1rem; backdrop-filter: blur(10px); }
	.section-header { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 1rem; padding-bottom: 0.75rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.section-header.cyan { border-bottom-color: rgba(0, 212, 255, 0.2); }
	.section-header.cyan h2 { color: #00d4ff; }
	.section-header.amber { border-bottom-color: rgba(255, 204, 0, 0.2); }
	.section-header.amber h2 { color: #ffcc00; }
	.section-header.purple { border-bottom-color: rgba(153, 69, 255, 0.2); }
	.section-header.purple h2 { color: #9945ff; }
	.section-header h2 { margin: 0; font-size: 0.65rem; font-weight: 700; letter-spacing: 2px; }
	.section-icon { font-size: 1rem; }
	.section-desc { font-size: 0.75rem; color: #666; margin: 0 0 1rem; }

	.search-type-grid { display: flex; flex-wrap: wrap; gap: 0.5rem; margin-bottom: 1rem; }
	.search-type-btn { display: flex; align-items: center; gap: 0.4rem; padding: 0.5rem 0.8rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #888; font-size: 0.65rem; font-weight: 600; cursor: pointer; transition: all 0.2s ease; animation: typeAppear 0.3s ease-out forwards; animation-delay: calc(var(--type-index) * 0.03s); opacity: 0; }
	@keyframes typeAppear { from { opacity: 0; transform: scale(0.9); } to { opacity: 1; transform: scale(1); } }
	.search-type-btn:hover { border-color: rgba(0, 212, 255, 0.3); color: #00d4ff; }
	.search-type-btn.active { background: rgba(0, 212, 255, 0.15); border-color: #00d4ff; color: #00d4ff; }
	.search-type-btn input { display: none; }
	.type-icon { font-size: 0.7rem; font-weight: 900; }

	.search-form { display: flex; flex-direction: column; gap: 0.75rem; }
	.form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }
	.form-group label { display: block; margin-bottom: 0.4rem; font-size: 0.55rem; font-weight: 600; letter-spacing: 1px; color: #666; }
	.input-wrapper { position: relative; }
	.input-wrapper input, .input-wrapper select { width: 100%; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #e0e0e0; font-family: 'JetBrains Mono', monospace; font-size: 0.8rem; outline: none; transition: all 0.3s ease; }
	.input-wrapper input::placeholder { color: #444; }
	.input-wrapper input:focus, .input-wrapper select:focus { border-color: #00d4ff; }
	.search-input input { padding-left: 2rem; }
	.search-icon { position: absolute; left: 0.6rem; top: 50%; transform: translateY(-50%); font-size: 0.9rem; z-index: 2; color: #666; }
	.input-glow { position: absolute; inset: 0; border-radius: 6px; pointer-events: none; opacity: 0; transition: opacity 0.3s ease; background: linear-gradient(135deg, rgba(0, 212, 255, 0.1), transparent); }
	.input-glow.amber { background: linear-gradient(135deg, rgba(255, 204, 0, 0.1), transparent); }
	.input-wrapper input:focus + .input-glow, .input-wrapper select:focus + .input-glow { opacity: 1; }
	.search-options { display: flex; flex-wrap: wrap; gap: 1rem; }
	.checkbox { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; font-size: 0.7rem; color: #888; }
	.checkbox:hover { color: #e0e0e0; }
	.checkbox input { width: 14px; height: 14px; accent-color: #00d4ff; }

	.btn { display: inline-flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; border: none; border-radius: 8px; font-family: inherit; font-size: 0.65rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.btn-primary { background: linear-gradient(135deg, #00d4ff, #0099cc); color: #000; }
	.btn-amber { background: linear-gradient(135deg, #ffcc00, #ff9900); color: #000; }
	.btn-purple { background: linear-gradient(135deg, #9945ff, #7733cc); color: #fff; }
	.btn:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 8px 25px rgba(0, 212, 255, 0.3); }
	.btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.spinner { width: 14px; height: 14px; border: 2px solid rgba(0, 0, 0, 0.2); border-top-color: currentColor; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.results-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; }
	.results-header h3 { margin: 0; font-size: 0.9rem; color: #e0e0e0; }
	.search-time { font-size: 0.65rem; color: #666; font-weight: normal; }
	.results-summary { display: flex; gap: 0.5rem; }
	.summary-item { padding: 0.2rem 0.5rem; border-radius: 4px; font-size: 0.65rem; }
	.summary-item.active { background: rgba(0, 255, 136, 0.1); color: #00ff88; }
	.summary-item.disabled { background: rgba(255, 255, 255, 0.05); color: #666; }

	.matches-card h4, .references-card h4 { margin: 0 0 0.75rem; font-size: 0.75rem; color: #888; }
	.match-item { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.3); border-radius: 6px; margin-bottom: 0.5rem; animation: matchAppear 0.2s ease-out forwards; animation-delay: calc(var(--match-index) * 0.03s); opacity: 0; }
	@keyframes matchAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.match-type { padding: 0.15rem 0.4rem; background: #00d4ff; color: #000; border-radius: 4px; font-size: 0.55rem; font-weight: 700; }
	.match-name { font-weight: 600; color: #e0e0e0; font-size: 0.75rem; }
	.match-value { color: #666; font-family: 'JetBrains Mono', monospace; font-size: 0.7rem; }

	.reference-item { padding: 0.75rem; background: rgba(0, 0, 0, 0.3); border-radius: 6px; margin-bottom: 0.5rem; border-left: 3px solid #00d4ff; animation: refAppear 0.2s ease-out forwards; animation-delay: calc(var(--ref-index) * 0.03s); opacity: 0; }
	@keyframes refAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.reference-item.disabled { border-left-color: #444; opacity: 0.6; }
	.ref-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.4rem; font-size: 0.75rem; }
	.ref-icon { font-size: 0.6rem; font-weight: 900; background: rgba(0, 212, 255, 0.15); padding: 0.2rem 0.4rem; border-radius: 4px; color: #00d4ff; }
	.ref-type { padding: 0.1rem 0.4rem; background: rgba(0, 212, 255, 0.1); color: #00d4ff; border-radius: 4px; font-size: 0.55rem; }
	.ref-name { font-weight: 600; color: #e0e0e0; }
	.ref-badge.disabled { padding: 0.1rem 0.4rem; background: rgba(255, 255, 255, 0.05); color: #666; border-radius: 4px; font-size: 0.5rem; }
	.ref-details { display: flex; flex-wrap: wrap; gap: 1rem; font-size: 0.65rem; color: #666; font-family: 'JetBrains Mono', monospace; }

	.empty-results { text-align: center; padding: 2rem; color: #555; }
	.empty-icon { font-size: 2rem; font-weight: 900; opacity: 0.3; display: block; margin-bottom: 0.5rem; }

	.impact-result { border-left: 3px solid; }
	.impact-result.severity-critical { border-left-color: #ff4466; }
	.impact-result.severity-high { border-left-color: #ff8800; }
	.impact-result.severity-medium { border-left-color: #ffcc00; }
	.impact-result.severity-low { border-left-color: #00d4ff; }
	.impact-result.severity-none { border-left-color: #00ff88; }
	.impact-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; }
	.impact-header h3 { margin: 0; font-size: 1rem; color: #e0e0e0; }
	.impact-type { padding: 0.2rem 0.5rem; background: rgba(255, 255, 255, 0.05); border-radius: 4px; font-size: 0.65rem; color: #888; }
	.impact-verdict { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); border-radius: 8px; margin-bottom: 1rem; }
	.verdict-icon { font-size: 1rem; font-weight: 900; }
	.verdict-icon.safe { color: #00ff88; }
	.verdict-icon.unsafe { color: #ff4466; }
	.verdict-text { font-size: 0.9rem; font-weight: 700; color: #e0e0e0; }
	.severity-badge { margin-left: auto; padding: 0.3rem 0.6rem; border-radius: 6px; font-size: 0.65rem; font-weight: 700; }
	.severity-badge.severity-none { background: rgba(0, 255, 136, 0.1); color: #00ff88; }
	.severity-badge.severity-low { background: rgba(0, 212, 255, 0.1); color: #00d4ff; }
	.severity-badge.severity-medium { background: rgba(255, 204, 0, 0.1); color: #ffcc00; }
	.severity-badge.severity-high { background: rgba(255, 136, 0, 0.1); color: #ff8800; }
	.severity-badge.severity-critical { background: rgba(255, 68, 68, 0.1); color: #ff4466; }
	.impact-section { margin-bottom: 1rem; }
	.impact-section h4 { margin: 0 0 0.5rem; font-size: 0.7rem; }
	.impact-section.blocking h4 { color: #ff4466; }
	.impact-section.warning h4 { color: #ffcc00; }
	.refs-compact { max-height: 150px; overflow-y: auto; display: flex; flex-direction: column; gap: 0.4rem; }
	.ref-mini { display: flex; gap: 0.5rem; padding: 0.4rem 0.6rem; background: rgba(0, 0, 0, 0.3); border-radius: 4px; font-size: 0.7rem; animation: refAppear 0.2s ease-out forwards; animation-delay: calc(var(--ref-index) * 0.02s); opacity: 0; }
	.recommendations { margin-top: 1rem; }
	.recommendations h4 { margin: 0 0 0.5rem; font-size: 0.7rem; color: #00d4ff; }
	.recommendations ul { margin: 0; padding-left: 1.25rem; }
	.recommendations li { margin-bottom: 0.3rem; font-size: 0.75rem; color: #888; }

	.unused-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; }
	.unused-header h3 { margin: 0; font-size: 0.9rem; color: #e0e0e0; }
	.unused-total { padding: 0.3rem 0.6rem; background: rgba(153, 69, 255, 0.1); color: #9945ff; border-radius: 6px; font-size: 0.7rem; font-weight: 700; }
	.unused-section { margin-bottom: 1rem; }
	.unused-section h4 { margin: 0 0 0.5rem; font-size: 0.7rem; color: #888; }
	.unused-list { display: flex; flex-wrap: wrap; gap: 0.4rem; }
	.unused-item { padding: 0.3rem 0.6rem; background: rgba(0, 0, 0, 0.3); border-radius: 4px; font-size: 0.7rem; color: #e0e0e0; animation: itemAppear 0.2s ease-out forwards; animation-delay: calc(var(--item-index) * 0.02s); opacity: 0; }
	@keyframes itemAppear { from { opacity: 0; transform: scale(0.9); } to { opacity: 1; transform: scale(1); } }

	@media (max-width: 768px) { .header-content { flex-wrap: wrap; } .tabs { flex-wrap: wrap; } .form-row { grid-template-columns: 1fr; } .search-options { flex-direction: column; } }
</style>
