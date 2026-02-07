<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    Hammer, GitMerge, RefreshCw, Play, Eye, Layers, Plus, Scissors, 
    Shield, CheckCircle, XCircle, ArrowRight, Save, FileDiff, Zap, 
    Filter, Search, ChevronRight, ChevronDown, Settings, Download,
    Upload, History, AlertTriangle, Clock, Users, FileText, Copy,
    Trash2, Edit, MoreVertical, Check, X, RotateCcw, Archive,
    AlertCircle, Info, Tag, Lock, Unlock, ExternalLink
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall, apiClient } from '$lib/api/client';
  import { platformStore } from '$lib/stores/platform';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import { userStore } from '$lib/stores/user';
  import type { 
    SecurityRule, Transformation, TransformationSet, TransformationSetStatus,
    SimulationResult, DiffResult, PolicyForgeTab, RuleFilter, SortCriteria,
    MergeStrategy, SplitCriteria, ValidationError, ValidationWarning
  } from '$lib/types/policy-forge';

  // ============================================================================
  // State Management
  // ============================================================================
  
  // Data state
  let deviceGroups: string[] = [];
  let selectedDeviceGroup: string | null = null;
  let selectedLocation: 'pre-rulebase' | 'post-rulebase' = 'pre-rulebase';
  let rules: SecurityRule[] = [];
  let preRules: SecurityRule[] = [];
  let postRules: SecurityRule[] = [];
  
  // Selection state
  let selectedRules: Set<string> = new Set();
  let hoveredRule: string | null = null;
  
  // Transformation workspace
  let currentTransformationSet: TransformationSet | null = null;
  let transformationSets: TransformationSet[] = [];
  
  // UI state
  let activeTab: PolicyForgeTab = 'workspace';
  let expandedSections: Set<string> = new Set(['pre-rulebase', 'post-rulebase']);
  let searchQuery = '';
  let filterCriteria: Partial<RuleFilter> = {};
  let sortBy: SortCriteria = { field: 'position', direction: 'asc' };
  
  // Async state
  let loading = false;
  let loadingMessage = '';
  let error: string | null = null;
  
  // Simulation/Preview
  let simulationResult: SimulationResult | null = null;
  let diffResult: DiffResult | null = null;
  
  // Modals
  let showMergeModal = false;
  let showSplitModal = false;
  let showSimulationModal = false;
  let showDiffModal = false;
  let showApprovalModal = false;
  let showExportModal = false;
  let showImportModal = false;
  let showNewSetModal = false;
  let showTemplateModal = false;
  let showSettingsDropdown = false;
  
  // Form state
  let newSetName = '';
  let newSetDescription = '';
  let newSetRequiresApproval = false;
  let mergeTargetName = '';
  let splitBy: 'service' | 'application' | 'source_zone' | 'destination_zone' = 'service';
  let splitNamingPattern = '{original}-{criterion}-{index}';
  let exportFormat: 'json' | 'yaml' = 'json';
  let importData = '';

  // ============================================================================
  // Lifecycle
  // ============================================================================
  
  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    await loadDeviceGroups();
    await loadTransformationSets();
  });

  // ============================================================================
  // Data Loading
  // ============================================================================
  
  async function loadDeviceGroups() {
    if (!$activeConnection) return;
    try {
      const { apiClient } = await import('$lib/api/client');
      deviceGroups = await apiClient.get<string[]>('/api/pa/device-groups');
    } catch (err) {
      console.error('Failed to load device groups:', err);
      deviceGroups = [];
    }
  }

  async function loadRulebase() {
    if (!selectedDeviceGroup || !$activeConnection) return;
    
    loading = true;
    loadingMessage = 'Loading rulebase...';
    error = null;
    
    try {
      const deviceGroupForApi = selectedDeviceGroup === 'Shared' ? null : selectedDeviceGroup;
      const response = await apiClient.post<[SecurityRule[], any[]]>('/api/policy/rules-with-groups', {
        deviceGroup: deviceGroupForApi
      });
      
      // Extract rules from response (first element of tuple)
      const allRules = response[0] || [];
      
      // Normalize and separate rules
      preRules = allRules
        .filter((r: any) => r.location === 'pre-rulebase' || !r.location)
        .map(normalizeRule);
      postRules = allRules
        .filter((r: any) => r.location === 'post-rulebase')
        .map(normalizeRule);
      rules = [...preRules, ...postRules];
      
      // Clear selections when changing device group
      selectedRules.clear();
      selectedRules = selectedRules;
      
      console.log(`Loaded ${rules.length} rules for device group: ${selectedDeviceGroup}`);
    } catch (err: any) {
      console.error('Failed to load rulebase:', err);
      error = err?.message || 'Failed to load rulebase';
      rules = [];
      preRules = [];
      postRules = [];
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  function normalizeRule(rule: any): SecurityRule {
    return {
      uuid: rule.uuid || rule.id || crypto.randomUUID(),
      name: rule.name || 'Unnamed Rule',
      description: rule.description,
      position: rule.position ?? 0,
      location: rule.location === 'post-rulebase' ? 'post-rulebase' : 'pre-rulebase',
      deviceGroup: selectedDeviceGroup || '',
      sourceZones: rule.source_zones || rule.sourceZones || [],
      destinationZones: rule.destination_zones || rule.destinationZones || [],
      sourceAddresses: rule.source_addresses || rule.sourceAddresses || [],
      destinationAddresses: rule.destination_addresses || rule.destinationAddresses || [],
      sourceUsers: rule.source_users || rule.sourceUsers || [],
      services: rule.services || [],
      applications: rule.applications || [],
      action: rule.action || 'allow',
      disabled: rule.disabled || false,
      logSetting: rule.log_setting || rule.logSetting,
      logStart: rule.log_start ?? rule.logStart ?? false,
      logEnd: rule.log_end ?? rule.logEnd ?? true,
      tags: rule.tags || [],
      groupTag: rule.group_tag || rule.groupTag,
      schedule: rule.schedule,
      profileSetting: rule.profile_setting || rule.profileSetting,
      hitCount: rule.hit_count || rule.hitCount,
      lastHitAt: rule.last_hit_at || rule.lastHitAt,
    };
  }

  async function loadTransformationSets() {
    try {
      const params = new URLSearchParams();
      if (selectedDeviceGroup) params.append('device_group', selectedDeviceGroup);
      params.append('limit', '50');
      params.append('offset', '0');
      const response = await apiClient.get<{ items: TransformationSet[] }>(`/api/pa/policy-forge/transformation-sets?${params.toString()}`);
      transformationSets = response.items || [];
    } catch (err) {
      console.error('Failed to load transformation sets:', err);
      transformationSets = [];
    }
  }

  // ============================================================================
  // Reactive Statements
  // ============================================================================
  
  $: if (selectedDeviceGroup && $activeConnection) {
    loadRulebase();
  }
  
  $: filteredPreRules = filterAndSortRules(preRules);
  $: filteredPostRules = filterAndSortRules(postRules);
  
  function filterAndSortRules(ruleList: SecurityRule[]): SecurityRule[] {
    let filtered = ruleList.filter(r => {
      // Search query filter
      if (searchQuery) {
        const query = searchQuery.toLowerCase();
        const matchesSearch = 
          r.name.toLowerCase().includes(query) ||
          r.description?.toLowerCase().includes(query) ||
          r.tags.some(t => t.toLowerCase().includes(query)) ||
          r.applications.some(a => a.toLowerCase().includes(query)) ||
          r.services.some(s => s.toLowerCase().includes(query)) ||
          r.groupTag?.toLowerCase().includes(query) ||
          r.deviceGroup?.toLowerCase().includes(query);
        if (!matchesSearch) return false;
      }
      
      // Filter criteria
      if (filterCriteria.actions?.length && !filterCriteria.actions.includes(r.action)) {
        return false;
      }
      if (filterCriteria.isDisabled !== undefined && r.disabled !== filterCriteria.isDisabled) {
        return false;
      }
      
      return true;
    });
    
    // Sort
    filtered.sort((a, b) => {
      const aVal = a[sortBy.field];
      const bVal = b[sortBy.field];
      const direction = sortBy.direction === 'asc' ? 1 : -1;
      
      if (typeof aVal === 'string' && typeof bVal === 'string') {
        return aVal.localeCompare(bVal) * direction;
      }
      if (typeof aVal === 'number' && typeof bVal === 'number') {
        return (aVal - bVal) * direction;
      }
      return 0;
    });
    
    return filtered;
  }

  // ============================================================================
  // UI Interaction Handlers
  // ============================================================================
  
  function toggleSection(section: string) {
    if (expandedSections.has(section)) {
      expandedSections.delete(section);
    } else {
      expandedSections.add(section);
    }
    expandedSections = expandedSections;
  }

  function toggleRuleSelection(ruleUuid: string) {
    if (selectedRules.has(ruleUuid)) {
      selectedRules.delete(ruleUuid);
    } else {
      selectedRules.add(ruleUuid);
    }
    selectedRules = selectedRules;
  }

  function selectAllRules(ruleList: SecurityRule[]) {
    ruleList.forEach(rule => {
      if (rule.uuid) {
        selectedRules.add(rule.uuid);
      }
    });
    selectedRules = selectedRules;
  }

  function deselectAllRules() {
    selectedRules.clear();
    selectedRules = selectedRules;
  }

  function getSelectedRules(): SecurityRule[] {
    return rules.filter(r => selectedRules.has(r.uuid));
  }

  // ============================================================================
  // Transformation Set Management
  // ============================================================================
  
  async function createTransformationSet() {
    if (!newSetName.trim()) {
      error = 'Please enter a name for the transformation set';
      return;
    }
    
    loading = true;
    loadingMessage = 'Creating transformation set...';
    
    try {
      const response = await apiClient.post<TransformationSet>('/api/pa/policy-forge/transformation-sets', {
        name: newSetName.trim(),
        description: newSetDescription.trim() || undefined,
        device_group: selectedDeviceGroup,
        location: selectedLocation,
        requires_approval: newSetRequiresApproval,
      });
      
      currentTransformationSet = response;
      transformationSets = [response, ...transformationSets];
      showNewSetModal = false;
      newSetName = '';
      newSetDescription = '';
      newSetRequiresApproval = false;
    } catch (err: any) {
      error = err?.message || 'Failed to create transformation set';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function loadTransformationSet(setId: string) {
    loading = true;
    loadingMessage = 'Loading transformation set...';
    
    try {
      currentTransformationSet = await apiClient.get<TransformationSet>(`/api/pa/policy-forge/transformation-sets/${setId}`);
    } catch (err: any) {
      error = err?.message || 'Failed to load transformation set';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function deleteTransformationSet(setId: string) {
    if (!confirm('Are you sure you want to delete this transformation set?')) {
      return;
    }
    
    loading = true;
    
    try {
      await apiClient.delete(`/api/pa/policy-forge/transformation-sets/${setId}`);
      transformationSets = transformationSets.filter(s => s.id !== setId);
      if (currentTransformationSet?.id === setId) {
        currentTransformationSet = null;
      }
    } catch (err: any) {
      error = err?.message || 'Failed to delete transformation set';
    } finally {
      loading = false;
    }
  }

  // ============================================================================
  // Transformation Operations
  // ============================================================================
  
  async function addMergeTransformation() {
    if (!currentTransformationSet) {
      showNewSetModal = true;
      return;
    }
    
    if (selectedRules.size < 2) {
      error = 'Please select at least 2 rules to merge';
      return;
    }
    
    loading = true;
    loadingMessage = 'Creating merge transformation...';
    
    try {
      const result = await apiClient.post(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/merge`, {
        source_rule_uuids: Array.from(selectedRules),
        target_name: mergeTargetName || undefined,
      });
      
      // Refresh the transformation set
      await loadTransformationSet(currentTransformationSet.id);
      
      showMergeModal = false;
      mergeTargetName = '';
      selectedRules.clear();
      selectedRules = selectedRules;
    } catch (err: any) {
      error = err?.message || 'Failed to add merge transformation';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function addSplitTransformation() {
    if (!currentTransformationSet) {
      showNewSetModal = true;
      return;
    }
    
    if (selectedRules.size !== 1) {
      error = 'Please select exactly 1 rule to split';
      return;
    }
    
    loading = true;
    loadingMessage = 'Creating split transformation...';
    
    try {
      const result = await apiClient.post(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/split`, {
        source_rule_uuid: Array.from(selectedRules)[0],
        split_by: splitBy,
        naming_pattern: splitNamingPattern,
      });
      
      await loadTransformationSet(currentTransformationSet.id);
      
      showSplitModal = false;
      selectedRules.clear();
      selectedRules = selectedRules;
    } catch (err: any) {
      error = err?.message || 'Failed to add split transformation';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function removeTransformation(transformationId: string) {
    if (!currentTransformationSet) return;
    
    try {
      await apiClient.delete(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/transformations/${transformationId}`);
      
      await loadTransformationSet(currentTransformationSet.id);
    } catch (err: any) {
      error = err?.message || 'Failed to remove transformation';
    }
  }

  // ============================================================================
  // Validation, Simulation & Execution
  // ============================================================================
  
  async function validateTransformationSet() {
    if (!currentTransformationSet) return;
    
    loading = true;
    loadingMessage = 'Validating transformations...';
    
    try {
      const result = await apiCall<{ valid: boolean; errors: ValidationError[] }>(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/validate`, { method: 'POST' });
      
      await loadTransformationSet(currentTransformationSet.id);
      
      if (result.valid) {
        // Show success notification
      } else {
        error = `Validation failed: ${result.errors.map(e => e.message).join(', ')}`;
      }
    } catch (err: any) {
      error = err?.message || 'Validation failed';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function simulateTransformationSet() {
    if (!currentTransformationSet) return;
    
    loading = true;
    loadingMessage = 'Running simulation...';
    
    try {
      simulationResult = await apiClient.post<SimulationResult>(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/simulate`, {
        analyze_impact: true,
        detect_conflicts: true,
        validate_syntax: true,
        check_shadowing: true,
      });
      
      activeTab = 'simulation';
    } catch (err: any) {
      error = err?.message || 'Simulation failed';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function generateDiff() {
    if (!currentTransformationSet) return;
    
    loading = true;
    loadingMessage = 'Generating diff...';
    
    try {
      diffResult = await apiClient.get<DiffResult>(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/diff`);
      
      activeTab = 'diff';
    } catch (err: any) {
      error = err?.message || 'Failed to generate diff';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function executeTransformationSet(dryRun = false) {
    if (!currentTransformationSet) return;
    
    if (!dryRun) {
      const confirmMsg = currentTransformationSet.requiresApproval && currentTransformationSet.status !== 'approved'
        ? 'This transformation set requires approval. Request approval?'
        : `Apply ${currentTransformationSet.transformations.length} transformation(s) to Panorama? This will modify your rulebase.`;
      
      if (!confirm(confirmMsg)) {
        return;
      }
    }
    
    loading = true;
    loadingMessage = dryRun ? 'Running dry run...' : 'Applying transformations...';
    
    try {
      const result = await apiClient.post(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/execute`, {
        dry_run: dryRun,
        stop_on_error: true,
        create_rollback_point: true,
      });
      
      await loadTransformationSet(currentTransformationSet.id);
      
      if (!dryRun) {
        // Reload rulebase to show changes
        await loadRulebase();
      }
    } catch (err: any) {
      error = err?.message || 'Execution failed';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  async function rollbackTransformationSet() {
    if (!currentTransformationSet) return;
    
    const reason = prompt('Enter reason for rollback:');
    if (!reason) return;
    
    loading = true;
    loadingMessage = 'Rolling back...';
    
    try {
      await apiClient.post(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/rollback`, {
        reason,
      });
      
      await loadTransformationSet(currentTransformationSet.id);
      await loadRulebase();
    } catch (err: any) {
      error = err?.message || 'Rollback failed';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  // ============================================================================
  // Export/Import
  // ============================================================================
  
  async function exportTransformationSet() {
    if (!currentTransformationSet) return;
    
    try {
      const result = await apiClient.get<{ format: string; data: string }>(`/api/pa/policy-forge/transformation-sets/${currentTransformationSet.id}/export?format=${exportFormat}`);
      
      // Download the file
      const blob = new Blob([result.data], { type: 'text/plain' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${currentTransformationSet.name}.${exportFormat}`;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
      
      showExportModal = false;
    } catch (err: any) {
      error = err?.message || 'Export failed';
    }
  }

  async function importTransformationSet() {
    if (!importData.trim()) {
      error = 'Please enter data to import';
      return;
    }
    
    loading = true;
    loadingMessage = 'Importing transformation set...';
    
    try {
      const result = await apiClient.post<{ set: TransformationSet }>('/api/pa/policy-forge/transformation-sets/import', {
        data: importData,
        format: exportFormat,
        target_device_group: selectedDeviceGroup,
        target_location: selectedLocation,
      });
      
      currentTransformationSet = result.set;
      transformationSets = [result.set, ...transformationSets];
      showImportModal = false;
      importData = '';
    } catch (err: any) {
      error = err?.message || 'Import failed';
    } finally {
      loading = false;
      loadingMessage = '';
    }
  }

  // ============================================================================
  // Helper Functions
  // ============================================================================
  
  function getStatusColor(status: string): string {
    const colors: Record<string, string> = {
      draft: 'bg-gray-500/20 text-gray-400',
      validating: 'bg-blue-500/20 text-blue-400',
      validated: 'bg-green-500/20 text-green-400',
      pending_approval: 'bg-yellow-500/20 text-yellow-400',
      approved: 'bg-green-500/20 text-green-400',
      rejected: 'bg-red-500/20 text-red-400',
      executing: 'bg-blue-500/20 text-blue-400',
      completed: 'bg-green-500/20 text-green-400',
      failed: 'bg-red-500/20 text-red-400',
      rolled_back: 'bg-orange-500/20 text-orange-400',
    };
    return colors[status] || 'bg-gray-500/20 text-gray-400';
  }

  function getActionColor(action: string): string {
    return action === 'allow' ? 'bg-green-500/20 text-green-400' : 'bg-red-500/20 text-red-400';
  }

  function formatTransformationType(type: string): string {
    return type.replace(/_/g, ' ').replace(/\b\w/g, l => l.toUpperCase());
  }

  function getRecommendationColor(rec: string): string {
    const colors: Record<string, string> = {
      proceed: 'text-green-400',
      proceed_with_caution: 'text-yellow-400',
      review_required: 'text-orange-400',
      not_recommended: 'text-red-400',
      blocked: 'text-red-500',
    };
    return colors[rec] || 'text-gray-400';
  }

  function closeError() {
    error = null;
  }

  // Helper functions for transformation type checking
  function getMergeSourceCount(transformation: Transformation): number {
    if (transformation.type === 'merge') {
      return transformation.sourceRules?.length || 0;
    }
    return 0;
  }

  function getMergeTargetName(transformation: Transformation): string {
    if (transformation.type === 'merge') {
      return transformation.targetRule?.name || 'Unnamed';
    }
    return 'Unnamed';
  }

  function getSplitSourceName(transformation: Transformation): string {
    if (transformation.type === 'split' || transformation.type === 'split_by_service' || transformation.type === 'split_by_application' || transformation.type === 'split_by_zone') {
      return transformation.sourceRule?.name || 'Unnamed';
    }
    return 'Unnamed';
  }

  function getSplitTargetCount(transformation: Transformation): number {
    if (transformation.type === 'split' || transformation.type === 'split_by_service' || transformation.type === 'split_by_application' || transformation.type === 'split_by_zone') {
      return transformation.targetRules?.length || 0;
    }
    return 0;
  }

  function getModifySourceName(transformation: Transformation): string {
    if (transformation.type === 'tighten_cidrs' || transformation.type === 'standardize_logging' || transformation.type === 'normalize_naming' || transformation.type === 'add_tags' || transformation.type === 'remove_tags' || transformation.type === 'set_profile' || transformation.type === 'enable_rule' || transformation.type === 'disable_rule') {
      return transformation.sourceRule?.name || 'Unnamed';
    }
    return 'Unnamed';
  }
</script>

<svelte:head>
  <title>Policy Forge - PA \ CNTRL</title>
</svelte:head>

<div class="space-y-6">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-3xl font-bold text-ghost-text mb-2">Policy Forge</h1>
      <p class="text-ghost-muted">Enterprise rule transformation & refactor engine</p>
    </div>
    
    <div class="flex items-center gap-3">
      <!-- Device Group Selector -->
      <select 
        bind:value={selectedDeviceGroup}
        class="bg-ghost-card border border-ghost-border rounded-lg px-3 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan"
      >
        <option value={null}>Select Device Group...</option>
        <option value="Shared">Shared</option>
        {#each deviceGroups as dg}
          <option value={dg}>{dg}</option>
        {/each}
      </select>
      
      <!-- Location Selector -->
      {#if rules.length > 0}
        <select 
          bind:value={selectedLocation}
          class="bg-ghost-card border border-ghost-border rounded-lg px-3 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan"
        >
          <option value="pre-rulebase">Pre-Rulebase</option>
          <option value="post-rulebase">Post-Rulebase</option>
        </select>
      {/if}
      
      <!-- Action Buttons -->
      {#if currentTransformationSet}
        <div class="flex items-center gap-2">
          <button
            on:click={validateTransformationSet}
            class="neon-button-secondary flex items-center gap-2"
            disabled={loading}
          >
            <Check class="w-4 h-4" />
            Validate
          </button>
          <button
            on:click={simulateTransformationSet}
            class="neon-button-secondary flex items-center gap-2"
            disabled={loading}
          >
            <Play class="w-4 h-4" />
            Simulate
          </button>
          <button
            on:click={generateDiff}
            class="neon-button-secondary flex items-center gap-2"
            disabled={loading}
          >
            <FileDiff class="w-4 h-4" />
            Diff
          </button>
          <button
            on:click={() => executeTransformationSet(false)}
            class="neon-button flex items-center gap-2"
            disabled={loading || !['validated', 'approved'].includes(currentTransformationSet.status)}
          >
            <Save class="w-4 h-4" />
            Apply
          </button>
        </div>
      {/if}
      
      <!-- Settings Dropdown -->
      <div class="relative">
        <button
          on:click={() => showSettingsDropdown = !showSettingsDropdown}
          class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
        >
          <MoreVertical class="w-5 h-5" />
        </button>
        
        {#if showSettingsDropdown}
          <div class="absolute right-0 mt-2 w-48 bg-ghost-card border border-ghost-border rounded-lg shadow-xl z-50">
            <button
              on:click={() => { showNewSetModal = true; showSettingsDropdown = false; }}
              class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface flex items-center gap-2"
            >
              <Plus class="w-4 h-4" /> New Set
            </button>
            <button
              on:click={() => { showImportModal = true; showSettingsDropdown = false; }}
              class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface flex items-center gap-2"
            >
              <Upload class="w-4 h-4" /> Import
            </button>
            {#if currentTransformationSet}
              <button
                on:click={() => { showExportModal = true; showSettingsDropdown = false; }}
                class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface flex items-center gap-2"
              >
                <Download class="w-4 h-4" /> Export
              </button>
              {#if currentTransformationSet.rollbackAvailable}
                <button
                  on:click={() => { rollbackTransformationSet(); showSettingsDropdown = false; }}
                  class="w-full px-4 py-2 text-left text-sm text-red-400 hover:bg-ghost-surface flex items-center gap-2"
                >
                  <RotateCcw class="w-4 h-4" /> Rollback
                </button>
              {/if}
            {/if}
          </div>
        {/if}
      </div>
    </div>
  </div>

  <!-- Error Display -->
  {#if error}
    <div class="bg-red-500/10 border border-red-500/30 rounded-lg p-4 flex items-start justify-between">
      <div class="flex items-start gap-3">
        <AlertCircle class="w-5 h-5 text-red-400 flex-shrink-0 mt-0.5" />
        <div>
          <p class="text-red-400 font-medium">Error</p>
          <p class="text-red-300 text-sm mt-1">{error}</p>
        </div>
      </div>
      <button on:click={closeError} class="text-red-400 hover:text-red-300">
        <X class="w-5 h-5" />
      </button>
    </div>
  {/if}

  <!-- Current Transformation Set Banner -->
  {#if currentTransformationSet}
    <div class="glass-card p-4 flex items-center justify-between">
      <div class="flex items-center gap-4">
        <div class="p-2 rounded-lg bg-neon-cyan/10">
          <Hammer class="w-6 h-6 text-neon-cyan" />
        </div>
        <div>
          <h3 class="font-semibold text-ghost-text">{currentTransformationSet.name}</h3>
          <p class="text-sm text-ghost-muted">
            {currentTransformationSet.transformations.length} transformation(s) • 
            <span class="capitalize">{currentTransformationSet.status.replace(/_/g, ' ')}</span>
          </p>
        </div>
        <span class="px-2 py-1 rounded text-xs {getStatusColor(currentTransformationSet.status)}">
          {currentTransformationSet.status.replace(/_/g, ' ').toUpperCase()}
        </span>
      </div>
      <button
        on:click={() => currentTransformationSet = null}
        class="text-ghost-muted hover:text-ghost-text"
      >
        <X class="w-5 h-5" />
      </button>
    </div>
  {/if}

  <!-- Main Content -->
  {#if !$activeConnection}
    {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
    <div class="glass-card p-12 text-center">
      <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
        <Hammer class="w-8 h-8 text-ghost-muted" />
      </div>
      <h2 class="text-2xl font-semibold mb-4">{errorMsg.title}</h2>
      <p class="text-ghost-muted max-w-2xl mx-auto">{errorMsg.message}</p>
    </div>
  {:else if loading}
    <div class="glass-card p-12 text-center">
      <RefreshCw class="w-8 h-8 text-neon-cyan animate-spin mx-auto mb-4" />
      <p class="text-ghost-muted">{loadingMessage || 'Loading...'}</p>
    </div>
  {:else if !selectedDeviceGroup}
    <div class="glass-card p-12 text-center">
      <Hammer class="w-16 h-16 text-ghost-muted mx-auto mb-4" />
      <p class="text-ghost-muted">Select a device group to begin</p>
    </div>
  {:else if rules.length === 0}
    <div class="glass-card p-12 text-center">
      <Layers class="w-16 h-16 text-ghost-muted mx-auto mb-4" />
      <p class="text-ghost-muted">No rules found in selected device group</p>
    </div>
  {:else}
    <!-- Tab Navigation -->
    <div class="flex items-center gap-2 border-b border-ghost-border">
      <button
        on:click={() => activeTab = 'workspace'}
        class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'workspace' ? 'text-neon-cyan border-b-2 border-neon-cyan' : 'text-ghost-muted hover:text-ghost-text'}"
      >
        <Layers class="w-4 h-4 inline mr-2" />
        Workspace
      </button>
      <button
        on:click={() => activeTab = 'transformations'}
        class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'transformations' ? 'text-neon-cyan border-b-2 border-neon-cyan' : 'text-ghost-muted hover:text-ghost-text'}"
      >
        <GitMerge class="w-4 h-4 inline mr-2" />
        Transformations ({currentTransformationSet?.transformations.length || 0})
      </button>
      {#if simulationResult}
        <button
          on:click={() => activeTab = 'simulation'}
          class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'simulation' ? 'text-neon-cyan border-b-2 border-neon-cyan' : 'text-ghost-muted hover:text-ghost-text'}"
        >
          <Play class="w-4 h-4 inline mr-2" />
          Simulation
        </button>
      {/if}
      {#if diffResult}
        <button
          on:click={() => activeTab = 'diff'}
          class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'diff' ? 'text-neon-cyan border-b-2 border-neon-cyan' : 'text-ghost-muted hover:text-ghost-text'}"
        >
          <FileDiff class="w-4 h-4 inline mr-2" />
          Diff
        </button>
      {/if}
      <button
        on:click={() => activeTab = 'history'}
        class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'history' ? 'text-neon-cyan border-b-2 border-neon-cyan' : 'text-ghost-muted hover:text-ghost-text'}"
      >
        <History class="w-4 h-4 inline mr-2" />
        History
      </button>
    </div>

    <!-- Tab Content -->
    {#if activeTab === 'workspace'}
      <!-- Workspace Tab -->
      <div class="grid grid-cols-2 gap-6 h-[calc(100vh-350px)]">
        <!-- Left Panel: Rule Browser -->
        <div class="glass-card flex flex-col overflow-hidden">
          <div class="p-4 border-b border-ghost-border flex items-center justify-between">
            <h2 class="text-lg font-semibold text-ghost-text">Rule Browser</h2>
            <div class="flex items-center gap-2">
              <div class="relative">
                <Search class="w-4 h-4 absolute left-3 top-1/2 -translate-y-1/2 text-ghost-muted" />
                <input
                  type="text"
                  bind:value={searchQuery}
                  placeholder="Search rules..."
                  class="neon-input text-sm pl-9 w-48"
                />
              </div>
              {#if selectedRules.size > 0}
                <button
                  on:click={deselectAllRules}
                  class="text-xs text-ghost-muted hover:text-ghost-text"
                >
                  Clear ({selectedRules.size})
                </button>
              {/if}
            </div>
          </div>
          
          <div class="flex-1 overflow-y-auto p-4">
            <!-- Pre-Rulebase Section -->
            <div class="mb-4">
              <button
                on:click={() => toggleSection('pre-rulebase')}
                class="w-full flex items-center justify-between p-2 hover:bg-ghost-surface rounded"
              >
                <div class="flex items-center gap-2">
                  {#if expandedSections.has('pre-rulebase')}
                    <ChevronDown class="w-4 h-4 text-ghost-muted" />
                  {:else}
                    <ChevronRight class="w-4 h-4 text-ghost-muted" />
                  {/if}
                  <span class="font-semibold text-ghost-text">Pre-Rulebase</span>
                  <span class="text-xs text-ghost-muted">({filteredPreRules.length})</span>
                </div>
                {#if filteredPreRules.length > 0}
                  <button
                    on:click|stopPropagation={() => selectAllRules(filteredPreRules)}
                    class="text-xs text-neon-cyan hover:text-neon-green"
                  >
                    Select All
                  </button>
                {/if}
              </button>
              
              {#if expandedSections.has('pre-rulebase')}
                <div class="ml-6 mt-2 space-y-1">
                  {#each filteredPreRules as rule (rule.uuid)}
                    <div
                      class="p-2 rounded border cursor-pointer transition-colors {selectedRules.has(rule.uuid) ? 'border-neon-cyan bg-neon-cyan/10' : 'border-ghost-border hover:border-ghost-muted'}"
                      role="button"
                      tabindex="0"
                      aria-label="Toggle selection for rule {rule.name}"
                      on:click={() => toggleRuleSelection(rule.uuid)}
                      on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggleRuleSelection(rule.uuid); } }}
                      on:mouseenter={() => hoveredRule = rule.uuid}
                      on:mouseleave={() => hoveredRule = null}
                    >
                      <div class="flex items-center justify-between">
                        <div class="flex-1 min-w-0">
                          <div class="flex items-center gap-2">
                            <span class="text-xs font-mono text-ghost-muted">#{rule.position}</span>
                            <span class="font-medium text-ghost-text truncate">{rule.name}</span>
                            <span class="px-1.5 py-0.5 rounded text-xs {getActionColor(rule.action)}">
                              {rule.action.toUpperCase()}
                            </span>
                            {#if rule.disabled}
                              <span class="px-1.5 py-0.5 rounded text-xs bg-gray-500/20 text-gray-400">
                                DISABLED
                              </span>
                            {/if}
                          </div>
                          {#if rule.description}
                            <p class="text-xs text-ghost-muted mt-1 truncate">{rule.description}</p>
                          {/if}
                          {#if rule.tags.length > 0}
                            <div class="flex items-center gap-1 mt-1">
                              <Tag class="w-3 h-3 text-ghost-muted" />
                              <span class="text-xs text-ghost-muted">{rule.tags.slice(0, 3).join(', ')}{rule.tags.length > 3 ? ` +${rule.tags.length - 3}` : ''}</span>
                            </div>
                          {/if}
                        </div>
                        {#if selectedRules.has(rule.uuid)}
                          <CheckCircle class="w-4 h-4 text-neon-cyan flex-shrink-0" />
                        {/if}
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
            
            <!-- Post-Rulebase Section -->
            <div>
              <button
                on:click={() => toggleSection('post-rulebase')}
                class="w-full flex items-center justify-between p-2 hover:bg-ghost-surface rounded"
              >
                <div class="flex items-center gap-2">
                  {#if expandedSections.has('post-rulebase')}
                    <ChevronDown class="w-4 h-4 text-ghost-muted" />
                  {:else}
                    <ChevronRight class="w-4 h-4 text-ghost-muted" />
                  {/if}
                  <span class="font-semibold text-ghost-text">Post-Rulebase</span>
                  <span class="text-xs text-ghost-muted">({filteredPostRules.length})</span>
                </div>
                {#if filteredPostRules.length > 0}
                  <button
                    on:click|stopPropagation={() => selectAllRules(filteredPostRules)}
                    class="text-xs text-neon-cyan hover:text-neon-green"
                  >
                    Select All
                  </button>
                {/if}
              </button>
              
              {#if expandedSections.has('post-rulebase')}
                <div class="ml-6 mt-2 space-y-1">
                  {#each filteredPostRules as rule (rule.uuid)}
                    <div
                      class="p-2 rounded border cursor-pointer transition-colors {selectedRules.has(rule.uuid) ? 'border-neon-cyan bg-neon-cyan/10' : 'border-ghost-border hover:border-ghost-muted'}"
                      role="button"
                      tabindex="0"
                      aria-label="Toggle selection for rule {rule.name}"
                      on:click={() => toggleRuleSelection(rule.uuid)}
                      on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggleRuleSelection(rule.uuid); } }}
                    >
                      <div class="flex items-center justify-between">
                        <div class="flex-1 min-w-0">
                          <div class="flex items-center gap-2">
                            <span class="text-xs font-mono text-ghost-muted">#{rule.position}</span>
                            <span class="font-medium text-ghost-text truncate">{rule.name}</span>
                            <span class="px-1.5 py-0.5 rounded text-xs {getActionColor(rule.action)}">
                              {rule.action.toUpperCase()}
                            </span>
                          </div>
                        </div>
                        {#if selectedRules.has(rule.uuid)}
                          <CheckCircle class="w-4 h-4 text-neon-cyan flex-shrink-0" />
                        {/if}
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          </div>
          
          <!-- Transformation Actions -->
          {#if selectedRules.size > 0}
            <div class="p-4 border-t border-ghost-border">
              <div class="flex items-center gap-2 flex-wrap">
                <button
                  on:click={() => showMergeModal = true}
                  disabled={selectedRules.size < 2}
                  class="neon-button-secondary text-xs px-3 py-1.5 flex items-center gap-1 disabled:opacity-50"
                  title="Merge selected rules"
                >
                  <GitMerge class="w-3 h-3" />
                  Merge ({selectedRules.size})
                </button>
                {#if selectedRules.size === 1}
                  {@const selectedRule = rules.find(r => selectedRules.has(r.uuid))}
                  {#if selectedRule}
                    <button
                      on:click={() => showSplitModal = true}
                      class="neon-button-secondary text-xs px-3 py-1.5 flex items-center gap-1"
                      title="Split rule"
                    >
                      <Scissors class="w-3 h-3" />
                      Split
                    </button>
                    <button
                      class="neon-button-secondary text-xs px-3 py-1.5 flex items-center gap-1"
                      title="Tighten CIDR blocks"
                    >
                      <Shield class="w-3 h-3" />
                      Tighten CIDRs
                    </button>
                    <button
                      class="neon-button-secondary text-xs px-3 py-1.5 flex items-center gap-1"
                      title="Standardize logging"
                    >
                      <Zap class="w-3 h-3" />
                      Standardize Logging
                    </button>
                  {/if}
                {/if}
              </div>
            </div>
          {/if}
        </div>
        
        <!-- Right Panel: Transformation Preview -->
        <div class="glass-card flex flex-col overflow-hidden">
          <div class="p-4 border-b border-ghost-border">
            <h2 class="text-lg font-semibold text-ghost-text">Transformations</h2>
            <p class="text-xs text-ghost-muted mt-1">
              {currentTransformationSet?.transformations.length || 0} transformation(s) queued
            </p>
          </div>
          
          <div class="flex-1 overflow-y-auto p-4">
            {#if !currentTransformationSet}
              <div class="text-center py-12">
                <GitMerge class="w-12 h-12 text-ghost-muted mx-auto mb-4" />
                <p class="text-ghost-muted mb-4">No transformation set active</p>
                <button
                  on:click={() => showNewSetModal = true}
                  class="neon-button-secondary"
                >
                  <Plus class="w-4 h-4 inline mr-2" />
                  Create New Set
                </button>
              </div>
            {:else if currentTransformationSet.transformations.length === 0}
              <div class="text-center py-12">
                <GitMerge class="w-12 h-12 text-ghost-muted mx-auto mb-4" />
                <p class="text-ghost-muted">No transformations yet</p>
                <p class="text-xs text-ghost-muted mt-2">Select rules and apply actions to create transformations</p>
              </div>
            {:else}
              <div class="space-y-3">
                {#each currentTransformationSet.transformations as transformation (transformation.id)}
                  <div class="p-3 border border-ghost-border rounded bg-ghost-surface">
                    <div class="flex items-start justify-between mb-2">
                      <div class="flex-1">
                        <div class="flex items-center gap-2 mb-1">
                          <span class="px-2 py-0.5 rounded text-xs font-semibold bg-neon-cyan/20 text-neon-cyan">
                            {formatTransformationType(transformation.type)}
                          </span>
                          <span class="text-xs text-ghost-muted capitalize">{transformation.status}</span>
                        </div>
                        {#if transformation.type === 'merge'}
                          <p class="text-sm text-ghost-text">
                            Merging {getMergeSourceCount(transformation)} rules into:
                            <span class="font-semibold">{getMergeTargetName(transformation)}</span>
                          </p>
                        {:else if transformation.type === 'split' || transformation.type === 'split_by_service' || transformation.type === 'split_by_application' || transformation.type === 'split_by_zone'}
                          <p class="text-sm text-ghost-text">
                            Splitting <span class="font-semibold">{getSplitSourceName(transformation)}</span>
                            into {getSplitTargetCount(transformation)} rules
                          </p>
                        {:else}
                          <p class="text-sm text-ghost-text">
                            {formatTransformationType(transformation.type)} on:
                            <span class="font-semibold">{getModifySourceName(transformation)}</span>
                          </p>
                        {/if}
                      </div>
                      <button
                        on:click={() => removeTransformation(transformation.id)}
                        class="text-ghost-muted hover:text-red-400 transition-colors"
                      >
                        <XCircle class="w-5 h-5" />
                      </button>
                    </div>
                    
                    {#if transformation.validationErrors?.length > 0}
                      <div class="mt-2 p-2 bg-red-500/10 rounded">
                        <p class="text-xs text-red-400">
                          {transformation.validationErrors.map(e => e.message).join(', ')}
                        </p>
                      </div>
                    {/if}
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>
      </div>
    {:else if activeTab === 'simulation' && simulationResult}
      <!-- Simulation Results Tab -->
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-6">
          <h2 class="text-xl font-semibold text-ghost-text">Simulation Results</h2>
          <span class="text-sm text-ghost-muted">
            Simulated at {new Date(simulationResult.simulatedAt).toLocaleString()}
          </span>
        </div>
        
        <!-- Summary Cards -->
        <div class="grid grid-cols-4 gap-4 mb-6">
          <div class="p-4 bg-ghost-surface rounded">
            <p class="text-sm text-ghost-muted">Rules Before</p>
            <p class="text-2xl font-bold text-ghost-text">{simulationResult.summary.totalRulesBefore}</p>
          </div>
          <div class="p-4 bg-ghost-surface rounded">
            <p class="text-sm text-ghost-muted">Rules After</p>
            <p class="text-2xl font-bold text-neon-cyan">{simulationResult.summary.totalRulesAfter}</p>
          </div>
          <div class="p-4 bg-ghost-surface rounded">
            <p class="text-sm text-ghost-muted">Changes</p>
            <p class="text-2xl font-bold text-ghost-text">
              +{simulationResult.summary.rulesAdded} / -{simulationResult.summary.rulesRemoved}
            </p>
          </div>
          <div class="p-4 bg-ghost-surface rounded">
            <p class="text-sm text-ghost-muted">Recommendation</p>
            <p class="text-lg font-semibold {getRecommendationColor(simulationResult.recommendation)}">
              {simulationResult.recommendation.replace(/_/g, ' ').toUpperCase()}
            </p>
          </div>
        </div>
        
        <!-- Validation Issues -->
        {#if simulationResult.validationErrors.length > 0}
          <div class="mb-6 p-4 bg-red-500/10 border border-red-500/30 rounded">
            <h3 class="text-lg font-semibold text-red-400 mb-2 flex items-center gap-2">
              <AlertCircle class="w-5 h-5" />
              Validation Errors ({simulationResult.validationErrors.length})
            </h3>
            <ul class="space-y-1">
              {#each simulationResult.validationErrors as err}
                <li class="text-sm text-red-300">
                  <strong>{err.code}:</strong> {err.message}
                  {#if err.suggestion}
                    <span class="text-red-400 text-xs ml-2">Suggestion: {err.suggestion}</span>
                  {/if}
                </li>
              {/each}
            </ul>
          </div>
        {/if}
        
        {#if simulationResult.validationWarnings.length > 0}
          <div class="mb-6 p-4 bg-yellow-500/10 border border-yellow-500/30 rounded">
            <h3 class="text-lg font-semibold text-yellow-400 mb-2 flex items-center gap-2">
              <AlertTriangle class="w-5 h-5" />
              Warnings ({simulationResult.validationWarnings.length})
            </h3>
            <ul class="space-y-1">
              {#each simulationResult.validationWarnings as warning}
                <li class="text-sm text-yellow-300">{warning.message}</li>
              {/each}
            </ul>
          </div>
        {/if}
        
        <!-- Conflict Report -->
        {#if simulationResult.conflictReport?.hasConflicts}
          <div class="mb-6 p-4 bg-orange-500/10 border border-orange-500/30 rounded">
            <h3 class="text-lg font-semibold text-orange-400 mb-2">Conflicts Detected</h3>
            <ul class="space-y-2">
              {#each simulationResult.conflictReport.conflicts as conflict}
                <li class="text-sm text-orange-300">
                  <strong class="capitalize">{conflict.type}:</strong> {conflict.description}
                </li>
              {/each}
            </ul>
          </div>
        {/if}
      </div>
    {:else if activeTab === 'diff' && diffResult}
      <!-- Diff Preview Tab -->
      <div class="glass-card p-6">
        <div class="flex items-center justify-between mb-6">
          <h2 class="text-xl font-semibold text-ghost-text">Configuration Diff</h2>
          <p class="text-sm text-ghost-muted">{diffResult.humanReadableSummary}</p>
        </div>
        
        <div class="space-y-6">
          {#if diffResult.added.length > 0}
            <div>
              <h3 class="text-lg font-semibold text-green-400 mb-3 flex items-center gap-2">
                <Plus class="w-5 h-5" />
                Rules to Add ({diffResult.added.length})
              </h3>
              <div class="space-y-2">
                {#each diffResult.added as entry}
                  <div class="p-3 bg-green-500/10 border border-green-500/30 rounded">
                    <p class="font-semibold text-ghost-text">+ {entry.rule.name}</p>
                    {#if entry.rule.description}
                      <p class="text-xs text-ghost-muted mt-1">{entry.rule.description}</p>
                    {/if}
                  </div>
                {/each}
              </div>
            </div>
          {/if}
          
          {#if diffResult.modified.length > 0}
            <div>
              <h3 class="text-lg font-semibold text-amber-400 mb-3 flex items-center gap-2">
                <Edit class="w-5 h-5" />
                Rules to Modify ({diffResult.modified.length})
              </h3>
              <div class="space-y-3">
                {#each diffResult.modified as mod}
                  <div class="p-3 bg-amber-500/10 border border-amber-500/30 rounded">
                    <p class="font-semibold text-ghost-text mb-2">{mod.before.name}</p>
                    <div class="space-y-1">
                      {#each mod.changes as change}
                        <div class="text-xs">
                          <span class="text-ghost-muted">{change.field}:</span>
                          <span class="text-red-400 line-through ml-2">{JSON.stringify(change.oldValue)}</span>
                          <span class="text-green-400 ml-2">{JSON.stringify(change.newValue)}</span>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/each}
              </div>
            </div>
          {/if}
          
          {#if diffResult.removed.length > 0}
            <div>
              <h3 class="text-lg font-semibold text-red-400 mb-3 flex items-center gap-2">
                <Trash2 class="w-5 h-5" />
                Rules to Remove ({diffResult.removed.length})
              </h3>
              <div class="space-y-2">
                {#each diffResult.removed as entry}
                  <div class="p-3 bg-red-500/10 border border-red-500/30 rounded">
                    <p class="font-semibold text-ghost-text">- {entry.rule.name}</p>
                  </div>
                {/each}
              </div>
            </div>
          {/if}
        </div>
      </div>
    {:else if activeTab === 'history'}
      <!-- History Tab -->
      <div class="glass-card p-6">
        <h2 class="text-xl font-semibold text-ghost-text mb-4">Transformation History</h2>
        
        {#if transformationSets.length === 0}
          <div class="text-center py-12">
            <History class="w-12 h-12 text-ghost-muted mx-auto mb-4" />
            <p class="text-ghost-muted">No transformation history</p>
          </div>
        {:else}
          <div class="space-y-3">
            {#each transformationSets as set (set.id)}
              <div
                class="p-4 border border-ghost-border rounded hover:border-ghost-muted cursor-pointer transition-colors"
                role="button"
                tabindex="0"
                aria-label="Load transformation set {set.name}"
                on:click={() => loadTransformationSet(set.id)}
                on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); loadTransformationSet(set.id); } }}
              >
                <div class="flex items-center justify-between">
                  <div>
                    <h3 class="font-semibold text-ghost-text">{set.name}</h3>
                    <p class="text-sm text-ghost-muted">
                      {set.deviceGroup} • {set.transformations.length} transformation(s)
                    </p>
                  </div>
                  <div class="flex items-center gap-3">
                    <span class="px-2 py-1 rounded text-xs {getStatusColor(set.status)}">
                      {set.status.replace(/_/g, ' ').toUpperCase()}
                    </span>
                    <span class="text-xs text-ghost-muted">
                      {new Date(set.createdAt).toLocaleDateString()}
                    </span>
                  </div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<!-- Modals -->

<!-- New Set Modal -->
{#if showNewSetModal}
  <div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50" role="button" tabindex="0" aria-label="Close new set modal" on:click|self={() => showNewSetModal = false} on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showNewSetModal = false; } }}>
    <div class="bg-ghost-card border border-ghost-border rounded-lg p-6 w-full max-w-md">
      <h2 class="text-xl font-semibold text-ghost-text mb-4">Create Transformation Set</h2>
      
      <div class="space-y-4">
        <div>
          <label for="set-name-input" class="block text-sm text-ghost-muted mb-1">Name</label>
          <input
            id="set-name-input"
            type="text"
            bind:value={newSetName}
            placeholder="e.g., Q4 Policy Cleanup"
            class="neon-input w-full"
          />
        </div>
        
        <div>
          <label for="set-description-textarea" class="block text-sm text-ghost-muted mb-1">Description (optional)</label>
          <textarea
            id="set-description-textarea"
            bind:value={newSetDescription}
            placeholder="Describe the purpose of this transformation set..."
            class="neon-input w-full h-24 resize-none"
          />
        </div>
        
        <div class="flex items-center gap-2">
          <input
            type="checkbox"
            id="requires-approval"
            bind:checked={newSetRequiresApproval}
            class="rounded border-ghost-border"
          />
          <label for="requires-approval" class="text-sm text-ghost-text">
            Require approval before execution
          </label>
        </div>
      </div>
      
      <div class="flex justify-end gap-3 mt-6">
        <button
          on:click={() => showNewSetModal = false}
          class="neon-button-secondary"
        >
          Cancel
        </button>
        <button
          on:click={createTransformationSet}
          class="neon-button"
          disabled={!newSetName.trim()}
        >
          Create
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- Merge Modal -->
{#if showMergeModal}
  <div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50" role="button" tabindex="0" aria-label="Close merge modal" on:click|self={() => showMergeModal = false} on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showMergeModal = false; } }}>
    <div class="bg-ghost-card border border-ghost-border rounded-lg p-6 w-full max-w-md">
      <h2 class="text-xl font-semibold text-ghost-text mb-4">Merge Rules</h2>
      
      <p class="text-sm text-ghost-muted mb-4">
        Merging {selectedRules.size} rules into a single rule.
      </p>
      
      <div class="space-y-4">
        <div>
          <label for="merge-target-name-input" class="block text-sm text-ghost-muted mb-1">Target Rule Name (optional)</label>
          <input
            id="merge-target-name-input"
            type="text"
            bind:value={mergeTargetName}
            placeholder="Auto-generated if empty"
            class="neon-input w-full"
          />
        </div>
        
        <div class="p-3 bg-ghost-surface rounded">
          <p class="text-xs text-ghost-muted mb-2">Selected Rules:</p>
          <div class="space-y-1">
            {#each getSelectedRules() as rule}
              <p class="text-sm text-ghost-text">{rule.name}</p>
            {/each}
          </div>
        </div>
      </div>
      
      <div class="flex justify-end gap-3 mt-6">
        <button
          on:click={() => showMergeModal = false}
          class="neon-button-secondary"
        >
          Cancel
        </button>
        <button
          on:click={addMergeTransformation}
          class="neon-button"
        >
          Add Merge
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- Split Modal -->
{#if showSplitModal}
  <div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50" role="button" tabindex="0" aria-label="Close split modal" on:click|self={() => showSplitModal = false} on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showSplitModal = false; } }}>
    <div class="bg-ghost-card border border-ghost-border rounded-lg p-6 w-full max-w-md">
      <h2 class="text-xl font-semibold text-ghost-text mb-4">Split Rule</h2>
      
      <div class="space-y-4">
        <div>
          <label for="split-by-select" class="block text-sm text-ghost-muted mb-1">Split By</label>
          <select id="split-by-select" bind:value={splitBy} class="neon-input w-full">
            <option value="service">Service</option>
            <option value="application">Application</option>
            <option value="source_zone">Source Zone</option>
            <option value="destination_zone">Destination Zone</option>
          </select>
        </div>
        
        <div>
          <label for="naming-pattern-input" class="block text-sm text-ghost-muted mb-1">Naming Pattern</label>
          <input
            id="naming-pattern-input"
            type="text"
            bind:value={splitNamingPattern}
            class="neon-input w-full"
          />
          <p class="text-xs text-ghost-muted mt-1">
            Variables: {'{original}'}, {'{criterion}'}, {'{index}'}
          </p>
        </div>
      </div>
      
      <div class="flex justify-end gap-3 mt-6">
        <button
          on:click={() => showSplitModal = false}
          class="neon-button-secondary"
        >
          Cancel
        </button>
        <button
          on:click={addSplitTransformation}
          class="neon-button"
        >
          Add Split
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- Export Modal -->
{#if showExportModal}
  <div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50" role="button" tabindex="0" aria-label="Close export modal" on:click|self={() => showExportModal = false} on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showExportModal = false; } }}>
    <div class="bg-ghost-card border border-ghost-border rounded-lg p-6 w-full max-w-md">
      <h2 class="text-xl font-semibold text-ghost-text mb-4">Export Transformation Set</h2>
      
      <div>
        <label for="export-format-select" class="block text-sm text-ghost-muted mb-1">Format</label>
        <select id="export-format-select" bind:value={exportFormat} class="neon-input w-full">
          <option value="json">JSON</option>
          <option value="yaml">YAML</option>
        </select>
      </div>
      
      <div class="flex justify-end gap-3 mt-6">
        <button
          on:click={() => showExportModal = false}
          class="neon-button-secondary"
        >
          Cancel
        </button>
        <button
          on:click={exportTransformationSet}
          class="neon-button"
        >
          Export
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- Import Modal -->
{#if showImportModal}
  <div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50" role="button" tabindex="0" aria-label="Close import modal" on:click|self={() => showImportModal = false} on:keydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showImportModal = false; } }}>
    <div class="bg-ghost-card border border-ghost-border rounded-lg p-6 w-full max-w-lg">
      <h2 class="text-xl font-semibold text-ghost-text mb-4">Import Transformation Set</h2>
      
      <div class="space-y-4">
        <div>
          <label for="import-format-select" class="block text-sm text-ghost-muted mb-1">Format</label>
          <select id="import-format-select" bind:value={exportFormat} class="neon-input w-full">
            <option value="json">JSON</option>
            <option value="yaml">YAML</option>
          </select>
        </div>
        
        <div>
          <label for="import-data-textarea" class="block text-sm text-ghost-muted mb-1">Data</label>
          <textarea
            id="import-data-textarea"
            bind:value={importData}
            placeholder="Paste your transformation set data here..."
            class="neon-input w-full h-48 font-mono text-xs resize-none"
          />
        </div>
      </div>
      
      <div class="flex justify-end gap-3 mt-6">
        <button
          on:click={() => showImportModal = false}
          class="neon-button-secondary"
        >
          Cancel
        </button>
        <button
          on:click={importTransformationSet}
          class="neon-button"
          disabled={!importData.trim()}
        >
          Import
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .neon-input {
    @apply bg-ghost-card border border-ghost-border rounded-lg px-3 py-2 text-ghost-text focus:outline-none focus:border-neon-cyan transition-colors;
  }
  
  .neon-button {
    @apply bg-neon-cyan/20 border border-neon-cyan text-neon-cyan px-4 py-2 rounded-lg hover:bg-neon-cyan/30 transition-colors disabled:opacity-50 disabled:cursor-not-allowed;
  }
  
  .neon-button-secondary {
    @apply bg-ghost-surface border border-ghost-border text-ghost-text px-4 py-2 rounded-lg hover:border-ghost-muted transition-colors disabled:opacity-50 disabled:cursor-not-allowed;
  }
  
  .glass-card {
    @apply bg-ghost-card/50 backdrop-blur-sm border border-ghost-border rounded-lg;
  }
</style>
