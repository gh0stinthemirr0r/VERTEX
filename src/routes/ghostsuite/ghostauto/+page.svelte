<script lang="ts">
	import { onMount } from 'svelte';
	import { api, type GhostAutoDevice, type GhostAutoDeviceGroup, type GhostAutoCredential, type GhostAutoPlaybook, type GhostAutoJob, type GhostAutoConfigBackup, type GhostAutoAuditEntry, type GhostAutoStats, type GhostAutoDeviceType, type GhostAutoVendor } from '$lib/api/ghostsuite';

	// State
	let activeTab: 'inventory' | 'playbooks' | 'jobs' | 'backups' | 'audit' = 'inventory';
	let loading = false;
	let error = '';

	// Data
	let stats: GhostAutoStats | null = null;
	let devices: GhostAutoDevice[] = [];
	let groups: GhostAutoDeviceGroup[] = [];
	let credentials: GhostAutoCredential[] = [];
	let playbooks: GhostAutoPlaybook[] = [];
	let jobs: GhostAutoJob[] = [];
	let backups: GhostAutoConfigBackup[] = [];
	let auditEntries: GhostAutoAuditEntry[] = [];

	// Inventory sub-tab
	let inventoryView: 'devices' | 'groups' | 'credentials' = 'devices';

	// Device form
	let showDeviceForm = false;
	let deviceForm = {
		name: '',
		hostname: '',
		ip_address: '',
		device_type: 'Router' as GhostAutoDeviceType,
		vendor: 'Cisco' as GhostAutoVendor,
		platform: '',
		os_version: '',
		credential_id: '',
		tags: ''
	};

	// Credential form
	let showCredentialForm = false;
	let credentialForm = {
		name: '',
		username: '',
		password: '',
		port: 22
	};

	const deviceTypes: GhostAutoDeviceType[] = ['Router', 'Switch', 'Firewall', 'LoadBalancer', 'WirelessController', 'AccessPoint', 'Server', 'Generic'];
	const vendors: GhostAutoVendor[] = ['Cisco', 'CiscoNexus', 'CiscoASA', 'Juniper', 'Arista', 'PaloAlto', 'Fortinet', 'HPE', 'Dell', 'Ubiquiti', 'MikroTik', 'Linux', 'Generic'];

	onMount(async () => {
		await loadData();
	});

	async function loadData() {
		loading = true;
		error = '';
		try {
			stats = await api.ghostauto.getStats();
			await loadTabData();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load data';
		} finally {
			loading = false;
		}
	}

	async function loadTabData() {
		try {
			switch (activeTab) {
				case 'inventory':
					devices = await api.ghostauto.listDevices();
					groups = await api.ghostauto.listGroups();
					credentials = await api.ghostauto.listCredentials();
					break;
				case 'playbooks':
					playbooks = await api.ghostauto.listPlaybooks();
					break;
				case 'jobs':
					jobs = await api.ghostauto.listJobs({ limit: 50 });
					break;
				case 'backups':
					backups = await api.ghostauto.listBackups({ limit: 50 });
					break;
				case 'audit':
					auditEntries = await api.ghostauto.listAuditEntries({ limit: 100 });
					break;
			}
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load tab data';
		}
	}

	async function handleTabChange(tab: typeof activeTab) {
		activeTab = tab;
		await loadTabData();
	}

	async function testDeviceConnection(device: GhostAutoDevice) {
		try {
			const result = await api.ghostauto.testDeviceConnection(device.id);
			alert(result.success ? `Success: ${result.message} (${result.latency_ms}ms)` : `Failed: ${result.message}`);
		} catch (e) {
			alert('Test failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function backupDevice(device: GhostAutoDevice) {
		try {
			await api.ghostauto.backupDevice(device.id);
			alert('Backup created successfully');
			if (activeTab === 'backups') {
				await loadTabData();
			}
		} catch (e) {
			alert('Backup failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function deleteDevice(device: GhostAutoDevice) {
		if (!confirm(`Delete device "${device.name}"?`)) return;
		try {
			await api.ghostauto.deleteDevice(device.id);
			devices = devices.filter(d => d.id !== device.id);
			stats = await api.ghostauto.getStats();
		} catch (e) {
			alert('Delete failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function createDevice() {
		try {
			const newDevice = await api.ghostauto.createDevice({
				name: deviceForm.name,
				hostname: deviceForm.hostname,
				ip_address: deviceForm.ip_address,
				device_type: deviceForm.device_type,
				vendor: deviceForm.vendor,
				platform: deviceForm.platform || undefined,
				os_version: deviceForm.os_version || undefined,
				credential_id: deviceForm.credential_id,
				tags: deviceForm.tags ? deviceForm.tags.split(',').map(t => t.trim()) : undefined
			});
			devices = [...devices, newDevice];
			showDeviceForm = false;
			resetDeviceForm();
			stats = await api.ghostauto.getStats();
		} catch (e) {
			alert('Create failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function createCredential() {
		try {
			const newCred = await api.ghostauto.createCredential({
				name: credentialForm.name,
				username: credentialForm.username,
				password: credentialForm.password,
				port: credentialForm.port
			});
			credentials = [...credentials, newCred];
			showCredentialForm = false;
			resetCredentialForm();
			stats = await api.ghostauto.getStats();
		} catch (e) {
			alert('Create failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function deleteCredential(cred: GhostAutoCredential) {
		if (!confirm(`Delete credential "${cred.name}"?`)) return;
		try {
			await api.ghostauto.deleteCredential(cred.id);
			credentials = credentials.filter(c => c.id !== cred.id);
		} catch (e) {
			alert('Delete failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function startJob(job: GhostAutoJob) {
		try {
			const updated = await api.ghostauto.startJob(job.id);
			jobs = jobs.map(j => j.id === updated.id ? updated : j);
		} catch (e) {
			alert('Start failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	async function cancelJob(job: GhostAutoJob) {
		if (!confirm('Cancel this job?')) return;
		try {
			const updated = await api.ghostauto.cancelJob(job.id);
			jobs = jobs.map(j => j.id === updated.id ? updated : j);
		} catch (e) {
			alert('Cancel failed: ' + (e instanceof Error ? e.message : 'Unknown error'));
		}
	}

	function resetDeviceForm() {
		deviceForm = {
			name: '',
			hostname: '',
			ip_address: '',
			device_type: 'Router',
			vendor: 'Cisco',
			platform: '',
			os_version: '',
			credential_id: '',
			tags: ''
		};
	}

	function resetCredentialForm() {
		credentialForm = {
			name: '',
			username: '',
			password: '',
			port: 22
		};
	}

	function getStatusClass(status: string): string {
		switch (status) {
			case 'Running': return 'status-running';
			case 'Completed': case 'Success': return 'status-success';
			case 'Failed': return 'status-failed';
			case 'Pending': case 'AwaitingApproval': return 'status-pending';
			case 'Cancelled': case 'Rejected': return 'status-cancelled';
			default: return '';
		}
	}

	function formatDate(dateStr: string): string {
		return new Date(dateStr).toLocaleString();
	}
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="hex-pattern"></div>
		<div class="data-flow">
			{#each Array(12) as _, i}
				<div class="flow-line" style="--line-index: {i}"></div>
			{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<div class="header-left">
				<a href="/ghostsuite" class="back-link">
					<span class="back-arrow">←</span>
					<span class="back-text">BACK</span>
				</a>
				<div class="title-group">
					<div class="ghost-icon">
						<svg viewBox="0 0 200 240" xmlns="http://www.w3.org/2000/svg">
							<defs>
								<linearGradient id="autoGhost" x1="0%" y1="0%" x2="100%" y2="100%">
									<stop offset="0%" style="stop-color:#00ffff">
										<animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="3s" repeatCount="indefinite"/>
									</stop>
									<stop offset="100%" style="stop-color:#ff00ff">
										<animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="3s" repeatCount="indefinite"/>
									</stop>
								</linearGradient>
							</defs>
							<path d="M100 20 C140 20 170 50 170 90 L170 160 C170 165 172 175 160 175 C148 175 150 160 140 160 C130 160 132 175 120 175 C108 175 110 160 100 160 C90 160 92 175 80 175 C68 175 70 160 60 160 C50 160 52 175 40 175 C28 175 30 165 30 160 L30 90 C30 50 60 20 100 20 Z" fill="url(#autoGhost)"/>
							<ellipse cx="75" cy="85" rx="12" ry="15" fill="#0a0a0f"/>
							<ellipse cx="125" cy="85" rx="12" ry="15" fill="#0a0a0f"/>
							<ellipse cx="72" cy="82" rx="5" ry="6" fill="#00ffff">
								<animate attributeName="fill" values="#00ffff;#ff00ff;#00ffff" dur="2s" repeatCount="indefinite"/>
							</ellipse>
							<ellipse cx="122" cy="82" rx="5" ry="6" fill="#ff00ff">
								<animate attributeName="fill" values="#ff00ff;#00ffff;#ff00ff" dur="2s" repeatCount="indefinite"/>
							</ellipse>
						</svg>
					</div>
					<div class="title-text">
						<h1 class="page-title">GHOST AUTO</h1>
						<span class="page-subtitle">NETWORK AUTOMATION ENGINE</span>
					</div>
				</div>
			</div>
			<div class="header-right">
				<button class="refresh-btn" on:click={loadData} disabled={loading}>
					<span class="refresh-icon" class:spinning={loading}>🔄</span>
					<span class="refresh-text">{loading ? 'SYNCING...' : 'REFRESH'}</span>
					<div class="btn-glow"></div>
				</button>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Error Banner -->
	{#if error}
		<div class="error-banner">
			<div class="error-pulse"></div>
			<span class="error-icon">⚠️</span>
			<span class="error-text">{error}</span>
			<button class="error-close" on:click={() => error = ''}>✕</button>
		</div>
	{/if}

	<!-- Stats Grid -->
	{#if stats}
		<div class="stats-grid">
			<div class="stat-card" style="--stat-color: #00ffff; --stat-index: 0">
				<div class="stat-glow"></div>
				<div class="stat-icon">🖥️</div>
				<div class="stat-content">
					<span class="stat-value">{stats.total_devices}</span>
					<span class="stat-label">DEVICES</span>
				</div>
				<div class="stat-border"></div>
			</div>
			<div class="stat-card" style="--stat-color: #ff00ff; --stat-index: 1">
				<div class="stat-glow"></div>
				<div class="stat-icon">📋</div>
				<div class="stat-content">
					<span class="stat-value">{stats.total_playbooks}</span>
					<span class="stat-label">PLAYBOOKS</span>
				</div>
				<div class="stat-border"></div>
			</div>
			<div class="stat-card" style="--stat-color: #00ff88; --stat-index: 2">
				<div class="stat-glow"></div>
				<div class="stat-icon">⚡</div>
				<div class="stat-content">
					<span class="stat-value">{stats.running_jobs}</span>
					<span class="stat-label">RUNNING</span>
				</div>
				<div class="stat-border"></div>
				{#if stats.running_jobs > 0}
					<div class="stat-pulse"></div>
				{/if}
			</div>
			<div class="stat-card" style="--stat-color: #ffaa00; --stat-index: 3">
				<div class="stat-glow"></div>
				<div class="stat-icon">⏳</div>
				<div class="stat-content">
					<span class="stat-value">{stats.pending_approvals}</span>
					<span class="stat-label">PENDING</span>
				</div>
				<div class="stat-border"></div>
			</div>
			<div class="stat-card" style="--stat-color: #aa66ff; --stat-index: 4">
				<div class="stat-glow"></div>
				<div class="stat-icon">💾</div>
				<div class="stat-content">
					<span class="stat-value">{stats.total_backups}</span>
					<span class="stat-label">BACKUPS</span>
				</div>
				<div class="stat-border"></div>
			</div>
		</div>
	{/if}

	<!-- Main Tabs -->
	<div class="tabs">
		<button class="tab" class:active={activeTab === 'inventory'} on:click={() => handleTabChange('inventory')}>
			<span class="tab-icon">🖥️</span>
			<span class="tab-text">INVENTORY</span>
			<div class="tab-glow"></div>
		</button>
		<button class="tab" class:active={activeTab === 'playbooks'} on:click={() => handleTabChange('playbooks')}>
			<span class="tab-icon">📋</span>
			<span class="tab-text">PLAYBOOKS</span>
			<div class="tab-glow"></div>
		</button>
		<button class="tab" class:active={activeTab === 'jobs'} on:click={() => handleTabChange('jobs')}>
			<span class="tab-icon">⚙️</span>
			<span class="tab-text">JOBS</span>
			<div class="tab-glow"></div>
		</button>
		<button class="tab" class:active={activeTab === 'backups'} on:click={() => handleTabChange('backups')}>
			<span class="tab-icon">💾</span>
			<span class="tab-text">BACKUPS</span>
			<div class="tab-glow"></div>
		</button>
		<button class="tab" class:active={activeTab === 'audit'} on:click={() => handleTabChange('audit')}>
			<span class="tab-icon">📜</span>
			<span class="tab-text">AUDIT</span>
			<div class="tab-glow"></div>
		</button>
	</div>

	<!-- Tab Content -->
	<div class="tab-content">
		<div class="content-panel">
			<div class="panel-glow"></div>
			<div class="panel-border"></div>

			{#if activeTab === 'inventory'}
				<!-- Inventory Sub-tabs -->
				<div class="sub-tabs">
					<button class="sub-tab" class:active={inventoryView === 'devices'} on:click={() => inventoryView = 'devices'}>
						<span>🖥️ DEVICES</span>
						<span class="sub-badge">{devices.length}</span>
					</button>
					<button class="sub-tab" class:active={inventoryView === 'groups'} on:click={() => inventoryView = 'groups'}>
						<span>📁 GROUPS</span>
						<span class="sub-badge">{groups.length}</span>
					</button>
					<button class="sub-tab" class:active={inventoryView === 'credentials'} on:click={() => inventoryView = 'credentials'}>
						<span>🔐 CREDENTIALS</span>
						<span class="sub-badge">{credentials.length}</span>
					</button>
				</div>

				{#if inventoryView === 'devices'}
					<div class="section-header">
						<h3 class="section-title">NETWORK DEVICES</h3>
						<button class="add-btn" on:click={() => showDeviceForm = true}>
							<span>+ ADD DEVICE</span>
						</button>
					</div>

					{#if showDeviceForm}
						<div class="form-card">
							<div class="form-header">
								<span class="form-icon">🖥️</span>
								<h4 class="form-title">ADD NEW DEVICE</h4>
							</div>
							<div class="form-grid">
								<div class="form-group">
									<label class="form-label">DEVICE NAME</label>
									<input type="text" class="cyber-input" bind:value={deviceForm.name} placeholder="Enter device name" />
								</div>
								<div class="form-group">
									<label class="form-label">HOSTNAME</label>
									<input type="text" class="cyber-input" bind:value={deviceForm.hostname} placeholder="device.example.com" />
								</div>
								<div class="form-group">
									<label class="form-label">IP ADDRESS</label>
									<input type="text" class="cyber-input" bind:value={deviceForm.ip_address} placeholder="192.168.1.1" />
								</div>
								<div class="form-group">
									<label class="form-label">TYPE</label>
									<select class="cyber-select" bind:value={deviceForm.device_type}>
										{#each deviceTypes as dt}
											<option value={dt}>{dt}</option>
										{/each}
									</select>
								</div>
								<div class="form-group">
									<label class="form-label">VENDOR</label>
									<select class="cyber-select" bind:value={deviceForm.vendor}>
										{#each vendors as v}
											<option value={v}>{v}</option>
										{/each}
									</select>
								</div>
								<div class="form-group">
									<label class="form-label">CREDENTIAL</label>
									<select class="cyber-select" bind:value={deviceForm.credential_id}>
										<option value="">Select credential...</option>
										{#each credentials as cred}
											<option value={cred.id}>{cred.name} ({cred.username})</option>
										{/each}
									</select>
								</div>
								<div class="form-group">
									<label class="form-label">PLATFORM</label>
									<input type="text" class="cyber-input" bind:value={deviceForm.platform} placeholder="IOS-XE" />
								</div>
								<div class="form-group">
									<label class="form-label">OS VERSION</label>
									<input type="text" class="cyber-input" bind:value={deviceForm.os_version} placeholder="17.3.1" />
								</div>
							</div>
							<div class="form-actions">
								<button class="cancel-btn" on:click={() => { showDeviceForm = false; resetDeviceForm(); }}>CANCEL</button>
								<button class="submit-btn" on:click={createDevice} disabled={!deviceForm.name || !deviceForm.ip_address || !deviceForm.credential_id}>CREATE</button>
							</div>
							<div class="form-border"></div>
						</div>
					{/if}

					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr>
									<th>NAME</th>
									<th>IP ADDRESS</th>
									<th>TYPE</th>
									<th>VENDOR</th>
									<th>PLATFORM</th>
									<th>STATUS</th>
									<th>ACTIONS</th>
								</tr>
							</thead>
							<tbody>
								{#each devices as device, i}
									<tr style="--row-index: {i}">
										<td>
											<div class="device-name">{device.name}</div>
											<div class="device-hostname">{device.hostname}</div>
										</td>
										<td class="mono">{device.ip_address}</td>
										<td>
											<span class="type-badge">{device.device_type}</span>
										</td>
										<td>{device.vendor}</td>
										<td>{device.platform || '-'}</td>
										<td>
											<span class="status-badge" class:enabled={device.enabled}>
												<span class="status-dot"></span>
												{device.enabled ? 'ONLINE' : 'OFFLINE'}
											</span>
										</td>
										<td class="actions">
											<button class="action-btn test" on:click={() => testDeviceConnection(device)} title="Test Connection">
												<span>📡</span>
											</button>
											<button class="action-btn backup" on:click={() => backupDevice(device)} title="Backup Config">
												<span>💾</span>
											</button>
											<button class="action-btn danger" on:click={() => deleteDevice(device)} title="Delete">
												<span>🗑️</span>
											</button>
										</td>
									</tr>
								{:else}
									<tr>
										<td colspan="7" class="empty-state">
											<span class="empty-icon">🖥️</span>
											<span class="empty-text">No devices configured</span>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>

				{:else if inventoryView === 'credentials'}
					<div class="section-header">
						<h3 class="section-title">CREDENTIALS</h3>
						<button class="add-btn" on:click={() => showCredentialForm = true}>
							<span>+ ADD CREDENTIAL</span>
						</button>
					</div>

					{#if showCredentialForm}
						<div class="form-card">
							<div class="form-header">
								<span class="form-icon">🔐</span>
								<h4 class="form-title">ADD NEW CREDENTIAL</h4>
							</div>
							<div class="form-grid">
								<div class="form-group">
									<label class="form-label">NAME</label>
									<input type="text" class="cyber-input" bind:value={credentialForm.name} placeholder="Credential name" />
								</div>
								<div class="form-group">
									<label class="form-label">USERNAME</label>
									<input type="text" class="cyber-input" bind:value={credentialForm.username} placeholder="admin" />
								</div>
								<div class="form-group">
									<label class="form-label">PASSWORD</label>
									<input type="password" class="cyber-input" bind:value={credentialForm.password} placeholder="••••••••" />
								</div>
								<div class="form-group">
									<label class="form-label">PORT</label>
									<input type="number" class="cyber-input" bind:value={credentialForm.port} />
								</div>
							</div>
							<div class="form-actions">
								<button class="cancel-btn" on:click={() => { showCredentialForm = false; resetCredentialForm(); }}>CANCEL</button>
								<button class="submit-btn" on:click={createCredential} disabled={!credentialForm.name || !credentialForm.username}>CREATE</button>
							</div>
							<div class="form-border"></div>
						</div>
					{/if}

					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr>
									<th>NAME</th>
									<th>USERNAME</th>
									<th>PORT</th>
									<th>CREATED</th>
									<th>ACTIONS</th>
								</tr>
							</thead>
							<tbody>
								{#each credentials as cred, i}
									<tr style="--row-index: {i}">
										<td>{cred.name}</td>
										<td class="mono">{cred.username}</td>
										<td>{cred.port}</td>
										<td>{formatDate(cred.created_at)}</td>
										<td class="actions">
											<button class="action-btn danger" on:click={() => deleteCredential(cred)}>
												<span>🗑️</span>
											</button>
										</td>
									</tr>
								{:else}
									<tr>
										<td colspan="5" class="empty-state">
											<span class="empty-icon">🔐</span>
											<span class="empty-text">No credentials configured</span>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>

				{:else if inventoryView === 'groups'}
					<div class="section-header">
						<h3 class="section-title">DEVICE GROUPS</h3>
					</div>
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr>
									<th>NAME</th>
									<th>DESCRIPTION</th>
									<th>PARENT</th>
									<th>CREATED</th>
								</tr>
							</thead>
							<tbody>
								{#each groups as group, i}
									<tr style="--row-index: {i}">
										<td>{group.name}</td>
										<td>{group.description || '-'}</td>
										<td>{group.parent_group || '-'}</td>
										<td>{formatDate(group.created_at)}</td>
									</tr>
								{:else}
									<tr>
										<td colspan="4" class="empty-state">
											<span class="empty-icon">📁</span>
											<span class="empty-text">No groups configured</span>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}

			{:else if activeTab === 'playbooks'}
				<div class="section-header">
					<h3 class="section-title">AUTOMATION PLAYBOOKS</h3>
				</div>
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>NAME</th>
								<th>VERSION</th>
								<th>AUTHOR</th>
								<th>TASKS</th>
								<th>APPROVAL</th>
								<th>UPDATED</th>
							</tr>
						</thead>
						<tbody>
							{#each playbooks as playbook, i}
								<tr style="--row-index: {i}">
									<td>
										<div class="playbook-name">{playbook.name}</div>
										<div class="playbook-desc">{playbook.description || '-'}</div>
									</td>
									<td class="mono">v{playbook.version}</td>
									<td>{playbook.author || '-'}</td>
									<td>
										<span class="task-count">{playbook.tasks.length}</span>
									</td>
									<td>
										<span class="approval-badge" class:required={playbook.requires_approval}>
											{playbook.requires_approval ? '🔒 REQUIRED' : '✓ AUTO'}
										</span>
									</td>
									<td>{formatDate(playbook.updated_at)}</td>
								</tr>
							{:else}
								<tr>
									<td colspan="6" class="empty-state">
										<span class="empty-icon">📋</span>
										<span class="empty-text">No playbooks configured</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>

			{:else if activeTab === 'jobs'}
				<div class="section-header">
					<h3 class="section-title">JOB HISTORY</h3>
				</div>
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>PLAYBOOK</th>
								<th>STATUS</th>
								<th>TARGETS</th>
								<th>PROGRESS</th>
								<th>REQUESTED BY</th>
								<th>STARTED</th>
								<th>ACTIONS</th>
							</tr>
						</thead>
						<tbody>
							{#each jobs as job, i}
								<tr style="--row-index: {i}">
									<td class="playbook-cell">{job.playbook_name}</td>
									<td>
										<span class="job-status {getStatusClass(job.status)}">
											<span class="status-indicator"></span>
											{job.status.toUpperCase()}
										</span>
									</td>
									<td>
										<span class="target-count">{job.targets.length} devices</span>
									</td>
									<td>
										<div class="progress-cell">
											<div class="progress-bar">
												<div class="progress-fill" style="width: {(job.summary.successful / job.summary.total_devices) * 100}%"></div>
											</div>
											<span class="progress-text">
												{job.summary.successful}/{job.summary.total_devices}
												{#if job.summary.failed > 0}
													<span class="failed-count">({job.summary.failed} failed)</span>
												{/if}
											</span>
										</div>
									</td>
									<td>{job.requested_by}</td>
									<td>{job.started_at ? formatDate(job.started_at) : '-'}</td>
									<td class="actions">
										{#if job.status === 'Pending' || job.status === 'Approved'}
											<button class="action-btn start" on:click={() => startJob(job)}>
												<span>▶</span>
											</button>
										{/if}
										{#if job.status === 'Running'}
											<button class="action-btn danger" on:click={() => cancelJob(job)}>
												<span>⏹</span>
											</button>
										{/if}
									</td>
								</tr>
							{:else}
								<tr>
									<td colspan="7" class="empty-state">
										<span class="empty-icon">⚙️</span>
										<span class="empty-text">No jobs found</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>

			{:else if activeTab === 'backups'}
				<div class="section-header">
					<h3 class="section-title">CONFIGURATION BACKUPS</h3>
				</div>
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>DEVICE</th>
								<th>TYPE</th>
								<th>CHECKSUM</th>
								<th>CREATED BY</th>
								<th>CREATED AT</th>
							</tr>
						</thead>
						<tbody>
							{#each backups as backup, i}
								<tr style="--row-index: {i}">
									<td>{backup.device_name}</td>
									<td>
										<span class="config-type">{backup.config_type}</span>
									</td>
									<td class="mono checksum">{backup.checksum.substring(0, 16)}...</td>
									<td>{backup.created_by || '-'}</td>
									<td>{formatDate(backup.created_at)}</td>
								</tr>
							{:else}
								<tr>
									<td colspan="5" class="empty-state">
										<span class="empty-icon">💾</span>
										<span class="empty-text">No backups found</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>

			{:else if activeTab === 'audit'}
				<div class="section-header">
					<h3 class="section-title">AUDIT LOG</h3>
				</div>
				<div class="table-container">
					<table class="cyber-table">
						<thead>
							<tr>
								<th>TIMESTAMP</th>
								<th>EVENT</th>
								<th>ACTOR</th>
								<th>TARGET</th>
								<th>ACTION</th>
								<th>RESULT</th>
							</tr>
						</thead>
						<tbody>
							{#each auditEntries as entry, i}
								<tr style="--row-index: {i}">
									<td class="timestamp">{formatDate(entry.timestamp)}</td>
									<td>
										<span class="event-type">{entry.event_type}</span>
									</td>
									<td>{entry.actor}</td>
									<td class="mono target-cell">{entry.target_type}/{entry.target_id.substring(0, 8)}...</td>
									<td>{entry.action}</td>
									<td>
										<span class="audit-result {getStatusClass(entry.result)}">
											{entry.result}
										</span>
									</td>
								</tr>
							{:else}
								<tr>
									<td colspan="6" class="empty-state">
										<span class="empty-icon">📜</span>
										<span class="empty-text">No audit entries</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</div>
	</div>
</div>

<style>
	/* Base Page */
	.page {
		min-height: 100vh;
		padding: 0;
		position: relative;
		overflow-x: hidden;
		font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace;
		background: #030308;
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
		background-size: 60px 60px;
	}

	.hex-pattern {
		position: absolute;
		inset: 0;
		opacity: 0.03;
		background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='28' height='49' viewBox='0 0 28 49'%3E%3Cg fill-rule='evenodd'%3E%3Cg fill='%2300ffff' fill-rule='nonzero'%3E%3Cpath d='M13.99 9.25l13 7.5v15l-13 7.5L1 31.75v-15l12.99-7.5zM3 17.9v12.7l10.99 6.34 11-6.35V17.9l-11-6.34L3 17.9z'/%3E%3C/g%3E%3C/g%3E%3C/svg%3E");
	}

	.data-flow {
		position: absolute;
		inset: 0;
		overflow: hidden;
	}

	.flow-line {
		position: absolute;
		width: 1px;
		height: 80px;
		background: linear-gradient(180deg, transparent, #00ffff, transparent);
		left: calc(var(--line-index) * 8% + 4%);
		animation: flowDown 4s linear infinite;
		animation-delay: calc(var(--line-index) * 0.3s);
		opacity: 0.4;
	}

	@keyframes flowDown {
		0% { top: -80px; opacity: 0; }
		10% { opacity: 0.4; }
		90% { opacity: 0.4; }
		100% { top: 100%; opacity: 0; }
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
		justify-content: space-between;
		padding: 1rem 1.5rem;
	}

	.header-border {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3), transparent);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 1.5rem;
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

	.ghost-icon {
		width: 45px;
		height: 54px;
		animation: ghostFloat 3s ease-in-out infinite;
	}

	.ghost-icon svg {
		width: 100%;
		height: 100%;
		filter: drop-shadow(0 0 15px rgba(0, 255, 255, 0.6));
	}

	@keyframes ghostFloat {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-8px); }
	}

	.title-text {
		display: flex;
		flex-direction: column;
	}

	.page-title {
		font-size: 1.75rem;
		font-weight: 900;
		letter-spacing: 5px;
		margin: 0;
		background: linear-gradient(135deg, #00ffff, #ff00ff);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.page-subtitle {
		font-size: 0.65rem;
		letter-spacing: 4px;
		color: #666;
		margin-top: 2px;
	}

	.refresh-btn {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.6rem 1.2rem;
		background: rgba(0, 255, 255, 0.05);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 8px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
		overflow: hidden;
	}

	.refresh-btn:hover:not(:disabled) {
		background: rgba(0, 255, 255, 0.15);
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.3);
	}

	.refresh-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.refresh-icon {
		font-size: 1rem;
		transition: transform 0.3s ease;
	}

	.refresh-icon.spinning {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.btn-glow {
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), transparent);
		transition: left 0.5s ease;
	}

	.refresh-btn:hover:not(:disabled) .btn-glow {
		left: 100%;
	}

	/* Error Banner */
	.error-banner {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1.5rem;
		margin: 1rem 1.5rem 0;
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

	.error-icon { font-size: 1.2rem; }
	.error-text { flex: 1; color: #ff6b6b; font-size: 0.85rem; }
	.error-close {
		background: transparent;
		border: none;
		color: #ff6b6b;
		font-size: 1.2rem;
		cursor: pointer;
		opacity: 0.7;
		transition: opacity 0.2s;
	}
	.error-close:hover { opacity: 1; }

	/* Stats Grid */
	.stats-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
		padding: 1.5rem;
	}

	.stat-card {
		position: relative;
		background: rgba(10, 10, 20, 0.8);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 12px;
		padding: 1.25rem;
		display: flex;
		align-items: center;
		gap: 1rem;
		animation: statFadeIn 0.5s ease-out forwards;
		animation-delay: calc(var(--stat-index) * 0.1s);
		opacity: 0;
		overflow: hidden;
	}

	@keyframes statFadeIn {
		from { opacity: 0; transform: translateY(20px); }
		to { opacity: 1; transform: translateY(0); }
	}

	.stat-glow {
		position: absolute;
		top: -50%;
		left: -50%;
		width: 200%;
		height: 200%;
		background: radial-gradient(circle at center, var(--stat-color), transparent 70%);
		opacity: 0.1;
	}

	.stat-icon {
		font-size: 2rem;
		filter: drop-shadow(0 0 10px var(--stat-color));
	}

	.stat-content {
		display: flex;
		flex-direction: column;
	}

	.stat-value {
		font-size: 2rem;
		font-weight: 900;
		color: var(--stat-color);
		text-shadow: 0 0 20px var(--stat-color);
		line-height: 1;
	}

	.stat-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
		margin-top: 0.25rem;
	}

	.stat-border {
		position: absolute;
		inset: 0;
		border-radius: 12px;
		padding: 1px;
		background: linear-gradient(135deg, var(--stat-color), transparent 50%);
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		opacity: 0.5;
	}

	.stat-pulse {
		position: absolute;
		top: 10px;
		right: 10px;
		width: 10px;
		height: 10px;
		background: var(--stat-color);
		border-radius: 50%;
		animation: pulse 1.5s ease-in-out infinite;
		box-shadow: 0 0 10px var(--stat-color);
	}

	@keyframes pulse {
		0%, 100% { transform: scale(1); opacity: 1; }
		50% { transform: scale(1.3); opacity: 0.5; }
	}

	/* Tabs */
	.tabs {
		display: flex;
		gap: 0.5rem;
		padding: 0 1.5rem;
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

	.tab:hover {
		color: #888;
	}

	.tab.active {
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
	}

	.tab.active .tab-glow {
		opacity: 1;
	}

	.tab-icon { font-size: 1rem; }

	.tab-glow {
		position: absolute;
		bottom: -1px;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00ffff, transparent);
		box-shadow: 0 0 10px #00ffff;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	/* Tab Content */
	.tab-content {
		padding: 1.5rem;
	}

	.content-panel {
		position: relative;
		background: rgba(10, 10, 20, 0.8);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1.5rem;
		min-height: 400px;
	}

	.panel-glow {
		position: absolute;
		inset: -1px;
		border-radius: 12px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.05), rgba(255, 0, 255, 0.05));
		pointer-events: none;
	}

	.panel-border {
		position: absolute;
		inset: 0;
		border-radius: 12px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
		opacity: 0.3;
	}

	/* Sub Tabs */
	.sub-tabs {
		display: flex;
		gap: 0.5rem;
		margin-bottom: 1.5rem;
	}

	.sub-tab {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.6rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		color: #666;
		font-family: inherit;
		font-size: 0.7rem;
		font-weight: 600;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.sub-tab:hover {
		border-color: rgba(0, 255, 255, 0.3);
		color: #888;
	}

	.sub-tab.active {
		background: rgba(0, 255, 255, 0.15);
		border-color: #00ffff;
		color: #00ffff;
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.2);
	}

	.sub-badge {
		padding: 0.15rem 0.4rem;
		background: rgba(255, 0, 255, 0.2);
		border-radius: 10px;
		font-size: 0.6rem;
		color: #ff00ff;
	}

	/* Section Header */
	.section-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1.25rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.section-title {
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 3px;
		color: #00ffff;
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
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
		font-weight: 600;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.add-btn:hover {
		background: rgba(0, 255, 136, 0.2);
		border-color: #00ff88;
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.3);
	}

	/* Form Card */
	.form-card {
		position: relative;
		background: rgba(0, 0, 0, 0.4);
		border-radius: 12px;
		padding: 1.25rem;
		margin-bottom: 1.5rem;
	}

	.form-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 1.25rem;
	}

	.form-icon { font-size: 1.5rem; }

	.form-title {
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #ff00ff;
		margin: 0;
	}

	.form-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 1rem;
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

	.cyber-input,
	.cyber-select {
		padding: 0.6rem 0.8rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 6px;
		color: #e0e0e0;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.85rem;
		outline: none;
		transition: all 0.2s ease;
	}

	.cyber-input:focus,
	.cyber-select:focus {
		border-color: #00ffff;
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.2);
	}

	.cyber-input::placeholder { color: #444; }

	.cyber-select option {
		background: #0a0a15;
		color: #e0e0e0;
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.75rem;
		margin-top: 1.25rem;
		padding-top: 1rem;
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.cancel-btn {
		padding: 0.5rem 1rem;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 6px;
		color: #888;
		font-family: inherit;
		font-size: 0.75rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.cancel-btn:hover {
		border-color: rgba(255, 255, 255, 0.4);
		color: #fff;
	}

	.submit-btn {
		padding: 0.5rem 1.25rem;
		background: rgba(0, 255, 255, 0.15);
		border: 1px solid #00ffff;
		border-radius: 6px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.submit-btn:hover:not(:disabled) {
		background: rgba(0, 255, 255, 0.25);
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.4);
	}

	.submit-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.form-border {
		position: absolute;
		inset: 0;
		border-radius: 12px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(255, 0, 255, 0.3), rgba(0, 255, 255, 0.3));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
	}

	/* Cyber Table */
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
		border-bottom: 2px solid rgba(0, 255, 255, 0.2);
		text-align: left;
		font-size: 0.65rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #00ffff;
		text-shadow: 0 0 5px rgba(0, 255, 255, 0.5);
	}

	.cyber-table td {
		padding: 0.75rem 1rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.03);
		font-size: 0.85rem;
		color: #e0e0e0;
		position: relative;
	}

	.cyber-table tbody tr {
		position: relative;
		transition: all 0.2s ease;
		animation: rowFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--row-index) * 0.03s);
		opacity: 0;
	}

	@keyframes rowFadeIn {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.cyber-table tbody tr:hover {
		background: rgba(0, 255, 255, 0.05);
	}

	.cyber-table tbody tr:hover .row-glow {
		opacity: 1;
	}

	.row-glow {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: linear-gradient(180deg, #00ffff, #ff00ff);
		opacity: 0;
		transition: opacity 0.2s ease;
	}

	.device-name, .playbook-name {
		font-weight: 600;
		color: #fff;
	}

	.device-hostname, .playbook-desc {
		font-size: 0.75rem;
		color: #555;
		margin-top: 0.2rem;
	}

	.mono {
		font-family: 'Share Tech Mono', monospace;
	}

	.type-badge {
		padding: 0.2rem 0.5rem;
		background: rgba(255, 0, 255, 0.1);
		border: 1px solid rgba(255, 0, 255, 0.3);
		border-radius: 4px;
		font-size: 0.7rem;
		color: #ff00ff;
	}

	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.25rem 0.6rem;
		background: rgba(255, 50, 50, 0.1);
		border-radius: 20px;
		font-size: 0.65rem;
		font-weight: 600;
		letter-spacing: 1px;
		color: #ff6b6b;
	}

	.status-badge.enabled {
		background: rgba(0, 255, 136, 0.1);
		color: #00ff88;
	}

	.status-dot {
		width: 6px;
		height: 6px;
		background: currentColor;
		border-radius: 50%;
		box-shadow: 0 0 8px currentColor;
	}

	.status-badge.enabled .status-dot {
		animation: pulse 2s ease-in-out infinite;
	}

	/* Job Status */
	.job-status {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.25rem 0.6rem;
		border-radius: 4px;
		font-size: 0.7rem;
		font-weight: 600;
		letter-spacing: 1px;
	}

	.job-status .status-indicator {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: currentColor;
	}

	.job-status.status-running {
		background: rgba(0, 255, 255, 0.1);
		color: #00ffff;
	}

	.job-status.status-running .status-indicator {
		animation: pulse 1s ease-in-out infinite;
	}

	.job-status.status-success {
		background: rgba(0, 255, 136, 0.1);
		color: #00ff88;
	}

	.job-status.status-failed {
		background: rgba(255, 50, 50, 0.1);
		color: #ff4466;
	}

	.job-status.status-pending {
		background: rgba(255, 170, 0, 0.1);
		color: #ffaa00;
	}

	.job-status.status-cancelled {
		background: rgba(100, 100, 100, 0.1);
		color: #888;
	}

	/* Progress */
	.progress-cell {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
	}

	.progress-bar {
		width: 100px;
		height: 6px;
		background: rgba(0, 0, 0, 0.4);
		border-radius: 3px;
		overflow: hidden;
	}

	.progress-fill {
		height: 100%;
		background: linear-gradient(90deg, #00ffff, #00ff88);
		border-radius: 3px;
		box-shadow: 0 0 10px #00ffff;
		transition: width 0.3s ease;
	}

	.progress-text {
		font-size: 0.75rem;
		color: #888;
	}

	.failed-count {
		color: #ff4466;
	}

	/* Other Badges */
	.task-count {
		padding: 0.2rem 0.5rem;
		background: rgba(0, 255, 255, 0.1);
		border-radius: 10px;
		font-size: 0.75rem;
		color: #00ffff;
	}

	.approval-badge {
		font-size: 0.7rem;
		color: #00ff88;
	}

	.approval-badge.required {
		color: #ffaa00;
	}

	.config-type {
		padding: 0.2rem 0.5rem;
		background: rgba(170, 102, 255, 0.1);
		border: 1px solid rgba(170, 102, 255, 0.3);
		border-radius: 4px;
		font-size: 0.7rem;
		color: #aa66ff;
	}

	.checksum {
		color: #555;
		font-size: 0.75rem;
	}

	.event-type {
		padding: 0.2rem 0.5rem;
		background: rgba(0, 255, 255, 0.1);
		border-radius: 4px;
		font-size: 0.7rem;
		color: #00ffff;
	}

	.target-cell {
		color: #666;
		font-size: 0.75rem;
	}

	.audit-result {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.7rem;
		font-weight: 600;
	}

	.target-count {
		font-size: 0.8rem;
		color: #888;
	}

	.timestamp {
		font-size: 0.8rem;
		color: #666;
	}

	/* Action Buttons */
	.actions {
		display: flex;
		gap: 0.4rem;
	}

	.action-btn {
		width: 32px;
		height: 32px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 6px;
		color: #00ffff;
		font-size: 0.9rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn:hover {
		background: rgba(0, 255, 255, 0.2);
		box-shadow: 0 0 10px rgba(0, 255, 255, 0.3);
		transform: translateY(-2px);
	}

	.action-btn.test {
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.action-btn.test:hover {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.3);
	}

	.action-btn.backup {
		border-color: rgba(170, 102, 255, 0.3);
		color: #aa66ff;
	}

	.action-btn.backup:hover {
		background: rgba(170, 102, 255, 0.2);
		box-shadow: 0 0 10px rgba(170, 102, 255, 0.3);
	}

	.action-btn.start {
		border-color: rgba(0, 255, 136, 0.3);
		color: #00ff88;
	}

	.action-btn.start:hover {
		background: rgba(0, 255, 136, 0.2);
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.3);
	}

	.action-btn.danger {
		border-color: rgba(255, 50, 50, 0.3);
		color: #ff6b6b;
	}

	.action-btn.danger:hover {
		background: rgba(255, 50, 50, 0.2);
		box-shadow: 0 0 10px rgba(255, 50, 50, 0.3);
	}

	/* Empty State */
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 3rem !important;
		text-align: center;
	}

	.empty-icon {
		font-size: 2.5rem;
		opacity: 0.3;
	}

	.empty-text {
		font-size: 0.85rem;
		letter-spacing: 2px;
		color: #444;
	}

	/* Responsive */
	@media (max-width: 768px) {
		.header-content {
			flex-direction: column;
			gap: 1rem;
			align-items: flex-start;
		}

		.header-right {
			width: 100%;
		}

		.refresh-btn {
			width: 100%;
			justify-content: center;
		}

		.stats-grid {
			grid-template-columns: repeat(2, 1fr);
		}

		.tabs {
			flex-wrap: wrap;
		}

		.sub-tabs {
			flex-wrap: wrap;
		}

		.form-grid {
			grid-template-columns: 1fr;
		}

		.cyber-table th,
		.cyber-table td {
			padding: 0.5rem;
			font-size: 0.75rem;
		}
	}
</style>
