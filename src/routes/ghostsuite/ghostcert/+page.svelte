<script lang="ts">
	import { onMount } from 'svelte';
	import api, {
		type CertEndpoint,
		type Certificate,
		type CertificateAlert,
		type CertStats,
		type QuickScanResult,
		type CipherSuiteInfo
	} from '$lib/api/ghostsuite';

	// State
	let activeTab = 'dashboard';
	let loading = false;
	let error: string | null = null;

	// Dashboard data
	let stats: CertStats | null = null;
	let alerts: CertificateAlert[] = [];
	let expiringCerts: Certificate[] = [];

	// Endpoints
	let endpoints: CertEndpoint[] = [];
	let showAddEndpoint = false;
	let newEndpoint = { hostname: '', port: 443, name: '', description: '' };

	// Certificates
	let certificates: Certificate[] = [];
	let selectedCert: Certificate | null = null;

	// Scanner
	let scanHostname = '';
	let scanPort = 443;
	let scanResult: QuickScanResult | null = null;
	let scanning = false;

	// Parser
	let pemInput = '';
	let parsedCert: Certificate | null = null;
	let parsing = false;

	// Cipher analyzer
	let cipherName = '';
	let cipherResult: CipherSuiteInfo | null = null;
	let recommendedCiphers: CipherSuiteInfo[] = [];

	onMount(async () => {
		await loadDashboard();
	});

	async function loadDashboard() {
		loading = true;
		error = null;
		try {
			const [statsRes, alertsRes, expiringRes] = await Promise.all([
				api.ghostcert.getStats(),
				api.ghostcert.getAlerts(),
				api.ghostcert.getExpiringCertificates(30)
			]);
			stats = statsRes;
			alerts = alertsRes;
			expiringCerts = expiringRes;
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load dashboard';
		} finally {
			loading = false;
		}
	}

	async function loadEndpoints() {
		loading = true;
		error = null;
		try {
			endpoints = await api.ghostcert.getEndpoints();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load endpoints';
		} finally {
			loading = false;
		}
	}

	async function loadCertificates() {
		loading = true;
		error = null;
		try {
			certificates = await api.ghostcert.getCertificates();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load certificates';
		} finally {
			loading = false;
		}
	}

	async function addEndpoint() {
		if (!newEndpoint.hostname) return;
		loading = true;
		try {
			await api.ghostcert.addEndpoint({
				hostname: newEndpoint.hostname,
				port: newEndpoint.port,
				name: newEndpoint.name || undefined,
				description: newEndpoint.description || undefined
			});
			showAddEndpoint = false;
			newEndpoint = { hostname: '', port: 443, name: '', description: '' };
			await loadEndpoints();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to add endpoint';
		} finally {
			loading = false;
		}
	}

	async function deleteEndpoint(id: string) {
		if (!confirm('Delete this endpoint?')) return;
		try {
			await api.ghostcert.deleteEndpoint(id);
			await loadEndpoints();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete endpoint';
		}
	}

	async function scanEndpoint() {
		if (!scanHostname) return;
		scanning = true;
		scanResult = null;
		error = null;
		try {
			scanResult = await api.ghostcert.quickScan(scanHostname, scanPort);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Scan failed';
		} finally {
			scanning = false;
		}
	}

	async function parseCertificate() {
		if (!pemInput) return;
		parsing = true;
		parsedCert = null;
		error = null;
		try {
			parsedCert = await api.ghostcert.parseCertificate(pemInput);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Parse failed';
		} finally {
			parsing = false;
		}
	}

	async function importCertificate() {
		if (!pemInput) return;
		loading = true;
		try {
			await api.ghostcert.importCertificate(pemInput);
			pemInput = '';
			parsedCert = null;
			await loadCertificates();
			activeTab = 'certificates';
		} catch (e) {
			error = e instanceof Error ? e.message : 'Import failed';
		} finally {
			loading = false;
		}
	}

	async function analyzeCipher() {
		if (!cipherName) return;
		try {
			cipherResult = await api.ghostcert.analyzeCipher(cipherName);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Analysis failed';
		}
	}

	async function loadRecommendedCiphers() {
		try {
			recommendedCiphers = await api.ghostcert.getRecommendedCiphers();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load ciphers';
		}
	}

	async function acknowledgeAlert(id: string) {
		try {
			await api.ghostcert.acknowledgeAlert(id);
			await loadDashboard();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to acknowledge';
		}
	}

	function switchTab(tab: string) {
		activeTab = tab;
		error = null;
		if (tab === 'dashboard') loadDashboard();
		else if (tab === 'endpoints') loadEndpoints();
		else if (tab === 'certificates') loadCertificates();
		else if (tab === 'ciphers') loadRecommendedCiphers();
	}

	function formatDate(dateStr: string | null): string {
		if (!dateStr) return 'N/A';
		return new Date(dateStr).toLocaleDateString();
	}

	function getExpiryStatus(days: number): 'expired' | 'critical' | 'warning' | 'ok' {
		if (days < 0) return 'expired';
		if (days < 14) return 'critical';
		if (days < 30) return 'warning';
		return 'ok';
	}

	function getGradeClass(grade: string | null): string {
		if (!grade) return '';
		if (grade === 'A+' || grade === 'A') return 'grade-a';
		if (grade === 'B' || grade === 'C') return 'grade-b';
		return 'grade-f';
	}

	const tabIcons: Record<string, string> = {
		dashboard: '📊',
		endpoints: '🌐',
		certificates: '📜',
		scanner: '🔍',
		parser: '🔓',
		ciphers: '🔐'
	};
</script>

<svelte:head>
	<title>GhostCert - Certificate Management</title>
</svelte:head>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="lock-pattern"></div>
		<div class="data-streams">
			{#each Array(10) as _, i}
				<div class="stream" style="--stream-index: {i}"></div>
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
				<div class="lock-icon">
					<svg viewBox="0 0 100 120" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="lockGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff">
									<animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="3s" repeatCount="indefinite"/>
								</stop>
								<stop offset="100%" style="stop-color:#00ff88">
									<animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="3s" repeatCount="indefinite"/>
								</stop>
							</linearGradient>
						</defs>
						<path d="M25 45 L25 30 C25 15 37.5 5 50 5 C62.5 5 75 15 75 30 L75 45" fill="none" stroke="url(#lockGrad)" stroke-width="6" stroke-linecap="round"/>
						<rect x="15" y="45" width="70" height="55" rx="8" fill="url(#lockGrad)"/>
						<circle cx="50" cy="72" r="8" fill="#0a0a0f"/>
						<rect x="47" y="75" width="6" height="15" rx="2" fill="#0a0a0f"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST CERT</h1>
					<span class="page-subtitle">TLS/SSL CERTIFICATE MONITORING & ANALYSIS</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['dashboard', 'endpoints', 'certificates', 'scanner', 'parser', 'ciphers'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => switchTab(tab)}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab.toUpperCase()}</span>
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
			<button class="error-close" on:click={() => error = null}>✕</button>
		</div>
	{/if}

	<!-- Main Content -->
	<div class="content">
		{#if loading}
			<div class="loading-state">
				<div class="spinner"></div>
				<span class="loading-text">LOADING...</span>
			</div>
		{:else}
			<!-- Dashboard Tab -->
			{#if activeTab === 'dashboard'}
				<div class="dashboard">
					<!-- Stats Grid -->
					{#if stats}
						<div class="stats-grid">
							<div class="stat-card" style="--stat-color: #00ffff; --stat-index: 0">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.total_endpoints}</div>
								<div class="stat-label">ENDPOINTS</div>
								<div class="stat-icon">🌐</div>
							</div>
							<div class="stat-card" style="--stat-color: #00ff88; --stat-index: 1">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.total_certificates}</div>
								<div class="stat-label">CERTIFICATES</div>
								<div class="stat-icon">📜</div>
							</div>
							<div class="stat-card" style="--stat-color: #ffaa00; --stat-index: 2">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.expiring_soon}</div>
								<div class="stat-label">EXPIRING SOON</div>
								<div class="stat-icon">⏰</div>
							</div>
							<div class="stat-card" style="--stat-color: #ff4466; --stat-index: 3">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.expired}</div>
								<div class="stat-label">EXPIRED</div>
								<div class="stat-icon">💀</div>
								{#if stats.expired > 0}
									<div class="stat-alert"></div>
								{/if}
							</div>
							<div class="stat-card" style="--stat-color: #ff8800; --stat-index: 4">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.self_signed}</div>
								<div class="stat-label">SELF-SIGNED</div>
								<div class="stat-icon">✍️</div>
							</div>
							<div class="stat-card" style="--stat-color: #ff4466; --stat-index: 5">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.weak_key}</div>
								<div class="stat-label">WEAK KEYS</div>
								<div class="stat-icon">🔓</div>
							</div>
							<div class="stat-card" style="--stat-color: #ff00ff; --stat-index: 6">
								<div class="stat-glow"></div>
								<div class="stat-value">{stats.unacknowledged_alerts}</div>
								<div class="stat-label">ALERTS</div>
								<div class="stat-icon">🚨</div>
								{#if stats.unacknowledged_alerts > 0}
									<div class="stat-alert"></div>
								{/if}
							</div>
						</div>
					{/if}

					<!-- Alerts Section -->
					{#if alerts.length > 0}
						<div class="panel alerts-panel">
							<div class="panel-header">
								<span class="panel-icon">🚨</span>
								<h3 class="panel-title">ACTIVE ALERTS</h3>
								<span class="alert-count">{alerts.length}</span>
							</div>
							<div class="alerts-list">
								{#each alerts.slice(0, 5) as alert, i}
									<div class="alert-item" style="--alert-index: {i}">
										<span class="severity-badge severity-{alert.severity.toLowerCase()}">{alert.severity}</span>
										<span class="alert-message">{alert.message}</span>
										<button class="ack-btn" on:click={() => acknowledgeAlert(alert.id)}>ACK</button>
										<div class="alert-glow"></div>
									</div>
								{/each}
							</div>
						</div>
					{/if}

					<!-- Expiring Certificates -->
					{#if expiringCerts.length > 0}
						<div class="panel">
							<div class="panel-header">
								<span class="panel-icon">⏰</span>
								<h3 class="panel-title">EXPIRING CERTIFICATES (30 DAYS)</h3>
							</div>
							<div class="table-container">
								<table class="cyber-table">
									<thead>
										<tr>
											<th>SUBJECT</th>
											<th>ISSUER</th>
											<th>EXPIRES</th>
											<th>DAYS LEFT</th>
										</tr>
									</thead>
									<tbody>
										{#each expiringCerts as cert, i}
											<tr style="--row-index: {i}">
												<td class="subject-cell">{cert.subject_cn || 'Unknown'}</td>
												<td class="issuer-cell">{cert.issuer_cn || 'Unknown'}</td>
												<td>{formatDate(cert.not_after)}</td>
												<td>
													<span class="expiry-badge expiry-{getExpiryStatus(cert.days_until_expiry)}">
														{cert.days_until_expiry} days
													</span>
												</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						</div>
					{/if}
				</div>

			<!-- Endpoints Tab -->
			{:else if activeTab === 'endpoints'}
				<div class="endpoints-view">
					<div class="section-header">
						<h2 class="section-title">MONITORED ENDPOINTS</h2>
						<button class="add-btn" on:click={() => showAddEndpoint = !showAddEndpoint}>
							{showAddEndpoint ? '✕ CANCEL' : '+ ADD ENDPOINT'}
						</button>
					</div>

					{#if showAddEndpoint}
						<div class="form-card">
							<div class="form-grid">
								<div class="form-group">
									<label class="form-label">HOSTNAME *</label>
									<input type="text" class="cyber-input" bind:value={newEndpoint.hostname} placeholder="example.com" />
								</div>
								<div class="form-group">
									<label class="form-label">PORT</label>
									<input type="number" class="cyber-input" bind:value={newEndpoint.port} />
								</div>
								<div class="form-group">
									<label class="form-label">NAME</label>
									<input type="text" class="cyber-input" bind:value={newEndpoint.name} placeholder="Friendly name" />
								</div>
								<div class="form-group">
									<button class="submit-btn" on:click={addEndpoint}>ADD</button>
								</div>
							</div>
						</div>
					{/if}

					<div class="panel">
						{#if endpoints.length === 0}
							<div class="empty-state">
								<span class="empty-icon">🌐</span>
								<span class="empty-text">No endpoints configured</span>
							</div>
						{:else}
							<div class="table-container">
								<table class="cyber-table">
									<thead>
										<tr>
											<th>HOSTNAME</th>
											<th>PORT</th>
											<th>NAME</th>
											<th>LAST SCAN</th>
											<th>GRADE</th>
											<th>ACTIONS</th>
										</tr>
									</thead>
									<tbody>
										{#each endpoints as ep, i}
											<tr style="--row-index: {i}">
												<td class="hostname-cell">{ep.hostname}</td>
												<td>{ep.port}</td>
												<td class="name-cell">{ep.name || '-'}</td>
												<td>{formatDate(ep.last_scan)}</td>
												<td>
													<span class="grade-badge {getGradeClass(ep.last_grade)}">{ep.last_grade || 'N/A'}</span>
												</td>
												<td>
													<button class="delete-btn" on:click={() => deleteEndpoint(ep.id)}>🗑️</button>
												</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				</div>

			<!-- Certificates Tab -->
			{:else if activeTab === 'certificates'}
				<div class="certificates-view">
					<div class="section-header">
						<h2 class="section-title">STORED CERTIFICATES</h2>
					</div>

					<div class="panel">
						{#if certificates.length === 0}
							<div class="empty-state">
								<span class="empty-icon">📜</span>
								<span class="empty-text">No certificates stored</span>
							</div>
						{:else}
							<div class="table-container">
								<table class="cyber-table clickable">
									<thead>
										<tr>
											<th>SUBJECT</th>
											<th>ISSUER</th>
											<th>VALID FROM</th>
											<th>EXPIRES</th>
											<th>DAYS LEFT</th>
											<th>KEY</th>
										</tr>
									</thead>
									<tbody>
										{#each certificates as cert, i}
											<tr style="--row-index: {i}" on:click={() => selectedCert = cert}>
												<td class="subject-cell">{cert.subject_cn || 'Unknown'}</td>
												<td class="issuer-cell">{cert.issuer_cn || 'Unknown'}</td>
												<td>{formatDate(cert.not_before)}</td>
												<td>{formatDate(cert.not_after)}</td>
												<td>
													<span class="expiry-badge expiry-{getExpiryStatus(cert.days_until_expiry)}">
														{cert.days_until_expiry}
													</span>
												</td>
												<td class="key-cell">{cert.key_algorithm} {cert.key_size}-bit</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				</div>

				<!-- Certificate Detail Modal -->
				{#if selectedCert}
					<div class="modal-overlay" on:click={() => selectedCert = null}>
						<div class="modal" on:click|stopPropagation>
							<div class="modal-header">
								<span class="modal-icon">📜</span>
								<h3 class="modal-title">CERTIFICATE DETAILS</h3>
								<button class="modal-close" on:click={() => selectedCert = null}>✕</button>
							</div>
							<div class="modal-content">
								<div class="detail-grid">
									<div class="detail-section">
										<h4 class="detail-title">SUBJECT</h4>
										<div class="detail-box">
											<div class="detail-row"><span class="detail-label">CN:</span> {selectedCert.subject_cn || 'N/A'}</div>
											<div class="detail-row"><span class="detail-label">O:</span> {selectedCert.subject?.organization || 'N/A'}</div>
											<div class="detail-row"><span class="detail-label">OU:</span> {selectedCert.subject?.organizational_unit || 'N/A'}</div>
										</div>
									</div>
									<div class="detail-section">
										<h4 class="detail-title">ISSUER</h4>
										<div class="detail-box">
											<div class="detail-row"><span class="detail-label">CN:</span> {selectedCert.issuer_cn || 'N/A'}</div>
											<div class="detail-row"><span class="detail-label">O:</span> {selectedCert.issuer?.organization || 'N/A'}</div>
											<div class="detail-row"><span class="detail-label">OU:</span> {selectedCert.issuer?.organizational_unit || 'N/A'}</div>
										</div>
									</div>
									<div class="detail-section">
										<h4 class="detail-title">VALIDITY</h4>
										<div class="detail-box">
											<div class="detail-row"><span class="detail-label">Not Before:</span> {formatDate(selectedCert.not_before)}</div>
											<div class="detail-row"><span class="detail-label">Not After:</span> {formatDate(selectedCert.not_after)}</div>
											<div class="detail-row expiry-{getExpiryStatus(selectedCert.days_until_expiry)}">
												<span class="detail-label">Days Left:</span> {selectedCert.days_until_expiry}
											</div>
										</div>
									</div>
									<div class="detail-section">
										<h4 class="detail-title">KEY INFO</h4>
										<div class="detail-box">
											<div class="detail-row"><span class="detail-label">Algorithm:</span> {selectedCert.key_algorithm}</div>
											<div class="detail-row"><span class="detail-label">Size:</span> {selectedCert.key_size} bits</div>
											<div class="detail-row"><span class="detail-label">Signature:</span> {selectedCert.signature_algorithm}</div>
										</div>
									</div>
								</div>
								{#if selectedCert.san_dns_names?.length > 0}
									<div class="detail-section full-width">
										<h4 class="detail-title">SUBJECT ALTERNATIVE NAMES</h4>
										<div class="san-box">{selectedCert.san_dns_names.join(', ')}</div>
									</div>
								{/if}
								<div class="detail-section full-width">
									<h4 class="detail-title">FINGERPRINT (SHA-256)</h4>
									<div class="fingerprint-box">{selectedCert.fingerprint_sha256}</div>
								</div>
							</div>
						</div>
					</div>
				{/if}

			<!-- Scanner Tab -->
			{:else if activeTab === 'scanner'}
				<div class="scanner-view">
					<div class="panel">
						<div class="panel-header">
							<span class="panel-icon">🔍</span>
							<h3 class="panel-title">QUICK TLS SCANNER</h3>
						</div>
						<div class="scanner-input">
							<input type="text" class="cyber-input hostname-input" bind:value={scanHostname} placeholder="hostname (e.g., google.com)" />
							<input type="number" class="cyber-input port-input" bind:value={scanPort} placeholder="port" />
							<button class="scan-btn" on:click={scanEndpoint} disabled={scanning || !scanHostname}>
								{#if scanning}
									<span class="btn-spinner"></span>
									<span>SCANNING...</span>
								{:else}
									<span>🔍 SCAN</span>
								{/if}
							</button>
						</div>
					</div>

					{#if scanResult}
						<div class="panel scan-results">
							<div class="panel-header">
								<span class="panel-icon">📋</span>
								<h3 class="panel-title">SCAN RESULTS</h3>
							</div>
							<div class="results-grid">
								<div class="result-card">
									<div class="result-label">TARGET</div>
									<div class="result-value">{scanResult.hostname}:{scanResult.port}</div>
								</div>
								<div class="result-card">
									<div class="result-label">CONNECTED</div>
									<div class="result-value {scanResult.connected ? 'status-ok' : 'status-fail'}">
										{scanResult.connected ? '✓ YES' : '✕ NO'}
									</div>
								</div>
								<div class="result-card">
									<div class="result-label">CHAIN VALID</div>
									<div class="result-value {scanResult.chain_valid ? 'status-ok' : 'status-fail'}">
										{scanResult.chain_valid ? '✓ YES' : '✕ NO'}
									</div>
								</div>
							</div>

							{#if scanResult.error}
								<div class="scan-error">{scanResult.error}</div>
							{/if}

							{#if scanResult.chain_issues?.length > 0}
								<div class="chain-issues">
									<h4 class="issues-title">CHAIN ISSUES</h4>
									{#each scanResult.chain_issues as issue}
										<div class="issue-item">
											<span class="severity-badge severity-{issue.severity.toLowerCase()}">{issue.severity}</span>
											<span class="issue-message">{issue.message}</span>
										</div>
									{/each}
								</div>
							{/if}
						</div>
					{/if}
				</div>

			<!-- Parser Tab -->
			{:else if activeTab === 'parser'}
				<div class="parser-view">
					<div class="panel">
						<div class="panel-header">
							<span class="panel-icon">🔓</span>
							<h3 class="panel-title">CERTIFICATE PARSER</h3>
						</div>
						<textarea class="pem-input" bind:value={pemInput} placeholder="Paste PEM-encoded certificate here..."></textarea>
						<div class="parser-actions">
							<button class="parse-btn" on:click={parseCertificate} disabled={parsing || !pemInput}>
								{parsing ? 'PARSING...' : '🔍 PARSE'}
							</button>
							<button class="import-btn" on:click={importCertificate} disabled={!pemInput}>
								📥 IMPORT TO LIBRARY
							</button>
						</div>
					</div>

					{#if parsedCert}
						<div class="panel parsed-result">
							<div class="panel-header">
								<span class="panel-icon">📜</span>
								<h3 class="panel-title">PARSED CERTIFICATE</h3>
							</div>
							<div class="parsed-grid">
								<div class="parsed-item">
									<div class="parsed-label">SUBJECT CN</div>
									<div class="parsed-value">{parsedCert.subject_cn || 'N/A'}</div>
								</div>
								<div class="parsed-item">
									<div class="parsed-label">ISSUER CN</div>
									<div class="parsed-value">{parsedCert.issuer_cn || 'N/A'}</div>
								</div>
								<div class="parsed-item">
									<div class="parsed-label">VALID UNTIL</div>
									<div class="parsed-value">{formatDate(parsedCert.not_after)}</div>
								</div>
								<div class="parsed-item">
									<div class="parsed-label">DAYS UNTIL EXPIRY</div>
									<div class="parsed-value expiry-{getExpiryStatus(parsedCert.days_until_expiry)}">
										{parsedCert.days_until_expiry} days
									</div>
								</div>
								<div class="parsed-item">
									<div class="parsed-label">KEY</div>
									<div class="parsed-value">{parsedCert.key_algorithm} {parsedCert.key_size}-bit</div>
								</div>
								<div class="parsed-item">
									<div class="parsed-label">SELF-SIGNED</div>
									<div class="parsed-value">{parsedCert.is_self_signed ? 'Yes' : 'No'}</div>
								</div>
							</div>
						</div>
					{/if}
				</div>

			<!-- Ciphers Tab -->
			{:else if activeTab === 'ciphers'}
				<div class="ciphers-view">
					<div class="panel">
						<div class="panel-header">
							<span class="panel-icon">🔐</span>
							<h3 class="panel-title">CIPHER SUITE ANALYZER</h3>
						</div>
						<div class="cipher-input">
							<input type="text" class="cyber-input" bind:value={cipherName} placeholder="Enter cipher suite name (e.g., TLS_AES_256_GCM_SHA384)" />
							<button class="analyze-btn" on:click={analyzeCipher} disabled={!cipherName}>ANALYZE</button>
						</div>
					</div>

					{#if cipherResult}
						<div class="panel cipher-result">
							<div class="panel-header">
								<span class="panel-icon">📊</span>
								<h3 class="panel-title">ANALYSIS: {cipherResult.name}</h3>
							</div>
							<div class="cipher-grid">
								<div class="cipher-item">
									<div class="cipher-label">PROTOCOL</div>
									<div class="cipher-value">{cipherResult.protocol}</div>
								</div>
								<div class="cipher-item">
									<div class="cipher-label">KEY EXCHANGE</div>
									<div class="cipher-value">{cipherResult.key_exchange}</div>
								</div>
								<div class="cipher-item">
									<div class="cipher-label">AUTHENTICATION</div>
									<div class="cipher-value">{cipherResult.authentication}</div>
								</div>
								<div class="cipher-item">
									<div class="cipher-label">ENCRYPTION</div>
									<div class="cipher-value">{cipherResult.encryption} ({cipherResult.encryption_bits}-bit)</div>
								</div>
								<div class="cipher-item">
									<div class="cipher-label">MAC</div>
									<div class="cipher-value">{cipherResult.mac}</div>
								</div>
								<div class="cipher-item">
									<div class="cipher-label">SECURITY</div>
									<div class="cipher-value {cipherResult.is_secure ? 'secure' : 'insecure'}">
										{cipherResult.is_secure ? '✓ SECURE' : '✕ INSECURE'}
									</div>
								</div>
							</div>
							{#if cipherResult.weaknesses?.length > 0}
								<div class="weaknesses">
									<h4 class="weaknesses-title">WEAKNESSES</h4>
									<ul class="weakness-list">
										{#each cipherResult.weaknesses as weakness}
											<li>{weakness}</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>
					{/if}

					{#if recommendedCiphers.length > 0}
						<div class="panel">
							<div class="panel-header">
								<span class="panel-icon">✓</span>
								<h3 class="panel-title">RECOMMENDED CIPHER SUITES</h3>
							</div>
							<div class="recommended-list">
								{#each recommendedCiphers as cipher, i}
									<div class="recommended-item" style="--item-index: {i}">
										<span class="cipher-name">{cipher.name}</span>
										<span class="cipher-spec">{cipher.encryption} {cipher.encryption_bits}-bit | {cipher.mac}</span>
									</div>
								{/each}
							</div>
						</div>
					{/if}
				</div>
			{/if}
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
			linear-gradient(90deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%),
			linear-gradient(0deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%);
		background-size: 50px 50px;
	}

	.lock-pattern {
		position: absolute;
		inset: 0;
		opacity: 0.02;
		background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='60' height='60' viewBox='0 0 60 60'%3E%3Cpath d='M30 10 L30 20 M20 20 L40 20 L40 45 L20 45 Z M30 30 L30 38' fill='none' stroke='%2300ff88' stroke-width='2'/%3E%3C/svg%3E");
	}

	.data-streams {
		position: absolute;
		inset: 0;
		overflow: hidden;
	}

	.stream {
		position: absolute;
		width: 2px;
		height: 100px;
		background: linear-gradient(180deg, transparent, #00ff88, transparent);
		left: calc(var(--stream-index) * 10% + 5%);
		animation: streamFlow 5s linear infinite;
		animation-delay: calc(var(--stream-index) * 0.4s);
		opacity: 0.3;
	}

	@keyframes streamFlow {
		0% { top: -100px; }
		100% { top: 100%; }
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
		background: linear-gradient(90deg, transparent, #00ff88, #00ffff, #00ff88, transparent);
		box-shadow: 0 0 20px #00ff88;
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
		background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.3), transparent);
	}

	.back-link {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 255, 136, 0.05);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 6px;
		color: #00ff88;
		text-decoration: none;
		font-size: 0.75rem;
		letter-spacing: 1px;
		transition: all 0.3s ease;
	}

	.back-link:hover {
		background: rgba(0, 255, 136, 0.15);
		border-color: #00ff88;
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.3);
	}

	.title-group {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.lock-icon {
		width: 40px;
		height: 48px;
		animation: lockPulse 3s ease-in-out infinite;
	}

	.lock-icon svg {
		width: 100%;
		height: 100%;
		filter: drop-shadow(0 0 10px rgba(0, 255, 136, 0.6));
	}

	@keyframes lockPulse {
		0%, 100% { transform: scale(1); }
		50% { transform: scale(1.05); }
	}

	.page-title {
		font-size: 1.5rem;
		font-weight: 900;
		letter-spacing: 4px;
		margin: 0;
		background: linear-gradient(135deg, #00ff88, #00ffff);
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

	/* Tabs */
	.tabs {
		display: flex;
		gap: 0.25rem;
		padding: 0 2rem;
		background: rgba(10, 10, 20, 0.8);
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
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

	.tab.active {
		color: #00ff88;
		text-shadow: 0 0 10px #00ff88;
	}

	.tab-icon { font-size: 0.9rem; }

	.tab-glow {
		position: absolute;
		bottom: -1px;
		left: 0;
		right: 0;
		height: 2px;
		background: #00ff88;
		box-shadow: 0 0 10px #00ff88;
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
		opacity: 0.7;
	}
	.error-close:hover { opacity: 1; }

	/* Loading State */
	.loading-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 4rem;
		gap: 1rem;
	}

	.spinner {
		width: 40px;
		height: 40px;
		border: 3px solid rgba(0, 255, 136, 0.2);
		border-top-color: #00ff88;
		border-radius: 50%;
		animation: spin 1s linear infinite;
	}

	@keyframes spin { to { transform: rotate(360deg); } }

	.loading-text {
		font-size: 0.75rem;
		letter-spacing: 3px;
		color: #00ff88;
	}

	/* Content */
	.content {
		padding: 1.5rem 2rem;
		position: relative;
		z-index: 10;
	}

	/* Stats Grid */
	.stats-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
		gap: 1rem;
		margin-bottom: 1.5rem;
	}

	.stat-card {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 12px;
		padding: 1rem;
		text-align: center;
		animation: cardFadeIn 0.4s ease-out forwards;
		animation-delay: calc(var(--stat-index) * 0.05s);
		opacity: 0;
		overflow: hidden;
	}

	@keyframes cardFadeIn {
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

	.stat-value {
		font-size: 2rem;
		font-weight: 900;
		color: var(--stat-color);
		text-shadow: 0 0 20px var(--stat-color);
	}

	.stat-label {
		font-size: 0.55rem;
		letter-spacing: 1px;
		color: #666;
		margin-top: 0.25rem;
	}

	.stat-icon {
		position: absolute;
		top: 0.75rem;
		right: 0.75rem;
		font-size: 1rem;
		opacity: 0.3;
	}

	.stat-alert {
		position: absolute;
		top: 0.5rem;
		left: 0.5rem;
		width: 8px;
		height: 8px;
		background: var(--stat-color);
		border-radius: 50%;
		animation: alertPulse 1s ease-in-out infinite;
	}

	@keyframes alertPulse {
		0%, 100% { transform: scale(1); box-shadow: 0 0 0 0 var(--stat-color); }
		50% { transform: scale(1.2); box-shadow: 0 0 10px var(--stat-color); }
	}

	/* Panels */
	.panel {
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 136, 0.1);
		border-radius: 12px;
		margin-bottom: 1.5rem;
		overflow: hidden;
	}

	.panel-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 1rem 1.25rem;
		background: rgba(0, 255, 136, 0.05);
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
	}

	.panel-icon { font-size: 1rem; }

	.panel-title {
		flex: 1;
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ff88;
		margin: 0;
	}

	.alert-count {
		padding: 0.25rem 0.6rem;
		background: rgba(255, 0, 255, 0.2);
		border-radius: 10px;
		font-size: 0.7rem;
		color: #ff00ff;
	}

	/* Alerts */
	.alerts-list {
		padding: 0.5rem;
	}

	.alert-item {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 8px;
		margin-bottom: 0.5rem;
		animation: alertSlide 0.3s ease-out forwards;
		animation-delay: calc(var(--alert-index) * 0.05s);
		opacity: 0;
	}

	@keyframes alertSlide {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.severity-badge {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.6rem;
		font-weight: 700;
		letter-spacing: 1px;
	}

	.severity-critical { background: #ff3232; color: #fff; }
	.severity-high { background: #ff6644; color: #fff; }
	.severity-medium { background: #ffaa00; color: #000; }
	.severity-low { background: #00aaff; color: #fff; }

	.alert-message {
		flex: 1;
		font-size: 0.85rem;
	}

	.ack-btn {
		padding: 0.3rem 0.6rem;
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

	.ack-btn:hover {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.3);
	}

	/* Tables */
	.table-container {
		overflow-x: auto;
	}

	.cyber-table {
		width: 100%;
		border-collapse: collapse;
	}

	.cyber-table th {
		padding: 0.75rem 1rem;
		background: rgba(0, 255, 136, 0.05);
		text-align: left;
		font-size: 0.65rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ff88;
		border-bottom: 1px solid rgba(0, 255, 136, 0.2);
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
		background: rgba(0, 255, 136, 0.05);
	}

	.cyber-table.clickable tbody tr {
		cursor: pointer;
	}

	.subject-cell { color: #fff; font-weight: 500; }
	.issuer-cell, .name-cell { color: #666; }
	.hostname-cell { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.key-cell { font-size: 0.75rem; color: #888; }

	/* Expiry Badges */
	.expiry-badge {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 600;
	}

	.expiry-ok { background: rgba(0, 255, 136, 0.15); color: #00ff88; }
	.expiry-warning { background: rgba(255, 170, 0, 0.15); color: #ffaa00; }
	.expiry-critical { background: rgba(255, 68, 102, 0.15); color: #ff4466; }
	.expiry-expired { background: rgba(255, 50, 50, 0.2); color: #ff3232; }

	/* Grade Badges */
	.grade-badge {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 700;
	}

	.grade-a { background: #00ff88; color: #000; }
	.grade-b { background: #ffaa00; color: #000; }
	.grade-f { background: #ff4466; color: #fff; }

	/* Section Header */
	.section-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1rem;
	}

	.section-title {
		font-size: 1rem;
		font-weight: 700;
		letter-spacing: 3px;
		color: #00ff88;
		margin: 0;
	}

	.add-btn {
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

	.add-btn:hover {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.3);
	}

	/* Form Card */
	.form-card {
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 12px;
		padding: 1.25rem;
		margin-bottom: 1rem;
	}

	.form-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
		align-items: end;
	}

	.form-group {
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
	}

	.form-label {
		font-size: 0.65rem;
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

	.cyber-input::placeholder { color: #444; }

	.submit-btn {
		padding: 0.6rem 1rem;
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

	.submit-btn:hover {
		background: rgba(0, 255, 136, 0.25);
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.4);
	}

	/* Empty State */
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 3rem;
		gap: 0.5rem;
	}

	.empty-icon { font-size: 2.5rem; opacity: 0.3; }
	.empty-text { font-size: 0.85rem; color: #444; letter-spacing: 2px; }

	/* Delete Button */
	.delete-btn {
		background: transparent;
		border: none;
		color: #ff6b6b;
		font-size: 1rem;
		cursor: pointer;
		opacity: 0.7;
		transition: all 0.2s ease;
	}

	.delete-btn:hover {
		opacity: 1;
		transform: scale(1.1);
	}

	/* Modal */
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		backdrop-filter: blur(5px);
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 1rem;
		z-index: 200;
	}

	.modal {
		width: 100%;
		max-width: 800px;
		max-height: 90vh;
		overflow-y: auto;
		background: rgba(10, 10, 20, 0.98);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 16px;
		box-shadow: 0 0 50px rgba(0, 255, 136, 0.2);
	}

	.modal-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 1.25rem;
		background: rgba(0, 255, 136, 0.05);
		border-bottom: 1px solid rgba(0, 255, 136, 0.1);
	}

	.modal-icon { font-size: 1.25rem; }

	.modal-title {
		flex: 1;
		font-size: 0.9rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ff88;
		margin: 0;
	}

	.modal-close {
		background: transparent;
		border: none;
		color: #666;
		font-size: 1.5rem;
		cursor: pointer;
		transition: color 0.2s ease;
	}

	.modal-close:hover { color: #fff; }

	.modal-content {
		padding: 1.25rem;
	}

	.detail-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
		gap: 1rem;
	}

	.detail-section {
		margin-bottom: 1rem;
	}

	.detail-section.full-width {
		grid-column: 1 / -1;
	}

	.detail-title {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
		margin: 0 0 0.5rem;
	}

	.detail-box {
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 136, 0.1);
		border-radius: 8px;
		padding: 0.75rem;
	}

	.detail-row {
		font-size: 0.85rem;
		margin-bottom: 0.25rem;
	}

	.detail-label {
		color: #888;
	}

	.san-box, .fingerprint-box {
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 136, 0.1);
		border-radius: 8px;
		padding: 0.75rem;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		word-break: break-all;
	}

	.fingerprint-box {
		color: #00ffff;
	}

	/* Scanner */
	.scanner-input {
		display: flex;
		gap: 0.75rem;
		padding: 1rem 1.25rem;
		flex-wrap: wrap;
	}

	.hostname-input { flex: 1; min-width: 200px; }
	.port-input { width: 100px; }

	.scan-btn, .analyze-btn, .parse-btn, .import-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.6rem 1.25rem;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid #00ffff;
		border-radius: 6px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.scan-btn:hover:not(:disabled), .analyze-btn:hover:not(:disabled), .parse-btn:hover:not(:disabled) {
		background: rgba(0, 255, 255, 0.2);
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.3);
	}

	.scan-btn:disabled, .analyze-btn:disabled, .parse-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.import-btn {
		background: rgba(0, 255, 136, 0.1);
		border-color: #00ff88;
		color: #00ff88;
	}

	.import-btn:hover:not(:disabled) {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.3);
	}

	.btn-spinner {
		width: 14px;
		height: 14px;
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-top-color: #00ffff;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	/* Results Grid */
	.results-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
		gap: 1rem;
		padding: 1rem 1.25rem;
	}

	.result-card {
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		padding: 1rem;
	}

	.result-label {
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
		margin-bottom: 0.25rem;
	}

	.result-value {
		font-size: 1rem;
		font-weight: 600;
	}

	.status-ok { color: #00ff88; }
	.status-fail { color: #ff4466; }

	.scan-error {
		margin: 0 1.25rem 1rem;
		padding: 1rem;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.3);
		border-radius: 8px;
		color: #ff6b6b;
	}

	.chain-issues {
		padding: 0 1.25rem 1rem;
	}

	.issues-title {
		font-size: 0.7rem;
		letter-spacing: 2px;
		color: #888;
		margin: 0 0 0.75rem;
	}

	.issue-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.6rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 6px;
		margin-bottom: 0.5rem;
	}

	.issue-message {
		font-size: 0.85rem;
	}

	/* Parser */
	.pem-input {
		width: 100%;
		min-height: 200px;
		padding: 1rem;
		margin: 1rem 1.25rem;
		margin-right: 0;
		width: calc(100% - 2.5rem);
		background: rgba(0, 0, 0, 0.5);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 8px;
		color: #00ff88;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		resize: vertical;
		outline: none;
	}

	.pem-input:focus {
		border-color: #00ff88;
		box-shadow: 0 0 20px rgba(0, 255, 136, 0.2);
	}

	.parser-actions {
		display: flex;
		gap: 0.75rem;
		padding: 0 1.25rem 1.25rem;
	}

	/* Parsed/Cipher Grid */
	.parsed-grid, .cipher-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 1rem;
		padding: 1rem 1.25rem;
	}

	.parsed-item, .cipher-item {
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		padding: 0.75rem;
	}

	.parsed-label, .cipher-label {
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
		margin-bottom: 0.25rem;
	}

	.parsed-value, .cipher-value {
		font-size: 0.9rem;
	}

	.cipher-value.secure { color: #00ff88; }
	.cipher-value.insecure { color: #ff4466; }

	/* Weaknesses */
	.weaknesses {
		margin: 0 1.25rem 1.25rem;
		padding: 1rem;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.2);
		border-radius: 8px;
	}

	.weaknesses-title {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #ff6b6b;
		margin: 0 0 0.5rem;
	}

	.weakness-list {
		margin: 0;
		padding-left: 1.25rem;
		color: #ff9999;
		font-size: 0.85rem;
	}

	.weakness-list li {
		margin-bottom: 0.25rem;
	}

	/* Cipher Input */
	.cipher-input {
		display: flex;
		gap: 0.75rem;
		padding: 1rem 1.25rem;
	}

	.cipher-input .cyber-input {
		flex: 1;
	}

	/* Recommended Ciphers */
	.recommended-list {
		padding: 0.5rem 1.25rem 1.25rem;
	}

	.recommended-item {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(0, 255, 136, 0.1);
		border-radius: 8px;
		margin-bottom: 0.5rem;
		animation: itemFade 0.3s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.03s);
		opacity: 0;
	}

	@keyframes itemFade {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.cipher-name {
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		color: #00ff88;
	}

	.cipher-spec {
		font-size: 0.75rem;
		color: #666;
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

		.stats-grid {
			grid-template-columns: repeat(2, 1fr);
		}

		.scanner-input, .cipher-input {
			flex-direction: column;
		}

		.hostname-input, .port-input {
			width: 100%;
		}

		.modal {
			margin: 0.5rem;
		}
	}
</style>
