<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import {
		Usb, HardDrive, RefreshCw, Shield, AlertTriangle, CheckCircle, Loader2,
		Wrench, Power, FolderSearch, Activity, LayoutDashboard, BarChart3,
		Settings, ChevronRight, Cpu, MemoryStick, Database, Trash2,
		FileText, Folder, Clock, Zap, Info
	} from 'lucide-svelte';

	// Types
	interface UsbDevice {
		vendor_id: number;
		product_id: number;
		manufacturer: string;
		product: string;
		serial_number: string;
		device_path: string;
		is_removable: boolean;
		capacity_bytes: number;
		free_bytes: number;
		used_bytes: number;
		file_system: string;
		health_status: string;
		last_checked: string | null;
		device_type: string;
	}

	interface DeviceStats {
		device_path: string;
		total_files: number;
		total_dirs: number;
		total_size: number;
		largest_file: string;
		largest_file_size: number;
		file_types: Record<string, number>;
		last_scan: string;
	}

	interface RepairResult {
		success: boolean;
		message: string;
		details: string[];
	}

	interface SystemInfo {
		total_memory: number;
		used_memory: number;
		cpu_count: number;
	}

	type ViewMode = 'dashboard' | 'devices' | 'statistics' | 'repair' | 'settings';

	// State
	let currentView: ViewMode = $state('dashboard');
	let devices: UsbDevice[] = $state([]);
	let loading = $state(true);
	let selectedDevice: UsbDevice | null = $state(null);
	let deviceStats: DeviceStats | null = $state(null);
	let repairResult: RepairResult | null = $state(null);
	let chkdskResult: RepairResult | null = $state(null);
	let systemInfo: SystemInfo | null = $state(null);
	let isScanning = $state(false);
	let isRepairing = $state(false);
	let isRunningChkdsk = $state(false);
	let isCheckingHealth = $state(false);
	let fixErrors = $state(true);
	let refreshInterval: ReturnType<typeof setInterval> | null = null;

	// Settings state
	let autoRefresh = $state(true);
	let refreshRate = $state(5);
	let showNotifications = $state(true);

	// Derived
	const totalCapacity = $derived(devices.reduce((sum, d) => sum + d.capacity_bytes, 0));
	const totalUsed = $derived(devices.reduce((sum, d) => sum + d.used_bytes, 0));
	const totalFree = $derived(devices.reduce((sum, d) => sum + d.free_bytes, 0));
	const healthyDevices = $derived(devices.filter(d => d.health_status === 'Excellent' || d.health_status === 'Good').length);

	const sortedFileTypes = $derived(
		deviceStats?.file_types
			? Object.entries(deviceStats.file_types).sort((a, b) => b[1] - a[1])
			: []
	);

	const totalFileTypeCount = $derived(sortedFileTypes.reduce((sum, [, count]) => sum + count, 0));

	onMount(async () => {
		await loadDevices();
		await loadSystemInfo();
		if (autoRefresh) {
			refreshInterval = setInterval(loadDevices, refreshRate * 1000);
		}
	});

	onDestroy(() => {
		if (refreshInterval) clearInterval(refreshInterval);
	});

	async function loadDevices() {
		try {
			devices = await invoke<UsbDevice[]>('usb_get_devices');
		} catch (error) {
			console.error('Failed to load USB devices:', error);
		} finally {
			loading = false;
		}
	}

	async function loadSystemInfo() {
		try {
			systemInfo = await invoke<SystemInfo>('usb_get_system_info');
		} catch (error) {
			console.error('Failed to load system info:', error);
		}
	}

	async function checkHealth(device: UsbDevice) {
		isCheckingHealth = true;
		selectedDevice = device;
		try {
			const result = await invoke<UsbDevice>('usb_check_health', { devicePath: device.device_path });
			devices = devices.map(d => d.device_path === result.device_path ? result : d);
			selectedDevice = result;
		} catch (error) {
			console.error('Failed to check health:', error);
		} finally {
			isCheckingHealth = false;
		}
	}

	async function repairDevice(device: UsbDevice) {
		if (!confirm(`This will attempt to repair ${device.product || device.device_path}. Continue?`)) return;
		isRepairing = true;
		repairResult = null;
		selectedDevice = device;
		try {
			repairResult = await invoke<RepairResult>('usb_repair_device', { devicePath: device.device_path });
			await loadDevices();
		} catch (error) {
			repairResult = { success: false, message: `Repair failed: ${error}`, details: [] };
		} finally {
			isRepairing = false;
		}
	}

	async function runChkdsk(device: UsbDevice) {
		if (!confirm(`This will run chkdsk on ${device.device_path}. Continue?`)) return;
		isRunningChkdsk = true;
		chkdskResult = null;
		selectedDevice = device;
		try {
			chkdskResult = await invoke<RepairResult>('usb_run_chkdsk', {
				devicePath: device.device_path,
				fixErrors
			});
			await loadDevices();
		} catch (error) {
			chkdskResult = { success: false, message: `chkdsk failed: ${error}`, details: [] };
		} finally {
			isRunningChkdsk = false;
		}
	}

	async function scanFiles(device: UsbDevice) {
		isScanning = true;
		deviceStats = null;
		selectedDevice = device;
		try {
			deviceStats = await invoke<DeviceStats>('usb_scan_files', { devicePath: device.device_path });
		} catch (error) {
			console.error('Failed to scan files:', error);
		} finally {
			isScanning = false;
		}
	}

	async function ejectDevice(device: UsbDevice) {
		if (!confirm(`Safely eject ${device.product || device.device_path}?`)) return;
		try {
			await invoke('usb_eject_device', { devicePath: device.device_path });
			await loadDevices();
			if (selectedDevice?.device_path === device.device_path) {
				selectedDevice = null;
			}
		} catch (error) {
			console.error('Failed to eject device:', error);
		}
	}

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const k = 1024;
		const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(k));
		return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
	}

	function getHealthColor(status: string): string {
		switch (status) {
			case 'Excellent': return '#00ffaa';
			case 'Good': return '#00f5ff';
			case 'Warning': return '#ff9f43';
			case 'Critical': return '#ff3366';
			default: return '#6b7280';
		}
	}

	function getUsagePercent(device: UsbDevice): number {
		if (device.capacity_bytes === 0) return 0;
		return (device.used_bytes / device.capacity_bytes) * 100;
	}

	function getFileTypeColor(index: number): string {
		const colors = ['#00ffff', '#00ff88', '#ff00ff', '#ff6600', '#8b00ff', '#ff0080', '#0088ff', '#ffff00', '#00ff88', '#ff4466'];
		return colors[index % colors.length];
	}

	function setView(view: ViewMode) {
		currentView = view;
	}

	function selectDevice(device: UsbDevice) {
		selectedDevice = device;
	}
</script>

<div class="usb-app">
	<!-- Header -->
	<header class="app-header">
		<div class="header-left">
			<div class="logo">
				<span class="ghost-icon">👻</span>
				<span class="logo-text">
					<span class="text-orange">GHOST</span><span class="text-cyan"> USB REPAIR</span>
				</span>
			</div>
		</div>

		<nav class="header-nav">
			<button class="nav-btn" class:active={currentView === 'dashboard'} onclick={() => setView('dashboard')}>
				<LayoutDashboard size={18} />
				<span>Dashboard</span>
			</button>
			<button class="nav-btn" class:active={currentView === 'devices'} onclick={() => setView('devices')}>
				<HardDrive size={18} />
				<span>Devices</span>
			</button>
			<button class="nav-btn" class:active={currentView === 'statistics'} onclick={() => setView('statistics')}>
				<BarChart3 size={18} />
				<span>Statistics</span>
			</button>
			<button class="nav-btn featured" class:active={currentView === 'repair'} onclick={() => setView('repair')}>
				<Wrench size={18} />
				<span>Repair</span>
			</button>
			<button class="nav-btn" class:active={currentView === 'settings'} onclick={() => setView('settings')}>
				<Settings size={18} />
				<span>Settings</span>
			</button>
		</nav>

		<div class="header-right">
			<button class="btn-refresh" onclick={loadDevices} disabled={loading}>
				<RefreshCw size={16} class={loading ? 'spin' : ''} />
				<span>Refresh</span>
			</button>
		</div>
	</header>

	<!-- Main Content -->
	<main class="app-main">
		{#if currentView === 'dashboard'}
			<!-- Dashboard View -->
			<div class="dashboard-view">
				<div class="view-header">
					<h1><LayoutDashboard size={28} /> Dashboard</h1>
					<p>Overview of your USB devices and system status</p>
				</div>

				<!-- Stats Grid -->
				<div class="stats-grid">
					<div class="stat-card">
						<div class="stat-icon blue"><HardDrive size={24} /></div>
						<div class="stat-content">
							<span class="stat-value">{devices.length}</span>
							<span class="stat-label">Total Devices</span>
						</div>
					</div>
					<div class="stat-card">
						<div class="stat-icon green"><Database size={24} /></div>
						<div class="stat-content">
							<span class="stat-value">{formatBytes(totalCapacity)}</span>
							<span class="stat-label">Total Capacity</span>
						</div>
					</div>
					<div class="stat-card">
						<div class="stat-icon orange"><Activity size={24} /></div>
						<div class="stat-content">
							<span class="stat-value">{formatBytes(totalUsed)}</span>
							<span class="stat-label">Used Space</span>
						</div>
					</div>
					<div class="stat-card">
						<div class="stat-icon purple"><Shield size={24} /></div>
						<div class="stat-content">
							<span class="stat-value">{healthyDevices}/{devices.length}</span>
							<span class="stat-label">Healthy Devices</span>
						</div>
					</div>
				</div>

				<!-- System Info -->
				{#if systemInfo}
					<div class="system-info-card">
						<h2><Cpu size={20} /> System Information</h2>
						<div class="system-grid">
							<div class="system-item">
								<MemoryStick size={18} />
								<div>
									<span class="system-label">Total Memory</span>
									<span class="system-value">{formatBytes(systemInfo.total_memory)}</span>
								</div>
							</div>
							<div class="system-item">
								<Activity size={18} />
								<div>
									<span class="system-label">Used Memory</span>
									<span class="system-value">{formatBytes(systemInfo.used_memory)}</span>
								</div>
							</div>
							<div class="system-item">
								<Cpu size={18} />
								<div>
									<span class="system-label">CPU Cores</span>
									<span class="system-value">{systemInfo.cpu_count}</span>
								</div>
							</div>
						</div>
					</div>
				{/if}

				<!-- Device Cards -->
				<div class="dashboard-devices">
					<h2><Usb size={20} /> Connected Devices</h2>
					{#if loading && devices.length === 0}
						<div class="loading-state"><Loader2 size={32} class="spin" /> Scanning for devices...</div>
					{:else if devices.length === 0}
						<div class="empty-state">
							<Usb size={48} />
							<p>No USB devices detected</p>
							<span>Connect a USB device to get started</span>
						</div>
					{:else}
						<div class="device-cards-grid">
							{#each devices as device}
								<div class="device-card-mini" style="--health-color: {getHealthColor(device.health_status)}">
									<div class="device-card-header">
										<HardDrive size={20} />
										<span class="device-name">{device.product || 'USB Drive'}</span>
										<span class="health-badge">{device.health_status}</span>
									</div>
									<div class="device-card-body">
										<div class="device-path">{device.device_path}</div>
										<div class="device-specs">
											<span>{device.file_system}</span>
											<span>{formatBytes(device.capacity_bytes)}</span>
										</div>
									</div>
									<div class="usage-bar">
										<div class="usage-fill" style="width: {getUsagePercent(device)}%"></div>
									</div>
								</div>
							{/each}
						</div>
					{/if}
				</div>
			</div>

		{:else if currentView === 'devices'}
			<!-- Devices View -->
			<div class="devices-view">
				<div class="view-header">
					<h1><HardDrive size={28} /> USB Devices</h1>
					<p>Manage and monitor your connected USB devices</p>
				</div>

				<div class="devices-content">
					<!-- Device List -->
					<div class="device-list-panel">
						<h3>Connected Devices ({devices.length})</h3>
						<div class="device-list">
							{#if devices.length === 0}
								<div class="empty-state-small">
									<Usb size={32} />
									<p>No devices connected</p>
								</div>
							{:else}
								{#each devices as device}
									<button
										class="device-list-item"
										class:selected={selectedDevice?.device_path === device.device_path}
										onclick={() => selectDevice(device)}
									>
										<div class="device-icon" style="--health-color: {getHealthColor(device.health_status)}">
											<HardDrive size={20} />
										</div>
										<div class="device-info">
											<span class="name">{device.product || 'USB Drive'}</span>
											<span class="path">{device.device_path}</span>
											<div class="meta">
												<span class="fs">{device.file_system}</span>
												<span class="size">{formatBytes(device.capacity_bytes)}</span>
											</div>
										</div>
										<div class="device-health" style="--health-color: {getHealthColor(device.health_status)}">
											{#if device.health_status === 'Excellent' || device.health_status === 'Good'}
												<CheckCircle size={16} />
											{:else if device.health_status === 'Warning'}
												<AlertTriangle size={16} />
											{:else}
												<Shield size={16} />
											{/if}
										</div>
										<ChevronRight size={16} class="chevron" />
									</button>
								{/each}
							{/if}
						</div>
					</div>

					<!-- Device Details -->
					<div class="device-details-panel">
						{#if selectedDevice}
							<div class="details-header">
								<h3>{selectedDevice.product || 'USB Drive'}</h3>
								<span class="health-badge-lg" style="--health-color: {getHealthColor(selectedDevice.health_status)}">
									{selectedDevice.health_status}
								</span>
							</div>

							<div class="details-sections">
								<div class="detail-section">
									<h4>Storage Information</h4>
									<div class="detail-grid">
										<div class="detail-item">
											<span class="label">Device Path</span>
											<span class="value">{selectedDevice.device_path}</span>
										</div>
										<div class="detail-item">
											<span class="label">File System</span>
											<span class="value">{selectedDevice.file_system}</span>
										</div>
										<div class="detail-item">
											<span class="label">Total Capacity</span>
											<span class="value">{formatBytes(selectedDevice.capacity_bytes)}</span>
										</div>
										<div class="detail-item">
											<span class="label">Used Space</span>
											<span class="value">{formatBytes(selectedDevice.used_bytes)}</span>
										</div>
										<div class="detail-item">
											<span class="label">Free Space</span>
											<span class="value">{formatBytes(selectedDevice.free_bytes)}</span>
										</div>
										<div class="detail-item">
											<span class="label">Manufacturer</span>
											<span class="value">{selectedDevice.manufacturer || 'Unknown'}</span>
										</div>
									</div>
									<div class="usage-bar-large">
										<div class="usage-fill" style="width: {getUsagePercent(selectedDevice)}%"></div>
										<span class="usage-text">{getUsagePercent(selectedDevice).toFixed(1)}% used</span>
									</div>
								</div>

								<div class="detail-section">
									<h4>Quick Actions</h4>
									<div class="action-grid">
										<button class="action-btn" onclick={() => checkHealth(selectedDevice!)} disabled={isCheckingHealth}>
											{#if isCheckingHealth}<Loader2 size={16} class="spin" />{:else}<Shield size={16} />{/if}
											Check Health
										</button>
										<button class="action-btn" onclick={() => scanFiles(selectedDevice!)} disabled={isScanning}>
											{#if isScanning}<Loader2 size={16} class="spin" />{:else}<FolderSearch size={16} />{/if}
											Scan Files
										</button>
										<button class="action-btn warning" onclick={() => repairDevice(selectedDevice!)}>
											<Wrench size={16} />
											Quick Repair
										</button>
										<button class="action-btn danger" onclick={() => ejectDevice(selectedDevice!)}>
											<Power size={16} />
											Safe Eject
										</button>
									</div>
								</div>
							</div>
						{:else}
							<div class="no-selection">
								<HardDrive size={48} />
								<p>Select a device to view details</p>
							</div>
						{/if}
					</div>
				</div>
			</div>

		{:else if currentView === 'statistics'}
			<!-- Statistics View -->
			<div class="statistics-view">
				<div class="view-header">
					<h1><BarChart3 size={28} /> Statistics & Analytics</h1>
					<p>Detailed statistics and file inventory for your USB devices</p>
				</div>

				<div class="stats-content">
					<!-- Device Selector -->
					<div class="stats-sidebar">
						<h3>Select Device</h3>
						<div class="device-selector">
							{#each devices as device}
								<button
									class="device-option"
									class:selected={selectedDevice?.device_path === device.device_path}
									onclick={() => selectDevice(device)}
								>
									<HardDrive size={16} />
									<span>{device.product || device.device_path}</span>
								</button>
							{/each}
						</div>

						{#if selectedDevice}
							<button
								class="scan-btn"
								onclick={() => scanFiles(selectedDevice!)}
								disabled={isScanning}
							>
								{#if isScanning}<Loader2 size={18} class="spin" />{:else}<FolderSearch size={18} />{/if}
								{isScanning ? 'Scanning...' : 'Scan Device'}
							</button>
						{/if}

						{#if deviceStats && deviceStats.device_path === selectedDevice?.device_path}
							<div class="scan-results">
								<div class="scan-stat">
									<FileText size={16} />
									<div>
										<span class="scan-value">{deviceStats.total_files.toLocaleString()}</span>
										<span class="scan-label">Total Files</span>
									</div>
								</div>
								<div class="scan-stat">
									<Folder size={16} />
									<div>
										<span class="scan-value">{deviceStats.total_dirs.toLocaleString()}</span>
										<span class="scan-label">Directories</span>
									</div>
								</div>
								<div class="scan-stat">
									<Database size={16} />
									<div>
										<span class="scan-value">{formatBytes(deviceStats.total_size)}</span>
										<span class="scan-label">Total Size</span>
									</div>
								</div>
								{#if deviceStats.largest_file}
									<div class="scan-stat largest">
										<Zap size={16} />
										<div>
											<span class="scan-label">Largest File</span>
											<span class="file-name">{deviceStats.largest_file.split(/[/\\]/).pop()}</span>
											<span class="file-size">{formatBytes(deviceStats.largest_file_size)}</span>
										</div>
									</div>
								{/if}
								<div class="scan-stat">
									<Clock size={16} />
									<div>
										<span class="scan-label">Last Scan</span>
										<span class="scan-value-sm">{new Date(deviceStats.last_scan).toLocaleString()}</span>
									</div>
								</div>
							</div>
						{/if}
					</div>

					<!-- File Type Chart -->
					<div class="stats-main">
						{#if deviceStats && deviceStats.device_path === selectedDevice?.device_path && sortedFileTypes.length > 0}
							<div class="file-type-chart">
								<h3>File Type Distribution</h3>
								<div class="chart-container">
									<div class="donut-chart">
										{#each sortedFileTypes.slice(0, 10) as [type, count], i}
											{@const percent = (count / totalFileTypeCount) * 100}
											<div
												class="chart-segment"
												style="--color: {getFileTypeColor(i)}; --percent: {percent}%"
												title="{type || 'No Extension'}: {count} files ({percent.toFixed(1)}%)"
											></div>
										{/each}
									</div>
									<div class="chart-legend">
										{#each sortedFileTypes.slice(0, 10) as [type, count], i}
											<div class="legend-item">
												<span class="legend-color" style="background: {getFileTypeColor(i)}"></span>
												<span class="legend-type">{type || 'No Ext'}</span>
												<span class="legend-count">{count.toLocaleString()}</span>
											</div>
										{/each}
									</div>
								</div>
							</div>

							<div class="file-type-table">
								<h3>All File Types</h3>
								<div class="table-container">
									<table>
										<thead>
											<tr>
												<th>File Type</th>
												<th>Count</th>
												<th>Percentage</th>
											</tr>
										</thead>
										<tbody>
											{#each sortedFileTypes as [type, count], i}
												<tr>
													<td>
														<span class="type-badge" style="background: {getFileTypeColor(i)}">{type || 'No Extension'}</span>
													</td>
													<td>{count.toLocaleString()}</td>
													<td>{((count / totalFileTypeCount) * 100).toFixed(1)}%</td>
												</tr>
											{/each}
										</tbody>
									</table>
								</div>
							</div>
						{:else if isScanning}
							<div class="loading-state">
								<Loader2 size={48} class="spin" />
								<p>Scanning device files...</p>
							</div>
						{:else}
							<div class="empty-state">
								<BarChart3 size={48} />
								<p>No statistics available</p>
								<span>Select a device and scan to view file statistics</span>
							</div>
						{/if}
					</div>
				</div>
			</div>

		{:else if currentView === 'repair'}
			<!-- Repair View -->
			<div class="repair-view">
				<div class="view-header">
					<h1><Wrench size={28} /> Device Repair</h1>
					<p>Repair and maintain your USB devices</p>
				</div>

				<div class="repair-content">
					<!-- Repair Options -->
					<div class="repair-panel">
						<h3>Select Device</h3>
						<div class="device-selector">
							{#each devices as device}
								<button
									class="device-option"
									class:selected={selectedDevice?.device_path === device.device_path}
									onclick={() => selectDevice(device)}
								>
									<HardDrive size={16} />
									<span>{device.product || device.device_path}</span>
									<span class="device-health-dot" style="background: {getHealthColor(device.health_status)}"></span>
								</button>
							{/each}
						</div>

						{#if selectedDevice}
							<div class="repair-options">
								<div class="repair-option">
									<h4><Wrench size={18} /> Quick Repair</h4>
									<p>Runs comprehensive repair operations including disk check, file system repair, and optimization.</p>
									<button
										class="repair-btn primary"
										onclick={() => repairDevice(selectedDevice!)}
										disabled={isRepairing}
									>
										{#if isRepairing}<Loader2 size={18} class="spin" />{:else}<Wrench size={18} />{/if}
										{isRepairing ? 'Repairing...' : 'Repair Device'}
									</button>
								</div>

								<div class="repair-option">
									<h4><Database size={18} /> Disk Check (chkdsk)</h4>
									<p>Check disk for errors and optionally fix them.</p>
									<label class="checkbox-option">
										<input type="checkbox" bind:checked={fixErrors} />
										<span>Fix errors automatically</span>
									</label>
									<button
										class="repair-btn secondary"
										onclick={() => runChkdsk(selectedDevice!)}
										disabled={isRunningChkdsk}
									>
										{#if isRunningChkdsk}<Loader2 size={18} class="spin" />{:else}<Database size={18} />{/if}
										{isRunningChkdsk ? 'Running...' : 'Run chkdsk'}
									</button>
								</div>
							</div>
						{:else}
							<div class="no-device-selected">
								<AlertTriangle size={24} />
								<p>Select a device to begin repair</p>
							</div>
						{/if}
					</div>

					<!-- Results Panel -->
					<div class="results-panel">
						{#if repairResult}
							<div class="result-card" class:success={repairResult.success} class:error={!repairResult.success}>
								<div class="result-header">
									<h4>Repair Results</h4>
									<span class="result-badge">{repairResult.success ? 'Success' : 'Failed'}</span>
								</div>
								<p class="result-message">{repairResult.message}</p>
								{#if repairResult.details.length > 0}
									<div class="result-details">
										<pre>{repairResult.details.join('\n')}</pre>
									</div>
								{/if}
							</div>
						{/if}

						{#if chkdskResult}
							<div class="result-card" class:success={chkdskResult.success} class:error={!chkdskResult.success}>
								<div class="result-header">
									<h4>chkdsk Results</h4>
									<span class="result-badge">{chkdskResult.success ? 'Success' : 'Failed'}</span>
								</div>
								<p class="result-message">{chkdskResult.message}</p>
								{#if chkdskResult.details.length > 0}
									<div class="result-details">
										<pre>{chkdskResult.details.join('\n')}</pre>
									</div>
								{/if}
							</div>
						{/if}

						{#if !repairResult && !chkdskResult}
							<div class="no-results">
								<Info size={48} />
								<p>No operations performed yet</p>
								<span>Select a device and run a repair operation to see results here</span>
							</div>
						{/if}
					</div>
				</div>
			</div>

		{:else if currentView === 'settings'}
			<!-- Settings View -->
			<div class="settings-view">
				<div class="view-header">
					<h1><Settings size={28} /> Settings</h1>
					<p>Configure application preferences</p>
				</div>

				<div class="settings-content">
					<div class="settings-card">
						<h3>General Settings</h3>
						<div class="settings-list">
							<label class="setting-item">
								<div class="setting-info">
									<span class="setting-name">Auto-refresh devices</span>
									<span class="setting-desc">Automatically scan for new devices</span>
								</div>
								<input type="checkbox" bind:checked={autoRefresh} />
							</label>
							<div class="setting-item">
								<div class="setting-info">
									<span class="setting-name">Refresh interval</span>
									<span class="setting-desc">How often to check for device changes</span>
								</div>
								<div class="input-with-suffix">
									<input type="number" bind:value={refreshRate} min="1" max="60" />
									<span>seconds</span>
								</div>
							</div>
							<label class="setting-item">
								<div class="setting-info">
									<span class="setting-name">Enable notifications</span>
									<span class="setting-desc">Show alerts for device events</span>
								</div>
								<input type="checkbox" bind:checked={showNotifications} />
							</label>
						</div>
					</div>

					<div class="settings-card">
						<h3>About</h3>
						<div class="about-info">
							<div class="about-item">
								<span class="about-label">Version</span>
								<span class="about-value">1.0.0</span>
							</div>
							<div class="about-item">
								<span class="about-label">Build</span>
								<span class="about-value">Enterprise Edition</span>
							</div>
							<div class="about-item">
								<span class="about-label">Framework</span>
								<span class="about-value">Tauri + SvelteKit</span>
							</div>
						</div>
						<p class="about-desc">
							GHOST-USB-REPAIR - Enterprise-grade USB device management and repair tool integrated with VERTEX.
						</p>
					</div>
				</div>
			</div>
		{/if}
	</main>

	<!-- Footer -->
	<footer class="app-footer">
		<div class="footer-left">
			<span class="status-dot" class:online={devices.length > 0}></span>
			<span>{devices.length > 0 ? `${devices.length} device(s) connected` : 'No devices'}</span>
		</div>
		<div class="footer-center">
			<span class="ghost-mini">👻</span>
			<span>GHOST USB REPAIR v1.0</span>
		</div>
		<div class="footer-right">
			{#if isRepairing || isRunningChkdsk}
				<Loader2 size={14} class="spin" />
				<span class="text-orange">Operation in progress...</span>
			{/if}
		</div>
	</footer>
</div>

<style>
	.usb-app {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: linear-gradient(180deg, #0a0a0f 0%, #12121a 100%);
		color: #e0e0e0;
	}

	/* Header */
	.app-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1.5rem;
		background: rgba(18, 18, 26, 0.95);
		border-bottom: 1px solid rgba(255, 170, 0, 0.2);
	}

	.logo {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.ghost-icon {
		font-size: 1.75rem;
		filter: drop-shadow(0 0 8px #ffaa00);
		animation: ghost-float 2s ease-in-out infinite;
	}

	@keyframes ghost-float {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-5px); }
	}

	.logo-text { font-size: 1.5rem; font-weight: 700; letter-spacing: 0.1em; }
	.text-orange { color: #ffaa00; text-shadow: 0 0 10px rgba(255, 170, 0, 0.5); }
	.text-cyan { color: #00ffff; text-shadow: 0 0 10px rgba(0, 255, 255, 0.5); }

	.header-nav { display: flex; gap: 0.5rem; }

	.nav-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 6px;
		color: #888;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s;
	}

	.nav-btn:hover { color: #ffaa00; background: rgba(255, 170, 0, 0.08); }
	.nav-btn.active { color: #ffaa00; border-color: #ffaa00; background: rgba(255, 170, 0, 0.1); }
	.nav-btn.featured:hover, .nav-btn.featured.active { color: #00ffff; border-color: #00ffff; background: rgba(0, 255, 255, 0.1); }

	.btn-refresh {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(255, 170, 0, 0.15);
		border: 1px solid rgba(255, 170, 0, 0.3);
		border-radius: 6px;
		color: #ffaa00;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-refresh:hover:not(:disabled) { background: rgba(255, 170, 0, 0.25); }
	.btn-refresh:disabled { opacity: 0.5; cursor: not-allowed; }

	/* Main */
	.app-main { flex: 1; overflow-y: auto; padding: 1.5rem; }

	/* View Header */
	.view-header { margin-bottom: 1.5rem; }
	.view-header h1 { display: flex; align-items: center; gap: 0.75rem; font-size: 1.75rem; color: #ffaa00; margin: 0 0 0.5rem 0; }
	.view-header p { color: #888; font-size: 0.875rem; margin: 0; }

	/* Stats Grid */
	.stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 1rem; margin-bottom: 1.5rem; }

	.stat-card {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem;
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
	}

	.stat-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		border-radius: 10px;
	}

	.stat-icon.blue { background: rgba(0, 136, 255, 0.15); color: #0088ff; }
	.stat-icon.green { background: rgba(0, 255, 136, 0.15); color: #00ff88; }
	.stat-icon.orange { background: rgba(255, 170, 0, 0.15); color: #ffaa00; }
	.stat-icon.purple { background: rgba(139, 0, 255, 0.15); color: #8b00ff; }

	.stat-content { display: flex; flex-direction: column; }
	.stat-value { font-size: 1.5rem; font-weight: 700; color: #fff; }
	.stat-label { font-size: 0.75rem; color: #888; }

	/* System Info */
	.system-info-card {
		padding: 1.25rem;
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 12px;
		margin-bottom: 1.5rem;
	}

	.system-info-card h2 { display: flex; align-items: center; gap: 0.5rem; font-size: 1rem; color: #00ffff; margin: 0 0 1rem 0; }
	.system-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 1rem; }
	.system-item { display: flex; align-items: center; gap: 0.75rem; }
	.system-item :global(svg) { color: #00ffff; }
	.system-label { display: block; font-size: 0.75rem; color: #888; }
	.system-value { display: block; font-size: 1.125rem; font-weight: 600; color: #fff; }

	/* Dashboard Devices */
	.dashboard-devices { margin-top: 1.5rem; }
	.dashboard-devices h2 { display: flex; align-items: center; gap: 0.5rem; font-size: 1.125rem; color: #ffaa00; margin: 0 0 1rem 0; }
	.device-cards-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 1rem; }

	.device-card-mini {
		padding: 1rem;
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 10px;
		position: relative;
		overflow: hidden;
	}

	.device-card-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.5rem; }
	.device-card-header :global(svg) { color: var(--health-color); }
	.device-name { flex: 1; font-weight: 500; color: #fff; }
	.health-badge { font-size: 0.625rem; padding: 2px 6px; background: color-mix(in srgb, var(--health-color) 15%, transparent); color: var(--health-color); border-radius: 4px; }
	.device-card-body .device-path { font-size: 0.75rem; color: #888; margin-bottom: 0.25rem; }
	.device-specs { display: flex; gap: 0.5rem; font-size: 0.625rem; color: #666; }
	.device-specs span { padding: 2px 6px; background: rgba(255, 255, 255, 0.05); border-radius: 4px; }

	.usage-bar { position: absolute; bottom: 0; left: 0; right: 0; height: 3px; background: rgba(255, 255, 255, 0.05); }
	.usage-fill { height: 100%; background: linear-gradient(90deg, #ffaa00, #ff6400); }

	/* Devices View */
	.devices-content { display: grid; grid-template-columns: 400px 1fr; gap: 1.5rem; height: calc(100vh - 240px); }

	.device-list-panel, .device-details-panel {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		overflow: hidden;
	}

	.device-list-panel h3, .device-details-panel h3 { font-size: 0.875rem; color: #ffaa00; padding: 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.1); margin: 0; }

	.device-list { padding: 0.5rem; overflow-y: auto; }

	.device-list-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.75rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 8px;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
	}

	.device-list-item:hover { background: rgba(255, 170, 0, 0.05); border-color: rgba(255, 170, 0, 0.1); }
	.device-list-item.selected { background: rgba(255, 170, 0, 0.1); border-color: rgba(255, 170, 0, 0.3); }

	.device-icon { display: flex; align-items: center; justify-content: center; width: 40px; height: 40px; background: color-mix(in srgb, var(--health-color) 15%, transparent); border-radius: 8px; color: var(--health-color); }

	.device-info { flex: 1; min-width: 0; }
	.device-info .name { display: block; font-size: 0.875rem; font-weight: 500; color: #fff; }
	.device-info .path { display: block; font-size: 0.75rem; color: #888; }
	.device-info .meta { display: flex; gap: 0.5rem; margin-top: 0.25rem; }
	.device-info .fs, .device-info .size { font-size: 0.625rem; padding: 2px 6px; background: rgba(255, 255, 255, 0.05); border-radius: 4px; color: #888; }

	.device-health { color: var(--health-color); }
	.device-list-item :global(.chevron) { color: #666; }

	.details-header { display: flex; justify-content: space-between; align-items: center; padding: 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.1); }
	.details-header h3 { margin: 0; font-size: 1.125rem; color: #fff; }
	.health-badge-lg { padding: 4px 12px; font-size: 0.75rem; font-weight: 500; background: color-mix(in srgb, var(--health-color) 15%, transparent); color: var(--health-color); border-radius: 6px; }

	.details-sections { padding: 1rem; }
	.detail-section { padding: 1rem; background: rgba(255, 255, 255, 0.02); border-radius: 8px; margin-bottom: 1rem; }
	.detail-section h4 { font-size: 0.875rem; font-weight: 600; color: #ffaa00; margin: 0 0 0.75rem 0; }
	.detail-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.75rem; }
	.detail-item .label { display: block; font-size: 0.75rem; color: #888; }
	.detail-item .value { display: block; font-size: 0.875rem; color: #fff; }

	.usage-bar-large { margin-top: 1rem; height: 8px; background: rgba(255, 255, 255, 0.05); border-radius: 4px; position: relative; overflow: hidden; }
	.usage-bar-large .usage-fill { height: 100%; background: linear-gradient(90deg, #ffaa00, #ff6400); }
	.usage-text { position: absolute; right: 8px; top: 50%; transform: translateY(-50%); font-size: 0.625rem; color: #fff; }

	.action-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.5rem; }

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 0.5rem;
		background: rgba(255, 170, 0, 0.15);
		border: 1px solid rgba(255, 170, 0, 0.3);
		border-radius: 6px;
		color: #ffaa00;
		font-size: 0.75rem;
		cursor: pointer;
		transition: all 0.2s;
	}

	.action-btn:hover:not(:disabled) { background: rgba(255, 170, 0, 0.25); }
	.action-btn.warning { background: rgba(255, 159, 67, 0.15); border-color: rgba(255, 159, 67, 0.3); color: #ff9f43; }
	.action-btn.danger { background: rgba(255, 51, 102, 0.15); border-color: rgba(255, 51, 102, 0.3); color: #ff3366; }
	.action-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.no-selection, .empty-state, .loading-state { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; color: #888; gap: 0.5rem; }
	.empty-state span, .loading-state span { font-size: 0.875rem; color: #666; }

	/* Statistics View */
	.stats-content { display: grid; grid-template-columns: 280px 1fr; gap: 1.5rem; height: calc(100vh - 240px); }

	.stats-sidebar {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1rem;
		overflow-y: auto;
	}

	.stats-sidebar h3 { font-size: 0.875rem; color: #ffaa00; margin: 0 0 1rem 0; }

	.device-selector { display: flex; flex-direction: column; gap: 0.5rem; margin-bottom: 1rem; }

	.device-option {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: #888;
		font-size: 0.8125rem;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
	}

	.device-option:hover { background: rgba(255, 170, 0, 0.05); color: #fff; }
	.device-option.selected { background: rgba(255, 170, 0, 0.1); border-color: rgba(255, 170, 0, 0.3); color: #ffaa00; }
	.device-option span { flex: 1; }
	.device-health-dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }

	.scan-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.75rem;
		background: rgba(0, 255, 255, 0.15);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 8px;
		color: #00ffff;
		font-size: 0.875rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s;
		margin-bottom: 1rem;
	}

	.scan-btn:hover:not(:disabled) { background: rgba(0, 255, 255, 0.25); }
	.scan-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.scan-results { display: flex; flex-direction: column; gap: 0.75rem; }
	.scan-stat { display: flex; align-items: flex-start; gap: 0.75rem; padding: 0.75rem; background: rgba(255, 255, 255, 0.02); border-radius: 6px; }
	.scan-stat :global(svg) { color: #00ffff; flex-shrink: 0; margin-top: 2px; }
	.scan-value { display: block; font-size: 1.25rem; font-weight: 600; color: #00ffff; }
	.scan-value-sm { display: block; font-size: 0.75rem; color: #888; }
	.scan-label { display: block; font-size: 0.75rem; color: #888; }
	.scan-stat.largest .file-name { display: block; font-size: 0.8125rem; color: #fff; margin-top: 0.25rem; word-break: break-all; }
	.scan-stat.largest .file-size { font-size: 0.75rem; color: #888; }

	.stats-main {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1.5rem;
		overflow-y: auto;
	}

	.file-type-chart h3, .file-type-table h3 { font-size: 1rem; color: #00ffff; margin: 0 0 1rem 0; }

	.chart-container { display: flex; gap: 2rem; align-items: flex-start; margin-bottom: 2rem; }

	.donut-chart {
		width: 200px;
		height: 200px;
		border-radius: 50%;
		background: conic-gradient(
			from 0deg,
			#00ffff 0deg 36deg,
			#00ff88 36deg 72deg,
			#ff00ff 72deg 108deg,
			#ff6600 108deg 144deg,
			#8b00ff 144deg 180deg,
			#ff0080 180deg 216deg,
			#0088ff 216deg 252deg,
			#ffff00 252deg 288deg,
			#ff6600 288deg 324deg,
			#00ff88 324deg 360deg
		);
		position: relative;
		flex-shrink: 0;
	}

	.donut-chart::before {
		content: '';
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		width: 60%;
		height: 60%;
		border-radius: 50%;
		background: #0a0a0f;
	}

	.chart-legend { display: flex; flex-direction: column; gap: 0.5rem; }
	.legend-item { display: flex; align-items: center; gap: 0.5rem; font-size: 0.8125rem; }
	.legend-color { width: 12px; height: 12px; border-radius: 3px; flex-shrink: 0; }
	.legend-type { flex: 1; color: #fff; }
	.legend-count { color: #888; }

	.file-type-table { margin-top: 1.5rem; }
	.table-container { max-height: 300px; overflow-y: auto; }
	.file-type-table table { width: 100%; border-collapse: collapse; }
	.file-type-table th { text-align: left; padding: 0.75rem; font-size: 0.75rem; color: #00ffff; border-bottom: 1px solid rgba(0, 255, 255, 0.2); }
	.file-type-table td { padding: 0.5rem 0.75rem; font-size: 0.8125rem; color: #888; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.type-badge { display: inline-block; padding: 2px 8px; border-radius: 4px; font-size: 0.75rem; color: #fff; }

	/* Repair View */
	.repair-content { display: grid; grid-template-columns: 400px 1fr; gap: 1.5rem; }

	.repair-panel, .results-panel {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1.5rem;
	}

	.repair-panel h3 { font-size: 1rem; color: #ffaa00; margin: 0 0 1rem 0; }

	.repair-options { margin-top: 1.5rem; display: flex; flex-direction: column; gap: 1.5rem; }
	.repair-option { padding: 1rem; background: rgba(255, 255, 255, 0.02); border-radius: 8px; }
	.repair-option h4 { display: flex; align-items: center; gap: 0.5rem; font-size: 0.875rem; color: #00ffff; margin: 0 0 0.5rem 0; }
	.repair-option p { font-size: 0.8125rem; color: #888; margin: 0 0 1rem 0; }

	.checkbox-option { display: flex; align-items: center; gap: 0.5rem; font-size: 0.8125rem; color: #888; margin-bottom: 1rem; cursor: pointer; }
	.checkbox-option input { accent-color: #00ffff; }

	.repair-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.75rem;
		border-radius: 8px;
		font-size: 0.875rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s;
	}

	.repair-btn.primary { background: rgba(255, 170, 0, 0.15); border: 1px solid rgba(255, 170, 0, 0.3); color: #ffaa00; }
	.repair-btn.primary:hover:not(:disabled) { background: rgba(255, 170, 0, 0.25); }
	.repair-btn.secondary { background: rgba(0, 255, 255, 0.15); border: 1px solid rgba(0, 255, 255, 0.3); color: #00ffff; }
	.repair-btn.secondary:hover:not(:disabled) { background: rgba(0, 255, 255, 0.25); }
	.repair-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.no-device-selected { display: flex; flex-direction: column; align-items: center; gap: 0.5rem; padding: 2rem; color: #888; }

	.result-card { padding: 1rem; border-radius: 8px; margin-bottom: 1rem; }
	.result-card.success { background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.2); }
	.result-card.error { background: rgba(255, 51, 102, 0.1); border: 1px solid rgba(255, 51, 102, 0.2); }
	.result-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
	.result-header h4 { margin: 0; font-size: 0.875rem; }
	.result-card.success h4 { color: #00ff88; }
	.result-card.error h4 { color: #ff3366; }
	.result-badge { padding: 2px 8px; border-radius: 4px; font-size: 0.75rem; font-weight: 500; }
	.result-card.success .result-badge { background: rgba(0, 255, 136, 0.2); color: #00ff88; }
	.result-card.error .result-badge { background: rgba(255, 51, 102, 0.2); color: #ff3366; }
	.result-message { font-size: 0.875rem; color: #888; margin: 0 0 0.75rem 0; }
	.result-details { padding: 0.75rem; background: rgba(0, 0, 0, 0.2); border-radius: 6px; max-height: 200px; overflow-y: auto; }
	.result-details pre { font-size: 0.75rem; color: #888; margin: 0; white-space: pre-wrap; font-family: monospace; }

	.no-results { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 300px; color: #888; gap: 0.5rem; }
	.no-results span { font-size: 0.875rem; color: #666; }

	/* Settings View */
	.settings-content { max-width: 600px; }

	.settings-card {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1.5rem;
		margin-bottom: 1rem;
	}

	.settings-card h3 { font-size: 1rem; color: #ffaa00; margin: 0 0 1rem 0; }

	.settings-list { display: flex; flex-direction: column; gap: 1rem; }

	.setting-item {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
		cursor: pointer;
	}

	.setting-info { flex: 1; }
	.setting-name { display: block; font-size: 0.875rem; color: #fff; }
	.setting-desc { display: block; font-size: 0.75rem; color: #888; }

	.setting-item input[type="checkbox"] { width: 18px; height: 18px; accent-color: #ffaa00; }

	.input-with-suffix { display: flex; align-items: center; gap: 0.5rem; }
	.input-with-suffix input { width: 60px; padding: 0.375rem 0.5rem; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 4px; color: #fff; font-size: 0.875rem; }
	.input-with-suffix span { font-size: 0.75rem; color: #888; }

	.about-info { display: flex; flex-direction: column; gap: 0.5rem; margin-bottom: 1rem; }
	.about-item { display: flex; justify-content: space-between; padding: 0.5rem 0; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
	.about-label { color: #888; font-size: 0.875rem; }
	.about-value { color: #fff; font-size: 0.875rem; }
	.about-desc { font-size: 0.8125rem; color: #666; }

	/* Footer */
	.app-footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1.5rem;
		background: rgba(18, 18, 26, 0.95);
		border-top: 1px solid rgba(255, 170, 0, 0.1);
		font-size: 0.75rem;
		color: #888;
	}

	.footer-left, .footer-center, .footer-right { display: flex; align-items: center; gap: 0.5rem; }

	.status-dot { width: 8px; height: 8px; border-radius: 50%; background: #666; }
	.status-dot.online { background: #00ff88; box-shadow: 0 0 8px #00ff88; }

	.ghost-mini { filter: drop-shadow(0 0 4px #ffaa00); }

	/* Utilities */
	:global(.spin) { animation: spin 1s linear infinite; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }

	.empty-state-small { padding: 2rem; text-align: center; color: #888; }
	.empty-state-small p { margin-top: 0.5rem; }

	/* Responsive */
	@media (max-width: 1200px) {
		.stats-grid { grid-template-columns: repeat(2, 1fr); }
		.devices-content, .stats-content, .repair-content { grid-template-columns: 1fr; }
	}

	@media (max-width: 768px) {
		.header-nav { display: none; }
		.stats-grid { grid-template-columns: 1fr; }
		.system-grid { grid-template-columns: 1fr; }
	}
</style>
