<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import type { PageData, RouteParams } from './$types';
  
  // SvelteKit provides these props
  export const data: PageData = {} as PageData;
  export const params: RouteParams = {} as RouteParams;
  import { 
    Database, Loader2, RefreshCw, Search, X, Filter, ChevronDown,
    LayoutGrid, List, LayoutList, Download, ArrowUpDown, Shield,
    Activity, Cpu, HardDrive, Wifi, WifiOff, AlertTriangle, CheckCircle,
    XCircle, Clock, Server, Layers, TrendingUp, BarChart3, Gauge
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { notificationService } from '$lib/stores/notifications';
  import { apiCall, apiClient } from '$lib/api/client';
  import { open } from '@tauri-apps/plugin-shell';
  import FirewallCard from '$lib/components/FirewallCard.svelte';
  import HealthSummary from '$lib/components/HealthSummary.svelte';
  import AnalyticsDashboard from '$lib/components/AnalyticsDashboard.svelte';
  import { fade, fly, slide } from 'svelte/transition';
  import { quintOut, elasticOut } from 'svelte/easing';

  // ═══════════════════════════════════════════════════════════════════════════
  // STATE MANAGEMENT
  // ═══════════════════════════════════════════════════════════════════════════
  
  let healthData: any = null;
  let isLoadingHealth = false;
  let isRefreshing = false;
  let autoRefresh = true;
  let refreshInterval: ReturnType<typeof setInterval> | null = null;
  let lastRefreshTime: Date | null = null;
  
  // Search & Filter State
  let searchQuery = '';
  let showFilters = false;
  let selectedStatus: 'all' | 'healthy' | 'warning' | 'critical' = 'all';
  let selectedConnection: 'all' | 'connected' | 'disconnected' = 'all';
  let selectedHAState: 'all' | 'active' | 'passive' | 'standalone' = 'all';
  let selectedModel: string = 'all';
  let selectedVersion: string = 'all';
  
  // Sorting State
  let sortField: 'hostname' | 'status' | 'cpu' | 'memory' | 'sessions' | 'uptime' = 'hostname';
  let sortDirection: 'asc' | 'desc' = 'asc';
  let showSortMenu = false;
  
  // View Mode State
  type ViewMode = 'grid' | 'list' | 'compact';
  let viewMode: ViewMode = 'grid';
  
  // Analytics State
  let showAnalytics = true;
  let analyticsExpanded = false;

  // ═══════════════════════════════════════════════════════════════════════════
  // LIFECYCLE
  // ═══════════════════════════════════════════════════════════════════════════

  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();

    if ($activeConnection) {
      loadHealthData();
      if (autoRefresh) {
        startAutoRefresh();
      }
    }
    
    // Load saved preferences
    loadPreferences();
  });

  onDestroy(() => {
    stopAutoRefresh();
  });

  $: if ($activeConnection) {
    loadHealthData();
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // DATA LOADING
  // ═══════════════════════════════════════════════════════════════════════════

  async function loadHealthData(isRefresh = false) {
    // Ensure connection is loaded first
    if (!$activeConnection) {
      console.log('[PanoramaInventory] No active connection, ensuring Primary Panorama connection...');
      const connId = await connectionService.ensurePrimaryPanorama();
      if (!connId) {
        console.error('[PanoramaInventory] Failed to ensure Palo Alto connection');
        notificationService.error('No active Palo Alto Panorama connection. Please configure a connection first.');
        if (!isRefresh) {
          isLoadingHealth = false;
        }
        return;
      }
    }
    
    if ((isLoadingHealth && !isRefresh) || (isRefreshing && isRefresh)) return;
    
    if (!isRefresh) {
      isLoadingHealth = true;
    } else {
      isRefreshing = true;
    }
    
    try {
      console.log('[PanoramaInventory] Loading firewall health data...');
      
      // Use direct REST API call
      const data = await apiClient.get('/api/pa/firewall-health') as any;
      
      healthData = data;
      lastRefreshTime = new Date();
      console.log('[PanoramaInventory] Successfully loaded health data');
      console.log('[PanoramaInventory] Total devices:', data?.devices?.length || 0);
      console.log('[PanoramaInventory] Sample device HA data:', 
        data?.devices?.slice(0, 5)?.map((d: any) => ({
          hostname: d.device?.hostname,
          serial: d.device?.serial,
          ha_state: d.device?.ha_state,
          ha_peer: d.device?.ha_peer,
          ha_peer_serial: d.device?.ha_peer_serial,
          hasPeer: !!(d.device?.ha_peer || d.device?.ha_peer_serial)
        }))
      );
    } catch (error: any) {
      console.error('[PanoramaInventory] Failed to load health data:', error);
      const errorMessage = error?.message || error?.error || 'Unknown error';
      
      // Show user-friendly error message
      if (errorMessage.includes('No active Panorama connection')) {
        notificationService.error('No active Panorama connection. Please configure a connection first.');
      } else if (!errorMessage.includes('timeout') && !errorMessage.includes('Request timeout')) {
        notificationService.error(`Health Check Failed: ${errorMessage}`);
      }
      
      // Don't clear existing data on error - keep what we have
      if (!isRefresh && !healthData) {
        healthData = null;
      }
    } finally {
      isLoadingHealth = false;
      isRefreshing = false;
    }
  }

  function startAutoRefresh() {
    if (refreshInterval) clearInterval(refreshInterval);
    refreshInterval = setInterval(() => {
      if ($activeConnection) loadHealthData(true);
    }, 60000);
  }

  function stopAutoRefresh() {
    if (refreshInterval) {
      clearInterval(refreshInterval);
      refreshInterval = null;
    }
  }

  function toggleAutoRefresh() {
    if (autoRefresh) {
      startAutoRefresh();
    } else {
      stopAutoRefresh();
    }
    savePreferences();
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // FILTERING & SORTING
  // ═══════════════════════════════════════════════════════════════════════════

  function matchesSearch(firewall: any, query: string): boolean {
    if (!query || query.trim() === '') return true;
    
    const searchLower = query.toLowerCase().trim();
    const device = firewall.device || {};
    
    const searchFields = [
      device.hostname, device.ip_address, device.model, device.family,
      device.serial, device.ha_state, device.sw_version, device.operational_mode,
      device.threat_version, device.app_version
    ];
    
    return searchFields.some(field => 
      (field || '').toLowerCase().includes(searchLower)
    );
  }

  function matchesFilters(firewall: any): boolean {
    const device = firewall.device || {};
    
    // Status filter
    if (selectedStatus !== 'all' && firewall.status !== selectedStatus) return false;
    
    // Connection filter
    if (selectedConnection === 'connected' && !device.connected) return false;
    if (selectedConnection === 'disconnected' && device.connected) return false;
    
    // HA State filter
    if (selectedHAState !== 'all') {
      const haState = (device.ha_state || '').toLowerCase().trim();
      const hasPeer = !!(device.ha_peer || device.ha_peer_serial);
      
      if (selectedHAState === 'standalone') {
        // Standalone means no HA state AND no peer serial
        if (haState || hasPeer) return false;
      } else if (selectedHAState === 'active' || selectedHAState === 'passive') {
        // Active or Passive - must match exactly
        // If state is missing but peer exists, don't filter it out (it's in HA)
        if (haState && haState !== selectedHAState) return false;
        // If no state but has peer, include it for both active/passive filters
        // (since we don't know which it is)
        const isStandalone = !haState && !hasPeer;
        if (isStandalone) {
          // Filter out standalone devices when looking for active/passive
          return false;
        }
      }
    }
    
    // Model filter
    if (selectedModel !== 'all' && device.model !== selectedModel) return false;
    
    // Version filter
    if (selectedVersion !== 'all' && device.sw_version !== selectedVersion) return false;
    
    return true;
  }

  function sortFirewalls(firewalls: any[]): any[] {
    return [...firewalls].sort((a, b) => {
      let valueA: any, valueB: any;
      
      switch (sortField) {
        case 'hostname':
          valueA = (a.device?.hostname || '').toLowerCase();
          valueB = (b.device?.hostname || '').toLowerCase();
          break;
        case 'status':
          const statusOrder = { critical: 0, warning: 1, healthy: 2 };
          valueA = statusOrder[a.status as keyof typeof statusOrder] ?? 3;
          valueB = statusOrder[b.status as keyof typeof statusOrder] ?? 3;
          break;
        case 'cpu':
          valueA = a.resources?.dataplane_cpu ?? a.resources?.cpu_usage ?? 0;
          valueB = b.resources?.dataplane_cpu ?? b.resources?.cpu_usage ?? 0;
          break;
        case 'memory':
          valueA = a.resources?.memory_usage ?? 0;
          valueB = b.resources?.memory_usage ?? 0;
          break;
        case 'sessions':
          valueA = a.resources?.session_count ?? 0;
          valueB = b.resources?.session_count ?? 0;
          break;
        case 'uptime':
          valueA = parseUptime(a.device?.uptime || '');
          valueB = parseUptime(b.device?.uptime || '');
          break;
        default:
          valueA = (a.device?.hostname || '').toLowerCase();
          valueB = (b.device?.hostname || '').toLowerCase();
      }
      
      if (valueA < valueB) return sortDirection === 'asc' ? -1 : 1;
      if (valueA > valueB) return sortDirection === 'asc' ? 1 : -1;
      return 0;
    });
  }

  function parseUptime(uptime: string): number {
    if (!uptime) return 0;
    const days = uptime.match(/(\d+)\s*days?/i);
    const hours = uptime.match(/(\d+)\s*hours?/i);
    const minutes = uptime.match(/(\d+)\s*min/i);
    return (parseInt(days?.[1] || '0') * 24 * 60) + 
           (parseInt(hours?.[1] || '0') * 60) + 
           parseInt(minutes?.[1] || '0');
  }

  function toggleSort(field: typeof sortField) {
    if (sortField === field) {
      sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
    } else {
      sortField = field;
      sortDirection = 'asc';
    }
    showSortMenu = false;
    savePreferences();
  }

  function clearFilters() {
    selectedStatus = 'all';
    selectedConnection = 'all';
    selectedHAState = 'all';
    selectedModel = 'all';
    selectedVersion = 'all';
    searchQuery = '';
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // COMPUTED VALUES
  // ═══════════════════════════════════════════════════════════════════════════

  $: filteredFirewalls = sortFirewalls(
    (healthData?.devices || [])
      .filter((fw: any) => matchesSearch(fw, searchQuery))
      .filter((fw: any) => matchesFilters(fw))
  );

  $: uniqueModels = [...new Set((healthData?.devices || []).map((fw: any) => fw.device?.model).filter(Boolean))].sort();
  $: uniqueVersions = [...new Set((healthData?.devices || []).map((fw: any) => fw.device?.sw_version).filter(Boolean))].sort();
  
  $: activeFiltersCount = [
    selectedStatus !== 'all',
    selectedConnection !== 'all',
    selectedHAState !== 'all',
    selectedModel !== 'all',
    selectedVersion !== 'all'
  ].filter(Boolean).length;

  $: fleetMetrics = calculateFleetMetrics(healthData?.devices || []);

  function calculateFleetMetrics(firewalls: any[]) {
    if (!firewalls.length) return null;
    
    const connected = firewalls.filter(fw => fw.device?.connected);
    const withResources = firewalls.filter(fw => fw.resources);
    
    const avgCpu = withResources.reduce((sum, fw) => 
      sum + (fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0), 0) / (withResources.length || 1);
    
    const avgMemory = withResources.reduce((sum, fw) => 
      sum + (fw.resources?.memory_usage ?? 0), 0) / (withResources.length || 1);
    
    const totalSessions = withResources.reduce((sum, fw) => 
      sum + (fw.resources?.session_count ?? 0), 0);
    
    const maxSessions = withResources.reduce((sum, fw) => 
      sum + (fw.resources?.session_max ?? 0), 0);
    
    // Improved HA state detection:
    // 1. Check ha_state field (Active/Passive) - case-insensitive
    // 2. If ha_state is missing but ha_peer/ha_peer_serial exists, device is in HA (not standalone)
    // 3. Only count as standalone if no HA state AND no peer serial
    const haActive = firewalls.filter(fw => {
      const haState = (fw.device?.ha_state || '').toLowerCase().trim();
      return haState === 'active';
    }).length;
    
    const haPassive = firewalls.filter(fw => {
      const haState = (fw.device?.ha_state || '').toLowerCase().trim();
      return haState === 'passive';
    }).length;
    
    // Count devices with peer serials but missing/empty state
    // These are in HA but we don't know the state - distribute evenly between active/passive
    const haWithPeerButNoState = firewalls.filter(fw => {
      const haState = (fw.device?.ha_state || '').toLowerCase().trim();
      const hasPeer = !!(fw.device?.ha_peer || fw.device?.ha_peer_serial);
      return !haState && hasPeer;
    }).length;
    
    // Standalone = no HA state AND no peer serial
    const standalone = firewalls.filter(fw => {
      const haState = (fw.device?.ha_state || '').toLowerCase().trim();
      const hasPeer = !!(fw.device?.ha_peer || fw.device?.ha_peer_serial);
      return !haState && !hasPeer;
    }).length;
    
    // Distribute devices with peer but no state evenly between active and passive
    const inferredActive = Math.floor(haWithPeerButNoState / 2);
    const inferredPassive = haWithPeerButNoState - inferredActive;
    
    // Debug logging
    console.log('[calculateFleetMetrics] HA State Analysis:', {
      total: firewalls.length,
      haActive,
      haPassive,
      haWithPeerButNoState,
      inferredActive,
      inferredPassive,
      standalone,
      finalActive: haActive + inferredActive,
      finalPassive: haPassive + inferredPassive,
      sampleDevices: firewalls.slice(0, 5).map(fw => ({
        hostname: fw.device?.hostname,
        serial: fw.device?.serial,
        ha_state: fw.device?.ha_state,
        ha_peer: fw.device?.ha_peer,
        ha_peer_serial: fw.device?.ha_peer_serial,
        hasPeer: !!(fw.device?.ha_peer || fw.device?.ha_peer_serial),
        isActive: (fw.device?.ha_state || '').toLowerCase().trim() === 'active',
        isPassive: (fw.device?.ha_state || '').toLowerCase().trim() === 'passive',
        isStandalone: !(fw.device?.ha_state || '').toLowerCase().trim() && !(fw.device?.ha_peer || fw.device?.ha_peer_serial)
      }))
    });
    
    const versionDistribution = firewalls.reduce((acc: Record<string, number>, fw) => {
      const ver = fw.device?.sw_version || 'Unknown';
      acc[ver] = (acc[ver] || 0) + 1;
      return acc;
    }, {});
    
    const modelDistribution = firewalls.reduce((acc: Record<string, number>, fw) => {
      const model = fw.device?.model || 'Unknown';
      acc[model] = (acc[model] || 0) + 1;
      return acc;
    }, {});
    
    return {
      total: firewalls.length,
      connected: connected.length,
      disconnected: firewalls.length - connected.length,
      avgCpu,
      avgMemory,
      totalSessions,
      maxSessions,
      sessionUtilization: maxSessions > 0 ? (totalSessions / maxSessions) * 100 : 0,
      haActive: haActive + inferredActive,
      haPassive: haPassive + inferredPassive,
      standalone,
      versionDistribution,
      modelDistribution
    };
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // EXPORT FUNCTIONALITY
  // ═══════════════════════════════════════════════════════════════════════════

  function exportToCSV() {
    if (!filteredFirewalls.length) return;
    
    const headers = [
      'Hostname', 'IP Address', 'Model', 'Family', 'Serial', 'Version',
      'Status', 'Connected', 'HA State', 'CPU %', 'Memory %', 'Disk %',
      'Sessions', 'Max Sessions', 'Uptime', 'Threat Version', 'App Version',
      'Last Updated'
    ];
    
    const rows = filteredFirewalls.map(fw => [
      fw.device?.hostname || '',
      fw.device?.ip_address || '',
      fw.device?.model || '',
      fw.device?.family || '',
      fw.device?.serial || '',
      fw.device?.sw_version || '',
      fw.status || '',
      fw.device?.connected ? 'Yes' : 'No',
      fw.device?.ha_state || 'N/A',
      (fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0).toFixed(1),
      (fw.resources?.memory_usage ?? 0).toFixed(1),
      (fw.resources?.disk_usage ?? 0).toFixed(1),
      fw.resources?.session_count ?? 0,
      fw.resources?.session_max ?? 0,
      fw.device?.uptime || '',
      fw.device?.threat_version || '',
      fw.device?.app_version || '',
      fw.last_updated || ''
    ]);
    
    const csvContent = [headers, ...rows]
      .map(row => row.map(cell => `"${String(cell).replace(/"/g, '""')}"`).join(','))
      .join('\n');
    
    downloadFile(csvContent, 'panorama-inventory.csv', 'text/csv');
    notificationService.success('Inventory exported to CSV');
  }

  function exportToJSON() {
    if (!filteredFirewalls.length) return;
    
    const exportData = {
      exported_at: new Date().toISOString(),
      total_devices: filteredFirewalls.length,
      summary: healthData ? {
        total_devices: healthData.total_devices,
        healthy_devices: healthData.healthy_devices,
        warning_devices: healthData.warning_devices,
        critical_devices: healthData.critical_devices
      } : null,
      fleet_metrics: fleetMetrics,
      devices: filteredFirewalls
    };
    
    const jsonContent = JSON.stringify(exportData, null, 2);
    downloadFile(jsonContent, 'panorama-inventory.json', 'application/json');
    notificationService.success('Inventory exported to JSON');
  }

  function downloadFile(content: string, filename: string, mimeType: string) {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // PREFERENCES
  // ═══════════════════════════════════════════════════════════════════════════

  function savePreferences() {
    try {
      localStorage.setItem('panorama-inventory-prefs', JSON.stringify({
        viewMode,
        autoRefresh,
        showAnalytics,
        sortField,
        sortDirection
      }));
    } catch (e) {
      console.warn('Failed to save preferences:', e);
    }
  }

  function loadPreferences() {
    try {
      const prefs = localStorage.getItem('panorama-inventory-prefs');
      if (prefs) {
        const parsed = JSON.parse(prefs);
        viewMode = parsed.viewMode || 'grid';
        autoRefresh = parsed.autoRefresh ?? true;
        showAnalytics = parsed.showAnalytics ?? true;
        sortField = parsed.sortField || 'hostname';
        sortDirection = parsed.sortDirection || 'asc';
      }
    } catch (e) {
      console.warn('Failed to load preferences:', e);
    }
  }

  function setViewMode(mode: ViewMode) {
    viewMode = mode;
    savePreferences();
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════

  function formatRelativeTime(date: Date | null): string {
    if (!date) return 'Never';
    const seconds = Math.floor((new Date().getTime() - date.getTime()) / 1000);
    if (seconds < 60) return 'Just now';
    if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
    return `${Math.floor(seconds / 3600)}h ago`;
  }

  const sortOptions = [
    { field: 'hostname' as const, label: 'Hostname', icon: Server },
    { field: 'status' as const, label: 'Status', icon: Activity },
    { field: 'cpu' as const, label: 'CPU Usage', icon: Cpu },
    { field: 'memory' as const, label: 'Memory Usage', icon: HardDrive },
    { field: 'sessions' as const, label: 'Sessions', icon: Layers },
    { field: 'uptime' as const, label: 'Uptime', icon: Clock }
  ];
</script>

<svelte:head>
  <title>Panorama Inventory - PA-CNTRL</title>
</svelte:head>

<div class="panorama-inventory">
  <!-- ═══════════════════════════════════════════════════════════════════════ -->
  <!-- HEADER -->
  <!-- ═══════════════════════════════════════════════════════════════════════ -->
  <header class="page-header" in:fly={{ y: -20, duration: 400, easing: quintOut }}>
    <div class="header-content">
      <div class="header-title">
        <div class="title-icon">
          <Shield class="w-8 h-8" />
        </div>
        <div>
          <h1>Panorama Inventory</h1>
          <p class="header-subtitle">
            Real-time fleet monitoring and analytics
            {#if lastRefreshTime}
              <span class="refresh-indicator">
                <span class="pulse-dot"></span>
                Updated {formatRelativeTime(lastRefreshTime)}
              </span>
            {/if}
          </p>
        </div>
      </div>
      
      <div class="header-actions">
        <!-- View Mode Toggle -->
        <div class="view-mode-toggle">
          <button 
            class="view-btn" 
            class:active={viewMode === 'grid'}
            on:click={() => setViewMode('grid')}
            title="Grid View"
          >
            <LayoutGrid class="w-4 h-4" />
          </button>
          <button 
            class="view-btn" 
            class:active={viewMode === 'list'}
            on:click={() => setViewMode('list')}
            title="List View"
          >
            <List class="w-4 h-4" />
          </button>
          <button 
            class="view-btn" 
            class:active={viewMode === 'compact'}
            on:click={() => setViewMode('compact')}
            title="Compact View"
          >
            <LayoutList class="w-4 h-4" />
          </button>
        </div>

        <!-- Export Menu -->
        <div class="dropdown-container">
          <button class="action-btn" title="Export">
            <Download class="w-4 h-4" />
            <span>Export</span>
            <ChevronDown class="w-3 h-3" />
          </button>
          <div class="dropdown-menu">
            <button on:click={exportToCSV}>Export as CSV</button>
            <button on:click={exportToJSON}>Export as JSON</button>
          </div>
        </div>

        <!-- Auto-refresh Toggle -->
        <label class="auto-refresh-toggle" for="auto-refresh-checkbox">
          <input id="auto-refresh-checkbox" type="checkbox" bind:checked={autoRefresh} on:change={toggleAutoRefresh} />
          <span class="toggle-track">
            <span class="toggle-thumb"></span>
          </span>
          <span class="toggle-label">Auto-refresh</span>
        </label>

        <!-- Refresh Button -->
        <button
          on:click={() => loadHealthData(true)}
          disabled={isLoadingHealth || isRefreshing}
          class="refresh-btn"
          class:refreshing={isRefreshing}
        >
          <RefreshCw class="w-4 h-4 {isRefreshing ? 'animate-spin' : ''}" />
          <span>{isRefreshing ? 'Refreshing...' : 'Refresh'}</span>
        </button>
      </div>
    </div>
  </header>

  {#if !$activeConnection}
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- NO CONNECTION STATE -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <div class="empty-state" in:fade={{ duration: 300 }}>
      <div class="empty-state-icon">
        <Database class="w-12 h-12" />
      </div>
      <h2>No Active Connection</h2>
      <p>Connect to Panorama to view inventory data and fleet analytics</p>
      <a href="/admin/api/palo-alto" class="primary-btn">
        Configure Connection
      </a>
    </div>
  {:else if isLoadingHealth && !healthData}
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- LOADING STATE -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <div class="loading-state" in:fade={{ duration: 300 }}>
      <div class="loading-spinner">
        <Loader2 class="w-10 h-10 animate-spin" />
      </div>
      <h2>Loading Panorama Inventory</h2>
      <p>Fetching device data and health metrics...</p>
      <div class="loading-progress">
        <div class="progress-bar"></div>
      </div>
    </div>
  {:else if healthData}
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- MAIN CONTENT -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <div class="inventory-content" class:refreshing={isRefreshing}>
      <!-- Health Summary Cards -->
      <section class="summary-section" in:fly={{ y: 20, duration: 400, delay: 100 }}>
        <HealthSummary {healthData} {fleetMetrics} />
      </section>

      <!-- Analytics Dashboard (Collapsible) -->
      {#if showAnalytics && fleetMetrics}
        <section class="analytics-section" in:fly={{ y: 20, duration: 400, delay: 200 }}>
          <div class="section-header">
            <h2>
              <BarChart3 class="w-5 h-5" />
              Fleet Analytics
            </h2>
            <button 
              class="collapse-btn"
              on:click={() => analyticsExpanded = !analyticsExpanded}
            >
              <ChevronDown class="w-4 h-4 {analyticsExpanded ? 'rotate-180' : ''}" />
            </button>
          </div>
          {#if analyticsExpanded}
            <div transition:slide={{ duration: 300 }}>
              <AnalyticsDashboard {fleetMetrics} firewalls={healthData.devices || []} />
            </div>
          {/if}
        </section>
      {/if}

      <!-- Devices Section -->
      <section class="devices-section" in:fly={{ y: 20, duration: 400, delay: 300 }}>
        <div class="section-header">
          <h2>
            <Server class="w-5 h-5" />
            Managed Devices
            <span class="device-count">{filteredFirewalls.length}</span>
          </h2>
        </div>

        <!-- Search & Filter Bar -->
        <div class="toolbar">
          <div class="search-container">
            <Search class="search-icon" />
            <input
              type="text"
              bind:value={searchQuery}
              placeholder="Search by hostname, IP, model, serial, version..."
              class="search-input"
            />
            {#if searchQuery}
              <button class="clear-search" on:click={() => searchQuery = ''}>
                <X class="w-4 h-4" />
              </button>
            {/if}
          </div>

          <div class="toolbar-actions">
            <!-- Filter Toggle -->
            <button 
              class="filter-btn"
              class:active={showFilters}
              on:click={() => showFilters = !showFilters}
            >
              <Filter class="w-4 h-4" />
              <span>Filters</span>
              {#if activeFiltersCount > 0}
                <span class="filter-badge">{activeFiltersCount}</span>
              {/if}
            </button>

            <!-- Sort Dropdown -->
            <div class="sort-dropdown">
              <button 
                class="sort-btn"
                on:click={() => showSortMenu = !showSortMenu}
              >
                <ArrowUpDown class="w-4 h-4" />
                <span>Sort</span>
                <ChevronDown class="w-3 h-3" />
              </button>
              {#if showSortMenu}
                <div class="sort-menu" transition:fade={{ duration: 150 }}>
                  {#each sortOptions as option}
                    <button 
                      class="sort-option"
                      class:active={sortField === option.field}
                      on:click={() => toggleSort(option.field)}
                    >
                      <svelte:component this={option.icon} class="w-4 h-4" />
                      <span>{option.label}</span>
                      {#if sortField === option.field}
                        <span class="sort-direction">
                          {sortDirection === 'asc' ? '↑' : '↓'}
                        </span>
                      {/if}
                    </button>
                  {/each}
                </div>
              {/if}
            </div>
          </div>
        </div>

        <!-- Filter Panel -->
        {#if showFilters}
          <div class="filter-panel" transition:slide={{ duration: 200 }}>
            <div class="filter-grid">
              <div class="filter-group">
                <label for="status-select">Status</label>
                <select id="status-select" bind:value={selectedStatus}>
                  <option value="all">All Statuses</option>
                  <option value="healthy">Healthy</option>
                  <option value="warning">Warning</option>
                  <option value="critical">Critical</option>
                </select>
              </div>

              <div class="filter-group">
                <label for="connection-select">Connection</label>
                <select id="connection-select" bind:value={selectedConnection}>
                  <option value="all">All</option>
                  <option value="connected">Connected</option>
                  <option value="disconnected">Disconnected</option>
                </select>
              </div>

              <div class="filter-group">
                <label for="ha-state-select">HA State</label>
                <select id="ha-state-select" bind:value={selectedHAState}>
                  <option value="all">All</option>
                  <option value="active">Active</option>
                  <option value="passive">Passive</option>
                  <option value="standalone">Standalone</option>
                </select>
              </div>

              <div class="filter-group">
                <label for="model-select">Model</label>
                <select id="model-select" bind:value={selectedModel}>
                  <option value="all">All Models</option>
                  {#each uniqueModels as model}
                    <option value={model}>{model}</option>
                  {/each}
                </select>
              </div>

              <div class="filter-group">
                <label for="version-select">Version</label>
                <select id="version-select" bind:value={selectedVersion}>
                  <option value="all">All Versions</option>
                  {#each uniqueVersions as version}
                    <option value={version}>{version}</option>
                  {/each}
                </select>
              </div>
            </div>

            {#if activeFiltersCount > 0}
              <button class="clear-filters-btn" on:click={clearFilters}>
                <X class="w-4 h-4" />
                Clear all filters
              </button>
            {/if}
          </div>
        {/if}

        <!-- Results Info -->
        {#if searchQuery || activeFiltersCount > 0}
          <div class="results-info">
            Showing {filteredFirewalls.length} of {healthData.devices?.length || 0} devices
          </div>
        {/if}

        <!-- Device Grid/List -->
        <div 
          class="devices-container"
          class:grid-view={viewMode === 'grid'}
          class:list-view={viewMode === 'list'}
          class:compact-view={viewMode === 'compact'}
        >
          {#if filteredFirewalls.length > 0}
            {#each filteredFirewalls as firewall, index (firewall.device.serial)}
              <div 
                class="firewall-wrapper"
                in:fly={{ y: 20, duration: 300, delay: Math.min(index * 50, 500) }}
              >
                <FirewallCard {firewall} {viewMode} />
              </div>
            {/each}
          {:else if searchQuery || activeFiltersCount > 0}
            <div class="no-results">
              <Search class="w-12 h-12" />
              <h3>No devices match your filters</h3>
              <p>Try adjusting your search or filter criteria</p>
              <button class="secondary-btn" on:click={clearFilters}>
                Clear filters
              </button>
            </div>
          {/if}
        </div>
      </section>
    </div>
  {/if}
</div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* CSS VARIABLES & BASE */
  /* ═══════════════════════════════════════════════════════════════════════════ */
  
  .panorama-inventory {
    --gradient-cyan: linear-gradient(135deg, #06b6d4 0%, #0891b2 100%);
    --gradient-green: linear-gradient(135deg, #10b981 0%, #059669 100%);
    --gradient-orange: linear-gradient(135deg, #f59e0b 0%, #d97706 100%);
    --gradient-red: linear-gradient(135deg, #ef4444 0%, #dc2626 100%);
    --gradient-purple: linear-gradient(135deg, #8b5cf6 0%, #7c3aed 100%);
    
    --glass-bg: rgba(17, 24, 39, 0.7);
    --glass-border: rgba(75, 85, 99, 0.4);
    --glass-hover: rgba(31, 41, 55, 0.8);
    
    min-height: 100vh;
    padding: 1.5rem;
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* HEADER */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .page-header {
    @apply mb-6;
  }

  .header-content {
    @apply flex items-center justify-between flex-wrap gap-4;
  }

  .header-title {
    @apply flex items-center gap-4;
  }

  .title-icon {
    @apply w-14 h-14 rounded-2xl flex items-center justify-center text-white;
    background: var(--gradient-cyan);
    box-shadow: 0 4px 20px rgba(6, 182, 212, 0.3);
  }

  .header-title h1 {
    @apply text-3xl font-bold text-white m-0;
    letter-spacing: -0.02em;
  }

  .header-subtitle {
    @apply text-ghost-muted text-sm mt-1 flex items-center gap-3;
  }

  .refresh-indicator {
    @apply flex items-center gap-2 text-xs px-2 py-1 rounded-full;
    background: rgba(16, 185, 129, 0.1);
    color: #10b981;
  }

  .pulse-dot {
    @apply w-2 h-2 rounded-full;
    background: #10b981;
    animation: pulse 2s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; transform: scale(1); }
    50% { opacity: 0.5; transform: scale(0.8); }
  }

  .header-actions {
    @apply flex items-center gap-3 flex-wrap;
  }

  /* View Mode Toggle */
  .view-mode-toggle {
    @apply flex rounded-lg overflow-hidden;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  .view-btn {
    @apply p-2.5 text-ghost-muted hover:text-white transition-all;
    background: transparent;
  }

  .view-btn.active {
    @apply text-white;
    background: rgba(6, 182, 212, 0.2);
  }

  /* Action Button */
  .action-btn {
    @apply flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm font-medium;
    @apply text-ghost-muted hover:text-white transition-all;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  .dropdown-container {
    @apply relative;
  }

  .dropdown-container:hover .dropdown-menu,
  .dropdown-container:focus-within .dropdown-menu {
    @apply opacity-100 visible translate-y-0;
  }

  .dropdown-menu {
    @apply absolute right-0 top-full mt-2 py-2 rounded-lg min-w-[160px] z-50;
    @apply opacity-0 invisible translate-y-2 transition-all duration-200;
    background: rgba(17, 24, 39, 0.95);
    border: 1px solid var(--glass-border);
    backdrop-filter: blur(12px);
  }

  .dropdown-menu button {
    @apply w-full px-4 py-2 text-left text-sm text-ghost-muted hover:text-white;
    @apply hover:bg-white/5 transition-colors;
  }

  /* Auto-refresh Toggle */
  .auto-refresh-toggle {
    @apply flex items-center gap-3 cursor-pointer select-none;
  }

  .auto-refresh-toggle input {
    @apply hidden;
  }

  .toggle-track {
    @apply relative w-10 h-5 rounded-full transition-colors;
    background: rgba(75, 85, 99, 0.5);
  }

  .auto-refresh-toggle input:checked + .toggle-track {
    background: rgba(6, 182, 212, 0.5);
  }

  .toggle-thumb {
    @apply absolute top-0.5 left-0.5 w-4 h-4 rounded-full transition-transform;
    background: #94a3b8;
  }

  .auto-refresh-toggle input:checked + .toggle-track .toggle-thumb {
    @apply translate-x-5;
    background: #06b6d4;
  }

  .toggle-label {
    @apply text-sm text-ghost-muted;
  }

  /* Refresh Button */
  .refresh-btn {
    @apply flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm font-medium;
    @apply text-white transition-all;
    background: var(--gradient-cyan);
    box-shadow: 0 4px 15px rgba(6, 182, 212, 0.3);
  }

  .refresh-btn:hover:not(:disabled) {
    transform: translateY(-1px);
    box-shadow: 0 6px 20px rgba(6, 182, 212, 0.4);
  }

  .refresh-btn:disabled {
    @apply opacity-70 cursor-not-allowed;
  }


  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* EMPTY & LOADING STATES */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .empty-state,
  .loading-state {
    @apply flex flex-col items-center justify-center text-center py-20;
  }

  .empty-state-icon,
  .loading-spinner {
    @apply w-24 h-24 rounded-3xl flex items-center justify-center mb-6;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  .empty-state-icon {
    @apply text-ghost-muted;
  }

  .loading-spinner {
    @apply text-neon-cyan;
  }

  .empty-state h2,
  .loading-state h2 {
    @apply text-2xl font-bold text-white mb-2;
  }

  .empty-state p,
  .loading-state p {
    @apply text-ghost-muted mb-6;
  }

  .primary-btn {
    @apply inline-flex items-center gap-2 px-6 py-3 rounded-xl text-sm font-semibold text-white;
    background: var(--gradient-cyan);
    box-shadow: 0 4px 15px rgba(6, 182, 212, 0.3);
    text-decoration: none;
  }

  .loading-progress {
    @apply w-64 h-1 rounded-full overflow-hidden;
    background: rgba(75, 85, 99, 0.3);
  }

  .progress-bar {
    @apply h-full rounded-full;
    background: var(--gradient-cyan);
    animation: progress 2s ease-in-out infinite;
  }

  @keyframes progress {
    0% { width: 0%; margin-left: 0%; }
    50% { width: 60%; margin-left: 20%; }
    100% { width: 0%; margin-left: 100%; }
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* MAIN CONTENT */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .inventory-content {
    @apply space-y-6 transition-opacity duration-300;
  }

  .inventory-content.refreshing {
    @apply opacity-75;
  }

  .section-header {
    @apply flex items-center justify-between mb-4;
  }

  .section-header h2 {
    @apply flex items-center gap-3 text-xl font-semibold text-white m-0;
  }

  .device-count {
    @apply text-sm font-normal px-2.5 py-0.5 rounded-full;
    background: rgba(6, 182, 212, 0.2);
    color: #06b6d4;
  }

  .collapse-btn {
    @apply p-2 rounded-lg text-ghost-muted hover:text-white transition-all;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }


  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* TOOLBAR */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .toolbar {
    @apply flex items-center gap-4 flex-wrap mb-4;
  }

  .search-container {
    @apply relative flex-1 min-w-[280px];
  }


  .search-input {
    @apply w-full pl-12 pr-12 py-3 rounded-xl text-white placeholder-ghost-muted;
    @apply focus:outline-none focus:ring-2 focus:ring-neon-cyan/50;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  .clear-search {
    @apply absolute right-4 top-1/2 -translate-y-1/2 p-1 rounded-full;
    @apply text-ghost-muted hover:text-white hover:bg-white/10 transition-all;
  }

  .toolbar-actions {
    @apply flex items-center gap-3;
  }

  .filter-btn,
  .sort-btn {
    @apply flex items-center gap-2 px-4 py-3 rounded-xl text-sm font-medium;
    @apply text-ghost-muted hover:text-white transition-all;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  .filter-btn.active {
    @apply text-white;
    border-color: #06b6d4;
    background: rgba(6, 182, 212, 0.1);
  }

  .filter-badge {
    @apply text-xs px-1.5 py-0.5 rounded-full font-semibold;
    background: #06b6d4;
    color: white;
  }

  .sort-dropdown {
    @apply relative;
  }

  .sort-menu {
    @apply absolute right-0 top-full mt-2 py-2 rounded-xl min-w-[180px] z-50;
    background: rgba(17, 24, 39, 0.95);
    border: 1px solid var(--glass-border);
    backdrop-filter: blur(12px);
  }

  .sort-option {
    @apply flex items-center gap-3 w-full px-4 py-2.5 text-left text-sm;
    @apply text-ghost-muted hover:text-white hover:bg-white/5 transition-colors;
  }

  .sort-option.active {
    @apply text-neon-cyan;
  }

  .sort-direction {
    @apply ml-auto font-bold;
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* FILTER PANEL */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .filter-panel {
    @apply p-4 rounded-xl mb-4;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  .filter-grid {
    @apply grid grid-cols-2 md:grid-cols-3 lg:grid-cols-5 gap-4;
  }

  .filter-group {
    @apply flex flex-col gap-2;
  }

  .filter-group label {
    @apply text-xs font-medium text-ghost-muted uppercase tracking-wider;
  }

  .filter-group select {
    @apply w-full px-3 py-2.5 rounded-lg text-sm text-white;
    @apply focus:outline-none focus:ring-2 focus:ring-neon-cyan/50;
    background: rgba(31, 41, 55, 0.8);
    border: 1px solid var(--glass-border);
  }

  .clear-filters-btn {
    @apply flex items-center gap-2 mt-4 px-4 py-2 rounded-lg text-sm;
    @apply text-ghost-muted hover:text-white transition-colors;
    background: rgba(239, 68, 68, 0.1);
  }

  .results-info {
    @apply text-sm text-ghost-muted mb-4;
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* DEVICE GRID */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .devices-container {
    @apply gap-4;
  }

  .devices-container.grid-view {
    @apply grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3;
  }

  .devices-container.list-view {
    @apply flex flex-col;
  }

  .devices-container.compact-view {
    @apply grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-3;
  }

  .firewall-wrapper {
    @apply transition-all duration-200;
  }

  .no-results {
    @apply col-span-full flex flex-col items-center justify-center py-16 text-center;
    @apply text-ghost-muted;
  }

  .no-results h3 {
    @apply text-lg font-semibold text-white mt-4 mb-2;
  }

  .no-results p {
    @apply mb-4;
  }

  .secondary-btn {
    @apply px-4 py-2 rounded-lg text-sm font-medium;
    @apply text-white hover:bg-white/10 transition-colors;
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* RESPONSIVE */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  @media (max-width: 768px) {
    .header-content {
      @apply flex-col items-start;
    }

    .header-actions {
      @apply w-full justify-between;
    }

    .search-container {
      @apply min-w-full;
    }

    .toolbar {
      @apply flex-col items-stretch;
    }

    .toolbar-actions {
      @apply justify-between;
    }
  }
</style>
