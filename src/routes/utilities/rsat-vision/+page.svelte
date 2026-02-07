<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { Monitor, Download, Trash2, Play, RefreshCw, Shield, AlertCircle, CheckCircle, Loader2, Settings } from 'lucide-svelte';

	interface SystemStatus {
		osVersion: string;
		wsusStatus: string;
		isAdmin: boolean;
		internetConnected: boolean;
	}

	interface RSATTool {
		name: string;
		displayName: string;
		executable: string;
		type: 'MMC' | 'EXE' | 'PowerShell';
		category: string;
		feature: string;
		description: string;
	}

	interface RSATFeature {
		name: string;
		displayName: string;
		category: string;
		description: string;
		common: boolean;
	}

	type FeatureState = 'Installed' | 'NotPresent' | 'Installing' | 'Removing' | 'Error' | 'Unknown';

	// All RSAT Tools
	const tools: RSATTool[] = [
		{ name: 'aduc', displayName: 'Active Directory Users & Computers', executable: 'dsa.msc', type: 'MMC', category: 'Active Directory', feature: 'Rsat.ActiveDirectory.DS-LDS.Tools', description: 'Manage AD users, groups, and OUs' },
		{ name: 'addt', displayName: 'Active Directory Domains & Trusts', executable: 'domain.msc', type: 'MMC', category: 'Active Directory', feature: 'Rsat.ActiveDirectory.DS-LDS.Tools', description: 'Manage domain trusts' },
		{ name: 'adss', displayName: 'Active Directory Sites & Services', executable: 'dssite.msc', type: 'MMC', category: 'Active Directory', feature: 'Rsat.ActiveDirectory.DS-LDS.Tools', description: 'Manage AD replication topology' },
		{ name: 'adsiedit', displayName: 'ADSI Edit', executable: 'adsiedit.msc', type: 'MMC', category: 'Active Directory', feature: 'Rsat.ActiveDirectory.DS-LDS.Tools', description: 'Low-level AD object editor' },
		{ name: 'adac', displayName: 'AD Administrative Center', executable: 'dsac.exe', type: 'EXE', category: 'Active Directory', feature: 'Rsat.ActiveDirectory.DS-LDS.Tools', description: 'Modern AD management interface' },
		{ name: 'gpmc', displayName: 'Group Policy Management', executable: 'gpmc.msc', type: 'MMC', category: 'Group Policy', feature: 'Rsat.GroupPolicy.Management.Tools', description: 'Manage Group Policy Objects' },
		{ name: 'rsop', displayName: 'Resultant Set of Policy', executable: 'rsop.msc', type: 'MMC', category: 'Group Policy', feature: 'Rsat.GroupPolicy.Management.Tools', description: 'View applied GPO settings' },
		{ name: 'dns', displayName: 'DNS Manager', executable: 'dnsmgmt.msc', type: 'MMC', category: 'DNS', feature: 'Rsat.Dns.Tools', description: 'Manage DNS zones and records' },
		{ name: 'dhcp', displayName: 'DHCP Manager', executable: 'dhcpmgmt.msc', type: 'MMC', category: 'DHCP', feature: 'Rsat.DHCP.Tools', description: 'Manage DHCP scopes and leases' },
		{ name: 'certsrv', displayName: 'Certification Authority', executable: 'certsrv.msc', type: 'MMC', category: 'Certificates', feature: 'Rsat.CertificateServices.Tools', description: 'Manage Certificate Authority' },
		{ name: 'certmgr', displayName: 'Certificate Templates', executable: 'certtmpl.msc', type: 'MMC', category: 'Certificates', feature: 'Rsat.CertificateServices.Tools', description: 'Manage certificate templates' },
		{ name: 'pkiview', displayName: 'Enterprise PKI', executable: 'pkiview.msc', type: 'MMC', category: 'Certificates', feature: 'Rsat.CertificateServices.Tools', description: 'PKI health and status' },
		{ name: 'servermgr', displayName: 'Server Manager', executable: 'ServerManager.exe', type: 'EXE', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'Central server management console' },
		{ name: 'compmgmt', displayName: 'Computer Management', executable: 'compmgmt.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'Local computer management' },
		{ name: 'eventvwr', displayName: 'Event Viewer', executable: 'eventvwr.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'View Windows event logs' },
		{ name: 'services', displayName: 'Services', executable: 'services.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'Manage Windows services' },
		{ name: 'taskschd', displayName: 'Task Scheduler', executable: 'taskschd.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'Schedule automated tasks' },
		{ name: 'perfmon', displayName: 'Performance Monitor', executable: 'perfmon.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'System performance monitoring' },
		{ name: 'fsmgmt', displayName: 'Shared Folders', executable: 'fsmgmt.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'Manage file shares' },
		{ name: 'diskmgmt', displayName: 'Disk Management', executable: 'diskmgmt.msc', type: 'MMC', category: 'Server Management', feature: 'Rsat.ServerManager.Tools', description: 'Manage disks and volumes' },
		{ name: 'hyperv', displayName: 'Hyper-V Manager', executable: 'virtmgmt.msc', type: 'MMC', category: 'Virtualization', feature: 'Rsat.ServerManager.Tools', description: 'Manage Hyper-V VMs' },
		{ name: 'dfsmgmt', displayName: 'DFS Management', executable: 'dfsmgmt.msc', type: 'MMC', category: 'File Services', feature: 'Rsat.FileServices.Tools', description: 'Manage DFS namespaces' },
		{ name: 'rrasmgmt', displayName: 'Routing & Remote Access', executable: 'rrasmgmt.msc', type: 'MMC', category: 'Remote Access', feature: 'Rsat.RemoteAccess.Management.Tools', description: 'VPN and routing management' },
		{ name: 'cluadmin', displayName: 'Failover Cluster Manager', executable: 'cluadmin.msc', type: 'MMC', category: 'High Availability', feature: 'Rsat.FailoverCluster.Management.Tools', description: 'Manage failover clusters' },
		{ name: 'wsus', displayName: 'WSUS Administration', executable: 'wsus.msc', type: 'MMC', category: 'Update Services', feature: 'Rsat.WSUS.Tools', description: 'Manage Windows updates' },
	];

	// All RSAT Features
	const features: RSATFeature[] = [
		{ name: 'Rsat.ActiveDirectory.DS-LDS.Tools', displayName: 'Active Directory DS-LDS Tools', category: 'Active Directory', description: 'AD Users & Computers, Sites & Services, ADSI Edit', common: true },
		{ name: 'Rsat.DHCP.Tools', displayName: 'DHCP Server Tools', category: 'DHCP', description: 'DHCP Management Console', common: true },
		{ name: 'Rsat.Dns.Tools', displayName: 'DNS Server Tools', category: 'DNS', description: 'DNS Management Console', common: true },
		{ name: 'Rsat.GroupPolicy.Management.Tools', displayName: 'Group Policy Management Tools', category: 'Group Policy', description: 'GPMC and RSOP tools', common: true },
		{ name: 'Rsat.ServerManager.Tools', displayName: 'Server Manager Tools', category: 'Server Management', description: 'Server Manager and related tools', common: true },
		{ name: 'Rsat.CertificateServices.Tools', displayName: 'Certificate Services Tools', category: 'Certificates', description: 'CA and certificate management', common: false },
		{ name: 'Rsat.FileServices.Tools', displayName: 'File Services Tools', category: 'File Services', description: 'DFS and file server management', common: false },
		{ name: 'Rsat.IPAM.Client.Tools', displayName: 'IPAM Client Tools', category: 'Network Services', description: 'IP Address Management client', common: false },
		{ name: 'Rsat.LLDP.Tools', displayName: 'LLDP Tools', category: 'Network Services', description: 'Link Layer Discovery Protocol', common: false },
		{ name: 'Rsat.NetworkController.Tools', displayName: 'Network Controller Tools', category: 'Network Services', description: 'SDN Network Controller', common: false },
		{ name: 'Rsat.NetworkLoadBalancing.Tools', displayName: 'Network Load Balancing Tools', category: 'Network Services', description: 'NLB cluster management', common: false },
		{ name: 'Rsat.RemoteAccess.Management.Tools', displayName: 'Remote Access Management Tools', category: 'Remote Access', description: 'VPN and DirectAccess management', common: false },
		{ name: 'Rsat.RemoteDesktop.Services.Tools', displayName: 'Remote Desktop Services Tools', category: 'Remote Desktop', description: 'RDS management tools', common: false },
		{ name: 'Rsat.StorageMigrationService.Management.Tools', displayName: 'Storage Migration Service Tools', category: 'Storage', description: 'Server migration tools', common: false },
		{ name: 'Rsat.StorageReplica.Tools', displayName: 'Storage Replica Tools', category: 'Storage', description: 'Storage replication management', common: false },
		{ name: 'Rsat.SystemInsights.Management.Tools', displayName: 'System Insights Tools', category: 'Monitoring', description: 'Predictive analytics tools', common: false },
		{ name: 'Rsat.VolumeActivation.Tools', displayName: 'Volume Activation Tools', category: 'Licensing', description: 'KMS and ADBA management', common: false },
		{ name: 'Rsat.WSUS.Tools', displayName: 'WSUS Tools', category: 'Update Services', description: 'Windows Server Update Services', common: false },
		{ name: 'Rsat.BitLocker.Recovery.Tools', displayName: 'BitLocker Recovery Tools', category: 'Security', description: 'BitLocker key recovery', common: false },
		{ name: 'Rsat.FailoverCluster.Management.Tools', displayName: 'Failover Clustering Tools', category: 'High Availability', description: 'Cluster management console', common: false },
		{ name: 'Rsat.Shielded.VM.Tools', displayName: 'Shielded VM Tools', category: 'Security', description: 'Shielded VM management', common: false },
	];

	let systemStatus: SystemStatus | null = $state(null);
	let featureStates: Record<string, FeatureState> = $state({});
	let loading = $state(true);
	let scanning = $state(false);
	let searchQuery = $state('');
	let activeTab: 'dashboard' | 'features' = $state('dashboard');
	let installingFeatures = $state<Set<string>>(new Set());
	let removingFeatures = $state<Set<string>>(new Set());

	const availableTools = $derived(
		tools.filter(tool => {
			const featureState = featureStates[tool.feature];
			return featureState === 'Installed';
		})
	);

	const filteredTools = $derived(
		availableTools.filter(tool => {
			if (!searchQuery) return true;
			const query = searchQuery.toLowerCase();
			return tool.displayName.toLowerCase().includes(query) ||
				tool.category.toLowerCase().includes(query) ||
				tool.description.toLowerCase().includes(query);
		})
	);

	const toolsByCategory = $derived(() => {
		const grouped: Record<string, RSATTool[]> = {};
		for (const tool of filteredTools) {
			if (!grouped[tool.category]) {
				grouped[tool.category] = [];
			}
			grouped[tool.category].push(tool);
		}
		return grouped;
	});

	const installedCount = $derived(
		Object.values(featureStates).filter(s => s === 'Installed').length
	);

	onMount(async () => {
		await loadData();
	});

	async function loadData() {
		loading = true;
		try {
			const [status, states] = await Promise.all([
				invoke<SystemStatus>('rsat_get_system_status'),
				invoke<Record<string, FeatureState>>('rsat_scan_features')
			]);
			systemStatus = status;
			featureStates = states;
		} catch (error) {
			console.error('Failed to load RSAT data:', error);
		} finally {
			loading = false;
		}
	}

	async function scanFeatures() {
		scanning = true;
		try {
			featureStates = await invoke<Record<string, FeatureState>>('rsat_scan_features');
		} catch (error) {
			console.error('Failed to scan features:', error);
		} finally {
			scanning = false;
		}
	}

	async function launchTool(tool: RSATTool) {
		try {
			await invoke('rsat_launch_tool', { executable: tool.executable, toolType: tool.type });
		} catch (error) {
			console.error('Failed to launch tool:', error);
		}
	}

	async function installFeature(featureName: string) {
		installingFeatures = new Set([...installingFeatures, featureName]);
		try {
			await invoke('rsat_install_feature', { featureName });
			await scanFeatures();
		} catch (error) {
			console.error('Failed to install feature:', error);
		} finally {
			installingFeatures = new Set([...installingFeatures].filter(f => f !== featureName));
		}
	}

	async function uninstallFeature(featureName: string) {
		removingFeatures = new Set([...removingFeatures, featureName]);
		try {
			await invoke('rsat_uninstall_feature', { featureName });
			await scanFeatures();
		} catch (error) {
			console.error('Failed to uninstall feature:', error);
		} finally {
			removingFeatures = new Set([...removingFeatures].filter(f => f !== featureName));
		}
	}

	function getFeatureState(name: string): FeatureState {
		return featureStates[name] || 'Unknown';
	}
</script>

<div class="rsat-page">
	<!-- Header -->
	<header class="page-header">
		<div class="header-icon">
			<Monitor size={32} strokeWidth={1.5} />
		</div>
		<div class="header-text">
			<h1>RSAT Vision</h1>
			<p>Windows Remote Server Administration Tools</p>
		</div>
		<div class="header-actions">
			<button class="refresh-btn" onclick={scanFeatures} disabled={scanning}>
				<RefreshCw size={18} class={scanning ? 'spinning' : ''} />
				<span>{scanning ? 'Scanning...' : 'Refresh'}</span>
			</button>
		</div>
	</header>

	{#if loading}
		<div class="loading-state">
			<Loader2 size={48} class="spinning" />
			<p>Loading RSAT configuration...</p>
		</div>
	{:else}
		<!-- System Status -->
		<div class="status-bar">
			<div class="status-item">
				<span class="status-label">OS:</span>
				<span class="status-value">{systemStatus?.osVersion || 'Unknown'}</span>
			</div>
			<div class="status-item">
				<span class="status-label">Update Source:</span>
				<span class="status-value">{systemStatus?.wsusStatus || 'Unknown'}</span>
			</div>
			<div class="status-item" class:warning={!systemStatus?.isAdmin}>
				{#if systemStatus?.isAdmin}
					<CheckCircle size={16} />
					<span>Administrator</span>
				{:else}
					<AlertCircle size={16} />
					<span>Not Admin</span>
				{/if}
			</div>
			<div class="status-item" class:warning={!systemStatus?.internetConnected}>
				{#if systemStatus?.internetConnected}
					<CheckCircle size={16} />
					<span>Online</span>
				{:else}
					<AlertCircle size={16} />
					<span>Offline</span>
				{/if}
			</div>
			<div class="status-item highlight">
				<Shield size={16} />
				<span>{installedCount} / {features.length} Features Installed</span>
			</div>
		</div>

		<!-- Tabs -->
		<div class="tabs">
			<button class="tab" class:active={activeTab === 'dashboard'} onclick={() => activeTab = 'dashboard'}>
				<Monitor size={18} />
				<span>Tools Dashboard</span>
			</button>
			<button class="tab" class:active={activeTab === 'features'} onclick={() => activeTab = 'features'}>
				<Settings size={18} />
				<span>Manage Features</span>
			</button>
		</div>

		{#if activeTab === 'dashboard'}
			<!-- Search -->
			<div class="search-bar">
				<input type="text" placeholder="Search tools..." bind:value={searchQuery} />
			</div>

			<!-- Tools Grid -->
			{#if filteredTools.length === 0}
				<div class="empty-state">
					<Shield size={48} />
					<h3>No Tools Available</h3>
					<p>Install RSAT features from the "Manage Features" tab to see available tools.</p>
				</div>
			{:else}
				{#each Object.entries(toolsByCategory()) as [category, categoryTools]}
					<div class="category-section">
						<h2 class="category-title">{category}</h2>
						<div class="tools-grid">
							{#each categoryTools as tool}
								<button class="tool-card" onclick={() => launchTool(tool)}>
									<div class="tool-icon">
										<Play size={20} />
									</div>
									<div class="tool-info">
										<span class="tool-name">{tool.displayName}</span>
										<span class="tool-desc">{tool.description}</span>
									</div>
								</button>
							{/each}
						</div>
					</div>
				{/each}
			{/if}
		{:else}
			<!-- Features Management -->
			<div class="features-list">
				{#each features as feature}
					{@const state = getFeatureState(feature.name)}
					{@const isInstalling = installingFeatures.has(feature.name)}
					{@const isRemoving = removingFeatures.has(feature.name)}
					<div class="feature-card" class:installed={state === 'Installed'}>
						<div class="feature-info">
							<div class="feature-header">
								<span class="feature-name">{feature.displayName}</span>
								{#if feature.common}
									<span class="common-badge">Common</span>
								{/if}
							</div>
							<span class="feature-desc">{feature.description}</span>
							<span class="feature-category">{feature.category}</span>
						</div>
						<div class="feature-status">
							{#if state === 'Installed'}
								<span class="status-badge installed">
									<CheckCircle size={14} />
									Installed
								</span>
							{:else if state === 'NotPresent'}
								<span class="status-badge not-installed">Not Installed</span>
							{:else}
								<span class="status-badge unknown">Unknown</span>
							{/if}
						</div>
						<div class="feature-actions">
							{#if state === 'Installed'}
								<button class="action-btn danger" onclick={() => uninstallFeature(feature.name)} disabled={isRemoving || !systemStatus?.isAdmin}>
									{#if isRemoving}
										<Loader2 size={16} class="spinning" />
									{:else}
										<Trash2 size={16} />
									{/if}
									<span>{isRemoving ? 'Removing...' : 'Remove'}</span>
								</button>
							{:else}
								<button class="action-btn primary" onclick={() => installFeature(feature.name)} disabled={isInstalling || !systemStatus?.isAdmin}>
									{#if isInstalling}
										<Loader2 size={16} class="spinning" />
									{:else}
										<Download size={16} />
									{/if}
									<span>{isInstalling ? 'Installing...' : 'Install'}</span>
								</button>
							{/if}
						</div>
					</div>
				{/each}
			</div>
		{/if}
	{/if}
</div>

<style>
	.rsat-page {
		max-width: 1400px;
		margin: 0 auto;
		padding: var(--space-6);
	}

	.page-header {
		display: flex;
		align-items: center;
		gap: var(--space-4);
		margin-bottom: var(--space-6);
		padding-bottom: var(--space-4);
		border-bottom: 1px solid rgba(191, 0, 255, 0.2);
	}

	.header-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 64px;
		height: 64px;
		background: linear-gradient(135deg, rgba(191, 0, 255, 0.2) 0%, rgba(0, 245, 255, 0.1) 100%);
		border: 1px solid rgba(191, 0, 255, 0.3);
		border-radius: var(--radius-xl);
		color: #bf00ff;
		box-shadow: 0 0 30px rgba(191, 0, 255, 0.2);
	}

	.header-text h1 {
		font-size: var(--text-3xl);
		font-weight: 700;
		background: linear-gradient(90deg, #bf00ff 0%, #00f5ff 100%);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		margin: 0 0 var(--space-1) 0;
	}

	.header-text p {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
	}

	.header-actions {
		margin-left: auto;
	}

	.refresh-btn {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-4);
		background: rgba(191, 0, 255, 0.15);
		border: 1px solid rgba(191, 0, 255, 0.3);
		border-radius: var(--radius-md);
		color: #bf00ff;
		font-size: var(--text-sm);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.refresh-btn:hover:not(:disabled) {
		background: rgba(191, 0, 255, 0.25);
		box-shadow: 0 0 15px rgba(191, 0, 255, 0.3);
	}

	.refresh-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.loading-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: var(--space-16);
		color: var(--text-secondary);
	}

	.loading-state p {
		margin-top: var(--space-4);
	}

	:global(.spinning) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.status-bar {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-4);
		padding: var(--space-4);
		background: var(--glass-bg);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-lg);
		margin-bottom: var(--space-6);
	}

	.status-item {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--text-sm);
		color: var(--text-secondary);
	}

	.status-item.warning {
		color: #ff9f43;
	}

	.status-item.highlight {
		color: #bf00ff;
		font-weight: 500;
	}

	.status-label {
		color: var(--text-tertiary);
	}

	.status-value {
		color: var(--text-primary);
	}

	.tabs {
		display: flex;
		gap: var(--space-2);
		margin-bottom: var(--space-6);
	}

	.tab {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-md);
		color: var(--text-secondary);
		font-size: var(--text-sm);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.tab:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.tab.active {
		background: rgba(191, 0, 255, 0.15);
		border-color: rgba(191, 0, 255, 0.3);
		color: #bf00ff;
	}

	.search-bar {
		margin-bottom: var(--space-6);
	}

	.search-bar input {
		width: 100%;
		max-width: 400px;
		padding: var(--space-3) var(--space-4);
		background: var(--glass-bg);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		font-size: var(--text-sm);
	}

	.search-bar input::placeholder {
		color: var(--text-tertiary);
	}

	.search-bar input:focus {
		outline: none;
		border-color: rgba(191, 0, 255, 0.5);
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: var(--space-16);
		color: var(--text-tertiary);
		text-align: center;
	}

	.empty-state h3 {
		margin: var(--space-4) 0 var(--space-2) 0;
		color: var(--text-secondary);
	}

	.category-section {
		margin-bottom: var(--space-8);
	}

	.category-title {
		font-size: var(--text-lg);
		font-weight: 600;
		color: #bf00ff;
		margin: 0 0 var(--space-4) 0;
		padding-bottom: var(--space-2);
		border-bottom: 1px solid rgba(191, 0, 255, 0.2);
	}

	.tools-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
		gap: var(--space-3);
	}

	.tool-card {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-4);
		background: var(--glass-bg);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-lg);
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
	}

	.tool-card:hover {
		border-color: rgba(191, 0, 255, 0.3);
		transform: translateY(-2px);
		box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
	}

	.tool-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: rgba(191, 0, 255, 0.15);
		border-radius: var(--radius-md);
		color: #bf00ff;
		flex-shrink: 0;
	}

	.tool-info {
		flex: 1;
		min-width: 0;
	}

	.tool-name {
		display: block;
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
		margin-bottom: var(--space-1);
	}

	.tool-desc {
		display: block;
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.features-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.feature-card {
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4);
		background: var(--glass-bg);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-lg);
		transition: all 0.2s ease;
	}

	.feature-card.installed {
		border-color: rgba(0, 255, 170, 0.2);
	}

	.feature-info {
		flex: 1;
		min-width: 0;
	}

	.feature-header {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		margin-bottom: var(--space-1);
	}

	.feature-name {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text-primary);
	}

	.common-badge {
		padding: 2px 6px;
		background: rgba(191, 0, 255, 0.2);
		border-radius: var(--radius-sm);
		font-size: 10px;
		color: #bf00ff;
	}

	.feature-desc {
		display: block;
		font-size: var(--text-xs);
		color: var(--text-secondary);
		margin-bottom: var(--space-1);
	}

	.feature-category {
		font-size: 10px;
		color: var(--text-tertiary);
	}

	.feature-status {
		width: 100px;
	}

	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		font-weight: 500;
	}

	.status-badge.installed {
		background: rgba(0, 255, 170, 0.15);
		color: #00ffaa;
	}

	.status-badge.not-installed {
		background: rgba(255, 255, 255, 0.05);
		color: var(--text-tertiary);
	}

	.status-badge.unknown {
		background: rgba(255, 159, 67, 0.15);
		color: #ff9f43;
	}

	.feature-actions {
		width: 120px;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-2);
		width: 100%;
		padding: var(--space-2) var(--space-3);
		border: 1px solid;
		border-radius: var(--radius-md);
		font-size: var(--text-xs);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn.primary {
		background: rgba(0, 255, 170, 0.15);
		border-color: rgba(0, 255, 170, 0.3);
		color: #00ffaa;
	}

	.action-btn.primary:hover:not(:disabled) {
		background: rgba(0, 255, 170, 0.25);
	}

	.action-btn.danger {
		background: rgba(255, 51, 102, 0.15);
		border-color: rgba(255, 51, 102, 0.3);
		color: #ff3366;
	}

	.action-btn.danger:hover:not(:disabled) {
		background: rgba(255, 51, 102, 0.25);
	}

	.action-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
</style>
