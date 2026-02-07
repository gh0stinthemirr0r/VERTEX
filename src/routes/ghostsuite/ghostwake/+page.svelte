<script lang="ts">
	import { onMount } from 'svelte';
	import { api, type WolDevice, type DeviceGroup, type WakeResult, type WakeHistoryEntry, type DeviceOnlineStatus } from '$lib/api/ghostsuite';

	let devices: WolDevice[] = [];
	let groups: DeviceGroup[] = [];
	let history: WakeHistoryEntry[] = [];
	let onlineStatus: Map<string, boolean> = new Map();
	let loading = true;
	let error: string | null = null;

	let activeTab: 'devices' | 'groups' | 'quick' | 'history' = 'devices';
	let showDeviceModal = false;
	let showGroupModal = false;
	let editingDevice: Partial<WolDevice> | null = null;
	let editingGroup: Partial<DeviceGroup> | null = null;

	let quickMac = '';
	let quickBroadcast = '255.255.255.255';
	let quickPort = 9;
	let quickPassword = '';
	let quickWakeResult: WakeResult | null = null;
	let quickWaking = false;

	let wakingDevices: Set<string> = new Set();
	let wakingGroups: Set<string> = new Set();

	const tabIcons: Record<string, string> = { devices: '💻', groups: '📁', quick: '⚡', history: '📜' };

	function formatTimestamp(ts: string): string { return new Date(ts).toLocaleString(); }
	function isValidMac(mac: string): boolean { return mac.replace(/[^a-fA-F0-9]/g, '').length === 12; }

	async function loadData() {
		loading = true; error = null;
		try { [devices, groups, history] = await Promise.all([api.ghostwake.getDevices(), api.ghostwake.getGroups(), api.ghostwake.getHistory(50)]); await checkAllOnlineStatus(); }
		catch (e) { error = e instanceof Error ? e.message : String(e); } finally { loading = false; }
	}

	async function checkAllOnlineStatus() { try { const statuses = await api.ghostwake.checkAllStatus(); onlineStatus = new Map(statuses.map((s: DeviceOnlineStatus) => [s.device_id, s.is_online])); } catch (e) { console.error(e); } }

	function createDevice() {
		const now = new Date().toISOString();
		editingDevice = { id: crypto.randomUUID(), name: 'New Device', hostname: null, mac_address: '', ip_address: null, broadcast_address: null, port: 9, secure_on_password: null, group_id: null, location: null, description: null, tags: [], last_wake_attempt: null, last_online: null, enabled: true, created_at: now, updated_at: now };
		showDeviceModal = true;
	}

	async function saveDevice() {
		if (!editingDevice) return;
		try { const device = editingDevice as WolDevice; device.updated_at = new Date().toISOString(); if (devices.find(d => d.id === device.id)) { await api.ghostwake.updateDevice(device.id, device); } else { await api.ghostwake.addDevice(device); } showDeviceModal = false; editingDevice = null; await loadData(); }
		catch (e) { error = e instanceof Error ? e.message : String(e); }
	}

	async function deleteDevice(id: string) { if (!confirm('Delete this device?')) return; try { await api.ghostwake.deleteDevice(id); await loadData(); } catch (e) { error = e instanceof Error ? e.message : String(e); } }

	function createGroup() { editingGroup = { id: crypto.randomUUID(), name: 'New Group', description: null, wake_order: 'Parallel', delay_between_ms: 1000, created_at: new Date().toISOString() }; showGroupModal = true; }
	async function saveGroup() { if (!editingGroup) return; try { await api.ghostwake.addGroup(editingGroup as DeviceGroup); showGroupModal = false; editingGroup = null; await loadData(); } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	async function deleteGroup(id: string) { if (!confirm('Delete this group?')) return; try { await api.ghostwake.deleteGroup(id); await loadData(); } catch (e) { error = e instanceof Error ? e.message : String(e); } }

	async function wakeDevice(deviceId: string) { wakingDevices.add(deviceId); wakingDevices = wakingDevices; try { const result = await api.ghostwake.wakeDevice(deviceId); if (result.error) error = result.error; await loadData(); } catch (e) { error = e instanceof Error ? e.message : String(e); } finally { wakingDevices.delete(deviceId); wakingDevices = wakingDevices; } }
	async function wakeGroup(groupId: string) { wakingGroups.add(groupId); wakingGroups = wakingGroups; try { await api.ghostwake.wakeGroup(groupId); await loadData(); } catch (e) { error = e instanceof Error ? e.message : String(e); } finally { wakingGroups.delete(groupId); wakingGroups = wakingGroups; } }

	async function quickWake() {
		if (!isValidMac(quickMac)) { error = 'Invalid MAC address'; return; }
		quickWaking = true; quickWakeResult = null;
		try { quickWakeResult = await api.ghostwake.wakeMac(quickMac, { broadcastAddress: quickBroadcast || undefined, port: quickPort || 9, password: quickPassword || undefined }); await loadData(); }
		catch (e) { error = e instanceof Error ? e.message : String(e); } finally { quickWaking = false; }
	}

	async function clearHistory() { if (!confirm('Clear all wake history?')) return; try { await api.ghostwake.clearHistory(); history = []; } catch (e) { error = e instanceof Error ? e.message : String(e); } }
	function getGroupDevices(groupId: string): WolDevice[] { return devices.filter(d => d.group_id === groupId); }

	onMount(loadData);
</script>

<div class="page">
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="lightning-bolts">{#each Array(5) as _, i}<div class="bolt" style="--bolt-index: {i}"></div>{/each}</div>
		<div class="power-surges">{#each Array(12) as _, i}<div class="surge" style="--surge-index: {i}"></div>{/each}</div>
	</div>

	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
			<div class="title-group">
				<div class="wake-icon">
					<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
						<defs><linearGradient id="wakeGrad" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" style="stop-color:#ffaa00"><animate attributeName="stop-color" values="#ffaa00;#ff6600;#ffaa00" dur="1.5s" repeatCount="indefinite"/></stop><stop offset="100%" style="stop-color:#ff6600"><animate attributeName="stop-color" values="#ff6600;#ffaa00;#ff6600" dur="1.5s" repeatCount="indefinite"/></stop></linearGradient></defs>
						<polygon points="55,10 30,50 45,50 35,90 70,45 52,45" fill="url(#wakeGrad)"><animate attributeName="opacity" values="1;0.7;1" dur="0.5s" repeatCount="indefinite"/></polygon>
					</svg>
				</div>
				<div class="title-text"><h1 class="page-title">GHOST WAKE</h1><span class="page-subtitle">WAKE-ON-LAN MANAGER</span></div>
			</div>
			<div class="header-actions">
				<button class="action-btn" on:click={loadData} class:spinning={loading}>🔄 REFRESH</button>
				<button class="action-btn" on:click={checkAllOnlineStatus}>📡 STATUS</button>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	{#if error}<div class="alert alert-error"><span class="alert-icon">⚠️</span><span class="alert-text">{error}</span><button class="alert-close" on:click={() => error = null}>✕</button></div>{/if}

	<nav class="tabs">
		{#each ['devices', 'groups', 'quick', 'history'] as tab}
			<button class="tab" class:active={activeTab === tab} on:click={() => activeTab = tab}>
				<span class="tab-icon">{tabIcons[tab]}</span>
				<span class="tab-text">{tab === 'quick' ? 'QUICK WAKE' : tab.toUpperCase()}</span>
				{#if tab === 'devices'}<span class="tab-badge">{devices.length}</span>{/if}
				{#if tab === 'groups'}<span class="tab-badge">{groups.length}</span>{/if}
				<div class="tab-glow"></div>
			</button>
		{/each}
	</nav>

	<main class="content">
		{#if loading}<div class="loading"><span class="spinner"></span> Loading...</div>
		{:else if activeTab === 'devices'}
			<div class="section">
				<div class="section-header"><h2>💻 DEVICES</h2><button class="action-btn primary" on:click={createDevice}>+ ADD DEVICE</button></div>
				{#if devices.length === 0}<div class="empty-state"><span class="empty-icon">💻</span><p>No devices configured</p><button class="action-btn primary" on:click={createDevice}>ADD FIRST DEVICE</button></div>
				{:else}
					<div class="device-grid">
						{#each devices as device, i (device.id)}
							<div class="device-card" class:disabled={!device.enabled} style="--card-index: {i}">
								<div class="device-header">
									<span class="status-dot" class:online={onlineStatus.get(device.id)}></span>
									<h3>{device.name}</h3>
									<div class="device-actions">
										<button class="wake-btn" on:click={() => wakeDevice(device.id)} disabled={wakingDevices.has(device.id)} title="Wake">{#if wakingDevices.has(device.id)}<span class="spinner small"></span>{:else}⚡{/if}</button>
										<button class="icon-btn" on:click={() => { editingDevice = {...device}; showDeviceModal = true; }} title="Edit">✏️</button>
										<button class="icon-btn danger" on:click={() => deleteDevice(device.id)} title="Delete">🗑️</button>
									</div>
								</div>
								<div class="device-info">
									<div class="info-row"><span class="label">MAC</span><code class="mac">{device.mac_address}</code></div>
									{#if device.ip_address}<div class="info-row"><span class="label">IP</span><span class="ip">{device.ip_address}</span></div>{/if}
									{#if device.hostname}<div class="info-row"><span class="label">HOST</span><span>{device.hostname}</span></div>{/if}
									{#if device.location}<div class="info-row muted"><span>📍 {device.location}</span></div>{/if}
									{#if device.last_wake_attempt}<div class="info-row muted small"><span>Last wake: {formatTimestamp(device.last_wake_attempt)}</span></div>{/if}
								</div>
								{#if device.tags && device.tags.length > 0}<div class="tags">{#each device.tags as tag}<span class="tag">{tag}</span>{/each}</div>{/if}
							</div>
						{/each}
					</div>
				{/if}
			</div>

		{:else if activeTab === 'groups'}
			<div class="section">
				<div class="section-header"><h2>📁 DEVICE GROUPS</h2><button class="action-btn secondary" on:click={createGroup}>+ CREATE GROUP</button></div>
				{#if groups.length === 0}<div class="empty-state"><span class="empty-icon">📁</span><p>No groups created</p><button class="action-btn secondary" on:click={createGroup}>CREATE FIRST GROUP</button></div>
				{:else}
					<div class="group-list">
						{#each groups as group, i (group.id)}
							{@const groupDevices = getGroupDevices(group.id)}
							<div class="group-card" style="--card-index: {i}">
								<div class="group-header">
									<div class="group-info"><h3>{group.name}</h3><span class="device-count">{groupDevices.length} devices</span></div>
									<div class="group-actions">
										<button class="action-btn success" on:click={() => wakeGroup(group.id)} disabled={wakingGroups.has(group.id) || groupDevices.length === 0}>{#if wakingGroups.has(group.id)}⏳ WAKING...{:else}⚡ WAKE ALL{/if}</button>
										<button class="icon-btn danger" on:click={() => deleteGroup(group.id)} title="Delete">🗑️</button>
									</div>
								</div>
								{#if group.description}<p class="group-description">{group.description}</p>{/if}
								<div class="group-meta"><span>Order: <strong>{group.wake_order}</strong></span>{#if group.wake_order === 'Sequential'}<span>Delay: <strong>{group.delay_between_ms}ms</strong></span>{/if}</div>
								{#if groupDevices.length > 0}<div class="group-devices">{#each groupDevices as device}<div class="mini-device"><span class="status-dot small" class:online={onlineStatus.get(device.id)}></span><span class="name">{device.name}</span><code class="mac">{device.mac_address}</code></div>{/each}</div>{/if}
							</div>
						{/each}
					</div>
				{/if}
			</div>

		{:else if activeTab === 'quick'}
			<div class="section quick-section">
				<div class="quick-form">
					<div class="quick-header"><span class="quick-icon">⚡</span><h2>QUICK WAKE</h2></div>
					<p class="description">Send a magic packet to any MAC address without saving the device.</p>
					<div class="form-group"><label>MAC ADDRESS *</label><input type="text" class="cyber-input" bind:value={quickMac} placeholder="AA:BB:CC:DD:EE:FF" class:invalid={quickMac && !isValidMac(quickMac)} />{#if quickMac && !isValidMac(quickMac)}<span class="error-text">Invalid MAC address format</span>{/if}</div>
					<div class="form-row">
						<div class="form-group"><label>BROADCAST ADDRESS</label><input type="text" class="cyber-input" bind:value={quickBroadcast} placeholder="255.255.255.255" /></div>
						<div class="form-group"><label>PORT</label><input type="number" class="cyber-input" bind:value={quickPort} min="1" max="65535" /></div>
					</div>
					<div class="form-group"><label>SECUREON PASSWORD (OPTIONAL)</label><input type="text" class="cyber-input" bind:value={quickPassword} placeholder="AA:BB:CC:DD:EE:FF" /></div>
					<button class="wake-big-btn" on:click={quickWake} disabled={quickWaking || !isValidMac(quickMac)}>{#if quickWaking}<span class="spinner"></span> SENDING...{:else}⚡ SEND MAGIC PACKET{/if}</button>
					{#if quickWakeResult}<div class="wake-result" class:success={quickWakeResult.packet_sent} class:fail={!quickWakeResult.packet_sent}>{#if quickWakeResult.packet_sent}✓ Magic packet sent to {quickWakeResult.mac_address}{:else}✗ Failed: {quickWakeResult.error}{/if}</div>{/if}
				</div>
			</div>

		{:else if activeTab === 'history'}
			<div class="section">
				<div class="section-header"><h2>📜 WAKE HISTORY</h2><button class="action-btn ghost" on:click={clearHistory} disabled={history.length === 0}>🗑️ CLEAR</button></div>
				{#if history.length === 0}<div class="empty-state"><span class="empty-icon">📜</span><p>No wake history yet</p></div>
				{:else}
					<div class="history-list">
						{#each history as entry, i (entry.id)}
							<div class="history-entry" class:success={entry.packet_sent} class:fail={!entry.packet_sent} style="--entry-index: {i}">
								<div class="entry-icon">{#if entry.packet_sent}✓{:else}✗{/if}</div>
								<div class="entry-info">
									<div class="entry-main"><span class="device-name">{entry.device_name || 'Manual Wake'}</span><code class="mac">{entry.mac_address}</code></div>
									<div class="entry-meta">
										<span class="trigger">{entry.trigger}</span>
										<span class="timestamp">{formatTimestamp(entry.timestamp)}</span>
										{#if entry.verified_online !== undefined && entry.verified_online !== null}<span class="verified" class:online={entry.verified_online}>{entry.verified_online ? '✓ Online' : '✗ No response'}{#if entry.verification_time_ms} in {entry.verification_time_ms}ms{/if}</span>{/if}
									</div>
									{#if entry.error}<div class="entry-error">{entry.error}</div>{/if}
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	</main>
</div>

<!-- Device Modal -->
{#if showDeviceModal && editingDevice}
	<div class="modal-overlay" on:click={() => showDeviceModal = false} on:keydown={(e) => e.key === 'Escape' && (showDeviceModal = false)} role="dialog">
		<div class="modal" on:click|stopPropagation on:keydown|stopPropagation role="document">
			<div class="modal-header"><h2>{devices.find(d => d.id === editingDevice?.id) ? '✏️ EDIT DEVICE' : '➕ ADD DEVICE'}</h2><button class="close-btn" on:click={() => showDeviceModal = false}>✕</button></div>
			<div class="modal-content">
				<div class="form-group"><label>NAME *</label><input type="text" class="cyber-input" bind:value={editingDevice.name} /></div>
				<div class="form-group"><label>MAC ADDRESS *</label><input type="text" class="cyber-input" bind:value={editingDevice.mac_address} placeholder="AA:BB:CC:DD:EE:FF" /></div>
				<div class="form-row"><div class="form-group"><label>IP ADDRESS</label><input type="text" class="cyber-input" bind:value={editingDevice.ip_address} placeholder="192.168.1.100" /></div><div class="form-group"><label>HOSTNAME</label><input type="text" class="cyber-input" bind:value={editingDevice.hostname} /></div></div>
				<div class="form-row"><div class="form-group"><label>BROADCAST</label><input type="text" class="cyber-input" bind:value={editingDevice.broadcast_address} placeholder="255.255.255.255" /></div><div class="form-group"><label>PORT</label><input type="number" class="cyber-input" bind:value={editingDevice.port} min="1" max="65535" /></div></div>
				<div class="form-group"><label>SECUREON PASSWORD</label><input type="text" class="cyber-input" bind:value={editingDevice.secure_on_password} placeholder="Optional" /></div>
				<div class="form-group"><label>GROUP</label><select class="cyber-select" bind:value={editingDevice.group_id}><option value={null}>No Group</option>{#each groups as group}<option value={group.id}>{group.name}</option>{/each}</select></div>
				<div class="form-group"><label>LOCATION</label><input type="text" class="cyber-input" bind:value={editingDevice.location} /></div>
				<div class="form-group"><label>DESCRIPTION</label><textarea class="cyber-input textarea" bind:value={editingDevice.description} rows="2"></textarea></div>
				<label class="checkbox-label"><input type="checkbox" bind:checked={editingDevice.enabled} /><span>Device Enabled</span></label>
			</div>
			<div class="modal-footer"><button class="action-btn ghost" on:click={() => showDeviceModal = false}>CANCEL</button><button class="action-btn primary" on:click={saveDevice}>💾 SAVE</button></div>
		</div>
	</div>
{/if}

<!-- Group Modal -->
{#if showGroupModal && editingGroup}
	<div class="modal-overlay" on:click={() => showGroupModal = false} on:keydown={(e) => e.key === 'Escape' && (showGroupModal = false)} role="dialog">
		<div class="modal" on:click|stopPropagation on:keydown|stopPropagation role="document">
			<div class="modal-header"><h2>➕ CREATE GROUP</h2><button class="close-btn" on:click={() => showGroupModal = false}>✕</button></div>
			<div class="modal-content">
				<div class="form-group"><label>GROUP NAME *</label><input type="text" class="cyber-input" bind:value={editingGroup.name} /></div>
				<div class="form-group"><label>DESCRIPTION</label><textarea class="cyber-input textarea" bind:value={editingGroup.description} rows="2"></textarea></div>
				<div class="form-group"><label>WAKE ORDER</label><select class="cyber-select" bind:value={editingGroup.wake_order}><option value="Parallel">Parallel (all at once)</option><option value="Sequential">Sequential (one by one)</option></select></div>
				{#if editingGroup.wake_order === 'Sequential'}<div class="form-group"><label>DELAY BETWEEN DEVICES (MS)</label><input type="number" class="cyber-input" bind:value={editingGroup.delay_between_ms} min="0" max="60000" /></div>{/if}
			</div>
			<div class="modal-footer"><button class="action-btn ghost" on:click={() => showGroupModal = false}>CANCEL</button><button class="action-btn secondary" on:click={saveGroup}>📁 CREATE</button></div>
		</div>
	</div>
{/if}

<style>
	.page { display: flex; flex-direction: column; height: 100vh; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

	.cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }
	.grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(255, 170, 0, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(255, 102, 0, 0.02) 100%); background-size: 50px 50px; }
	.lightning-bolts { position: absolute; inset: 0; }
	.bolt { position: absolute; width: 2px; height: 80px; background: linear-gradient(180deg, transparent, #ffaa00, #ff6600, transparent); top: calc(var(--bolt-index) * 15% + 5%); left: calc(var(--bolt-index) * 20% + 10%); animation: boltFlash 2s ease-in-out infinite; animation-delay: calc(var(--bolt-index) * 0.4s); transform: rotate(15deg); }
	@keyframes boltFlash { 0%, 90%, 100% { opacity: 0; } 92%, 98% { opacity: 0.8; } }
	.power-surges { position: absolute; inset: 0; }
	.surge { position: absolute; width: 4px; height: 4px; background: #ffaa00; border-radius: 50%; left: calc(var(--surge-index) * 8% + 2%); top: calc(var(--surge-index) * 7% + 10%); animation: surgePulse 2.5s ease-in-out infinite; animation-delay: calc(var(--surge-index) * 0.2s); }
	@keyframes surgePulse { 0%, 100% { opacity: 0.1; transform: scale(0.5); } 50% { opacity: 0.9; transform: scale(2); box-shadow: 0 0 15px #ffaa00; } }

	.page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
	.header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #ffaa00, #ff6600, #ffaa00, transparent); box-shadow: 0 0 20px #ffaa00; }
	.header-content { display: flex; align-items: center; gap: 1.5rem; padding: 0.75rem 1.5rem; }
	.header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(255, 170, 0, 0.3), transparent); }
	.back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; background: rgba(255, 170, 0, 0.05); border: 1px solid rgba(255, 170, 0, 0.2); border-radius: 6px; color: #ffaa00; text-decoration: none; font-size: 0.65rem; letter-spacing: 1px; transition: all 0.3s ease; }
	.back-link:hover { background: rgba(255, 170, 0, 0.15); border-color: #ffaa00; }
	.title-group { display: flex; align-items: center; gap: 0.75rem; flex: 1; }
	.wake-icon { width: 40px; height: 40px; }
	.wake-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 10px rgba(255, 170, 0, 0.8)); }
	.page-title { font-size: 1.3rem; font-weight: 900; letter-spacing: 3px; margin: 0; background: linear-gradient(135deg, #ffaa00, #ff6600); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }
	.header-actions { display: flex; gap: 0.5rem; }

	.action-btn { display: flex; align-items: center; gap: 0.4rem; padding: 0.4rem 0.8rem; background: linear-gradient(135deg, rgba(255, 170, 0, 0.15), rgba(255, 102, 0, 0.15)); border: 1px solid rgba(255, 170, 0, 0.3); border-radius: 6px; color: #ffaa00; font-family: inherit; font-size: 0.65rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.action-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(255, 170, 0, 0.25), rgba(255, 102, 0, 0.25)); box-shadow: 0 0 15px rgba(255, 170, 0, 0.3); }
	.action-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.action-btn.primary { background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(0, 200, 255, 0.2)); border-color: #00ffff; color: #00ffff; }
	.action-btn.secondary { background: linear-gradient(135deg, rgba(170, 102, 255, 0.2), rgba(136, 68, 255, 0.2)); border-color: #aa66ff; color: #aa66ff; }
	.action-btn.success { background: linear-gradient(135deg, rgba(0, 255, 136, 0.2), rgba(0, 200, 100, 0.2)); border-color: #00ff88; color: #00ff88; }
	.action-btn.ghost { background: transparent; border-color: rgba(255, 255, 255, 0.2); color: #888; }
	.action-btn.spinning { animation: spin 1s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }

	.alert { display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1rem; margin: 0 1.5rem; border-radius: 6px; font-size: 0.8rem; }
	.alert-error { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); }
	.alert-error .alert-text { color: #ff6b6b; }
	.alert-text { flex: 1; }
	.alert-close { background: transparent; border: none; color: inherit; font-size: 1rem; cursor: pointer; }

	.tabs { display: flex; gap: 0.25rem; padding: 0 1.5rem; background: rgba(10, 10, 20, 0.8); border-bottom: 1px solid rgba(255, 170, 0, 0.1); }
	.tab { position: relative; display: flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.65rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
	.tab:hover { color: #888; }
	.tab.active { color: #ffaa00; }
	.tab-icon { font-size: 0.9rem; }
	.tab-badge { background: rgba(255, 170, 0, 0.2); padding: 0.1rem 0.4rem; border-radius: 10px; font-size: 0.6rem; }
	.tab.active .tab-badge { background: rgba(255, 170, 0, 0.4); }
	.tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #ffaa00; box-shadow: 0 0 10px #ffaa00; opacity: 0; transition: opacity 0.3s ease; }
	.tab.active .tab-glow { opacity: 1; }

	.content { flex: 1; overflow: auto; padding: 1.5rem; position: relative; z-index: 10; }
	.loading { display: flex; align-items: center; justify-content: center; gap: 0.75rem; padding: 3rem; color: #666; }
	.spinner { width: 16px; height: 16px; border: 2px solid rgba(255, 170, 0, 0.3); border-top-color: #ffaa00; border-radius: 50%; animation: spin 0.8s linear infinite; }
	.spinner.small { width: 12px; height: 12px; }

	.section-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.5rem; }
	.section-header h2 { font-size: 0.9rem; letter-spacing: 2px; margin: 0; color: #ffaa00; }
	.empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 3rem; text-align: center; color: #555; gap: 1rem; }
	.empty-icon { font-size: 2.5rem; opacity: 0.5; }

	.device-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 1rem; }
	.device-card { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 170, 0, 0.1); border-radius: 10px; padding: 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; transition: all 0.3s ease; }
	@keyframes cardFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
	.device-card:hover { border-color: rgba(255, 170, 0, 0.4); }
	.device-card.disabled { opacity: 0.5; }
	.device-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.75rem; }
	.device-header h3 { flex: 1; font-size: 0.9rem; margin: 0; color: #fff; }
	.device-actions { display: flex; gap: 0.25rem; }
	.status-dot { width: 8px; height: 8px; border-radius: 50%; background: #ff4466; }
	.status-dot.online { background: #00ff88; box-shadow: 0 0 10px #00ff88; }
	.status-dot.small { width: 6px; height: 6px; }
	.wake-btn { display: flex; align-items: center; justify-content: center; width: 32px; height: 32px; background: linear-gradient(135deg, rgba(255, 170, 0, 0.3), rgba(255, 102, 0, 0.3)); border: 1px solid #ffaa00; border-radius: 6px; color: #ffaa00; font-size: 1rem; cursor: pointer; transition: all 0.3s ease; }
	.wake-btn:hover:not(:disabled) { background: linear-gradient(135deg, rgba(255, 170, 0, 0.5), rgba(255, 102, 0, 0.5)); box-shadow: 0 0 15px rgba(255, 170, 0, 0.5); }
	.wake-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.icon-btn { display: flex; align-items: center; justify-content: center; width: 28px; height: 28px; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 4px; font-size: 0.8rem; cursor: pointer; transition: all 0.2s ease; }
	.icon-btn:hover { background: rgba(255, 255, 255, 0.1); }
	.icon-btn.danger:hover { background: rgba(255, 68, 102, 0.2); border-color: #ff4466; }
	.device-info { display: flex; flex-direction: column; gap: 0.4rem; }
	.info-row { display: flex; align-items: center; gap: 0.5rem; font-size: 0.75rem; }
	.info-row .label { color: #555; font-size: 0.6rem; letter-spacing: 1px; min-width: 35px; }
	.info-row code.mac { font-family: 'Share Tech Mono', monospace; color: #ffaa00; background: rgba(255, 170, 0, 0.1); padding: 0.15rem 0.4rem; border-radius: 4px; }
	.info-row .ip { color: #00ffff; }
	.info-row.muted { color: #555; }
	.info-row.small { font-size: 0.65rem; }
	.tags { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-top: 0.5rem; }
	.tag { padding: 0.15rem 0.4rem; background: rgba(170, 102, 255, 0.2); border: 1px solid rgba(170, 102, 255, 0.3); border-radius: 4px; font-size: 0.6rem; color: #aa66ff; }

	.group-list { display: flex; flex-direction: column; gap: 1rem; }
	.group-card { background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(170, 102, 255, 0.1); border-radius: 10px; padding: 1rem; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
	.group-card:hover { border-color: rgba(170, 102, 255, 0.3); }
	.group-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
	.group-info h3 { margin: 0 0 0.25rem; font-size: 0.9rem; color: #aa66ff; }
	.device-count { font-size: 0.7rem; color: #666; }
	.group-actions { display: flex; gap: 0.5rem; }
	.group-description { margin: 0 0 0.5rem; font-size: 0.8rem; color: #888; }
	.group-meta { display: flex; gap: 1rem; font-size: 0.7rem; color: #666; margin-bottom: 0.75rem; }
	.group-meta strong { color: #aa66ff; }
	.group-devices { display: flex; flex-direction: column; gap: 0.4rem; }
	.mini-device { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.6rem; background: rgba(0, 0, 0, 0.3); border-radius: 6px; font-size: 0.75rem; }
	.mini-device .name { flex: 1; }
	.mini-device .mac { font-family: 'Share Tech Mono', monospace; font-size: 0.65rem; color: #666; }

	.quick-section { display: flex; justify-content: center; }
	.quick-form { width: 100%; max-width: 450px; background: rgba(10, 10, 20, 0.9); border: 1px solid rgba(255, 170, 0, 0.2); border-radius: 12px; padding: 1.5rem; }
	.quick-header { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 0.5rem; }
	.quick-icon { font-size: 1.5rem; }
	.quick-form h2 { font-size: 1.1rem; letter-spacing: 2px; margin: 0; background: linear-gradient(135deg, #ffaa00, #ff6600); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
	.description { color: #666; font-size: 0.75rem; margin: 0 0 1.5rem; }
	.form-group { margin-bottom: 1rem; }
	.form-group label { display: block; font-size: 0.55rem; letter-spacing: 1px; color: #555; margin-bottom: 0.4rem; }
	.form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }
	.cyber-input, .cyber-select { width: 100%; padding: 0.6rem 0.8rem; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(255, 170, 0, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; outline: none; transition: all 0.3s ease; }
	.cyber-input:focus, .cyber-select:focus { border-color: #ffaa00; box-shadow: 0 0 15px rgba(255, 170, 0, 0.2); }
	.cyber-input.invalid { border-color: #ff4466; }
	.cyber-input.textarea { resize: vertical; min-height: 60px; }
	.cyber-select { cursor: pointer; }
	.cyber-select option { background: #0a0a15; }
	.error-text { color: #ff4466; font-size: 0.65rem; margin-top: 0.3rem; display: block; }
	.checkbox-label { display: flex; align-items: center; gap: 0.5rem; font-size: 0.8rem; color: #888; cursor: pointer; }
	.checkbox-label input { accent-color: #ffaa00; }
	.wake-big-btn { width: 100%; padding: 0.8rem 1.5rem; background: linear-gradient(135deg, #ffaa00, #ff6600); border: none; border-radius: 8px; color: #000; font-family: inherit; font-size: 0.85rem; font-weight: 700; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; display: flex; align-items: center; justify-content: center; gap: 0.5rem; }
	.wake-big-btn:hover:not(:disabled) { box-shadow: 0 0 25px rgba(255, 170, 0, 0.5); }
	.wake-big-btn:disabled { opacity: 0.5; cursor: not-allowed; }
	.wake-result { margin-top: 1rem; padding: 0.75rem 1rem; border-radius: 6px; font-size: 0.8rem; }
	.wake-result.success { background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.3); color: #00ff88; }
	.wake-result.fail { background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); color: #ff4466; }

	.history-list { display: flex; flex-direction: column; gap: 0.5rem; }
	.history-entry { display: flex; gap: 1rem; padding: 1rem; background: rgba(10, 10, 20, 0.8); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 8px; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--entry-index) * 0.03s); opacity: 0; }
	.entry-icon { font-size: 1.1rem; }
	.history-entry.success .entry-icon { color: #00ff88; }
	.history-entry.fail .entry-icon { color: #ff4466; }
	.entry-info { flex: 1; }
	.entry-main { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 0.4rem; }
	.entry-main .device-name { font-weight: 600; font-size: 0.85rem; }
	.entry-main .mac { font-family: 'Share Tech Mono', monospace; font-size: 0.65rem; background: rgba(255, 255, 255, 0.05); padding: 0.2rem 0.4rem; border-radius: 4px; color: #888; }
	.entry-meta { display: flex; flex-wrap: wrap; gap: 0.75rem; font-size: 0.7rem; color: #666; }
	.trigger { background: rgba(255, 170, 0, 0.1); color: #ffaa00; padding: 0.1rem 0.4rem; border-radius: 4px; font-size: 0.6rem; font-weight: 600; text-transform: capitalize; }
	.verified.online { color: #00ff88; }
	.entry-error { margin-top: 0.4rem; font-size: 0.7rem; color: #ff4466; }

	.modal-overlay { position: fixed; inset: 0; display: flex; align-items: center; justify-content: center; background: rgba(0, 0, 0, 0.8); backdrop-filter: blur(5px); z-index: 200; }
	.modal { width: 100%; max-width: 480px; max-height: 90vh; overflow: auto; background: rgba(10, 10, 20, 0.98); border: 1px solid rgba(255, 170, 0, 0.3); border-radius: 12px; }
	.modal-header { display: flex; justify-content: space-between; align-items: center; padding: 1rem 1.25rem; border-bottom: 1px solid rgba(255, 170, 0, 0.1); }
	.modal-header h2 { font-size: 0.9rem; letter-spacing: 1px; margin: 0; color: #ffaa00; }
	.close-btn { background: none; border: none; font-size: 1.25rem; color: #666; cursor: pointer; }
	.close-btn:hover { color: #ff4466; }
	.modal-content { padding: 1.25rem; }
	.modal-footer { display: flex; justify-content: flex-end; gap: 0.75rem; padding: 1rem 1.25rem; border-top: 1px solid rgba(255, 170, 0, 0.1); background: rgba(0, 0, 0, 0.3); }

	@media (max-width: 768px) {
		.header-content { padding: 0.5rem 1rem; flex-wrap: wrap; }
		.header-actions { display: none; }
		.tabs { overflow-x: auto; }
		.tab-text { display: none; }
		.content { padding: 1rem; }
		.device-grid { grid-template-columns: 1fr; }
		.form-row { grid-template-columns: 1fr; }
	}
</style>
