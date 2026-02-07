<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { browser } from '$app/environment';
	import { api, type TopoTopology, type TopoTopologySummary, type TopoNode, type TopoLink, type TopoNodeType, type TopoRack, type TopoExportFormat } from '$lib/api/ghostsuite';

	let d3Select: typeof import('d3-selection') | null = null;
	let d3Zoom: typeof import('d3-zoom') | null = null;
	let d3Force: typeof import('d3-force') | null = null;
	let d3Drag: typeof import('d3-drag') | null = null;

	let mounted = false;
	let error: string | null = null;
	let activeTab: 'topology' | 'catalyst' | 'racks' | 'saved' = 'topology';

	let topology: TopoTopology | null = null;
	let selectedNode: TopoNode | null = null;
	let selectedLink: TopoLink | null = null;
	let highlightedPath: string[] = [];
	let showLabels = true;
	let showInterfaces = false;

	let savedTopologies: TopoTopologySummary[] = [];
	let isLoadingSaved = false;

	let racks: TopoRack[] = [];
	let selectedRack: TopoRack | null = null;
	let rackSvg = '';

	let exportFormat: TopoExportFormat = 'Json';
	let searchQuery = '';
	let searchResults: TopoNode[] = [];
	let pathFromNode = '';
	let pathToNode = '';

	let svgContainer: SVGSVGElement;
	let simulation: any = null;
	let d3Loaded = false;

	let catalystUrl = '';
	let catalystUsername = '';
	let catalystPassword = '';
	let catalystVerifySsl = false;
	let catalystConnected = false;
	let catalystTesting = false;
	let catalystError: string | null = null;

	const tabIcons: Record<string, string> = { topology: '🌐', catalyst: '🔗', racks: '🗄️', saved: '💾' };

	onMount(async () => {
		mounted = true;
		try {
			if (browser) {
				[d3Select, d3Zoom, d3Force, d3Drag] = await Promise.all([import('d3-selection'), import('d3-zoom'), import('d3-force'), import('d3-drag')]);
				d3Loaded = true;
			}
			const existingTopology = await api.ghosttopo.getTopology();
			if (existingTopology) topology = existingTopology;
			await loadSavedTopologies();
			await loadCatalystSettings();
			if (topology && topology.nodes.length > 0) setTimeout(() => renderTopology(), 100);
		} catch (e) { console.error('Failed to initialize GhostTopo:', e); }
	});

	onDestroy(() => { if (simulation) simulation.stop(); });

	async function loadSavedTopologies() { isLoadingSaved = true; try { savedTopologies = await api.ghosttopo.listTopologies(); } catch (e) { console.error(e); } isLoadingSaved = false; }
	async function loadTopology(id: string) { try { topology = await api.ghosttopo.loadTopology(id); activeTab = 'topology'; if (topology.nodes.length > 0) setTimeout(() => renderTopology(), 100); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	async function saveTopology() { try { const name = prompt('Enter topology name:', topology?.name || 'Network Topology'); if (name) { await api.ghosttopo.saveTopology(name); await loadSavedTopologies(); } } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	async function deleteTopology(id: string) { if (confirm('Delete this topology?')) { try { await api.ghosttopo.deleteTopology(id); await loadSavedTopologies(); } catch (e) { error = e instanceof Error ? e.message : String(e); } } }
	async function newTopology() { const name = prompt('Enter topology name:', 'New Topology'); if (name) { try { topology = await api.ghosttopo.newTopology(name); renderTopology(); } catch (e) { error = e instanceof Error ? e.message : String(e); } } }

	function renderTopology() {
		if (!svgContainer || !topology || !d3Loaded || !d3Select || !d3Zoom || !d3Force || !d3Drag) return;
		d3Select.select(svgContainer).selectAll('*').remove();
		const width = svgContainer.clientWidth || 1200;
		const height = svgContainer.clientHeight || 700;
		const svg = d3Select.select(svgContainer).attr('width', width).attr('height', height);
		const g = svg.append('g');
		const zoomBehavior = d3Zoom.zoom<SVGSVGElement, unknown>().scaleExtent([0.1, 4]).on('zoom', (event) => { g.attr('transform', event.transform); });
		svg.call(zoomBehavior as any);

		const nodes = topology.nodes.map((n) => ({ ...n, x: n.position?.x || width / 2 + Math.random() * 200 - 100, y: n.position?.y || height / 2 + Math.random() * 200 - 100 }));
		const nodeMap = new Map(nodes.map((n) => [n.id, n]));
		const links = topology.links.map((l) => ({ ...l, source: nodeMap.get(l.source_node) || nodes[0], target: nodeMap.get(l.target_node) || nodes[0] })).filter((l) => l.source && l.target);

		simulation = d3Force.forceSimulation(nodes as any).force('link', d3Force.forceLink(links as any).id((d: any) => d.id).distance(150)).force('charge', d3Force.forceManyBody().strength(-400)).force('center', d3Force.forceCenter(width / 2, height / 2)).force('collision', d3Force.forceCollide().radius(50));

		const link = g.append('g').attr('class', 'links').selectAll('line').data(links).enter().append('line').attr('stroke', (d: any) => getLinkColor(d.status)).attr('stroke-width', (d: any) => highlightedPath.includes(d.source_node) && highlightedPath.includes(d.target_node) ? 4 : 2).attr('stroke-opacity', 0.7).attr('filter', (d: any) => highlightedPath.includes(d.source_node) && highlightedPath.includes(d.target_node) ? 'url(#linkGlow)' : 'none').on('click', (event, d: any) => { selectedLink = d; selectedNode = null; });

		const defs = svg.append('defs');
		const linkGlow = defs.append('filter').attr('id', 'linkGlow').attr('x', '-50%').attr('y', '-50%').attr('width', '200%').attr('height', '200%');
		linkGlow.append('feGaussianBlur').attr('stdDeviation', '3').attr('result', 'coloredBlur');
		const feMerge = linkGlow.append('feMerge');
		feMerge.append('feMergeNode').attr('in', 'coloredBlur');
		feMerge.append('feMergeNode').attr('in', 'SourceGraphic');

		const node = g.append('g').attr('class', 'nodes').selectAll('g').data(nodes).enter().append('g').attr('cursor', 'pointer').on('click', (event, d) => { selectedNode = d; selectedLink = null; }).call(d3Drag.drag<any, any>().on('start', dragstarted).on('drag', dragged).on('end', dragended));

		node.append('circle').attr('r', 28).attr('fill', (d) => d.color || getNodeColor(d.node_type)).attr('stroke', (d) => highlightedPath.includes(d.id) ? '#00ffff' : 'rgba(255,255,255,0.3)').attr('stroke-width', (d) => highlightedPath.includes(d.id) ? 4 : 2).attr('filter', (d) => highlightedPath.includes(d.id) ? 'url(#nodeGlow)' : 'none');
		node.append('text').attr('text-anchor', 'middle').attr('dy', '0.35em').attr('fill', '#fff').attr('font-size', '12px').attr('font-family', 'Share Tech Mono, monospace').attr('font-weight', '700').text((d) => getNodeIcon(d.node_type));
		if (showLabels) { node.append('text').attr('text-anchor', 'middle').attr('dy', 45).attr('fill', '#aaa').attr('font-size', '10px').attr('font-family', 'Share Tech Mono, monospace').text((d) => d.name.length > 15 ? d.name.substring(0, 12) + '...' : d.name); }

		const nodeGlow = defs.append('filter').attr('id', 'nodeGlow').attr('x', '-50%').attr('y', '-50%').attr('width', '200%').attr('height', '200%');
		nodeGlow.append('feGaussianBlur').attr('stdDeviation', '4').attr('result', 'coloredBlur');
		const feMerge2 = nodeGlow.append('feMerge');
		feMerge2.append('feMergeNode').attr('in', 'coloredBlur');
		feMerge2.append('feMergeNode').attr('in', 'SourceGraphic');

		simulation.on('tick', () => { link.attr('x1', (d: any) => d.source.x).attr('y1', (d: any) => d.source.y).attr('x2', (d: any) => d.target.x).attr('y2', (d: any) => d.target.y); node.attr('transform', (d: any) => `translate(${d.x},${d.y})`); });

		function dragstarted(event: any) { if (!event.active) simulation?.alphaTarget(0.3).restart(); event.subject.fx = event.subject.x; event.subject.fy = event.subject.y; }
		function dragged(event: any) { event.subject.fx = event.x; event.subject.fy = event.y; }
		function dragended(event: any) { if (!event.active) simulation?.alphaTarget(0); event.subject.fx = null; event.subject.fy = null; if (topology) api.ghosttopo.updateNodePosition(event.subject.id, event.x, event.y); }
	}

	function getNodeColor(type: TopoNodeType): string {
		const colors: Record<string, string> = { Router: '#00aaff', Switch: '#00ff88', Firewall: '#ff4466', WirelessController: '#aa66ff', AccessPoint: '#ff66aa', Server: '#6666ff', Workstation: '#666688', Printer: '#ffaa00', Phone: '#00ffff', Camera: '#ff00ff', IoTDevice: '#00ffaa', LoadBalancer: '#ff6600', WanOptimizer: '#aaff00', Unknown: '#555555' };
		return colors[type] || '#555555';
	}
	function getLinkColor(status?: string): string { if (status === 'Active') return '#00ff88'; if (status === 'Inactive') return '#ff4466'; if (status === 'Degraded') return '#ffaa00'; return '#334455'; }
	function getNodeIcon(type: TopoNodeType): string { const icons: Record<string, string> = { Router: 'R', Switch: 'S', Firewall: 'FW', Server: 'SV', Workstation: 'PC', AccessPoint: 'AP', WirelessController: 'WC', Printer: 'PR', Camera: 'CA', Phone: 'PH', IoTDevice: 'IoT', LoadBalancer: 'LB', WanOptimizer: 'WO', Unknown: '?' }; return icons[type] || '?'; }

	async function findPath() { if (!pathFromNode || !pathToNode) { error = 'Select both source and destination nodes'; return; } try { highlightedPath = await api.ghosttopo.findPath(pathFromNode, pathToNode); renderTopology(); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	function clearPath() { highlightedPath = []; pathFromNode = ''; pathToNode = ''; renderTopology(); }
	async function searchNodes() { if (!searchQuery) return; try { searchResults = await api.ghosttopo.searchNodes(searchQuery); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	function focusNode(node: TopoNode) { selectedNode = node; }

	async function exportTopology() { try { const data = await api.ghosttopo.exportTopologyString({ format: exportFormat, include_labels: showLabels, include_interfaces: showInterfaces, include_vlans: true, include_ip_addresses: true, width: 1920, height: 1080 }); const mimeType = exportFormat === 'Json' ? 'application/json' : exportFormat === 'Csv' ? 'text/csv' : exportFormat === 'Svg' ? 'image/svg+xml' : 'application/xml'; const blob = new Blob([data], { type: mimeType }); const url = URL.createObjectURL(blob); const a = document.createElement('a'); a.href = url; a.download = `topology.${exportFormat.toLowerCase()}`; a.click(); URL.revokeObjectURL(url); } catch (e) { error = e instanceof Error ? e.message : String(e); } }

	async function loadCatalystSettings() { try { const settings = await api.ghosttopo.getCatalystSettings(); catalystUrl = settings.api_url || ''; catalystUsername = settings.username || ''; catalystVerifySsl = settings.verify_ssl || false; } catch (e) { console.error(e); } }
	async function saveCatalystSettings() { try { await api.ghosttopo.saveCatalystSettings({ url: catalystUrl, username: catalystUsername, password: catalystPassword, verify_ssl: catalystVerifySsl }); catalystPassword = ''; catalystError = null; } catch (e) { catalystError = e instanceof Error ? e.message : String(e); } }
	async function testCatalystConnection() { catalystTesting = true; catalystError = null; try { const status = await api.ghosttopo.testCatalystConnection(); catalystConnected = status.connected; if (!status.connected && status.error) catalystError = status.error; } catch (e) { catalystError = e instanceof Error ? e.message : String(e); catalystConnected = false; } catalystTesting = false; }
	async function loadCatalystTopology() { try { topology = await api.ghosttopo.getCatalystTopology(); activeTab = 'topology'; if (topology && topology.nodes.length > 0) setTimeout(() => renderTopology(), 100); } catch (e) { error = e instanceof Error ? e.message : String(e); } }

	async function loadRacks() { try { racks = await api.ghosttopo.listRacks(); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	async function generateRacks() { try { racks = await api.ghosttopo.generateRacks(); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	async function viewRack(rack: TopoRack) { selectedRack = rack; try { rackSvg = await api.ghosttopo.getRackSvg(rack); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
</script>

<svelte:head><title>GhostTopo - Network Topology</title></svelte:head>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="network-lines">{#each Array(8) as _, i}<div class="net-line" style="--line-index: {i}"></div>{/each}</div>
		<div class="pulse-nodes">{#each Array(15) as _, i}<div class="pulse-node" style="--node-index: {i}"></div>{/each}</div>
	</div>

	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
			<div class="title-group">
				<div class="topo-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs><linearGradient id="topoGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="2s" repeatCount="indefinite"/></stop><stop offset="100%" style="stop-color:#00ff88"><animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="2s" repeatCount="indefinite"/></stop></linearGradient></defs>
						<circle cx="50" cy="30" r="10" fill="url(#topoGrad)"/><circle cx="25" cy="60" r="8" fill="url(#topoGrad)" opacity="0.8"/><circle cx="75" cy="60" r="8" fill="url(#topoGrad)" opacity="0.8"/><circle cx="50" cy="80" r="6" fill="url(#topoGrad)" opacity="0.6"/>
						<line x1="50" y1="40" x2="25" y2="52" stroke="url(#topoGrad)" stroke-width="2"/><line x1="50" y1="40" x2="75" y2="52" stroke="url(#topoGrad)" stroke-width="2"/><line x1="25" y1="68" x2="50" y2="74" stroke="url(#topoGrad)" stroke-width="2"/><line x1="75" y1="68" x2="50" y2="74" stroke="url(#topoGrad)" stroke-width="2"/>
					</svg>
				</div>
				<div class="title-text"><h1 class="page-title">GHOST TOPO</h1><span class="page-subtitle">NETWORK TOPOLOGY MAPPER</span></div>
			</div>
			<div class="header-actions">
				<button class="action-btn" on:click={newTopology}>+ NEW</button>
				<button class="action-btn" on:click={saveTopology} disabled={!topology}>💾 SAVE</button>
				<select class="cyber-select" bind:value={exportFormat}><option value="Json">JSON</option><option value="Csv">CSV</option><option value="Svg">SVG</option><option value="DrawIo">Draw.io</option><option value="VisioXml">Visio</option></select>
				<button class="action-btn" on:click={exportTopology} disabled={!topology}>📤 EXPORT</button>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	{#if error}<div class="alert alert-error"><span class="alert-icon">⚠️</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>✕</button></div>{/if}

	<nav class="tabs">
		{#each ['topology', 'catalyst', 'racks', 'saved'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => { activeTab = tab; if (tab === 'racks') loadRacks(); if (tab === 'saved') loadSavedTopologies(); }}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'catalyst' ? 'CATALYST CENTER' : tab.toUpperCase()}</span>
				<div class="tab-glow"></div>
			</button>
		{/each}
	</nav>

	<div class="content">
		{#if activeTab === 'topology'}
			<div class="topology-view">
				<div class="toolbar">
					<div class="tool-group">
						<label class="checkbox-label"><input type="checkbox" bind:checked={showLabels} on:change={renderTopology} /><span>Labels</span></label>
						<label class="checkbox-label"><input type="checkbox" bind:checked={showInterfaces} on:change={renderTopology} /><span>Interfaces</span></label>
					</div>
					<div class="tool-group">
						<input type="text" class="cyber-input" placeholder="Search nodes..." bind:value={searchQuery} on:keyup={(e) => e.key === 'Enter' && searchNodes()} />
						<button class="tool-btn" on:click={searchNodes}>🔍</button>
					</div>
					<div class="tool-group">
						<select class="cyber-select sm" bind:value={pathFromNode}><option value="">From...</option>{#if topology}{#each topology.nodes as node}<option value={node.id}>{node.name}</option>{/each}{/if}</select>
						<select class="cyber-select sm" bind:value={pathToNode}><option value="">To...</option>{#if topology}{#each topology.nodes as node}<option value={node.id}>{node.name}</option>{/each}{/if}</select>
						<button class="tool-btn" on:click={findPath}>🛤️ PATH</button>
						<button class="tool-btn" on:click={clearPath}>✕</button>
					</div>
				</div>

				<div class="visualization">
					<svg bind:this={svgContainer} class="topo-svg"></svg>
					{#if !topology || topology.nodes.length === 0}
						<div class="empty-state"><span class="empty-icon">🌐</span><h3>NO TOPOLOGY LOADED</h3><p>Create new, load saved, or import from Catalyst Center</p><div class="empty-actions"><button class="action-btn" on:click={newTopology}>+ NEW TOPOLOGY</button><button class="action-btn" on:click={() => activeTab = 'catalyst'}>🔗 CATALYST</button></div></div>
					{/if}
				</div>

				{#if searchResults.length > 0}
					<div class="search-panel">
						<div class="panel-header"><span class="panel-icon">🔍</span><h4>RESULTS ({searchResults.length})</h4><button class="close-btn" on:click={() => searchResults = []}>✕</button></div>
						<div class="results-list">
							{#each searchResults as node}<div class="result-item" on:click={() => focusNode(node)}><span class="result-type" style="background: {getNodeColor(node.node_type)}">{getNodeIcon(node.node_type)}</span><span class="result-name">{node.name}</span><span class="result-ip">{node.ip_addresses?.join(', ') || 'No IP'}</span></div>{/each}
						</div>
					</div>
				{/if}

				{#if selectedNode}
					<div class="details-panel">
						<div class="panel-header"><span class="panel-icon" style="background: {getNodeColor(selectedNode.node_type)}">{getNodeIcon(selectedNode.node_type)}</span><h4>{selectedNode.name}</h4><button class="close-btn" on:click={() => selectedNode = null}>✕</button></div>
						<div class="detail-grid">
							<div class="detail-row"><span class="label">TYPE</span><span class="value">{selectedNode.node_type}</span></div>
							<div class="detail-row"><span class="label">IP</span><span class="value cyan">{selectedNode.ip_addresses?.join(', ') || 'N/A'}</span></div>
							{#if selectedNode.mac_address}<div class="detail-row"><span class="label">MAC</span><span class="value mono">{selectedNode.mac_address}</span></div>{/if}
							{#if selectedNode.vendor}<div class="detail-row"><span class="label">VENDOR</span><span class="value">{selectedNode.vendor}</span></div>{/if}
							{#if selectedNode.model}<div class="detail-row"><span class="label">MODEL</span><span class="value">{selectedNode.model}</span></div>{/if}
							{#if selectedNode.software_version}<div class="detail-row"><span class="label">VERSION</span><span class="value">{selectedNode.software_version}</span></div>{/if}
							{#if selectedNode.location}<div class="detail-row"><span class="label">LOCATION</span><span class="value">{selectedNode.location}</span></div>{/if}
							<div class="detail-row"><span class="label">STATUS</span><span class="value" class:online={selectedNode.status === 'Online'} class:offline={selectedNode.status === 'Offline'}>{selectedNode.status}</span></div>
						</div>
					</div>
				{/if}
			</div>

		{:else if activeTab === 'catalyst'}
			<div class="form-panel">
				<div class="panel-header"><span class="panel-icon">🔗</span><h3>CATALYST CENTER CONNECTION</h3></div>
				<p class="description">Connect to Cisco Catalyst Center (DNA Center) to import network topology</p>
				<div class="form-content">
					<div class="form-group"><label>API URL</label><input type="text" class="cyber-input" bind:value={catalystUrl} placeholder="https://dnac.example.com" /></div>
					<div class="form-group"><label>USERNAME</label><input type="text" class="cyber-input" bind:value={catalystUsername} /></div>
					<div class="form-group"><label>PASSWORD</label><input type="password" class="cyber-input" bind:value={catalystPassword} placeholder="Leave blank to keep existing" /></div>
					<label class="checkbox-label"><input type="checkbox" bind:checked={catalystVerifySsl} /><span>Verify SSL Certificate</span></label>
					{#if catalystError}<div class="error-msg">{catalystError}</div>{/if}
					<div class="form-actions">
						<button class="action-btn" on:click={saveCatalystSettings}>💾 SAVE</button>
						<button class="action-btn" on:click={testCatalystConnection} disabled={catalystTesting}>{catalystTesting ? '⏳ TESTING...' : '🔌 TEST'}</button>
						{#if catalystConnected}<span class="connected-badge">✓ CONNECTED</span>{/if}
					</div>
					{#if catalystConnected}
						<div class="import-section"><h4>IMPORT TOPOLOGY</h4><button class="action-btn primary" on:click={loadCatalystTopology}>📥 LOAD FROM CATALYST</button></div>
					{/if}
				</div>
			</div>

		{:else if activeTab === 'racks'}
			<div class="racks-content">
				<div class="panel-header"><span class="panel-icon">🗄️</span><h3>RACK DIAGRAMS</h3><button class="action-btn" on:click={generateRacks} disabled={!topology}>⚡ GENERATE</button></div>
				<div class="racks-grid">
					{#each racks as rack, i}
						<div class="rack-card" on:click={() => viewRack(rack)} style="--card-index: {i}">
							<h4>{rack.name}</h4>
							<p class="rack-location">{rack.location}</p>
							<p class="rack-info">{rack.devices.length} devices / {rack.total_units}U</p>
						</div>
					{/each}
				</div>
				{#if selectedRack && rackSvg}
					<div class="rack-modal"><div class="modal-header"><h3>{selectedRack.name}</h3><button class="close-btn" on:click={() => selectedRack = null}>✕</button></div><div class="rack-svg">{@html rackSvg}</div></div>
				{/if}
			</div>

		{:else if activeTab === 'saved'}
			<div class="saved-content">
				<div class="panel-header"><span class="panel-icon">💾</span><h3>SAVED TOPOLOGIES</h3></div>
				{#if isLoadingSaved}<div class="loading">⏳ Loading...</div>
				{:else if savedTopologies.length === 0}<div class="empty-state small"><span class="empty-icon">💾</span><p>No saved topologies</p></div>
				{:else}
					<div class="saved-list">
						{#each savedTopologies as topo, i}
							<div class="saved-item" style="--item-index: {i}">
								<div class="saved-info"><h4>{topo.name}</h4><p>{topo.node_count} nodes, {topo.link_count} links</p><span class="updated">{new Date(topo.updated_at).toLocaleString()}</span></div>
								<div class="saved-actions"><button class="tool-btn" on:click={() => loadTopology(topo.id)}>📂 LOAD</button><button class="tool-btn danger" on:click={() => deleteTopology(topo.id)}>🗑️</button></div>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	</div>
</div>

<style>
	.page { display: flex; flex-direction: column; height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%); background-size: 50px 50px; }
	.network-lines { position: absolute; inset: 0; }
	.net-line { position: absolute; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.2), transparent); top: calc(var(--line-index) * 12% + 10%); left: 0; right: 0; animation: linePulse 3s ease-in-out infinite; animation-delay: calc(var(--line-index) * 0.3s); }
	@keyframes linePulse { 0%, 100% { opacity: 0.1; } 50% { opacity: 0.4; } }
	.pulse-nodes { position: absolute; inset: 0; }
	.pulse-node { position: absolute; width: 6px; height: 6px; background: #00ff88; border-radius: 50%; left: calc(var(--node-index) * 6% + 5%); top: calc(var(--node-index) * 5% + 10%); animation: nodePulse 2s ease-in-out infinite; animation-delay: calc(var(--node-index) * 0.15s); }
	@keyframes nodePulse { 0%, 100% { opacity: 0.2; transform: scale(0.8); } 50% { opacity: 0.8; transform: scale(1.5); } }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ffff, #00ff88, #00ffff, transparent); box-shadow: 0 0 20px #00ffff; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 0.75rem 1.5rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; background: rgba(0, 255, 255, 0.05); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #00ffff; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 255, 0.15); border-color: #00ffff; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.topo-icon { width: 40px; height: 40px; }
	.topo-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 8px rgba(0, 255, 255, 0.6)); }
	.page-title { font-size: 1.3rem; font-weight: 900; letter-spacing: 3px; margin: 0; background: linear-gradient(135deg, #00ffff, #00ff88); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.header-actions { display: flex; gap: 0.5rem; align-items: center; }

	.action-btn { display: flex; align-items: center; gap: 0.4rem; padding: 0.4rem 0.8rem; background: linear-gradient(135deg, rgba(0, 255, 255, 0.15), rgba(0, 255, 136, 0.15)); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 6px; color: #00ffff; font-family: inherit; font-size: 0.65rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.action-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(0, 255, 255, 0.25), rgba(0, 255, 136, 0.25)); box-shadow: 0 0 15px rgba(0, 255, 255, 0.3); }
	.action-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.action-btn.primary { background: linear-gradient(135deg, rgba(0, 255, 136, 0.3), rgba(0, 255, 255, 0.3)); border-color: #00ff88; color: #00ff88; }

	.cyber-select { padding: 0.4rem 0.6rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #e0e0e0; font-family: inherit; font-size: 0.7rem; cursor: pointer; }
	.cyber-select.sm { width: 100px; }
	.cyber-select option { background: #0a0a15; }
	.cyber-input { padding: 0.5rem 0.75rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.8rem; outline: none; transition: all 0.3s ease; }
	.cyber-input:focus { border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.2); }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 0 1.5rem; border-radius: 6px; font-size: 0.8rem; }
	.alert-error { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); }
	.alert-error .alert-text { color: #ff6b6b; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.tabs { display: flex; gap: 0.25rem; padding: 0 1.5rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.65rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.tab:hover { color: #888; }
	.tab.active { color: #00ffff; }
	.tab-icon { font-size: 0.9rem; }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ffff; box-shadow: 0 0 10px #00ffff; opacity: 0; transition: opacity 0.3s ease; }
	.tab.active .tab-glow { opacity: 1; }

	.content { flex: 1; overflow: hidden; position: relative; z-index: 10; }

	.topology-view { display: flex; flex-direction: column; height: 100%; }
	.toolbar { display: flex; gap: 1.5rem; padding: 0.6rem 1rem; background: rgba(10, 10, 20, 0.9); border-bottom: 1px solid rgba(0, 255, 255, 0.1); flex-wrap: wrap; }
	.tool-group { display: flex; gap: 0.5rem; align-items: center; }
	.checkbox-label { display: flex; align-items: center; gap: 0.4rem; font-size: 0.7rem; color: #888; cursor: pointer; }
	.checkbox-label input { accent-color: #00ffff; }
	.tool-btn { padding: 0.35rem 0.6rem; background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 4px; color: #00ffff; font-size: 0.7rem; cursor: pointer; transition: all 0.2s ease; }
	.tool-btn:hover { background: rgba(0, 255, 255, 0.2); }
	.tool-btn.danger { color: #ff4466; border-color: rgba(255, 68, 102, 0.3); background: rgba(255, 68, 102, 0.1); }

	.visualization { flex: 1; position: relative; background: radial-gradient(ellipse at center, rgba(0, 20, 30, 0.8) 0%, #030308 70%); overflow: hidden; }
	.topo-svg { width: 100%; height: 100%; }
	.empty-state { position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); text-align: center; color: #555; }
	.empty-state.small { padding: 2rem; }
	.empty-icon { font-size: 3rem; display: block; margin-bottom: 1rem; opacity: 0.5; }
	.empty-state h3 { color: #888; font-size: 1rem; letter-spacing: 2px; margin: 0 0 0.5rem; }
	.empty-state p { font-size: 0.8rem; margin: 0 0 1rem; }
	.empty-actions { display: flex; gap: 0.75rem; justify-content: center; }

	.search-panel, .details-panel { position: absolute; background: rgba(10, 10, 20, 0.95); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 10px; backdrop-filter: blur(10px); }
	.search-panel { top: 60px; left: 1rem; width: 280px; max-height: 300px; overflow-y: auto; }
	.details-panel { top: 1rem; right: 1rem; width: 280px; }
	.panel-header { display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1rem; border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.panel-header h3, .panel-header h4 { flex: 1; margin: 0; font-size: 0.7rem; letter-spacing: 1px; color: #00ffff; }
	.panel-icon { font-size: 0.9rem; padding: 0.2rem; border-radius: 4px; }
	.close-btn { background: transparent; border: none; color: #666; font-size: 1rem; cursor: pointer; }
	.close-btn:hover { color: #ff4466; }

	.results-list { padding: 0.5rem; }
	.result-item { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem; border-radius: 6px; cursor: pointer; transition: background 0.2s ease; }
	.result-item:hover { background: rgba(0, 255, 255, 0.1); }
	.result-type { width: 24px; height: 24px; display: flex; align-items: center; justify-content: center; border-radius: 4px; font-size: 0.6rem; color: #fff; font-weight: 700; }
	.result-name { flex: 1; font-size: 0.8rem; }
	.result-ip { color: #666; font-size: 0.65rem; }

	.detail-grid { padding: 0.75rem 1rem; display: flex; flex-direction: column; gap: 0.5rem; }
	.detail-row { display: flex; justify-content: space-between; font-size: 0.75rem; }
	.detail-row .label { color: #555; font-size: 0.6rem; letter-spacing: 1px; }
	.detail-row .value { color: #e0e0e0; }
	.detail-row .value.cyan { color: #00ffff; }
	.detail-row .value.mono { font-family: 'Share Tech Mono', monospace; font-size: 0.7rem; }
	.detail-row .value.online { color: #00ff88; }
	.detail-row .value.offline { color: #ff4466; }

	.form-panel, .racks-content, .saved-content { padding: 1.5rem; max-width: 600px; }
	.form-panel .panel-header, .racks-content .panel-header, .saved-content .panel-header { padding: 0 0 1rem; border-bottom: none; }
	.description { color: #666; font-size: 0.8rem; margin-bottom: 1.5rem; }
	.form-content { display: flex; flex-direction: column; gap: 1rem; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group label { font-size: 0.6rem; letter-spacing: 1px; color: #555; }
	.error-msg { padding: 0.6rem; background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); border-radius: 6px; color: #ff6b6b; font-size: 0.8rem; }
	.form-actions { display: flex; gap: 0.75rem; align-items: center; margin-top: 0.5rem; }
	.connected-badge { display: inline-flex; padding: 0.3rem 0.6rem; background: rgba(0, 255, 136, 0.2); border: 1px solid #00ff88; border-radius: 20px; color: #00ff88; font-size: 0.65rem; font-weight: 700; letter-spacing: 1px; }
	.import-section { margin-top: 1.5rem; padding-top: 1.5rem; border-top: 1px solid rgba(0, 255, 255, 0.1); }
	.import-section h4 { font-size: 0.7rem; letter-spacing: 1px; color: #888; margin: 0 0 1rem; }

	.racks-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 1rem; margin-top: 1rem; }
	.rack-card { background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 10px; padding: 1rem; cursor: pointer; transition: all 0.3s ease; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.rack-card:hover { border-color: #00ffff; background: rgba(0, 255, 255, 0.05); }
	.rack-card h4 { margin: 0 0 0.5rem; font-size: 0.9rem; color: #00ffff; }
	.rack-location { margin: 0; color: #888; font-size: 0.75rem; }
	.rack-info { margin: 0.5rem 0 0; color: #00ff88; font-size: 0.7rem; }
	.rack-modal { position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); background: rgba(10, 10, 20, 0.98); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 12px; padding: 1rem; max-width: 90vw; max-height: 90vh; overflow: auto; z-index: 200; }
	.modal-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; }
	.modal-header h3 { margin: 0; color: #00ffff; }
	.rack-svg { overflow: auto; }

	.loading { color: #666; text-align: center; padding: 2rem; }
	.saved-list { display: flex; flex-direction: column; gap: 0.75rem; margin-top: 1rem; }
	.saved-item { display: flex; justify-content: space-between; align-items: center; padding: 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 10px; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--item-index) * 0.05s); opacity: 0; }
	.saved-info h4 { margin: 0 0 0.25rem; font-size: 0.9rem; color: #e0e0e0; }
	.saved-info p { margin: 0; color: #00ffff; font-size: 0.75rem; }
	.saved-info .updated { color: #555; font-size: 0.65rem; display: block; margin-top: 0.25rem; }
	.saved-actions { display: flex; gap: 0.5rem; }

	@media (max-width: 768px) {
		.header-content { padding: 0.5rem 1rem; flex-wrap: wrap; }
		.header-actions { display: none; }
		.tabs { overflow-x: auto; }
		.tab-text { display: none; }
		.toolbar { flex-direction: column; gap: 0.75rem; }
		.search-panel, .details-panel { width: calc(100% - 2rem); left: 1rem; right: 1rem; }
	}
</style>