<!--
  GHOSTVAULT - Secure Secrets Manager
  Cyberpunk Edition - Encrypted Vault Theme
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { slide, fade, scale } from 'svelte/transition';
	import api, { type VaultSession, type VaultSecretMetadata, type VaultSecretResponse, type VaultAuditEntry, type VaultSecretType } from '$lib/api/ghostsuite';

	let loading = false;
	let error: string | null = null;
	let session: VaultSession | null = null;
	let password = '';
	let confirmPassword = '';
	let showPassword = false;
	let secrets: VaultSecretMetadata[] = [];
	let selectedSecret: VaultSecretResponse | null = null;
	let showSecretValue = false;
	let searchQuery = '';
	let showAddSecret = false;
	let newSecret = { name: '', secret_type: 'password' as VaultSecretType, value: '', url: '', username: '', notes: '', favorite: false };
	let showAudit = false;
	let auditLog: VaultAuditEntry[] = [];

	onMount(async () => { await loadStatus(); });

	async function loadStatus() { loading = true; error = null; try { session = await api.vault.status(); if (session.status === 'unlocked') { await loadSecrets(); } } catch (e) { error = e instanceof Error ? e.message : 'Failed to load vault status'; } finally { loading = false; } }
	async function createVault() { if (!password || password !== confirmPassword) { error = 'Passwords do not match'; return; } if (password.length < 8) { error = 'Password must be at least 8 characters'; return; } loading = true; error = null; try { await api.vault.create(password); password = ''; confirmPassword = ''; await loadStatus(); } catch (e) { error = e instanceof Error ? e.message : 'Failed to create vault'; } finally { loading = false; } }
	async function unlockVault() { if (!password) { error = 'Please enter your password'; return; } loading = true; error = null; try { session = await api.vault.unlock(password); password = ''; await loadSecrets(); } catch (e) { error = e instanceof Error ? e.message : 'Invalid password'; } finally { loading = false; } }
	async function lockVault() { loading = true; error = null; try { await api.vault.lock(); secrets = []; selectedSecret = null; await loadStatus(); } catch (e) { error = e instanceof Error ? e.message : 'Failed to lock vault'; } finally { loading = false; } }
	async function loadSecrets() { try { secrets = await api.vault.listSecrets(); } catch (e) { error = e instanceof Error ? e.message : 'Failed to load secrets'; } }
	async function addSecret() { if (!newSecret.name || !newSecret.value) { error = 'Name and value are required'; return; } loading = true; error = null; try { await api.vault.addSecret({ name: newSecret.name, secret_type: newSecret.secret_type, value: newSecret.value, url: newSecret.url || undefined, username: newSecret.username || undefined, notes: newSecret.notes || undefined, favorite: newSecret.favorite }); showAddSecret = false; newSecret = { name: '', secret_type: 'password', value: '', url: '', username: '', notes: '', favorite: false }; await loadSecrets(); } catch (e) { error = e instanceof Error ? e.message : 'Failed to add secret'; } finally { loading = false; } }
	async function viewSecret(id: string) { try { selectedSecret = await api.vault.getSecret(id); showSecretValue = false; } catch (e) { error = e instanceof Error ? e.message : 'Failed to load secret'; } }
	async function deleteSecret(id: string) { if (!confirm('Are you sure you want to delete this secret?')) return; loading = true; try { await api.vault.deleteSecret(id); selectedSecret = null; await loadSecrets(); } catch (e) { error = e instanceof Error ? e.message : 'Failed to delete secret'; } finally { loading = false; } }
	async function searchSecrets() { if (!searchQuery) { await loadSecrets(); return; } try { secrets = await api.vault.searchSecrets(searchQuery); } catch (e) { error = e instanceof Error ? e.message : 'Search failed'; } }
	async function loadAuditLog() { try { auditLog = await api.vault.getAuditLog(); showAudit = true; } catch (e) { error = e instanceof Error ? e.message : 'Failed to load audit log'; } }
	function copyToClipboard(text: string) { navigator.clipboard.writeText(text); }
	function formatTimestamp(ts: number): string { return new Date(ts * 1000).toLocaleString(); }
	function getSecretTypeIcon(type: VaultSecretType): string { switch (type) { case 'password': return '🔑'; case 'login': return '👤'; case 'ssh_key': return '🔐'; case 'api_token': return '🎫'; case 'note': return '📝'; case 'certificate': return '📜'; default: return '❓'; } }
</script>

<svelte:head><title>GhostVault - Secrets Manager</title></svelte:head>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="hex-pattern">{#each Array(15) as _, i}<div class="hex" style="--hex-index: {i}"></div>{/each}</div>
		<div class="cipher-rain">{#each Array(12) as _, i}<div class="cipher-col" style="--col-index: {i}"></div>{/each}</div>
		<div class="orbs"><div class="orb orb-violet"></div><div class="orb orb-cyan"></div></div>
	</div>

	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link">← BACK</a>
			<div class="title-group">
				<div class="vault-icon">
					<svg viewBox="0 0 80 80" xmlns="http://www.w3.org/2000/svg">
						<defs><linearGradient id="vaultGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#a855f7"/><stop offset="100%" style="stop-color:#06b6d4"/></linearGradient></defs>
						<rect x="10" y="15" width="60" height="50" rx="5" fill="none" stroke="url(#vaultGrad)" stroke-width="2"/>
						<circle cx="40" cy="40" r="12" fill="none" stroke="url(#vaultGrad)" stroke-width="2"><animateTransform attributeName="transform" type="rotate" from="0 40 40" to="360 40 40" dur="8s" repeatCount="indefinite"/></circle>
						<circle cx="40" cy="40" r="6" fill="url(#vaultGrad)" opacity="0.5"/>
						<line x1="40" y1="28" x2="40" y2="22" stroke="url(#vaultGrad)" stroke-width="2"/>
						<line x1="52" y1="40" x2="58" y2="40" stroke="url(#vaultGrad)" stroke-width="2"/>
						<line x1="40" y1="52" x2="40" y2="58" stroke="url(#vaultGrad)" stroke-width="2"/>
						<line x1="28" y1="40" x2="22" y2="40" stroke="url(#vaultGrad)" stroke-width="2"/>
					</svg>
				</div>
				<div class="title-text"><h1>GHOST<span class="vault">VAULT</span></h1><span class="page-subtitle">SECURE SECRETS MANAGER</span></div>
			</div>
			<div class="header-actions">
				{#if session?.status === 'unlocked'}
					<button class="btn btn-ghost small" on:click={loadAuditLog}>📋 AUDIT</button>
					<button class="btn btn-red small" on:click={lockVault}>🔒 LOCK</button>
				{/if}
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	{#if error}<div class="alert alert-error" transition:slide><span>⚠️</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>✕</button></div>{/if}

	<main class="content">
		{#if loading}
			<div class="loading-state"><div class="vault-spinner"><div class="spinner-ring"></div><div class="spinner-core">🔐</div></div><span>Processing...</span></div>
		{:else if session?.status === 'not_found'}
			<!-- Create Vault -->
			<div class="auth-container" transition:fade>
				<div class="auth-card">
					<div class="auth-glow"></div>
					<div class="vault-visual">
						<svg viewBox="0 0 120 120" xmlns="http://www.w3.org/2000/svg">
							<defs><linearGradient id="createGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#a855f7"/><stop offset="50%" style="stop-color:#06b6d4"/><stop offset="100%" style="stop-color:#a855f7"/></linearGradient></defs>
							<rect x="20" y="30" width="80" height="60" rx="8" fill="none" stroke="url(#createGrad)" stroke-width="2" stroke-dasharray="4,4"><animate attributeName="stroke-dashoffset" values="0;8" dur="1s" repeatCount="indefinite"/></rect>
							<circle cx="60" cy="60" r="15" fill="none" stroke="url(#createGrad)" stroke-width="2"/>
							<text x="60" y="65" text-anchor="middle" fill="url(#createGrad)" font-size="14" font-weight="bold">+</text>
						</svg>
					</div>
					<h2>CREATE YOUR VAULT</h2>
					<p class="auth-hint">Set a strong master password to protect your secrets</p>
					<div class="form-group" style="--field-index: 0"><label>MASTER PASSWORD</label><div class="input-wrapper"><input type={showPassword ? 'text' : 'password'} bind:value={password} placeholder="Enter master password" /><button class="toggle-vis" on:click={() => showPassword = !showPassword}>{showPassword ? '🙈' : '👁️'}</button><div class="input-glow"></div></div></div>
					<div class="form-group" style="--field-index: 1"><label>CONFIRM PASSWORD</label><div class="input-wrapper"><input type={showPassword ? 'text' : 'password'} bind:value={confirmPassword} placeholder="Confirm master password" /><div class="input-glow"></div></div></div>
					<button class="btn btn-violet large full" on:click={createVault} disabled={!password || !confirmPassword}>🔐 CREATE VAULT</button>
				</div>
			</div>

		{:else if session?.status === 'locked'}
			<!-- Unlock Vault -->
			<div class="auth-container" transition:fade>
				<div class="auth-card">
					<div class="auth-glow"></div>
					<div class="vault-visual locked">
						<svg viewBox="0 0 120 120" xmlns="http://www.w3.org/2000/svg">
							<defs><linearGradient id="lockGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#a855f7"/><stop offset="100%" style="stop-color:#06b6d4"/></linearGradient></defs>
							<rect x="20" y="45" width="80" height="55" rx="8" fill="none" stroke="url(#lockGrad)" stroke-width="2"/>
							<path d="M35 45 L35 35 C35 21 85 21 85 35 L85 45" fill="none" stroke="url(#lockGrad)" stroke-width="2"/>
							<circle cx="60" cy="72" r="8" fill="url(#lockGrad)" opacity="0.8"><animate attributeName="opacity" values="0.5;1;0.5" dur="2s" repeatCount="indefinite"/></circle>
							<line x1="60" y1="80" x2="60" y2="90" stroke="url(#lockGrad)" stroke-width="3"/>
						</svg>
					</div>
					<h2>UNLOCK YOUR VAULT</h2>
					<p class="auth-hint">Enter your master password to access your secrets</p>
					<div class="form-group" style="--field-index: 0"><label>MASTER PASSWORD</label><div class="input-wrapper"><input type={showPassword ? 'text' : 'password'} bind:value={password} placeholder="Enter master password" on:keydown={(e) => e.key === 'Enter' && unlockVault()} /><button class="toggle-vis" on:click={() => showPassword = !showPassword}>{showPassword ? '🙈' : '👁️'}</button><div class="input-glow"></div></div></div>
					<button class="btn btn-violet large full" on:click={unlockVault} disabled={!password}>🔓 UNLOCK</button>
				</div>
			</div>

		{:else if session?.status === 'unlocked'}
			<!-- Unlocked Vault -->
			<div class="vault-container" transition:fade>
				<div class="secrets-sidebar">
					<div class="sidebar-header"><h3>🔑 SECRETS</h3><span class="count">{secrets.length}</span><button class="btn btn-violet small" on:click={() => showAddSecret = true}>+ ADD</button></div>
					<div class="search-box"><div class="input-wrapper"><input type="text" bind:value={searchQuery} placeholder="Search secrets..." on:input={searchSecrets} /><span class="search-icon">🔍</span><div class="input-glow"></div></div></div>
					<div class="secrets-list">
						{#if secrets.length === 0}
							<div class="empty-state"><span class="empty-icon">🔐</span><p>No secrets stored yet</p></div>
						{:else}
							{#each secrets as secret, i}
								<button class="secret-item" class:selected={selectedSecret?.entry.id === secret.id} style="--item-index: {i}" on:click={() => viewSecret(secret.id)}>
									<span class="type-icon">{getSecretTypeIcon(secret.secret_type)}</span>
									<div class="secret-info"><span class="secret-name">{secret.name}{#if secret.favorite}<span class="fav">⭐</span>{/if}</span>{#if secret.username}<span class="secret-user">{secret.username}</span>{/if}</div>
								</button>
							{/each}
						{/if}
					</div>
				</div>

				<div class="secret-detail">
					{#if selectedSecret}
						<div class="detail-card" transition:fade>
							<div class="detail-header"><div class="detail-title"><span class="type-badge">{getSecretTypeIcon(selectedSecret.entry.secret_type)} {selectedSecret.entry.secret_type}</span><h2>{selectedSecret.entry.name}</h2></div><button class="btn btn-red small" on:click={() => selectedSecret && deleteSecret(selectedSecret.entry.id)}>🗑️ DELETE</button></div>
							<div class="detail-content">
								<div class="field-group"><label>VALUE</label><div class="value-row"><div class="value-display">{showSecretValue ? selectedSecret.value : '••••••••••••••••'}</div><button class="btn btn-ghost small" on:click={() => showSecretValue = !showSecretValue}>{showSecretValue ? '🙈' : '👁️'}</button><button class="btn btn-violet small" on:click={() => selectedSecret && copyToClipboard(selectedSecret.value)}>📋 COPY</button></div></div>
								{#if selectedSecret.entry.username}<div class="field-group"><label>USERNAME</label><div class="value-row"><div class="value-display">{selectedSecret.entry.username}</div><button class="btn btn-ghost small" on:click={() => selectedSecret?.entry.username && copyToClipboard(selectedSecret.entry.username)}>📋</button></div></div>{/if}
								{#if selectedSecret.entry.url}<div class="field-group"><label>URL</label><div class="value-display link"><a href={selectedSecret.entry.url} target="_blank" rel="noopener">{selectedSecret.entry.url}</a></div></div>{/if}
								{#if selectedSecret.entry.notes}<div class="field-group"><label>NOTES</label><div class="value-display notes">{selectedSecret.entry.notes}</div></div>{/if}
								<div class="meta-grid">
									<div class="meta-item"><span class="meta-label">Created</span><span class="meta-value">{formatTimestamp(selectedSecret.entry.created_at)}</span></div>
									<div class="meta-item"><span class="meta-label">Modified</span><span class="meta-value">{formatTimestamp(selectedSecret.entry.modified_at)}</span></div>
									<div class="meta-item"><span class="meta-label">Access Count</span><span class="meta-value">{selectedSecret.entry.access_count}</span></div>
									{#if selectedSecret.entry.accessed_at}<div class="meta-item"><span class="meta-label">Last Accessed</span><span class="meta-value">{formatTimestamp(selectedSecret.entry.accessed_at)}</span></div>{/if}
								</div>
							</div>
						</div>
					{:else}
						<div class="empty-detail"><div class="empty-visual">
							<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
								<defs><linearGradient id="emptyGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#a855f7;stop-opacity:0.3"/><stop offset="100%" style="stop-color:#06b6d4;stop-opacity:0.3"/></linearGradient></defs>
								<rect x="15" y="25" width="70" height="50" rx="6" fill="none" stroke="url(#emptyGrad)" stroke-width="1.5" stroke-dasharray="3,3"/>
								<circle cx="50" cy="50" r="10" fill="url(#emptyGrad)"/>
								<text x="50" y="55" text-anchor="middle" fill="#666" font-size="10">?</text>
							</svg>
						</div><p>Select a secret to view details</p></div>
					{/if}
				</div>
			</div>
		{/if}
	</main>

	<!-- Add Secret Modal -->
	{#if showAddSecret}
		<div class="modal-overlay" transition:fade on:click={() => showAddSecret = false}>
			<div class="modal" transition:scale on:click|stopPropagation>
				<div class="modal-header"><h3>➕ ADD SECRET</h3><button class="modal-close" on:click={() => showAddSecret = false}>✕</button></div>
				<div class="modal-content">
					<div class="form-row">
						<div class="form-group" style="--field-index: 0"><label>NAME *</label><div class="input-wrapper"><input type="text" bind:value={newSecret.name} placeholder="My Password" /><div class="input-glow"></div></div></div>
						<div class="form-group" style="--field-index: 1"><label>TYPE</label><div class="input-wrapper"><select bind:value={newSecret.secret_type}><option value="password">🔑 Password</option><option value="login">👤 Login</option><option value="api_token">🎫 API Token</option><option value="ssh_key">🔐 SSH Key</option><option value="note">📝 Note</option><option value="certificate">📜 Certificate</option></select><div class="input-glow"></div></div></div>
					</div>
					<div class="form-group" style="--field-index: 2"><label>VALUE *</label><div class="input-wrapper"><input type="password" bind:value={newSecret.value} placeholder="Secret value" /><div class="input-glow"></div></div></div>
					<div class="form-group" style="--field-index: 3"><label>USERNAME</label><div class="input-wrapper"><input type="text" bind:value={newSecret.username} placeholder="Username or email" /><div class="input-glow"></div></div></div>
					<div class="form-group" style="--field-index: 4"><label>URL</label><div class="input-wrapper"><input type="url" bind:value={newSecret.url} placeholder="https://example.com" /><div class="input-glow"></div></div></div>
					<div class="form-group" style="--field-index: 5"><label>NOTES</label><div class="input-wrapper"><textarea bind:value={newSecret.notes} rows="3" placeholder="Optional notes..."></textarea><div class="input-glow"></div></div></div>
					<label class="checkbox-row"><input type="checkbox" bind:checked={newSecret.favorite} /><span>⭐ Mark as favorite</span></label>
					<button class="btn btn-violet large full" on:click={addSecret} disabled={!newSecret.name || !newSecret.value}>🔐 ADD SECRET</button>
				</div>
			</div>
		</div>
	{/if}

	<!-- Audit Log Modal -->
	{#if showAudit}
		<div class="modal-overlay" transition:fade on:click={() => showAudit = false}>
			<div class="modal modal-lg" transition:scale on:click|stopPropagation>
				<div class="modal-header"><h3>📋 AUDIT LOG</h3><button class="modal-close" on:click={() => showAudit = false}>✕</button></div>
				<div class="modal-content audit-content">
					{#each auditLog as entry, i}
						<div class="audit-entry" style="--entry-index: {i}">
							<div class="audit-action"><span class="action-badge">{entry.action}</span><span class="audit-time">{formatTimestamp(entry.timestamp)}</span></div>
							{#if entry.secret_name}<span class="audit-secret">Secret: {entry.secret_name}</span>{/if}
						</div>
					{/each}
					{#if auditLog.length === 0}<div class="empty-state"><span class="empty-icon">📋</span><p>No audit entries yet</p></div>{/if}
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.page { min-height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; overflow-x: hidden; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(168, 85, 247, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(6, 182, 212, 0.02) 100%); background-size: 50px 50px; }
	.hex-pattern { position: absolute; inset: 0; overflow: hidden; }
	.hex { position: absolute; width: 60px; height: 60px; border: 1px solid rgba(168, 85, 247, 0.1); clip-path: polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%); left: calc(var(--hex-index) * 7%); top: calc(var(--hex-index) * 6%); animation: hexFloat 10s ease-in-out infinite; animation-delay: calc(var(--hex-index) * 0.3s); opacity: 0.3; }
	@keyframes hexFloat { 0%, 100% { transform: translateY(0) rotate(0deg); opacity: 0.2; } 50% { transform: translateY(-20px) rotate(30deg); opacity: 0.5; } }
	.cipher-rain { position: absolute; inset: 0; overflow: hidden; }
	.cipher-col { position: absolute; top: -100%; width: 1px; height: 80px; background: linear-gradient(180deg, transparent, rgba(168, 85, 247, 0.5), transparent); left: calc(var(--col-index) * 8% + 2%); animation: cipherFall 4s linear infinite; animation-delay: calc(var(--col-index) * 0.3s); }
	@keyframes cipherFall { 0% { transform: translateY(-100%); } 100% { transform: translateY(150vh); } }
	.orbs { position: absolute; inset: 0; }
	.orb { position: absolute; border-radius: 50%; filter: blur(100px); }
	.orb-violet { width: 400px; height: 400px; top: -150px; right: 10%; background: radial-gradient(circle, rgba(168, 85, 247, 0.15) 0%, transparent 70%); }
	.orb-cyan { width: 350px; height: 350px; bottom: 10%; left: -50px; background: radial-gradient(circle, rgba(6, 182, 212, 0.12) 0%, transparent 70%); }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #a855f7, #06b6d4, transparent); }
	.header-content { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1.5rem; }
	.header-border { height: 1px; background: linear-gradient(90deg, transparent, rgba(168, 85, 247, 0.3), rgba(6, 182, 212, 0.3), transparent); }
	.back-link { padding: 0.4rem 0.8rem; background: rgba(168, 85, 247, 0.05); border: 1px solid rgba(168, 85, 247, 0.2); border-radius: 6px; color: #a855f7; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.vault-icon { width: 40px; height: 40px; filter: drop-shadow(0 0 10px rgba(168, 85, 247, 0.5)); }
	.vault-icon svg { width: 100%; height: 100%; }
	h1 { font-size: 1.2rem; font-weight: 900; letter-spacing: 2px; margin: 0; color: #a855f7; text-shadow: 0 0 20px rgba(168, 85, 247, 0.5); }
	h1 .vault { color: #06b6d4; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.header-actions { display: flex; gap: 0.5rem; }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 1rem 1.5rem; border-radius: 8px; font-size: 0.75rem; position: relative; z-index: 10; }
	.alert-error { background: rgba(239, 68, 68, 0.1); border: 1px solid rgba(239, 68, 68, 0.3); color: #f87171; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.content { padding: 1.5rem; position: relative; z-index: 10; }

	.loading-state { display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 50vh; gap: 1rem; color: #666; }
	.vault-spinner { position: relative; width: 60px; height: 60px; }
	.spinner-ring { position: absolute; inset: 0; border: 2px solid rgba(168, 85, 247, 0.2); border-top-color: #a855f7; border-radius: 50%; animation: spin 1s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }
	.spinner-core { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; font-size: 1.5rem; }

	.auth-container { display: flex; justify-content: center; padding: 2rem 0; }
	.auth-card { position: relative; width: 100%; max-width: 400px; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(168, 85, 247, 0.2); border-radius: 16px; padding: 2rem; text-align: center; backdrop-filter: blur(10px); }
	.auth-glow { position: absolute; inset: -1px; border-radius: 16px; background: linear-gradient(135deg, rgba(168, 85, 247, 0.1), transparent, rgba(6, 182, 212, 0.1)); z-index: -1; }
	.vault-visual { width: 100px; height: 100px; margin: 0 auto 1.5rem; filter: drop-shadow(0 0 20px rgba(168, 85, 247, 0.3)); }
	.vault-visual svg { width: 100%; height: 100%; }
	.auth-card h2 { margin: 0 0 0.5rem; font-size: 1rem; font-weight: 700; letter-spacing: 2px; color: #a855f7; }
	.auth-hint { margin: 0 0 1.5rem; font-size: 0.75rem; color: #666; }

	.form-group { margin-bottom: 1rem; text-align: left; animation: fieldAppear 0.2s ease-out forwards; animation-delay: calc(var(--field-index, 0) * 0.05s); opacity: 0; }
	@keyframes fieldAppear { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.form-group label { display: block; margin-bottom: 0.4rem; font-size: 0.5rem; font-weight: 600; letter-spacing: 1px; color: #666; }
	.form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }
	.input-wrapper { position: relative; }
	.input-wrapper input, .input-wrapper select, .input-wrapper textarea { width: 100%; padding: 0.7rem 1rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(168, 85, 247, 0.2); border-radius: 8px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; outline: none; }
	.input-wrapper input:focus, .input-wrapper select:focus, .input-wrapper textarea:focus { border-color: #a855f7; }
	.input-glow { position: absolute; inset: 0; border-radius: 8px; pointer-events: none; opacity: 0; background: linear-gradient(135deg, rgba(168, 85, 247, 0.1), transparent); transition: opacity 0.2s; }
	.input-wrapper input:focus + .input-glow, .input-wrapper input:focus ~ .input-glow { opacity: 1; }
	.toggle-vis { position: absolute; right: 0.75rem; top: 50%; transform: translateY(-50%); background: transparent; border: none; cursor: pointer; font-size: 1rem; z-index: 2; }
	.search-icon { position: absolute; right: 0.75rem; top: 50%; transform: translateY(-50%); pointer-events: none; }

	.btn { display: inline-flex; align-items: center; justify-content: center; gap: 0.4rem; padding: 0.5rem 0.9rem; border: none; border-radius: 6px; font-family: inherit; font-size: 0.6rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; white-space: nowrap; }
	.btn.small { padding: 0.4rem 0.7rem; font-size: 0.55rem; }
	.btn.large { padding: 0.75rem 1.25rem; font-size: 0.7rem; }
	.btn.full { width: 100%; }
	.btn-violet { background: linear-gradient(135deg, #a855f7, #7c3aed); color: #fff; }
	.btn-red { background: rgba(239, 68, 68, 0.15); border: 1px solid rgba(239, 68, 68, 0.3); color: #f87171; }
	.btn-ghost { background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); color: #888; }
	.btn:hover:not(:disabled) { transform: translateY(-2px); }
	.btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.vault-container { display: grid; grid-template-columns: 300px 1fr; gap: 1.5rem; min-height: calc(100vh - 200px); }
	.secrets-sidebar { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(168, 85, 247, 0.15); border-radius: 12px; padding: 1rem; display: flex; flex-direction: column; }
	.sidebar-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 1rem; }
	.sidebar-header h3 { margin: 0; font-size: 0.7rem; font-weight: 700; letter-spacing: 1px; color: #a855f7; flex: 1; }
	.count { padding: 0.15rem 0.5rem; background: rgba(168, 85, 247, 0.2); border-radius: 10px; font-size: 0.55rem; color: #a855f7; }
	.search-box { margin-bottom: 1rem; }
	.search-box input { padding-right: 2.5rem; }
	.secrets-list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 0.5rem; }
	.secret-item { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(168, 85, 247, 0.1); border-radius: 8px; cursor: pointer; transition: all 0.2s ease; animation: itemAppear 0.15s ease-out forwards; animation-delay: calc(var(--item-index) * 0.03s); opacity: 0; text-align: left; width: 100%; }
	@keyframes itemAppear { from { opacity: 0; transform: translateX(-10px); } to { opacity: 1; transform: translateX(0); } }
	.secret-item:hover { border-color: rgba(168, 85, 247, 0.3); background: rgba(168, 85, 247, 0.05); }
	.secret-item.selected { border-color: #a855f7; background: rgba(168, 85, 247, 0.1); box-shadow: 0 0 15px rgba(168, 85, 247, 0.2); }
	.type-icon { font-size: 1.25rem; }
	.secret-info { flex: 1; min-width: 0; }
	.secret-name { display: flex; align-items: center; gap: 0.3rem; font-size: 0.8rem; font-weight: 600; color: #e0e0e0; }
	.fav { font-size: 0.7rem; }
	.secret-user { display: block; font-size: 0.65rem; color: #666; margin-top: 0.2rem; }

	.secret-detail { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(168, 85, 247, 0.15); border-radius: 12px; padding: 1.5rem; }
	.detail-card { height: 100%; }
	.detail-header { display: flex; justify-content: space-between; align-items: flex-start; margin-bottom: 1.5rem; padding-bottom: 1rem; border-bottom: 1px solid rgba(168, 85, 247, 0.1); }
	.detail-title h2 { margin: 0.5rem 0 0; font-size: 1.1rem; color: #e0e0e0; }
	.type-badge { display: inline-flex; align-items: center; gap: 0.3rem; padding: 0.25rem 0.6rem; background: rgba(168, 85, 247, 0.15); border-radius: 6px; font-size: 0.6rem; color: #a855f7; }
	.detail-content { display: flex; flex-direction: column; gap: 1.25rem; }
	.field-group label { display: block; margin-bottom: 0.4rem; font-size: 0.5rem; font-weight: 600; letter-spacing: 1px; color: #666; }
	.value-row { display: flex; gap: 0.5rem; align-items: center; }
	.value-display { flex: 1; padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(168, 85, 247, 0.1); border-radius: 8px; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; color: #e0e0e0; word-break: break-all; }
	.value-display.link a { color: #a855f7; text-decoration: none; }
	.value-display.link a:hover { text-decoration: underline; }
	.value-display.notes { white-space: pre-wrap; }
	.meta-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 1rem; padding-top: 1rem; border-top: 1px solid rgba(168, 85, 247, 0.1); }
	.meta-item { display: flex; flex-direction: column; gap: 0.2rem; }
	.meta-label { font-size: 0.5rem; color: #666; letter-spacing: 1px; }
	.meta-value { font-size: 0.75rem; color: #888; }

	.empty-detail { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; min-height: 300px; color: #555; }
	.empty-visual { width: 80px; height: 80px; margin-bottom: 1rem; opacity: 0.5; }
	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 2rem; color: #555; }
	.empty-icon { font-size: 2rem; margin-bottom: 0.5rem; opacity: 0.5; }

	.modal-overlay { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.8); backdrop-filter: blur(5px); display: flex; align-items: center; justify-content: center; z-index: 1000; padding: 1rem; }
	.modal { width: 100%; max-width: 500px; background: rgba(10, 10, 20, 0.98); border: 1px solid rgba(168, 85, 247, 0.3); border-radius: 16px; overflow: hidden; }
	.modal.modal-lg { max-width: 650px; max-height: 80vh; display: flex; flex-direction: column; }
	.modal-header { display: flex; justify-content: space-between; align-items: center; padding: 1rem 1.25rem; background: rgba(168, 85, 247, 0.1); border-bottom: 1px solid rgba(168, 85, 247, 0.2); }
	.modal-header h3 { margin: 0; font-size: 0.8rem; font-weight: 700; letter-spacing: 1px; color: #a855f7; }
	.modal-close { background: transparent; border: none; color: #888; font-size: 1.25rem; cursor: pointer; }
	.modal-content { padding: 1.25rem; overflow-y: auto; }
	.checkbox-row { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 1rem; font-size: 0.75rem; cursor: pointer; }
	.checkbox-row input { accent-color: #a855f7; }

	.audit-content { display: flex; flex-direction: column; gap: 0.5rem; }
	.audit-entry { padding: 0.75rem 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(168, 85, 247, 0.1); border-radius: 8px; animation: entryAppear 0.15s ease-out forwards; animation-delay: calc(var(--entry-index) * 0.03s); opacity: 0; }
	@keyframes entryAppear { from { opacity: 0; transform: translateY(5px); } to { opacity: 1; transform: translateY(0); } }
	.audit-action { display: flex; justify-content: space-between; align-items: center; }
	.action-badge { padding: 0.2rem 0.5rem; background: rgba(168, 85, 247, 0.2); border-radius: 4px; font-size: 0.65rem; font-weight: 600; color: #a855f7; }
	.audit-time { font-size: 0.6rem; color: #666; }
	.audit-secret { display: block; margin-top: 0.4rem; font-size: 0.7rem; color: #888; }

	@media (max-width: 900px) { .vault-container { grid-template-columns: 1fr; } .secrets-sidebar { max-height: 40vh; } .form-row { grid-template-columns: 1fr; } }
</style>
