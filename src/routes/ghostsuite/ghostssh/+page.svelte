<!--
  GhostSSH - Secure Shell Terminal Client
  Cyberpunk Edition - Spectral Terminal Theme
-->
<script lang="ts">
	import { onMount, onDestroy, tick } from 'svelte';
	import { slide } from 'svelte/transition';
	import { invoke } from '@tauri-apps/api/core';
	import { listen, type UnlistenFn } from '@tauri-apps/api/event';
	import CommandLibrary from './CommandLibrary.svelte';
	import CommandAutocomplete from './CommandAutocomplete.svelte';
	import { panoramaState, type ManagedFirewall } from '$lib/state/panorama.svelte';
	import { ghostFocusSessionService } from '$lib/services/ghost/database';
	import type { FocusedSessionInfo } from '$lib/services/ghost/types';

	interface SshSession { id: string; host: string; port: number; username: string; connected: boolean; profile: string; }

	// Static Panorama servers (always shown at top)
	const PANORAMA_SERVERS: { hostname: string; label: string; type: 'panorama' }[] = [];

	// Test lab devices
	const TEST_LAB_DEVICES: { hostname: string; ip: string; label: string; type: 'firewall' }[] = [];

	let host = '';
	let port = 22;
	let username = '';
	let password = '';
	let authType: 'password' | 'publickey' = 'password';
	let privateKeyPath = '';
	let passphrase = '';
	let compatProfile = 'modern';

	// Quick connect search
	let deviceSearch = $state('');

	// Sorted and filtered firewalls
	let sortedFirewalls = $derived(
		[...panoramaState.firewalls].sort((a, b) =>
			a.hostname.toLowerCase().localeCompare(b.hostname.toLowerCase())
		)
	);

	let filteredFirewalls = $derived(() => {
		const search = deviceSearch.toLowerCase().trim();
		if (!search) return sortedFirewalls;
		return sortedFirewalls.filter(fw =>
			fw.hostname.toLowerCase().includes(search) ||
			fw.ip_address.includes(search) ||
			(fw.device_group?.toLowerCase().includes(search))
		);
	});

	let filteredPanoramas = $derived(() => {
		const search = deviceSearch.toLowerCase().trim();
		if (!search) return PANORAMA_SERVERS;
		return PANORAMA_SERVERS.filter(p =>
			p.hostname.toLowerCase().includes(search) ||
			p.label.toLowerCase().includes(search)
		);
	});

	let filteredTestDevices = $derived(() => {
		const search = deviceSearch.toLowerCase().trim();
		if (!search) return TEST_LAB_DEVICES;
		return TEST_LAB_DEVICES.filter(d =>
			d.hostname.toLowerCase().includes(search) ||
			d.ip.includes(search) ||
			d.label.toLowerCase().includes(search)
		);
	});

	let sessions: SshSession[] = [];
	let activeSession: SshSession | null = null;
	let connecting = false;
	let error = '';
	let statusMessage = '';
	let showCommandLibrary = $state(false);

	let terminalContainer: HTMLDivElement;
	let terminal: any = null;
	let fitAddon: any = null;
	let Terminal: any = null;
	let FitAddon: any = null;

	// Tauri event listeners
	let unlistenOutput: UnlistenFn | null = null;
	let unlistenDisconnect: UnlistenFn | null = null;

	// Autocomplete state
	let inputBuffer = $state('');
	let showAutocomplete = $state(false);
	let autocompleteEnabled = $state(true);
	let autocompleteComponent: CommandAutocomplete;

	// Command history state (per-session)
	let commandHistories = $state<Map<string, string[]>>(new Map());
	let historyIndex = $state(-1);
	let currentInputBeforeHistory = $state(''); // Store current input when starting history navigation

	// Session stats for status bar
	interface SessionStats {
		commandCount: number;
		bytesRx: number;
		connectedAt: Date;
	}
	let sessionStats = $state<Map<string, SessionStats>>(new Map());

	// Helper function to format bytes
	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const k = 1024;
		const sizes = ['B', 'KB', 'MB', 'GB'];
		const i = Math.floor(Math.log(bytes) / Math.log(k));
		return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
	}

	// Helper function to format duration
	function formatDuration(date: Date | undefined): string {
		if (!date) return '0s';
		const seconds = Math.floor((Date.now() - date.getTime()) / 1000);
		if (seconds < 60) return `${seconds}s`;
		const minutes = Math.floor(seconds / 60);
		if (minutes < 60) return `${minutes}m ${seconds % 60}s`;
		const hours = Math.floor(minutes / 60);
		return `${hours}h ${minutes % 60}m`;
	}

	// Get current session stats (reactive)
	let currentSessionStats = $derived(activeSession ? sessionStats.get(activeSession.id) : undefined);

	// Duration ticker for status bar
	let durationTick = $state(0);
	let durationInterval: ReturnType<typeof setInterval> | null = null;

	// Context menu state
	let contextMenu = $state<{ x: number; y: number; visible: boolean }>({ x: 0, y: 0, visible: false });

	// Quick PAN-OS commands for context menu
	const quickCommands = [
		{ label: 'Show System Info', cmd: 'show system info' },
		{ label: 'Show Interfaces', cmd: 'show interface all' },
		{ label: 'Show Sessions', cmd: 'show session all' },
		{ label: 'Show Running Config', cmd: 'show config running' },
		{ label: 'Show HA State', cmd: 'show high-availability state' },
		{ separator: true },
		{ label: 'Show Logs', cmd: 'less mp-log messages.log' },
		{ label: 'Show Active Threats', cmd: 'show threat-prevention' },
	] as const;

	// Focus session state (for OMNIS integration)
	let focusedSessionInfo = $state<FocusedSessionInfo | null>(null);
	let isFocusingSession = $state(false);

	async function sendInput(data: string) {
		if (activeSession && terminal) {
			try {
				await invoke('ghost_send_input', { sessionId: activeSession.id, data });
			} catch (err) {
				console.error('Failed to send input:', err);
			}
		}
	}

	function insertCommandToTerminal(command: string) {
		if (activeSession && terminal) {
			sendInput(command);
			terminal.focus();
		}
	}

	function insertAutocompleteCommand(command: string) {
		if (activeSession && terminal) {
			// Clear current line with Ctrl+U (works in most shells)
			sendInput('\x15');
			// Send the completed command
			sendInput(command);
			inputBuffer = command;
			showAutocomplete = false;
			terminal.focus();
		}
	}

	function closeAutocomplete() {
		showAutocomplete = false;
	}

	// Focus session functions for OMNIS integration
	async function toggleFocusSession() {
		if (!activeSession) return;

		isFocusingSession = true;
		try {
			if (focusedSessionInfo && focusedSessionInfo.sessionId === activeSession.id) {
				// Unfocus this session
				await ghostFocusSessionService.unfocusSession();
				focusedSessionInfo = null;
			} else {
				// Focus this session
				focusedSessionInfo = await ghostFocusSessionService.focusSession(activeSession.id);
			}
		} catch (err) {
			console.error('Failed to toggle focus session:', err);
		} finally {
			isFocusingSession = false;
		}
	}

	async function refreshFocusedSessionInfo() {
		try {
			focusedSessionInfo = await ghostFocusSessionService.getFocusedSession();
		} catch (err) {
			console.error('Failed to get focused session info:', err);
		}
	}

	// Check if current session is the focused session
	let isCurrentSessionFocused = $derived(
		activeSession && focusedSessionInfo && focusedSessionInfo.sessionId === activeSession.id
	);

	// Record a command to history for the active session
	function recordCommand(command: string) {
		const sessionId = activeSession?.id;
		if (!sessionId || !command.trim()) return;

		const history = commandHistories.get(sessionId) || [];
		// Avoid duplicates at end
		if (history[history.length - 1] !== command) {
			history.push(command);
			// Limit to 500 commands
			if (history.length > 500) history.shift();
		}
		commandHistories.set(sessionId, history);
		commandHistories = new Map(commandHistories); // Trigger reactivity
		historyIndex = -1; // Reset position
		currentInputBeforeHistory = '';

		// Increment command count in session stats
		const stats = sessionStats.get(sessionId);
		if (stats) {
			stats.commandCount++;
			sessionStats = new Map(sessionStats);
		}
	}

	// Navigate through command history
	function navigateHistory(direction: number): boolean {
		const sessionId = activeSession?.id;
		if (!sessionId) return false;

		const history = commandHistories.get(sessionId) || [];
		if (history.length === 0) return false;

		// Store current input when first entering history mode
		if (historyIndex === -1 && direction === -1) {
			currentInputBeforeHistory = inputBuffer;
		}

		let newIndex: number;
		if (direction === -1) {
			// Going up (older)
			if (historyIndex === -1) {
				newIndex = history.length - 1;
			} else {
				newIndex = Math.max(0, historyIndex - 1);
			}
		} else {
			// Going down (newer)
			if (historyIndex === -1) {
				return false; // Already at newest
			}
			newIndex = historyIndex + 1;
			if (newIndex >= history.length) {
				// Restore current input and exit history mode
				historyIndex = -1;
				// Clear current line and insert saved input
				sendInput('\x15' + currentInputBeforeHistory);
				inputBuffer = currentInputBeforeHistory;
				return true;
			}
		}

		if (newIndex !== historyIndex || historyIndex === -1) {
			historyIndex = newIndex;
			const historyCommand = history[newIndex] ?? '';
			// Clear current line (Ctrl+U) and insert history command
			sendInput('\x15' + historyCommand);
			inputBuffer = historyCommand;
		}
		return true;
	}

	function updateInputBuffer(data: string) {
		for (const char of data) {
			const code = char.charCodeAt(0);

			if (char === '\r' || char === '\n') {
				// Enter pressed - record command and clear buffer
				if (inputBuffer.trim()) {
					recordCommand(inputBuffer.trim());
				}
				inputBuffer = '';
				showAutocomplete = false;
				historyIndex = -1;
				currentInputBeforeHistory = '';
			} else if (code === 127 || code === 8) {
				// Backspace/Delete - remove last character
				inputBuffer = inputBuffer.slice(0, -1);
				showAutocomplete = autocompleteEnabled && inputBuffer.length >= 2;
			} else if (code === 27) {
				// Escape sequence start - might be arrow keys, etc.
				showAutocomplete = false;
			} else if (code === 3 || code === 4) {
				// Ctrl+C or Ctrl+D - clear buffer
				inputBuffer = '';
				showAutocomplete = false;
			} else if (code === 21) {
				// Ctrl+U - clear line
				inputBuffer = '';
				showAutocomplete = false;
			} else if (code === 23) {
				// Ctrl+W - delete word
				inputBuffer = inputBuffer.replace(/\S+\s*$/, '');
				showAutocomplete = autocompleteEnabled && inputBuffer.length >= 2;
			} else if (code >= 32 && code < 127) {
				// Printable ASCII character
				inputBuffer += char;
				showAutocomplete = autocompleteEnabled && inputBuffer.length >= 2;
			}
		}
	}

	// Interval for polling focus session state
	let focusPollingInterval: ReturnType<typeof setInterval> | null = null;

	onMount(async () => {
		await loadXterm();
		await loadSessions();
		await setupEventListeners();
		// Load managed firewalls from Panorama
		await panoramaState.configureFromPaGen();
		// Check initial focus session state
		await refreshFocusedSessionInfo();
		// Poll for focus session state changes (for OMNIS active indicator)
		focusPollingInterval = setInterval(refreshFocusedSessionInfo, 2000);
		// Update duration display every second
		durationInterval = setInterval(() => { durationTick++; }, 1000);
	});
	onDestroy(() => {
		cleanupTerminal();
		cleanupEventListeners();
		if (focusPollingInterval) {
			clearInterval(focusPollingInterval);
			focusPollingInterval = null;
		}
		if (durationInterval) {
			clearInterval(durationInterval);
			durationInterval = null;
		}
	});

	async function setupEventListeners() {
		// Listen for SSH output from Tauri
		unlistenOutput = await listen<[string, string]>('ghost-ssh-output', (event) => {
			const [sessionName, data] = event.payload;
			if (terminal && activeSession) {
				terminal.write(data);
				// Update session stats
				const stats = sessionStats.get(activeSession.id);
				if (stats) {
					stats.bytesRx += data.length;
					sessionStats = new Map(sessionStats); // Trigger reactivity
				}
			}
		});

		// Listen for disconnection events
		unlistenDisconnect = await listen<[string, string]>('ghost-ssh-disconnected', (event) => {
			const [sessionName, sessionId] = event.payload;
			if (activeSession && activeSession.id === sessionId) {
				statusMessage = 'Connection closed';
				activeSession.connected = false;
				activeSession = { ...activeSession };
			}
			sessions = sessions.map(s => s.id === sessionId ? { ...s, connected: false } : s);
		});
	}

	function cleanupEventListeners() {
		if (unlistenOutput) { unlistenOutput(); unlistenOutput = null; }
		if (unlistenDisconnect) { unlistenDisconnect(); unlistenDisconnect = null; }
	}

	async function loadXterm() {
		try {
			const link = document.createElement('link');
			link.rel = 'stylesheet';
			link.href = 'https://cdn.jsdelivr.net/npm/xterm@5.3.0/css/xterm.min.css';
			document.head.appendChild(link);
			const [xtermModule, fitModule] = await Promise.all([
				import('https://cdn.jsdelivr.net/npm/xterm@5.3.0/+esm'),
				import('https://cdn.jsdelivr.net/npm/xterm-addon-fit@0.8.0/+esm')
			]);
			Terminal = xtermModule.Terminal;
			FitAddon = fitModule.FitAddon;
		} catch (e) {
			console.error('Failed to load xterm from CDN:', e);
			error = 'Failed to load terminal library. Please check your internet connection and try again.';
		}
	}

	async function loadSessions() {
		try {
			const activeSessions = await invoke<any[]>('ghost_get_active_sessions');
			sessions = activeSessions.map(s => ({
				id: s.id,
				host: s.host || s.connection_name,
				port: 22,
				username: '',
				connected: s.is_connected,
				profile: 'modern'
			}));
		} catch (err) {
			console.error('Failed to load sessions:', err);
		}
	}

	async function connect() {
		if (!host || !username) { error = 'Host and username are required'; return; }
		connecting = true; error = ''; statusMessage = 'Initiating connection...';
		try {
			// Use Tauri command for direct SSH connection
			const sessionId = await invoke<string>('ghost_connect_ssh_direct', {
				input: {
					host,
					port,
					username,
					auth_type: authType,
					password: authType === 'password' ? password : null,
					private_key_path: authType === 'publickey' ? privateKeyPath : null,
					passphrase: authType === 'publickey' && passphrase ? passphrase : null,
					compat_profile: compatProfile
				}
			});

			const session: SshSession = {
				id: sessionId,
				host,
				port,
				username,
				connected: true,
				profile: compatProfile
			};
			sessions = [...sessions, session];
			activeSession = session;
			// Initialize session stats
			sessionStats.set(sessionId, { commandCount: 0, bytesRx: 0, connectedAt: new Date() });
			sessionStats = new Map(sessionStats);
			statusMessage = 'Connected';
			// Wait for DOM to update before initializing terminal
			await tick();
			await initTerminal(session);
		} catch (e: any) { error = e.toString() || 'Connection failed'; statusMessage = ''; }
		finally { connecting = false; }
	}

	async function initTerminal(session: SshSession) {
		if (!Terminal || !FitAddon) {
			error = 'Terminal library not loaded. Check your internet connection.';
			console.error('xterm not loaded - Terminal:', !!Terminal, 'FitAddon:', !!FitAddon);
			return;
		}
		if (!terminalContainer) {
			error = 'Terminal container not available';
			console.error('terminalContainer is not available');
			return;
		}
		cleanupTerminal();
		terminal = new Terminal({
			cursorBlink: true,
			fontFamily: '"Cascadia Code", "Fira Code", "Share Tech Mono", Consolas, monospace',
			fontSize: 14,
			theme: {
				background: '#030308',
				foreground: '#00ff88',
				cursor: '#00ff88',
				cursorAccent: '#030308',
				selectionBackground: 'rgba(0, 255, 136, 0.3)',
				black: '#0d1117',
				red: '#ff0055',
				green: '#00ff88',
				yellow: '#ffcc00',
				blue: '#00d4ff',
				magenta: '#ff00ff',
				cyan: '#00d4ff',
				white: '#e0e0e0',
				brightBlack: '#6e7681',
				brightRed: '#ff6b6b',
				brightGreen: '#7dffb3',
				brightYellow: '#ffdf5d',
				brightBlue: '#79c0ff',
				brightMagenta: '#d2a8ff',
				brightCyan: '#56d4dd',
				brightWhite: '#f0f6fc'
			}
		});
		fitAddon = new FitAddon();
		terminal.loadAddon(fitAddon);
		terminal.open(terminalContainer);
		fitAddon.fit();
		const resizeHandler = () => { if (fitAddon && terminal) { fitAddon.fit(); sendResize(); } };
		window.addEventListener('resize', resizeHandler);
		// Send initial resize
		sendResize();
		// Handle terminal input - send to Tauri backend
		terminal.onData((data: string) => {
			sendInput(data);
			// Track input buffer for autocomplete
			updateInputBuffer(data);
		});
		terminal.onResize(() => { sendResize(); });
		// Intercept key events for autocomplete and history navigation
		terminal.attachCustomKeyEventHandler((e: KeyboardEvent) => {
			// First check autocomplete
			if (showAutocomplete && autocompleteComponent) {
				const handled = autocompleteComponent.handleKeyDown(e);
				if (handled) return false; // Prevent terminal from processing
			}

			// Handle arrow keys for history navigation (only when autocomplete is not showing)
			if (!showAutocomplete && e.type === 'keydown') {
				if (e.key === 'ArrowUp') {
					const handled = navigateHistory(-1);
					if (handled) {
						e.preventDefault();
						return false;
					}
				}
				if (e.key === 'ArrowDown') {
					const handled = navigateHistory(1);
					if (handled) {
						e.preventDefault();
						return false;
					}
				}
			}

			return true; // Let terminal process normally
		});
		terminal.focus();
	}

	async function sendResize() {
		if (activeSession && terminal) {
			try {
				await invoke('ghost_resize_terminal', {
					sessionId: activeSession.id,
					cols: terminal.cols,
					rows: terminal.rows
				});
			} catch (err) {
				console.error('Failed to resize terminal:', err);
			}
		}
	}

	function cleanupTerminal() {
		if (terminal) { terminal.dispose(); terminal = null; }
		fitAddon = null;
		inputBuffer = '';
		showAutocomplete = false;
	}

	async function disconnect() {
		if (!activeSession) return;
		await closeSession(activeSession.id);
	}

	async function closeSession(sessionId: string) {
		try {
			await invoke('ghost_disconnect_ssh', { sessionId });
		} catch (err) {
			console.error('Failed to disconnect:', err);
		}
		// If closing the active session, cleanup terminal
		if (activeSession?.id === sessionId) {
			cleanupTerminal();
			activeSession = null;
			statusMessage = '';
		}
		sessions = sessions.filter(s => s.id !== sessionId);
		// Clean up stats for this session
		sessionStats.delete(sessionId);
		sessionStats = new Map(sessionStats);
		commandHistories.delete(sessionId);
		commandHistories = new Map(commandHistories);
		// If we have other sessions, switch to the first one
		const firstSession = sessions[0];
		if (firstSession && !activeSession) {
			await selectSession(firstSession);
		}
	}

	async function selectSession(session: SshSession) {
		if (activeSession?.id === session.id) return;
		cleanupTerminal();
		activeSession = session;
		// Reset history navigation state for new session
		historyIndex = -1;
		currentInputBeforeHistory = '';
		// Wait for DOM to update before initializing terminal
		await tick();
		await initTerminal(session);
	}

	function quickConnect(hostname: string, deviceType: 'panorama' | 'firewall' = 'firewall') {
		host = hostname;
		// Use legacy profile for firewalls (Palo Alto devices often need it)
		compatProfile = deviceType === 'panorama' ? 'modern' : 'legacy';
	}

	// Context menu functions
	function handleContextMenu(e: MouseEvent) {
		e.preventDefault();
		contextMenu = { x: e.clientX, y: e.clientY, visible: true };
	}

	function closeContextMenu() {
		contextMenu = { ...contextMenu, visible: false };
	}

	async function copySelection() {
		if (terminal) {
			const selection = terminal.getSelection();
			if (selection) {
				await navigator.clipboard.writeText(selection);
			}
		}
		closeContextMenu();
	}

	async function pasteClipboard() {
		try {
			const text = await navigator.clipboard.readText();
			if (text && activeSession) {
				sendInput(text);
			}
		} catch (err) {
			console.error('Failed to paste:', err);
		}
		closeContextMenu();
	}

	function insertContextCommand(cmd: string) {
		if (activeSession && terminal) {
			// Clear current line and insert command
			sendInput('\x15' + cmd + '\r');
		}
		closeContextMenu();
	}

	// Close context menu on click outside
	function handleWindowClick() {
		if (contextMenu.visible) {
			closeContextMenu();
		}
	}
</script>

<div class="page">
	<div class="cyber-bg">
		<div class="matrix-rain">{#each Array(20) as _, i}<div class="rain-column" style="--col-index: {i}"></div>{/each}</div>
		<div class="grid-lines"></div>
		<div class="terminal-glow"></div>
		<div class="orbs"><div class="orb orb-green"></div><div class="orb orb-cyan"></div></div>
	</div>

	<div class="sidebar">
		<div class="sidebar-header">
			<div class="ghost-logo">
				<svg viewBox="0 0 60 60" xmlns="http://www.w3.org/2000/svg">
					<defs><linearGradient id="ghostGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#00ff88"/><stop offset="100%" style="stop-color:#00d4ff"/></linearGradient></defs>
					<path d="M30 5 C15 5 5 18 5 30 L5 50 C5 52 7 54 9 52 L12 49 C14 47 17 47 19 49 L22 52 C24 54 27 54 29 52 L30 51 L31 52 C33 54 36 54 38 52 L41 49 C43 47 46 47 48 49 L51 52 C53 54 55 52 55 50 L55 30 C55 18 45 5 30 5 Z" fill="url(#ghostGrad)" opacity="0.9">
						<animate attributeName="opacity" values="0.7;1;0.7" dur="2s" repeatCount="indefinite"/>
					</path>
					<circle cx="22" cy="28" r="4" fill="#030308"><animate attributeName="r" values="3;4;3" dur="1s" repeatCount="indefinite"/></circle>
					<circle cx="38" cy="28" r="4" fill="#030308"><animate attributeName="r" values="3;4;3" dur="1s" begin="0.5s" repeatCount="indefinite"/></circle>
					<text x="30" y="42" text-anchor="middle" fill="#030308" font-size="10" font-weight="bold">&gt;_</text>
				</svg>
			</div>
			<div class="logo-text"><h1>GHOST<span class="ssh">SSH</span></h1><span class="tagline">SECURE SHELL TERMINAL</span></div>
		</div>

		<div class="connection-form">
			<div class="form-title"><span class="icon">🔗</span><h3>NEW CONNECTION</h3></div>
			<div class="form-group" style="--field-index: 0"><label>HOST</label><div class="input-wrapper"><input type="text" bind:value={host} placeholder="hostname or IP" /><div class="input-glow"></div></div></div>
			<div class="form-row">
				<div class="form-group" style="--field-index: 1"><label>PORT</label><div class="input-wrapper"><input type="number" bind:value={port} min="1" max="65535" /><div class="input-glow"></div></div></div>
				<div class="form-group" style="--field-index: 2"><label>USERNAME</label><div class="input-wrapper"><input type="text" bind:value={username} /><div class="input-glow"></div></div></div>
			</div>
			<div class="form-group" style="--field-index: 3"><label>AUTHENTICATION</label><div class="input-wrapper"><select bind:value={authType}><option value="password">🔑 Password</option><option value="publickey">🔐 Public Key</option></select><div class="input-glow"></div></div></div>
			{#if authType === 'password'}
				<div class="form-group" style="--field-index: 4" transition:slide><label>PASSWORD</label><div class="input-wrapper"><input type="password" bind:value={password} /><div class="input-glow"></div></div></div>
			{:else}
				<div class="form-group" style="--field-index: 4" transition:slide><label>PRIVATE KEY PATH</label><div class="input-wrapper"><input type="text" bind:value={privateKeyPath} placeholder="~/.ssh/id_rsa" /><div class="input-glow"></div></div></div>
				<div class="form-group" style="--field-index: 5" transition:slide><label>PASSPHRASE (OPTIONAL)</label><div class="input-wrapper"><input type="password" bind:value={passphrase} /><div class="input-glow"></div></div></div>
			{/if}
			<div class="form-group" style="--field-index: 6"><label>COMPATIBILITY</label><div class="input-wrapper"><select bind:value={compatProfile}><option value="modern">🛡️ Modern (Secure)</option><option value="mixed">⚖️ Mixed (Compatible)</option><option value="legacy">📟 Legacy (NX-OS/Old)</option></select><div class="input-glow"></div></div></div>
			{#if error}<div class="error-message" transition:slide>⚠️ {error}</div>{/if}
			<button class="btn-connect" onclick={connect} disabled={connecting}>{#if connecting}<span class="spinner"></span> CONNECTING...{:else}⚡ CONNECT{/if}</button>
		</div>

		<div class="quick-connect">
			<div class="form-title"><span class="icon">🔥</span><h3>QUICK CONNECT</h3><span class="count">{PANORAMA_SERVERS.length + TEST_LAB_DEVICES.length + panoramaState.firewalls.length}</span></div>
			<div class="search-wrapper">
				<input
					type="text"
					class="search-input"
					placeholder="Search devices..."
					bind:value={deviceSearch}
				/>
				<span class="search-icon">🔍</span>
			</div>
			<div class="device-list">
				{#if filteredPanoramas().length > 0}
					<div class="device-group">
						<div class="group-label">PANORAMA</div>
						{#each filteredPanoramas() as panorama, i}
							<button
								class="device-item panorama"
								style="--device-index: {i}"
								onclick={() => quickConnect(panorama.hostname, 'panorama')}
							>
								<span class="device-icon">🌐</span>
								<div class="device-info">
									<span class="device-name">{panorama.label}</span>
									<span class="device-host">{panorama.hostname}</span>
								</div>
							</button>
						{/each}
					</div>
				{/if}
				{#if filteredTestDevices().length > 0}
					<div class="device-group">
						<div class="group-label">TEST LAB</div>
						{#each filteredTestDevices() as device, i}
							<button
								class="device-item test-device"
								style="--device-index: {i}"
								onclick={() => quickConnect(device.ip, 'firewall')}
							>
								<span class="device-icon">🧪</span>
								<div class="device-info">
									<span class="device-name">{device.label}</span>
									<span class="device-host">{device.hostname} ({device.ip})</span>
								</div>
							</button>
						{/each}
					</div>
				{/if}
				{#if filteredFirewalls().length > 0}
					<div class="device-group">
						<div class="group-label">FIREWALLS ({filteredFirewalls().length})</div>
						{#each filteredFirewalls() as firewall, i}
							<button
								class="device-item firewall"
								class:connected={firewall.connected}
								style="--device-index: {i}"
								onclick={() => quickConnect(firewall.ip_address || firewall.hostname, 'firewall')}
							>
								<span class="device-icon">{firewall.connected ? '🟢' : '🔴'}</span>
								<div class="device-info">
									<span class="device-name">{firewall.hostname}</span>
									<span class="device-host">{firewall.ip_address}</span>
								</div>
								{#if firewall.device_group}
									<span class="device-group-tag">{firewall.device_group}</span>
								{/if}
							</button>
						{/each}
					</div>
				{:else if panoramaState.firewalls.length === 0 && !panoramaState.isLoading}
					<div class="no-firewalls">
						<span class="hint">Configure Panorama in PA-GEN to see managed firewalls</span>
					</div>
				{/if}
				{#if panoramaState.isLoading}
					<div class="loading-firewalls">
						<span class="spinner-small"></span>
						<span>Loading firewalls...</span>
					</div>
				{/if}
			</div>
		</div>

		<div class="sessions-list">
			<div class="form-title"><span class="icon">📡</span><h3>ACTIVE SESSIONS</h3><span class="count">{sessions.length}</span></div>
			{#if sessions.length === 0}
				<p class="no-sessions">No active sessions</p>
			{:else}
				{#each sessions as session, i}
					<button class="session-item" class:active={activeSession?.id === session.id} class:focused={focusedSessionInfo?.sessionId === session.id} style="--session-index: {i}" onclick={() => selectSession(session)}>
						<div class="session-info">
							<span class="session-icon">{focusedSessionInfo?.sessionId === session.id ? '🎯' : '👻'}</span>
							<span class="session-host">{session.username}@{session.host}</span>
						</div>
						<div class="session-badges">
							{#if focusedSessionInfo?.sessionId === session.id}
								<span class="focus-badge" class:omnis-active={focusedSessionInfo.omnisActive}>
									{focusedSessionInfo.omnisActive ? 'OMNIS' : 'FOCUS'}
								</span>
							{/if}
							<span class="session-status" class:connected={session.connected}><span class="status-dot"></span>{session.connected ? 'Live' : 'Dead'}</span>
						</div>
					</button>
				{/each}
			{/if}
		</div>
	</div>

	<div class="terminal-area">
		<!-- Session Tab Bar -->
		{#if sessions.length > 0}
			<div class="session-tabs">
				{#each sessions as session}
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<!-- svelte-ignore a11y_no_static_element_interactions -->
					<div
						class="session-tab"
						class:active={activeSession?.id === session.id}
						class:disconnected={!session.connected}
						class:focused={focusedSessionInfo?.sessionId === session.id}
						onclick={() => selectSession(session)}
					>
						<span class="tab-icon">{session.connected ? '👻' : '💀'}</span>
						<span class="tab-name">{session.host}</span>
						{#if focusedSessionInfo?.sessionId === session.id}
							<span class="tab-focus-badge">{focusedSessionInfo.omnisActive ? '🔴' : '🎯'}</span>
						{/if}
						<button
							class="tab-close"
							onclick={(e) => { e.stopPropagation(); closeSession(session.id); }}
							title="Close session"
						>×</button>
					</div>
				{/each}
				<button class="new-tab-btn" title="New connection">+</button>
			</div>
		{/if}

		{#if activeSession}
			<div class="terminal-header">
				<div class="header-left">
					<span class="terminal-icon">👻</span>
					<span class="terminal-title">{activeSession.username}@{activeSession.host}:{activeSession.port}</span>
					<span class="terminal-profile">{activeSession.profile}</span>
				</div>
				<div class="header-center">{#if statusMessage}<span class="terminal-status">{statusMessage}</span>{/if}</div>
				<div class="header-right">
					<button
						class="btn-focus"
						class:active={isCurrentSessionFocused}
						class:omnis-active={isCurrentSessionFocused && focusedSessionInfo?.omnisActive}
						onclick={toggleFocusSession}
						disabled={isFocusingSession}
						title={isCurrentSessionFocused ? 'Click to unfocus this session from OMNIS' : 'Click to focus this session for OMNIS'}
					>
						{#if isFocusingSession}
							<span class="spinner-tiny"></span>
						{:else if isCurrentSessionFocused && focusedSessionInfo?.omnisActive}
							🔴 OMNIS ACTIVE
						{:else if isCurrentSessionFocused}
							🎯 FOCUSED
						{:else}
							🎯 FOCUS
						{/if}
					</button>
					<button
						class="btn-predict"
						class:active={autocompleteEnabled}
						onclick={() => { autocompleteEnabled = !autocompleteEnabled; if (!autocompleteEnabled) showAutocomplete = false; }}
						title={autocompleteEnabled ? 'Click to disable predictive text' : 'Click to enable predictive text'}
					>
						⚡ PREDICT <span class="predict-status">{autocompleteEnabled ? 'ON' : 'OFF'}</span>
					</button>
					<button class="btn-library" class:active={showCommandLibrary} onclick={() => showCommandLibrary = !showCommandLibrary}>📚 COMMANDS</button>
					<button class="btn-disconnect" onclick={disconnect}>🔌 DISCONNECT</button>
				</div>
			</div>
			<div class="terminal-main">
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div class="terminal-wrapper" oncontextmenu={handleContextMenu}>
					<div class="terminal-scanline"></div>
					<div class="terminal-container" bind:this={terminalContainer}></div>
					<div class="autocomplete-anchor">
						<CommandAutocomplete
							bind:this={autocompleteComponent}
							{inputBuffer}
							visible={showAutocomplete}
							onSelect={insertAutocompleteCommand}
							onClose={closeAutocomplete}
						/>
					</div>
					<!-- Status Bar -->
					{#if activeSession}
						{@const stats = currentSessionStats}
						{@const _ = durationTick}
						<div class="terminal-status-bar">
							<div class="status-left">
								<span class="status-dot" class:connected={activeSession.connected}></span>
								<span>{activeSession.connected ? 'Connected' : 'Disconnected'}</span>
								<span class="status-sep">·</span>
								<span>{activeSession.host}:{activeSession.port}</span>
							</div>
							<div class="status-right">
								<span class="log-indicator" title="Session logging enabled">📝 LOG</span>
								<span class="status-sep">·</span>
								<span>{stats?.commandCount || 0} cmds</span>
								<span class="status-sep">·</span>
								<span>{formatBytes(stats?.bytesRx || 0)}</span>
								<span class="status-sep">·</span>
								<span>{formatDuration(stats?.connectedAt)}</span>
							</div>
						</div>
					{/if}
				</div>
				{#if showCommandLibrary}
					<div class="command-library-panel">
						<CommandLibrary
							isOpen={showCommandLibrary}
							onClose={() => showCommandLibrary = false}
							onInsertCommand={insertCommandToTerminal}
						/>
					</div>
				{/if}
			</div>
		{:else}
			<div class="empty-main">
				<div class="no-terminal" class:with-library={showCommandLibrary}>
					<div class="no-terminal-bg">{#each Array(8) as _, i}<div class="ghost-float" style="--ghost-index: {i}">👻</div>{/each}</div>
					<div class="no-terminal-content">
						<div class="big-ghost">
							<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
								<defs><linearGradient id="bigGhostGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#00ff88"/><stop offset="50%" style="stop-color:#00d4ff"/><stop offset="100%" style="stop-color:#00ff88"/></linearGradient></defs>
								<path d="M50 10 C25 10 10 30 10 50 L10 85 C10 88 13 90 15 88 L20 83 C23 80 28 80 31 83 L36 88 C39 91 44 91 47 88 L50 85 L53 88 C56 91 61 91 64 88 L69 83 C72 80 77 80 80 83 L85 88 C87 90 90 88 90 85 L90 50 C90 30 75 10 50 10 Z" fill="none" stroke="url(#bigGhostGrad)" stroke-width="2">
									<animate attributeName="stroke-dasharray" values="0,500;500,0" dur="3s" repeatCount="indefinite"/>
								</path>
								<circle cx="35" cy="45" r="8" fill="url(#bigGhostGrad)" opacity="0.8"><animate attributeName="opacity" values="0.5;1;0.5" dur="1.5s" repeatCount="indefinite"/></circle>
								<circle cx="65" cy="45" r="8" fill="url(#bigGhostGrad)" opacity="0.8"><animate attributeName="opacity" values="0.5;1;0.5" dur="1.5s" begin="0.75s" repeatCount="indefinite"/></circle>
								<text x="50" y="70" text-anchor="middle" fill="url(#bigGhostGrad)" font-size="16" font-weight="bold">&gt;_</text>
							</svg>
						</div>
						<h2>GHOST<span class="ssh">SSH</span></h2>
						<p>Create a new SSH connection or select an existing session</p>
						<div class="hint-keys"><span class="key">🔑</span> Password <span class="key">🔐</span> Key Auth <span class="key">📟</span> Legacy Support</div>
						<button class="btn-browse-commands" onclick={() => showCommandLibrary = !showCommandLibrary}>
							{showCommandLibrary ? '✕ Close Library' : '📚 Browse PAN-OS Commands'}
						</button>
					</div>
				</div>
				{#if showCommandLibrary}
					<div class="command-library-panel">
						<CommandLibrary
							isOpen={showCommandLibrary}
							onClose={() => showCommandLibrary = false}
						/>
					</div>
				{/if}
			</div>
		{/if}
	</div>

	<!-- Context Menu -->
	{#if contextMenu.visible}
		<div
			class="context-menu"
			style="left: {contextMenu.x}px; top: {contextMenu.y}px"
		>
			<button class="context-item" onclick={copySelection}>
				<span class="context-icon">📋</span> Copy
			</button>
			<button class="context-item" onclick={pasteClipboard}>
				<span class="context-icon">📝</span> Paste
			</button>
			<div class="context-separator"></div>
			{#each quickCommands as item}
				{#if 'separator' in item && item.separator}
					<div class="context-separator"></div>
				{:else if 'cmd' in item}
					<button class="context-item" onclick={() => insertContextCommand(item.cmd)}>
						{item.label}
					</button>
				{/if}
			{/each}
		</div>
	{/if}
</div>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<svelte:window onclick={handleWindowClick} />

<style>
	.page { display: flex; height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; overflow: hidden; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.matrix-rain { position: absolute; inset: 0; overflow: hidden; }
	.rain-column { position: absolute; top: -100%; width: 2px; height: 100px; background: linear-gradient(180deg, transparent, #00ff88, transparent); left: calc(var(--col-index) * 5%); animation: matrixRain 3s linear infinite; animation-delay: calc(var(--col-index) * 0.15s); opacity: 0.3; }
	@keyframes matrixRain { 0% { transform: translateY(-100%); } 100% { transform: translateY(200vh); } }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 136, 0.03) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 212, 255, 0.03) 100%); background-size: 40px 40px; }
	.terminal-glow { position: absolute; top: 50%; left: 60%; transform: translate(-50%, -50%); width: 600px; height: 400px; background: radial-gradient(ellipse, rgba(0, 255, 136, 0.08) 0%, transparent 70%); }
	.orbs { position: absolute; inset: 0; }
	.orb { position: absolute; border-radius: 50%; filter: blur(100px); }
	.orb-green { width: 400px; height: 400px; top: -150px; right: -100px; background: radial-gradient(circle, rgba(0, 255, 136, 0.15) 0%, transparent 70%); }
	.orb-cyan { width: 300px; height: 300px; bottom: -100px; left: 20%; background: radial-gradient(circle, rgba(0, 212, 255, 0.1) 0%, transparent 70%); }

	.sidebar { width: 300px; background: rgba(10, 10, 20, 0.95); border-right: 1px solid rgba(0, 255, 136, 0.2); display: flex; flex-direction: column; overflow: hidden; z-index: 10; backdrop-filter: blur(10px); }
	.sidebar-header { display: flex; align-items: center; gap: 0.75rem; padding: 1rem; border-bottom: 1px solid rgba(0, 255, 136, 0.2); background: rgba(0, 255, 136, 0.05); }
	.ghost-logo { width: 40px; height: 40px; filter: drop-shadow(0 0 10px rgba(0, 255, 136, 0.5)); }
	.ghost-logo svg { width: 100%; height: 100%; }
	.logo-text h1 { margin: 0; font-size: 1rem; font-weight: 900; letter-spacing: 2px; color: #00ff88; text-shadow: 0 0 10px rgba(0, 255, 136, 0.5); }
	.logo-text .ssh { color: #00d4ff; }
	.logo-text .tagline { display: block; font-size: 0.45rem; letter-spacing: 2px; color: #555; margin-top: 2px; }

	.connection-form { padding: 1rem; border-bottom: 1px solid rgba(0, 255, 136, 0.1); }
	.form-title { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.75rem; }
	.form-title .icon { font-size: 0.9rem; }
	.form-title h3 { margin: 0; font-size: 0.6rem; font-weight: 700; letter-spacing: 2px; color: #00ff88; flex: 1; }
	.form-title .count { padding: 0.15rem 0.4rem; background: #00ff88; border-radius: 6px; font-size: 0.55rem; font-weight: 700; color: #000; }
	.form-group { margin-bottom: 0.6rem; animation: fieldAppear 0.2s ease-out forwards; animation-delay: calc(var(--field-index, 0) * 0.03s); opacity: 0; }
	@keyframes fieldAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.form-row { display: flex; gap: 0.5rem; }
	.form-row .form-group { flex: 1; }
	.form-group label { display: block; font-size: 0.5rem; font-weight: 600; letter-spacing: 1px; color: #555; margin-bottom: 0.25rem; }
	.input-wrapper { position: relative; }
	.input-wrapper input, .input-wrapper select { width: 100%; padding: 0.5rem 0.6rem; background: rgba(0, 0, 0, 0.5); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #00ff88; font-family: 'Share Tech Mono', monospace; font-size: 0.75rem; outline: none; transition: all 0.2s ease; }
	.input-wrapper input::placeholder { color: #333; }
	.input-wrapper input:focus, .input-wrapper select:focus { border-color: #00ff88; box-shadow: 0 0 10px rgba(0, 255, 136, 0.2); }
	.input-glow { position: absolute; inset: 0; border-radius: 6px; pointer-events: none; opacity: 0; background: linear-gradient(135deg, rgba(0, 255, 136, 0.1), transparent); transition: opacity 0.2s ease; }
	.input-wrapper input:focus + .input-glow, .input-wrapper select:focus + .input-glow { opacity: 1; }
	.error-message { background: rgba(255, 0, 85, 0.15); border: 1px solid rgba(255, 0, 85, 0.3); color: #ff6b6b; padding: 0.5rem; border-radius: 6px; font-size: 0.7rem; margin-bottom: 0.6rem; }
	.btn-connect { width: 100%; padding: 0.6rem; background: linear-gradient(135deg, #00ff88, #00cc66); border: none; border-radius: 6px; color: #000; font-family: inherit; font-size: 0.7rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; display: flex; align-items: center; justify-content: center; gap: 0.5rem; }
	.btn-connect:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 5px 20px rgba(0, 255, 136, 0.4); }
	.btn-connect:disabled { opacity: 0.6; cursor: not-allowed; }
	.spinner { width: 12px; height: 12px; border: 2px solid rgba(0, 0, 0, 0.2); border-top-color: #000; border-radius: 50%; animation: spin 0.8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.quick-connect { padding: 1rem; border-bottom: 1px solid rgba(0, 255, 136, 0.1); max-height: 280px; display: flex; flex-direction: column; }
	.search-wrapper { position: relative; margin-bottom: 0.5rem; }
	.search-input { width: 100%; padding: 0.5rem 0.6rem 0.5rem 2rem; background: rgba(0, 0, 0, 0.5); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #00ff88; font-family: 'Share Tech Mono', monospace; font-size: 0.7rem; outline: none; transition: all 0.2s ease; }
	.search-input::placeholder { color: #444; }
	.search-input:focus { border-color: #00ff88; box-shadow: 0 0 10px rgba(0, 255, 136, 0.2); }
	.search-icon { position: absolute; left: 0.6rem; top: 50%; transform: translateY(-50%); font-size: 0.7rem; opacity: 0.5; pointer-events: none; }
	.device-list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 0.5rem; }
	.device-group { display: flex; flex-direction: column; gap: 0.25rem; }
	.group-label { font-size: 0.5rem; font-weight: 700; letter-spacing: 1.5px; color: #555; padding: 0.25rem 0; border-bottom: 1px solid rgba(255, 255, 255, 0.05); margin-bottom: 0.25rem; }
	.device-item { width: 100%; display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.5rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 6px; cursor: pointer; transition: all 0.2s ease; animation: deviceAppear 0.15s ease-out forwards; animation-delay: calc(var(--device-index) * 0.02s); opacity: 0; }
	@keyframes deviceAppear { from { opacity: 0; transform: translateX(-5px); } to { opacity: 1; transform: translateX(0); } }
	.device-item:hover { border-color: rgba(0, 255, 136, 0.3); background: rgba(0, 255, 136, 0.05); }
	.device-item.panorama { border-left: 2px solid #00d4ff; }
	.device-item.panorama:hover { border-color: #00d4ff; background: rgba(0, 212, 255, 0.05); }
	.device-item.test-device { border-left: 2px solid #ffcc00; }
	.device-item.test-device:hover { border-color: #ffcc00; background: rgba(255, 204, 0, 0.05); }
	.device-item.firewall { border-left: 2px solid #ff8800; }
	.device-item.firewall.connected { border-left-color: #00ff88; }
	.device-icon { font-size: 0.8rem; }
	.device-info { flex: 1; display: flex; flex-direction: column; gap: 0.1rem; min-width: 0; text-align: left; }
	.device-name { font-size: 0.65rem; font-weight: 600; color: #ddd; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.device-host { font-size: 0.55rem; color: #666; font-family: 'Share Tech Mono', monospace; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.device-group-tag { font-size: 0.45rem; padding: 0.1rem 0.3rem; background: rgba(255, 255, 255, 0.05); border-radius: 3px; color: #666; white-space: nowrap; }
	.no-firewalls { padding: 0.75rem; text-align: center; }
	.no-firewalls .hint { font-size: 0.6rem; color: #555; }
	.loading-firewalls { display: flex; align-items: center; justify-content: center; gap: 0.5rem; padding: 0.75rem; font-size: 0.65rem; color: #666; }
	.spinner-small { width: 10px; height: 10px; border: 2px solid rgba(0, 255, 136, 0.2); border-top-color: #00ff88; border-radius: 50%; animation: spin 0.8s linear infinite; }

	.sessions-list { flex: 1; overflow-y: auto; padding: 1rem; }
	.no-sessions { color: #444; font-size: 0.75rem; text-align: center; padding: 1rem 0; }
	.session-item { width: 100%; display: flex; justify-content: space-between; align-items: center; padding: 0.6rem 0.75rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 136, 0.1); border-radius: 8px; margin-bottom: 0.5rem; cursor: pointer; transition: all 0.2s ease; animation: sessionAppear 0.2s ease-out forwards; animation-delay: calc(var(--session-index) * 0.05s); opacity: 0; }
	@keyframes sessionAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.session-item:hover { border-color: #00ff88; background: rgba(0, 255, 136, 0.05); }
	.session-item.active { border-color: #00ff88; background: rgba(0, 255, 136, 0.1); box-shadow: 0 0 15px rgba(0, 255, 136, 0.2); }
	.session-info { display: flex; align-items: center; gap: 0.5rem; }
	.session-icon { font-size: 1rem; }
	.session-host { font-size: 0.75rem; color: #00ff88; font-family: 'Share Tech Mono', monospace; }
	.session-status { display: flex; align-items: center; gap: 0.3rem; font-size: 0.55rem; padding: 0.2rem 0.5rem; border-radius: 10px; background: rgba(255, 255, 255, 0.05); color: #666; }
	.session-status.connected { background: rgba(0, 255, 136, 0.15); color: #00ff88; }
	.status-dot { width: 5px; height: 5px; border-radius: 50%; background: #666; }
	.session-status.connected .status-dot { background: #00ff88; box-shadow: 0 0 6px #00ff88; }
	.session-item.focused { border-color: rgba(0, 200, 255, 0.6); background: linear-gradient(135deg, rgba(0, 200, 255, 0.1) 0%, rgba(255, 255, 255, 0.03) 100%); animation: focusedSessionGlow 3s ease-in-out infinite; }
	@keyframes focusedSessionGlow { 0%, 100% { box-shadow: inset 0 0 15px rgba(0, 200, 255, 0.1), 0 0 10px rgba(0, 200, 255, 0.2); border-color: rgba(0, 200, 255, 0.5); } 50% { box-shadow: inset 0 0 25px rgba(0, 200, 255, 0.15), 0 0 20px rgba(0, 200, 255, 0.35), 0 0 30px rgba(255, 255, 255, 0.1); border-color: rgba(255, 255, 255, 0.7); } }
	.session-badges { display: flex; align-items: center; gap: 0.4rem; }
	.focus-badge { font-size: 0.5rem; padding: 0.15rem 0.4rem; border-radius: 6px; font-weight: 700; letter-spacing: 0.5px; background: rgba(0, 200, 255, 0.2); color: #00c8ff; border: 1px solid rgba(0, 200, 255, 0.4); animation: focusBadgePulse 2s ease-in-out infinite; }
	@keyframes focusBadgePulse { 0%, 100% { box-shadow: 0 0 5px rgba(0, 200, 255, 0.3); } 50% { box-shadow: 0 0 12px rgba(0, 200, 255, 0.5), 0 0 20px rgba(255, 255, 255, 0.2); } }
	.focus-badge.omnis-active { background: rgba(239, 68, 68, 0.2); color: #ef4444; border-color: rgba(239, 68, 68, 0.3); animation: omnisBadgePulse 1.5s ease-in-out infinite; }
	@keyframes omnisBadgePulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.7; } }

	.terminal-area { flex: 1; display: flex; flex-direction: column; overflow: hidden; z-index: 10; }

	/* Session Tab Bar */
	.session-tabs {
		display: flex;
		align-items: center;
		gap: 2px;
		padding: 4px 8px;
		background: rgba(5, 5, 15, 0.98);
		border-bottom: 1px solid rgba(0, 255, 136, 0.15);
		overflow-x: auto;
		flex-shrink: 0;
	}
	.session-tabs::-webkit-scrollbar { height: 4px; }
	.session-tabs::-webkit-scrollbar-track { background: transparent; }
	.session-tabs::-webkit-scrollbar-thumb { background: rgba(0, 255, 136, 0.2); border-radius: 2px; }
	.session-tab {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 6px 10px;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 6px 6px 0 0;
		color: #666;
		font-family: 'Share Tech Mono', monospace;
		font-size: 11px;
		cursor: pointer;
		transition: all 0.15s ease;
		white-space: nowrap;
		max-width: 180px;
	}
	.session-tab:hover { background: rgba(0, 255, 136, 0.05); border-color: rgba(0, 255, 136, 0.2); color: #7dffb3; }
	.session-tab.active {
		background: rgba(0, 255, 136, 0.1);
		border-color: rgba(0, 255, 136, 0.3);
		border-bottom-color: transparent;
		color: #00ff88;
		margin-bottom: -1px;
		padding-bottom: 7px;
	}
	.session-tab.disconnected { opacity: 0.6; }
	.session-tab.disconnected .tab-icon { filter: grayscale(1); }
	.session-tab.focused { border-color: rgba(0, 200, 255, 0.4); }
	.session-tab.focused.active { border-color: rgba(0, 200, 255, 0.6); border-bottom-color: transparent; }
	.tab-icon { font-size: 12px; }
	.tab-name { overflow: hidden; text-overflow: ellipsis; max-width: 120px; }
	.tab-focus-badge { font-size: 10px; }
	.tab-close {
		margin-left: auto;
		padding: 0 4px;
		background: transparent;
		border: none;
		color: #555;
		font-size: 14px;
		line-height: 1;
		cursor: pointer;
		border-radius: 3px;
		transition: all 0.15s ease;
	}
	.tab-close:hover { background: rgba(255, 0, 85, 0.3); color: #ff6b6b; }
	.new-tab-btn {
		padding: 4px 12px;
		background: transparent;
		border: 1px dashed rgba(0, 255, 136, 0.2);
		border-radius: 6px;
		color: #444;
		font-size: 16px;
		cursor: pointer;
		transition: all 0.15s ease;
	}
	.new-tab-btn:hover { border-color: #00ff88; color: #00ff88; background: rgba(0, 255, 136, 0.05); }

	.terminal-header { display: flex; align-items: center; padding: 0.6rem 1rem; background: rgba(10, 10, 20, 0.95); border-bottom: 1px solid rgba(0, 255, 136, 0.2); }
	.header-left { display: flex; align-items: center; gap: 0.75rem; }
	.terminal-icon { font-size: 1.25rem; }
	.terminal-title { font-size: 0.8rem; font-weight: 600; color: #00ff88; font-family: 'Share Tech Mono', monospace; text-shadow: 0 0 10px rgba(0, 255, 136, 0.5); }
	.terminal-profile { font-size: 0.6rem; padding: 0.2rem 0.5rem; background: rgba(0, 212, 255, 0.15); border-radius: 4px; color: #00d4ff; }
	.header-center { flex: 1; text-align: center; }
	.terminal-status { font-size: 0.7rem; color: #666; }
	.header-right { display: flex; gap: 0.5rem; }
	.btn-predict { padding: 0.4rem 0.75rem; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.15); border-radius: 6px; color: #666; font-family: inherit; font-size: 0.6rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; display: flex; align-items: center; gap: 0.4rem; }
	.btn-predict:hover { background: rgba(0, 255, 136, 0.1); border-color: rgba(0, 255, 136, 0.3); color: #00ff88; }
	.btn-predict.active { background: rgba(0, 255, 136, 0.15); border-color: #00ff88; color: #00ff88; box-shadow: 0 0 10px rgba(0, 255, 136, 0.2); }
	.predict-status { padding: 0.1rem 0.35rem; border-radius: 3px; font-size: 0.5rem; font-weight: 700; letter-spacing: 0.5px; transition: all 0.2s ease; }
	.btn-predict.active .predict-status { background: #00ff88; color: #000; }
	.btn-predict:not(.active) .predict-status { background: rgba(255, 255, 255, 0.1); color: #666; }
	.btn-library { padding: 0.4rem 0.75rem; background: rgba(0, 212, 255, 0.1); border: 1px solid rgba(0, 212, 255, 0.3); border-radius: 6px; color: #00d4ff; font-family: inherit; font-size: 0.6rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.btn-library:hover { background: rgba(0, 212, 255, 0.2); border-color: #00d4ff; }
	.btn-library.active { background: rgba(0, 212, 255, 0.25); border-color: #00d4ff; box-shadow: 0 0 10px rgba(0, 212, 255, 0.3); }
	.btn-disconnect { padding: 0.4rem 0.75rem; background: rgba(255, 0, 85, 0.15); border: 1px solid rgba(255, 0, 85, 0.3); border-radius: 6px; color: #ff6b6b; font-family: inherit; font-size: 0.6rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.btn-disconnect:hover { background: rgba(255, 0, 85, 0.25); border-color: #ff0055; }
	.btn-focus { padding: 0.4rem 0.75rem; background: rgba(0, 200, 255, 0.08); border: 1px solid rgba(0, 200, 255, 0.2); border-radius: 6px; color: rgba(0, 200, 255, 0.6); font-family: inherit; font-size: 0.6rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; display: flex; align-items: center; gap: 0.4rem; }
	.btn-focus:hover:not(:disabled) { background: rgba(0, 200, 255, 0.15); border-color: rgba(0, 200, 255, 0.4); color: #00c8ff; }
	.btn-focus.active { background: rgba(0, 200, 255, 0.2); border-color: rgba(0, 200, 255, 0.6); color: #fff; animation: btnFocusPulse 2s ease-in-out infinite; }
	@keyframes btnFocusPulse { 0%, 100% { box-shadow: 0 0 10px rgba(0, 200, 255, 0.3), 0 0 20px rgba(0, 200, 255, 0.15); border-color: rgba(0, 200, 255, 0.6); } 50% { box-shadow: 0 0 20px rgba(0, 200, 255, 0.5), 0 0 40px rgba(0, 200, 255, 0.3), 0 0 60px rgba(255, 255, 255, 0.2); border-color: rgba(255, 255, 255, 0.8); } }
	.btn-focus.omnis-active { background: rgba(239, 68, 68, 0.2); border-color: #ef4444; color: #ef4444; box-shadow: 0 0 10px rgba(239, 68, 68, 0.3); animation: omnisActivePulse 1.5s ease-in-out infinite; }
	@keyframes omnisActivePulse { 0%, 100% { box-shadow: 0 0 10px rgba(239, 68, 68, 0.3); } 50% { box-shadow: 0 0 20px rgba(239, 68, 68, 0.5); } }
	.btn-focus:disabled { opacity: 0.6; cursor: not-allowed; }
	.spinner-tiny { width: 10px; height: 10px; border: 2px solid rgba(0, 200, 255, 0.3); border-top-color: #00c8ff; border-radius: 50%; animation: spin 0.8s linear infinite; }

	.terminal-main { flex: 1; display: flex; overflow: hidden; }
	.terminal-wrapper { flex: 1; position: relative; background: #030308; overflow: hidden; }
	.command-library-panel { width: 420px; overflow: hidden; }
	.terminal-scanline { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.5), transparent); animation: terminalScan 3s linear infinite; z-index: 10; pointer-events: none; }
	@keyframes terminalScan { 0% { transform: translateY(0); } 100% { transform: translateY(100vh); } }
	.terminal-container { height: calc(100% - 28px); padding: 0.5rem; padding-bottom: 0; }
	.terminal-container :global(.xterm) { height: 100%; }
	.terminal-container :global(.xterm-viewport) { background: transparent !important; }
	.autocomplete-anchor { position: absolute; bottom: 8px; left: 8px; right: 8px; z-index: 50; }

	.no-terminal { flex: 1; display: flex; align-items: center; justify-content: center; background: #030308; position: relative; overflow: hidden; }
	.no-terminal-bg { position: absolute; inset: 0; }
	.ghost-float { position: absolute; font-size: 2rem; opacity: 0.1; animation: ghostFloat 8s ease-in-out infinite; left: calc(var(--ghost-index) * 12% + 2%); top: calc(var(--ghost-index) * 10% + 5%); animation-delay: calc(var(--ghost-index) * 0.5s); }
	@keyframes ghostFloat { 0%, 100% { transform: translateY(0) rotate(0deg); } 50% { transform: translateY(-30px) rotate(10deg); } }
	.no-terminal-content { text-align: center; color: #555; z-index: 1; }
	.big-ghost { width: 120px; height: 120px; margin: 0 auto 1rem; filter: drop-shadow(0 0 20px rgba(0, 255, 136, 0.3)); }
	.big-ghost svg { width: 100%; height: 100%; }
	.no-terminal-content h2 { margin: 0 0 0.5rem; font-size: 1.5rem; font-weight: 900; letter-spacing: 3px; color: #00ff88; text-shadow: 0 0 20px rgba(0, 255, 136, 0.5); }
	.no-terminal-content h2 .ssh { color: #00d4ff; }
	.no-terminal-content p { margin: 0 0 1rem; font-size: 0.8rem; color: #666; }
	.hint-keys { display: flex; justify-content: center; gap: 1rem; font-size: 0.6rem; color: #444; margin-bottom: 1.5rem; }
	.hint-keys .key { font-size: 0.9rem; }

	.empty-main { flex: 1; display: flex; overflow: hidden; }
	.no-terminal.with-library { flex: 1; }
	.btn-browse-commands { padding: 0.6rem 1.25rem; background: rgba(0, 212, 255, 0.1); border: 1px solid rgba(0, 212, 255, 0.3); border-radius: 8px; color: #00d4ff; font-family: inherit; font-size: 0.75rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
	.btn-browse-commands:hover { background: rgba(0, 212, 255, 0.2); border-color: #00d4ff; box-shadow: 0 0 15px rgba(0, 212, 255, 0.3); }

	/* Status Bar */
	.terminal-status-bar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 4px 12px;
		background: rgba(0, 20, 10, 0.95);
		border-top: 1px solid rgba(0, 255, 136, 0.2);
		font-size: 11px;
		font-family: 'Share Tech Mono', monospace;
		color: #7dffb3;
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		z-index: 20;
	}
	.terminal-status-bar .status-left,
	.terminal-status-bar .status-right {
		display: flex;
		align-items: center;
		gap: 4px;
	}
	.terminal-status-bar .status-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		display: inline-block;
		margin-right: 4px;
	}
	.terminal-status-bar .status-dot.connected {
		background: #00ff88;
		box-shadow: 0 0 6px #00ff88;
	}
	.terminal-status-bar .status-dot:not(.connected) {
		background: #ff5555;
		box-shadow: 0 0 4px #ff5555;
	}
	.terminal-status-bar .status-sep {
		opacity: 0.4;
		margin: 0 4px;
	}
	.terminal-status-bar .log-indicator {
		color: #ffcc00;
		font-size: 10px;
		padding: 1px 6px;
		background: rgba(255, 204, 0, 0.1);
		border-radius: 3px;
		border: 1px solid rgba(255, 204, 0, 0.2);
	}

	/* Context Menu */
	.context-menu {
		position: fixed;
		z-index: 1000;
		min-width: 180px;
		background: rgba(10, 10, 20, 0.98);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		padding: 4px;
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5), 0 0 20px rgba(0, 255, 136, 0.1);
		backdrop-filter: blur(10px);
	}
	.context-item {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: #7dffb3;
		font-family: 'Share Tech Mono', monospace;
		font-size: 12px;
		cursor: pointer;
		transition: all 0.15s ease;
		text-align: left;
	}
	.context-item:hover {
		background: rgba(0, 255, 136, 0.15);
		color: #00ff88;
	}
	.context-icon {
		font-size: 14px;
	}
	.context-separator {
		height: 1px;
		background: rgba(0, 255, 136, 0.15);
		margin: 4px 8px;
	}

	@media (max-width: 768px) { .sidebar { width: 100%; max-height: 50vh; } .page { flex-direction: column; } .command-library-panel { width: 100%; } }
</style>
