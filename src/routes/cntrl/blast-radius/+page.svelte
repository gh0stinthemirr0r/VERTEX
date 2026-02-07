<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { fade, fly, slide, scale } from 'svelte/transition';
    import { quintOut, elasticOut } from 'svelte/easing';
    import {
      TrendingUp,
      TrendingDown,
      RefreshCw,
      Download,
      BarChart3,
      AlertTriangle,
      Activity,
      Shield,
      Network,
      Laptop,
      ClipboardCheck,
      UserCog,
      Clock,
      MapPin,
      Lock,
      ChevronRight,
      ChevronDown,
      Bell,
      CheckCircle,
      XCircle,
      Eye,
      Filter,
      Settings,
      Zap,
      Layers,
      Target,
      Minus,
      ArrowUp,
      ArrowDown,
      AlertCircle,
      Info,
      Calendar,
      Search,
      X,
      Maximize2,
      MoreHorizontal,
      FileJson,
      FileSpreadsheet,
      Printer
    } from 'lucide-svelte';
    import { BaselineEngineService, type BaselineAnalysis, type DetectedAnomaly, type BaselineMetric, type CategorySummary, type BaselineAlert, type MetricCorrelation, type MetricForecast, type AnalysisRecommendation, getTrendColor, formatPercentage, formatNumber, formatDateTime, generateSparklinePath, getCategoryInfo } from '$lib/types/baseline';
    import { activeConnection, connections, connectionService, CONNECTION_ERROR_MESSAGES } from '$lib/stores/connections';
    import { exportService } from '$lib/services/export';
  
    // ═══════════════════════════════════════════════════════════════════════════════
    // STATE
    // ═══════════════════════════════════════════════════════════════════════════════
  
    let loading = false;
    let error: string | null = null;
    let analysis: BaselineAnalysis | null = null;
    
    // Filters and settings
    let timeRangeDays = 30;
    let selectedCategory: string | null = null;
    let showAnomaliesOnly = false;
    let searchQuery = '';
    let showSettings = false;
    let showExportMenu = false;
    
    // View state
    let activeTab: 'overview' | 'categories' | 'anomalies' | 'correlations' | 'forecasts' = 'overview';

    function handleTabClick(tabKey: string) {
        activeTab = tabKey as typeof activeTab;
    }
    let expandedCategories: Set<string> = new Set();
    let selectedAnomaly: DetectedAnomaly | null = null;
    
    // Animation state
    let mounted = false;
  
    // ═══════════════════════════════════════════════════════════════════════════════
    // COMPUTED VALUES
    // ═══════════════════════════════════════════════════════════════════════════════
  
    $: filteredMetrics = analysis ? filterMetrics(analysis) : [];
    $: severityColor = {
      'Critical': 'text-red-400 bg-red-500/20 border-red-500/40',
      'High': 'text-orange-400 bg-orange-500/20 border-orange-500/40',
      'Medium': 'text-yellow-400 bg-yellow-500/20 border-yellow-500/40',
      'Low': 'text-blue-400 bg-blue-500/20 border-blue-500/40',
      'Info': 'text-gray-400 bg-gray-500/20 border-gray-500/40'
    };
    $: healthGradeColor = {
      'Excellent': 'text-emerald-400',
      'Good': 'text-green-400',
      'Fair': 'text-yellow-400',
      'Poor': 'text-orange-400',
      'Critical': 'text-red-400'
    };
    $: healthGradeBg = {
      'Excellent': 'bg-emerald-500/20 border-emerald-500/40',
      'Good': 'bg-green-500/20 border-green-500/40',
      'Fair': 'bg-yellow-500/20 border-yellow-500/40',
      'Poor': 'bg-orange-500/20 border-orange-500/40',
      'Critical': 'bg-red-500/20 border-red-500/40'
    };
  
    // ═══════════════════════════════════════════════════════════════════════════════
    // FUNCTIONS
    // ═══════════════════════════════════════════════════════════════════════════════
  
    function filterMetrics(data: BaselineAnalysis): BaselineMetric[] {
      let metrics: BaselineMetric[] = [];
      
      // Collect all metrics from categories
      data.category_summaries.forEach(cat => {
        if (!selectedCategory || cat.category === selectedCategory) {
          metrics = [...metrics, ...cat.metrics];
        }
      });
  
      // Filter by anomaly
      if (showAnomaliesOnly) {
        metrics = metrics.filter(m => m.is_anomaly);
      }
  
      // Filter by search
      if (searchQuery) {
        const query = searchQuery.toLowerCase();
        metrics = metrics.filter(m => 
          m.name.toLowerCase().includes(query) ||
          m.category.toLowerCase().includes(query)
        );
      }
  
      return metrics;
    }
  
    async function loadAnalysis() {
      // Ensure ISE connection (same pattern as Exception Report)
      const connectionId = await connectionService.ensureISEConnection();
      if (!connectionId) {
        error = CONNECTION_ERROR_MESSAGES.ISE;
        loading = false;
        analysis = null;
        return;
      }
      
      await connectionService.loadActiveConnection('ise_cntrl');
      const activeConn = $activeConnection;
      if (!activeConn || !['ISE'].includes(activeConn.kind)) {
        error = CONNECTION_ERROR_MESSAGES.ISE;
        loading = false;
        analysis = null;
        return;
      }
  
      loading = true;
      error = null;
      
      try {
        const connectionId = $activeConnection?.id;
        analysis = await BaselineEngineService.runAnalysis({
          connectionId,
          time_range_days: timeRangeDays,
          include_forecasts: true,
          include_correlations: true,
        });
      } catch (e: any) {
        error = e.toString();
      } finally {
        loading = false;
      }
    }
  
    function getTrendIcon(trend: string) {
      switch (trend) {
        case 'StrongUp': return TrendingUp;
        case 'Up': return ArrowUp;
        case 'Down': return ArrowDown;
        case 'StrongDown': return TrendingDown;
        default: return Minus;
      }
    }
  
    function getCategoryIcon(category: string) {
      switch (category) {
        case 'authorization_rules': return Shield;
        case 'vlan_assignments': return Network;
        case 'device_types': return Laptop;
        case 'authentication_volume': return Activity;
        case 'posture_compliance': return ClipboardCheck;
        case 'profile_changes': return UserCog;
        case 'failed_authentications': return AlertTriangle;
        case 'session_durations': return Clock;
        case 'network_locations': return MapPin;
        case 'security_groups': return Lock;
        default: return Layers;
      }
    }
  
    function toggleCategory(category: string) {
      if (expandedCategories.has(category)) {
        expandedCategories.delete(category);
      } else {
        expandedCategories.add(category);
      }
      expandedCategories = expandedCategories;
    }
  
    async function acknowledgeAnomaly(anomalyId: string) {
      try {
        await BaselineEngineService.acknowledgeAnomaly(anomalyId);
        // Refresh data
        await loadAnalysis();
      } catch (e: any) {
        console.error('Failed to acknowledge anomaly:', e);
      }
    }
  
    function exportAnalysis(format: 'json' | 'csv') {
      if (!analysis) return;
      
      const filename = `behavior-baseline-${new Date().toISOString().split('T')[0]}`;
      
      if (format === 'json') {
        exportService.exportAsJson(filename, analysis);
      } else {
        // Export metrics as CSV - wrap in ExportData format
        const rows = filteredMetrics.map(m => ({
          name: m.name,
          category: m.category,
          current_value: m.current_value,
          baseline_value: m.baseline_value,
          change_percentage: m.change_percentage,
          trend: m.trend,
          z_score: m.z_score,
          is_anomaly: m.is_anomaly,
          severity: m.anomaly_severity || 'N/A'
        }));
        // exportAsCsv expects ExportData format, but we can pass an object with a generic array
        exportService.exportAsCsv(filename, { endpoints: rows } as any);
      }
      showExportMenu = false;
    }
  
    // Sparkline SVG generator
    function generateSparkline(data: number[], width: number = 80, height: number = 24): string {
      if (!data || data.length < 2) return '';
      
      const min = Math.min(...data);
      const max = Math.max(...data);
      const range = max - min || 1;
      
      const points = data.map((value, index) => {
        const x = (index / (data.length - 1)) * width;
        const y = height - ((value - min) / range) * height;
        return `${x},${y}`;
      }).join(' ');
      
      return points;
    }
  
    onMount(async () => {
      await connectionService.loadConnections('ise_cntrl');
      await connectionService.loadActiveConnection('ise_cntrl');
      await loadAnalysis();
      mounted = true;
    });
  </script>
  
  <svelte:head>
    <title>Behavior Baseline Engine - ISE-CNTRL</title>
    <style>
      @import url('https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600;700&family=Plus+Jakarta+Sans:wght@400;500;600;700;800&display=swap');
    </style>
  </svelte:head>
  
  <div class="min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950 text-slate-100 font-['Plus_Jakarta_Sans']">
    <!-- Background Effects -->
    <div class="fixed inset-0 overflow-hidden pointer-events-none">
      <div class="absolute top-0 left-1/4 w-96 h-96 bg-cyan-500/5 rounded-full blur-3xl"></div>
      <div class="absolute bottom-0 right-1/4 w-96 h-96 bg-violet-500/5 rounded-full blur-3xl"></div>
      <div class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[800px] h-[800px] bg-gradient-radial from-cyan-500/3 to-transparent rounded-full"></div>
    </div>
  
    <div class="relative z-10 p-6 lg:p-8 space-y-6">
      <!-- Header -->
      {#if mounted}
        <header class="flex flex-col lg:flex-row lg:items-center justify-between gap-4" in:fly={{ y: -20, duration: 500, delay: 100 }}>
          <div>
            <div class="flex items-center gap-3 mb-2">
              <div class="p-2.5 bg-gradient-to-br from-cyan-500/20 to-violet-500/20 rounded-xl border border-cyan-500/30">
                <Activity class="w-6 h-6 text-cyan-400" />
              </div>
              <h1 class="text-3xl font-bold bg-gradient-to-r from-white via-slate-200 to-slate-400 bg-clip-text text-transparent">
                Behavior Baseline Engine
              </h1>
              <span class="px-2 py-0.5 text-xs font-semibold bg-cyan-500/20 text-cyan-400 rounded-full border border-cyan-500/30">
                v4.0
              </span>
            </div>
            <p class="text-slate-400 text-sm">
              Enterprise-grade behavioral analytics with anomaly detection, forecasting, and correlation analysis
            </p>
          </div>
          
          <div class="flex items-center gap-3 flex-wrap">
            <!-- Time Range Selector -->
            <div class="relative">
              <Calendar class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400" />
              <select 
                bind:value={timeRangeDays} 
                on:change={loadAnalysis}
                class="pl-10 pr-4 py-2.5 bg-slate-800/80 backdrop-blur-sm border border-slate-700/50 rounded-xl text-sm font-medium text-slate-200 focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50 appearance-none cursor-pointer hover:bg-slate-700/80 transition-colors"
              >
                <option value={7}>Last 7 days</option>
                <option value={30}>Last 30 days</option>
                <option value={90}>Last 90 days</option>
              </select>
            </div>
  
            <!-- Export Menu -->
            <div class="relative">
              <button
                on:click={() => showExportMenu = !showExportMenu}
                disabled={!analysis}
                class="px-4 py-2.5 bg-slate-800/80 backdrop-blur-sm border border-slate-700/50 rounded-xl text-sm font-medium text-slate-200 hover:bg-slate-700/80 transition-all flex items-center gap-2 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                <Download class="w-4 h-4" />
                Export
              </button>
              {#if showExportMenu}
                <div 
                  class="absolute right-0 top-full mt-2 w-48 bg-slate-800 border border-slate-700/50 rounded-xl shadow-xl overflow-hidden z-50"
                  transition:scale={{ duration: 150, start: 0.95 }}
                >
                  <button 
                    on:click={() => exportAnalysis('json')}
                    class="w-full px-4 py-3 text-left text-sm hover:bg-slate-700/50 flex items-center gap-3 transition-colors"
                  >
                    <FileJson class="w-4 h-4 text-cyan-400" />
                    Export as JSON
                  </button>
                  <button 
                    on:click={() => exportAnalysis('csv')}
                    class="w-full px-4 py-3 text-left text-sm hover:bg-slate-700/50 flex items-center gap-3 transition-colors"
                  >
                    <FileSpreadsheet class="w-4 h-4 text-green-400" />
                    Export as CSV
                  </button>
                </div>
              {/if}
            </div>
  
            <!-- Analyze Button -->
            <button
              on:click={loadAnalysis}
              disabled={loading}
              class="px-5 py-2.5 bg-gradient-to-r from-cyan-500 to-violet-500 hover:from-cyan-400 hover:to-violet-400 rounded-xl text-sm font-semibold text-white shadow-lg shadow-cyan-500/25 transition-all flex items-center gap-2 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <RefreshCw class="w-4 h-4 {loading ? 'animate-spin' : ''}" />
              {loading ? 'Analyzing...' : 'Analyze'}
            </button>
          </div>
        </header>
      {/if}
  
      <!-- Error State -->
      {#if error}
        <div 
          class="bg-red-500/10 border border-red-500/30 rounded-2xl p-6 backdrop-blur-sm"
          in:fly={{ y: 20, duration: 300 }}
        >
          <div class="flex items-start gap-4">
            <div class="p-2 bg-red-500/20 rounded-lg">
              <AlertTriangle class="w-5 h-5 text-red-400" />
            </div>
            <div>
              <h3 class="font-semibold text-red-400 mb-1">Analysis Error</h3>
              <p class="text-slate-300 text-sm">{error}</p>
            </div>
          </div>
        </div>
      {/if}
  
      <!-- Loading State -->
      {#if loading && !analysis}
        <div 
          class="bg-slate-800/50 border border-slate-700/50 rounded-2xl p-16 backdrop-blur-sm text-center"
          in:fade={{ duration: 200 }}
        >
          <div class="relative w-20 h-20 mx-auto mb-6">
            <div class="absolute inset-0 border-4 border-slate-700 rounded-full"></div>
            <div class="absolute inset-0 border-4 border-cyan-500 border-t-transparent rounded-full animate-spin"></div>
            <Activity class="absolute inset-0 m-auto w-8 h-8 text-cyan-400 animate-pulse" />
          </div>
          <h3 class="text-lg font-semibold mb-2">Analyzing Behavioral Baselines</h3>
          <p class="text-slate-400 text-sm">Processing metrics, detecting anomalies, and generating insights...</p>
        </div>
      {/if}
  
      <!-- Analysis Results -->
      {#if analysis && mounted}
        <!-- Health Overview Cards -->
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4" in:fly={{ y: 20, duration: 500, delay: 200 }}>
          <!-- Health Score Card -->
          <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-5 relative overflow-hidden group hover:border-cyan-500/30 transition-all">
            <div class="absolute inset-0 bg-gradient-to-br from-cyan-500/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity"></div>
            <div class="relative">
              <div class="flex items-center justify-between mb-3">
                <span class="text-xs font-medium text-slate-400 uppercase tracking-wider">Health Score</span>
                <div class="p-1.5 bg-slate-700/50 rounded-lg">
                  <Target class="w-4 h-4 text-cyan-400" />
                </div>
              </div>
              <div class="flex items-end gap-3">
                <span class="text-4xl font-bold {healthGradeColor[analysis.overall_health_grade]}">{analysis.overall_health_score.toFixed(0)}</span>
                <span class="text-slate-400 text-sm mb-1">/ 100</span>
              </div>
              <div class="mt-3 flex items-center gap-2">
                <span class="px-2 py-1 text-xs font-semibold rounded-lg {healthGradeBg[analysis.overall_health_grade]} {healthGradeColor[analysis.overall_health_grade]}">
                  {analysis.overall_health_grade}
                </span>
              </div>
            </div>
          </div>
  
          <!-- Metrics Analyzed Card -->
          <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-5 relative overflow-hidden group hover:border-violet-500/30 transition-all">
            <div class="absolute inset-0 bg-gradient-to-br from-violet-500/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity"></div>
            <div class="relative">
              <div class="flex items-center justify-between mb-3">
                <span class="text-xs font-medium text-slate-400 uppercase tracking-wider">Metrics Analyzed</span>
                <div class="p-1.5 bg-slate-700/50 rounded-lg">
                  <BarChart3 class="w-4 h-4 text-violet-400" />
                </div>
              </div>
              <span class="text-4xl font-bold text-white">{analysis.total_metrics_analyzed}</span>
              <div class="mt-3 flex items-center gap-2 text-sm text-slate-400">
                <span>Across {analysis.category_summaries.length} categories</span>
              </div>
            </div>
          </div>
  
          <!-- Anomalies Card -->
          <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-5 relative overflow-hidden group hover:border-orange-500/30 transition-all">
            <div class="absolute inset-0 bg-gradient-to-br from-orange-500/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity"></div>
            <div class="relative">
              <div class="flex items-center justify-between mb-3">
                <span class="text-xs font-medium text-slate-400 uppercase tracking-wider">Anomalies Detected</span>
                <div class="p-1.5 bg-slate-700/50 rounded-lg">
                  <AlertCircle class="w-4 h-4 text-orange-400" />
                </div>
              </div>
              <span class="text-4xl font-bold {analysis.total_anomalies > 0 ? 'text-orange-400' : 'text-green-400'}">
                {analysis.total_anomalies}
              </span>
              <div class="mt-3 flex items-center gap-2">
                {#if analysis.severity_breakdown.critical > 0}
                  <span class="px-2 py-0.5 text-xs font-semibold bg-red-500/20 text-red-400 rounded-lg border border-red-500/30">
                    {analysis.severity_breakdown.critical} Critical
                  </span>
                {/if}
                {#if analysis.severity_breakdown.high > 0}
                  <span class="px-2 py-0.5 text-xs font-semibold bg-orange-500/20 text-orange-400 rounded-lg border border-orange-500/30">
                    {analysis.severity_breakdown.high} High
                  </span>
                {/if}
              </div>
            </div>
          </div>
  
          <!-- Overall Trend Card -->
          <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-5 relative overflow-hidden group hover:border-emerald-500/30 transition-all">
            <div class="absolute inset-0 bg-gradient-to-br from-emerald-500/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity"></div>
            <div class="relative">
              <div class="flex items-center justify-between mb-3">
                <span class="text-xs font-medium text-slate-400 uppercase tracking-wider">Overall Trend</span>
                <div class="p-1.5 bg-slate-700/50 rounded-lg">
                  <svelte:component this={getTrendIcon(analysis.overall_trend)} class="w-4 h-4 {getTrendColor(analysis.overall_trend)}" />
                </div>
              </div>
              <div class="flex items-center gap-3">
                <span class="text-2xl font-bold {getTrendColor(analysis.overall_trend)}">
                  {analysis.overall_trend.replace('Strong', 'Strong ')}
                </span>
              </div>
              <div class="mt-3 text-sm text-slate-400">
                Last analyzed: {formatDateTime(analysis.generated_at)}
              </div>
            </div>
          </div>
        </div>
  
        <!-- Navigation Tabs -->
        <nav class="flex items-center gap-1 bg-slate-800/30 p-1 rounded-xl border border-slate-700/30 w-fit" in:fly={{ y: 20, duration: 500, delay: 300 }}>
          {#each [
            { key: 'overview', label: 'Overview', icon: Layers },
            { key: 'categories', label: 'Categories', icon: BarChart3 },
            { key: 'anomalies', label: 'Anomalies', icon: AlertTriangle },
            { key: 'correlations', label: 'Correlations', icon: Zap },
            { key: 'forecasts', label: 'Forecasts', icon: TrendingUp }
          ] as tab}
              {@const tabKey = tab.key}
              <button
                on:click={() => handleTabClick(tabKey)}
                class="px-4 py-2 rounded-lg text-sm font-medium transition-all flex items-center gap-2 {activeTab === tabKey ? 'bg-slate-700/80 text-white shadow-lg' : 'text-slate-400 hover:text-white hover:bg-slate-700/30'}"
              >
              <svelte:component this={tab.icon} class="w-4 h-4" />
              {tab.label}
              {#if tab.key === 'anomalies' && analysis.total_anomalies > 0}
                <span class="px-1.5 py-0.5 text-xs bg-orange-500/20 text-orange-400 rounded-md">{analysis.total_anomalies}</span>
              {/if}
            </button>
          {/each}
        </nav>
  
        <!-- Tab Content -->
        {#if activeTab === 'overview'}
          <div class="grid grid-cols-1 lg:grid-cols-3 gap-6" in:fade={{ duration: 200 }}>
            <!-- Left Column: Trending & Categories -->
            <div class="lg:col-span-2 space-y-6">
              <!-- Top Trending Up -->
              {#if analysis.top_trending_up.length > 0}
                <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-6">
                  <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                    <TrendingUp class="w-5 h-5 text-emerald-400" />
                    Top Trending Up
                  </h3>
                  <div class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
                    {#each analysis.top_trending_up.slice(0, 6) as metric, i}
                      <div 
                        class="p-4 bg-slate-900/50 rounded-xl border border-emerald-500/20 hover:border-emerald-500/40 transition-all cursor-pointer"
                        in:fly={{ y: 10, duration: 300, delay: i * 50 }}
                      >
                        <div class="flex items-start justify-between mb-2">
                          <h4 class="font-medium text-slate-200 text-sm truncate flex-1 pr-2">{metric.name}</h4>
                          <span class="text-emerald-400 font-bold text-sm whitespace-nowrap">{formatPercentage(metric.change_percentage)}</span>
                        </div>
                        <div class="flex items-center justify-between text-xs text-slate-400">
                          <span>Current: {formatNumber(metric.current_value)}</span>
                          <span>Base: {formatNumber(metric.baseline_value)}</span>
                        </div>
                        <!-- Sparkline -->
                        {#if metric.sparkline.length > 1}
                          <svg class="w-full h-6 mt-3" viewBox="0 0 80 24" preserveAspectRatio="none">
                            <polyline 
                              points={generateSparkline(metric.sparkline)}
                              fill="none"
                              stroke="rgb(52, 211, 153)"
                              stroke-width="1.5"
                              stroke-linecap="round"
                              stroke-linejoin="round"
                            />
                          </svg>
                        {/if}
                      </div>
                    {/each}
                  </div>
                </div>
              {/if}
  
              <!-- Category Health Grid -->
              <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-6">
                <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                  <BarChart3 class="w-5 h-5 text-violet-400" />
                  Category Health
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                  {#each analysis.category_summaries as cat, i}
                    <div 
                      class="p-4 bg-slate-900/50 rounded-xl border border-slate-700/30 hover:border-slate-600/50 transition-all cursor-pointer"
                      on:click={() => { selectedCategory = cat.category; activeTab = 'categories'; }}
                      on:keydown={(e) => e.key === 'Enter' && (selectedCategory = cat.category, activeTab = 'categories')}
                      role="button"
                      tabindex="0"
                      in:fly={{ y: 10, duration: 300, delay: i * 50 }}
                    >
                      <div class="flex items-center gap-3 mb-3">
                        <div class="p-2 bg-slate-800 rounded-lg">
                          <svelte:component this={getCategoryIcon(cat.category)} class="w-5 h-5 text-cyan-400" />
                        </div>
                        <div class="flex-1 min-w-0">
                          <h4 class="font-medium text-slate-200 truncate">{cat.display_name}</h4>
                          <span class="text-xs text-slate-400">{cat.total_metrics} metrics</span>
                        </div>
                        <div class="text-right">
                          <div class="text-lg font-bold {cat.health_score >= 75 ? 'text-green-400' : cat.health_score >= 50 ? 'text-yellow-400' : 'text-red-400'}">
                            {cat.health_score.toFixed(0)}%
                          </div>
                        </div>
                      </div>
                      <!-- Health Bar -->
                      <div class="h-2 bg-slate-700 rounded-full overflow-hidden">
                        <div 
                          class="h-full transition-all duration-500 {cat.health_score >= 75 ? 'bg-gradient-to-r from-green-500 to-emerald-400' : cat.health_score >= 50 ? 'bg-gradient-to-r from-yellow-500 to-orange-400' : 'bg-gradient-to-r from-red-500 to-orange-500'}"
                          style="width: {cat.health_score}%"
                        ></div>
                      </div>
                      {#if cat.anomaly_count > 0}
                        <div class="mt-3 flex items-center gap-2">
                          <AlertCircle class="w-3.5 h-3.5 text-orange-400" />
                          <span class="text-xs text-orange-400">{cat.anomaly_count} anomalies detected</span>
                        </div>
                      {/if}
                    </div>
                  {/each}
                </div>
              </div>
            </div>
  
            <!-- Right Column: Alerts & Recommendations -->
            <div class="space-y-6">
              <!-- Active Alerts -->
              <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-6">
                <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                  <Bell class="w-5 h-5 text-orange-400" />
                  Active Alerts
                  {#if analysis.active_alerts.length > 0}
                    <span class="px-2 py-0.5 text-xs bg-orange-500/20 text-orange-400 rounded-lg">{analysis.active_alerts.length}</span>
                  {/if}
                </h3>
                {#if analysis.active_alerts.length === 0}
                  <div class="text-center py-8">
                    <CheckCircle class="w-12 h-12 text-green-400/50 mx-auto mb-3" />
                    <p class="text-slate-400 text-sm">No active alerts</p>
                  </div>
                {:else}
                  <div class="space-y-3 max-h-80 overflow-y-auto">
                    {#each analysis.active_alerts.slice(0, 5) as alert}
                      <div class="p-3 bg-slate-900/50 rounded-xl border {severityColor[alert.severity]} border-l-4">
                        <div class="flex items-start justify-between gap-2">
                          <div class="flex-1 min-w-0">
                            <h4 class="font-medium text-sm truncate">{alert.title}</h4>
                            <p class="text-xs text-slate-400 mt-1 line-clamp-2">{alert.description}</p>
                          </div>
                          <span class="text-xs font-medium px-2 py-1 rounded-lg {severityColor[alert.severity]}">{alert.severity}</span>
                        </div>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
  
              <!-- Recommendations -->
              <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-6">
                <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                  <Zap class="w-5 h-5 text-yellow-400" />
                  Recommendations
                </h3>
                {#if analysis.recommendations.length === 0}
                  <div class="text-center py-8">
                    <CheckCircle class="w-12 h-12 text-green-400/50 mx-auto mb-3" />
                    <p class="text-slate-400 text-sm">No recommendations at this time</p>
                  </div>
                {:else}
                  <div class="space-y-3">
                    {#each analysis.recommendations.slice(0, 4) as rec}
                      <div class="p-3 bg-slate-900/50 rounded-xl border border-slate-700/30 hover:border-yellow-500/30 transition-colors cursor-pointer">
                        <div class="flex items-start gap-3">
                          <div class="flex-shrink-0 w-6 h-6 rounded-full bg-yellow-500/20 flex items-center justify-center text-yellow-400 text-xs font-bold">
                            {rec.priority}
                          </div>
                          <div class="flex-1 min-w-0">
                            <h4 class="font-medium text-sm">{rec.title}</h4>
                            <p class="text-xs text-slate-400 mt-1 line-clamp-2">{rec.description}</p>
                            <div class="flex items-center gap-3 mt-2 text-xs text-slate-500">
                              <span>Impact: {rec.impact}</span>
                              <span>•</span>
                              <span>Effort: {rec.effort}</span>
                            </div>
                          </div>
                        </div>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            </div>
          </div>
        {/if}
  
        {#if activeTab === 'categories'}
          <div class="space-y-4" in:fade={{ duration: 200 }}>
            <!-- Filter Bar -->
            <div class="flex items-center gap-4 flex-wrap">
              <div class="relative flex-1 max-w-md">
                <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400" />
                <input 
                  type="text"
                  bind:value={searchQuery}
                  placeholder="Search metrics..."
                  class="w-full pl-10 pr-4 py-2.5 bg-slate-800/80 border border-slate-700/50 rounded-xl text-sm focus:outline-none focus:ring-2 focus:ring-cyan-500/50 focus:border-cyan-500/50"
                />
              </div>
              <label class="flex items-center gap-2 text-sm text-slate-400 cursor-pointer">
                <input 
                  type="checkbox" 
                  bind:checked={showAnomaliesOnly}
                  class="w-4 h-4 rounded border-slate-600 bg-slate-700 text-cyan-500 focus:ring-cyan-500/50"
                />
                Show anomalies only
              </label>
            </div>
  
            <!-- Category Accordion -->
            {#each analysis.category_summaries as cat, catIdx}
              <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl overflow-hidden" in:fly={{ y: 20, duration: 300, delay: catIdx * 50 }}>
                <button 
                  on:click={() => toggleCategory(cat.category)}
                  class="w-full p-4 flex items-center gap-4 hover:bg-slate-700/30 transition-colors"
                >
                  <div class="p-2.5 bg-slate-700/50 rounded-xl">
                    <svelte:component this={getCategoryIcon(cat.category)} class="w-5 h-5 text-cyan-400" />
                  </div>
                  <div class="flex-1 text-left">
                    <h3 class="font-semibold">{cat.display_name}</h3>
                    <p class="text-sm text-slate-400">{cat.total_metrics} metrics • {cat.anomaly_count} anomalies</p>
                  </div>
                  <div class="flex items-center gap-4">
                    <div class="text-right">
                      <div class="text-lg font-bold {cat.health_score >= 75 ? 'text-green-400' : cat.health_score >= 50 ? 'text-yellow-400' : 'text-red-400'}">
                        {cat.health_score.toFixed(0)}%
                      </div>
                      <span class="text-xs text-slate-400">Health</span>
                    </div>
                    <div class="w-8 h-8 flex items-center justify-center">
                      {#if expandedCategories.has(cat.category)}
                        <ChevronDown class="w-5 h-5 text-slate-400 transition-transform" />
                      {:else}
                        <ChevronRight class="w-5 h-5 text-slate-400 transition-transform" />
                      {/if}
                    </div>
                  </div>
                </button>
  
                {#if expandedCategories.has(cat.category)}
                  <div class="border-t border-slate-700/50" transition:slide={{ duration: 200 }}>
                    <div class="p-4 overflow-x-auto">
                      <table class="w-full">
                        <thead>
                          <tr class="border-b border-slate-700/50">
                            <th class="text-left p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Metric</th>
                            <th class="text-right p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Current</th>
                            <th class="text-right p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Baseline</th>
                            <th class="text-right p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Change</th>
                            <th class="text-center p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Trend</th>
                            <th class="text-right p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Z-Score</th>
                            <th class="text-center p-3 text-xs font-medium text-slate-400 uppercase tracking-wider">Status</th>
                          </tr>
                        </thead>
                        <tbody>
                          {#each cat.metrics.filter(m => !showAnomaliesOnly || m.is_anomaly).filter(m => !searchQuery || m.name.toLowerCase().includes(searchQuery.toLowerCase())) as metric}
                            <tr class="border-b border-slate-700/30 hover:bg-slate-700/20 transition-colors">
                              <td class="p-3">
                                <span class="font-medium text-slate-200">{metric.name}</span>
                              </td>
                              <td class="p-3 text-right font-mono text-sm">{formatNumber(metric.current_value)}</td>
                              <td class="p-3 text-right font-mono text-sm text-slate-400">{formatNumber(metric.baseline_value)}</td>
                              <td class="p-3 text-right">
                                <span class="font-semibold {getTrendColor(metric.trend)}">{formatPercentage(metric.change_percentage)}</span>
                              </td>
                              <td class="p-3 text-center">
                                <div class="flex items-center justify-center">
                                  <svelte:component this={getTrendIcon(metric.trend)} class="w-4 h-4 {getTrendColor(metric.trend)}" />
                                </div>
                              </td>
                              <td class="p-3 text-right font-mono text-sm {Math.abs(metric.z_score) > 2 ? 'text-orange-400' : 'text-slate-400'}">
                                {metric.z_score.toFixed(2)}
                              </td>
                              <td class="p-3 text-center">
                                {#if metric.is_anomaly}
                                  <span class="px-2 py-1 text-xs font-medium rounded-lg {severityColor[metric.anomaly_severity || 'Info']}">
                                    {metric.anomaly_severity}
                                  </span>
                                {:else}
                                  <span class="px-2 py-1 text-xs font-medium rounded-lg bg-green-500/20 text-green-400 border border-green-500/30">
                                    Normal
                                  </span>
                                {/if}
                              </td>
                            </tr>
                          {/each}
                        </tbody>
                      </table>
                    </div>
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
  
        {#if activeTab === 'anomalies'}
          <div class="space-y-4" in:fade={{ duration: 200 }}>
            {#if analysis.active_anomalies.length === 0}
              <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-16 text-center">
                <CheckCircle class="w-16 h-16 text-green-400/50 mx-auto mb-4" />
                <h3 class="text-xl font-semibold mb-2">No Anomalies Detected</h3>
                <p class="text-slate-400">All metrics are within expected baseline ranges.</p>
              </div>
            {:else}
              <!-- Severity Summary -->
              <div class="grid grid-cols-5 gap-4">
                {#each [
                  { key: 'critical', label: 'Critical', count: analysis.severity_breakdown.critical, color: 'red' },
                  { key: 'high', label: 'High', count: analysis.severity_breakdown.high, color: 'orange' },
                  { key: 'medium', label: 'Medium', count: analysis.severity_breakdown.medium, color: 'yellow' },
                  { key: 'low', label: 'Low', count: analysis.severity_breakdown.low, color: 'blue' },
                  { key: 'info', label: 'Info', count: analysis.severity_breakdown.info, color: 'gray' }
                ] as sev}
                  <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-xl p-4 text-center">
                    <div class="text-2xl font-bold text-{sev.color}-400">{sev.count}</div>
                    <div class="text-xs text-slate-400 mt-1">{sev.label}</div>
                  </div>
                {/each}
              </div>
  
              <!-- Anomaly Cards -->
              <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
                {#each analysis.active_anomalies as anomaly, i}
                  <div 
                    class="bg-slate-800/50 backdrop-blur-sm border rounded-2xl p-5 transition-all hover:shadow-lg {severityColor[anomaly.severity]} border-l-4"
                    in:fly={{ y: 20, duration: 300, delay: i * 50 }}
                  >
                    <div class="flex items-start justify-between mb-3">
                      <div class="flex items-center gap-3">
                        <div class="p-2 bg-slate-700/50 rounded-lg">
                          <AlertTriangle class="w-5 h-5 {anomaly.severity === 'Critical' ? 'text-red-400' : anomaly.severity === 'High' ? 'text-orange-400' : 'text-yellow-400'}" />
                        </div>
                        <div>
                          <h4 class="font-semibold">{anomaly.metric_name}</h4>
                          <span class="text-xs text-slate-400">{anomaly.category.replace(/_/g, ' ')}</span>
                        </div>
                      </div>
                      <span class="px-3 py-1 text-xs font-semibold rounded-lg {severityColor[anomaly.severity]}">
                        {anomaly.severity}
                      </span>
                    </div>
  
                    <p class="text-sm text-slate-300 mb-4">{anomaly.description}</p>
  
                    <div class="grid grid-cols-3 gap-4 mb-4">
                      <div class="text-center p-2 bg-slate-900/50 rounded-lg">
                        <div class="text-lg font-bold text-white">{formatNumber(anomaly.current_value)}</div>
                        <div class="text-xs text-slate-400">Current</div>
                      </div>
                      <div class="text-center p-2 bg-slate-900/50 rounded-lg">
                        <div class="text-lg font-bold text-slate-400">{formatNumber(anomaly.expected_value)}</div>
                        <div class="text-xs text-slate-400">Expected</div>
                      </div>
                      <div class="text-center p-2 bg-slate-900/50 rounded-lg">
                        <div class="text-lg font-bold {anomaly.z_score > 0 ? 'text-red-400' : 'text-blue-400'}">{anomaly.z_score.toFixed(2)}σ</div>
                        <div class="text-xs text-slate-400">Z-Score</div>
                      </div>
                    </div>
  
                    {#if anomaly.possible_causes.length > 0}
                      <div class="mb-4">
                        <h5 class="text-xs font-medium text-slate-400 uppercase tracking-wider mb-2">Possible Causes</h5>
                        <ul class="space-y-1">
                          {#each anomaly.possible_causes.slice(0, 2) as cause}
                            <li class="text-sm text-slate-300 flex items-center gap-2">
                              <div class="w-1 h-1 bg-slate-500 rounded-full"></div>
                              {cause}
                            </li>
                          {/each}
                        </ul>
                      </div>
                    {/if}
  
                    <div class="flex items-center justify-between pt-3 border-t border-slate-700/50">
                      <span class="text-xs text-slate-400">{formatDateTime(anomaly.detected_at)}</span>
                      <div class="flex items-center gap-2">
                        {#if anomaly.acknowledged}
                          <span class="text-xs text-green-400 flex items-center gap-1">
                            <CheckCircle class="w-3.5 h-3.5" />
                            Acknowledged
                          </span>
                        {:else}
                          <button 
                            on:click={() => acknowledgeAnomaly(anomaly.id)}
                            class="px-3 py-1.5 text-xs font-medium bg-cyan-500/20 hover:bg-cyan-500/30 text-cyan-400 rounded-lg transition-colors"
                          >
                            Acknowledge
                          </button>
                        {/if}
                        <button class="p-1.5 hover:bg-slate-700/50 rounded-lg transition-colors">
                          <Eye class="w-4 h-4 text-slate-400" />
                        </button>
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        {/if}
  
        {#if activeTab === 'correlations'}
          <div class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-6" in:fade={{ duration: 200 }}>
            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
              <Zap class="w-5 h-5 text-violet-400" />
              Metric Correlations
            </h3>
            {#if analysis.correlations.length === 0}
              <div class="text-center py-12">
                <Info class="w-12 h-12 text-slate-500 mx-auto mb-3" />
                <p class="text-slate-400">No significant correlations detected</p>
                <p class="text-sm text-slate-500 mt-1">Correlations require sufficient historical data</p>
              </div>
            {:else}
              <div class="overflow-x-auto">
                <table class="w-full">
                  <thead>
                    <tr class="border-b border-slate-700/50">
                      <th class="text-left p-3 text-xs font-medium text-slate-400 uppercase">Metric A</th>
                      <th class="text-left p-3 text-xs font-medium text-slate-400 uppercase">Metric B</th>
                      <th class="text-center p-3 text-xs font-medium text-slate-400 uppercase">Correlation</th>
                      <th class="text-center p-3 text-xs font-medium text-slate-400 uppercase">Strength</th>
                      <th class="text-center p-3 text-xs font-medium text-slate-400 uppercase">Direction</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each analysis.correlations as corr}
                      <tr class="border-b border-slate-700/30 hover:bg-slate-700/20">
                        <td class="p-3 font-medium">{corr.metric_a_name}</td>
                        <td class="p-3 font-medium">{corr.metric_b_name}</td>
                        <td class="p-3 text-center font-mono font-bold {corr.correlation_coefficient > 0 ? 'text-green-400' : 'text-red-400'}">
                          {corr.correlation_coefficient.toFixed(3)}
                        </td>
                        <td class="p-3 text-center">
                          <span class="px-2 py-1 text-xs rounded-lg {corr.strength === 'VeryStrong' || corr.strength === 'Strong' ? 'bg-violet-500/20 text-violet-400' : 'bg-slate-700 text-slate-400'}">
                            {corr.strength}
                          </span>
                        </td>
                        <td class="p-3 text-center">
                          {#if corr.direction === 'Positive'}
                            <ArrowUp class="w-4 h-4 text-green-400 mx-auto" />
                          {:else if corr.direction === 'Negative'}
                            <ArrowDown class="w-4 h-4 text-red-400 mx-auto" />
                          {:else}
                            <Minus class="w-4 h-4 text-slate-400 mx-auto" />
                          {/if}
                        </td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </div>
        {/if}
  
        {#if activeTab === 'forecasts'}
          <div class="grid grid-cols-1 lg:grid-cols-2 gap-4" in:fade={{ duration: 200 }}>
            {#if analysis.forecasts.length === 0}
              <div class="lg:col-span-2 bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-16 text-center">
                <TrendingUp class="w-16 h-16 text-slate-500 mx-auto mb-4" />
                <h3 class="text-xl font-semibold mb-2">No Forecasts Available</h3>
                <p class="text-slate-400">Forecasts require sufficient historical data for accurate predictions.</p>
              </div>
            {:else}
              {#each analysis.forecasts as forecast, i}
                <div 
                  class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-5"
                  in:fly={{ y: 20, duration: 300, delay: i * 50 }}
                >
                  <div class="flex items-start justify-between mb-4">
                    <div>
                      <h4 class="font-semibold">{forecast.metric_name}</h4>
                      <span class="text-xs text-slate-400">{forecast.category.replace(/_/g, ' ')}</span>
                    </div>
                    <div class="flex items-center gap-2">
                      <svelte:component this={getTrendIcon(forecast.predicted_trend)} class="w-5 h-5 {getTrendColor(forecast.predicted_trend)}" />
                      <span class="text-sm {getTrendColor(forecast.predicted_trend)}">{forecast.predicted_trend}</span>
                    </div>
                  </div>
                  <p class="text-sm text-slate-300 mb-4">{forecast.summary}</p>
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">Confidence</span>
                    <div class="flex items-center gap-2">
                      <div class="w-24 h-2 bg-slate-700 rounded-full overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-cyan-500 to-violet-500"
                          style="width: {forecast.confidence * 100}%"
                        ></div>
                      </div>
                      <span class="font-mono font-bold text-cyan-400">{(forecast.confidence * 100).toFixed(0)}%</span>
                    </div>
                  </div>
                </div>
              {/each}
            {/if}
          </div>
        {/if}
      {/if}
  
      <!-- Empty State -->
      {#if !loading && !analysis && !error && mounted}
        <div 
          class="bg-slate-800/50 backdrop-blur-sm border border-slate-700/50 rounded-2xl p-16 text-center"
          in:fly={{ y: 20, duration: 500, delay: 200 }}
        >
          <div class="mx-auto w-20 h-20 bg-gradient-to-br from-cyan-500/20 to-violet-500/20 rounded-2xl flex items-center justify-center mb-6">
            <BarChart3 class="w-10 h-10 text-cyan-400" />
          </div>
          <h3 class="text-xl font-semibold mb-3">Ready to Analyze</h3>
          <p class="text-slate-400 max-w-md mx-auto mb-6">
            Click Analyze to process behavioral baselines, detect anomalies, and generate predictive insights for your ISE environment.
          </p>
          <button
            on:click={loadAnalysis}
            class="px-6 py-3 bg-gradient-to-r from-cyan-500 to-violet-500 hover:from-cyan-400 hover:to-violet-400 rounded-xl text-sm font-semibold text-white shadow-lg shadow-cyan-500/25 transition-all"
          >
            Start Analysis
          </button>
        </div>
      {/if}
    </div>
  </div>
  
  <style>
    :global(body) {
      background-color: rgb(15 23 42);
    }
    
    /* Custom scrollbar */
    ::-webkit-scrollbar {
      width: 8px;
      height: 8px;
    }
    
    ::-webkit-scrollbar-track {
      background: rgb(30 41 59);
      border-radius: 4px;
    }
    
    ::-webkit-scrollbar-thumb {
      background: rgb(71 85 105);
      border-radius: 4px;
    }
    
    ::-webkit-scrollbar-thumb:hover {
      background: rgb(100 116 139);
    }
  
    /* Line clamp utility */
    .line-clamp-2 {
      display: -webkit-box;
      -webkit-line-clamp: 2;
      -webkit-box-orient: vertical;
      overflow: hidden;
      line-clamp: 2;
    }
  </style>
