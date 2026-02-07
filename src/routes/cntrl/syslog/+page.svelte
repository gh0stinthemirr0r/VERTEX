<!--
  =============================================================================
  Syslog Viewer v4.0 - Enterprise Log Analysis Platform
  =============================================================================
  
  Premium Features:
  - Real-time log streaming with auto-refresh
  - Advanced multi-column filtering with regex support
  - Saved queries with persistence
  - Analytics dashboard with visualizations
  - Multiple view modes: Table, Cards, Raw JSON
  - Column management with drag-and-drop
  - Multi-format export (CSV, XLSX, JSON)
  - Keyboard shortcuts for power users
  
  @version 4.0.0
-->

<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { apiCall, apiClient, isTauri } from '$lib/api/client';
    import { 
      FileSearch, 
      RefreshCw, 
      Filter,
      Download,
      Play,
      Pause,
      ChevronDown,
      ChevronUp,
      Search,
      X,
      Settings,
      Bookmark,
      BookmarkPlus,
      AlertTriangle,
      AlertCircle,
      Info,
      Bug,
      Clock,
      Calendar,
      Columns,
      Eye,
      EyeOff,
      Copy,
      ExternalLink,
      Maximize2,
      Minimize2,
      BarChart3,
      Activity,
      Shield,
      Globe,
      Zap,
      Database,
      Terminal,
      Hash,
      ChevronLeft,
      ChevronRight,
      ChevronsLeft,
      ChevronsRight,
      RotateCcw,
      SlidersHorizontal,
      Trash2,
      Save,
      FolderOpen,
      Share2,
      Table,
      LayoutList,
      Sparkles,
      Check,
      ArrowUpRight,
      ArrowDownRight,
      TrendingUp,
      Wifi,
      WifiOff,
    } from 'lucide-svelte';
    import { activeConnection, connectionService } from '$lib/stores/connections';
    import { getConnectionErrorMessage } from '$lib/utils/error-messages';
    import { fade, fly, slide, scale } from 'svelte/transition';
    import { flip } from 'svelte/animate';
    import { cubicOut, backOut, elasticOut, quintOut } from 'svelte/easing';
    import type { LogEntry, ColumnFilter, SavedQuery, LogType } from '$lib/types/syslog';
    import { 
      LOG_TYPES, 
      TIME_WINDOWS, 
      SEVERITY_COLORS, 
      ACTION_COLORS,
      formatTimestamp as formatTimestampUtil,
      formatRelativeTime,
      formatValue as formatValueUtil,
      STORAGE_KEYS
    } from '$lib/types/syslog';
  
    // =========================================================================
    // Type Definitions
    // =========================================================================
    
    interface LogStats {
      total: number;
      bySeverity: Record<string, number>;
      byAction: Record<string, number>;
      byLogType: Record<string, number>;
      topSources: Array<{ ip: string; count: number }>;
      topDestinations: Array<{ ip: string; count: number }>;
      topRules: Array<{ name: string; count: number }>;
      topApps: Array<{ name: string; count: number }>;
      timeline: Array<{ time: string; count: number }>;
    }
  
    // =========================================================================
    // State Management
    // =========================================================================
    
    // Core state
    let loading = false;
    let logs: LogEntry[] = [];
    let error: string | null = null;
    
    // Query parameters
    let selectedLogType: LogType = 'traffic';
    let timeWindowHours = 24;
    let limit = 500;
    let deviceGroup: string | null = null;
    let deviceGroups: string[] = [];
    let searchQuery = '';
    
    // Advanced filtering
    let columnFilters: ColumnFilter[] = [];
    let showAdvancedFilters = false;
    let filterOperator: 'and' | 'or' = 'and';
    
    // Column management
    let visibleColumns: string[] = [];
    let allColumns: string[] = [];
    let showColumnManager = false;
    let pinnedColumns: string[] = ['timestamp', 'log_type', 'action', 'severity'];
    let columnWidths: Record<string, number> = {};
    
    // Pagination
    let currentPage = 1;
    let pageSize = 100;
    let pageSizeOptions = [25, 50, 100, 250, 500];
    
    // View modes
    let viewMode: 'table' | 'cards' | 'raw' = 'table';
    let compactMode = false;
    let showTimestampRelative = false;
    let expandedRows: Set<number> = new Set();
    
    // Real-time / Auto-refresh
    let autoRefresh = false;
    let autoRefreshInterval = 30;
    let autoRefreshTimer: ReturnType<typeof setInterval> | null = null;
    let lastRefreshTime: Date | null = null;
    
    // Saved queries
    let savedQueries: SavedQuery[] = [];
    let showSavedQueries = false;
    let queryName = '';
    
    // Analytics panel
    let showAnalytics = false;
    let logStats: LogStats | null = null;
    
    // Log detail modal
    let selectedLog: LogEntry | null = null;
    let showLogDetail = false;
    
    // Column sorting
    let sortColumn: string | null = null;
    let sortDirection: 'asc' | 'desc' = 'desc';
    
    // Row selection
    let selectedRows: Set<number> = new Set();
    let selectAll = false;
    
    // Search history
    let searchHistory: string[] = [];
    let showSearchHistory = false;
  
    // =========================================================================
    // Computed Values
    // =========================================================================
    
    $: filteredLogs = filterLogs(logs, searchQuery, columnFilters, filterOperator);
    $: sortedLogs = sortLogs(filteredLogs, sortColumn, sortDirection);
    $: totalPages = Math.ceil(sortedLogs.length / pageSize);
    $: paginatedLogs = sortedLogs.slice((currentPage - 1) * pageSize, currentPage * pageSize);
    $: activeFilterCount = (searchQuery ? 1 : 0) + columnFilters.filter(f => f.enabled).length;
  
    // =========================================================================
    // Lifecycle
    // =========================================================================
    
    onMount(async () => {
      try {
        await connectionService.ensurePrimaryPanorama();

        if ($activeConnection) {
          await loadDeviceGroups();
          loadSavedQueries();
          loadSearchHistory();
          loadColumnPreferences();
        }
      } catch (err) {
        console.error('[Syslog] Error during mount:', err);
        error = 'Failed to initialize syslog viewer. Please refresh the page.';
      }
    });
  
    onDestroy(() => {
      if (autoRefreshTimer) {
        clearInterval(autoRefreshTimer);
      }
    });
  
    $: if ($activeConnection) {
      loadDeviceGroups();
    }
  
    // Auto-refresh logic
    $: {
      if (autoRefresh && !autoRefreshTimer) {
        autoRefreshTimer = setInterval(() => {
          if (!loading) {
            loadLogs();
          }
        }, autoRefreshInterval * 1000);
      } else if (!autoRefresh && autoRefreshTimer) {
        clearInterval(autoRefreshTimer);
        autoRefreshTimer = null;
      }
    }
  
    // =========================================================================
    // Data Loading Functions
    // =========================================================================
    
    async function loadDeviceGroups() {
      if (isTauri()) {
        console.log('[Syslog] Skipping loadDeviceGroups in Tauri mode');
        return;
      }
      
      if (!$activeConnection) {
        console.log('[Syslog] No active connection, ensuring Primary Panorama connection...');
        const connId = await connectionService.ensurePrimaryPanorama();
        if (!connId) {
          console.error('[Syslog] Failed to ensure Palo Alto connection');
          deviceGroups = ['Shared'];
          return;
        }
      }
      
      try {
        console.log('[Syslog] Loading device groups for connection:', $activeConnection?.id);
        const dgs = await apiClient.get<string[]>('/api/pa/device-groups');
        
        if (Array.isArray(dgs)) {
          deviceGroups = ['Shared', ...dgs];
          console.log('[Syslog] Successfully loaded', deviceGroups.length, 'device groups');
        } else {
          console.error('[Syslog] API returned non-array response:', dgs);
          deviceGroups = ['Shared'];
        }
      } catch (err: any) {
        console.error('[Syslog] Failed to load device groups:', err);
        deviceGroups = ['Shared'];
      }
    }
  
    async function loadLogs() {
      if (!$activeConnection) {
        console.log('[loadLogs] No active connection, ensuring Primary Panorama connection...');
        const connId = await connectionService.ensurePrimaryPanorama();
        if (!connId) {
          error = 'No active Palo Alto Panorama connection. Please configure a connection first.';
          loading = false;
          return;
        }
      }
      
      if (loading) return;
      
      loading = true;
      error = null;
      
      try {
        console.log('[loadLogs] Starting log query:', {
          logType: selectedLogType,
          deviceGroup: deviceGroup,
          timeWindowHours: timeWindowHours,
          limit: limit
        });
        
        const rawLogs = await apiClient.post<LogEntry[]>('/api/logs/query', {
          logType: selectedLogType,
          deviceGroup: deviceGroup === 'Shared' ? null : deviceGroup,
          timeWindowHours,
          limit,
          queryFilter: null
        });
        
        logs = rawLogs || [];
        lastRefreshTime = new Date();
        
        updateColumns();
        calculateStats();
        
        currentPage = 1;
        selectedRows.clear();
        selectAll = false;
        
        console.log('[loadLogs] Loaded', logs.length, 'entries');
        
        if (searchQuery && !searchHistory.includes(searchQuery)) {
          searchHistory = [searchQuery, ...searchHistory.slice(0, 9)];
          saveSearchHistory();
        }
        
      } catch (err: any) {
        console.error('[loadLogs] Failed to load logs:', err);
        const errorMsg = err?.message || err?.error || 'Failed to load logs';
        
        if (errorMsg.includes('timeout') || errorMsg.includes('Request timeout')) {
          error = `Request timed out. Try reducing the time window or limit.`;
        } else if (errorMsg.includes('Unable to connect') || errorMsg.includes('Failed to fetch')) {
          error = 'Unable to connect to backend. Please check if the backend server is running.';
        } else if (errorMsg.includes('No active Panorama connection')) {
          error = 'No active Panorama connection. Please configure a connection first.';
        } else {
          error = errorMsg;
        }
        
        if (logs.length === 0) {
          logs = [];
        }
      } finally {
        loading = false;
      }
    }
  
    function updateColumns() {
      if (!logs || logs.length === 0) {
        allColumns = [];
        visibleColumns = [];
        return;
      }
      
      const keys = new Set<string>();
      logs.forEach(log => {
        if (log && typeof log === 'object') {
          Object.keys(log).forEach(key => keys.add(key));
        }
      });
      
      allColumns = Array.from(keys).sort((a, b) => {
        const priority = ['timestamp', 'receive_time', 'time_generated', 'log_type', 'severity', 'action', 'src', 'dst', 'sport', 'dport', 'app', 'rule', 'user'];
        const aIdx = priority.indexOf(a);
        const bIdx = priority.indexOf(b);
        if (aIdx !== -1 && bIdx !== -1) return aIdx - bIdx;
        if (aIdx !== -1) return -1;
        if (bIdx !== -1) return 1;
        return a.localeCompare(b);
      });
      
      if (visibleColumns.length === 0) {
        visibleColumns = allColumns.slice(0, 12);
      }
    }
  
    function calculateStats() {
      if (!logs || logs.length === 0) {
        logStats = null;
        return;
      }
      
      const stats: LogStats = {
        total: logs.length,
        bySeverity: {},
        byAction: {},
        byLogType: {},
        topSources: [],
        topDestinations: [],
        topRules: [],
        topApps: [],
        timeline: []
      };
      
      const srcCounts: Record<string, number> = {};
      const dstCounts: Record<string, number> = {};
      const ruleCounts: Record<string, number> = {};
      const appCounts: Record<string, number> = {};
      
      logs.forEach(log => {
        const severity = (log.severity || 'unknown').toLowerCase();
        stats.bySeverity[severity] = (stats.bySeverity[severity] || 0) + 1;
        
        const action = (log.action || 'unknown').toLowerCase();
        stats.byAction[action] = (stats.byAction[action] || 0) + 1;
        
        const logType = log.log_type || 'unknown';
        stats.byLogType[logType] = (stats.byLogType[logType] || 0) + 1;
        
        if (log.src) srcCounts[String(log.src)] = (srcCounts[String(log.src)] || 0) + 1;
        if (log.dst) dstCounts[String(log.dst)] = (dstCounts[String(log.dst)] || 0) + 1;
        if (log.rule) ruleCounts[String(log.rule)] = (ruleCounts[String(log.rule)] || 0) + 1;
        if (log.app) appCounts[String(log.app)] = (appCounts[String(log.app)] || 0) + 1;
      });
      
      stats.topSources = Object.entries(srcCounts)
        .map(([ip, count]) => ({ ip, count }))
        .sort((a, b) => b.count - a.count)
        .slice(0, 10);
      
      stats.topDestinations = Object.entries(dstCounts)
        .map(([ip, count]) => ({ ip, count }))
        .sort((a, b) => b.count - a.count)
        .slice(0, 10);
      
      stats.topRules = Object.entries(ruleCounts)
        .map(([name, count]) => ({ name, count }))
        .sort((a, b) => b.count - a.count)
        .slice(0, 10);
      
      stats.topApps = Object.entries(appCounts)
        .map(([name, count]) => ({ name, count }))
        .sort((a, b) => b.count - a.count)
        .slice(0, 10);
      
      logStats = stats;
    }
  
    // =========================================================================
    // Filtering & Sorting Functions
    // =========================================================================
    
    function filterLogs(
      logs: LogEntry[], 
      query: string, 
      filters: ColumnFilter[], 
      operator: 'and' | 'or'
    ): LogEntry[] {
      if (!logs) return [];
      
      let result = logs;
      
      // Global search
      if (query.trim()) {
        const q = query.toLowerCase();
        result = result.filter(log => {
          return Object.values(log).some(val => 
            String(val).toLowerCase().includes(q)
          );
        });
      }
      
      // Column filters
      const activeFilters = filters.filter(f => f.enabled && f.value);
      if (activeFilters.length > 0) {
        result = result.filter(log => {
          const matches = activeFilters.map(filter => {
            const logValue = String(log[filter.field] || '').toLowerCase();
            const filterValue = filter.value.toLowerCase();
            
            switch (filter.operator) {
              case 'contains': return logValue.includes(filterValue);
              case 'equals': return logValue === filterValue;
              case 'startsWith': return logValue.startsWith(filterValue);
              case 'endsWith': return logValue.endsWith(filterValue);
              case 'notContains': return !logValue.includes(filterValue);
              case 'notEquals': return logValue !== filterValue;
              case 'regex':
                try {
                  return new RegExp(filter.value, 'i').test(logValue);
                } catch {
                  return false;
                }
              default: return true;
            }
          });
          
          return operator === 'and' 
            ? matches.every(Boolean) 
            : matches.some(Boolean);
        });
      }
      
      return result;
    }
  
    function sortLogs(
      logs: LogEntry[], 
      column: string | null, 
      direction: 'asc' | 'desc'
    ): LogEntry[] {
      if (!column || !logs) return logs;
      
      return [...logs].sort((a, b) => {
        const aVal = a[column];
        const bVal = b[column];
        
        if (aVal === bVal) return 0;
        if (aVal === null || aVal === undefined) return 1;
        if (bVal === null || bVal === undefined) return -1;
        
        const comparison = String(aVal).localeCompare(String(bVal), undefined, { numeric: true });
        return direction === 'asc' ? comparison : -comparison;
      });
    }
  
    // =========================================================================
    // Saved Queries
    // =========================================================================
    
    function loadSavedQueries() {
      try {
        const stored = localStorage.getItem(STORAGE_KEYS.SAVED_QUERIES);
        if (stored) {
          savedQueries = JSON.parse(stored);
        }
      } catch (err) {
        console.error('Failed to load saved queries:', err);
      }
    }
  
    function saveQuery() {
      if (!queryName.trim()) return;
      
      const query: SavedQuery = {
        id: Date.now().toString(),
        name: queryName,
        logType: selectedLogType,
        timeWindowHours,
        limit,
        deviceGroup,
        columnFilters: columnFilters,
        visibleColumns: [],
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString()
      };
      
      savedQueries = [query, ...savedQueries];
      localStorage.setItem(STORAGE_KEYS.SAVED_QUERIES, JSON.stringify(savedQueries));
      queryName = '';
    }
  
    function loadQuery(query: SavedQuery) {
      selectedLogType = query.logType;
      timeWindowHours = query.timeWindowHours;
      limit = query.limit;
      deviceGroup = query.deviceGroup;
      columnFilters = query.columnFilters || [];
      showSavedQueries = false;
      loadLogs();
    }
  
    function deleteQuery(id: string) {
      savedQueries = savedQueries.filter(q => q.id !== id);
      localStorage.setItem(STORAGE_KEYS.SAVED_QUERIES, JSON.stringify(savedQueries));
    }
  
    // =========================================================================
    // Search History
    // =========================================================================
    
    function loadSearchHistory() {
      try {
        const stored = localStorage.getItem(STORAGE_KEYS.SEARCH_HISTORY);
        if (stored) {
          searchHistory = JSON.parse(stored);
        }
      } catch (err) {
        console.error('Failed to load search history:', err);
      }
    }
  
    function saveSearchHistory() {
      localStorage.setItem(STORAGE_KEYS.SEARCH_HISTORY, JSON.stringify(searchHistory));
    }
  
    function clearSearchHistory() {
      searchHistory = [];
      localStorage.removeItem(STORAGE_KEYS.SEARCH_HISTORY);
    }
  
    // =========================================================================
    // Column Preferences
    // =========================================================================
    
    function loadColumnPreferences() {
      try {
        const stored = localStorage.getItem(STORAGE_KEYS.COLUMN_PREFS);
        if (stored) {
          const prefs = JSON.parse(stored);
          columnWidths = prefs.widths || {};
          pinnedColumns = prefs.pinned || pinnedColumns;
        }
      } catch (err) {
        console.error('Failed to load column preferences:', err);
      }
    }
  
    function saveColumnPreferences() {
      localStorage.setItem(STORAGE_KEYS.COLUMN_PREFS, JSON.stringify({
        widths: columnWidths,
        pinned: pinnedColumns
      }));
    }
  
    // =========================================================================
    // Export Functions
    // =========================================================================
    
    function exportToCSV() {
      if (filteredLogs.length === 0) return;
      
      const headers = visibleColumns.join(',');
      const rows = filteredLogs.map(log => 
        visibleColumns.map(col => {
          const val = log[col];
          const str = String(val ?? '').replace(/"/g, '""');
          return `"${str}"`;
        }).join(',')
      );
      
      const csv = [headers, ...rows].join('\n');
      downloadFile(csv, 'syslog-export.csv', 'text/csv');
    }
  
    async function exportToXLSX() {
      if (filteredLogs.length === 0) return;
      
      try {
        const { utils, writeFile } = await import('xlsx');
        const ws = utils.json_to_sheet(filteredLogs.map(log => {
          const row: Record<string, any> = {};
          visibleColumns.forEach(col => {
            row[col] = log[col];
          });
          return row;
        }));
        const wb = utils.book_new();
        utils.book_append_sheet(wb, ws, 'Logs');
        writeFile(wb, 'syslog-export.xlsx');
      } catch (err) {
        console.error('Failed to export XLSX:', err);
      }
    }
  
    function exportToJSON() {
      if (filteredLogs.length === 0) return;
      const json = JSON.stringify(filteredLogs, null, 2);
      downloadFile(json, 'syslog-export.json', 'application/json');
    }
  
    function downloadFile(content: string, filename: string, type: string) {
      const blob = new Blob([content], { type });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = filename;
      a.click();
      URL.revokeObjectURL(url);
    }
  
    // =========================================================================
    // Utility Functions
    // =========================================================================
    
    function formatTimestamp(ts: string | null | undefined): string {
      if (!ts) return 'N/A';
      try {
        const date = new Date(String(ts));
        if (showTimestampRelative) {
          return formatRelativeTime(date);
        }
        return date.toLocaleString();
      } catch {
        return String(ts);
      }
    }
  
    function formatValue(value: any): string {
      return formatValueUtil(value);
    }
  
    function copyToClipboard(text: string) {
      navigator.clipboard.writeText(text);
    }
  
    function toggleRowExpand(index: number) {
      if (expandedRows.has(index)) {
        expandedRows.delete(index);
      } else {
        expandedRows.add(index);
      }
      expandedRows = expandedRows;
    }
  
    function toggleSort(column: string) {
      if (sortColumn === column) {
        sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
      } else {
        sortColumn = column;
        sortDirection = 'desc';
      }
    }
  
    function toggleColumnVisibility(column: string) {
      if (visibleColumns.includes(column)) {
        visibleColumns = visibleColumns.filter(c => c !== column);
      } else {
        visibleColumns = [...visibleColumns, column];
      }
      saveColumnPreferences();
    }
  
    function openLogDetail(log: LogEntry) {
      selectedLog = log;
      showLogDetail = true;
    }
  
    function getSeverityColor(severity: string | undefined): string {
      const s = severity?.toLowerCase() || 'unknown';
      const colors: Record<string, string> = {
        critical: 'bg-rose-500/20 text-rose-400 border-rose-500/50',
        high: 'bg-amber-500/20 text-amber-400 border-amber-500/50',
        medium: 'bg-yellow-500/20 text-yellow-400 border-yellow-500/50',
        low: 'bg-emerald-500/20 text-emerald-400 border-emerald-500/50',
        informational: 'bg-cyan-500/20 text-cyan-400 border-cyan-500/50',
      };
      return colors[s] || 'bg-slate-500/20 text-slate-400 border-slate-500/50';
    }
  
    function getActionColor(action: string | undefined): string {
      const a = action?.toLowerCase() || 'unknown';
      const colors: Record<string, string> = {
        allow: 'bg-emerald-500/20 text-emerald-400 border-emerald-500/50',
        deny: 'bg-rose-500/20 text-rose-400 border-rose-500/50',
        drop: 'bg-rose-500/20 text-rose-400 border-rose-500/50',
        reset: 'bg-amber-500/20 text-amber-400 border-amber-500/50',
        alert: 'bg-violet-500/20 text-violet-400 border-violet-500/50',
      };
      return colors[a] || 'bg-slate-500/20 text-slate-400 border-slate-500/50';
    }
  
    function addColumnFilter(field: string) {
      columnFilters = [...columnFilters, {
        field,
        operator: 'contains',
        value: '',
        enabled: true
      }];
    }
  
    function removeColumnFilter(index: number) {
      columnFilters = columnFilters.filter((_, i) => i !== index);
    }
  
    function resetFilters() {
      searchQuery = '';
      columnFilters = [];
      currentPage = 1;
    }
  
    // =========================================================================
    // Keyboard Shortcuts
    // =========================================================================
    
    function handleKeydown(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key === 'f') {
        event.preventDefault();
        document.getElementById('search-input')?.focus();
      }
      if ((event.ctrlKey || event.metaKey) && event.key === 'r') {
        event.preventDefault();
        loadLogs();
      }
      if (event.key === 'Escape') {
        showLogDetail = false;
        showColumnManager = false;
        showSavedQueries = false;
        showAnalytics = false;
      }
    }
  </script>
  
  <svelte:head>
    <title>Syslog Viewer - CNTRL</title>
  </svelte:head>
  
  <svelte:window on:keydown={handleKeydown} />
  <!-- ========================================================================= -->
  <!-- Main Layout -->
  <!-- ========================================================================= -->
  
  <div class="h-full flex flex-col bg-slate-950">
    <!-- Ambient Background Effects -->
    <div class="fixed inset-0 overflow-hidden pointer-events-none">
      <div class="absolute -top-1/2 -left-1/4 w-1/2 h-full bg-gradient-radial from-cyan-500/5 via-transparent to-transparent opacity-60 blur-3xl"></div>
      <div class="absolute -bottom-1/2 -right-1/4 w-1/2 h-full bg-gradient-radial from-violet-500/5 via-transparent to-transparent opacity-60 blur-3xl"></div>
      <div class="absolute inset-0 bg-[radial-gradient(ellipse_at_top,_var(--tw-gradient-stops))] from-slate-900 via-slate-950 to-slate-950"></div>
    </div>
  
    <!-- Header Bar -->
    <header class="relative z-10 flex-shrink-0 px-6 py-4 border-b border-slate-800/60 bg-slate-900/40 backdrop-blur-xl">
      <div class="flex items-center justify-between gap-6">
        <!-- Title & Status -->
        <div class="flex items-center gap-4">
          <!-- Logo Badge -->
          <div class="relative group">
            <div class="absolute -inset-1 bg-gradient-to-r from-cyan-500/30 to-violet-500/30 rounded-xl blur-lg opacity-60 group-hover:opacity-100 transition-opacity"></div>
            <div class="relative flex items-center gap-3 px-4 py-2.5 bg-slate-900/80 rounded-xl border border-slate-700/50 backdrop-blur-sm">
              <div class="relative">
                <FileSearch class="w-6 h-6 text-cyan-400" />
                <div class="absolute -top-0.5 -right-0.5 w-2 h-2 bg-cyan-400 rounded-full animate-pulse"></div>
              </div>
              <div>
                <h1 class="text-lg font-bold text-white tracking-tight">Syslog <span class="bg-gradient-to-r from-cyan-400 to-violet-400 bg-clip-text text-transparent">Viewer</span></h1>
                <p class="text-xs text-slate-400">Enterprise Log Analysis</p>
              </div>
            </div>
          </div>
          
          <!-- Connection Status -->
          {#if $activeConnection}
            <div class="flex items-center gap-2 px-3 py-1.5 bg-emerald-500/10 border border-emerald-500/30 rounded-full backdrop-blur-sm" in:scale={{ duration: 200, easing: backOut }}>
              <div class="relative">
                <div class="w-2 h-2 bg-emerald-400 rounded-full"></div>
                <div class="absolute inset-0 w-2 h-2 bg-emerald-400 rounded-full animate-ping opacity-75"></div>
              </div>
              <span class="text-xs text-emerald-400 font-medium">Connected</span>
              <Wifi class="w-3 h-3 text-emerald-400" />
            </div>
          {:else}
            <div class="flex items-center gap-2 px-3 py-1.5 bg-rose-500/10 border border-rose-500/30 rounded-full backdrop-blur-sm">
              <div class="w-2 h-2 bg-rose-400 rounded-full"></div>
              <span class="text-xs text-rose-400 font-medium">Disconnected</span>
              <WifiOff class="w-3 h-3 text-rose-400" />
            </div>
          {/if}
          
          <!-- Last Refresh -->
          {#if lastRefreshTime}
            <div class="flex items-center gap-2 text-xs text-slate-400 px-3 py-1.5 bg-slate-800/30 rounded-full">
              <Clock class="w-3.5 h-3.5" />
              <span>Updated {formatRelativeTime(lastRefreshTime)}</span>
            </div>
          {/if}
        </div>
  
        <!-- Action Buttons -->
        <div class="flex items-center gap-3">
          <!-- Auto Refresh Toggle -->
          <div class="flex items-center gap-2 px-3 py-2 bg-slate-800/50 rounded-lg border border-slate-700/50 backdrop-blur-sm">
            <button
              on:click={() => autoRefresh = !autoRefresh}
              class="flex items-center gap-2 text-sm font-medium transition-all {autoRefresh ? 'text-emerald-400' : 'text-slate-400 hover:text-white'}"
            >
              {#if autoRefresh}
                <div class="relative">
                  <Pause class="w-4 h-4" />
                  <div class="absolute inset-0 animate-ping opacity-30">
                    <Pause class="w-4 h-4 text-emerald-400" />
                  </div>
                </div>
              {:else}
                <Play class="w-4 h-4" />
              {/if}
              <span>Auto</span>
            </button>
            <div class="w-px h-4 bg-slate-700"></div>
            <select
              bind:value={autoRefreshInterval}
              class="bg-transparent border-none text-xs text-slate-400 focus:outline-none cursor-pointer hover:text-white transition-colors"
              disabled={!autoRefresh}
            >
              <option value={10}>10s</option>
              <option value={30}>30s</option>
              <option value={60}>1m</option>
              <option value={300}>5m</option>
            </select>
          </div>
  
          <!-- Saved Queries -->
          <button
            on:click={() => showSavedQueries = !showSavedQueries}
            class="flex items-center gap-2 px-4 py-2.5 bg-slate-800/50 hover:bg-slate-800/80 border border-slate-700/50 rounded-lg text-white transition-all hover:border-slate-600/50 backdrop-blur-sm group"
          >
            <Bookmark class="w-4 h-4 text-slate-400 group-hover:text-amber-400 transition-colors" />
            <span class="text-sm font-medium">Queries</span>
            {#if savedQueries.length > 0}
              <span class="px-1.5 py-0.5 text-xs bg-cyan-500/20 text-cyan-400 rounded-full font-medium">{savedQueries.length}</span>
            {/if}
          </button>
  
          <!-- Analytics Toggle -->
          <button
            on:click={() => showAnalytics = !showAnalytics}
            class="flex items-center gap-2 px-4 py-2.5 border rounded-lg transition-all backdrop-blur-sm {showAnalytics ? 'bg-violet-500/20 border-violet-500/50 text-violet-400' : 'bg-slate-800/50 border-slate-700/50 text-white hover:bg-slate-800/80 hover:border-slate-600/50'}"
          >
            <BarChart3 class="w-4 h-4 {showAnalytics ? 'text-violet-400' : 'text-slate-400'}" />
            <span class="text-sm font-medium">Analytics</span>
          </button>
  
          <!-- Load Logs Button -->
          <button
            on:click={loadLogs}
            disabled={loading || !$activeConnection}
            class="relative flex items-center gap-2 px-5 py-2.5 bg-gradient-to-r from-cyan-500 to-cyan-600 hover:from-cyan-400 hover:to-cyan-500 text-white font-medium rounded-lg transition-all disabled:opacity-50 disabled:cursor-not-allowed shadow-lg shadow-cyan-500/25 hover:shadow-cyan-500/40 hover:scale-[1.02] active:scale-[0.98] overflow-hidden group"
          >
            <div class="absolute inset-0 bg-gradient-to-r from-white/0 via-white/20 to-white/0 translate-x-[-100%] group-hover:translate-x-[100%] transition-transform duration-700"></div>
            <RefreshCw class="w-4 h-4 {loading ? 'animate-spin' : ''}" />
            <span>{loading ? 'Loading...' : 'Load Logs'}</span>
          </button>
        </div>
      </div>
    </header>
  
    <!-- Filter Bar -->
    <div class="relative z-10 flex-shrink-0 px-6 py-4 border-b border-slate-800/40 bg-slate-900/20 backdrop-blur-sm">
      <div class="flex flex-wrap items-center gap-4">
        <!-- Log Type Selector -->
        <div class="flex items-center gap-2">
          <label for="log-type-select" class="text-xs text-slate-500 font-medium uppercase tracking-wider">Type</label>
          <div class="relative">
            <select
              id="log-type-select"
              bind:value={selectedLogType}
              class="appearance-none pl-3 pr-8 py-2 bg-slate-800/60 border border-slate-700/50 rounded-lg text-sm text-white focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50 cursor-pointer min-w-[140px] backdrop-blur-sm transition-all hover:border-slate-600/50"
            >
              {#each LOG_TYPES as lt}
                <option value={lt.value}>{lt.label}</option>
              {/each}
            </select>
            <ChevronDown class="absolute right-2.5 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400 pointer-events-none" />
          </div>
        </div>
  
        <!-- Device Group -->
        <div class="flex items-center gap-2">
          <label for="device-group-select" class="text-xs text-slate-500 font-medium uppercase tracking-wider">Device Group</label>
          <div class="relative">
            <select
              id="device-group-select"
              bind:value={deviceGroup}
              class="appearance-none pl-3 pr-8 py-2 bg-slate-800/60 border border-slate-700/50 rounded-lg text-sm text-white focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50 cursor-pointer min-w-[120px] backdrop-blur-sm transition-all hover:border-slate-600/50"
            >
              <option value={null}>All</option>
              {#each deviceGroups as dg}
                <option value={dg}>{dg}</option>
              {/each}
            </select>
            <ChevronDown class="absolute right-2.5 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400 pointer-events-none" />
          </div>
        </div>
  
        <!-- Time Range -->
        <div class="flex items-center gap-2">
          <label for="time-range-select" class="text-xs text-slate-500 font-medium uppercase tracking-wider">Time Range</label>
          <div class="relative">
            <select
              id="time-range-select"
              bind:value={timeWindowHours}
              class="appearance-none pl-3 pr-8 py-2 bg-slate-800/60 border border-slate-700/50 rounded-lg text-sm text-white focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50 cursor-pointer min-w-[150px] backdrop-blur-sm transition-all hover:border-slate-600/50"
            >
              {#each TIME_WINDOWS as tw}
                <option value={tw.value}>{tw.label}</option>
              {/each}
            </select>
            <ChevronDown class="absolute right-2.5 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400 pointer-events-none" />
          </div>
        </div>
  
        <!-- Limit -->
        <div class="flex items-center gap-2">
          <label for="limit-input" class="text-xs text-slate-500 font-medium uppercase tracking-wider">Limit</label>
          <input
            id="limit-input"
            type="number"
            bind:value={limit}
            min="1"
            max="50000"
            class="w-24 px-3 py-2 bg-slate-800/60 border border-slate-700/50 rounded-lg text-sm text-white focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50 backdrop-blur-sm transition-all hover:border-slate-600/50"
          />
        </div>
  
        <!-- Divider -->
        <div class="h-8 w-px bg-slate-700/50"></div>
  
        <!-- Search Input -->
        <div class="relative flex-1 max-w-md group">
          <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400 group-focus-within:text-cyan-400 transition-colors" />
          <input
            id="search-input"
            type="text"
            bind:value={searchQuery}
            on:focus={() => showSearchHistory = true}
            on:blur={() => setTimeout(() => showSearchHistory = false, 200)}
            placeholder="Search all fields... (Ctrl+F)"
            class="w-full pl-10 pr-10 py-2 bg-slate-800/60 border border-slate-700/50 rounded-lg text-sm text-white placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50 backdrop-blur-sm transition-all hover:border-slate-600/50"
          />
          {#if searchQuery}
            <button
              on:click={() => searchQuery = ''}
              class="absolute right-3 top-1/2 -translate-y-1/2 text-slate-400 hover:text-white transition-colors"
            >
              <X class="w-4 h-4" />
            </button>
          {/if}
          
          <!-- Search History Dropdown -->
          {#if showSearchHistory && searchHistory.length > 0}
            <div 
              class="absolute top-full left-0 right-0 mt-2 py-2 bg-slate-800/95 border border-slate-700/50 rounded-xl shadow-2xl z-50 backdrop-blur-xl"
              transition:fly={{ y: -10, duration: 200, easing: backOut }}
            >
              <div class="px-3 py-1.5 text-xs text-slate-500 font-medium uppercase tracking-wider flex items-center justify-between">
                <span>Recent Searches</span>
                <button on:click={clearSearchHistory} class="hover:text-rose-400 transition-colors">
                  <Trash2 class="w-3 h-3" />
                </button>
              </div>
              {#each searchHistory as historyItem}
                <button
                  on:click={() => { searchQuery = historyItem; showSearchHistory = false; }}
                  class="w-full px-3 py-2 text-sm text-slate-300 hover:bg-slate-700/50 text-left flex items-center gap-2 transition-colors"
                >
                  <Clock class="w-3 h-3 text-slate-500" />
                  {historyItem}
                </button>
              {/each}
            </div>
          {/if}
        </div>
  
        <!-- Advanced Filters Toggle -->
        <button
          on:click={() => showAdvancedFilters = !showAdvancedFilters}
          class="flex items-center gap-2 px-3 py-2 border rounded-lg transition-all backdrop-blur-sm {showAdvancedFilters ? 'bg-cyan-500/20 border-cyan-500/50 text-cyan-400' : 'bg-slate-800/50 border-slate-700/50 text-slate-400 hover:text-white hover:bg-slate-800/80'}"
        >
          <SlidersHorizontal class="w-4 h-4" />
          <span class="text-sm font-medium">Filters</span>
          {#if activeFilterCount > 0}
            <span class="px-1.5 py-0.5 text-xs bg-cyan-500/30 text-cyan-400 rounded-full font-medium">
              {activeFilterCount}
            </span>
          {/if}
        </button>
  
        <!-- Column Manager -->
        <button
          on:click={() => showColumnManager = !showColumnManager}
          class="flex items-center gap-2 px-3 py-2 border rounded-lg transition-all backdrop-blur-sm {showColumnManager ? 'bg-violet-500/20 border-violet-500/50 text-violet-400' : 'bg-slate-800/50 border-slate-700/50 text-slate-400 hover:text-white hover:bg-slate-800/80'}"
        >
          <Columns class="w-4 h-4" />
          <span class="text-sm font-medium">Columns</span>
        </button>
  
        <!-- View Mode -->
        <div class="flex items-center bg-slate-800/50 rounded-lg border border-slate-700/50 p-0.5 backdrop-blur-sm">
          <button
            on:click={() => viewMode = 'table'}
            class="p-2 rounded-md transition-all {viewMode === 'table' ? 'bg-slate-700/80 text-cyan-400 shadow-sm' : 'text-slate-400 hover:text-white'}"
            title="Table View"
          >
            <Table class="w-4 h-4" />
          </button>
          <button
            on:click={() => viewMode = 'cards'}
            class="p-2 rounded-md transition-all {viewMode === 'cards' ? 'bg-slate-700/80 text-cyan-400 shadow-sm' : 'text-slate-400 hover:text-white'}"
            title="Card View"
          >
            <LayoutList class="w-4 h-4" />
          </button>
          <button
            on:click={() => viewMode = 'raw'}
            class="p-2 rounded-md transition-all {viewMode === 'raw' ? 'bg-slate-700/80 text-cyan-400 shadow-sm' : 'text-slate-400 hover:text-white'}"
            title="Raw JSON View"
          >
            <Terminal class="w-4 h-4" />
          </button>
        </div>
  
        <!-- Export Menu -->
        <div class="relative group">
          <button
            class="flex items-center gap-2 px-3 py-2 bg-emerald-500/20 hover:bg-emerald-500/30 border border-emerald-500/50 rounded-lg text-emerald-400 transition-all backdrop-blur-sm disabled:opacity-50"
            disabled={filteredLogs.length === 0}
          >
            <Download class="w-4 h-4" />
            <span class="text-sm font-medium">Export</span>
            <ChevronDown class="w-3 h-3" />
          </button>
          <div class="absolute top-full right-0 mt-2 py-1 bg-slate-800/95 border border-slate-700/50 rounded-xl shadow-2xl opacity-0 invisible group-hover:opacity-100 group-hover:visible transition-all z-50 min-w-[140px] backdrop-blur-xl">
            <button
              on:click={exportToCSV}
              class="w-full px-4 py-2.5 text-sm text-slate-300 hover:bg-slate-700/50 hover:text-white text-left transition-colors flex items-center gap-2"
            >
              <span class="w-2 h-2 bg-emerald-400 rounded-full"></span>
              CSV
            </button>
            <button
              on:click={exportToXLSX}
              class="w-full px-4 py-2.5 text-sm text-slate-300 hover:bg-slate-700/50 hover:text-white text-left transition-colors flex items-center gap-2"
            >
              <span class="w-2 h-2 bg-cyan-400 rounded-full"></span>
              Excel (XLSX)
            </button>
            <button
              on:click={exportToJSON}
              class="w-full px-4 py-2.5 text-sm text-slate-300 hover:bg-slate-700/50 hover:text-white text-left transition-colors flex items-center gap-2"
            >
              <span class="w-2 h-2 bg-amber-400 rounded-full"></span>
              JSON
            </button>
          </div>
        </div>
      </div>
  
      <!-- Advanced Filters Panel -->
      {#if showAdvancedFilters}
        <div 
          class="mt-4 p-4 bg-slate-800/30 rounded-xl border border-slate-700/30 backdrop-blur-sm"
          transition:slide={{ duration: 200, easing: cubicOut }}
        >
          <div class="flex items-center justify-between mb-3">
            <div class="flex items-center gap-4">
              <span class="text-sm font-medium text-white">Column Filters</span>
              <div class="flex items-center gap-2 text-xs">
                <span class="text-slate-500">Match:</span>
                <button
                  on:click={() => filterOperator = 'and'}
                  class="px-2.5 py-1 rounded-md transition-all {filterOperator === 'and' ? 'bg-cyan-500/20 text-cyan-400 border border-cyan-500/30' : 'text-slate-400 hover:text-white border border-transparent'}"
                >
                  ALL
                </button>
                <button
                  on:click={() => filterOperator = 'or'}
                  class="px-2.5 py-1 rounded-md transition-all {filterOperator === 'or' ? 'bg-cyan-500/20 text-cyan-400 border border-cyan-500/30' : 'text-slate-400 hover:text-white border border-transparent'}"
                >
                  ANY
                </button>
              </div>
            </div>
            <div class="flex items-center gap-2">
              <button
                on:click={resetFilters}
                class="flex items-center gap-1.5 px-3 py-1.5 text-xs text-slate-400 hover:text-white transition-colors rounded-md hover:bg-slate-700/50"
              >
                <RotateCcw class="w-3 h-3" />
                Reset
              </button>
              <button
                on:click={() => addColumnFilter(allColumns[0] || 'src')}
                class="flex items-center gap-1.5 px-3 py-1.5 bg-cyan-500/20 hover:bg-cyan-500/30 border border-cyan-500/30 rounded-md text-xs text-cyan-400 transition-all"
              >
                <Filter class="w-3 h-3" />
                Add Filter
              </button>
            </div>
          </div>
          
          {#if columnFilters.length === 0}
            <p class="text-sm text-slate-500 text-center py-6">No filters configured. Click "Add Filter" to get started.</p>
          {:else}
            <div class="space-y-2">
              {#each columnFilters as filter, index (index)}
                <div 
                  class="flex items-center gap-3 p-3 bg-slate-900/50 rounded-lg border border-slate-700/30"
                  in:fly={{ x: -20, duration: 200 }}
                  out:fly={{ x: 20, duration: 150 }}
                >
                  <input
                    type="checkbox"
                    bind:checked={filter.enabled}
                    class="w-4 h-4 rounded border-slate-600 bg-slate-800 text-cyan-500 focus:ring-cyan-500/30"
                  />
                  <select
                    bind:value={filter.field}
                    class="px-3 py-1.5 bg-slate-800/80 border border-slate-700/50 rounded-lg text-sm text-white focus:outline-none focus:ring-2 focus:ring-cyan-500/30"
                  >
                    {#each allColumns as col}
                      <option value={col}>{col}</option>
                    {/each}
                  </select>
                  <select
                    bind:value={filter.operator}
                    class="px-3 py-1.5 bg-slate-800/80 border border-slate-700/50 rounded-lg text-sm text-white focus:outline-none focus:ring-2 focus:ring-cyan-500/30"
                  >
                    <option value="contains">contains</option>
                    <option value="equals">equals</option>
                    <option value="startsWith">starts with</option>
                    <option value="endsWith">ends with</option>
                    <option value="notContains">not contains</option>
                    <option value="notEquals">not equals</option>
                    <option value="regex">regex</option>
                  </select>
                  <input
                    type="text"
                    bind:value={filter.value}
                    placeholder="Filter value..."
                    class="flex-1 px-3 py-1.5 bg-slate-800/80 border border-slate-700/50 rounded-lg text-sm text-white placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-cyan-500/30"
                  />
                  <button
                    on:click={() => removeColumnFilter(index)}
                    class="p-1.5 text-slate-400 hover:text-rose-400 transition-colors rounded-md hover:bg-rose-500/10"
                  >
                    <X class="w-4 h-4" />
                  </button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  
    <!-- Analytics Panel -->
    {#if showAnalytics && logStats}
      <div 
        class="relative z-10 flex-shrink-0 px-6 py-4 border-b border-slate-800/40 bg-slate-900/20 backdrop-blur-sm"
        transition:slide={{ duration: 200, easing: cubicOut }}
      >
        <div class="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
          <!-- Total Logs -->
          <div class="p-4 bg-slate-800/40 rounded-xl border border-slate-700/30 backdrop-blur-sm">
            <div class="flex items-center gap-2 mb-2">
              <Database class="w-4 h-4 text-cyan-400" />
              <span class="text-xs text-slate-500 uppercase tracking-wider font-medium">Total Logs</span>
            </div>
            <div class="text-2xl font-bold text-white">{logStats.total.toLocaleString()}</div>
          </div>
          
          <!-- By Action -->
          <div class="p-4 bg-slate-800/40 rounded-xl border border-slate-700/30 backdrop-blur-sm">
            <div class="flex items-center gap-2 mb-2">
              <Zap class="w-4 h-4 text-amber-400" />
              <span class="text-xs text-slate-500 uppercase tracking-wider font-medium">By Action</span>
            </div>
            <div class="space-y-1.5">
              {#each Object.entries(logStats.byAction).slice(0, 3) as [action, count]}
                <div class="flex items-center justify-between text-sm">
                  <span class="px-2 py-0.5 rounded-md text-xs border {getActionColor(action)}">{action}</span>
                  <span class="text-slate-400 font-mono text-xs">{count}</span>
                </div>
              {/each}
            </div>
          </div>
          
          <!-- Top Sources -->
          <div class="p-4 bg-slate-800/40 rounded-xl border border-slate-700/30 backdrop-blur-sm">
            <div class="flex items-center gap-2 mb-2">
              <ArrowUpRight class="w-4 h-4 text-emerald-400" />
              <span class="text-xs text-slate-500 uppercase tracking-wider font-medium">Top Sources</span>
            </div>
            <div class="space-y-1.5">
              {#each logStats.topSources.slice(0, 3) as src}
                <div class="flex items-center justify-between text-sm">
                  <span class="text-white font-mono text-xs truncate max-w-[100px]">{src.ip}</span>
                  <span class="text-slate-400 font-mono text-xs">{src.count}</span>
                </div>
              {/each}
            </div>
          </div>
          
          <!-- Top Destinations -->
          <div class="p-4 bg-slate-800/40 rounded-xl border border-slate-700/30 backdrop-blur-sm">
            <div class="flex items-center gap-2 mb-2">
              <ArrowDownRight class="w-4 h-4 text-violet-400" />
              <span class="text-xs text-slate-500 uppercase tracking-wider font-medium">Top Destinations</span>
            </div>
            <div class="space-y-1.5">
              {#each logStats.topDestinations.slice(0, 3) as dst}
                <div class="flex items-center justify-between text-sm">
                  <span class="text-white font-mono text-xs truncate max-w-[100px]">{dst.ip}</span>
                  <span class="text-slate-400 font-mono text-xs">{dst.count}</span>
                </div>
              {/each}
            </div>
          </div>
          
          <!-- Top Rules -->
          <div class="p-4 bg-slate-800/40 rounded-xl border border-slate-700/30 backdrop-blur-sm">
            <div class="flex items-center gap-2 mb-2">
              <Shield class="w-4 h-4 text-rose-400" />
              <span class="text-xs text-slate-500 uppercase tracking-wider font-medium">Top Rules</span>
            </div>
            <div class="space-y-1.5">
              {#each logStats.topRules.slice(0, 3) as rule}
                <div class="flex items-center justify-between text-sm">
                  <span class="text-white text-xs truncate max-w-[100px]">{rule.name}</span>
                  <span class="text-slate-400 font-mono text-xs">{rule.count}</span>
                </div>
              {/each}
            </div>
          </div>
          
          <!-- Top Apps -->
          <div class="p-4 bg-slate-800/40 rounded-xl border border-slate-700/30 backdrop-blur-sm">
            <div class="flex items-center gap-2 mb-2">
              <Globe class="w-4 h-4 text-cyan-400" />
              <span class="text-xs text-slate-500 uppercase tracking-wider font-medium">Top Apps</span>
            </div>
            <div class="space-y-1.5">
              {#each logStats.topApps.slice(0, 3) as app}
                <div class="flex items-center justify-between text-sm">
                  <span class="text-white text-xs truncate max-w-[100px]">{app.name}</span>
                  <span class="text-slate-400 font-mono text-xs">{app.count}</span>
                </div>
              {/each}
            </div>
          </div>
        </div>
      </div>
    {/if}
  
    <!-- Status Bar -->
    <div class="relative z-10 flex-shrink-0 px-6 py-2.5 bg-slate-900/30 border-b border-slate-800/30 backdrop-blur-sm">
      <div class="flex items-center justify-between text-sm">
        <div class="flex items-center gap-4">
          <span class="text-slate-400">
            Showing <span class="text-white font-medium">{paginatedLogs.length}</span> of 
            <span class="text-white font-medium">{filteredLogs.length}</span> filtered
            {#if filteredLogs.length !== logs.length}
              <span class="text-slate-500">({logs.length} total)</span>
            {/if}
          </span>
          {#if searchQuery || columnFilters.filter(f => f.enabled).length > 0}
            <button
              on:click={resetFilters}
              class="flex items-center gap-1.5 text-xs text-cyan-400 hover:text-cyan-300 transition-colors"
            >
              <X class="w-3 h-3" />
              Clear filters
            </button>
          {/if}
        </div>
        
        <!-- Pagination -->
        {#if totalPages > 1}
          <div class="flex items-center gap-3">
            <span class="text-xs text-slate-500">Page {currentPage} of {totalPages}</span>
            <div class="flex items-center gap-1 bg-slate-800/50 rounded-lg p-0.5">
              <button
                on:click={() => currentPage = 1}
                disabled={currentPage === 1}
                class="p-1.5 text-slate-400 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors rounded-md hover:bg-slate-700/50"
              >
                <ChevronsLeft class="w-4 h-4" />
              </button>
              <button
                on:click={() => currentPage = Math.max(1, currentPage - 1)}
                disabled={currentPage === 1}
                class="p-1.5 text-slate-400 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors rounded-md hover:bg-slate-700/50"
              >
                <ChevronLeft class="w-4 h-4" />
              </button>
              <button
                on:click={() => currentPage = Math.min(totalPages, currentPage + 1)}
                disabled={currentPage === totalPages}
                class="p-1.5 text-slate-400 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors rounded-md hover:bg-slate-700/50"
              >
                <ChevronRight class="w-4 h-4" />
              </button>
              <button
                on:click={() => currentPage = totalPages}
                disabled={currentPage === totalPages}
                class="p-1.5 text-slate-400 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors rounded-md hover:bg-slate-700/50"
              >
                <ChevronsRight class="w-4 h-4" />
              </button>
            </div>
            <select
              bind:value={pageSize}
              on:change={() => currentPage = 1}
              class="px-2 py-1 bg-slate-800/60 border border-slate-700/50 rounded-lg text-xs text-white focus:outline-none cursor-pointer"
            >
              {#each pageSizeOptions as size}
                <option value={size}>{size} per page</option>
              {/each}
            </select>
          </div>
        {/if}
      </div>
    </div>
  
    <!-- Main Content -->
    <div class="relative z-10 flex-1 overflow-hidden px-6 py-4">
      {#if !$activeConnection}
        {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
        <div class="flex flex-col items-center justify-center h-full text-center" in:fade={{ duration: 300 }}>
          <div class="relative mb-8">
            <div class="absolute -inset-8 bg-gradient-to-r from-cyan-500/10 to-violet-500/10 rounded-full blur-2xl"></div>
            <div class="relative p-8 bg-slate-800/30 rounded-full border border-slate-700/30">
              <FileSearch class="w-16 h-16 text-slate-500" />
            </div>
          </div>
          <h2 class="text-xl font-semibold text-white mb-2">{errorMsg.title}</h2>
          <p class="text-slate-400 max-w-md">{errorMsg.message}</p>
        </div>
      {:else if loading}
        <div class="flex flex-col items-center justify-center h-full" in:fade={{ duration: 200 }}>
          <div class="relative">
            <div class="absolute -inset-8 bg-cyan-500/20 rounded-full blur-2xl animate-pulse"></div>
            <div class="relative w-20 h-20 border-4 border-slate-700 rounded-full">
              <div class="absolute inset-0 w-20 h-20 border-4 border-cyan-500 border-t-transparent rounded-full animate-spin"></div>
            </div>
          </div>
          <p class="text-slate-400 mt-6">Loading logs...</p>
          <p class="text-xs text-slate-500 mt-2">This may take a moment for large datasets</p>
        </div>
      {:else if error}
        <div class="flex flex-col items-center justify-center h-full text-center" in:fade={{ duration: 200 }}>
          <div class="relative mb-6">
            <div class="absolute -inset-4 bg-rose-500/10 rounded-full blur-xl"></div>
            <div class="relative p-6 bg-slate-800/30 rounded-full border border-rose-500/30">
              <AlertCircle class="w-12 h-12 text-rose-400" />
            </div>
          </div>
          <h2 class="text-xl font-semibold text-white mb-2">Error Loading Logs</h2>
          <p class="text-slate-400 max-w-md mb-6">{error}</p>
          <button
            on:click={loadLogs}
            class="px-5 py-2.5 bg-cyan-500/20 hover:bg-cyan-500/30 border border-cyan-500/50 rounded-lg text-cyan-400 font-medium transition-all"
          >
            Try Again
          </button>
        </div>
      {:else if filteredLogs.length === 0}
        <div class="flex flex-col items-center justify-center h-full text-center" in:fade={{ duration: 200 }}>
          <div class="relative mb-6">
            <div class="absolute -inset-4 bg-slate-500/10 rounded-full blur-xl"></div>
            <div class="relative p-6 bg-slate-800/30 rounded-full border border-slate-700/30">
              <FileSearch class="w-12 h-12 text-slate-500" />
            </div>
          </div>
          <h2 class="text-xl font-semibold text-white mb-2">No Logs Found</h2>
          <p class="text-slate-400 max-w-md">
            {#if logs.length > 0}
              {logs.length} logs loaded but none match your current filters.
            {:else}
              Click "Load Logs" to fetch logs or adjust your query parameters.
            {/if}
          </p>
          {#if searchQuery || columnFilters.filter(f => f.enabled).length > 0}
            <button
              on:click={resetFilters}
              class="mt-6 flex items-center gap-2 px-4 py-2.5 bg-slate-800/50 hover:bg-slate-800/80 border border-slate-700/50 rounded-lg text-white transition-all"
            >
              <RotateCcw class="w-4 h-4" />
              Clear Filters
            </button>
          {/if}
        </div>
      {:else}
        <!-- Table View -->
        {#if viewMode === 'table'}
          <div class="h-full overflow-hidden bg-slate-800/20 border border-slate-700/30 rounded-xl backdrop-blur-sm" in:fade={{ duration: 200 }}>
            <div class="overflow-auto h-full logs-scrollable">
              <table class="w-full min-w-full">
                <thead class="bg-slate-800/80 border-b border-slate-700/50 sticky top-0 z-10 backdrop-blur-sm">
                  <tr>
                    {#each visibleColumns as column}
                      <th 
                        class="group px-4 py-3.5 text-left text-xs font-semibold text-slate-400 uppercase tracking-wider whitespace-nowrap cursor-pointer hover:bg-slate-700/50 transition-colors"
                        role="button"
                        tabindex="0"
                        aria-label="Sort by {column.replace(/_/g, ' ')}"
                        on:click={() => toggleSort(column)}
                        on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggleSort(column); } }}
                      >
                        <div class="flex items-center gap-2">
                          <span>{column.replace(/_/g, ' ')}</span>
                          {#if sortColumn === column}
                            <div class="text-cyan-400">
                              {#if sortDirection === 'asc'}
                                <ChevronUp class="w-3 h-3" />
                              {:else}
                                <ChevronDown class="w-3 h-3" />
                              {/if}
                            </div>
                          {:else}
                            <ChevronDown class="w-3 h-3 opacity-0 group-hover:opacity-40 transition-opacity" />
                          {/if}
                        </div>
                      </th>
                    {/each}
                    <th class="px-4 py-3.5 text-right text-xs font-semibold text-slate-400 uppercase tracking-wider w-20">
                      Actions
                    </th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-slate-700/30">
                  {#each paginatedLogs as log, index ((currentPage - 1) * pageSize + index)}
                    <tr 
                      class="hover:bg-slate-800/40 transition-colors cursor-pointer group"
                      on:click={() => openLogDetail(log)}
                    >
                      {#each visibleColumns as column}
                        <td class="px-4 py-3 text-sm text-slate-300 whitespace-nowrap max-w-[200px] truncate">
                          {#if column === 'timestamp' || column === 'time_generated' || column === 'receive_time'}
                            <span class="font-mono text-xs text-slate-400">{formatTimestamp(log[column])}</span>
                          {:else if column === 'severity'}
                            <span class="px-2 py-0.5 rounded-md text-xs border {getSeverityColor(String(log[column]))}">
                              {formatValue(log[column])}
                            </span>
                          {:else if column === 'action'}
                            <span class="px-2 py-0.5 rounded-md text-xs border {getActionColor(String(log[column]))}">
                              {formatValue(log[column])}
                            </span>
                          {:else}
                            <span class="font-mono text-xs" title={formatValue(log[column])}>{formatValue(log[column])}</span>
                          {/if}
                        </td>
                      {/each}
                      <td class="px-4 py-3 text-right">
                        <div class="flex items-center justify-end gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                          <button
                            on:click|stopPropagation={() => copyToClipboard(JSON.stringify(log, null, 2))}
                            class="p-1.5 text-slate-400 hover:text-white transition-colors rounded-md hover:bg-slate-700/50"
                            title="Copy JSON"
                          >
                            <Copy class="w-3.5 h-3.5" />
                          </button>
                          <button
                            on:click|stopPropagation={() => openLogDetail(log)}
                            class="p-1.5 text-slate-400 hover:text-cyan-400 transition-colors rounded-md hover:bg-cyan-500/10"
                            title="View Details"
                          >
                            <Eye class="w-3.5 h-3.5" />
                          </button>
                        </div>
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </div>
        {:else if viewMode === 'cards'}
          <!-- Card View -->
          <div class="h-full overflow-auto logs-scrollable" in:fade={{ duration: 200 }}>
            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
              {#each paginatedLogs as log, index ((currentPage - 1) * pageSize + index)}
                <div 
                  class="p-4 bg-slate-800/40 hover:bg-slate-800/60 border border-slate-700/30 hover:border-slate-600/50 rounded-xl cursor-pointer transition-all backdrop-blur-sm group"
                  role="button"
                  tabindex="0"
                  aria-label="View log details"
                  on:click={() => openLogDetail(log)}
                  on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); openLogDetail(log); } }}
                  in:fly={{ y: 20, duration: 200, delay: Math.min(index * 30, 300) }}
                >
                  <div class="flex items-center justify-between mb-3">
                    <span class="text-xs text-slate-500 font-mono">{formatTimestamp(log.timestamp || log.receive_time)}</span>
                    {#if log.action}
                      <span class="px-2 py-0.5 rounded-md text-xs border {getActionColor(String(log.action))}">
                        {String(log.action)}
                      </span>
                    {/if}
                  </div>
                  <div class="space-y-2">
                    {#if log.src && log.dst}
                      <div class="flex items-center gap-2 text-sm">
                        <ArrowUpRight class="w-3 h-3 text-emerald-400" />
                        <span class="font-mono text-white text-xs">{String(log.src)}{log.sport ? `:${log.sport}` : ''}</span>
                      </div>
                      <div class="flex items-center gap-2 text-sm">
                        <ArrowDownRight class="w-3 h-3 text-violet-400" />
                        <span class="font-mono text-white text-xs">{String(log.dst)}{log.dport ? `:${log.dport}` : ''}</span>
                      </div>
                    {/if}
                    {#if log.app}
                      <div class="flex items-center gap-2 text-sm">
                        <Globe class="w-3 h-3 text-cyan-400" />
                        <span class="text-slate-300 text-xs">{String(log.app)}</span>
                      </div>
                    {/if}
                    {#if log.rule}
                      <div class="flex items-center gap-2 text-sm">
                        <Shield class="w-3 h-3 text-amber-400" />
                        <span class="text-slate-300 text-xs truncate">{String(log.rule)}</span>
                      </div>
                    {/if}
                  </div>
                  <!-- Hover Action -->
                  <div class="mt-3 pt-3 border-t border-slate-700/30 opacity-0 group-hover:opacity-100 transition-opacity">
                    <span class="text-xs text-cyan-400 flex items-center gap-1">
                      <Eye class="w-3 h-3" /> View Details
                    </span>
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {:else}
          <!-- Raw JSON View -->
          <div class="h-full overflow-auto logs-scrollable" in:fade={{ duration: 200 }}>
            <pre class="p-6 bg-slate-800/40 rounded-xl text-xs font-mono text-slate-300 whitespace-pre-wrap border border-slate-700/30 backdrop-blur-sm">{JSON.stringify(paginatedLogs, null, 2)}</pre>
          </div>
        {/if}
      {/if}
    </div>
  </div>
  
  <!-- ========================================================================= -->
  <!-- Modals -->
  <!-- ========================================================================= -->
  
  <!-- Column Manager Modal -->
  {#if showColumnManager}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4"
      role="button"
      tabindex="0"
      aria-label="Close column manager"
      on:click={() => showColumnManager = false}
      on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showColumnManager = false; } }}
      transition:fade={{ duration: 150 }}
    >
      <div 
        class="w-full max-w-lg bg-slate-900 border border-slate-700/50 rounded-2xl shadow-2xl backdrop-blur-xl overflow-hidden"
        on:click|stopPropagation
        role="presentation"
        tabindex="-1"
        transition:fly={{ y: 20, duration: 250, easing: backOut }}
      >
        <div class="flex items-center justify-between p-5 border-b border-slate-700/50 bg-slate-800/30">
          <div class="flex items-center gap-3">
            <div class="p-2 bg-violet-500/20 rounded-lg">
              <Columns class="w-5 h-5 text-violet-400" />
            </div>
            <h3 class="text-lg font-semibold text-white">Manage Columns</h3>
          </div>
          <button
            on:click={() => showColumnManager = false}
            class="p-2 text-slate-400 hover:text-white transition-colors rounded-lg hover:bg-slate-700/50"
          >
            <X class="w-5 h-5" />
          </button>
        </div>
        <div class="p-4 max-h-[60vh] overflow-auto logs-scrollable">
          <div class="space-y-1">
            {#each allColumns as column}
              <label class="flex items-center gap-3 p-3 hover:bg-slate-800/50 rounded-lg cursor-pointer transition-colors group">
                <input
                  type="checkbox"
                  checked={visibleColumns.includes(column)}
                  on:change={() => toggleColumnVisibility(column)}
                  class="w-4 h-4 rounded border-slate-600 bg-slate-800 text-cyan-500 focus:ring-cyan-500/30"
                />
                <span class="text-sm text-slate-300 group-hover:text-white transition-colors">{column}</span>
                {#if pinnedColumns.includes(column)}
                  <span class="ml-auto px-2 py-0.5 text-xs bg-amber-500/20 text-amber-400 rounded-full">Pinned</span>
                {/if}
              </label>
            {/each}
          </div>
        </div>
        <div class="flex items-center justify-between p-4 border-t border-slate-700/50 bg-slate-800/20">
          <button
            on:click={() => visibleColumns = allColumns.slice(0, 12)}
            class="text-sm text-slate-400 hover:text-white transition-colors"
          >
            Reset to Default
          </button>
          <button
            on:click={() => showColumnManager = false}
            class="px-5 py-2 bg-cyan-500/20 hover:bg-cyan-500/30 border border-cyan-500/50 rounded-lg text-cyan-400 font-medium transition-all"
          >
            Done
          </button>
        </div>
      </div>
    </div>
  {/if}
  
  <!-- Saved Queries Modal -->
  {#if showSavedQueries}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4"
      on:click={() => showSavedQueries = false}
      on:keydown={(e) => e.key === 'Escape' && (showSavedQueries = false)}
      role="button"
      tabindex="0"
      aria-label="Close saved queries"
      transition:fade={{ duration: 150 }}
    >
      <div 
        class="w-full max-w-xl bg-slate-900 border border-slate-700/50 rounded-2xl shadow-2xl backdrop-blur-xl overflow-hidden"
        on:click|stopPropagation
        on:keydown|stopPropagation
        role="presentation"
        transition:fly={{ y: 20, duration: 250, easing: backOut }}
      >
        <div class="flex items-center justify-between p-5 border-b border-slate-700/50 bg-slate-800/30">
          <div class="flex items-center gap-3">
            <div class="p-2 bg-amber-500/20 rounded-lg">
              <Bookmark class="w-5 h-5 text-amber-400" />
            </div>
            <h3 class="text-lg font-semibold text-white">Saved Queries</h3>
          </div>
          <button
            on:click={() => showSavedQueries = false}
            class="p-2 text-slate-400 hover:text-white transition-colors rounded-lg hover:bg-slate-700/50"
          >
            <X class="w-5 h-5" />
          </button>
        </div>
        
        <!-- Save Current Query -->
        <div class="p-4 border-b border-slate-700/50 bg-slate-800/20">
          <div class="flex items-center gap-3">
            <input
              type="text"
              bind:value={queryName}
              placeholder="Enter query name..."
              class="flex-1 px-4 py-2.5 bg-slate-800/60 border border-slate-700/50 rounded-lg text-sm text-white placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-cyan-500/30 focus:border-cyan-500/50"
            />
            <button
              on:click={saveQuery}
              class="flex items-center gap-2 px-4 py-2.5 bg-cyan-500/20 hover:bg-cyan-500/30 border border-cyan-500/50 rounded-lg text-cyan-400 font-medium transition-all"
            >
              <BookmarkPlus class="w-4 h-4" />
              Save Current
            </button>
          </div>
        </div>
        
        <div class="p-4 max-h-[50vh] overflow-auto logs-scrollable">
          {#if savedQueries.length === 0}
            <div class="text-center py-12">
              <Bookmark class="w-12 h-12 text-slate-600 mx-auto mb-4" />
              <p class="text-slate-500">No saved queries yet.</p>
              <p class="text-xs text-slate-600 mt-1">Save your current query settings to quickly load them later.</p>
            </div>
          {:else}
            <div class="space-y-2">
              {#each savedQueries as query (query.id)}
                <div 
                  class="flex items-center justify-between p-4 bg-slate-800/30 hover:bg-slate-800/50 rounded-xl transition-colors group"
                  in:fly={{ x: -20, duration: 200 }}
                >
                  <div 
                    class="flex-1 cursor-pointer" 
                    role="button"
                    tabindex="0"
                    aria-label="Load query: {query.name}"
                    on:click={() => loadQuery(query)}
                    on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); loadQuery(query); } }}
                  >
                    <div class="font-medium text-white group-hover:text-cyan-400 transition-colors">{query.name}</div>
                    <div class="flex items-center gap-2 text-xs text-slate-500 mt-1">
                      <span class="px-2 py-0.5 bg-slate-700/50 rounded">{query.logType}</span>
                      <span>•</span>
                      <span>{TIME_WINDOWS.find(t => t.value === query.timeWindowHours)?.label || `${query.timeWindowHours}h`}</span>
                      <span>•</span>
                      <span>{query.limit} logs</span>
                    </div>
                  </div>
                  <button
                    on:click|stopPropagation={() => deleteQuery(query.id)}
                    class="p-2 text-slate-500 hover:text-rose-400 transition-colors rounded-lg hover:bg-rose-500/10 opacity-0 group-hover:opacity-100"
                  >
                    <Trash2 class="w-4 h-4" />
                  </button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}
  
  <!-- Log Detail Modal -->
  {#if showLogDetail && selectedLog}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4"
      on:click={() => showLogDetail = false}
      on:keydown={(e) => e.key === 'Escape' && (showLogDetail = false)}
      role="button"
      tabindex="0"
      aria-label="Close log detail"
      transition:fade={{ duration: 150 }}
    >
      <div 
        class="w-full max-w-4xl max-h-[90vh] bg-slate-900 border border-slate-700/50 rounded-2xl shadow-2xl backdrop-blur-xl overflow-hidden flex flex-col"
        on:click|stopPropagation
        on:keydown|stopPropagation
        role="presentation"
        transition:fly={{ y: 20, duration: 250, easing: backOut }}
      >
        <div class="flex items-center justify-between p-5 border-b border-slate-700/50 bg-slate-800/30 flex-shrink-0">
          <div class="flex items-center gap-3">
            <div class="p-2 bg-cyan-500/20 rounded-lg">
              <FileSearch class="w-5 h-5 text-cyan-400" />
            </div>
            <h3 class="text-lg font-semibold text-white">Log Details</h3>
            {#if selectedLog.action}
              <span class="px-2.5 py-1 rounded-md text-xs border {getActionColor(String(selectedLog.action))}">
                {String(selectedLog.action)}
              </span>
            {/if}
            {#if selectedLog.severity}
              <span class="px-2.5 py-1 rounded-md text-xs border {getSeverityColor(String(selectedLog.severity))}">
                {String(selectedLog.severity)}
              </span>
            {/if}
          </div>
          <div class="flex items-center gap-2">
            <button
              on:click={() => copyToClipboard(JSON.stringify(selectedLog, null, 2))}
              class="flex items-center gap-2 px-3 py-2 text-sm text-slate-400 hover:text-white transition-colors rounded-lg hover:bg-slate-700/50"
            >
              <Copy class="w-4 h-4" />
              Copy JSON
            </button>
            <button
              on:click={() => showLogDetail = false}
              class="p-2 text-slate-400 hover:text-white transition-colors rounded-lg hover:bg-slate-700/50"
            >
              <X class="w-5 h-5" />
            </button>
          </div>
        </div>
        <div class="flex-1 overflow-auto p-5 logs-scrollable">
          <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
            {#each Object.entries(selectedLog) as [key, value], i}
              <div 
                class="p-4 bg-slate-800/30 rounded-xl border border-slate-700/30 hover:border-slate-600/50 transition-colors"
                in:fly={{ y: 10, duration: 150, delay: Math.min(i * 20, 200) }}
              >
                <div class="text-xs text-slate-500 uppercase tracking-wider mb-1.5 font-medium">{key.replace(/_/g, ' ')}</div>
                <div class="text-sm text-white font-mono break-all">
                  {#if typeof value === 'object'}
                    <pre class="whitespace-pre-wrap text-slate-300">{JSON.stringify(value, null, 2)}</pre>
                  {:else if key === 'action'}
                    <span class="px-2 py-0.5 rounded-md text-xs border {getActionColor(String(value))}">{formatValue(value)}</span>
                  {:else if key === 'severity'}
                    <span class="px-2 py-0.5 rounded-md text-xs border {getSeverityColor(String(value))}">{formatValue(value)}</span>
                  {:else}
                    {formatValue(value)}
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </div>
      </div>
    </div>
  {/if}
  
  <!-- Keyboard Shortcuts Hint -->
  <div class="fixed bottom-4 left-4 z-20 text-xs text-slate-600 hidden lg:flex items-center gap-3">
    <div class="flex items-center gap-1.5">
      <kbd class="px-1.5 py-0.5 bg-slate-800/80 rounded border border-slate-700/50 font-mono">Ctrl+F</kbd>
      <span>Search</span>
    </div>
    <div class="flex items-center gap-1.5">
      <kbd class="px-1.5 py-0.5 bg-slate-800/80 rounded border border-slate-700/50 font-mono">Ctrl+R</kbd>
      <span>Refresh</span>
    </div>
    <div class="flex items-center gap-1.5">
      <kbd class="px-1.5 py-0.5 bg-slate-800/80 rounded border border-slate-700/50 font-mono">Esc</kbd>
      <span>Close</span>
    </div>
  </div>
  
  <!-- ========================================================================= -->
  <!-- Styles -->
  <!-- ========================================================================= -->
  
  <style>
    :global(body) {
      overflow: hidden;
    }
  
    .bg-gradient-radial {
      background: radial-gradient(circle, var(--tw-gradient-from), var(--tw-gradient-to));
    }
  
    .logs-scrollable {
      scrollbar-width: thin;
      scrollbar-color: rgba(6, 182, 212, 0.3) rgba(15, 23, 42, 0.3);
    }
  
    .logs-scrollable::-webkit-scrollbar {
      width: 10px;
      height: 10px;
    }
  
    .logs-scrollable::-webkit-scrollbar-track {
      background: rgba(15, 23, 42, 0.3);
      border-radius: 5px;
    }
  
    .logs-scrollable::-webkit-scrollbar-thumb {
      background: linear-gradient(180deg, rgba(6, 182, 212, 0.4), rgba(139, 92, 246, 0.4));
      border-radius: 5px;
      border: 2px solid rgba(15, 23, 42, 0.3);
    }
  
    .logs-scrollable::-webkit-scrollbar-thumb:hover {
      background: linear-gradient(180deg, rgba(6, 182, 212, 0.6), rgba(139, 92, 246, 0.6));
    }
  
    .logs-scrollable::-webkit-scrollbar-corner {
      background: rgba(15, 23, 42, 0.3);
    }
  
    /* Smooth transitions */
    button, input, select {
      transition: all 0.2s ease;
    }
  
    /* Focus visible */
    button:focus-visible, input:focus-visible, select:focus-visible {
      outline: 2px solid rgba(6, 182, 212, 0.5);
      outline-offset: 2px;
    }
  
    /* Table hover effect */
    tbody tr {
      transition: background-color 0.15s ease;
    }
  
    /* Modal backdrop animation */
    @keyframes backdrop-fade {
      from { opacity: 0; backdrop-filter: blur(0); }
      to { opacity: 1; backdrop-filter: blur(8px); }
    }
  
    /* Pulse animation for live indicator */
    @keyframes pulse-glow {
      0%, 100% { opacity: 1; transform: scale(1); }
      50% { opacity: 0.5; transform: scale(1.5); }
    }
  </style>
