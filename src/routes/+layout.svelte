<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import type { Snippet } from 'svelte';
	import { page } from '$app/stores';
	import { fly, fade, slide } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import {
		Activity, Grid3x3, Search, FileText, Settings, Zap, Shield,
		ChevronLeft, ChevronRight, ExternalLink, Github, Terminal, Server, RefreshCcw,
		Wifi, WifiOff, ChevronDown, RefreshCw, AlertCircle, Key, Map,
		Minus, Square, X, LayoutDashboard, Ghost, Wrench, Radio, Eye
	} from 'lucide-svelte';
	import ExecutionSidebar from '$components/organisms/ExecutionSidebar.svelte';
	import ToastContainer from '$components/atoms/ToastContainer.svelte';
	import KeyboardShortcutsHelp from '$components/molecules/KeyboardShortcutsHelp.svelte';
	import ErrorBoundary from '$components/atoms/ErrorBoundary.svelte';
	import VertexIcon from '$components/atoms/VertexIcon.svelte';
	import LockScreen from '$components/molecules/LockScreen.svelte';
	import { executionState } from '$state/execution.svelte';
	import { panoramaState, type ManagedFirewall } from '$state/panorama.svelte';
	import { navigationState } from '$state/navigation.svelte';
	import { settingsState } from '$state/settings.svelte';
	import { initKeyboardShortcuts } from '$lib/services/keyboard';

	// Track page visits for "Last Accessed" feature
	$effect(() => {
		navigationState.recordVisit($page.url.pathname);
	});

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();
	let sidebarCollapsed = $state(false);
	let layoutReady = $state(false);
	let firewallsExpanded = $state(true);
	let isRefreshingFirewalls = $state(false);
	let isMaximized = $state(false);

	// Window control functions using Tauri API
	async function minimizeWindow() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		await getCurrentWindow().minimize();
	}

	async function toggleMaximize() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		const win = getCurrentWindow();
		isMaximized = await win.isMaximized();
		if (isMaximized) {
			await win.unmaximize();
		} else {
			await win.maximize();
		}
		isMaximized = !isMaximized;
	}

	async function closeWindow() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		await getCurrentWindow().close();
	}

	onMount(async () => {
		setTimeout(() => layoutReady = true, 50);
		// Load Panorama config on mount
		panoramaState.loadConfig();

		// Initialize keyboard shortcuts
		const cleanupKeyboard = initKeyboardShortcuts();

		// Check initial maximized state
		try {
			const { getCurrentWindow } = await import('@tauri-apps/api/window');
			isMaximized = await getCurrentWindow().isMaximized();
		} catch (e) {
			// Not in Tauri environment
		}

		// Listen for system lock events (Windows workstation lock)
		let cleanupSystemLock: (() => void) | undefined;
		try {
			const { listen } = await import('@tauri-apps/api/event');
			const unlisten = await listen('system-lock', () => {
				// Only lock if the security feature is enabled
				if (settingsState.appLockEnabled && settingsState.hasPinConfigured) {
					settingsState.lock();
				}
			});
			cleanupSystemLock = unlisten;
		} catch (e) {
			// Not in Tauri environment or event system unavailable
		}

		return () => {
			cleanupKeyboard();
			cleanupSystemLock?.();
		};
	});

	async function refreshFirewalls() {
		isRefreshingFirewalls = true;
		try {
			await panoramaState.fetchFirewalls(true);
		} finally {
			isRefreshingFirewalls = false;
		}
	}

	// Get status color for firewall
	function getFirewallStatusColor(fw: ManagedFirewall): string {
		if (!fw.connected) return '#6b7280';
		if (fw.ha_state === 'active') return '#00ffaa';
		if (fw.ha_state === 'passive') return '#ffd700';
		return '#00f5ff';
	}

	// Vortex section items (Dashboard and Settings)
	const vortexItems = [
		{ href: '/', icon: Activity, label: 'Dashboard', description: 'Command center' },
		{ href: '/settings', icon: Settings, label: 'Settings', description: 'Configuration' }
	];

	// Tactical Engineer section items (before Terminal)
	const tacticalItemsTop = [
		{ href: '/taceng', icon: Shield, label: 'TacEng Home', description: 'Tactical dashboard' },
		{ href: '/diagnostics', icon: Grid3x3, label: 'Diagnostics', description: 'Run health checks' },
		{ href: '/scenarios', icon: Zap, label: 'Scenarios', description: 'Automated workflows' },
	];

	// Tactical Engineer section items (after Terminal)
	const tacticalItemsBottom = [
		{ href: '/findings', icon: Search, label: 'Findings', description: 'Issues & alerts' },
		{ href: '/reports', icon: FileText, label: 'Reports', description: 'Export & share' }
	];

	function openExecutionPanel() {
		if (!executionState.isOpen) {
			executionState.openManual();
		} else {
			executionState.toggle();
		}
	}

	function isActive(href: string, pathname: string): boolean {
		if (href === '/') return pathname === '/';
		return pathname.startsWith(href);
	}

	function toggleSidebar() {
		sidebarCollapsed = !sidebarCollapsed;
	}
</script>

<div class="app-layout" class:ready={layoutReady} class:collapsed={sidebarCollapsed}>
	<!-- Fluid Neon Border Effect -->
	<div class="neon-border-container">
		<div class="neon-border neon-border-top"></div>
		<div class="neon-border neon-border-right"></div>
		<div class="neon-border neon-border-bottom"></div>
		<div class="neon-border neon-border-left"></div>
	</div>

	<!-- Custom Title Bar -->
	<header class="custom-titlebar" data-tauri-drag-region>
		<div class="titlebar-left">
			<div class="titlebar-icon">
				<VertexIcon size={26} />
			</div>
			<div class="titlebar-text">
				<span class="titlebar-name">VERTEX</span>
				<div class="titlebar-divider"></div>
				<span class="titlebar-subtitle">Network Analysis Suite</span>
			</div>
		</div>
		<div class="titlebar-controls">
			<button class="titlebar-btn minimize" onclick={minimizeWindow} aria-label="Minimize">
				<Minus size={14} strokeWidth={2} />
			</button>
			<button class="titlebar-btn maximize" onclick={toggleMaximize} aria-label="Maximize">
				<Square size={12} strokeWidth={2} />
			</button>
			<button class="titlebar-btn close" onclick={closeWindow} aria-label="Close">
				<X size={14} strokeWidth={2} />
			</button>
		</div>
		<!-- Racing Light on Titlebar Bottom -->
		<div class="titlebar-racing-light"></div>
	</header>

	<!-- Sidebar -->
	<nav class="sidebar glass-sidebar">
		<!-- Top Gradient Line -->
		<div class="sidebar-glow-line"></div>
		
		<!-- Header -->
		<div class="sidebar-header">
			<a href="/" class="logo" title="Vertex Dashboard">
				<div class="logo-icon">
					<VertexIcon size={sidebarCollapsed ? 32 : 40} />
					<div class="logo-pulse"></div>
				</div>
				{#if !sidebarCollapsed}
					<div class="logo-text" transition:fade={{ duration: 150 }}>
						<span class="logo-name">VERTEX</span>
						<span class="logo-tagline">Network Analysis Suite</span>
					</div>
				{/if}
			</a>
		</div>

		<!-- Scrollable Content -->
		<div class="sidebar-scroll">
		<!-- Vortex Section -->
		<div class="nav-section vortex-section">
			{#if !sidebarCollapsed}
				<span class="nav-label vortex-label" transition:fade={{ duration: 150 }}>Vertex</span>
			{/if}
			<div class="nav-items">
				{#each vortexItems as item, i}
					<a
						href={item.href}
						class="nav-item vortex-item"
						class:active={isActive(item.href, $page.url.pathname)}
						title={sidebarCollapsed ? item.label : ''}
						style="animation-delay: {i * 50}ms"
					>
						<div class="nav-icon">
							<svelte:component this={item.icon} size={20} strokeWidth={1.5} />
						</div>
						{#if !sidebarCollapsed}
							<div class="nav-content" transition:fade={{ duration: 150 }}>
								<span class="nav-text">{item.label}</span>
								<span class="nav-hint">{item.description}</span>
							</div>
						{/if}
						{#if isActive(item.href, $page.url.pathname)}
							<div class="active-indicator vortex-indicator"></div>
							<div class="active-glow vortex-glow"></div>
						{/if}
					</a>
				{/each}
			</div>
		</div>

		<!-- API Section (Connection Matrix) - Above Tactical Engineer -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>API</span>
			{/if}
			<a
				href="/pa-gen"
				class="nav-item connmgr-item"
				class:active={isActive('/pa-gen', $page.url.pathname)}
				title={sidebarCollapsed ? 'Connection Matrix' : ''}
			>
				<div class="nav-icon connmgr-icon">
					<Key size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Connection Matrix</span>
						<span class="nav-hint">API Vault & Device Management</span>
					</div>
				{/if}
				{#if isActive('/pa-gen', $page.url.pathname)}
					<div class="active-indicator connmgr-indicator"></div>
					<div class="active-glow connmgr-glow"></div>
				{/if}
			</a>
		</div>

		<!-- Tactical Engineer Section -->
		<div class="nav-section tactical-section">
			{#if !sidebarCollapsed}
				<span class="nav-label tactical-label" transition:fade={{ duration: 150 }}>Tactical Engineer</span>
			{/if}
			<div class="nav-items">
				<!-- Top items: TacEng Home, Diagnostics, Scenarios -->
				{#each tacticalItemsTop as item, i}
					<a
						href={item.href}
						class="nav-item tactical-item"
						class:active={isActive(item.href, $page.url.pathname)}
						title={sidebarCollapsed ? item.label : ''}
						style="animation-delay: {(i + 2) * 50}ms"
					>
						<div class="nav-icon tactical-icon">
							<svelte:component this={item.icon} size={20} strokeWidth={1.5} />
						</div>
						{#if !sidebarCollapsed}
							<div class="nav-content" transition:fade={{ duration: 150 }}>
								<span class="nav-text">{item.label}</span>
								<span class="nav-hint">{item.description}</span>
							</div>
						{/if}
						{#if isActive(item.href, $page.url.pathname)}
							<div class="active-indicator tactical-indicator"></div>
							<div class="active-glow tactical-glow"></div>
						{/if}
					</a>
				{/each}

				<!-- Terminal (after Scenarios) -->
				<button
					class="nav-item tactical-item execution-toggle"
					class:active={executionState.isOpen}
					class:executing={executionState.isExecuting}
					onclick={openExecutionPanel}
					title={sidebarCollapsed ? 'Terminal' : ''}
					style="animation-delay: 250ms"
				>
					<div class="nav-icon tactical-icon" class:pulse={executionState.isExecuting}>
						<Terminal size={20} strokeWidth={1.5} />
					</div>
					{#if !sidebarCollapsed}
						<div class="nav-content" transition:fade={{ duration: 150 }}>
							<span class="nav-text">Terminal</span>
							<span class="nav-hint">
								{#if executionState.isExecuting}
									Running...
								{:else if executionState.mode}
									{executionState.mode === 'bucket' ? 'Bucket' : executionState.mode === 'scenario' ? 'Scenario' : 'Manual'}
								{:else}
									Command console
								{/if}
							</span>
						</div>
					{/if}
					{#if executionState.isOpen}
						<div class="active-indicator tactical-indicator"></div>
						<div class="active-glow tactical-glow"></div>
					{/if}
					{#if executionState.isExecuting}
						<div class="executing-indicator"></div>
					{/if}
				</button>

				<!-- Bottom items: Findings, Reports -->
				{#each tacticalItemsBottom as item, i}
					<a
						href={item.href}
						class="nav-item tactical-item"
						class:active={isActive(item.href, $page.url.pathname)}
						title={sidebarCollapsed ? item.label : ''}
						style="animation-delay: {(i + 5) * 50}ms"
					>
						<div class="nav-icon tactical-icon">
							<svelte:component this={item.icon} size={20} strokeWidth={1.5} />
						</div>
						{#if !sidebarCollapsed}
							<div class="nav-content" transition:fade={{ duration: 150 }}>
								<span class="nav-text">{item.label}</span>
								<span class="nav-hint">{item.description}</span>
							</div>
						{/if}
						{#if isActive(item.href, $page.url.pathname)}
							<div class="active-indicator tactical-indicator"></div>
							<div class="active-glow tactical-glow"></div>
						{/if}
					</a>
				{/each}
			</div>
		</div>

		<!-- EKLIPSE Section -->
		<div class="nav-section eklipse-section">
			{#if !sidebarCollapsed}
				<span class="nav-label eklipse-label" transition:fade={{ duration: 150 }}>Monitoring</span>
			{/if}
			<a
				href="/eklipse/firesight"
				class="nav-item eklipse-item"
				class:active={isActive('/eklipse', $page.url.pathname)}
				title={sidebarCollapsed ? 'Eklipse' : ''}
			>
				<div class="nav-icon eklipse-icon">
					<Radio size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Eklipse</span>
						<span class="nav-hint">Firewall Intelligence</span>
					</div>
				{/if}
				{#if isActive('/eklipse', $page.url.pathname)}
					<div class="active-indicator eklipse-indicator"></div>
					<div class="active-glow eklipse-glow"></div>
				{/if}
			</a>
			<a
				href="/omnis"
				class="nav-item omnis-item"
				class:active={isActive('/omnis', $page.url.pathname)}
				title={sidebarCollapsed ? 'Omnis' : ''}
			>
				<div class="nav-icon omnis-icon">
					<Eye size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Omnis</span>
						<span class="nav-hint">Predictive Firewall Intelligence</span>
					</div>
				{/if}
				{#if isActive('/omnis', $page.url.pathname)}
					<div class="active-indicator omnis-indicator"></div>
					<div class="active-glow omnis-glow"></div>
				{/if}
			</a>
		</div>

		<!-- Analysis Section -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>Analysis</span>
			{/if}
			<a
				href="/iterative-analysis"
				class="nav-item padiag-item"
				class:active={isActive('/iterative-analysis', $page.url.pathname)}
				title={sidebarCollapsed ? 'PA-DIAG' : ''}
			>
				<div class="nav-icon padiag-icon">
					<RefreshCcw size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">PA-DIAG</span>
						<span class="nav-hint">Diagnosis & Analysis Engine</span>
					</div>
				{/if}
				{#if isActive('/iterative-analysis', $page.url.pathname)}
					<div class="active-indicator padiag-indicator"></div>
					<div class="active-glow padiag-glow"></div>
				{/if}
			</a>
			<a
				href="/tech-analyzer"
				class="nav-item techanalyzer-item"
				class:active={isActive('/tech-analyzer', $page.url.pathname)}
				title={sidebarCollapsed ? 'Tech Analyzer' : ''}
			>
				<div class="nav-icon techanalyzer-icon">
					<FileText size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Tech Analyzer</span>
						<span class="nav-hint">Tech Support File Analysis</span>
					</div>
				{/if}
				{#if isActive('/tech-analyzer', $page.url.pathname)}
					<div class="active-indicator techanalyzer-indicator"></div>
					<div class="active-glow techanalyzer-glow"></div>
				{/if}
			</a>
		</div>

		<!-- Lookup Reference Section -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>Lookup Reference</span>
			{/if}
			<a
				href="/zone-mapr"
				class="nav-item zonemapr-item"
				class:active={isActive('/zone-mapr', $page.url.pathname)}
				title={sidebarCollapsed ? 'Zone Mapr' : ''}
			>
				<div class="nav-icon zonemapr-icon">
					<Map size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Zone Mapr</span>
						<span class="nav-hint">IP to Zone Intelligence</span>
					</div>
				{/if}
				{#if isActive('/zone-mapr', $page.url.pathname)}
					<div class="active-indicator zonemapr-indicator"></div>
					<div class="active-glow zonemapr-glow"></div>
				{/if}
			</a>
		</div>

		<!-- SSH Management Section -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>SSH Management</span>
			{/if}
			<a
				href="/ghost"
				class="nav-item ghost-platform"
				class:active={isActive('/ghost', $page.url.pathname)}
				title={sidebarCollapsed ? 'Ghost' : ''}
			>
				<div class="nav-icon ghost-icon">
					<Ghost size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Ghost</span>
						<span class="nav-hint">SSH Terminal Manager</span>
					</div>
				{/if}
				{#if isActive('/ghost', $page.url.pathname)}
					<div class="active-indicator"></div>
					<div class="active-glow"></div>
				{/if}
			</a>
		</div>

		<!-- CNTRL Platform Section -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>CNTRL</span>
			{/if}
			<a
				href="/cntrl"
				class="nav-item cntrl-platform"
				class:active={isActive('/cntrl', $page.url.pathname)}
				title={sidebarCollapsed ? 'CNTRL Platform' : ''}
			>
				<div class="nav-icon cntrl-icon">
					<LayoutDashboard size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">CNTRL Platform</span>
						<span class="nav-hint">Enterprise Operations Suite</span>
					</div>
				{/if}
				{#if isActive('/cntrl', $page.url.pathname)}
					<div class="active-indicator"></div>
					<div class="active-glow"></div>
				{/if}
			</a>
		</div>

		<!-- GHOSTSUITE Platform Section -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>GHOSTSUITE</span>
			{/if}
			<a
				href="/ghostsuite"
				class="nav-item ghostsuite-platform"
				class:active={isActive('/ghostsuite', $page.url.pathname)}
				title={sidebarCollapsed ? 'GHOSTSUITE' : ''}
			>
				<div class="nav-icon ghostsuite-icon">
					<Ghost size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">GHOSTSUITE</span>
						<span class="nav-hint">Network Administration Toolkit</span>
					</div>
				{/if}
				{#if isActive('/ghostsuite', $page.url.pathname)}
					<div class="active-indicator ghostsuite-indicator"></div>
					<div class="active-glow ghostsuite-glow"></div>
				{/if}
			</a>
		</div>

		<!-- Utilities Section -->
		<div class="nav-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>Utilities</span>
			{/if}
			<a
				href="/utilities"
				class="nav-item utilities-platform"
				class:active={isActive('/utilities', $page.url.pathname)}
				title={sidebarCollapsed ? 'Utilities' : ''}
			>
				<div class="nav-icon utilities-icon">
					<Wrench size={20} strokeWidth={1.5} />
				</div>
				{#if !sidebarCollapsed}
					<div class="nav-content" transition:fade={{ duration: 150 }}>
						<span class="nav-text">Utilities</span>
						<span class="nav-hint">System Tools & Managers</span>
					</div>
				{/if}
				{#if isActive('/utilities', $page.url.pathname)}
					<div class="active-indicator utilities-indicator"></div>
					<div class="active-glow utilities-glow"></div>
				{/if}
			</a>
		</div>

		<!-- Links Section -->
		<div class="nav-section links-section">
			{#if !sidebarCollapsed}
				<span class="nav-label" transition:fade={{ duration: 150 }}>Links</span>
			{/if}
			<div class="links-list">
				<a
					href="https://support.paloaltonetworks.com/"
					target="_blank"
					rel="noopener"
					class="link-item"
					title={sidebarCollapsed ? 'PAN Support' : ''}
				>
					<div class="link-icon">
						<ExternalLink size={16} strokeWidth={1.5} />
					</div>
					{#if !sidebarCollapsed}
						<span class="link-text" transition:fade={{ duration: 150 }}>PAN Support</span>
					{/if}
				</a>
				<a
					href="https://docs.paloaltonetworks.com"
					target="_blank"
					rel="noopener"
					class="link-item"
					title={sidebarCollapsed ? 'PAN Docs' : ''}
				>
					<div class="link-icon">
						<ExternalLink size={16} strokeWidth={1.5} />
					</div>
					{#if !sidebarCollapsed}
						<span class="link-text" transition:fade={{ duration: 150 }}>PAN Docs</span>
					{/if}
				</a>
				<a
					href="https://knowledgebase.paloaltonetworks.com/"
					target="_blank"
					rel="noopener"
					class="link-item"
					title={sidebarCollapsed ? 'Knowledge Base' : ''}
				>
					<div class="link-icon">
						<ExternalLink size={16} strokeWidth={1.5} />
					</div>
					{#if !sidebarCollapsed}
						<span class="link-text" transition:fade={{ duration: 150 }}>Knowledge Base</span>
					{/if}
				</a>
			</div>
		</div>

	
		<!-- Managed Firewalls Section (Dynamic from Panorama) -->
		{#if panoramaState.isConfigured}
			<div class="nav-section links-section firewalls-section">
				{#if !sidebarCollapsed}
					<div class="nav-label-row" transition:fade={{ duration: 150 }}>
						<button
							class="nav-label-toggle"
							onclick={() => firewallsExpanded = !firewallsExpanded}
							title={firewallsExpanded ? 'Collapse' : 'Expand'}
						>
							<span class="nav-label">Managed Firewalls</span>
							<span class="firewall-count">{panoramaState.connectedCount}/{panoramaState.totalCount}</span>
							<span class="toggle-chevron" class:rotated={!firewallsExpanded}>
								<ChevronDown size={14} />
							</span>
						</button>
						<button
							class="refresh-btn"
							onclick={refreshFirewalls}
							disabled={isRefreshingFirewalls}
							title="Refresh firewall list"
						>
							<span class:spinning={isRefreshingFirewalls}>
								<RefreshCw size={12} />
							</span>
						</button>
					</div>
				{:else}
					<button
						class="collapsed-firewalls-btn"
						title="Managed Firewalls ({panoramaState.connectedCount}/{panoramaState.totalCount})"
					>
						<Shield size={16} strokeWidth={1.5} />
					</button>
				{/if}

				{#if firewallsExpanded && !sidebarCollapsed}
					<div class="firewalls-list" transition:slide={{ duration: 200 }}>
						{#if panoramaState.isLoading && panoramaState.firewalls.length === 0}
							<div class="firewalls-loading">
								<RefreshCw size={14} class="spinning" />
								<span>Loading...</span>
							</div>
						{:else if panoramaState.error}
							<div class="firewalls-error">
								<AlertCircle size={14} />
								<span>{panoramaState.error}</span>
							</div>
						{:else if panoramaState.firewalls.length === 0}
							<div class="firewalls-empty">
								<span>No firewalls found</span>
							</div>
						{:else}
							{#each panoramaState.firewalls as fw (fw.serial)}
								<a
									href="https://{fw.ip_address}/"
									target="_blank"
									rel="noopener"
									class="firewall-item"
									class:connected={fw.connected}
									class:disconnected={!fw.connected}
									title="{fw.hostname} ({fw.model}) - {fw.ip_address}{fw.ha_state ? ` [${fw.ha_state}]` : ''}"
								>
									<div class="firewall-status" style="--status-color: {getFirewallStatusColor(fw)}">
										{#if fw.connected}
											<Wifi size={12} />
										{:else}
											<WifiOff size={12} />
										{/if}
									</div>
									<div class="firewall-info">
										<span class="firewall-hostname">{fw.hostname}</span>
										<span class="firewall-meta">
											{fw.model}
											{#if fw.ha_state}
												<span class="ha-badge" class:active={fw.ha_state === 'active'} class:passive={fw.ha_state === 'passive'}>
													{fw.ha_state}
												</span>
											{/if}
										</span>
									</div>
								</a>
							{/each}
						{/if}
					</div>
				{/if}
			</div>
		{:else if !sidebarCollapsed}
			<!-- Panorama Not Configured Notice -->
			<div class="nav-section links-section panorama-notice">
				<span class="nav-label" transition:fade={{ duration: 150 }}>Managed Firewalls</span>
				<div class="panorama-not-configured">
					<Shield size={16} />
					<span>Configure Panorama API in Connection Matrix to show managed firewalls</span>
				</div>
			</div>
		{/if}

		</div>
		<!-- End Scrollable Content -->

		<!-- Collapse Toggle -->
		<button class="collapse-toggle" onclick={toggleSidebar} aria-label="Toggle sidebar">
			{#if sidebarCollapsed}
				<ChevronRight size={16} />
			{:else}
				<ChevronLeft size={16} />
			{/if}
		</button>

		<!-- Racing Light -->
		<div class="sidebar-racing-light"></div>
	</nav>

	<!-- Main Content -->
	<main class="main-content" class:sidebar-open={executionState.isOpen}>
		<div class="content-wrapper">
			<ErrorBoundary>
				{@render children()}
			</ErrorBoundary>
		</div>
	</main>

	<!-- Execution Sidebar -->
	<ExecutionSidebar />

	<!-- Toast Notifications -->
	<ToastContainer />

	<!-- Keyboard Shortcuts Help -->
	<KeyboardShortcutsHelp />

	<!-- Lock Screen (when app is locked) -->
	<LockScreen />
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Custom Title Bar
	   ═══════════════════════════════════════════════════════════════════════════ */

	.custom-titlebar {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		height: 38px;
		display: flex;
		align-items: center;
		justify-content: space-between;
		background: linear-gradient(180deg,
			color-mix(in srgb, var(--bg-primary) 98%, transparent) 0%,
			color-mix(in srgb, var(--bg-primary) 95%, transparent) 100%
		);
		border-bottom: 1px solid var(--glass-border);
		z-index: 9999;
		-webkit-app-region: drag;
		user-select: none;
	}

	.titlebar-left {
		display: flex;
		align-items: center;
		gap: 10px;
		padding-left: 12px;
		pointer-events: none;
	}

	.titlebar-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		background: linear-gradient(135deg,
			var(--neon-cyan-glow) 0%,
			var(--neon-violet-glow) 100%
		);
		border: 1px solid var(--glass-border-hover);
		border-radius: 6px;
		color: var(--neon-cyan);
		box-shadow: var(--shadow-neon-cyan-sm);
	}

	.titlebar-text {
		display: flex;
		align-items: baseline;
		gap: 12px;
	}

	.titlebar-name {
		font-size: 14px;
		font-weight: 700;
		letter-spacing: 0.12em;
		animation: vortexColorCycle 6s ease-in-out infinite;
	}

	@keyframes vortexColorCycle {
		0%, 100% {
			color: var(--theme-title-start, var(--neon-violet, #bf00ff));
			text-shadow: 0 0 12px var(--theme-secondary-glow, rgba(191, 0, 255, 0.6));
		}
		50% {
			color: var(--theme-title-end, var(--neon-cyan, #00f5ff));
			text-shadow: 0 0 12px var(--theme-primary-glow, rgba(0, 245, 255, 0.6));
		}
	}

	.titlebar-divider {
		width: 1px;
		height: 14px;
		background: var(--glass-border-hover);
	}

	.titlebar-subtitle {
		font-size: 11px;
		font-weight: 500;
		color: var(--neon-cyan);
		opacity: 0.6;
		letter-spacing: 0.01em;
	}

	.titlebar-controls {
		display: flex;
		align-items: center;
		height: 100%;
		-webkit-app-region: no-drag;
	}

	.titlebar-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 46px;
		height: 100%;
		background: transparent;
		border: none;
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.titlebar-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: var(--text-primary, #fff);
	}

	.titlebar-btn.close:hover {
		background: #e81123;
		color: #fff;
	}

	/* Titlebar Racing Light */
	.titlebar-racing-light {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		overflow: hidden;
		pointer-events: none;
	}

	.titlebar-racing-light::before {
		content: '';
		position: absolute;
		width: 150px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.4)) 20%,
			var(--theme-racing-primary, var(--neon-cyan, #00f5ff)) 50%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.4)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 15px var(--theme-primary-glow, rgba(0, 245, 255, 0.9)),
			0 0 30px var(--theme-primary-glow, rgba(0, 245, 255, 0.5));
		animation: titlebarRaceRight 6s ease-in-out infinite;
	}

	.titlebar-racing-light::after {
		content: '';
		position: absolute;
		width: 100px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.4)) 20%,
			var(--theme-racing-secondary, var(--neon-violet, #bf00ff)) 50%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.4)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 15px var(--theme-secondary-glow, rgba(191, 0, 255, 0.9)),
			0 0 30px var(--theme-secondary-glow, rgba(191, 0, 255, 0.5));
		animation: titlebarRaceLeft 6s ease-in-out infinite 3s;
	}

	@keyframes titlebarRaceRight {
		0% {
			left: -150px;
			opacity: 0;
		}
		5% {
			opacity: 1;
		}
		95% {
			opacity: 1;
		}
		100% {
			left: 100%;
			opacity: 0;
		}
	}

	@keyframes titlebarRaceLeft {
		0% {
			right: -100px;
			left: auto;
			opacity: 0;
		}
		5% {
			opacity: 1;
		}
		95% {
			opacity: 1;
		}
		100% {
			right: 100%;
			left: auto;
			opacity: 0;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Fluid Neon Border Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.neon-border-container {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 9998;
		overflow: hidden;
	}

	.neon-border {
		position: absolute;
		background: transparent;
	}

	.neon-border-top,
	.neon-border-bottom {
		left: 0;
		right: 0;
		height: 2px;
	}

	.neon-border-left,
	.neon-border-right {
		top: 0;
		bottom: 0;
		width: 2px;
	}

	.neon-border-top { top: 0; }
	.neon-border-bottom { bottom: 0; }
	.neon-border-left { left: 0; }
	.neon-border-right { right: 0; }

	/* Fluid light traveling effect - Top */
	.neon-border-top::before {
		content: '';
		position: absolute;
		width: 200px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 20%,
			var(--theme-racing-primary, var(--neon-cyan, #00f5ff)) 50%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-primary-glow, rgba(0, 245, 255, 0.8)),
			0 0 40px var(--theme-primary-glow, rgba(0, 245, 255, 0.4));
		animation: fluidLightTop 8s ease-in-out infinite;
	}

	.neon-border-top::after {
		content: '';
		position: absolute;
		width: 120px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 20%,
			var(--theme-racing-secondary, var(--neon-violet, #bf00ff)) 50%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-secondary-glow, rgba(191, 0, 255, 0.8)),
			0 0 40px var(--theme-secondary-glow, rgba(191, 0, 255, 0.4));
		animation: fluidLightTop 8s ease-in-out infinite 2s;
	}

	/* Fluid light traveling effect - Right */
	.neon-border-right::before {
		content: '';
		position: absolute;
		width: 100%;
		height: 200px;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 20%,
			var(--theme-racing-primary, var(--neon-cyan, #00f5ff)) 50%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-primary-glow, rgba(0, 245, 255, 0.8)),
			0 0 40px var(--theme-primary-glow, rgba(0, 245, 255, 0.4));
		animation: fluidLightRight 8s ease-in-out infinite 2s;
	}

	.neon-border-right::after {
		content: '';
		position: absolute;
		width: 100%;
		height: 120px;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-accent, rgba(0, 255, 170, 0.3)) 20%,
			var(--theme-accent, var(--neon-electric, #00ffaa)) 50%,
			var(--theme-accent, rgba(0, 255, 170, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-accent, rgba(0, 255, 170, 0.8)),
			0 0 40px var(--theme-accent, rgba(0, 255, 170, 0.4));
		animation: fluidLightRight 8s ease-in-out infinite 4s;
	}

	/* Fluid light traveling effect - Bottom */
	.neon-border-bottom::before {
		content: '';
		position: absolute;
		width: 200px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 20%,
			var(--theme-racing-secondary, var(--neon-violet, #bf00ff)) 50%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-secondary-glow, rgba(191, 0, 255, 0.8)),
			0 0 40px var(--theme-secondary-glow, rgba(191, 0, 255, 0.4));
		animation: fluidLightBottom 8s ease-in-out infinite 4s;
	}

	.neon-border-bottom::after {
		content: '';
		position: absolute;
		width: 150px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 20%,
			var(--theme-racing-primary, var(--neon-cyan, #00f5ff)) 50%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-primary-glow, rgba(0, 245, 255, 0.8)),
			0 0 40px var(--theme-primary-glow, rgba(0, 245, 255, 0.4));
		animation: fluidLightBottom 8s ease-in-out infinite 6s;
	}

	/* Fluid light traveling effect - Left */
	.neon-border-left::before {
		content: '';
		position: absolute;
		width: 100%;
		height: 200px;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-accent, rgba(0, 255, 170, 0.3)) 20%,
			var(--theme-accent, var(--neon-electric, #00ffaa)) 50%,
			var(--theme-accent, rgba(0, 255, 170, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-accent, rgba(0, 255, 170, 0.8)),
			0 0 40px var(--theme-accent, rgba(0, 255, 170, 0.4));
		animation: fluidLightLeft 8s ease-in-out infinite 6s;
	}

	.neon-border-left::after {
		content: '';
		position: absolute;
		width: 100%;
		height: 120px;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 20%,
			var(--theme-racing-secondary, var(--neon-violet, #bf00ff)) 50%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow:
			0 0 20px var(--theme-secondary-glow, rgba(191, 0, 255, 0.8)),
			0 0 40px var(--theme-secondary-glow, rgba(191, 0, 255, 0.4));
		animation: fluidLightLeft 8s ease-in-out infinite;
	}

	/* Fluid animation keyframes - smooth sinusoidal movement */
	@keyframes fluidLightTop {
		0% {
			left: -200px;
			opacity: 0;
		}
		10% {
			opacity: 1;
		}
		90% {
			opacity: 1;
		}
		100% {
			left: 100%;
			opacity: 0;
		}
	}

	@keyframes fluidLightRight {
		0% {
			top: -200px;
			opacity: 0;
		}
		10% {
			opacity: 1;
		}
		90% {
			opacity: 1;
		}
		100% {
			top: 100%;
			opacity: 0;
		}
	}

	@keyframes fluidLightBottom {
		0% {
			right: -200px;
			left: auto;
			opacity: 0;
		}
		10% {
			opacity: 1;
		}
		90% {
			opacity: 1;
		}
		100% {
			right: 100%;
			left: auto;
			opacity: 0;
		}
	}

	@keyframes fluidLightLeft {
		0% {
			bottom: -200px;
			top: auto;
			opacity: 0;
		}
		10% {
			opacity: 1;
		}
		90% {
			opacity: 1;
		}
		100% {
			bottom: 100%;
			top: auto;
			opacity: 0;
		}
	}

	/* Corner glow accents */
	.neon-border-container::before,
	.neon-border-container::after {
		content: '';
		position: absolute;
		width: 100px;
		height: 100px;
		border-radius: 50%;
		filter: blur(40px);
		opacity: 0.3;
		animation: cornerPulse 4s ease-in-out infinite;
	}

	.neon-border-container::before {
		top: -50px;
		left: -50px;
		background: var(--theme-racing-primary, var(--neon-cyan, #00f5ff));
	}

	.neon-border-container::after {
		bottom: -50px;
		right: -50px;
		background: var(--theme-racing-secondary, var(--neon-violet, #bf00ff));
		animation-delay: 2s;
	}

	@keyframes cornerPulse {
		0%, 100% {
			opacity: 0.2;
			transform: scale(1);
		}
		50% {
			opacity: 0.4;
			transform: scale(1.2);
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   App Layout
	   ═══════════════════════════════════════════════════════════════════════════ */

	.app-layout {
		display: flex;
		height: 100vh;
		padding-top: 38px; /* Account for custom title bar */
		background: var(--bg-primary, #0a0e1a);
		opacity: 0;
		transition: opacity 0.4s ease;
		overflow: hidden;
	}

	.app-layout.ready {
		opacity: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Sidebar
	   ═══════════════════════════════════════════════════════════════════════════ */

	.sidebar {
		position: relative;
		width: 260px;
		height: calc(100vh - 38px);
		display: flex;
		flex-direction: column;
		background: var(--glass-bg, rgba(10, 15, 30, 0.85));
		border-right: 1px solid var(--glass-border, rgba(0, 245, 255, 0.1));
		backdrop-filter: blur(20px);
		-webkit-backdrop-filter: blur(20px);
		transition: width 0.3s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
		z-index: 100;
		overflow: hidden;
	}

	.app-layout.collapsed .sidebar {
		width: 72px;
	}

	/* Sidebar Glow Line */
	.sidebar-glow-line {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, 
			var(--neon-cyan, #00f5ff) 0%, 
			var(--neon-violet, #bf00ff) 50%,
			var(--neon-cyan, #00f5ff) 100%
		);
		opacity: 0.8;
	}

	/* Sidebar Header */
	.sidebar-header {
		padding: var(--space-4);
		border-bottom: 1px solid var(--border-secondary);
	}

	.logo {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		text-decoration: none;
		padding: var(--space-2);
		border-radius: var(--radius-lg);
		transition: all 0.3s ease;
	}

	.logo:hover {
		background: var(--bg-hover);
	}

	.logo-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: linear-gradient(135deg,
			var(--neon-cyan-glow) 0%,
			var(--neon-violet-glow) 100%
		);
		border: 1px solid var(--glass-border-hover);
		border-radius: var(--radius-md);
		color: var(--neon-cyan);
		flex-shrink: 0;
	}

	.logo-pulse {
		position: absolute;
		inset: -4px;
		border: 1px solid var(--neon-cyan);
		border-radius: calc(var(--radius-md) + 4px);
		opacity: 0;
		animation: logoPulse 3s ease-in-out infinite;
	}

	@keyframes logoPulse {
		0%, 100% { 
			transform: scale(1);
			opacity: 0;
		}
		50% {
			transform: scale(1.1);
			opacity: 0.3;
		}
	}

	.logo-text {
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
		min-width: 0;
	}

	.logo-name {
		font-size: var(--text-lg);
		font-weight: 700;
		letter-spacing: 0.15em;
		white-space: nowrap;
		animation: vortexColorCycle 6s ease-in-out infinite;
	}

	.logo-tagline {
		font-size: var(--text-xs);
		color: var(--neon-cyan, #00f5ff);
		opacity: 0.6;
		white-space: nowrap;
	}

	/* Scrollable Sidebar Content */
	.sidebar-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		overflow-x: hidden;
		scrollbar-width: thin;
		scrollbar-color: var(--neon-cyan-glow) transparent;
	}

	.sidebar-scroll::-webkit-scrollbar {
		width: 6px;
	}

	.sidebar-scroll::-webkit-scrollbar-track {
		background: transparent;
	}

	.sidebar-scroll::-webkit-scrollbar-thumb {
		background: var(--neon-cyan-glow);
		border-radius: 3px;
	}

	.sidebar-scroll::-webkit-scrollbar-thumb:hover {
		background: var(--neon-cyan);
	}

	/* Navigation Section */
	.nav-section {
		padding: var(--space-4);
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.nav-label {
		font-size: var(--text-xs);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.08em;
		color: var(--neon-violet);
		text-shadow: 0 0 10px var(--neon-violet-glow);
		padding: 0 var(--space-2);
		margin-bottom: var(--space-1);
		position: relative;
		overflow: hidden;
	}

	.nav-label::after {
		content: '';
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--neon-cyan-glow) 50%,
			transparent 100%
		);
		animation: shimmerLabel 5s ease-in-out infinite;
	}

	@keyframes shimmerLabel {
		0%, 85% {
			left: -100%;
			opacity: 0;
		}
		90% {
			opacity: 1;
		}
		95% {
			opacity: 1;
		}
		100% {
			left: 100%;
			opacity: 0;
		}
	}

	.nav-items {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.nav-item {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3);
		border-radius: var(--radius-lg);
		color: var(--text-secondary);
		text-decoration: none;
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
		opacity: 0;
		animation: navItemIn 0.4s var(--ease-luxury) forwards;
	}

	@keyframes navItemIn {
		from {
			opacity: 0;
			transform: translateX(-10px);
		}
		to {
			opacity: 1;
			transform: translateX(0);
		}
	}

	.nav-item:hover {
		background: var(--bg-hover);
		color: var(--neon-cyan);
	}

	.nav-item.active {
		background: var(--bg-active);
		color: var(--neon-cyan);
	}

	.nav-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: var(--border-tertiary);
		border-radius: var(--radius-md);
		flex-shrink: 0;
		transition: all 0.3s ease;
	}

	.nav-item:hover .nav-icon,
	.nav-item.active .nav-icon {
		background: var(--bg-selected);
		box-shadow: var(--shadow-neon-cyan-sm);
	}

	.nav-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
		min-width: 0;
	}

	.nav-text {
		font-size: var(--text-sm);
		font-weight: 500;
		white-space: nowrap;
	}

	.nav-hint {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		white-space: nowrap;
	}

	.nav-item.active .nav-hint {
		color: var(--neon-cyan-glow);
	}

	/* Active Indicator */
	.active-indicator {
		position: absolute;
		left: 0;
		top: 50%;
		transform: translateY(-50%);
		width: 3px;
		height: 24px;
		background: var(--neon-cyan);
		border-radius: 0 var(--radius-full) var(--radius-full) 0;
		box-shadow: var(--shadow-neon-cyan-sm);
	}

	.active-glow {
		position: absolute;
		inset: 0;
		background: radial-gradient(
			ellipse at left center,
			var(--neon-cyan-glow) 0%,
			transparent 70%
		);
		pointer-events: none;
	}

	/* Execution Toggle Button */
	.execution-toggle {
		width: 100%;
		border: none;
		cursor: pointer;
		text-align: left;
	}

	.execution-toggle.executing .nav-icon {
		color: var(--color-success);
		background: var(--color-success-bg);
		box-shadow: 0 0 15px color-mix(in srgb, var(--color-success) 30%, transparent);
	}

	.nav-icon.pulse {
		animation: executingPulse 1.5s ease-in-out infinite;
	}

	@keyframes executingPulse {
		0%, 100% {
			box-shadow: 0 0 10px color-mix(in srgb, var(--color-success) 20%, transparent);
		}
		50% {
			box-shadow: 0 0 20px color-mix(in srgb, var(--color-success) 50%, transparent);
		}
	}

	.executing-indicator {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 8px;
		height: 8px;
		background: var(--neon-electric, #00ffaa);
		border-radius: 50%;
		box-shadow: 0 0 8px var(--neon-electric, #00ffaa);
		animation: executingBlink 1s ease-in-out infinite;
	}

	@keyframes executingBlink {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.4; }
	}

	/* Sidebar Spacer */
	.sidebar-spacer {
		flex: 1;
	}

	/* Links Section */
	.links-section {
		border-top: 1px solid var(--border-secondary);
		padding-top: var(--space-3);
		margin-top: var(--space-2);
	}

	.links-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.link-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		text-decoration: none;
		transition: all 0.2s ease;
	}

	.link-item:hover {
		color: var(--neon-cyan);
		background: var(--bg-hover);
	}

	.link-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		background: var(--border-tertiary);
		border-radius: var(--radius-sm);
		flex-shrink: 0;
		transition: all 0.2s ease;
	}

	.link-item:hover .link-icon {
		background: var(--bg-selected);
	}

	.link-text {
		font-size: var(--text-xs);
		font-weight: 500;
		white-space: nowrap;
	}

	/* Managed Firewalls Section */
	.firewalls-section {
		max-height: 300px;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.nav-label-row {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: 0 var(--space-2);
		margin-bottom: var(--space-2);
	}

	.nav-label-toggle {
		flex: 1;
		display: flex;
		align-items: center;
		gap: var(--space-2);
		background: none;
		border: none;
		cursor: pointer;
		padding: 0;
		color: inherit;
	}

	.nav-label-toggle .nav-label {
		margin: 0;
		padding: 0;
	}

	.firewall-count {
		font-size: 10px;
		font-weight: 600;
		padding: 2px 6px;
		background: var(--bg-selected);
		border: 1px solid var(--glass-border-hover);
		border-radius: var(--radius-full);
		color: var(--neon-cyan);
	}

	.toggle-chevron {
		color: var(--text-tertiary);
		transition: transform 0.2s ease;
	}

	.toggle-chevron.rotated {
		transform: rotate(-90deg);
	}

	.refresh-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: var(--border-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-sm);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.refresh-btn:hover:not(:disabled) {
		background: var(--bg-active);
		border-color: var(--glass-border-hover);
		color: var(--neon-cyan);
	}

	.refresh-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.refresh-btn :global(.spinning) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	.collapsed-firewalls-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		padding: var(--space-2);
		background: var(--border-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.collapsed-firewalls-btn:hover {
		background: var(--bg-active);
		color: var(--neon-cyan);
	}

	.firewalls-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		overflow-y: auto;
		max-height: 220px;
		padding-right: 4px;
	}

	.firewalls-loading,
	.firewalls-error,
	.firewalls-empty {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3);
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.firewalls-loading :global(.spinning) {
		animation: spin 1s linear infinite;
	}

	.firewalls-error {
		color: var(--color-error);
	}

	.firewall-item {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-md);
		text-decoration: none;
		transition: all 0.2s ease;
		background: var(--border-tertiary);
		border: 1px solid transparent;
	}

	.firewall-item:hover {
		background: var(--bg-hover);
		border-color: var(--glass-border);
	}

	.firewall-item.disconnected {
		opacity: 0.6;
	}

	.firewall-status {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: color-mix(in srgb, var(--status-color) 20%, transparent);
		border-radius: var(--radius-sm);
		color: var(--status-color);
		flex-shrink: 0;
	}

	.firewall-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 1px;
		min-width: 0;
	}

	.firewall-hostname {
		font-size: var(--text-xs);
		font-weight: 500;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.firewall-meta {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: 10px;
		color: var(--text-tertiary);
	}

	.ha-badge {
		padding: 1px 4px;
		border-radius: 3px;
		font-weight: 600;
		text-transform: uppercase;
		font-size: 8px;
	}

	.ha-badge.active {
		background: var(--color-success-bg);
		color: var(--color-success);
	}

	.ha-badge.passive {
		background: var(--color-warning-bg);
		color: var(--color-warning);
	}

	/* CNTRL Platform Section */
	.nav-item.cntrl-platform {
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--neon-violet) 8%, transparent) 0%,
			color-mix(in srgb, var(--neon-cyan) 5%, transparent) 100%
		);
		border: 1px solid color-mix(in srgb, var(--neon-violet) 20%, transparent);
	}

	.nav-item.cntrl-platform:hover {
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--neon-violet) 15%, transparent) 0%,
			color-mix(in srgb, var(--neon-cyan) 10%, transparent) 100%
		);
		border-color: color-mix(in srgb, var(--neon-violet) 40%, transparent);
	}

	.nav-item.cntrl-platform .nav-icon.cntrl-icon {
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--neon-violet) 25%, transparent) 0%,
			color-mix(in srgb, var(--neon-cyan) 15%, transparent) 100%
		);
		color: var(--neon-violet);
		box-shadow: 0 0 12px var(--neon-violet-glow);
	}

	.nav-item.cntrl-platform:hover .nav-icon.cntrl-icon {
		box-shadow: var(--shadow-neon-violet-md);
	}

	.nav-item.cntrl-platform .nav-text {
		background: var(--gradient-primary);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.cntrl-platform.active {
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--neon-violet) 20%, transparent) 0%,
			color-mix(in srgb, var(--neon-cyan) 12%, transparent) 100%
		);
		border-color: color-mix(in srgb, var(--neon-violet) 50%, transparent);
	}

	.nav-item.cntrl-platform.active .active-indicator {
		background: var(--neon-violet, #bf00ff);
		box-shadow: 0 0 10px var(--neon-violet, #bf00ff);
	}

	/* GHOST SSH Platform Section */
	.nav-item.ghost-platform {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.08) 0%,
			rgba(179, 136, 255, 0.05) 100%
		);
		border: 1px solid rgba(0, 229, 255, 0.2);
	}

	.nav-item.ghost-platform:hover {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.15) 0%,
			rgba(179, 136, 255, 0.1) 100%
		);
		border-color: rgba(0, 229, 255, 0.4);
	}

	.nav-item.ghost-platform .nav-icon.ghost-icon {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.25) 0%,
			rgba(179, 136, 255, 0.15) 100%
		);
		color: #00E5FF;
		box-shadow: 0 0 12px rgba(0, 229, 255, 0.3);
	}

	.nav-item.ghost-platform:hover .nav-icon.ghost-icon {
		box-shadow: 0 0 20px rgba(0, 229, 255, 0.5);
	}

	.nav-item.ghost-platform .nav-text {
		background: linear-gradient(90deg,
			#00E5FF 0%,
			#B388FF 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.ghost-platform.active {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.2) 0%,
			rgba(179, 136, 255, 0.12) 100%
		);
		border-color: rgba(0, 229, 255, 0.5);
	}

	.nav-item.ghost-platform.active .active-indicator {
		background: #00E5FF;
		box-shadow: 0 0 10px #00E5FF;
	}

	/* GHOSTSUITE Platform Section */
	.nav-item.ghostsuite-platform {
		background: linear-gradient(135deg,
			rgba(0, 255, 170, 0.08) 0%,
			rgba(0, 245, 255, 0.05) 100%
		);
		border: 1px solid rgba(0, 255, 170, 0.2);
	}

	.nav-item.ghostsuite-platform:hover {
		background: linear-gradient(135deg,
			rgba(0, 255, 170, 0.15) 0%,
			rgba(0, 245, 255, 0.1) 100%
		);
		border-color: rgba(0, 255, 170, 0.4);
	}

	.nav-item.ghostsuite-platform .nav-icon.ghostsuite-icon {
		background: linear-gradient(135deg,
			rgba(0, 255, 170, 0.25) 0%,
			rgba(0, 245, 255, 0.15) 100%
		);
		color: var(--neon-electric, #00ffaa);
		box-shadow: 0 0 12px rgba(0, 255, 170, 0.3);
	}

	.nav-item.ghostsuite-platform:hover .nav-icon.ghostsuite-icon {
		box-shadow: 0 0 20px rgba(0, 255, 170, 0.5);
	}

	.nav-item.ghostsuite-platform .nav-text {
		background: linear-gradient(90deg,
			var(--neon-electric, #00ffaa) 0%,
			var(--neon-cyan, #00f5ff) 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.ghostsuite-platform.active {
		background: linear-gradient(135deg,
			rgba(0, 255, 170, 0.2) 0%,
			rgba(0, 245, 255, 0.12) 100%
		);
		border-color: rgba(0, 255, 170, 0.5);
	}

	.nav-item.ghostsuite-platform.active .active-indicator.ghostsuite-indicator {
		background: var(--neon-electric, #00ffaa);
		box-shadow: 0 0 10px var(--neon-electric, #00ffaa);
	}

	.nav-item.ghostsuite-platform .active-glow.ghostsuite-glow {
		background: radial-gradient(
			ellipse at left center,
			rgba(0, 255, 170, 0.1) 0%,
			transparent 70%
		);
	}

	/* Panorama Not Configured Notice */
	.panorama-notice {
		border-top: 1px solid rgba(0, 245, 255, 0.08);
	}

	.panorama-not-configured {
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		padding: var(--space-3);
		background: rgba(255, 255, 255, 0.02);
		border: 1px dashed rgba(255, 255, 255, 0.1);
		border-radius: var(--radius-md);
		font-size: 10px;
		color: var(--text-tertiary);
		line-height: 1.4;
	}

	.panorama-not-configured :global(svg) {
		flex-shrink: 0;
		margin-top: 1px;
		opacity: 0.5;
	}

	/* Collapse Toggle */
	.collapse-toggle {
		position: absolute;
		right: -12px;
		top: 50%;
		transform: translateY(-50%);
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: var(--bg-secondary);
		border: 1px solid var(--glass-border);
		border-radius: 50%;
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.3s ease;
		z-index: 10;
	}

	.collapse-toggle:hover {
		background: var(--bg-active);
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
		box-shadow: var(--shadow-neon-cyan-sm);
	}

	/* Sidebar Racing Light */
	.sidebar-racing-light {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		overflow: hidden;
	}

	.sidebar-racing-light::before {
		content: '';
		position: absolute;
		width: 50%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-racing-secondary, var(--neon-violet, #bf00ff)) 50%,
			transparent 100%
		);
		box-shadow: 0 0 10px var(--theme-racing-secondary, var(--neon-violet));
		animation: sidebarRace 6s ease-in-out infinite;
	}

	@keyframes sidebarRace {
		0%, 100% { left: -50%; opacity: 0; }
		20%, 80% { opacity: 1; }
		50% { left: 100%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Main Content
	   ═══════════════════════════════════════════════════════════════════════════ */

	.main-content {
		flex: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		position: relative;
		transition: margin-right 0.4s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.main-content.sidebar-open {
		margin-right: 436px;
	}

	.content-wrapper {
		flex: 1;
		min-height: 0;
		padding: var(--space-6);
		overflow-y: auto;
		overflow-x: hidden;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1200px) {
		.sidebar {
			width: 72px;
		}

		.logo-text,
		.nav-content,
		.nav-label,
		.link-text {
			display: none;
		}

		.collapse-toggle {
			display: none;
		}

		.sidebar-header {
			padding: var(--space-3);
		}

		.logo {
			justify-content: center;
		}

		.nav-section {
			padding: var(--space-3);
		}

		.nav-item {
			justify-content: center;
		}

		.link-item {
			justify-content: center;
			padding: var(--space-2);
		}
	}

	@media (max-width: 768px) {
		.sidebar {
			position: fixed;
			left: 0;
			top: 0;
			bottom: 0;
			transform: translateX(-100%);
			transition: transform 0.3s ease;
			z-index: 1000;
		}

		.sidebar:hover,
		.sidebar:focus-within {
			transform: translateX(0);
		}

		.content-wrapper {
			padding: var(--space-4);
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.app-layout,
		.sidebar,
		.nav-item {
			transition: none;
			animation: none;
			opacity: 1;
			transform: none;
		}

		.logo-pulse,
		.sidebar-racing-light::before,
		.titlebar-racing-light::before,
		.titlebar-racing-light::after,
		.neon-border-top::before,
		.neon-border-top::after,
		.neon-border-right::before,
		.neon-border-right::after,
		.neon-border-bottom::before,
		.neon-border-bottom::after,
		.neon-border-left::before,
		.neon-border-left::after,
		.neon-border-container::before,
		.neon-border-container::after {
			animation: none;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Vortex Section Styling
	   ═══════════════════════════════════════════════════════════════════════════ */

	.vortex-section {
		background: linear-gradient(180deg,
			rgba(191, 0, 255, 0.05) 0%,
			rgba(0, 245, 255, 0.03) 100%
		);
		border-bottom: 1px solid rgba(191, 0, 255, 0.15);
		margin-bottom: var(--space-2);
	}

	.vortex-label {
		background: linear-gradient(90deg,
			var(--neon-violet, #bf00ff) 0%,
			var(--neon-cyan, #00f5ff) 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 700;
		text-shadow: none;
	}

	.nav-item.vortex-item:hover .nav-icon {
		background: rgba(191, 0, 255, 0.2);
		box-shadow: 0 0 15px rgba(191, 0, 255, 0.3);
	}

	.nav-item.vortex-item.active .nav-icon {
		background: rgba(191, 0, 255, 0.25);
		box-shadow: 0 0 20px rgba(191, 0, 255, 0.4);
		color: var(--neon-violet, #bf00ff);
	}

	.active-indicator.vortex-indicator {
		background: linear-gradient(180deg,
			var(--neon-violet, #bf00ff) 0%,
			var(--neon-cyan, #00f5ff) 100%
		);
		box-shadow: 0 0 12px var(--neon-violet, #bf00ff);
	}

	.active-glow.vortex-glow {
		background: radial-gradient(
			ellipse at left center,
			rgba(191, 0, 255, 0.15) 0%,
			transparent 70%
		);
	}

	/* Tactical Engineer Section Styling */
	.tactical-section {
		border-top: 1px solid rgba(255, 0, 128, 0.15);
		padding-top: var(--space-3);
		background: linear-gradient(180deg,
			rgba(255, 0, 128, 0.03) 0%,
			transparent 100%
		);
	}

	.tactical-label {
		color: var(--neon-violet, #bf00ff);
		text-shadow: 0 0 10px rgba(191, 0, 255, 0.4);
	}

	/* Tactical Engineer Items - Fuchsia/Magenta Theme */
	.nav-item.tactical-item {
		background: linear-gradient(135deg,
			rgba(224, 64, 251, 0.08) 0%,
			rgba(234, 128, 252, 0.05) 100%
		);
		border: 1px solid rgba(224, 64, 251, 0.2);
	}

	.nav-item.tactical-item:hover {
		background: linear-gradient(135deg,
			rgba(224, 64, 251, 0.15) 0%,
			rgba(234, 128, 252, 0.1) 100%
		);
		border-color: rgba(224, 64, 251, 0.4);
	}

	.nav-item.tactical-item .nav-icon.tactical-icon {
		background: linear-gradient(135deg,
			rgba(224, 64, 251, 0.25) 0%,
			rgba(234, 128, 252, 0.15) 100%
		);
		color: #E040FB;
		box-shadow: 0 0 12px rgba(224, 64, 251, 0.3);
	}

	.nav-item.tactical-item:hover .nav-icon.tactical-icon {
		box-shadow: 0 0 20px rgba(224, 64, 251, 0.5);
	}

	.nav-item.tactical-item .nav-text {
		background: linear-gradient(90deg,
			#E040FB 0%,
			#EA80FC 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.tactical-item.active {
		background: linear-gradient(135deg,
			rgba(224, 64, 251, 0.2) 0%,
			rgba(234, 128, 252, 0.12) 100%
		);
		border-color: rgba(224, 64, 251, 0.5);
	}

	.nav-item.tactical-item.active .active-indicator.tactical-indicator {
		background: #E040FB;
		box-shadow: 0 0 10px #E040FB;
	}

	.nav-item.tactical-item.active .active-glow.tactical-glow {
		background: radial-gradient(ellipse at left, rgba(224, 64, 251, 0.15), transparent 70%);
	}

	/* EKLIPSE Section Styling */
	.eklipse-section {
		border-top: 1px solid rgba(0, 255, 136, 0.15);
		padding-top: var(--space-3);
		background: linear-gradient(180deg,
			rgba(0, 255, 136, 0.03) 0%,
			transparent 100%
		);
	}

	.eklipse-label {
		color: var(--neon-violet);
		text-shadow: 0 0 10px rgba(179, 136, 255, 0.5);
		letter-spacing: 0.15em;
		font-weight: 700;
	}

	.nav-item.eklipse-item {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.08) 0%,
			rgba(179, 136, 255, 0.05) 100%
		);
		border: 1px solid rgba(0, 229, 255, 0.2);
	}

	.nav-item.eklipse-item:hover {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.15) 0%,
			rgba(179, 136, 255, 0.1) 100%
		);
		border-color: rgba(0, 229, 255, 0.4);
	}

	.nav-item.eklipse-item .nav-icon.eklipse-icon {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.25) 0%,
			rgba(179, 136, 255, 0.15) 100%
		);
		color: #00E5FF;
		box-shadow: 0 0 12px rgba(0, 229, 255, 0.3);
	}

	.nav-item.eklipse-item:hover .nav-icon.eklipse-icon {
		box-shadow: 0 0 20px rgba(0, 229, 255, 0.5);
	}

	.nav-item.eklipse-item .nav-text {
		background: linear-gradient(90deg,
			#00E5FF 0%,
			#B388FF 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.eklipse-item.active {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.2) 0%,
			rgba(179, 136, 255, 0.12) 100%
		);
		border-color: rgba(0, 229, 255, 0.5);
	}

	.nav-item.eklipse-item.active .active-indicator.eklipse-indicator {
		background: #00E5FF;
		box-shadow: 0 0 10px #00E5FF;
	}

	.nav-item.eklipse-item.active .active-glow.eklipse-glow {
		background: radial-gradient(ellipse at left, rgba(0, 229, 255, 0.15), transparent 70%);
	}

	/* OMNIS Section Styling */
	.nav-item.omnis-item {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.08) 0%,
			rgba(179, 136, 255, 0.05) 100%
		);
		border: 1px solid rgba(0, 229, 255, 0.2);
	}

	.nav-item.omnis-item:hover {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.15) 0%,
			rgba(179, 136, 255, 0.1) 100%
		);
		border-color: rgba(0, 229, 255, 0.4);
	}

	.nav-item.omnis-item .nav-icon.omnis-icon {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.25) 0%,
			rgba(179, 136, 255, 0.15) 100%
		);
		color: #00E5FF;
		box-shadow: 0 0 12px rgba(0, 229, 255, 0.3);
	}

	.nav-item.omnis-item:hover .nav-icon.omnis-icon {
		box-shadow: 0 0 20px rgba(0, 229, 255, 0.5);
	}

	.nav-item.omnis-item .nav-text {
		background: linear-gradient(90deg,
			#00E5FF 0%,
			#B388FF 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.omnis-item.active {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.2) 0%,
			rgba(179, 136, 255, 0.12) 100%
		);
		border-color: rgba(0, 229, 255, 0.5);
	}

	.nav-item.omnis-item.active .active-indicator.omnis-indicator {
		background: #00E5FF;
		box-shadow: 0 0 10px #00E5FF;
	}

	.nav-item.omnis-item.active .active-glow.omnis-glow {
		background: radial-gradient(ellipse at left, rgba(0, 229, 255, 0.15), transparent 70%);
	}

	/* Utilities Platform Section */
	.nav-item.utilities-platform {
		background: linear-gradient(135deg,
			rgba(255, 170, 0, 0.08) 0%,
			rgba(255, 100, 0, 0.05) 100%
		);
		border: 1px solid rgba(255, 170, 0, 0.2);
	}

	.nav-item.utilities-platform:hover {
		background: linear-gradient(135deg,
			rgba(255, 170, 0, 0.15) 0%,
			rgba(255, 100, 0, 0.1) 100%
		);
		border-color: rgba(255, 170, 0, 0.4);
	}

	.nav-item.utilities-platform .nav-icon.utilities-icon {
		background: linear-gradient(135deg,
			rgba(255, 170, 0, 0.25) 0%,
			rgba(255, 100, 0, 0.15) 100%
		);
		color: #ffaa00;
		box-shadow: 0 0 12px rgba(255, 170, 0, 0.3);
	}

	.nav-item.utilities-platform:hover .nav-icon.utilities-icon {
		box-shadow: 0 0 20px rgba(255, 170, 0, 0.5);
	}

	.nav-item.utilities-platform .nav-text {
		background: linear-gradient(90deg,
			#ffaa00 0%,
			#ff6400 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.utilities-platform.active {
		background: linear-gradient(135deg,
			rgba(255, 170, 0, 0.2) 0%,
			rgba(255, 100, 0, 0.12) 100%
		);
		border-color: rgba(255, 170, 0, 0.5);
	}

	.nav-item.utilities-platform.active .active-indicator.utilities-indicator {
		background: #ffaa00;
		box-shadow: 0 0 10px #ffaa00;
	}

	.nav-item.utilities-platform .active-glow.utilities-glow {
		background: radial-gradient(
			ellipse at left center,
			rgba(255, 170, 0, 0.1) 0%,
			transparent 70%
		);
	}

	/* Omnis-style Items (Cyan/Violet) - PA-DIAG, Tech Analyzer, Connection Manager, Zone Mapr */
	.nav-item.padiag-item,
	.nav-item.techanalyzer-item,
	.nav-item.connmgr-item,
	.nav-item.zonemapr-item {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.08) 0%,
			rgba(179, 136, 255, 0.05) 100%
		);
		border: 1px solid rgba(0, 229, 255, 0.2);
	}

	.nav-item.padiag-item:hover,
	.nav-item.techanalyzer-item:hover,
	.nav-item.connmgr-item:hover,
	.nav-item.zonemapr-item:hover {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.15) 0%,
			rgba(179, 136, 255, 0.1) 100%
		);
		border-color: rgba(0, 229, 255, 0.4);
	}

	.nav-item.padiag-item .nav-icon.padiag-icon,
	.nav-item.techanalyzer-item .nav-icon.techanalyzer-icon,
	.nav-item.connmgr-item .nav-icon.connmgr-icon,
	.nav-item.zonemapr-item .nav-icon.zonemapr-icon {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.25) 0%,
			rgba(179, 136, 255, 0.15) 100%
		);
		color: #00E5FF;
		box-shadow: 0 0 12px rgba(0, 229, 255, 0.3);
	}

	.nav-item.padiag-item:hover .nav-icon.padiag-icon,
	.nav-item.techanalyzer-item:hover .nav-icon.techanalyzer-icon,
	.nav-item.connmgr-item:hover .nav-icon.connmgr-icon,
	.nav-item.zonemapr-item:hover .nav-icon.zonemapr-icon {
		box-shadow: 0 0 20px rgba(0, 229, 255, 0.5);
	}

	.nav-item.padiag-item .nav-text,
	.nav-item.techanalyzer-item .nav-text,
	.nav-item.connmgr-item .nav-text,
	.nav-item.zonemapr-item .nav-text {
		background: linear-gradient(90deg, #00E5FF 0%, #B388FF 100%);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		font-weight: 600;
	}

	.nav-item.padiag-item.active,
	.nav-item.techanalyzer-item.active,
	.nav-item.connmgr-item.active,
	.nav-item.zonemapr-item.active {
		background: linear-gradient(135deg,
			rgba(0, 229, 255, 0.2) 0%,
			rgba(179, 136, 255, 0.12) 100%
		);
		border-color: rgba(0, 229, 255, 0.5);
	}

	.nav-item.padiag-item.active .active-indicator.padiag-indicator,
	.nav-item.techanalyzer-item.active .active-indicator.techanalyzer-indicator,
	.nav-item.connmgr-item.active .active-indicator.connmgr-indicator,
	.nav-item.zonemapr-item.active .active-indicator.zonemapr-indicator {
		background: #00E5FF;
		box-shadow: 0 0 10px #00E5FF;
	}

	.nav-item.padiag-item.active .active-glow.padiag-glow,
	.nav-item.techanalyzer-item.active .active-glow.techanalyzer-glow,
	.nav-item.connmgr-item.active .active-glow.connmgr-glow,
	.nav-item.zonemapr-item.active .active-glow.zonemapr-glow {
		background: radial-gradient(ellipse at left, rgba(0, 229, 255, 0.15), transparent 70%);
	}
</style>