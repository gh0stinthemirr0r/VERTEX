<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    Route, 
    Network, 
    AlertTriangle,
    RefreshCw,
    TrendingUp,
    TrendingDown,
    Activity,
    GitBranch,
    Shield,
    Download,
    Filter,
    Search,
    Eye,
    EyeOff,
    Clock,
    CheckCircle,
    XCircle,
    Info,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    Zap,
    Layers,
    Globe,
    Server,
    Settings,
    Bell,
    AlertCircle,
    CheckCircle2,
    History,
    FileText,
    BarChart3,
    PieChart,
    Map,
    Wifi,
    WifiOff,
    ArrowUpRight,
    ArrowDownRight,
    ArrowRight,
    Copy,
    ExternalLink,
    MoreVertical,
    Pause,
    Play,
    RotateCcw,
    SlidersHorizontal,
    Target,
    Cpu,
    HardDrive,
    Radio,
    Bookmark,
    Tag,
    Calendar,
    Timer
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall, apiClient } from '$lib/api/client';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';

  // ============================================================================
  // TYPE DEFINITIONS
  // ============================================================================
  
  type TabId = 'overview' | 'routes' | 'bgp' | 'ospf' | 'topology' | 'drift' | 'flaps' | 'alerts' | 'trends';
  type SortDirection = 'asc' | 'desc';
  type AlertSeverity = 'info' | 'warning' | 'critical' | 'emergency';
  type ViewMode = 'table' | 'cards' | 'compact';

  interface SortConfig {
    column: string;
    direction: SortDirection;
  }

  interface FilterConfig {
    protocol: string[];
    severity: string[];
    status: string[];
    virtualRouter: string;
    searchQuery: string;
  }

  // ============================================================================
  // STATE MANAGEMENT
  // ============================================================================
  
  // Core data
  let devices: any[] = [];
  let availableDevices: any[] = [];
  let routingAnalysis: any = null;
  
  // UI state
  let loading = false;
  let refreshing = false;
  let activeTab: TabId = 'overview';
  let selectedDevice: string | null = null;
  let selectedRoute: any = null;
  let selectedBgpPeer: any = null;
  let selectedOspfNeighbor: any = null;
  let showTopology = true;
  let isAutoRefreshEnabled = false;
  let autoRefreshInterval = 60; // seconds
  let autoRefreshTimer: NodeJS.Timeout | null = null;
  let lastRefreshTime: Date | null = null;
  let viewMode: ViewMode = 'table';
  let showFilters = false;
  let showExportMenu = false;
  let expandedDevices: Set<string> = new Set();
  let showSettingsPanel = false;
  let notificationCount = 0;

  // Sorting
  let routeSortConfig: SortConfig = { column: 'destination', direction: 'asc' };
  let bgpSortConfig: SortConfig = { column: 'peer', direction: 'asc' };
  let ospfSortConfig: SortConfig = { column: 'neighbor_id', direction: 'asc' };
  let driftSortConfig: SortConfig = { column: 'severity', direction: 'desc' };
  let flapSortConfig: SortConfig = { column: 'flap_count', direction: 'desc' };

  // Filtering
  let filterConfig: FilterConfig = {
    protocol: [],
    severity: [],
    status: [],
    virtualRouter: '',
    searchQuery: ''
  };

  // Pagination
  let currentPage = 1;
  let pageSize = 50;
  let pageSizeOptions = [25, 50, 100, 250, 500];

  // Comparison mode
  let comparisonMode = false;
  let comparisonSnapshot: any = null;

  // Tab definitions
  const tabs = [
    { id: 'overview' as const, label: 'Overview', icon: BarChart3 },
    { id: 'routes' as const, label: 'Routes', icon: Route },
    { id: 'bgp' as const, label: 'BGP', icon: GitBranch },
    { id: 'ospf' as const, label: 'OSPF', icon: Radio },
    { id: 'topology' as const, label: 'Topology', icon: Map },
    { id: 'drift' as const, label: 'Drift', icon: Target },
    { id: 'flaps' as const, label: 'Flaps', icon: Activity }
  ];

  // Helper functions for filtering
  function countEstablishedBgp(neighbors: any[]): number {
    return neighbors.filter((n: any) => n.state?.toLowerCase() === 'established').length;
  }

  function countDownBgp(neighbors: any[]): number {
    return neighbors.filter((n: any) => n.state?.toLowerCase() !== 'established').length;
  }

  function countFullOspf(neighbors: any[]): number {
    return neighbors.filter((n: any) => n.state?.toLowerCase() === 'full').length;
  }

  function countOtherOspf(neighbors: any[]): number {
    return neighbors.filter((n: any) => n.state?.toLowerCase() !== 'full').length;
  }

  function countBgpEdges(edges: any[]): number {
    return edges.filter((e: any) => e.protocol === 'bgp').length;
  }

  function countOspfEdges(edges: any[]): number {
    return edges.filter((e: any) => e.protocol === 'ospf').length;
  }

  // ============================================================================
  // LIFECYCLE & DATA LOADING
  // ============================================================================

  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    if ($activeConnection) {
      await loadAvailableDevices();
      await loadRoutingData();
    }
  });

  onDestroy(() => {
    if (autoRefreshTimer) {
      clearInterval(autoRefreshTimer);
    }
  });
  
  async function loadAvailableDevices() {
    if (!$activeConnection) return;
    try {
      const { apiClient } = await import('$lib/api/client');
      availableDevices = await apiClient.get<any[]>('/api/pa/managed-devices');
    } catch (err) {
      console.error('Failed to load devices:', err);
      availableDevices = [];
    }
  }

  // Reload when connection becomes available
  $: if ($activeConnection && !loading && !routingAnalysis) {
    loadRoutingData();
  }

  async function loadRoutingData() {
    if (!$activeConnection) {
      routingAnalysis = null;
      devices = [];
      return;
    }
    
    loading = true;
    refreshing = !!routingAnalysis;
    
    try {
      const requestArgs: any = {};
      if (selectedDevice) {
        requestArgs.device = selectedDevice;
      }
      
      const timeoutPromise = new Promise((_, reject) => {
        setTimeout(() => reject(new Error('Request timeout after 120 seconds. Large deployments may require more time.')), 120000);
      });
      
      const params = new URLSearchParams();
      if (requestArgs.device) params.append('device', requestArgs.device);
      const apiPromise = apiClient.get<any>(`/api/pa/route-sentry/analysis?${params.toString()}`);
      routingAnalysis = await Promise.race([apiPromise, timeoutPromise]) as any;
      devices = routingAnalysis?.snapshots || routingAnalysis?.devices || [];
      lastRefreshTime = new Date();
      
      // Update notification count
      updateNotificationCount();
      
      // Reset pagination on new data
      currentPage = 1;
    } catch (err: any) {
      console.error('Failed to load routing data:', err);
      const errorMsg = err?.message || err?.toString() || 'Failed to load routing data';
      showNotification('error', 'Data Load Failed', errorMsg);
    } finally {
      loading = false;
      refreshing = false;
    }
  }

  function toggleAutoRefresh() {
    isAutoRefreshEnabled = !isAutoRefreshEnabled;
    
    if (isAutoRefreshEnabled) {
      autoRefreshTimer = setInterval(() => {
        if (!loading) {
          loadRoutingData();
        }
      }, autoRefreshInterval * 1000);
    } else if (autoRefreshTimer) {
      clearInterval(autoRefreshTimer);
      autoRefreshTimer = null;
    }
  }

  function updateNotificationCount() {
    if (!routingAnalysis) {
      notificationCount = 0;
      return;
    }
    
    const criticalDrifts = routingAnalysis.drifts?.filter((d: any) => d.severity === 'critical').length || 0;
    const activeFlaps = routingAnalysis.flaps?.filter((f: any) => f.status === 'active').length || 0;
    const downBgp = routingAnalysis.snapshots?.reduce((count: number, s: any) => 
      count + (s.bgp_neighbors?.filter((n: any) => n.state?.toLowerCase() !== 'established').length || 0), 0) || 0;
    const downOspf = routingAnalysis.snapshots?.reduce((count: number, s: any) => 
      count + (s.ospf_neighbors?.filter((n: any) => n.state?.toLowerCase() !== 'full').length || 0), 0) || 0;
    
    notificationCount = criticalDrifts + activeFlaps + downBgp + downOspf;
  }

  // ============================================================================
  // COMPUTED DATA
  // ============================================================================

  $: hasBgpData = routingAnalysis?.snapshots?.some((s: any) => s.bgp_neighbors && s.bgp_neighbors.length > 0) || false;
  $: hasOspfData = routingAnalysis?.snapshots?.some((s: any) => s.ospf_neighbors && s.ospf_neighbors.length > 0) || false;
  
  // Aggregated routes with filtering
  $: allRoutes = routingAnalysis?.snapshots?.flatMap((snapshot: any) => 
    snapshot.routes?.map((route: any) => ({ 
      ...route, 
      device_serial: snapshot.device_serial, 
      device_hostname: snapshot.device_hostname 
    })) || []
  ) || [];

  $: filteredRoutes = allRoutes.filter((route: any) => {
    // Search query filter
    if (filterConfig.searchQuery) {
      const query = filterConfig.searchQuery.toLowerCase();
      const matches = route.destination?.toLowerCase().includes(query) ||
                     route.nexthop?.toLowerCase().includes(query) ||
                     route.interface?.toLowerCase().includes(query) ||
                     route.protocol?.toLowerCase().includes(query) ||
                     route.device_hostname?.toLowerCase().includes(query);
      if (!matches) return false;
    }
    
    // Protocol filter
    if (filterConfig.protocol.length > 0) {
      const protocol = (route.protocol || '').toLowerCase();
      if (!filterConfig.protocol.some(p => protocol.includes(p.toLowerCase()))) {
        return false;
      }
    }
    
    // Virtual router filter
    if (filterConfig.virtualRouter && route.virtual_router !== filterConfig.virtualRouter) {
      return false;
    }
    
    return true;
  });

  $: sortedRoutes = [...filteredRoutes].sort((a, b) => {
    const aVal = a[routeSortConfig.column] || '';
    const bVal = b[routeSortConfig.column] || '';
    const modifier = routeSortConfig.direction === 'asc' ? 1 : -1;
    
    if (typeof aVal === 'number' && typeof bVal === 'number') {
      return (aVal - bVal) * modifier;
    }
    return String(aVal).localeCompare(String(bVal)) * modifier;
  });

  $: paginatedRoutes = sortedRoutes.slice((currentPage - 1) * pageSize, currentPage * pageSize);
  $: totalPages = Math.ceil(sortedRoutes.length / pageSize);

  $: filteredDrifts = (routingAnalysis?.drifts || []).filter((drift: any) => {
    if (filterConfig.searchQuery) {
      const query = filterConfig.searchQuery.toLowerCase();
      const matches = drift.destination?.toLowerCase().includes(query) ||
                     drift.device_serial?.toLowerCase().includes(query) ||
                     drift.message?.toLowerCase().includes(query);
      if (!matches) return false;
    }
    
    if (filterConfig.severity.length > 0 && !filterConfig.severity.includes(drift.severity)) {
      return false;
    }
    
    return true;
  });

  $: sortedDrifts = [...filteredDrifts].sort((a, b) => {
    const severityOrder: Record<string, number> = { emergency: 4, critical: 3, warning: 2, info: 1 };
    if (driftSortConfig.column === 'severity') {
      const aVal = severityOrder[a.severity] || 0;
      const bVal = severityOrder[b.severity] || 0;
      return driftSortConfig.direction === 'desc' ? bVal - aVal : aVal - bVal;
    }
    const aVal = a[driftSortConfig.column] || '';
    const bVal = b[driftSortConfig.column] || '';
    const modifier = driftSortConfig.direction === 'asc' ? 1 : -1;
    return String(aVal).localeCompare(String(bVal)) * modifier;
  });

  $: filteredFlaps = (routingAnalysis?.flaps || []).filter((flap: any) => {
    if (filterConfig.searchQuery) {
      const query = filterConfig.searchQuery.toLowerCase();
      const matches = flap.destination?.toLowerCase().includes(query) ||
                     flap.device_serial?.toLowerCase().includes(query);
      if (!matches) return false;
    }
    
    if (filterConfig.status.length > 0 && !filterConfig.status.includes(flap.status)) {
      return false;
    }
    
    return true;
  });

  $: sortedFlaps = [...filteredFlaps].sort((a, b) => {
    const aVal = a[flapSortConfig.column];
    const bVal = b[flapSortConfig.column];
    const modifier = flapSortConfig.direction === 'asc' ? 1 : -1;
    
    if (typeof aVal === 'number' && typeof bVal === 'number') {
      return (aVal - bVal) * modifier;
    }
    return String(aVal || '').localeCompare(String(bVal || '')) * modifier;
  });

  // Protocol distribution for charts
  $: protocolDistribution = (() => {
    const dist: Record<string, number> = {};
    allRoutes.forEach((r: any) => {
      const protocol = r.protocol || 'Unknown';
      dist[protocol] = (dist[protocol] || 0) + 1;
    });
    return Object.entries(dist).map(([name, value]) => ({ name, value }));
  })();

  // Virtual routers list
  $: virtualRouters = [...new Set(
    routingAnalysis?.snapshots?.flatMap((s: any) => 
      s.virtual_routers?.map((vr: any) => vr.name || vr) || []
    ) || []
  )];

  // ============================================================================
  // UI HELPER FUNCTIONS
  // ============================================================================

  function getSeverityColor(severity: string): string {
    const colors: Record<string, string> = {
      critical: 'text-red-400',
      emergency: 'text-red-500',
      warning: 'text-yellow-400',
      info: 'text-blue-400',
      default: 'text-ghost-muted'
    };
    return colors[severity?.toLowerCase()] || colors.default;
  }

  function getSeverityBgColor(severity: string): string {
    const colors: Record<string, string> = {
      critical: 'bg-red-500/20 border-red-500/50',
      emergency: 'bg-red-600/20 border-red-600/50',
      warning: 'bg-yellow-500/20 border-yellow-500/50',
      info: 'bg-blue-500/20 border-blue-500/50',
      default: 'bg-ghost-surface border-ghost-border'
    };
    return colors[severity?.toLowerCase()] || colors.default;
  }

  function getSeverityIcon(severity: string) {
    const icons: Record<string, any> = {
      critical: XCircle,
      emergency: AlertTriangle,
      warning: AlertCircle,
      info: Info
    };
    return icons[severity?.toLowerCase()] || Info;
  }

  function getBgpStateColor(state: string): string {
    const colors: Record<string, string> = {
      established: 'text-green-400',
      active: 'text-yellow-400',
      connect: 'text-yellow-500',
      opensent: 'text-orange-400',
      openconfirm: 'text-orange-400',
      idle: 'text-red-400',
      deleted: 'text-red-500',
      default: 'text-ghost-muted'
    };
    return colors[state?.toLowerCase()] || colors.default;
  }

  function getBgpStateBg(state: string): string {
    const colors: Record<string, string> = {
      established: 'bg-green-500/20',
      active: 'bg-yellow-500/20',
      connect: 'bg-yellow-600/20',
      idle: 'bg-red-500/20',
      default: 'bg-ghost-surface'
    };
    return colors[state?.toLowerCase()] || colors.default;
  }

  function getOspfStateColor(state: string): string {
    const colors: Record<string, string> = {
      full: 'text-green-400',
      '2way': 'text-yellow-400',
      '2-way': 'text-yellow-400',
      twoway: 'text-yellow-400',
      loading: 'text-orange-400',
      exchange: 'text-orange-400',
      exstart: 'text-orange-400',
      init: 'text-red-400',
      down: 'text-red-500',
      default: 'text-ghost-muted'
    };
    return colors[state?.toLowerCase().replace(/[\s-]/g, '')] || colors.default;
  }

  function getOspfStateBg(state: string): string {
    const colors: Record<string, string> = {
      full: 'bg-green-500/20',
      '2way': 'bg-yellow-500/20',
      loading: 'bg-orange-500/20',
      down: 'bg-red-500/20',
      default: 'bg-ghost-surface'
    };
    const normalized = state?.toLowerCase().replace(/[\s-]/g, '') || '';
    return colors[normalized] || colors.default;
  }

  function getProtocolColor(protocol: string): string {
    const colors: Record<string, string> = {
      bgp: 'bg-green-500/20 text-green-400',
      ospf: 'bg-blue-500/20 text-blue-400',
      static: 'bg-purple-500/20 text-purple-400',
      connected: 'bg-cyan-500/20 text-cyan-400',
      local: 'bg-gray-500/20 text-gray-400',
      aggregate: 'bg-orange-500/20 text-orange-400',
      default: 'bg-ghost-surface text-ghost-muted'
    };
    return colors[protocol?.toLowerCase()] || colors.default;
  }

  function getHealthColor(score: number): string {
    if (score >= 90) return 'text-green-400';
    if (score >= 70) return 'text-yellow-400';
    if (score >= 50) return 'text-orange-400';
    return 'text-red-400';
  }

  function getHealthBg(score: number): string {
    if (score >= 90) return 'bg-green-500';
    if (score >= 70) return 'bg-yellow-500';
    if (score >= 50) return 'bg-orange-500';
    return 'bg-red-500';
  }

  function formatUptime(uptime: string | null | undefined): string {
    if (!uptime) return 'N/A';
    return uptime;
  }

  function formatTimestamp(ts: string | Date | null | undefined): string {
    if (!ts) return 'N/A';
    const date = typeof ts === 'string' ? new Date(ts) : ts;
    return date.toLocaleString();
  }

  function formatRelativeTime(ts: string | Date | null | undefined): string {
    if (!ts) return 'N/A';
    const date = typeof ts === 'string' ? new Date(ts) : ts;
    const now = new Date();
    const diff = now.getTime() - date.getTime();
    
    const seconds = Math.floor(diff / 1000);
    const minutes = Math.floor(seconds / 60);
    const hours = Math.floor(minutes / 60);
    const days = Math.floor(hours / 24);
    
    if (days > 0) return `${days}d ago`;
    if (hours > 0) return `${hours}h ago`;
    if (minutes > 0) return `${minutes}m ago`;
    return `${seconds}s ago`;
  }

  function formatNumber(num: number | null | undefined): string {
    if (num === null || num === undefined) return 'N/A';
    return num.toLocaleString();
  }

  // ============================================================================
  // SORTING & FILTERING
  // ============================================================================

  function handleSort(configName: 'route' | 'bgp' | 'ospf' | 'drift' | 'flap', column: string) {
    const configs: Record<string, SortConfig> = {
      route: routeSortConfig,
      bgp: bgpSortConfig,
      ospf: ospfSortConfig,
      drift: driftSortConfig,
      flap: flapSortConfig
    };
    
    const config = configs[configName];
    if (config.column === column) {
      config.direction = config.direction === 'asc' ? 'desc' : 'asc';
    } else {
      config.column = column;
      config.direction = 'asc';
    }
    
    // Trigger reactivity
    if (configName === 'route') routeSortConfig = { ...routeSortConfig };
    if (configName === 'bgp') bgpSortConfig = { ...bgpSortConfig };
    if (configName === 'ospf') ospfSortConfig = { ...ospfSortConfig };
    if (configName === 'drift') driftSortConfig = { ...driftSortConfig };
    if (configName === 'flap') flapSortConfig = { ...flapSortConfig };
  }

  function getSortIcon(configName: 'route' | 'bgp' | 'ospf' | 'drift' | 'flap', column: string) {
    const configs: Record<string, SortConfig> = {
      route: routeSortConfig,
      bgp: bgpSortConfig,
      ospf: ospfSortConfig,
      drift: driftSortConfig,
      flap: flapSortConfig
    };
    
    const config = configs[configName];
    if (config.column !== column) return null;
    return config.direction === 'asc' ? ChevronUp : ChevronDown;
  }

  function clearFilters() {
    filterConfig = {
      protocol: [],
      severity: [],
      status: [],
      virtualRouter: '',
      searchQuery: ''
    };
    currentPage = 1;
  }

  function toggleProtocolFilter(protocol: string) {
    if (filterConfig.protocol.includes(protocol)) {
      filterConfig.protocol = filterConfig.protocol.filter(p => p !== protocol);
    } else {
      filterConfig.protocol = [...filterConfig.protocol, protocol];
    }
    currentPage = 1;
  }

  function toggleSeverityFilter(severity: string) {
    if (filterConfig.severity.includes(severity)) {
      filterConfig.severity = filterConfig.severity.filter(s => s !== severity);
    } else {
      filterConfig.severity = [...filterConfig.severity, severity];
    }
    currentPage = 1;
  }

  // ============================================================================
  // EXPORT FUNCTIONS
  // ============================================================================

  function exportToCSV(data: any[], filename: string) {
    if (!data || data.length === 0) {
      showNotification('warning', 'Export Failed', 'No data to export');
      return;
    }
    
    const headers = Object.keys(data[0]);
    const csvContent = [
      headers.join(','),
      ...data.map(row => headers.map(h => {
        const val = row[h];
        const strVal = typeof val === 'object' ? JSON.stringify(val) : String(val || '');
        return `"${strVal.replace(/"/g, '""')}"`;
      }).join(','))
    ].join('\n');
    
    const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = `${filename}_${new Date().toISOString().split('T')[0]}.csv`;
    link.click();
    
    showNotification('success', 'Export Complete', `${data.length} records exported to ${filename}.csv`);
    showExportMenu = false;
  }

  function exportToJSON(data: any, filename: string) {
    const jsonContent = JSON.stringify(data, null, 2);
    const blob = new Blob([jsonContent], { type: 'application/json' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = `${filename}_${new Date().toISOString().split('T')[0]}.json`;
    link.click();
    
    showNotification('success', 'Export Complete', `Data exported to ${filename}.json`);
    showExportMenu = false;
  }

  // ============================================================================
  // NOTIFICATION SYSTEM
  // ============================================================================

  interface Notification {
    id: string;
    type: 'success' | 'error' | 'warning' | 'info';
    title: string;
    message: string;
  }

  let notifications: Notification[] = [];

  function showNotification(type: Notification['type'], title: string, message: string) {
    const id = crypto.randomUUID();
    notifications = [...notifications, { id, type, title, message }];
    
    setTimeout(() => {
      notifications = notifications.filter(n => n.id !== id);
    }, 5000);
  }

  function dismissNotification(id: string) {
    notifications = notifications.filter(n => n.id !== id);
  }

  // ============================================================================
  // TOPOLOGY HELPERS
  // ============================================================================

  function findNodeById(nodes: any[], id: string): any {
    return nodes?.find((n) => n.id === id);
  }

  function toggleDeviceExpand(serial: string) {
    if (expandedDevices.has(serial)) {
      expandedDevices.delete(serial);
    } else {
      expandedDevices.add(serial);
    }
    expandedDevices = new Set(expandedDevices);
  }

  function copyToClipboard(text: string) {
    navigator.clipboard.writeText(text);
    showNotification('success', 'Copied', 'Value copied to clipboard');
  }

  function getTabData(tab: typeof tabs[0]): typeof tab & { count?: number; alert?: boolean } {
    if (tab.id === 'routes') {
      return { ...tab, count: routingAnalysis?.summary?.total_routes };
    } else if (tab.id === 'bgp') {
      return { ...tab, count: routingAnalysis?.summary?.total_bgp_neighbors };
    } else if (tab.id === 'ospf') {
      return { ...tab, count: routingAnalysis?.summary?.total_ospf_neighbors };
    } else if (tab.id === 'drift') {
      return { ...tab, count: routingAnalysis?.drifts?.length, alert: routingAnalysis?.summary?.critical_drifts > 0 };
    } else if (tab.id === 'flaps') {
      return { ...tab, count: routingAnalysis?.flaps?.length, alert: routingAnalysis?.summary?.active_flaps > 0 };
    }
    return tab;
  }

  // ============================================================================
  // KEYBOARD SHORTCUTS
  // ============================================================================

  function handleKeydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.metaKey) {
      switch(event.key) {
        case 'r':
          event.preventDefault();
          if (!loading) loadRoutingData();
          break;
        case 'f':
          event.preventDefault();
          showFilters = !showFilters;
          break;
        case 'e':
          event.preventDefault();
          showExportMenu = !showExportMenu;
          break;
      }
    }
    
    if (event.key === 'Escape') {
      selectedRoute = null;
      selectedBgpPeer = null;
      selectedOspfNeighbor = null;
      showFilters = false;
      showExportMenu = false;
      showSettingsPanel = false;
    }
  }
</script>

<svelte:head>
  <title>Route Sentry - PA \ CNTRL</title>
</svelte:head>

<svelte:window on:keydown={handleKeydown} />

<!-- Notification Toast Container -->
{#if notifications.length > 0}
  <div class="fixed top-4 right-4 z-50 space-y-2 max-w-md">
    {#each notifications as notification (notification.id)}
      <div 
        class="glass-card p-4 shadow-lg border-l-4 animate-slide-in {
          notification.type === 'success' ? 'border-l-green-500' :
          notification.type === 'error' ? 'border-l-red-500' :
          notification.type === 'warning' ? 'border-l-yellow-500' :
          'border-l-blue-500'
        }"
      >
        <div class="flex items-start justify-between gap-3">
          <div>
            <h4 class="font-semibold text-ghost-text text-sm">{notification.title}</h4>
            <p class="text-xs text-ghost-muted mt-0.5">{notification.message}</p>
          </div>
          <button 
            on:click={() => dismissNotification(notification.id)}
            class="text-ghost-muted hover:text-ghost-text"
          >
            <XCircle class="w-4 h-4" />
          </button>
        </div>
      </div>
    {/each}
  </div>
{/if}

<div class="space-y-6">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div>
      <div class="flex items-center gap-3">
        <div class="p-2 bg-gradient-to-br from-neon-cyan/20 to-blue-500/20 rounded-lg">
          <Route class="w-6 h-6 text-neon-cyan" />
        </div>
        <div>
          <h1 class="text-3xl font-bold text-ghost-text">Route Sentry</h1>
          <p class="text-ghost-muted text-sm">Enterprise Routing Analytics & Drift Detection</p>
        </div>
      </div>
    </div>
    
    <div class="flex items-center gap-3">
      <!-- Last refresh indicator -->
      {#if lastRefreshTime}
        <div class="text-xs text-ghost-muted flex items-center gap-1">
          <Clock class="w-3 h-3" />
          <span>Updated {formatRelativeTime(lastRefreshTime)}</span>
        </div>
      {/if}
      
      <!-- Device selector -->
      <select
        bind:value={selectedDevice}
        on:change={loadRoutingData}
        class="bg-ghost-card border border-ghost-border rounded-lg px-3 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan min-w-[180px]"
      >
        <option value={null}>All Devices</option>
        {#each availableDevices as device}
          <option value={device.serial || device.Serial || device.name}>
            {device.hostname || device.Hostname || device.name || device.serial || device.Serial}
          </option>
        {/each}
      </select>

      <!-- Auto-refresh toggle -->
      <button
        on:click={toggleAutoRefresh}
        class="px-3 py-2 rounded-lg border transition-all flex items-center gap-2 text-sm {
          isAutoRefreshEnabled 
            ? 'bg-neon-cyan/20 border-neon-cyan/50 text-neon-cyan' 
            : 'bg-ghost-card border-ghost-border text-ghost-muted hover:text-ghost-text'
        }"
        title="Auto-refresh every {autoRefreshInterval}s"
      >
        {#if isAutoRefreshEnabled}
          <Pause class="w-4 h-4" />
        {:else}
          <Play class="w-4 h-4" />
        {/if}
        <span class="hidden sm:inline">{autoRefreshInterval}s</span>
      </button>
      
      <!-- Filter toggle -->
      <button
        on:click={() => showFilters = !showFilters}
        class="px-3 py-2 rounded-lg border transition-all flex items-center gap-2 text-sm {
          showFilters || filterConfig.protocol.length > 0 || filterConfig.severity.length > 0
            ? 'bg-neon-cyan/20 border-neon-cyan/50 text-neon-cyan' 
            : 'bg-ghost-card border-ghost-border text-ghost-muted hover:text-ghost-text'
        }"
      >
        <SlidersHorizontal class="w-4 h-4" />
        <span class="hidden sm:inline">Filters</span>
        {#if filterConfig.protocol.length > 0 || filterConfig.severity.length > 0}
          <span class="bg-neon-cyan/30 text-neon-cyan text-xs px-1.5 rounded-full">
            {filterConfig.protocol.length + filterConfig.severity.length}
          </span>
        {/if}
      </button>

      <!-- Export dropdown -->
      <div class="relative">
        <button
          on:click={() => showExportMenu = !showExportMenu}
          class="px-3 py-2 rounded-lg border border-ghost-border bg-ghost-card text-ghost-muted hover:text-ghost-text transition-all flex items-center gap-2 text-sm"
        >
          <Download class="w-4 h-4" />
          <span class="hidden sm:inline">Export</span>
        </button>
        
        {#if showExportMenu}
          <div class="absolute right-0 top-full mt-2 w-48 glass-card rounded-lg shadow-xl z-50 py-2">
            <button
              on:click={() => exportToCSV(filteredRoutes, 'routes')}
              class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface flex items-center gap-2"
            >
              <FileText class="w-4 h-4" />
              Export Routes (CSV)
            </button>
            <button
              on:click={() => exportToCSV(filteredDrifts, 'drifts')}
              class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface flex items-center gap-2"
            >
              <FileText class="w-4 h-4" />
              Export Drifts (CSV)
            </button>
            <button
              on:click={() => exportToJSON(routingAnalysis, 'full_analysis')}
              class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface flex items-center gap-2"
            >
              <FileText class="w-4 h-4" />
              Full Analysis (JSON)
            </button>
          </div>
        {/if}
      </div>

      <!-- Notifications badge -->
      <button 
        class="relative px-3 py-2 rounded-lg border border-ghost-border bg-ghost-card text-ghost-muted hover:text-ghost-text transition-all"
        on:click={() => activeTab = 'alerts'}
      >
        <Bell class="w-4 h-4" />
        {#if notificationCount > 0}
          <span class="absolute -top-1 -right-1 bg-red-500 text-white text-xs w-5 h-5 rounded-full flex items-center justify-center font-semibold">
            {notificationCount > 99 ? '99+' : notificationCount}
          </span>
        {/if}
      </button>
      
      <!-- Refresh button -->
      <button 
        on:click={loadRoutingData}
        disabled={loading}
        class="neon-button flex items-center gap-2"
      >
        {#if loading}
          <RefreshCw class="w-4 h-4 animate-spin" />
        {:else}
          <RefreshCw class="w-4 h-4" />
        {/if}
        <span>Refresh</span>
      </button>
    </div>
  </div>

  <!-- Filter Panel -->
  {#if showFilters}
    <div class="glass-card p-4 animate-slide-down">
      <div class="flex flex-wrap items-center gap-4">
        <!-- Search -->
        <div class="relative flex-1 min-w-[200px]">
          <Search class="w-4 h-4 absolute left-3 top-1/2 transform -translate-y-1/2 text-ghost-muted" />
          <input
            type="text"
            bind:value={filterConfig.searchQuery}
            placeholder="Search routes, devices, destinations..."
            class="w-full bg-ghost-surface border border-ghost-border rounded-lg pl-10 pr-4 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan"
          />
        </div>

        <!-- Protocol filter -->
        <div class="flex items-center gap-2">
          <span class="text-xs text-ghost-muted">Protocol:</span>
          {#each ['BGP', 'OSPF', 'Static', 'Connected'] as protocol}
            <button
              on:click={() => toggleProtocolFilter(protocol)}
              class="px-2 py-1 rounded text-xs transition-all {
                filterConfig.protocol.includes(protocol)
                  ? 'bg-neon-cyan/20 text-neon-cyan border border-neon-cyan/50'
                  : 'bg-ghost-surface text-ghost-muted border border-ghost-border hover:border-ghost-muted'
              }"
            >
              {protocol}
            </button>
          {/each}
        </div>

        <!-- Severity filter -->
        <div class="flex items-center gap-2">
          <span class="text-xs text-ghost-muted">Severity:</span>
          {#each ['critical', 'warning', 'info'] as severity}
            <button
              on:click={() => toggleSeverityFilter(severity)}
              class="px-2 py-1 rounded text-xs transition-all capitalize {
                filterConfig.severity.includes(severity)
                  ? getSeverityBgColor(severity)
                  : 'bg-ghost-surface text-ghost-muted border border-ghost-border hover:border-ghost-muted'
              }"
            >
              {severity}
            </button>
          {/each}
        </div>

        <!-- Virtual Router filter -->
        {#if virtualRouters.length > 0}
          <select
            bind:value={filterConfig.virtualRouter}
            class="bg-ghost-surface border border-ghost-border rounded-lg px-3 py-1.5 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan"
          >
            <option value="">All VRs</option>
            {#each virtualRouters as vr}
              <option value={vr}>{vr}</option>
            {/each}
          </select>
        {/if}

        <!-- Clear filters -->
        {#if filterConfig.protocol.length > 0 || filterConfig.severity.length > 0 || filterConfig.searchQuery || filterConfig.virtualRouter}
          <button
            on:click={clearFilters}
            class="px-3 py-1.5 rounded-lg text-sm text-ghost-muted hover:text-ghost-text flex items-center gap-1"
          >
            <RotateCcw class="w-3 h-3" />
            Clear
          </button>
        {/if}
      </div>
    </div>
  {/if}

  {#if !$activeConnection}
    {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
    <div class="glass-card p-12 text-center">
      <div class="mx-auto w-20 h-20 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
        <Route class="w-10 h-10 text-ghost-muted" />
      </div>
      <h2 class="text-2xl font-semibold mb-4">{errorMsg.title}</h2>
      <p class="text-ghost-muted max-w-2xl mx-auto">
        {errorMsg.message}
      </p>
    </div>
  {:else if loading && !routingAnalysis}
    <div class="glass-card p-16 text-center">
      <div class="relative w-16 h-16 mx-auto mb-6">
        <RefreshCw class="w-16 h-16 text-neon-cyan animate-spin" />
        <div class="absolute inset-0 bg-neon-cyan/20 blur-xl rounded-full animate-pulse"></div>
      </div>
      <h3 class="text-xl font-semibold text-ghost-text mb-2">Analyzing Routing Infrastructure</h3>
      <p class="text-ghost-muted">Collecting routes, BGP neighbors, and OSPF adjacencies...</p>
      <div class="mt-6 flex items-center justify-center gap-4 text-sm text-ghost-muted">
        <div class="flex items-center gap-2">
          <div class="w-2 h-2 bg-neon-cyan rounded-full animate-pulse"></div>
          <span>Fetching routing tables</span>
        </div>
        <div class="flex items-center gap-2">
          <div class="w-2 h-2 bg-green-500 rounded-full animate-pulse delay-100"></div>
          <span>Analyzing BGP sessions</span>
        </div>
        <div class="flex items-center gap-2">
          <div class="w-2 h-2 bg-blue-500 rounded-full animate-pulse delay-200"></div>
          <span>Building topology</span>
        </div>
      </div>
    </div>
  {:else if routingAnalysis}
    <!-- Summary Cards -->
    <div class="grid grid-cols-2 lg:grid-cols-4 xl:grid-cols-6 gap-4">
      <!-- Health Score -->
      <div class="glass-card p-5 col-span-2 lg:col-span-1">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-ghost-muted text-xs font-medium uppercase tracking-wide">Health Score</p>
            <p class="text-3xl font-bold mt-1 {getHealthColor(routingAnalysis.summary?.overall_health_score || 0)}">
              {Math.round(routingAnalysis.summary?.overall_health_score || 0)}%
            </p>
          </div>
          <div class="relative">
            <svg class="w-14 h-14 transform -rotate-90">
              <circle cx="28" cy="28" r="24" fill="none" stroke="currentColor" class="text-ghost-border" stroke-width="4"/>
              <circle 
                cx="28" cy="28" r="24" 
                fill="none" 
                stroke="currentColor"
                class="{getHealthColor(routingAnalysis.summary?.overall_health_score || 0)}"
                stroke-width="4"
                stroke-linecap="round"
                stroke-dasharray="{(routingAnalysis.summary?.overall_health_score || 0) * 1.51} 151"
              />
            </svg>
            <Shield class="w-6 h-6 absolute top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 {getHealthColor(routingAnalysis.summary?.overall_health_score || 0)}" />
          </div>
        </div>
      </div>
      
      <!-- Devices -->
      <div class="glass-card p-5">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-ghost-muted text-xs font-medium uppercase tracking-wide">Devices</p>
            <p class="text-3xl font-bold text-ghost-text mt-1">{routingAnalysis.summary?.total_devices || 0}</p>
            <div class="flex items-center gap-2 mt-1">
              <span class="text-xs text-green-400">{routingAnalysis.summary?.healthy_devices || 0} healthy</span>
              {#if (routingAnalysis.summary?.critical_devices || 0) > 0}
                <span class="text-xs text-red-400">{routingAnalysis.summary?.critical_devices} critical</span>
              {/if}
            </div>
          </div>
          <div class="p-3 bg-neon-cyan/10 rounded-lg">
            <Server class="w-6 h-6 text-neon-cyan" />
          </div>
        </div>
      </div>
      
      <!-- Routes -->
      <div class="glass-card p-5">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-ghost-muted text-xs font-medium uppercase tracking-wide">Total Routes</p>
            <p class="text-3xl font-bold text-ghost-text mt-1">{formatNumber(routingAnalysis.summary?.total_routes)}</p>
            <p class="text-xs text-ghost-muted mt-1">{routingAnalysis.summary?.ecmp_route_count || 0} ECMP</p>
          </div>
          <div class="p-3 bg-blue-500/10 rounded-lg">
            <Route class="w-6 h-6 text-blue-400" />
          </div>
        </div>
      </div>
      
      <!-- BGP -->
      <div class="glass-card p-5">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-ghost-muted text-xs font-medium uppercase tracking-wide">BGP Neighbors</p>
            <p class="text-3xl font-bold text-ghost-text mt-1">{routingAnalysis.summary?.total_bgp_neighbors || 0}</p>
            <div class="flex items-center gap-2 mt-1">
              <span class="text-xs text-green-400">{routingAnalysis.summary?.bgp_established || 0} up</span>
              {#if (routingAnalysis.summary?.bgp_down || 0) > 0}
                <span class="text-xs text-red-400">{routingAnalysis.summary?.bgp_down} down</span>
              {/if}
            </div>
          </div>
          <div class="p-3 bg-green-500/10 rounded-lg">
            <GitBranch class="w-6 h-6 text-green-400" />
          </div>
        </div>
      </div>
      
      <!-- OSPF -->
      <div class="glass-card p-5">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-ghost-muted text-xs font-medium uppercase tracking-wide">OSPF Neighbors</p>
            <p class="text-3xl font-bold text-ghost-text mt-1">{routingAnalysis.summary?.total_ospf_neighbors || 0}</p>
            <div class="flex items-center gap-2 mt-1">
              <span class="text-xs text-green-400">{routingAnalysis.summary?.ospf_full || 0} full</span>
              {#if (routingAnalysis.summary?.ospf_down || 0) > 0}
                <span class="text-xs text-red-400">{routingAnalysis.summary?.ospf_down} down</span>
              {/if}
            </div>
          </div>
          <div class="p-3 bg-purple-500/10 rounded-lg">
            <Radio class="w-6 h-6 text-purple-400" />
          </div>
        </div>
      </div>
      
      <!-- Issues -->
      <div class="glass-card p-5">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-ghost-muted text-xs font-medium uppercase tracking-wide">Active Issues</p>
            <p class="text-3xl font-bold {
              (routingAnalysis.summary?.critical_drifts || 0) > 0 ? 'text-red-400' : 'text-ghost-text'
            } mt-1">
              {(routingAnalysis.summary?.critical_drifts || 0) + (routingAnalysis.summary?.active_flaps || 0)}
            </p>
            <div class="flex items-center gap-2 mt-1">
              <span class="text-xs text-red-400">{routingAnalysis.summary?.critical_drifts || 0} drifts</span>
              <span class="text-xs text-orange-400">{routingAnalysis.summary?.active_flaps || 0} flaps</span>
            </div>
          </div>
          <div class="p-3 bg-red-500/10 rounded-lg">
            <AlertTriangle class="w-6 h-6 text-red-400" />
          </div>
        </div>
      </div>
    </div>

    <!-- Tabs -->
    <div class="flex items-center gap-1 border-b border-ghost-border overflow-x-auto pb-px">
      {#each tabs as tab}
        {@const tabData = getTabData(tab)}
        <button
          on:click={() => { activeTab = tabData.id; currentPage = 1; }}
          class="px-4 py-2.5 text-sm font-medium transition-all flex items-center gap-2 whitespace-nowrap relative {
            activeTab === tabData.id 
              ? 'text-neon-cyan border-b-2 border-neon-cyan -mb-px' 
              : 'text-ghost-muted hover:text-ghost-text'
          }"
        >
          <svelte:component this={tabData.icon} class="w-4 h-4" />
          <span>{tabData.label}</span>
          {#if tabData.count !== undefined}
            <span class="text-xs px-1.5 py-0.5 rounded-full {
              tabData.alert ? 'bg-red-500/20 text-red-400' : 'bg-ghost-surface text-ghost-muted'
            }">
              {formatNumber(tabData.count)}
            </span>
          {/if}
        </button>
      {/each}
    </div>

    <!-- Tab Content -->
    {#if activeTab === 'overview'}
      <!-- Overview Tab -->
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <!-- Protocol Distribution -->
        <div class="glass-card p-6">
          <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
            <PieChart class="w-5 h-5 text-neon-cyan" />
            Route Distribution by Protocol
          </h3>
          <div class="space-y-3">
            {#each protocolDistribution.sort((a, b) => b.value - a.value) as item}
              {@const percentage = ((item.value / (routingAnalysis.summary?.total_routes || 1)) * 100)}
              <div class="flex items-center gap-3">
                <div class="w-20 text-sm text-ghost-text font-medium">{item.name}</div>
                <div class="flex-1 h-6 bg-ghost-surface rounded-full overflow-hidden">
                  <div 
                    class="h-full rounded-full transition-all duration-500 {getProtocolColor(item.name).split(' ')[0]}"
                    style="width: {percentage}%"
                  ></div>
                </div>
                <div class="w-16 text-sm text-ghost-muted text-right">{item.value}</div>
                <div class="w-12 text-xs text-ghost-muted text-right">{percentage.toFixed(1)}%</div>
              </div>
            {/each}
          </div>
        </div>

        <!-- Device Health Overview -->
        <div class="glass-card p-6">
          <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
            <Server class="w-5 h-5 text-neon-cyan" />
            Device Health Status
          </h3>
          <div class="space-y-3">
            {#each routingAnalysis.snapshots || [] as snapshot}
              <div 
                class="p-3 rounded-lg border border-ghost-border hover:border-ghost-muted transition-all cursor-pointer"
                on:click={() => toggleDeviceExpand(snapshot.device_serial)}
                on:keydown={(e) => e.key === 'Enter' && toggleDeviceExpand(snapshot.device_serial)}
                role="button"
                tabindex="0"
              >
                <div class="flex items-center justify-between">
                  <div class="flex items-center gap-3">
                    <div class="w-10 h-10 rounded-lg {getHealthBg(snapshot.health_score || 85)} flex items-center justify-center">
                      <span class="text-sm font-bold text-white">{Math.round(snapshot.health_score || 85)}</span>
                    </div>
                    <div>
                      <p class="font-medium text-ghost-text">{snapshot.device_hostname}</p>
                      <p class="text-xs text-ghost-muted">{snapshot.device_serial}</p>
                    </div>
                  </div>
                  <div class="flex items-center gap-4">
                    <div class="text-right">
                      <p class="text-sm text-ghost-text">{snapshot.routes?.length || 0} routes</p>
                      <p class="text-xs text-ghost-muted">
                        {snapshot.bgp_neighbors?.length || 0} BGP • {snapshot.ospf_neighbors?.length || 0} OSPF
                      </p>
                    </div>
                    {#if expandedDevices.has(snapshot.device_serial)}
                      <ChevronDown class="w-4 h-4 text-ghost-muted" />
                    {:else}
                      <ChevronRight class="w-4 h-4 text-ghost-muted" />
                    {/if}
                  </div>
                </div>
                
                {#if expandedDevices.has(snapshot.device_serial)}
                  <div class="mt-3 pt-3 border-t border-ghost-border grid grid-cols-3 gap-4">
                    <div>
                      <p class="text-xs text-ghost-muted">Virtual Routers</p>
                      <p class="text-sm text-ghost-text">{snapshot.virtual_routers?.length || 1}</p>
                    </div>
                    <div>
                      <p class="text-xs text-ghost-muted">Last Updated</p>
                      <p class="text-sm text-ghost-text">{formatRelativeTime(snapshot.timestamp)}</p>
                    </div>
                    <div>
                      <p class="text-xs text-ghost-muted">Issues</p>
                      <p class="text-sm {(snapshot.issues?.length || 0) > 0 ? 'text-red-400' : 'text-green-400'}">
                        {snapshot.issues?.length || 0}
                      </p>
                    </div>
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        </div>

        <!-- Recent Drifts -->
        <div class="glass-card p-6">
          <div class="flex items-center justify-between mb-4">
            <h3 class="text-lg font-semibold flex items-center gap-2">
              <AlertTriangle class="w-5 h-5 text-red-400" />
              Recent Configuration Drift
            </h3>
            {#if (routingAnalysis.drifts?.length || 0) > 5}
              <button 
                on:click={() => activeTab = 'drift'}
                class="text-sm text-neon-cyan hover:underline flex items-center gap-1"
              >
                View all <ArrowRight class="w-3 h-3" />
              </button>
            {/if}
          </div>
          
          {#if routingAnalysis.drifts && routingAnalysis.drifts.length > 0}
            <div class="space-y-2">
              {#each routingAnalysis.drifts.slice(0, 5) as drift}
                <div class="border rounded-lg p-3 {getSeverityBgColor(drift.severity)} transition-all hover:scale-[1.01]">
                  <div class="flex items-center justify-between mb-1">
                    <div class="flex items-center gap-2">
                      <svelte:component this={getSeverityIcon(drift.severity)} class="w-4 h-4 {getSeverityColor(drift.severity)}" />
                      <span class="font-semibold text-ghost-text text-sm">{drift.destination}</span>
                    </div>
                    <span class="text-xs px-2 py-0.5 rounded {getSeverityColor(drift.severity)} uppercase font-semibold">
                      {drift.severity}
                    </span>
                  </div>
                  <p class="text-xs text-ghost-muted mb-1">{drift.message}</p>
                  <p class="text-xs text-ghost-muted">Device: {drift.device_serial}</p>
                </div>
              {/each}
            </div>
          {:else}
            <div class="text-center py-8">
              <CheckCircle2 class="w-12 h-12 mx-auto text-green-400 mb-3" />
              <p class="text-ghost-muted">No configuration drift detected</p>
            </div>
          {/if}
        </div>

        <!-- Route Flaps -->
        <div class="glass-card p-6">
          <div class="flex items-center justify-between mb-4">
            <h3 class="text-lg font-semibold flex items-center gap-2">
              <Activity class="w-5 h-5 text-orange-400" />
              Route Flap Detection
            </h3>
            {#if (routingAnalysis.flaps?.length || 0) > 5}
              <button 
                on:click={() => activeTab = 'flaps'}
                class="text-sm text-neon-cyan hover:underline flex items-center gap-1"
              >
                View all <ArrowRight class="w-3 h-3" />
              </button>
            {/if}
          </div>
          
          {#if routingAnalysis.flaps && routingAnalysis.flaps.length > 0}
            <div class="space-y-2">
              {#each routingAnalysis.flaps.slice(0, 5) as flap}
                <div class="border border-ghost-border rounded-lg p-3 hover:bg-ghost-surface/30 transition-all">
                  <div class="flex items-center justify-between mb-1">
                    <span class="font-semibold text-ghost-text text-sm">{flap.destination}</span>
                    <span class="text-xs font-semibold px-2 py-0.5 rounded bg-orange-500/20 text-orange-400">
                      {flap.flap_count} changes
                    </span>
                  </div>
                  <p class="text-xs text-ghost-muted">Device: {flap.device_serial}</p>
                  <p class="text-xs text-ghost-muted">Last: {formatRelativeTime(flap.last_seen)}</p>
                </div>
              {/each}
            </div>
          {:else}
            <div class="text-center py-8">
              <CheckCircle2 class="w-12 h-12 mx-auto text-green-400 mb-3" />
              <p class="text-ghost-muted">No route flapping detected</p>
            </div>
          {/if}
        </div>
      </div>
    {/if}

    {#if activeTab === 'routes'}
      <!-- Routing Table Tab -->
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-lg font-semibold flex items-center gap-2">
            <Route class="w-5 h-5 text-neon-cyan" />
            Routing Table
            <span class="text-sm font-normal text-ghost-muted">
              ({formatNumber(filteredRoutes.length)} of {formatNumber(allRoutes.length)} routes)
            </span>
          </h2>
          
          <div class="flex items-center gap-2">
            <!-- Page size selector -->
            <select
              bind:value={pageSize}
              on:change={() => currentPage = 1}
              class="bg-ghost-surface border border-ghost-border rounded px-2 py-1 text-sm text-ghost-text"
            >
              {#each pageSizeOptions as size}
                <option value={size}>{size} per page</option>
              {/each}
            </select>
          </div>
        </div>

        <div class="overflow-x-auto">
          <table class="w-full">
            <thead>
              <tr class="border-b border-ghost-border">
                {#each [
                  { key: 'device_hostname', label: 'Device' },
                  { key: 'destination', label: 'Destination' },
                  { key: 'nexthop', label: 'Next Hop' },
                  { key: 'interface', label: 'Interface' },
                  { key: 'metric', label: 'Metric' },
                  { key: 'protocol', label: 'Protocol' },
                  { key: 'age', label: 'Age' }
                ] as col}
                  <th 
                    class="text-left p-3 text-ghost-text font-semibold text-sm cursor-pointer hover:bg-ghost-surface/50 transition-colors"
                    on:click={() => handleSort('route', col.key)}
                  >
                    <div class="flex items-center gap-1">
                      {col.label}
                      {#if getSortIcon('route', col.key)}
                        <svelte:component this={getSortIcon('route', col.key)} class="w-3 h-3" />
                      {/if}
                    </div>
                  </th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each paginatedRoutes as route, i}
                <tr 
                  class="border-b border-ghost-border hover:bg-ghost-surface/30 cursor-pointer transition-colors {
                    selectedRoute === route ? 'bg-neon-cyan/10' : ''
                  }"
                  on:click={() => selectedRoute = selectedRoute === route ? null : route}
                >
                  <td class="p-3 text-sm text-ghost-text">{route.device_hostname}</td>
                  <td class="p-3 text-sm font-mono text-ghost-text">
                    <div class="flex items-center gap-2">
                      {route.destination || 'N/A'}
                      {#if route.ecmp_paths?.length > 0}
                        <span class="text-xs px-1.5 py-0.5 rounded bg-purple-500/20 text-purple-400">ECMP</span>
                      {/if}
                    </div>
                  </td>
                  <td class="p-3 text-sm font-mono text-ghost-text">{route.nexthop || 'N/A'}</td>
                  <td class="p-3 text-sm text-ghost-text">{route.interface || 'N/A'}</td>
                  <td class="p-3 text-sm text-ghost-text">{route.metric || 0}</td>
                  <td class="p-3 text-sm">
                    <span class="px-2 py-0.5 rounded text-xs font-medium {getProtocolColor(route.protocol)}">
                      {route.protocol || 'N/A'}
                    </span>
                  </td>
                  <td class="p-3 text-sm text-ghost-muted">{route.age || 'N/A'}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>

        <!-- Pagination -->
        {#if totalPages > 1}
          <div class="flex items-center justify-between mt-4 pt-4 border-t border-ghost-border">
            <p class="text-sm text-ghost-muted">
              Showing {((currentPage - 1) * pageSize) + 1} - {Math.min(currentPage * pageSize, sortedRoutes.length)} of {formatNumber(sortedRoutes.length)}
            </p>
            <div class="flex items-center gap-2">
              <button
                on:click={() => currentPage = Math.max(1, currentPage - 1)}
                disabled={currentPage === 1}
                class="px-3 py-1 rounded border border-ghost-border text-sm text-ghost-text disabled:opacity-50 disabled:cursor-not-allowed hover:bg-ghost-surface"
              >
                Previous
              </button>
              <span class="text-sm text-ghost-muted">Page {currentPage} of {totalPages}</span>
              <button
                on:click={() => currentPage = Math.min(totalPages, currentPage + 1)}
                disabled={currentPage === totalPages}
                class="px-3 py-1 rounded border border-ghost-border text-sm text-ghost-text disabled:opacity-50 disabled:cursor-not-allowed hover:bg-ghost-surface"
              >
                Next
              </button>
            </div>
          </div>
        {/if}
      </div>
    {/if}

    {#if activeTab === 'bgp'}
      <!-- BGP Tab -->
      {#if routingAnalysis.snapshots && routingAnalysis.snapshots.length > 0}
        <div class="space-y-6">
          {#if hasBgpData}
            {#each routingAnalysis.snapshots as snapshot}
              {#if snapshot.bgp_neighbors && snapshot.bgp_neighbors.length > 0}
                <div class="glass-card p-6">
                  <div class="flex items-center justify-between mb-4">
                    <h2 class="text-lg font-semibold flex items-center gap-2">
                      <Server class="w-5 h-5 text-ghost-muted" />
                      {snapshot.device_hostname || snapshot.device_serial}
                      <span class="text-sm font-normal text-ghost-muted">({snapshot.bgp_neighbors.length} neighbors)</span>
                    </h2>
                    <div class="flex items-center gap-2">
                      <span class="text-xs px-2 py-1 rounded bg-green-500/20 text-green-400">
                        {countEstablishedBgp(snapshot.bgp_neighbors)} Established
                      </span>
                      {#if countDownBgp(snapshot.bgp_neighbors) > 0}
                        <span class="text-xs px-2 py-1 rounded bg-red-500/20 text-red-400">
                          {countDownBgp(snapshot.bgp_neighbors)} Down
                        </span>
                      {/if}
                    </div>
                  </div>
                  
                  <div class="overflow-x-auto">
                    <table class="w-full">
                      <thead>
                        <tr class="border-b border-ghost-border">
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">Peer</th>
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">Remote ASN</th>
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">State</th>
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">Uptime</th>
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">Prefixes Rcvd</th>
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">Prefixes Advt</th>
                          <th class="text-left p-3 text-ghost-text font-semibold text-sm">Peer Group</th>
                        </tr>
                      </thead>
                      <tbody>
                        {#each snapshot.bgp_neighbors as neighbor}
                          <tr class="border-b border-ghost-border hover:bg-ghost-surface/30 transition-colors">
                            <td class="p-3 text-sm font-mono text-ghost-text">
                              <div class="flex items-center gap-2">
                                {neighbor.peer || 'N/A'}
                                <button 
                                  on:click|stopPropagation={() => copyToClipboard(neighbor.peer)}
                                  class="opacity-0 hover:opacity-100 text-ghost-muted hover:text-ghost-text"
                                >
                                  <Copy class="w-3 h-3" />
                                </button>
                              </div>
                            </td>
                            <td class="p-3 text-sm text-ghost-text">{neighbor.asn || 'N/A'}</td>
                            <td class="p-3 text-sm">
                              <span class="px-2 py-1 rounded text-xs font-medium {getBgpStateBg(neighbor.state)} {getBgpStateColor(neighbor.state)}">
                                {neighbor.state || 'N/A'}
                              </span>
                            </td>
                            <td class="p-3 text-sm text-ghost-muted">{formatUptime(neighbor.uptime)}</td>
                            <td class="p-3 text-sm text-ghost-text">{formatNumber(neighbor.prefixes_received)}</td>
                            <td class="p-3 text-sm text-ghost-text">{formatNumber(neighbor.prefixes_advertised)}</td>
                            <td class="p-3 text-sm text-ghost-muted">{neighbor.peer_group || '-'}</td>
                          </tr>
                        {/each}
                      </tbody>
                    </table>
                  </div>
                </div>
              {/if}
            {/each}
          {:else}
            <div class="glass-card p-12 text-center">
              <GitBranch class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
              <h2 class="text-xl font-semibold mb-2 text-ghost-text">No BGP Data Found</h2>
              <p class="text-ghost-muted max-w-md mx-auto">
                BGP neighbors were not found in the routing analysis. Ensure BGP is configured on your firewalls and try refreshing.
              </p>
            </div>
          {/if}
        </div>
      {:else}
        <div class="glass-card p-12 text-center">
          <GitBranch class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
          <h2 class="text-xl font-semibold mb-2 text-ghost-text">No Routing Data</h2>
          <p class="text-ghost-muted">Please load routing data first.</p>
        </div>
      {/if}
    {/if}

    {#if activeTab === 'ospf'}
      <!-- OSPF Tab -->
      <div class="space-y-6">
        {#if hasOspfData}
          {#each routingAnalysis.snapshots as snapshot}
            {#if snapshot.ospf_neighbors && snapshot.ospf_neighbors.length > 0}
              <div class="glass-card p-6">
                <div class="flex items-center justify-between mb-4">
                  <h2 class="text-lg font-semibold flex items-center gap-2">
                    <Server class="w-5 h-5 text-ghost-muted" />
                    {snapshot.device_hostname || snapshot.device_serial}
                    <span class="text-sm font-normal text-ghost-muted">({snapshot.ospf_neighbors.length} neighbors)</span>
                  </h2>
                  <div class="flex items-center gap-2">
                    <span class="text-xs px-2 py-1 rounded bg-green-500/20 text-green-400">
                      {countFullOspf(snapshot.ospf_neighbors)} Full
                    </span>
                    {#if countOtherOspf(snapshot.ospf_neighbors) > 0}
                      <span class="text-xs px-2 py-1 rounded bg-yellow-500/20 text-yellow-400">
                        {countOtherOspf(snapshot.ospf_neighbors)} Other
                      </span>
                    {/if}
                  </div>
                </div>
                
                <div class="overflow-x-auto">
                  <table class="w-full">
                    <thead>
                      <tr class="border-b border-ghost-border">
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">Neighbor ID</th>
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">Interface</th>
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">Area</th>
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">State</th>
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">Priority</th>
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">Dead Time</th>
                        <th class="text-left p-3 text-ghost-text font-semibold text-sm">DR/BDR</th>
                      </tr>
                    </thead>
                    <tbody>
                      {#each snapshot.ospf_neighbors as neighbor}
                        <tr class="border-b border-ghost-border hover:bg-ghost-surface/30 transition-colors">
                          <td class="p-3 text-sm font-mono text-ghost-text">{neighbor.neighbor_id || 'N/A'}</td>
                          <td class="p-3 text-sm text-ghost-text">{neighbor.interface || 'N/A'}</td>
                          <td class="p-3 text-sm text-ghost-muted">{neighbor.area || '0'}</td>
                          <td class="p-3 text-sm">
                            <span class="px-2 py-1 rounded text-xs font-medium {getOspfStateBg(neighbor.state)} {getOspfStateColor(neighbor.state)}">
                              {neighbor.state || 'N/A'}
                            </span>
                          </td>
                          <td class="p-3 text-sm text-ghost-text">{neighbor.priority ?? 'N/A'}</td>
                          <td class="p-3 text-sm text-ghost-muted">{neighbor.dead_time || 'N/A'}</td>
                          <td class="p-3 text-sm text-ghost-muted">
                            {#if neighbor.dr}DR: {neighbor.dr}{/if}
                            {#if neighbor.bdr}<br/>BDR: {neighbor.bdr}{/if}
                            {#if !neighbor.dr && !neighbor.bdr}-{/if}
                          </td>
                        </tr>
                      {/each}
                    </tbody>
                  </table>
                </div>
              </div>
            {/if}
          {/each}
        {:else}
          <div class="glass-card p-12 text-center">
            <Radio class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
            <h2 class="text-xl font-semibold mb-2 text-ghost-text">No OSPF Data Found</h2>
            <p class="text-ghost-muted max-w-md mx-auto">
              OSPF neighbors were not found in the routing analysis. Ensure OSPF is configured on your firewalls and try refreshing.
            </p>
          </div>
        {/if}
      </div>
    {/if}

    {#if activeTab === 'topology'}
      <!-- Topology Visualization -->
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-lg font-semibold flex items-center gap-2">
            <Map class="w-5 h-5 text-neon-cyan" />
            Network Topology
          </h2>
          <div class="flex items-center gap-2">
            <button
              on:click={() => showTopology = !showTopology}
              class="px-3 py-1.5 rounded-lg border border-ghost-border text-sm text-ghost-muted hover:text-ghost-text flex items-center gap-2"
            >
              {#if showTopology}
                <EyeOff class="w-4 h-4" />
                <span>Hide</span>
              {:else}
                <Eye class="w-4 h-4" />
                <span>Show</span>
              {/if}
            </button>
          </div>
        </div>
        
        {#if showTopology && routingAnalysis.topology}
          <div class="relative min-h-[600px] border border-ghost-border rounded-lg p-6 bg-gradient-to-br from-ghost-surface/50 to-ghost-card/50">
            <!-- Legend -->
            <div class="absolute top-4 left-4 glass-card p-3 z-10">
              <p class="text-xs font-semibold text-ghost-text mb-2">Legend</p>
              <div class="space-y-1.5">
                <div class="flex items-center gap-2 text-xs">
                  <div class="w-3 h-3 rounded bg-neon-cyan"></div>
                  <span class="text-ghost-muted">Firewall</span>
                </div>
                <div class="flex items-center gap-2 text-xs">
                  <div class="w-3 h-3 rounded bg-green-500"></div>
                  <span class="text-ghost-muted">BGP Peer</span>
                </div>
                <div class="flex items-center gap-2 text-xs">
                  <div class="w-3 h-3 rounded bg-blue-500"></div>
                  <span class="text-ghost-muted">OSPF Neighbor</span>
                </div>
                <div class="flex items-center gap-2 text-xs">
                  <div class="w-3 h-3 rounded bg-purple-500"></div>
                  <span class="text-ghost-muted">Virtual Router</span>
                </div>
              </div>
            </div>

            <!-- Topology nodes -->
            <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4 relative z-0">
              {#each routingAnalysis.topology.nodes || [] as node}
                <div class="border-2 rounded-lg p-4 text-center transition-all hover:scale-105 cursor-pointer {
                  node.node_type === 'firewall' ? 'border-neon-cyan bg-neon-cyan/10 hover:bg-neon-cyan/20' :
                  node.node_type === 'bgp_peer' ? 'border-green-500 bg-green-500/10 hover:bg-green-500/20' :
                  node.node_type === 'ospf_neighbor' ? 'border-blue-500 bg-blue-500/10 hover:bg-blue-500/20' :
                  node.node_type === 'virtual_router' ? 'border-purple-500 bg-purple-500/10 hover:bg-purple-500/20' :
                  'border-ghost-border bg-ghost-surface hover:bg-ghost-surface/80'
                }">
                  <div class="mb-2">
                    {#if node.node_type === 'firewall'}
                      <Server class="w-8 h-8 mx-auto text-neon-cyan" />
                    {:else if node.node_type === 'bgp_peer'}
                      <Globe class="w-8 h-8 mx-auto text-green-400" />
                    {:else if node.node_type === 'ospf_neighbor'}
                      <Radio class="w-8 h-8 mx-auto text-blue-400" />
                    {:else if node.node_type === 'virtual_router'}
                      <Layers class="w-8 h-8 mx-auto text-purple-400" />
                    {:else}
                      <Network class="w-8 h-8 mx-auto text-ghost-muted" />
                    {/if}
                  </div>
                  <div class="font-semibold text-ghost-text text-sm truncate" title={node.label}>
                    {node.label}
                  </div>
                  <div class="text-xs text-ghost-muted capitalize mt-0.5">
                    {node.node_type?.replace('_', ' ')}
                  </div>
                  {#if node.asn}
                    <div class="text-xs text-green-400 mt-1">AS{node.asn}</div>
                  {/if}
                  {#if node.route_count}
                    <div class="text-xs text-ghost-muted mt-1">{node.route_count} routes</div>
                  {/if}
                  <div class="mt-2">
                    <span class="inline-flex items-center gap-1 text-xs px-2 py-0.5 rounded-full {
                      node.health_status === 'healthy' ? 'bg-green-500/20 text-green-400' :
                      node.health_status === 'degraded' ? 'bg-yellow-500/20 text-yellow-400' :
                      node.health_status === 'critical' ? 'bg-red-500/20 text-red-400' :
                      'bg-ghost-surface text-ghost-muted'
                    }">
                      {#if node.health_status === 'healthy'}
                        <CheckCircle class="w-3 h-3" />
                      {:else if node.health_status === 'critical'}
                        <XCircle class="w-3 h-3" />
                      {:else}
                        <AlertCircle class="w-3 h-3" />
                      {/if}
                      {node.health_status || 'unknown'}
                    </span>
                  </div>
                </div>
              {/each}
            </div>

            <!-- Connection info -->
            {#if routingAnalysis.topology.edges?.length > 0}
              <div class="mt-6 pt-4 border-t border-ghost-border">
                  <p class="text-sm text-ghost-muted">
                    {routingAnalysis.topology.edges.length} connections • 
                    {countBgpEdges(routingAnalysis.topology.edges)} BGP • 
                    {countOspfEdges(routingAnalysis.topology.edges)} OSPF
                  </p>
              </div>
            {/if}
          </div>
        {:else if !routingAnalysis.topology}
          <div class="text-center py-12">
            <Map class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
            <p class="text-ghost-muted">No topology data available</p>
          </div>
        {/if}
      </div>
    {/if}

    {#if activeTab === 'drift'}
      <!-- Drift Detection Tab -->
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-lg font-semibold flex items-center gap-2">
            <Target class="w-5 h-5 text-red-400" />
            Configuration Drift Detection
            <span class="text-sm font-normal text-ghost-muted">({sortedDrifts.length} issues)</span>
          </h2>
        </div>

        {#if sortedDrifts.length > 0}
          <div class="space-y-3">
            {#each sortedDrifts as drift}
              <div class="border rounded-lg p-4 {getSeverityBgColor(drift.severity)} transition-all hover:scale-[1.005]">
                <div class="flex items-start justify-between mb-2">
                  <div class="flex items-center gap-3">
                    <svelte:component this={getSeverityIcon(drift.severity)} class="w-5 h-5 {getSeverityColor(drift.severity)}" />
                    <div>
                      <span class="font-semibold text-ghost-text">{drift.destination}</span>
                      <span class="text-sm text-ghost-muted ml-2">({drift.device_serial})</span>
                    </div>
                  </div>
                  <div class="flex items-center gap-2">
                    <span class="px-2 py-1 rounded text-xs font-semibold uppercase {getSeverityColor(drift.severity)}">
                      {drift.severity}
                    </span>
                    <span class="px-2 py-1 rounded text-xs bg-ghost-surface text-ghost-muted">
                      {drift.drift_type?.replace('_', ' ') || 'Unknown'}
                    </span>
                  </div>
                </div>
                
                <p class="text-sm text-ghost-muted mb-3">{drift.message}</p>
                
                <div class="grid grid-cols-2 gap-4 text-sm">
                  {#if drift.expected_nexthop || drift.actual_nexthop}
                    <div class="p-2 rounded bg-ghost-surface/50">
                      <p class="text-xs text-ghost-muted mb-1">Expected</p>
                      <p class="font-mono text-ghost-text">{drift.expected_nexthop || drift.expected_value || 'N/A'}</p>
                    </div>
                    <div class="p-2 rounded bg-ghost-surface/50">
                      <p class="text-xs text-ghost-muted mb-1">Actual</p>
                      <p class="font-mono text-ghost-text">{drift.actual_nexthop || drift.actual_value || 'N/A'}</p>
                    </div>
                  {/if}
                </div>
                
                <div class="flex items-center justify-between mt-3 pt-3 border-t border-ghost-border/50">
                  <span class="text-xs text-ghost-muted">
                    Detected: {formatTimestamp(drift.detected_at)}
                  </span>
                  <div class="flex items-center gap-2">
                    {#if !drift.acknowledged}
                      <button class="text-xs text-neon-cyan hover:underline">Acknowledge</button>
                    {:else}
                      <span class="text-xs text-green-400 flex items-center gap-1">
                        <CheckCircle class="w-3 h-3" /> Acknowledged
                      </span>
                    {/if}
                  </div>
                </div>
              </div>
            {/each}
          </div>
        {:else}
          <div class="text-center py-12">
            <CheckCircle2 class="w-16 h-16 mx-auto mb-4 text-green-400" />
            <h3 class="text-xl font-semibold text-ghost-text mb-2">No Configuration Drift</h3>
            <p class="text-ghost-muted">All routes match expected configuration</p>
          </div>
        {/if}
      </div>
    {/if}

    {#if activeTab === 'flaps'}
      <!-- Route Flaps Tab -->
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-lg font-semibold flex items-center gap-2">
            <Activity class="w-5 h-5 text-orange-400" />
            Route Flap Detection
            <span class="text-sm font-normal text-ghost-muted">({sortedFlaps.length} flapping routes)</span>
          </h2>
        </div>

        {#if sortedFlaps.length > 0}
          <div class="space-y-3">
            {#each sortedFlaps as flap}
              <div class="border border-ghost-border rounded-lg p-4 hover:bg-ghost-surface/30 transition-all">
                <div class="flex items-start justify-between mb-2">
                  <div>
                    <span class="font-semibold text-ghost-text">{flap.destination}</span>
                    <span class="text-sm text-ghost-muted ml-2">({flap.device_serial})</span>
                  </div>
                  <div class="flex items-center gap-2">
                    <span class="px-2 py-1 rounded text-xs font-semibold bg-orange-500/20 text-orange-400">
                      {flap.flap_count} changes
                    </span>
                    <span class="px-2 py-1 rounded text-xs {
                      flap.status === 'active' ? 'bg-red-500/20 text-red-400' :
                      flap.status === 'suppressed' ? 'bg-yellow-500/20 text-yellow-400' :
                      flap.status === 'resolved' ? 'bg-green-500/20 text-green-400' :
                      'bg-ghost-surface text-ghost-muted'
                    }">
                      {flap.status || 'active'}
                    </span>
                  </div>
                </div>
                
                <div class="grid grid-cols-3 gap-4 text-sm mb-3">
                  <div>
                    <p class="text-xs text-ghost-muted">First Seen</p>
                    <p class="text-ghost-text">{formatTimestamp(flap.first_seen)}</p>
                  </div>
                  <div>
                    <p class="text-xs text-ghost-muted">Last Seen</p>
                    <p class="text-ghost-text">{formatTimestamp(flap.last_seen)}</p>
                  </div>
                  <div>
                    <p class="text-xs text-ghost-muted">Duration</p>
                    <p class="text-ghost-text">
                      {flap.duration_seconds ? `${Math.round(flap.duration_seconds / 60)} min` : 'N/A'}
                    </p>
                  </div>
                </div>
                
                {#if flap.changes && flap.changes.length > 0}
                  <div class="border-t border-ghost-border pt-3">
                    <p class="text-xs text-ghost-muted mb-2">Recent Changes:</p>
                    <div class="space-y-1.5 max-h-32 overflow-y-auto">
                      {#each flap.changes.slice(0, 5) as change}
                        <div class="flex items-center gap-2 text-xs">
                          <span class="text-ghost-muted w-32 shrink-0">{formatTimestamp(change.timestamp)}</span>
                          <span class="text-ghost-text flex-1">{change.reason}</span>
                        </div>
                      {/each}
                      {#if flap.changes.length > 5}
                        <p class="text-xs text-ghost-muted">... and {flap.changes.length - 5} more</p>
                      {/if}
                    </div>
                  </div>
                {/if}
                
                {#if flap.damping_applied}
                  <div class="mt-3 p-2 rounded bg-yellow-500/10 text-yellow-400 text-xs flex items-center gap-2">
                    <Pause class="w-3 h-3" />
                    Route damping applied
                    {#if flap.suppression_time}
                      - suppressed until {formatTimestamp(flap.suppression_time)}
                    {/if}
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {:else}
          <div class="text-center py-12">
            <CheckCircle2 class="w-16 h-16 mx-auto mb-4 text-green-400" />
            <h3 class="text-xl font-semibold text-ghost-text mb-2">No Route Flapping</h3>
            <p class="text-ghost-muted">All routes are stable</p>
          </div>
        {/if}
      </div>
    {/if}
  {:else}
    <div class="glass-card p-16 text-center">
      <Route class="w-20 h-20 mx-auto mb-6 text-ghost-muted" />
      <h2 class="text-2xl font-semibold mb-3">No Data Available</h2>
      <p class="text-ghost-muted mb-6">Click Refresh to load routing analysis data.</p>
      <button 
        on:click={loadRoutingData}
        class="neon-button inline-flex items-center gap-2"
      >
        <RefreshCw class="w-4 h-4" />
        Load Data
      </button>
    </div>
  {/if}
</div>

<!-- Route Detail Modal -->
{#if selectedRoute}
  <!-- svelte-ignore a11y-non-interactive-element-with-event-handlers -->
  <div 
    class="fixed inset-0 bg-black/50 backdrop-blur-sm z-50 flex items-center justify-center p-4"
    on:click={() => selectedRoute = null}
    on:keydown={(e) => e.key === 'Escape' && (selectedRoute = null)}
    role="dialog"
    aria-modal="true"
    tabindex="-1"
  >
    <div 
      class="glass-card max-w-2xl w-full max-h-[80vh] overflow-y-auto"
      on:click|stopPropagation
      on:keydown|stopPropagation
      role="presentation"
    >
      <div class="p-6 border-b border-ghost-border flex items-center justify-between">
        <h3 class="text-lg font-semibold text-ghost-text flex items-center gap-2">
          <Route class="w-5 h-5 text-neon-cyan" />
          Route Details
        </h3>
        <button 
          on:click={() => selectedRoute = null}
          class="text-ghost-muted hover:text-ghost-text"
        >
          <XCircle class="w-5 h-5" />
        </button>
      </div>
      
      <div class="p-6 space-y-4">
        <div class="grid grid-cols-2 gap-4">
          <div>
            <p class="text-xs text-ghost-muted mb-1">Destination</p>
            <p class="font-mono text-ghost-text">{selectedRoute.destination}</p>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Next Hop</p>
            <p class="font-mono text-ghost-text">{selectedRoute.nexthop}</p>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Interface</p>
            <p class="text-ghost-text">{selectedRoute.interface || 'N/A'}</p>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Protocol</p>
            <span class="px-2 py-0.5 rounded text-xs {getProtocolColor(selectedRoute.protocol)}">
              {selectedRoute.protocol}
            </span>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Metric</p>
            <p class="text-ghost-text">{selectedRoute.metric || 0}</p>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Age</p>
            <p class="text-ghost-text">{selectedRoute.age || 'N/A'}</p>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Device</p>
            <p class="text-ghost-text">{selectedRoute.device_hostname}</p>
          </div>
          <div>
            <p class="text-xs text-ghost-muted mb-1">Virtual Router</p>
            <p class="text-ghost-text">{selectedRoute.virtual_router || 'default'}</p>
          </div>
        </div>
        
        {#if selectedRoute.ecmp_paths?.length > 0}
          <div class="border-t border-ghost-border pt-4">
            <p class="text-sm font-semibold text-ghost-text mb-2">ECMP Paths</p>
            <div class="space-y-2">
              {#each selectedRoute.ecmp_paths as path}
                <div class="p-2 rounded bg-ghost-surface text-sm">
                  <span class="text-ghost-text">{path.nexthop}</span>
                  <span class="text-ghost-muted ml-2">via {path.interface || 'N/A'}</span>
                  {#if path.weight}
                    <span class="text-ghost-muted ml-2">(weight: {path.weight})</span>
                  {/if}
                </div>
              {/each}
            </div>
          </div>
        {/if}
        
        {#if selectedRoute.admin_distance}
          <div class="grid grid-cols-2 gap-4 border-t border-ghost-border pt-4">
            <div>
              <p class="text-xs text-ghost-muted mb-1">Admin Distance</p>
              <p class="text-ghost-text">{selectedRoute.admin_distance}</p>
            </div>
            {#if selectedRoute.preference}
              <div>
                <p class="text-xs text-ghost-muted mb-1">Preference</p>
                <p class="text-ghost-text">{selectedRoute.preference}</p>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  @keyframes slide-in {
    from {
      opacity: 0;
      transform: translateX(1rem);
    }
    to {
      opacity: 1;
      transform: translateX(0);
    }
  }
  
  @keyframes slide-down {
    from {
      opacity: 0;
      transform: translateY(-0.5rem);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
  
  .animate-slide-in {
    animation: slide-in 0.3s ease-out;
  }
  
  .animate-slide-down {
    animation: slide-down 0.2s ease-out;
  }
</style>
