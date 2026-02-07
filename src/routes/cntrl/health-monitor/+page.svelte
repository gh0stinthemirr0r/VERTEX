<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    Heart, 
    Activity, 
    AlertTriangle, 
    CheckCircle, 
    RefreshCw,
    Cpu,
    HardDrive,
    Network,
    Clock,
    Shield,
    TrendingUp,
    TrendingDown,
    AlertCircle,
    Server,
    Zap,
    Calendar,
    FileText,
    GitBranch,
    XCircle,
    ChevronDown,
    ChevronUp,
    Info,
    Eye,
    BarChart3,
    Gauge,
    Layers,
    X,
    ExternalLink,
    Filter,
    Search,
    SortAsc,
    SortDesc,
    Download,
    Settings,
    Bell,
    Wifi,
    WifiOff,
    Database,
    Lock,
    Unlock,
    Package,
    ArrowUpRight,
    ArrowDownRight,
    Minus
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall } from '$lib/api/client';
  import type { SystemInfo, SystemResources } from '$lib/types/core';
  import { platformStore } from '$lib/stores/platform';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import { fade, fly, slide, scale } from 'svelte/transition';
  import { quintOut, elasticOut, backOut } from 'svelte/easing';

  // ============================================================================
  // TYPES & INTERFACES
  // ============================================================================

  interface HealthScoreBreakdown {
    category: string;
    label: string;
    maxPoints: number;
    earnedPoints: number;
    status: 'good' | 'warning' | 'critical';
    details: string;
    icon: any;
  }

  interface HealthDevice {
    serial?: string;
    hostname?: string;
    software_version?: string;
    softwareVersion?: string;
    model?: string;
    sw_version?: string;
    connected?: boolean;
    uptime?: string;
    ip_address?: string;
    health?: {
      score: number;
      status: string;
      issues: HealthIssue[];
    };
    resources?: {
      cpu_usage: number;
      memory_usage: number;
      disk_usage: number;
      session_count: number;
      session_max: number;
      packet_rate: number | null;
      flow_rate: number | null;
    };
    content?: {
      app_version: string | null;
      threat_version: string | null;
      url_filtering_version: string | null;
      gp_client_version: string | null;
      content_age_days: number | null;
    };
    jobs?: {
      active_jobs: number;
      failed_jobs_24h: number;
      last_commit_time: string | null;
      pending_changes: boolean;
    };
    ha_state?: {
      state: string;
      peer_serial?: string;
      peer_state?: string;
      sync_status?: string;
    };
    last_updated?: string;
    issues?: HealthIssue[];
    [key: string]: any;
  }

  interface HealthIssue {
    severity: 'critical' | 'warning' | 'info';
    category: string;
    message: string;
    recommendation?: string;
  }

  interface TooltipState {
    visible: boolean;
    x: number;
    y: number;
    content: {
      title: string;
      description: string;
      metrics?: { label: string; value: string; status?: string }[];
    };
  }

  // ============================================================================
  // STATE VARIABLES
  // ============================================================================

  let devices: HealthDevice[] = [];
  let loading = false;
  let lastRefresh: Date | null = null;
  let autoRefresh = true;
  let refreshInterval: ReturnType<typeof setInterval> | null = null;
  let selectedDevice: HealthDevice | null = null;
  let showDeviceDetail = false;
  let detailBreakdown: HealthScoreBreakdown[] = [];
  
  $: if (selectedDevice) {
    detailBreakdown = calculateHealthScoreBreakdown(selectedDevice);
  } else {
    detailBreakdown = [];
  }
  let error: string | null = null;
  let isRefreshing = false;
  let loadInProgress = false;
  let healthOverview: any = null;

  // UI State
  let searchQuery = '';
  let statusFilter: 'all' | 'healthy' | 'warning' | 'critical' = 'all';
  let sortBy: 'health' | 'hostname' | 'cpu' | 'memory' | 'sessions' = 'health';
  let sortDirection: 'asc' | 'desc' = 'desc';
  let viewMode: 'grid' | 'list' | 'compact' = 'grid';
  let showFleetInsights = true;
  let expandedScoreDevice: string | null = null;

  // Tooltip state
  let tooltip: TooltipState = {
    visible: false,
    x: 0,
    y: 0,
    content: { title: '', description: '' }
  };

  // Animation state
  let mounted = false;

  // ============================================================================
  // HEALTH SCORE CONFIGURATION
  // ============================================================================

  const healthScoreConfig = {
    resources: { maxPoints: 25, label: 'Resource Utilization', icon: Cpu },
    sessions: { maxPoints: 10, label: 'Session Capacity', icon: Activity },
    ha: { maxPoints: 15, label: 'High Availability', icon: GitBranch },
    jobs: { maxPoints: 10, label: 'Job Health', icon: Settings },
    content: { maxPoints: 10, label: 'Content Freshness', icon: Package }
  };

  const healthScoreDescriptions: Record<string, string> = {
    resources: 'Evaluates CPU, memory, and disk utilization. High resource usage can impact performance and security processing.',
    sessions: 'Tracks session table capacity utilization. Near-capacity conditions can cause connection drops.',
    ha: 'Assesses high availability state and peer synchronization. Critical for maintaining redundancy.',
    jobs: 'Monitors active and failed jobs. Failed jobs may indicate configuration or communication issues.',
    content: 'Checks freshness of security content packages. Outdated content reduces threat detection effectiveness.'
  };

  // ============================================================================
  // LIFECYCLE HOOKS
  // ============================================================================

  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    await loadHealthData();
    if (autoRefresh) {
      startAutoRefresh();
    }
    setTimeout(() => { mounted = true; }, 100);
  });

  onDestroy(() => {
    stopAutoRefresh();
  });

  // ============================================================================
  // CONNECTION REACTIVITY
  // ============================================================================

  let connectionCheckTimeout: ReturnType<typeof setTimeout> | null = null;
  let hasLoadedOnce = false;
  
  $: if ($activeConnection && !loading && devices.length === 0 && !loadInProgress && !hasLoadedOnce) {
    if (connectionCheckTimeout) clearTimeout(connectionCheckTimeout);
    connectionCheckTimeout = setTimeout(() => {
      if (!$activeConnection || loading || loadInProgress || hasLoadedOnce) return;
      hasLoadedOnce = true;
      loadHealthData();
    }, 500);
  }

  // ============================================================================
  // DATA LOADING
  // ============================================================================

  async function loadHealthData() {
    // Ensure connection is loaded first
    if (!$activeConnection) {
      console.log('[HealthMonitor] No active connection, ensuring Primary Panorama connection...');
      const connId = await connectionService.ensurePrimaryPanorama();
      if (!connId) {
        error = 'No active Palo Alto Panorama connection. Please configure a connection first.';
        return;
      }
    }
    
    if (loadInProgress) {
      console.log('[HealthMonitor] Health data load already in progress, skipping...');
      return;
    }
    
    loadInProgress = true;
    loading = true;
    error = null;
    
    try {
      console.log('[HealthMonitor] Loading health data...');
      
      // Use direct REST API call for consistency
      const { apiClient } = await import('$lib/api/client');
      const response = await apiClient.get<any>('/api/pa/health/overview');
      
      console.log('Health data response:', response);
      
      if (!response) {
        throw new Error('Empty response from health API');
      }
      
      const devicesData = response.devices || response || [];
      
      if (!Array.isArray(devicesData)) {
        console.error('Invalid response structure:', response);
        throw new Error('Invalid response structure: expected devices array');
      }
      
      devices = devicesData.map((d: any) => transformDeviceData(d));
      healthOverview = response;
      lastRefresh = new Date();
      hasLoadedOnce = true;
      
      console.log(`[HealthMonitor] Loaded ${devices.length} devices`);
    } catch (err: any) {
      console.error('Failed to load health data:', err);
      error = err?.message || err?.toString() || 'Failed to load health data';
      devices = [];
      healthOverview = null;
    } finally {
      loading = false;
      loadInProgress = false;
      isRefreshing = false;
    }
  }

  function transformDeviceData(d: any): HealthDevice {
    const device = d.device || d;
    const resources = d.resources || device.resources || {};
    const content = d.content || device.content || {};
    const jobs = d.jobs || device.jobs || {};
    
    return {
      ...device,
      serial: device.serial || device.Serial || d.serial || 'unknown',
      hostname: device.hostname || device.Hostname || device.name || d.hostname || 'Unknown',
      model: device.model || device.Model || d.model || 'N/A',
      sw_version: device.sw_version || device.swVersion || device.version || d.sw_version || 'N/A',
      ip_address: device.ip_address || device.ipAddress || d.ip_address || null,
      connected: true, // All devices from Panorama are connected
      uptime: device.uptime || d.uptime || null,
      health: {
        score: d.health_score || d.healthScore || device.health_score || 0,
        status: d.status || device.status || 'unknown',
        issues: d.issues || device.issues || []
      },
      resources: {
        cpu_usage: resources.cpu_usage || resources.cpuUsage || 0,
        memory_usage: resources.memory_usage || resources.memoryUsage || 0,
        disk_usage: resources.disk_usage || resources.diskUsage || 0,
        session_count: resources.session_count || resources.sessionCount || 0,
        session_max: resources.session_max || resources.sessionMax || 0,
        packet_rate: resources.packet_rate ?? resources.packetRate ?? null,
        flow_rate: resources.flow_rate || resources.flowRate || null
      },
      content: {
        app_version: content.app_version || content.appVersion || null,
        threat_version: content.threat_version || content.threatVersion || null,
        url_filtering_version: content.url_filtering_version || content.urlFilteringVersion || null,
        gp_client_version: content.gp_client_version || content.gpClientVersion || null,
        content_age_days: content.content_age_days || content.contentAgeDays || null
      },
      jobs: {
        active_jobs: jobs.active_jobs || jobs.activeJobs || 0,
        failed_jobs_24h: jobs.failed_jobs_24h || jobs.failedJobs24h || 0,
        last_commit_time: jobs.last_commit_time || jobs.lastCommitTime || null,
        pending_changes: jobs.pending_changes || jobs.pendingChanges || false
      },
      ha_state: d.ha_state || device.ha_state || null,
      issues: d.issues || device.issues || [],
      last_updated: d.last_updated || device.last_updated || new Date().toISOString()
    };
  }

  async function loadDeviceDetail(serial: string) {
    if (!$activeConnection) return;
    
    try {
      const { apiClient } = await import('$lib/api/client');
      const detail = await apiClient.get<any>(`/api/pa/health/device/${serial}`);
      
      selectedDevice = transformDeviceData(detail);
      showDeviceDetail = true;
    } catch (err) {
      console.error('Failed to load device detail:', err);
      // Use cached device data
      selectedDevice = devices.find(d => d.serial === serial) || null;
      if (selectedDevice) {
        showDeviceDetail = true;
      }
    }
  }

  // ============================================================================
  // AUTO-REFRESH
  // ============================================================================

  function startAutoRefresh() {
    if (refreshInterval) clearInterval(refreshInterval);
    refreshInterval = setInterval(() => {
      if (!loadInProgress) {
        isRefreshing = true;
        loadHealthData();
      }
    }, 30000);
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
  }

  // ============================================================================
  // HEALTH SCORE CALCULATIONS
  // ============================================================================

  function calculateHealthScoreBreakdown(device: HealthDevice): HealthScoreBreakdown[] {
    const breakdown: HealthScoreBreakdown[] = [];
    
    // Resources (25 points)
    let resourcePoints = 25;
    let resourceStatus: 'good' | 'warning' | 'critical' = 'good';
    const resourceDetails: string[] = [];
    
    const cpu = device.resources?.cpu_usage || 0;
    const memory = device.resources?.memory_usage || 0;
    const disk = device.resources?.disk_usage || 0;

    if (cpu > 90) {
      resourcePoints -= 15;
      resourceStatus = 'critical';
      resourceDetails.push(`CPU critical at ${cpu.toFixed(1)}%`);
    } else if (cpu > 80) {
      resourcePoints -= 8;
      if (resourceStatus === 'good') resourceStatus = 'warning';
      resourceDetails.push(`CPU elevated at ${cpu.toFixed(1)}%`);
    }

    if (memory > 90) {
      resourcePoints -= 15;
      resourceStatus = 'critical';
      resourceDetails.push(`Memory critical at ${memory.toFixed(1)}%`);
    } else if (memory > 80) {
      resourcePoints -= 8;
      if (resourceStatus === 'good') resourceStatus = 'warning';
      resourceDetails.push(`Memory elevated at ${memory.toFixed(1)}%`);
    }

    if (disk > 90) {
      resourcePoints -= 10;
      resourceStatus = 'critical';
      resourceDetails.push(`Disk critical at ${disk.toFixed(1)}%`);
    } else if (disk > 80) {
      resourcePoints -= 5;
      if (resourceStatus === 'good') resourceStatus = 'warning';
      resourceDetails.push(`Disk elevated at ${disk.toFixed(1)}%`);
    }

    resourcePoints = Math.max(0, resourcePoints);
    breakdown.push({
      category: 'resources',
      label: 'Resources',
      maxPoints: 25,
      earnedPoints: resourcePoints,
      status: resourceStatus,
      details: resourceDetails.length > 0 
        ? resourceDetails.join('; ') 
        : `All resources healthy - CPU: ${cpu.toFixed(1)}%, Memory: ${memory.toFixed(1)}%, Disk: ${disk.toFixed(1)}%`,
      icon: Cpu
    });

    // Sessions (10 points)
    let sessionPoints = 10;
    let sessionStatus: 'good' | 'warning' | 'critical' = 'good';
    const sessionCount = device.resources?.session_count || 0;
    const sessionMax = device.resources?.session_max || 0;
    const sessionUtil = sessionMax > 0 ? (sessionCount / sessionMax) * 100 : 0;

    if (sessionUtil > 90) {
      sessionPoints = 0;
      sessionStatus = 'critical';
    } else if (sessionUtil > 80) {
      sessionPoints = 5;
      sessionStatus = 'warning';
    }

    breakdown.push({
      category: 'sessions',
      label: 'Sessions',
      maxPoints: 10,
      earnedPoints: sessionPoints,
      status: sessionStatus,
      details: `${sessionCount.toLocaleString()} / ${sessionMax.toLocaleString()} sessions (${sessionUtil.toFixed(1)}% utilized)`,
      icon: Activity
    });

    // HA State (15 points)
    let haPoints = 15;
    let haStatus: 'good' | 'warning' | 'critical' = 'good';
    let haDetails = 'No HA configured';

    if (device.ha_state) {
      const state = device.ha_state.state?.toLowerCase() || '';
      if (['suspended', 'error', 'non-functional'].includes(state)) {
        haPoints = 0;
        haStatus = 'critical';
        haDetails = `HA state is ${device.ha_state.state} - requires immediate attention`;
      } else if (state === 'passive') {
        if (device.ha_state.peer_state && device.ha_state.peer_state !== 'active') {
          haPoints = 10;
          haStatus = 'warning';
          haDetails = `Passive mode but peer state is ${device.ha_state.peer_state}`;
        } else {
          haDetails = `Passive mode - peer is active${device.ha_state.sync_status ? `, sync: ${device.ha_state.sync_status}` : ''}`;
        }
      } else if (state === 'active') {
        haDetails = `Active mode${device.ha_state.sync_status ? `, sync: ${device.ha_state.sync_status}` : ''}`;
      }
    }

    breakdown.push({
      category: 'ha',
      label: 'High Availability',
      maxPoints: 15,
      earnedPoints: haPoints,
      status: haStatus,
      details: haDetails,
      icon: GitBranch
    });

    // Jobs (10 points)
    let jobPoints = 10;
    let jobStatus: 'good' | 'warning' | 'critical' = 'good';
    const jobDetails: string[] = [];
    const activeJobs = device.jobs?.active_jobs || 0;
    const failedJobs = device.jobs?.failed_jobs_24h || 0;

    if (activeJobs > 5) {
      jobPoints -= 5;
      jobStatus = 'warning';
      jobDetails.push(`${activeJobs} active jobs`);
    }

    if (failedJobs > 3) {
      jobPoints -= 10;
      jobStatus = 'critical';
      jobDetails.push(`${failedJobs} failed jobs in 24h`);
    } else if (failedJobs > 0) {
      jobPoints -= failedJobs * 2;
      if (jobStatus === 'good') jobStatus = 'warning';
      jobDetails.push(`${failedJobs} failed jobs in 24h`);
    }

    jobPoints = Math.max(0, jobPoints);
    breakdown.push({
      category: 'jobs',
      label: 'Jobs',
      maxPoints: 10,
      earnedPoints: jobPoints,
      status: jobStatus,
      details: jobDetails.length > 0 
        ? jobDetails.join('; ') 
        : `All jobs healthy - ${activeJobs} active, ${failedJobs} failed`,
      icon: Settings
    });

    // Content Freshness (10 points)
    let contentPoints = 10;
    let contentStatus: 'good' | 'warning' | 'critical' = 'good';
    const contentAge = device.content?.content_age_days;

    if (contentAge !== null && contentAge !== undefined) {
      if (contentAge > 30) {
        contentPoints = 0;
        contentStatus = 'critical';
      } else if (contentAge > 14) {
        contentPoints = 5;
        contentStatus = 'warning';
      }
    }

    breakdown.push({
      category: 'content',
      label: 'Content',
      maxPoints: 10,
      earnedPoints: contentPoints,
      status: contentStatus,
      details: contentAge !== null && contentAge !== undefined
        ? `Content packages are ${contentAge} days old`
        : 'Content age information unavailable',
      icon: Package
    });

    return breakdown;
  }

  function getTotalScore(breakdown: HealthScoreBreakdown[]): number {
    return breakdown.reduce((sum, item) => sum + item.earnedPoints, 0);
  }

  // ============================================================================
  // UTILITY FUNCTIONS
  // ============================================================================

  function getHealthColor(status: string): string {
    switch (status) {
      case 'healthy': return 'text-emerald-400';
      case 'warning': return 'text-amber-400';
      case 'critical': return 'text-rose-400';
      default: return 'text-slate-400';
    }
  }

  function getHealthBgColor(status: string): string {
    switch (status) {
      case 'healthy': return 'bg-emerald-500/20 border-emerald-500/30';
      case 'warning': return 'bg-amber-500/20 border-amber-500/30';
      case 'critical': return 'bg-rose-500/20 border-rose-500/30';
      default: return 'bg-slate-500/20 border-slate-500/30';
    }
  }

  function getScoreColor(score: number): string {
    if (score >= 80) return 'text-emerald-400';
    if (score >= 50) return 'text-amber-400';
    return 'text-rose-400';
  }

  function getScoreGradient(score: number): string {
    if (score >= 80) return 'from-emerald-500 to-cyan-500';
    if (score >= 50) return 'from-amber-500 to-orange-500';
    return 'from-rose-500 to-red-600';
  }

  function getStatusColorClass(status: 'good' | 'warning' | 'critical'): string {
    switch (status) {
      case 'good': return 'text-emerald-400';
      case 'warning': return 'text-amber-400';
      case 'critical': return 'text-rose-400';
    }
  }

  function getStatusBgClass(status: 'good' | 'warning' | 'critical'): string {
    switch (status) {
      case 'good': return 'bg-emerald-500/20';
      case 'warning': return 'bg-amber-500/20';
      case 'critical': return 'bg-rose-500/20';
    }
  }

  function getResourceColor(value: number, threshold: number = 80): string {
    if (value >= threshold) return 'text-rose-400';
    if (value >= threshold * 0.7) return 'text-amber-400';
    return 'text-emerald-400';
  }

  function getResourceBarColor(value: number, threshold: number = 80): string {
    if (value >= threshold) return 'bg-gradient-to-r from-rose-500 to-red-600';
    if (value >= threshold * 0.7) return 'bg-gradient-to-r from-amber-500 to-orange-500';
    return 'bg-gradient-to-r from-emerald-500 to-cyan-500';
  }

  function formatUptime(uptime?: string): string {
    if (!uptime) return 'N/A';
    return uptime;
  }

  // ============================================================================
  // TOOLTIP HANDLERS
  // ============================================================================

  function showTooltip(event: MouseEvent, content: TooltipState['content']) {
    const rect = (event.target as HTMLElement).getBoundingClientRect();
    tooltip = {
      visible: true,
      x: rect.left + rect.width / 2,
      y: rect.top - 10,
      content
    };
  }

  function hideTooltip() {
    tooltip.visible = false;
  }

  function setStatusFilter(status: string) {
    statusFilter = status as 'all' | 'healthy' | 'warning' | 'critical';
  }

  function getHealthScoreLabel(category: string): string {
    const config = healthScoreConfig[category as keyof typeof healthScoreConfig];
    return config?.label || category;
  }

  function getHealthScoreDescription(category: string): string {
    return healthScoreDescriptions[category] || '';
  }

  // ============================================================================
  // COMPUTED VALUES
  // ============================================================================

  let healthyCount = 0;
  let warningCount = 0;
  let criticalCount = 0;
  let avgCpu = 0;
  let avgMemory = 0;
  let totalSessions = 0;
  let maxSessions = 0;
  let totalPacketRate = 0;
  let avgContentAge = 0;
  let totalActiveJobs = 0;
  let totalFailedJobs = 0;
  let haPairsCount = 0;
  let avgHealthScore = 0;

  let computeTimeout: ReturnType<typeof setTimeout> | null = null;
  $: if (devices.length > 0) {
    if (computeTimeout) clearTimeout(computeTimeout);
    computeTimeout = setTimeout(() => {
      healthyCount = devices.filter(d => d.health?.status === 'healthy').length;
      warningCount = devices.filter(d => d.health?.status === 'warning').length;
      criticalCount = devices.filter(d => d.health?.status === 'critical').length;
      
      const cpuSum = devices.reduce((sum, d) => sum + (d.resources?.cpu_usage || 0), 0);
      avgCpu = devices.length > 0 ? cpuSum / devices.length : 0;
      
      const memorySum = devices.reduce((sum, d) => sum + (d.resources?.memory_usage || 0), 0);
      avgMemory = devices.length > 0 ? memorySum / devices.length : 0;
      
      totalSessions = devices.reduce((sum, d) => sum + (d.resources?.session_count || 0), 0);
      maxSessions = devices.reduce((sum, d) => sum + (d.resources?.session_max || 0), 0);
      totalPacketRate = devices.reduce((sum, d) => {
        const rate = d.resources?.packet_rate;
        return sum + (rate !== null && rate !== undefined ? rate : 0);
      }, 0);
      
      const contentAgeSum = devices.reduce((sum, d) => sum + (d.content?.content_age_days || 0), 0);
      avgContentAge = devices.length > 0 ? Math.round(contentAgeSum / devices.length) : 0;
      
      totalActiveJobs = devices.reduce((sum, d) => sum + (d.jobs?.active_jobs || 0), 0);
      totalFailedJobs = devices.reduce((sum, d) => sum + (d.jobs?.failed_jobs_24h || 0), 0);
      haPairsCount = devices.filter(d => d.ha_state).length;
      
      const scoreSum = devices.reduce((sum, d) => sum + (d.health?.score || 0), 0);
      avgHealthScore = devices.length > 0 ? scoreSum / devices.length : 0;
    }, 100);
  } else {
    healthyCount = 0;
    warningCount = 0;
    criticalCount = 0;
    avgCpu = 0;
    avgMemory = 0;
    totalSessions = 0;
    maxSessions = 0;
    totalPacketRate = 0;
    avgContentAge = 0;
    totalActiveJobs = 0;
    totalFailedJobs = 0;
    haPairsCount = 0;
    avgHealthScore = 0;
  }

  // Filtered and sorted devices
  $: filteredDevices = devices
    .filter(d => {
      if (searchQuery) {
        const query = searchQuery.toLowerCase();
        const matchesSearch = 
          d.hostname?.toLowerCase().includes(query) ||
          d.serial?.toLowerCase().includes(query) ||
          d.model?.toLowerCase().includes(query) ||
          d.ip_address?.toLowerCase().includes(query);
        if (!matchesSearch) return false;
      }
      if (statusFilter !== 'all' && d.health?.status !== statusFilter) return false;
      return true;
    })
    .sort((a, b) => {
      let comparison = 0;
      switch (sortBy) {
        case 'health':
          comparison = (a.health?.score || 0) - (b.health?.score || 0);
          break;
        case 'hostname':
          comparison = (a.hostname || '').localeCompare(b.hostname || '');
          break;
        case 'cpu':
          comparison = (a.resources?.cpu_usage || 0) - (b.resources?.cpu_usage || 0);
          break;
        case 'memory':
          comparison = (a.resources?.memory_usage || 0) - (b.resources?.memory_usage || 0);
          break;
        case 'sessions':
          comparison = (a.resources?.session_count || 0) - (b.resources?.session_count || 0);
          break;
      }
      return sortDirection === 'asc' ? comparison : -comparison;
    });

  // Fleet health distribution for chart
  $: fleetHealthDistribution = {
    healthy: (healthyCount / Math.max(devices.length, 1)) * 100,
    warning: (warningCount / Math.max(devices.length, 1)) * 100,
    critical: (criticalCount / Math.max(devices.length, 1)) * 100
  };
</script>

<svelte:head>
  <title>Health Monitor - PANOPTICUS | PA \ CNTRL</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous">
  <link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600;700&family=Inter:wght@400;500;600;700&display=swap" rel="stylesheet">
</svelte:head>

<!-- Custom styles -->
<style>
  :global(.health-monitor) {
    --color-emerald: #10b981;
    --color-amber: #f59e0b;
    --color-rose: #f43f5e;
    --color-cyan: #06b6d4;
    --color-purple: #a855f7;
  }

  .radial-progress {
    --size: 120px;
    --thickness: 8px;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .radial-progress::before {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: conic-gradient(
      var(--progress-color, #10b981) calc(var(--progress, 0) * 1%),
      rgba(255,255,255,0.1) calc(var(--progress, 0) * 1%)
    );
    mask: radial-gradient(transparent calc(50% - var(--thickness)), black calc(50% - var(--thickness) + 1px));
    -webkit-mask: radial-gradient(transparent calc(50% - var(--thickness)), black calc(50% - var(--thickness) + 1px));
  }

  .score-ring {
    animation: scoreRingFill 1.5s ease-out forwards;
  }

  @keyframes scoreRingFill {
    from {
      stroke-dashoffset: 251.2;
    }
  }

  @keyframes pulse-glow {
    0%, 100% {
      box-shadow: 0 0 5px currentColor, 0 0 10px currentColor;
    }
    50% {
      box-shadow: 0 0 10px currentColor, 0 0 20px currentColor, 0 0 30px currentColor;
    }
  }

  .pulse-glow {
    animation: pulse-glow 2s ease-in-out infinite;
  }

  @keyframes shimmer {
    0% {
      background-position: -200% 0;
    }
    100% {
      background-position: 200% 0;
    }
  }

  .shimmer {
    background: linear-gradient(
      90deg,
      transparent 0%,
      rgba(255,255,255,0.1) 50%,
      transparent 100%
    );
    background-size: 200% 100%;
    animation: shimmer 2s infinite;
  }

  .glass-card {
    background: rgba(15, 23, 42, 0.8);
    backdrop-filter: blur(16px);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 12px;
  }

  .glass-card-hover:hover {
    border-color: rgba(6, 182, 212, 0.3);
    box-shadow: 0 0 20px rgba(6, 182, 212, 0.1);
  }

  .neon-border {
    position: relative;
  }

  .neon-border::after {
    content: '';
    position: absolute;
    inset: -1px;
    border-radius: inherit;
    padding: 1px;
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.5), rgba(168, 85, 247, 0.5));
    mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
    -webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
    mask-composite: exclude;
    -webkit-mask-composite: xor;
    opacity: 0;
    transition: opacity 0.3s;
  }

  .neon-border:hover::after {
    opacity: 1;
  }

  .metric-card {
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .metric-card:hover {
    transform: translateY(-2px);
  }

  .device-card {
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .device-card:hover {
    transform: translateY(-4px);
    border-color: rgba(6, 182, 212, 0.4);
    box-shadow: 0 8px 32px rgba(6, 182, 212, 0.15);
  }

  .score-breakdown-bar {
    transition: width 0.8s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .tooltip-container {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
  }

  /* Scrollbar styling */
  :global(.custom-scrollbar::-webkit-scrollbar) {
    width: 6px;
    height: 6px;
  }

  :global(.custom-scrollbar::-webkit-scrollbar-track) {
    background: rgba(255, 255, 255, 0.05);
    border-radius: 3px;
  }

  :global(.custom-scrollbar::-webkit-scrollbar-thumb) {
    background: rgba(6, 182, 212, 0.3);
    border-radius: 3px;
  }

  :global(.custom-scrollbar::-webkit-scrollbar-thumb:hover) {
    background: rgba(6, 182, 212, 0.5);
  }
</style>

<div class="health-monitor min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950 text-slate-100 p-6">
  <!-- Background Effects -->
  <div class="fixed inset-0 pointer-events-none overflow-hidden">
    <div class="absolute top-0 left-1/4 w-96 h-96 bg-cyan-500/5 rounded-full blur-3xl"></div>
    <div class="absolute bottom-0 right-1/4 w-96 h-96 bg-purple-500/5 rounded-full blur-3xl"></div>
    <div class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[800px] h-[800px] bg-emerald-500/3 rounded-full blur-3xl"></div>
  </div>

  <div class="relative z-10 max-w-[1920px] mx-auto space-y-6">
    <!-- Header -->
    <header class="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4" in:fly={{ y: -20, duration: 500, delay: 100 }}>
      <div class="flex items-center gap-4">
        <div class="relative">
          <div class="w-14 h-14 rounded-2xl bg-gradient-to-br from-cyan-500 to-purple-600 flex items-center justify-center shadow-lg shadow-cyan-500/20">
            <Heart class="w-7 h-7 text-white" />
          </div>
          {#if devices.length > 0}
            <div class="absolute -bottom-1 -right-1 w-5 h-5 rounded-full bg-emerald-500 border-2 border-slate-900 flex items-center justify-center">
              <span class="text-[10px] font-bold">{devices.length}</span>
            </div>
          {/if}
        </div>
        <div>
          <h1 class="text-3xl font-bold bg-gradient-to-r from-white to-slate-400 bg-clip-text text-transparent">
            Health Monitor
          </h1>
          <p class="text-slate-500 text-sm font-medium tracking-wide">
            PANOPTICUS • Global Health & Situational Awareness
          </p>
        </div>
      </div>
      
      <div class="flex flex-wrap items-center gap-3">
        <!-- Auto-refresh toggle -->
        <label class="flex items-center gap-2 px-3 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 cursor-pointer hover:border-cyan-500/30 transition-colors">
          <input 
            type="checkbox" 
            bind:checked={autoRefresh} 
            on:change={toggleAutoRefresh}
            class="sr-only peer"
          />
          <div class="relative w-9 h-5 bg-slate-700 rounded-full peer-checked:bg-cyan-600 transition-colors">
            <div class="absolute top-0.5 left-0.5 w-4 h-4 bg-white rounded-full transition-transform peer-checked:translate-x-4"></div>
          </div>
          <span class="text-sm text-slate-400">Auto-refresh</span>
          <span class="text-xs text-slate-500 font-mono">30s</span>
        </label>

        <!-- Refresh button -->
        <button 
          on:click={() => { isRefreshing = true; loadHealthData(); }}
          disabled={loading || loadInProgress}
          class="flex items-center gap-2 px-4 py-2 rounded-lg bg-gradient-to-r from-cyan-600 to-cyan-700 hover:from-cyan-500 hover:to-cyan-600 disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-lg shadow-cyan-500/20 hover:shadow-cyan-500/30"
        >
          <RefreshCw class="w-4 h-4 {loading || isRefreshing ? 'animate-spin' : ''}" />
          <span class="font-medium">
            {#if loading && !isRefreshing}Loading...{:else if isRefreshing}Refreshing...{:else}Refresh{/if}
          </span>
        </button>
      </div>
    </header>

    {#if !$activeConnection}
      <!-- No Connection State -->
      {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
      <div class="glass-card p-16 text-center" in:scale={{ duration: 500, start: 0.95 }}>
        <div class="mx-auto w-20 h-20 rounded-full bg-slate-800 flex items-center justify-center mb-6 ring-2 ring-slate-700">
          <Heart class="w-10 h-10 text-slate-500" />
        </div>
        <h2 class="text-2xl font-bold text-slate-300 mb-3">{errorMsg.title}</h2>
        <p class="text-slate-500 max-w-lg mx-auto">{errorMsg.message}</p>
      </div>
    {:else if loading && devices.length === 0}
      <!-- Loading State -->
      <div class="glass-card p-16 text-center" in:scale={{ duration: 500, start: 0.95 }}>
        <div class="relative w-20 h-20 mx-auto mb-6">
          <div class="absolute inset-0 rounded-full border-4 border-slate-700"></div>
          <div class="absolute inset-0 rounded-full border-4 border-t-cyan-500 animate-spin"></div>
          <div class="absolute inset-3 rounded-full border-4 border-slate-700"></div>
          <div class="absolute inset-3 rounded-full border-4 border-t-purple-500 animate-spin" style="animation-direction: reverse; animation-duration: 1.5s;"></div>
        </div>
        <p class="text-slate-400 font-medium">Loading health telemetry...</p>
        {#if error}
          <p class="text-rose-400 text-sm mt-3">{error}</p>
        {/if}
      </div>
    {:else if error && devices.length === 0}
      <!-- Error State -->
      <div class="glass-card p-16 text-center border border-rose-500/30" in:scale={{ duration: 500, start: 0.95 }}>
        <div class="mx-auto w-20 h-20 rounded-full bg-rose-500/10 flex items-center justify-center mb-6 ring-2 ring-rose-500/30">
          <AlertCircle class="w-10 h-10 text-rose-400" />
        </div>
        <h2 class="text-2xl font-bold text-rose-400 mb-3">Failed to Load Health Data</h2>
        <p class="text-slate-400 mb-6 max-w-lg mx-auto">{error}</p>
        <button 
          on:click={() => { error = null; loadHealthData(); }}
          class="inline-flex items-center gap-2 px-6 py-3 rounded-lg bg-rose-500/20 hover:bg-rose-500/30 text-rose-400 border border-rose-500/30 transition-colors"
        >
          <RefreshCw class="w-4 h-4" />
          <span>Retry</span>
        </button>
      </div>
    {:else if devices.length === 0}
      <!-- No Devices State -->
      <div class="glass-card p-16 text-center" in:scale={{ duration: 500, start: 0.95 }}>
        <div class="mx-auto w-20 h-20 rounded-full bg-slate-800 flex items-center justify-center mb-6 ring-2 ring-slate-700">
          <Network class="w-10 h-10 text-slate-500" />
        </div>
        <h2 class="text-2xl font-bold text-slate-300 mb-3">No Devices Found</h2>
        <p class="text-slate-500 mb-6">No managed devices were returned from Panorama.</p>
        <button 
          on:click={() => loadHealthData()}
          class="inline-flex items-center gap-2 px-6 py-3 rounded-lg bg-cyan-500/20 hover:bg-cyan-500/30 text-cyan-400 border border-cyan-500/30 transition-colors"
        >
          <RefreshCw class="w-4 h-4" />
          <span>Refresh</span>
        </button>
      </div>
    {:else}
      <!-- Main Dashboard -->
      <div class="space-y-6">
        <!-- Fleet Health Overview -->
        <section class="grid grid-cols-1 xl:grid-cols-4 gap-6" in:fly={{ y: 20, duration: 500, delay: 200 }}>
          <!-- Overall Fleet Score -->
          <div class="xl:col-span-1 glass-card p-6 relative overflow-hidden">
            <div class="absolute top-0 right-0 w-32 h-32 bg-gradient-to-br from-cyan-500/10 to-purple-500/10 rounded-full blur-2xl -translate-y-1/2 translate-x-1/2"></div>
            <div class="relative">
              <div class="flex items-center justify-between mb-4">
                <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider">Fleet Health Score</h3>
                <button 
                  class="p-1.5 rounded-lg hover:bg-slate-700/50 transition-colors"
                  on:mouseenter={(e) => showTooltip(e, {
                    title: 'Fleet Health Score',
                    description: 'Weighted average of all device health scores. Scores are calculated based on resources, HA state, job health, and content freshness.',
                    metrics: [
                      { label: 'Score Range', value: '0-100' },
                      { label: 'Healthy', value: '≥ 80' },
                      { label: 'Warning', value: '50-79' },
                      { label: 'Critical', value: '< 50' }
                    ]
                  })}
                  on:mouseleave={hideTooltip}
                >
                  <Info class="w-4 h-4 text-slate-500" />
                </button>
              </div>
              
              <div class="flex items-center gap-6">
                <!-- Radial Score Gauge -->
                <div class="relative w-28 h-28" role="img" aria-label="Fleet Health Score Gauge">
                  <svg class="w-full h-full -rotate-90" viewBox="0 0 100 100">
                    <!-- Background circle -->
                    <circle 
                      cx="50" cy="50" r="40" 
                      fill="none" 
                      stroke="rgba(255,255,255,0.1)" 
                      stroke-width="8"
                    />
                    <!-- Progress circle -->
                    <circle 
                      cx="50" cy="50" r="40" 
                      fill="none" 
                      stroke="url(#scoreGradient)" 
                      stroke-width="8"
                      stroke-linecap="round"
                      stroke-dasharray="251.2"
                      stroke-dashoffset={251.2 - (251.2 * avgHealthScore / 100)}
                      class="score-ring"
                    />
                    <defs>
                      <linearGradient id="scoreGradient" x1="0%" y1="0%" x2="100%" y2="0%">
                        <stop offset="0%" stop-color={avgHealthScore >= 80 ? '#10b981' : avgHealthScore >= 50 ? '#f59e0b' : '#f43f5e'} />
                        <stop offset="100%" stop-color={avgHealthScore >= 80 ? '#06b6d4' : avgHealthScore >= 50 ? '#f97316' : '#e11d48'} />
                      </linearGradient>
                    </defs>
                  </svg>
                  <div class="absolute inset-0 flex flex-col items-center justify-center">
                    <span class="text-3xl font-bold {getScoreColor(avgHealthScore)}">{avgHealthScore.toFixed(0)}</span>
                    <span class="text-xs text-slate-500 font-medium">/ 100</span>
                  </div>
                </div>
                
                <div class="flex-1 space-y-2">
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">Devices</span>
                    <span class="font-semibold text-white">{devices.length}</span>
                  </div>
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">Issues</span>
                    <span class="font-semibold text-rose-400">
                      {devices.reduce((sum, d) => sum + (d.issues?.length || 0), 0)}
                    </span>
                  </div>
                </div>
              </div>
            </div>
          </div>
          
          <!-- Status Distribution -->
          <div class="xl:col-span-3 glass-card p-6">
            <div class="flex items-center justify-between mb-4">
              <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider">Device Status Distribution</h3>
              <div class="flex items-center gap-4 text-xs">
                <div class="flex items-center gap-1.5">
                  <div class="w-2.5 h-2.5 rounded-full bg-emerald-500"></div>
                  <span class="text-slate-400">Healthy</span>
                </div>
                <div class="flex items-center gap-1.5">
                  <div class="w-2.5 h-2.5 rounded-full bg-amber-500"></div>
                  <span class="text-slate-400">Warning</span>
                </div>
                <div class="flex items-center gap-1.5">
                  <div class="w-2.5 h-2.5 rounded-full bg-rose-500"></div>
                  <span class="text-slate-400">Critical</span>
                </div>
              </div>
            </div>
            
            <div class="grid grid-cols-3 gap-4">
              <!-- Healthy -->
              <div 
                class="metric-card p-4 rounded-xl bg-emerald-500/10 border border-emerald-500/20 cursor-pointer"
                on:click={() => { statusFilter = statusFilter === 'healthy' ? 'all' : 'healthy'; }}
                on:keypress={() => {}}
                role="button"
                tabindex="0"
              >
                <div class="flex items-center justify-between mb-3">
                  <CheckCircle class="w-5 h-5 text-emerald-400" />
                  <span class="text-xs font-medium text-emerald-400/60 uppercase">
                    {((healthyCount / Math.max(devices.length, 1)) * 100).toFixed(0)}%
                  </span>
                </div>
                <div class="text-4xl font-bold text-emerald-400 mb-1">{healthyCount}</div>
                <div class="text-sm text-slate-400">Healthy Devices</div>
                <div class="mt-3 h-1.5 bg-emerald-500/20 rounded-full overflow-hidden">
                  <div 
                    class="h-full bg-gradient-to-r from-emerald-500 to-emerald-400 rounded-full transition-all duration-1000"
                    style="width: {fleetHealthDistribution.healthy}%"
                  ></div>
                </div>
              </div>
              
              <!-- Warning -->
              <div 
                class="metric-card p-4 rounded-xl bg-amber-500/10 border border-amber-500/20 cursor-pointer"
                on:click={() => { statusFilter = statusFilter === 'warning' ? 'all' : 'warning'; }}
                on:keypress={() => {}}
                role="button"
                tabindex="0"
              >
                <div class="flex items-center justify-between mb-3">
                  <AlertTriangle class="w-5 h-5 text-amber-400" />
                  <span class="text-xs font-medium text-amber-400/60 uppercase">
                    {((warningCount / Math.max(devices.length, 1)) * 100).toFixed(0)}%
                  </span>
                </div>
                <div class="text-4xl font-bold text-amber-400 mb-1">{warningCount}</div>
                <div class="text-sm text-slate-400">Warning Status</div>
                <div class="mt-3 h-1.5 bg-amber-500/20 rounded-full overflow-hidden">
                  <div 
                    class="h-full bg-gradient-to-r from-amber-500 to-amber-400 rounded-full transition-all duration-1000"
                    style="width: {fleetHealthDistribution.warning}%"
                  ></div>
                </div>
              </div>
              
              <!-- Critical -->
              <div 
                class="metric-card p-4 rounded-xl bg-rose-500/10 border border-rose-500/20 cursor-pointer"
                on:click={() => { statusFilter = statusFilter === 'critical' ? 'all' : 'critical'; }}
                on:keypress={() => {}}
                role="button"
                tabindex="0"
              >
                <div class="flex items-center justify-between mb-3">
                  <AlertCircle class="w-5 h-5 text-rose-400" />
                  <span class="text-xs font-medium text-rose-400/60 uppercase">
                    {((criticalCount / Math.max(devices.length, 1)) * 100).toFixed(0)}%
                  </span>
                </div>
                <div class="text-4xl font-bold text-rose-400 mb-1">{criticalCount}</div>
                <div class="text-sm text-slate-400">Critical Status</div>
                <div class="mt-3 h-1.5 bg-rose-500/20 rounded-full overflow-hidden">
                  <div 
                    class="h-full bg-gradient-to-r from-rose-500 to-rose-400 rounded-full transition-all duration-1000"
                    style="width: {fleetHealthDistribution.critical}%"
                  ></div>
                </div>
              </div>
            </div>
          </div>
        </section>

        <!-- Fleet Insights -->
        {#if showFleetInsights}
          <section class="glass-card p-6" in:fly={{ y: 20, duration: 500, delay: 300 }}>
            <div class="flex items-center justify-between mb-6">
              <div class="flex items-center gap-3">
                <BarChart3 class="w-5 h-5 text-cyan-400" />
                <h3 class="text-lg font-semibold">Fleet Insights</h3>
              </div>
              <button 
                class="p-1.5 rounded-lg hover:bg-slate-700/50 transition-colors"
                on:click={() => showFleetInsights = false}
              >
                <ChevronUp class="w-5 h-5 text-slate-400" />
              </button>
            </div>
            
            <div class="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-8 gap-4">
              <!-- Average CPU -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-cyan-500/30 transition-colors"
                role="region"
                aria-label="Average CPU Usage metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Average CPU Usage',
                  description: 'Mean CPU utilization across all managed devices. High values may indicate processing bottlenecks.',
                  metrics: [
                    { label: 'Healthy', value: '< 56%' },
                    { label: 'Warning', value: '56-80%' },
                    { label: 'Critical', value: '> 80%' }
                  ]
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <Cpu class="w-4 h-4 text-cyan-400" />
                  <span class="text-xs text-slate-400">Avg CPU</span>
                </div>
                <div class="text-2xl font-bold {getResourceColor(avgCpu)}">{avgCpu.toFixed(1)}%</div>
                <div class="mt-2 h-1 bg-slate-700 rounded-full overflow-hidden">
                  <div class="h-full {getResourceBarColor(avgCpu)} rounded-full" style="width: {Math.min(100, avgCpu)}%"></div>
                </div>
              </div>
              
              <!-- Average Memory -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-purple-500/30 transition-colors"
                role="region"
                aria-label="Average Memory Usage metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Average Memory Usage',
                  description: 'Mean memory utilization across all managed devices. High memory usage can impact session handling.',
                  metrics: [
                    { label: 'Healthy', value: '< 56%' },
                    { label: 'Warning', value: '56-80%' },
                    { label: 'Critical', value: '> 80%' }
                  ]
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <HardDrive class="w-4 h-4 text-purple-400" />
                  <span class="text-xs text-slate-400">Avg Memory</span>
                </div>
                <div class="text-2xl font-bold {getResourceColor(avgMemory)}">{avgMemory.toFixed(1)}%</div>
                <div class="mt-2 h-1 bg-slate-700 rounded-full overflow-hidden">
                  <div class="h-full {getResourceBarColor(avgMemory)} rounded-full" style="width: {Math.min(100, avgMemory)}%"></div>
                </div>
              </div>
              
              <!-- Total Sessions -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-emerald-500/30 transition-colors"
                role="region"
                aria-label="Total Active Sessions metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Total Active Sessions',
                  description: 'Combined session count across all firewalls. Capacity exhaustion can cause connection drops.',
                  metrics: [
                    { label: 'Current', value: totalSessions.toLocaleString() },
                    { label: 'Max Capacity', value: maxSessions.toLocaleString() },
                    { label: 'Utilization', value: `${((totalSessions / Math.max(maxSessions, 1)) * 100).toFixed(1)}%` }
                  ]
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <Activity class="w-4 h-4 text-emerald-400" />
                  <span class="text-xs text-slate-400">Sessions</span>
                </div>
                <div class="text-2xl font-bold text-emerald-400">{totalSessions.toLocaleString()}</div>
                <div class="text-xs text-slate-500 mt-1">of {maxSessions.toLocaleString()}</div>
              </div>
              
              <!-- Packet Rate -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-yellow-500/30 transition-colors"
                role="region"
                aria-label="Total Packet Rate metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Total Packet Rate',
                  description: 'Combined packets-per-second across all firewalls. High packet rates indicate active traffic processing.',
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <Zap class="w-4 h-4 text-yellow-400" />
                  <span class="text-xs text-slate-400">Packet Rate</span>
                </div>
                <div class="text-2xl font-bold text-yellow-400">{totalPacketRate.toLocaleString()}</div>
                <div class="text-xs text-slate-500 mt-1">pps total</div>
              </div>
              
              <!-- Content Age -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-blue-500/30 transition-colors"
                role="region"
                aria-label="Average Content Age metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Average Content Age',
                  description: 'Mean age of security content packages (App-ID, Threat, URL). Stale content reduces protection.',
                  metrics: [
                    { label: 'Fresh', value: '< 7 days' },
                    { label: 'Aging', value: '7-14 days' },
                    { label: 'Stale', value: '> 14 days' }
                  ]
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <Package class="w-4 h-4 text-blue-400" />
                  <span class="text-xs text-slate-400">Content Age</span>
                </div>
                <div class="text-2xl font-bold {avgContentAge > 14 ? 'text-amber-400' : 'text-blue-400'}">{avgContentAge}</div>
                <div class="text-xs text-slate-500 mt-1">days avg</div>
              </div>
              
              <!-- Active Jobs -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-orange-500/30 transition-colors"
                role="region"
                aria-label="Active Jobs metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Active Jobs',
                  description: 'Total running jobs across all devices. High job counts may indicate pending operations.',
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <Settings class="w-4 h-4 text-orange-400 {totalActiveJobs > 0 ? 'animate-spin' : ''}" style="animation-duration: 3s;" />
                  <span class="text-xs text-slate-400">Active Jobs</span>
                </div>
                <div class="text-2xl font-bold text-orange-400">{totalActiveJobs}</div>
                <div class="text-xs text-slate-500 mt-1">running</div>
              </div>
              
              <!-- Failed Jobs -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-rose-500/30 transition-colors"
                role="region"
                aria-label="Failed Jobs metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'Failed Jobs (24h)',
                  description: 'Jobs that failed in the last 24 hours. Failed jobs may indicate configuration or communication issues.',
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <XCircle class="w-4 h-4 text-rose-400" />
                  <span class="text-xs text-slate-400">Failed Jobs</span>
                </div>
                <div class="text-2xl font-bold {totalFailedJobs > 0 ? 'text-rose-400' : 'text-slate-400'}">{totalFailedJobs}</div>
                <div class="text-xs text-slate-500 mt-1">in 24h</div>
              </div>
              
              <!-- HA Configured -->
              <div 
                class="metric-card p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 hover:border-indigo-500/30 transition-colors"
                role="region"
                aria-label="HA Configured metric"
                on:mouseenter={(e) => showTooltip(e, {
                  title: 'HA Configured',
                  description: 'Devices with High Availability configured. HA provides redundancy and failover capability.',
                })}
                on:mouseleave={hideTooltip}
              >
                <div class="flex items-center gap-2 mb-2">
                  <GitBranch class="w-4 h-4 text-indigo-400" />
                  <span class="text-xs text-slate-400">HA Pairs</span>
                </div>
                <div class="text-2xl font-bold text-indigo-400">{haPairsCount}</div>
                <div class="text-xs text-slate-500 mt-1">configured</div>
              </div>
            </div>
          </section>
        {:else}
          <button 
            class="w-full py-3 rounded-lg bg-slate-800/30 border border-slate-700/30 text-slate-500 hover:text-slate-400 hover:border-slate-600/50 transition-colors flex items-center justify-center gap-2"
            on:click={() => showFleetInsights = true}
          >
            <ChevronDown class="w-4 h-4" />
            <span class="text-sm">Show Fleet Insights</span>
          </button>
        {/if}

        <!-- Search & Filter Bar -->
        <section class="glass-card p-4" in:fly={{ y: 20, duration: 500, delay: 400 }}>
          <div class="flex flex-col md:flex-row gap-4">
            <!-- Search -->
            <div class="relative flex-1">
              <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500" />
              <input 
                type="text"
                placeholder="Search by hostname, serial, model, or IP..."
                bind:value={searchQuery}
                class="w-full pl-10 pr-4 py-2.5 bg-slate-800/50 border border-slate-700/50 rounded-lg text-sm placeholder:text-slate-500 focus:outline-none focus:border-cyan-500/50 focus:ring-1 focus:ring-cyan-500/20 transition-colors"
              />
            </div>
            
            <!-- Status Filter -->
            <div class="flex items-center gap-2">
              <Filter class="w-4 h-4 text-slate-500" />
              <div class="flex rounded-lg overflow-hidden border border-slate-700/50">
                {#each ['all', 'healthy', 'warning', 'critical'] as status}
                  <button 
                    class="px-3 py-2 text-sm transition-colors {statusFilter === status ? 'bg-cyan-600 text-white' : 'bg-slate-800/50 text-slate-400 hover:text-white'}"
                    on:click={() => setStatusFilter(status)}
                  >
                    {status.charAt(0).toUpperCase() + status.slice(1)}
                  </button>
                {/each}
              </div>
            </div>
            
            <!-- Sort -->
            <div class="flex items-center gap-2">
              <select 
                bind:value={sortBy}
                class="px-3 py-2.5 bg-slate-800/50 border border-slate-700/50 rounded-lg text-sm focus:outline-none focus:border-cyan-500/50 transition-colors"
              >
                <option value="health">Sort by Health</option>
                <option value="hostname">Sort by Hostname</option>
                <option value="cpu">Sort by CPU</option>
                <option value="memory">Sort by Memory</option>
                <option value="sessions">Sort by Sessions</option>
              </select>
              <button 
                class="p-2.5 bg-slate-800/50 border border-slate-700/50 rounded-lg hover:border-slate-600/50 transition-colors"
                on:click={() => sortDirection = sortDirection === 'asc' ? 'desc' : 'asc'}
              >
                {#if sortDirection === 'asc'}
                  <SortAsc class="w-4 h-4 text-slate-400" />
                {:else}
                  <SortDesc class="w-4 h-4 text-slate-400" />
                {/if}
              </button>
            </div>
            
            <!-- View Mode -->
            <div class="flex rounded-lg overflow-hidden border border-slate-700/50">
              <button 
                class="p-2.5 transition-colors {viewMode === 'grid' ? 'bg-cyan-600 text-white' : 'bg-slate-800/50 text-slate-400 hover:text-white'}"
                on:click={() => viewMode = 'grid'}
              >
                <Layers class="w-4 h-4" />
              </button>
              <button 
                class="p-2.5 transition-colors {viewMode === 'list' ? 'bg-cyan-600 text-white' : 'bg-slate-800/50 text-slate-400 hover:text-white'}"
                on:click={() => viewMode = 'list'}
              >
                <BarChart3 class="w-4 h-4" />
              </button>
            </div>
          </div>
          
          {#if searchQuery || statusFilter !== 'all'}
            <div class="mt-3 flex items-center gap-2 text-sm">
              <span class="text-slate-500">Showing {filteredDevices.length} of {devices.length} devices</span>
              {#if searchQuery || statusFilter !== 'all'}
                <button 
                  class="text-cyan-400 hover:text-cyan-300 transition-colors"
                  on:click={() => { searchQuery = ''; statusFilter = 'all'; }}
                >
                  Clear filters
                </button>
              {/if}
            </div>
          {/if}
        </section>

        <!-- Device Grid -->
        <section 
          class="grid gap-4 {viewMode === 'grid' ? 'grid-cols-1 md:grid-cols-2 xl:grid-cols-3' : 'grid-cols-1'}"
          in:fly={{ y: 20, duration: 500, delay: 500 }}
        >
          {#each filteredDevices as device, index (device.serial)}
            {@const breakdown = calculateHealthScoreBreakdown(device)}
            {@const totalScore = getTotalScore(breakdown)}
            <div 
              class="device-card glass-card overflow-hidden cursor-pointer"
              on:click={() => loadDeviceDetail(device.serial || '')}
              on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); loadDeviceDetail(device.serial || ''); } }}
              role="button"
              tabindex="0"
              aria-label="View device details for {device.hostname || device.serial}"
              in:fly={{ y: 20, duration: 300, delay: Math.min(index * 50, 500) }}
            >
              <!-- Header -->
              <div class="p-4 border-b border-slate-700/50">
                <div class="flex items-start justify-between gap-3">
                  <div class="flex-1 min-w-0">
                    <div class="flex items-center gap-2">
                      <h3 class="text-lg font-semibold text-white truncate">
                        {device.hostname || 'Unknown'}
                      </h3>
                    </div>
                    <div class="flex items-center gap-2 mt-1">
                      <span class="text-xs font-mono text-slate-500">{device.serial}</span>
                      {#if device.model && device.model !== 'N/A'}
                        <span class="text-xs text-slate-600">•</span>
                        <span class="text-xs text-slate-500">{device.model}</span>
                      {/if}
                    </div>
                  </div>
                  
                  <div class="flex-shrink-0">
                    <span class="inline-flex items-center px-2.5 py-1 rounded-full text-xs font-semibold border {getHealthBgColor(device.health?.status || 'unknown')} {getHealthColor(device.health?.status || 'unknown')}">
                      {device.health?.status?.toUpperCase() || 'UNKNOWN'}
                    </span>
                  </div>
                </div>
              </div>
              
              <!-- Health Score Section -->
              <div class="p-4 bg-slate-800/30">
                <div class="flex items-center justify-between mb-3">
                  <div class="flex items-center gap-2">
                    <Gauge class="w-4 h-4 text-slate-400" />
                    <span class="text-sm font-medium text-slate-400">Health Score</span>
                  </div>
                  <button 
                    class="text-xs text-cyan-400 hover:text-cyan-300 transition-colors flex items-center gap-1"
                    on:click|stopPropagation={() => {
                      expandedScoreDevice = expandedScoreDevice === device.serial ? null : (device.serial || null);
                    }}
                  >
                    {expandedScoreDevice === device.serial ? 'Hide' : 'Details'}
                    {#if expandedScoreDevice === device.serial}
                      <ChevronUp class="w-3 h-3" />
                    {:else}
                      <ChevronDown class="w-3 h-3" />
                    {/if}
                  </button>
                </div>
                
                <!-- Score Bar -->
                <div class="flex items-center gap-3">
                  <div class="flex-1">
                    <div class="h-3 bg-slate-700/50 rounded-full overflow-hidden">
                      <div 
                        class="h-full rounded-full bg-gradient-to-r {getScoreGradient(device.health?.score || 0)} transition-all duration-1000"
                        style="width: {device.health?.score || 0}%"
                      ></div>
                    </div>
                  </div>
                  <span class="text-2xl font-bold {getScoreColor(device.health?.score || 0)} tabular-nums w-16 text-right">
                    {(device.health?.score || 0).toFixed(0)}
                  </span>
                </div>
                
                <!-- Expanded Score Breakdown -->
                {#if expandedScoreDevice === device.serial}
                  <div class="mt-4 space-y-3" transition:slide={{ duration: 300 }}>
                    {#each breakdown as item}
                      <div 
                        class="group"
                        role="group"
                        aria-label="Health score breakdown item"
                        on:mouseenter={(e) => showTooltip(e, {
                          title: getHealthScoreLabel(item.category) || item.label,
                          description: getHealthScoreDescription(item.category) || item.details
                        })}
                        on:mouseleave={hideTooltip}
                      >
                        <div class="flex items-center justify-between text-xs mb-1">
                          <div class="flex items-center gap-2">
                            <svelte:component this={item.icon} class="w-3.5 h-3.5 {getStatusColorClass(item.status)}" />
                            <span class="text-slate-400">{item.label}</span>
                          </div>
                          <span class="{getStatusColorClass(item.status)} font-medium">
                            {item.earnedPoints}/{item.maxPoints}
                          </span>
                        </div>
                        <div class="h-1.5 bg-slate-700/50 rounded-full overflow-hidden">
                          <div 
                            class="h-full rounded-full score-breakdown-bar {getStatusBgClass(item.status)}"
                            style="width: {(item.earnedPoints / item.maxPoints) * 100}%"
                          ></div>
                        </div>
                        <p class="text-[10px] text-slate-500 mt-1 line-clamp-1">{item.details}</p>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
              
              <!-- Quick Metrics -->
              <div class="p-4 grid grid-cols-4 gap-2 border-t border-slate-700/50">
                <div class="text-center">
                  <div class="text-lg font-semibold {getResourceColor(device.resources?.cpu_usage || 0)}">{(device.resources?.cpu_usage || 0).toFixed(0)}%</div>
                  <div class="text-[10px] text-slate-500 uppercase">CPU</div>
                </div>
                <div class="text-center">
                  <div class="text-lg font-semibold {getResourceColor(device.resources?.memory_usage || 0)}">{(device.resources?.memory_usage || 0).toFixed(0)}%</div>
                  <div class="text-[10px] text-slate-500 uppercase">Memory</div>
                </div>
                <div class="text-center">
                  <div class="text-lg font-semibold text-white">{(device.resources?.session_count || 0).toLocaleString()}</div>
                  <div class="text-[10px] text-slate-500 uppercase">Sessions</div>
                </div>
                <div class="text-center">
                  <div class="text-lg font-semibold {(device.issues?.length || 0) > 0 ? 'text-amber-400' : 'text-slate-400'}">{device.issues?.length || 0}</div>
                  <div class="text-[10px] text-slate-500 uppercase">Issues</div>
                </div>
              </div>
              
              <!-- Issues Preview -->
              {#if device.issues && device.issues.length > 0}
                <div class="px-4 pb-4 pt-2">
                  <div class="space-y-1.5">
                    {#each device.issues.slice(0, 2) as issue}
                      <div class="flex items-start gap-2 text-xs">
                        <AlertCircle class="w-3.5 h-3.5 flex-shrink-0 mt-0.5 {issue.severity === 'critical' ? 'text-rose-400' : issue.severity === 'warning' ? 'text-amber-400' : 'text-slate-400'}" />
                        <span class="text-slate-400 line-clamp-1">{issue.message}</span>
                      </div>
                    {/each}
                    {#if device.issues.length > 2}
                      <span class="text-xs text-slate-500">+{device.issues.length - 2} more issues</span>
                    {/if}
                  </div>
                </div>
              {/if}
              
              <!-- Footer -->
              <div class="px-4 py-2 bg-slate-800/50 border-t border-slate-700/50 flex items-center justify-between">
                <div class="flex items-center gap-1.5 text-xs text-slate-500">
                  <Clock class="w-3 h-3" />
                  <span>
                    {#if device.last_updated}
                      {new Date(device.last_updated).toLocaleTimeString()}
                    {:else}
                      --
                    {/if}
                  </span>
                </div>
                <div class="flex items-center gap-1 text-xs text-cyan-400">
                  <span>View Details</span>
                  <ExternalLink class="w-3 h-3" />
                </div>
              </div>
            </div>
          {/each}
        </section>

        <!-- Last Refresh Footer -->
        {#if lastRefresh}
          <footer class="text-center py-4" in:fade={{ duration: 300, delay: 600 }}>
            <p class="text-sm text-slate-500">
              Last refreshed: {lastRefresh.toLocaleString()}
              {#if autoRefresh}
                <span class="inline-flex items-center gap-1 ml-2 text-cyan-400/60">
                  <div class="w-1.5 h-1.5 bg-cyan-400 rounded-full animate-pulse"></div>
                  Auto-refresh enabled
                </span>
              {/if}
            </p>
          </footer>
        {/if}
      </div>
    {/if}
  </div>
</div>

<!-- Tooltip -->
{#if tooltip.visible}
  <div 
    class="tooltip-container"
    style="left: {tooltip.x}px; top: {tooltip.y}px; transform: translate(-50%, -100%);"
    transition:fade={{ duration: 150 }}
  >
    <div class="bg-slate-800 border border-slate-700 rounded-lg shadow-xl p-3 max-w-xs">
      <h4 class="font-semibold text-white text-sm mb-1">{tooltip.content.title}</h4>
      <p class="text-xs text-slate-400 leading-relaxed">{tooltip.content.description}</p>
      {#if tooltip.content.metrics}
        <div class="mt-2 pt-2 border-t border-slate-700 space-y-1">
          {#each tooltip.content.metrics as metric}
            <div class="flex items-center justify-between text-xs">
              <span class="text-slate-500">{metric.label}</span>
              <span class="text-slate-300 font-medium">{metric.value}</span>
            </div>
          {/each}
        </div>
      {/if}
    </div>
    <div class="absolute left-1/2 -translate-x-1/2 top-full w-2 h-2 bg-slate-800 border-r border-b border-slate-700 rotate-45 -mt-1"></div>
  </div>
{/if}

<!-- Device Detail Modal -->
{#if showDeviceDetail && selectedDevice}
  <div 
    class="fixed inset-0 bg-black/70 backdrop-blur-sm z-50 flex items-center justify-center p-4"
    on:click|self={() => { showDeviceDetail = false; selectedDevice = null; }}
      on:keydown={(e) => e.key === 'Escape' && (showDeviceDetail = false, selectedDevice = null)}
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    transition:fade={{ duration: 200 }}
  >
    <div 
      class="bg-slate-900 border border-slate-700 rounded-2xl shadow-2xl max-w-5xl w-full max-h-[90vh] overflow-hidden flex flex-col"
      transition:fly={{ y: 50, duration: 300 }}
    >
      <!-- Modal Header -->
      <div class="p-6 border-b border-slate-700 bg-slate-800/50">
        <div class="flex items-start justify-between">
          <div class="flex items-center gap-4">
            <div class="w-12 h-12 rounded-xl bg-gradient-to-br {getScoreGradient(selectedDevice.health?.score || 0)} flex items-center justify-center">
              <Server class="w-6 h-6 text-white" />
            </div>
            <div>
              <h2 class="text-2xl font-bold text-white">{selectedDevice.hostname || 'Unknown Device'}</h2>
              <div class="flex items-center gap-3 mt-1">
                <span class="text-sm font-mono text-slate-400">{selectedDevice.serial}</span>
                <span class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold border {getHealthBgColor(selectedDevice.health?.status || 'unknown')} {getHealthColor(selectedDevice.health?.status || 'unknown')}">
                  {selectedDevice.health?.status?.toUpperCase() || 'UNKNOWN'}
                </span>
              </div>
            </div>
          </div>
          <button
            on:click={() => { showDeviceDetail = false; selectedDevice = null; }}
            class="p-2 rounded-lg hover:bg-slate-700 transition-colors"
          >
            <X class="w-5 h-5 text-slate-400" />
          </button>
        </div>
      </div>
      
      <!-- Modal Content -->
      <div class="flex-1 overflow-y-auto custom-scrollbar p-6 space-y-6">
        <!-- Health Score Breakdown -->
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
          <!-- Score Gauge -->
          <div class="glass-card p-6">
            <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">Health Score</h3>
            <div class="flex flex-col items-center">
              <div class="relative w-40 h-40">
                <svg class="w-full h-full -rotate-90" viewBox="0 0 100 100">
                  <circle cx="50" cy="50" r="42" fill="none" stroke="rgba(255,255,255,0.1)" stroke-width="6" />
                  <circle 
                    cx="50" cy="50" r="42" 
                    fill="none" 
                    stroke="url(#detailScoreGradient)" 
                    stroke-width="6"
                    stroke-linecap="round"
                    stroke-dasharray="263.89"
                    stroke-dashoffset={263.89 - (263.89 * (selectedDevice.health?.score || 0) / 100)}
                    class="score-ring"
                  />
                  <defs>
                    <linearGradient id="detailScoreGradient" x1="0%" y1="0%" x2="100%" y2="0%">
                      <stop offset="0%" stop-color={selectedDevice.health?.score && selectedDevice.health.score >= 80 ? '#10b981' : selectedDevice.health?.score && selectedDevice.health.score >= 50 ? '#f59e0b' : '#f43f5e'} />
                      <stop offset="100%" stop-color={selectedDevice.health?.score && selectedDevice.health.score >= 80 ? '#06b6d4' : selectedDevice.health?.score && selectedDevice.health.score >= 50 ? '#f97316' : '#e11d48'} />
                    </linearGradient>
                  </defs>
                </svg>
                <div class="absolute inset-0 flex flex-col items-center justify-center">
                  <span class="text-5xl font-bold {getScoreColor(selectedDevice.health?.score || 0)}">{(selectedDevice.health?.score || 0).toFixed(0)}</span>
                  <span class="text-sm text-slate-500">/ 100</span>
                </div>
              </div>
            </div>
          </div>
          
          <!-- Score Categories -->
          <div class="lg:col-span-2 glass-card p-6">
            <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">Score Breakdown</h3>
            <div class="grid grid-cols-2 gap-4">
              {#each detailBreakdown as item}
                <div class="p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                  <div class="flex items-center justify-between mb-2">
                    <div class="flex items-center gap-2">
                      <svelte:component this={item.icon} class="w-4 h-4 {getStatusColorClass(item.status)}" />
                      <span class="text-sm font-medium text-slate-300">{item.label}</span>
                    </div>
                    <span class="text-lg font-bold {getStatusColorClass(item.status)}">{item.earnedPoints}/{item.maxPoints}</span>
                  </div>
                  <div class="h-2 bg-slate-700/50 rounded-full overflow-hidden mb-2">
                    <div 
                      class="h-full rounded-full {getStatusBgClass(item.status)}"
                      style="width: {(item.earnedPoints / item.maxPoints) * 100}%"
                    ></div>
                  </div>
                  <p class="text-xs text-slate-500">{item.details}</p>
                </div>
              {/each}
            </div>
          </div>
        </div>
        
        <!-- Resource Metrics -->
        {#if selectedDevice.resources}
          <div class="glass-card p-6">
            <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">Resource Metrics</h3>
            <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
              {#each [
                { label: 'CPU Usage', value: selectedDevice.resources.cpu_usage, icon: Cpu },
                { label: 'Memory Usage', value: selectedDevice.resources.memory_usage, icon: HardDrive },
                { label: 'Disk Usage', value: selectedDevice.resources.disk_usage, icon: Database },
              ] as metric}
                <div class="p-4 rounded-xl bg-slate-800/50 border border-slate-700/50">
                  <div class="flex items-center gap-2 mb-3">
                    <svelte:component this={metric.icon} class="w-4 h-4 {getResourceColor(metric.value || 0)}" />
                    <span class="text-sm text-slate-400">{metric.label}</span>
                  </div>
                  <div class="text-3xl font-bold {getResourceColor(metric.value || 0)} mb-2">{(metric.value || 0).toFixed(1)}%</div>
                  <div class="h-2 bg-slate-700/50 rounded-full overflow-hidden">
                    <div class="h-full rounded-full {getResourceBarColor(metric.value || 0)}" style="width: {metric.value || 0}%"></div>
                  </div>
                </div>
              {/each}
              
              <div class="p-4 rounded-xl bg-slate-800/50 border border-slate-700/50">
                <div class="flex items-center gap-2 mb-3">
                  <Activity class="w-4 h-4 text-cyan-400" />
                  <span class="text-sm text-slate-400">Sessions</span>
                </div>
                <div class="text-3xl font-bold text-cyan-400 mb-1">{(selectedDevice.resources.session_count || 0).toLocaleString()}</div>
                <div class="text-xs text-slate-500 mb-2">of {(selectedDevice.resources.session_max || 0).toLocaleString()} max</div>
                <div class="h-2 bg-slate-700/50 rounded-full overflow-hidden">
                  <div 
                    class="h-full rounded-full bg-gradient-to-r from-cyan-500 to-cyan-400" 
                    style="width: {selectedDevice.resources.session_max > 0 ? (selectedDevice.resources.session_count / selectedDevice.resources.session_max * 100) : 0}%"
                  ></div>
                </div>
              </div>
            </div>
          </div>
        {/if}
        
        <!-- Device Info & Content Versions -->
        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
          <!-- Device Info -->
          <div class="glass-card p-6">
            <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">Device Information</h3>
            <div class="space-y-3">
              {#each [
                { label: 'Model', value: selectedDevice.model },
                { label: 'PAN-OS Version', value: selectedDevice.sw_version },
                { label: 'IP Address', value: selectedDevice.ip_address },
                { label: 'Uptime', value: selectedDevice.uptime },
              ] as info}
                {#if info.value && info.value !== 'N/A'}
                  <div class="flex items-center justify-between py-2 border-b border-slate-700/50">
                    <span class="text-sm text-slate-400">{info.label}</span>
                    <span class="text-sm font-medium text-white font-mono">{info.value}</span>
                  </div>
                {/if}
              {/each}
            </div>
          </div>
          
          <!-- Content Versions -->
          {#if selectedDevice.content}
            <div class="glass-card p-6">
              <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">Content Versions</h3>
              <div class="grid grid-cols-2 gap-3">
                {#each [
                  { label: 'App-ID', value: selectedDevice.content.app_version },
                  { label: 'Threat', value: selectedDevice.content.threat_version },
                  { label: 'URL Filtering', value: selectedDevice.content.url_filtering_version },
                  { label: 'GP Client', value: selectedDevice.content.gp_client_version },
                ] as content}
                  {#if content.value}
                    <div class="p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                      <div class="text-xs text-slate-500 mb-1">{content.label}</div>
                      <div class="text-sm font-mono text-white">{content.value}</div>
                    </div>
                  {/if}
                {/each}
                {#if selectedDevice.content.content_age_days !== null && selectedDevice.content.content_age_days !== undefined}
                  <div class="col-span-2 p-3 rounded-lg {selectedDevice.content.content_age_days > 14 ? 'bg-amber-500/10 border-amber-500/30' : 'bg-slate-800/50 border-slate-700/50'} border">
                    <div class="text-xs text-slate-500 mb-1">Content Age</div>
                    <div class="text-sm font-semibold {selectedDevice.content.content_age_days > 14 ? 'text-amber-400' : 'text-white'}">
                      {selectedDevice.content.content_age_days} days
                      {#if selectedDevice.content.content_age_days > 14}
                        <span class="text-xs font-normal ml-2">(Consider updating)</span>
                      {/if}
                    </div>
                  </div>
                {/if}
              </div>
            </div>
          {/if}
        </div>
        
        <!-- HA State -->
        {#if selectedDevice.ha_state}
          <div class="glass-card p-6">
            <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">High Availability</h3>
            <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
              <div class="p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                <div class="text-xs text-slate-500 mb-1">State</div>
                <div class="text-lg font-semibold {selectedDevice.ha_state.state?.toLowerCase() === 'active' ? 'text-emerald-400' : 'text-slate-300'}">
                  {selectedDevice.ha_state.state || 'N/A'}
                </div>
              </div>
              {#if selectedDevice.ha_state.peer_serial}
                <div class="p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                  <div class="text-xs text-slate-500 mb-1">Peer Serial</div>
                  <div class="text-sm font-mono text-white">{selectedDevice.ha_state.peer_serial}</div>
                </div>
              {/if}
              {#if selectedDevice.ha_state.peer_state}
                <div class="p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                  <div class="text-xs text-slate-500 mb-1">Peer State</div>
                  <div class="text-sm font-semibold text-white">{selectedDevice.ha_state.peer_state}</div>
                </div>
              {/if}
              {#if selectedDevice.ha_state.sync_status}
                <div class="p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                  <div class="text-xs text-slate-500 mb-1">Sync Status</div>
                  <div class="text-sm font-semibold {selectedDevice.ha_state.sync_status?.toLowerCase() === 'synchronized' ? 'text-emerald-400' : 'text-amber-400'}">
                    {selectedDevice.ha_state.sync_status}
                  </div>
                </div>
              {/if}
            </div>
          </div>
        {/if}
        
        <!-- Health Issues -->
        {#if selectedDevice.issues && selectedDevice.issues.length > 0}
          <div class="glass-card p-6">
            <h3 class="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">
              Health Issues ({selectedDevice.issues.length})
            </h3>
            <div class="space-y-3">
              {#each selectedDevice.issues as issue}
                <div class="p-4 rounded-lg border {issue.severity === 'critical' ? 'border-rose-500/30 bg-rose-500/10' : issue.severity === 'warning' ? 'border-amber-500/30 bg-amber-500/10' : 'border-slate-700/50 bg-slate-800/50'}">
                  <div class="flex items-start gap-3">
                    <div class="flex-shrink-0 mt-0.5">
                      <AlertCircle class="w-5 h-5 {issue.severity === 'critical' ? 'text-rose-400' : issue.severity === 'warning' ? 'text-amber-400' : 'text-slate-400'}" />
                    </div>
                    <div class="flex-1">
                      <div class="flex items-center gap-2 mb-1">
                        <span class="px-2 py-0.5 rounded text-xs font-semibold uppercase {issue.severity === 'critical' ? 'bg-rose-500/20 text-rose-400' : issue.severity === 'warning' ? 'bg-amber-500/20 text-amber-400' : 'bg-slate-700 text-slate-400'}">
                          {issue.severity}
                        </span>
                        <span class="text-xs text-slate-500">{issue.category}</span>
                      </div>
                      <p class="text-sm text-white">{issue.message}</p>
                      {#if issue.recommendation}
                        <p class="text-xs text-slate-400 mt-2 flex items-start gap-1">
                          <Info class="w-3 h-3 flex-shrink-0 mt-0.5" />
                          {issue.recommendation}
                        </p>
                      {/if}
                    </div>
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
