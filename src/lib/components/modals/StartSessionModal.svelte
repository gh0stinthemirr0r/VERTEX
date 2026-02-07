<script lang="ts">
	import { fly, fade, slide } from 'svelte/transition';
	import { backOut } from 'svelte/easing';
	import { X, Wifi, Key, Server, Eye, EyeOff, AlertCircle, Shield, Zap, Clock, Star, Trash2, History } from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import { connect } from '$api/commands';
	import { sessionState } from '$state/session.svelte';
	import { onMount } from 'svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		onSuccess?: (sessionId: string) => void;
	}

	let { isOpen, onClose, onSuccess }: Props = $props();

	// Connection History Types
	interface SavedHost {
		host: string;
		port: number;
		username: string;
		pinned: boolean;
		lastConnected: number;
	}

	// Form State
	let hostname = $state('');
	let port = $state(22);
	let username = $state('admin');
	let password = $state('');
	let sessionName = $state('');
	let showPassword = $state(false);
	let isConnecting = $state(false);
	let errorMessage = $state('');
	let modalReady = $state(false);

	// Connection History State
	let savedHosts = $state<SavedHost[]>([]);
	let showConnectionHistory = $state(false);

	// Load saved hosts on mount
	onMount(() => {
		loadSavedHosts();
	});

	function loadSavedHosts() {
		try {
			const saved = localStorage.getItem('vortex-saved-hosts');
			if (saved) {
				const parsed = JSON.parse(saved);
				savedHosts = parsed.map((h: any) => ({
					...h,
					pinned: h.pinned ?? false,
					lastConnected: h.lastConnected ?? Date.now()
				}));
			}
		} catch (e) {
			console.error('Failed to load saved hosts:', e);
		}
	}

	function saveSavedHosts() {
		try {
			localStorage.setItem('vortex-saved-hosts', JSON.stringify(savedHosts));
		} catch (e) {
			console.error('Failed to save hosts:', e);
		}
	}

	function saveCurrentHost() {
		if (!hostname) return;
		const existingIndex = savedHosts.findIndex(
			h => h.host === hostname && h.port === port && h.username === username
		);
		if (existingIndex >= 0) {
			savedHosts[existingIndex].lastConnected = Date.now();
			savedHosts = [...savedHosts];
		} else {
			savedHosts = [...savedHosts, {
				host: hostname,
				port,
				username: username || 'admin',
				pinned: false,
				lastConnected: Date.now()
			}];
		}
		saveSavedHosts();
	}

	function deleteSavedHost(index: number) {
		savedHosts = savedHosts.filter((_, i) => i !== index);
		saveSavedHosts();
	}

	function togglePinHost(index: number) {
		savedHosts[index].pinned = !savedHosts[index].pinned;
		savedHosts = [...savedHosts];
		saveSavedHosts();
	}

	function clearConnectionHistory() {
		// Keep only pinned entries
		savedHosts = savedHosts.filter(h => h.pinned);
		saveSavedHosts();
	}

	function clearAllConnectionHistory() {
		savedHosts = [];
		saveSavedHosts();
		showConnectionHistory = false;
	}

	function selectSavedHost(savedHost: SavedHost) {
		hostname = savedHost.host;
		port = savedHost.port;
		username = savedHost.username;
		showConnectionHistory = false;
	}

	// Sort: pinned first, then by most recent
	const sortedHosts = $derived(
		[...savedHosts].sort((a, b) => {
			if (a.pinned && !b.pinned) return -1;
			if (!a.pinned && b.pinned) return 1;
			return b.lastConnected - a.lastConnected;
		})
	);

	function formatLastConnected(timestamp: number): string {
		const now = Date.now();
		const diff = now - timestamp;
		const minutes = Math.floor(diff / 60000);
		const hours = Math.floor(diff / 3600000);
		const days = Math.floor(diff / 86400000);

		if (minutes < 1) return 'Just now';
		if (minutes < 60) return `${minutes}m ago`;
		if (hours < 24) return `${hours}h ago`;
		if (days < 7) return `${days}d ago`;
		return new Date(timestamp).toLocaleDateString();
	}

	$effect(() => {
		if (isOpen) {
			modalReady = false;
			setTimeout(() => modalReady = true, 50);
			document.body.style.overflow = 'hidden';
			loadSavedHosts(); // Refresh on open
		} else {
			document.body.style.overflow = '';
			showConnectionHistory = false;
		}
	});

	const isValid = $derived(
		hostname.trim().length > 0 &&
		username.trim().length > 0 &&
		password.length > 0
	);

	async function handleConnect() {
		if (!isValid) return;
		isConnecting = true;
		errorMessage = '';

		try {
			const hostToConnect = hostname.trim();
			const nameForSession = sessionName.trim() || undefined;

			const result = await connect({
				host: hostToConnect,
				port,
				username: username.trim(),
				password,
				mode: nameForSession
			});
			const sessionId = result.session_id;

			// Add session to session state so TacEng and other pages can see it
			sessionState.setSession({
				id: sessionId,
				firewall_host: hostToConnect,
				firewall_name: nameForSession,
				started_at: new Date().toISOString(),
				status: result.status,
				buckets_executed: [],
				findings: []
			});
			sessionState.setActiveSession(sessionId);

			// Save to connection history on successful connect
			saveCurrentHost();

			hostname = '';
			password = '';
			sessionName = '';
			onSuccess?.(sessionId);
			onClose();
		} catch (e) {
			errorMessage = e instanceof Error ? e.message : 'Connection failed';
		} finally {
			isConnecting = false;
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') onClose();
		else if (event.key === 'Enter' && isValid && !isConnecting) handleConnect();
	}

	function handleOverlayClick(event: MouseEvent) {
		if (event.target === event.currentTarget) onClose();
	}
</script>

<svelte:window on:keydown={handleKeydown} />

{#if isOpen}
	<div class="modal-overlay" class:ready={modalReady} onclick={handleOverlayClick} role="dialog" aria-modal="true" tabindex="-1" transition:fade={{ duration: 200 }}>
		<div class="ambient-layer">
			<div class="ambient-orb orb-1"></div>
			<div class="ambient-orb orb-2"></div>
		</div>

		<div class="modal-content glass-panel" onclick={(e) => e.stopPropagation()} transition:fly={{ y: 30, duration: 300, easing: backOut }}>
			<div class="racing-light-top"></div>

			<header class="modal-header">
				<div class="header-icon-wrapper">
					<Wifi size={24} strokeWidth={1.5} />
					<div class="icon-ring"></div>
				</div>
				<div class="header-text">
					<GlowText as="h2" color="cyan" size="xl">Connect to Firewall</GlowText>
					<span class="header-subtitle">Establish SSH connection</span>
				</div>
				<button class="close-btn" onclick={onClose} aria-label="Close">
					<X size={20} strokeWidth={1.5} />
				</button>
			</header>

			<div class="modal-body">
				{#if errorMessage}
					<div class="error-banner" in:fly={{ y: -10, duration: 200 }}>
						<AlertCircle size={18} />
						<span class="error-text">{errorMessage}</span>
						<button class="error-dismiss" onclick={() => errorMessage = ''}>
							<X size={14} />
						</button>
					</div>
				{/if}

				<div class="form-section">
					<div class="form-group">
						<label for="hostname">
							<Server size={16} />
							<span>Hostname / IP Address</span>
						</label>
						<div class="input-wrapper host-input-wrapper">
							<input
								id="hostname"
								type="text"
								bind:value={hostname}
								placeholder="192.168.1.1 or firewall.example.com"
								disabled={isConnecting}
								class:has-value={hostname.length > 0}
								onfocus={() => showConnectionHistory = true}
								onblur={() => setTimeout(() => showConnectionHistory = false, 200)}
							/>
							{#if savedHosts.length > 0}
								<button
									type="button"
									class="history-toggle"
									onclick={() => showConnectionHistory = !showConnectionHistory}
									disabled={isConnecting}
									title="Connection history"
								>
									<History size={16} />
									<span class="history-count">{savedHosts.length}</span>
								</button>
							{/if}
							<div class="input-glow"></div>
						</div>

						<!-- Connection History Dropdown -->
						{#if showConnectionHistory && savedHosts.length > 0}
							<div class="connection-history-dropdown" transition:slide={{ duration: 150 }}>
								<div class="history-header">
									<span class="history-title">
										<Clock size={12} />
										Connection History
									</span>
									<div class="history-actions">
										<button
											type="button"
											class="history-clear-btn"
											onmousedown={(e) => { e.preventDefault(); clearConnectionHistory(); }}
											title="Clear unpinned entries"
										>
											Clear
										</button>
										<button
											type="button"
											class="history-clear-all-btn"
											onmousedown={(e) => { e.preventDefault(); clearAllConnectionHistory(); }}
											title="Clear all entries"
										>
											Clear All
										</button>
									</div>
								</div>
								<div class="history-list">
									{#each sortedHosts as savedHost, index (savedHost.host + savedHost.port + savedHost.username)}
										<div class="history-item" class:pinned={savedHost.pinned}>
											<button
												type="button"
												class="history-pin-btn"
												onmousedown={(e) => { e.preventDefault(); togglePinHost(savedHosts.indexOf(savedHost)); }}
												title={savedHost.pinned ? 'Unpin' : 'Pin to favorites'}
											>
												<Star size={14} fill={savedHost.pinned ? 'currentColor' : 'none'} />
											</button>
											<button
												type="button"
												class="history-select-btn"
												onmousedown={(e) => { e.preventDefault(); selectSavedHost(savedHost); }}
											>
												<span class="history-host-info">
													<span class="history-host-name">{savedHost.host}</span>
													<span class="history-host-meta">
														<span class="history-user">{savedHost.username}@:{savedHost.port}</span>
														<span class="history-time">{formatLastConnected(savedHost.lastConnected)}</span>
													</span>
												</span>
											</button>
											<button
												type="button"
												class="history-delete-btn"
												onmousedown={(e) => { e.preventDefault(); deleteSavedHost(savedHosts.indexOf(savedHost)); }}
												title="Remove from history"
											>
												<Trash2 size={14} />
											</button>
										</div>
									{/each}
								</div>
							</div>
						{/if}

						{#if savedHosts.length === 0 && showConnectionHistory}
							<div class="connection-history-dropdown empty-history" transition:slide={{ duration: 150 }}>
								<div class="empty-history-message">
									<Clock size={20} />
									<span>No connection history yet</span>
									<span class="empty-hint">Connect to a firewall to save it here</span>
								</div>
							</div>
						{/if}
					</div>

					<div class="form-row">
						<div class="form-group port-group">
							<label for="port">Port</label>
							<div class="input-wrapper">
								<input
									id="port"
									type="number"
									bind:value={port}
									min="1"
									max="65535"
									disabled={isConnecting}
								/>
								<div class="input-glow"></div>
							</div>
						</div>

						<div class="form-group flex-2">
							<label for="session-name">Session Name <span class="optional">(Optional)</span></label>
							<div class="input-wrapper">
								<input
									id="session-name"
									type="text"
									bind:value={sessionName}
									placeholder="e.g., PA-5220-Primary"
									disabled={isConnecting}
								/>
								<div class="input-glow"></div>
							</div>
						</div>
					</div>
				</div>

				<div class="divider">
					<div class="divider-line"></div>
					<span class="divider-text"><Shield size={14} /> Authentication</span>
					<div class="divider-line"></div>
				</div>

				<div class="form-section">
					<div class="form-group">
						<label for="username">Username</label>
						<div class="input-wrapper">
							<input
								id="username"
								type="text"
								bind:value={username}
								placeholder="admin"
								disabled={isConnecting}
							/>
							<div class="input-glow"></div>
						</div>
					</div>

					<div class="form-group">
						<label for="password">
							<Key size={16} />
							<span>Password</span>
						</label>
						<div class="input-wrapper password-wrapper">
							<input
								id="password"
								type={showPassword ? 'text' : 'password'}
								bind:value={password}
								placeholder="Enter password"
								disabled={isConnecting}
							/>
							<button
								type="button"
								class="toggle-password"
								onclick={() => showPassword = !showPassword}
								aria-label={showPassword ? 'Hide password' : 'Show password'}
							>
								{#if showPassword}
									<EyeOff size={18} />
								{:else}
									<Eye size={18} />
								{/if}
							</button>
							<div class="input-glow"></div>
						</div>
					</div>
				</div>

				<div class="connection-hint glass-inner">
					<Zap size={16} />
					<p>Connection uses SSH with specified credentials. Ensure the firewall allows SSH access from this machine.</p>
				</div>
			</div>

			<footer class="modal-footer">
				<NeonButton variant="ghost" onclick={onClose} disabled={isConnecting}>
					Cancel
				</NeonButton>
				<NeonButton
					variant="primary"
					onclick={handleConnect}
					disabled={!isValid || isConnecting}
					loading={isConnecting}
				>
					<Wifi size={18} />
					{isConnecting ? 'Connecting...' : 'Connect'}
				</NeonButton>
			</footer>

			<div class="racing-light-bottom"></div>
		</div>
	</div>
{/if}

<style>
	.modal-overlay{position:fixed;inset:0;background:rgba(5,10,20,0.85);backdrop-filter:blur(8px);-webkit-backdrop-filter:blur(8px);display:flex;align-items:center;justify-content:center;z-index:1000;padding:var(--space-4);opacity:0;transition:opacity 0.2s ease}.modal-overlay.ready{opacity:1}
	.ambient-layer{position:fixed;inset:0;pointer-events:none;overflow:hidden}.ambient-orb{position:absolute;border-radius:50%;filter:blur(100px);opacity:0.25}.orb-1{width:350px;height:350px;background:radial-gradient(circle,#00f5ff 0%,transparent 70%);top:10%;right:20%;animation:orbFloat 8s ease-in-out infinite}.orb-2{width:280px;height:280px;background:radial-gradient(circle,#bf00ff 0%,transparent 70%);bottom:20%;left:15%;animation:orbFloat 10s ease-in-out infinite reverse}@keyframes orbFloat{0%,100%{transform:translate(0,0) scale(1);opacity:0.2}50%{transform:translate(30px,-20px) scale(1.1);opacity:0.3}}
	.modal-content{position:relative;width:100%;max-width:520px;background:rgba(10,15,30,0.9);border:1px solid rgba(0,245,255,0.2);border-radius:var(--radius-xl,1rem);overflow:hidden;box-shadow:0 0 40px rgba(0,245,255,0.15),0 25px 50px rgba(0,0,0,0.5)}.glass-panel::before{content:'';position:absolute;top:0;left:0;right:0;height:1px;background:linear-gradient(90deg,transparent 0%,rgba(0,245,255,0.5) 30%,rgba(191,0,255,0.5) 70%,transparent 100%)}
	.racing-light-top,.racing-light-bottom{position:absolute;left:0;right:0;height:2px;overflow:hidden}.racing-light-top{top:0}.racing-light-bottom{bottom:0}.racing-light-top::after,.racing-light-bottom::after{content:'';position:absolute;width:40%;height:100%;background:linear-gradient(90deg,transparent,var(--neon-cyan,#00f5ff),transparent);box-shadow:0 0 15px var(--neon-cyan,#00f5ff);animation:racingLight 4s ease-in-out infinite}.racing-light-bottom::after{animation-delay:-2s;background:linear-gradient(90deg,transparent,var(--neon-violet,#bf00ff),transparent);box-shadow:0 0 15px var(--neon-violet,#bf00ff)}@keyframes racingLight{0%,100%{left:-40%;opacity:0}10%,90%{opacity:1}50%{left:100%}}
	.modal-header{display:flex;align-items:center;gap:var(--space-4);padding:var(--space-5);border-bottom:1px solid rgba(255,255,255,0.05)}.header-icon-wrapper{position:relative;display:flex;align-items:center;justify-content:center;width:52px;height:52px;background:linear-gradient(135deg,rgba(0,245,255,0.15),rgba(191,0,255,0.1));border:1px solid rgba(0,245,255,0.3);border-radius:var(--radius-lg);color:var(--neon-cyan,#00f5ff)}.icon-ring{position:absolute;inset:-4px;border:1px solid var(--neon-cyan,#00f5ff);border-radius:calc(var(--radius-lg) + 4px);opacity:0;animation:ringPulse 2s ease-in-out infinite}@keyframes ringPulse{0%,100%{opacity:0;transform:scale(1)}50%{opacity:0.4;transform:scale(1.05)}}.header-text{flex:1;display:flex;flex-direction:column;gap:var(--space-1)}.header-subtitle{font-size:var(--text-sm);color:var(--text-tertiary,#64748b)}.close-btn{display:flex;align-items:center;justify-content:center;width:36px;height:36px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.1);border-radius:var(--radius-md);color:var(--text-tertiary,#64748b);cursor:pointer;transition:all 0.2s ease}.close-btn:hover{background:rgba(255,51,102,0.1);border-color:#ff3366;color:#ff3366}
	.modal-body{padding:var(--space-5);display:flex;flex-direction:column;gap:var(--space-5)}
	.error-banner{display:flex;align-items:center;gap:var(--space-3);padding:var(--space-3) var(--space-4);background:rgba(255,51,102,0.1);border:1px solid rgba(255,51,102,0.3);border-radius:var(--radius-lg);color:#ff3366}.error-text{flex:1;font-size:var(--text-sm)}.error-dismiss{display:flex;align-items:center;justify-content:center;width:24px;height:24px;background:transparent;border:none;color:#ff3366;cursor:pointer;opacity:0.7;transition:opacity 0.2s ease}.error-dismiss:hover{opacity:1}
	.form-section{display:flex;flex-direction:column;gap:var(--space-4)}.form-group{display:flex;flex-direction:column;gap:var(--space-2);position:relative}.form-group label{display:flex;align-items:center;gap:var(--space-2);font-size:var(--text-sm);font-weight:500;color:var(--text-secondary,#94a3b8)}.optional{font-weight:400;color:var(--text-tertiary,#64748b)}
	.input-wrapper{position:relative}.input-wrapper input{width:100%;padding:var(--space-3) var(--space-4);background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.1);border-radius:var(--radius-lg);color:var(--text-primary,#f1f5f9);font-size:var(--text-sm);font-family:inherit;transition:all 0.2s ease}.input-wrapper input::placeholder{color:var(--text-tertiary,#64748b)}.input-wrapper input:focus{outline:none;border-color:var(--neon-cyan,#00f5ff);background:rgba(0,245,255,0.03)}.input-wrapper input:focus~.input-glow{opacity:1}.input-wrapper input:disabled{opacity:0.5;cursor:not-allowed}.input-glow{position:absolute;inset:-1px;border-radius:var(--radius-lg);background:var(--neon-cyan,#00f5ff);filter:blur(8px);opacity:0;transition:opacity 0.2s ease;z-index:-1;pointer-events:none}
	.host-input-wrapper{position:relative}.host-input-wrapper input{padding-right:60px}
	.history-toggle{position:absolute;right:8px;top:50%;transform:translateY(-50%);display:flex;align-items:center;gap:4px;padding:6px 10px;background:rgba(0,245,255,0.1);border:1px solid rgba(0,245,255,0.2);border-radius:var(--radius-md);color:var(--neon-cyan,#00f5ff);cursor:pointer;transition:all 0.2s ease;font-size:var(--text-xs)}.history-toggle:hover{background:rgba(0,245,255,0.2);border-color:rgba(0,245,255,0.4)}.history-toggle:disabled{opacity:0.5;cursor:not-allowed}.history-count{font-weight:600;font-size:10px;background:rgba(0,245,255,0.2);padding:2px 6px;border-radius:var(--radius-full)}
	.connection-history-dropdown{position:absolute;top:100%;left:0;right:0;margin-top:8px;background:rgba(10,15,30,0.98);border:1px solid rgba(0,245,255,0.25);border-radius:var(--radius-lg);backdrop-filter:blur(20px);-webkit-backdrop-filter:blur(20px);box-shadow:0 10px 40px rgba(0,0,0,0.5),0 0 20px rgba(0,245,255,0.1);z-index:100;overflow:hidden}
	.history-header{display:flex;align-items:center;justify-content:space-between;padding:10px 12px;background:rgba(0,0,0,0.3);border-bottom:1px solid rgba(255,255,255,0.05)}.history-title{display:flex;align-items:center;gap:6px;font-size:var(--text-xs);font-weight:600;color:var(--text-secondary);text-transform:uppercase;letter-spacing:0.05em}.history-actions{display:flex;gap:8px}.history-clear-btn,.history-clear-all-btn{padding:4px 10px;font-size:10px;font-weight:500;background:transparent;border:1px solid rgba(255,255,255,0.1);border-radius:var(--radius-sm);color:var(--text-muted);cursor:pointer;transition:all 0.2s ease}.history-clear-btn:hover{background:rgba(255,255,255,0.05);border-color:rgba(255,255,255,0.2);color:var(--text-secondary)}.history-clear-all-btn:hover{background:rgba(255,51,102,0.1);border-color:rgba(255,51,102,0.3);color:#ff3366}
	.history-list{max-height:200px;overflow-y:auto}
	.history-item{display:flex;align-items:center;padding:8px 12px;border-bottom:1px solid rgba(255,255,255,0.03);transition:background 0.2s ease}.history-item:hover{background:rgba(0,245,255,0.05)}.history-item:last-child{border-bottom:none}.history-item.pinned{background:rgba(255,215,0,0.03)}.history-item.pinned .history-pin-btn{color:#ffd700}
	.history-pin-btn,.history-delete-btn{display:flex;align-items:center;justify-content:center;width:28px;height:28px;background:transparent;border:none;border-radius:var(--radius-sm);color:var(--text-muted);cursor:pointer;transition:all 0.2s ease;flex-shrink:0}.history-pin-btn:hover{background:rgba(255,215,0,0.1);color:#ffd700}.history-delete-btn:hover{background:rgba(255,51,102,0.1);color:#ff3366}
	.history-select-btn{flex:1;display:flex;align-items:center;padding:4px 8px;background:transparent;border:none;cursor:pointer;text-align:left}.history-host-info{display:flex;flex-direction:column;gap:2px}.history-host-name{font-size:var(--text-sm);font-weight:500;color:var(--text-primary)}.history-host-meta{display:flex;gap:12px;font-size:10px}.history-user{color:var(--neon-cyan,#00f5ff)}.history-time{color:var(--text-muted)}
	.empty-history{padding:20px}.empty-history-message{display:flex;flex-direction:column;align-items:center;gap:8px;color:var(--text-muted);text-align:center}.empty-history-message span{font-size:var(--text-sm)}.empty-hint{font-size:var(--text-xs);opacity:0.7}
	.password-wrapper input{padding-right:48px}.toggle-password{position:absolute;right:4px;top:50%;transform:translateY(-50%);display:flex;align-items:center;justify-content:center;width:40px;height:40px;background:transparent;border:none;color:var(--text-tertiary,#64748b);cursor:pointer;transition:color 0.2s ease}.toggle-password:hover{color:var(--neon-cyan,#00f5ff)}
	.form-row{display:flex;gap:var(--space-4)}.port-group{width:100px;flex-shrink:0}.port-group input{text-align:center}.flex-2{flex:1}
	.divider{display:flex;align-items:center;gap:var(--space-3);margin:var(--space-1) 0}.divider-line{flex:1;height:1px;background:linear-gradient(90deg,transparent,rgba(255,255,255,0.1),transparent)}.divider-text{display:flex;align-items:center;gap:var(--space-2);font-size:var(--text-xs);color:var(--text-tertiary,#64748b);text-transform:uppercase;letter-spacing:0.08em;white-space:nowrap}
	.connection-hint{display:flex;align-items:flex-start;gap:var(--space-3);padding:var(--space-4);color:var(--neon-cyan,#00f5ff)}.connection-hint p{margin:0;font-size:var(--text-xs);color:var(--text-tertiary,#64748b);line-height:1.5}.glass-inner{background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg)}
	.modal-footer{display:flex;justify-content:flex-end;gap:var(--space-3);padding:var(--space-4) var(--space-5);background:rgba(0,0,0,0.2);border-top:1px solid rgba(255,255,255,0.05)}
	@media(max-width:500px){.form-row{flex-direction:column}.port-group{width:100%}}
	@media(prefers-reduced-motion:reduce){.modal-overlay{animation:none;opacity:1}.ambient-orb,.racing-light-top::after,.racing-light-bottom::after,.icon-ring{animation:none}}
</style>
