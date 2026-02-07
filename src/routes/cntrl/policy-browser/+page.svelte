<script lang="ts">
  import { onMount, onDestroy, tick } from 'svelte';
  import { apiCall, apiClient } from '$lib/api/client';
  import { 
    RefreshCw, Filter, Search, ChevronDown, ChevronUp, Users, Activity, 
    AlertTriangle, Map as MapIcon, X, Download, Shield, ShieldCheck, ShieldX, ShieldAlert,
    TrendingUp, TrendingDown, Minus, Copy, Check, FileText, Layers, ArrowUpDown, Columns, 
    ChevronRight, Keyboard, AlertCircle, Info, Lock, Globe, Server, Network, FileJson, 
    FileSpreadsheet, Maximize2, Minimize2, PanelLeftClose, PanelLeft
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { getColorValue, getTagBadgeClasses } from '$lib/utils/panorama-colors';
  import { fade, fly, slide, scale } from 'svelte/transition';

  // Types
  interface PolicyRule {
    name: string; description?: string; action?: string; location?: string; type?: string;
    source_zone?: string; source_address?: string; user?: string;
    destination_zone?: string; destination_address?: string;
    application?: string; service?: string; tags?: string[];
    disabled?: boolean; intelligence?: string;
    'intelligence-profile'?: string; intelligence_profile?: string;
  }

  interface RuleGroup { name: string; count: number; min_position: number; max_position: number; rule_indices: number[]; }
  interface HitCountData { rule_name: string; hit_count: number; last_hit?: string; }
  interface LogEntry { log_type: string; receive_time?: string; time_generated?: string; timestamp?: string; [key: string]: any; }
  interface ZoneInfo { name: string; type: string; interfaces: string[]; }
  interface ColumnConfig { id: string; label: string; visible: boolean; sortable?: boolean; filterable?: boolean; category: string; }
  interface FilterCriteria { field: string; operator: string; value: string; active: boolean; }
  interface SavedView { id: string; name: string; columns: string[]; filters: FilterCriteria[]; }

  // State
  let deviceGroups: string[] = [];
  let selectedDeviceGroup: string | null = null;
  let rules: PolicyRule[] = [];
  let ruleGroups: RuleGroup[] = [];
  let selectedGroup: string | null = null;
  let loading = false;
  let loadingDeviceGroups = false;
  let error: string | null = null;
  let searchQuery = '';
  let groupSearchQuery = '';
  let showAdvancedFilters = false;
  let advancedFilters: FilterCriteria[] = [];
  let expandedRulebase: string | null = null;
  let selectedRuleName: string | null = null;
  let selectedRules: Set<string> = new Set();
  let showBulkActions = false;
  let showColumnSettings = false;
  let showExportMenu = false;
  let showKeyboardShortcuts = false;
  let showStatsDashboard = true;
  let sidebarCollapsed = false;
  let fullscreenMode = false;
  let selectedRuleForDetails: PolicyRule | null = null;
  let showTopTalkersModal = false;
  let showLogsModal = false;
  let showZoneMapper = false;
  let showRuleCompareModal = false;
  let compareRules: PolicyRule[] = [];
  let ruleHitCounts: Map<string, HitCountData> = new Map();
  let ruleLogs: Map<string, LogEntry[]> = new Map();
  let zoneMapping: { zones: ZoneInfo[] } | null = null;
  let tagObjects: Map<string, { comment?: string; color?: string }> = new Map();
  let loadingHitCounts = false;
  let loadingTopTalkers = false;
  let logTimeRangeHours = 24;
  let tableContainerEl: HTMLDivElement | null = null;
  let topScrollbarEl: HTMLDivElement | null = null;
  let leftScrollbarEl: HTMLDivElement | null = null;
  let toasts: Array<{ id: string; message: string; type: 'success' | 'error' | 'info' | 'warning' }> = [];
  let sortBy: string | null = null;
  let sortOrder: 'asc' | 'desc' = 'asc';

  let columns: ColumnConfig[] = [
    { id: 'name', label: 'Name', visible: true, sortable: true, filterable: true, category: 'identity' },
    { id: 'description', label: 'Description', visible: true, sortable: false, filterable: true, category: 'identity' },
    { id: 'action', label: 'Action', visible: true, sortable: true, filterable: true, category: 'action' },
    { id: 'intelligence', label: 'Intelligence', visible: true, sortable: false, filterable: true, category: 'action' },
    { id: 'tags', label: 'Tags', visible: true, sortable: false, filterable: true, category: 'metadata' },
    { id: 'hitCount', label: 'Hit Count', visible: true, sortable: true, filterable: false, category: 'analytics' },
    { id: 'topUsers', label: 'Top Users', visible: true, sortable: false, filterable: false, category: 'analytics' },
    { id: 'topApps', label: 'Top Apps', visible: true, sortable: false, filterable: false, category: 'analytics' },
    { id: 'lastSeen', label: 'Last Seen', visible: true, sortable: true, filterable: false, category: 'analytics' },
    { id: 'threats', label: 'Threats', visible: true, sortable: true, filterable: false, category: 'analytics' },
    { id: 'type', label: 'Type', visible: true, sortable: true, filterable: true, category: 'metadata' },
    { id: 'sourceZone', label: 'Source Zone', visible: true, sortable: true, filterable: true, category: 'traffic' },
    { id: 'sourceAddress', label: 'Source Address', visible: true, sortable: false, filterable: true, category: 'traffic' },
    { id: 'user', label: 'User', visible: true, sortable: true, filterable: true, category: 'traffic' },
    { id: 'destZone', label: 'Dest Zone', visible: true, sortable: true, filterable: true, category: 'traffic' },
    { id: 'destAddress', label: 'Dest Address', visible: true, sortable: false, filterable: true, category: 'traffic' },
    { id: 'application', label: 'Application', visible: true, sortable: true, filterable: true, category: 'traffic' },
    { id: 'service', label: 'Service', visible: true, sortable: true, filterable: true, category: 'traffic' },
  ];

  let savedViews: SavedView[] = [
    { id: 'default', name: 'Default View', columns: columns.filter(c => c.visible).map(c => c.id), filters: [] },
    { id: 'security', name: 'Security Focus', columns: ['name', 'action', 'threats', 'hitCount', 'intelligence', 'tags'], filters: [] },
    { id: 'traffic', name: 'Traffic Analysis', columns: ['name', 'sourceZone', 'sourceAddress', 'destZone', 'destAddress', 'application', 'service', 'hitCount'], filters: [] },
  ];
  let activeView = 'default';

  // Computed
  $: totalRules = rules.length;
  $: allowRules = rules.filter(r => r.action?.toLowerCase() === 'allow').length;
  $: denyRules = rules.filter(r => r.action?.toLowerCase() === 'deny').length;
  $: dropRules = rules.filter(r => r.action?.toLowerCase() === 'drop').length;
  $: disabledRules = rules.filter(r => r.disabled).length;
  $: rulesWithHits = Array.from(ruleHitCounts.values()).filter(h => h.hit_count > 0).length;
  $: unusedRules = rules.length - rulesWithHits;
  $: rulesWithThreats = Array.from(ruleLogs.values()).filter(logs => logs.some(l => l.log_type === 'threat')).length;
  $: activeFilterCount = advancedFilters.filter(f => f.active && f.value.trim()).length;
  $: visibleColumns = columns.filter(c => c.visible);
  $: filteredRuleGroups = groupSearchQuery 
    ? ruleGroups.filter(g => g.name.toLowerCase().includes(groupSearchQuery.toLowerCase()))
    : ruleGroups;

  $: groupedRules = (() => {
    const groups: Record<string, PolicyRule[]> = { 'pre-rulebase': [], 'rulebase': [], 'post-rulebase': [] };
    let filteredRulesList = [...rules];
    
    if (selectedGroup && ruleGroups.length > 0) {
      const group = ruleGroups.find(g => g.name === selectedGroup);
      if (group?.rule_indices) {
        filteredRulesList = group.rule_indices.map((idx: number) => rules[idx]).filter((r): r is PolicyRule => r !== undefined);
      }
    }
    
    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      filteredRulesList = filteredRulesList.filter(rule => 
        rule.name?.toLowerCase().includes(query) || rule.description?.toLowerCase().includes(query) ||
        rule.action?.toLowerCase().includes(query) || rule.tags?.some(tag => tag.toLowerCase().includes(query))
      );
    }

    for (const filter of advancedFilters) {
      if (!filter.active || !filter.value.trim()) continue;
      filteredRulesList = filteredRulesList.filter(rule => {
        const fieldValue = getFieldValue(rule, filter.field)?.toLowerCase() || '';
        const filterValue = filter.value.toLowerCase();
        if (filter.operator === 'contains') return fieldValue.includes(filterValue);
        if (filter.operator === 'equals') return fieldValue === filterValue;
        return true;
      });
    }

    if (sortBy) {
      filteredRulesList.sort((a, b) => {
        if (sortBy === 'hitCount') {
          const aHits = ruleHitCounts.get(a.name)?.hit_count || 0;
          const bHits = ruleHitCounts.get(b.name)?.hit_count || 0;
          return sortOrder === 'asc' ? aHits - bHits : bHits - aHits;
        }
        const aVal = getFieldValue(a, sortBy!) || '';
        const bVal = getFieldValue(b, sortBy!) || '';
        return sortOrder === 'asc' ? aVal.localeCompare(bVal) : bVal.localeCompare(aVal);
      });
    }

    filteredRulesList.forEach(rule => {
      const location = rule.location || 'rulebase';
      if (groups[location]) groups[location].push(rule);
    });
    return groups;
  })();

  // Lifecycle
  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    if ($activeConnection) await loadDeviceGroups();
    window.addEventListener('keydown', handleKeyboard);
  });

  onDestroy(() => {
    if (typeof window !== 'undefined') {
      window.removeEventListener('keydown', handleKeyboard);
    }
  });

  // Load device groups when connection becomes available
  // Use a reactive statement with proper guards to prevent race conditions
  $: if ($activeConnection && !loadingDeviceGroups && deviceGroups.length === 0) {
    loadDeviceGroups();
  }
  $: if (rules.length > 0 && tableContainerEl) tick().then(syncScrollbars);

  // Functions
  function handleKeyboard(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    if ((e.metaKey || e.ctrlKey) && e.key === 'f') { e.preventDefault(); document.querySelector<HTMLInputElement>('[data-search-input]')?.focus(); }
    if ((e.metaKey || e.ctrlKey) && e.key === 'r') { e.preventDefault(); handleRefresh(); }
    if (e.key === 'Escape') closeAllModals();
  }

  async function loadDeviceGroups() {
    // Ensure connection is loaded first
    if (!$activeConnection) {
      console.log('[PolicyBrowser] No active connection, ensuring Primary Panorama connection...');
      const connId = await connectionService.ensurePrimaryPanorama();
      if (!connId) {
        console.error('[PolicyBrowser] Failed to ensure Palo Alto connection');
        showToast('No active Palo Alto Panorama connection. Please configure a connection first.', 'error');
        return;
      }
    }
    
    if (loadingDeviceGroups) {
      console.log('[PolicyBrowser] Already loading device groups, skipping...');
      return;
    }
    
    loadingDeviceGroups = true;
    try {
      console.log('[PolicyBrowser] Loading device groups for connection:', $activeConnection?.id);
      
      // Use direct REST API call instead of apiCall to ensure proper endpoint mapping
      const groups = await apiClient.get<string[]>('/api/pa/device-groups');
      
      console.log('[PolicyBrowser] API returned device groups:', { 
        count: groups?.length || 0, 
        groups: groups,
        type: Array.isArray(groups) ? 'array' : typeof groups
      });
      
      // Ensure groups is an array
      if (Array.isArray(groups)) {
        deviceGroups = groups;
        console.log('[PolicyBrowser] Successfully loaded', deviceGroups.length, 'device groups');
      } else {
        console.error('[PolicyBrowser] API returned non-array response:', groups);
        deviceGroups = [];
        showToast('Invalid device groups response format', 'error');
      }
      
      await loadTagObjects();
    } catch (err: any) { 
      console.error('[PolicyBrowser] Failed to load device groups:', err);
      console.error('[PolicyBrowser] Error details:', {
        message: err?.message,
        status: err?.status,
        error: err?.error,
        stack: err?.stack
      });
      
      // Show user-friendly error message
      const errorMsg = err?.message || err?.error || 'Unknown error';
      if (errorMsg.includes('No active Panorama connection')) {
        showToast('No active Panorama connection. Please configure a connection first.', 'error');
      } else if (!errorMsg.includes('timeout')) {
        showToast(`Failed to load device groups: ${errorMsg}`, 'error');
      }
      deviceGroups = [];
    } finally {
      loadingDeviceGroups = false;
      console.log('[PolicyBrowser] loadDeviceGroups completed. Final deviceGroups:', deviceGroups.length);
    }
  }

  async function loadTagObjects() {
    if (!$activeConnection) return;
    try {
      const tags = await apiCall<Array<{ name: string; comment?: string; color?: string }>>('get_tag_objects');
      tagObjects = new Map();
      for (const tag of tags || []) tagObjects.set(tag.name.toLowerCase(), { comment: tag.comment, color: tag.color });
    } catch (err) { console.error('Failed to load tag objects:', err); }
  }

  async function loadRules() {
    if (loading || !selectedDeviceGroup) { if (!selectedDeviceGroup) { rules = []; ruleGroups = []; } return; }
    loading = true; error = null; selectedGroup = null; selectedRules.clear();
    try {
      if (tagObjects.size === 0 && $activeConnection) await loadTagObjects();
      const deviceGroup = selectedDeviceGroup === 'Shared' ? null : selectedDeviceGroup;
      const [fetchedRules, fetchedGroups] = await apiCall<[PolicyRule[], RuleGroup[]]>('get_policy_browser_rules_with_groups', { deviceGroup });
      rules = fetchedRules || []; ruleGroups = fetchedGroups || []; expandedRulebase = null;
      if (selectedRuleName && !rules.some(r => r.name === selectedRuleName)) selectedRuleName = null;
      if (rules.length > 0) expandedRulebase = rules.find(r => r.location)?.location || 'rulebase';
      await Promise.all([loadRuleHitCounts(), loadZoneMapping()]);
      setTimeout(() => enrichRulesWithTrafficData(), 1000);
      showToast(`Loaded ${rules.length} rules`, 'success');
    } catch (err: any) {
      console.error('Failed to load rules:', err);
      error = err?.message || 'Failed to load policy rules'; rules = []; ruleGroups = [];
      if (error) showToast(error, 'error');
    } finally { loading = false; }
  }

  async function loadRuleHitCounts() {
    if (!selectedDeviceGroup || loadingHitCounts) return;
    loadingHitCounts = true;
    try {
      const deviceGroup = selectedDeviceGroup === 'Shared' ? null : selectedDeviceGroup;
      const hitCounts = await apiCall<HitCountData[]>('get_rule_hit_counts', { deviceGroup, vsys: null, timeWindowHours: 24 });
      ruleHitCounts = new Map();
      hitCounts?.forEach(hc => ruleHitCounts.set(hc.rule_name, hc));
    } catch (err) { console.error('Failed to load hit counts:', err); }
    finally { loadingHitCounts = false; }
  }

  async function loadZoneMapping() {
    if (!selectedDeviceGroup) return;
    try {
      const deviceGroup = selectedDeviceGroup === 'Shared' ? null : selectedDeviceGroup;
      zoneMapping = await apiCall<{ zones: ZoneInfo[] }>('get_zone_mapping', { deviceGroup });
    } catch (err) { console.error('Failed to load zone mapping:', err); }
  }

  async function loadRuleLogs(ruleName: string, logType: string = 'traffic', timeWindowHours: number = logTimeRangeHours) {
    try {
      const deviceGroup = selectedDeviceGroup === 'Shared' ? null : selectedDeviceGroup;
      const logs = await apiCall<LogEntry[]>('query_rule_logs', { ruleName, deviceGroup, logType, timeWindowHours, limit: 100 });
      const existingLogs = ruleLogs.get(ruleName) || [];
      const newLogs = [...existingLogs.filter(l => l.log_type !== logType), ...logs.map(l => ({ ...l, log_type: logType }))];
      ruleLogs.set(ruleName, newLogs);
      ruleLogs = new Map(ruleLogs);
    } catch (err) { console.error(`Failed to load ${logType} logs for rule ${ruleName}:`, err); }
  }

  async function enrichRulesWithTrafficData() {
    if (!selectedDeviceGroup || rules.length === 0) return;
    const rulesToEnrich = rules.slice(0, 50);
    for (let i = 0; i < rulesToEnrich.length; i += 5) {
      const batch = rulesToEnrich.slice(i, i + 5);
      await Promise.all(batch.map(async rule => {
        try { await loadRuleLogs(rule.name, 'traffic', 24); await loadRuleLogs(rule.name, 'threat', 24).catch(() => {}); }
        catch (err) { console.warn(`Failed to load logs for rule ${rule.name}`); }
      }));
      if (i + 5 < rulesToEnrich.length) await new Promise(r => setTimeout(r, 300));
    }
  }

  function handleRowClick(e: MouseEvent, rule: PolicyRule) {
    const target = e.target as HTMLElement;
    if (target.closest('button') || target.closest('a') || target.closest('input')) return;
    e.stopPropagation(); e.preventDefault();
    if (e.ctrlKey || e.metaKey) toggleRuleSelection(rule);
    else if (selectedRuleName !== rule.name) selectedRuleName = rule.name;
  }

  function toggleRuleSelection(rule: PolicyRule) {
    if (selectedRules.has(rule.name)) selectedRules.delete(rule.name);
    else selectedRules.add(rule.name);
    selectedRules = new Set(selectedRules);
    showBulkActions = selectedRules.size > 0;
  }

  function selectAllRules() {
    if (selectedRules.size === rules.length) selectedRules.clear();
    else rules.forEach(r => selectedRules.add(r.name));
    selectedRules = new Set(selectedRules);
    showBulkActions = selectedRules.size > 0;
  }

  function clearSelection() { selectedRules.clear(); selectedRules = new Set(selectedRules); showBulkActions = false; }

  function openRuleDetails(rule: PolicyRule) {
    selectedRuleForDetails = rule; selectedRuleName = rule.name; showTopTalkersModal = true;
    loadingTopTalkers = true;
    loadRuleLogs(rule.name, 'traffic', logTimeRangeHours).finally(() => loadingTopTalkers = false);
  }

  function openLogsView(rule: PolicyRule) {
    selectedRuleForDetails = rule; selectedRuleName = rule.name; showLogsModal = true;
    if (!ruleLogs.has(rule.name)) Promise.all([loadRuleLogs(rule.name, 'traffic', logTimeRangeHours), loadRuleLogs(rule.name, 'threat', logTimeRangeHours)]);
  }

  function openZoneMapper(rule: PolicyRule) { selectedRuleForDetails = rule; selectedRuleName = rule.name; showZoneMapper = true; }

  function openRuleCompare() {
    if (selectedRules.size < 2) { showToast('Select at least 2 rules to compare', 'warning'); return; }
    if (selectedRules.size > 5) { showToast('Maximum 5 rules can be compared', 'warning'); return; }
    compareRules = rules.filter(r => selectedRules.has(r.name));
    showRuleCompareModal = true;
  }

  function closeAllModals() { showTopTalkersModal = false; showLogsModal = false; showZoneMapper = false; showRuleCompareModal = false; showColumnSettings = false; showExportMenu = false; showKeyboardShortcuts = false; showAdvancedFilters = false; }

  function exportData(format: 'csv' | 'json') {
    const rulesToExport = selectedRules.size > 0 ? rules.filter(r => selectedRules.has(r.name)) : rules;
    if (format === 'json') {
      const blob = new Blob([JSON.stringify(rulesToExport, null, 2)], { type: 'application/json' });
      downloadBlob(blob, `policy-export-${Date.now()}.json`);
    } else {
      const headers = visibleColumns.map(c => c.label).join(',');
      const rows = rulesToExport.map(rule => visibleColumns.map(c => `"${(getFieldValue(rule, c.id) || '').replace(/"/g, '""')}"`).join(','));
      const blob = new Blob([[headers, ...rows].join('\n')], { type: 'text/csv' });
      downloadBlob(blob, `policy-export-${Date.now()}.csv`);
    }
    showExportMenu = false;
    showToast(`Exported ${rulesToExport.length} rules as ${format.toUpperCase()}`, 'success');
  }

  function downloadBlob(blob: Blob, filename: string) {
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a'); a.href = url; a.download = filename; a.click();
    URL.revokeObjectURL(url);
  }

  async function copySelectedRules() {
    const rulesToCopy = selectedRules.size > 0 ? rules.filter(r => selectedRules.has(r.name)) : [rules.find(r => r.name === selectedRuleName)].filter(Boolean);
    if (rulesToCopy.length === 0) return;
    await navigator.clipboard.writeText(JSON.stringify(rulesToCopy, null, 2));
    showToast(`Copied ${rulesToCopy.length} rule(s) to clipboard`, 'success');
  }

  function toggleColumn(columnId: string) { columns = columns.map(c => c.id === columnId ? { ...c, visible: !c.visible } : c); }
  function toggleAllColumns(visible: boolean) { columns = columns.map(c => ({ ...c, visible })); }
  function applyView(viewId: string) {
    const view = savedViews.find(v => v.id === viewId);
    if (!view) return;
    columns = columns.map(c => ({ ...c, visible: view.columns.includes(c.id) }));
    advancedFilters = [...view.filters]; activeView = viewId;
    showToast(`Applied "${view.name}" view`, 'info');
  }

  function addAdvancedFilter() { advancedFilters = [...advancedFilters, { field: 'name', operator: 'contains', value: '', active: true }]; }
  function removeAdvancedFilter(index: number) { advancedFilters = advancedFilters.filter((_, i) => i !== index); }
  function clearAllFilters() { searchQuery = ''; advancedFilters = []; selectedGroup = null; showToast('All filters cleared', 'info'); }
  function handleSort(columnId: string) { if (sortBy === columnId) sortOrder = sortOrder === 'asc' ? 'desc' : 'asc'; else { sortBy = columnId; sortOrder = 'asc'; } }
  function syncScrollbars() {
    if (tableContainerEl && topScrollbarEl) {
      const topScrollContent = topScrollbarEl.querySelector('.policy-scrollbar-content') as HTMLElement;
      if (topScrollContent) {
        topScrollbarEl.scrollLeft = tableContainerEl.scrollLeft;
        const table = tableContainerEl.querySelector('.policy-table') as HTMLElement;
        if (table) topScrollContent.style.width = table.scrollWidth + 'px';
      }
    }
  }
  function handleRefresh() { loadRules(); }
  function toggleRulebase(location: string) { expandedRulebase = expandedRulebase === location ? null : location; }
  function selectGroup(groupName: string | null) { selectedGroup = selectedGroup === groupName ? null : groupName; }

  function getRuleFieldValue(rule: PolicyRule, field: string): string | undefined {
    const rec = rule as Record<string, any>;
    return rec[field] || undefined;
  }

  function getFieldValue(rule: PolicyRule, field: string): string {
    const map: Record<string, string | undefined> = {
      name: rule.name, description: rule.description, action: rule.action, type: rule.type,
      sourceZone: rule.source_zone, sourceAddress: rule.source_address, user: rule.user,
      destZone: rule.destination_zone, destAddress: rule.destination_address,
      application: rule.application, service: rule.service, tags: rule.tags?.join(', '),
      intelligence: rule.intelligence || rule['intelligence-profile'] || rule.intelligence_profile
    };
    return map[field] || '';
  }

  function formatLocation(location: string): string {
    const map: Record<string, string> = { 'pre-rulebase': 'Pre-Rulebase', 'rulebase': 'Rulebase', 'post-rulebase': 'Post-Rulebase' };
    return map[location] || location;
  }

  function formatHitCount(count: number): string {
    if (count >= 1000000) return `${(count / 1000000).toFixed(1)}M`;
    if (count >= 1000) return `${(count / 1000).toFixed(1)}K`;
    return count.toString();
  }

  function formatTimestamp(timestamp: string | undefined): string {
    if (!timestamp) return '-';
    try { return new Date(timestamp).toLocaleString(); } catch { return timestamp; }
  }

  function getActionBadgeColor(action: string | null | undefined): string {
    if (!action) return 'bg-slate-500/20 border-slate-500/30 text-slate-400';
    if (action.toLowerCase() === 'allow') return 'bg-emerald-500/20 border-emerald-500/30 text-emerald-400';
    if (action.toLowerCase() === 'deny') return 'bg-red-500/20 border-red-500/30 text-red-400';
    if (action.toLowerCase() === 'drop') return 'bg-orange-500/20 border-orange-500/30 text-orange-400';
    return 'bg-slate-500/20 border-slate-500/30 text-slate-400';
  }

  function getTagColor(tag: string): string {
    const tagObj = tagObjects.get(tag.toLowerCase());
    if (tagObj?.color) {
      const badgeClasses = getTagBadgeClasses(tagObj.color.trim());
      if (badgeClasses?.trim()) return badgeClasses;
      return `custom-color:${getColorValue(tagObj.color.trim())}`;
    }
    const colors = ['bg-blue-500/20 border-blue-500/30 text-blue-400', 'bg-purple-500/20 border-purple-500/30 text-purple-400', 'bg-cyan-500/20 border-cyan-500/30 text-cyan-400'];
    return colors[tag.split('').reduce((acc, char) => acc + char.charCodeAt(0), 0) % colors.length];
  }

  function getGroupColor(groupName: string): string {
    const colors = ['bg-slate-500/40', 'bg-red-500/40', 'bg-emerald-500/40', 'bg-blue-500/40', 'bg-purple-500/40', 'bg-cyan-500/40'];
    return colors[groupName.split('').reduce((acc, char) => acc + char.charCodeAt(0), 0) % colors.length];
  }

  function getRuleHitCount(ruleName: string): HitCountData | null { return ruleHitCounts.get(ruleName) || null; }

  function getTrafficLogs(ruleName: string): LogEntry[] {
    return (ruleLogs.get(ruleName) || []).filter(l => l.log_type === 'traffic')
      .sort((a, b) => new Date(b.receive_time || b.time_generated || b.timestamp || '').getTime() - new Date(a.receive_time || a.time_generated || a.timestamp || '').getTime());
  }

  function getThreatLogs(ruleName: string): LogEntry[] { return (ruleLogs.get(ruleName) || []).filter(l => l.log_type === 'threat'); }

  function getTopUsersAndApps(ruleName: string, limit: number = 10) {
    const trafficLogs = getTrafficLogs(ruleName);
    const userCounts = new Map<string, number>();
    const appCounts = new Map<string, number>();
    
    trafficLogs.forEach(log => {
      const user = log.srcuser || log.src_user || log.username || log.user_name || log.user || null;
      if (user && typeof user === 'string' && user !== 'N/A' && user !== '-') userCounts.set(user, (userCounts.get(user) || 0) + 1);
      const app = log.application || log.app || log.app_id || null;
      if (app && app !== 'N/A' && app !== '-' && app !== 'any') appCounts.set(app, (appCounts.get(app) || 0) + 1);
    });
    
    return {
      topUsers: Array.from(userCounts.entries()).map(([user, count]) => ({ user, count })).sort((a, b) => b.count - a.count).slice(0, limit),
      topApps: Array.from(appCounts.entries()).map(([app, count]) => ({ app, count })).sort((a, b) => b.count - a.count).slice(0, limit)
    };
  }

  function showToast(message: string, type: 'success' | 'error' | 'info' | 'warning') {
    const id = Math.random().toString(36).substr(2, 9);
    toasts = [...toasts, { id, message, type }];
    setTimeout(() => { toasts = toasts.filter(t => t.id !== id); }, 4000);
  }
</script>

<!-- Main Layout -->
<div class="policy-browser flex flex-col h-full bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950 text-slate-100 overflow-hidden" class:fullscreen={fullscreenMode}>
  <header class="flex-shrink-0 border-b border-slate-700/50 bg-slate-900/80 backdrop-blur-sm">
    <div class="px-6 py-4">
      <div class="flex items-center justify-between mb-4">
        <div class="flex items-center gap-4">
          <div class="flex items-center gap-3">
            <div class="w-10 h-10 rounded-xl bg-gradient-to-br from-cyan-500 to-blue-600 flex items-center justify-center shadow-lg shadow-cyan-500/20">
              <Shield class="w-5 h-5 text-white" />
            </div>
            <div>
              <h1 class="text-xl font-bold bg-gradient-to-r from-white to-slate-300 bg-clip-text text-transparent">Policy Browser</h1>
              <p class="text-xs text-slate-400">{#if selectedDeviceGroup}{selectedDeviceGroup} • {totalRules} rules{:else}Select a device group{/if}</p>
            </div>
          </div>
        </div>

        <div class="flex items-center gap-2">
          <button on:click={() => showKeyboardShortcuts = !showKeyboardShortcuts} class="p-2 rounded-lg hover:bg-slate-700/50 text-slate-400 hover:text-slate-200" title="Shortcuts"><Keyboard class="w-4 h-4" /></button>
          <button on:click={() => fullscreenMode = !fullscreenMode} class="p-2 rounded-lg hover:bg-slate-700/50 text-slate-400 hover:text-slate-200">{#if fullscreenMode}<Minimize2 class="w-4 h-4" />{:else}<Maximize2 class="w-4 h-4" />{/if}</button>
          <button on:click={() => showColumnSettings = !showColumnSettings} class="p-2 rounded-lg hover:bg-slate-700/50 text-slate-400 hover:text-slate-200"><Columns class="w-4 h-4" /></button>
          <div class="relative">
            <button on:click={() => showExportMenu = !showExportMenu} disabled={rules.length === 0} class="p-2 rounded-lg hover:bg-slate-700/50 text-slate-400 hover:text-slate-200 disabled:opacity-50"><Download class="w-4 h-4" /></button>
            {#if showExportMenu}
              <div class="absolute right-0 top-full mt-2 w-48 bg-slate-800 border border-slate-700 rounded-xl shadow-xl z-50" transition:fly={{ y: -10, duration: 200 }}>
                <button on:click={() => exportData('json')} class="w-full px-4 py-3 text-left text-sm hover:bg-slate-700/50 flex items-center gap-3"><FileJson class="w-4 h-4 text-cyan-400" />Export JSON</button>
                <button on:click={() => exportData('csv')} class="w-full px-4 py-3 text-left text-sm hover:bg-slate-700/50 flex items-center gap-3"><FileSpreadsheet class="w-4 h-4 text-emerald-400" />Export CSV</button>
              </div>
            {/if}
          </div>
          <button on:click={handleRefresh} disabled={loading || !selectedDeviceGroup} class="px-4 py-2 bg-cyan-500/20 hover:bg-cyan-500/30 border border-cyan-500/30 rounded-lg disabled:opacity-50 flex items-center gap-2 text-cyan-300">
            <RefreshCw class="w-4 h-4 {loading ? 'animate-spin' : ''}" /><span class="text-sm font-medium">Refresh</span>
          </button>
        </div>
      </div>

      <div class="flex items-end gap-4">
        <div class="w-64">
          <label for="device-group-select" class="block text-xs font-medium text-slate-400 mb-1.5">Device Group</label>
          <select id="device-group-select" bind:value={selectedDeviceGroup} on:change={() => { error = null; if (selectedDeviceGroup) loadRules(); else { rules = []; ruleGroups = []; }}} class="w-full px-3 py-2 bg-slate-800/50 border border-slate-700 rounded-lg text-slate-100 text-sm focus:outline-none focus:ring-2 focus:ring-cyan-500/50">
            <option value="">Select Device Group...</option>
            <option value="Shared">Shared</option>
            {#each deviceGroups as group}<option value={group}>{group}</option>{/each}
          </select>
        </div>

        <div class="flex-1 max-w-md">
          <label for="search-input" class="block text-xs font-medium text-slate-400 mb-1.5">Search</label>
          <div class="relative">
            <Search class="absolute left-3 top-1/2 transform -translate-y-1/2 w-4 h-4 text-slate-500" />
            <input id="search-input" type="text" bind:value={searchQuery} data-search-input placeholder="Search... (⌘F)" class="w-full pl-10 pr-4 py-2 bg-slate-800/50 border border-slate-700 rounded-lg text-slate-100 text-sm placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-cyan-500/50" />
            {#if searchQuery}<button on:click={() => searchQuery = ''} class="absolute right-3 top-1/2 transform -translate-y-1/2 text-slate-500 hover:text-slate-300"><X class="w-4 h-4" /></button>{/if}
          </div>
        </div>

        <button on:click={() => showAdvancedFilters = !showAdvancedFilters} class="px-3 py-2 rounded-lg border flex items-center gap-2 text-sm {activeFilterCount > 0 ? 'bg-cyan-500/20 border-cyan-500/50 text-cyan-300' : 'bg-slate-800/50 border-slate-700 text-slate-400 hover:text-slate-200'}">
          <Filter class="w-4 h-4" /><span>Filters</span>
          {#if activeFilterCount > 0}<span class="px-1.5 py-0.5 bg-cyan-500 text-white text-xs rounded-full">{activeFilterCount}</span>{/if}
        </button>

        <select bind:value={activeView} on:change={() => applyView(activeView)} class="px-3 py-2 bg-slate-800/50 border border-slate-700 rounded-lg text-slate-100 text-sm focus:outline-none focus:ring-2 focus:ring-cyan-500/50">
          {#each savedViews as view}<option value={view.id}>{view.name}</option>{/each}
        </select>
      </div>

      {#if showAdvancedFilters}
        <div class="mt-4 p-4 bg-slate-800/30 rounded-xl border border-slate-700/50" transition:slide={{ duration: 200 }}>
          <div class="flex items-center justify-between mb-3">
            <h3 class="text-sm font-medium text-slate-300">Advanced Filters</h3>
            <div class="flex items-center gap-2">
              <button on:click={clearAllFilters} class="text-xs text-slate-400 hover:text-slate-200">Clear all</button>
              <button on:click={addAdvancedFilter} class="px-2 py-1 text-xs bg-cyan-500/20 hover:bg-cyan-500/30 text-cyan-300 rounded">+ Add Filter</button>
            </div>
          </div>
          {#if advancedFilters.length === 0}
            <p class="text-sm text-slate-500 text-center py-4">No filters added.</p>
          {:else}
            <div class="space-y-2">
              {#each advancedFilters as filter, i}
                <div class="flex items-center gap-2" transition:fade={{ duration: 150 }}>
                  <input type="checkbox" bind:checked={filter.active} class="rounded border-slate-600 bg-slate-700 text-cyan-500" />
                  <select bind:value={filter.field} class="px-2 py-1 bg-slate-700 border border-slate-600 rounded text-sm text-slate-200">
                    {#each columns.filter(c => c.filterable) as col}<option value={col.id}>{col.label}</option>{/each}
                  </select>
                  <select bind:value={filter.operator} class="px-2 py-1 bg-slate-700 border border-slate-600 rounded text-sm text-slate-200">
                    <option value="contains">Contains</option><option value="equals">Equals</option>
                  </select>
                  <input type="text" bind:value={filter.value} placeholder="Value..." class="flex-1 px-2 py-1 bg-slate-700 border border-slate-600 rounded text-sm text-slate-200" />
                  <button on:click={() => removeAdvancedFilter(i)} class="p-1 text-slate-500 hover:text-red-400"><X class="w-4 h-4" /></button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>

    {#if showStatsDashboard && selectedDeviceGroup && rules.length > 0}
      <div class="px-6 pb-4" transition:slide={{ duration: 200 }}>
        <div class="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-8 gap-3">
          <div class="stat-card"><div class="flex items-center justify-between"><Layers class="w-4 h-4 text-slate-400" /><span class="text-lg font-bold text-white">{totalRules}</span></div><p class="text-xs text-slate-500 mt-1">Total</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><ShieldCheck class="w-4 h-4 text-emerald-400" /><span class="text-lg font-bold text-emerald-400">{allowRules}</span></div><p class="text-xs text-slate-500 mt-1">Allow</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><ShieldX class="w-4 h-4 text-red-400" /><span class="text-lg font-bold text-red-400">{denyRules}</span></div><p class="text-xs text-slate-500 mt-1">Deny</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><ShieldAlert class="w-4 h-4 text-orange-400" /><span class="text-lg font-bold text-orange-400">{dropRules}</span></div><p class="text-xs text-slate-500 mt-1">Drop</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><TrendingUp class="w-4 h-4 text-cyan-400" /><span class="text-lg font-bold text-cyan-400">{rulesWithHits}</span></div><p class="text-xs text-slate-500 mt-1">Active</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><TrendingDown class="w-4 h-4 text-yellow-400" /><span class="text-lg font-bold text-yellow-400">{unusedRules}</span></div><p class="text-xs text-slate-500 mt-1">Unused</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><Minus class="w-4 h-4 text-slate-500" /><span class="text-lg font-bold text-slate-400">{disabledRules}</span></div><p class="text-xs text-slate-500 mt-1">Disabled</p></div>
          <div class="stat-card"><div class="flex items-center justify-between"><AlertTriangle class="w-4 h-4 text-red-400" /><span class="text-lg font-bold text-red-400">{rulesWithThreats}</span></div><p class="text-xs text-slate-500 mt-1">Threats</p></div>
        </div>
      </div>
    {/if}
  </header>

  {#if showBulkActions && selectedRules.size > 0}
    <div class="flex-shrink-0 px-6 py-3 bg-cyan-500/10 border-b border-cyan-500/30" transition:slide>
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-4">
          <span class="text-sm text-cyan-300"><strong>{selectedRules.size}</strong> selected</span>
          <button on:click={clearSelection} class="text-xs text-slate-400 hover:text-slate-200">Clear</button>
        </div>
        <div class="flex items-center gap-2">
          <button on:click={copySelectedRules} class="px-3 py-1.5 text-sm bg-slate-700 hover:bg-slate-600 rounded-lg flex items-center gap-2"><Copy class="w-3.5 h-3.5" />Copy</button>
          <button on:click={openRuleCompare} disabled={selectedRules.size < 2 || selectedRules.size > 5} class="px-3 py-1.5 text-sm bg-slate-700 hover:bg-slate-600 rounded-lg flex items-center gap-2 disabled:opacity-50"><ArrowUpDown class="w-3.5 h-3.5" />Compare</button>
          <button on:click={() => exportData('json')} class="px-3 py-1.5 text-sm bg-slate-700 hover:bg-slate-600 rounded-lg flex items-center gap-2"><Download class="w-3.5 h-3.5" />Export</button>
        </div>
      </div>
    </div>
  {/if}

  <div class="flex-1 overflow-hidden flex">
    {#if selectedDeviceGroup && ruleGroups.length > 0 && !sidebarCollapsed}
      <aside class="w-64 flex-shrink-0 border-r border-slate-700/50 bg-slate-900/50 overflow-hidden flex flex-col" transition:fly={{ x: -256, duration: 200 }}>
        <div class="p-4 border-b border-slate-700/50 flex items-center justify-between">
          <h2 class="text-sm font-semibold text-slate-200">Rule Groups</h2>
          <button on:click={() => sidebarCollapsed = true} class="p-1 rounded hover:bg-slate-700/50 text-slate-500 hover:text-slate-300"><PanelLeftClose class="w-4 h-4" /></button>
        </div>
        <div class="p-2 border-b border-slate-700/50">
          <div class="relative">
            <Search class="absolute left-2 top-1/2 transform -translate-y-1/2 w-4 h-4 text-slate-500" />
            <input
              type="text"
              bind:value={groupSearchQuery}
              placeholder="Search groups..."
              class="w-full pl-8 pr-3 py-2 bg-slate-800/50 border border-slate-700 rounded-lg text-slate-100 text-sm focus:outline-none focus:ring-2 focus:ring-cyan-500/50"
            />
          </div>
        </div>
        <div class="flex-1 overflow-y-auto p-2 space-y-1">
          {#each filteredRuleGroups as group}
            {@const isSelected = selectedGroup === group.name}
            <button on:click={() => selectGroup(group.name)} class="w-full text-left p-3 rounded-lg transition-all {isSelected ? 'bg-cyan-500/20 border border-cyan-500/30' : 'hover:bg-slate-800/50 border border-transparent'}">
              <div class="flex items-center gap-2 mb-1">
                <div class="w-2.5 h-2.5 rounded-full {getGroupColor(group.name)}"></div>
                <span class="text-sm font-medium text-slate-200 truncate flex-1">{group.name}</span>
                <span class="text-xs text-slate-500">{group.count}</span>
              </div>
              <div class="text-xs text-slate-500 ml-4.5">Position {group.min_position}-{group.max_position}</div>
            </button>
          {/each}
        </div>
      </aside>
    {:else if selectedDeviceGroup && sidebarCollapsed}
      <button on:click={() => sidebarCollapsed = false} class="flex-shrink-0 w-10 border-r border-slate-700/50 bg-slate-900/50 hover:bg-slate-800/50 flex items-center justify-center" title="Show groups">
        <PanelLeft class="w-4 h-4 text-slate-500" />
      </button>
    {/if}

    <main class="flex-1 overflow-hidden flex flex-col">
      {#if error}
        <div class="m-4 p-4 bg-red-500/10 border border-red-500/30 rounded-xl flex items-start gap-3">
          <AlertCircle class="w-5 h-5 text-red-400 flex-shrink-0 mt-0.5" />
          <div><p class="text-sm font-medium text-red-300">{error}</p></div>
        </div>
      {/if}

      {#if loading}
        <div class="flex-1 flex items-center justify-center">
          <div class="text-center">
            <div class="relative w-16 h-16 mx-auto mb-4">
              <div class="absolute inset-0 rounded-full border-4 border-slate-700"></div>
              <div class="absolute inset-0 rounded-full border-4 border-cyan-500 border-t-transparent animate-spin"></div>
            </div>
            <p class="text-slate-400 text-sm">Loading policy rules...</p>
          </div>
        </div>
      {:else if !selectedDeviceGroup}
        <div class="flex-1 flex items-center justify-center">
          <div class="text-center max-w-md">
            <div class="w-20 h-20 mx-auto mb-6 rounded-2xl bg-slate-800/50 border border-slate-700 flex items-center justify-center"><Filter class="w-10 h-10 text-slate-600" /></div>
            <h2 class="text-xl font-semibold text-slate-200 mb-2">Select a Device Group</h2>
            <p class="text-slate-400 text-sm">Choose a device group to browse security policy rules.</p>
          </div>
        </div>
      {:else if rules.length === 0 && !error}
        <div class="flex-1 flex items-center justify-center">
          <div class="text-center max-w-md">
            <div class="w-20 h-20 mx-auto mb-6 rounded-2xl bg-slate-800/50 border border-slate-700 flex items-center justify-center"><FileText class="w-10 h-10 text-slate-600" /></div>
            <h2 class="text-xl font-semibold text-slate-200 mb-2">No Rules Found</h2>
            <p class="text-slate-400 text-sm">No rules found for <strong>{selectedDeviceGroup}</strong>.</p>
          </div>
        </div>
      {:else}
        <div class="flex-1 flex flex-col overflow-hidden p-3 gap-3">
          {#each Object.entries(groupedRules) as [location, locationRules]}
            {#if locationRules.length > 0}
              <div class="flex flex-col border border-slate-700/50 rounded-xl overflow-hidden bg-slate-900/30 {expandedRulebase === location ? 'flex-1 min-h-0' : 'flex-shrink-0'}">
                <button on:click={() => toggleRulebase(location)} class="flex-shrink-0 px-4 py-3 bg-slate-800/50 hover:bg-slate-800/80 flex items-center justify-between">
                  <div class="flex items-center gap-3">
                    {#if expandedRulebase === location}<ChevronUp class="w-5 h-5 text-slate-400" />{:else}<ChevronDown class="w-5 h-5 text-slate-400" />{/if}
                    <h2 class="text-base font-semibold text-slate-100">{formatLocation(location)}</h2>
                    <span class="px-2 py-0.5 text-xs bg-slate-700 text-slate-300 rounded-full">{locationRules.length}</span>
                  </div>
                </button>
                {#if expandedRulebase === location}
                  <div class="flex-1 overflow-auto" bind:this={tableContainerEl}>
                    <table class="policy-table w-full min-w-max">
                      <thead class="bg-slate-800/80 border-b border-slate-700 sticky top-0 z-10">
                        <tr>
                          <th class="w-10 px-3 py-3"><input type="checkbox" checked={selectedRules.size === rules.length && rules.length > 0} on:change={selectAllRules} class="rounded border-slate-600 bg-slate-700 text-cyan-500" /></th>
                          {#each visibleColumns as col}
                            <th class="px-4 py-3 text-left text-xs font-medium text-slate-400 uppercase tracking-wider whitespace-nowrap">
                              {#if col.sortable}<button on:click={() => handleSort(col.id)} class="flex items-center gap-1 hover:text-slate-200">{col.label}{#if sortBy === col.id}{#if sortOrder === 'asc'}<ChevronUp class="w-3 h-3" />{:else}<ChevronDown class="w-3 h-3" />{/if}{/if}</button>{:else}{col.label}{/if}
                            </th>
                          {/each}
                        </tr>
                      </thead>
                      <tbody>
                        {#each locationRules as rule, index (`${location}-${rule.name}-${index}`)}
                          {@const hitData = getRuleHitCount(rule.name)}
                          {@const threatLogs = getThreatLogs(rule.name)}
                          {@const isSelected = selectedRuleName === rule.name}
                          {@const isChecked = selectedRules.has(rule.name)}
                          {@const topData = getTopUsersAndApps(rule.name, 3)}
                          {@const trafficLogs = getTrafficLogs(rule.name)}
                          <tr class="border-b border-slate-700/30 cursor-pointer {isSelected ? 'bg-cyan-500/10 ring-1 ring-cyan-500/50' : ''} {isChecked ? 'bg-cyan-500/5' : ''} hover:bg-slate-800/50" on:click={(e) => handleRowClick(e, rule)} role="button" tabindex="0">
                            <td class="w-10 px-3 py-3"><input type="checkbox" checked={isChecked} on:click|stopPropagation on:change={() => toggleRuleSelection(rule)} class="rounded border-slate-600 bg-slate-700 text-cyan-500" /></td>
                            {#each visibleColumns as col}
                              <td class="px-4 py-3 text-sm">
                                {#if col.id === 'name'}
                                  <div class="flex items-center gap-2">{#if rule.disabled}<Lock class="w-3.5 h-3.5 text-slate-500" />{/if}<span class="font-medium text-slate-100">{rule.name || '-'}</span></div>
                                {:else if col.id === 'description'}
                                  <span class="text-slate-300">{rule.description || '-'}</span>
                                {:else if col.id === 'action'}
                                  <span class="inline-flex px-2 py-1 text-xs font-medium rounded border {getActionBadgeColor(rule.action)}">{rule.action || '-'}</span>
                                {:else if col.id === 'intelligence'}
                                  <div class="flex flex-col gap-1.5">
                                    {#if rule.intelligence || rule['intelligence-profile'] || rule.intelligence_profile}
                                      <span class="inline-flex px-2 py-1 text-xs rounded border border-purple-500/30 bg-purple-500/20 text-purple-300">{rule.intelligence || rule['intelligence-profile'] || rule.intelligence_profile}</span>
                                    {:else}<span class="text-slate-500 text-xs">-</span>{/if}
                                    <div class="flex items-center gap-1">
                                      <button on:click|stopPropagation={() => openRuleDetails(rule)} class="p-1 hover:bg-slate-700/50 rounded" title="Top Talkers"><Users class="w-3.5 h-3.5 text-cyan-400" /></button>
                                      <button on:click|stopPropagation={() => openLogsView(rule)} class="p-1 hover:bg-slate-700/50 rounded" title="Logs"><Activity class="w-3.5 h-3.5 text-blue-400" /></button>
                                      <button on:click|stopPropagation={() => openZoneMapper(rule)} class="p-1 hover:bg-slate-700/50 rounded" title="Zones"><MapIcon class="w-3.5 h-3.5 text-emerald-400" /></button>
                                    </div>
                                  </div>
                                {:else if col.id === 'tags'}
                                  <div class="flex flex-wrap gap-1 max-w-[200px]">
                                    {#if rule.tags && rule.tags.length > 0}
                                      {#each rule.tags.slice(0, 3) as tag}
                                        {@const tagColor = getTagColor(tag)}
                                        {@const isCustomColor = tagColor.startsWith('custom-color:')}
                                        {@const hexColor = isCustomColor ? tagColor.split(':')[1] : null}
                                        {#if isCustomColor && hexColor}<span class="px-2 py-0.5 text-xs rounded border font-medium" style="background-color: {hexColor}20; border-color: {hexColor}40; color: {hexColor}">{tag}</span>
                                        {:else}<span class="px-2 py-0.5 text-xs rounded border {tagColor}">{tag}</span>{/if}
                                      {/each}
                                      {#if rule.tags.length > 3}<span class="px-2 py-0.5 text-xs text-slate-500 bg-slate-700/50 rounded">+{rule.tags.length - 3}</span>{/if}
                                    {:else}<span class="text-slate-500">-</span>{/if}
                                  </div>
                                {:else if col.id === 'hitCount'}
                                  <div class="flex flex-col"><span class="font-medium text-slate-100">{hitData ? formatHitCount(hitData.hit_count) : '-'}</span>{#if hitData?.hit_count === 0}<span class="text-xs text-yellow-500">Unused</span>{/if}</div>
                                {:else if col.id === 'topUsers'}
                                  {#if topData.topUsers.length > 0}<div class="flex flex-col gap-0.5">{#each topData.topUsers.slice(0, 2) as {user, count}}<span class="text-xs text-slate-300 truncate max-w-[120px]">{user} <span class="text-slate-500">({count})</span></span>{/each}</div>{:else}<span class="text-slate-500">-</span>{/if}
                                {:else if col.id === 'topApps'}
                                  {#if topData.topApps.length > 0}<div class="flex flex-col gap-0.5">{#each topData.topApps.slice(0, 2) as {app, count}}<span class="text-xs text-slate-300 truncate max-w-[120px]">{app} <span class="text-slate-500">({count})</span></span>{/each}</div>{:else}<span class="text-slate-500">-</span>{/if}
                                {:else if col.id === 'lastSeen'}
                                  {#if trafficLogs[0]}<span class="text-xs text-slate-300">{formatTimestamp(trafficLogs[0].receive_time || trafficLogs[0].time_generated)}</span>{:else}<span class="text-slate-500">-</span>{/if}
                                {:else if col.id === 'threats'}
                                  {#if threatLogs.length > 0}<div class="flex items-center gap-1.5"><AlertTriangle class="w-4 h-4 text-red-400" /><span class="text-sm font-medium text-red-400">{threatLogs.length}</span></div>{:else}<span class="text-slate-500">-</span>{/if}
                                {:else}<span class="text-slate-300">{getFieldValue(rule, col.id) || '-'}</span>{/if}
                              </td>
                            {/each}
                          </tr>
                        {/each}
                      </tbody>
                    </table>
                  </div>
                {/if}
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </main>
  </div>

  <!-- Toasts -->
  <div class="fixed bottom-4 right-4 z-50 space-y-2">
    {#each toasts as toast (toast.id)}
      <div class="px-4 py-3 rounded-lg shadow-lg flex items-center gap-3 min-w-[280px] {toast.type === 'success' ? 'bg-emerald-500/20 border border-emerald-500/30 text-emerald-300' : ''} {toast.type === 'error' ? 'bg-red-500/20 border border-red-500/30 text-red-300' : ''} {toast.type === 'warning' ? 'bg-yellow-500/20 border border-yellow-500/30 text-yellow-300' : ''} {toast.type === 'info' ? 'bg-cyan-500/20 border border-cyan-500/30 text-cyan-300' : ''}" transition:fly={{ x: 100, duration: 300 }}>
        {#if toast.type === 'success'}<Check class="w-4 h-4" />{:else if toast.type === 'error'}<AlertCircle class="w-4 h-4" />{:else if toast.type === 'warning'}<AlertTriangle class="w-4 h-4" />{:else if toast.type === 'info'}<Info class="w-4 h-4" />{/if}
        <span class="text-sm">{toast.message}</span>
      </div>
    {/each}
  </div>

  <!-- Column Settings Modal -->
  {#if showColumnSettings}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50" 
      role="button"
      tabindex="0"
      aria-label="Close column settings"
      on:click={() => showColumnSettings = false}
      on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showColumnSettings = false; } }}
    >
      <div class="bg-slate-900 border border-slate-700 rounded-2xl shadow-2xl max-w-lg w-full m-4 overflow-hidden" on:click|stopPropagation role="presentation" tabindex="-1" transition:scale={{ start: 0.95, duration: 200 }}>
        <div class="flex items-center justify-between p-5 border-b border-slate-700"><h2 class="text-lg font-semibold text-white">Column Settings</h2><button on:click={() => showColumnSettings = false} class="p-1.5 hover:bg-slate-700 rounded-lg"><X class="w-5 h-5 text-slate-400" /></button></div>
        <div class="p-5 max-h-[60vh] overflow-y-auto">
          <div class="flex items-center gap-2 mb-4"><button on:click={() => toggleAllColumns(true)} class="text-xs text-cyan-400 hover:text-cyan-300">Show all</button><span class="text-slate-600">|</span><button on:click={() => toggleAllColumns(false)} class="text-xs text-cyan-400 hover:text-cyan-300">Hide all</button></div>
          {#each columns as col}
            <label class="flex items-center gap-3 p-2 rounded-lg hover:bg-slate-800/50 cursor-pointer"><input type="checkbox" checked={col.visible} on:change={() => toggleColumn(col.id)} class="rounded border-slate-600 bg-slate-700 text-cyan-500" /><span class="text-sm text-slate-200">{col.label}</span></label>
          {/each}
        </div>
      </div>
    </div>
  {/if}

  <!-- Keyboard Shortcuts Modal -->
  {#if showKeyboardShortcuts}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50" 
      role="button"
      tabindex="0"
      aria-label="Close keyboard shortcuts"
      on:click={() => showKeyboardShortcuts = false}
      on:keydown={(e) => { if (e.key === 'Escape') { showKeyboardShortcuts = false; } }}
    >
      <div class="bg-slate-900 border border-slate-700 rounded-2xl shadow-2xl max-w-md w-full m-4" on:click|stopPropagation role="presentation" tabindex="-1" transition:scale={{ start: 0.95, duration: 200 }}>
        <div class="flex items-center justify-between p-5 border-b border-slate-700"><h2 class="text-lg font-semibold text-white">Keyboard Shortcuts</h2><button on:click={() => showKeyboardShortcuts = false} class="p-1.5 hover:bg-slate-700 rounded-lg"><X class="w-5 h-5 text-slate-400" /></button></div>
        <div class="p-5 space-y-3">
          {#each [{ keys: '⌘/Ctrl + F', action: 'Focus search' },{ keys: '⌘/Ctrl + R', action: 'Refresh rules' },{ keys: 'Escape', action: 'Close modals' }] as shortcut}
            <div class="flex items-center justify-between"><span class="text-sm text-slate-300">{shortcut.action}</span><kbd class="px-2 py-1 bg-slate-800 border border-slate-600 rounded text-xs text-slate-400 font-mono">{shortcut.keys}</kbd></div>
          {/each}
        </div>
      </div>
    </div>
  {/if}

  <!-- Top Talkers Modal -->
  {#if showTopTalkersModal && selectedRuleForDetails}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50" 
      role="button"
      tabindex="0"
      aria-label="Close top talkers modal"
      on:click={() => showTopTalkersModal = false}
      on:keydown={(e) => { if (e.key === 'Escape') { showTopTalkersModal = false; } }}
    >
      <div class="bg-slate-900 border border-slate-700 rounded-2xl shadow-2xl max-w-4xl w-full m-4 max-h-[90vh] overflow-hidden flex flex-col" on:click|stopPropagation role="presentation" tabindex="-1" transition:scale={{ start: 0.95, duration: 200 }}>
        <div class="flex items-center justify-between p-5 border-b border-slate-700">
          <div><h2 class="text-lg font-semibold text-white">Top Talkers: {selectedRuleForDetails.name}</h2><p class="text-xs text-slate-400 mt-1">App-ID and User-ID correlation</p></div>
          <div class="flex items-center gap-3">
            <select bind:value={logTimeRangeHours} on:change={() => { if (selectedRuleForDetails) { loadingTopTalkers = true; loadRuleLogs(selectedRuleForDetails.name, 'traffic', logTimeRangeHours).finally(() => loadingTopTalkers = false); }}} class="px-3 py-1.5 text-sm bg-slate-800 border border-slate-600 rounded-lg text-slate-200">
              <option value={1}>1 hour</option><option value={24}>24 hours</option><option value={168}>7 days</option>
            </select>
            <button on:click={() => showTopTalkersModal = false} class="p-1.5 hover:bg-slate-700 rounded-lg"><X class="w-5 h-5 text-slate-400" /></button>
          </div>
        </div>
        <div class="flex-1 overflow-y-auto p-5">
          {#if loadingTopTalkers}
            <div class="text-center py-12"><RefreshCw class="w-10 h-10 text-cyan-500 animate-spin mx-auto mb-4" /><p class="text-slate-400">Loading...</p></div>
          {:else}
            {@const topData = getTopUsersAndApps(selectedRuleForDetails.name, 10)}
            <div class="space-y-6">
              {#if topData.topUsers.length > 0}
                <div><h3 class="text-sm font-semibold text-slate-200 mb-3 flex items-center gap-2"><Users class="w-4 h-4 text-cyan-400" />Top Users</h3><div class="space-y-2">{#each topData.topUsers as {user, count}, i}<div class="flex items-center gap-3 p-3 bg-slate-800/30 rounded-lg border border-slate-700/50"><span class="text-slate-500 font-medium w-6">#{i + 1}</span><span class="flex-1 text-slate-200 font-medium">{user}</span><span class="text-xs text-cyan-400 bg-cyan-500/20 px-2 py-1 rounded">{count}</span></div>{/each}</div></div>
              {:else}<div class="p-4 bg-slate-800/30 rounded-lg text-center"><p class="text-sm text-slate-400">No User-ID data</p></div>{/if}
              {#if topData.topApps.length > 0}
                <div><h3 class="text-sm font-semibold text-slate-200 mb-3 flex items-center gap-2"><Globe class="w-4 h-4 text-emerald-400" />Top Apps</h3><div class="space-y-2">{#each topData.topApps as {app, count}, i}<div class="flex items-center gap-3 p-3 bg-slate-800/30 rounded-lg border border-slate-700/50"><span class="text-slate-500 font-medium w-6">#{i + 1}</span><span class="flex-1 text-slate-200 font-medium">{app}</span><span class="text-xs text-emerald-400 bg-emerald-500/20 px-2 py-1 rounded">{count}</span></div>{/each}</div></div>
              {:else}<div class="p-4 bg-slate-800/30 rounded-lg text-center"><p class="text-sm text-slate-400">No App-ID data</p></div>{/if}
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Zone Mapper Modal -->
  {#if showZoneMapper && selectedRuleForDetails && zoneMapping}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50" 
      role="button"
      tabindex="0"
      aria-label="Close zone mapper modal"
      on:click={() => showZoneMapper = false}
      on:keydown={(e) => { if (e.key === 'Escape') { showZoneMapper = false; } }}
    >
      <div class="bg-slate-900 border border-slate-700 rounded-2xl shadow-2xl max-w-3xl w-full m-4 max-h-[90vh] overflow-hidden flex flex-col" on:click|stopPropagation role="presentation" tabindex="-1" transition:scale={{ start: 0.95, duration: 200 }}>
        <div class="flex items-center justify-between p-5 border-b border-slate-700"><h2 class="text-lg font-semibold text-white">Zone Mapper: {selectedRuleForDetails.name}</h2><button on:click={() => showZoneMapper = false} class="p-1.5 hover:bg-slate-700 rounded-lg"><X class="w-5 h-5 text-slate-400" /></button></div>
        <div class="flex-1 overflow-y-auto p-5">
          <div class="p-6 bg-slate-800/30 rounded-xl border border-slate-700/50 mb-6">
            <h3 class="text-sm font-semibold text-slate-200 mb-4">Traffic Flow</h3>
            <div class="flex items-center justify-between">
              <div class="text-center"><div class="w-16 h-16 mx-auto mb-2 rounded-xl bg-cyan-500/20 border border-cyan-500/30 flex items-center justify-center"><Server class="w-8 h-8 text-cyan-400" /></div><p class="text-xs text-slate-400">Source</p><p class="text-sm font-medium text-slate-200">{selectedRuleForDetails.source_zone || 'Any'}</p></div>
              <div class="flex-1 flex items-center justify-center px-4"><div class="w-full h-0.5 bg-gradient-to-r from-cyan-500 to-emerald-500 relative"><ChevronRight class="absolute right-0 top-1/2 -translate-y-1/2 w-5 h-5 text-emerald-400" /></div></div>
              <div class="text-center"><div class="w-16 h-16 mx-auto mb-2 rounded-xl bg-emerald-500/20 border border-emerald-500/30 flex items-center justify-center"><Network class="w-8 h-8 text-emerald-400" /></div><p class="text-xs text-slate-400">Destination</p><p class="text-sm font-medium text-slate-200">{selectedRuleForDetails.destination_zone || 'Any'}</p></div>
            </div>
          </div>
          {#if zoneMapping.zones}
            <h3 class="text-sm font-semibold text-slate-200 mb-3">Zone Configuration</h3>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
              {#each zoneMapping.zones as zone}
                <div class="p-4 bg-slate-800/30 rounded-xl border border-slate-700/50">
                  <div class="flex items-center justify-between mb-2"><span class="font-medium text-slate-200">{zone.name}</span><span class="text-xs text-slate-400 px-2 py-0.5 bg-slate-700 rounded">{zone.type}</span></div>
                  {#if zone.interfaces?.length > 0}<div class="flex flex-wrap gap-1 mt-2">{#each zone.interfaces as iface}<span class="text-xs text-slate-300 bg-slate-700/50 px-2 py-1 rounded">{iface}</span>{/each}</div>{/if}
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Rule Compare Modal -->
  {#if showRuleCompareModal && compareRules.length > 1}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50" 
      role="button"
      tabindex="0"
      aria-label="Close rule compare modal"
      on:click={() => showRuleCompareModal = false}
      on:keydown={(e) => { if (e.key === 'Escape') { showRuleCompareModal = false; } }}
    >
      <div class="bg-slate-900 border border-slate-700 rounded-2xl shadow-2xl max-w-6xl w-full m-4 max-h-[90vh] overflow-hidden flex flex-col" on:click|stopPropagation role="presentation" tabindex="-1" transition:scale={{ start: 0.95, duration: 200 }}>
        <div class="flex items-center justify-between p-5 border-b border-slate-700"><h2 class="text-lg font-semibold text-white">Compare {compareRules.length} Rules</h2><button on:click={() => showRuleCompareModal = false} class="p-1.5 hover:bg-slate-700 rounded-lg"><X class="w-5 h-5 text-slate-400" /></button></div>
        <div class="flex-1 overflow-auto p-5">
          <table class="w-full text-sm">
            <thead><tr class="border-b border-slate-700"><th class="text-left p-3 text-slate-400 font-medium">Field</th>{#each compareRules as rule}<th class="text-left p-3 text-slate-200 font-semibold min-w-[200px]">{rule.name}</th>{/each}</tr></thead>
            <tbody>
              {#each ['action', 'source_zone', 'destination_zone', 'application', 'service'] as field}
                {@const values = compareRules.map(r => getRuleFieldValue(r, field) || '-')}
                {@const allSame = values.every(v => v === values[0])}
                <tr class="border-b border-slate-700/50 {allSame ? '' : 'bg-yellow-500/5'}"><td class="p-3 text-slate-400 capitalize">{field.replace('_', ' ')}</td>{#each compareRules as rule}<td class="p-3 text-slate-200">{getRuleFieldValue(rule, field) || '-'}</td>{/each}</tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .policy-browser {
    font-family: 'Inter', system-ui, -apple-system, BlinkMacSystemFont, sans-serif;
  }

  .policy-browser.fullscreen {
    position: fixed;
    inset: 0;
    z-index: 100;
  }

  .stat-card {
    @apply p-3 bg-slate-800/30 rounded-xl border border-slate-700/50 transition-all hover:bg-slate-800/50 hover:border-slate-600/50;
  }

  /* ============================================================================
     CUSTOM SCROLLBARS - Enterprise Grade
     ============================================================================ */
  
  .policy-table-wrapper {
    position: relative;
    width: 100%;
  }

  .policy-scrollbar-horizontal-top {
    overflow-x: scroll;
    overflow-y: hidden;
    height: 10px;
    width: 100%;
    margin-bottom: 2px;
    background: rgba(30, 41, 59, 0.3);
    border-radius: 5px;
  }

  .policy-scrollbar-horizontal-top::-webkit-scrollbar {
    height: 10px;
  }

  .policy-scrollbar-horizontal-top::-webkit-scrollbar-track {
    background: rgba(30, 41, 59, 0.5);
    border-radius: 5px;
  }

  .policy-scrollbar-horizontal-top::-webkit-scrollbar-thumb {
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.5), rgba(59, 130, 246, 0.5));
    border-radius: 5px;
    border: 2px solid rgba(30, 41, 59, 0.5);
    transition: background 0.2s ease;
  }

  .policy-scrollbar-horizontal-top::-webkit-scrollbar-thumb:hover {
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.7), rgba(59, 130, 246, 0.7));
  }

  .policy-scrollbar-content {
    height: 1px;
    pointer-events: none;
  }

  .policy-scrollbar-left-wrapper {
    display: flex;
    width: 100%;
    height: 100%;
    gap: 2px;
    min-height: 0;
  }

  .policy-scrollbar-vertical-left {
    overflow-x: hidden;
    overflow-y: scroll;
    width: 10px;
    flex-shrink: 0;
    height: 100%;
    background: rgba(30, 41, 59, 0.3);
    border-radius: 5px;
    min-height: 0;
  }

  .policy-scrollbar-vertical-left::-webkit-scrollbar {
    width: 10px;
  }

  .policy-scrollbar-vertical-left::-webkit-scrollbar-track {
    background: rgba(30, 41, 59, 0.5);
    border-radius: 5px;
  }

  .policy-scrollbar-vertical-left::-webkit-scrollbar-thumb {
    background: linear-gradient(180deg, rgba(6, 182, 212, 0.5), rgba(59, 130, 246, 0.5));
    border-radius: 5px;
    border: 2px solid rgba(30, 41, 59, 0.5);
    transition: background 0.2s ease;
  }

  .policy-scrollbar-vertical-left::-webkit-scrollbar-thumb:hover {
    background: linear-gradient(180deg, rgba(6, 182, 212, 0.7), rgba(59, 130, 246, 0.7));
  }

  .policy-scrollbar-content-vertical {
    width: 1px;
    pointer-events: none;
    min-height: 100%;
  }

  .policy-table-container {
    position: relative;
    overflow: auto;
    width: 100%;
    height: 100%;
    scroll-behavior: smooth;
  }

  .policy-table-container::-webkit-scrollbar {
    width: 10px;
    height: 10px;
  }

  .policy-table-container::-webkit-scrollbar-track {
    background: rgba(30, 41, 59, 0.5);
    border-radius: 5px;
  }

  .policy-table-container::-webkit-scrollbar-thumb {
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.5), rgba(59, 130, 246, 0.5));
    border-radius: 5px;
    border: 2px solid rgba(30, 41, 59, 0.5);
    transition: background 0.2s ease;
  }

  .policy-table-container::-webkit-scrollbar-thumb:hover {
    background: linear-gradient(135deg, rgba(6, 182, 212, 0.7), rgba(59, 130, 246, 0.7));
  }

  .policy-table-container::-webkit-scrollbar-corner {
    background: rgba(30, 41, 59, 0.5);
    border-radius: 3px;
  }

  /* ============================================================================
     TABLE STYLING
     ============================================================================ */

  .policy-table {
    width: 100%;
    min-width: max-content;
    table-layout: auto;
    border-collapse: separate;
    border-spacing: 0;
  }

  .policy-table thead {
    position: sticky;
    top: 0;
    z-index: 10;
  }

  .policy-table thead tr {
    background: rgba(30, 41, 59, 0.95);
    backdrop-filter: blur(8px);
  }

  .policy-table th {
    min-width: 100px;
    white-space: nowrap;
    border-bottom: 1px solid rgba(71, 85, 105, 0.5);
    position: relative;
  }

  .policy-table th::after {
    content: '';
    position: absolute;
    bottom: 0;
    left: 0;
    right: 0;
    height: 1px;
    background: linear-gradient(90deg, transparent, rgba(6, 182, 212, 0.3), transparent);
  }

  .rule-cell {
    word-wrap: break-word;
    word-break: break-word;
    white-space: normal;
    max-width: 0;
    min-width: 100px;
    vertical-align: top;
  }

  /* ============================================================================
     ROW INTERACTIONS
     ============================================================================ */

  .policy-table tbody tr {
    transition: all 0.15s ease;
  }

  .policy-table tbody tr:hover {
    background: rgba(30, 41, 59, 0.5) !important;
  }


  /* ============================================================================
     UTILITY CLASSES
     ============================================================================ */

  .line-clamp-2 {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .line-clamp-1 {
    display: -webkit-box;
    -webkit-line-clamp: 1;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  /* ============================================================================
     ANIMATIONS
     ============================================================================ */

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .animate-spin {
    animation: spin 1s linear infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }

  .animate-pulse {
    animation: pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(-10px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .animate-fadeIn {
    animation: fadeIn 0.2s ease-out;
  }

  /* ============================================================================
     MODAL BACKDROPS
     ============================================================================ */

  .modal-backdrop {
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(4px);
  }

  /* ============================================================================
     FOCUS STATES
     ============================================================================ */

  button:focus-visible,
  input:focus-visible,
  select:focus-visible {
    outline: 2px solid rgba(6, 182, 212, 0.5);
    outline-offset: 2px;
  }

  /* ============================================================================
     SIDEBAR SCROLLBAR
     ============================================================================ */

  aside::-webkit-scrollbar {
    width: 6px;
  }

  aside::-webkit-scrollbar-track {
    background: transparent;
  }

  aside::-webkit-scrollbar-thumb {
    background: rgba(71, 85, 105, 0.5);
    border-radius: 3px;
  }

  aside::-webkit-scrollbar-thumb:hover {
    background: rgba(71, 85, 105, 0.7);
  }

  /* ============================================================================
     TOOLTIP STYLES
     ============================================================================ */

  [title] {
    position: relative;
  }

  /* ============================================================================
     BADGE HOVER EFFECTS
     ============================================================================ */

  .tag-badge {
    transition: transform 0.1s ease, box-shadow 0.1s ease;
  }

  .tag-badge:hover {
    transform: translateY(-1px);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
  }

  /* ============================================================================
     GLASSMORPHISM EFFECTS
     ============================================================================ */

  .glass {
    background: rgba(15, 23, 42, 0.8);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(71, 85, 105, 0.3);
  }

  .glass-dark {
    background: rgba(2, 6, 23, 0.9);
    backdrop-filter: blur(16px);
    border: 1px solid rgba(51, 65, 85, 0.4);
  }

  /* ============================================================================
     GRADIENT TEXT
     ============================================================================ */

  .gradient-text {
    background: linear-gradient(135deg, #06b6d4, #3b82f6, #8b5cf6);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  /* ============================================================================
     SELECTION STYLES
     ============================================================================ */

  ::selection {
    background: rgba(6, 182, 212, 0.3);
    color: white;
  }

  ::-moz-selection {
    background: rgba(6, 182, 212, 0.3);
    color: white;
  }

  /* ============================================================================
     RESPONSIVE ADJUSTMENTS
     ============================================================================ */

  @media (max-width: 768px) {
    .policy-scrollbar-horizontal-top,
    .policy-scrollbar-vertical-left {
      display: none;
    }

    .policy-table th,
    .rule-cell {
      min-width: 80px;
    }
  }

  /* ============================================================================
     PRINT STYLES
     ============================================================================ */

  @media print {
    .policy-browser {
      background: white !important;
      color: black !important;
    }

    .policy-table th,
    .policy-table td {
      border: 1px solid #ccc !important;
    }

    button,
    aside,
    .policy-scrollbar-horizontal-top,
    .policy-scrollbar-vertical-left {
      display: none !important;
    }
  }

  /* ============================================================================
     HIGH CONTRAST MODE
     ============================================================================ */

  @media (prefers-contrast: high) {
    .policy-table th,
    .policy-table td {
      border: 2px solid currentColor;
    }

    button,
    input,
    select {
      border-width: 2px;
    }
  }

  /* ============================================================================
     REDUCED MOTION
     ============================================================================ */

  @media (prefers-reduced-motion: reduce) {
    *,
    *::before,
    *::after {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.01ms !important;
    }
  }
</style>
