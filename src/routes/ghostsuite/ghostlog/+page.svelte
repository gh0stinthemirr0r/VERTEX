<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '$lib/api/ghostsuite';
	import type {
		GhostLogServerStatus,
		GhostLogInputConfig,
		GhostLogMessage,
		GhostLogSearchQuery,
		GhostLogSearchResult,
		GhostLogStats,
		GhostLogAlertRule,
		GhostLogAlertEvent,
		GhostLogPattern,
		GhostLogAnomaly,
		GhostLogSeverityInfo,
		GhostLogFacilityInfo
	} from '$lib/api/ghostsuite';

	// State
	let activeTab = 'dashboard';
	let loading = false;
	let error = '';

	// Server status
	let status: GhostLogServerStatus | null = null;
	let stats: GhostLogStats | null = null;

	// Search
	let searchQuery = '';
	let searchResults: GhostLogSearchResult | null = null;
	let selectedSeverities: string[] = [];
	let selectedFacilities: string[] = [];
	let severities: GhostLogSeverityInfo[] = [];
	let facilities: GhostLogFacilityInfo[] = [];

	// Inputs
	let inputs: GhostLogInputConfig[] = [];
	let showAddInput = false;
	let newInput: Partial<GhostLogInputConfig> = { name: '', input_type: 'Syslog', bind_address: '0.0.0.0', port: 1514, protocol: 'Udp', tags: [], enabled: true };

	// Alerts
	let alertRules: GhostLogAlertRule[] = [];
	let alertEvents: GhostLogAlertEvent[] = [];
	let showAddAlert = false;
	let newAlertRule: Partial<GhostLogAlertRule> = { name: '', description: '', condition: { condition_type: 'KeywordMatch', query: '', field: null, pattern: null, threshold: null, time_window_minutes: null, severities: [], facilities: [] }, throttle_minutes: 5, enabled: true };

	// Patterns & Anomalies
	let patterns: GhostLogPattern[] = [];
	let anomalies: GhostLogAnomaly[] = [];

	// Selected message
	let selectedMessage: GhostLogMessage | null = null;

	const tabIcons: Record<string, string> = { dashboard: '📊', search: '🔍', inputs: '📡', alerts: '🚨', patterns: '🧬' };

	onMount(async () => { await loadInitialData(); });

	async function loadInitialData() {
		loading = true; error = '';
		try {
			const [statusData, statsData, severitiesData, facilitiesData] = await Promise.all([
				api.ghostlog.getStatus(), api.ghostlog.getStats(), api.ghostlog.getSeverities(), api.ghostlog.getFacilities()
			]);
			status = statusData; stats = statsData; inputs = statusData.inputs; severities = severitiesData; facilities = facilitiesData;
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to load data'; }
		finally { loading = false; }
	}

	async function refreshStatus() { try { status = await api.ghostlog.getStatus(); inputs = status.inputs; } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }
	async function refreshStats() { try { stats = await api.ghostlog.getStats(); } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }

	async function startInputs() { loading = true; try { await api.ghostlog.startInputs(); await refreshStatus(); } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } finally { loading = false; } }
	async function stopInputs() { loading = true; try { await api.ghostlog.stopInputs(); await refreshStatus(); } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } finally { loading = false; } }

	async function addInput() {
		if (!newInput.name || !newInput.port) return;
		loading = true;
		try {
			await api.ghostlog.addInput({ id: crypto.randomUUID(), name: newInput.name || '', input_type: newInput.input_type as any || 'Syslog', bind_address: newInput.bind_address || '0.0.0.0', port: newInput.port || 1514, protocol: newInput.protocol as any || 'Udp', tags: newInput.tags || [], enabled: true });
			await refreshStatus(); showAddInput = false;
			newInput = { name: '', input_type: 'Syslog', bind_address: '0.0.0.0', port: 1514, protocol: 'Udp', tags: [], enabled: true };
		} catch (e) { error = e instanceof Error ? e.message : 'Failed'; } finally { loading = false; }
	}

	async function removeInput(id: string) { if (!confirm('Remove this input?')) return; try { await api.ghostlog.removeInput(id); await refreshStatus(); } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }

	async function search() {
		loading = true; error = '';
		try {
			const query: GhostLogSearchQuery = { query: searchQuery, sources: [], facilities: selectedFacilities, severities: selectedSeverities, hostnames: [], app_names: [], tags: [], limit: 100, offset: 0, sort_order: 'Descending' };
			searchResults = await api.ghostlog.search(query);
		} catch (e) { error = e instanceof Error ? e.message : 'Search failed'; } finally { loading = false; }
	}

	async function loadAlerts() { try { const [rules, events] = await Promise.all([api.ghostlog.getAlertRules(), api.ghostlog.getAlertEvents(50)]); alertRules = rules; alertEvents = events; } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }

	async function addAlertRule() {
		if (!newAlertRule.name) return;
		loading = true;
		try {
			await api.ghostlog.addAlertRule({ id: crypto.randomUUID(), name: newAlertRule.name || '', description: newAlertRule.description || null, condition: newAlertRule.condition as any, throttle_minutes: newAlertRule.throttle_minutes || 5, enabled: true, created_at: new Date().toISOString(), last_triggered: null, trigger_count: 0 });
			await loadAlerts(); showAddAlert = false;
			newAlertRule = { name: '', description: '', condition: { condition_type: 'KeywordMatch', query: '', field: null, pattern: null, threshold: null, time_window_minutes: null, severities: [], facilities: [] }, throttle_minutes: 5, enabled: true };
		} catch (e) { error = e instanceof Error ? e.message : 'Failed'; } finally { loading = false; }
	}

	async function removeAlertRule(id: string) { if (!confirm('Remove?')) return; try { await api.ghostlog.removeAlertRule(id); await loadAlerts(); } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }
	async function toggleAlertRule(id: string, enabled: boolean) { try { await api.ghostlog.setAlertEnabled(id, enabled); await loadAlerts(); } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }
	async function loadPatterns() { try { const [p, a] = await Promise.all([api.ghostlog.getPatterns(50), api.ghostlog.getAnomalies()]); patterns = p; anomalies = a; } catch (e) { error = e instanceof Error ? e.message : 'Failed'; } }

	function formatBytes(bytes: number): string { if (bytes === 0) return '0 B'; const k = 1024; const sizes = ['B', 'KB', 'MB', 'GB', 'TB']; const i = Math.floor(Math.log(bytes) / Math.log(k)); return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]; }
	function formatTimestamp(ts: string): string { return new Date(ts).toLocaleString(); }

	function getSeverityColor(severity: string): string {
		const colors: Record<string, string> = { emergency: '#ff0040', alert: '#ff2255', critical: '#ff4466', error: '#ff6b6b', warning: '#ffaa00', notice: '#00aaff', info: '#00ff88', debug: '#666666' };
		return colors[severity.toLowerCase()] || '#666666';
	}

	function handleTabChange(tab: string) { activeTab = tab; if (tab === 'alerts') loadAlerts(); if (tab === 'patterns') loadPatterns(); if (tab === 'dashboard') { refreshStats(); refreshStatus(); } }
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="log-cascade">
			{#each Array(15) as _, i}
				<div class="log-line" style="--line-index: {i}">
					<span class="log-char">{['INFO', 'WARN', 'ERROR', 'DEBUG'][i % 4]}</span>
				</div>
			{/each}
		</div>
		<div class="scan-line"></div>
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
				<div class="log-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="logGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ff88"><animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="3s" repeatCount="indefinite"/></stop>
								<stop offset="100%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="3s" repeatCount="indefinite"/></stop>
							</linearGradient>
						</defs>
						<rect x="15" y="20" width="70" height="8" rx="2" fill="url(#logGrad)" opacity="0.4"/>
						<rect x="15" y="35" width="55" height="8" rx="2" fill="url(#logGrad)" opacity="0.6"/>
						<rect x="15" y="50" width="65" height="8" rx="2" fill="url(#logGrad)" opacity="0.8"/>
						<rect x="15" y="65" width="45" height="8" rx="2" fill="url(#logGrad)"/>
						<rect x="15" y="80" width="60" height="8" rx="2" fill="url(#logGrad)" opacity="0.7"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST LOG</h1>
					<span class="page-subtitle">LOG AGGREGATION & ANALYSIS</span>
				</div>
			</div>
			<div class="header-controls">
				{#if status}
					<div class="status-indicator" class:running={status.running}>
						<div class="status-dot"></div>
						<span class="status-text">{status.running ? 'RUNNING' : 'STOPPED'}</span>
					</div>
					{#if status.running}
						<button class="control-btn stop" on:click={stopInputs} disabled={loading}>⏹️ STOP</button>
					{:else}
						<button class="control-btn start" on:click={startInputs} disabled={loading}>▶️ START</button>
					{/if}
				{/if}
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['dashboard', 'search', 'inputs', 'alerts', 'patterns'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => handleTabChange(tab)}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab.toUpperCase()}</span>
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
		<!-- Dashboard -->
		{#if activeTab === 'dashboard'}
			<div class="stats-grid">
				<div class="stat-card" style="--stat-color: #00ffff; --stat-index: 0">
					<div class="stat-glow"></div>
					<div class="stat-icon">📊</div>
					<div class="stat-value">{stats?.total_messages.toLocaleString() || '0'}</div>
					<div class="stat-label">TOTAL MESSAGES</div>
				</div>
				<div class="stat-card" style="--stat-color: #00ff88; --stat-index: 1">
					<div class="stat-glow"></div>
					<div class="stat-icon">📅</div>
					<div class="stat-value">{stats?.messages_today.toLocaleString() || '0'}</div>
					<div class="stat-label">TODAY</div>
				</div>
				<div class="stat-card" style="--stat-color: #ff00ff; --stat-index: 2">
					<div class="stat-glow"></div>
					<div class="stat-icon">💾</div>
					<div class="stat-value">{formatBytes(stats?.storage_size_bytes || 0)}</div>
					<div class="stat-label">STORAGE</div>
				</div>
				<div class="stat-card" style="--stat-color: #ffaa00; --stat-index: 3">
					<div class="stat-glow"></div>
					<div class="stat-icon">📥</div>
					<div class="stat-value">{status?.messages_received.toLocaleString() || '0'}</div>
					<div class="stat-label">SESSION</div>
				</div>
			</div>

			<div class="dashboard-grid">
				<div class="panel severity-panel">
					<div class="panel-header">
						<span class="panel-icon">🎯</span>
						<h3 class="panel-title">BY SEVERITY</h3>
					</div>
					<div class="breakdown-list">
						{#if stats?.by_severity}
							{#each Object.entries(stats.by_severity) as [severity, count], i}
								<div class="breakdown-item" style="--item-index: {i}">
									<span class="severity-badge" style="--sev-color: {getSeverityColor(severity)}">{severity}</span>
									<div class="breakdown-bar">
										<div class="bar-fill" style="width: {Math.min(100, (count / Math.max(...Object.values(stats.by_severity))) * 100)}%; background: {getSeverityColor(severity)}"></div>
									</div>
									<span class="breakdown-count">{count.toLocaleString()}</span>
								</div>
							{/each}
						{/if}
					</div>
				</div>

				<div class="panel sources-panel">
					<div class="panel-header">
						<span class="panel-icon">📤</span>
						<h3 class="panel-title">TOP SOURCES</h3>
					</div>
					<div class="breakdown-list">
						{#if stats?.by_source}
							{#each stats.by_source.slice(0, 8) as [source, count], i}
								<div class="breakdown-item" style="--item-index: {i}">
									<span class="source-name">{source}</span>
									<span class="breakdown-count">{count.toLocaleString()}</span>
								</div>
							{/each}
						{/if}
					</div>
				</div>

				<div class="panel hosts-panel">
					<div class="panel-header">
						<span class="panel-icon">🖥️</span>
						<h3 class="panel-title">TOP HOSTNAMES</h3>
					</div>
					<div class="breakdown-list">
						{#if stats?.by_hostname}
							{#each stats.by_hostname.slice(0, 8) as [hostname, count], i}
								<div class="breakdown-item" style="--item-index: {i}">
									<span class="hostname-name">{hostname}</span>
									<span class="breakdown-count">{count.toLocaleString()}</span>
								</div>
							{/each}
						{/if}
					</div>
				</div>
			</div>

		<!-- Search -->
		{:else if activeTab === 'search'}
			<div class="search-section">
				<div class="search-bar">
					<div class="search-input-wrapper">
						<span class="search-icon">🔍</span>
						<input type="text" class="search-input" bind:value={searchQuery} placeholder="Search logs..." on:keydown={(e) => e.key === 'Enter' && search()} />
					</div>
					<button class="search-btn" on:click={search} disabled={loading}>
						{#if loading}<span class="btn-spinner"></span>{:else}SEARCH{/if}
					</button>
				</div>

				<div class="filters">
					<div class="filter-group">
						<label class="filter-label">SEVERITY FILTER</label>
						<div class="filter-chips">
							{#each severities as sev}
								<button class="chip" class:selected={selectedSeverities.includes(sev.value)} style="--chip-color: {getSeverityColor(sev.value)}" on:click={() => { if (selectedSeverities.includes(sev.value)) { selectedSeverities = selectedSeverities.filter(s => s !== sev.value); } else { selectedSeverities = [...selectedSeverities, sev.value]; } }}>
									{sev.label}
								</button>
							{/each}
						</div>
					</div>
				</div>

				{#if searchResults}
					<div class="results-info">
						Found <span class="result-count">{searchResults.total_count.toLocaleString()}</span> messages in <span class="result-time">{searchResults.took_ms.toFixed(2)}ms</span>
					</div>

					<div class="log-list">
						{#each searchResults.messages as msg, i}
							<div class="log-item" style="--log-index: {i}" on:click={() => selectedMessage = msg}>
								<div class="log-header">
									<span class="log-severity" style="--sev-color: {getSeverityColor(msg.severity)}">{msg.severity}</span>
									<span class="log-timestamp">{formatTimestamp(msg.timestamp)}</span>
									<span class="log-source">{msg.source}</span>
									{#if msg.hostname}<span class="log-hostname">{msg.hostname}</span>{/if}
									{#if msg.app_name}<span class="log-app">{msg.app_name}</span>{/if}
								</div>
								<div class="log-message">{msg.message}</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>

		<!-- Inputs -->
		{:else if activeTab === 'inputs'}
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddInput = true}>+ ADD INPUT</button>
			</div>

			<div class="inputs-grid">
				{#each inputs as input, i}
					<div class="input-card" style="--card-index: {i}">
						<div class="input-header">
							<span class="input-name">{input.name}</span>
							<span class="input-status" class:enabled={input.enabled}>
								<span class="status-dot"></span>
								{input.enabled ? 'ENABLED' : 'DISABLED'}
							</span>
						</div>
						<div class="input-details">
							<div class="input-detail"><span class="label">TYPE</span><span class="value">{input.input_type}</span></div>
							<div class="input-detail"><span class="label">PROTOCOL</span><span class="value">{input.protocol}</span></div>
							<div class="input-detail"><span class="label">ADDRESS</span><span class="value address">{input.bind_address}:{input.port}</span></div>
						</div>
						<button class="remove-btn" on:click={() => removeInput(input.id)}>🗑️</button>
					</div>
				{/each}
			</div>

			{#if showAddInput}
				<div class="modal-overlay" on:click={() => showAddInput = false}>
					<div class="modal" on:click|stopPropagation>
						<div class="modal-header">
							<span class="modal-icon">📡</span>
							<h3>ADD INPUT</h3>
							<button class="close-btn" on:click={() => showAddInput = false}>✕</button>
						</div>
						<div class="form-grid">
							<div class="form-group full"><label>NAME</label><input type="text" class="cyber-input" bind:value={newInput.name} placeholder="Syslog UDP 514" /></div>
							<div class="form-group"><label>PROTOCOL</label><select class="cyber-select" bind:value={newInput.protocol}><option value="Udp">UDP</option><option value="Tcp">TCP</option></select></div>
							<div class="form-group"><label>PORT</label><input type="number" class="cyber-input" bind:value={newInput.port} /></div>
							<div class="form-group full"><label>BIND ADDRESS</label><input type="text" class="cyber-input" bind:value={newInput.bind_address} /></div>
						</div>
						<div class="modal-actions">
							<button class="cancel-btn" on:click={() => showAddInput = false}>CANCEL</button>
							<button class="submit-btn" on:click={addInput} disabled={loading}>ADD</button>
						</div>
					</div>
				</div>
			{/if}

		<!-- Alerts -->
		{:else if activeTab === 'alerts'}
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddAlert = true}>+ ADD RULE</button>
			</div>

			<div class="alerts-grid">
				{#each alertRules as rule, i}
					<div class="alert-card" style="--card-index: {i}">
						<div class="alert-header">
							<span class="alert-name">{rule.name}</span>
							<label class="toggle">
								<input type="checkbox" checked={rule.enabled} on:change={() => toggleAlertRule(rule.id, !rule.enabled)} />
								<span class="toggle-slider"></span>
							</label>
						</div>
						{#if rule.description}<p class="alert-desc">{rule.description}</p>{/if}
						<div class="alert-meta">
							<span class="meta-item">Type: {rule.condition.condition_type}</span>
							<span class="meta-item">Throttle: {rule.throttle_minutes}min</span>
							<span class="meta-item">Triggered: {rule.trigger_count}x</span>
						</div>
						<button class="remove-btn" on:click={() => removeAlertRule(rule.id)}>🗑️</button>
					</div>
				{/each}
			</div>

			<div class="panel events-panel">
				<div class="panel-header">
					<span class="panel-icon">🔔</span>
					<h3 class="panel-title">RECENT EVENTS</h3>
				</div>
				<div class="events-list">
					{#each alertEvents as event, i}
						<div class="event-item" style="--item-index: {i}">
							<span class="event-name">{event.rule_name}</span>
							<span class="event-time">{formatTimestamp(event.triggered_at)}</span>
							<span class="event-status" class:ack={event.acknowledged}>{event.acknowledged ? '✓ ACK' : '⚡ NEW'}</span>
						</div>
					{/each}
				</div>
			</div>

			{#if showAddAlert}
				<div class="modal-overlay" on:click={() => showAddAlert = false}>
					<div class="modal" on:click|stopPropagation>
						<div class="modal-header">
							<span class="modal-icon">🚨</span>
							<h3>ADD ALERT RULE</h3>
							<button class="close-btn" on:click={() => showAddAlert = false}>✕</button>
						</div>
						<div class="form-grid">
							<div class="form-group full"><label>NAME</label><input type="text" class="cyber-input" bind:value={newAlertRule.name} /></div>
							<div class="form-group full"><label>DESCRIPTION</label><input type="text" class="cyber-input" bind:value={newAlertRule.description} /></div>
							<div class="form-group"><label>CONDITION TYPE</label><select class="cyber-select" bind:value={newAlertRule.condition.condition_type}><option value="KeywordMatch">Keyword Match</option><option value="RegexMatch">Regex Match</option><option value="FieldValue">Field Value</option><option value="MessageCount">Message Count</option></select></div>
							<div class="form-group"><label>THROTTLE (MIN)</label><input type="number" class="cyber-input" bind:value={newAlertRule.throttle_minutes} /></div>
							<div class="form-group full"><label>QUERY / PATTERN</label><input type="text" class="cyber-input" bind:value={newAlertRule.condition.query} /></div>
						</div>
						<div class="modal-actions">
							<button class="cancel-btn" on:click={() => showAddAlert = false}>CANCEL</button>
							<button class="submit-btn" on:click={addAlertRule} disabled={loading}>ADD</button>
						</div>
					</div>
				</div>
			{/if}

		<!-- Patterns -->
		{:else if activeTab === 'patterns'}
			<div class="panel">
				<div class="panel-header">
					<span class="panel-icon">🧬</span>
					<h3 class="panel-title">DETECTED PATTERNS</h3>
				</div>
				<div class="patterns-list">
					{#each patterns as pattern, i}
						<div class="pattern-card" style="--card-index: {i}">
							<div class="pattern-template">{pattern.template}</div>
							<div class="pattern-stats">
								<span>Count: {pattern.count.toLocaleString()}</span>
								<span>First: {formatTimestamp(pattern.first_seen)}</span>
								<span>Last: {formatTimestamp(pattern.last_seen)}</span>
							</div>
						</div>
					{/each}
				</div>
			</div>

			<div class="panel anomalies-panel">
				<div class="panel-header">
					<span class="panel-icon">⚠️</span>
					<h3 class="panel-title">ANOMALIES</h3>
				</div>
				<div class="anomalies-list">
					{#each anomalies as anomaly, i}
						<div class="anomaly-card" style="--card-index: {i}">
							<div class="anomaly-header">
								<span class="anomaly-type">{anomaly.anomaly_type}</span>
								<span class="anomaly-score">Score: {(anomaly.score * 100).toFixed(0)}%</span>
							</div>
							<div class="anomaly-desc">{anomaly.description}</div>
							<div class="anomaly-meta">
								<span>Baseline: {anomaly.baseline.toFixed(1)}</span>
								<span>Observed: {anomaly.observed.toFixed(1)}</span>
								<span>Detected: {formatTimestamp(anomaly.detected_at)}</span>
							</div>
						</div>
					{/each}
				</div>
			</div>
		{/if}
	</div>

	<!-- Message Detail Modal -->
	{#if selectedMessage}
		<div class="modal-overlay" on:click={() => selectedMessage = null}>
			<div class="modal modal-large" on:click|stopPropagation>
				<div class="modal-header">
					<span class="modal-icon">📝</span>
					<h3>LOG DETAILS</h3>
					<button class="close-btn" on:click={() => selectedMessage = null}>✕</button>
				</div>
				<div class="detail-grid">
					<div class="detail-row"><span class="detail-label">ID</span><span class="detail-value mono">{selectedMessage.id}</span></div>
					<div class="detail-row"><span class="detail-label">TIMESTAMP</span><span class="detail-value">{formatTimestamp(selectedMessage.timestamp)}</span></div>
					<div class="detail-row"><span class="detail-label">SOURCE</span><span class="detail-value mono">{selectedMessage.source}:{selectedMessage.source_port}</span></div>
					<div class="detail-row"><span class="detail-label">SEVERITY</span><span class="log-severity" style="--sev-color: {getSeverityColor(selectedMessage.severity)}">{selectedMessage.severity}</span></div>
					<div class="detail-row"><span class="detail-label">FACILITY</span><span class="detail-value">{selectedMessage.facility}</span></div>
					{#if selectedMessage.hostname}<div class="detail-row"><span class="detail-label">HOSTNAME</span><span class="detail-value mono">{selectedMessage.hostname}</span></div>{/if}
					{#if selectedMessage.app_name}<div class="detail-row"><span class="detail-label">APP</span><span class="detail-value">{selectedMessage.app_name}</span></div>{/if}
				</div>
				<div class="message-box">
					<label>MESSAGE</label>
					<div class="message-content">{selectedMessage.message}</div>
				</div>
				{#if selectedMessage.raw}
					<div class="message-box">
						<label>RAW</label>
						<div class="message-raw">{selectedMessage.raw}</div>
					</div>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	/* Base */
	.page { min-height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

	/* Cyber Background */
	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%); background-size: 50px 50px; }
	.log-cascade { position: absolute; inset: 0; overflow: hidden; }
	.log-line { position: absolute; left: calc(var(--line-index) * 6% + 3%); animation: logFall 10s linear infinite; animation-delay: calc(var(--line-index) * 0.5s); }
	.log-char { font-family: 'Share Tech Mono', monospace; font-size: 0.6rem; color: rgba(0, 255, 136, 0.3); }
	@keyframes logFall { 0% { top: -20px; opacity: 0; } 10% { opacity: 0.5; } 90% { opacity: 0.5; } 100% { top: 100%; opacity: 0; } }
	.scan-line { position: absolute; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.3), transparent); animation: scanMove 4s linear infinite; }
	@keyframes scanMove { 0% { top: 0; } 100% { top: 100%; } }

	/* Header */
	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ff88, #00ffff, #00ff88, transparent); box-shadow: 0 0 20px #00ff88; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 1rem 2rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 136, 0.05); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #00ff88; text-decoration: none; font-size: 0.75rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 136, 0.15); border-color: #00ff88; box-shadow: 0 0 15px rgba(0, 255, 136, 0.3); }
	.title-group { display: flex; align-items: center; gap: 1rem; flex: 1; }
	.log-icon { width: 45px; height: 45px; }
	.log-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(0, 255, 136, 0.6)); }
	.page-title { font-size: 1.5rem; font-weight: 900; letter-spacing: 4px; margin: 0; background: linear-gradient(135deg, #00ff88, #00ffff); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.55rem; letter-spacing: 3px; color: #666; display: block; margin-top: 2px; }

	.header-controls { display: flex; align-items: center; gap: 1rem; }
	.status-indicator { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; background: rgba(100, 100, 100, 0.2); border: 1px solid rgba(100, 100, 100, 0.3); border-radius: 20px; }
	.status-indicator.running { background: rgba(0, 255, 136, 0.1); border-color: rgba(0, 255, 136, 0.3); }
	.status-dot { width: 8px; height: 8px; border-radius: 50%; background: #666; }
	.status-indicator.running .status-dot { background: #00ff88; box-shadow: 0 0 10px #00ff88; animation: dotPulse 1s ease-in-out infinite; }
	@keyframes dotPulse { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.3); } }
	.status-text { font-size: 0.65rem; letter-spacing: 1px; color: #888; }
	.status-indicator.running .status-text { color: #00ff88; }

	.control-btn { padding: 0.4rem 0.8rem; border-radius: 6px; font-family: inherit; font-size: 0.7rem; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.control-btn.start { background: rgba(0, 255, 136, 0.15); border: 1px solid #00ff88; color: #00ff88; }
	.control-btn.start:hover { background: rgba(0, 255, 136, 0.25); box-shadow: 0 0 15px rgba(0, 255, 136, 0.3); }
	.control-btn.stop { background: rgba(255, 170, 0, 0.15); border: 1px solid #ffaa00; color: #ffaa00; }
	.control-btn.stop:hover { background: rgba(255, 170, 0, 0.25); box-shadow: 0 0 15px rgba(255, 170, 0, 0.3); }

	/* Tabs */
	.tabs { display: flex; gap: 0.25rem; padding: 0 2rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(0, 255, 136, 0.1); }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.tab:hover { color: #888; }
	.tab.active { color: #00ff88; text-shadow: 0 0 10px #00ff88; }
	.tab-icon { font-size: 0.9rem; }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ff88; box-shadow: 0 0 10px #00ff88; opacity: 0; transition: opacity 0.3s ease; }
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

	/* Stats Grid */
	.stats-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 1rem; margin-bottom: 1.5rem; }
	.stat-card { position: relative; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.25rem; text-align: center; animation: cardFade 0.4s ease-out forwards; animation-delay: calc(var(--stat-index) * 0.1s); opacity: 0; overflow: hidden; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
	.stat-glow { position: absolute; top: 0; left: 0; right: 0; height: 3px; background: var(--stat-color); box-shadow: 0 0 15px var(--stat-color); }
	.stat-icon { position: absolute; top: 0.75rem; right: 0.75rem; font-size: 1.25rem; opacity: 0.3; }
	.stat-value { font-size: 1.75rem; font-weight: 900; color: var(--stat-color); text-shadow: 0 0 20px var(--stat-color); }
	.stat-label { font-size: 0.55rem; letter-spacing: 1px; color: #666; margin-top: 0.25rem; }

	/* Dashboard Grid */
	.dashboard-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 1.5rem; }

	/* Panels */
	.panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 136, 0.1); border-radius: 12px; overflow: hidden; margin-bottom: 1.5rem; }
	.panel-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 136, 0.05); border-bottom: 1px solid rgba(0, 255, 136, 0.1); }
	.panel-icon { font-size: 1rem; }
	.panel-title { flex: 1; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; color: #00ff88; margin: 0; }

	/* Breakdown List */
	.breakdown-list { padding: 0.75rem; }
	.breakdown-item { display: flex; align-items: center; gap: 0.75rem; padding: 0.5rem 0.75rem; border-radius: 6px; animation: itemFade 0.3s ease-out forwards; animation-delay: calc(var(--item-index) * 0.03s); opacity: 0; }
	@keyframes itemFade { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.breakdown-item:hover { background: rgba(0, 255, 136, 0.05); }
	.severity-badge, .log-severity { padding: 0.2rem 0.5rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--sev-color); border-radius: 4px; font-size: 0.65rem; font-weight: 600; color: var(--sev-color); text-transform: uppercase; letter-spacing: 1px; min-width: 70px; text-align: center; }
	.breakdown-bar { flex: 1; height: 6px; background: rgba(255, 255, 255, 0.05); border-radius: 3px; overflow: hidden; }
	.bar-fill { height: 100%; border-radius: 3px; transition: width 0.5s ease; }
	.breakdown-count { font-size: 0.85rem; color: #00ff88; font-weight: 600; min-width: 60px; text-align: right; }
	.source-name, .hostname-name { flex: 1; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; color: #00ffff; }

	/* Search */
	.search-section { margin-bottom: 1.5rem; }
	.search-bar { display: flex; gap: 1rem; margin-bottom: 1rem; }
	.search-input-wrapper { flex: 1; position: relative; }
	.search-icon { position: absolute; left: 1rem; top: 50%; transform: translateY(-50%); font-size: 1rem; }
	.search-input { width: 100%; padding: 0.75rem 1rem 0.75rem 3rem; background: rgba(0, 0, 0, 0.4); border: 2px solid rgba(0, 255, 136, 0.3); border-radius: 8px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 1rem; outline: none; transition: all 0.3s ease; }
	.search-input:focus { border-color: #00ff88; box-shadow: 0 0 20px rgba(0, 255, 136, 0.3); }
	.search-btn { padding: 0.75rem 2rem; background: rgba(0, 255, 136, 0.15); border: 2px solid #00ff88; border-radius: 8px; color: #00ff88; font-family: inherit; font-size: 0.85rem; font-weight: 700; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.search-btn:hover:not(:disabled) { background: rgba(0, 255, 136, 0.25); box-shadow: 0 0 20px rgba(0, 255, 136, 0.4); }
	.btn-spinner { width: 16px; height: 16px; border: 2px solid rgba(0, 255, 136, 0.3); border-top-color: #00ff88; border-radius: 50%; animation: spin 0.8s linear infinite; display: inline-block; }
	@keyframes spin { to { transform: rotate(360deg); } }

	/* Filters */
	.filters { margin-bottom: 1rem; }
	.filter-label { font-size: 0.6rem; letter-spacing: 2px; color: #666; display: block; margin-bottom: 0.5rem; }
	.filter-chips { display: flex; flex-wrap: wrap; gap: 0.5rem; }
	.chip { padding: 0.3rem 0.75rem; background: transparent; border: 1px solid var(--chip-color, #666); border-radius: 20px; font-family: inherit; font-size: 0.7rem; color: var(--chip-color, #666); cursor: pointer; transition: all 0.2s ease; }
	.chip:hover { background: rgba(255, 255, 255, 0.05); }
	.chip.selected { background: var(--chip-color); color: #000; }

	/* Results */
	.results-info { font-size: 0.85rem; color: #666; margin-bottom: 1rem; }
	.result-count { color: #00ff88; font-weight: 600; }
	.result-time { color: #00ffff; }

	/* Log List */
	.log-list { display: flex; flex-direction: column; gap: 0.5rem; }
	.log-item { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 136, 0.1); border-radius: 8px; padding: 0.75rem 1rem; cursor: pointer; transition: all 0.2s ease; animation: logFade 0.3s ease-out forwards; animation-delay: calc(var(--log-index) * 0.02s); opacity: 0; }
	@keyframes logFade { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.log-item:hover { background: rgba(0, 255, 136, 0.05); border-color: rgba(0, 255, 136, 0.3); }
	.log-header { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 0.5rem; flex-wrap: wrap; }
	.log-timestamp { font-size: 0.75rem; color: #666; }
	.log-source { font-family: 'Share Tech Mono', monospace; font-size: 0.8rem; color: #00ffff; }
	.log-hostname { font-size: 0.75rem; color: #ff00ff; }
	.log-app { font-size: 0.75rem; color: #ffaa00; background: rgba(255, 170, 0, 0.1); padding: 0.1rem 0.4rem; border-radius: 4px; }
	.log-message { font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; color: #e0e0e0; line-height: 1.4; }

	/* Toolbar */
	.toolbar { display: flex; gap: 0.75rem; margin-bottom: 1rem; }
	.add-btn { padding: 0.6rem 1.25rem; background: rgba(0, 255, 136, 0.15); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.add-btn:hover { background: rgba(0, 255, 136, 0.25); box-shadow: 0 0 20px rgba(0, 255, 136, 0.3); }

	/* Input Cards */
	.inputs-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 1rem; }
	.input-card { position: relative; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 12px; padding: 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	.input-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.75rem; }
	.input-name { font-weight: 600; color: #fff; }
	.input-status { display: flex; align-items: center; gap: 0.4rem; padding: 0.2rem 0.6rem; background: rgba(100, 100, 100, 0.2); border-radius: 12px; font-size: 0.6rem; letter-spacing: 1px; color: #888; }
	.input-status.enabled { background: rgba(0, 255, 136, 0.1); color: #00ff88; }
	.input-status .status-dot { width: 6px; height: 6px; }
	.input-status.enabled .status-dot { background: #00ff88; box-shadow: 0 0 6px #00ff88; }
	.input-details { display: flex; flex-direction: column; gap: 0.4rem; }
	.input-detail { display: flex; justify-content: space-between; font-size: 0.8rem; }
	.input-detail .label { color: #555; }
	.input-detail .value { color: #888; }
	.input-detail .value.address { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.remove-btn { position: absolute; top: 0.75rem; right: 0.75rem; background: transparent; border: 1px solid rgba(255, 68, 102, 0.3); border-radius: 6px; padding: 0.3rem 0.5rem; font-size: 0.85rem; cursor: pointer; opacity: 0.6; transition: all 0.2s ease; }
	.remove-btn:hover { opacity: 1; background: rgba(255, 68, 102, 0.1); box-shadow: 0 0 10px rgba(255, 68, 102, 0.3); }

	/* Alert Cards */
	.alerts-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 1rem; margin-bottom: 1.5rem; }
	.alert-card { position: relative; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(255, 68, 102, 0.1); border-radius: 12px; padding: 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	.alert-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
	.alert-name { font-weight: 600; color: #ff6b6b; }
	.alert-desc { font-size: 0.8rem; color: #666; margin: 0.5rem 0; }
	.alert-meta { display: flex; flex-wrap: wrap; gap: 0.75rem; font-size: 0.7rem; color: #555; }

	/* Toggle */
	.toggle { position: relative; display: inline-block; width: 40px; height: 20px; }
	.toggle input { opacity: 0; width: 0; height: 0; }
	.toggle-slider { position: absolute; cursor: pointer; inset: 0; background-color: #333; transition: 0.3s; border-radius: 20px; }
	.toggle-slider:before { position: absolute; content: ""; height: 16px; width: 16px; left: 2px; bottom: 2px; background-color: #666; transition: 0.3s; border-radius: 50%; }
	.toggle input:checked + .toggle-slider { background-color: rgba(0, 255, 136, 0.3); }
	.toggle input:checked + .toggle-slider:before { transform: translateX(20px); background-color: #00ff88; box-shadow: 0 0 8px #00ff88; }

	/* Events */
	.events-panel { border-color: rgba(255, 170, 0, 0.1); }
	.events-panel .panel-header { background: rgba(255, 170, 0, 0.05); border-bottom-color: rgba(255, 170, 0, 0.1); }
	.events-panel .panel-title { color: #ffaa00; }
	.events-list { padding: 0.75rem; }
	.event-item { display: flex; align-items: center; gap: 1rem; padding: 0.6rem 0.75rem; border-radius: 6px; animation: itemFade 0.3s ease-out forwards; animation-delay: calc(var(--item-index) * 0.03s); opacity: 0; }
	.event-item:hover { background: rgba(255, 170, 0, 0.05); }
	.event-name { flex: 1; font-weight: 500; color: #fff; }
	.event-time { font-size: 0.75rem; color: #666; }
	.event-status { padding: 0.2rem 0.5rem; background: rgba(255, 170, 0, 0.15); border: 1px solid rgba(255, 170, 0, 0.3); border-radius: 4px; font-size: 0.65rem; font-weight: 600; color: #ffaa00; }
	.event-status.ack { background: rgba(0, 255, 136, 0.1); border-color: rgba(0, 255, 136, 0.3); color: #00ff88; }

	/* Patterns */
	.patterns-list, .anomalies-list { padding: 0.75rem; display: flex; flex-direction: column; gap: 0.5rem; }
	.pattern-card { background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 8px; padding: 0.75rem 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.03s); opacity: 0; }
	.pattern-template { font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; color: #00ffff; margin-bottom: 0.5rem; word-break: break-all; }
	.pattern-stats { display: flex; flex-wrap: wrap; gap: 1rem; font-size: 0.7rem; color: #666; }

	/* Anomalies */
	.anomalies-panel { border-color: rgba(255, 68, 102, 0.1); }
	.anomalies-panel .panel-header { background: rgba(255, 68, 102, 0.05); border-bottom-color: rgba(255, 68, 102, 0.1); }
	.anomalies-panel .panel-title { color: #ff6b6b; }
	.anomaly-card { background: rgba(255, 68, 102, 0.05); border: 1px solid rgba(255, 68, 102, 0.2); border-radius: 8px; padding: 0.75rem 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	.anomaly-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
	.anomaly-type { font-weight: 600; color: #ff6b6b; }
	.anomaly-score { font-size: 0.8rem; color: #ffaa00; }
	.anomaly-desc { font-size: 0.85rem; color: #e0e0e0; margin-bottom: 0.5rem; }
	.anomaly-meta { display: flex; flex-wrap: wrap; gap: 1rem; font-size: 0.7rem; color: #666; }

	/* Modal */
	.modal-overlay { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.8); backdrop-filter: blur(5px); display: flex; align-items: center; justify-content: center; z-index: 1000; }
	.modal { background: rgba(15, 15, 25, 0.98); border: 1px solid rgba(0, 255, 136, 0.3); border-radius: 16px; width: 90%; max-width: 500px; max-height: 90vh; overflow-y: auto; box-shadow: 0 0 50px rgba(0, 255, 136, 0.2); }
	.modal-large { max-width: 700px; }
	.modal-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 136, 0.05); border-bottom: 1px solid rgba(0, 255, 136, 0.1); }
	.modal-icon { font-size: 1.25rem; }
	.modal-header h3 { flex: 1; font-size: 0.9rem; letter-spacing: 2px; color: #00ff88; margin: 0; }
	.close-btn { background: transparent; border: none; color: #666; font-size: 1.2rem; cursor: pointer; transition: color 0.2s ease; }
	.close-btn:hover { color: #fff; }
	.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; padding: 1.25rem; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group.full { grid-column: span 2; }
	.form-group label { font-size: 0.6rem; letter-spacing: 2px; color: #666; }
	.cyber-input, .cyber-select { padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.9rem; outline: none; transition: all 0.2s ease; }
	.cyber-input:focus, .cyber-select:focus { border-color: #00ff88; box-shadow: 0 0 15px rgba(0, 255, 136, 0.2); }
	.cyber-select { cursor: pointer; }
	.cyber-select option { background: #0a0a15; }
	.modal-actions { display: flex; gap: 0.75rem; justify-content: flex-end; padding: 0 1.25rem 1.25rem; }
	.submit-btn { padding: 0.6rem 1.5rem; background: rgba(0, 255, 136, 0.2); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.submit-btn:hover:not(:disabled) { background: rgba(0, 255, 136, 0.3); box-shadow: 0 0 20px rgba(0, 255, 136, 0.4); }
	.cancel-btn { padding: 0.6rem 1rem; background: transparent; border: 1px solid rgba(255, 255, 255, 0.2); border-radius: 6px; color: #888; font-family: inherit; font-size: 0.75rem; cursor: pointer; transition: all 0.2s ease; }
	.cancel-btn:hover { border-color: rgba(255, 255, 255, 0.4); color: #fff; }

	/* Message Detail */
	.detail-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; padding: 1.25rem; }
	.detail-row { display: flex; flex-direction: column; gap: 0.2rem; }
	.detail-label { font-size: 0.6rem; letter-spacing: 1px; color: #555; }
	.detail-value { font-size: 0.9rem; color: #e0e0e0; }
	.detail-value.mono { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.message-box { padding: 0 1.25rem 1.25rem; }
	.message-box label { display: block; font-size: 0.6rem; letter-spacing: 1px; color: #555; margin-bottom: 0.5rem; }
	.message-content, .message-raw { background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 136, 0.1); border-radius: 8px; padding: 0.75rem 1rem; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; color: #00ff88; line-height: 1.5; overflow-x: auto; white-space: pre-wrap; word-break: break-all; }
	.message-raw { color: #888; }

	/* Responsive */
	@media (max-width: 768px) {
		.header-content { flex-wrap: wrap; padding: 1rem; }
		.title-group { order: -1; width: 100%; margin-bottom: 0.5rem; }
		.header-controls { width: 100%; justify-content: flex-end; }
		.content { padding: 1rem; }
		.tabs { padding: 0 1rem; }
		.tab { padding: 0.6rem 0.75rem; }
		.tab-text { display: none; }
		.dashboard-grid { grid-template-columns: 1fr; }
		.search-bar { flex-direction: column; }
		.search-btn { width: 100%; }
		.form-grid { grid-template-columns: 1fr; }
		.form-group.full { grid-column: span 1; }
		.detail-grid { grid-template-columns: 1fr; }
	}
</style>
