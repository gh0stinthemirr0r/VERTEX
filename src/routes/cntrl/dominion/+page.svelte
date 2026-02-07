<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    Layers, 
    GitMerge,
    RefreshCw,
    TreePine,
    ChevronRight,
    ChevronDown,
    AlertCircle,
    AlertTriangle,
    CheckCircle,
    Info,
    XCircle,
    Shield,
    BarChart3,
    Download,
    Filter,
    Search,
    Settings,
    Zap,
    TrendingUp,
    TrendingDown,
    Activity,
    Eye,
    FileText,
    Clock,
    Target
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall } from '$lib/api/client';
  import DeviceGroupTreeNode from '$lib/components/DeviceGroupTreeNode.svelte';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import type {
    DominionAnalysis,
    DeviceGroupNode,
    RuleInheritance,
    Recommendation,
    SecurityPosture,
    AnalysisMetrics,
    AnalysisSummary,
    TabId,
    FilterState,
    Priority
  } from '$lib/types/dominion';
  import { priorityOrder, priorityColors, formatPriority, categoryLabels } from '$lib/types/dominion';

  // ============================================================================
  // STATE
  // ============================================================================
  
  let analysis: DominionAnalysis | null = null;
  let deviceGroupTree: DeviceGroupNode[] = [];
  let ruleInheritance: RuleInheritance[] = [];
  let recommendations: Recommendation[] = [];
  let securityPosture: SecurityPosture | null = null;
  let metrics: AnalysisMetrics | null = null;
  let summary: AnalysisSummary | null = null;
  
  let loading = false;
  let error: string | null = null;
  let lastAnalyzedAt: Date | null = null;
  let autoRefreshInterval: ReturnType<typeof setInterval> | null = null;
  
  // UI State
  let expandedNodes: Set<string> = new Set();
  let activeTab: TabId = 'tree';
  let showFilters = false;
  let selectedRecommendation: Recommendation | null = null;
  
  // Filter State
  let filters: FilterState = {
    priority: 'all',
    category: 'all',
    search: '',
    showResolved: false
  };
  
  // Export State
  let exporting = false;

  // ============================================================================
  // LIFECYCLE
  // ============================================================================
  
  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    await loadAnalysis();
  });
  
  onDestroy(() => {
    if (autoRefreshInterval) {
      clearInterval(autoRefreshInterval);
    }
  });

  // ============================================================================
  // DATA LOADING
  // ============================================================================
  
  async function loadAnalysis() {
    if (!$activeConnection) return;
    
    loading = true;
    error = null;
    
    try {
      const { apiClient } = await import('$lib/api/client');
      const response = await apiClient.get<DominionAnalysis>('/api/pa/dominion');
      
      if (response) {
        analysis = response;
        deviceGroupTree = response.tree || [];
        ruleInheritance = response.rule_inheritance || [];
        recommendations = response.recommendations || [];
        securityPosture = response.security_posture || null;
        metrics = response.metrics || null;
        summary = response.summary || null;
        lastAnalyzedAt = new Date();
        
        // Expand root nodes by default
        deviceGroupTree.forEach(node => {
          if (!node.parent) {
            expandedNodes.add(node.name);
          }
        });
        
        // Force reactivity
        expandedNodes = expandedNodes;
      }
    } catch (err) {
      console.error('Failed to load Dominion analysis:', err);
      error = err instanceof Error ? err.message : 'Failed to load analysis';
      
      // Try fallback to basic device groups
      await loadFallbackData();
    } finally {
      loading = false;
    }
  }
  
  async function loadFallbackData() {
    try {
      const deviceGroups = await apiCall<string[]>('/api/pa/device-groups');
      
      const nodes: DeviceGroupNode[] = await Promise.all(
        deviceGroups.map(async (dg: string) => {
          let ruleCount = 0;
          try {
            const { apiClient } = await import('$lib/api/client');
            const response = await apiClient.post<[unknown[], unknown[]]>(
              '/api/policy/rules-with-groups', 
              { deviceGroup: dg }
            );
            const [rules] = Array.isArray(response) ? response : [response[0], response[1]];
            ruleCount = rules?.length || 0;
          } catch (err) {
            console.warn(`Failed to load rules for ${dg}:`, err);
          }
          
          return {
            name: dg,
            parent: null,
            children: [],
            devices: [],
            templates: [],
            total_rules: ruleCount,
            pre_rules: 0,
            post_rules: 0,
            local_rules: ruleCount,
            inherited_rules: 0,
            shared_rules: 0,
            hierarchy_depth: 0,
            effective_rules: ruleCount,
            rule_complexity_score: 0,
            health_status: 'unknown' as const,
            description: null,
            tags: [],
            last_modified: null
          };
        })
      );
      
      deviceGroupTree = nodes;
      recommendations = generateFallbackRecommendations(nodes);
      error = null;
    } catch (fallbackErr) {
      console.error('Fallback also failed:', fallbackErr);
      deviceGroupTree = [];
    }
  }
  
  function generateFallbackRecommendations(tree: DeviceGroupNode[]): Recommendation[] {
    const recs: Recommendation[] = [];
    const now = new Date().toISOString();
    
    // Analyze for large device groups
    const largeGroups = tree.filter(node => node.total_rules > 100);
    largeGroups.forEach((dg, idx) => {
      recs.push({
        id: `FB-${String(idx + 1).padStart(4, '0')}`,
        recommendation_type: 'split_device_group',
        priority: dg.total_rules > 200 ? 'high' : 'medium',
        category: 'structural',
        title: `Consider Splitting Device Group: ${dg.name}`,
        description: `Device group "${dg.name}" has ${dg.total_rules} rules, which may benefit from splitting into more focused groups.`,
        rationale: 'Large device groups can be difficult to manage and troubleshoot.',
        expected_benefit: 'Improved organization, easier maintenance, and better visibility.',
        affected_device_groups: [dg.name],
        affected_rules: [],
        refactor_plan: {
          action: 'split_device_group',
          steps: [],
          rollback_steps: [],
          validation_checks: ['Verify rule coverage after split']
        },
        estimated_effort: {
          hours_min: 2,
          hours_max: 8,
          complexity: 'medium'
        },
        risk_assessment: {
          level: 'medium',
          factors: ['Large number of rules affected'],
          mitigations: ['Test thoroughly before deployment'],
          requires_change_window: true,
          requires_peer_review: true
        },
        impact_score: 0.6,
        confidence_score: 0.75,
        generated_at: now,
        valid_until: null
      });
    });
    
    return recs;
  }

  // ============================================================================
  // UI HANDLERS
  // ============================================================================
  
  function toggleNode(nodeName: string) {
    if (expandedNodes.has(nodeName)) {
      expandedNodes.delete(nodeName);
    } else {
      expandedNodes.add(nodeName);
    }
    expandedNodes = expandedNodes;
  }
  
  function expandAll() {
    deviceGroupTree.forEach(node => expandedNodes.add(node.name));
    expandedNodes = expandedNodes;
  }
  
  function collapseAll() {
    expandedNodes.clear();
    // Keep root nodes expanded
    deviceGroupTree.forEach(node => {
      if (!node.parent) {
        expandedNodes.add(node.name);
      }
    });
    expandedNodes = expandedNodes;
  }
  
  function getRootNodes(): DeviceGroupNode[] {
    return deviceGroupTree.filter(node => !node.parent);
  }

  // ============================================================================
  // FILTERS & SORTING
  // ============================================================================
  
  $: filteredRecommendations = recommendations.filter(rec => {
    if (filters.priority !== 'all' && rec.priority !== filters.priority) return false;
    if (filters.category !== 'all' && rec.category !== filters.category) return false;
    if (filters.search) {
      const searchLower = filters.search.toLowerCase();
      if (!rec.title.toLowerCase().includes(searchLower) &&
          !rec.description.toLowerCase().includes(searchLower)) {
        return false;
      }
    }
    return true;
  }).sort((a, b) => {
    return (priorityOrder[b.priority] || 0) - (priorityOrder[a.priority] || 0);
  });
  
  $: recommendationsByPriority = {
    critical: recommendations.filter(r => r.priority === 'critical').length,
    high: recommendations.filter(r => r.priority === 'high').length,
    medium: recommendations.filter(r => r.priority === 'medium').length,
    low: recommendations.filter(r => r.priority === 'low').length,
    info: recommendations.filter(r => r.priority === 'info').length
  };
  
  $: categories = [...new Set(recommendations.map(r => r.category))];

  // ============================================================================
  // EXPORT
  // ============================================================================
  
  async function exportAnalysis(format: 'json' | 'csv') {
    exporting = true;
    try {
      const data = {
        analysis,
        exportedAt: new Date().toISOString(),
        format: 'dominion-v2'
      };
      
      if (format === 'json') {
        const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
        downloadBlob(blob, `dominion-analysis-${Date.now()}.json`);
      } else {
        // CSV export for recommendations
        const csvRows = [
          ['ID', 'Priority', 'Category', 'Title', 'Description', 'Affected DGs', 'Impact Score']
        ];
        
        recommendations.forEach(rec => {
          csvRows.push([
            rec.id,
            rec.priority,
            rec.category,
            `"${rec.title.replace(/"/g, '""')}"`,
            `"${rec.description.replace(/"/g, '""')}"`,
            rec.affected_device_groups.join('; '),
            String(rec.impact_score)
          ]);
        });
        
        const blob = new Blob([csvRows.map(r => r.join(',')).join('\n')], { type: 'text/csv' });
        downloadBlob(blob, `dominion-recommendations-${Date.now()}.csv`);
      }
    } finally {
      exporting = false;
    }
  }
  
  function downloadBlob(blob: Blob, filename: string) {
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }

  // ============================================================================
  // HELPERS
  // ============================================================================
  
  function getPriorityColor(priority: Priority): string {
    const colors: Record<Priority, string> = {
      critical: 'text-red-400',
      high: 'text-orange-400',
      medium: 'text-yellow-400',
      low: 'text-blue-400',
      info: 'text-ghost-muted'
    };
    return colors[priority] || 'text-ghost-muted';
  }
  
  function getPriorityBgColor(priority: Priority): string {
    const colors: Record<Priority, string> = {
      critical: 'bg-red-500/20 text-red-400 border-red-500/30',
      high: 'bg-orange-500/20 text-orange-400 border-orange-500/30',
      medium: 'bg-yellow-500/20 text-yellow-400 border-yellow-500/30',
      low: 'bg-blue-500/20 text-blue-400 border-blue-500/30',
      info: 'bg-gray-500/20 text-gray-400 border-gray-500/30'
    };
    return colors[priority] || 'bg-gray-500/20 text-gray-400';
  }
  
  function toPriority(priority: string): Priority {
    return priority as Priority;
  }
  
  function getRecommendationIcon(type: string) {
    const icons: Record<string, typeof GitMerge> = {
      move_rules_to_parent: GitMerge,
      collapse_device_group: Layers,
      split_device_group: TreePine,
      flatten_hierarchy: Layers,
      shadow_rule_detected: Eye,
      duplicate_rule: FileText,
      overly_permissive_rule: AlertTriangle,
      security_risk: Shield,
      missing_description: FileText
    };
    return icons[type] || Info;
  }
  
  function formatTimestamp(timestamp: string | null): string {
    if (!timestamp) return 'N/A';
    return new Date(timestamp).toLocaleString();
  }
</script>

<svelte:head>
  <title>Dominion - Device Group Analysis | PA \ CNTRL</title>
</svelte:head>

<div class="space-y-6">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div>
      <div class="flex items-center gap-3">
        <div class="p-2 bg-gradient-to-br from-neon-cyan/20 to-neon-purple/20 rounded-lg">
          <Layers class="w-8 h-8 text-neon-cyan" />
        </div>
        <div>
          <h1 class="text-3xl font-bold text-ghost-text">Dominion</h1>
          <p class="text-ghost-muted">Enterprise device group hierarchy analysis & optimization</p>
        </div>
      </div>
      {#if lastAnalyzedAt}
        <p class="text-xs text-ghost-muted mt-2 flex items-center gap-1">
          <Clock class="w-3 h-3" />
          Last analyzed: {lastAnalyzedAt.toLocaleString()}
        </p>
      {/if}
    </div>
    
    <div class="flex items-center gap-3">
      <!-- Export Button -->
      <div class="relative group">
        <button 
          class="glass-button flex items-center gap-2 px-3 py-2"
          disabled={!analysis || exporting}
        >
          <Download class="w-4 h-4" />
          <span>Export</span>
        </button>
        <div class="absolute right-0 top-full mt-1 hidden group-hover:block z-50">
          <div class="glass-card p-2 min-w-[120px]">
            <button 
              on:click={() => exportAnalysis('json')}
              class="w-full px-3 py-2 text-left text-sm hover:bg-ghost-surface rounded"
            >
              JSON
            </button>
            <button 
              on:click={() => exportAnalysis('csv')}
              class="w-full px-3 py-2 text-left text-sm hover:bg-ghost-surface rounded"
            >
              CSV
            </button>
          </div>
        </div>
      </div>
      
      <!-- Analyze Button -->
      <button 
        on:click={loadAnalysis}
        disabled={loading}
        class="neon-button flex items-center gap-2"
      >
        {#if loading}
          <RefreshCw class="w-4 h-4 animate-spin" />
          <span>Analyzing...</span>
        {:else}
          <Zap class="w-4 h-4" />
          <span>Analyze</span>
        {/if}
      </button>
    </div>
  </div>

  {#if error}
    <div class="glass-card p-4 border-l-4 border-red-500">
      <div class="flex items-center gap-2 text-red-400">
        <XCircle class="w-5 h-5" />
        <span class="font-medium">Analysis Error</span>
      </div>
      <p class="text-ghost-muted mt-1">{error}</p>
    </div>
  {/if}

  {#if !$activeConnection}
    {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
    <div class="glass-card p-12 text-center">
      <div class="mx-auto w-16 h-16 bg-ghost-surface rounded-full flex items-center justify-center mb-6">
        <Layers class="w-8 h-8 text-ghost-muted" />
      </div>
      <h2 class="text-2xl font-semibold mb-4">{errorMsg.title}</h2>
      <p class="text-ghost-muted max-w-2xl mx-auto">{errorMsg.message}</p>
    </div>
  {:else if loading}
    <div class="glass-card p-12 text-center">
      <RefreshCw class="w-12 h-12 animate-spin mx-auto mb-4 text-neon-cyan" />
      <h3 class="text-xl font-semibold mb-2">Analyzing Device Group Hierarchy</h3>
      <p class="text-ghost-muted">This may take a moment for large configurations...</p>
    </div>
  {:else}
    <!-- Summary Cards -->
    {#if summary}
      <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <!-- Health Score -->
        <div class="glass-card p-4">
          <div class="flex items-center justify-between mb-2">
            <span class="text-ghost-muted text-sm">Health Score</span>
            <Activity class="w-4 h-4 text-ghost-muted" />
          </div>
          <div class="flex items-baseline gap-2">
            <span class="text-3xl font-bold {
              summary.health_status === 'healthy' ? 'text-green-400' :
              summary.health_status === 'warning' ? 'text-yellow-400' :
              'text-red-400'
            }">
              {Math.round(summary.health_score * 100)}%
            </span>
            <span class="text-ghost-muted text-sm">{summary.health_status}</span>
          </div>
        </div>
        
        <!-- Critical Issues -->
        <div class="glass-card p-4">
          <div class="flex items-center justify-between mb-2">
            <span class="text-ghost-muted text-sm">Critical Issues</span>
            <AlertCircle class="w-4 h-4 text-red-400" />
          </div>
          <div class="flex items-baseline gap-2">
            <span class="text-3xl font-bold text-red-400">{summary.critical_issues}</span>
            {#if summary.high_issues > 0}
              <span class="text-ghost-muted text-sm">+{summary.high_issues} high</span>
            {/if}
          </div>
        </div>
        
        <!-- Device Groups -->
        <div class="glass-card p-4">
          <div class="flex items-center justify-between mb-2">
            <span class="text-ghost-muted text-sm">Device Groups</span>
            <Layers class="w-4 h-4 text-neon-cyan" />
          </div>
          <div class="flex items-baseline gap-2">
            <span class="text-3xl font-bold text-ghost-text">{metrics?.total_device_groups || deviceGroupTree.length}</span>
            <span class="text-ghost-muted text-sm">analyzed</span>
          </div>
        </div>
        
        <!-- Total Rules -->
        <div class="glass-card p-4">
          <div class="flex items-center justify-between mb-2">
            <span class="text-ghost-muted text-sm">Total Rules</span>
            <FileText class="w-4 h-4 text-neon-purple" />
          </div>
          <div class="flex items-baseline gap-2">
            <span class="text-3xl font-bold text-ghost-text">{metrics?.total_rules || 0}</span>
            <span class="text-ghost-muted text-sm">rules</span>
          </div>
        </div>
      </div>
    {/if}

    <!-- Main Content -->
    <div class="glass-card p-6">
      <!-- Tabs -->
      <div class="flex items-center justify-between border-b border-ghost-border mb-6">
        <div class="flex gap-1">
          <button
            on:click={() => activeTab = 'tree'}
            class="px-4 py-3 border-b-2 transition-colors flex items-center gap-2 {
              activeTab === 'tree' 
                ? 'border-neon-cyan text-neon-cyan' 
                : 'border-transparent text-ghost-muted hover:text-ghost-text'
            }"
          >
            <TreePine class="w-4 h-4" />
            <span>Hierarchy</span>
          </button>
          
          <button
            on:click={() => activeTab = 'recommendations'}
            class="px-4 py-3 border-b-2 transition-colors flex items-center gap-2 {
              activeTab === 'recommendations' 
                ? 'border-neon-cyan text-neon-cyan' 
                : 'border-transparent text-ghost-muted hover:text-ghost-text'
            }"
          >
            <Target class="w-4 h-4" />
            <span>Recommendations</span>
            {#if recommendations.length > 0}
              <span class="px-2 py-0.5 rounded-full text-xs bg-ghost-surface">
                {recommendations.length}
              </span>
            {/if}
          </button>
          
          <button
            on:click={() => activeTab = 'inheritance'}
            class="px-4 py-3 border-b-2 transition-colors flex items-center gap-2 {
              activeTab === 'inheritance' 
                ? 'border-neon-cyan text-neon-cyan' 
                : 'border-transparent text-ghost-muted hover:text-ghost-text'
            }"
          >
            <GitMerge class="w-4 h-4" />
            <span>Inheritance</span>
          </button>
          
          <button
            on:click={() => activeTab = 'security'}
            class="px-4 py-3 border-b-2 transition-colors flex items-center gap-2 {
              activeTab === 'security' 
                ? 'border-neon-cyan text-neon-cyan' 
                : 'border-transparent text-ghost-muted hover:text-ghost-text'
            }"
          >
            <Shield class="w-4 h-4" />
            <span>Security</span>
          </button>
          
          <button
            on:click={() => activeTab = 'metrics'}
            class="px-4 py-3 border-b-2 transition-colors flex items-center gap-2 {
              activeTab === 'metrics' 
                ? 'border-neon-cyan text-neon-cyan' 
                : 'border-transparent text-ghost-muted hover:text-ghost-text'
            }"
          >
            <BarChart3 class="w-4 h-4" />
            <span>Metrics</span>
          </button>
        </div>
        
        <!-- Tab Actions -->
        {#if activeTab === 'tree'}
          <div class="flex gap-2">
            <button 
              on:click={expandAll}
              class="text-xs text-ghost-muted hover:text-ghost-text px-2 py-1"
            >
              Expand All
            </button>
            <button 
              on:click={collapseAll}
              class="text-xs text-ghost-muted hover:text-ghost-text px-2 py-1"
            >
              Collapse All
            </button>
          </div>
        {:else if activeTab === 'recommendations'}
          <button 
            on:click={() => showFilters = !showFilters}
            class="glass-button flex items-center gap-2 px-3 py-1.5 text-sm"
          >
            <Filter class="w-4 h-4" />
            <span>Filters</span>
          </button>
        {/if}
      </div>

      <!-- Tab Content -->
      {#if activeTab === 'tree'}
        {#if deviceGroupTree.length === 0}
          <div class="text-center py-12">
            <TreePine class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
            <h3 class="text-xl font-semibold mb-2">No Device Groups Found</h3>
            <p class="text-ghost-muted">No device groups were found in the configuration.</p>
          </div>
        {:else}
          <div class="space-y-1">
            {#each getRootNodes() as node}
              <DeviceGroupTreeNode 
                {node} 
                level={0} 
                {expandedNodes}
                {toggleNode}
                deviceGroupTree={deviceGroupTree}
              />
            {/each}
          </div>
        {/if}
        
      {:else if activeTab === 'recommendations'}
        <!-- Filters Panel -->
        {#if showFilters}
          <div class="mb-6 p-4 bg-ghost-surface/50 rounded-lg border border-ghost-border">
            <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
              <div>
                <label for="dominion-priority-filter-select" class="block text-sm text-ghost-muted mb-1">Priority</label>
                <select 
                  id="dominion-priority-filter-select"
                  bind:value={filters.priority}
                  class="w-full bg-ghost-surface border border-ghost-border rounded px-3 py-2 text-sm"
                >
                  <option value="all">All Priorities</option>
                  <option value="critical">Critical</option>
                  <option value="high">High</option>
                  <option value="medium">Medium</option>
                  <option value="low">Low</option>
                </select>
              </div>
              
              <div>
                <label for="category-filter-select" class="block text-sm text-ghost-muted mb-1">Category</label>
                <select 
                  id="category-filter-select"
                  bind:value={filters.category}
                  class="w-full bg-ghost-surface border border-ghost-border rounded px-3 py-2 text-sm"
                >
                  <option value="all">All Categories</option>
                  {#each categories as category}
                    <option value={category}>{categoryLabels[category] || category}</option>
                  {/each}
                </select>
              </div>
              
              <div class="md:col-span-2">
                <label for="search-filter-input" class="block text-sm text-ghost-muted mb-1">Search</label>
                <div class="relative">
                  <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted" />
                  <input 
                    id="search-filter-input"
                    type="text"
                    bind:value={filters.search}
                    placeholder="Search recommendations..."
                    class="w-full bg-ghost-surface border border-ghost-border rounded pl-10 pr-3 py-2 text-sm"
                  />
                </div>
              </div>
            </div>
          </div>
        {/if}
        
        <!-- Priority Summary -->
        <div class="flex gap-4 mb-6">
          {#each Object.entries(recommendationsByPriority) as [priority, count]}
            {#if count > 0}
              <div class="flex items-center gap-2 px-3 py-1.5 rounded-full border {getPriorityBgColor(toPriority(priority))}">
                <span class="text-sm font-medium">{count}</span>
                <span class="text-sm">{formatPriority(toPriority(priority))}</span>
              </div>
            {/if}
          {/each}
        </div>
        
        <!-- Recommendations List -->
        {#if filteredRecommendations.length === 0}
          <div class="text-center py-12">
            <CheckCircle class="w-16 h-16 mx-auto mb-4 text-green-400" />
            <h3 class="text-xl font-semibold mb-2">No Recommendations</h3>
            <p class="text-ghost-muted">
              {recommendations.length === 0 
                ? 'Your device group hierarchy is well-optimized!' 
                : 'No recommendations match your filters.'}
            </p>
          </div>
        {:else}
          <div class="space-y-4">
            {#each filteredRecommendations as rec}
              {@const Icon = getRecommendationIcon(rec.recommendation_type)}
              <div 
                class="border border-ghost-border rounded-lg p-4 bg-ghost-surface/30 hover:bg-ghost-surface/50 transition-colors cursor-pointer"
                on:click={() => selectedRecommendation = rec}
                on:keydown={(e) => e.key === 'Enter' && (selectedRecommendation = rec)}
                role="button"
                tabindex="0"
              >
                <div class="flex items-start gap-4">
                  <div class="p-2 rounded-lg bg-ghost-surface">
                    <Icon class="w-5 h-5 text-neon-cyan" />
                  </div>
                  
                  <div class="flex-1 min-w-0">
                    <div class="flex items-center gap-3 mb-2">
                      <span class="font-mono text-xs text-ghost-muted">{rec.id}</span>
                      <span class="px-2 py-0.5 rounded text-xs font-medium border {getPriorityBgColor(rec.priority)}">
                        {rec.priority.toUpperCase()}
                      </span>
                      <span class="px-2 py-0.5 rounded text-xs bg-ghost-surface text-ghost-muted">
                        {categoryLabels[rec.category] || rec.category}
                      </span>
                    </div>
                    
                    <h3 class="font-semibold text-ghost-text mb-1">{rec.title}</h3>
                    <p class="text-ghost-muted text-sm line-clamp-2">{rec.description}</p>
                    
                    <div class="flex items-center gap-4 mt-3 text-xs text-ghost-muted">
                      {#if rec.affected_device_groups.length > 0}
                        <span class="flex items-center gap-1">
                          <Layers class="w-3 h-3" />
                          {rec.affected_device_groups.length} DG{rec.affected_device_groups.length !== 1 ? 's' : ''}
                        </span>
                      {/if}
                      {#if rec.affected_rules.length > 0}
                        <span class="flex items-center gap-1">
                          <FileText class="w-3 h-3" />
                          {rec.affected_rules.length} rule{rec.affected_rules.length !== 1 ? 's' : ''}
                        </span>
                      {/if}
                      <span class="flex items-center gap-1">
                        <TrendingUp class="w-3 h-3" />
                        Impact: {Math.round(rec.impact_score * 100)}%
                      </span>
                    </div>
                  </div>
                  
                  <ChevronRight class="w-5 h-5 text-ghost-muted flex-shrink-0" />
                </div>
              </div>
            {/each}
          </div>
        {/if}
        
      {:else if activeTab === 'inheritance'}
        {#if ruleInheritance.length === 0}
          <div class="text-center py-12">
            <Info class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
            <h3 class="text-xl font-semibold mb-2">No Inheritance Data</h3>
            <p class="text-ghost-muted">Rule inheritance analysis will appear here.</p>
          </div>
        {:else}
          <div class="overflow-x-auto">
            <table class="w-full">
              <thead>
                <tr class="border-b border-ghost-border">
                  <th class="text-left p-3 text-ghost-text font-semibold">Rule Name</th>
                  <th class="text-left p-3 text-ghost-text font-semibold">Device Group</th>
                  <th class="text-left p-3 text-ghost-text font-semibold">Source</th>
                  <th class="text-left p-3 text-ghost-text font-semibold">Inherited From</th>
                  <th class="text-left p-3 text-ghost-text font-semibold">Effective In</th>
                </tr>
              </thead>
              <tbody>
                {#each ruleInheritance.slice(0, 100) as ri}
                  <tr class="border-b border-ghost-border/50 hover:bg-ghost-surface/30">
                    <td class="p-3 font-mono text-sm">{ri.rule_name}</td>
                    <td class="p-3 text-ghost-text">{ri.device_group}</td>
                    <td class="p-3">
                      <span class="px-2 py-0.5 rounded text-xs {
                        ri.source === 'shared' ? 'bg-blue-500/20 text-blue-400' :
                        ri.source === 'inherited' ? 'bg-yellow-500/20 text-yellow-400' :
                        'bg-green-500/20 text-green-400'
                      }">
                        {ri.source}
                      </span>
                    </td>
                    <td class="p-3 text-ghost-muted">{ri.inherited_from || '-'}</td>
                    <td class="p-3 text-ghost-muted text-sm">
                      {ri.effective_in?.slice(0, 3).join(', ')}{ri.effective_in?.length > 3 ? ` +${ri.effective_in.length - 3} more` : ''}
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
            {#if ruleInheritance.length > 100}
              <p class="text-center text-ghost-muted text-sm mt-4">
                Showing 100 of {ruleInheritance.length} inheritance records
              </p>
            {/if}
          </div>
        {/if}
        
      {:else if activeTab === 'security'}
        {#if securityPosture}
          <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <!-- Security Score -->
            <div class="glass-card p-6">
              <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                <Shield class="w-5 h-5 text-neon-cyan" />
                Security Posture
              </h3>
              
              <div class="flex items-center gap-6 mb-6">
                <div class="relative w-32 h-32">
                  <svg class="w-full h-full -rotate-90" viewBox="0 0 36 36">
                    <path
                      d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="3"
                      class="text-ghost-surface"
                    />
                    <path
                      d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="3"
                      stroke-dasharray="{securityPosture.overall_score * 100}, 100"
                      class="{
                        securityPosture.overall_score >= 0.8 ? 'text-green-400' :
                        securityPosture.overall_score >= 0.6 ? 'text-yellow-400' :
                        'text-red-400'
                      }"
                    />
                  </svg>
                  <div class="absolute inset-0 flex flex-col items-center justify-center">
                    <span class="text-3xl font-bold">{securityPosture.grade}</span>
                    <span class="text-xs text-ghost-muted">{Math.round(securityPosture.overall_score * 100)}%</span>
                  </div>
                </div>
                
                <div class="flex-1 space-y-3">
                  {#each Object.entries(securityPosture.dimensions) as [key, value]}
                    <div>
                      <div class="flex justify-between text-sm mb-1">
                        <span class="text-ghost-muted capitalize">{key.replace(/_/g, ' ')}</span>
                        <span class="text-ghost-text">{Math.round(value * 100)}%</span>
                      </div>
                      <div class="h-2 bg-ghost-surface rounded-full overflow-hidden">
                        <div 
                          class="h-full rounded-full transition-all {
                            value >= 0.8 ? 'bg-green-400' :
                            value >= 0.6 ? 'bg-yellow-400' :
                            'bg-red-400'
                          }"
                          style="width: {value * 100}%"
                        ></div>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>
            </div>
            
            <!-- Strengths & Weaknesses -->
            <div class="glass-card p-6">
              <h3 class="text-lg font-semibold mb-4">Assessment</h3>
              
              {#if securityPosture.strengths.length > 0}
                <div class="mb-4">
                  <h4 class="text-sm font-medium text-green-400 mb-2 flex items-center gap-2">
                    <CheckCircle class="w-4 h-4" />
                    Strengths
                  </h4>
                  <ul class="space-y-1">
                    {#each securityPosture.strengths as strength}
                      <li class="text-sm text-ghost-muted pl-4 border-l-2 border-green-500/30">
                        {strength}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
              
              {#if securityPosture.weaknesses.length > 0}
                <div>
                  <h4 class="text-sm font-medium text-yellow-400 mb-2 flex items-center gap-2">
                    <AlertTriangle class="w-4 h-4" />
                    Areas for Improvement
                  </h4>
                  <ul class="space-y-1">
                    {#each securityPosture.weaknesses as weakness}
                      <li class="text-sm text-ghost-muted pl-4 border-l-2 border-yellow-500/30">
                        {weakness}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
            </div>
            
            <!-- Violations -->
            {#if securityPosture.violations.length > 0}
              <div class="lg:col-span-2 glass-card p-6">
                <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                  <AlertCircle class="w-5 h-5 text-red-400" />
                  Security Violations ({securityPosture.violations.length})
                </h3>
                
                <div class="space-y-3">
                  {#each securityPosture.violations as violation}
                    <div class="p-4 rounded-lg bg-ghost-surface/50 border border-ghost-border">
                      <div class="flex items-center gap-2 mb-2">
                        <span class="px-2 py-0.5 rounded text-xs {getPriorityBgColor(violation.severity)}">
                          {violation.severity.toUpperCase()}
                        </span>
                        <span class="text-sm text-ghost-muted">{violation.category}</span>
                      </div>
                      <p class="text-ghost-text mb-2">{violation.description}</p>
                      <p class="text-sm text-ghost-muted">
                        <strong>Remediation:</strong> {violation.remediation}
                      </p>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}
          </div>
        {:else}
          <div class="text-center py-12">
            <Shield class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
            <h3 class="text-xl font-semibold mb-2">Security Assessment Not Available</h3>
            <p class="text-ghost-muted">Run analysis to generate security posture assessment.</p>
          </div>
        {/if}
        
      {:else if activeTab === 'metrics'}
        {#if metrics}
          <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Device Groups</div>
              <div class="text-2xl font-bold">{metrics.total_device_groups}</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Max Depth</div>
              <div class="text-2xl font-bold">{metrics.max_hierarchy_depth}</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Total Rules</div>
              <div class="text-2xl font-bold">{metrics.total_rules}</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Shared Rules</div>
              <div class="text-2xl font-bold">{metrics.shared_rules}</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Inheritance Utilization</div>
              <div class="text-2xl font-bold">{Math.round(metrics.inheritance_utilization * 100)}%</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Rules w/ Descriptions</div>
              <div class="text-2xl font-bold">{metrics.rules_with_descriptions}</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Rules w/ Logging</div>
              <div class="text-2xl font-bold">{metrics.rules_with_logging}</div>
            </div>
            <div class="p-4 bg-ghost-surface/50 rounded-lg">
              <div class="text-ghost-muted text-sm mb-1">Analysis Time</div>
              <div class="text-2xl font-bold">{metrics.analysis_duration_ms}ms</div>
            </div>
          </div>
          
          <!-- Quick Wins -->
          {#if summary?.quick_wins && summary.quick_wins.length > 0}
            <div class="mt-6">
              <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                <Zap class="w-5 h-5 text-yellow-400" />
                Quick Wins
              </h3>
              <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                {#each summary.quick_wins as win}
                  <div class="p-3 bg-ghost-surface/50 rounded-lg border border-ghost-border text-sm">
                    {win}
                  </div>
                {/each}
              </div>
            </div>
          {/if}
        {:else}
          <div class="text-center py-12">
            <BarChart3 class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
            <h3 class="text-xl font-semibold mb-2">No Metrics Available</h3>
            <p class="text-ghost-muted">Run analysis to generate metrics.</p>
          </div>
        {/if}
      {/if}
    </div>
  {/if}
</div>

<!-- Recommendation Detail Modal -->
{#if selectedRecommendation}
  <!-- svelte-ignore a11y-non-interactive-element-with-event-handlers -->
  <div 
    class="fixed inset-0 bg-black/50 backdrop-blur-sm z-50 flex items-center justify-center p-4"
    on:click={() => selectedRecommendation = null}
    on:keydown={(e) => e.key === 'Escape' && (selectedRecommendation = null)}
    role="dialog"
    aria-modal="true"
    tabindex="-1"
  >
    <div 
      class="glass-card w-full max-w-3xl max-h-[90vh] overflow-y-auto"
      on:click|stopPropagation
      on:keydown|stopPropagation
      role="presentation"
    >
      <div class="p-6 border-b border-ghost-border">
        <div class="flex items-start justify-between">
          <div>
            <div class="flex items-center gap-3 mb-2">
              <span class="font-mono text-sm text-ghost-muted">{selectedRecommendation.id}</span>
              <span class="px-2 py-0.5 rounded text-xs font-medium border {getPriorityBgColor(selectedRecommendation.priority)}">
                {selectedRecommendation.priority.toUpperCase()}
              </span>
            </div>
            <h2 class="text-xl font-bold">{selectedRecommendation.title}</h2>
          </div>
          <button 
            on:click={() => selectedRecommendation = null}
            class="p-2 hover:bg-ghost-surface rounded"
          >
            <XCircle class="w-5 h-5" />
          </button>
        </div>
      </div>
      
      <div class="p-6 space-y-6">
        <div>
          <h3 class="text-sm font-semibold text-ghost-muted mb-2">Description</h3>
          <p class="text-ghost-text">{selectedRecommendation.description}</p>
        </div>
        
        <div>
          <h3 class="text-sm font-semibold text-ghost-muted mb-2">Rationale</h3>
          <p class="text-ghost-text">{selectedRecommendation.rationale}</p>
        </div>
        
        <div>
          <h3 class="text-sm font-semibold text-ghost-muted mb-2">Expected Benefit</h3>
          <p class="text-ghost-text">{selectedRecommendation.expected_benefit}</p>
        </div>
        
        <div class="grid grid-cols-2 gap-4">
          <div>
            <h3 class="text-sm font-semibold text-ghost-muted mb-2">Affected Device Groups</h3>
            <div class="flex flex-wrap gap-1">
              {#each selectedRecommendation.affected_device_groups as dg}
                <span class="px-2 py-1 bg-ghost-surface rounded text-sm">{dg}</span>
              {/each}
            </div>
          </div>
          
          <div>
            <h3 class="text-sm font-semibold text-ghost-muted mb-2">Effort Estimate</h3>
            <p class="text-ghost-text">
              {selectedRecommendation.estimated_effort.hours_min} - {selectedRecommendation.estimated_effort.hours_max} hours
              <span class="text-ghost-muted">({selectedRecommendation.estimated_effort.complexity} complexity)</span>
            </p>
          </div>
        </div>
        
        {#if selectedRecommendation.affected_rules.length > 0}
          <div>
            <h3 class="text-sm font-semibold text-ghost-muted mb-2">Affected Rules ({selectedRecommendation.affected_rules.length})</h3>
            <div class="space-y-2 max-h-48 overflow-y-auto">
              {#each selectedRecommendation.affected_rules as rule}
                <div class="px-3 py-2 bg-ghost-surface rounded text-sm">
                  <div class="font-mono font-semibold">{rule.name}</div>
                  <div class="text-ghost-muted text-xs mt-1">
                    {rule.device_group}
                    {#if rule.position !== null}
                      • Position: {rule.position}
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {/if}
        
        <div>
          <h3 class="text-sm font-semibold text-ghost-muted mb-2">Risk Assessment</h3>
          <div class="p-4 bg-ghost-surface/50 rounded-lg">
            <div class="flex items-center gap-2 mb-2">
              <span class="px-2 py-0.5 rounded text-xs {getPriorityBgColor(selectedRecommendation.risk_assessment.level)}">
                {selectedRecommendation.risk_assessment.level.toUpperCase()} RISK
              </span>
              {#if selectedRecommendation.risk_assessment.requires_change_window}
                <span class="px-2 py-0.5 bg-yellow-500/20 text-yellow-400 rounded text-xs">Requires Change Window</span>
              {/if}
              {#if selectedRecommendation.risk_assessment.requires_peer_review}
                <span class="px-2 py-0.5 bg-blue-500/20 text-blue-400 rounded text-xs">Requires Peer Review</span>
              {/if}
            </div>
            
            {#if selectedRecommendation.risk_assessment.factors.length > 0}
              <div class="mt-3">
                <h4 class="text-xs font-semibold text-ghost-muted mb-1">Risk Factors</h4>
                <ul class="list-disc list-inside text-sm text-ghost-muted">
                  {#each selectedRecommendation.risk_assessment.factors as factor}
                    <li>{factor}</li>
                  {/each}
                </ul>
              </div>
            {/if}
            
            {#if selectedRecommendation.risk_assessment.mitigations.length > 0}
              <div class="mt-3">
                <h4 class="text-xs font-semibold text-ghost-muted mb-1">Mitigations</h4>
                <ul class="list-disc list-inside text-sm text-ghost-muted">
                  {#each selectedRecommendation.risk_assessment.mitigations as mitigation}
                    <li>{mitigation}</li>
                  {/each}
                </ul>
              </div>
            {/if}
          </div>
        </div>
        
        <div class="flex items-center justify-between pt-4 border-t border-ghost-border">
          <div class="text-sm text-ghost-muted">
            Impact Score: <span class="text-ghost-text font-semibold">{Math.round(selectedRecommendation.impact_score * 100)}%</span>
            • Confidence: <span class="text-ghost-text font-semibold">{Math.round(selectedRecommendation.confidence_score * 100)}%</span>
          </div>
          <button 
            on:click={() => selectedRecommendation = null}
            class="glass-button px-4 py-2"
          >
            Close
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
