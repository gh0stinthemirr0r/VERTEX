<script lang="ts">
	import { onMount } from 'svelte';
	import { fade, slide } from 'svelte/transition';
	import {
		Key, Server, Shield, Wifi, RefreshCw, Trash2, Star,
		CheckCircle, XCircle, AlertCircle, Eye, EyeOff, Copy, Check,
		Plus, Lock, ShieldAlert, ShieldCheck, Search, Filter,
		Download, Upload, FolderPlus, Tag, Edit2, Copy as Clone,
		Activity, ChevronDown, X, MoreVertical, Folder, ShieldCheck as VaultIcon
	} from 'lucide-svelte';
	import {
		pagenState,
		type DeviceType,
		type SslMode,
		type HealthStatus,
		type PaGenInput,
		type ConnectionSummary,
		type ConnectivityResult,
		type ConnectionSettingsUpdate,
		type ConnectionGroup,
		type ConnectionRole
	} from '$lib/state/pagen.svelte';

	// Form state
	let deviceType = $state<DeviceType>('panorama');
	let hostname = $state('');
	let port = $state(443);
	let useHttps = $state(true);
	let sslMode = $state<SslMode>('tofu');
	let knownFingerprint = $state<string | null>(null);
	let username = $state('a-');
	let password = $state('');
	let showPassword = $state(false);
	let connectionName = $state('');
	let connectionNameManuallyEdited = $state(false);
	let saveConnection = $state(true);

	// UI state
	let loading = $state(false);
	let testingConnection = $state(false);
	let connectivityResult = $state<ConnectivityResult | null>(null);
	let error = $state<string | null>(null);
	let success = $state<string | null>(null);
	let validatingId = $state<string | null>(null);
	let copiedKey = $state(false);

	// Modal states
	let showEditModal = $state(false);
	let showRegenerateModal = $state(false);
	let showGroupModal = $state(false);
	let showImportModal = $state(false);
	let editingConnection = $state<ConnectionSummary | null>(null);
	let regeneratingConnection = $state<ConnectionSummary | null>(null);

	// Edit form state
	let editName = $state('');
	let editHostname = $state('');
	let editPort = $state(443);
	let editSslMode = $state<SslMode>('tofu');
	let editDeviceType = $state<DeviceType>('panorama');

	// Regenerate form state
	let regenUsername = $state('');
	let regenPassword = $state('');
	let showRegenPassword = $state(false);

	// Group form state
	let newGroupName = $state('');
	let newGroupDescription = $state('');
	let newGroupColor = $state('#00f5ff');

	// Import state
	let importJson = $state('');
	let importMerge = $state(true);

	// Search/filter
	let localSearchQuery = $state('');

	// Validation errors
	let validationErrors = $state<Record<string, string>>({});

	// Computed verify_ssl from ssl_mode
	const verifySsl = $derived(sslMode === 'strict');

	// File input ref for import
	let fileInput: HTMLInputElement;

	onMount(async () => {
		await pagenState.initialize();
	});

	function buildInput(): PaGenInput {
		return {
			device_type: deviceType,
			hostname,
			port,
			use_https: useHttps,
			verify_ssl: verifySsl,
			ssl_mode: sslMode,
			known_fingerprint: knownFingerprint,
			username,
			password,
			connection_name: connectionNameManuallyEdited ? connectionName : hostname,
			save_connection: saveConnection,
			set_as_default: false,
			timeout_ms: 30000,
		};
	}

	async function handleTestConnectivity() {
		if (!hostname) {
			error = 'Please enter a hostname';
			return;
		}

		testingConnection = true;
		error = null;
		connectivityResult = null;

		try {
			const result = await pagenState.testConnectivity(
				deviceType,
				hostname,
				port,
				useHttps,
				verifySsl
			);
			connectivityResult = result;

			if (sslMode === 'tofu' && result.ssl_fingerprint && result.tofu_new_fingerprint) {
				knownFingerprint = result.ssl_fingerprint;
			}

			if (!result.success && result.error) {
				error = result.error.message;
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			testingConnection = false;
		}
	}

	async function handleGenerateKey() {
		const validation = await pagenState.validateInput(buildInput());
		if (!validation.valid) {
			validationErrors = {};
			for (const err of validation.errors) {
				validationErrors[err.field] = err.message;
			}
			error = 'Please fix the validation errors';
			return;
		}

		validationErrors = {};
		loading = true;
		error = null;
		success = null;

		try {
			const result = await pagenState.generateKey(buildInput());
			if (result.success) {
				success = `API key generated successfully for ${result.device_hostname || hostname}`;
				password = '';
				showPassword = false;
				if (result.saved) {
					connectionName = '';
				}
			} else if (result.error) {
				error = result.error.message;
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	async function handleValidateConnection(id: string) {
		validatingId = id;
		try {
			await pagenState.validateConnection(id);
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			validatingId = null;
		}
	}

	async function handleDeleteConnection(id: string, name: string) {
		if (!confirm(`Delete connection "${name}"?`)) return;
		try {
			await pagenState.deleteConnection(id);
			success = `Connection "${name}" deleted`;
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	async function handleClone(conn: ConnectionSummary) {
		const newName = prompt('Enter name for cloned connection:', `${conn.name} (Copy)`);
		if (!newName) return;

		try {
			await pagenState.cloneConnection(conn.id, newName);
			success = `Connection cloned as "${newName}"`;
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	function openEditModal(conn: ConnectionSummary) {
		editingConnection = conn;
		editName = conn.name;
		editHostname = conn.hostname;
		editPort = conn.port;
		editSslMode = conn.ssl_mode;
		editDeviceType = conn.device_type;
		showEditModal = true;
	}

	async function handleSaveEdit() {
		if (!editingConnection) return;

		try {
			const settings: ConnectionSettingsUpdate = {
				name: editName !== editingConnection.name ? editName : undefined,
				hostname: editHostname !== editingConnection.hostname ? editHostname : undefined,
				port: editPort !== editingConnection.port ? editPort : undefined,
				ssl_mode: editSslMode !== editingConnection.ssl_mode ? editSslMode : undefined,
				device_type: editDeviceType !== editingConnection.device_type ? editDeviceType : undefined,
			};

			await pagenState.updateConnectionSettings(editingConnection.id, settings);
			success = 'Connection updated';
			showEditModal = false;
			editingConnection = null;
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	function openRegenerateModal(conn: ConnectionSummary) {
		regeneratingConnection = conn;
		regenUsername = '';
		regenPassword = '';
		showRegenPassword = false;
		showRegenerateModal = true;
	}

	async function handleRegenerate() {
		if (!regeneratingConnection || !regenUsername || !regenPassword) return;

		loading = true;
		try {
			await pagenState.regenerateKey(regeneratingConnection.id, regenUsername, regenPassword);
			success = `API key regenerated for "${regeneratingConnection.name}"`;
			showRegenerateModal = false;
			regeneratingConnection = null;
			regenUsername = '';
			regenPassword = '';
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	async function handleCreateGroup() {
		if (!newGroupName.trim()) return;

		try {
			await pagenState.createGroup(newGroupName, newGroupDescription || undefined, newGroupColor);
			success = `Group "${newGroupName}" created`;
			newGroupName = '';
			newGroupDescription = '';
			showGroupModal = false;
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	async function handleDeleteGroup(group: ConnectionGroup) {
		if (!confirm(`Delete group "${group.name}"? Connections will be ungrouped.`)) return;

		try {
			await pagenState.deleteGroup(group.id);
			success = `Group "${group.name}" deleted`;
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	async function handleMoveToGroup(connId: string, groupId: string | null) {
		try {
			await pagenState.moveToGroup(connId, groupId);
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	async function handleExport() {
		try {
			const json = await pagenState.exportConnections();
			const blob = new Blob([json], { type: 'application/json' });
			const url = URL.createObjectURL(blob);
			const a = document.createElement('a');
			a.href = url;
			a.download = `pa-connections-${new Date().toISOString().split('T')[0]}.json`;
			a.click();
			URL.revokeObjectURL(url);
			success = 'Connections exported';
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	function handleFileSelect(event: Event) {
		const input = event.target as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;

		const reader = new FileReader();
		reader.onload = (e) => {
			importJson = e.target?.result as string;
		};
		reader.readAsText(file);
	}

	async function handleImport() {
		if (!importJson.trim()) return;

		try {
			const count = await pagenState.importConnections(importJson, importMerge);
			success = `Imported ${count} connections`;
			showImportModal = false;
			importJson = '';
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	async function handleHealthCheckAll() {
		try {
			await pagenState.healthCheckAll();
			success = 'Health check complete';
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	async function copyApiKey() {
		if (pagenState.lastResult?.api_key_masked) {
			try {
				await navigator.clipboard.writeText(pagenState.lastResult.api_key_masked);
				copiedKey = true;
				setTimeout(() => copiedKey = false, 2000);
			} catch (e) {
				console.error('Failed to copy:', e);
			}
		}
	}

	function handleSearchInput() {
		pagenState.searchQuery = localSearchQuery;
	}

	function getDeviceIcon(type: DeviceType) {
		return type === 'panorama' ? Server : Shield;
	}

	function getHealthColor(status: HealthStatus): string {
		switch (status) {
			case 'healthy': return '#00ff88';
			case 'degraded': return '#ffaa00';
			case 'unhealthy': return '#ff4466';
			case 'unreachable': return '#ff4466';
			default: return '#666';
		}
	}

	function formatDate(dateStr: string | null): string {
		if (!dateStr) return 'Never';
		const date = new Date(dateStr);
		return date.toLocaleDateString() + ' ' + date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
	}

	function getGroupName(groupId: string | null): string {
		if (!groupId) return 'Ungrouped';
		const group = pagenState.groups.find(g => g.id === groupId);
		return group?.name ?? 'Unknown';
	}
</script>

<div class="page">
	<!-- Header -->
	<header class="page-header">
		<div class="header-content">
			<div class="header-icon">
				<Key size={32} strokeWidth={1.5} />
			</div>
			<div class="header-text">
				<h1>VERTEX Connection Matrix</h1>
				<p>Palo Alto API Key Generator, API Vault, & Connection Management</p>
			</div>
		</div>
	</header>

	<!-- Alerts -->
	{#if error}
		<div class="alert alert-error" transition:slide={{ duration: 200 }}>
			<AlertCircle size={18} />
			<span>{error}</span>
			<button class="alert-close" onclick={() => error = null}>&times;</button>
		</div>
	{/if}

	{#if success}
		<div class="alert alert-success" transition:slide={{ duration: 200 }}>
			<CheckCircle size={18} />
			<span>{success}</span>
			<button class="alert-close" onclick={() => success = null}>&times;</button>
		</div>
	{/if}

	<div class="content-stack">
		<!-- Generate Key Section -->
		<section class="section">
			<div class="card">
				<div class="card-header">
					<div class="card-title">
						<Plus size={18} />
						<span>Generate API Key</span>
					</div>
				</div>

				<div class="card-body">
					<div class="form-grid">
						<!-- Left Column -->
						<div class="form-column">
							<div class="form-group">
								<label>Device Type</label>
								<div class="device-type-toggle">
									<button class="type-btn" class:active={deviceType === 'panorama'} onclick={() => deviceType = 'panorama'}>
										<Server size={16} /><span>Panorama</span>
									</button>
									<button class="type-btn" class:active={deviceType === 'firewall'} onclick={() => deviceType = 'firewall'}>
										<Shield size={16} /><span>Firewall</span>
									</button>
								</div>
							</div>

							<div class="form-group" class:has-error={validationErrors.hostname}>
								<label>Hostname / IP Address</label>
								<input type="text" bind:value={hostname} placeholder={deviceType === 'panorama' ? 'panorama.example.com' : 'firewall.example.com'} disabled={loading} />
								{#if validationErrors.hostname}<span class="field-error">{validationErrors.hostname}</span>{/if}
							</div>

							<div class="form-row">
								<div class="form-group port-group">
									<label>Port</label>
									<input type="number" bind:value={port} min="1" max="65535" disabled={loading} />
								</div>
								<div class="form-group checkbox-group">
									<label class="checkbox">
										<input type="checkbox" bind:checked={useHttps} disabled={loading} />
										<span>HTTPS</span>
									</label>
								</div>
							</div>

							<div class="form-group">
								<label>SSL Verification Mode</label>
								<div class="ssl-mode-toggle">
									<button class="ssl-btn" class:active={sslMode === 'tofu'} onclick={() => sslMode = 'tofu'} title="Trust On First Use">
										<Lock size={14} /><span>TOFU</span>
									</button>
									<button class="ssl-btn" class:active={sslMode === 'strict'} onclick={() => sslMode = 'strict'} title="Strict verification">
										<ShieldCheck size={14} /><span>Strict</span>
									</button>
									<button class="ssl-btn insecure" class:active={sslMode === 'insecure'} onclick={() => sslMode = 'insecure'} title="No verification">
										<ShieldAlert size={14} /><span>Insecure</span>
									</button>
								</div>
							</div>
						</div>

						<!-- Right Column -->
						<div class="form-column">
							<div class="form-group" class:has-error={validationErrors.username}>
								<label>A-Account</label>
								<input type="text" bind:value={username} placeholder="a-username" disabled={loading} />
								{#if validationErrors.username}<span class="field-error">{validationErrors.username}</span>{/if}
							</div>

							<div class="form-group" class:has-error={validationErrors.password}>
								<label>Password</label>
								<div class="password-input">
									{#if showPassword}
										<input type="text" bind:value={password} placeholder="Enter password" disabled={loading} />
									{:else}
										<input type="password" bind:value={password} placeholder="Enter password" disabled={loading} />
									{/if}
									<button class="eye-btn" onclick={() => showPassword = !showPassword} type="button">
										{#if showPassword}<EyeOff size={16} />{:else}<Eye size={16} />{/if}
									</button>
								</div>
								{#if validationErrors.password}<span class="field-error">{validationErrors.password}</span>{/if}
							</div>

							<div class="form-group">
								<label class="checkbox">
									<input type="checkbox" bind:checked={saveConnection} disabled={loading} />
									<span>Save Connection</span>
								</label>
							</div>

							{#if saveConnection}
								<div class="save-options" transition:slide={{ duration: 200 }}>
									<div class="form-group" class:has-error={validationErrors.connection_name}>
										<label>Connection Name</label>
										<input
											type="text"
											value={connectionNameManuallyEdited ? connectionName : hostname}
											oninput={(e) => {
												connectionName = (e.target as HTMLInputElement).value;
												connectionNameManuallyEdited = true;
											}}
											placeholder="Auto-fills from hostname"
											disabled={loading}
										/>
										{#if validationErrors.connection_name}<span class="field-error">{validationErrors.connection_name}</span>{/if}
									</div>
								</div>
							{/if}
						</div>
					</div>

					{#if connectivityResult}
						<div class="connectivity-result" class:success={connectivityResult.success} transition:slide={{ duration: 200 }}>
							<div class="result-header">
								{#if connectivityResult.success}<CheckCircle size={18} /><span>Connection Successful</span>
								{:else}<XCircle size={18} /><span>Connection Failed</span>{/if}
							</div>
							<div class="result-details">
								{#if connectivityResult.tcp_latency_ms}<span class="result-detail">Latency: {connectivityResult.tcp_latency_ms}ms</span>{/if}
							</div>
						</div>
					{/if}

					<div class="form-actions">
						<button class="btn btn-secondary" onclick={handleTestConnectivity} disabled={loading || testingConnection}>
							{#if testingConnection}<RefreshCw size={16} class="spinning" />{:else}<Wifi size={16} />{/if}
							Test Connection
						</button>
						<button class="btn btn-primary" onclick={handleGenerateKey} disabled={loading || testingConnection}>
							{#if loading}<RefreshCw size={16} class="spinning" />{:else}<Key size={16} />{/if}
							Generate Key
						</button>
					</div>
				</div>
			</div>

			{#if pagenState.lastResult?.success}
				<div class="card success-card" transition:slide={{ duration: 200 }}>
					<div class="card-header success">
						<div class="card-title"><CheckCircle size={18} /><span>API Key Generated</span></div>
					</div>
					<div class="card-body">
						<div class="result-grid">
							<div class="result-item"><span class="result-label">Device</span><span class="result-value">{pagenState.lastResult.device_hostname || hostname}</span></div>
							{#if pagenState.lastResult.device_model}<div class="result-item"><span class="result-label">Model</span><span class="result-value">{pagenState.lastResult.device_model}</span></div>{/if}
							{#if pagenState.lastResult.device_version}<div class="result-item"><span class="result-label">Version</span><span class="result-value">{pagenState.lastResult.device_version}</span></div>{/if}
							{#if pagenState.lastResult.key_role}<div class="result-item"><span class="result-label">Role</span><span class="result-value role">{pagenState.lastResult.key_role}</span></div>{/if}
						</div>
						{#if pagenState.lastResult.api_key_masked}
							<div class="api-key-display">
								<code>{pagenState.lastResult.api_key_masked}</code>
								<button class="copy-btn" onclick={copyApiKey} title="Copy API Key">
									{#if copiedKey}<Check size={16} />{:else}<Copy size={16} />{/if}
								</button>
							</div>
						{/if}
						{#if pagenState.lastResult.saved}
							<div class="saved-badge"><CheckCircle size={14} />Saved to connections</div>
						{/if}
					</div>
				</div>
			{/if}
		</section>

		<!-- Connection Manager Section -->
		<section class="section">
			<div class="card">
				<div class="card-header">
					<div class="card-title">
						<Server size={18} />
						<span>Connection Manager</span>
						{#if pagenState.connectionCount > 0}<span class="count-badge">{pagenState.connectionCount}</span>{/if}
						<span class="vault-badge" title="API Keys are AES-256 encrypted"><VaultIcon size={12} />Vault Encrypted</span>
					</div>
					<div class="header-actions">
						<button class="icon-btn" onclick={handleHealthCheckAll} disabled={pagenState.isHealthChecking} title="Health Check All">
							{#if pagenState.isHealthChecking}<RefreshCw size={14} class="spinning" />{:else}<Activity size={14} />{/if}
						</button>
						<button class="icon-btn" onclick={() => showGroupModal = true} title="Create Group">
							<FolderPlus size={14} />
						</button>
						<button class="icon-btn" onclick={() => showImportModal = true} title="Import">
							<Upload size={14} />
						</button>
						<button class="icon-btn" onclick={handleExport} title="Export">
							<Download size={14} />
						</button>
						<button class="icon-btn" onclick={() => pagenState.fetchConnections()} title="Refresh">
							<RefreshCw size={14} />
						</button>
					</div>
				</div>

				<div class="card-body">
					<!-- Search and Filters -->
					<div class="filter-bar">
						<div class="search-box">
							<Search size={14} />
							<input type="text" placeholder="Search connections..." bind:value={localSearchQuery} oninput={handleSearchInput} />
							{#if localSearchQuery}
								<button class="clear-btn" onclick={() => { localSearchQuery = ''; pagenState.searchQuery = ''; }}><X size={12} /></button>
							{/if}
						</div>
						<div class="filter-buttons">
							<select bind:value={pagenState.filterDeviceType} class="filter-select">
								<option value={null}>All Types</option>
								<option value="panorama">Panorama</option>
								<option value="firewall">Firewall</option>
							</select>
							<select bind:value={pagenState.filterGroupId} class="filter-select">
								<option value={null}>All Groups</option>
								<option value="">Ungrouped</option>
								{#each pagenState.groups as group}
									<option value={group.id}>{group.name}</option>
								{/each}
							</select>
							<select bind:value={pagenState.filterHealthStatus} class="filter-select">
								<option value={null}>All Health</option>
								<option value="healthy">Healthy</option>
								<option value="degraded">Degraded</option>
								<option value="unhealthy">Unhealthy</option>
								<option value="unreachable">Unreachable</option>
							</select>
							{#if pagenState.searchQuery || pagenState.filterDeviceType || pagenState.filterGroupId || pagenState.filterHealthStatus}
								<button class="clear-filters-btn" onclick={() => { localSearchQuery = ''; pagenState.clearFilters(); }}>Clear</button>
							{/if}
						</div>
					</div>

					<!-- Groups -->
					{#if pagenState.groups.length > 0}
						<div class="groups-bar">
							{#each pagenState.groups as group}
								<div class="group-chip" style="--group-color: {group.color || '#00f5ff'}">
									<Folder size={12} />
									<span>{group.name}</span>
									<span class="group-count">{pagenState.connections.filter(c => c.group_id === group.id).length}</span>
									<button class="group-delete" onclick={() => handleDeleteGroup(group)} title="Delete group"><X size={10} /></button>
								</div>
							{/each}
						</div>
					{/if}

					<!-- Connections List -->
					{#if pagenState.filteredConnections.length === 0}
						<div class="empty-state">
							<Key size={32} />
							<p>{pagenState.connectionCount === 0 ? 'No saved connections' : 'No connections match filters'}</p>
							<span>{pagenState.connectionCount === 0 ? 'Generate an API key to get started' : 'Try adjusting your search or filters'}</span>
						</div>
					{:else}
						<div class="connections-grid">
							{#each pagenState.filteredConnections as conn (conn.id)}
								<div class="connection-item" class:is-default={conn.is_default} class:is-invalid={!conn.is_valid} transition:slide={{ duration: 200 }}>
									<div class="connection-header">
										<div class="connection-icon">
											<svelte:component this={getDeviceIcon(conn.device_type)} size={18} />
										</div>
										<div class="connection-info">
											<div class="connection-name">
												{conn.name}
												{#if conn.is_default}<Star size={12} class="default-icon" />{/if}
											</div>
											<div class="connection-host">{conn.hostname}:{conn.port}</div>
										</div>
										<div class="health-indicator" style="color: {getHealthColor(conn.health_status)}" title={conn.health_status}>
											{#if conn.health_status === 'healthy'}<CheckCircle size={16} />
											{:else if conn.health_status === 'degraded'}<AlertCircle size={16} />
											{:else if conn.health_status === 'unhealthy' || conn.health_status === 'unreachable'}<XCircle size={16} />
											{:else}<AlertCircle size={16} />{/if}
										</div>
									</div>

									<div class="connection-details">
										<span class="device-type-badge" class:panorama={conn.device_type === 'panorama'} class:firewall={conn.device_type === 'firewall'}>
											{conn.device_type === 'panorama' ? 'PANORAMA' : 'FIREWALL'}
										</span>
										{#if conn.device_model}<span>{conn.device_model}</span>{/if}
										{#if conn.device_version}<span>v{conn.device_version}</span>{/if}
										{#if conn.key_role && conn.key_role !== 'custom'}<span class="role-badge">{conn.key_role}</span>{/if}
										{#if conn.last_latency_ms}<span class="latency">{conn.last_latency_ms}ms</span>{/if}
									</div>

									{#if conn.group_id || conn.tags.length > 0}
										<div class="connection-tags">
											{#if conn.group_id}<span class="tag group-tag"><Folder size={10} />{getGroupName(conn.group_id)}</span>{/if}
											{#each conn.tags as tag}<span class="tag">{tag}</span>{/each}
										</div>
									{/if}

									<div class="connection-meta">
										<span>Validated: {formatDate(conn.last_validated)}</span>
									</div>

									<div class="connection-actions">
										<button class="action-btn" onclick={() => openEditModal(conn)} title="Edit"><Edit2 size={14} /></button>
										<button class="action-btn" onclick={() => openRegenerateModal(conn)} title="Regenerate Key"><Key size={14} /></button>
										<button class="action-btn" onclick={() => handleClone(conn)} title="Clone"><Clone size={14} /></button>
										<button class="action-btn" onclick={() => handleValidateConnection(conn.id)} disabled={validatingId === conn.id} title="Validate">
											{#if validatingId === conn.id}<RefreshCw size={14} class="spinning" />{:else}<RefreshCw size={14} />{/if}
										</button>
										<select class="group-select" value={conn.group_id || ''} onchange={(e) => handleMoveToGroup(conn.id, (e.target as HTMLSelectElement).value || null)}>
											<option value="">No Group</option>
											{#each pagenState.groups as group}
												<option value={group.id}>{group.name}</option>
											{/each}
										</select>
										<button class="action-btn delete" onclick={() => handleDeleteConnection(conn.id, conn.name)} title="Delete"><Trash2 size={14} /></button>
									</div>
								</div>
							{/each}
						</div>
					{/if}
				</div>
			</div>

			<!-- Connection Role Assignments -->
			<div class="card roles-card">
				<div class="card-header roles">
					<div class="card-title"><Server size={18} /><span>Connection Assignments</span></div>
				</div>
				<div class="card-body">
					<p class="roles-description">Assign connections to specific roles for the VERTEX dashboard and integrations.</p>

					<!-- Panorama Assignments -->
					<div class="roles-grid">
						<!-- Primary Panorama -->
						<div class="role-item panorama">
							<div class="role-header">
								<Server size={16} />
								<span class="role-label">Primary Panorama</span>
								<span class="role-badge default">DEFAULT</span>
							</div>
							<p class="role-description">Default connection for CNTRL Panorama Dashboard, managed firewalls, and all Panorama API integrations</p>
							<select
								class="role-select"
								value={pagenState.connectionRoles.primary_panorama || ''}
								onchange={(e) => pagenState.setConnectionRole('primary_panorama', (e.target as HTMLSelectElement).value || null)}
							>
								<option value="">Not Assigned</option>
								{#each pagenState.panoramaConnections as conn}
									<option value={conn.id}>{conn.name} ({conn.hostname})</option>
								{/each}
							</select>
							{#if pagenState.primaryPanorama}
								<div class="role-status connected">
									<Wifi size={12} />
									<span>{pagenState.primaryPanorama.hostname}</span>
								</div>
							{/if}
						</div>

						<!-- Secondary Panorama -->
						<div class="role-item panorama secondary">
							<div class="role-header">
								<Server size={16} />
								<span class="role-label">Secondary Panorama</span>
							</div>
							<p class="role-description">HA pair for Panorama Dashboard dual-plane view</p>
							<select
								class="role-select"
								value={pagenState.connectionRoles.secondary_panorama || ''}
								onchange={(e) => pagenState.setConnectionRole('secondary_panorama', (e.target as HTMLSelectElement).value || null)}
							>
								<option value="">Not Assigned</option>
								{#each pagenState.panoramaConnections as conn}
									<option value={conn.id}>{conn.name} ({conn.hostname})</option>
								{/each}
							</select>
							{#if pagenState.secondaryPanorama}
								<div class="role-status connected">
									<Wifi size={12} />
									<span>{pagenState.secondaryPanorama.hostname}</span>
								</div>
							{/if}
						</div>
					</div>

					<!-- Log Analysis Fleet Management -->
					<div class="fleet-section">
						<div class="fleet-header">
							<div class="fleet-title">
								<Activity size={18} />
								<span>Log Analysis Fleet Management</span>
								<span class="fleet-count">{pagenState.firewallFleetCount} devices</span>
							</div>
							<p class="fleet-description">Add Panorama or Firewall connections for EKLIPSE/OMNIS log analysis and monitoring.</p>
						</div>

						<!-- Add Device to Fleet -->
						<div class="fleet-add">
							<select
								class="fleet-select"
								onchange={(e) => {
									const select = e.target as HTMLSelectElement;
									if (select.value) {
										pagenState.addFirewallToFleet(select.value);
										select.value = '';
									}
								}}
							>
								<option value="">Add device to analysis fleet...</option>
								<optgroup label="Panorama">
									{#each pagenState.panoramaConnections.filter(c => !pagenState.isFirewallInFleet(c.id)) as conn}
										<option value={conn.id}>{conn.name} ({conn.hostname})</option>
									{/each}
								</optgroup>
								<optgroup label="Firewalls">
									{#each pagenState.firewallConnections.filter(c => !pagenState.isFirewallInFleet(c.id)) as conn}
										<option value={conn.id}>{conn.name} ({conn.hostname})</option>
									{/each}
								</optgroup>
							</select>
						</div>

						<!-- Fleet List -->
						{#if pagenState.firewallFleet.length === 0}
							<div class="fleet-empty">
								<Activity size={24} />
								<p>No devices in analysis fleet</p>
								<span>Select a Panorama or Firewall above to add it to the fleet</span>
							</div>
						{:else}
							<div class="fleet-list">
								{#each pagenState.firewallFleet as fw, index (fw.id)}
									<div class="fleet-item" class:focused={pagenState.connectionRoles.focused_device === fw.id} transition:slide={{ duration: 150 }}>
										<div class="fleet-item-index">{index + 1}</div>
										<div class="fleet-item-icon">
											{#if fw.device_type === 'panorama'}<Server size={16} />{:else}<Shield size={16} />{/if}
										</div>
										<div class="fleet-item-info">
											<span class="fleet-item-name">{fw.name}</span>
											<span class="fleet-item-host">{fw.hostname}:{fw.port}</span>
											<span class="fleet-item-type">{fw.device_type === 'panorama' ? 'PANORAMA' : 'FIREWALL'}</span>
										</div>
										<div class="fleet-item-health" style="color: {getHealthColor(fw.health_status)}">
											{#if fw.health_status === 'healthy'}<CheckCircle size={14} />
											{:else if fw.health_status === 'degraded'}<AlertCircle size={14} />
											{:else}<XCircle size={14} />{/if}
										</div>
										<button
											class="fleet-item-focus"
											class:active={pagenState.connectionRoles.focused_device === fw.id}
											onclick={() => pagenState.setFocusedDevice(pagenState.connectionRoles.focused_device === fw.id ? null : fw.id)}
											title={pagenState.connectionRoles.focused_device === fw.id ? 'Remove focus' : 'Set as focus device for log analysis'}
										>
											<Star size={14} />
										</button>
										<button
											class="fleet-item-remove"
											onclick={() => pagenState.removeFirewallFromFleet(fw.id)}
											title="Remove from fleet"
										>
											<X size={14} />
										</button>
									</div>
								{/each}
							</div>
						{/if}
					</div>
				</div>
			</div>
		</section>
	</div>
</div>

<!-- Edit Modal -->
{#if showEditModal && editingConnection}
	<div class="modal-overlay" onclick={() => showEditModal = false}>
		<div class="modal" onclick={(e) => e.stopPropagation()}>
			<div class="modal-header">
				<h3>Edit Connection</h3>
				<button class="modal-close" onclick={() => showEditModal = false}><X size={18} /></button>
			</div>
			<div class="modal-body">
				<div class="form-group">
					<label>Name</label>
					<input type="text" bind:value={editName} />
				</div>
				<div class="form-group">
					<label>Hostname</label>
					<input type="text" bind:value={editHostname} />
				</div>
				<div class="form-row">
					<div class="form-group">
						<label>Port</label>
						<input type="number" bind:value={editPort} min="1" max="65535" />
					</div>
					<div class="form-group">
						<label>Device Type</label>
						<select bind:value={editDeviceType}>
							<option value="panorama">Panorama</option>
							<option value="firewall">Firewall</option>
						</select>
					</div>
				</div>
				<div class="form-group">
					<label>SSL Mode</label>
					<select bind:value={editSslMode}>
						<option value="tofu">TOFU</option>
						<option value="strict">Strict</option>
						<option value="insecure">Insecure</option>
					</select>
				</div>
			</div>
			<div class="modal-footer">
				<button class="btn btn-secondary" onclick={() => showEditModal = false}>Cancel</button>
				<button class="btn btn-primary" onclick={handleSaveEdit}>Save Changes</button>
			</div>
		</div>
	</div>
{/if}

<!-- Regenerate Modal -->
{#if showRegenerateModal && regeneratingConnection}
	<div class="modal-overlay" onclick={() => showRegenerateModal = false}>
		<div class="modal" onclick={(e) => e.stopPropagation()}>
			<div class="modal-header">
				<h3>Regenerate API Key</h3>
				<button class="modal-close" onclick={() => showRegenerateModal = false}><X size={18} /></button>
			</div>
			<div class="modal-body">
				<p class="modal-description">Enter credentials to generate a new API key for <strong>{regeneratingConnection.name}</strong>.</p>
				<div class="form-group">
					<label>Username</label>
					<input type="text" bind:value={regenUsername} placeholder="admin" />
				</div>
				<div class="form-group">
					<label>Password</label>
					<div class="password-input">
						{#if showRegenPassword}
							<input type="text" bind:value={regenPassword} placeholder="Enter password" />
						{:else}
							<input type="password" bind:value={regenPassword} placeholder="Enter password" />
						{/if}
						<button class="eye-btn" onclick={() => showRegenPassword = !showRegenPassword} type="button">
							{#if showRegenPassword}<EyeOff size={16} />{:else}<Eye size={16} />{/if}
						</button>
					</div>
				</div>
			</div>
			<div class="modal-footer">
				<button class="btn btn-secondary" onclick={() => showRegenerateModal = false}>Cancel</button>
				<button class="btn btn-primary" onclick={handleRegenerate} disabled={loading || !regenUsername || !regenPassword}>
					{#if loading}<RefreshCw size={16} class="spinning" />{/if}
					Regenerate Key
				</button>
			</div>
		</div>
	</div>
{/if}

<!-- Create Group Modal -->
{#if showGroupModal}
	<div class="modal-overlay" onclick={() => showGroupModal = false}>
		<div class="modal" onclick={(e) => e.stopPropagation()}>
			<div class="modal-header">
				<h3>Create Group</h3>
				<button class="modal-close" onclick={() => showGroupModal = false}><X size={18} /></button>
			</div>
			<div class="modal-body">
				<div class="form-group">
					<label>Group Name</label>
					<input type="text" bind:value={newGroupName} placeholder="Production" />
				</div>
				<div class="form-group">
					<label>Description (optional)</label>
					<input type="text" bind:value={newGroupDescription} placeholder="Production environment devices" />
				</div>
				<div class="form-group">
					<label>Color</label>
					<input type="color" bind:value={newGroupColor} />
				</div>
			</div>
			<div class="modal-footer">
				<button class="btn btn-secondary" onclick={() => showGroupModal = false}>Cancel</button>
				<button class="btn btn-primary" onclick={handleCreateGroup} disabled={!newGroupName.trim()}>Create Group</button>
			</div>
		</div>
	</div>
{/if}

<!-- Import Modal -->
{#if showImportModal}
	<div class="modal-overlay" onclick={() => showImportModal = false}>
		<div class="modal" onclick={(e) => e.stopPropagation()}>
			<div class="modal-header">
				<h3>Import Connections</h3>
				<button class="modal-close" onclick={() => showImportModal = false}><X size={18} /></button>
			</div>
			<div class="modal-body">
				<div class="form-group">
					<label>Select File</label>
					<input type="file" accept=".json" onchange={handleFileSelect} bind:this={fileInput} />
				</div>
				<div class="form-group">
					<label class="checkbox">
						<input type="checkbox" bind:checked={importMerge} />
						<span>Merge with existing connections (uncheck to replace all)</span>
					</label>
				</div>
				{#if importJson}
					<div class="import-preview">
						<span>File loaded: Ready to import</span>
					</div>
				{/if}
			</div>
			<div class="modal-footer">
				<button class="btn btn-secondary" onclick={() => showImportModal = false}>Cancel</button>
				<button class="btn btn-primary" onclick={handleImport} disabled={!importJson}>Import</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.page {
		padding: 1.5rem;
		max-width: 1000px;
		margin: 0 auto;
	}

	.page-header { margin-bottom: 1.5rem; }
	.header-content { display: flex; align-items: center; gap: 1rem; }
	.header-icon {
		width: 48px; height: 48px; display: flex; align-items: center; justify-content: center;
		background: linear-gradient(135deg, rgba(0, 245, 255, 0.2), rgba(0, 200, 255, 0.1));
		border-radius: 12px; color: #00f5ff;
	}
	.header-text h1 {
		margin: 0; font-size: 1.5rem; font-weight: 700;
		background: linear-gradient(135deg, #00f5ff, #00c8ff);
		-webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text;
	}
	.header-text p { margin: 0.25rem 0 0; font-size: 0.8rem; color: #666; }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1rem; border-radius: 8px; margin-bottom: 1rem; font-size: 0.85rem; }
	.alert-error { background: rgba(255, 68, 68, 0.1); border: 1px solid rgba(255, 68, 68, 0.3); color: #ff6b6b; }
	.alert-success { background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.3); color: #00ff88; }
	.alert span { flex: 1; }
	.alert-close { background: none; border: none; color: inherit; font-size: 1.25rem; cursor: pointer; opacity: 0.7; }
	.alert-close:hover { opacity: 1; }

	.content-stack { display: flex; flex-direction: column; gap: 1.5rem; }
	.section { display: flex; flex-direction: column; gap: 1rem; }

	.card { background: rgba(10, 10, 20, 0.6); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; overflow: hidden; }
	.card-header { display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); background: rgba(0, 0, 0, 0.2); }
	.card-header.success { background: rgba(0, 255, 136, 0.1); border-bottom-color: rgba(0, 255, 136, 0.2); }
	.card-header.success .card-title { color: #00ff88; }
	.card-header.default { background: rgba(0, 245, 255, 0.1); border-bottom-color: rgba(0, 245, 255, 0.2); }
	.card-header.default .card-title { color: #00f5ff; }
	.card-title { display: flex; align-items: center; gap: 0.5rem; font-size: 0.75rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px; color: #888; }
	.card-body { padding: 1rem; }

	.header-actions { display: flex; gap: 0.4rem; }
	.icon-btn { display: flex; align-items: center; justify-content: center; width: 28px; height: 28px; background: rgba(0, 245, 255, 0.1); border: 1px solid rgba(0, 245, 255, 0.3); border-radius: 6px; color: #00f5ff; cursor: pointer; transition: all 0.2s ease; }
	.icon-btn:hover { background: rgba(0, 245, 255, 0.08); }
	.icon-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.count-badge { background: #00f5ff; color: #000; padding: 0.1rem 0.4rem; border-radius: 8px; font-size: 0.65rem; font-weight: 700; }
	.vault-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		margin-left: 0.5rem;
		padding: 0.15rem 0.5rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		font-size: 0.55rem;
		font-weight: 600;
		color: #00ff88;
		text-transform: uppercase;
		letter-spacing: 0.5px;
	}

	.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 1.5rem; }
	@media (max-width: 768px) { .form-grid { grid-template-columns: 1fr; } }
	.form-column { display: flex; flex-direction: column; }
	.form-group { margin-bottom: 1rem; }
	.form-group label { display: block; margin-bottom: 0.4rem; font-size: 0.7rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px; color: #666; }
	.form-group input[type="text"], .form-group input[type="password"], .form-group input[type="number"], .form-group select {
		width: 100%; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; outline: none; transition: border-color 0.2s ease;
	}
	.form-group input:focus, .form-group select:focus { border-color: #00f5ff; }
	.form-group input:disabled, .form-group select:disabled { opacity: 0.5; }
	.form-group.has-error input { border-color: #ff4466; }
	.field-error { display: block; margin-top: 0.3rem; font-size: 0.7rem; color: #ff4466; }

	.form-row { display: grid; grid-template-columns: 100px 1fr; gap: 1rem; align-items: start; }
	.port-group input { width: 100%; }
	.checkbox-group { display: flex; gap: 1rem; padding-top: 1.5rem; }
	.checkbox { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; font-size: 0.8rem; color: #888; }
	.checkbox:hover { color: #e0e0e0; }
	.checkbox input { width: 14px; height: 14px; accent-color: #00f5ff; }

	.password-input { position: relative; display: flex; }
	.password-input input { flex: 1; padding-right: 2.5rem; }
	.eye-btn { position: absolute; right: 0.5rem; top: 50%; transform: translateY(-50%); background: none; border: none; color: #666; cursor: pointer; padding: 0.25rem; }
	.eye-btn:hover { color: #00f5ff; }

	.device-type-toggle, .ssl-mode-toggle { display: flex; gap: 0.5rem; }
	.type-btn, .ssl-btn {
		flex: 1; display: flex; align-items: center; justify-content: center; gap: 0.4rem;
		padding: 0.5rem 0.75rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px; color: #666; font-size: 0.75rem; cursor: pointer; transition: all 0.2s ease;
	}
	.type-btn:hover, .ssl-btn:hover { border-color: rgba(255, 255, 255, 0.2); color: #888; }
	.type-btn.active, .ssl-btn.active { background: rgba(0, 245, 255, 0.08); border-color: rgba(0, 245, 255, 0.25); color: #00f5ff; }
	.ssl-btn.insecure.active { background: rgba(255, 68, 68, 0.1); border-color: rgba(255, 68, 68, 0.4); color: #ff6b6b; }

	.connectivity-result { padding: 0.75rem 1rem; border-radius: 8px; margin: 1rem 0; border: 1px solid; }
	.connectivity-result.success { background: rgba(0, 255, 136, 0.1); border-color: rgba(0, 255, 136, 0.3); color: #00ff88; }
	.connectivity-result:not(.success) { background: rgba(255, 68, 68, 0.1); border-color: rgba(255, 68, 68, 0.3); color: #ff6b6b; }
	.result-header { display: flex; align-items: center; gap: 0.5rem; font-size: 0.8rem; font-weight: 600; }
	.result-details { display: flex; flex-wrap: wrap; gap: 1rem; margin-top: 0.4rem; }
	.result-detail { font-size: 0.7rem; opacity: 0.8; }

	.form-actions { display: flex; gap: 0.75rem; margin-top: 1.25rem; }
	.btn { display: inline-flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; border: none; border-radius: 8px; font-family: inherit; font-size: 0.75rem; font-weight: 600; cursor: pointer; transition: all 0.2s ease; }
	.btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.btn-primary { background: linear-gradient(135deg, #00f5ff, #00c8ff); color: #000; }
	.btn-primary:hover:not(:disabled) { transform: translateY(-1px); box-shadow: 0 2px 8px rgba(0, 245, 255, 0.15); }
	.btn-secondary { background: rgba(0, 245, 255, 0.1); border: 1px solid rgba(0, 245, 255, 0.3); color: #00f5ff; }
	.btn-secondary:hover:not(:disabled) { background: rgba(0, 245, 255, 0.08); }

	.save-options { padding: 0.75rem; background: rgba(0, 0, 0, 0.2); border-radius: 8px; margin-bottom: 1rem; }
	.save-options .form-group:last-child { margin-bottom: 0; }

	.success-card { border-color: rgba(0, 255, 136, 0.2); }
	.result-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.75rem; margin-bottom: 1rem; }
	@media (max-width: 768px) { .result-grid { grid-template-columns: repeat(2, 1fr); } }
	.result-item { display: flex; flex-direction: column; gap: 0.2rem; }
	.result-label { font-size: 0.65rem; text-transform: uppercase; letter-spacing: 0.5px; color: #666; }
	.result-value { font-size: 0.85rem; color: #e0e0e0; }
	.result-value.role { color: #00f5ff; }

	.api-key-display { display: flex; align-items: center; gap: 0.5rem; margin: 1rem 0; }
	.api-key-display code { flex: 1; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; font-family: 'Share Tech Mono', monospace; font-size: 0.75rem; color: #00ff88; overflow: hidden; text-overflow: ellipsis; }
	.copy-btn { display: flex; align-items: center; justify-content: center; width: 32px; height: 32px; background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.3); border-radius: 6px; color: #00ff88; cursor: pointer; transition: all 0.2s ease; }
	.copy-btn:hover { background: rgba(0, 255, 136, 0.1); }

	.saved-badge { display: inline-flex; align-items: center; gap: 0.4rem; padding: 0.4rem 0.75rem; background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; font-size: 0.75rem; color: #00ff88; }
	.default-star { color: #00f5ff; }

	/* Filter Bar */
	.filter-bar { display: flex; gap: 0.75rem; margin-bottom: 1rem; flex-wrap: wrap; }
	.search-box { flex: 1; min-width: 200px; position: relative; display: flex; align-items: center; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; padding: 0 0.75rem; }
	.search-box input { flex: 1; background: none; border: none; color: #e0e0e0; padding: 0.5rem; font-size: 0.8rem; outline: none; }
	.search-box input::placeholder { color: #555; }
	.clear-btn { background: none; border: none; color: #666; cursor: pointer; padding: 0.25rem; }
	.clear-btn:hover { color: #ff4466; }
	.filter-buttons { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	.filter-select { padding: 0.5rem 0.75rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #e0e0e0; font-size: 0.75rem; cursor: pointer; }
	.filter-select:focus { border-color: #00f5ff; outline: none; }
	.clear-filters-btn { padding: 0.5rem 0.75rem; background: rgba(255, 68, 68, 0.1); border: 1px solid rgba(255, 68, 68, 0.3); border-radius: 6px; color: #ff6b6b; font-size: 0.75rem; cursor: pointer; }
	.clear-filters-btn:hover { background: rgba(255, 68, 68, 0.2); }

	/* Groups Bar */
	.groups-bar { display: flex; gap: 0.5rem; margin-bottom: 1rem; flex-wrap: wrap; }
	.group-chip { display: inline-flex; align-items: center; gap: 0.4rem; padding: 0.3rem 0.6rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--group-color, #00f5ff); border-radius: 12px; font-size: 0.7rem; color: var(--group-color, #00f5ff); }
	.group-count { background: var(--group-color, #00f5ff); color: #000; padding: 0.1rem 0.3rem; border-radius: 6px; font-size: 0.6rem; font-weight: 700; }
	.group-delete { background: none; border: none; color: #666; cursor: pointer; padding: 0; margin-left: 0.25rem; }
	.group-delete:hover { color: #ff4466; }

	/* Connections Grid */
	.connections-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 0.75rem; }
	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 2rem; text-align: center; color: #555; }
	.empty-state p { margin: 0.75rem 0 0.25rem; font-size: 0.85rem; color: #888; }
	.empty-state span { font-size: 0.75rem; }

	.connection-item { padding: 0.75rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px; transition: all 0.2s ease; }
	.connection-item:hover { border-color: rgba(0, 245, 255, 0.15); }
	.connection-item.is-default { border-color: rgba(0, 245, 255, 0.3); background: rgba(0, 245, 255, 0.05); }
	.connection-item.is-invalid { border-color: rgba(255, 68, 68, 0.3); }

	.connection-header { display: flex; align-items: center; gap: 0.75rem; }
	.connection-icon { width: 32px; height: 32px; display: flex; align-items: center; justify-content: center; background: rgba(0, 245, 255, 0.1); border-radius: 6px; color: #00f5ff; }
	.connection-info { flex: 1; }
	.connection-name { display: flex; align-items: center; gap: 0.4rem; font-size: 0.85rem; font-weight: 600; color: #e0e0e0; }
	.default-icon { color: #00f5ff; }
	.connection-host { font-size: 0.75rem; color: #00f5ff; font-family: 'Share Tech Mono', monospace; }
	.health-indicator { display: flex; align-items: center; }

	.connection-details { display: flex; gap: 0.75rem; margin: 0.5rem 0; padding-left: 2.75rem; font-size: 0.7rem; color: #666; flex-wrap: wrap; align-items: center; }
	.device-type-badge { padding: 0.15rem 0.4rem; border-radius: 4px; font-size: 0.6rem; font-weight: 700; letter-spacing: 0.5px; }
	.device-type-badge.panorama { background: rgba(0, 245, 255, 0.15); color: #00f5ff; border: 1px solid rgba(0, 245, 255, 0.3); }
	.device-type-badge.firewall { background: rgba(191, 0, 255, 0.15); color: #bf00ff; border: 1px solid rgba(191, 0, 255, 0.3); }
	.role-badge { color: #00f5ff; }
	.latency { color: #888; }

	.connection-tags { display: flex; gap: 0.4rem; padding-left: 2.75rem; margin-bottom: 0.5rem; flex-wrap: wrap; }
	.tag { display: inline-flex; align-items: center; gap: 0.25rem; padding: 0.15rem 0.4rem; background: rgba(255, 255, 255, 0.05); border-radius: 4px; font-size: 0.6rem; color: #888; }
	.tag.group-tag { background: rgba(0, 245, 255, 0.1); color: #00f5ff; }

	.connection-meta { padding-left: 2.75rem; font-size: 0.65rem; color: #555; }
	.connection-actions { display: flex; gap: 0.4rem; margin-top: 0.75rem; padding-left: 2.75rem; flex-wrap: wrap; align-items: center; }
	.action-btn { display: flex; align-items: center; justify-content: center; width: 28px; height: 28px; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #666; cursor: pointer; transition: all 0.2s ease; }
	.action-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.action-btn:hover:not(:disabled) { background: rgba(0, 245, 255, 0.05); border-color: rgba(0, 245, 255, 0.2); color: #00f5ff; }
	.action-btn.delete:hover:not(:disabled) { background: rgba(255, 68, 68, 0.1); border-color: rgba(255, 68, 68, 0.4); color: #ff4466; }

	.group-select { padding: 0.3rem 0.5rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 6px; color: #888; font-size: 0.65rem; cursor: pointer; }

	/* Default Card */
	.default-card { border-color: rgba(0, 245, 255, 0.2); }
	.default-info { margin-bottom: 0.75rem; }
	.default-name { font-size: 1rem; font-weight: 600; color: #00f5ff; }
	.default-host { font-size: 0.8rem; color: #00f5ff; font-family: 'Share Tech Mono', monospace; }
	.default-type { display: inline-flex; align-items: center; gap: 0.3rem; margin-top: 0.4rem; font-size: 0.7rem; color: #666; }
	.default-note { margin: 0; font-size: 0.75rem; color: #555; font-style: italic; }

	/* Modals */
	.modal-overlay { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.7); display: flex; align-items: center; justify-content: center; z-index: 1000; }
	.modal { background: rgba(20, 20, 30, 0.95); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 12px; width: 90%; max-width: 450px; max-height: 90vh; overflow: auto; }
	.modal-header { display: flex; align-items: center; justify-content: space-between; padding: 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.modal-header h3 { margin: 0; font-size: 1rem; color: #00f5ff; }
	.modal-close { background: none; border: none; color: #666; cursor: pointer; }
	.modal-close:hover { color: #ff4466; }
	.modal-body { padding: 1rem; }
	.modal-description { font-size: 0.8rem; color: #888; margin-bottom: 1rem; }
	.modal-footer { display: flex; justify-content: flex-end; gap: 0.75rem; padding: 1rem; border-top: 1px solid rgba(255, 255, 255, 0.05); }

	.import-preview { padding: 0.5rem; background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; font-size: 0.75rem; color: #00ff88; }

	:global(.spinning) { animation: spin 1s linear infinite; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }

	/* Connection Role Assignments */
	.roles-card { border-color: rgba(191, 0, 255, 0.2); }
	.card-header.roles { background: rgba(191, 0, 255, 0.1); border-bottom-color: rgba(191, 0, 255, 0.2); }
	.card-header.roles .card-title { color: #bf00ff; }
	.roles-description { font-size: 0.8rem; color: #888; margin: 0 0 1rem; }

	.roles-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 1rem; }
	@media (max-width: 768px) { .roles-grid { grid-template-columns: 1fr; } }

	.role-item {
		padding: 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		transition: all 0.2s ease;
	}
	.role-item:hover { border-color: rgba(255, 255, 255, 0.2); }
	.role-item.panorama { border-left: 3px solid #00f5ff; }
	.role-item.panorama.secondary { border-left-color: rgba(0, 245, 255, 0.5); }
	.role-item.firewall { border-left: 3px solid #bf00ff; }
	.role-item.firewall.secondary { border-left-color: rgba(191, 0, 255, 0.5); }

	.role-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.75rem; }
	.role-item.panorama .role-header { color: #00f5ff; }
	.role-item.firewall .role-header { color: #bf00ff; }
	.role-label { font-size: 0.8rem; font-weight: 600; }

	.role-badge.default {
		font-size: 0.55rem;
		font-weight: 700;
		padding: 0.15rem 0.4rem;
		background: rgba(255, 170, 0, 0.15);
		border: 1px solid rgba(255, 170, 0, 0.4);
		border-radius: 4px;
		color: #ffaa00;
		letter-spacing: 0.05em;
	}

	.role-description {
		font-size: 0.65rem;
		color: #666;
		margin: 0 0 0.5rem;
		font-style: italic;
	}

	.role-select {
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: #e0e0e0;
		font-size: 0.8rem;
		cursor: pointer;
		outline: none;
		transition: border-color 0.2s ease;
	}
	.role-select:focus { border-color: #00f5ff; }
	.role-item.firewall .role-select:focus { border-color: #bf00ff; }

	.role-status {
		display: flex;
		align-items: center;
		gap: 0.4rem;
		margin-top: 0.5rem;
		padding: 0.4rem 0.6rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 4px;
		font-size: 0.7rem;
		color: #00ff88;
	}
	.role-status.connected { color: #00ff88; }

	/* Firewall Fleet */
	.fleet-section {
		margin-top: 1.5rem;
		padding-top: 1.5rem;
		border-top: 1px solid rgba(191, 0, 255, 0.2);
	}

	.fleet-header {
		margin-bottom: 1rem;
	}

	.fleet-title {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.9rem;
		font-weight: 600;
		color: #bf00ff;
		margin-bottom: 0.25rem;
	}

	.fleet-count {
		margin-left: auto;
		padding: 0.2rem 0.5rem;
		background: rgba(191, 0, 255, 0.15);
		border: 1px solid rgba(191, 0, 255, 0.3);
		border-radius: 12px;
		font-size: 0.7rem;
		font-weight: 600;
		color: #bf00ff;
	}

	.fleet-description {
		font-size: 0.75rem;
		color: #666;
		margin: 0;
	}

	.fleet-add {
		margin-bottom: 1rem;
	}

	.fleet-select {
		width: 100%;
		padding: 0.6rem 0.8rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(191, 0, 255, 0.3);
		border-radius: 8px;
		color: #e0e0e0;
		font-size: 0.8rem;
		cursor: pointer;
		outline: none;
		transition: all 0.2s ease;
	}

	.fleet-select:hover:not(:disabled) {
		border-color: rgba(191, 0, 255, 0.35);
	}

	.fleet-select:focus {
		border-color: rgba(191, 0, 255, 0.6);
		box-shadow: 0 0 0 2px rgba(191, 0, 255, 0.05);
	}

	.fleet-select:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.fleet-empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 2rem;
		text-align: center;
		color: #555;
		background: rgba(0, 0, 0, 0.2);
		border: 1px dashed rgba(191, 0, 255, 0.2);
		border-radius: 8px;
	}

	.fleet-empty p {
		margin: 0.5rem 0 0.25rem;
		font-size: 0.85rem;
		color: #888;
	}

	.fleet-empty span {
		font-size: 0.7rem;
	}

	.fleet-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		max-height: 400px;
		overflow-y: auto;
	}

	.fleet-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(191, 0, 255, 0.15);
		border-radius: 8px;
		transition: all 0.2s ease;
	}

	.fleet-item:hover {
		border-color: rgba(191, 0, 255, 0.25);
		background: rgba(191, 0, 255, 0.03);
	}

	.fleet-item-index {
		width: 24px;
		height: 24px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(191, 0, 255, 0.15);
		border-radius: 6px;
		font-size: 0.7rem;
		font-weight: 700;
		color: #bf00ff;
	}

	.fleet-item-icon {
		width: 32px;
		height: 32px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(191, 0, 255, 0.1);
		border-radius: 6px;
		color: #bf00ff;
	}

	.fleet-item-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
	}

	.fleet-item-name {
		font-size: 0.85rem;
		font-weight: 600;
		color: #e0e0e0;
	}

	.fleet-item-host {
		font-size: 0.7rem;
		font-family: 'Share Tech Mono', monospace;
		color: #bf00ff;
	}

	.fleet-item-health {
		display: flex;
		align-items: center;
	}

	.fleet-item-remove {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 68, 68, 0.1);
		border: 1px solid rgba(255, 68, 68, 0.2);
		border-radius: 6px;
		color: #666;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.fleet-item-remove:hover {
		background: rgba(255, 68, 68, 0.2);
		border-color: rgba(255, 68, 68, 0.4);
		color: #ff4466;
	}

	.fleet-item-type {
		padding: 0.15rem 0.4rem;
		border-radius: 4px;
		font-size: 0.55rem;
		font-weight: 700;
		letter-spacing: 0.5px;
		background: rgba(191, 0, 255, 0.15);
		color: #bf00ff;
		border: 1px solid rgba(191, 0, 255, 0.3);
	}

	.fleet-item-focus {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(0, 200, 255, 0.08);
		border: 1px solid rgba(0, 200, 255, 0.2);
		border-radius: 6px;
		color: rgba(0, 200, 255, 0.6);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.fleet-item-focus:hover {
		background: rgba(0, 200, 255, 0.15);
		border-color: rgba(0, 200, 255, 0.4);
		color: #00c8ff;
	}

	.fleet-item-focus.active {
		background: rgba(0, 200, 255, 0.2);
		border-color: rgba(0, 200, 255, 0.6);
		color: #fff;
		animation: focusPulse 2s ease-in-out infinite;
		box-shadow: 0 0 15px rgba(0, 200, 255, 0.4), 0 0 30px rgba(0, 200, 255, 0.2);
	}

	@keyframes focusPulse {
		0%, 100% {
			box-shadow: 0 0 10px rgba(0, 200, 255, 0.3), 0 0 20px rgba(0, 200, 255, 0.15), 0 0 30px rgba(255, 255, 255, 0.1);
			border-color: rgba(0, 200, 255, 0.6);
		}
		50% {
			box-shadow: 0 0 20px rgba(0, 200, 255, 0.5), 0 0 40px rgba(0, 200, 255, 0.3), 0 0 60px rgba(255, 255, 255, 0.2);
			border-color: rgba(255, 255, 255, 0.8);
		}
	}

	.fleet-item.focused {
		border-color: rgba(0, 200, 255, 0.5);
		background: linear-gradient(135deg, rgba(0, 200, 255, 0.08) 0%, rgba(255, 255, 255, 0.03) 100%);
		animation: focusedItemGlow 3s ease-in-out infinite;
	}

	@keyframes focusedItemGlow {
		0%, 100% {
			box-shadow: inset 0 0 20px rgba(0, 200, 255, 0.1), 0 0 10px rgba(0, 200, 255, 0.15);
		}
		50% {
			box-shadow: inset 0 0 30px rgba(0, 200, 255, 0.15), 0 0 20px rgba(0, 200, 255, 0.25);
		}
	}

	.fleet-item.focused .fleet-item-index {
		background: rgba(0, 200, 255, 0.25);
		color: #00c8ff;
	}
</style>
