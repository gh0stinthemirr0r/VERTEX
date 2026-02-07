<!--
  ═══════════════════════════════════════════════════════════════════════════════════════
  PANORAMA COMMAND CENTER v6.0 - Dual Management Plane Dashboard
  ═══════════════════════════════════════════════════════════════════════════════════════
  
  A stunning, symmetrical dashboard focused entirely on dual Palo Alto Panorama servers.
  
  DESIGN PHILOSOPHY:
  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  • Perfect visual symmetry between Primary and Secondary Panorama
  • Gorgeous glassmorphism UI with cyan/violet gradient theme
  • Panorama lifecycle, version analysis, and health metrics
  • Central HA synchronization status bridge
  • Clean, focused, enterprise-grade aesthetics
  
  @version 6.0.0
  @author CNTRL Platform
-->

<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import type { PageData } from './$types';
  import { fade, fly, scale } from 'svelte/transition';
  import { quintOut, cubicOut, backOut } from 'svelte/easing';
  import { tweened } from 'svelte/motion';
  import { apiClient } from '$lib/api/client';
  import { open } from '@tauri-apps/plugin-shell';
  import { confirm } from '@tauri-apps/plugin-dialog';
  
  // Check if running in Tauri environment
  function isTauri(): boolean {
    return typeof window !== 'undefined' && 
           typeof (window as any).__TAURI__ !== 'undefined' &&
           typeof (window as any).__TAURI_IPC__ === 'function';
  }
  import type { SystemInfo, SystemResources } from '$lib/types/core';
  import { activeConnection, connectionService, connections, pagenState } from '$lib/stores/connections';
  
  // Icons
  import {
    Cpu, HardDrive, Clock, Network, FolderTree, Server, Key,
    RefreshCw, Loader2, Activity, AlertCircle, CheckCircle, Shield,
    Layers, GitCommit, Globe, Wifi, WifiOff, Download, Settings,
    ExternalLink, Crown, Heart, ArrowLeftRight, Boxes, CircleDot,
    ServerCog, Zap, Database, Users, Monitor, Sparkles, TrendingUp,
    Calendar, Tag, Info, XCircle, ShieldCheck, Package, BarChart3,
    AlertTriangle
  } from 'lucide-svelte';

  // ═══════════════════════════════════════════════════════════════════════════════════
  // PROPS & CONFIGURATION
  // ═══════════════════════════════════════════════════════════════════════════════════

  export let data: PageData;

  $: config = {
    autoRefreshInterval: data?.config?.autoRefreshInterval || 30000,
    maxRetryAttempts: data?.config?.maxRetryAttempts || 3,
    apiTimeout: data?.config?.apiTimeout || 15000,
    enableRealtimeUpdates: data?.config?.enableRealtimeUpdates ?? true,
    enableHistoricalData: data?.config?.enableHistoricalData ?? true,
    historicalDays: data?.config?.historicalDays || 7,
    enablePerformanceMetrics: data?.config?.enablePerformanceMetrics ?? true,
    theme: data?.config?.theme || 'system',
    compactMode: data?.config?.compactMode ?? false,
    alertsEnabled: data?.config?.alertsEnabled ?? true,
    thresholds: {
      cpuWarning: data?.config?.thresholds?.cpuWarning || 70,
      cpuCritical: data?.config?.thresholds?.cpuCritical || 90,
      memoryWarning: data?.config?.thresholds?.memoryWarning || 75,
      memoryCritical: data?.config?.thresholds?.memoryCritical || 90,
      diskWarning: data?.config?.thresholds?.diskWarning || 80,
      diskCritical: data?.config?.thresholds?.diskCritical || 95,
      sessionWarning: data?.config?.thresholds?.sessionWarning || 70,
      sessionCritical: data?.config?.thresholds?.sessionCritical || 85,
      licenseWarning: data?.config?.thresholds?.licenseWarning || 80,
      licenseCritical: data?.config?.thresholds?.licenseCritical || 95,
    },
    recommendedPanOS: data?.config?.recommendedPanOS || '11.1.4-h7',
  };

  $: permissions = data?.permissions || {
    canViewDashboard: true,
    canRefreshData: true,
    canViewSecondary: true,
    canExportData: true,
  };

  // ═══════════════════════════════════════════════════════════════════════════════════
  // PRIMARY PANORAMA STATE
  // ═══════════════════════════════════════════════════════════════════════════════════
  
  let primarySystemInfo: SystemInfo | null = null;
  let primaryResources: SystemResources | null = null;
  let primaryDeviceGroups: string[] = [];
  let primaryTemplates: string[] = [];
  let primaryManagedDevices: any[] = [];
  let primaryLicenseUsed = 0;
  let primaryLicenseCapacity = 0;
  let primaryLastCommitTime: string | null = null;
  let primaryPendingChanges = false;
  let primaryLoading = false;

  // ═══════════════════════════════════════════════════════════════════════════════════
  // SECONDARY PANORAMA STATE
  // ═══════════════════════════════════════════════════════════════════════════════════
  
  let secondarySystemInfo: SystemInfo | null = null;
  let secondaryResources: SystemResources | null = null;
  let secondaryConnection: any = null;
  let secondaryDeviceGroups: string[] = [];
  let secondaryTemplates: string[] = [];
  let secondaryManagedDevices: any[] = [];
  let secondaryLicenseUsed = 0;
  let secondaryLicenseCapacity = 0;
  let secondaryLastCommitTime: string | null = null;
  let secondaryPendingChanges = false;
  let secondaryLoading = false;

  // ═══════════════════════════════════════════════════════════════════════════════════
  // UI STATE
  // ═══════════════════════════════════════════════════════════════════════════════════
  
  let loading = false;
  let isRefreshing = false;
  let error: string | null = null;
  let autoRefresh = true;
  let refreshInterval: ReturnType<typeof setInterval> | null = null;
  let lastUpdated: Date | null = null;

  // Animated values
  const primaryCpuTween = tweened(0, { duration: 800, easing: cubicOut });
  const primaryMemTween = tweened(0, { duration: 800, easing: cubicOut });
  const secondaryCpuTween = tweened(0, { duration: 800, easing: cubicOut });
  const secondaryMemTween = tweened(0, { duration: 800, easing: cubicOut });

  // ═══════════════════════════════════════════════════════════════════════════════════
  // COMPUTED VALUES
  // ═══════════════════════════════════════════════════════════════════════════════════

  // HA Status
  $: primaryHaState = primarySystemInfo?.ha_state;
  $: secondaryHaState = secondarySystemInfo?.ha_state;
  $: primaryHaStateLower = primaryHaState ? String(primaryHaState).toLowerCase() : '';
  $: secondaryHaStateLower = secondaryHaState ? String(secondaryHaState).toLowerCase() : '';
  $: hasPrimaryHaState = primaryHaState && primaryHaState.trim() !== '';
  $: hasSecondaryHaState = secondaryHaState && secondaryHaState.trim() !== '';
  $: haStatus = getHaStatus(
    primaryHaState,
    secondaryHaState,
    secondarySystemInfo
  );

  // Version analysis
  $: primaryVersionStatus = analyzeVersion(primarySystemInfo?.sw_version);
  $: secondaryVersionStatus = analyzeVersion(secondarySystemInfo?.sw_version);

  // Combined fleet stats
  $: fleetStats = {
    totalDeviceGroups: primaryDeviceGroups.length,
    totalTemplates: primaryTemplates.length,
    totalManagedDevices: primaryManagedDevices.length,
    totalLicenseUsed: primaryLicenseUsed + secondaryLicenseUsed,
    totalLicenseCapacity: Math.max(primaryLicenseCapacity, secondaryLicenseCapacity),
  };

  // Update tweened values
  $: if (primaryResources) {
    primaryCpuTween.set(primaryResources.cpu_usage || 0);
    primaryMemTween.set(primaryResources.memory_usage || 0);
  }

  $: if (secondaryResources) {
    secondaryCpuTween.set(secondaryResources.cpu_usage || 0);
    secondaryMemTween.set(secondaryResources.memory_usage || 0);
  }

  // ═══════════════════════════════════════════════════════════════════════════════════
  // LIFECYCLE
  // ═══════════════════════════════════════════════════════════════════════════════════

  onMount(async () => {
    if (!permissions.canViewDashboard) {
      error = 'Access denied: Insufficient permissions.';
      return;
    }

    // Initialize PA-GEN state for connection roles
    await pagenState.initialize();

    // Check if primary panorama role is assigned in PA-GEN Connection Matrix
    const primaryRoleId = pagenState.connectionRoles.primary_panorama;
    if (primaryRoleId) {
      // Use the assigned primary panorama from Connection Matrix
      const primaryPanorama = pagenState.primaryPanorama;
      if (primaryPanorama) {
        // Set as active connection
        activeConnection.set({
          id: primaryPanorama.id,
          host: primaryPanorama.hostname,
          port: primaryPanorama.port,
          kind: 'Panorama',
          username: '',
          platform: 'pa_cntrl',
          is_global: true,
          status: 'active'
        });
        console.log('[Panorama Dashboard] Using primary panorama from Connection Matrix:', primaryPanorama.hostname);
      }
    } else {
      // Fallback to ensurePrimaryPanorama if no role assigned
      await connectionService.ensurePrimaryPanorama();
    }

    if ($activeConnection) {
      await loadAllData();
      if (autoRefresh && permissions.canRefreshData) {
        startAutoRefresh();
      }
    }
  });

  onDestroy(() => stopAutoRefresh());

  // ═══════════════════════════════════════════════════════════════════════════════════
  // DATA LOADING - Using correct /api/pa/ endpoints
  // ═══════════════════════════════════════════════════════════════════════════════════

  async function loadAllData(refresh = false) {
    if (refresh) isRefreshing = true;
    else loading = true;
    error = null;

    try {
      await Promise.all([
        loadPrimaryPanorama(),
        loadSecondaryPanorama()
      ]);
      lastUpdated = new Date();
    } catch (e) {
      console.error('[loadAllData] Error:', e);
      error = e instanceof Error ? e.message : 'Failed to load dashboard data';
    } finally {
      loading = false;
      isRefreshing = false;
    }
  }

  async function loadPrimaryPanorama() {
    primaryLoading = true;
    try {
      // Load system info
      primarySystemInfo = await apiClient.get<SystemInfo>('/api/pa/system-info');
      
      // Debug: Log HA state
      if (primarySystemInfo) {
        console.log('[loadPrimaryPanorama] HA state:', primarySystemInfo.ha_state);
      }

      if (primarySystemInfo?.panorama) {
        // Load resources
        primaryResources = await apiClient.get<SystemResources>('/api/pa/resources');

        // Load device groups
        primaryDeviceGroups = await apiClient.get<string[]>('/api/pa/device-groups') || [];

        // Load templates
        primaryTemplates = await apiClient.get<string[]>('/api/pa/templates') || [];

        // Load managed devices
        primaryManagedDevices = await apiClient.get<any[]>('/api/pa/devices') || [];

        // Load shared metrics
        const [licenseData, commitData, pendingData] = await Promise.all([
          apiClient.get<{used: number, capacity: number}>('/api/pa/license-usage').catch(() => ({used: 0, capacity: 0})),
          apiClient.get<{commit_time: string | null}>('/api/pa/commit-time').catch(() => ({commit_time: null})),
          apiClient.get<{has_pending: boolean}>('/api/pa/pending-changes').catch(() => ({has_pending: false}))
        ]);

        primaryLicenseUsed = licenseData.used || 0;
        primaryLicenseCapacity = licenseData.capacity || 0;
        primaryLastCommitTime = commitData.commit_time || null;
        primaryPendingChanges = pendingData.has_pending || false;
      }
    } catch (e) {
      console.error('[loadPrimaryPanorama] Error:', e);
    } finally {
      primaryLoading = false;
    }
  }

  async function loadSecondaryPanorama() {
    if (!permissions.canViewSecondary) return;

    secondaryLoading = true;
    try {
      // First, check PA-GEN connection roles for secondary panorama assignment
      const secondaryRoleId = pagenState.connectionRoles.secondary_panorama;
      let secondaryConn: any = null;

      if (secondaryRoleId) {
        // Get the secondary panorama from PA-GEN state
        const pagenSecondary = pagenState.secondaryPanorama;
        if (pagenSecondary) {
          secondaryConn = {
            id: pagenSecondary.id,
            host: pagenSecondary.hostname,
            port: pagenSecondary.port,
            kind: 'Panorama'
          };
          console.log('[loadSecondaryPanorama] Found secondary from PA-GEN role:', pagenSecondary.hostname);
        }
      }

      // Fallback: Load all connections and search for secondary Panorama
      if (!secondaryConn) {
        const allConnections = $connections || [];

        // First, try to find secondary via primary's secondary_panorama_id field
        const primaryConn: any = allConnections.find((conn: any) =>
          conn.is_primary_panorama || conn.is_primary
        );

        if (primaryConn?.secondary_panorama_id) {
          // Find the passive connection using the ID from primary
          secondaryConn = allConnections.find((conn: any) =>
            conn.id === primaryConn.secondary_panorama_id
          );
        }

        // Fallback: Find secondary Panorama connection (by is_secondary_panorama flag)
        if (!secondaryConn) {
          secondaryConn = allConnections.find((conn: any) =>
            conn.is_secondary_panorama
          );
        }
      }

      if (!secondaryConn) {
        console.log('[loadSecondaryPanorama] No secondary Panorama connection found');
        secondaryLoading = false;
        return;
      }

      secondaryConnection = secondaryConn;
      const connectionId = secondaryConn.id;

      // Load system info for secondary
      secondarySystemInfo = await apiClient.get<SystemInfo>(`/api/pa/system-info?connectionId=${connectionId}`);
      
      // Debug: Log HA state
      if (secondarySystemInfo) {
        console.log('[loadSecondaryPanorama] HA state:', secondarySystemInfo.ha_state);
      }

      if (secondarySystemInfo?.panorama) {
        // Load resources
        secondaryResources = await apiClient.get<SystemResources>(`/api/pa/resources?connectionId=${connectionId}`);

        // Load device groups
        secondaryDeviceGroups = await apiClient.get<string[]>(`/api/pa/device-groups?connectionId=${connectionId}`) || [];

        // Load templates
        secondaryTemplates = await apiClient.get<string[]>(`/api/pa/templates?connectionId=${connectionId}`) || [];

        // Load managed devices
        secondaryManagedDevices = await apiClient.get<any[]>(`/api/pa/devices?connectionId=${connectionId}`) || [];

        // Load shared metrics for secondary
        const [licenseData, commitData, pendingData] = await Promise.all([
          apiClient.get<{used: number, capacity: number}>(`/api/pa/license-usage?connectionId=${connectionId}`).catch(() => ({used: 0, capacity: 0})),
          apiClient.get<{commit_time: string | null}>(`/api/pa/commit-time?connectionId=${connectionId}`).catch(() => ({commit_time: null})),
          apiClient.get<{has_pending: boolean}>(`/api/pa/pending-changes?connectionId=${connectionId}`).catch(() => ({has_pending: false}))
        ]);

        secondaryLicenseUsed = licenseData.used || 0;
        secondaryLicenseCapacity = licenseData.capacity || 0;
        secondaryLastCommitTime = commitData.commit_time || null;
        secondaryPendingChanges = pendingData.has_pending || false;
      }
    } catch (e) {
      console.error('[loadSecondaryPanorama] Error:', e);
      // Don't show error for secondary - it's optional
    } finally {
      secondaryLoading = false;
    }
  }

  // ═══════════════════════════════════════════════════════════════════════════════════
  // HELPER FUNCTIONS
  // ═══════════════════════════════════════════════════════════════════════════════════

  function getHaStatus(primaryHa: string | undefined, secondaryHa: string | undefined, secondarySys: any) {
    if (!secondarySys) {
      return { status: 'standalone', color: '#3b82f6', label: 'Primary Only', icon: 'single' };
    }
    
    const p = primaryHa?.toLowerCase();
    const s = secondaryHa?.toLowerCase();
    
    // If both have HA states (even if in different buildings), consider them synchronized
    // Panorama HA pairs can be in different buildings and still be in HA
    if (p && s && (p === 'active' || p === 'passive') && (s === 'active' || s === 'passive')) {
      if (p === 'active' && s === 'passive') {
        return { status: 'synced', color: '#10b981', label: 'HA Synchronized', icon: 'sync' };
      }
      if (p === 'passive' && s === 'active') {
        return { status: 'synced', color: '#10b981', label: 'HA Synchronized (Failover)', icon: 'sync' };
      }
      if (p === 'active' && s === 'active') {
        return { status: 'split-brain', color: '#ef4444', label: 'Split Brain!', icon: 'error' };
      }
      // Both passive is unusual but valid during certain transitions
      if (p === 'passive' && s === 'passive') {
        return { status: 'synced', color: '#f59e0b', label: 'HA Both Passive', icon: 'warning' };
      }
    }
    
    // If at least one has HA state, they're likely in HA (different buildings scenario)
    if (p && (p === 'active' || p === 'passive')) {
      return { status: 'synced', color: '#10b981', label: 'HA Configured', icon: 'sync' };
    }
    if (s && (s === 'active' || s === 'passive')) {
      return { status: 'synced', color: '#10b981', label: 'HA Configured', icon: 'sync' };
    }
    
    return { status: 'check', color: '#f59e0b', label: 'HA Check Required', icon: 'warning' };
  }

  function analyzeVersion(version: string | undefined): { status: string; color: string; label: string } {
    if (!version) return { status: 'unknown', color: '#64748b', label: 'Unknown' };
    
    const recommended = config.recommendedPanOS;
    const vParts = version.split(/[.-]/);
    const rParts = recommended.split(/[.-]/);
    
    // Simple comparison - exact match is best
    if (version === recommended) {
      return { status: 'current', color: '#10b981', label: 'Current' };
    }
    
    // Check major version
    if (vParts[0] === rParts[0] && vParts[1] === rParts[1]) {
      return { status: 'compatible', color: '#06b6d4', label: 'Compatible' };
    }
    
    // Older major version
    if (parseInt(vParts[0]) < parseInt(rParts[0]) || 
        (vParts[0] === rParts[0] && parseInt(vParts[1]) < parseInt(rParts[1]))) {
      return { status: 'outdated', color: '#f59e0b', label: 'Update Available' };
    }
    
    return { status: 'newer', color: '#8b5cf6', label: 'Newer' };
  }

  function getResourceStatus(value: number, warn: number, crit: number): 'healthy' | 'warning' | 'critical' {
    if (value >= crit) return 'critical';
    if (value >= warn) return 'warning';
    return 'healthy';
  }

  function getStatusColor(status: string): string {
    const colors: Record<string, string> = {
      healthy: '#10b981', warning: '#f59e0b', critical: '#ef4444'
    };
    return colors[status] || '#64748b';
  }

  function getStatusTextClass(status: string): string {
    const classes: Record<string, string> = {
      healthy: 'text-emerald-400', warning: 'text-amber-400', critical: 'text-rose-400'
    };
    return classes[status] || 'text-slate-400';
  }

  function formatUptime(uptime: string | undefined): string {
    if (!uptime) return 'N/A';
    const d = uptime.match(/(\d+)\s*days?/i);
    const h = uptime.match(/(\d+)\s*hours?/i);
    const m = uptime.match(/(\d+)\s*min/i);
    if (d) return `${d[1]}d ${h?.[1] || 0}h`;
    if (h) return `${h[1]}h ${m?.[1] || 0}m`;
    if (m) return `${m[1]}m`;
    return uptime;
  }

  function formatCommitTime(time: string | null): string {
    if (!time) return 'Never';
    try {
      const date = new Date(time);
      const diff = Math.floor((Date.now() - date.getTime()) / 1000);
      if (diff < 60) return 'Just now';
      if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
      if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
      if (diff < 604800) return `${Math.floor(diff / 86400)}d ago`;
      return date.toLocaleDateString();
    } catch { return time; }
  }

  function formatLastUpdated(date: Date): string {
    const diff = Math.floor((Date.now() - date.getTime()) / 1000);
    if (diff < 10) return 'Just now';
    if (diff < 60) return `${diff}s ago`;
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }

  // Auto-refresh
  function startAutoRefresh() {
    if (refreshInterval) return;
    refreshInterval = setInterval(() => {
      if (!loading && !isRefreshing) loadAllData(true);
    }, config.autoRefreshInterval);
  }

  function stopAutoRefresh() {
    if (refreshInterval) {
      clearInterval(refreshInterval);
      refreshInterval = null;
    }
  }

  function toggleAutoRefresh() {
    autoRefresh ? startAutoRefresh() : stopAutoRefresh();
  }

  async function openManagement(host: string, name: string) {
    if (!host) return;
    
    const url = `https://${host}`;
    
    // Check if we're in Tauri environment
    if (isTauri()) {
      try {
        const confirmed = await confirm(`Open ${name || host} management interface?`, { title: 'Open Panorama', type: 'info' });
        if (confirmed) {
          await open(url);
        }
      } catch (e) {
        console.error('Failed to open URL:', e);
      }
    } else {
      // Browser environment - open in new tab
      window.open(url, '_blank', 'noopener,noreferrer');
    }
  }

  async function handleRefresh() {
    await loadAllData(true);
  }


</script>

<svelte:head>
  <title>Panorama Command Center - CNTRL</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous">
  <link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&family=Inter:wght@400;500;600;700;800&display=swap" rel="stylesheet">
</svelte:head>

<!-- ═══════════════════════════════════════════════════════════════════════════════════ -->
<!-- MAIN DASHBOARD -->
<!-- ═══════════════════════════════════════════════════════════════════════════════════ -->
<div class="dashboard">
  <!-- Ambient Background -->
  <div class="ambient">
    <div class="orb orb-cyan"></div>
    <div class="orb orb-violet"></div>
    <div class="orb orb-blue"></div>
    <div class="grid-pattern"></div>
    <div class="noise"></div>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════════ -->
  <!-- HEADER -->
  <!-- ═══════════════════════════════════════════════════════════════════════════════ -->
  <header class="header" in:fly={{ y: -30, duration: 600, easing: quintOut }}>
    <div class="brand">
      <div class="brand-icon">
        <Shield class="w-7 h-7" />
        <div class="brand-glow"></div>
      </div>
      <div class="brand-text">
        <h1>Panorama Command Center</h1>
        <span>Dual Management Plane Operations</span>
      </div>
    </div>

    <div class="header-center">
      <div class="ha-badge" style="--badge-color: {haStatus.color}">
        <ArrowLeftRight class="w-4 h-4" />
        <span>{haStatus.label}</span>
      </div>
    </div>

    <div class="header-right">
      {#if lastUpdated}
        <div class="timestamp">
          <Clock class="w-3.5 h-3.5" />
          <span>{formatLastUpdated(lastUpdated)}</span>
        </div>
      {/if}

      <label class="toggle-switch">
        <input type="checkbox" bind:checked={autoRefresh} on:change={toggleAutoRefresh} />
        <span class="track"><span class="thumb"></span></span>
        <span class="label">Auto</span>
      </label>

      <button class="icon-btn" on:click={handleRefresh} disabled={loading || isRefreshing} title="Refresh">
        <RefreshCw class="w-4 h-4 {isRefreshing ? 'spin' : ''}" />
      </button>

      {#if permissions.canExportData}
        <button class="icon-btn" title="Export"><Download class="w-4 h-4" /></button>
      {/if}
    </div>
  </header>

  <!-- ═══════════════════════════════════════════════════════════════════════════════ -->
  <!-- MAIN CONTENT -->
  <!-- ═══════════════════════════════════════════════════════════════════════════════ -->
  <main class="main">
    {#if !$activeConnection}
      <div class="empty-state" in:scale={{ duration: 500, easing: backOut }}>
        <div class="empty-icon"><WifiOff class="w-16 h-16" /></div>
        <h2>No Active Connection</h2>
        <p>Configure a Panorama connection to begin monitoring</p>
      </div>
    {:else if error}
      <div class="error-banner" in:fly={{ y: -20, duration: 400 }}>
        <AlertCircle class="w-5 h-5" />
        <span>{error}</span>
        <button on:click={() => error = null}><XCircle class="w-4 h-4" /></button>
      </div>
    {:else if loading && !primarySystemInfo}
      <div class="loading-state" in:fade={{ duration: 300 }}>
        <div class="loader"><Loader2 class="w-12 h-12 spin" /></div>
        <p>Connecting to Panorama Management Planes...</p>
      </div>
    {:else}
      
      <!-- ═══════════════════════════════════════════════════════════════════════════ -->
      <!-- GLOBAL STATS BAR -->
      <!-- ═══════════════════════════════════════════════════════════════════════════ -->
      <section class="stats-bar" in:fly={{ y: -20, duration: 500, delay: 100, easing: quintOut }}>
        <div class="stat">
          <div class="stat-icon"><FolderTree class="w-5 h-5" /></div>
          <div class="stat-content">
            <span class="stat-value">{fleetStats.totalDeviceGroups}</span>
            <span class="stat-label">Device Groups</span>
          </div>
        </div>
        <div class="stat-divider"></div>
        <div class="stat">
          <div class="stat-icon violet"><Boxes class="w-5 h-5" /></div>
          <div class="stat-content">
            <span class="stat-value">{fleetStats.totalTemplates}</span>
            <span class="stat-label">Templates</span>
          </div>
        </div>
        <div class="stat-divider"></div>
        <div class="stat">
          <div class="stat-icon blue"><Server class="w-5 h-5" /></div>
          <div class="stat-content">
            <span class="stat-value">{fleetStats.totalManagedDevices}</span>
            <span class="stat-label">Managed Firewalls</span>
          </div>
        </div>
        <div class="stat-divider"></div>
        <div class="stat">
          <div class="stat-icon amber"><Key class="w-5 h-5" /></div>
          <div class="stat-content">
            <span class="stat-value">{fleetStats.totalLicenseUsed}<span class="stat-sub">/{fleetStats.totalLicenseCapacity}</span></span>
            <span class="stat-label">License Usage</span>
          </div>
        </div>
        <div class="stat-divider"></div>
        <div class="stat">
          <div class="stat-icon emerald"><Tag class="w-5 h-5" /></div>
          <div class="stat-content">
            <span class="stat-value">{config.recommendedPanOS}</span>
            <span class="stat-label">Recommended PAN-OS</span>
          </div>
        </div>
      </section>

      <!-- ═══════════════════════════════════════════════════════════════════════════ -->
      <!-- DUAL PANORAMA SECTION - PERFECT SYMMETRY -->
      <!-- ═══════════════════════════════════════════════════════════════════════════ -->
      <section class="panorama-grid">
        
        <!-- PRIMARY PANORAMA CARD -->
        <article class="panorama-card primary" in:fly={{ x: -50, duration: 700, delay: 200, easing: quintOut }}>
          <header class="card-header">
            <div class="card-identity">
              <div class="card-icon primary">
                <Crown class="w-6 h-6" />
              </div>
              <div class="card-titles">
                <span class="card-role">Primary Panorama</span>
                <h2 class="card-hostname">
                  {#if primarySystemInfo}
                    <button class="hostname-link" on:click={() => openManagement($activeConnection?.host || '', primarySystemInfo?.hostname || '')}>
                      {primarySystemInfo.hostname}
                      <ExternalLink class="w-3.5 h-3.5" />
                    </button>
                  {:else}
                    <span class="loading-placeholder">Loading...</span>
                  {/if}
                </h2>
              </div>
            </div>
            <div class="card-badges">
              {#if hasPrimaryHaState}
                <span class="badge ha {primaryHaStateLower}">
                  <CircleDot class="w-3 h-3" />
                  {primaryHaState}
                </span>
              {/if}
              <span class="badge type">
                Panorama
                {#if hasPrimaryHaState && primaryHaState}
                  <span class="ha-status-indicator {primaryHaStateLower === 'active' ? 'active' : 'passive'}">
                    {primaryHaState.toUpperCase()}
                  </span>
                {/if}
              </span>
            </div>
          </header>

          {#if primaryLoading && !primarySystemInfo}
            <div class="card-loader">
              <Loader2 class="w-8 h-8 spin" />
              <span>Connecting...</span>
            </div>
          {:else if primarySystemInfo}
            <div class="card-body">
              
              <!-- System Identity -->
              <div class="info-section">
                <div class="info-row">
                  <Monitor class="w-4 h-4" />
                  <span class="info-label">Model</span>
                  <span class="info-value">{primarySystemInfo.model}</span>
                </div>
                <div class="info-row">
                  <Database class="w-4 h-4" />
                  <span class="info-label">Serial</span>
                  <code class="info-value mono">{primarySystemInfo.serial}</code>
                </div>
                <div class="info-row">
                  <Globe class="w-4 h-4" />
                  <span class="info-label">Management IP</span>
                  <button class="ip-link" on:click={() => openManagement($activeConnection?.host || '', primarySystemInfo?.hostname || '')}>
                    {$activeConnection?.host}
                    <ExternalLink class="w-3 h-3" />
                  </button>
                </div>
              </div>

              <!-- Version & Lifecycle -->
              <div class="version-section">
                <div class="version-row">
                  <Package class="w-4 h-4" />
                  <span class="version-label">PAN-OS Version</span>
                  <div class="version-info">
                    <code class="version-value">{primarySystemInfo.sw_version}</code>
                    <span class="version-badge" style="--badge-color: {primaryVersionStatus.color}">
                      {primaryVersionStatus.label}
                    </span>
                  </div>
                </div>
                <div class="version-row">
                  <Clock class="w-4 h-4" />
                  <span class="version-label">Uptime</span>
                  <span class="version-value uptime">{formatUptime(primarySystemInfo.uptime)}</span>
                </div>
              </div>

              <!-- Resource Metrics -->
              {#if primaryResources}
                {@const cpuStatus = getResourceStatus($primaryCpuTween, config.thresholds.cpuWarning, config.thresholds.cpuCritical)}
                {@const memStatus = getResourceStatus($primaryMemTween, config.thresholds.memoryWarning, config.thresholds.memoryCritical)}
                <div class="resources-section">
                  <h4><Activity class="w-4 h-4" />System Resources</h4>
                  <div class="resource-bars">
                    <div class="resource-bar">
                      <div class="bar-header">
                        <span><Cpu class="w-3.5 h-3.5" />CPU</span>
                        <span class="{getStatusTextClass(cpuStatus)}">{$primaryCpuTween.toFixed(1)}%</span>
                      </div>
                      <div class="bar-track">
                        <div class="bar-fill {cpuStatus}" style="width: {$primaryCpuTween}%"></div>
                      </div>
                    </div>
                    <div class="resource-bar">
                      <div class="bar-header">
                        <span><HardDrive class="w-3.5 h-3.5" />Memory</span>
                        <span class="{getStatusTextClass(memStatus)}">{$primaryMemTween.toFixed(1)}%</span>
                      </div>
                      <div class="bar-track">
                        <div class="bar-fill {memStatus}" style="width: {$primaryMemTween}%"></div>
                      </div>
                    </div>
                  </div>
                </div>
              {/if}

              <!-- License -->
              <div class="license-section">
                <div class="license-header">
                  <Key class="w-4 h-4" />
                  <span>Device License</span>
                  {#if primaryLicenseCapacity > 0}
                    {@const pct = (primaryLicenseUsed / primaryLicenseCapacity) * 100}
                    {@const licStatus = getResourceStatus(pct, config.thresholds.licenseWarning, config.thresholds.licenseCritical)}
                    <span class="license-count {getStatusTextClass(licStatus)}">{primaryLicenseUsed} / {primaryLicenseCapacity}</span>
                  {:else}
                    <span class="license-count muted">N/A</span>
                  {/if}
                </div>
                {#if primaryLicenseCapacity > 0}
                  {@const pct = (primaryLicenseUsed / primaryLicenseCapacity) * 100}
                  {@const licStatus = getResourceStatus(pct, config.thresholds.licenseWarning, config.thresholds.licenseCritical)}
                  <div class="bar-track">
                    <div class="bar-fill {licStatus}" style="width: {pct}%"></div>
                  </div>
                {/if}
              </div>

              <!-- Commit Status -->
              <div class="commit-section">
                <div class="commit-item">
                  <GitCommit class="w-4 h-4" />
                  <span>Last Commit</span>
                  <span class="commit-value">{formatCommitTime(primaryLastCommitTime)}</span>
                </div>
                <div class="commit-item {primaryPendingChanges ? 'pending' : ''}">
                  {#if primaryPendingChanges}
                    <AlertCircle class="w-4 h-4" />
                    <span>Pending Changes</span>
                    <span class="commit-value warning">Yes</span>
                  {:else}
                    <CheckCircle class="w-4 h-4" />
                    <span>Pending Changes</span>
                    <span class="commit-value success">None</span>
                  {/if}
                </div>
              </div>

              <!-- Managed Objects -->
              <div class="objects-section">
                <div class="object-stat">
                  <FolderTree class="w-4 h-4" />
                  <span class="object-count">{primaryDeviceGroups.length}</span>
                  <span class="object-label">Device Groups</span>
                </div>
                <div class="object-stat">
                  <Boxes class="w-4 h-4" />
                  <span class="object-count">{primaryTemplates.length}</span>
                  <span class="object-label">Templates</span>
                </div>
                <div class="object-stat">
                  <Server class="w-4 h-4" />
                  <span class="object-count">{primaryManagedDevices.length}</span>
                  <span class="object-label">Firewalls</span>
                </div>
              </div>

            </div>
          {:else}
            <div class="card-empty">
              <ServerCog class="w-10 h-10" />
              <span>Unable to connect</span>
            </div>
          {/if}
        </article>

        <!-- HA SYNC BRIDGE -->
        <div class="ha-bridge" in:scale={{ duration: 600, delay: 400, easing: backOut }}>
          <div class="bridge-connector left"></div>
          <div class="bridge-hub" style="--hub-color: {haStatus.color}">
            <ArrowLeftRight class="w-8 h-8" />
            <div class="hub-pulse"></div>
          </div>
          <div class="bridge-connector right"></div>
          <div class="bridge-status">
            <span class="bridge-label" style="color: {haStatus.color}">{haStatus.label}</span>
            {#if haStatus.status === 'synced'}
              <span class="bridge-detail">Configuration Synchronized</span>
            {/if}
          </div>
        </div>

        <!-- SECONDARY PANORAMA CARD -->
        <article class="panorama-card secondary" in:fly={{ x: 50, duration: 700, delay: 200, easing: quintOut }}>
          <header class="card-header">
            <div class="card-identity">
              <div class="card-icon secondary">
                <Shield class="w-6 h-6" />
              </div>
              <div class="card-titles">
                <span class="card-role">Secondary Panorama</span>
                <h2 class="card-hostname">
                  {#if secondarySystemInfo}
                    <button class="hostname-link" on:click={() => openManagement(secondaryConnection?.host || '', secondarySystemInfo?.hostname || '')}>
                      {secondarySystemInfo.hostname}
                      <ExternalLink class="w-3.5 h-3.5" />
                    </button>
                  {:else if secondaryConnection}
                    <button class="hostname-link" on:click={() => openManagement(secondaryConnection?.host || '', secondaryConnection?.host || '')}>
                      {secondaryConnection.host}
                      <ExternalLink class="w-3.5 h-3.5" />
                    </button>
                  {:else}
                    <span class="loading-placeholder">Not Configured</span>
                  {/if}
                </h2>
              </div>
            </div>
            <div class="card-badges">
              {#if hasSecondaryHaState}
                <span class="badge ha {secondaryHaStateLower}">
                  <CircleDot class="w-3 h-3" />
                  {secondaryHaState}
                </span>
              {/if}
              {#if secondarySystemInfo}
                <span class="badge type">
                  Panorama
                  {#if hasSecondaryHaState && secondaryHaState}
                    <span class="ha-status-indicator {secondaryHaStateLower === 'active' ? 'active' : 'passive'}">
                      {secondaryHaState.toUpperCase()}
                    </span>
                  {/if}
                </span>
              {/if}
            </div>
          </header>

          {#if secondaryLoading && !secondarySystemInfo}
            <div class="card-loader">
              <Loader2 class="w-8 h-8 spin" />
              <span>Connecting...</span>
            </div>
          {:else if secondarySystemInfo}
            <div class="card-body">
              
              <!-- System Identity -->
              <div class="info-section">
                <div class="info-row">
                  <Monitor class="w-4 h-4" />
                  <span class="info-label">Model</span>
                  <span class="info-value">{secondarySystemInfo.model}</span>
                </div>
                <div class="info-row">
                  <Database class="w-4 h-4" />
                  <span class="info-label">Serial</span>
                  <code class="info-value mono">{secondarySystemInfo.serial}</code>
                </div>
                <div class="info-row">
                  <Globe class="w-4 h-4" />
                  <span class="info-label">Management IP</span>
                  <button class="ip-link" on:click={() => openManagement(secondaryConnection?.host || '', secondarySystemInfo?.hostname || '')}>
                    {secondaryConnection?.host}
                    <ExternalLink class="w-3 h-3" />
                  </button>
                </div>
              </div>

              <!-- Version & Lifecycle -->
              <div class="version-section">
                <div class="version-row">
                  <Package class="w-4 h-4" />
                  <span class="version-label">PAN-OS Version</span>
                  <div class="version-info">
                    <code class="version-value">{secondarySystemInfo.sw_version}</code>
                    <span class="version-badge" style="--badge-color: {secondaryVersionStatus.color}">
                      {secondaryVersionStatus.label}
                    </span>
                  </div>
                </div>
                <div class="version-row">
                  <Clock class="w-4 h-4" />
                  <span class="version-label">Uptime</span>
                  <span class="version-value uptime">{formatUptime(secondarySystemInfo.uptime)}</span>
                </div>
              </div>

              <!-- Resource Metrics -->
              {#if secondaryResources}
                {@const cpuStatus = getResourceStatus($secondaryCpuTween, config.thresholds.cpuWarning, config.thresholds.cpuCritical)}
                {@const memStatus = getResourceStatus($secondaryMemTween, config.thresholds.memoryWarning, config.thresholds.memoryCritical)}
                <div class="resources-section">
                  <h4><Activity class="w-4 h-4" />System Resources</h4>
                  <div class="resource-bars">
                    <div class="resource-bar">
                      <div class="bar-header">
                        <span><Cpu class="w-3.5 h-3.5" />CPU</span>
                        <span class="{getStatusTextClass(cpuStatus)}">{$secondaryCpuTween.toFixed(1)}%</span>
                      </div>
                      <div class="bar-track">
                        <div class="bar-fill {cpuStatus}" style="width: {$secondaryCpuTween}%"></div>
                      </div>
                    </div>
                    <div class="resource-bar">
                      <div class="bar-header">
                        <span><HardDrive class="w-3.5 h-3.5" />Memory</span>
                        <span class="{getStatusTextClass(memStatus)}">{$secondaryMemTween.toFixed(1)}%</span>
                      </div>
                      <div class="bar-track">
                        <div class="bar-fill {memStatus}" style="width: {$secondaryMemTween}%"></div>
                      </div>
                    </div>
                  </div>
                </div>
              {/if}

              <!-- License -->
              <div class="license-section">
                <div class="license-header">
                  <Key class="w-4 h-4" />
                  <span>Device License</span>
                  {#if secondaryLicenseCapacity > 0}
                    {@const pct = (secondaryLicenseUsed / secondaryLicenseCapacity) * 100}
                    {@const licStatus = getResourceStatus(pct, config.thresholds.licenseWarning, config.thresholds.licenseCritical)}
                    <span class="license-count {getStatusTextClass(licStatus)}">{secondaryLicenseUsed} / {secondaryLicenseCapacity}</span>
                  {:else}
                    <span class="license-count muted">N/A</span>
                  {/if}
                </div>
                {#if secondaryLicenseCapacity > 0}
                  {@const pct = (secondaryLicenseUsed / secondaryLicenseCapacity) * 100}
                  {@const licStatus = getResourceStatus(pct, config.thresholds.licenseWarning, config.thresholds.licenseCritical)}
                  <div class="bar-track">
                    <div class="bar-fill {licStatus}" style="width: {pct}%"></div>
                  </div>
                {/if}
              </div>

              <!-- Commit Status -->
              <div class="commit-section">
                <div class="commit-item">
                  <GitCommit class="w-4 h-4" />
                  <span>Last Commit</span>
                  <span class="commit-value">{formatCommitTime(secondaryLastCommitTime)}</span>
                </div>
                <div class="commit-item {secondaryPendingChanges ? 'pending' : ''}">
                  {#if secondaryPendingChanges}
                    <AlertCircle class="w-4 h-4" />
                    <span>Pending Changes</span>
                    <span class="commit-value warning">Yes</span>
                  {:else}
                    <CheckCircle class="w-4 h-4" />
                    <span>Pending Changes</span>
                    <span class="commit-value success">None</span>
                  {/if}
                </div>
              </div>

              <!-- Managed Objects -->
              <div class="objects-section">
                <div class="object-stat">
                  <FolderTree class="w-4 h-4" />
                  <span class="object-count">{secondaryDeviceGroups.length}</span>
                  <span class="object-label">Device Groups</span>
                </div>
                <div class="object-stat">
                  <Boxes class="w-4 h-4" />
                  <span class="object-count">{secondaryTemplates.length}</span>
                  <span class="object-label">Templates</span>
                </div>
                <div class="object-stat">
                  <Server class="w-4 h-4" />
                  <span class="object-count">{secondaryManagedDevices.length}</span>
                  <span class="object-label">Firewalls</span>
                </div>
              </div>

            </div>
          {:else if secondaryConnection}
            <div class="card-empty">
              <ServerCog class="w-10 h-10" />
              <span>Connection failed</span>
              <span class="empty-sub">{secondaryConnection.host}</span>
            </div>
          {:else}
            <div class="card-empty">
              <ServerCog class="w-10 h-10" />
              <span>Not Configured</span>
              <span class="empty-sub">Add secondary Panorama in settings</span>
            </div>
          {/if}
        </article>

      </section>

      <!-- ═══════════════════════════════════════════════════════════════════════════ -->
      <!-- VERSION COMPARISON -->
      <!-- ═══════════════════════════════════════════════════════════════════════════ -->
      {#if primarySystemInfo && secondarySystemInfo}
        <section class="version-compare" in:fly={{ y: 30, duration: 600, delay: 500, easing: quintOut }}>
          <header class="compare-header">
            <BarChart3 class="w-5 h-5" />
            <h3>Version Analysis</h3>
          </header>
          <div class="compare-grid">
            <div class="compare-item">
              <span class="compare-label">Primary Version</span>
              <div class="compare-value">
                <code>{primarySystemInfo.sw_version}</code>
                <span class="compare-badge" style="background: {primaryVersionStatus.color}20; color: {primaryVersionStatus.color}; border-color: {primaryVersionStatus.color}40">
                  {primaryVersionStatus.label}
                </span>
              </div>
            </div>
            <div class="compare-item">
              <span class="compare-label">Secondary Version</span>
              <div class="compare-value">
                <code>{secondarySystemInfo.sw_version}</code>
                <span class="compare-badge" style="background: {secondaryVersionStatus.color}20; color: {secondaryVersionStatus.color}; border-color: {secondaryVersionStatus.color}40">
                  {secondaryVersionStatus.label}
                </span>
              </div>
            </div>
            <div class="compare-item">
              <span class="compare-label">Version Match</span>
              <div class="compare-value">
                {#if primarySystemInfo.sw_version === secondarySystemInfo.sw_version}
                  <CheckCircle class="w-5 h-5 text-emerald-400" />
                  <span class="text-emerald-400">Versions Match</span>
                {:else}
                  <AlertTriangle class="w-5 h-5 text-amber-400" />
                  <span class="text-amber-400">Version Mismatch</span>
                {/if}
              </div>
            </div>
            <div class="compare-item">
              <span class="compare-label">Recommended</span>
              <div class="compare-value">
                <Sparkles class="w-4 h-4 text-cyan-400" />
                <code class="text-cyan-400">{config.recommendedPanOS}</code>
              </div>
            </div>
          </div>
        </section>
      {/if}

    {/if}
  </main>
</div>

<!-- ═══════════════════════════════════════════════════════════════════════════════════ -->
<!-- STYLES -->
<!-- ═══════════════════════════════════════════════════════════════════════════════════ -->
<style>
  /* ═══════════════════════════════════════════════════════════════════════════════════
     CSS VARIABLES
     ═══════════════════════════════════════════════════════════════════════════════════ */
  :global(:root) {
    --font-sans: 'Inter', system-ui, -apple-system, sans-serif;
    --font-mono: 'JetBrains Mono', 'Fira Code', monospace;
    --cyan: #06b6d4;
    --violet: #8b5cf6;
    --emerald: #10b981;
    --amber: #f59e0b;
    --rose: #ef4444;
    --blue: #3b82f6;
    --glass-bg: rgba(15, 23, 42, 0.65);
    --glass-border: rgba(148, 163, 184, 0.15);
    --glass-highlight: rgba(255, 255, 255, 0.05);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     BASE
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .dashboard {
    position: relative;
    min-height: 100vh;
    padding: 1.5rem;
    font-family: var(--font-sans);
    color: #e2e8f0;
    overflow-x: hidden;
  }

  /* Ambient Background */
  .ambient {
    position: fixed;
    inset: 0;
    z-index: -1;
    background: linear-gradient(135deg, #0f172a 0%, #020617 50%, #0f172a 100%);
  }

  .orb {
    position: absolute;
    border-radius: 50%;
    filter: blur(120px);
    opacity: 0.5;
    animation: float 30s ease-in-out infinite;
  }

  .orb-cyan {
    width: 700px;
    height: 700px;
    background: radial-gradient(circle, var(--cyan) 0%, transparent 70%);
    top: -300px;
    left: -200px;
  }

  .orb-violet {
    width: 600px;
    height: 600px;
    background: radial-gradient(circle, var(--violet) 0%, transparent 70%);
    bottom: -200px;
    right: -150px;
    animation-delay: -10s;
  }

  .orb-blue {
    width: 500px;
    height: 500px;
    background: radial-gradient(circle, var(--blue) 0%, transparent 70%);
    top: 40%;
    left: 50%;
    transform: translate(-50%, -50%);
    animation-delay: -20s;
    opacity: 0.3;
  }

  @keyframes float {
    0%, 100% { transform: translate(0, 0) scale(1); }
    25% { transform: translate(40px, -40px) scale(1.05); }
    50% { transform: translate(-30px, 30px) scale(0.95); }
    75% { transform: translate(20px, 20px) scale(1.02); }
  }

  .grid-pattern {
    position: absolute;
    inset: 0;
    background-image: 
      linear-gradient(rgba(148, 163, 184, 0.03) 1px, transparent 1px),
      linear-gradient(90deg, rgba(148, 163, 184, 0.03) 1px, transparent 1px);
    background-size: 60px 60px;
  }

  .noise {
    position: absolute;
    inset: 0;
    background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 400 400' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noiseFilter'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noiseFilter)'/%3E%3C/svg%3E");
    opacity: 0.03;
    pointer-events: none;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     HEADER
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1rem 1.5rem;
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border: 1px solid var(--glass-border);
    border-radius: 1.25rem;
    margin-bottom: 1.5rem;
    box-shadow: 
      0 4px 24px rgba(0, 0, 0, 0.2),
      inset 0 1px 0 var(--glass-highlight);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .brand-icon {
    position: relative;
    width: 3.5rem;
    height: 3.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.2), rgba(139, 92, 246, 0.2));
    border: 1px solid rgba(6, 182, 212, 0.3);
    border-radius: 1rem;
    color: var(--cyan);
  }

  .brand-glow {
    position: absolute;
    inset: -4px;
    border: 2px solid rgba(6, 182, 212, 0.4);
    border-radius: 1.125rem;
    animation: glow-pulse 2.5s ease-out infinite;
  }

  @keyframes glow-pulse {
    0% { transform: scale(1); opacity: 1; }
    100% { transform: scale(1.15); opacity: 0; }
  }

  .brand-text h1 {
    font-size: 1.375rem;
    font-weight: 700;
    color: #f8fafc;
    margin: 0;
    letter-spacing: -0.02em;
  }

  .brand-text span {
    display: block;
    font-size: 0.6875rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    margin-top: 0.125rem;
  }

  .header-center {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
  }

  .ha-badge {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--badge-color);
    background: color-mix(in srgb, var(--badge-color) 12%, transparent);
    border: 1px solid color-mix(in srgb, var(--badge-color) 25%, transparent);
    border-radius: 9999px;
    box-shadow: 0 0 20px color-mix(in srgb, var(--badge-color) 20%, transparent);
  }

  .header-right {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .timestamp {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.375rem 0.75rem;
    font-size: 0.75rem;
    color: #64748b;
    background: rgba(30, 41, 59, 0.5);
    border-radius: 0.5rem;
  }

  .toggle-switch {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
  }

  .toggle-switch input { display: none; }

  .track {
    position: relative;
    width: 2.75rem;
    height: 1.5rem;
    background: rgba(71, 85, 105, 0.4);
    border-radius: 9999px;
    transition: all 0.25s ease;
  }

  .toggle-switch input:checked + .track {
    background: rgba(16, 185, 129, 0.4);
  }

  .thumb {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 1.125rem;
    height: 1.125rem;
    background: #94a3b8;
    border-radius: 50%;
    transition: all 0.25s ease;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.2);
  }

  .toggle-switch input:checked + .track .thumb {
    transform: translateX(1.25rem);
    background: var(--emerald);
  }

  .toggle-switch .label {
    font-size: 0.75rem;
    color: #64748b;
  }

  .icon-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 2.5rem;
    height: 2.5rem;
    color: #94a3b8;
    background: rgba(30, 41, 59, 0.5);
    border: 1px solid var(--glass-border);
    border-radius: 0.75rem;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .icon-btn:hover:not(:disabled) {
    color: #f1f5f9;
    background: rgba(51, 65, 85, 0.6);
    border-color: rgba(148, 163, 184, 0.25);
  }

  .icon-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     MAIN CONTENT
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .main {
    position: relative;
  }

  .empty-state, .loading-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 5rem 2rem;
    text-align: center;
  }

  .empty-icon {
    width: 5rem;
    height: 5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 50%;
    color: #64748b;
    margin-bottom: 1.5rem;
  }

  .empty-state h2 {
    font-size: 1.5rem;
    font-weight: 600;
    color: #e2e8f0;
    margin: 0;
  }

  .empty-state p, .loading-state p {
    font-size: 0.9375rem;
    color: #64748b;
    margin: 0.5rem 0 0;
  }

  .cta-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 2rem;
    padding: 0.875rem 1.75rem;
    font-size: 0.9375rem;
    font-weight: 600;
    color: white;
    background: linear-gradient(135deg, var(--cyan), var(--blue));
    border-radius: 0.75rem;
    text-decoration: none;
    transition: all 0.2s ease;
    box-shadow: 0 4px 16px rgba(6, 182, 212, 0.3);
  }

  .cta-btn:hover {
    transform: translateY(-2px);
    box-shadow: 0 6px 24px rgba(6, 182, 212, 0.4);
  }

  .loader {
    color: var(--cyan);
    margin-bottom: 1.5rem;
  }

  .error-banner {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 1rem 1.25rem;
    margin-bottom: 1.5rem;
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid rgba(239, 68, 68, 0.25);
    border-radius: 0.75rem;
    color: var(--rose);
  }

  .error-banner span { flex: 1; font-size: 0.9375rem; }
  .error-banner button { background: none; border: none; color: inherit; cursor: pointer; opacity: 0.7; }
  .error-banner button:hover { opacity: 1; }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     STATS BAR
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .stats-bar {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 2rem;
    padding: 1.25rem 2rem;
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    border: 1px solid var(--glass-border);
    border-radius: 1rem;
    margin-bottom: 1.5rem;
    box-shadow: 0 4px 24px rgba(0, 0, 0, 0.15);
    overflow-x: auto;
  }

  .stat {
    display: flex;
    align-items: center;
    gap: 0.875rem;
    flex-shrink: 0;
  }

  .stat-icon {
    width: 2.75rem;
    height: 2.75rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(6, 182, 212, 0.1);
    border: 1px solid rgba(6, 182, 212, 0.2);
    border-radius: 0.75rem;
    color: var(--cyan);
  }

  .stat-icon.violet { background: rgba(139, 92, 246, 0.1); border-color: rgba(139, 92, 246, 0.2); color: var(--violet); }
  .stat-icon.blue { background: rgba(59, 130, 246, 0.1); border-color: rgba(59, 130, 246, 0.2); color: var(--blue); }
  .stat-icon.amber { background: rgba(245, 158, 11, 0.1); border-color: rgba(245, 158, 11, 0.2); color: var(--amber); }
  .stat-icon.emerald { background: rgba(16, 185, 129, 0.1); border-color: rgba(16, 185, 129, 0.2); color: var(--emerald); }

  .stat-content {
    display: flex;
    flex-direction: column;
  }

  .stat-value {
    font-size: 1.5rem;
    font-weight: 700;
    color: #f1f5f9;
    line-height: 1.1;
  }

  .stat-sub {
    font-size: 0.875rem;
    font-weight: 500;
    color: #64748b;
  }

  .stat-label {
    font-size: 0.6875rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .stat-divider {
    width: 1px;
    height: 3rem;
    background: linear-gradient(180deg, transparent, var(--glass-border), transparent);
    flex-shrink: 0;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     PANORAMA GRID
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .panorama-grid {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    gap: 0;
    align-items: stretch;
  }

  .panorama-card {
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    border: 1px solid var(--glass-border);
    border-radius: 1.25rem;
    overflow: hidden;
    box-shadow: 
      0 4px 32px rgba(0, 0, 0, 0.2),
      inset 0 1px 0 var(--glass-highlight);
    transition: all 0.3s ease;
  }

  .panorama-card:hover {
    border-color: rgba(148, 163, 184, 0.25);
    box-shadow: 0 8px 48px rgba(0, 0, 0, 0.25);
  }

  .panorama-card.primary {
    border-left: 4px solid var(--cyan);
  }

  .panorama-card.secondary {
    border-right: 4px solid var(--violet);
  }

  .card-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.25rem 1.5rem;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.02) 0%, transparent 100%);
    border-bottom: 1px solid var(--glass-border);
  }

  .card-identity {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .card-icon {
    width: 3rem;
    height: 3rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.875rem;
  }

  .card-icon.primary {
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.2), rgba(6, 182, 212, 0.1));
    border: 1px solid rgba(6, 182, 212, 0.3);
    color: var(--cyan);
  }

  .card-icon.secondary {
    background: linear-gradient(135deg, rgba(139, 92, 246, 0.2), rgba(139, 92, 246, 0.1));
    border: 1px solid rgba(139, 92, 246, 0.3);
    color: var(--violet);
  }

  .card-titles {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .card-role {
    font-size: 0.6875rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }

  .card-hostname {
    margin: 0;
    font-size: 1.25rem;
    font-weight: 700;
    color: #f8fafc;
  }

  .hostname-link {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    background: none;
    border: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    padding: 0;
    transition: color 0.2s ease;
  }

  .hostname-link:hover {
    color: var(--cyan);
  }

  .hostname-link :global(svg) {
    opacity: 0;
    transition: opacity 0.2s ease;
  }

  .hostname-link:hover :global(svg) {
    opacity: 1;
  }

  .loading-placeholder {
    color: #64748b;
    font-weight: 500;
  }

  .card-badges {
    display: flex;
    gap: 0.5rem;
  }

  .badge {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.375rem 0.75rem;
    font-size: 0.6875rem;
    font-weight: 600;
    border-radius: 9999px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .badge.ha.active {
    color: var(--emerald);
    background: rgba(16, 185, 129, 0.12);
    border: 1px solid rgba(16, 185, 129, 0.25);
  }

  .badge.ha.passive {
    color: var(--violet);
    background: rgba(139, 92, 246, 0.12);
    border: 1px solid rgba(139, 92, 246, 0.25);
  }

  .badge.type {
    color: #94a3b8;
    background: rgba(148, 163, 184, 0.1);
    border: 1px solid rgba(148, 163, 184, 0.2);
    gap: 0.5rem;
  }

  .ha-status-indicator {
    display: inline-flex;
    align-items: center;
    padding: 0.125rem 0.375rem;
    font-size: 0.625rem;
    font-weight: 700;
    border-radius: 4px;
    margin-left: 0.25rem;
  }

  .ha-status-indicator.active {
    color: #10b981;
    background: rgba(16, 185, 129, 0.15);
    border: 1px solid rgba(16, 185, 129, 0.3);
  }

  .ha-status-indicator.passive {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.15);
    border: 1px solid rgba(239, 68, 68, 0.3);
  }

  .card-loader, .card-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 4rem 2rem;
    color: #64748b;
    gap: 0.75rem;
  }

  .card-empty .empty-sub {
    font-size: 0.75rem;
    color: #475569;
  }

  .card-body {
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  /* Info Section */
  .info-section {
    display: flex;
    flex-direction: column;
    gap: 0.625rem;
  }

  .info-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.625rem 0.875rem;
    background: rgba(30, 41, 59, 0.4);
    border-radius: 0.625rem;
    font-size: 0.8125rem;
  }

  .info-row :global(svg) {
    color: #64748b;
    flex-shrink: 0;
  }

  .info-label {
    color: #64748b;
  }

  .info-value {
    margin-left: auto;
    color: #e2e8f0;
    font-weight: 500;
  }

  .info-value.mono {
    font-family: var(--font-mono);
    font-size: 0.75rem;
  }

  .ip-link {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    margin-left: auto;
    padding: 0.25rem 0.5rem;
    font-family: var(--font-mono);
    font-size: 0.75rem;
    color: var(--cyan);
    background: rgba(6, 182, 212, 0.1);
    border: 1px solid rgba(6, 182, 212, 0.2);
    border-radius: 0.375rem;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .ip-link:hover {
    background: rgba(6, 182, 212, 0.2);
    border-color: rgba(6, 182, 212, 0.4);
  }

  /* Version Section */
  .version-section {
    padding: 1rem;
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.05), rgba(139, 92, 246, 0.05));
    border: 1px solid rgba(148, 163, 184, 0.1);
    border-radius: 0.75rem;
  }

  .version-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    font-size: 0.8125rem;
  }

  .version-row + .version-row {
    margin-top: 0.75rem;
    padding-top: 0.75rem;
    border-top: 1px solid rgba(148, 163, 184, 0.1);
  }

  .version-row :global(svg) {
    color: #64748b;
    flex-shrink: 0;
  }

  .version-label {
    color: #64748b;
  }

  .version-info {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 0.625rem;
  }

  .version-value {
    font-family: var(--font-mono);
    font-size: 0.8125rem;
    font-weight: 600;
    color: #e2e8f0;
  }

  .version-value.uptime {
    font-family: var(--font-sans);
    color: var(--emerald);
  }

  .version-badge {
    padding: 0.25rem 0.5rem;
    font-size: 0.625rem;
    font-weight: 600;
    color: var(--badge-color);
    background: color-mix(in srgb, var(--badge-color) 12%, transparent);
    border: 1px solid color-mix(in srgb, var(--badge-color) 25%, transparent);
    border-radius: 9999px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  /* Resources Section */
  .resources-section {
    padding: 1rem;
    background: rgba(30, 41, 59, 0.3);
    border: 1px solid rgba(148, 163, 184, 0.1);
    border-radius: 0.75rem;
  }

  .resources-section h4 {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0 0 0.875rem;
    font-size: 0.75rem;
    font-weight: 600;
    color: #94a3b8;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .resource-bars {
    display: flex;
    flex-direction: column;
    gap: 0.875rem;
  }

  .resource-bar {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }

  .bar-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 0.75rem;
  }

  .bar-header span {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    color: #94a3b8;
  }

  .bar-track {
    height: 0.5rem;
    background: rgba(71, 85, 105, 0.3);
    border-radius: 9999px;
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 9999px;
    transition: width 0.6s ease;
  }

  .bar-fill.healthy { background: linear-gradient(90deg, #10b981, #34d399); }
  .bar-fill.warning { background: linear-gradient(90deg, #f59e0b, #fbbf24); }
  .bar-fill.critical { background: linear-gradient(90deg, #ef4444, #f87171); }

  /* License Section */
  .license-section {
    padding: 1rem;
    background: rgba(30, 41, 59, 0.3);
    border: 1px solid rgba(148, 163, 184, 0.1);
    border-radius: 0.75rem;
  }

  .license-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
    font-size: 0.75rem;
    color: #94a3b8;
  }

  .license-header :global(svg) {
    color: var(--amber);
  }

  .license-count {
    margin-left: auto;
    font-weight: 700;
    font-size: 0.875rem;
    color: #e2e8f0;
  }

  .license-count.muted {
    color: #64748b;
    font-weight: 500;
  }

  /* Commit Section */
  .commit-section {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.625rem;
  }

  .commit-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 0.875rem;
    background: rgba(30, 41, 59, 0.4);
    border-radius: 0.625rem;
    font-size: 0.75rem;
    color: #94a3b8;
    border: 1px solid transparent;
  }

  .commit-item.pending {
    background: rgba(245, 158, 11, 0.08);
    border-color: rgba(245, 158, 11, 0.2);
  }

  .commit-value {
    margin-left: auto;
    font-weight: 600;
    color: #e2e8f0;
  }

  .commit-value.warning { color: var(--amber); }
  .commit-value.success { color: var(--emerald); }

  /* Objects Section */
  .objects-section {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.625rem;
  }

  .object-stat {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.375rem;
    padding: 0.875rem 0.5rem;
    background: rgba(30, 41, 59, 0.4);
    border-radius: 0.625rem;
    text-align: center;
  }

  .object-stat :global(svg) {
    color: #64748b;
  }

  .object-count {
    font-size: 1.375rem;
    font-weight: 700;
    color: #f1f5f9;
    line-height: 1;
  }

  .object-label {
    font-size: 0.625rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     HA SYNC BRIDGE
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .ha-bridge {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 2rem 1rem;
    position: relative;
  }

  .bridge-hub {
    position: relative;
    width: 5rem;
    height: 5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--hub-color) 12%, var(--glass-bg));
    border: 3px solid var(--hub-color);
    border-radius: 50%;
    color: var(--hub-color);
    box-shadow:
      0 0 40px color-mix(in srgb, var(--hub-color) 30%, transparent),
      inset 0 0 20px color-mix(in srgb, var(--hub-color) 10%, transparent);
  }

  .hub-pulse {
    position: absolute;
    inset: -6px;
    border: 2px solid var(--hub-color);
    border-radius: 50%;
    animation: hub-pulse 2s ease-out infinite;
  }

  @keyframes hub-pulse {
    0% { transform: scale(1); opacity: 0.8; }
    100% { transform: scale(1.3); opacity: 0; }
  }

  .bridge-status {
    margin-top: 1.25rem;
    text-align: center;
  }

  .bridge-label {
    display: block;
    font-size: 0.8125rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }

  .bridge-detail {
    display: block;
    margin-top: 0.25rem;
    font-size: 0.6875rem;
    color: #64748b;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     VERSION COMPARE
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .version-compare {
    margin-top: 1.5rem;
    padding: 1.5rem;
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    border: 1px solid var(--glass-border);
    border-radius: 1rem;
  }

  .compare-header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 1.25rem;
    color: #94a3b8;
  }

  .compare-header h3 {
    margin: 0;
    font-size: 0.9375rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  .compare-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1rem;
  }

  .compare-item {
    padding: 1rem;
    background: rgba(30, 41, 59, 0.4);
    border-radius: 0.75rem;
    text-align: center;
  }

  .compare-label {
    display: block;
    font-size: 0.6875rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-bottom: 0.625rem;
  }

  .compare-value {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
  }

  .compare-value code {
    font-family: var(--font-mono);
    font-size: 0.8125rem;
    font-weight: 600;
    color: #e2e8f0;
  }

  .compare-badge {
    padding: 0.25rem 0.5rem;
    font-size: 0.5625rem;
    font-weight: 600;
    border-radius: 9999px;
    border: 1px solid;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     UTILITIES
     ═══════════════════════════════════════════════════════════════════════════════════ */
  .text-emerald-400 { color: #34d399; }
  .text-amber-400 { color: #fbbf24; }
  .text-rose-400 { color: #f87171; }
  .text-cyan-400 { color: #22d3ee; }

  .spin { animation: spin 1s linear infinite; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }

  /* ═══════════════════════════════════════════════════════════════════════════════════
     RESPONSIVE
     ═══════════════════════════════════════════════════════════════════════════════════ */
  @media (max-width: 1400px) {
    .compare-grid {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  @media (max-width: 1200px) {
    .panorama-grid {
      grid-template-columns: 1fr;
      gap: 1.5rem;
    }

    .ha-bridge {
      flex-direction: row;
      padding: 1rem;
    }

    .bridge-connector {
      width: 3rem;
      height: 4px;
    }

    .bridge-connector.left {
      position: static;
      margin-right: 1rem;
    }

    .bridge-connector.right {
      position: static;
      margin-left: 1rem;
    }

    .bridge-status {
      margin-top: 0;
      margin-left: 1.5rem;
      text-align: left;
    }

    .panorama-card.primary {
      border-left: none;
      border-top: 4px solid var(--cyan);
    }

    .panorama-card.secondary {
      border-right: none;
      border-top: 4px solid var(--violet);
    }
  }

  @media (max-width: 1024px) {
    .stats-bar {
      flex-wrap: wrap;
      justify-content: center;
    }

    .stat-divider {
      display: none;
    }
  }

  @media (max-width: 768px) {
    .dashboard {
      padding: 1rem;
    }

    .header {
      flex-direction: column;
      gap: 1rem;
    }

    .header-center {
      position: static;
      transform: none;
    }

    .brand-text h1 {
      font-size: 1.125rem;
    }

    .brand-text span {
      display: none;
    }

    .compare-grid {
      grid-template-columns: 1fr;
    }

    .commit-section,
    .objects-section {
      grid-template-columns: 1fr;
    }
  }
</style>