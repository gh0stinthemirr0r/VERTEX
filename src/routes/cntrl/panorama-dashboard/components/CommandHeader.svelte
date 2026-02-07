<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  COMMAND HEADER v5.0 - Dashboard Navigation Header
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Enterprise navigation header with brand, tabs, status, and controls.
  
  FEATURES:
  • Brand with animation
  • Tab navigation with badges
  • Fleet status indicator
  • Auto-refresh toggle
  • Export and settings controls
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, scale } from 'svelte/transition';
  import { quintOut, cubicOut } from 'svelte/easing';
  import { createEventDispatcher } from 'svelte';
  import { 
    Shield, LayoutDashboard, Server, BarChart3, Lock, GitCommit,
    RefreshCw, Download, Settings, Clock, CheckCircle, AlertTriangle,
    XCircle, Play, Pause
  } from 'lucide-svelte';

  const dispatch = createEventDispatcher();

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let selectedTab: 'overview' | 'inventory' | 'analytics' | 'security' | 'commits' = 'overview';
  export let deviceCount = 0;
  export let pendingChanges = false;
  export let overallStatus: 'healthy' | 'warning' | 'critical' = 'healthy';
  export let lastUpdated: Date | null = null;
  export let autoRefresh = true;
  export let isRefreshing = false;

  export let permissions = {
    canRefreshData: true,
    canExportData: true,
    canModifySettings: false,
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // TAB CONFIGURATION
  // ═══════════════════════════════════════════════════════════════════════════════

  interface TabConfig {
    id: 'overview' | 'inventory' | 'analytics' | 'security' | 'commits';
    label: string;
    icon: any;
    badge?: () => string | number | null;
    badgeType?: 'count' | 'warning';
  }

  const tabs: TabConfig[] = [
    { id: 'overview', label: 'Overview', icon: LayoutDashboard },
    { 
      id: 'inventory', 
      label: 'Inventory', 
      icon: Server,
      badge: () => deviceCount > 0 ? deviceCount : null,
      badgeType: 'count'
    },
    { id: 'analytics', label: 'Analytics', icon: BarChart3 },
    { id: 'security', label: 'Security', icon: Lock },
    { 
      id: 'commits', 
      label: 'Commits', 
      icon: GitCommit,
      badge: () => pendingChanges ? '!' : null,
      badgeType: 'warning'
    },
  ];

  // ═══════════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function getStatusConfig(status: string) {
    switch (status) {
      case 'healthy':
        return { icon: CheckCircle, color: '#10b981', label: 'All Systems Normal' };
      case 'warning':
        return { icon: AlertTriangle, color: '#f59e0b', label: 'Warnings Detected' };
      case 'critical':
        return { icon: XCircle, color: '#ef4444', label: 'Critical Issues' };
      default:
        return { icon: CheckCircle, color: '#64748b', label: 'Unknown' };
    }
  }

  function formatLastUpdated(date: Date | null): string {
    if (!date) return 'Never';
    const now = new Date();
    const diff = Math.floor((now.getTime() - date.getTime()) / 1000);
    
    if (diff < 10) return 'Just now';
    if (diff < 60) return `${diff}s ago`;
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }

  // ═══════════════════════════════════════════════════════════════════════════════
  // HANDLERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function selectTab(tabId: typeof selectedTab) {
    selectedTab = tabId;
    dispatch('tabChange', { tab: tabId });
  }

  function toggleAutoRefresh() {
    autoRefresh = !autoRefresh;
    dispatch('autoRefreshToggle', { enabled: autoRefresh });
  }

  function handleRefresh() {
    dispatch('refresh');
  }

  function handleExport() {
    dispatch('export');
  }

  function handleSettings() {
    dispatch('settings');
  }

  $: statusConfig = getStatusConfig(overallStatus);
</script>

<header class="command-header" in:fly={{ y: -20, duration: 400, easing: quintOut }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- BRAND -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="brand">
    <div class="brand-icon">
      <Shield class="w-6 h-6" />
      <div class="brand-pulse"></div>
    </div>
    <div class="brand-text">
      <h1>Panorama</h1>
      <span>Command Center</span>
    </div>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- NAVIGATION TABS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <nav class="nav-tabs">
    {#each tabs as tab}
      {@const badge = tab.badge?.()}
      <button
        class="nav-tab"
        class:active={selectedTab === tab.id}
        on:click={() => selectTab(tab.id)}
      >
        <svelte:component this={tab.icon} class="w-4 h-4" />
        <span>{tab.label}</span>
        {#if badge !== null && badge !== undefined}
          <span 
            class="tab-badge" 
            class:warning={tab.badgeType === 'warning'}
          >
            {badge}
          </span>
        {/if}
      </button>
    {/each}
  </nav>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- STATUS & CONTROLS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="header-right">
    <!-- Status Indicator -->
    <div class="status-cluster">
      <div class="status-indicator" style="--status-color: {statusConfig.color}">
        <svelte:component this={statusConfig.icon} class="w-4 h-4" />
        <span class="status-label">{statusConfig.label}</span>
      </div>
      <div class="last-updated">
        <Clock class="w-3 h-3" />
        <span>{formatLastUpdated(lastUpdated)}</span>
      </div>
    </div>

    <!-- Controls -->
    <div class="controls">
      <!-- Auto-refresh Toggle -->
      <button 
        class="control-btn auto-refresh" 
        class:active={autoRefresh}
        on:click={toggleAutoRefresh}
        title={autoRefresh ? 'Disable auto-refresh' : 'Enable auto-refresh'}
      >
        {#if autoRefresh}
          <Pause class="w-4 h-4" />
        {:else}
          <Play class="w-4 h-4" />
        {/if}
        <span class="control-label">{autoRefresh ? 'Auto' : 'Manual'}</span>
      </button>

      <!-- Refresh Button -->
      {#if permissions.canRefreshData}
        <button 
          class="control-btn refresh"
          class:spinning={isRefreshing}
          on:click={handleRefresh}
          disabled={isRefreshing}
          title="Refresh data"
        >
          <RefreshCw class="w-4 h-4" />
        </button>
      {/if}

      <!-- Export Button -->
      {#if permissions.canExportData}
        <button 
          class="control-btn export"
          on:click={handleExport}
          title="Export report"
        >
          <Download class="w-4 h-4" />
        </button>
      {/if}

      <!-- Settings Button -->
      {#if permissions.canModifySettings}
        <button 
          class="control-btn settings"
          on:click={handleSettings}
          title="Settings"
        >
          <Settings class="w-4 h-4" />
        </button>
      {/if}
    </div>
  </div>
</header>

<style>
  .command-header {
    display: flex;
    align-items: center;
    gap: 2rem;
    padding: 1rem 1.5rem;
    background: rgba(15, 17, 23, 0.8);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
    margin-bottom: 1.5rem;
  }

  /* Brand */
  .brand {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    flex-shrink: 0;
  }

  .brand-icon {
    position: relative;
    width: 2.75rem;
    height: 2.75rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.2), rgba(139, 92, 246, 0.2));
    border: 1px solid rgba(6, 182, 212, 0.3);
    border-radius: 0.75rem;
    color: #06b6d4;
  }

  .brand-pulse {
    position: absolute;
    inset: -2px;
    border-radius: 0.875rem;
    border: 2px solid rgba(6, 182, 212, 0.4);
    animation: pulse-ring 2s ease-out infinite;
  }

  @keyframes pulse-ring {
    0% { transform: scale(1); opacity: 1; }
    100% { transform: scale(1.15); opacity: 0; }
  }

  .brand-text h1 {
    font-size: 1.125rem;
    font-weight: 700;
    color: #f1f5f9;
    margin: 0;
    line-height: 1.2;
  }

  .brand-text span {
    font-size: 0.625rem;
    font-weight: 500;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.1em;
  }

  /* Navigation */
  .nav-tabs {
    display: flex;
    gap: 0.25rem;
    flex: 1;
  }

  .nav-tab {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.625rem 1rem;
    font-size: 0.8125rem;
    font-weight: 500;
    color: #94a3b8;
    background: transparent;
    border: none;
    border-radius: 0.5rem;
    cursor: pointer;
    transition: all 0.2s ease;
    white-space: nowrap;
  }

  .nav-tab:hover {
    color: #f1f5f9;
    background: rgba(71, 85, 105, 0.3);
  }

  .nav-tab.active {
    color: #06b6d4;
    background: rgba(6, 182, 212, 0.1);
  }

  .tab-badge {
    padding: 0.125rem 0.375rem;
    font-size: 0.5625rem;
    font-weight: 700;
    color: #06b6d4;
    background: rgba(6, 182, 212, 0.2);
    border-radius: 9999px;
  }

  .tab-badge.warning {
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.2);
  }

  /* Right Section */
  .header-right {
    display: flex;
    align-items: center;
    gap: 1.5rem;
    flex-shrink: 0;
  }

  .status-cluster {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 0.25rem;
  }

  .status-indicator {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    color: var(--status-color);
  }

  .status-label {
    font-size: 0.75rem;
    font-weight: 600;
  }

  .last-updated {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.625rem;
    color: #64748b;
  }

  /* Controls */
  .controls {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .control-btn {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.5rem;
    background: rgba(71, 85, 105, 0.2);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 0.5rem;
    color: #94a3b8;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .control-btn:hover:not(:disabled) {
    background: rgba(71, 85, 105, 0.4);
    color: #f1f5f9;
  }

  .control-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .control-btn.auto-refresh {
    padding: 0.5rem 0.75rem;
  }

  .control-btn.auto-refresh.active {
    color: #10b981;
    background: rgba(16, 185, 129, 0.1);
    border-color: rgba(16, 185, 129, 0.3);
  }

  .control-label {
    font-size: 0.6875rem;
    font-weight: 500;
  }

  .control-btn.refresh.spinning :global(svg) {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  /* Responsive */
  @media (max-width: 1200px) {
    .command-header {
      flex-wrap: wrap;
      gap: 1rem;
    }

    .nav-tabs {
      order: 3;
      width: 100%;
      flex-wrap: wrap;
    }

    .header-right {
      margin-left: auto;
    }
  }

  @media (max-width: 768px) {
    .brand-text span {
      display: none;
    }

    .status-label {
      display: none;
    }

    .control-label {
      display: none;
    }

    .nav-tab span {
      display: none;
    }
  }
</style>

