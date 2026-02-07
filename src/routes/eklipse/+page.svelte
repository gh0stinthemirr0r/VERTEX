<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { fade, fly, scale } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import { invoke } from '@tauri-apps/api/core';
	import {
		Radio, Activity, Cpu, HardDrive, Network, Shield, Gauge, AlertTriangle,
		CheckCircle, Clock, RefreshCw, Play, Pause, Settings, ChevronDown,
		Terminal, BarChart3, Layers, Zap, Wifi, WifiOff, Server, Users,
		TrendingUp, TrendingDown, Minus, AlertCircle, Info, X, MonitorSpeaker,
		LayoutGrid, Columns, Rows, Square, Maximize2, Download, Star
	} from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import { pagenState } from '$lib/state/pagen.svelte';

	// Components
	import MonitorLayout from './components/MonitorLayout.svelte';
	import HealthDashboard from './components/HealthDashboard.svelte';
	import TimeSeriesPanel from './components/TimeSeriesPanel.svelte';
	import LiveConsole from './components/LiveConsole.svelte';
	import LogStream from './components/LogStream.svelte';
	import AlertTimeline from './components/AlertTimeline.svelte';
	import AlertBanner from './components/AlertBanner.svelte';
	import EklipseExportModal from './components/EklipseExportModal.svelte';

	// Types
	import type { ResourceMetrics, SystemInfo, HaState, LogEntry, Alert, ConsoleOutput, TimeSeriesData } from './types/monitor-types';

	// ═══════════════════════════════════════════════════════════════════════════
	// State
	// ═══════════════════════════════════════════════════════════════════════════

	let pageReady = $state(false);
	let selectedScenario = $state('all-systems');
	let isMonitoring = $state(false);
	let showConnectionSelector = $state(false);
	let showExportModal = $state(false);
	let layout = $state<'quad' | 'horizontal' | 'vertical' | 'focus'>('quad');

	// Connection state
	let connections = $state<any[]>([]);
	let selectedConnection = $state<any>(null);
	let connectionStatus = $state<'disconnected' | 'connecting' | 'connected' | 'error'>('disconnected');

	// Telemetry state
	let systemInfo = $state<SystemInfo | null>(null);
	let resourceMetrics = $state<ResourceMetrics>({
		cpuManagement: 0,
		cpuDataplane: 0,
		memoryManagement: 0,
		memoryDataplane: 0,
		packetBufferUsage: 0,
		sessionUtilization: 0,
		activeSessions: 0,
		maxSessions: 0,
		throughputIn: 0,
		throughputOut: 0,
		timestamp: new Date()
	});
	let haState = $state<HaState | null>(null);
	let alerts = $state<Alert[]>([]);
	let logEntries = $state<LogEntry[]>([]);
	let consoleOutputs = $state<ConsoleOutput[]>([]);
	let metricHistory = $state<Record<string, number[]>>({});

	// Active alert banner
	let activeBannerAlert = $state<Alert | null>(null);

	// Polling state
	let pollingInterval: ReturnType<typeof setInterval> | null = null;
	let lastPollTime = $state<Date | null>(null);
	let pollCountdown = $state(30);

	// Time series data
	let chartSeries = $state<TimeSeriesData[]>([
		{ id: 'cpu_dp', label: 'CPU Dataplane', color: '#00ff88', data: [], enabled: true, threshold: { warning: 70, critical: 85 } },
		{ id: 'cpu_mgmt', label: 'CPU Management', color: '#00c8ff', data: [], enabled: true, threshold: { warning: 60, critical: 80 } },
		{ id: 'memory', label: 'Memory', color: '#bf7fff', data: [], enabled: true, threshold: { warning: 70, critical: 85 } },
		{ id: 'sessions', label: 'Sessions %', color: '#ffaa00', data: [], enabled: true, threshold: { warning: 70, critical: 85 } },
		{ id: 'buffer', label: 'Packet Buffer', color: '#ff3366', data: [], enabled: false, threshold: { warning: 50, critical: 75 } },
	]);

	// Scenarios
	const scenarios = [
		{ id: 'all-systems', label: 'All Systems', icon: Layers },
		{ id: 'packet-buffer', label: 'Packet Buffer Protection', icon: Shield },
		{ id: 'session-exhaustion', label: 'Session Exhaustion', icon: Users },
		{ id: 'ha-failover', label: 'HA Failover Watch', icon: Server },
		{ id: 'cpu-memory', label: 'CPU/Memory Stress', icon: Cpu },
		{ id: 'threat-investigation', label: 'Threat Investigation', icon: AlertTriangle },
		{ id: 'interface-health', label: 'Interface Health', icon: Network },
		{ id: 'counter-deep-dive', label: 'Counter Deep Dive', icon: BarChart3 }
	];

	// Layout options
	const layouts = [
		{ id: 'quad', label: 'Quad', icon: LayoutGrid },
		{ id: 'horizontal', label: 'Horizontal', icon: Columns },
		{ id: 'vertical', label: 'Vertical', icon: Rows },
		{ id: 'focus', label: 'Focus', icon: Square },
	];

	// ═══════════════════════════════════════════════════════════════════════════
	// Lifecycle
	// ═══════════════════════════════════════════════════════════════════════════

	onMount(async () => {
		console.log('[EKLIPSE] onMount starting...');
		setTimeout(() => pageReady = true, 100);
		// Initialize PA-GEN state to get fleet and focused device
		console.log('[EKLIPSE] Calling pagenState.initialize()...');
		await pagenState.initialize();
		console.log('[EKLIPSE] pagenState.initialize() complete, calling loadConnections()...');
		await loadConnections();
		console.log('[EKLIPSE] loadConnections() complete, connections:', connections.length);
	});

	onDestroy(() => {
		stopMonitoring();
	});

	// ═══════════════════════════════════════════════════════════════════════════
	// Connection Management
	// ═══════════════════════════════════════════════════════════════════════════

	// Track if we have a focused device
	let hasFocusedDevice = $state(false);
	let focusedDeviceName = $state('');

	// Loading state for connections
	let isLoadingConnections = $state(false);

	async function loadConnections() {
		console.log('[EKLIPSE] loadConnections() called');
		isLoadingConnections = true;
		try {
			// Load PA-GEN connections
			console.log('[EKLIPSE] Fetching PA-GEN connections...');
			const result = await invoke<any[]>('pagen_list_connections');
			console.log('[EKLIPSE] PA-GEN returned:', result?.length ?? 0, 'connections');

			const pagenConnections = (result || []).map(c => ({
				...c,
				source: 'pagen'
			}));

			// Also try to load Panorama-managed firewalls as additional targets
			let managedFirewalls: any[] = [];
			try {
				const firewalls = await invoke<any[]>('get_managed_firewalls', { forceRefresh: false });
				managedFirewalls = (firewalls || []).map((fw: any) => ({
					id: `panorama-${fw.serial}`,
					name: fw.hostname,
					hostname: fw.ip_address || fw.hostname,
					device_type: 'firewall',
					device_model: fw.model,
					device_version: fw.sw_version,
					health_status: fw.connected ? 'healthy' : 'unreachable',
					source: 'panorama',
					serial: fw.serial,
					ha_state: fw.ha_state
				}));
				console.log('[EKLIPSE] Panorama returned:', managedFirewalls.length, 'managed firewalls');
			} catch (e) {
				// Panorama not configured, that's OK
				console.log('[EKLIPSE] Panorama not configured for managed firewalls');
			}

			// Combine both sources, avoiding duplicates by hostname
			const seenHosts = new Set(pagenConnections.map((c: any) => c.hostname?.toLowerCase()));
			const uniqueManagedFirewalls = managedFirewalls.filter(
				(fw: any) => !seenHosts.has(fw.hostname?.toLowerCase())
			);

			let allConnections = [...pagenConnections, ...uniqueManagedFirewalls];

			console.log('[EKLIPSE] All connections:', allConnections.length, allConnections.map(c => c.id));
			console.log('[EKLIPSE] Connection roles:', JSON.stringify(pagenState.connectionRoles));

			// Check for focused device in Connection Matrix
			const focusedId = pagenState.connectionRoles.focused_device;
			console.log('[EKLIPSE] Focused device ID:', focusedId);
			if (focusedId) {
				const focused = allConnections.find(c => c.id === focusedId);
				console.log('[EKLIPSE] Found focused device:', focused?.name);
				if (focused) {
					// If we have a focused device, only show that device and auto-select it
					const focusedConn = { ...focused, isFocused: true };
					connections = [focusedConn];
					selectedConnection = focusedConn; // Auto-select the focused device
					hasFocusedDevice = true;
					focusedDeviceName = focused.name || focused.hostname;
					console.log('[EKLIPSE] Using focused device:', focused.name);
					return;
				} else {
					console.log('[EKLIPSE] Focused device ID not found in connections, falling through');
				}
			}

			// Otherwise, check for fleet devices
			const fleetIds = pagenState.connectionRoles.firewall_fleet || [];
			console.log('[EKLIPSE] Fleet IDs:', fleetIds.length);
			if (fleetIds.length > 0) {
				// Filter to only show fleet devices, maintaining order
				const fleetConnections = fleetIds
					.map(id => allConnections.find(c => c.id === id))
					.filter((c): c is typeof allConnections[0] => c !== undefined)
					.map(c => ({ ...c, inFleet: true }));

				console.log('[EKLIPSE] Fleet connections found:', fleetConnections.length);
				if (fleetConnections.length > 0) {
					connections = fleetConnections;
					hasFocusedDevice = false;
					focusedDeviceName = '';
					console.log('[EKLIPSE] Using fleet devices:', fleetConnections.length);
					return;
				} else {
					console.log('[EKLIPSE] No fleet connections matched, falling through');
				}
			}

			// Fallback: show only firewalls (not panoramas) when no fleet/focus is set
			connections = allConnections.filter(c => c.device_type === 'firewall');
			console.log('[EKLIPSE] Fallback: showing', connections.length, 'firewalls (no focused device or fleet configured)');
			hasFocusedDevice = false;
			focusedDeviceName = '';
		} catch (e) {
			console.error('[EKLIPSE] Failed to load connections:', e);
			connections = [];
		} finally {
			isLoadingConnections = false;
		}
	}

	async function selectConnection(conn: any) {
		selectedConnection = conn;
		showConnectionSelector = false;
		connectionStatus = 'connecting';

		try {
			const info = await invoke<any>('eklipse_get_system_info', {
				connectionId: conn.id
			});
			systemInfo = info;
			connectionStatus = 'connected';

			// Add connection log entry
			addLogEntry('system', 'info', `Connected to ${info.hostname} (${info.model})`);
		} catch (e) {
			console.error('Failed to connect:', e);
			connectionStatus = 'error';
			// For demo purposes, simulate connection
			connectionStatus = 'connected';
			systemInfo = {
				hostname: conn.name || conn.host,
				model: 'PA-5260',
				serial: 'DEMO123456',
				sw_version: '11.1.2',
				uptime: '45 days, 12:34:56'
			};
			addLogEntry('system', 'info', `Connected to ${systemInfo.hostname} (Demo Mode)`);
		}
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Monitoring Control
	// ═══════════════════════════════════════════════════════════════════════════

	function startMonitoring() {
		if (!selectedConnection) return;
		isMonitoring = true;
		pollCountdown = 30;

		addLogEntry('system', 'info', 'Monitoring started');

		pollingInterval = setInterval(() => {
			pollCountdown--;
			if (pollCountdown <= 0) {
				pollTelemetry();
				pollCountdown = 30;
			}
		}, 1000);

		// Initial poll
		pollTelemetry();
	}

	function stopMonitoring() {
		isMonitoring = false;
		if (pollingInterval) {
			clearInterval(pollingInterval);
			pollingInterval = null;
		}
		addLogEntry('system', 'info', 'Monitoring stopped');
	}

	async function pollTelemetry() {
		if (!selectedConnection) return;
		lastPollTime = new Date();

		try {
			const metrics = await invoke<any>('eklipse_poll_metrics', {
				connectionId: selectedConnection.id
			});
			if (metrics) {
				updateMetrics(metrics);
				addLogEntry('api', 'info', 'Metrics polled successfully');
			}
		} catch (e) {
			simulateMetrics();
		}
	}

	function updateMetrics(metrics: any) {
		resourceMetrics = {
			...resourceMetrics,
			...metrics,
			timestamp: new Date()
		};

		// Update history
		const now = new Date();
		updateHistory('cpu_dp', resourceMetrics.cpuDataplane);
		updateHistory('cpu_mgmt', resourceMetrics.cpuManagement);
		updateHistory('memory', resourceMetrics.memoryDataplane);
		updateHistory('sessions', resourceMetrics.sessionUtilization);
		updateHistory('buffer', resourceMetrics.packetBufferUsage);

		// Update chart series
		chartSeries = chartSeries.map(s => ({
			...s,
			data: [...s.data, { timestamp: now, value: getMetricValue(s.id) }].slice(-60)
		}));

		// Check for alerts
		checkAlerts();
	}

	function getMetricValue(id: string): number {
		switch (id) {
			case 'cpu_dp': return resourceMetrics.cpuDataplane;
			case 'cpu_mgmt': return resourceMetrics.cpuManagement;
			case 'memory': return resourceMetrics.memoryDataplane;
			case 'sessions': return resourceMetrics.sessionUtilization;
			case 'buffer': return resourceMetrics.packetBufferUsage;
			default: return 0;
		}
	}

	function updateHistory(key: string, value: number) {
		const history = metricHistory[key] || [];
		metricHistory = {
			...metricHistory,
			[key]: [...history, value].slice(-30)
		};
	}

	function simulateMetrics() {
		const metrics = {
			cpuManagement: Math.floor(Math.random() * 30) + 10,
			cpuDataplane: Math.floor(Math.random() * 40) + 20,
			memoryManagement: Math.floor(Math.random() * 20) + 40,
			memoryDataplane: Math.floor(Math.random() * 25) + 35,
			packetBufferUsage: Math.floor(Math.random() * 30) + 10,
			sessionUtilization: Math.floor(Math.random() * 40) + 30,
			activeSessions: Math.floor(Math.random() * 100000) + 150000,
			maxSessions: 500000,
			throughputIn: Math.floor(Math.random() * 5000) + 2000,
			throughputOut: Math.floor(Math.random() * 4000) + 1500
		};

		updateMetrics(metrics);

		// Simulate occasional alerts
		if (Math.random() > 0.8) {
			const severity = Math.random() > 0.7 ? 'warning' : 'info';
			addLogEntry('ssh', severity as any, `Counter delta detected: flow_policy_deny +${Math.floor(Math.random() * 100)}`);
		}
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Alerts
	// ═══════════════════════════════════════════════════════════════════════════

	function checkAlerts() {
		// Check thresholds and create alerts
		if (resourceMetrics.cpuDataplane > 85) {
			createAlert('critical', 'High Dataplane CPU', `Dataplane CPU at ${resourceMetrics.cpuDataplane}%`, 'cpu_dp', resourceMetrics.cpuDataplane, 85);
		} else if (resourceMetrics.cpuDataplane > 70) {
			createAlert('warning', 'Elevated Dataplane CPU', `Dataplane CPU at ${resourceMetrics.cpuDataplane}%`, 'cpu_dp', resourceMetrics.cpuDataplane, 70);
		}

		if (resourceMetrics.sessionUtilization > 85) {
			createAlert('critical', 'Session Table Near Capacity', `Session utilization at ${resourceMetrics.sessionUtilization}%`, 'sessions', resourceMetrics.sessionUtilization, 85);
		}

		if (resourceMetrics.packetBufferUsage > 75) {
			createAlert('critical', 'Packet Buffer Protection Imminent', `Buffer usage at ${resourceMetrics.packetBufferUsage}%`, 'buffer', resourceMetrics.packetBufferUsage, 75);
		}
	}

	function createAlert(severity: 'warning' | 'critical' | 'emergency', title: string, message: string, metric: string, value: number, threshold: number) {
		const existing = alerts.find(a => a.metric === metric && !a.acknowledged);
		if (existing) return;

		const alert: Alert = {
			id: crypto.randomUUID(),
			severity,
			category: 'threshold',
			title,
			message,
			metric,
			currentValue: value,
			threshold,
			relatedMetrics: [],
			timestamp: new Date(),
			acknowledged: false
		};

		alerts = [alert, ...alerts];
		addLogEntry('prediction', severity, `${title}: ${message}`);

		// Show banner for critical/emergency
		if (severity === 'critical' || severity === 'emergency') {
			activeBannerAlert = alert;
		}
	}

	function acknowledgeAlert(alertId: string) {
		alerts = alerts.map(a => a.id === alertId ? { ...a, acknowledged: true } : a);
		if (activeBannerAlert?.id === alertId) {
			activeBannerAlert = null;
		}
	}

	function dismissBanner() {
		activeBannerAlert = null;
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Logging
	// ═══════════════════════════════════════════════════════════════════════════

	function addLogEntry(source: 'api' | 'ssh' | 'prediction' | 'system', severity: 'info' | 'advisory' | 'warning' | 'critical', message: string) {
		const entry: LogEntry = {
			id: crypto.randomUUID(),
			timestamp: new Date(),
			severity,
			source,
			message
		};
		logEntries = [entry, ...logEntries].slice(0, 500);
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Console
	// ═══════════════════════════════════════════════════════════════════════════

	function handleConsoleCommand(command: string) {
		// Simulate command execution
		const output: ConsoleOutput = {
			id: crypto.randomUUID(),
			command,
			output: generateMockOutput(command),
			highlighted: '',
			timestamp: new Date(),
			isAutomated: false,
			isPinned: false
		};
		consoleOutputs = [...consoleOutputs, output].slice(-100);
		addLogEntry('ssh', 'info', `Executed: ${command}`);
	}

	function generateMockOutput(command: string): string {
		if (command.includes('session info')) {
			return `
--------------------------------------------------------------------------------
Number of sessions supported:          500000
Number of active sessions:             ${resourceMetrics.activeSessions}
Number of active TCP sessions:         ${Math.floor(resourceMetrics.activeSessions * 0.7)}
Number of active UDP sessions:         ${Math.floor(resourceMetrics.activeSessions * 0.25)}
Number of active ICMP sessions:        ${Math.floor(resourceMetrics.activeSessions * 0.03)}
Number of active BCAST sessions:       ${Math.floor(resourceMetrics.activeSessions * 0.01)}
Number of active MCAST sessions:       ${Math.floor(resourceMetrics.activeSessions * 0.01)}
Number of predict sessions:            0
Session table utilization:             ${resourceMetrics.sessionUtilization}%
Session setup rate (sessions/second):  ${Math.floor(Math.random() * 500) + 100}
Session setup rate (packets/second):   ${Math.floor(Math.random() * 2000) + 500}
--------------------------------------------------------------------------------`;
		}
		if (command.includes('resource-monitor')) {
			return `
Resource utilization (sampled every 30 seconds):
--------------------------------------------------------------------------------
Dataplane CPU usage:     Average: ${resourceMetrics.cpuDataplane}%   Peak: ${resourceMetrics.cpuDataplane + 5}%
Management plane CPU:    Average: ${resourceMetrics.cpuManagement}%   Peak: ${resourceMetrics.cpuManagement + 3}%

Memory utilization:
  Session pool:          ${Math.floor(Math.random() * 30) + 40}%
  Packet descriptor:     ${Math.floor(Math.random() * 20) + 20}%
  Global pool:           ${resourceMetrics.memoryDataplane}%
--------------------------------------------------------------------------------`;
		}
		return `Command executed: ${command}\nOutput would appear here.`;
	}

	// ═══════════════════════════════════════════════════════════════════════════
	// Helpers
	// ═══════════════════════════════════════════════════════════════════════════

	function formatNumber(num: number): string {
		if (num >= 1e6) return (num / 1e6).toFixed(1) + 'M';
		if (num >= 1e3) return (num / 1e3).toFixed(1) + 'K';
		return num.toString();
	}
</script>

<div class="eklipse-page" class:ready={pageReady}>
	<!-- Ambient Background -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="ambient-orb orb-3"></div>
		<div class="grid-overlay"></div>
		<div class="scan-line"></div>
	</div>

	<!-- Alert Banner -->
	<AlertBanner
		alert={activeBannerAlert}
		onDismiss={dismissBanner}
		onAcknowledge={(id) => acknowledgeAlert(id)}
		onInvestigate={(id) => console.log('Investigate:', id)}
	/>

	<!-- Header -->
	<header class="eklipse-header">
		<div class="header-left">
			<div class="eklipse-logo">
				<div class="logo-ring">
					<Radio size={28} strokeWidth={1.5} />
				</div>
				<div class="logo-pulse" class:active={isMonitoring}></div>
			</div>
			<div class="title-block">
				<h1 class="main-title">EKLIPSE</h1>
				<p class="sub-title">Firewall Intelligence Monitor</p>
			</div>
		</div>

		<div class="header-center">
			<!-- Scenario Selector -->
			<div class="scenario-selector">
				<button class="scenario-button">
					<svelte:component this={scenarios.find(s => s.id === selectedScenario)?.icon || Layers} size={16} />
					<span>{scenarios.find(s => s.id === selectedScenario)?.label}</span>
					<ChevronDown size={14} />
				</button>
				<div class="scenario-dropdown">
					{#each scenarios as scenario}
						<button
							class="scenario-option"
							class:active={selectedScenario === scenario.id}
							onclick={() => selectedScenario = scenario.id}
						>
							<svelte:component this={scenario.icon} size={16} />
							<span>{scenario.label}</span>
						</button>
					{/each}
				</div>
			</div>

			<!-- Layout Selector -->
			<div class="layout-selector">
				{#each layouts as l}
					<button
						class="layout-btn"
						class:active={layout === l.id}
						onclick={() => layout = l.id as typeof layout}
						title={l.label}
					>
						<svelte:component this={l.icon} size={16} />
					</button>
				{/each}
			</div>
		</div>

		<div class="header-right">
			<!-- Connection Status -->
			<div class="connection-status">
				{#if connectionStatus === 'connected'}
					<span class="status-dot connected"></span>
					<span class="status-text">{systemInfo?.hostname || 'Connected'}</span>
				{:else if connectionStatus === 'connecting'}
					<span class="status-dot connecting"></span>
					<span class="status-text">Connecting...</span>
				{:else}
					<span class="status-dot"></span>
					<span class="status-text">Not connected</span>
				{/if}
			</div>

			<!-- Connection Selector -->
			<button class="connection-btn" onclick={() => showConnectionSelector = !showConnectionSelector}>
				{#if connectionStatus === 'connected'}
					<Wifi size={18} />
				{:else}
					<WifiOff size={18} />
				{/if}
				Select Firewall
			</button>

			<!-- Export Button -->
			{#if connectionStatus === 'connected'}
				<button class="control-btn export" onclick={() => showExportModal = true}>
					<Download size={18} />
					Export
				</button>
			{/if}

			<!-- Monitor Controls -->
			{#if connectionStatus === 'connected'}
				{#if isMonitoring}
					<button class="control-btn stop" onclick={stopMonitoring}>
						<Pause size={18} />
						Stop
					</button>
				{:else}
					<button class="control-btn start" onclick={startMonitoring}>
						<Play size={18} />
						Start Monitoring
					</button>
				{/if}
			{/if}
		</div>
	</header>

	<!-- Connection Selector Dropdown -->
	{#if showConnectionSelector}
		<div class="connection-dropdown" transition:fly={{ y: -10, duration: 200 }}>
			<div class="dropdown-header">
				<h3>Select Device</h3>
				<button class="close-btn" onclick={() => showConnectionSelector = false}>
					<X size={16} />
				</button>
			</div>
			{#if hasFocusedDevice}
				<div class="focused-banner">
					<Star size={14} />
					<span>Focused: {focusedDeviceName}</span>
				</div>
			{:else if pagenState.firewallFleetCount > 0}
				<div class="fleet-banner">
					<Activity size={14} />
					<span>Fleet: {connections.length} devices</span>
				</div>
			{/if}
			<div class="connection-list">
				{#if isLoadingConnections}
					<div class="no-connections">
						<RefreshCw size={32} class="spin" />
						<p>Loading connections...</p>
					</div>
				{:else if connections.length === 0}
					<div class="no-connections">
						<Server size={32} />
						<p>No firewalls configured</p>
						<a href="/pa-gen">Configure in Connection Matrix</a>
					</div>
				{:else}
					{#each connections as conn}
						<button
							class="connection-item"
							class:selected={selectedConnection?.id === conn.id}
							class:focused={conn.isFocused}
							onclick={() => selectConnection(conn)}
						>
							<div class="conn-icon" class:focused={conn.isFocused}>
								{#if conn.isFocused}
									<Star size={20} />
								{:else}
									<Server size={20} />
								{/if}
							</div>
							<div class="conn-info">
								<span class="conn-name">{conn.name || conn.hostname}</span>
								<span class="conn-host">{conn.hostname}</span>
								<span class="conn-type">{conn.device_type === 'panorama' ? 'Panorama' : 'Firewall'}</span>
							</div>
							{#if selectedConnection?.id === conn.id}
								<CheckCircle size={18} class="check-icon" />
							{/if}
						</button>
					{/each}
				{/if}
			</div>
			<div class="dropdown-footer">
				<a href="/pa-gen" class="manage-link">Manage Fleet in Connection Matrix</a>
			</div>
		</div>
	{/if}

	<!-- Polling Indicator -->
	{#if isMonitoring}
		<div class="polling-indicator">
			<div class="poll-ring">
				<svg viewBox="0 0 36 36">
					<circle cx="18" cy="18" r="16" fill="none" stroke="rgba(0,255,136,0.2)" stroke-width="2"/>
					<circle
						cx="18" cy="18" r="16" fill="none" stroke="#00ff88" stroke-width="2"
						stroke-dasharray="{(pollCountdown / 30) * 100.53} 100.53"
						transform="rotate(-90 18 18)"
					/>
				</svg>
				<span class="poll-time">{pollCountdown}s</span>
			</div>
			<div class="poll-info">
				<span class="poll-label">Next poll</span>
				{#if lastPollTime}
					<span class="last-poll">Last: {lastPollTime.toLocaleTimeString()}</span>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Main Content -->
	<main class="eklipse-main">
		<MonitorLayout {layout}>
			{#snippet dashboardSlot()}
				<HealthDashboard
					metrics={resourceMetrics}
					{systemInfo}
					{haState}
					threatCount={alerts.filter(a => a.category === 'threshold' && a.metric === 'threats').length}
					dropCount={Math.floor(Math.random() * 50)}
					gpUsers={Math.floor(Math.random() * 500) + 200}
					diskUsage={Math.floor(Math.random() * 30) + 40}
					scenario={selectedScenario}
					history={metricHistory}
					onTileClick={(metric) => console.log('Clicked:', metric)}
				/>
			{/snippet}

			{#snippet chartsSlot()}
				<TimeSeriesPanel
					series={chartSeries}
					timeRange="15m"
					showThresholds={true}
					showAnomalies={true}
					onSeriesToggle={(id) => {
						chartSeries = chartSeries.map(s => s.id === id ? { ...s, enabled: !s.enabled } : s);
					}}
				/>
			{/snippet}

			{#snippet consoleSlot()}
				<LiveConsole
					outputs={consoleOutputs}
					connected={connectionStatus === 'connected'}
					hostname={systemInfo?.hostname || 'firewall'}
					onCommand={handleConsoleCommand}
				/>
			{/snippet}

			{#snippet logsSlot()}
				<LogStream
					entries={logEntries}
					maxVisible={500}
					autoScroll={true}
				/>
			{/snippet}

			{#snippet timelineSlot()}
				<AlertTimeline
					alerts={alerts.map(a => ({
						id: a.id,
						timestamp: a.timestamp,
						severity: a.severity,
						title: a.title,
						message: a.message,
						metric: a.metric
					}))}
					timeRangeMinutes={60}
					onAlertClick={(alert) => console.log('Alert clicked:', alert)}
				/>
			{/snippet}
		</MonitorLayout>
	</main>
</div>

<!-- Export Modal -->
{#if showExportModal}
	<EklipseExportModal
		sessionId={selectedConnection?.id || 'eklipse-session'}
		firewallHost={systemInfo?.hostname || selectedConnection?.host || 'Unknown'}
		onClose={() => showExportModal = false}
	/>
{/if}

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   EKLIPSE Page Styles
	   ═══════════════════════════════════════════════════════════════════════════ */

	.eklipse-page {
		position: relative;
		width: 100%;
		height: 100vh;
		display: flex;
		flex-direction: column;
		padding: 1rem;
		opacity: 0;
		transform: translateY(10px);
		transition: all 0.4s ease;
		overflow: hidden;

		--eklipse-primary: #00ff88;
		--eklipse-secondary: #00c8ff;
		--eklipse-accent: #00ffaa;
		--eklipse-glow: rgba(0, 255, 136, 0.4);
	}

	.eklipse-page.ready {
		opacity: 1;
		transform: translateY(0);
	}

	/* Ambient Background */
	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
		z-index: 0;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(100px);
		opacity: 0.3;
	}

	.orb-1 {
		width: 600px;
		height: 600px;
		background: radial-gradient(circle, var(--eklipse-primary) 0%, transparent 70%);
		top: -200px;
		right: -200px;
		animation: float 20s ease-in-out infinite;
	}

	.orb-2 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--eklipse-secondary) 0%, transparent 70%);
		bottom: -100px;
		left: -100px;
		animation: float 25s ease-in-out infinite reverse;
	}

	.orb-3 {
		width: 300px;
		height: 300px;
		background: radial-gradient(circle, #bf00ff 0%, transparent 70%);
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		animation: pulse 10s ease-in-out infinite;
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(rgba(0, 255, 136, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 255, 136, 0.02) 1px, transparent 1px);
		background-size: 50px 50px;
	}

	.scan-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, var(--eklipse-primary), transparent);
		animation: scan 8s linear infinite;
		opacity: 0.5;
	}

	@keyframes float {
		0%, 100% { transform: translate(0, 0); }
		50% { transform: translate(30px, 30px); }
	}

	@keyframes pulse {
		0%, 100% { opacity: 0.2; transform: translate(-50%, -50%) scale(1); }
		50% { opacity: 0.4; transform: translate(-50%, -50%) scale(1.1); }
	}

	@keyframes scan {
		0% { top: 0; }
		100% { top: 100%; }
	}

	/* Header */
	.eklipse-header {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem 1.5rem;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 16px;
		margin-bottom: 1rem;
		z-index: 10;
		flex-shrink: 0;
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.eklipse-logo {
		position: relative;
		width: 48px;
		height: 48px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.logo-ring {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		height: 100%;
		background: linear-gradient(135deg, rgba(0, 255, 136, 0.2), rgba(0, 200, 255, 0.1));
		border: 2px solid var(--eklipse-primary);
		border-radius: 12px;
		color: var(--eklipse-primary);
		box-shadow: 0 0 20px var(--eklipse-glow);
	}

	.logo-pulse {
		position: absolute;
		inset: -4px;
		border: 2px solid var(--eklipse-primary);
		border-radius: 16px;
		opacity: 0;
		animation: none;
	}

	.logo-pulse.active {
		animation: logoPulse 2s ease-out infinite;
	}

	@keyframes logoPulse {
		0% { opacity: 0.8; transform: scale(1); }
		100% { opacity: 0; transform: scale(1.3); }
	}

	.title-block h1 {
		font-size: 1.5rem;
		font-weight: 700;
		background: linear-gradient(90deg, var(--eklipse-primary), var(--eklipse-secondary));
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		letter-spacing: 0.1em;
		margin: 0;
	}

	.title-block .sub-title {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		margin: 0;
	}

	.header-center {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.scenario-selector {
		position: relative;
	}

	.scenario-button {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		color: var(--eklipse-primary);
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.scenario-button:hover {
		background: rgba(0, 255, 136, 0.2);
		border-color: var(--eklipse-primary);
	}

	.scenario-dropdown {
		display: none;
		position: absolute;
		top: 100%;
		left: 50%;
		transform: translateX(-50%);
		margin-top: 0.5rem;
		background: rgba(10, 15, 30, 0.95);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 12px;
		padding: 0.5rem;
		min-width: 250px;
		z-index: 100;
	}

	.scenario-selector:hover .scenario-dropdown {
		display: block;
	}

	.scenario-option {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.625rem 0.875rem;
		background: transparent;
		border: none;
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.7);
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.15s ease;
		text-align: left;
	}

	.scenario-option:hover {
		background: rgba(0, 255, 136, 0.1);
		color: white;
	}

	.scenario-option.active {
		background: rgba(0, 255, 136, 0.2);
		color: var(--eklipse-primary);
	}

	/* Layout Selector */
	.layout-selector {
		display: flex;
		gap: 0.25rem;
		padding: 0.25rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 8px;
	}

	.layout-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.layout-btn:hover {
		background: rgba(255, 255, 255, 0.05);
		color: rgba(255, 255, 255, 0.8);
	}

	.layout-btn.active {
		background: rgba(0, 200, 255, 0.2);
		color: var(--eklipse-secondary);
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.connection-status {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 8px;
	}

	.status-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: #6b7280;
	}

	.status-dot.connected {
		background: var(--eklipse-primary);
		box-shadow: 0 0 10px var(--eklipse-primary);
	}

	.status-dot.connecting {
		background: #ffaa00;
		animation: blink 1s ease infinite;
	}

	@keyframes blink {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.3; }
	}

	.status-text {
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.connection-btn,
	.control-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 1rem;
		border-radius: 8px;
		font-size: 0.875rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.connection-btn {
		background: rgba(0, 200, 255, 0.1);
		border: 1px solid rgba(0, 200, 255, 0.3);
		color: var(--eklipse-secondary);
	}

	.connection-btn:hover {
		background: rgba(0, 200, 255, 0.2);
		border-color: var(--eklipse-secondary);
	}

	.control-btn.start {
		background: linear-gradient(135deg, rgba(0, 255, 136, 0.2), rgba(0, 200, 255, 0.1));
		border: 1px solid var(--eklipse-primary);
		color: var(--eklipse-primary);
	}

	.control-btn.start:hover {
		background: linear-gradient(135deg, rgba(0, 255, 136, 0.3), rgba(0, 200, 255, 0.2));
		box-shadow: 0 0 20px var(--eklipse-glow);
	}

	.control-btn.stop {
		background: rgba(255, 51, 102, 0.1);
		border: 1px solid rgba(255, 51, 102, 0.5);
		color: #ff3366;
	}

	.control-btn.stop:hover {
		background: rgba(255, 51, 102, 0.2);
	}

	.control-btn.export {
		background: rgba(179, 136, 255, 0.1);
		border: 1px solid rgba(179, 136, 255, 0.3);
		color: #B388FF;
	}

	.control-btn.export:hover {
		background: rgba(179, 136, 255, 0.2);
		border-color: #B388FF;
		box-shadow: 0 0 15px rgba(179, 136, 255, 0.3);
	}

	/* Connection Dropdown */
	.connection-dropdown {
		position: absolute;
		top: 80px;
		right: 1rem;
		width: 320px;
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 16px;
		z-index: 100;
		overflow: hidden;
	}

	.dropdown-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 1rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.dropdown-header h3 {
		margin: 0;
		font-size: 1rem;
		color: white;
	}

	.close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: rgba(255, 255, 255, 0.1);
		border: none;
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.5);
		cursor: pointer;
	}

	.close-btn:hover {
		background: rgba(255, 51, 102, 0.2);
		color: #ff3366;
	}

	.connection-list {
		max-height: 300px;
		overflow-y: auto;
		padding: 0.5rem;
	}

	.no-connections {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.75rem;
		padding: 2rem;
		color: rgba(255, 255, 255, 0.5);
		text-align: center;
	}

	.no-connections a {
		color: var(--eklipse-primary);
		text-decoration: none;
	}

	.connection-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.75rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 10px;
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
	}

	.connection-item:hover {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
	}

	.connection-item.selected {
		background: rgba(0, 255, 136, 0.15);
		border-color: var(--eklipse-primary);
	}

	.conn-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: rgba(0, 200, 255, 0.1);
		border-radius: 8px;
		color: var(--eklipse-secondary);
	}

	.conn-info {
		flex: 1;
		display: flex;
		flex-direction: column;
	}

	.conn-name {
		font-weight: 500;
		color: white;
	}

	.conn-host {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.connection-item :global(.check-icon) {
		color: var(--eklipse-primary);
	}

	/* Polling Indicator */
	.polling-indicator {
		position: fixed;
		top: 100px;
		right: 1.5rem;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		background: rgba(10, 15, 30, 0.9);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 12px;
		z-index: 50;
	}

	.poll-ring {
		position: relative;
		width: 36px;
		height: 36px;
	}

	.poll-ring svg {
		width: 100%;
		height: 100%;
		transform: rotate(-90deg);
	}

	.poll-ring circle {
		transition: stroke-dasharray 1s linear;
	}

	.poll-time {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		font-size: 0.625rem;
		font-weight: 600;
		color: var(--eklipse-primary);
	}

	.poll-info {
		display: flex;
		flex-direction: column;
	}

	.poll-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.last-poll {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
	}

	/* Focused/Fleet Banners */
	.focused-banner,
	.fleet-banner {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		font-size: 0.75rem;
		font-weight: 500;
	}

	.focused-banner {
		background: rgba(255, 170, 0, 0.1);
		border-bottom: 1px solid rgba(255, 170, 0, 0.3);
		color: #ffaa00;
	}

	.fleet-banner {
		background: rgba(0, 200, 255, 0.1);
		border-bottom: 1px solid rgba(0, 200, 255, 0.3);
		color: var(--eklipse-secondary);
	}

	/* Focused device in list */
	.connection-item.focused {
		background: rgba(255, 170, 0, 0.1);
		border-color: rgba(255, 170, 0, 0.4);
	}

	.connection-item.focused:hover {
		background: rgba(255, 170, 0, 0.15);
		border-color: #ffaa00;
	}

	.conn-icon.focused {
		background: rgba(255, 170, 0, 0.2);
		color: #ffaa00;
	}

	.conn-type {
		font-size: 0.65rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-top: 0.125rem;
	}

	/* Dropdown Footer */
	.dropdown-footer {
		padding: 0.75rem 1rem;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
		text-align: center;
	}

	.manage-link {
		font-size: 0.75rem;
		color: var(--eklipse-primary);
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.manage-link:hover {
		color: white;
		text-decoration: underline;
	}

	/* Main Content */
	.eklipse-main {
		flex: 1;
		position: relative;
		z-index: 1;
		min-height: 0;
	}
</style>
