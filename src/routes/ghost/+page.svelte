<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { ghostConnectionService, ghostSshService, setupGhostSshEventListeners, ghostPanoramaSyncService } from '$lib/services/ghost';
  import type { Connection, ConnectionGroup, PanoramaSyncStatus } from '$lib/services/ghost';
  import {
    handleGhostSshOutput,
    handleGhostSshDisconnect
  } from '$lib/stores/ghost';

  // Types for UI state
  interface SessionGroup {
    id: string;
    name: string;
    icon: string;
    expanded: boolean;
    sessions: Connection[];
  }

  // State
  let searchQuery = $state('');
  let showQuickConnect = $state(false);
  let showNewSession = $state(false);
  let showNewGroup = $state(false);
  let showEditModal = $state(false);
  let showDeleteConfirm = $state(false);
  let selectedSession = $state<Connection | null>(null);
  let editingSession = $state<Connection | null>(null);
  let sessionToDelete = $state<Connection | null>(null);
  let activeTab = $state<'sessions' | 'recent' | 'starred'>('sessions');
  let isConnecting = $state(false);
  let connectError = $state<string | null>(null);
  let isInitialized = $state(false);
  let initError = $state<string | null>(null);

  // Panorama sync state
  let panoramaSyncStatus = $state<PanoramaSyncStatus | null>(null);
  let isSyncingPanorama = $state(false);
  let showSyncModal = $state(false);
  let syncUsername = $state('admin');
  let syncResult = $state<{ synced: number; updated: number; skipped: number } | null>(null);

  // Credential prompt state (for connections without saved credentials)
  let showCredentialPrompt = $state(false);
  let credentialSession = $state<Connection | null>(null);
  let credentialForm = $state({
    username: '',
    password: '',
    privateKeyPath: '',
    passphrase: ''
  });

  // Quick Connect Form
  let quickConnect = $state({
    host: '',
    port: 22,
    username: '',
    authType: 'password' as 'password' | 'key',
    password: '',
    privateKeyPath: ''
  });

  // New Session Form
  let newSession = $state({
    name: '',
    host: '',
    port: 22,
    username: '',
    authType: 'password' as 'password' | 'key',
    password: '',
    privateKeyPath: '',
    groupId: '',
    color: '#a855f7'
  });

  // New Group Form
  let newGroupName = $state('');

  // Edit Form
  let editForm = $state({
    name: '',
    host: '',
    port: 22,
    username: '',
    authType: 'password' as 'password' | 'key',
    password: '',
    privateKeyPath: ''
  });

  // Available colors for sessions
  const sessionColors = [
    '#ef4444', '#f59e0b', '#10b981', '#06b6d4',
    '#3b82f6', '#6366f1', '#8b5cf6', '#a855f7', '#ec4899'
  ];

  // Data from database
  let dbGroups = $state<ConnectionGroup[]>([]);
  let dbConnections = $state<Connection[]>([]);

  // Session groups (computed from database)
  let sessionGroups = $derived<SessionGroup[]>(
    dbGroups.map(group => ({
      id: group.id,
      name: group.name,
      icon: group.icon || 'folder',
      expanded: true,
      sessions: dbConnections.filter(c => c.groupId === group.id)
    }))
  );

  // Recent sessions (sorted by last connected)
  let recentSessions = $derived<Connection[]>(
    [...dbConnections]
      .filter(c => c.lastConnectedAt)
      .sort((a, b) => {
        const aTime = a.lastConnectedAt ? new Date(a.lastConnectedAt).getTime() : 0;
        const bTime = b.lastConnectedAt ? new Date(b.lastConnectedAt).getTime() : 0;
        return bTime - aTime;
      })
      .slice(0, 10)
  );

  // Initialize GHOST module
  async function initializeGhost() {
    try {
      // Initialize the GHOST module (creates database, etc.)
      await ghostConnectionService.initialize();
      isInitialized = true;

      // Initialize Palo Alto group with Panorama servers
      await ghostPanoramaSyncService.initPaloAltoGroup();

      // Initialize default groups (Panorama, Datacenter, Edge, Test) and test lab devices
      await ghostPanoramaSyncService.initDefaultGroups();

      // Load data after initialization
      await loadData();

      // Check Panorama sync status
      await checkPanoramaSyncStatus();

      // Auto-sync if Panorama is configured
      const status = await ghostPanoramaSyncService.getSyncStatus();
      if (status.panorama_configured) {
        // Trigger automatic sync in the background
        syncFromPanorama().catch(e => console.warn('Auto-sync failed:', e));
      }
    } catch (e) {
      console.error('Failed to initialize GHOST:', e);
      initError = String(e);
    }
  }

  // Load data from database
  async function loadData() {
    try {
      const [groups, connections] = await Promise.all([
        ghostConnectionService.getConnectionGroups(),
        ghostConnectionService.getConnections()
      ]);
      dbGroups = groups;
      dbConnections = connections;
    } catch (e) {
      console.error('Failed to load data:', e);
    }
  }

  // Check if Panorama is configured for sync
  async function checkPanoramaSyncStatus() {
    try {
      panoramaSyncStatus = await ghostPanoramaSyncService.getSyncStatus();
    } catch (e) {
      console.error('Failed to check Panorama sync status:', e);
    }
  }

  // Sync firewalls from Panorama
  async function syncFromPanorama() {
    if (isSyncingPanorama) return;

    isSyncingPanorama = true;
    syncResult = null;

    try {
      const result = await ghostPanoramaSyncService.syncPanoramaFirewalls(syncUsername);
      syncResult = {
        synced: result.firewalls_synced,
        updated: result.firewalls_updated,
        skipped: result.firewalls_skipped
      };

      // Reload connections to show the new firewalls
      await loadData();
    } catch (e) {
      console.error('Failed to sync from Panorama:', e);
      connectError = String(e);
    } finally {
      isSyncingPanorama = false;
    }
  }

  onMount(() => {
    initializeGhost();

    // Set up SSH event listeners
    let cleanup: (() => void) | undefined;
    setupGhostSshEventListeners(
      handleGhostSshOutput,
      handleGhostSshDisconnect
    ).then(fn => {
      cleanup = fn;
    });

    return () => {
      if (cleanup) cleanup();
    };
  });

  // Computed
  let filteredGroups = $derived(
    sessionGroups.map(group => ({
      ...group,
      sessions: group.sessions.filter(s =>
        s.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
        s.host.toLowerCase().includes(searchQuery.toLowerCase())
      )
    })).filter(group => group.sessions.length > 0 || searchQuery === '')
  );

  let totalSessions = $derived(sessionGroups.reduce((acc, g) => acc + g.sessions.length, 0));

  // Functions
  // Track expanded state separately since sessionGroups is now derived
  let expandedGroups = $state<Set<string>>(new Set());

  function toggleGroup(groupId: string) {
    if (expandedGroups.has(groupId)) {
      expandedGroups = new Set([...expandedGroups].filter(id => id !== groupId));
    } else {
      expandedGroups = new Set([...expandedGroups, groupId]);
    }
  }

  // Check if connection needs credentials
  function needsCredentials(session: Connection): boolean {
    if (session.authType === 'password') {
      // Need credentials if no username or no encrypted password
      return !session.username || !session.encryptedPassword;
    } else if (session.authType === 'key') {
      // Need credentials if no username or no private key path
      return !session.username || !session.privateKeyPath;
    }
    // Agent auth doesn't need stored credentials
    return !session.username;
  }

  async function connectToSession(session: Connection) {
    if (isConnecting) return;

    // Check if we need to prompt for credentials
    if (needsCredentials(session)) {
      credentialSession = session;
      credentialForm = {
        username: session.username || '',
        password: '',
        privateKeyPath: session.privateKeyPath || '',
        passphrase: ''
      };
      showCredentialPrompt = true;
      return;
    }

    await performConnection(session);
  }

  async function performConnection(session: Connection, tempCredentials?: { username?: string; password?: string; privateKeyPath?: string; passphrase?: string }) {
    if (isConnecting) return;

    isConnecting = true;
    connectError = null;

    try {
      let sessionId: string | null;

      if (tempCredentials) {
        // Use direct connect with temporary credentials (not saved)
        const { invoke } = await import('@tauri-apps/api/core');
        sessionId = await invoke<string>('ghost_connect_ssh_direct', {
          input: {
            host: session.host,
            port: session.port,
            username: tempCredentials.username || session.username,
            auth_type: session.authType,
            password: session.authType === 'password' ? tempCredentials.password : null,
            private_key_path: session.authType === 'key' ? tempCredentials.privateKeyPath : null,
            passphrase: session.authType === 'key' && tempCredentials.passphrase ? tempCredentials.passphrase : null,
            compat_profile: session.compatProfile || 'modern_strict'
          }
        });
      } else {
        // Use stored credentials
        sessionId = await ghostSshService.connect(session.id);
      }

      console.log('Connected! Session ID:', sessionId);

      // Close credential prompt if open
      showCredentialPrompt = false;
      credentialSession = null;

      // Reload data to update lastConnectedAt
      await loadData();

      // Navigate to the terminal page
      goto('/ghostsuite/ghostssh');
    } catch (e) {
      console.error('Connection failed:', e);
      connectError = String(e);
    } finally {
      isConnecting = false;
    }
  }

  async function handleCredentialConnect() {
    if (!credentialSession) return;
    if (!credentialForm.username) {
      connectError = 'Username is required';
      return;
    }
    if (credentialSession.authType === 'password' && !credentialForm.password) {
      connectError = 'Password is required';
      return;
    }
    if (credentialSession.authType === 'key' && !credentialForm.privateKeyPath) {
      connectError = 'Private key path is required';
      return;
    }

    await performConnection(credentialSession, credentialForm);
  }

  async function handleQuickConnect() {
    if (!quickConnect.host || !quickConnect.username) return;

    isConnecting = true;
    connectError = null;

    try {
      // Create a temporary connection and connect
      const connection = await ghostConnectionService.saveConnection({
        name: `${quickConnect.username}@${quickConnect.host}`,
        host: quickConnect.host,
        port: quickConnect.port,
        username: quickConnect.username,
        authType: quickConnect.authType,
        password: quickConnect.authType === 'password' ? quickConnect.password : undefined,
        privateKeyPath: quickConnect.authType === 'key' ? quickConnect.privateKeyPath : undefined
      });

      showQuickConnect = false;
      await loadData();

      // Select the newly created session so errors are visible in the details panel
      selectedSession = connection;

      // Connect to the new session
      await connectToSession(connection);
    } catch (e) {
      console.error('Quick connect failed:', e);
      connectError = String(e);
      // Keep modal open so user can see the error
    } finally {
      isConnecting = false;
    }
  }

  function openNewSessionModal() {
    newSession = {
      name: '',
      host: '',
      port: 22,
      username: '',
      authType: 'password',
      password: '',
      privateKeyPath: '',
      groupId: dbGroups.length > 0 ? dbGroups[0].id : '',
      color: '#a855f7'
    };
    showNewSession = true;
  }

  async function handleCreateSession() {
    if (!newSession.name || !newSession.host || !newSession.username) return;

    try {
      const connection = await ghostConnectionService.saveConnection({
        name: newSession.name,
        host: newSession.host,
        port: newSession.port,
        username: newSession.username,
        authType: newSession.authType,
        password: newSession.authType === 'password' ? newSession.password : undefined,
        privateKeyPath: newSession.authType === 'key' ? newSession.privateKeyPath : undefined,
        groupId: newSession.groupId || undefined,
        colorTag: newSession.color
      });

      showNewSession = false;
      await loadData();
      // Select the newly created session to show it in the details panel
      selectedSession = connection;
    } catch (e) {
      console.error('Failed to create session:', e);
    }
  }

  async function handleCreateGroup() {
    if (!newGroupName.trim()) return;

    try {
      const group = await ghostConnectionService.saveConnectionGroup({
        name: newGroupName.trim(),
        icon: 'folder'
      });

      newSession.groupId = group.id;
      newGroupName = '';
      showNewGroup = false;
      await loadData();
    } catch (e) {
      console.error('Failed to create group:', e);
    }
  }

  function openEditModal(session: Connection, event: MouseEvent) {
    event.stopPropagation();
    editingSession = session;
    editForm = {
      name: session.name,
      host: session.host,
      port: session.port,
      username: session.username,
      authType: session.authType,
      password: '', // Don't populate password for security
      privateKeyPath: session.privateKeyPath || ''
    };
    showEditModal = true;
  }

  async function handleEditSave() {
    if (!editingSession || !editForm.name || !editForm.host || !editForm.username) return;

    try {
      await ghostConnectionService.saveConnection({
        id: editingSession.id,
        name: editForm.name,
        host: editForm.host,
        port: editForm.port,
        username: editForm.username,
        authType: editForm.authType,
        password: editForm.authType === 'password' && editForm.password ? editForm.password : undefined,
        privateKeyPath: editForm.authType === 'key' ? editForm.privateKeyPath : undefined,
        groupId: editingSession.groupId
      });

      showEditModal = false;
      editingSession = null;
      await loadData();

      // Update selected session reference
      if (selectedSession?.id === editingSession?.id) {
        selectedSession = dbConnections.find(c => c.id === editingSession?.id) || null;
      }
    } catch (e) {
      console.error('Failed to save session:', e);
    }
  }

  function confirmDelete(session: Connection, event: MouseEvent) {
    event.stopPropagation();
    sessionToDelete = session;
    showDeleteConfirm = true;
  }

  async function handleDelete() {
    if (!sessionToDelete) return;

    try {
      await ghostConnectionService.deleteConnection(sessionToDelete.id);

      // Clear selected session if it was deleted
      if (selectedSession?.id === sessionToDelete.id) {
        selectedSession = null;
      }

      showDeleteConfirm = false;
      sessionToDelete = null;
      await loadData();
    } catch (e) {
      console.error('Failed to delete session:', e);
    }
  }

  async function duplicateSession(session: Connection, event: MouseEvent) {
    event.stopPropagation();

    try {
      await ghostConnectionService.saveConnection({
        name: `${session.name} (copy)`,
        host: session.host,
        port: session.port,
        username: session.username,
        authType: session.authType,
        groupId: session.groupId,
        colorTag: session.colorTag
      });

      await loadData();
    } catch (e) {
      console.error('Failed to duplicate session:', e);
    }
  }

  function formatTimeAgo(date: Date): string {
    const seconds = Math.floor((Date.now() - date.getTime()) / 1000);
    if (seconds < 60) return 'Just now';
    if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
    if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ago`;
    return `${Math.floor(seconds / 86400)}d ago`;
  }
</script>

<svelte:head>
  <title>GHOST - SSH Terminal Manager | VERTEX</title>
</svelte:head>

{#if !isInitialized && !initError}
  <div class="ghost-loading">
    <div class="loading-spinner"></div>
    <p>Initializing GHOST...</p>
  </div>
{:else if initError}
  <div class="ghost-error">
    <p>Failed to initialize GHOST</p>
    <span>{initError}</span>
    <button onclick={() => initializeGhost()}>Retry</button>
  </div>
{:else}
<div class="ghost-app">
  <!-- Sidebar -->
  <aside class="sidebar">
    <!-- Logo -->
    <div class="logo">
      <div class="logo-icon">
        <svg viewBox="0 0 32 32" fill="none">
          <path d="M16 2C9.373 2 4 7.373 4 14v8c0 4.418 3.582 8 8 8h8c4.418 0 8-3.582 8-8v-8c0-6.627-5.373-12-12-12z"
                stroke="url(#ghost-gradient)" stroke-width="2" fill="none"/>
          <circle cx="11" cy="14" r="2" fill="url(#ghost-gradient)"/>
          <circle cx="21" cy="14" r="2" fill="url(#ghost-gradient)"/>
          <path d="M8 28v2M12 28v3M16 28v2M20 28v3M24 28v2" stroke="url(#ghost-gradient)" stroke-width="2" stroke-linecap="round"/>
          <defs>
            <linearGradient id="ghost-gradient" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="#a855f7"/>
              <stop offset="100%" stop-color="#6366f1"/>
            </linearGradient>
          </defs>
        </svg>
      </div>
      <div class="logo-text">
        <span class="logo-name">GHOST</span>
        <span class="logo-tagline">SSH Terminal Manager</span>
      </div>
    </div>

    <!-- Search -->
    <div class="search-box">
      <svg class="search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <circle cx="11" cy="11" r="8"/>
        <path d="M21 21l-4.35-4.35" stroke-linecap="round"/>
      </svg>
      <input type="text" placeholder="Search sessions..." bind:value={searchQuery} />
    </div>

    <!-- Quick Actions -->
    <div class="quick-actions">
      <button class="action-btn primary" onclick={openNewSessionModal}>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M12 5v14M5 12h14" stroke-linecap="round"/>
        </svg>
        New Session
      </button>
      <button class="action-btn" onclick={() => { connectError = null; showQuickConnect = true; }}>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M13 10V3L4 14h7v7l9-11h-7z" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
        Quick Connect
      </button>
    </div>

    <!-- Tabs -->
    <div class="sidebar-tabs">
      <button class="tab" class:active={activeTab === 'sessions'} onclick={() => activeTab = 'sessions'}>
        Sessions
      </button>
      <button class="tab" class:active={activeTab === 'recent'} onclick={() => activeTab = 'recent'}>
        Recent
      </button>
      <button class="tab" class:active={activeTab === 'starred'} onclick={() => activeTab = 'starred'}>
        Starred
      </button>
    </div>

    <!-- Session List -->
    <div class="session-list">
      {#if activeTab === 'sessions'}
        {#each filteredGroups as group (group.id)}
          <div class="session-group">
            <button class="group-header" onclick={() => toggleGroup(group.id)}>
              <svg class="chevron" class:expanded={group.expanded} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <polyline points="9 18 15 12 9 6"/>
              </svg>
              <span class="group-name">{group.name}</span>
              <span class="group-count">{group.sessions.length}</span>
            </button>
            {#if group.expanded}
              <div class="group-sessions">
                {#each group.sessions as session (session.id)}
                  <div
                    class="session-item"
                    class:selected={selectedSession?.id === session.id}
                    onclick={() => selectedSession = session}
                    onkeydown={(e) => e.key === 'Enter' && (selectedSession = session)}
                    ondblclick={() => connectToSession(session)}
                    role="button"
                    tabindex="0"
                  >
                    <span class="session-indicator" style="background: {session.colorTag || '#a855f7'}"></span>
                    <div class="session-info">
                      <span class="session-name">{session.name}</span>
                      <span class="session-host">{session.username}@{session.host}</span>
                    </div>
                    <div class="session-actions">
                      <button class="session-action-btn" title="Edit" onclick={(e) => openEditModal(session, e)}>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <path d="M11 4H4a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-7"/>
                          <path d="M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z"/>
                        </svg>
                      </button>
                      <button class="session-action-btn" title="Duplicate" onclick={(e) => duplicateSession(session, e)}>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <rect x="9" y="9" width="13" height="13" rx="2"/>
                          <path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1"/>
                        </svg>
                      </button>
                      <button class="session-action-btn danger" title="Delete" onclick={(e) => confirmDelete(session, e)}>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <polyline points="3 6 5 6 21 6"/>
                          <path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6m3 0V4a2 2 0 012-2h4a2 2 0 012 2v2"/>
                        </svg>
                      </button>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        {/each}
        {#if dbGroups.length === 0}
          <div class="empty-state">
            <p>No groups yet</p>
            <span>Create a session to get started</span>
          </div>
        {/if}
      {:else if activeTab === 'recent'}
        <div class="recent-list">
          {#each recentSessions as session (session.id)}
            <button
              class="session-item"
              onclick={() => selectedSession = session}
              ondblclick={() => connectToSession(session)}
            >
              <span class="session-indicator" style="background: {session.colorTag || '#a855f7'}"></span>
              <div class="session-info">
                <span class="session-name">{session.name}</span>
                <span class="session-host">{session.username}@{session.host}</span>
              </div>
              <span class="session-time">{formatTimeAgo(new Date(session.lastConnectedAt!))}</span>
            </button>
          {/each}
          {#if recentSessions.length === 0}
            <div class="empty-state">
              <p>No recent sessions</p>
              <span>Connect to a session to see it here</span>
            </div>
          {/if}
        </div>
      {:else}
        <div class="empty-state">
          <p>No starred sessions</p>
          <span>Star frequently used sessions for quick access</span>
        </div>
      {/if}
    </div>

    <!-- Sidebar Footer -->
    <div class="sidebar-footer">
      <div class="stats">
        <span>{totalSessions} sessions</span>
        <span class="separator">|</span>
        <span>{sessionGroups.length} groups</span>
      </div>
      {#if panoramaSyncStatus?.panorama_configured}
        <button
          class="sync-btn"
          title="Sync firewalls from Panorama ({panoramaSyncStatus.panorama_host})"
          onclick={() => showSyncModal = true}
          disabled={isSyncingPanorama}
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class:spinning={isSyncingPanorama}>
            <path d="M23 4v6h-6M1 20v-6h6" stroke-linecap="round" stroke-linejoin="round"/>
            <path d="M3.51 9a9 9 0 0114.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0020.49 15" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
        </button>
      {/if}
    </div>
  </aside>

  <!-- Main Content -->
  <main class="main-content">
    {#if selectedSession}
      <!-- Session Details Panel -->
      <div class="session-details">
        <div class="details-header">
          <div class="details-title">
            <span class="indicator" style="background: {selectedSession.colorTag || '#a855f7'}"></span>
            <h2>{selectedSession.name}</h2>
          </div>
          <div class="details-actions">
            <button class="btn-icon" title="Edit" onclick={(e) => openEditModal(selectedSession!, e)}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M11 4H4a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-7"/>
                <path d="M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z"/>
              </svg>
            </button>
            <button class="btn-icon" title="Duplicate" onclick={(e) => duplicateSession(selectedSession!, e)}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <rect x="9" y="9" width="13" height="13" rx="2"/>
                <path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1"/>
              </svg>
            </button>
            <button class="btn-icon danger" title="Delete" onclick={(e) => confirmDelete(selectedSession!, e)}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <polyline points="3 6 5 6 21 6"/>
                <path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6m3 0V4a2 2 0 012-2h4a2 2 0 012 2v2"/>
              </svg>
            </button>
          </div>
        </div>

        <div class="details-grid">
          <div class="detail-card">
            <span class="detail-label">Host</span>
            <span class="detail-value">{selectedSession.host}</span>
          </div>
          <div class="detail-card">
            <span class="detail-label">Port</span>
            <span class="detail-value">{selectedSession.port}</span>
          </div>
          <div class="detail-card">
            <span class="detail-label">Username</span>
            <span class="detail-value">{selectedSession.username}</span>
          </div>
          <div class="detail-card">
            <span class="detail-label">Auth</span>
            <span class="detail-value">{selectedSession.authType === 'key' ? 'SSH Key' : 'Password'}</span>
          </div>
        </div>

        {#if connectError}
          <div class="connect-error">
            <span>Connection failed: {connectError}</span>
            <button onclick={() => connectError = null}>x</button>
          </div>
        {/if}

        <button
          class="connect-btn"
          class:connecting={isConnecting}
          onclick={() => connectToSession(selectedSession!)}
          disabled={isConnecting}
        >
          {#if isConnecting}
            <svg class="spinner" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="12" cy="12" r="10" stroke-opacity="0.25"/>
              <path d="M12 2a10 10 0 0 1 10 10" stroke-linecap="round"/>
            </svg>
            Connecting...
          {:else}
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M5 12h14M12 5l7 7-7 7" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            Connect
          {/if}
        </button>

        <!-- Terminal Preview -->
        <div class="terminal-preview">
          <div class="terminal-header">
            <div class="terminal-dots">
              <span class="dot red"></span>
              <span class="dot yellow"></span>
              <span class="dot green"></span>
            </div>
            <span class="terminal-title">{selectedSession.name} - SSH</span>
          </div>
          <div class="terminal-body">
            <div class="terminal-line">
              <span class="prompt">local $</span>
              <span class="command">ssh {selectedSession.username}@{selectedSession.host}</span>
            </div>
            <div class="terminal-line output">Connecting to {selectedSession.host}:{selectedSession.port}...</div>
            <div class="terminal-line">
              <span class="prompt">{selectedSession.username}@{selectedSession.name} $</span>
              <span class="cursor">_</span>
            </div>
          </div>
        </div>
      </div>
    {:else}
      <!-- Welcome State -->
      <div class="welcome-state">
        <div class="welcome-graphic">
          <div class="ghost-icon">
            <svg viewBox="0 0 64 64" fill="none">
              <path d="M32 8C20.954 8 12 16.954 12 28v16c0 6.627 5.373 12 12 12h16c6.627 0 12-5.373 12-12V28C52 16.954 43.046 8 32 8z"
                    stroke="url(#welcome-gradient)" stroke-width="2" fill="none"/>
              <circle cx="22" cy="28" r="4" fill="url(#welcome-gradient)"/>
              <circle cx="42" cy="28" r="4" fill="url(#welcome-gradient)"/>
              <path d="M16 56v4M24 56v6M32 56v4M40 56v6M48 56v4" stroke="url(#welcome-gradient)" stroke-width="3" stroke-linecap="round"/>
              <defs>
                <linearGradient id="welcome-gradient" x1="0%" y1="0%" x2="100%" y2="100%">
                  <stop offset="0%" stop-color="#a855f7"/>
                  <stop offset="100%" stop-color="#6366f1"/>
                </linearGradient>
              </defs>
            </svg>
          </div>
        </div>
        <h1>Welcome to GHOST</h1>
        <p>Select a session from the sidebar or create a new connection</p>
        <div class="welcome-actions">
          <button class="btn btn-primary" onclick={openNewSessionModal}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M12 5v14M5 12h14" stroke-linecap="round"/>
            </svg>
            New Session
          </button>
          <button class="btn btn-secondary" onclick={() => { connectError = null; showQuickConnect = true; }}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M13 10V3L4 14h7v7l9-11h-7z" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            Quick Connect
          </button>
        </div>
      </div>
    {/if}
  </main>

  <!-- Quick Connect Modal -->
  {#if showQuickConnect}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showQuickConnect = false; connectError = null; } }} onkeydown={(e) => e.key === 'Escape' && (showQuickConnect = false, connectError = null)}>
      <div class="modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>Quick Connect</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => { showQuickConnect = false; connectError = null; }}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          {#if connectError && showQuickConnect}
            <div class="connect-error">
              <span>Connection failed: {connectError}</span>
              <button onclick={() => connectError = null}>x</button>
            </div>
          {/if}
          <div class="form-row">
            <div class="form-group flex-grow">
              <label for="host">Host</label>
              <input type="text" id="host" placeholder="hostname or IP" bind:value={quickConnect.host} />
            </div>
            <div class="form-group port-field">
              <label for="port">Port</label>
              <input type="number" id="port" bind:value={quickConnect.port} />
            </div>
          </div>
          <div class="form-group">
            <label for="username">Username</label>
            <input type="text" id="username" placeholder="root" bind:value={quickConnect.username} />
          </div>
          <div class="form-group">
            <label for="auth-type-quick">Authentication</label>
            <div class="auth-toggle" id="auth-type-quick" role="radiogroup">
              <button
                class="auth-option"
                class:active={quickConnect.authType === 'password'}
                onclick={() => quickConnect.authType = 'password'}
              >
                Password
              </button>
              <button
                class="auth-option"
                class:active={quickConnect.authType === 'key'}
                onclick={() => quickConnect.authType = 'key'}
              >
                SSH Key
              </button>
            </div>
            {#if quickConnect.authType === 'password'}
              <div class="form-group">
                <label for="quick-password">Password</label>
                <input type="password" id="quick-password" placeholder="Enter password" bind:value={quickConnect.password} />
              </div>
            {:else}
              <div class="form-group">
                <label for="quick-key-path">Private Key Path</label>
                <input type="text" id="quick-key-path" placeholder="~/.ssh/id_rsa" bind:value={quickConnect.privateKeyPath} />
              </div>
            {/if}
          </div>
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => { showQuickConnect = false; connectError = null; }}>Cancel</button>
          <button class="btn btn-primary" onclick={handleQuickConnect} disabled={isConnecting || !quickConnect.host || !quickConnect.username || (quickConnect.authType === 'password' && !quickConnect.password) || (quickConnect.authType === 'key' && !quickConnect.privateKeyPath)}>
            {#if isConnecting}
              Connecting...
            {:else}
              Connect
            {/if}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Edit Session Modal -->
  {#if showEditModal && editingSession}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showEditModal = false; } }} onkeydown={(e) => e.key === 'Escape' && (showEditModal = false)}>
      <div class="modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>Edit Session</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => showEditModal = false}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          <div class="form-group">
            <label for="edit-name">Name</label>
            <input type="text" id="edit-name" placeholder="Session name" bind:value={editForm.name} />
          </div>
          <div class="form-row">
            <div class="form-group flex-grow">
              <label for="edit-host">Host</label>
              <input type="text" id="edit-host" placeholder="hostname or IP" bind:value={editForm.host} />
            </div>
            <div class="form-group port-field">
              <label for="edit-port">Port</label>
              <input type="number" id="edit-port" bind:value={editForm.port} />
            </div>
          </div>
          <div class="form-group">
            <label for="edit-username">Username</label>
            <input type="text" id="edit-username" placeholder="root" bind:value={editForm.username} />
          </div>
          <div class="form-group">
            <label for="auth-type-edit">Authentication</label>
            <div class="auth-toggle" id="auth-type-edit" role="radiogroup">
              <button
                class="auth-option"
                class:active={editForm.authType === 'password'}
                onclick={() => editForm.authType = 'password'}
              >
                Password
              </button>
              <button
                class="auth-option"
                class:active={editForm.authType === 'key'}
                onclick={() => editForm.authType = 'key'}
              >
                SSH Key
              </button>
            </div>
            {#if editForm.authType === 'password'}
              <div class="form-group">
                <label for="edit-password">Password</label>
                <input type="password" id="edit-password" placeholder="Leave blank to keep existing" bind:value={editForm.password} />
              </div>
            {:else}
              <div class="form-group">
                <label for="edit-key-path">Private Key Path</label>
                <input type="text" id="edit-key-path" placeholder="~/.ssh/id_rsa" bind:value={editForm.privateKeyPath} />
              </div>
            {/if}
          </div>
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => showEditModal = false}>Cancel</button>
          <button class="btn btn-primary" onclick={handleEditSave}>Save Changes</button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Delete Confirmation Modal -->
  {#if showDeleteConfirm && sessionToDelete}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showDeleteConfirm = false; } }} onkeydown={(e) => e.key === 'Escape' && (showDeleteConfirm = false)}>
      <div class="modal modal-sm" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>Delete Session</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => showDeleteConfirm = false}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          <div class="delete-warning">
            <div class="warning-icon">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M12 9v4M12 17h.01"/>
                <path d="M10.29 3.86L1.82 18a2 2 0 001.71 3h16.94a2 2 0 001.71-3L13.71 3.86a2 2 0 00-3.42 0z"/>
              </svg>
            </div>
            <p>Are you sure you want to delete <strong>{sessionToDelete.name}</strong>?</p>
            <span class="warning-subtext">This action cannot be undone.</span>
          </div>
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => showDeleteConfirm = false}>Cancel</button>
          <button class="btn btn-danger" onclick={handleDelete}>Delete</button>
        </div>
      </div>
    </div>
  {/if}

  <!-- New Session Modal -->
  {#if showNewSession}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showNewSession = false; } }} onkeydown={(e) => e.key === 'Escape' && (showNewSession = false)}>
      <div class="modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>New Session</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => showNewSession = false}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          <div class="form-group">
            <label for="new-name">Session Name</label>
            <input type="text" id="new-name" placeholder="My Server" bind:value={newSession.name} />
          </div>
          <div class="form-row">
            <div class="form-group flex-grow">
              <label for="new-host">Host</label>
              <input type="text" id="new-host" placeholder="hostname or IP" bind:value={newSession.host} />
            </div>
            <div class="form-group port-field">
              <label for="new-port">Port</label>
              <input type="number" id="new-port" bind:value={newSession.port} />
            </div>
          </div>
          <div class="form-group">
            <label for="new-username">Username</label>
            <input type="text" id="new-username" placeholder="root" bind:value={newSession.username} />
          </div>
          <div class="form-group">
            <label for="auth-type-new">Authentication</label>
            <div class="auth-toggle" id="auth-type-new" role="radiogroup">
              <button
                class="auth-option"
                class:active={newSession.authType === 'password'}
                onclick={() => newSession.authType = 'password'}
              >
                Password
              </button>
              <button
                class="auth-option"
                class:active={newSession.authType === 'key'}
                onclick={() => newSession.authType = 'key'}
              >
                SSH Key
              </button>
            </div>
            {#if newSession.authType === 'password'}
              <div class="form-group">
                <label for="new-password">Password</label>
                <input type="password" id="new-password" placeholder="Enter password" bind:value={newSession.password} />
              </div>
            {:else}
              <div class="form-group">
                <label for="new-key-path">Private Key Path</label>
                <input type="text" id="new-key-path" placeholder="~/.ssh/id_rsa" bind:value={newSession.privateKeyPath} />
              </div>
            {/if}
          </div>
          <div class="form-group">
            <label for="new-group-select">Group</label>
            {#if dbGroups.length === 0}
              <div class="no-groups-hint">
                <p>No groups yet. Create one to organize your sessions.</p>
                <button class="btn btn-secondary btn-sm" onclick={() => showNewGroup = true}>
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="btn-icon-sm">
                    <path d="M12 5v14M5 12h14" stroke-linecap="round"/>
                  </svg>
                  Create Group
                </button>
              </div>
            {:else}
              <div class="group-selector">
                <select id="new-group-select" bind:value={newSession.groupId}>
                  {#each dbGroups as group (group.id)}
                    <option value={group.id}>{group.name}</option>
                  {/each}
                </select>
                <button class="add-group-btn" title="Create new group" onclick={() => showNewGroup = true}>
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M12 5v14M5 12h14" stroke-linecap="round"/>
                  </svg>
                </button>
              </div>
            {/if}
          </div>
          <div class="form-group">
            <label for="color-picker-new">Color</label>
            <div class="color-picker" id="color-picker-new" role="radiogroup">
              {#each sessionColors as color}
                <button
                  class="color-option"
                  class:selected={newSession.color === color}
                  style="background: {color}"
                  aria-label="Select color {color}"
                  onclick={() => newSession.color = color}
                ></button>
              {/each}
            </div>
          </div>
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => showNewSession = false}>Cancel</button>
          <button
            class="btn btn-primary"
            onclick={handleCreateSession}
            disabled={!newSession.name || !newSession.host || !newSession.username || !newSession.groupId || (newSession.authType === 'password' && !newSession.password) || (newSession.authType === 'key' && !newSession.privateKeyPath)}
          >
            Create Session
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- New Group Modal -->
  {#if showNewGroup}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showNewGroup = false; } }} onkeydown={(e) => e.key === 'Escape' && (showNewGroup = false)}>
      <div class="modal modal-sm" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>New Group</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => showNewGroup = false}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          <div class="form-group">
            <label for="group-name">Group Name</label>
            <input
              type="text"
              id="group-name"
              placeholder="Production, Development, etc."
              bind:value={newGroupName}
              onkeydown={(e) => e.key === 'Enter' && handleCreateGroup()}
            />
          </div>
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => showNewGroup = false}>Cancel</button>
          <button
            class="btn btn-primary"
            onclick={handleCreateGroup}
            disabled={!newGroupName.trim()}
          >
            Create Group
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Panorama Sync Modal -->
  {#if showSyncModal}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showSyncModal = false; syncResult = null; } }} onkeydown={(e) => e.key === 'Escape' && (showSyncModal = false, syncResult = null)}>
      <div class="modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>Sync from Panorama</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => { showSyncModal = false; syncResult = null; }}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          <div class="sync-info">
            <div class="sync-icon">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                <rect x="2" y="3" width="20" height="14" rx="2"/>
                <path d="M8 21h8M12 17v4"/>
                <circle cx="12" cy="10" r="3"/>
              </svg>
            </div>
            <p>Sync managed firewalls from <strong>{panoramaSyncStatus?.panorama_host}</strong> into the Palo Alto group.</p>
          </div>

          {#if syncResult}
            <div class="sync-result">
              <div class="result-item success">
                <span class="result-count">{syncResult.synced}</span>
                <span class="result-label">New firewalls added</span>
              </div>
              <div class="result-item info">
                <span class="result-count">{syncResult.updated}</span>
                <span class="result-label">Firewalls updated</span>
              </div>
              <div class="result-item warning">
                <span class="result-count">{syncResult.skipped}</span>
                <span class="result-label">Skipped (no IP)</span>
              </div>
            </div>
          {:else}
            <div class="form-group">
              <label for="sync-username">Default Username for New Connections</label>
              <input type="text" id="sync-username" placeholder="admin" bind:value={syncUsername} />
              <span class="form-hint">Used for newly discovered firewalls</span>
            </div>
          {/if}

          {#if connectError && showSyncModal}
            <div class="connect-error">
              <span>{connectError}</span>
              <button onclick={() => connectError = null}>x</button>
            </div>
          {/if}
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => { showSyncModal = false; syncResult = null; connectError = null; }}>
            {syncResult ? 'Close' : 'Cancel'}
          </button>
          {#if !syncResult}
            <button class="btn btn-primary" onclick={syncFromPanorama} disabled={isSyncingPanorama}>
              {#if isSyncingPanorama}
                <svg class="spinner" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <circle cx="12" cy="12" r="10" stroke-opacity="0.25"/>
                  <path d="M12 2a10 10 0 0 1 10 10" stroke-linecap="round"/>
                </svg>
                Syncing...
              {:else}
                Sync Firewalls
              {/if}
            </button>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Credential Prompt Modal -->
  {#if showCredentialPrompt && credentialSession}
    <div class="modal-overlay" role="button" tabindex="0" onclick={(e) => { if (e.target === e.currentTarget) { showCredentialPrompt = false; credentialSession = null; connectError = null; } }} onkeydown={(e) => e.key === 'Escape' && (showCredentialPrompt = false, credentialSession = null, connectError = null)}>
      <div class="modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>Enter Credentials</h2>
          <button class="modal-close" aria-label="Close modal" onclick={() => { showCredentialPrompt = false; credentialSession = null; connectError = null; }}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
        <div class="modal-body">
          <div class="credential-info">
            <div class="credential-target">
              <span class="target-indicator" style="background: {credentialSession.colorTag || '#a855f7'}"></span>
              <div class="target-details">
                <span class="target-name">{credentialSession.name}</span>
                <span class="target-host">{credentialSession.host}:{credentialSession.port}</span>
              </div>
            </div>
            <p class="credential-hint">Enter credentials to connect. These will not be saved.</p>
          </div>

          {#if connectError && showCredentialPrompt}
            <div class="connect-error">
              <span>{connectError}</span>
              <button onclick={() => connectError = null}>x</button>
            </div>
          {/if}

          <div class="form-group">
            <label for="cred-username">Username</label>
            <input type="text" id="cred-username" placeholder="Enter username" bind:value={credentialForm.username} />
          </div>

          {#if credentialSession.authType === 'password'}
            <div class="form-group">
              <label for="cred-password">Password</label>
              <input
                type="password"
                id="cred-password"
                placeholder="Enter password"
                bind:value={credentialForm.password}
                onkeydown={(e) => e.key === 'Enter' && handleCredentialConnect()}
              />
            </div>
          {:else if credentialSession.authType === 'key'}
            <div class="form-group">
              <label for="cred-keypath">Private Key Path</label>
              <input type="text" id="cred-keypath" placeholder="~/.ssh/id_rsa" bind:value={credentialForm.privateKeyPath} />
            </div>
            <div class="form-group">
              <label for="cred-passphrase">Passphrase (optional)</label>
              <input
                type="password"
                id="cred-passphrase"
                placeholder="Key passphrase"
                bind:value={credentialForm.passphrase}
                onkeydown={(e) => e.key === 'Enter' && handleCredentialConnect()}
              />
            </div>
          {/if}
        </div>
        <div class="modal-footer">
          <button class="btn btn-secondary" onclick={() => { showCredentialPrompt = false; credentialSession = null; connectError = null; }}>Cancel</button>
          <button
            class="btn btn-primary"
            onclick={handleCredentialConnect}
            disabled={isConnecting || !credentialForm.username || (credentialSession.authType === 'password' && !credentialForm.password) || (credentialSession.authType === 'key' && !credentialForm.privateKeyPath)}
          >
            {#if isConnecting}
              Connecting...
            {:else}
              Connect
            {/if}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
{/if}

<style>
  /* Loading and Error States */
  .ghost-loading, .ghost-error {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    width: 100%;
    gap: 1rem;
    color: #9ca3af;
  }

  .loading-spinner {
    width: 40px;
    height: 40px;
    border: 3px solid rgba(168, 85, 247, 0.2);
    border-top-color: #a855f7;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  .ghost-error {
    color: #ef4444;
  }

  .ghost-error button {
    padding: 0.5rem 1rem;
    background: rgba(168, 85, 247, 0.2);
    border: 1px solid rgba(168, 85, 247, 0.3);
    border-radius: 6px;
    color: #c4b5fd;
    cursor: pointer;
  }

  .ghost-app {
    display: flex;
    height: 100%;
    width: 100%;
  }

  /* Sidebar */
  .sidebar {
    width: 300px;
    min-width: 300px;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: rgba(12, 12, 18, 0.95);
    border-right: 1px solid rgba(255, 255, 255, 0.06);
  }

  .logo {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 1.25rem 1rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
  }

  .logo-icon {
    width: 36px;
    height: 36px;
    flex-shrink: 0;
  }

  .logo-icon svg {
    width: 100%;
    height: 100%;
  }

  .logo-text {
    display: flex;
    flex-direction: column;
  }

  .logo-name {
    font-size: 1.1rem;
    font-weight: 700;
    letter-spacing: 0.15em;
    background: linear-gradient(135deg, #a855f7, #6366f1);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .logo-tagline {
    font-size: 0.65rem;
    color: #6b7280;
  }

  .search-box {
    position: relative;
    margin: 1rem;
  }

  .search-icon {
    position: absolute;
    left: 0.75rem;
    top: 50%;
    transform: translateY(-50%);
    width: 16px;
    height: 16px;
    color: #4b5563;
  }

  .search-box input {
    width: 100%;
    padding: 0.625rem 1rem 0.625rem 2.25rem;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 8px;
    color: #e4e4eb;
    font-size: 0.85rem;
  }

  .search-box input::placeholder {
    color: #4b5563;
  }

  .search-box input:focus {
    outline: none;
    border-color: rgba(168, 85, 247, 0.4);
  }

  .quick-actions {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0 1rem;
    margin-bottom: 1rem;
  }

  .action-btn {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    padding: 0.625rem;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 8px;
    color: #9ca3af;
    font-size: 0.8rem;
    cursor: pointer;
  }

  .action-btn:hover {
    background: rgba(255, 255, 255, 0.06);
    color: #e4e4eb;
  }

  .action-btn.primary {
    background: linear-gradient(135deg, rgba(168, 85, 247, 0.2), rgba(99, 102, 241, 0.2));
    border-color: rgba(168, 85, 247, 0.3);
    color: #c4b5fd;
  }

  .action-btn.primary:hover {
    background: linear-gradient(135deg, rgba(168, 85, 247, 0.3), rgba(99, 102, 241, 0.3));
  }

  .action-btn svg {
    width: 16px;
    height: 16px;
  }

  .sidebar-tabs {
    display: flex;
    gap: 0.25rem;
    padding: 0 1rem;
    margin-bottom: 0.75rem;
  }

  .tab {
    flex: 1;
    padding: 0.5rem;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #6b7280;
    font-size: 0.75rem;
    cursor: pointer;
  }

  .tab:hover {
    color: #9ca3af;
    background: rgba(255, 255, 255, 0.03);
  }

  .tab.active {
    color: #c4b5fd;
    background: rgba(168, 85, 247, 0.1);
  }

  .session-list {
    flex: 1;
    overflow-y: auto;
    padding: 0 0.5rem;
  }

  .session-group {
    margin-bottom: 0.25rem;
  }

  .group-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    padding: 0.5rem;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #9ca3af;
    font-size: 0.8rem;
    cursor: pointer;
  }

  .group-header:hover {
    background: rgba(255, 255, 255, 0.03);
    color: #e4e4eb;
  }

  .chevron {
    width: 14px;
    height: 14px;
    transition: transform 0.2s ease;
  }

  .chevron.expanded {
    transform: rotate(90deg);
  }

  .group-name {
    flex: 1;
    text-align: left;
  }

  .group-count {
    font-size: 0.7rem;
    color: #4b5563;
    padding: 0.125rem 0.375rem;
    background: rgba(255, 255, 255, 0.05);
    border-radius: 4px;
  }

  .group-sessions {
    padding-left: 0.5rem;
  }

  .session-item {
    display: flex;
    align-items: center;
    gap: 0.625rem;
    width: 100%;
    padding: 0.5rem 0.625rem;
    background: transparent;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
    position: relative;
  }

  .session-item:hover {
    background: rgba(255, 255, 255, 0.04);
  }

  .session-item.selected {
    background: rgba(168, 85, 247, 0.1);
  }

  .session-actions {
    display: none;
    align-items: center;
    gap: 2px;
    margin-left: auto;
  }

  .session-item:hover .session-actions {
    display: flex;
  }

  .session-action-btn {
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(255, 255, 255, 0.05);
    border: none;
    border-radius: 4px;
    color: #6b7280;
    cursor: pointer;
    padding: 0;
  }

  .session-action-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #e4e4eb;
  }

  .session-action-btn.danger:hover {
    background: rgba(239, 68, 68, 0.2);
    color: #ef4444;
  }

  .session-action-btn svg {
    width: 12px;
    height: 12px;
  }

  .session-indicator {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .session-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }

  .session-name {
    font-size: 0.85rem;
    color: #e4e4eb;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .session-host {
    font-size: 0.7rem;
    color: #6b7280;
    font-family: monospace;
  }

  .session-time {
    font-size: 0.7rem;
    color: #4b5563;
  }

  .empty-state {
    padding: 2rem 1rem;
    text-align: center;
    color: #4b5563;
  }

  .empty-state p {
    font-size: 0.85rem;
    color: #6b7280;
    margin: 0 0 0.25rem 0;
  }

  .empty-state span {
    font-size: 0.75rem;
  }

  .sidebar-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    border-top: 1px solid rgba(255, 255, 255, 0.04);
  }

  .stats {
    font-size: 0.7rem;
    color: #4b5563;
  }

  .separator {
    margin: 0 0.375rem;
  }

  .sync-btn {
    width: 32px;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, rgba(239, 68, 68, 0.15), rgba(249, 115, 22, 0.15));
    border: 1px solid rgba(239, 68, 68, 0.3);
    border-radius: 8px;
    color: #f87171;
    cursor: pointer;
  }

  .sync-btn:hover:not(:disabled) {
    background: linear-gradient(135deg, rgba(239, 68, 68, 0.25), rgba(249, 115, 22, 0.25));
    color: #fca5a5;
  }

  .sync-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .sync-btn svg {
    width: 16px;
    height: 16px;
  }

  .sync-btn svg.spinning {
    animation: spin 1s linear infinite;
  }

  /* Sync Modal */
  .sync-info {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 1rem 0;
    gap: 1rem;
  }

  .sync-icon {
    width: 56px;
    height: 56px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, rgba(239, 68, 68, 0.15), rgba(249, 115, 22, 0.15));
    border-radius: 12px;
    color: #f87171;
  }

  .sync-icon svg {
    width: 28px;
    height: 28px;
  }

  .sync-info p {
    font-size: 0.9rem;
    color: #9ca3af;
    margin: 0;
  }

  .sync-info strong {
    color: #f87171;
  }

  .sync-result {
    display: flex;
    gap: 1rem;
    padding: 1rem;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 10px;
  }

  .result-item {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.25rem;
    padding: 0.75rem;
    border-radius: 8px;
  }

  .result-item.success {
    background: rgba(16, 185, 129, 0.1);
    border: 1px solid rgba(16, 185, 129, 0.2);
  }

  .result-item.success .result-count {
    color: #10b981;
  }

  .result-item.info {
    background: rgba(59, 130, 246, 0.1);
    border: 1px solid rgba(59, 130, 246, 0.2);
  }

  .result-item.info .result-count {
    color: #3b82f6;
  }

  .result-item.warning {
    background: rgba(245, 158, 11, 0.1);
    border: 1px solid rgba(245, 158, 11, 0.2);
  }

  .result-item.warning .result-count {
    color: #f59e0b;
  }

  .result-count {
    font-size: 1.5rem;
    font-weight: 700;
  }

  .result-label {
    font-size: 0.7rem;
    color: #6b7280;
    text-align: center;
  }

  .form-hint {
    font-size: 0.7rem;
    color: #4b5563;
    margin-top: 0.25rem;
  }

  /* Main Content */
  .main-content {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2rem;
    overflow-y: auto;
  }

  /* Welcome State */
  .welcome-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    max-width: 480px;
  }

  .welcome-graphic {
    margin-bottom: 2rem;
  }

  .ghost-icon svg {
    width: 120px;
    height: 120px;
  }

  .welcome-state h1 {
    font-size: 2rem;
    font-weight: 600;
    color: #f4f4f5;
    margin: 0 0 0.75rem 0;
  }

  .welcome-state p {
    font-size: 1rem;
    color: #6b7280;
    margin: 0 0 2rem 0;
  }

  .welcome-actions {
    display: flex;
    gap: 1rem;
  }

  .btn {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 1.25rem;
    font-size: 0.9rem;
    font-weight: 500;
    border-radius: 10px;
    cursor: pointer;
    border: none;
  }

  .btn svg {
    width: 18px;
    height: 18px;
  }

  .btn-primary {
    background: linear-gradient(135deg, #a855f7, #6366f1);
    color: white;
  }

  .btn-primary:hover {
    opacity: 0.9;
  }

  .btn-secondary {
    background: rgba(255, 255, 255, 0.05);
    color: #e4e4eb;
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .btn-secondary:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  /* Session Details */
  .session-details {
    width: 100%;
    max-width: 600px;
  }

  .details-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 2rem;
  }

  .details-title {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .details-title .indicator {
    width: 12px;
    height: 12px;
    border-radius: 50%;
  }

  .details-title h2 {
    font-size: 1.5rem;
    font-weight: 600;
    color: #f4f4f5;
    margin: 0;
  }

  .details-actions {
    display: flex;
    gap: 0.5rem;
  }

  .btn-icon {
    width: 36px;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 8px;
    color: #6b7280;
    cursor: pointer;
  }

  .btn-icon:hover {
    background: rgba(255, 255, 255, 0.06);
    color: #e4e4eb;
  }

  .btn-icon.danger:hover {
    background: rgba(239, 68, 68, 0.15);
    color: #ef4444;
  }

  .btn-icon svg {
    width: 16px;
    height: 16px;
  }

  .details-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1rem;
    margin-bottom: 1.5rem;
  }

  .detail-card {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    padding: 1rem;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid rgba(255, 255, 255, 0.04);
    border-radius: 10px;
  }

  .detail-label {
    font-size: 0.7rem;
    color: #6b7280;
    text-transform: uppercase;
  }

  .detail-value {
    font-size: 0.95rem;
    color: #e4e4eb;
    font-family: monospace;
  }

  .connect-btn {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.625rem;
    padding: 1rem;
    background: linear-gradient(135deg, #a855f7, #6366f1);
    border: none;
    border-radius: 12px;
    color: white;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    margin-bottom: 2rem;
  }

  .connect-btn:hover:not(:disabled) {
    opacity: 0.9;
  }

  .connect-btn:disabled {
    opacity: 0.7;
    cursor: not-allowed;
  }

  .connect-btn.connecting {
    background: linear-gradient(135deg, #6b7280, #4b5563);
  }

  .connect-btn svg {
    width: 20px;
    height: 20px;
  }

  .connect-btn .spinner {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  .connect-error {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    margin-bottom: 1rem;
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid rgba(239, 68, 68, 0.3);
    border-radius: 8px;
    color: #fca5a5;
    font-size: 0.85rem;
  }

  .connect-error button {
    background: none;
    border: none;
    color: #fca5a5;
    font-size: 1.25rem;
    cursor: pointer;
    padding: 0;
    line-height: 1;
  }

  .connect-error button:hover {
    color: white;
  }

  .terminal-preview {
    background: rgba(10, 10, 15, 0.8);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 12px;
    overflow: hidden;
  }

  .terminal-header {
    display: flex;
    align-items: center;
    padding: 0.75rem 1rem;
    background: rgba(0, 0, 0, 0.3);
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
  }

  .terminal-dots {
    display: flex;
    gap: 6px;
  }

  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }

  .dot.red { background: #ef4444; }
  .dot.yellow { background: #f59e0b; }
  .dot.green { background: #10b981; }

  .terminal-title {
    flex: 1;
    text-align: center;
    font-size: 0.75rem;
    color: #6b7280;
    font-family: monospace;
  }

  .terminal-body {
    padding: 1rem;
    font-family: monospace;
    font-size: 0.8rem;
    line-height: 1.7;
  }

  .terminal-line {
    display: flex;
    gap: 0.5rem;
  }

  .terminal-line.output {
    padding-left: 1rem;
    color: #9ca3af;
  }

  .prompt {
    color: #a855f7;
  }

  .command {
    color: #e4e4eb;
  }

  .cursor {
    color: #a855f7;
    animation: blink 1s step-end infinite;
  }

  @keyframes blink {
    50% { opacity: 0; }
  }

  /* Modal */
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal {
    width: 100%;
    max-width: 440px;
    background: rgba(18, 18, 24, 0.98);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 16px;
    overflow: hidden;
  }

  .modal-sm {
    max-width: 380px;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.25rem 1.5rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .modal-header h2 {
    font-size: 1.1rem;
    font-weight: 600;
    color: #f4f4f5;
    margin: 0;
  }

  .modal-close {
    width: 32px;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #6b7280;
    cursor: pointer;
  }

  .modal-close:hover {
    background: rgba(255, 255, 255, 0.05);
    color: #e4e4eb;
  }

  .modal-close svg {
    width: 18px;
    height: 18px;
  }

  .modal-body {
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .form-row {
    display: flex;
    gap: 1rem;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .flex-grow {
    flex: 1;
  }

  .port-field {
    width: 100px;
  }

  .form-group label {
    font-size: 0.75rem;
    color: #9ca3af;
    font-weight: 500;
  }

  .form-group input, .form-group select {
    padding: 0.75rem 1rem;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px;
    color: #e4e4eb;
    font-size: 0.9rem;
  }

  .form-group input::placeholder {
    color: #4b5563;
  }

  .form-group input:focus, .form-group select:focus {
    outline: none;
    border-color: rgba(168, 85, 247, 0.5);
  }

  .auth-toggle {
    display: flex;
    gap: 0.5rem;
  }

  .auth-option {
    flex: 1;
    padding: 0.75rem;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 8px;
    color: #6b7280;
    font-size: 0.85rem;
    cursor: pointer;
  }

  .auth-option:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .auth-option.active {
    background: rgba(168, 85, 247, 0.15);
    border-color: rgba(168, 85, 247, 0.3);
    color: #c4b5fd;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 0.75rem;
    padding: 1rem 1.5rem;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    background: rgba(0, 0, 0, 0.2);
  }

  /* Group selector */
  .group-selector {
    display: flex;
    gap: 0.5rem;
  }

  .group-selector select {
    flex: 1;
    cursor: pointer;
  }

  .add-group-btn {
    width: 42px;
    height: 42px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px;
    color: #6b7280;
    cursor: pointer;
    flex-shrink: 0;
  }

  .add-group-btn:hover {
    background: rgba(168, 85, 247, 0.15);
    border-color: rgba(168, 85, 247, 0.3);
    color: #c4b5fd;
  }

  .add-group-btn svg {
    width: 16px;
    height: 16px;
  }

  /* No groups hint */
  .no-groups-hint {
    padding: 1rem;
    background: rgba(0, 0, 0, 0.2);
    border: 1px dashed rgba(255, 255, 255, 0.1);
    border-radius: 8px;
    text-align: center;
  }

  .no-groups-hint p {
    font-size: 0.85rem;
    color: #6b7280;
    margin: 0 0 0.75rem 0;
  }

  .btn-sm {
    padding: 0.5rem 0.75rem;
    font-size: 0.8rem;
  }

  .btn-icon-sm {
    width: 14px;
    height: 14px;
  }

  /* Color picker */
  .color-picker {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .color-option {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .color-option:hover {
    transform: scale(1.1);
  }

  .color-option.selected {
    border-color: white;
    box-shadow: 0 0 0 2px rgba(0, 0, 0, 0.3);
  }

  /* Disabled button */
  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* Delete Warning */
  .delete-warning {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 1rem 0;
  }

  .warning-icon {
    width: 48px;
    height: 48px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(239, 68, 68, 0.1);
    border-radius: 50%;
    margin-bottom: 1rem;
    color: #ef4444;
  }

  .warning-icon svg {
    width: 24px;
    height: 24px;
  }

  .delete-warning p {
    font-size: 0.95rem;
    color: #e4e4eb;
    margin: 0 0 0.5rem 0;
  }

  .delete-warning strong {
    color: #f4f4f5;
  }

  .warning-subtext {
    font-size: 0.8rem;
    color: #6b7280;
  }

  /* Danger Button */
  .btn-danger {
    background: linear-gradient(135deg, #ef4444, #dc2626);
    color: white;
  }

  .btn-danger:hover {
    background: linear-gradient(135deg, #dc2626, #b91c1c);
  }

  /* Scrollbar */
  .session-list::-webkit-scrollbar {
    width: 6px;
  }

  .session-list::-webkit-scrollbar-track {
    background: transparent;
  }

  .session-list::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.1);
    border-radius: 3px;
  }

  /* Credential Modal */
  .credential-info {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    padding: 1rem;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 10px;
    margin-bottom: 1rem;
  }

  .credential-target {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .target-indicator {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .target-details {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }

  .target-name {
    font-size: 1rem;
    font-weight: 600;
    color: #f4f4f5;
  }

  .target-host {
    font-size: 0.8rem;
    color: #6b7280;
    font-family: monospace;
  }

  .credential-hint {
    font-size: 0.8rem;
    color: #9ca3af;
    margin: 0;
  }
</style>
