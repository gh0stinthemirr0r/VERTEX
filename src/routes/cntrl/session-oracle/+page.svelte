<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    Activity,
    AlertCircle,
    AlertTriangle,
    ArrowDownUp,
    ArrowRight,
    BarChart3,
    BookOpen,
    Bookmark,
    CheckCircle,
    ChevronDown,
    ChevronRight,
    Clock,
    Copy,
    Database,
    Download,
    Eye,
    EyeOff,
    FileJson,
    FileSpreadsheet,
    Filter,
    Globe,
    HelpCircle,
    Info,
    Layers,
    Layout,
    LayoutDashboard,
    LineChart,
    List,
    Lock,
    MapPin,
    Maximize2,
    Minimize2,
    Monitor,
    MoreHorizontal,
    Network,
    PanelLeftClose,
    PanelLeftOpen,
    Pause,
    Play,
    Plus,
    RefreshCw,
    RotateCcw,
    Save,
    Search,
    Settings,
    Shield,
    ShieldAlert,
    Skull,
    SlidersHorizontal,
    Sparkles,
    Table,
    Tag,
    Target,
    Timer,
    TrendingDown,
    TrendingUp,
    Unlock,
    User,
    Users,
    Wifi,
    X,
    XCircle,
    Zap,
    ZoomIn,
    ZoomOut
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall, apiClient } from '$lib/api/client';
  import type { 
    SessionOracleResult, 
    SessionAnalysis, 
    PolicyDrift,
    SessionSummary,
    SessionAnalytics,
    SessionSearchRequest,
    SessionInfo,
    SavedFilter,
    RiskDistribution,
    ZoneFlow,
    QueryMode
  } from '$lib/types/session_oracle';
  import { convertToApiRequest } from '$lib/types/session_oracle';
  import { platformStore } from '$lib/stores/platform';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import SessionVisualization from './SessionVisualization.svelte';

  // ============================================================================
  // STATE MANAGEMENT
  // ============================================================================

  // Core data
  let result: SessionOracleResult | null = null;
  let sessions: SessionAnalysis[] = [];
  let selectedSession: SessionAnalysis | null = null;
  let loading = false;
  let error: string | null = null;

  // Search & filters
  let searchQuery = '';
  let deviceGroups: string[] = [];
  let selectedDeviceGroup = '';
  let devices: { serial: string; hostname: string }[] = [];
  let savedFilters: SavedFilter[] = [];
  let activeFilterId: string | null = null;
  
  let filters: SessionSearchRequest = {
    source_ip: undefined,
    destination_ip: undefined,
    source_port: undefined,
    destination_port: undefined,
    protocol: undefined,
    application: undefined,
    source_zone: undefined,
    destination_zone: undefined,
    device: undefined,
    device_group: undefined,
    rule_name: undefined,
    user: undefined,
    threat_only: false,
    decrypted_only: false,
    active_only: false,
    drift_only: false,
    anomaly_only: false,
    min_risk_score: undefined,
    min_bytes: undefined,
    max_bytes: undefined,
    min_duration_seconds: undefined,
    page: 1,
    page_size: 100,
    sort_by: 'StartTime',
    sort_order: 'Desc',
    include_related: false,
    include_analytics: true,
    include_flow_matrix: true
  };

  // Time period selection
  let timePeriod: '5m' | '15m' | '1h' | '6h' | '24h' | '7d' | '30d' | 'all' = '1h';
  
  // Quick filters
  let showDriftOnly = false;
  let showThreatsOnly = false;
  let showHighRiskOnly = false;
  let showNoRuleOnly = false;
  let showActiveOnly = false;
  
  // Helper to calculate time range from period
  function getTimeRange(period: typeof timePeriod): { start_time: string; end_time: string } {
    const end = new Date();
    let start = new Date();
    
    switch (period) {
      case '5m':
        start = new Date(end.getTime() - 5 * 60 * 1000);
        break;
      case '15m':
        start = new Date(end.getTime() - 15 * 60 * 1000);
        break;
      case '1h':
        start = new Date(end.getTime() - 60 * 60 * 1000);
        break;
      case '6h':
        start = new Date(end.getTime() - 6 * 60 * 60 * 1000);
        break;
      case '24h':
        start = new Date(end.getTime() - 24 * 60 * 60 * 1000);
        break;
      case '7d':
        start = new Date(end.getTime() - 7 * 24 * 60 * 60 * 1000);
        break;
      case '30d':
        start = new Date(end.getTime() - 30 * 24 * 60 * 60 * 1000);
        break;
      case 'all':
        start = new Date(0); // All time
        break;
    }
    
    return {
      start_time: start.toISOString(),
      end_time: end.toISOString()
    };
  }

  // Query Mode: 'session' = real-time active sessions, 'log' = historical traffic logs
  let queryMode: QueryMode = 'log';  // Default to logs since that's more useful

  // View state
  let viewMode: 'table' | 'visualization' | 'split' | 'grid' = 'split';
  let showFiltersPanel = true;
  let showAnalyticsPanel = true;
  let detailTab: 'basic' | 'network' | 'security' | 'nat' | 'threat' | 'behavior' | 'related' | 'raw' = 'basic';

  // Helper function to set detail tab
  function setDetailTab(tabId: string) {
    detailTab = tabId as 'basic' | 'network' | 'security' | 'nat' | 'threat' | 'behavior' | 'related' | 'raw';
  }

  let fullscreenDetail = false;

  // Sorting
  let sortBy: 'time' | 'application' | 'rule' | 'drift' | 'risk' | 'bytes' | 'source' | 'destination' = 'time';
  let sortOrder: 'asc' | 'desc' = 'desc';

  // Real-time monitoring
  let autoRefresh = false;
  let refreshInterval = 30;
  let refreshTimer: ReturnType<typeof setInterval> | null = null;
  let lastRefresh: Date | null = null;

  // Column visibility
  let visibleColumns = {
    session_id: true,
    source: true,
    destination: true,
    application: true,
    rule: true,
    status: true,
    bytes: true,
    duration: false,
    user: false,
    zone: false,
    nat: false,
    risk: true,
    actions: true
  };

  // ============================================================================
  // LIFECYCLE
  // ============================================================================

  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    await loadDeviceGroups();
    await loadSavedFilters();
  });

  onDestroy(() => {
    if (refreshTimer) {
      clearInterval(refreshTimer);
    }
  });

  // ============================================================================
  // API FUNCTIONS
  // ============================================================================

  async function loadDeviceGroups() {
    try {
      const { apiClient } = await import('$lib/api/client');
      deviceGroups = await apiClient.get<string[]>('/api/pa/device-groups');
      if (deviceGroups.length > 0 && !selectedDeviceGroup) {
        selectedDeviceGroup = deviceGroups[0];
      }
    } catch (err) {
      console.error('Failed to load device groups:', err);
    }
  }

  async function loadSavedFilters() {
    try {
      savedFilters = await apiClient.get<SavedFilter[]>('/api/pa/session-oracle/filters') || [];
    } catch (err) {
      console.error('Failed to load saved filters:', err);
      savedFilters = [];
    }
  }

  async function searchSessions() {
    if (!$activeConnection) {
      error = 'No active connection. Please connect to Panorama first.';
      return;
    }
    
    loading = true;
    error = null;
    lastRefresh = new Date();
    
    try {
      const timeRange = getTimeRange(timePeriod);
      
      // Build frontend filter state (snake_case for convenience)
      const frontendFilters: SessionSearchRequest = {
        ...filters,
        ...timeRange,
        source_ip: filters.source_ip || undefined,
        destination_ip: filters.destination_ip || undefined,
        application: filters.application || undefined,
        device: filters.device || undefined,
        device_group: selectedDeviceGroup || undefined,
        drift_only: showDriftOnly,
        threat_only: showThreatsOnly,
        active_only: showActiveOnly,
        min_risk_score: showHighRiskOnly ? 70 : undefined,
      };

      // CRITICAL FIX: Convert snake_case to camelCase for Rust backend
      const apiRequest = convertToApiRequest(frontendFilters, queryMode);

      console.log('[SessionOracle] Sending API request:', apiRequest);
      console.log('[SessionOracle] Mode:', queryMode);

      result = await apiClient.post<SessionOracleResult>('/api/pa/session-oracle/search', apiRequest);
      
      sessions = result?.sessions || [];
      
      console.log(`[SessionOracle] Received ${sessions.length} sessions`);
      
      // Apply client-side text search if present
      if (searchQuery) {
        applyClientFilters();
      }
    } catch (err) {
      console.error('[SessionOracle] Search failed:', err);
      error = err instanceof Error ? err.message : 'Failed to search sessions';
      sessions = [];
      result = null;
    } finally {
      loading = false;
    }
  }

  async function saveFilter(name: string, description?: string) {
    try {
      const filter: Partial<SavedFilter> = {
        name,
        description,
        filter: { ...filters },
        is_shared: false,
        tags: []
      };
      await apiClient.post('/api/pa/session-oracle/filters', filter);
      await loadSavedFilters();
    } catch (err) {
      console.error('Failed to save filter:', err);
    }
  }

  async function deleteFilter(id: string) {
    try {
      await apiClient.delete(`/api/pa/session-oracle/filters/${id}`);
      await loadSavedFilters();
      if (activeFilterId === id) {
        activeFilterId = null;
      }
    } catch (err) {
      console.error('Failed to delete filter:', err);
    }
  }

  async function acknowledgeDrift(driftId: string) {
    try {
      await apiClient.post(`/api/pa/session-oracle/drifts/${driftId}/acknowledge`, {});
      if (result) {
        result.policy_drifts = result.policy_drifts.map(d => 
          d.id === driftId ? { ...d, acknowledged: true, acknowledged_at: new Date().toISOString() } : d
        );
      }
    } catch (err) {
      console.error('Failed to acknowledge drift:', err);
    }
  }

  // ============================================================================
  // CLIENT-SIDE FILTERING & SORTING
  // ============================================================================

  function applyClientFilters() {
    if (!result) return;
    
    let filtered = [...result.sessions];
    
    // Quick filters
    if (showDriftOnly) {
      filtered = filtered.filter(s => s.rule_comparison?.drift_detected || s.policy_drift);
    }
    if (showThreatsOnly) {
      filtered = filtered.filter(s => s.threat_assessment && (s.threat_assessment.threat_score ?? 0) > 0);
    }
    if (showHighRiskOnly) {
      filtered = filtered.filter(s => s.risk_score >= 70);
    }
    if (showNoRuleOnly) {
      filtered = filtered.filter(s => !s.session.rule_name);
    }
    if (showActiveOnly) {
      filtered = filtered.filter(s => s.session.state === 'Active');
    }
    
    // Text search
    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      filtered = filtered.filter(s => 
        s.session.source_ip.toLowerCase().includes(query) ||
        s.session.destination_ip.toLowerCase().includes(query) ||
        s.session.application.toLowerCase().includes(query) ||
        s.session.rule_name?.toLowerCase().includes(query) ||
        s.session.protocol.toLowerCase().includes(query) ||
        s.session.source_user?.toLowerCase().includes(query) ||
        s.session.source_zone?.toLowerCase().includes(query) ||
        s.session.destination_zone?.toLowerCase().includes(query)
      );
    }
    
    // Sort
    filtered.sort((a, b) => {
      let comparison = 0;
      switch (sortBy) {
        case 'time':
          const timeA = a.session.start_time ? new Date(a.session.start_time).getTime() : 0;
          const timeB = b.session.start_time ? new Date(b.session.start_time).getTime() : 0;
          comparison = timeA - timeB;
          break;
        case 'application':
          comparison = a.session.application.localeCompare(b.session.application);
          break;
        case 'rule':
          const ruleA = a.session.rule_name || '';
          const ruleB = b.session.rule_name || '';
          comparison = ruleA.localeCompare(ruleB);
          break;
        case 'drift':
          const driftA = (a.rule_comparison?.drift_detected ? 1 : 0) + (a.policy_drift ? 1 : 0);
          const driftB = (b.rule_comparison?.drift_detected ? 1 : 0) + (b.policy_drift ? 1 : 0);
          comparison = driftB - driftA;
          break;
        case 'risk':
          comparison = (b.risk_score || 0) - (a.risk_score || 0);
          break;
        case 'bytes':
          const bytesA = (a.session.bytes_sent || 0) + (a.session.bytes_received || 0);
          const bytesB = (b.session.bytes_sent || 0) + (b.session.bytes_received || 0);
          comparison = bytesA - bytesB;
          break;
        case 'source':
          comparison = a.session.source_ip.localeCompare(b.session.source_ip);
          break;
        case 'destination':
          comparison = a.session.destination_ip.localeCompare(b.session.destination_ip);
          break;
      }
      return sortOrder === 'asc' ? comparison : -comparison;
    });
    
    sessions = filtered;
  }

  // ============================================================================
  // AUTO-REFRESH
  // ============================================================================

  function toggleAutoRefresh() {
    autoRefresh = !autoRefresh;
    if (autoRefresh) {
      refreshTimer = setInterval(() => {
        searchSessions();
      }, refreshInterval * 1000);
    } else if (refreshTimer) {
      clearInterval(refreshTimer);
      refreshTimer = null;
    }
  }

  function updateRefreshInterval(seconds: number) {
    refreshInterval = seconds;
    if (autoRefresh && refreshTimer) {
      clearInterval(refreshTimer);
      refreshTimer = setInterval(() => {
        searchSessions();
      }, refreshInterval * 1000);
    }
  }

  // ============================================================================
  // EXPORT FUNCTIONS
  // ============================================================================

  function exportSessions(format: 'csv' | 'json') {
    if (!result || sessions.length === 0) return;
    
    let data: string;
    let mimeType: string;
    let extension: string;
    
    if (format === 'csv') {
      const headers = [
        'Session ID', 'Source IP', 'Source Port', 'Destination IP', 'Destination Port',
        'Protocol', 'Application', 'Rule', 'User', 'Source Zone', 'Destination Zone',
        'State', 'Risk Score', 'Drift Detected', 'NAT Type', 'Bytes Sent', 'Bytes Received',
        'Start Time', 'Decrypted', 'Threat'
      ].join(',');
      
      const rows = sessions.map(s => [
        s.session.session_id,
        s.session.source_ip,
        s.session.source_port,
        s.session.destination_ip,
        s.session.destination_port,
        s.session.protocol,
        `"${s.session.application}"`,
        `"${s.session.rule_name || 'None'}"`,
        `"${s.session.source_user || 'Unknown'}"`,
        `"${s.session.source_zone || ''}"`,
        `"${s.session.destination_zone || ''}"`,
        s.session.state,
        s.risk_score,
        s.rule_comparison?.drift_detected || s.policy_drift ? 'Yes' : 'No',
        s.nat_details?.nat_type || 'None',
        s.session.bytes_sent || 0,
        s.session.bytes_received || 0,
        s.session.start_time || '',
        s.session.decrypted ? 'Yes' : 'No',
        s.threat_assessment?.threat_level || 'None'
      ].join(','));
      
      data = [headers, ...rows].join('\n');
      mimeType = 'text/csv';
      extension = 'csv';
    } else {
      data = JSON.stringify({ 
        exported_at: new Date().toISOString(),
        total_sessions: sessions.length,
        summary: result.summary,
        sessions: sessions 
      }, null, 2);
      mimeType = 'application/json';
      extension = 'json';
    }
    
    const blob = new Blob([data], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `session-oracle-${new Date().toISOString().split('T')[0]}.${extension}`;
    a.click();
    URL.revokeObjectURL(url);
  }

  // ============================================================================
  // UTILITY FUNCTIONS
  // ============================================================================

  function formatBytes(bytes?: number): string {
    if (bytes === undefined || bytes === null) return '0 B';
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return `${(bytes / Math.pow(k, i)).toFixed(1)} ${sizes[i]}`;
  }

  function formatDuration(seconds?: number): string {
    if (!seconds) return 'N/A';
    if (seconds < 60) return `${seconds}s`;
    if (seconds < 3600) return `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
    const hours = Math.floor(seconds / 3600);
    const mins = Math.floor((seconds % 3600) / 60);
    return `${hours}h ${mins}m`;
  }

  function formatTimestamp(ts?: string): string {
    if (!ts) return 'N/A';
    try {
      return new Date(ts).toLocaleString();
    } catch {
      return ts;
    }
  }

  function formatNumber(num?: number): string {
    if (num === undefined || num === null) return '0';
    return num.toLocaleString();
  }

  function formatRate(rate?: number): string {
    if (!rate) return '0/s';
    return `${rate.toFixed(1)}/s`;
  }

  function getRiskColor(score: number): string {
    if (score >= 80) return 'text-red-500';
    if (score >= 60) return 'text-orange-500';
    if (score >= 40) return 'text-yellow-500';
    if (score >= 20) return 'text-blue-500';
    return 'text-green-500';
  }

  function getRiskBgColor(score: number): string {
    if (score >= 80) return 'bg-red-500/20 border-red-500/30';
    if (score >= 60) return 'bg-orange-500/20 border-orange-500/30';
    if (score >= 40) return 'bg-yellow-500/20 border-yellow-500/30';
    if (score >= 20) return 'bg-blue-500/20 border-blue-500/30';
    return 'bg-green-500/20 border-green-500/30';
  }

  function getRiskLabel(score: number): string {
    if (score >= 80) return 'Critical';
    if (score >= 60) return 'High';
    if (score >= 40) return 'Medium';
    if (score >= 20) return 'Low';
    return 'None';
  }

  function getStateColor(state?: string): string {
    switch (state) {
      case 'Active': return 'text-green-500';
      case 'Opening': return 'text-blue-500';
      case 'Closing': return 'text-yellow-500';
      case 'Closed': return 'text-ghost-muted';
      case 'Discarded': return 'text-red-500';
      default: return 'text-ghost-muted';
    }
  }

  function copyToClipboard(text: string) {
    navigator.clipboard.writeText(text);
  }

  function isSessionSelected(analysis: SessionAnalysis): boolean {
    return selectedSession !== null && selectedSession.session.session_id === analysis.session.session_id;
  }

  function getSessionRowClasses(session: SessionAnalysis): string {
    let classes = 'hover:bg-ghost-surface/50 transition-colors cursor-pointer';
    if (session.risk_score >= 70) {
      classes += ' bg-red-500/5';
    }
    if (session.rule_comparison?.drift_detected) {
      classes += ' bg-orange-500/5';
    }
    if (isSessionSelected(session)) {
      classes += ' bg-indigo-500/10';
    }
    return classes;
  }

  function getSplitViewRowClasses(analysis: SessionAnalysis): string {
    let classes = 'border-b border-ghost-border/50 hover:bg-ghost-surface/30 transition-colors cursor-pointer';
    if (isSessionSelected(analysis)) {
      classes += ' bg-indigo-500/10';
    }
    return classes;
  }

  function resetFilters() {
    filters = {
      source_ip: undefined,
      destination_ip: undefined,
      source_port: undefined,
      destination_port: undefined,
      protocol: undefined,
      application: undefined,
      source_zone: undefined,
      destination_zone: undefined,
      device: undefined,
      device_group: undefined,
      rule_name: undefined,
      user: undefined,
      threat_only: false,
      decrypted_only: false,
      active_only: false,
      drift_only: false,
      anomaly_only: false,
      min_risk_score: undefined,
      page: 1,
      page_size: 100,
      sort_by: 'StartTime',
      sort_order: 'Desc',
      include_related: false,
      include_analytics: true,
      include_flow_matrix: true
    };
    showDriftOnly = false;
    showThreatsOnly = false;
    showHighRiskOnly = false;
    showNoRuleOnly = false;
    showActiveOnly = false;
    searchQuery = '';
    activeFilterId = null;
  }

  function applyFilter(id: string) {
    const filter = savedFilters.find(f => f.id === id);
    if (filter) {
      filters = { ...filter.filter };
      activeFilterId = id;
    }
  }

  // ============================================================================
  // REACTIVE STATEMENTS
  // ============================================================================

  $: if (searchQuery || showDriftOnly || showThreatsOnly || showHighRiskOnly || showNoRuleOnly || showActiveOnly || sortBy || sortOrder) {
    applyClientFilters();
  }
</script>

<svelte:head>
  <title>Session Oracle - PA \ CNTRL</title>
</svelte:head>

<div class="h-full flex flex-col">
  <!-- Header -->
  <div class="flex items-center justify-between px-6 py-4 border-b border-ghost-border">
    <div class="flex items-center space-x-4">
      <div class="flex items-center space-x-3">
        <div class="p-2 rounded-lg bg-gradient-to-br from-purple-500/20 to-blue-500/20">
          <Sparkles class="w-6 h-6 text-purple-400" />
        </div>
        <div>
          <h1 class="text-2xl font-bold text-ghost-text">Session Oracle</h1>
          <p class="text-sm text-ghost-muted">Predictive session analysis & policy intelligence</p>
        </div>
      </div>
    </div>
    
    <div class="flex items-center space-x-3">
      <!-- Auto-refresh controls -->
      <div class="flex items-center space-x-2 px-3 py-1.5 rounded-lg bg-ghost-surface border border-ghost-border">
        <button 
          on:click={toggleAutoRefresh}
          class="p-1 rounded hover:bg-ghost-surface transition-colors"
          class:text-green-500={autoRefresh}
          class:text-ghost-muted={!autoRefresh}
          title={autoRefresh ? 'Stop auto-refresh' : 'Start auto-refresh'}
        >
          {#if autoRefresh}
            <Pause class="w-4 h-4" />
          {:else}
            <Play class="w-4 h-4" />
          {/if}
        </button>
        <!-- Auto-refresh interval selector: Controls how often the page automatically refreshes session data -->
        <select 
          bind:value={refreshInterval}
          on:change={() => updateRefreshInterval(refreshInterval)}
          class="bg-transparent text-sm text-ghost-text border-none focus:outline-none cursor-pointer"
          title="Auto-refresh interval: How often to automatically refresh session data"
        >
          <option value={10}>10s</option>
          <option value={30}>30s</option>
          <option value={60}>1m</option>
          <option value={300}>5m</option>
        </select>
        {#if lastRefresh}
          <span class="text-xs text-ghost-muted">
            {lastRefresh.toLocaleTimeString()}
          </span>
        {/if}
      </div>

      <!-- View mode toggle -->
      <div class="flex items-center rounded-lg bg-ghost-surface border border-ghost-border p-0.5">
        <button 
          on:click={() => viewMode = 'table'}
          class="p-1.5 rounded transition-colors"
          class:bg-ghost-surface={viewMode === 'table'}
          class:text-ghost-text={viewMode === 'table'}
          class:text-ghost-muted={viewMode !== 'table'}
          title="Table view"
        >
          <Table class="w-4 h-4" />
        </button>
        <button 
          on:click={() => viewMode = 'visualization'}
          class="p-1.5 rounded transition-colors"
          class:bg-ghost-surface={viewMode === 'visualization'}
          class:text-ghost-text={viewMode === 'visualization'}
          class:text-ghost-muted={viewMode !== 'visualization'}
          title="Visualization view"
        >
          <Network class="w-4 h-4" />
        </button>
        <button 
          on:click={() => viewMode = 'split'}
          class="p-1.5 rounded transition-colors"
          class:bg-ghost-surface={viewMode === 'split'}
          class:text-ghost-text={viewMode === 'split'}
          class:text-ghost-muted={viewMode !== 'split'}
          title="Split view"
        >
          <Layers class="w-4 h-4" />
        </button>
      </div>

      <!-- Panel toggles -->
      <button 
        on:click={() => showFiltersPanel = !showFiltersPanel}
        class="p-2 rounded-lg hover:bg-ghost-surface transition-colors"
        class:text-purple-400={showFiltersPanel}
        class:text-ghost-muted={!showFiltersPanel}
        title={showFiltersPanel ? 'Hide filters' : 'Show filters'}
      >
        <Filter class="w-5 h-5" />
      </button>
      <button 
        on:click={() => showAnalyticsPanel = !showAnalyticsPanel}
        class="p-2 rounded-lg hover:bg-ghost-surface transition-colors"
        class:text-purple-400={showAnalyticsPanel}
        class:text-ghost-muted={!showAnalyticsPanel}
        title={showAnalyticsPanel ? 'Hide analytics' : 'Show analytics'}
      >
        <BarChart3 class="w-5 h-5" />
      </button>
    </div>
  </div>

  {#if !$activeConnection}
    {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
    <div class="flex-1 flex items-center justify-center">
      <div class="glass-card p-12 text-center max-w-lg">
        <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
          <Network class="w-8 h-8 text-ghost-muted" />
        </div>
        <h2 class="text-2xl font-semibold mb-4">{errorMsg.title}</h2>
        <p class="text-ghost-muted">{errorMsg.message}</p>
      </div>
    </div>
  {:else}
    <div class="flex-1 flex overflow-hidden">
      <!-- Filters Panel (Left) -->
      {#if showFiltersPanel}
        <div class="w-80 border-r border-ghost-border flex flex-col bg-ghost-bg overflow-hidden">
          <div class="p-4 border-b border-ghost-border flex items-center justify-between">
            <h3 class="font-semibold text-ghost-text flex items-center space-x-2">
              <SlidersHorizontal class="w-4 h-4" />
              <span>Filters</span>
            </h3>
            <div class="flex items-center space-x-1">
              <button 
                on:click={resetFilters}
                class="p-1.5 rounded hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
                title="Reset filters"
              >
                <RotateCcw class="w-4 h-4" />
              </button>
              <button 
                on:click={() => showFiltersPanel = false}
                class="p-1.5 rounded hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
              >
                <X class="w-4 h-4" />
              </button>
            </div>
          </div>
          
          <div class="flex-1 overflow-y-auto p-4 space-y-4">
            <!-- Saved Filters -->
            {#if savedFilters.length > 0}
              <div class="space-y-2">
                <div class="text-xs font-medium text-ghost-muted uppercase tracking-wider" role="group" aria-label="Saved Filters">Saved Filters</div>
                <div class="space-y-1">
                  {#each savedFilters as filter}
                    <div
                      role="button"
                      tabindex="0"
                      on:click={() => applyFilter(filter.id)}
                      on:keydown={(e) => e.key === 'Enter' && applyFilter(filter.id)}
                      class="w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm transition-colors cursor-pointer {activeFilterId === filter.id ? 'bg-purple-500/20 text-purple-300' : 'hover:bg-ghost-surface'}"
                    >
                      <span class="flex items-center space-x-2">
                        <Bookmark class="w-3 h-3" />
                        <span>{filter.name}</span>
                      </span>
                      <button
                        on:click|stopPropagation={() => deleteFilter(filter.id)}
                        class="p-1 hover:bg-red-500/20 rounded text-ghost-muted hover:text-red-400"
                      >
                        <X class="w-3 h-3" />
                      </button>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}

            <!-- Time Period -->
            <div class="space-y-2">
              <label for="time-period-select" class="text-xs font-medium text-ghost-muted uppercase tracking-wider">Time Period</label>
              <select 
                id="time-period-select"
                bind:value={timePeriod}
                class="neon-input w-full text-sm"
              >
                <option value="5m">Last 5 minutes</option>
                <option value="15m">Last 15 minutes</option>
                <option value="1h">Last hour</option>
                <option value="6h">Last 6 hours</option>
                <option value="24h">Last 24 hours</option>
                <option value="7d">Last 7 days</option>
                <option value="30d">Last 30 days</option>
                <option value="all">All time</option>
              </select>
            </div>

            <!-- Device Group -->
            <div class="space-y-2">
              <label for="device-group-select" class="text-xs font-medium text-ghost-muted uppercase tracking-wider">Device Group</label>
              <select 
                id="device-group-select"
                bind:value={selectedDeviceGroup}
                class="neon-input w-full text-sm"
              >
                <option value="">All Device Groups</option>
                {#each deviceGroups as dg}
                  <option value={dg}>{dg}</option>
                {/each}
              </select>
            </div>

            <!-- Network Filters -->
            <div class="space-y-2">
              <div class="text-xs font-medium text-ghost-muted uppercase tracking-wider" role="group" aria-label="Network">Network</div>
              <div class="space-y-2">
                <input 
                  type="text" 
                  bind:value={filters.source_ip}
                  placeholder="Source IP"
                  class="neon-input w-full text-sm"
                  aria-label="Source IP"
                />
                <input 
                  type="text" 
                  bind:value={filters.destination_ip}
                  placeholder="Destination IP"
                  class="neon-input w-full text-sm"
                  aria-label="Destination IP"
                />
                <div class="grid grid-cols-2 gap-2">
                  <input 
                    type="number" 
                    bind:value={filters.source_port}
                    placeholder="Src Port"
                    class="neon-input w-full text-sm"
                    aria-label="Source Port"
                  />
                  <input 
                    type="number" 
                    bind:value={filters.destination_port}
                    placeholder="Dst Port"
                    class="neon-input w-full text-sm"
                    aria-label="Destination Port"
                  />
                </div>
                <select 
                  bind:value={filters.protocol}
                  class="neon-input w-full text-sm"
                  aria-label="Protocol"
                >
                  <option value="">All Protocols</option>
                  <option value="tcp">TCP</option>
                  <option value="udp">UDP</option>
                  <option value="icmp">ICMP</option>
                </select>
              </div>
            </div>

            <!-- Application Filters -->
            <div class="space-y-2">
              <label for="application-input" class="text-xs font-medium text-ghost-muted uppercase tracking-wider">Application</label>
              <input 
                id="application-input"
                type="text" 
                bind:value={filters.application}
                placeholder="Application name"
                class="neon-input w-full text-sm"
              />
            </div>

            <!-- Zone Filters -->
            <div class="space-y-2">
              <div class="text-xs font-medium text-ghost-muted uppercase tracking-wider" role="group" aria-label="Zones">Zones</div>
              <div class="space-y-2">
                <input 
                  type="text" 
                  bind:value={filters.source_zone}
                  placeholder="Source Zone"
                  class="neon-input w-full text-sm"
                  aria-label="Source Zone"
                />
                <input 
                  type="text" 
                  bind:value={filters.destination_zone}
                  placeholder="Destination Zone"
                  class="neon-input w-full text-sm"
                  aria-label="Destination Zone"
                />
              </div>
            </div>

            <!-- Security Filters -->
            <div class="space-y-2">
              <div class="text-xs font-medium text-ghost-muted uppercase tracking-wider" role="group" aria-label="Security">Security</div>
              <div class="space-y-2">
                <input 
                  type="text" 
                  bind:value={filters.rule_name}
                  placeholder="Rule Name"
                  class="neon-input w-full text-sm"
                  aria-label="Rule Name"
                />
                <input 
                  type="text" 
                  bind:value={filters.user}
                  placeholder="Username"
                  class="neon-input w-full text-sm"
                  aria-label="Username"
                />
              </div>
            </div>

            <!-- Traffic Filters -->
            <div class="space-y-2">
              <div class="text-xs font-medium text-ghost-muted uppercase tracking-wider" role="group" aria-label="Traffic">Traffic</div>
              <div class="grid grid-cols-2 gap-2">
                <input 
                  type="number" 
                  bind:value={filters.min_bytes}
                  placeholder="Min Bytes"
                  class="neon-input w-full text-sm"
                />
                <input 
                  type="number" 
                  bind:value={filters.max_bytes}
                  placeholder="Max Bytes"
                  class="neon-input w-full text-sm"
                />
              </div>
            </div>

            <!-- Toggle Filters -->
            <div class="space-y-2">
              <div class="text-xs font-medium text-ghost-muted uppercase tracking-wider" role="group" aria-label="Options">Options</div>
              <div class="space-y-2">
                <label class="flex items-center space-x-2 cursor-pointer">
                  <input type="checkbox" bind:checked={filters.decrypted_only} class="rounded" />
                  <span class="text-sm text-ghost-text">Decrypted only</span>
                </label>
                <label class="flex items-center space-x-2 cursor-pointer">
                  <input type="checkbox" bind:checked={filters.include_related} class="rounded" />
                  <span class="text-sm text-ghost-text">Include related sessions</span>
                </label>
              </div>
            </div>
          </div>

          <!-- Filter Actions -->
          <div class="p-4 border-t border-ghost-border space-y-2">
            <button 
              on:click={searchSessions}
              disabled={loading}
              class="neon-button w-full flex items-center justify-center space-x-2"
            >
              {#if loading}
                <RefreshCw class="w-4 h-4 animate-spin" />
              {:else}
                <Search class="w-4 h-4" />
              {/if}
              <span>Search Sessions</span>
            </button>
          </div>
        </div>
      {/if}

      <!-- Main Content -->
      <div class="flex-1 flex flex-col overflow-hidden">
        <!-- Quick Stats Bar -->
        {#if result}
          <div class="px-4 py-3 border-b border-ghost-border bg-ghost-surface/50">
            <div class="flex items-center justify-between">
              <div class="flex items-center space-x-6">
                <div class="flex items-center space-x-2">
                  <Network class="w-4 h-4 text-blue-400" />
                  <span class="text-sm text-ghost-muted">Total:</span>
                  <span class="text-sm font-semibold text-ghost-text">{formatNumber(result.summary.total_sessions)}</span>
                </div>
                <div class="flex items-center space-x-2">
                  <Activity class="w-4 h-4 text-green-400" />
                  <span class="text-sm text-ghost-muted">Active:</span>
                  <span class="text-sm font-semibold text-green-400">{formatNumber(result.summary.active_sessions)}</span>
                </div>
                <div class="flex items-center space-x-2">
                  <AlertTriangle class="w-4 h-4 text-orange-400" />
                  <span class="text-sm text-ghost-muted">Drift:</span>
                  <span class="text-sm font-semibold text-orange-400">{formatNumber(result.summary.sessions_with_drift)}</span>
                </div>
                <div class="flex items-center space-x-2">
                  <ShieldAlert class="w-4 h-4 text-red-400" />
                  <span class="text-sm text-ghost-muted">Threats:</span>
                  <span class="text-sm font-semibold text-red-400">{formatNumber(result.summary.sessions_with_threats)}</span>
                </div>
                <div class="flex items-center space-x-2">
                  <Skull class="w-4 h-4 text-purple-400" />
                  <span class="text-sm text-ghost-muted">High Risk:</span>
                  <span class="text-sm font-semibold text-purple-400">{formatNumber(result.summary.high_risk_sessions)}</span>
                </div>
                <div class="h-4 w-px bg-ghost-border" />
                <div class="flex items-center space-x-2">
                  <Database class="w-4 h-4 text-ghost-muted" />
                  <span class="text-sm text-ghost-muted">Data:</span>
                  <span class="text-sm font-medium text-ghost-text">{formatBytes(result.summary.total_bytes)}</span>
                </div>
              </div>
              
              <!-- Quick Filters -->
              <div class="flex items-center space-x-2">
                <button 
                  on:click={() => { showDriftOnly = !showDriftOnly; }}
                  class="px-2 py-1 text-xs rounded-full transition-colors {showDriftOnly ? 'bg-orange-500/20 text-orange-300' : 'hover:bg-ghost-surface text-ghost-muted'}"
                >
                  Drift
                </button>
                <button 
                  on:click={() => { showThreatsOnly = !showThreatsOnly; }}
                  class="px-2 py-1 text-xs rounded-full transition-colors {showThreatsOnly ? 'bg-red-500/20 text-red-300' : 'hover:bg-ghost-surface text-ghost-muted'}"
                >
                  Threats
                </button>
                <button 
                  on:click={() => { showHighRiskOnly = !showHighRiskOnly; }}
                  class="px-2 py-1 text-xs rounded-full transition-colors {showHighRiskOnly ? 'bg-purple-500/20 text-purple-300' : 'hover:bg-ghost-surface text-ghost-muted'}"
                >
                  High Risk
                </button>
                <button 
                  on:click={() => { showNoRuleOnly = !showNoRuleOnly; }}
                  class="px-2 py-1 text-xs rounded-full transition-colors {showNoRuleOnly ? 'bg-yellow-500/20 text-yellow-300' : 'hover:bg-ghost-surface text-ghost-muted'}"
                >
                  No Rule
                </button>
                <button 
                  on:click={() => { showActiveOnly = !showActiveOnly; }}
                  class="px-2 py-1 text-xs rounded-full transition-colors {showActiveOnly ? 'bg-green-500/20 text-green-300' : 'hover:bg-ghost-surface text-ghost-muted'}"
                >
                  Active
                </button>
              </div>
            </div>
          </div>
        {/if}

        <!-- Search & Actions Bar -->
        <div class="px-4 py-3 border-b border-ghost-border flex items-center justify-between">
          <div class="flex items-center space-x-3 flex-1">
            <div class="relative flex-1 max-w-md">
              <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted" />
              <input 
                type="text" 
                bind:value={searchQuery}
                placeholder="Search sessions..."
                class="neon-input w-full pl-10 text-sm"
              />
            </div>
            
            <!-- Sort -->
            <div class="flex items-center space-x-2">
              <select 
                bind:value={sortBy}
                class="neon-input text-sm"
              >
                <option value="time">Time</option>
                <option value="application">Application</option>
                <option value="rule">Rule</option>
                <option value="drift">Drift</option>
                <option value="risk">Risk</option>
                <option value="bytes">Bytes</option>
                <option value="source">Source IP</option>
                <option value="destination">Destination IP</option>
              </select>
              <button 
                on:click={() => sortOrder = sortOrder === 'asc' ? 'desc' : 'asc'}
                class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
                title="Toggle sort order"
              >
                {#if sortOrder === 'asc'}
                  <TrendingUp class="w-4 h-4" />
                {:else}
                  <TrendingDown class="w-4 h-4" />
                {/if}
              </button>
            </div>
          </div>

          <div class="flex items-center space-x-2">
            <span class="text-sm text-ghost-muted">
              {sessions.length} sessions
            </span>
            <div class="h-4 w-px bg-ghost-border" />
            <button 
              on:click={() => exportSessions('csv')}
              disabled={sessions.length === 0}
              class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors disabled:opacity-50"
              title="Export CSV"
            >
              <FileSpreadsheet class="w-4 h-4" />
            </button>
            <button 
              on:click={() => exportSessions('json')}
              disabled={sessions.length === 0}
              class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors disabled:opacity-50"
              title="Export JSON"
            >
              <FileJson class="w-4 h-4" />
            </button>
            <button 
              on:click={searchSessions}
              disabled={loading}
              class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
              title="Refresh"
            >
              <RefreshCw class="w-4 h-4 {loading ? 'animate-spin' : ''}" />
            </button>
          </div>
        </div>

        <!-- Content Area -->
        <div class="flex-1 overflow-hidden flex">
          <!-- Sessions List/Table -->
          <div class="flex-1 overflow-auto">
            {#if error}
              <div class="p-8 text-center">
                <AlertCircle class="w-12 h-12 text-red-500 mx-auto mb-4" />
                <p class="text-red-400">{error}</p>
                <button 
                  on:click={searchSessions}
                  class="neon-button-secondary mt-4"
                >
                  Retry
                </button>
              </div>
            {:else if !result}
              <div class="flex items-center justify-center h-full">
                <div class="text-center max-w-md">
                  <Sparkles class="w-16 h-16 text-purple-400/50 mx-auto mb-4" />
                  <h3 class="text-lg font-semibold text-ghost-text mb-2">Session Oracle</h3>
                  <p class="text-ghost-muted mb-4">
                    Configure your search filters and click "Search Sessions" to analyze active firewall sessions with predictive policy intelligence.
                  </p>
                  <button 
                    on:click={searchSessions}
                    disabled={loading}
                    class="neon-button"
                  >
                    {#if loading}
                      <RefreshCw class="w-4 h-4 animate-spin mr-2" />
                    {:else}
                      <Search class="w-4 h-4 mr-2" />
                    {/if}
                    Search Sessions
                  </button>
                </div>
              </div>
            {:else if sessions.length === 0}
              <div class="flex items-center justify-center h-full">
                <div class="text-center">
                  <Search class="w-12 h-12 text-ghost-muted mx-auto mb-4" />
                  <p class="text-ghost-muted">No sessions found matching your criteria.</p>
                </div>
              </div>
            {:else if viewMode === 'table'}
              <!-- Table View -->
              <table class="w-full text-sm">
                <thead class="bg-ghost-surface sticky top-0 z-10">
                  <tr class="border-b border-ghost-border">
                    {#if visibleColumns.session_id}
                      <th class="px-3 py-2 text-left text-xs font-medium text-ghost-muted uppercase tracking-wider">Session</th>
                    {/if}
                    {#if visibleColumns.source}
                      <th class="px-3 py-2 text-left text-xs font-medium text-ghost-muted uppercase tracking-wider">Source</th>
                    {/if}
                    {#if visibleColumns.destination}
                      <th class="px-3 py-2 text-left text-xs font-medium text-ghost-muted uppercase tracking-wider">Destination</th>
                    {/if}
                    {#if visibleColumns.application}
                      <th class="px-3 py-2 text-left text-xs font-medium text-ghost-muted uppercase tracking-wider">Application</th>
                    {/if}
                    {#if visibleColumns.rule}
                      <th class="px-3 py-2 text-left text-xs font-medium text-ghost-muted uppercase tracking-wider">Rule</th>
                    {/if}
                    {#if visibleColumns.status}
                      <th class="px-3 py-2 text-left text-xs font-medium text-ghost-muted uppercase tracking-wider">Status</th>
                    {/if}
                    {#if visibleColumns.bytes}
                      <th class="px-3 py-2 text-right text-xs font-medium text-ghost-muted uppercase tracking-wider">Bytes</th>
                    {/if}
                    {#if visibleColumns.risk}
                      <th class="px-3 py-2 text-center text-xs font-medium text-ghost-muted uppercase tracking-wider">Risk</th>
                    {/if}
                    {#if visibleColumns.actions}
                      <th class="px-3 py-2 text-center text-xs font-medium text-ghost-muted uppercase tracking-wider">Actions</th>
                    {/if}
                  </tr>
                </thead>
                <tbody class="divide-y divide-ghost-border">
                  {#each sessions as session (session.session.session_id)}
                    <tr 
                      class={getSessionRowClasses(session)}
                      on:click={() => selectedSession = session}
                    >
                      {#if visibleColumns.session_id}
                        <td class="px-3 py-2">
                          <div class="font-mono text-xs text-ghost-muted truncate max-w-[120px]" title={session.session.session_id}>
                            {session.session.session_id}
                          </div>
                          <div class="text-xs text-ghost-muted">{session.session.protocol.toUpperCase()}</div>
                        </td>
                      {/if}
                      {#if visibleColumns.source}
                        <td class="px-3 py-2">
                          <div class="text-ghost-text">{session.session.source_ip}</div>
                          <div class="text-xs text-ghost-muted">
                            :{session.session.source_port}
                            {#if session.session.source_zone}
                              <span class="ml-1 text-blue-400">({session.session.source_zone})</span>
                            {/if}
                          </div>
                          {#if session.nat_details?.source_nat}
                            <div class="text-xs text-cyan-400">
                              → {session.nat_details.source_nat.translated_ip}:{session.nat_details.source_nat.translated_port}
                            </div>
                          {/if}
                        </td>
                      {/if}
                      {#if visibleColumns.destination}
                        <td class="px-3 py-2">
                          <div class="text-ghost-text">{session.session.destination_ip}</div>
                          <div class="text-xs text-ghost-muted">
                            :{session.session.destination_port}
                            {#if session.session.destination_zone}
                              <span class="ml-1 text-blue-400">({session.session.destination_zone})</span>
                            {/if}
                          </div>
                          {#if session.nat_details?.destination_nat}
                            <div class="text-xs text-cyan-400">
                              → {session.nat_details.destination_nat.translated_ip}:{session.nat_details.destination_nat.translated_port}
                            </div>
                          {/if}
                        </td>
                      {/if}
                      {#if visibleColumns.application}
                        <td class="px-3 py-2">
                          <div class="text-ghost-text">{session.session.application}</div>
                          {#if session.session.application_category}
                            <div class="text-xs text-ghost-muted">{session.session.application_category}</div>
                          {/if}
                          {#if session.policy_drift}
                            <div class="flex items-center space-x-1 text-xs text-red-400 mt-1">
                              <AlertTriangle class="w-3 h-3" />
                              <span>App-ID Drift</span>
                            </div>
                          {/if}
                        </td>
                      {/if}
                      {#if visibleColumns.rule}
                        <td class="px-3 py-2">
                          {#if session.session.rule_name}
                            <div class="text-ghost-text">{session.session.rule_name}</div>
                            {#if session.rule_comparison?.drift_detected}
                              <div class="text-xs text-orange-400">
                                Expected: {session.rule_comparison.predicted_rule?.rule_name}
                              </div>
                            {/if}
                          {:else}
                            <span class="text-ghost-muted italic">No Rule</span>
                          {/if}
                        </td>
                      {/if}
                      {#if visibleColumns.status}
                        <td class="px-3 py-2">
                          <div class="flex items-center space-x-2">
                            {#if session.rule_comparison?.matches}
                              <CheckCircle class="w-4 h-4 text-green-500" />
                            {:else if session.rule_comparison?.drift_detected}
                              <XCircle class="w-4 h-4 text-red-500" />
                            {:else if !session.session.rule_name}
                              <AlertCircle class="w-4 h-4 text-yellow-500" />
                            {/if}
                            <span class={getStateColor(session.session.state)}>{session.session.state}</span>
                          </div>
                          {#if session.threat_assessment && session.threat_assessment.threat_score > 0}
                            <div class="flex items-center space-x-1 text-xs text-red-400 mt-1">
                              <ShieldAlert class="w-3 h-3" />
                              <span>{session.threat_assessment.threat_level}</span>
                            </div>
                          {/if}
                        </td>
                      {/if}
                      {#if visibleColumns.bytes}
                        <td class="px-3 py-2 text-right">
                          <div class="text-ghost-text">{formatBytes((session.session.bytes_sent || 0) + (session.session.bytes_received || 0))}</div>
                          <div class="text-xs text-ghost-muted">
                            ↑{formatBytes(session.session.bytes_sent)} ↓{formatBytes(session.session.bytes_received)}
                          </div>
                        </td>
                      {/if}
                      {#if visibleColumns.risk}
                        <td class="px-3 py-2 text-center">
                          <span class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium border {getRiskBgColor(session.risk_score)} {getRiskColor(session.risk_score)}">
                            {session.risk_score}
                          </span>
                        </td>
                      {/if}
                      {#if visibleColumns.actions}
                        <td class="px-3 py-2 text-center">
                          <button 
                            on:click|stopPropagation={() => selectedSession = session}
                            class="p-1.5 rounded hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
                            title="View details"
                          >
                            <Eye class="w-4 h-4" />
                          </button>
                        </td>
                      {/if}
                    </tr>
                  {/each}
                </tbody>
              </table>
            {:else if viewMode === 'grid'}
              <!-- Grid View -->
              <div class="p-4 grid grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
                {#each sessions as session (session.session.session_id)}
                  <div 
                    class="glass-card p-4 cursor-pointer hover:border-purple-500/50 transition-colors {session.risk_score >= 70 ? 'border-red-500/30' : ''} {session.rule_comparison?.drift_detected ? 'border-orange-500/30' : ''}"
                    role="button"
                    tabindex="0"
                    aria-label="View session details"
                    on:click={() => selectedSession = session}
                    on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); selectedSession = session; } }}
                  >
                    <div class="flex items-center justify-between mb-3">
                      <span class="text-sm font-medium text-ghost-text">{session.session.application}</span>
                      <span class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium border {getRiskBgColor(session.risk_score)} {getRiskColor(session.risk_score)}">
                        {session.risk_score}
                      </span>
                    </div>
                    <div class="space-y-2 text-xs">
                      <div class="flex items-center justify-between">
                        <span class="text-ghost-muted">Source:</span>
                        <span class="text-ghost-text font-mono">{session.session.source_ip}</span>
                      </div>
                      <div class="flex items-center justify-between">
                        <span class="text-ghost-muted">Destination:</span>
                        <span class="text-ghost-text font-mono">{session.session.destination_ip}</span>
                      </div>
                      <div class="flex items-center justify-between">
                        <span class="text-ghost-muted">Rule:</span>
                        <span class="text-ghost-text truncate max-w-[100px]">{session.session.rule_name || 'None'}</span>
                      </div>
                      <div class="flex items-center justify-between">
                        <span class="text-ghost-muted">Bytes:</span>
                        <span class="text-ghost-text">{formatBytes((session.session.bytes_sent || 0) + (session.session.bytes_received || 0))}</span>
                      </div>
                    </div>
                    {#if session.rule_comparison?.drift_detected || session.policy_drift || (session.threat_assessment?.threat_score ?? 0) > 0}
                      <div class="mt-3 pt-3 border-t border-ghost-border flex items-center space-x-2">
                        {#if session.rule_comparison?.drift_detected}
                          <span class="px-1.5 py-0.5 rounded text-[10px] bg-orange-500/20 text-orange-300">Drift</span>
                        {/if}
                        {#if (session.threat_assessment?.threat_score ?? 0) > 0}
                          <span class="px-1.5 py-0.5 rounded text-[10px] bg-red-500/20 text-red-300">Threat</span>
                        {/if}
                        {#if session.policy_drift}
                          <span class="px-1.5 py-0.5 rounded text-[10px] bg-yellow-500/20 text-yellow-300">App-ID</span>
                        {/if}
                      </div>
                    {/if}
                  </div>
                {/each}
              </div>
            {:else if viewMode === 'visualization'}
              <!-- Visualization Only Mode -->
              <SessionVisualization 
                sessions={sessions} 
                analytics={result?.analytics} 
                queryMode={queryMode}
                flowMatrix={result?.analytics?.flow_matrix}
                onSessionSelect={(session) => selectedSession = session}
              />
            {:else if viewMode === 'split'}
              <!-- Split View: Visualization + Table -->
              <div class="grid gap-6" style="grid-template-columns: 1fr 1fr">
                <div class="visualization-panel">
                  <SessionVisualization 
                    sessions={sessions} 
                    analytics={result?.analytics} 
                    queryMode={queryMode}
                    flowMatrix={result?.analytics?.flow_matrix}
                    onSessionSelect={(session) => selectedSession = session}
                  />
                </div>
                
                <!-- Table Panel in Split View -->
                  <div class="table-panel">
                    <div class="glass-card overflow-hidden">
                      <div class="px-4 py-3 border-b border-ghost-border flex items-center justify-between">
                        <div class="flex items-center gap-2">
                          <Table class="w-4 h-4 text-cyan-400" />
                          <span class="font-medium">Sessions</span>
                          <span class="text-sm text-ghost-muted">({sessions.length})</span>
                        </div>
                      </div>
                      
                      <div class="overflow-x-auto max-h-[500px] overflow-y-auto">
                        <table class="w-full">
                          <thead class="bg-ghost-surface/50 sticky top-0">
                            <tr>
                              <th class="px-4 py-3 text-left text-xs font-semibold text-ghost-muted uppercase">Source</th>
                              <th class="px-4 py-3 text-left text-xs font-semibold text-ghost-muted uppercase">Destination</th>
                              <th class="px-4 py-3 text-left text-xs font-semibold text-ghost-muted uppercase">Application</th>
                              <th class="px-4 py-3 text-left text-xs font-semibold text-ghost-muted uppercase">Rule</th>
                              <th class="px-4 py-3 text-left text-xs font-semibold text-ghost-muted uppercase">State</th>
                              <th class="px-4 py-3 text-right text-xs font-semibold text-ghost-muted uppercase">Traffic</th>
                              <th class="px-4 py-3 text-center text-xs font-semibold text-ghost-muted uppercase">Risk</th>
                            </tr>
                          </thead>
                          <tbody>
                            {#each sessions as analysis}
                              <tr 
                                class={getSplitViewRowClasses(analysis)}
                                on:click={() => selectedSession = analysis}
                              >
                                <td class="px-4 py-3">
                                  <div class="font-mono text-sm">{analysis.session.source_ip}</div>
                                  <div class="text-xs text-ghost-muted">:{analysis.session.source_port}</div>
                                </td>
                                <td class="px-4 py-3">
                                  <div class="font-mono text-sm">{analysis.session.destination_ip}</div>
                                  <div class="text-xs text-ghost-muted">:{analysis.session.destination_port}</div>
                                </td>
                                <td class="px-4 py-3">
                                  <div class="flex items-center gap-2">
                                    <span class="text-sm">{analysis.session.application}</span>
                                    {#if analysis.policy_drift}
                                      <AlertTriangle class="w-3 h-3 text-amber-400" />
                                    {/if}
                                  </div>
                                  <div class="text-xs text-ghost-muted">{analysis.session.protocol}</div>
                                </td>
                                <td class="px-4 py-3">
                                  {#if analysis.session.rule_name}
                                    <span class="text-sm">{analysis.session.rule_name}</span>
                                  {:else}
                                    <span class="text-xs text-red-400">No Rule</span>
                                  {/if}
                                </td>
                                <td class="px-4 py-3">
                                  <span class="px-2 py-0.5 rounded text-xs {getStateColor(analysis.session.state)}">
                                    {analysis.session.state}
                                  </span>
                                </td>
                                <td class="px-4 py-3 text-right">
                                  <div class="text-sm">{formatBytes((analysis.session.bytes_sent || 0) + (analysis.session.bytes_received || 0))}</div>
                                </td>
                                <td class="px-4 py-3 text-center">
                                  <span class="font-bold {getRiskColor(analysis.risk_score)}">
                                    {analysis.risk_score}
                                  </span>
                                </td>
                              </tr>
                            {/each}
                          </tbody>
                        </table>
                      </div>
                    </div>
                  </div>
              </div>
            {:else}
              <!-- Timeline View -->
              <div class="p-4 space-y-2">
                {#each sessions as session, i (session.session.session_id)}
                  <div 
                    class="flex items-start space-x-4 cursor-pointer"
                    role="button"
                    tabindex="0"
                    aria-label="View session details"
                    on:click={() => selectedSession = session}
                    on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); selectedSession = session; } }}
                  >
                    <div class="flex flex-col items-center">
                      <div class="w-3 h-3 rounded-full {session.risk_score >= 70 ? 'bg-red-500' : session.rule_comparison?.drift_detected ? 'bg-orange-500' : 'bg-blue-500'}" />
                      {#if i < sessions.length - 1}
                        <div class="w-0.5 h-16 bg-ghost-border" />
                      {/if}
                    </div>
                    <div class="flex-1 glass-card p-3 hover:border-purple-500/50 transition-colors">
                      <div class="flex items-center justify-between mb-2">
                        <span class="text-sm font-medium text-ghost-text">{session.session.application}</span>
                        <span class="text-xs text-ghost-muted">{formatTimestamp(session.session.start_time)}</span>
                      </div>
                      <div class="flex items-center space-x-4 text-xs text-ghost-muted">
                        <span>{session.session.source_ip} → {session.session.destination_ip}</span>
                        <span>{session.session.protocol.toUpperCase()}</span>
                        <span>{session.session.rule_name || 'No Rule'}</span>
                        <span class={getRiskColor(session.risk_score)}>Risk: {session.risk_score}</span>
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>

          <!-- Analytics Panel (Right) -->
          {#if showAnalyticsPanel && result}
            <div class="w-80 border-l border-ghost-border bg-ghost-bg overflow-y-auto">
              <div class="p-4 space-y-4">
                <!-- Risk Distribution -->
                <div class="glass-card p-4">
                  <h4 class="text-sm font-semibold text-ghost-text mb-3">Risk Distribution</h4>
                  <div class="space-y-2">
                    {#if result.analytics?.risk_distribution}
                      {@const rd = result.analytics.risk_distribution}
                      {@const total = rd.critical + rd.high + rd.medium + rd.low + rd.none || 1}
                      <div class="flex items-center space-x-2">
                        <span class="w-16 text-xs text-red-400">Critical</span>
                        <div class="flex-1 h-2 bg-ghost-surface rounded-full overflow-hidden">
                          <div class="h-full bg-red-500" style="width: {(rd.critical / total) * 100}%" />
                        </div>
                        <span class="w-8 text-xs text-ghost-muted text-right">{rd.critical}</span>
                      </div>
                      <div class="flex items-center space-x-2">
                        <span class="w-16 text-xs text-orange-400">High</span>
                        <div class="flex-1 h-2 bg-ghost-surface rounded-full overflow-hidden">
                          <div class="h-full bg-orange-500" style="width: {(rd.high / total) * 100}%" />
                        </div>
                        <span class="w-8 text-xs text-ghost-muted text-right">{rd.high}</span>
                      </div>
                      <div class="flex items-center space-x-2">
                        <span class="w-16 text-xs text-yellow-400">Medium</span>
                        <div class="flex-1 h-2 bg-ghost-surface rounded-full overflow-hidden">
                          <div class="h-full bg-yellow-500" style="width: {(rd.medium / total) * 100}%" />
                        </div>
                        <span class="w-8 text-xs text-ghost-muted text-right">{rd.medium}</span>
                      </div>
                      <div class="flex items-center space-x-2">
                        <span class="w-16 text-xs text-blue-400">Low</span>
                        <div class="flex-1 h-2 bg-ghost-surface rounded-full overflow-hidden">
                          <div class="h-full bg-blue-500" style="width: {(rd.low / total) * 100}%" />
                        </div>
                        <span class="w-8 text-xs text-ghost-muted text-right">{rd.low}</span>
                      </div>
                      <div class="flex items-center space-x-2">
                        <span class="w-16 text-xs text-green-400">None</span>
                        <div class="flex-1 h-2 bg-ghost-surface rounded-full overflow-hidden">
                          <div class="h-full bg-green-500" style="width: {(rd.none / total) * 100}%" />
                        </div>
                        <span class="w-8 text-xs text-ghost-muted text-right">{rd.none}</span>
                      </div>
                    {/if}
                  </div>
                </div>

                <!-- Top Applications -->
                <div class="glass-card p-4">
                  <h4 class="text-sm font-semibold text-ghost-text mb-3">Top Applications</h4>
                  <div class="space-y-2">
                    {#each result.summary.top_applications.slice(0, 5) as [app, count, bytes]}
                      <div class="flex items-center justify-between">
                        <span class="text-xs text-ghost-text truncate max-w-[120px]">{app}</span>
                        <div class="text-xs text-ghost-muted">
                          <span class="font-mono">{count}</span>
                          <span class="text-ghost-muted/50 ml-1">({formatBytes(bytes)})</span>
                        </div>
                      </div>
                    {/each}
                  </div>
                </div>

                <!-- Top Rules -->
                <div class="glass-card p-4">
                  <h4 class="text-sm font-semibold text-ghost-text mb-3">Top Rules</h4>
                  <div class="space-y-2">
                    {#each result.summary.top_rules.slice(0, 5) as [rule, count, bytes]}
                      <div class="flex items-center justify-between">
                        <span class="text-xs text-ghost-text truncate max-w-[120px]">{rule}</span>
                        <div class="text-xs text-ghost-muted">
                          <span class="font-mono">{count}</span>
                        </div>
                      </div>
                    {/each}
                  </div>
                </div>

                <!-- Protocol Distribution -->
                <div class="glass-card p-4">
                  <h4 class="text-sm font-semibold text-ghost-text mb-3">Protocols</h4>
                  <div class="flex flex-wrap gap-2">
                    {#each Object.entries(result.summary.protocol_distribution) as [proto, count]}
                      <span class="px-2 py-1 rounded-full text-xs bg-ghost-surface text-ghost-text">
                        {proto.toUpperCase()}: {count}
                      </span>
                    {/each}
                  </div>
                </div>

                <!-- Feature Usage -->
                <div class="glass-card p-4">
                  <h4 class="text-sm font-semibold text-ghost-text mb-3">Feature Usage</h4>
                  <div class="grid grid-cols-2 gap-3">
                    <div class="text-center p-2 bg-ghost-surface rounded">
                      <div class="text-lg font-bold text-cyan-400">{result.summary.nat_usage}</div>
                      <div class="text-xs text-ghost-muted">NAT</div>
                    </div>
                    <div class="text-center p-2 bg-ghost-surface rounded">
                      <div class="text-lg font-bold text-purple-400">{result.summary.qos_usage}</div>
                      <div class="text-xs text-ghost-muted">QoS</div>
                    </div>
                    <div class="text-center p-2 bg-ghost-surface rounded">
                      <div class="text-lg font-bold text-green-400">{result.summary.decrypted_sessions}</div>
                      <div class="text-xs text-ghost-muted">Decrypted</div>
                    </div>
                    <div class="text-center p-2 bg-ghost-surface rounded">
                      <div class="text-lg font-bold text-blue-400">{result.summary.ssl_sessions}</div>
                      <div class="text-xs text-ghost-muted">SSL/TLS</div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Session Detail Modal -->
  {#if selectedSession}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4"
      role="button"
      tabindex="0"
      aria-label="Close session details"
      on:click|self={() => selectedSession = null}
      on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); selectedSession = null; } }}
    >
      <div 
        class="glass-card w-full max-h-[90vh] overflow-hidden flex flex-col"
        class:max-w-4xl={!fullscreenDetail}
        class:max-w-full={fullscreenDetail}
        class:h-full={fullscreenDetail}
      >
        <!-- Modal Header -->
        <div class="flex items-center justify-between p-4 border-b border-ghost-border">
          <div class="flex items-center space-x-3">
            <div class="p-2 rounded-lg {getRiskBgColor(selectedSession.risk_score)}">
              <Activity class="w-5 h-5 {getRiskColor(selectedSession.risk_score)}" />
            </div>
            <div>
              <h2 class="text-lg font-bold text-ghost-text">Session Details</h2>
              <p class="text-sm text-ghost-muted font-mono">{selectedSession.session.session_id}</p>
            </div>
          </div>
          <div class="flex items-center space-x-2">
            <button 
              on:click={() => copyToClipboard(JSON.stringify(selectedSession, null, 2))}
              class="p-2 rounded hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
              title="Copy JSON"
            >
              <Copy class="w-4 h-4" />
            </button>
            <button 
              on:click={() => fullscreenDetail = !fullscreenDetail}
              class="p-2 rounded hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
              title={fullscreenDetail ? 'Exit fullscreen' : 'Fullscreen'}
            >
              {#if fullscreenDetail}
                <Minimize2 class="w-4 h-4" />
              {:else}
                <Maximize2 class="w-4 h-4" />
              {/if}
            </button>
            <button 
              on:click={() => selectedSession = null}
              class="p-2 rounded hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
            >
              <X class="w-5 h-5" />
            </button>
          </div>
        </div>

        <!-- Tab Navigation -->
        <div class="flex items-center space-x-1 px-4 pt-4 overflow-x-auto">
          {#each [
            { id: 'basic', label: 'Basic', icon: Info },
            { id: 'network', label: 'Network', icon: Network },
            { id: 'security', label: 'Security', icon: Shield },
            { id: 'nat', label: 'NAT', icon: ArrowDownUp },
            { id: 'threat', label: 'Threat', icon: ShieldAlert },
            { id: 'behavior', label: 'Behavior', icon: Activity },
            { id: 'related', label: 'Related', icon: Layers },
            { id: 'raw', label: 'Raw', icon: FileJson }
          ] as tab}
            <button 
              on:click={() => setDetailTab(tab.id)}
              class="flex items-center space-x-2 px-3 py-2 rounded-t-lg text-sm transition-colors whitespace-nowrap"
              class:bg-ghost-surface={detailTab === tab.id}
              class:text-ghost-text={detailTab === tab.id}
              class:text-ghost-muted={detailTab !== tab.id}
              class:hover:text-ghost-text={detailTab !== tab.id}
            >
              <svelte:component this={tab.icon} class="w-4 h-4" />
              <span>{tab.label}</span>
            </button>
          {/each}
        </div>

        <!-- Tab Content -->
        <div class="flex-1 overflow-y-auto p-4">
          {#if detailTab === 'basic'}
            <div class="grid grid-cols-2 gap-6">
              <!-- Session Info -->
              <div class="space-y-4">
                <h3 class="text-sm font-semibold text-ghost-text flex items-center space-x-2">
                  <Info class="w-4 h-4" />
                  <span>Session Information</span>
                </h3>
                <div class="space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Session ID</span>
                    <span class="text-sm text-ghost-text font-mono">{selectedSession.session.session_id}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Protocol</span>
                    <span class="text-sm text-ghost-text">{selectedSession.session.protocol.toUpperCase()}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Application</span>
                    <span class="text-sm text-ghost-text">{selectedSession.session.application}</span>
                  </div>
                  {#if selectedSession.session.application_category}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Category</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.application_category}</span>
                    </div>
                  {/if}
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">State</span>
                    <span class="text-sm {getStateColor(selectedSession.session.state)}">{selectedSession.session.state}</span>
                  </div>
                  {#if selectedSession.session.start_time}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Start Time</span>
                      <span class="text-sm text-ghost-text">{formatTimestamp(selectedSession.session.start_time)}</span>
                    </div>
                  {/if}
                  {#if selectedSession.session.device_serial}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Device</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.device_serial}</span>
                    </div>
                  {/if}
                </div>
              </div>

              <!-- Risk Assessment -->
              <div class="space-y-4">
                <h3 class="text-sm font-semibold text-ghost-text flex items-center space-x-2">
                  <Target class="w-4 h-4" />
                  <span>Risk Assessment</span>
                </h3>
                <div class="p-4 rounded-lg {getRiskBgColor(selectedSession.risk_score)} border">
                  <div class="flex items-center justify-between mb-2">
                    <span class="text-sm text-ghost-muted">Risk Score</span>
                    <span class="text-2xl font-bold {getRiskColor(selectedSession.risk_score)}">{selectedSession.risk_score}</span>
                  </div>
                  <div class="text-sm {getRiskColor(selectedSession.risk_score)}">{getRiskLabel(selectedSession.risk_score)} Risk</div>
                </div>
                {#if selectedSession.risk_factors && selectedSession.risk_factors.length > 0}
                  <div class="space-y-2">
                    <h4 class="text-xs font-medium text-ghost-muted uppercase">Risk Factors</h4>
                    {#each selectedSession.risk_factors as factor}
                      <div class="p-2 rounded bg-ghost-surface text-sm">
                        <div class="flex items-center justify-between">
                          <span class="text-ghost-text">{factor.description}</span>
                          <span class="text-xs text-ghost-muted">+{factor.score_contribution}</span>
                        </div>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>

              <!-- Traffic Statistics -->
              <div class="space-y-4">
                <h3 class="text-sm font-semibold text-ghost-text flex items-center space-x-2">
                  <BarChart3 class="w-4 h-4" />
                  <span>Traffic Statistics</span>
                </h3>
                <div class="grid grid-cols-2 gap-3">
                  <div class="p-3 rounded bg-ghost-surface">
                    <div class="text-xs text-ghost-muted">Bytes Sent</div>
                    <div class="text-lg font-semibold text-ghost-text">{formatBytes(selectedSession.session.bytes_sent)}</div>
                  </div>
                  <div class="p-3 rounded bg-ghost-surface">
                    <div class="text-xs text-ghost-muted">Bytes Received</div>
                    <div class="text-lg font-semibold text-ghost-text">{formatBytes(selectedSession.session.bytes_received)}</div>
                  </div>
                  <div class="p-3 rounded bg-ghost-surface">
                    <div class="text-xs text-ghost-muted">Packets Sent</div>
                    <div class="text-lg font-semibold text-ghost-text">{formatNumber(selectedSession.session.packets_sent)}</div>
                  </div>
                  <div class="p-3 rounded bg-ghost-surface">
                    <div class="text-xs text-ghost-muted">Packets Received</div>
                    <div class="text-lg font-semibold text-ghost-text">{formatNumber(selectedSession.session.packets_received)}</div>
                  </div>
                </div>
              </div>

              <!-- Timeout Info -->
              {#if selectedSession.timeout_info}
                <div class="space-y-4">
                  <h3 class="text-sm font-semibold text-ghost-text flex items-center space-x-2">
                    <Timer class="w-4 h-4" />
                    <span>Timeout Information</span>
                  </h3>
                  <div class="space-y-2">
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Current Timeout</span>
                      <span class="text-sm text-ghost-text">{formatDuration(selectedSession.timeout_info.current_timeout)}</span>
                    </div>
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Remaining</span>
                      <span class="text-sm text-ghost-text">{formatDuration(selectedSession.timeout_info.remaining_seconds)}</span>
                    </div>
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Type</span>
                      <span class="text-sm text-ghost-text">{selectedSession.timeout_info.timeout_type}</span>
                    </div>
                  </div>
                </div>
              {/if}
            </div>
          {:else if detailTab === 'network'}
            <div class="grid grid-cols-2 gap-6">
              <!-- Source -->
              <div class="space-y-4">
                <h3 class="text-sm font-semibold text-ghost-text">Source</h3>
                <div class="p-4 rounded-lg bg-ghost-surface space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">IP Address</span>
                    <span class="text-sm text-ghost-text font-mono">{selectedSession.session.source_ip}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Port</span>
                    <span class="text-sm text-ghost-text">{selectedSession.session.source_port}</span>
                  </div>
                  {#if selectedSession.session.source_zone}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Zone</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.source_zone}</span>
                    </div>
                  {/if}
                  {#if selectedSession.session.ingress_interface}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Interface</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.ingress_interface}</span>
                    </div>
                  {/if}
                </div>
                {#if selectedSession.session.source_geo}
                  <div class="p-4 rounded-lg bg-ghost-surface space-y-2">
                    <h4 class="text-xs font-medium text-ghost-muted uppercase">Geolocation</h4>
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Country</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.source_geo.country_name}</span>
                    </div>
                    {#if selectedSession.session.source_geo.as_org}
                      <div class="flex justify-between">
                        <span class="text-sm text-ghost-muted">ASN/Org</span>
                        <span class="text-sm text-ghost-text">{selectedSession.session.source_geo.as_org}</span>
                      </div>
                    {/if}
                  </div>
                {/if}
              </div>

              <!-- Destination -->
              <div class="space-y-4">
                <h3 class="text-sm font-semibold text-ghost-text">Destination</h3>
                <div class="p-4 rounded-lg bg-ghost-surface space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">IP Address</span>
                    <span class="text-sm text-ghost-text font-mono">{selectedSession.session.destination_ip}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Port</span>
                    <span class="text-sm text-ghost-text">{selectedSession.session.destination_port}</span>
                  </div>
                  {#if selectedSession.session.destination_zone}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Zone</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.destination_zone}</span>
                    </div>
                  {/if}
                  {#if selectedSession.session.egress_interface_name}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Interface</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.egress_interface_name}</span>
                    </div>
                  {/if}
                </div>
                {#if selectedSession.session.destination_geo}
                  <div class="p-4 rounded-lg bg-ghost-surface space-y-2">
                    <h4 class="text-xs font-medium text-ghost-muted uppercase">Geolocation</h4>
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Country</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.destination_geo.country_name}</span>
                    </div>
                    {#if selectedSession.session.destination_geo.as_org}
                      <div class="flex justify-between">
                        <span class="text-sm text-ghost-muted">ASN/Org</span>
                        <span class="text-sm text-ghost-text">{selectedSession.session.destination_geo.as_org}</span>
                      </div>
                    {/if}
                  </div>
                {/if}
              </div>
            </div>
          {:else if detailTab === 'security'}
            <div class="space-y-6">
              <!-- Rule Information -->
              <div class="space-y-4">
                <h3 class="text-sm font-semibold text-ghost-text">Security Policy</h3>
                <div class="p-4 rounded-lg bg-ghost-surface space-y-3">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Current Rule</span>
                    <span class="text-sm text-ghost-text">{selectedSession.session.rule_name || 'None'}</span>
                  </div>
                  {#if selectedSession.session.rule_uuid}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Rule UUID</span>
                      <span class="text-sm text-ghost-text font-mono text-xs">{selectedSession.session.rule_uuid}</span>
                    </div>
                  {/if}
                  {#if selectedSession.session.source_user}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">User</span>
                      <span class="text-sm text-ghost-text">{selectedSession.session.source_user}</span>
                    </div>
                  {/if}
                </div>
              </div>

              <!-- Rule Comparison -->
              {#if selectedSession.rule_comparison}
                <div class="space-y-4">
                  <h3 class="text-sm font-semibold text-ghost-text">Rule Prediction Analysis</h3>
                  <div class="p-4 rounded-lg border {selectedSession.rule_comparison.drift_detected ? 'bg-orange-500/10 border-orange-500/30' : 'bg-green-500/10 border-green-500/30'}">
                    <div class="flex items-center space-x-2 mb-3">
                      {#if selectedSession.rule_comparison.matches}
                        <CheckCircle class="w-5 h-5 text-green-500" />
                        <span class="font-medium text-green-400">Rule Match Confirmed</span>
                      {:else if selectedSession.rule_comparison.drift_detected}
                        <AlertTriangle class="w-5 h-5 text-orange-500" />
                        <span class="font-medium text-orange-400">Policy Drift Detected</span>
                      {:else}
                        <Info class="w-5 h-5 text-blue-500" />
                        <span class="font-medium text-blue-400">Analysis Complete</span>
                      {/if}
                    </div>
                    {#if selectedSession.rule_comparison.predicted_rule}
                      <div class="space-y-2 text-sm">
                        <div class="flex justify-between">
                          <span class="text-ghost-muted">Predicted Rule</span>
                          <span class="text-ghost-text">{selectedSession.rule_comparison.predicted_rule.rule_name}</span>
                        </div>
                        <div class="flex justify-between">
                          <span class="text-ghost-muted">Confidence</span>
                          <span class="text-ghost-text">{(selectedSession.rule_comparison.predicted_rule.match_confidence * 100).toFixed(1)}%</span>
                        </div>
                        <div class="text-xs text-ghost-muted mt-2">
                          {selectedSession.rule_comparison.predicted_rule.match_reason}
                        </div>
                      </div>
                    {/if}
                    {#if selectedSession.rule_comparison.drift_reason}
                      <div class="mt-3 p-2 rounded bg-orange-500/20 text-sm text-orange-300">
                        {selectedSession.rule_comparison.drift_reason}
                      </div>
                    {/if}
                  </div>
                </div>
              {/if}

              <!-- SSL/TLS -->
              {#if selectedSession.session.ssl_version || selectedSession.session.decrypted}
                <div class="space-y-4">
                  <h3 class="text-sm font-semibold text-ghost-text">SSL/TLS Information</h3>
                  <div class="p-4 rounded-lg bg-ghost-surface space-y-2">
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Decrypted</span>
                      <span class="text-sm {selectedSession.session.decrypted ? 'text-green-400' : 'text-ghost-text'}">
                        {selectedSession.session.decrypted ? 'Yes' : 'No'}
                      </span>
                    </div>
                    {#if selectedSession.session.ssl_version}
                      <div class="flex justify-between">
                        <span class="text-sm text-ghost-muted">Version</span>
                        <span class="text-sm text-ghost-text">{selectedSession.session.ssl_version}</span>
                      </div>
                    {/if}
                    {#if selectedSession.session.ssl_cipher}
                      <div class="flex justify-between">
                        <span class="text-sm text-ghost-muted">Cipher</span>
                        <span class="text-sm text-ghost-text">{selectedSession.session.ssl_cipher}</span>
                      </div>
                    {/if}
                  </div>
                </div>
              {/if}
            </div>
          {:else if detailTab === 'nat'}
            {#if selectedSession.nat_details}
              <div class="space-y-6">
                <div class="p-4 rounded-lg bg-ghost-surface">
                  <div class="flex items-center space-x-2 mb-4">
                    <ArrowDownUp class="w-5 h-5 text-cyan-400" />
                    <span class="font-medium text-ghost-text">NAT Type: {selectedSession.nat_details.nat_type}</span>
                  </div>
                  
                  {#if selectedSession.nat_details.source_nat}
                    <div class="mb-4">
                      <h4 class="text-xs font-medium text-ghost-muted uppercase mb-2">Source NAT</h4>
                      <div class="flex items-center space-x-4 p-3 rounded bg-ghost-bg">
                        <div class="text-center">
                          <div class="text-sm font-mono text-ghost-text">{selectedSession.nat_details.source_nat.original_ip}</div>
                          <div class="text-xs text-ghost-muted">:{selectedSession.nat_details.source_nat.original_port}</div>
                        </div>
                        <ArrowRight class="w-5 h-5 text-cyan-400" />
                        <div class="text-center">
                          <div class="text-sm font-mono text-cyan-400">{selectedSession.nat_details.source_nat.translated_ip}</div>
                          <div class="text-xs text-cyan-400/70">:{selectedSession.nat_details.source_nat.translated_port}</div>
                        </div>
                      </div>
                    </div>
                  {/if}

                  {#if selectedSession.nat_details.destination_nat}
                    <div>
                      <h4 class="text-xs font-medium text-ghost-muted uppercase mb-2">Destination NAT</h4>
                      <div class="flex items-center space-x-4 p-3 rounded bg-ghost-bg">
                        <div class="text-center">
                          <div class="text-sm font-mono text-ghost-text">{selectedSession.nat_details.destination_nat.original_ip}</div>
                          <div class="text-xs text-ghost-muted">:{selectedSession.nat_details.destination_nat.original_port}</div>
                        </div>
                        <ArrowRight class="w-5 h-5 text-cyan-400" />
                        <div class="text-center">
                          <div class="text-sm font-mono text-cyan-400">{selectedSession.nat_details.destination_nat.translated_ip}</div>
                          <div class="text-xs text-cyan-400/70">:{selectedSession.nat_details.destination_nat.translated_port}</div>
                        </div>
                      </div>
                    </div>
                  {/if}
                </div>
              </div>
            {:else}
              <div class="flex items-center justify-center h-48 text-ghost-muted">
                <div class="text-center">
                  <ArrowDownUp class="w-12 h-12 mx-auto mb-2 opacity-50" />
                  <p>No NAT applied to this session</p>
                </div>
              </div>
            {/if}
          {:else if detailTab === 'threat'}
            {#if selectedSession.threat_assessment && (selectedSession.threat_assessment.threat_score ?? 0) > 0}
              <div class="space-y-6">
                <div class="p-4 rounded-lg bg-red-500/10 border border-red-500/30">
                  <div class="flex items-center justify-between mb-4">
                    <div class="flex items-center space-x-2">
                      <ShieldAlert class="w-5 h-5 text-red-400" />
                      <span class="font-medium text-red-400">Threat Detected</span>
                    </div>
                    <span class="text-2xl font-bold text-red-400">{selectedSession.threat_assessment.threat_score}</span>
                  </div>
                  <div class="text-sm text-red-300">Level: {selectedSession.threat_assessment.threat_level}</div>
                </div>

                {#if selectedSession.threat_assessment.indicators.length > 0}
                  <div class="space-y-3">
                    <h4 class="text-sm font-semibold text-ghost-text">Threat Indicators</h4>
                    {#each selectedSession.threat_assessment.indicators as indicator}
                      <div class="p-3 rounded bg-ghost-surface">
                        <div class="flex items-center justify-between mb-1">
                          <span class="text-sm font-medium text-ghost-text">{indicator.indicator_type}</span>
                          <span class="text-xs text-ghost-muted">{(indicator.confidence * 100).toFixed(0)}% confidence</span>
                        </div>
                        <p class="text-sm text-ghost-muted">{indicator.description}</p>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {:else}
              <div class="flex items-center justify-center h-48 text-ghost-muted">
                <div class="text-center">
                  <Shield class="w-12 h-12 mx-auto mb-2 text-green-500/50" />
                  <p>No threats detected for this session</p>
                </div>
              </div>
            {/if}
          {:else if detailTab === 'behavior'}
            {#if selectedSession.behavioral_analysis}
              <div class="space-y-6">
                <div class="p-4 rounded-lg bg-ghost-surface">
                  <div class="flex items-center justify-between mb-4">
                    <span class="font-medium text-ghost-text">Anomaly Score</span>
                    <span class="text-2xl font-bold {selectedSession.behavioral_analysis.anomaly_score > 0.7 ? 'text-red-400' : selectedSession.behavioral_analysis.anomaly_score > 0.5 ? 'text-yellow-400' : 'text-green-400'}">
                      {(selectedSession.behavioral_analysis.anomaly_score * 100).toFixed(1)}%
                    </span>
                  </div>
                  <div class="text-sm text-ghost-muted">
                    Baseline Deviation: {(selectedSession.behavioral_analysis.baseline_deviation * 100).toFixed(1)}%
                  </div>
                </div>

                {#if selectedSession.behavioral_analysis.anomalies.length > 0}
                  <div class="space-y-3">
                    <h4 class="text-sm font-semibold text-ghost-text">Detected Anomalies</h4>
                    {#each selectedSession.behavioral_analysis.anomalies as anomaly}
                      <div class="p-3 rounded bg-ghost-surface">
                        <div class="flex items-center justify-between mb-1">
                          <span class="text-sm font-medium text-ghost-text">{anomaly.anomaly_type}</span>
                          <span class="text-xs px-2 py-0.5 rounded-full {anomaly.severity === 'High' ? 'bg-red-500/20 text-red-300' : anomaly.severity === 'Medium' ? 'bg-yellow-500/20 text-yellow-300' : 'bg-blue-500/20 text-blue-300'}">
                            {anomaly.severity}
                          </span>
                        </div>
                        <p class="text-sm text-ghost-muted">{anomaly.description}</p>
                        <div class="flex items-center space-x-4 mt-2 text-xs text-ghost-muted">
                          <span>Expected: {anomaly.expected_value}</span>
                          <span>Observed: {anomaly.observed_value}</span>
                        </div>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {:else}
              <div class="flex items-center justify-center h-48 text-ghost-muted">
                <div class="text-center">
                  <Activity class="w-12 h-12 mx-auto mb-2 opacity-50" />
                  <p>No behavioral analysis available</p>
                </div>
              </div>
            {/if}
          {:else if detailTab === 'related'}
            {#if selectedSession.related_sessions && selectedSession.related_sessions.length > 0}
              <div class="space-y-3">
                {#each selectedSession.related_sessions as related}
                  <div class="p-3 rounded bg-ghost-surface flex items-center justify-between">
                    <div>
                      <div class="text-sm font-mono text-ghost-text">{related.session_id}</div>
                      <div class="text-xs text-ghost-muted">{related.relation_type}: {related.description}</div>
                    </div>
                    <div class="text-xs text-ghost-muted">
                      Strength: {(related.relation_strength * 100).toFixed(0)}%
                    </div>
                  </div>
                {/each}
              </div>
            {:else}
              <div class="flex items-center justify-center h-48 text-ghost-muted">
                <div class="text-center">
                  <Layers class="w-12 h-12 mx-auto mb-2 opacity-50" />
                  <p>No related sessions found</p>
                </div>
              </div>
            {/if}
          {:else if detailTab === 'raw'}
            <div class="relative">
              <button 
                on:click={() => copyToClipboard(JSON.stringify(selectedSession, null, 2))}
                class="absolute top-2 right-2 p-2 rounded bg-ghost-surface hover:bg-ghost-surface/80 text-ghost-muted hover:text-ghost-text transition-colors"
                title="Copy JSON"
              >
                <Copy class="w-4 h-4" />
              </button>
              <pre class="p-4 rounded bg-ghost-surface overflow-x-auto text-xs text-ghost-text font-mono">{JSON.stringify(selectedSession, null, 2)}</pre>
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .glass-card {
    @apply bg-ghost-surface/50 backdrop-blur-sm border border-ghost-border rounded-lg;
  }
  
  .neon-input {
    @apply bg-ghost-bg border border-ghost-border rounded-lg px-3 py-2 text-ghost-text 
           placeholder-ghost-muted focus:outline-none focus:border-purple-500/50 focus:ring-1 focus:ring-purple-500/25
           transition-colors;
  }
  
  .neon-button {
    @apply bg-gradient-to-r from-purple-600 to-blue-600 hover:from-purple-500 hover:to-blue-500
           text-white font-medium px-4 py-2 rounded-lg transition-all
           disabled:opacity-50 disabled:cursor-not-allowed;
  }
  
  .neon-button-secondary {
    @apply bg-ghost-surface hover:bg-ghost-surface/80 border border-ghost-border
           text-ghost-text font-medium px-4 py-2 rounded-lg transition-colors;
  }
</style>