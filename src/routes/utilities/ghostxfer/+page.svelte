<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import {
		FolderSync, GitCompare, Folder, RefreshCw, Settings,
		ChevronRight, HardDrive, Server, ArrowLeftRight,
		ArrowRight, ArrowLeft, Copy, Trash2, Check, X,
		AlertTriangle, Clock, FileText, Loader2, Wifi, WifiOff, Link,
		Columns, Keyboard
	} from 'lucide-svelte';
	import GhostMascot from '$lib/components/ghostxfer/GhostMascot.svelte';
	import FileBrowser from '$lib/components/ghostxfer/FileBrowser.svelte';
	import CompareView from '$lib/components/ghostxfer/CompareView.svelte';
	import SyncView from '$lib/components/ghostxfer/SyncView.svelte';
	import MirrorView from '$lib/components/ghostxfer/MirrorView.svelte';
	import P2PView from '$lib/components/ghostxfer/P2PView.svelte';
	import HistoryView from '$lib/components/ghostxfer/HistoryView.svelte';
	import BrowserView from '$lib/components/ghostxfer/BrowserView.svelte';
	import ConnectionModal from '$lib/components/ghostxfer/ConnectionModal.svelte';
	import SettingsModal from '$lib/components/ghostxfer/SettingsModal.svelte';
	import KeyboardShortcutsModal from '$lib/components/ghostxfer/KeyboardShortcutsModal.svelte';
	import { compareStore, syncStore, appStore, connectionsStore, activeConnections, browserStore } from '$lib/components/ghostxfer/stores';
	import { initKeyboardShortcuts, registerShortcut } from '$lib/components/ghostxfer/keyboard';

	type ViewMode = 'compare' | 'sync' | 'mirror' | 'home' | 'p2p' | 'history' | 'browser';

	let currentView: ViewMode = 'home';
	let showConnectionModal = false;
	let showSettingsModal = false;
	let showKeyboardHelp = false;
	let connectionSide: 'left' | 'right' = 'left';

	// Subscribe to active connections
	$: connectionCount = $activeConnections.length;

	// Keyboard shortcuts cleanup
	let cleanupKeyboard: () => void;
	let unregisterShortcuts: (() => void)[] = [];

	onMount(() => {
		// Initialize global keyboard listener
		cleanupKeyboard = initKeyboardShortcuts();

		// Register global shortcuts
		unregisterShortcuts = [
			// F1 for keyboard help
			registerShortcut({
				key: 'F1',
				description: 'Show keyboard shortcuts',
				handler: () => showKeyboardHelp = true
			}),
			// Ctrl+, for Settings
			registerShortcut({
				key: ',',
				ctrl: true,
				description: 'Open settings',
				handler: () => showSettingsModal = true
			}),
			// Escape to close modals
			registerShortcut({
				key: 'Escape',
				description: 'Close modal',
				handler: () => {
					if (showKeyboardHelp) showKeyboardHelp = false;
					else if (showSettingsModal) showSettingsModal = false;
					else if (showConnectionModal) showConnectionModal = false;
				}
			}),
			// Navigation shortcuts (1-7 for tabs)
			registerShortcut({
				key: '1',
				alt: true,
				description: 'Go to Home',
				handler: () => setView('home')
			}),
			registerShortcut({
				key: '2',
				alt: true,
				description: 'Go to Browser',
				handler: () => setView('browser')
			}),
			registerShortcut({
				key: '3',
				alt: true,
				description: 'Go to Compare',
				handler: () => setView('compare')
			}),
			registerShortcut({
				key: '4',
				alt: true,
				description: 'Go to Sync',
				handler: () => setView('sync')
			}),
			registerShortcut({
				key: '5',
				alt: true,
				description: 'Go to Mirror',
				handler: () => setView('mirror')
			}),
			registerShortcut({
				key: '6',
				alt: true,
				description: 'Go to P2P',
				handler: () => setView('p2p')
			}),
			registerShortcut({
				key: '7',
				alt: true,
				description: 'Go to History',
				handler: () => setView('history')
			}),
		];
	});

	onDestroy(() => {
		// Cleanup keyboard shortcuts
		if (cleanupKeyboard) cleanupKeyboard();
		unregisterShortcuts.forEach(fn => fn());
	});

	function setView(view: ViewMode) {
		currentView = view;
	}

	function openConnection(side: 'left' | 'right') {
		connectionSide = side;
		showConnectionModal = true;
	}
</script>

<div class="app-container">
	<!-- Header -->
	<header class="app-header">
		<div class="header-left">
			<div class="logo-section">
				<span class="ghost-icon">👻</span>
				<span class="logo-text">
					<span class="neon-text-green">GHOST</span><span class="neon-text-cyan">XFER</span>
				</span>
			</div>
		</div>

		<nav class="header-nav">
			<button
				class="nav-btn"
				class:active={currentView === 'home'}
				on:click={() => setView('home')}
			>
				<Folder size={18} />
				<span>Home</span>
			</button>
			<button
				class="nav-btn browser-btn"
				class:active={currentView === 'browser'}
				on:click={() => setView('browser')}
			>
				<Columns size={18} />
				<span>Browser</span>
			</button>
			<button
				class="nav-btn"
				class:active={currentView === 'compare'}
				on:click={() => setView('compare')}
			>
				<GitCompare size={18} />
				<span>Compare</span>
			</button>
			<button
				class="nav-btn"
				class:active={currentView === 'sync'}
				on:click={() => setView('sync')}
			>
				<FolderSync size={18} />
				<span>Sync</span>
			</button>
			<button
				class="nav-btn"
				class:active={currentView === 'mirror'}
				on:click={() => setView('mirror')}
			>
				<Copy size={18} />
				<span>Mirror</span>
			</button>
			<button
				class="nav-btn"
				class:active={currentView === 'p2p'}
				on:click={() => setView('p2p')}
			>
				<Link size={18} />
				<span>P2P</span>
			</button>
			<button
				class="nav-btn"
				class:active={currentView === 'history'}
				on:click={() => setView('history')}
			>
				<Clock size={18} />
				<span>History</span>
			</button>
		</nav>

		<div class="header-right">
			{#if connectionCount > 0}
				<div class="connection-indicator">
					<Wifi size={16} />
					<span>{connectionCount} active</span>
				</div>
			{/if}
			<button class="icon-btn" title="Keyboard Shortcuts (F1)" on:click={() => showKeyboardHelp = true}>
				<Keyboard size={20} />
			</button>
			<button class="icon-btn" title="Settings (Ctrl+,)" on:click={() => showSettingsModal = true}>
				<Settings size={20} />
			</button>
		</div>
	</header>

	<!-- Main Content -->
	<main class="app-main">
		{#if currentView === 'home'}
			<div class="home-view">
				<div class="hero-section">
					<GhostMascot size="large" />
					<h1 class="hero-title">
						<span class="neon-text-green">GHOST</span><span class="neon-text-cyan">XFER</span>
					</h1>
					<p class="hero-subtitle">Lightning-fast folder compare, merge & sync</p>
				</div>

				<div class="action-cards">
					<button class="action-card featured" on:click={() => setView('browser')}>
						<div class="card-icon green">
							<Columns size={32} />
						</div>
						<h3>Dual-Pane Browser</h3>
						<p>WinSCP-style file manager with drag & drop transfers</p>
					</button>

					<button class="action-card" on:click={() => setView('compare')}>
						<div class="card-icon cyan">
							<GitCompare size={32} />
						</div>
						<h3>Folder Compare</h3>
						<p>Compare two folders and see differences at a glance</p>
					</button>

					<button class="action-card" on:click={() => setView('sync')}>
						<div class="card-icon green">
							<FolderSync size={32} />
						</div>
						<h3>Folder Sync</h3>
						<p>Synchronize folders locally or over network</p>
					</button>

					<button class="action-card" on:click={() => setView('mirror')}>
						<div class="card-icon yellow">
							<Copy size={32} />
						</div>
						<h3>Mirror Directory</h3>
						<p>Make target an exact copy of source with verification</p>
					</button>

					<button class="action-card" on:click={() => setView('p2p')}>
						<div class="card-icon magenta">
							<Link size={32} />
						</div>
						<h3>P2P Transfer</h3>
						<p>Direct peer-to-peer file transfer</p>
					</button>

					<button class="action-card" on:click={() => openConnection('left')}>
						<div class="card-icon orange">
							<Server size={32} />
						</div>
						<h3>Remote Connect</h3>
						<p>Connect via SFTP, SCP, or FTP</p>
					</button>
				</div>

				<div class="features-section">
					<h2>Features</h2>
					<div class="features-grid">
						<div class="feature-item">
							<ArrowLeftRight size={20} class="text-neon-cyan" />
							<span>Bidirectional sync</span>
						</div>
						<div class="feature-item">
							<Server size={20} class="text-neon-magenta" />
							<span>SFTP/SCP/FTP support</span>
						</div>
						<div class="feature-item">
							<Clock size={20} class="text-neon-yellow" />
							<span>Real-time comparison</span>
						</div>
						<div class="feature-item">
							<Check size={20} class="text-neon-green" />
							<span>Content verification</span>
						</div>
					</div>
				</div>

				<!-- Quick Tips Section -->
				<div class="tips-section">
					<h2>Quick Start</h2>
					<div class="tips-grid">
						<div class="tip-card">
							<div class="tip-number">1</div>
							<div class="tip-content">
								<h4>Select Protocol</h4>
								<p>Choose Local, SFTP, SCP, or FTP for each side</p>
							</div>
						</div>
						<div class="tip-card">
							<div class="tip-number">2</div>
							<div class="tip-content">
								<h4>Enter Address</h4>
								<p>Type your remote server address and credentials</p>
							</div>
						</div>
						<div class="tip-card">
							<div class="tip-number">3</div>
							<div class="tip-content">
								<h4>Compare or Sync</h4>
								<p>Preview changes then execute the sync</p>
							</div>
						</div>
					</div>
				</div>
			</div>
		{:else if currentView === 'compare'}
			<CompareView />
		{:else if currentView === 'sync'}
			<SyncView />
		{:else if currentView === 'mirror'}
			<MirrorView />
		{:else if currentView === 'p2p'}
			<P2PView />
		{:else if currentView === 'history'}
			<HistoryView />
		{:else if currentView === 'browser'}
			<BrowserView />
		{/if}
	</main>

	<!-- Status Bar -->
	<footer class="app-footer">
		<div class="status-left">
			<span class="status-indicator online"></span>
			<span>Ready</span>
		</div>
		<div class="status-center">
			<span class="ghost-mini">👻</span>
			<span class="text-gray-500">GHOSTXFER v1.0.0</span>
		</div>
		<div class="status-right">
			{#if connectionCount > 0}
				<div class="active-connections">
					<Wifi size={12} class="text-neon-green" />
					<span class="text-neon-green">{connectionCount} Connection{connectionCount > 1 ? 's' : ''}</span>
				</div>
			{:else}
				<span class="text-gray-500">Local Mode</span>
			{/if}
		</div>
	</footer>
</div>

{#if showConnectionModal}
	<ConnectionModal
		side={connectionSide}
		on:close={() => showConnectionModal = false}
	/>
{/if}

{#if showSettingsModal}
	<SettingsModal on:close={() => showSettingsModal = false} />
{/if}

{#if showKeyboardHelp}
	<KeyboardShortcutsModal on:close={() => showKeyboardHelp = false} />
{/if}

<style>
	.app-container {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: linear-gradient(180deg, var(--dark-900, #0a0a0f) 0%, var(--dark-800, #12121a) 100%);
	}

	/* Header */
	.app-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1.5rem;
		background: rgba(18, 18, 26, 0.95);
		border-bottom: 1px solid rgba(0, 255, 255, 0.2);
		backdrop-filter: blur(10px);
	}

	.header-left {
		display: flex;
		align-items: center;
	}

	.logo-section {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.ghost-icon {
		font-size: 1.75rem;
		filter: drop-shadow(0 0 8px var(--neon-green, #00ff88));
		animation: ghost-bounce 2s ease-in-out infinite;
	}

	@keyframes ghost-bounce {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-5px); }
	}

	.logo-text {
		font-size: 1.5rem;
		font-weight: 700;
		letter-spacing: 0.1em;
	}

	.neon-text-green {
		color: var(--neon-green, #00ff88);
		text-shadow: 0 0 10px rgba(0, 255, 136, 0.5);
	}

	.neon-text-cyan {
		color: var(--neon-cyan, #00ffff);
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
	}

	.header-nav {
		display: flex;
		gap: 0.5rem;
	}

	.nav-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 6px;
		color: #888;
		font-family: inherit;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.nav-btn:hover {
		color: var(--neon-cyan, #00ffff);
		background: rgba(0, 255, 255, 0.08);
	}

	.nav-btn.active {
		color: var(--neon-cyan, #00ffff);
		border-color: var(--neon-cyan, #00ffff);
		background: rgba(0, 255, 255, 0.1);
		box-shadow: 0 0 10px rgba(0, 255, 255, 0.2);
	}

	.nav-btn.browser-btn {
		border-color: rgba(0, 255, 136, 0.3);
	}

	.nav-btn.browser-btn:hover {
		color: var(--neon-green, #00ff88);
		background: rgba(0, 255, 136, 0.08);
	}

	.nav-btn.browser-btn.active {
		color: var(--neon-green, #00ff88);
		border-color: var(--neon-green, #00ff88);
		background: rgba(0, 255, 136, 0.1);
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.2);
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.connection-indicator {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.75rem;
		background: rgba(0, 255, 136, 0.15);
		border: 1px solid var(--neon-green, #00ff88);
		border-radius: 4px;
		font-size: 0.75rem;
		color: var(--neon-green, #00ff88);
	}

	.icon-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: transparent;
		border: 1px solid var(--dark-500, #444);
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.icon-btn:hover {
		color: var(--neon-cyan, #00ffff);
		border-color: var(--neon-cyan, #00ffff);
		background: rgba(0, 255, 255, 0.08);
	}

	/* Main */
	.app-main {
		flex: 1;
		overflow: hidden;
	}

	/* Home View */
	.home-view {
		height: 100%;
		overflow-y: auto;
		padding: 2rem;
	}

	.hero-section {
		text-align: center;
		padding: 2rem 0;
	}

	.hero-title {
		font-size: 4rem;
		font-weight: 700;
		letter-spacing: 0.15em;
		margin: 1.5rem 0 0.5rem;
	}

	.hero-subtitle {
		font-size: 1.25rem;
		color: #888;
		letter-spacing: 0.05em;
	}

	.action-cards {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		gap: 1.25rem;
		max-width: 1600px;
		margin: 2rem auto;
	}

	.action-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 2rem;
		background: linear-gradient(135deg, rgba(26, 26, 37, 0.9), rgba(18, 18, 26, 0.9));
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 12px;
		cursor: pointer;
		transition: all 0.3s ease;
		text-align: center;
	}

	.action-card:hover {
		border-color: rgba(0, 255, 255, 0.5);
		box-shadow: 0 0 30px rgba(0, 255, 255, 0.15);
		transform: translateY(-5px);
	}

	.action-card.featured {
		border-color: rgba(0, 255, 136, 0.4);
		background: linear-gradient(135deg, rgba(0, 255, 136, 0.08), rgba(26, 26, 37, 0.9));
	}

	.action-card.featured:hover {
		border-color: var(--neon-green, #00ff88);
		box-shadow: 0 0 30px rgba(0, 255, 136, 0.25);
	}

	.card-icon {
		width: 64px;
		height: 64px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 16px;
		margin-bottom: 1rem;
	}

	.card-icon.cyan {
		background: rgba(0, 255, 255, 0.15);
		color: var(--neon-cyan, #00ffff);
	}

	.card-icon.green {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green, #00ff88);
	}

	.card-icon.magenta {
		background: rgba(255, 0, 255, 0.15);
		color: var(--neon-magenta, #ff00ff);
	}

	.card-icon.orange {
		background: rgba(255, 102, 0, 0.15);
		color: var(--neon-orange, #ff6600);
	}

	.card-icon.yellow {
		background: rgba(255, 200, 0, 0.15);
		color: var(--neon-yellow, #ffc800);
	}

	.action-card h3 {
		font-size: 1.125rem;
		font-weight: 600;
		color: #fff;
		margin-bottom: 0.5rem;
	}

	.action-card p {
		font-size: 0.875rem;
		color: #888;
		line-height: 1.5;
	}

	.features-section {
		max-width: 800px;
		margin: 2rem auto;
		text-align: center;
	}

	.features-section h2 {
		font-size: 1.5rem;
		font-weight: 600;
		color: var(--neon-cyan, #00ffff);
		margin-bottom: 1.5rem;
	}

	.features-grid {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 1rem;
	}

	.feature-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 1rem;
		background: rgba(26, 26, 37, 0.5);
		border-radius: 8px;
		font-size: 0.875rem;
		color: #b8b8b8;
	}

	/* Tips Section */
	.tips-section {
		max-width: 900px;
		margin: 2rem auto;
		text-align: center;
	}

	.tips-section h2 {
		font-size: 1.5rem;
		font-weight: 600;
		color: var(--neon-green, #00ff88);
		margin-bottom: 1.5rem;
	}

	.tips-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 1.5rem;
	}

	.tip-card {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
		padding: 1.25rem;
		background: rgba(26, 26, 37, 0.5);
		border: 1px solid var(--dark-600, #333);
		border-radius: 8px;
		text-align: left;
	}

	.tip-number {
		width: 32px;
		height: 32px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: linear-gradient(135deg, var(--neon-cyan, #00ffff), var(--neon-green, #00ff88));
		border-radius: 50%;
		font-size: 1rem;
		font-weight: 700;
		color: var(--dark-900, #0a0a0f);
		flex-shrink: 0;
	}

	.tip-content h4 {
		font-size: 0.9375rem;
		font-weight: 600;
		color: #fff;
		margin-bottom: 0.25rem;
	}

	.tip-content p {
		font-size: 0.8125rem;
		color: #888;
		line-height: 1.4;
	}

	/* Footer */
	.app-footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1.5rem;
		background: rgba(18, 18, 26, 0.95);
		border-top: 1px solid rgba(0, 255, 255, 0.1);
		font-size: 0.75rem;
	}

	.status-left, .status-center, .status-right {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.status-indicator {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}

	.status-indicator.online {
		background: var(--neon-green, #00ff88);
		box-shadow: 0 0 8px var(--neon-green, #00ff88);
	}

	.ghost-mini {
		font-size: 1rem;
		filter: drop-shadow(0 0 4px var(--neon-green, #00ff88));
	}

	.text-gray-500 {
		color: #6b7280;
	}

	.active-connections {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	:global(.text-neon-green) {
		color: var(--neon-green, #00ff88);
	}

	:global(.text-neon-cyan) {
		color: var(--neon-cyan, #00ffff);
	}

	:global(.text-neon-yellow) {
		color: var(--neon-yellow, #ffc800);
	}

	:global(.text-neon-magenta) {
		color: var(--neon-magenta, #ff00ff);
	}

	/* Responsive */
	@media (max-width: 1500px) {
		.action-cards {
			grid-template-columns: repeat(3, 1fr);
		}
	}

	@media (max-width: 1000px) {
		.action-cards {
			grid-template-columns: repeat(2, 1fr);
		}
	}

	@media (max-width: 700px) {
		.action-cards {
			grid-template-columns: 1fr;
		}

		.features-grid {
			grid-template-columns: repeat(2, 1fr);
		}

		.tips-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
