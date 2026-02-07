<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '$lib/api/ghostsuite';
	import type {
		IpamStats,
		IpamSubnet,
		IpamVlan,
		IpamIpAddress,
		IpamDevice,
		IpamRack,
		IpamLocation,
		SubnetTreeNode,
		SubnetUtilization,
		IpamSubnetStatus,
		IpamSubnetRole,
		IpamVlanStatus,
		IpamIpStatus,
		IpamDeviceType,
		IpamDeviceRole,
		IpamDeviceStatus,
		IpamRackStatus,
		IpamLocationType
	} from '$lib/api/ghostsuite';

	type TabType = 'dashboard' | 'subnets' | 'vlans' | 'ips' | 'devices' | 'racks' | 'locations';
	let activeTab: TabType = 'dashboard';

	// Data
	let stats: IpamStats | null = null;
	let subnets: IpamSubnet[] = [];
	let subnetTree: SubnetTreeNode[] = [];
	let vlans: IpamVlan[] = [];
	let ipAddresses: IpamIpAddress[] = [];
	let devices: IpamDevice[] = [];
	let racks: IpamRack[] = [];
	let locations: IpamLocation[] = [];

	// Loading & Error states
	let loading = false;
	let error: string | null = null;

	// Forms
	let showAddSubnetForm = false;
	let showAddVlanForm = false;
	let showAddIpForm = false;
	let showAddDeviceForm = false;
	let showAddRackForm = false;
	let showAddLocationForm = false;

	// Form data
	let newSubnet = { network: '', name: '', description: '', gateway: '', status: 'Active' as IpamSubnetStatus, role: 'Production' as IpamSubnetRole };
	let newVlan = { vid: 1, name: '', description: '', status: 'Active' as IpamVlanStatus };
	let newIp = { address: '', subnet_id: '', status: 'Active' as IpamIpStatus, dns_name: '', description: '', owner: '' };
	let newDevice = { name: '', hostname: '', device_type: 'Server' as IpamDeviceType, role: 'Compute' as IpamDeviceRole, manufacturer: '', model: '', serial_number: '', status: 'Active' as IpamDeviceStatus, primary_ip4: '', description: '' };
	let newRack = { name: '', location_id: '', height: 42, status: 'Active' as IpamRackStatus, role: '', description: '' };
	let newLocation = { name: '', code: '', location_type: 'Site' as IpamLocationType, description: '' };

	const tabIcons: Record<TabType, string> = {
		dashboard: '📊',
		subnets: '🌐',
		vlans: '🔗',
		ips: '📍',
		devices: '🖥️',
		racks: '🗄️',
		locations: '📍'
	};

	onMount(async () => {
		await loadStats();
	});

	async function loadStats() {
		loading = true;
		error = null;
		try {
			stats = await api.ghostipam.getStats();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load stats';
		} finally {
			loading = false;
		}
	}

	async function loadSubnets() {
		loading = true;
		error = null;
		try {
			subnets = await api.ghostipam.listSubnets();
			subnetTree = await api.ghostipam.getSubnetTree();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load subnets';
		} finally {
			loading = false;
		}
	}

	async function loadVlans() {
		loading = true;
		error = null;
		try {
			vlans = await api.ghostipam.listVlans();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load VLANs';
		} finally {
			loading = false;
		}
	}

	async function loadIpAddresses(subnetId?: string) {
		loading = true;
		error = null;
		try {
			ipAddresses = await api.ghostipam.listIpAddresses(subnetId ? { subnetId } : undefined);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load IP addresses';
		} finally {
			loading = false;
		}
	}

	async function loadDevices() {
		loading = true;
		error = null;
		try {
			devices = await api.ghostipam.listDevices();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load devices';
		} finally {
			loading = false;
		}
	}

	async function loadRacks() {
		loading = true;
		error = null;
		try {
			racks = await api.ghostipam.listRacks();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load racks';
		} finally {
			loading = false;
		}
	}

	async function loadLocations() {
		loading = true;
		error = null;
		try {
			locations = await api.ghostipam.listLocations();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load locations';
		} finally {
			loading = false;
		}
	}

	async function switchTab(tab: TabType) {
		activeTab = tab;
		switch (tab) {
			case 'dashboard': await loadStats(); break;
			case 'subnets': await loadSubnets(); break;
			case 'vlans': await loadVlans(); break;
			case 'ips': await loadSubnets(); await loadIpAddresses(); break;
			case 'devices': await loadDevices(); break;
			case 'racks': await loadRacks(); await loadLocations(); break;
			case 'locations': await loadLocations(); break;
		}
	}

	async function createSubnet() {
		loading = true;
		try {
			await api.ghostipam.createSubnet({ network: newSubnet.network, name: newSubnet.name, description: newSubnet.description || undefined, gateway: newSubnet.gateway || undefined, status: newSubnet.status, role: newSubnet.role });
			showAddSubnetForm = false;
			newSubnet = { network: '', name: '', description: '', gateway: '', status: 'Active', role: 'Production' };
			await loadSubnets();
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to create subnet'; }
		finally { loading = false; }
	}

	async function deleteSubnet(id: string) {
		if (!confirm('Delete this subnet?')) return;
		try { await api.ghostipam.deleteSubnet(id); await loadSubnets(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to delete'; }
	}

	async function createVlan() {
		loading = true;
		try {
			await api.ghostipam.createVlan({ vid: newVlan.vid, name: newVlan.name, description: newVlan.description || undefined, status: newVlan.status });
			showAddVlanForm = false;
			newVlan = { vid: 1, name: '', description: '', status: 'Active' };
			await loadVlans();
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to create VLAN'; }
		finally { loading = false; }
	}

	async function deleteVlan(id: string) {
		if (!confirm('Delete this VLAN?')) return;
		try { await api.ghostipam.deleteVlan(id); await loadVlans(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to delete'; }
	}

	async function createIpAddress() {
		loading = true;
		try {
			await api.ghostipam.createIpAddress({ address: newIp.address, subnet_id: newIp.subnet_id, status: newIp.status, dns_name: newIp.dns_name || undefined, description: newIp.description || undefined, owner: newIp.owner || undefined });
			showAddIpForm = false;
			newIp = { address: '', subnet_id: '', status: 'Active', dns_name: '', description: '', owner: '' };
			await loadIpAddresses();
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to create IP'; }
		finally { loading = false; }
	}

	async function deleteIpAddress(id: string) {
		if (!confirm('Delete this IP?')) return;
		try { await api.ghostipam.deleteIpAddress(id); await loadIpAddresses(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to delete'; }
	}

	async function findNextIp(subnetId: string) {
		try {
			const result = await api.ghostipam.findNextAvailableIp(subnetId);
			newIp.address = result.next_ip;
			newIp.subnet_id = subnetId;
		} catch (e) { error = 'No available IPs'; }
	}

	async function createDevice() {
		loading = true;
		try {
			await api.ghostipam.createDevice({ name: newDevice.name, hostname: newDevice.hostname || undefined, device_type: newDevice.device_type, role: newDevice.role, manufacturer: newDevice.manufacturer || undefined, model: newDevice.model || undefined, serial_number: newDevice.serial_number || undefined, status: newDevice.status, primary_ip4: newDevice.primary_ip4 || undefined, description: newDevice.description || undefined });
			showAddDeviceForm = false;
			newDevice = { name: '', hostname: '', device_type: 'Server', role: 'Compute', manufacturer: '', model: '', serial_number: '', status: 'Active', primary_ip4: '', description: '' };
			await loadDevices();
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to create device'; }
		finally { loading = false; }
	}

	async function deleteDevice(id: string) {
		if (!confirm('Delete this device?')) return;
		try { await api.ghostipam.deleteDevice(id); await loadDevices(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to delete'; }
	}

	async function createRack() {
		loading = true;
		try {
			await api.ghostipam.createRack({ name: newRack.name, location_id: newRack.location_id, height: newRack.height, status: newRack.status, role: newRack.role || undefined, description: newRack.description || undefined });
			showAddRackForm = false;
			newRack = { name: '', location_id: '', height: 42, status: 'Active', role: '', description: '' };
			await loadRacks();
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to create rack'; }
		finally { loading = false; }
	}

	async function deleteRack(id: string) {
		if (!confirm('Delete this rack?')) return;
		try { await api.ghostipam.deleteRack(id); await loadRacks(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to delete'; }
	}

	async function createLocation() {
		loading = true;
		try {
			await api.ghostipam.createLocation({ name: newLocation.name, code: newLocation.code, location_type: newLocation.location_type, description: newLocation.description || undefined });
			showAddLocationForm = false;
			newLocation = { name: '', code: '', location_type: 'Site', description: '' };
			await loadLocations();
		} catch (e) { error = e instanceof Error ? e.message : 'Failed to create location'; }
		finally { loading = false; }
	}

	async function deleteLocation(id: string) {
		if (!confirm('Delete this location?')) return;
		try { await api.ghostipam.deleteLocation(id); await loadLocations(); }
		catch (e) { error = e instanceof Error ? e.message : 'Failed to delete'; }
	}

	function getStatusColor(status: string): string {
		const colors: Record<string, string> = {
			'Active': '#00ff88', 'Reserved': '#ffaa00', 'Deprecated': '#ff4466',
			'Available': '#00ffff', 'Container': '#ff00ff', 'Planned': '#00aaff',
			'Offline': '#666666', 'Dhcp': '#aa66ff', 'Staged': '#66ffaa',
			'Failed': '#ff3232', 'Inventory': '#888888', 'Decommissioned': '#444444'
		};
		return colors[status] || '#888888';
	}

	function getUtilizationColor(percent: number): string {
		if (percent < 50) return '#00ff88';
		if (percent < 75) return '#ffaa00';
		if (percent < 90) return '#ff8800';
		return '#ff4466';
	}
</script>

<svelte:head>
	<title>GhostIPAM - IP Address Management</title>
</svelte:head>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="network-nodes">
			{#each Array(12) as _, i}
				<div class="net-node" style="--node-index: {i}"></div>
			{/each}
		</div>
		<div class="ip-rain">
			{#each Array(8) as _, i}
				<div class="ip-drop" style="--drop-index: {i}">
					<span>{Math.floor(Math.random() * 256)}.{Math.floor(Math.random() * 256)}</span>
				</div>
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
				<div class="ipam-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="ipamGrad" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff">
									<animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="4s" repeatCount="indefinite"/>
								</stop>
								<stop offset="100%" style="stop-color:#ff00ff">
									<animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="4s" repeatCount="indefinite"/>
								</stop>
							</linearGradient>
						</defs>
						<!-- Network topology icon -->
						<circle cx="50" cy="25" r="10" fill="url(#ipamGrad)"/>
						<circle cx="25" cy="75" r="10" fill="url(#ipamGrad)"/>
						<circle cx="75" cy="75" r="10" fill="url(#ipamGrad)"/>
						<line x1="50" y1="35" x2="25" y2="65" stroke="url(#ipamGrad)" stroke-width="3"/>
						<line x1="50" y1="35" x2="75" y2="65" stroke="url(#ipamGrad)" stroke-width="3"/>
						<line x1="35" y1="75" x2="65" y2="75" stroke="url(#ipamGrad)" stroke-width="3"/>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST IPAM</h1>
					<span class="page-subtitle">IP ADDRESS MANAGEMENT SYSTEM</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Tabs -->
	<nav class="tabs">
		{#each ['dashboard', 'subnets', 'vlans', 'ips', 'devices', 'racks', 'locations'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => switchTab(tab)}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'ips' ? 'IP ADDRESSES' : tab.toUpperCase()}</span>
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

	<!-- Content -->
	<div class="content">
		{#if loading && !stats && activeTab === 'dashboard'}
			<div class="loading-state">
				<div class="spinner"></div>
				<span>LOADING...</span>
			</div>
		{:else if activeTab === 'dashboard'}
			<!-- Dashboard -->
			{#if stats}
				<div class="stats-grid">
					<div class="stat-card" style="--stat-color: #00ffff; --stat-index: 0">
						<div class="stat-glow"></div>
						<div class="stat-icon">🌐</div>
						<div class="stat-value">{stats.total_subnets}</div>
						<div class="stat-label">SUBNETS</div>
					</div>
					<div class="stat-card" style="--stat-color: #ff00ff; --stat-index: 1">
						<div class="stat-glow"></div>
						<div class="stat-icon">🔗</div>
						<div class="stat-value">{stats.total_vlans}</div>
						<div class="stat-label">VLANS</div>
					</div>
					<div class="stat-card" style="--stat-color: #00ff88; --stat-index: 2">
						<div class="stat-glow"></div>
						<div class="stat-icon">📍</div>
						<div class="stat-value">{stats.total_ips}</div>
						<div class="stat-label">TOTAL IPS</div>
					</div>
					<div class="stat-card" style="--stat-color: #ffaa00; --stat-index: 3">
						<div class="stat-glow"></div>
						<div class="stat-icon">✓</div>
						<div class="stat-value">{stats.allocated_ips}</div>
						<div class="stat-label">ALLOCATED</div>
					</div>
					<div class="stat-card" style="--stat-color: #00aaff; --stat-index: 4">
						<div class="stat-glow"></div>
						<div class="stat-icon">○</div>
						<div class="stat-value">{stats.available_ips}</div>
						<div class="stat-label">AVAILABLE</div>
					</div>
					<div class="stat-card utilization-card" style="--stat-color: {getUtilizationColor(stats.utilization_percent ?? 0)}; --stat-index: 5">
						<div class="stat-glow"></div>
						<div class="stat-icon">📊</div>
						<div class="stat-value">{(stats.utilization_percent ?? 0).toFixed(1)}%</div>
						<div class="stat-label">UTILIZATION</div>
						<div class="utilization-bar">
							<div class="util-fill" style="width: {stats.utilization_percent ?? 0}%; background: {getUtilizationColor(stats.utilization_percent ?? 0)}"></div>
						</div>
					</div>
					<div class="stat-card" style="--stat-color: #aa66ff; --stat-index: 6">
						<div class="stat-glow"></div>
						<div class="stat-icon">🖥️</div>
						<div class="stat-value">{stats.total_devices}</div>
						<div class="stat-label">DEVICES</div>
					</div>
					<div class="stat-card" style="--stat-color: #66ffaa; --stat-index: 7">
						<div class="stat-glow"></div>
						<div class="stat-icon">🗄️</div>
						<div class="stat-value">{stats.total_racks}</div>
						<div class="stat-label">RACKS</div>
					</div>
					<div class="stat-card" style="--stat-color: #ff66aa; --stat-index: 8">
						<div class="stat-glow"></div>
						<div class="stat-icon">📍</div>
						<div class="stat-value">{stats.total_locations}</div>
						<div class="stat-label">LOCATIONS</div>
					</div>
				</div>

				<div class="info-panel">
					<div class="panel-header">
						<span class="panel-icon">🚀</span>
						<h3 class="panel-title">QUICK START</h3>
					</div>
					<div class="info-content">
						<div class="info-item"><span class="step">1</span> Create <strong>Locations</strong> for infrastructure hierarchy</div>
						<div class="info-item"><span class="step">2</span> Define <strong>VLANs</strong> for network segmentation</div>
						<div class="info-item"><span class="step">3</span> Add <strong>Subnets</strong> and associate with VLANs</div>
						<div class="info-item"><span class="step">4</span> Track <strong>IP Addresses</strong> within subnets</div>
						<div class="info-item"><span class="step">5</span> Document <strong>Devices</strong> and <strong>Racks</strong></div>
					</div>
				</div>
			{/if}

		{:else if activeTab === 'subnets'}
			<!-- Subnets Tab -->
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddSubnetForm = true}>+ ADD SUBNET</button>
				<button class="refresh-btn" on:click={loadSubnets} disabled={loading}>🔄 REFRESH</button>
			</div>

			{#if showAddSubnetForm}
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">🌐</span>
						<h3 class="panel-title">ADD SUBNET</h3>
						<button class="close-btn" on:click={() => showAddSubnetForm = false}>✕</button>
					</div>
					<form class="cyber-form" on:submit|preventDefault={createSubnet}>
						<div class="form-grid">
							<div class="form-group">
								<label>NETWORK (CIDR)</label>
								<input type="text" class="cyber-input" bind:value={newSubnet.network} placeholder="192.168.1.0/24" required />
							</div>
							<div class="form-group">
								<label>NAME</label>
								<input type="text" class="cyber-input" bind:value={newSubnet.name} placeholder="Production LAN" required />
							</div>
							<div class="form-group">
								<label>GATEWAY</label>
								<input type="text" class="cyber-input" bind:value={newSubnet.gateway} placeholder="192.168.1.1" />
							</div>
							<div class="form-group">
								<label>STATUS</label>
								<select class="cyber-select" bind:value={newSubnet.status}>
									<option value="Active">Active</option>
									<option value="Reserved">Reserved</option>
									<option value="Deprecated">Deprecated</option>
									<option value="Container">Container</option>
								</select>
							</div>
							<div class="form-group">
								<label>ROLE</label>
								<select class="cyber-select" bind:value={newSubnet.role}>
									<option value="Production">Production</option>
									<option value="Development">Development</option>
									<option value="Test">Test</option>
									<option value="Management">Management</option>
									<option value="Dmz">DMZ</option>
									<option value="Guest">Guest</option>
									<option value="Voip">VoIP</option>
									<option value="Storage">Storage</option>
								</select>
							</div>
							<div class="form-group">
								<label>DESCRIPTION</label>
								<input type="text" class="cyber-input" bind:value={newSubnet.description} placeholder="Optional" />
							</div>
						</div>
						<div class="form-actions">
							<button type="submit" class="submit-btn" disabled={loading}>CREATE</button>
							<button type="button" class="cancel-btn" on:click={() => showAddSubnetForm = false}>CANCEL</button>
						</div>
					</form>
				</div>
			{/if}

			{#if subnets.length === 0}
				<div class="empty-state"><span class="empty-icon">🌐</span><span>No subnets found</span></div>
			{:else}
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr><th>NETWORK</th><th>NAME</th><th>GATEWAY</th><th>STATUS</th><th>ROLE</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each subnets as subnet, i}
									<tr style="--row-index: {i}">
										<td class="network-cell">{subnet.network}</td>
										<td class="name-cell">{subnet.name}</td>
										<td class="ip-cell">{subnet.gateway || '-'}</td>
										<td><span class="status-badge" style="--status-color: {getStatusColor(subnet.status)}">{subnet.status}</span></td>
										<td class="role-cell">{subnet.role}</td>
										<td><button class="delete-btn" on:click={() => deleteSubnet(subnet.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{/if}

		{:else if activeTab === 'vlans'}
			<!-- VLANs Tab -->
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddVlanForm = true}>+ ADD VLAN</button>
				<button class="refresh-btn" on:click={loadVlans} disabled={loading}>🔄 REFRESH</button>
			</div>

			{#if showAddVlanForm}
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">🔗</span>
						<h3 class="panel-title">ADD VLAN</h3>
						<button class="close-btn" on:click={() => showAddVlanForm = false}>✕</button>
					</div>
					<form class="cyber-form" on:submit|preventDefault={createVlan}>
						<div class="form-grid">
							<div class="form-group">
								<label>VLAN ID</label>
								<input type="number" class="cyber-input" bind:value={newVlan.vid} min="1" max="4094" required />
							</div>
							<div class="form-group">
								<label>NAME</label>
								<input type="text" class="cyber-input" bind:value={newVlan.name} placeholder="VLAN Name" required />
							</div>
							<div class="form-group">
								<label>STATUS</label>
								<select class="cyber-select" bind:value={newVlan.status}>
									<option value="Active">Active</option>
									<option value="Reserved">Reserved</option>
									<option value="Deprecated">Deprecated</option>
									<option value="Available">Available</option>
								</select>
							</div>
							<div class="form-group">
								<label>DESCRIPTION</label>
								<input type="text" class="cyber-input" bind:value={newVlan.description} placeholder="Optional" />
							</div>
						</div>
						<div class="form-actions">
							<button type="submit" class="submit-btn" disabled={loading}>CREATE</button>
							<button type="button" class="cancel-btn" on:click={() => showAddVlanForm = false}>CANCEL</button>
						</div>
					</form>
				</div>
			{/if}

			{#if vlans.length === 0}
				<div class="empty-state"><span class="empty-icon">🔗</span><span>No VLANs found</span></div>
			{:else}
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr><th>VLAN ID</th><th>NAME</th><th>STATUS</th><th>DESCRIPTION</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each vlans as vlan, i}
									<tr style="--row-index: {i}">
										<td class="vlan-id-cell">{vlan.vid}</td>
										<td class="name-cell">{vlan.name}</td>
										<td><span class="status-badge" style="--status-color: {getStatusColor(vlan.status)}">{vlan.status}</span></td>
										<td class="desc-cell">{vlan.description || '-'}</td>
										<td><button class="delete-btn" on:click={() => deleteVlan(vlan.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{/if}

		{:else if activeTab === 'ips'}
			<!-- IP Addresses Tab -->
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddIpForm = true}>+ ADD IP</button>
				<button class="refresh-btn" on:click={() => loadIpAddresses()} disabled={loading}>🔄 REFRESH</button>
			</div>

			{#if showAddIpForm}
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">📍</span>
						<h3 class="panel-title">ADD IP ADDRESS</h3>
						<button class="close-btn" on:click={() => showAddIpForm = false}>✕</button>
					</div>
					<form class="cyber-form" on:submit|preventDefault={createIpAddress}>
						<div class="form-grid">
							<div class="form-group">
								<label>SUBNET</label>
								<select class="cyber-select" bind:value={newIp.subnet_id} required>
									<option value="">Select subnet...</option>
									{#each subnets as subnet}
										<option value={subnet.id}>{subnet.network} - {subnet.name}</option>
									{/each}
								</select>
							</div>
							<div class="form-group">
								<label>IP ADDRESS</label>
								<div class="input-with-btn">
									<input type="text" class="cyber-input" bind:value={newIp.address} placeholder="192.168.1.10" required />
									{#if newIp.subnet_id}
										<button type="button" class="auto-btn" on:click={() => findNextIp(newIp.subnet_id)}>AUTO</button>
									{/if}
								</div>
							</div>
							<div class="form-group">
								<label>STATUS</label>
								<select class="cyber-select" bind:value={newIp.status}>
									<option value="Active">Active</option>
									<option value="Reserved">Reserved</option>
									<option value="Dhcp">DHCP</option>
									<option value="Available">Available</option>
									<option value="Planned">Planned</option>
								</select>
							</div>
							<div class="form-group">
								<label>DNS NAME</label>
								<input type="text" class="cyber-input" bind:value={newIp.dns_name} placeholder="server1.example.com" />
							</div>
							<div class="form-group">
								<label>OWNER</label>
								<input type="text" class="cyber-input" bind:value={newIp.owner} placeholder="Owner" />
							</div>
							<div class="form-group">
								<label>DESCRIPTION</label>
								<input type="text" class="cyber-input" bind:value={newIp.description} placeholder="Optional" />
							</div>
						</div>
						<div class="form-actions">
							<button type="submit" class="submit-btn" disabled={loading}>CREATE</button>
							<button type="button" class="cancel-btn" on:click={() => showAddIpForm = false}>CANCEL</button>
						</div>
					</form>
				</div>
			{/if}

			{#if ipAddresses.length === 0}
				<div class="empty-state"><span class="empty-icon">📍</span><span>No IP addresses found</span></div>
			{:else}
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr><th>ADDRESS</th><th>DNS NAME</th><th>STATUS</th><th>OWNER</th><th>DESCRIPTION</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each ipAddresses as ip, i}
									<tr style="--row-index: {i}">
										<td class="ip-cell">{ip.address}</td>
										<td class="dns-cell">{ip.dns_name || '-'}</td>
										<td><span class="status-badge" style="--status-color: {getStatusColor(ip.status)}">{ip.status}</span></td>
										<td>{ip.owner || '-'}</td>
										<td class="desc-cell">{ip.description || '-'}</td>
										<td><button class="delete-btn" on:click={() => deleteIpAddress(ip.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{/if}

		{:else if activeTab === 'devices'}
			<!-- Devices Tab -->
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddDeviceForm = true}>+ ADD DEVICE</button>
				<button class="refresh-btn" on:click={loadDevices} disabled={loading}>🔄 REFRESH</button>
			</div>

			{#if showAddDeviceForm}
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">🖥️</span>
						<h3 class="panel-title">ADD DEVICE</h3>
						<button class="close-btn" on:click={() => showAddDeviceForm = false}>✕</button>
					</div>
					<form class="cyber-form" on:submit|preventDefault={createDevice}>
						<div class="form-grid">
							<div class="form-group"><label>NAME</label><input type="text" class="cyber-input" bind:value={newDevice.name} required /></div>
							<div class="form-group"><label>HOSTNAME</label><input type="text" class="cyber-input" bind:value={newDevice.hostname} /></div>
							<div class="form-group">
								<label>TYPE</label>
								<select class="cyber-select" bind:value={newDevice.device_type}>
									<option value="Server">Server</option><option value="Router">Router</option><option value="Switch">Switch</option>
									<option value="Firewall">Firewall</option><option value="LoadBalancer">Load Balancer</option>
									<option value="WirelessAp">Wireless AP</option><option value="StorageArray">Storage Array</option>
								</select>
							</div>
							<div class="form-group">
								<label>ROLE</label>
								<select class="cyber-select" bind:value={newDevice.role}>
									<option value="Core">Core</option><option value="Distribution">Distribution</option><option value="Access">Access</option>
									<option value="Edge">Edge</option><option value="Compute">Compute</option><option value="Storage">Storage</option>
								</select>
							</div>
							<div class="form-group"><label>MANUFACTURER</label><input type="text" class="cyber-input" bind:value={newDevice.manufacturer} /></div>
							<div class="form-group"><label>MODEL</label><input type="text" class="cyber-input" bind:value={newDevice.model} /></div>
							<div class="form-group"><label>SERIAL</label><input type="text" class="cyber-input" bind:value={newDevice.serial_number} /></div>
							<div class="form-group"><label>PRIMARY IP</label><input type="text" class="cyber-input" bind:value={newDevice.primary_ip4} /></div>
							<div class="form-group">
								<label>STATUS</label>
								<select class="cyber-select" bind:value={newDevice.status}>
									<option value="Active">Active</option><option value="Planned">Planned</option><option value="Staged">Staged</option>
									<option value="Failed">Failed</option><option value="Offline">Offline</option>
								</select>
							</div>
							<div class="form-group"><label>DESCRIPTION</label><input type="text" class="cyber-input" bind:value={newDevice.description} /></div>
						</div>
						<div class="form-actions">
							<button type="submit" class="submit-btn" disabled={loading}>CREATE</button>
							<button type="button" class="cancel-btn" on:click={() => showAddDeviceForm = false}>CANCEL</button>
						</div>
					</form>
				</div>
			{/if}

			{#if devices.length === 0}
				<div class="empty-state"><span class="empty-icon">🖥️</span><span>No devices found</span></div>
			{:else}
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr><th>NAME</th><th>TYPE</th><th>ROLE</th><th>MANUFACTURER</th><th>MODEL</th><th>PRIMARY IP</th><th>STATUS</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each devices as device, i}
									<tr style="--row-index: {i}">
										<td class="name-cell">{device.name}</td>
										<td class="type-cell">{device.device_type}</td>
										<td>{device.role}</td>
										<td>{device.manufacturer || '-'}</td>
										<td>{device.model || '-'}</td>
										<td class="ip-cell">{device.primary_ip4 || '-'}</td>
										<td><span class="status-badge" style="--status-color: {getStatusColor(device.status)}">{device.status}</span></td>
										<td><button class="delete-btn" on:click={() => deleteDevice(device.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{/if}

		{:else if activeTab === 'racks'}
			<!-- Racks Tab -->
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddRackForm = true}>+ ADD RACK</button>
				<button class="refresh-btn" on:click={loadRacks} disabled={loading}>🔄 REFRESH</button>
			</div>

			{#if showAddRackForm}
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">🗄️</span>
						<h3 class="panel-title">ADD RACK</h3>
						<button class="close-btn" on:click={() => showAddRackForm = false}>✕</button>
					</div>
					<form class="cyber-form" on:submit|preventDefault={createRack}>
						<div class="form-grid">
							<div class="form-group"><label>NAME</label><input type="text" class="cyber-input" bind:value={newRack.name} required /></div>
							<div class="form-group">
								<label>LOCATION</label>
								<select class="cyber-select" bind:value={newRack.location_id} required>
									<option value="">Select location...</option>
									{#each locations as loc}<option value={loc.id}>{loc.name}</option>{/each}
								</select>
							</div>
							<div class="form-group"><label>HEIGHT (U)</label><input type="number" class="cyber-input" bind:value={newRack.height} /></div>
							<div class="form-group">
								<label>STATUS</label>
								<select class="cyber-select" bind:value={newRack.status}>
									<option value="Active">Active</option><option value="Planned">Planned</option><option value="Reserved">Reserved</option>
								</select>
							</div>
						</div>
						<div class="form-actions">
							<button type="submit" class="submit-btn" disabled={loading}>CREATE</button>
							<button type="button" class="cancel-btn" on:click={() => showAddRackForm = false}>CANCEL</button>
						</div>
					</form>
				</div>
			{/if}

			{#if racks.length === 0}
				<div class="empty-state"><span class="empty-icon">🗄️</span><span>No racks found</span></div>
			{:else}
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr><th>NAME</th><th>LOCATION</th><th>HEIGHT</th><th>STATUS</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each racks as rack, i}
									<tr style="--row-index: {i}">
										<td class="name-cell">{rack.name}</td>
										<td>{locations.find(l => l.id === rack.location_id)?.name || '-'}</td>
										<td>{rack.height}U</td>
										<td><span class="status-badge" style="--status-color: {getStatusColor(rack.status)}">{rack.status}</span></td>
										<td><button class="delete-btn" on:click={() => deleteRack(rack.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{/if}

		{:else if activeTab === 'locations'}
			<!-- Locations Tab -->
			<div class="toolbar">
				<button class="add-btn" on:click={() => showAddLocationForm = true}>+ ADD LOCATION</button>
				<button class="refresh-btn" on:click={loadLocations} disabled={loading}>🔄 REFRESH</button>
			</div>

			{#if showAddLocationForm}
				<div class="form-panel">
					<div class="panel-header">
						<span class="panel-icon">📍</span>
						<h3 class="panel-title">ADD LOCATION</h3>
						<button class="close-btn" on:click={() => showAddLocationForm = false}>✕</button>
					</div>
					<form class="cyber-form" on:submit|preventDefault={createLocation}>
						<div class="form-grid">
							<div class="form-group"><label>NAME</label><input type="text" class="cyber-input" bind:value={newLocation.name} required /></div>
							<div class="form-group"><label>CODE</label><input type="text" class="cyber-input" bind:value={newLocation.code} required /></div>
							<div class="form-group">
								<label>TYPE</label>
								<select class="cyber-select" bind:value={newLocation.location_type}>
									<option value="Site">Site</option><option value="Region">Region</option><option value="Building">Building</option>
									<option value="Floor">Floor</option><option value="Room">Room</option><option value="Row">Row</option>
								</select>
							</div>
							<div class="form-group"><label>DESCRIPTION</label><input type="text" class="cyber-input" bind:value={newLocation.description} /></div>
						</div>
						<div class="form-actions">
							<button type="submit" class="submit-btn" disabled={loading}>CREATE</button>
							<button type="button" class="cancel-btn" on:click={() => showAddLocationForm = false}>CANCEL</button>
						</div>
					</form>
				</div>
			{/if}

			{#if locations.length === 0}
				<div class="empty-state"><span class="empty-icon">📍</span><span>No locations found</span></div>
			{:else}
				<div class="panel">
					<div class="table-container">
						<table class="cyber-table">
							<thead>
								<tr><th>NAME</th><th>CODE</th><th>TYPE</th><th>DESCRIPTION</th><th>ACTIONS</th></tr>
							</thead>
							<tbody>
								{#each locations as location, i}
									<tr style="--row-index: {i}">
										<td class="name-cell">{location.name}</td>
										<td class="code-cell">{location.code}</td>
										<td>{location.location_type}</td>
										<td class="desc-cell">{location.description || '-'}</td>
										<td><button class="delete-btn" on:click={() => deleteLocation(location.id)}>🗑️</button></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{/if}
		{/if}
	</div>
</div>

<style>
	/* Base */
	.page { min-height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

	/* Cyber Background */
	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(255, 0, 255, 0.02) 100%); background-size: 50px 50px; }
	.network-nodes { position: absolute; inset: 0; }
	.net-node { position: absolute; width: 6px; height: 6px; background: rgba(0, 255, 255, 0.4); border-radius: 50%; left: calc(var(--node-index) * 8% + 5%); top: calc(var(--node-index) * 7% + 10%); animation: nodePulse 3s ease-in-out infinite; animation-delay: calc(var(--node-index) * 0.2s); }
	@keyframes nodePulse { 0%, 100% { transform: scale(1); opacity: 0.3; } 50% { transform: scale(1.5); opacity: 0.8; } }
	.ip-rain { position: absolute; inset: 0; overflow: hidden; }
	.ip-drop { position: absolute; left: calc(var(--drop-index) * 12% + 5%); animation: ipFall 8s linear infinite; animation-delay: calc(var(--drop-index) * 0.8s); font-family: 'Share Tech Mono', monospace; font-size: 0.6rem; color: rgba(0, 255, 255, 0.3); }
	@keyframes ipFall { 0% { top: -20px; opacity: 0; } 10% { opacity: 0.5; } 90% { opacity: 0.5; } 100% { top: 100%; opacity: 0; } }

	/* Header */
	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ffff, #ff00ff, #00ffff, transparent); box-shadow: 0 0 20px #00ffff; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 1rem 2rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 255, 255, 0.05); border: 1px solid rgba(0, 255, 255, 0.2); border-radius: 6px; color: #00ffff; text-decoration: none; font-size: 0.75rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(0, 255, 255, 0.15); border-color: #00ffff; box-shadow: 0 0 15px rgba(0, 255, 255, 0.3); }
	.title-group { display: flex; align-items: center; gap: 1rem; }
	.ipam-icon { width: 45px; height: 45px; }
	.ipam-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6)); }
	.page-title { font-size: 1.5rem; font-weight: 900; letter-spacing: 4px; margin: 0; background: linear-gradient(135deg, #00ffff, #ff00ff); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.55rem; letter-spacing: 3px; color: #666; display: block; margin-top: 2px; }

	/* Tabs */
	.tabs { display: flex; gap: 0.25rem; padding: 0 2rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(0, 255, 255, 0.1); overflow-x: auto; }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; white-space: nowrap; }
	.tab:hover { color: #888; }
	.tab.active { color: #00ffff; text-shadow: 0 0 10px #00ffff; }
	.tab-icon { font-size: 0.9rem; }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ffff; box-shadow: 0 0 10px #00ffff; opacity: 0; transition: opacity 0.3s ease; }
	.tab.active .tab-glow { opacity: 1; }

	/* Error Banner */
	.error-banner { position: relative; display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 2rem; margin: 1rem 2rem 0; background: rgba(255, 50, 50, 0.1); border: 1px solid rgba(255, 50, 50, 0.3); border-radius: 8px; }
	.error-pulse { position: absolute; left: 0; top: 0; bottom: 0; width: 3px; background: #ff3232; border-radius: 8px 0 0 8px; animation: errorPulse 1s ease-in-out infinite; }
	@keyframes errorPulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
	.error-icon { font-size: 1rem; }
	.error-text { flex: 1; color: #ff6b6b; font-size: 0.85rem; }
	.error-close { background: transparent; border: none; color: #ff6b6b; font-size: 1.2rem; cursor: pointer; }

	/* Content */
	.content { padding: 1.5rem 2rem; position: relative; z-index: 10; }

	/* Loading */
	.loading-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 4rem; gap: 1rem; }
	.spinner { width: 40px; height: 40px; border: 3px solid rgba(0, 255, 255, 0.2); border-top-color: #00ffff; border-radius: 50%; animation: spin 1s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	/* Stats Grid */
	.stats-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 1rem; margin-bottom: 1.5rem; }
	.stat-card { position: relative; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.25rem; text-align: center; animation: cardFade 0.4s ease-out forwards; animation-delay: calc(var(--stat-index) * 0.05s); opacity: 0; overflow: hidden; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
	.stat-glow { position: absolute; top: 0; left: 0; right: 0; height: 3px; background: var(--stat-color); box-shadow: 0 0 15px var(--stat-color); }
	.stat-icon { position: absolute; top: 0.75rem; right: 0.75rem; font-size: 1.25rem; opacity: 0.3; }
	.stat-value { font-size: 2rem; font-weight: 900; color: var(--stat-color); text-shadow: 0 0 20px var(--stat-color); }
	.stat-label { font-size: 0.55rem; letter-spacing: 1px; color: #666; margin-top: 0.25rem; }
	.utilization-card { grid-column: span 1; }
	.utilization-bar { position: absolute; bottom: 0; left: 0; right: 0; height: 4px; background: rgba(255, 255, 255, 0.05); }
	.util-fill { height: 100%; transition: width 0.5s ease; }

	/* Info Panel */
	.info-panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.15); border-radius: 12px; overflow: hidden; }
	.panel-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: rgba(0, 255, 255, 0.05); border-bottom: 1px solid rgba(0, 255, 255, 0.1); }
	.panel-icon { font-size: 1rem; }
	.panel-title { flex: 1; font-size: 0.8rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; margin: 0; }
	.info-content { padding: 1rem 1.25rem; }
	.info-item { display: flex; align-items: center; gap: 0.75rem; padding: 0.5rem 0; font-size: 0.85rem; color: #888; }
	.info-item strong { color: #00ffff; }
	.step { width: 24px; height: 24px; display: flex; align-items: center; justify-content: center; background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 50%; font-size: 0.7rem; font-weight: 700; color: #00ffff; }

	/* Toolbar */
	.toolbar { display: flex; gap: 0.75rem; margin-bottom: 1rem; }
	.add-btn { padding: 0.6rem 1.25rem; background: rgba(0, 255, 136, 0.15); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.add-btn:hover { background: rgba(0, 255, 136, 0.25); box-shadow: 0 0 20px rgba(0, 255, 136, 0.3); }
	.refresh-btn { padding: 0.6rem 1rem; background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 6px; color: #00ffff; font-family: inherit; font-size: 0.75rem; cursor: pointer; transition: all 0.3s ease; }
	.refresh-btn:hover:not(:disabled) { background: rgba(0, 255, 255, 0.2); }
	.refresh-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	/* Form Panel */
	.form-panel { background: rgba(10, 10, 20, 0.95); border: 1px solid rgba(0, 255, 136, 0.3); border-radius: 12px; margin-bottom: 1.5rem; overflow: hidden; }
	.form-panel .panel-header { background: rgba(0, 255, 136, 0.05); border-bottom-color: rgba(0, 255, 136, 0.2); }
	.form-panel .panel-title { color: #00ff88; }
	.close-btn { background: transparent; border: none; color: #666; font-size: 1.2rem; cursor: pointer; transition: color 0.2s ease; }
	.close-btn:hover { color: #fff; }
	.cyber-form { padding: 1.25rem; }
	.form-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 1rem; margin-bottom: 1rem; }
	.form-group { display: flex; flex-direction: column; gap: 0.4rem; }
	.form-group label { font-size: 0.6rem; letter-spacing: 2px; color: #666; }
	.cyber-input, .cyber-select { padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.9rem; outline: none; transition: all 0.2s ease; }
	.cyber-input:focus, .cyber-select:focus { border-color: #00ff88; box-shadow: 0 0 15px rgba(0, 255, 136, 0.2); }
	.cyber-select { cursor: pointer; }
	.cyber-select option { background: #0a0a15; }
	.input-with-btn { display: flex; gap: 0.5rem; }
	.input-with-btn .cyber-input { flex: 1; }
	.auto-btn { padding: 0 0.75rem; background: rgba(255, 0, 255, 0.1); border: 1px solid rgba(255, 0, 255, 0.3); border-radius: 6px; color: #ff00ff; font-family: inherit; font-size: 0.65rem; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.auto-btn:hover { background: rgba(255, 0, 255, 0.2); box-shadow: 0 0 10px rgba(255, 0, 255, 0.3); }
	.form-actions { display: flex; gap: 0.75rem; justify-content: flex-end; }
	.submit-btn { padding: 0.6rem 1.5rem; background: rgba(0, 255, 136, 0.2); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 2px; cursor: pointer; transition: all 0.3s ease; }
	.submit-btn:hover:not(:disabled) { background: rgba(0, 255, 136, 0.3); box-shadow: 0 0 20px rgba(0, 255, 136, 0.4); }
	.submit-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.cancel-btn { padding: 0.6rem 1rem; background: transparent; border: 1px solid rgba(255, 255, 255, 0.2); border-radius: 6px; color: #888; font-family: inherit; font-size: 0.75rem; cursor: pointer; transition: all 0.2s ease; }
	.cancel-btn:hover { border-color: rgba(255, 255, 255, 0.4); color: #fff; }

	/* Panel / Table */
	.panel { background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(0, 255, 255, 0.1); border-radius: 12px; overflow: hidden; }
	.table-container { overflow-x: auto; }
	.cyber-table { width: 100%; border-collapse: collapse; }
	.cyber-table th { padding: 0.75rem 1rem; background: rgba(0, 255, 255, 0.05); text-align: left; font-size: 0.65rem; font-weight: 700; letter-spacing: 2px; color: #00ffff; border-bottom: 1px solid rgba(0, 255, 255, 0.2); }
	.cyber-table td { padding: 0.75rem 1rem; font-size: 0.85rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); }
	.cyber-table tbody tr { transition: background 0.2s ease; animation: rowFade 0.3s ease-out forwards; animation-delay: calc(var(--row-index) * 0.03s); opacity: 0; }
	@keyframes rowFade { from { opacity: 0; } to { opacity: 1; } }
	.cyber-table tbody tr:hover { background: rgba(0, 255, 255, 0.05); }

	/* Cell styles */
	.network-cell, .ip-cell { font-family: 'Share Tech Mono', monospace; color: #00ffff; }
	.vlan-id-cell { font-family: 'Share Tech Mono', monospace; color: #ff00ff; font-weight: 700; font-size: 1rem; }
	.name-cell { color: #fff; font-weight: 500; }
	.dns-cell { font-family: 'Share Tech Mono', monospace; color: #00ff88; font-size: 0.8rem; }
	.code-cell { font-family: 'Share Tech Mono', monospace; color: #ffaa00; }
	.type-cell { color: #aa66ff; }
	.role-cell { color: #888; }
	.desc-cell { color: #555; max-width: 200px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

	/* Status Badge */
	.status-badge { display: inline-flex; align-items: center; padding: 0.2rem 0.6rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--status-color); border-radius: 4px; font-size: 0.65rem; font-weight: 600; letter-spacing: 1px; color: var(--status-color); box-shadow: 0 0 8px rgba(0, 0, 0, 0.5), inset 0 0 8px rgba(0, 0, 0, 0.3); }

	/* Delete Button */
	.delete-btn { background: transparent; border: 1px solid rgba(255, 68, 102, 0.3); border-radius: 6px; padding: 0.4rem 0.6rem; font-size: 0.9rem; cursor: pointer; opacity: 0.7; transition: all 0.2s ease; }
	.delete-btn:hover { opacity: 1; background: rgba(255, 68, 102, 0.1); box-shadow: 0 0 10px rgba(255, 68, 102, 0.3); }

	/* Empty State */
	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 3rem; gap: 0.75rem; background: rgba(10, 10, 20, 0.5); border: 1px dashed rgba(255, 255, 255, 0.1); border-radius: 12px; }
	.empty-icon { font-size: 2.5rem; opacity: 0.3; }
	.empty-state span:last-child { font-size: 0.85rem; color: #444; letter-spacing: 2px; }

	/* Responsive */
	@media (max-width: 768px) {
		.header-content { padding: 1rem; }
		.content { padding: 1rem; }
		.tabs { padding: 0 1rem; }
		.tab { padding: 0.6rem 0.75rem; }
		.tab-text { display: none; }
		.stats-grid { grid-template-columns: repeat(2, 1fr); }
		.form-grid { grid-template-columns: 1fr; }
		.toolbar { flex-wrap: wrap; }
	}
</style>