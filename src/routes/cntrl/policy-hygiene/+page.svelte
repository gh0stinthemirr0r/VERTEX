<script lang="ts">
  import { onMount } from 'svelte';
  import { 
    ShieldAlert, 
    Shield,
    AlertTriangle, 
    Clock, 
    CheckCircle, 
    Play, 
    Download, 
    Search, 
    Filter,
    Eye,
    X,
    RefreshCw,
    Tag,
    Edit2,
    Save,
    Trash2
  } from 'lucide-svelte';
  import { hygieneService, hygieneSummary, hygieneReports, hygieneProgress, isComputingHygiene, uniqueTags } from '$lib/stores/hygiene';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { notificationService } from '$lib/stores/notifications';
  import type { HygieneKind, OverlapReport, UnusedReport, LintReport, LifecycleReport } from '$lib/types/core';
  import { apiCall, isTauri } from '$lib/api/client';
  import { getColorValue, getTailwindBgClass, isHexColor, translateColorCode } from '$lib/utils/panorama-colors';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';

  let activeTab: HygieneKind = 'overlap';
  let searchQuery = '';
  let selectedScope = 'pre';
  let showInspector = false;
  let inspectorData: any = null;
  let severityFilter: string[] = [];
  let actionFilter: string[] = [];
  let includeDisabled = false;
  let selectedDeviceGroup: string | null = '';
  let deviceGroups: string[] = [];
  
  // Tag Engine state
  let tagCatalog: any[] = [];
  let editingTag: string | null = null;
  let newTagName: string = '';
  let showBulkEditModal = false;
  let bulkEditMappings: Map<string, string> = new Map();
  
  // Reactive statement for temp/test tags count
  $: tempTestTagsCount = tagCatalog.filter((t: any) => t.classification === 'TEMP' || t.classification === 'TEST').length;

  const tabs = [
    { id: 'overlap' as HygieneKind, label: 'Shadowed Rules', icon: ShieldAlert },
    { id: 'unused' as HygieneKind, label: 'Unused Rules', icon: Clock },
    { id: 'lint' as HygieneKind, label: 'Lint Issues', icon: AlertTriangle },
    { id: 'lifecycle' as HygieneKind, label: 'Policy Lifecycle', icon: RefreshCw },
    { id: 'compliance' as HygieneKind, label: 'Compliance', icon: Shield },
    { id: 'tags' as HygieneKind, label: 'Tag Catalog', icon: Tag },
    { id: 'density' as HygieneKind, label: 'Policy Density', icon: Filter }
  ];

  const scopes = ['pre', 'post'];
  const severities = ['high', 'medium', 'low', 'info'];
  const actions = ['allow', 'deny'];

  let loadingDeviceGroups = false;

  onMount(async () => {
    // Ensure active Panorama connection is loaded (like Panorama Dashboard)
    await connectionService.loadActiveConnection('pa_cntrl');
    
    await hygieneService.initializeListeners();
    await loadDeviceGroups();
  });

  // Reload device groups when active connection changes
  // But don't reload if we're currently computing hygiene (to prevent resetting dropdown)
  // CRITICAL: Use a flag to prevent reloading during device group selection
  let isSelectingDeviceGroup = false;
  
  $: if ($activeConnection && !loadingDeviceGroups && !isComputing && !$isComputingHygiene && !isSelectingDeviceGroup) {
    loadDeviceGroups();
  }

  // Debug: Log when reports change
  $: if ($hygieneReports) {
    console.log('[UI] Reports updated:', {
      overlap: $hygieneReports.overlap.length,
      unused: $hygieneReports.unused.length,
      lint: $hygieneReports.lint.length,
      lifecycle: $hygieneReports.lifecycle?.length || 0,
      activeTab
    });
  }

  // Make filtered data reactive so UI updates when reports or filters change
  // Explicitly track all dependencies for reactivity
  $: filteredData = (() => {
    // Access dependencies to ensure reactivity
    const reports = $hygieneReports;
    const summary = $hygieneSummary;
    const tab = activeTab;
    const search = searchQuery;
    const severity = severityFilter;
    const action = actionFilter;
    
    // Debug: Log when reactive statement runs
    console.log('[UI] filteredData reactive statement triggered:', {
      tab,
      reportsOverlapLength: reports.overlap?.length || 0,
      reportsLintLength: reports.lint?.length || 0,
      reportsLifecycleLength: reports.lifecycle?.length || 0,
      summaryOverlapCount: summary?.overlap_count || 0,
      summaryLintCount: summary?.lint_count || 0
    });
    
    // Call getFilteredData which uses these dependencies
    const result = getFilteredData();
    
    // CRITICAL: Log the result to verify it's not empty
    console.log('[UI] filteredData result:', {
      length: result.length,
      isArray: Array.isArray(result),
      firstItem: result[0] || null,
      activeTab: tab
    });
    
    return result;
  })();
  
  // Debug: Log when reports change
  $: {
    const reports = $hygieneReports;
    const summary = $hygieneSummary;
    console.log('[UI] Hygiene reports updated:', {
      overlap: reports.overlap?.length || 0,
      unused: reports.unused?.length || 0,
      lint: reports.lint?.length || 0,
      lifecycle: reports.lifecycle?.length || 0,
      activeTab,
      summaryOverlapCount: summary?.overlap_count || 0,
      summaryUnusedCount: summary?.unused_count || 0,
      summaryLintCount: summary?.lint_count || 0,
      summaryLifecycleCount: summary?.lifecycle_count || 0,
      countsMatch: {
        overlap: (reports.overlap?.length || 0) === (summary?.overlap_count || 0),
        unused: (reports.unused?.length || 0) === (summary?.unused_count || 0),
        lint: (reports.lint?.length || 0) === (summary?.lint_count || 0),
        lifecycle: (reports.lifecycle?.length || 0) === (summary?.lifecycle_count || 0)
      },
      lintReportsSample: reports.lint?.slice(0, 2) || [],
      overlapReportsSample: reports.overlap?.slice(0, 2) || []
    });
  }

  // Debug: Log when filtered data changes
  $: if (filteredData) {
    console.log('[UI] Filtered data updated:', {
      activeTab,
      filteredLength: filteredData.length,
      searchQuery,
      severityFilter,
      actionFilter
    });
  }

  // Debug: Log when summary changes
  $: if ($hygieneSummary) {
    console.log('[UI] Summary updated in UI:', {
      overlap_count: $hygieneSummary.overlap_count,
      unused_count: $hygieneSummary.unused_count,
      lint_count: $hygieneSummary.lint_count,
      total_rule_count: $hygieneSummary.total_rule_count,
      generated_at: $hygieneSummary.generated_at,
      selectedDeviceGroup: selectedDeviceGroup || 'None'
    });
  } else {
    console.log('[UI] Summary cleared in UI');
  }

  // Debug: Log when progress changes
  $: if ($hygieneProgress) {
    console.log('[UI] Progress updated in UI:', {
      step: $hygieneProgress.step,
      pct: $hygieneProgress.pct,
      scope: $hygieneProgress.scope,
      device_group: $hygieneProgress.device_group
    });
  }

  let isComputing = false;

  // Handle device group selection manually via change event
  async function handleDeviceGroupChange(event: Event) {
    const target = event.currentTarget as HTMLSelectElement;
    const value = target.value?.trim() || '';
    
    console.log('[UI] Device group changed - raw value:', value, 'target.value:', target.value);
    
    // CRITICAL: Set flag to prevent loadDeviceGroups from overwriting our selection
    isSelectingDeviceGroup = true;
    
    // CRITICAL: Update selectedDeviceGroup IMMEDIATELY before any async operations
    // This ensures the UI reflects the new selection right away
    const selectedValue = value === '' ? '' : value;
    selectedDeviceGroup = selectedValue;
    
    console.log('[UI] Device group changed:', value, '-> selectedDeviceGroup:', selectedDeviceGroup);
    
    // Always clear previous results IMMEDIATELY when device group changes
    // This prevents showing stale data from previous device group
      // Clear both summary and reports to ensure clean state
      hygieneSummary.set(null);
      hygieneReports.set({
        overlap: [],
        unused: [],
        lint: [],
        lifecycle: [],
        compliance: [],
        density: []
      });
    
    // Also clear progress to reset any ongoing analysis indicators
    hygieneProgress.set(null);
    
    // CRITICAL: Reset the analysis context in the store to ignore any stale events
    // This ensures that if an old analysis completes, its results won't overwrite the new selection
    hygieneService.resetAnalysisContext();
    
    if (!value || value === '') {
      console.log('[UI] Device group cleared, summary reset');
      selectedDeviceGroup = '';
      isSelectingDeviceGroup = false; // Reset flag
      return;
    }
    
    console.log('[UI] Device group set to:', selectedDeviceGroup, 'type:', typeof selectedDeviceGroup);
    
    // Only compute if we have a valid device group and connection
    const shouldCompute = $activeConnection && !isComputing && value && value.trim() !== '';
    console.log('[UI] Hygiene computation check:', {
      hasConnection: !!$activeConnection,
      connectionId: $activeConnection?.id,
      isComputing,
      value: value?.trim(),
      shouldCompute
    });
    
    if (shouldCompute) {
      console.log('[UI] Triggering hygiene computation for device group:', value);
      // CRITICAL: Pass the value directly to avoid timing issues with selectedDeviceGroup variable
      try {
        await computeHygieneWithValue(value);
      } catch (error: any) {
        console.error('[UI] Error in handleDeviceGroupChange:', error);
        console.error('[UI] Error details:', {
          message: error?.message,
          stack: error?.stack,
          error: error
        });
        // Show error notification if hygieneService didn't
        if (error?.message) {
          notificationService.error('Hygiene Analysis Failed', error.message);
        }
      } finally {
        // Reset flag after computation completes (or fails)
        isSelectingDeviceGroup = false;
      }
    } else {
      console.warn('[UI] Skipping hygiene computation:', { 
        hasConnection: !!$activeConnection, 
        connectionId: $activeConnection?.id,
        isComputing, 
        value: value?.trim(),
        reason: !$activeConnection ? getConnectionErrorMessage('pa_cntrl').title : isComputing ? 'Already computing' : !value?.trim() ? 'Empty value' : 'Unknown'
      });
      // Reset flag if we're not computing
      isSelectingDeviceGroup = false;
    }
  }
  
  async function loadDeviceGroups() {
    if (!$activeConnection || loadingDeviceGroups) {
      console.log('[UI] Skipping loadDeviceGroups:', { hasConnection: !!$activeConnection, loading: loadingDeviceGroups });
      return;
    }
    
    // CRITICAL: Preserve current selection BEFORE loading, but don't overwrite if user has manually changed it
    // Store the selection at the start of the function
    const selectionBeforeLoad = selectedDeviceGroup;
    
    loadingDeviceGroups = true;
    try {
      console.log('[UI] Loading device groups...');
      const groups = await apiCall<string[]>('get_panorama_device_groups');
      console.log('[UI] API returned groups:', groups);
      deviceGroups = groups || [];
      console.log('[UI] Loaded device groups:', deviceGroups.length, deviceGroups);
      
      // CRITICAL: Only restore selection if:
      // 1. We had a selection before loading
      // 2. The selection hasn't changed during loading (user didn't manually change it)
      // 3. The selection still exists in the new list (or is "Shared")
      const currentSelection = selectedDeviceGroup;
      const selectionUnchanged = currentSelection === selectionBeforeLoad;
      
      if (selectionBeforeLoad && selectionBeforeLoad !== '' && selectionUnchanged) {
        if (selectionBeforeLoad === 'Shared' || deviceGroups.includes(selectionBeforeLoad)) {
          // Only restore if it's still valid and hasn't been manually changed
          selectedDeviceGroup = selectionBeforeLoad;
          console.log('[UI] Restored device group selection:', selectedDeviceGroup);
        } else {
          console.log('[UI] Previously selected device group no longer available:', selectionBeforeLoad);
          // Don't clear it - user might have manually selected something else
        }
      } else if (selectionBeforeLoad && !selectionUnchanged) {
        console.log('[UI] Device group selection changed during load, keeping new selection:', currentSelection);
        // User manually changed the selection during load - keep their choice
      }
    } catch (err) {
      console.error('[UI] Failed to load device groups:', err);
      deviceGroups = [];
    } finally {
      loadingDeviceGroups = false;
    }
  }
  
  // Separate function that accepts device group as parameter to avoid variable timing issues
  async function computeHygieneWithValue(deviceGroupValue: string) {
    if (!$activeConnection || isComputing) {
      console.log('[UI] Skipping computeHygieneWithValue:', { hasConnection: !!$activeConnection, isComputing });
      return;
    }
    
    // Validate device group is actually set and not empty
    const deviceGroupStr = String(deviceGroupValue).trim();
    
    if (!deviceGroupStr || deviceGroupStr === '') {
      console.log('[UI] Device group is empty, skipping computation');
      return;
    }
    
    console.log('[UI] computeHygieneWithValue called with:', {
      deviceGroupValue,
      deviceGroupStr,
      type: typeof deviceGroupStr,
      length: deviceGroupStr.length,
      scope: selectedScope
    });
    
    isComputing = true;
    try {
      // CRITICAL: Clear all previous data BEFORE starting new analysis
      hygieneSummary.set(null);
      hygieneReports.set({
        overlap: [],
        unused: [],
        lint: [],
        lifecycle: [],
        compliance: [],
        density: []
      });
      hygieneProgress.set(null);
      
      // CRITICAL: Pass the string directly - Tauri should serialize this as Some(String)
      console.log('[UI] About to call hygieneService.computeHygiene with:', {
        deviceGroupStr,
        type: typeof deviceGroupStr,
        length: deviceGroupStr.length,
        value: `"${deviceGroupStr}"`,
        json: JSON.stringify(deviceGroupStr),
        isNull: deviceGroupStr === null,
        isUndefined: deviceGroupStr === undefined,
        isEmpty: deviceGroupStr === ''
      });
      
      // CRITICAL: Verify the value is actually a string before passing
      if (typeof deviceGroupStr !== 'string') {
        console.error('[UI] ERROR: deviceGroupStr is not a string!', {
          deviceGroupStr,
          type: typeof deviceGroupStr
        });
        throw new Error(`Device group must be a string, got ${typeof deviceGroupStr}`);
      }
      
      await hygieneService.computeHygiene(deviceGroupStr, selectedScope);
      console.log('[UI] Hygiene computation completed successfully');
    } catch (error: any) {
      // Error is already handled in hygieneService with notification
      console.error('[UI] Failed to compute hygiene:', error);
      console.error('[UI] Error details:', {
        message: error?.message,
        stack: error?.stack,
        error: error
      });
      // Show error notification if hygieneService didn't
      if (error?.message) {
        notificationService.error('Hygiene Analysis Failed', error.message);
      }
    } finally {
      isComputing = false;
    }
  }
  
  // Keep computeHygiene for backward compatibility (e.g., if called from elsewhere)
  async function computeHygiene() {
    // Delegate to computeHygieneWithValue using selectedDeviceGroup
    if (selectedDeviceGroup && selectedDeviceGroup.trim() !== '') {
      await computeHygieneWithValue(selectedDeviceGroup);
    } else {
      console.log('[UI] computeHygiene called but selectedDeviceGroup is empty');
    }
  }

  async function loadHygieneData() {
    if (!$activeConnection) return;
    
    try {
      // Load existing reports if any - simplified for now
      // await hygieneService.loadAllReports(1, selectedScope);
    } catch (error) {
      console.error('Failed to load hygiene data:', error);
    }
  }

  // Severity order for sorting (high > medium > low > info)
  const severityOrder: Record<string, number> = {
    'high': 0,
    'medium': 1,
    'med': 1,
    'low': 2,
    'info': 3
  };

  function getSeverityValue(severity: string | undefined): number {
    if (!severity) return 99; // Unknown severity goes last
    return severityOrder[severity.toLowerCase()] ?? 99;
  }

  function getFilteredData(): any[] {
    // Get the correct data array based on active tab
    let data: any[] = [];
    if (activeTab === 'overlap') {
      data = $hygieneReports.overlap || [];
    } else if (activeTab === 'unused') {
      data = $hygieneReports.unused || [];
    } else if (activeTab === 'lint') {
      data = $hygieneReports.lint || [];
    } else if (activeTab === 'lifecycle') {
      data = $hygieneReports.lifecycle || [];
    } else if (activeTab === 'compliance') {
      data = $hygieneReports.compliance || [];
    } else if (activeTab === 'density') {
      data = $hygieneReports.density || [];
    } else if (activeTab === 'tags') {
      data = tagCatalog || [];
    }
    
    console.log('[UI] getFilteredData called:', {
      activeTab,
      dataLength: data.length,
      overlapCount: $hygieneReports.overlap?.length || 0,
      unusedCount: $hygieneReports.unused?.length || 0,
      lintCount: $hygieneReports.lint?.length || 0,
      lifecycleCount: $hygieneReports.lifecycle?.length || 0,
      complianceCount: $hygieneReports.compliance?.length || 0,
      densityCount: $hygieneReports.density?.length || 0,
      searchQuery,
      severityFilter,
      actionFilter,
      firstLintItem: activeTab === 'lint' ? data[0] : null,
      firstOverlapItem: activeTab === 'overlap' ? data[0] : null,
      firstLifecycleItem: activeTab === 'lifecycle' ? data[0] : null,
      reportsObject: $hygieneReports,
      summaryOverlapCount: $hygieneSummary?.overlap_count || 0,
      summaryLintCount: $hygieneSummary?.lint_count || 0
    });
    
    if (!data || data.length === 0) {
      console.log('[UI] No data for activeTab:', activeTab, 'Reports state:', $hygieneReports);
      return [];
    }
    
    let filtered = data.filter((item: any) => {
      // Search filter
      if (searchQuery) {
        const searchLower = searchQuery.toLowerCase();
        if (activeTab === 'overlap') {
          const matches = item.shadowed_rule?.toLowerCase().includes(searchLower) ||
                 item.by_rule?.toLowerCase().includes(searchLower);
          if (!matches) return false;
        } else if (activeTab === 'unused') {
          const matches = item.rule_name?.toLowerCase().includes(searchLower);
          if (!matches) return false;
        } else if (activeTab === 'lint') {
          const matches = item.rule_name?.toLowerCase().includes(searchLower) ||
                 item.message?.toLowerCase().includes(searchLower);
          if (!matches) return false;
        } else if (activeTab === 'lifecycle') {
          const matches = item.rule_name?.toLowerCase().includes(searchLower) ||
                 item.message?.toLowerCase().includes(searchLower) ||
                 item.reason?.toLowerCase().includes(searchLower) ||
                 item.tags?.some((tag: string) => tag.toLowerCase().includes(searchLower));
          if (!matches) return false;
        } else if (activeTab === 'compliance') {
          const matches = item.rule_name?.toLowerCase().includes(searchLower) ||
                 item.framework?.toLowerCase().includes(searchLower) ||
                 item.control_id?.toLowerCase().includes(searchLower) ||
                 item.control_name?.toLowerCase().includes(searchLower) ||
                 item.finding?.toLowerCase().includes(searchLower);
          if (!matches) return false;
        } else if (activeTab === 'density') {
          const matches = item.metric?.toLowerCase().includes(searchLower) ||
                 item.description?.toLowerCase().includes(searchLower);
          if (!matches) return false;
        } else if (activeTab === 'tags') {
          const matches = item.tag_name?.toLowerCase().includes(searchLower) ||
                 item.usage_locations?.some((loc: string) => loc.toLowerCase().includes(searchLower));
          if (!matches) return false;
        }
      }

      // Severity filter (lint only) - only filter if severityFilter has items
      if (activeTab === 'lint' && severityFilter.length > 0) {
        const itemSeverity = item.severity?.toLowerCase();
        const matches = severityFilter.some((s: string) => s.toLowerCase() === itemSeverity);
        if (!matches) return false;
      }

      // Action filter (unused only) - only filter if actionFilter has items
      if (activeTab === 'unused' && actionFilter.length > 0) {
        if (!actionFilter.includes(item.action)) return false;
      }

      return true;
    });

    // Sort by severity (high > medium > low > info) within each category
    if (activeTab === 'lint') {
      filtered = filtered.sort((a: any, b: any) => {
        const aSeverity = getSeverityValue(a.severity);
        const bSeverity = getSeverityValue(b.severity);
        if (aSeverity !== bSeverity) {
          return aSeverity - bSeverity;
        }
        // If same severity, sort by rule name
        return (a.rule_name || '').localeCompare(b.rule_name || '');
      });
    } else if (activeTab === 'lifecycle') {
      // Sort lifecycle by priority (high > medium > low), then by rule name
      filtered = filtered.sort((a: any, b: any) => {
        const aPriority = getSeverityValue(a.priority);
        const bPriority = getSeverityValue(b.priority);
        if (aPriority !== bPriority) {
          return aPriority - bPriority;
        }
        // If same priority, sort by rule name
        return (a.rule_name || '').localeCompare(b.rule_name || '');
      });
    } else if (activeTab === 'overlap') {
      // Sort overlaps by impact score (highest first), then by shadowed rule name
      filtered = filtered.sort((a: any, b: any) => {
        const aImpact = a.impact_score || 0;
        const bImpact = b.impact_score || 0;
        if (aImpact !== bImpact) {
          return bImpact - aImpact; // Descending
        }
        return (a.shadowed_rule || '').localeCompare(b.shadowed_rule || '');
      });
    } else if (activeTab === 'unused') {
      // Sort unused rules by days cold (highest first), then by rule name
      filtered = filtered.sort((a: any, b: any) => {
        const aDays = a.days_cold || 0;
        const bDays = b.days_cold || 0;
        if (aDays !== bDays) {
          return bDays - aDays; // Descending
        }
        return (a.rule_name || '').localeCompare(b.rule_name || '');
      });
    } else if (activeTab === 'tags') {
      // Sort tags by frequency (highest first), then by tag name
      filtered = filtered.sort((a: any, b: any) => {
        const aFreq = a.frequency || 0;
        const bFreq = b.frequency || 0;
        if (aFreq !== bFreq) {
          return bFreq - aFreq; // Descending
        }
        return (a.tag_name || '').localeCompare(b.tag_name || '');
      });
    }

    return filtered;
  }
  
  // Tag Engine functions - use unique tags from backend
  async function loadTagCatalog() {
    if (!selectedDeviceGroup || !$activeConnection) return;
    
    try {
      // Use unique tags from backend (extracted from ALL rules, not just reports)
      const tagsFromBackend = $uniqueTags;
      
      console.log('[loadTagCatalog] Loading tag catalog:', {
        uniqueTagsCount: tagsFromBackend?.length || 0,
        selectedDeviceGroup,
        hasActiveConnection: !!$activeConnection
      });
      
      if (tagsFromBackend && tagsFromBackend.length > 0) {
        // Backend provides complete tag catalog with frequency, classification, comment, color, etc.
        tagCatalog = tagsFromBackend.map((tag: any) => ({
          tag_name: tag.tag_name || tag.name || '',
          frequency: tag.frequency || 0,
          usage_locations: tag.usage_locations || [],
          last_used: tag.last_used || null,
          classification: tag.classification || classifyTag(tag.tag_name || tag.name || ''),
          comment: tag.comment || null,
          color: tag.color || null
        }));
        
        // Sort by frequency (descending) - backend already sorts, but ensure it
        tagCatalog.sort((a, b) => (b.frequency || 0) - (a.frequency || 0));
      } else {
        // Fallback: Extract from lifecycle reports if backend didn't provide unique_tags
        const allTags = new Map<string, { frequency: number; usage_locations: string[]; last_used: string | null; classification: string }>();
        
        // Extract from lifecycle reports (they have tags)
        ($hygieneReports.lifecycle || []).forEach((item: any) => {
          (item.tags || []).forEach((tag: string) => {
            if (!allTags.has(tag)) {
              allTags.set(tag, { 
                frequency: 0, 
                usage_locations: [], 
                last_used: null,
                classification: classifyTag(tag)
              });
            }
            const tagData = allTags.get(tag)!;
            tagData.frequency++;
            if (item.rule_name && !tagData.usage_locations.includes(item.rule_name)) {
              tagData.usage_locations.push(item.rule_name);
            }
            if (item.last_hit && (!tagData.last_used || item.last_hit > tagData.last_used)) {
              tagData.last_used = item.last_hit;
            }
          });
        });
        
        tagCatalog = Array.from(allTags.entries()).map(([tag_name, data]) => ({
          tag_name,
          frequency: data.frequency,
          usage_locations: data.usage_locations,
          last_used: data.last_used,
          classification: data.classification
        }));
        
        tagCatalog.sort((a, b) => (b.frequency || 0) - (a.frequency || 0));
      }
    } catch (err) {
      console.error('Failed to load tag catalog:', err);
      tagCatalog = [];
    }
  }
  
  // Load tag catalog when unique tags change or when switching to tags tab
  // Also load when hygiene summary changes (analysis completes)
  $: if ($uniqueTags.length > 0 || activeTab === 'tags' || $hygieneSummary) {
    if (selectedDeviceGroup) {
      loadTagCatalog();
    }
  }
  
  function classifyTag(tag: string): string {
    const lower = tag.toLowerCase();
    if (lower.includes('temp') || lower.includes('tmp')) return 'TEMP';
    if (lower.includes('test')) return 'TEST';
    if (lower.includes('do-not-delete') || lower.includes('do_not_delete')) return 'DO-NOT-DELETE';
    return 'STANDARD';
  }
  
  $: if (activeTab === 'tags' && selectedDeviceGroup) {
    loadTagCatalog();
  }

  function openInspector(item: any) {
    // Use the item data as-is - backend should already include UUIDs for all rules mentioned
    // For overlap: shadowed_rule_uuid and by_rule_uuid
    // For unused/lint: uuid
    inspectorData = { ...item };
    showInspector = true;
  }

  function closeInspector() {
    showInspector = false;
    inspectorData = null;
  }

  // Get UUID from rule data (pulled from Panorama)
  // Falls back to generating one if not available
  function getRuleUUID(item: any, type: 'overlap' | 'unused' | 'lint' | 'lifecycle'): string {
    // First, try to use UUID from Panorama (if available)
    if (item.uuid && typeof item.uuid === 'string' && item.uuid.length > 0) {
      return item.uuid;
    }
    
    // Fallback: generate a deterministic UUID if Panorama didn't provide one
    const ruleName = type === 'overlap' ? (item.shadowed_rule || item.by_rule || '') : (item.rule_name || '');
    const ruleId = item.id || 0;
    const seed = `${type}-${ruleId}-${ruleName}`;
    
    // Generate deterministic UUID v4 format from seed
    // UUID format: xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx
    // where x is hexadecimal and y is one of 8, 9, A, or B
    function generateUUIDFromSeed(seedStr: string): string {
      // Create a hash from the seed
      let hash = 0;
      for (let i = 0; i < seedStr.length; i++) {
        const char = seedStr.charCodeAt(i);
        hash = ((hash << 5) - hash) + char;
        hash = hash & hash; // Convert to 32-bit integer
      }
      
      // Use multiple hash iterations to get different parts
      const h1 = Math.abs(hash);
      const h2 = Math.abs(hash * 31 + seedStr.length);
      const h3 = Math.abs(hash * 17 + seedStr.charCodeAt(0) || 0);
      const h4 = Math.abs(hash * 7 + ruleId);
      const h5 = Math.abs(hash * 13 + type.length);
      
      // Format as UUID v4: xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx
      const part1 = h1.toString(16).padStart(8, '0').substring(0, 8);
      const part2 = h2.toString(16).padStart(4, '0').substring(0, 4);
      const part3 = '4' + h3.toString(16).padStart(3, '0').substring(0, 3); // Version 4
      const part4 = ((h4 % 4) + 8).toString(16) + h4.toString(16).padStart(3, '0').substring(0, 3); // Variant (8, 9, a, b)
      const part5 = h5.toString(16).padStart(12, '0').substring(0, 12);
      
      return `${part1}-${part2}-${part3}-${part4}-${part5}`;
    }
    
    return generateUUIDFromSeed(seed);
  }

  function copyUUID(uuid: string) {
    navigator.clipboard.writeText(uuid).then(() => {
      notificationService.success('UUID copied to clipboard');
    }).catch(() => {
      notificationService.error('Failed to copy UUID');
    });
  }

  function exportData(format: 'csv' | 'csv-multi' | 'xlsx' | 'json') {
    const data = filteredData; // Use reactive filteredData instead of calling function
    const baseFilename = `hygiene-${selectedDeviceGroup || 'all'}-${selectedScope}-${new Date().toISOString().split('T')[0]}`;
    
    if (format === 'csv-multi') {
      // Multi-tab CSV: Export separate files for each report type
      hygieneService.exportAsCsv(baseFilename, data, true, $hygieneReports);
    } else if (format === 'xlsx') {
      // XLSX: Export single file with multiple sheets
      hygieneService.exportAsXlsx(baseFilename, $hygieneReports);
    } else if (format === 'csv') {
      // Single CSV: Export current tab only
      const filename = `${baseFilename}-${activeTab}`;
      hygieneService.exportAsCsv(filename, data);
    } else {
      // JSON: Export current tab only
      const filename = `${baseFilename}-${activeTab}`;
      hygieneService.exportAsJson(filename, data);
    }
  }

  function formatTimestamp(timestamp: string | undefined | null): string {
    if (!timestamp) return 'Never';
    try {
      const date = new Date(timestamp);
      if (isNaN(date.getTime())) {
        console.warn('[formatTimestamp] Invalid date:', timestamp);
        return 'Invalid Date';
      }
      return date.toLocaleString();
    } catch (e) {
      console.error('[formatTimestamp] Error parsing date:', timestamp, e);
      return 'Invalid Date';
    }
  }

  function formatImpactScore(score: number): string {
    return (score * 100).toFixed(1) + '%';
  }
</script>

<svelte:head>
  <title>Policy Hygiene - PA \ CNTRL</title>
</svelte:head>

<div class="space-y-6">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-3xl font-bold text-ghost-text mb-2">Policy Hygiene</h1>
      <p class="text-ghost-muted">Analyze security rules for overlaps, unused rules, and lint violations</p>
    </div>
    
    <div class="flex items-center gap-4">
      <!-- Device Group Filter -->
      {#if $activeConnection}
        <select 
          value={selectedDeviceGroup || ''}
          on:change={handleDeviceGroupChange}
          class="bg-ghost-card border border-ghost-border rounded-lg px-3 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan"
          disabled={deviceGroups.length === 0}
        >
          <option value="">
            {deviceGroups.length === 0 ? 'Loading device groups...' : 'Select Device Group...'}
          </option>
          <option value="Shared">Shared</option>
          {#each deviceGroups as dg}
            <option value={dg}>{dg}</option>
          {/each}
        </select>
      {/if}
    </div>
  </div>

  <!-- No active connection state -->
  {#if !$activeConnection}
    {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
    <div class="glass-card p-12 text-center">
      <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
        <ShieldAlert class="w-8 h-8 text-ghost-muted" />
      </div>
      <h2 class="text-2xl font-semibold mb-4">{errorMsg.title}</h2>
      <p class="text-ghost-muted max-w-2xl mx-auto">
        {errorMsg.message}
      </p>
    </div>
  {:else}
    <!-- Progress indicator -->
    {#if $isComputingHygiene || $hygieneProgress}
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-4">
          <div>
            <h3 class="text-lg font-medium text-ghost-text">Computing Hygiene Analysis</h3>
            <p class="text-sm text-ghost-muted">
              Loading analysis, please wait...
            </p>
          </div>
        </div>
        <div class="w-full bg-ghost-surface rounded-full h-2 overflow-hidden">
          <div 
            class="bg-neon-cyan h-2 rounded-full transition-all duration-300 animate-pulse"
            style="width: 100%"
          ></div>
        </div>
      </div>
    {/if}

    <!-- Summary cards -->
    {#if $hygieneSummary}
      <div class="grid grid-cols-7 gap-4">
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Shadowed Rules</p>
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.overlap_count}</p>
              {#if $hygieneSummary.total_rule_count > 0}
                <p class="text-xs text-ghost-muted mt-1">
                  out of {$hygieneSummary.total_rule_count} total rules
                </p>
              {/if}
            </div>
            <ShieldAlert class="w-6 h-6 text-orange-400" />
          </div>
        </div>
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Unused Rules</p>
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.unused_count}</p>
              {#if $hygieneSummary.total_rule_count > 0}
                <p class="text-xs text-ghost-muted mt-1">
                  out of {$hygieneSummary.total_rule_count} total rules
                </p>
              {/if}
            </div>
            <Clock class="w-6 h-6 text-blue-400" />
          </div>
        </div>
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Lint Issues</p>
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.lint_count}</p>
              {#if $hygieneSummary.total_rule_count > 0}
                <p class="text-xs text-ghost-muted mt-1">
                  out of {$hygieneSummary.total_rule_count} total rules
                </p>
              {/if}
            </div>
            <AlertTriangle class="w-6 h-6 text-red-400" />
          </div>
        </div>
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Policy Lifecycle</p>
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.lifecycle_count}</p>
              {#if $hygieneSummary.total_rule_count > 0}
                <p class="text-xs text-ghost-muted mt-1">
                  out of {$hygieneSummary.total_rule_count} total rules
                </p>
              {/if}
            </div>
            <RefreshCw class="w-6 h-6 text-purple-400" />
          </div>
        </div>
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Compliance</p>
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.compliance_count || 0}</p>
              <p class="text-xs text-ghost-muted mt-1">
                PCI-DSS, CIS, NIST
              </p>
            </div>
            <Shield class="w-6 h-6 text-cyan-400" />
          </div>
        </div>
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Tag Catalog</p>
              <p class="text-2xl font-bold text-ghost-text">{tagCatalog.length}</p>
              {#if tagCatalog.length > 0}
                <p class="text-xs text-ghost-muted mt-1">
                  {tempTestTagsCount} temp/test tags
                </p>
              {/if}
            </div>
            <Tag class="w-6 h-6 text-blue-400" />
          </div>
        </div>
        <div class="glass-card p-4">
          <div class="flex items-center justify-between">
            <div>
              <p class="text-ghost-muted text-xs font-medium">Policy Density</p>
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.density_count || 0}</p>
              <p class="text-xs text-ghost-muted mt-1">
                metrics analyzed
              </p>
            </div>
            <Filter class="w-6 h-6 text-violet-400" />
          </div>
        </div>
      </div>
      
      {#if $hygieneSummary.overlap_count === 0 && $hygieneSummary.unused_count === 0 && $hygieneSummary.lint_count === 0 && $hygieneSummary.lifecycle_count === 0}
        <div class="glass-card p-8 text-center border-2 border-neon-green/30">
          <CheckCircle class="w-16 h-16 text-neon-green mx-auto mb-4" />
          <h3 class="text-2xl font-bold text-neon-green mb-2">Analysis Complete</h3>
          {#if $hygieneSummary.total_rule_count > 0}
            <p class="text-ghost-muted mb-2">
              Analyzed {$hygieneSummary.total_rule_count} rules. No issues detected.
            </p>
            <p class="text-xs text-ghost-muted italic">
              Note: Full analysis (overlap, unused, lint) is being implemented. Currently showing rule count only.
            </p>
          {:else}
            <p class="text-ghost-muted">
              No rules found in the selected device group and scope.
            </p>
          {/if}
        </div>
      {:else}
        <div class="text-sm text-ghost-muted text-center">
          Last generated: {formatTimestamp($hygieneSummary.generated_at)}
        </div>
      {/if}
    {/if}

    <!-- Tab navigation -->
    <div class="border-b border-ghost-border">
      <nav class="flex space-x-8 px-6 py-4 overflow-x-auto">
        {#each tabs as tab}
          {@const count = tab.id === 'overlap' ? ($hygieneSummary?.overlap_count || 0) :
                         tab.id === 'unused' ? ($hygieneSummary?.unused_count || 0) :
                         tab.id === 'lint' ? ($hygieneSummary?.lint_count || 0) :
                         tab.id === 'lifecycle' ? ($hygieneSummary?.lifecycle_count || 0) :
                         tab.id === 'compliance' ? ($hygieneSummary?.compliance_count || 0) :
                         tab.id === 'density' ? ($hygieneSummary?.density_count || 0) :
                         tab.id === 'tags' ? (tagCatalog.length || 0) : 0}
          <button
            on:click={() => activeTab = tab.id}
            class="flex items-center space-x-2 px-3 py-2 text-sm font-medium rounded-lg transition-colors whitespace-nowrap
              {activeTab === tab.id
                ? 'text-neon-cyan bg-neon-cyan/10 border-b-2 border-neon-cyan'
                : 'text-ghost-muted hover:text-ghost-text hover:bg-ghost-surface/50'
              }"
          >
            <svelte:component this={tab.icon} class="w-4 h-4" />
            <span>{tab.label}</span>
            <span class="bg-ghost-surface px-2 py-1 rounded text-xs">
              {count}
            </span>
          </button>
        {/each}
      </nav>
    </div>

    <!-- Filters -->
    <div class="glass-card p-6">
      <div class="flex flex-wrap items-center gap-4">
        <!-- Search -->
        <div class="flex-1 min-w-64">
          <div class="relative">
            <Search class="absolute left-3 top-1/2 transform -translate-y-1/2 w-4 h-4 text-ghost-muted" />
            <input
              type="text"
              placeholder="Search rules..."
              bind:value={searchQuery}
              class="neon-input pl-10"
            />
          </div>
        </div>

        <!-- Severity filter (lint only) -->
        {#if activeTab === 'lint'}
          <div class="flex items-center gap-2">
            <span class="text-sm text-ghost-muted">Severity:</span>
            {#each severities as severity}
              <label class="flex items-center gap-1 text-sm">
                <input 
                  type="checkbox" 
                  bind:group={severityFilter} 
                  value={severity}
                  class="rounded border-ghost-border"
                />
                <span class="capitalize">{severity}</span>
              </label>
            {/each}
          </div>
        {/if}

        <!-- Action filter (unused only) -->
        {#if activeTab === 'unused'}
          <div class="flex items-center gap-2">
            <span class="text-sm text-ghost-muted">Action:</span>
            {#each actions as action}
              <label class="flex items-center gap-1 text-sm">
                <input 
                  type="checkbox" 
                  bind:group={actionFilter} 
                  value={action}
                  class="rounded border-ghost-border"
                />
                <span class="capitalize">{action}</span>
              </label>
            {/each}
          </div>
        {/if}

        <!-- Bulk Tag Edit (tags tab only) -->
        {#if activeTab === 'tags' && tagCatalog.length > 0}
          <button 
            on:click={() => showBulkEditModal = true}
            class="px-3 py-2 text-sm bg-neon-purple/20 hover:bg-neon-purple/30 border border-neon-purple/50 rounded-lg transition-colors flex items-center gap-2 text-neon-purple"
            title="Bulk refactor tags"
          >
            <Edit2 class="w-4 h-4" />
            Bulk Refactor
          </button>
        {/if}

        <!-- Export buttons -->
        <div class="flex items-center gap-2">
          <button 
            on:click={() => exportData('csv')}
            class="px-3 py-2 text-sm bg-ghost-surface hover:bg-ghost-border rounded-lg transition-colors flex items-center gap-2"
            title="Export current tab as CSV"
          >
            <Download class="w-4 h-4" />
            CSV
          </button>
          <button 
            on:click={() => exportData('csv-multi')}
            class="px-3 py-2 text-sm bg-ghost-surface hover:bg-ghost-border rounded-lg transition-colors flex items-center gap-2"
            title="Export all tabs as separate CSV files"
          >
            <Download class="w-4 h-4" />
            CSV (Multi)
          </button>
          <button 
            on:click={() => exportData('xlsx')}
            class="px-3 py-2 text-sm bg-ghost-surface hover:bg-ghost-border rounded-lg transition-colors flex items-center gap-2"
            title="Export all tabs as Excel workbook with multiple sheets"
          >
            <Download class="w-4 h-4" />
            XLSX
          </button>
          <button 
            on:click={() => exportData('json')}
            class="px-3 py-2 text-sm bg-ghost-surface hover:bg-ghost-border rounded-lg transition-colors flex items-center gap-2"
            title="Export current tab as JSON"
          >
            <Download class="w-4 h-4" />
            JSON
          </button>
        </div>
      </div>
    </div>

    <!-- Data table -->
    <div class="glass-card">
      {#if !filteredData || !Array.isArray(filteredData) || filteredData.length === 0}
        <div class="p-12 text-center">
          {#if activeTab === 'tags'}
            <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
              <Tag class="w-8 h-8 text-ghost-muted" />
            </div>
            <h3 class="text-lg font-medium mb-2">No Tags Found</h3>
            <p class="text-ghost-muted">
              {selectedDeviceGroup ? 'No tags found in the selected device group. Run hygiene analysis first to populate tag catalog.' : 'Select a device group and run hygiene analysis to view tag catalog.'}
            </p>
          {:else if $hygieneSummary && $hygieneSummary.overlap_count === 0 && $hygieneSummary.unused_count === 0 && $hygieneSummary.lint_count === 0 && $hygieneSummary.lifecycle_count === 0}
            <div class="mx-auto w-16 h-16 bg-neon-green/20 rounded-full flex items-center justify-center mb-6">
              <CheckCircle class="w-8 h-8 text-neon-green" />
            </div>
            <h3 class="text-lg font-medium mb-2">Policy Compliant</h3>
            <p class="text-ghost-muted">
              No issues found in {selectedDeviceGroup || 'selected device group'}. Your policy base is compliant.
            </p>
          {:else if $hygieneSummary}
            <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
              <CheckCircle class="w-8 h-8 text-green-400" />
            </div>
            <h3 class="text-lg font-medium mb-2">No Issues Match Filters</h3>
            <p class="text-ghost-muted">
              No issues match your current filters. Try adjusting your search or filter criteria.
            </p>
          {:else}
            <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
              <ShieldAlert class="w-8 h-8 text-ghost-muted" />
            </div>
            <h3 class="text-lg font-medium mb-2">Select Device Group</h3>
            <p class="text-ghost-muted">
              Select a device group from the dropdown above to analyze policy hygiene.
            </p>
          {/if}
        </div>
      {:else}
        <div class="overflow-x-auto">
          <table class="w-full">
            <thead class="border-b border-ghost-border">
              <tr>
                {#if activeTab === 'overlap'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Actions</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Position</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Description</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Device Group</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Shadowed By</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">By Position</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">By Description</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Impact</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Dimensions</th>
                {:else if activeTab === 'unused'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Actions</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Position</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Device Group</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Days Cold</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Last Hit</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Action</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Suggestion</th>
                {:else if activeTab === 'lint'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Actions</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Position</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Description</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Device Group</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Code</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Severity</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Message</th>
                {:else if activeTab === 'lifecycle'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Actions</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Position</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Description</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Device Group</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Tags</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Reason</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Priority</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Hit Count</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Last Hit</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Message</th>
                {:else if activeTab === 'tags'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Actions</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Tag Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Color</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Classification</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Frequency</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Usage Locations</th>
                {:else if activeTab === 'compliance'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Actions</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Rule Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Position</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Framework</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Control ID</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Control Name</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Severity</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Finding</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Recommendation</th>
                {:else if activeTab === 'density'}
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Metric</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Value</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Percentage</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Severity</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Description</th>
                  <th class="text-left p-4 text-sm font-medium text-ghost-muted">Recommendation</th>
                {/if}
              </tr>
            </thead>
            <tbody>
              {#each filteredData as item, i}
                {@const overlapUUID = activeTab === 'overlap' ? getRuleUUID(item, 'overlap') : ''}
                {@const unusedUUID = activeTab === 'unused' ? getRuleUUID(item, 'unused') : ''}
                {@const lintUUID = activeTab === 'lint' ? getRuleUUID(item, 'lint') : ''}
                {@const lifecycleUUID = activeTab === 'lifecycle' ? getRuleUUID(item, 'lifecycle') : ''}
                {@const uuid = overlapUUID || unusedUUID || lintUUID || lifecycleUUID}
                <tr class="border-b border-ghost-border/50 hover:bg-ghost-surface/30 transition-colors">
                  {#if activeTab === 'overlap'}
                    <td class="p-4">
                      <button 
                        on:click={() => openInspector(item)}
                        class="text-ghost-muted hover:text-ghost-text"
                        title="View details"
                      >
                        <Eye class="w-4 h-4" />
                      </button>
                    </td>
                    <td class="p-4 font-mono text-sm">{item.shadowed_rule}</td>
                    <td class="p-4 text-sm">{item.shadowed_pos}</td>
                    <td class="p-4 text-sm max-w-xs truncate" title={item.shadowed_description || ''}>
                      {item.shadowed_description || '—'}
                    </td>
                    <td class="p-4 text-sm">{selectedDeviceGroup || 'N/A'}</td>
                    <td class="p-4 font-mono text-sm">{item.by_rule}</td>
                    <td class="p-4 text-sm">{item.by_pos}</td>
                    <td class="p-4 text-sm max-w-xs truncate" title={item.by_description || ''}>
                      {item.by_description || '—'}
                    </td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 bg-orange-500/10 text-orange-400 rounded text-xs">
                        {formatImpactScore(item.impact_score || 1.0)}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      <div class="flex flex-wrap gap-1">
                        {#if item.dims && Array.isArray(item.dims) && item.dims.length > 0}
                          {#each item.dims as dim}
                            <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs">
                              {dim}
                            </span>
                          {/each}
                        {:else}
                          <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs text-ghost-muted">
                            All dimensions
                          </span>
                        {/if}
                      </div>
                    </td>
                  {:else if activeTab === 'unused'}
                    <td class="p-4">
                      <button 
                        on:click={() => openInspector(item)}
                        class="text-ghost-muted hover:text-ghost-text"
                        title="View details"
                      >
                        <Eye class="w-4 h-4" />
                      </button>
                    </td>
                    <td class="p-4 font-mono text-sm">{item.rule_name}</td>
                    <td class="p-4 text-sm">{item.rule_pos || item.position || 0}</td>
                    <td class="p-4 text-sm">{selectedDeviceGroup || 'N/A'}</td>
                    <td class="p-4 text-sm">
                      <span class="text-orange-400">
                        {hygieneService.formatDaysCold(item.days_cold)}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      {item.last_hit ? formatTimestamp(item.last_hit) : 'Never'}
                    </td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 rounded text-xs {item.action === 'allow' ? 'bg-green-500/10 text-green-400' : 'bg-red-500/10 text-red-400'}">
                        {item.action?.toUpperCase() || 'N/A'}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      {#if item.suggest}
                        {@const suggestion = hygieneService.formatSuggestion(item.suggest)}
                        <span class="px-2 py-1 rounded text-xs {suggestion.class}">
                          {suggestion.label}
                        </span>
                      {/if}
                    </td>
                  {:else if activeTab === 'lint'}
                    <td class="p-4">
                      <button 
                        on:click={() => openInspector(item)}
                        class="text-ghost-muted hover:text-ghost-text"
                        title="View details"
                      >
                        <Eye class="w-4 h-4" />
                      </button>
                    </td>
                    <td class="p-4 font-mono text-sm">{item.rule_name}</td>
                    <td class="p-4 text-sm">{item.rule_pos || item.position || 0}</td>
                    <td class="p-4 text-sm max-w-xs truncate" title={item.rule_description || ''}>
                      {item.rule_description || '—'}
                    </td>
                    <td class="p-4 text-sm">{selectedDeviceGroup || 'N/A'}</td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs font-mono">
                        {item.code}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      {#if item.severity}
                        {@const severity = hygieneService.formatSeverity(item.severity)}
                        <span class="px-2 py-1 rounded text-xs {severity.class}">
                          {severity.label}
                        </span>
                      {/if}
                    </td>
                    <td class="p-4 text-sm max-w-md truncate" title={item.message}>
                      {item.message}
                    </td>
                  {:else if activeTab === 'lifecycle'}
                    <td class="p-4">
                      <button 
                        on:click={() => openInspector(item)}
                        class="text-ghost-muted hover:text-ghost-text"
                        title="View details"
                      >
                        <Eye class="w-4 h-4" />
                      </button>
                    </td>
                    <td class="p-4 font-mono text-sm">{item.rule_name}</td>
                    <td class="p-4 text-sm">{item.rule_pos || 0}</td>
                    <td class="p-4 text-sm max-w-xs truncate" title={item.rule_description || ''}>
                      {item.rule_description || '—'}
                    </td>
                    <td class="p-4 text-sm">{selectedDeviceGroup || 'N/A'}</td>
                    <td class="p-4 text-sm">
                      <div class="flex flex-wrap gap-1">
                        {#each (item.tags || []) as tag}
                          <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs">
                            {tag}
                          </span>
                        {/each}
                      </div>
                    </td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs">
                        {item.reason || 'N/A'}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      {#if item.priority}
                        {@const priority = hygieneService.formatSeverity(item.priority)}
                        <span class="px-2 py-1 rounded text-xs {priority.class}">
                          {priority.label}
                        </span>
                      {/if}
                    </td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs">
                        {item.hit_count !== undefined ? item.hit_count.toLocaleString() : 'N/A'}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      {item.last_hit ? formatTimestamp(item.last_hit) : 'Never'}
                    </td>
                    <td class="p-4 text-sm max-w-md truncate" title={item.message}>
                      {item.message}
                    </td>
                  {:else if activeTab === 'tags'}
                    <td class="p-4">
                      <div class="flex items-center gap-2">
                        <button 
                          on:click={() => {
                            editingTag = item.tag_name;
                            newTagName = item.tag_name;
                          }}
                          class="text-ghost-muted hover:text-neon-cyan"
                          title="Rename tag"
                        >
                          <Edit2 class="w-4 h-4" />
                        </button>
                      </div>
                    </td>
                    <td class="p-4 font-mono text-sm">
                      <div class="flex items-center gap-2">
                        {#if editingTag === item.tag_name}
                          <input
                            type="text"
                            bind:value={newTagName}
                            class="bg-ghost-surface border border-neon-cyan rounded px-2 py-1 text-sm"
                            on:keydown={(e) => {
                              if (e.key === 'Enter') {
                                // TODO: Implement rename
                                editingTag = null;
                              } else if (e.key === 'Escape') {
                                editingTag = null;
                              }
                            }}
                            autofocus
                          />
                        {:else}
                          {item.tag_name}
                        {/if}
                      </div>
                    </td>
                    <td class="p-4 text-sm">
                      {#if item.color && item.color.toLowerCase() !== 'none'}
                        {@const colorName = translateColorCode(item.color) || item.color}
                        {@const colorHex = getColorValue(item.color)}
                        {@const isHex = isHexColor(item.color)}
                        {@const bgStyle = colorHex === 'transparent' ? 'background-color: transparent; border-style: dashed;' : `background-color: ${colorHex};`}
                        <div class="flex items-center gap-3">
                          <!-- Color swatch circle with hover effect - always use inline style for accurate colors -->
                          <div 
                            class="w-10 h-10 rounded-full border-2 border-ghost-border shadow-md hover:shadow-lg hover:scale-110 transition-all duration-200 flex-shrink-0"
                            style={bgStyle}
                            title={`Color: ${colorName}${colorHex !== 'transparent' ? ` (${colorHex})` : ''}`}
                          ></div>
                          <!-- Color name/value with badge style -->
                          <div class="flex flex-col gap-0.5">
                            <span class="text-xs font-medium text-ghost-text" title={colorName}>
                              {colorName}
                            </span>
                            {#if colorHex !== 'transparent'}
                              <span class="text-[10px] text-ghost-muted">Hex: {colorHex}</span>
                            {/if}
                          </div>
                        </div>
                      {:else}
                        <div class="flex items-center gap-3">
                          <div class="w-10 h-10 rounded-full border-2 border-dashed border-ghost-border bg-ghost-surface flex-shrink-0 opacity-50" title="No color set">
                            <div class="w-full h-full flex items-center justify-center">
                              <Tag class="w-4 h-4 text-ghost-muted" />
                            </div>
                          </div>
                          <span class="text-xs text-ghost-muted italic">No color</span>
                        </div>
                      {/if}
                    </td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 rounded text-xs {
                        item.classification === 'TEMP' ? 'bg-orange-500/10 text-orange-400' :
                        item.classification === 'TEST' ? 'bg-yellow-500/10 text-yellow-400' :
                        item.classification === 'DO-NOT-DELETE' ? 'bg-red-500/10 text-red-400' :
                        'bg-ghost-surface text-ghost-text'
                      }">
                        {item.classification}
                      </span>
                    </td>
                    <td class="p-4 text-sm">
                      <span class="font-medium">{item.frequency || 0}</span>
                    </td>
                    <td class="p-4 text-sm">
                      <div class="max-w-xs">
                        <div class="flex flex-wrap gap-1">
                          {#each (item.usage_locations || []).slice(0, 3) as loc}
                            <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs truncate max-w-[100px]" title={loc}>
                              {loc}
                            </span>
                          {/each}
                          {#if (item.usage_locations || []).length > 3}
                            <span class="px-2 py-1 bg-ghost-surface text-ghost-text rounded text-xs">
                              +{(item.usage_locations || []).length - 3} more
                            </span>
                          {/if}
                        </div>
                      </div>
                    </td>
                  {:else if activeTab === 'compliance'}
                    <td class="p-4">
                      <button 
                        on:click={() => openInspector(item)}
                        class="text-ghost-muted hover:text-neon-cyan"
                        title="View details"
                      >
                        <Eye class="w-4 h-4" />
                      </button>
                    </td>
                    <td class="p-4 font-mono text-sm">{item.rule_name}</td>
                    <td class="p-4 text-sm">{item.rule_position}</td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 rounded text-xs font-medium
                        {item.framework === 'PCI-DSS' ? 'bg-blue-500/20 text-blue-400' : 
                         item.framework === 'CIS' ? 'bg-green-500/20 text-green-400' : 
                         item.framework === 'NIST' ? 'bg-purple-500/20 text-purple-400' : 
                         'bg-gray-500/20 text-gray-400'}">
                        {item.framework}
                      </span>
                    </td>
                    <td class="p-4 text-sm font-mono">{item.control_id}</td>
                    <td class="p-4 text-sm">{item.control_name}</td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 rounded text-xs font-medium
                        {item.severity === 'critical' ? 'bg-red-500/20 text-red-400' : 
                         item.severity === 'high' ? 'bg-orange-500/20 text-orange-400' : 
                         item.severity === 'medium' ? 'bg-yellow-500/20 text-yellow-400' : 
                         'bg-blue-500/20 text-blue-400'}">
                        {item.severity}
                      </span>
                    </td>
                    <td class="p-4 text-sm max-w-xs truncate" title={item.finding}>{item.finding}</td>
                    <td class="p-4 text-sm max-w-xs truncate" title={item.recommendation}>{item.recommendation}</td>
                  {:else if activeTab === 'density'}
                    <td class="p-4 font-medium text-sm">{item.metric}</td>
                    <td class="p-4 text-sm font-mono">{item.value}</td>
                    <td class="p-4 text-sm">{item.percentage}</td>
                    <td class="p-4 text-sm">
                      <span class="px-2 py-1 rounded text-xs font-medium
                        {item.severity === 'critical' ? 'bg-red-500/20 text-red-400' : 
                         item.severity === 'high' ? 'bg-orange-500/20 text-orange-400' : 
                         item.severity === 'medium' ? 'bg-yellow-500/20 text-yellow-400' : 
                         item.severity === 'low' ? 'bg-blue-500/20 text-blue-400' : 
                         'bg-gray-500/20 text-gray-400'}">
                        {item.severity}
                      </span>
                    </td>
                    <td class="p-4 text-sm max-w-md" title={item.description}>{item.description}</td>
                    <td class="p-4 text-sm max-w-md" title={item.recommendation}>{item.recommendation}</td>
                  {/if}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
      
      <!-- Results Summary Section -->
      {#if $hygieneSummary && filteredData.length > 0}
        <div class="glass-card p-6 mt-6 border-t-2 border-ghost-border">
          <h3 class="text-lg font-semibold text-ghost-text mb-4">Results Summary</h3>
          <div class="grid grid-cols-2 md:grid-cols-5 gap-4">
            <div class="text-center">
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.overlap_count}</p>
              <p class="text-sm text-ghost-muted">Shadowed Rules</p>
            </div>
            <div class="text-center">
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.unused_count}</p>
              <p class="text-sm text-ghost-muted">Unused Rules</p>
            </div>
            <div class="text-center">
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.lint_count}</p>
              <p class="text-sm text-ghost-muted">Lint Issues</p>
            </div>
            <div class="text-center">
              <p class="text-2xl font-bold text-ghost-text">{$hygieneSummary.lifecycle_count}</p>
              <p class="text-sm text-ghost-muted">Lifecycle Issues</p>
            </div>
            <div class="text-center">
              <p class="text-2xl font-bold text-ghost-text">{tagCatalog.length}</p>
              <p class="text-sm text-ghost-muted">Unique Tags</p>
            </div>
          </div>
          <div class="mt-4 pt-4 border-t border-ghost-border text-center">
            <p class="text-sm text-ghost-muted">
              Analyzed <span class="font-semibold text-ghost-text">{$hygieneSummary.total_rule_count}</span> rules
              {#if $hygieneSummary.generated_at}
                • Generated {formatTimestamp($hygieneSummary.generated_at)}
              {/if}
            </p>
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>

<!-- Inspector drawer -->
{#if showInspector && inspectorData}
  <div 
    class="fixed inset-0 bg-black/50 z-[10001]" 
    on:click={closeInspector}
    on:keydown={(e) => e.key === 'Escape' && closeInspector()}
    role="button"
    tabindex="0"
  >
    <div 
      class="fixed right-0 top-16 h-[calc(100vh-4rem)] w-2/3 bg-ghost-bg border-l border-ghost-border overflow-y-auto z-[10002]"
      on:click|stopPropagation
    >
      <div class="sticky top-0 bg-ghost-bg border-b border-ghost-border z-10 px-6 py-4 flex items-center justify-between">
        <h3 class="text-lg font-medium text-ghost-text">Inspector</h3>
        <button 
          on:click={closeInspector}
          class="text-ghost-muted hover:text-ghost-text transition-colors"
          title="Close (Esc)"
        >
          <X class="w-5 h-5" />
        </button>
      </div>
      <div class="p-6">
        
        <div class="space-y-6">
          {#if activeTab === 'overlap'}
            <div class="space-y-4">
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Shadowed Rule</h4>
                <div class="bg-ghost-surface p-3 rounded-lg">
                  <p class="font-mono text-sm text-ghost-text">{inspectorData.shadowed_rule || 'N/A'}</p>
                  <p class="text-xs text-ghost-muted mt-1">Position: {inspectorData.shadowed_pos || 'N/A'}</p>
                  {#if inspectorData.shadowed_rule_uuid}
                    <p class="text-xs text-ghost-muted mt-1">UUID: {inspectorData.shadowed_rule_uuid}</p>
                  {/if}
                </div>
              </div>
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Shadowed By</h4>
                <div class="bg-ghost-surface p-3 rounded-lg">
                  <p class="font-mono text-sm text-ghost-text">{inspectorData.by_rule || 'N/A'}</p>
                  <p class="text-xs text-ghost-muted mt-1">Position: {inspectorData.by_pos || 'N/A'}</p>
                  {#if inspectorData.by_rule_uuid}
                    <p class="text-xs text-ghost-muted mt-1">UUID: {inspectorData.by_rule_uuid}</p>
                  {/if}
                </div>
              </div>
              {#if inspectorData.why}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Reason</h4>
                  <div class="bg-ghost-surface p-3 rounded-lg">
                    <p class="text-sm text-ghost-text">{inspectorData.why}</p>
                  </div>
                </div>
              {/if}
              {#if inspectorData.dims && inspectorData.dims.length > 0}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Overlapping Dimensions</h4>
                  <div class="flex flex-wrap gap-2">
                    {#each inspectorData.dims as dim}
                      <span class="px-2 py-1 bg-neon-cyan/20 text-neon-cyan rounded text-xs">{dim}</span>
                    {/each}
                  </div>
                </div>
              {/if}
              {#if inspectorData.risk_shadowing}
                <div class="bg-red-500/10 border border-red-500/30 p-3 rounded-lg">
                  <p class="text-sm font-medium text-red-400">⚠️ Risk Shadowing Detected</p>
                  <p class="text-xs text-ghost-muted mt-1">A DENY rule is being shadowed by an ALLOW rule, which is a security risk.</p>
                </div>
              {/if}
            </div>
          {:else if activeTab === 'unused'}
            <div class="space-y-4">
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Rule Name</h4>
                <div class="bg-ghost-surface p-3 rounded-lg">
                  <p class="font-mono text-sm text-ghost-text">{inspectorData.rule_name || 'N/A'}</p>
                  <p class="text-xs text-ghost-muted mt-1">Position: {inspectorData.rule_pos || inspectorData.position || 'N/A'}</p>
                  {#if inspectorData.uuid}
                    <p class="text-xs text-ghost-muted mt-1">UUID: {inspectorData.uuid}</p>
                  {/if}
                </div>
              </div>
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Usage Statistics</h4>
                <div class="bg-ghost-surface p-3 rounded-lg space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Days Cold:</span>
                    <span class="text-sm text-ghost-text font-medium">{inspectorData.days_cold || 0}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Hit Count:</span>
                    <span class="text-sm text-ghost-text font-medium">{inspectorData.hit_count || 0}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Last Hit:</span>
                    <span class="text-sm text-ghost-text font-medium">
                      {inspectorData.last_hit ? formatTimestamp(inspectorData.last_hit) : 'Never'}
                    </span>
                  </div>
                </div>
              </div>
              {#if inspectorData.why}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Reason</h4>
                  <div class="bg-ghost-surface p-3 rounded-lg">
                    <p class="text-sm text-ghost-text">{inspectorData.why}</p>
                  </div>
                </div>
              {/if}
              {#if inspectorData.suggest}
                {@const suggestion = hygieneService.formatSuggestion(inspectorData.suggest)}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Suggestion</h4>
                  <div class="bg-ghost-surface p-3 rounded-lg">
                    <span class="px-2 py-1 rounded text-xs {suggestion.class}">
                      {suggestion.label}
                    </span>
                  </div>
                </div>
              {/if}
            </div>
          {:else if activeTab === 'lint'}
            <div class="space-y-4">
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Rule Name</h4>
                <div class="bg-ghost-surface p-3 rounded-lg">
                  <p class="font-mono text-sm text-ghost-text">{inspectorData.rule_name || 'N/A'}</p>
                  <p class="text-xs text-ghost-muted mt-1">Position: {inspectorData.rule_pos || inspectorData.position || 'N/A'}</p>
                  {#if inspectorData.uuid}
                    <p class="text-xs text-ghost-muted mt-1">UUID: {inspectorData.uuid}</p>
                  {/if}
                </div>
              </div>
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Issue Details</h4>
                <div class="bg-ghost-surface p-3 rounded-lg space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Code:</span>
                    <span class="text-sm text-ghost-text font-mono">{inspectorData.code || 'N/A'}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Severity:</span>
                    {#if inspectorData.severity}
                      {@const severity = hygieneService.formatSeverity(inspectorData.severity)}
                      <span class="px-2 py-1 rounded text-xs {severity.class}">
                        {severity.label}
                      </span>
                    {:else}
                      <span class="text-sm text-ghost-text">N/A</span>
                    {/if}
                  </div>
                </div>
              </div>
              {#if inspectorData.message}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Message</h4>
                  <div class="bg-ghost-surface p-3 rounded-lg">
                    <p class="text-sm text-ghost-text">{inspectorData.message}</p>
                  </div>
                </div>
              {/if}
              {#if inspectorData.fix_hint}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Fix Hint</h4>
                  <div class="bg-neon-cyan/10 border border-neon-cyan/30 p-3 rounded-lg">
                    <p class="text-sm text-ghost-text">{inspectorData.fix_hint}</p>
                  </div>
                </div>
              {/if}
            </div>
          {:else if activeTab === 'lifecycle'}
            <div class="space-y-4">
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Rule Name</h4>
                <div class="bg-ghost-surface p-3 rounded-lg">
                  <p class="font-mono text-sm text-ghost-text">{inspectorData.rule_name || 'N/A'}</p>
                  <p class="text-xs text-ghost-muted mt-1">Position: {inspectorData.rule_pos || 'N/A'}</p>
                  {#if inspectorData.uuid}
                    <p class="text-xs text-ghost-muted mt-1">UUID: {inspectorData.uuid}</p>
                  {/if}
                </div>
              </div>
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Lifecycle Details</h4>
                <div class="bg-ghost-surface p-3 rounded-lg space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Reason:</span>
                    <span class="text-sm text-ghost-text">{inspectorData.reason || 'N/A'}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Priority:</span>
                    {#if inspectorData.priority}
                      {@const priority = hygieneService.formatSeverity(inspectorData.priority)}
                      <span class="px-2 py-1 rounded text-xs {priority.class}">
                        {priority.label}
                      </span>
                    {:else}
                      <span class="text-sm text-ghost-text">N/A</span>
                    {/if}
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Hit Count:</span>
                    <span class="text-sm text-ghost-text font-medium">
                      {inspectorData.hit_count !== undefined ? inspectorData.hit_count.toLocaleString() : 'N/A'}
                    </span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Last Hit:</span>
                    <span class="text-sm text-ghost-text font-medium">
                      {inspectorData.last_hit ? formatTimestamp(inspectorData.last_hit) : 'Never'}
                    </span>
                  </div>
                  {#if inspectorData.created_at}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Created At:</span>
                      <span class="text-sm text-ghost-text">{formatTimestamp(inspectorData.created_at)}</span>
                    </div>
                  {/if}
                  {#if inspectorData.days_old !== undefined && inspectorData.days_old !== null}
                    <div class="flex justify-between">
                      <span class="text-sm text-ghost-muted">Days Old:</span>
                      <span class="text-sm text-ghost-text">{inspectorData.days_old}</span>
                    </div>
                  {/if}
                </div>
              </div>
              {#if inspectorData.tags && inspectorData.tags.length > 0}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Tags</h4>
                  <div class="flex flex-wrap gap-2">
                    {#each inspectorData.tags as tag}
                      <span class="px-2 py-1 bg-neon-cyan/20 text-neon-cyan rounded text-xs">{tag}</span>
                    {/each}
                  </div>
                </div>
              {/if}
              {#if inspectorData.message}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Message</h4>
                  <div class="bg-ghost-surface p-3 rounded-lg">
                    <p class="text-sm text-ghost-text">{inspectorData.message}</p>
                  </div>
                </div>
              {/if}
            </div>
          {:else if activeTab === 'tags'}
            <div class="space-y-4">
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Tag Name</h4>
                <div class="bg-ghost-surface p-3 rounded-lg">
                  <p class="font-mono text-sm text-ghost-text">{inspectorData.tag_name || 'N/A'}</p>
                  <p class="text-xs text-ghost-muted mt-1">Classification: {inspectorData.classification || 'STANDARD'}</p>
                </div>
              </div>
              <div>
                <h4 class="text-sm font-medium text-ghost-muted mb-2">Usage Statistics</h4>
                <div class="bg-ghost-surface p-3 rounded-lg space-y-2">
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Frequency:</span>
                    <span class="text-sm text-ghost-text font-medium">{inspectorData.frequency || 0}</span>
                  </div>
                  <div class="flex justify-between">
                    <span class="text-sm text-ghost-muted">Last Used:</span>
                    <span class="text-sm text-ghost-text font-medium">
                      {inspectorData.last_used ? formatTimestamp(inspectorData.last_used) : 'Never'}
                    </span>
                  </div>
                </div>
              </div>
              {#if inspectorData.usage_locations && inspectorData.usage_locations.length > 0}
                <div>
                  <h4 class="text-sm font-medium text-ghost-muted mb-2">Usage Locations</h4>
                  <div class="bg-ghost-surface p-3 rounded-lg">
                    <div class="flex flex-wrap gap-2">
                      {#each inspectorData.usage_locations as loc}
                        <span class="px-2 py-1 bg-neon-cyan/20 text-neon-cyan rounded text-xs">{loc}</span>
                      {/each}
                    </div>
                  </div>
                </div>
              {/if}
            </div>
          {:else}
            <pre class="bg-ghost-surface p-4 rounded-lg text-sm overflow-x-auto">
{JSON.stringify(inspectorData, null, 2)}
            </pre>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}

<!-- Bulk Tag Edit Modal -->
{#if showBulkEditModal}
  <div 
    class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-6"
    on:click={() => showBulkEditModal = false}
  >
    <div 
      class="glass-card max-w-2xl w-full p-6 border border-neon-cyan/30"
      on:click|stopPropagation
    >
      <div class="flex items-center justify-between mb-6">
        <h3 class="text-xl font-semibold text-ghost-text">Bulk Tag Refactor</h3>
        <button 
          on:click={() => showBulkEditModal = false}
          class="text-ghost-muted hover:text-ghost-text"
        >
          <X class="w-5 h-5" />
        </button>
      </div>
      
      <p class="text-sm text-ghost-muted mb-4">
        Define tag rename mappings. Tags matching the pattern will be replaced with standardized names across all rules and objects.
      </p>
      
      <div class="space-y-3 max-h-96 overflow-y-auto mb-4">
        {#each tagCatalog.filter((t) => t.classification === 'TEMP' || t.classification === 'TEST') as tag}
          {@const currentMapping = bulkEditMappings.get(tag.tag_name) || ''}
          <div class="flex items-center gap-3 p-3 bg-ghost-surface rounded-lg">
            <span class="font-mono text-sm text-ghost-text flex-1">{tag.tag_name}</span>
            <span class="text-sm text-ghost-muted">→</span>
            <input
              type="text"
              value={currentMapping}
              on:input={(e) => {
                const value = e.currentTarget.value.trim();
                const newMappings = new Map(bulkEditMappings);
                if (value) {
                  newMappings.set(tag.tag_name, value);
                } else {
                  newMappings.delete(tag.tag_name);
                }
                bulkEditMappings = newMappings;
              }}
              placeholder="New tag name"
              class="bg-ghost-bg border border-ghost-border rounded px-3 py-2 text-sm text-ghost-text flex-1"
            />
          </div>
        {/each}
      </div>
      
      <div class="flex items-center justify-end gap-3">
        <button 
          class="ghost-button px-4 py-2"
          on:click={() => {
            showBulkEditModal = false;
            bulkEditMappings = new Map();
          }}
        >
          Cancel
        </button>
        <button 
          class="neon-button px-4 py-2 flex items-center gap-2"
          on:click={async () => {
            // TODO: Implement bulk tag rename via backend
            notificationService.info(`Bulk Tag Refactor: Would rename ${bulkEditMappings.size} tags`);
            showBulkEditModal = false;
            bulkEditMappings = new Map();
          }}
          disabled={bulkEditMappings.size === 0}
        >
          <Save class="w-4 h-4" />
          Apply Changes
        </button>
      </div>
    </div>
  </div>
{/if}