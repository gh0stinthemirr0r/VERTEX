<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    TrendingUp, 
    TrendingDown,
    BarChart3, 
    RefreshCw,
    Download,
    Filter,
    Search,
    AlertTriangle,
    Activity,
    Zap,
    Shield,
    Clock,
    Target,
    Layers,
    ChevronDown,
    ChevronRight,
    X,
    Info,
    Settings,
    Eye,
    EyeOff,
    Maximize2,
    Minimize2,
    Calendar,
    ArrowUpRight,
    ArrowDownRight,
    Minus,
    AlertCircle,
    CheckCircle,
    XCircle,
    HelpCircle,
    MoreVertical,
    Copy,
    ExternalLink,
    FileText
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall } from '$lib/api/client';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import { fade, slide, fly } from 'svelte/transition';
  import { quintOut } from 'svelte/easing';

  // ============================================================================
  // Types
  // ============================================================================
  
  interface RuleHitData {
    rule_uuid: string;
    rule_name: string;
    rule_position: number;
    rule_type: string;
    total_hits: number;
    current_hits: number;
    hit_trend: string;
    trend_strength: number;
    last_hit_time: string | null;
    days_without_hits: number | null;
    hit_distribution: TimeSeriesPoint[];
    statistics: HitStatistics;
    anomalies: Anomaly[];
    health_score: number;
    tags: string[];
  }

  interface TimeSeriesPoint {
    timestamp: string;
    hits: number;
    delta: number;
    delta_percent: number;
    cumulative_hits: number;
    is_anomaly: boolean;
    anomaly_score: number;
  }

  interface HitStatistics {
    mean: number;
    median: number;
    std_dev: number;
    min: number;
    max: number;
    percentile_95: number;
    coefficient_of_variation: number;
    hit_rate_per_day: number;
  }

  interface Anomaly {
    anomaly_type: string;
    severity: string;
    detected_at: string;
    value: number;
    expected_value: number;
    description: string;
    recommendation: string | null;
  }

  interface HitmapAnalysis {
    device_group: string;
    analysis_id: string;
    time_range_days: number;
    rules: RuleHitData[];
    summary: AnalysisSummary;
    cold_rules: ColdRuleInfo[];
    cooling_rules: CoolingRuleInfo[];
    shadow_rules: ShadowRuleInfo[];
    top_rules: TopRuleInfo[];
    anomalous_rules: string[];
    optimization_recommendations: OptimizationRecommendation[];
    heatmap_data: HeatmapData;
    hourly_distribution: HourlyBucket[];
    daily_distribution: DailyBucket[];
    policy_health: PolicyHealthScore;
    generated_at: string;
    analysis_duration_ms: number;
  }

  interface AnalysisSummary {
    total_rules: number;
    total_hits: number;
    active_rules: number;
    cold_rules_count: number;
    hot_rules_count: number;
    average_hits_per_rule: number;
    median_hits_per_rule: number;
    rules_with_anomalies: number;
    overall_trend: string;
    hit_concentration: number;
    rule_efficiency_score: number;
  }

  interface ColdRuleInfo {
    rule_uuid: string;
    rule_name: string;
    rule_position: number;
    days_cold: number;
    last_hit: string | null;
    potential_causes: string[];
    recommendation: string;
  }

  interface CoolingRuleInfo {
    rule_uuid: string;
    rule_name: string;
    rule_position: number;
    hit_drop_percent: number;
    cooling_since: string;
    recommendation: string;
  }

  interface ShadowRuleInfo {
    shadowed_rule_uuid: string;
    shadowed_rule_name: string;
    shadowed_rule_position: number;
    shadowing_rule_uuid: string;
    shadowing_rule_name: string;
    shadowing_rule_position: number;
    shadow_confidence: number;
    recommendation: string;
  }

  interface TopRuleInfo {
    rule_uuid: string;
    rule_name: string;
    rule_position: number;
    hits: number;
    percent_of_total: number;
    trend: string;
    health_score: number;
  }

  interface OptimizationRecommendation {
    recommendation_id: string;
    category: string;
    priority: string;
    title: string;
    description: string;
    affected_rules: string[];
    estimated_impact: string;
    implementation_steps: string[];
  }

  interface HeatmapData {
    time_buckets: string[];
    rule_positions: number[];
    rule_names: string[];
    hit_matrix: number[][];
    normalized_matrix: number[][];
    max_hits: number;
    min_hits: number;
    total_hits: number;
  }

  interface HourlyBucket {
    hour: number;
    total_hits: number;
    average_hits: number;
  }

  interface DailyBucket {
    day_of_week: number;
    day_name: string;
    total_hits: number;
    average_hits: number;
  }

  interface PolicyHealthScore {
    overall_score: number;
    grade: string;
    dimensions: {
      coverage_score: number;
      efficiency_score: number;
      cleanliness_score: number;
      stability_score: number;
      security_score: number;
    };
    improvement_potential: number;
    key_issues: Array<{
      issue_type: string;
      severity: string;
      description: string;
      impact: string;
      remediation: string;
    }>;
  }

  interface RuleHistory {
    rule_uuid: string;
    rule_name: string;
    rule_position: number;
    history: TimeSeriesPoint[];
    total_hits: number;
    average_daily_hits: number;
    peak_hits: number;
    peak_time: string | null;
    statistics: HitStatistics;
    trend_analysis: {
      trend: string;
      trend_strength: number;
      trend_direction: number;
    };
    anomalies: Anomaly[];
    comparisons: {
      rank_by_hits: number;
      percentile: number;
      vs_average: number;
      vs_median: number;
    };
  }

  // ============================================================================
  // State
  // ============================================================================
  
  let deviceGroups: string[] = [];
  let selectedDeviceGroup: string | null = null;
  let hitmapData: HitmapAnalysis | null = null;
  let loading = false;
  let error: string | null = null;
  let searchQuery = '';
  let timeRange = '7d';
  let selectedRule: RuleHistory | null = null;
  let showRuleModal = false;
  
  // UI state
  let activeTab: 'overview' | 'heatmap' | 'rules' | 'recommendations' | 'health' = 'overview';

  // Helper function to set active tab
  function setActiveTab(tabId: string) {
    activeTab = tabId as 'overview' | 'heatmap' | 'rules' | 'recommendations' | 'health';
  }

  // Helper function to get dimension value
  function getDimensionValue(key: string): number {
    const dims = hitmapData?.policy_health?.dimensions;
    if (!dims) return 0;
    return dims[key as keyof typeof dims] || 0;
  }

  let showFilters = false;
  let sortField: keyof RuleHitData = 'current_hits';
  let sortDirection: 'asc' | 'desc' = 'desc';
  let selectedTrends: string[] = [];
  let selectedTags: string[] = [];
  let heatmapZoom = 1;
  let showHeatmapLegend = true;
  let expandedRecommendations: Set<string> = new Set();
  let autoRefresh = false;
  let refreshInterval: ReturnType<typeof setInterval> | null = null;
  let lastRefreshed: Date | null = null;

  // ============================================================================
  // Lifecycle
  // ============================================================================
  
  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    await loadDeviceGroups();
  });

  onDestroy(() => {
    if (refreshInterval) {
      clearInterval(refreshInterval);
    }
  });

  // Auto-refresh logic
  $: if (autoRefresh && selectedDeviceGroup && $activeConnection) {
    if (refreshInterval) clearInterval(refreshInterval);
    refreshInterval = setInterval(loadHitData, 60000); // Refresh every minute
  } else if (refreshInterval) {
    clearInterval(refreshInterval);
    refreshInterval = null;
  }

  // ============================================================================
  // Data Loading
  // ============================================================================
  
  async function loadDeviceGroups() {
    if (!$activeConnection) return;
    try {
      deviceGroups = await apiCall<string[]>('get_panorama_device_groups');
    } catch (err) {
      console.error('Failed to load device groups:', err);
      error = 'Failed to load device groups';
    }
  }

  async function loadHitData() {
    if (!selectedDeviceGroup || !$activeConnection) {
      hitmapData = null;
      return;
    }
    
    loading = true;
    error = null;
    
    try {
      const deviceGroupForApi = selectedDeviceGroup === 'Shared' ? null : selectedDeviceGroup;
      const timeWindowHours = timeRange === '7d' ? 168 : timeRange === '30d' ? 720 : 2160;
      
      // Use direct REST API call for consistency
      const { apiClient } = await import('$lib/api/client');
      
      // Try new enterprise endpoint first, fall back to basic endpoint
      try {
        const params = new URLSearchParams({
          ...(deviceGroupForApi && { deviceGroup: deviceGroupForApi }),
          timeRange: timeRange
        });
        
        hitmapData = await apiClient.get<HitmapAnalysis>(`/api/pa/hitmap-360?${params.toString()}`);
        
        // Ensure summary object exists
        if (hitmapData && !hitmapData.summary) {
          console.warn('[Hitmap-360] API response missing summary, creating default');
          const rules = hitmapData.rules || [];
          const totalHits = rules.reduce((sum, r) => sum + (r.current_hits || 0), 0);
          const activeRules = rules.filter(r => (r.current_hits || 0) > 0);
          const coldRules = rules.filter(r => (r.current_hits || 0) === 0);
          
          hitmapData.summary = {
            total_rules: rules.length,
            total_hits: totalHits,
            active_rules: activeRules.length,
            cold_rules_count: coldRules.length,
            hot_rules_count: Math.min(10, activeRules.length),
            average_hits_per_rule: rules.length > 0 ? totalHits / rules.length : 0,
            median_hits_per_rule: 0,
            rules_with_anomalies: rules.filter(r => r.anomalies && r.anomalies.length > 0).length,
            overall_trend: 'Stable',
            hit_concentration: 0.5,
            rule_efficiency_score: 70
          };
        }
        
        // Ensure policy_health object exists
        if (hitmapData && !hitmapData.policy_health) {
          console.warn('[Hitmap-360] API response missing policy_health, creating default');
          const rules = hitmapData.rules || [];
          const totalHits = rules.reduce((sum, r) => sum + (r.current_hits || 0), 0);
          const activeRules = rules.filter(r => (r.current_hits || 0) > 0);
          const coldRules = rules.filter(r => (r.current_hits || 0) === 0);
          const coverageScore = rules.length > 0 ? (activeRules.length / rules.length) * 100 : 0;
          const cleanlinessScore = rules.length > 0 ? ((rules.length - coldRules.length) / rules.length) * 100 : 0;
          
          hitmapData.policy_health = {
            overall_score: Math.round((coverageScore + cleanlinessScore + 70 + 80 + 75) / 5),
            grade: 'Good',
            dimensions: {
              coverage_score: coverageScore,
              efficiency_score: 70,
              cleanliness_score: cleanlinessScore,
              stability_score: 80,
              security_score: 75
            },
            improvement_potential: Math.max(0, 100 - Math.round((coverageScore + cleanlinessScore + 70 + 80 + 75) / 5)),
            key_issues: coldRules.length > 5 ? [{
              issue_type: 'Cold Rules',
              severity: 'Medium',
              description: `${coldRules.length} rules have no hits`,
              impact: 'Policy complexity',
              remediation: 'Review and remove unused rules'
            }] : []
          };
        }
        
        // Ensure all array properties exist
        if (hitmapData) {
          if (!hitmapData.rules) hitmapData.rules = [];
          if (!hitmapData.cold_rules) hitmapData.cold_rules = [];
          if (!hitmapData.cooling_rules) hitmapData.cooling_rules = [];
          if (!hitmapData.shadow_rules) hitmapData.shadow_rules = [];
          if (!hitmapData.top_rules) hitmapData.top_rules = [];
          if (!hitmapData.anomalous_rules) hitmapData.anomalous_rules = [];
          if (!hitmapData.optimization_recommendations) hitmapData.optimization_recommendations = [];
          if (!hitmapData.hourly_distribution) hitmapData.hourly_distribution = [];
          if (!hitmapData.daily_distribution) hitmapData.daily_distribution = [];
          if (!hitmapData.heatmap_data) {
            hitmapData.heatmap_data = {
              time_buckets: [],
              rule_positions: [],
              rule_names: [],
              hit_matrix: [],
              normalized_matrix: [],
              max_hits: 0,
              min_hits: 0,
              total_hits: 0
            };
          } else {
            if (!hitmapData.heatmap_data.time_buckets) hitmapData.heatmap_data.time_buckets = [];
            if (!hitmapData.heatmap_data.rule_positions) hitmapData.heatmap_data.rule_positions = [];
            if (!hitmapData.heatmap_data.rule_names) hitmapData.heatmap_data.rule_names = [];
            if (!hitmapData.heatmap_data.hit_matrix) hitmapData.heatmap_data.hit_matrix = [];
            if (!hitmapData.heatmap_data.normalized_matrix) hitmapData.heatmap_data.normalized_matrix = [];
          }
          
          // Ensure rules have required array properties
          hitmapData.rules.forEach(rule => {
            if (!rule.anomalies) rule.anomalies = [];
            if (!rule.tags) rule.tags = [];
            if (!rule.hit_distribution) rule.hit_distribution = [];
          });
          
          // Ensure optimization_recommendations have required array properties
          hitmapData.optimization_recommendations.forEach(rec => {
            if (!rec.affected_rules) rec.affected_rules = [];
            if (!rec.implementation_steps) rec.implementation_steps = [];
          });
        }
      } catch (err) {
        console.warn('[Hitmap-360] Enterprise endpoint failed, falling back to basic hit counts:', err);
        // Fallback to basic hit counts
        const hitCounts = await apiClient.post<any[]>('/api/policy/rule-hit-counts', {
          deviceGroup: deviceGroupForApi,
          vsys: null,
          timeWindowHours
        });
        
        // Transform to HitmapAnalysis format
        hitmapData = transformLegacyData(hitCounts, deviceGroupForApi);
      }
      
      lastRefreshed = new Date();
    } catch (err: any) {
      console.error('Failed to load hit data:', err);
      error = err?.message || 'Failed to load hit counter data';
      hitmapData = null;
    } finally {
      loading = false;
    }
  }

  function transformLegacyData(hitCounts: any[], deviceGroup: string | null): HitmapAnalysis {
    const rules: RuleHitData[] = hitCounts.map((hc, idx) => ({
      rule_uuid: hc.rule_uuid || hc.uuid || `rule-${idx}`,
      rule_name: hc.rule_name || hc.name || 'Unknown',
      rule_position: idx + 1,
      rule_type: 'Unknown',
      total_hits: hc.count || hc.hit_count || 0,
      current_hits: hc.count || hc.hit_count || 0,
      hit_trend: (hc.count || hc.hit_count || 0) > 0 ? 'Stable' : 'Zero',
      trend_strength: 0.5,
      last_hit_time: hc.last_hit || null,
      days_without_hits: (hc.count || hc.hit_count || 0) === 0 ? 7 : null,
      hit_distribution: [],
      statistics: {
        mean: hc.count || 0,
        median: hc.count || 0,
        std_dev: 0,
        min: 0,
        max: hc.count || 0,
        percentile_95: hc.count || 0,
        coefficient_of_variation: 0,
        hit_rate_per_day: (hc.count || 0) / 7
      },
      anomalies: [],
      health_score: (hc.count || 0) > 0 ? 80 : 40,
      tags: (hc.count || 0) === 0 ? ['cold'] : []
    }));

    const totalHits = rules.reduce((sum, r) => sum + r.current_hits, 0);
    const activeRules = rules.filter(r => r.current_hits > 0);
    const coldRules = rules.filter(r => r.current_hits === 0);

    return {
      device_group: deviceGroup || 'Shared',
      analysis_id: crypto.randomUUID(),
      time_range_days: timeRange === '7d' ? 7 : timeRange === '30d' ? 30 : 90,
      rules,
      summary: {
        total_rules: rules.length,
        total_hits: totalHits,
        active_rules: activeRules.length,
        cold_rules_count: coldRules.length,
        hot_rules_count: Math.min(10, activeRules.length),
        average_hits_per_rule: rules.length > 0 ? totalHits / rules.length : 0,
        median_hits_per_rule: 0,
        rules_with_anomalies: 0,
        overall_trend: 'Stable',
        hit_concentration: 0.5,
        rule_efficiency_score: 70
      },
      cold_rules: coldRules.map(r => ({
        rule_uuid: r.rule_uuid,
        rule_name: r.rule_name,
        rule_position: r.rule_position,
        days_cold: 7,
        last_hit: null,
        potential_causes: ['Traffic may not match rule criteria'],
        recommendation: 'Review rule configuration'
      })),
      cooling_rules: [],
      shadow_rules: [],
      top_rules: [...rules]
        .sort((a, b) => b.current_hits - a.current_hits)
        .slice(0, 10)
        .filter(r => r.current_hits > 0)
        .map(r => ({
          rule_uuid: r.rule_uuid,
          rule_name: r.rule_name,
          rule_position: r.rule_position,
          hits: r.current_hits,
          percent_of_total: totalHits > 0 ? (r.current_hits / totalHits) * 100 : 0,
          trend: r.hit_trend,
          health_score: r.health_score
        })),
      anomalous_rules: [],
      optimization_recommendations: coldRules.length > 5 ? [{
        recommendation_id: crypto.randomUUID(),
        category: 'ColdRuleCleanup',
        priority: 'Medium',
        title: 'Review unused rules',
        description: `${coldRules.length} rules have had zero hits`,
        affected_rules: coldRules.map(r => r.rule_uuid),
        estimated_impact: 'Improved policy performance',
        implementation_steps: ['Export rules for backup', 'Review if rules are needed', 'Remove unused rules']
      }] : [],
      heatmap_data: {
        time_buckets: [],
        rule_positions: rules.map(r => r.rule_position),
        rule_names: rules.map(r => r.rule_name),
        hit_matrix: [],
        normalized_matrix: [],
        max_hits: Math.max(...rules.map(r => r.current_hits), 1),
        min_hits: Math.min(...rules.filter(r => r.current_hits > 0).map(r => r.current_hits), 0),
        total_hits: totalHits
      },
      hourly_distribution: [],
      daily_distribution: [],
      policy_health: {
        overall_score: 70,
        grade: 'Good',
        dimensions: {
          coverage_score: (activeRules.length / rules.length) * 100,
          efficiency_score: 70,
          cleanliness_score: ((rules.length - coldRules.length) / rules.length) * 100,
          stability_score: 80,
          security_score: 75
        },
        improvement_potential: 30,
        key_issues: coldRules.length > 5 ? [{
          issue_type: 'Cold Rules',
          severity: 'Medium',
          description: `${coldRules.length} rules have no hits`,
          impact: 'Policy complexity',
          remediation: 'Review and remove unused rules'
        }] : []
      },
      generated_at: new Date().toISOString(),
      analysis_duration_ms: 0
    };
  }

  async function loadRuleHistory(ruleUuid: string) {
    if (!selectedDeviceGroup || !$activeConnection) return;
    
    try {
      const params = new URLSearchParams({
        ...(selectedDeviceGroup !== 'Shared' && { deviceGroup: selectedDeviceGroup }),
        timeRange: timeRange
      });
      
      // Use direct REST API call for consistency
      const { apiClient } = await import('$lib/api/client');
      selectedRule = await apiClient.get<RuleHistory>(`/api/pa/hitmap-360/rule/${ruleUuid}?${params.toString()}`);
      showRuleModal = true;
    } catch (err) {
      // Fallback: create from local data
      const rule = hitmapData?.rules.find(r => r.rule_uuid === ruleUuid);
      if (rule) {
        selectedRule = {
          rule_uuid: rule.rule_uuid,
          rule_name: rule.rule_name,
          rule_position: rule.rule_position,
          history: rule.hit_distribution,
          total_hits: rule.total_hits,
          average_daily_hits: rule.statistics.hit_rate_per_day,
          peak_hits: rule.statistics.max,
          peak_time: null,
          statistics: rule.statistics,
          trend_analysis: {
            trend: rule.hit_trend,
            trend_strength: rule.trend_strength,
            trend_direction: rule.hit_trend === 'Increasing' ? 1 : rule.hit_trend === 'Decreasing' ? -1 : 0
          },
          anomalies: rule.anomalies,
          comparisons: {
            rank_by_hits: 0,
            percentile: 50,
            vs_average: 0,
            vs_median: 0
          }
        };
        showRuleModal = true;
      }
    }
  }

  // ============================================================================
  // Export Functions
  // ============================================================================
  
  function exportAnalysis(format: 'json' | 'csv') {
    if (!hitmapData) return;
    
    let content: string;
    let filename: string;
    let mimeType: string;
    
    if (format === 'json') {
      content = JSON.stringify(hitmapData, null, 2);
      filename = `hitmap-360-${selectedDeviceGroup}-${new Date().toISOString().split('T')[0]}.json`;
      mimeType = 'application/json';
    } else {
      // CSV export
      const headers = ['Position', 'Rule Name', 'Hits', 'Trend', 'Health Score', 'Days Without Hits'];
      const rules = hitmapData.rules || [];
      const rows = rules.map(r => [
        r.rule_position,
        `"${r.rule_name}"`,
        r.current_hits,
        r.hit_trend,
        (r.health_score ?? 0).toFixed(1),
        r.days_without_hits ?? ''
      ]);
      content = [headers.join(','), ...rows.map(r => r.join(','))].join('\n');
      filename = `hitmap-360-${selectedDeviceGroup}-${new Date().toISOString().split('T')[0]}.csv`;
      mimeType = 'text/csv';
    }
    
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  }

  // ============================================================================
  // Computed Values
  // ============================================================================
  
  $: filteredRules = hitmapData?.rules?.filter((rule) => {
    // Search filter
    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      if (!rule.rule_name.toLowerCase().includes(query) && 
          !rule.rule_uuid.toLowerCase().includes(query)) {
        return false;
      }
    }
    
    // Trend filter
    if (selectedTrends.length > 0 && !selectedTrends.includes(rule.hit_trend)) {
      return false;
    }
    
    // Tag filter
    if (selectedTags.length > 0 && !rule.tags.some(t => selectedTags.includes(t))) {
      return false;
    }
    
    return true;
  }).sort((a, b) => {
    const aVal = a[sortField];
    const bVal = b[sortField];
    const modifier = sortDirection === 'asc' ? 1 : -1;
    if (typeof aVal === 'number' && typeof bVal === 'number') {
      return (aVal - bVal) * modifier;
    }
    return String(aVal).localeCompare(String(bVal)) * modifier;
  }) || [];

  $: allTrends = [...new Set(hitmapData?.rules?.map(r => r.hit_trend) || [])];
  $: allTags = [...new Set(hitmapData?.rules?.flatMap(r => r.tags) || [])];

  // ============================================================================
  // Utility Functions
  // ============================================================================
  
  function formatNumber(num: number): string {
    if (num >= 1000000) return `${(num / 1000000).toFixed(1)}M`;
    if (num >= 1000) return `${(num / 1000).toFixed(1)}K`;
    return num.toLocaleString();
  }

  function formatDate(dateStr: string): string {
    try {
      return new Date(dateStr).toLocaleDateString('en-US', { 
        month: 'short', 
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit'
      });
    } catch {
      return dateStr;
    }
  }

  function formatDateShort(dateStr: string): string {
    try {
      return new Date(dateStr).toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
    } catch {
      return dateStr;
    }
  }

  function getHealthGradeColor(grade: string): string {
    switch (grade) {
      case 'Excellent': return 'text-emerald-400';
      case 'Good': return 'text-green-400';
      case 'Fair': return 'text-yellow-400';
      case 'Poor': return 'text-orange-400';
      case 'Critical': return 'text-red-400';
      default: return 'text-ghost-muted';
    }
  }

  function getHealthGradeBg(grade: string): string {
    switch (grade) {
      case 'Excellent': return 'bg-emerald-500/20';
      case 'Good': return 'bg-green-500/20';
      case 'Fair': return 'bg-yellow-500/20';
      case 'Poor': return 'bg-orange-500/20';
      case 'Critical': return 'bg-red-500/20';
      default: return 'bg-ghost-surface';
    }
  }

  function getTrendIcon(trend: string) {
    switch (trend) {
      case 'Increasing':
      case 'Emerging':
        return { icon: ArrowUpRight, color: 'text-green-400' };
      case 'Decreasing':
      case 'Declining':
      case 'Cooling':
        return { icon: ArrowDownRight, color: 'text-red-400' };
      case 'Spiking':
        return { icon: Zap, color: 'text-yellow-400' };
      case 'Volatile':
        return { icon: Activity, color: 'text-orange-400' };
      case 'Zero':
        return { icon: Minus, color: 'text-gray-500' };
      default:
        return { icon: Minus, color: 'text-blue-400' };
    }
  }

  function getTrendBadgeClass(trend: string): string {
    switch (trend) {
      case 'Increasing':
      case 'Emerging':
        return 'bg-green-500/20 text-green-400 border-green-500/30';
      case 'Decreasing':
      case 'Declining':
      case 'Cooling':
        return 'bg-red-500/20 text-red-400 border-red-500/30';
      case 'Spiking':
        return 'bg-yellow-500/20 text-yellow-400 border-yellow-500/30';
      case 'Volatile':
        return 'bg-orange-500/20 text-orange-400 border-orange-500/30';
      case 'Zero':
        return 'bg-gray-500/20 text-gray-400 border-gray-500/30';
      default:
        return 'bg-blue-500/20 text-blue-400 border-blue-500/30';
    }
  }

  function getPriorityBadgeClass(priority: string): string {
    switch (priority) {
      case 'Critical': return 'bg-red-500/20 text-red-400 border-red-500/30';
      case 'High': return 'bg-orange-500/20 text-orange-400 border-orange-500/30';
      case 'Medium': return 'bg-yellow-500/20 text-yellow-400 border-yellow-500/30';
      case 'Low': return 'bg-blue-500/20 text-blue-400 border-blue-500/30';
      default: return 'bg-ghost-surface text-ghost-muted';
    }
  }

  function getSeverityIcon(severity: string) {
    switch (severity) {
      case 'Critical': return { icon: XCircle, color: 'text-red-400' };
      case 'High': return { icon: AlertCircle, color: 'text-orange-400' };
      case 'Medium': return { icon: AlertTriangle, color: 'text-yellow-400' };
      case 'Low': return { icon: Info, color: 'text-blue-400' };
      default: return { icon: HelpCircle, color: 'text-ghost-muted' };
    }
  }

  function getHeatmapColor(value: number, maxValue: number): string {
    if (maxValue === 0 || value === 0) return 'bg-slate-800/50';
    const ratio = value / maxValue;
    if (ratio >= 0.8) return 'bg-red-500';
    if (ratio >= 0.6) return 'bg-orange-500';
    if (ratio >= 0.4) return 'bg-yellow-500';
    if (ratio >= 0.2) return 'bg-blue-500';
    if (ratio >= 0.05) return 'bg-blue-400/60';
    return 'bg-blue-400/30';
  }

  function toggleSort(field: keyof RuleHitData) {
    if (sortField === field) {
      sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
    } else {
      sortField = field;
      sortDirection = 'desc';
    }
  }

  function toggleRecommendation(id: string) {
    if (expandedRecommendations.has(id)) {
      expandedRecommendations.delete(id);
    } else {
      expandedRecommendations.add(id);
    }
    expandedRecommendations = expandedRecommendations;
  }

  function copyToClipboard(text: string) {
    navigator.clipboard.writeText(text);
  }
</script>

<svelte:head>
  <title>Hitmap 360 - PA \ CNTRL</title>
</svelte:head>

<div class="min-h-screen">
  <!-- Header -->
  <header class="sticky top-0 z-40 bg-ghost-bg/95 backdrop-blur-sm border-b border-ghost-border">
    <div class="px-6 py-4">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-4">
          <div class="p-2 bg-gradient-to-br from-cyan-500/20 to-blue-500/20 rounded-lg">
            <BarChart3 class="w-6 h-6 text-neon-cyan" />
          </div>
          <div>
            <h1 class="text-2xl font-bold text-ghost-text">Hitmap 360</h1>
            <p class="text-sm text-ghost-muted">Enterprise Policy Hit Counter Analysis</p>
          </div>
        </div>
        
        <div class="flex items-center gap-3">
          <!-- Device Group Selector -->
          <div class="relative">
            <select 
              bind:value={selectedDeviceGroup}
              on:change={loadHitData}
              class="appearance-none bg-ghost-card border border-ghost-border rounded-lg pl-4 pr-10 py-2.5 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan focus:ring-1 focus:ring-neon-cyan/50 min-w-[200px]"
            >
              <option value={null}>Select Device Group</option>
              <option value="Shared">Shared</option>
              {#each deviceGroups as dg}
                <option value={dg}>{dg}</option>
              {/each}
            </select>
            <ChevronDown class="absolute right-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted pointer-events-none" />
          </div>
          
          <!-- Time Range Selector -->
          <div class="relative">
            <select 
              bind:value={timeRange}
              on:change={loadHitData}
              class="appearance-none bg-ghost-card border border-ghost-border rounded-lg pl-4 pr-10 py-2.5 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan focus:ring-1 focus:ring-neon-cyan/50"
            >
              <option value="7d">Last 7 days</option>
              <option value="30d">Last 30 days</option>
              <option value="90d">Last 90 days</option>
            </select>
            <Calendar class="absolute right-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted pointer-events-none" />
          </div>

          <!-- Auto Refresh Toggle -->
          <button
            on:click={() => autoRefresh = !autoRefresh}
            class="p-2.5 rounded-lg border transition-all {autoRefresh 
              ? 'bg-neon-cyan/20 border-neon-cyan text-neon-cyan' 
              : 'bg-ghost-card border-ghost-border text-ghost-muted hover:text-ghost-text hover:border-ghost-muted'}"
            title={autoRefresh ? 'Auto-refresh enabled' : 'Enable auto-refresh'}
          >
            <Clock class="w-4 h-4 {autoRefresh ? 'animate-pulse' : ''}" />
          </button>
          
          <!-- Refresh Button -->
          <button 
            on:click={loadHitData}
            disabled={loading || !selectedDeviceGroup}
            class="flex items-center gap-2 px-4 py-2.5 rounded-lg bg-gradient-to-r from-cyan-500 to-blue-500 text-white font-medium text-sm hover:from-cyan-400 hover:to-blue-400 disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-lg shadow-cyan-500/25"
          >
            <RefreshCw class="w-4 h-4 {loading ? 'animate-spin' : ''}" />
            <span>{loading ? 'Analyzing...' : 'Refresh'}</span>
          </button>

          <!-- Export Menu -->
          {#if hitmapData}
            <div class="relative group">
              <button class="p-2.5 rounded-lg bg-ghost-card border border-ghost-border text-ghost-muted hover:text-ghost-text hover:border-ghost-muted transition-all">
                <Download class="w-4 h-4" />
              </button>
              <div class="absolute right-0 mt-2 w-40 bg-ghost-card border border-ghost-border rounded-lg shadow-xl opacity-0 invisible group-hover:opacity-100 group-hover:visible transition-all">
                <button 
                  on:click={() => exportAnalysis('json')}
                  class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface rounded-t-lg flex items-center gap-2"
                >
                  <FileText class="w-4 h-4" />
                  Export JSON
                </button>
                <button 
                  on:click={() => exportAnalysis('csv')}
                  class="w-full px-4 py-2 text-left text-sm text-ghost-text hover:bg-ghost-surface rounded-b-lg flex items-center gap-2"
                >
                  <FileText class="w-4 h-4" />
                  Export CSV
                </button>
              </div>
            </div>
          {/if}
        </div>
      </div>

      <!-- Last Refreshed -->
      {#if lastRefreshed}
        <div class="mt-2 text-xs text-ghost-muted">
          Last updated: {lastRefreshed.toLocaleTimeString()}
          {#if hitmapData?.analysis_duration_ms}
            <span class="ml-2">• Analysis took {hitmapData.analysis_duration_ms}ms</span>
          {/if}
        </div>
      {/if}
    </div>
  </header>

  <main class="p-6 space-y-6">
    {#if !$activeConnection}
      {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
      <div class="glass-card p-12 text-center" transition:fade>
        <div class="mx-auto w-20 h-20 bg-gradient-to-br from-cyan-500/20 to-blue-500/20 rounded-2xl flex items-center justify-center mb-6">
          <Shield class="w-10 h-10 text-ghost-muted" />
        </div>
        <h2 class="text-2xl font-semibold mb-4 text-ghost-text">{errorMsg.title}</h2>
        <p class="text-ghost-muted max-w-lg mx-auto">{errorMsg.message}</p>
      </div>
    {:else if !selectedDeviceGroup}
      <div class="glass-card p-12 text-center" transition:fade>
        <div class="mx-auto w-20 h-20 bg-gradient-to-br from-cyan-500/20 to-blue-500/20 rounded-2xl flex items-center justify-center mb-6">
          <Layers class="w-10 h-10 text-ghost-muted" />
        </div>
        <h2 class="text-2xl font-semibold mb-4 text-ghost-text">Select a Device Group</h2>
        <p class="text-ghost-muted max-w-lg mx-auto">
          Choose a device group from the dropdown above to begin hit counter analysis.
        </p>
      </div>
    {:else if loading}
      <div class="glass-card p-12" transition:fade>
        <div class="flex flex-col items-center justify-center">
          <div class="relative">
            <div class="w-16 h-16 border-4 border-ghost-border rounded-full animate-pulse"></div>
            <div class="absolute inset-0 w-16 h-16 border-4 border-neon-cyan border-t-transparent rounded-full animate-spin"></div>
          </div>
          <p class="mt-6 text-ghost-muted text-lg">Analyzing hit patterns...</p>
          <p class="mt-2 text-ghost-muted/60 text-sm">This may take a moment for large rule sets</p>
        </div>
      </div>
    {:else if error}
      <div class="glass-card p-12 text-center border-red-500/30" transition:fade>
        <div class="mx-auto w-20 h-20 bg-red-500/20 rounded-2xl flex items-center justify-center mb-6">
          <AlertTriangle class="w-10 h-10 text-red-400" />
        </div>
        <h2 class="text-2xl font-semibold mb-4 text-red-400">Analysis Failed</h2>
        <p class="text-ghost-muted max-w-lg mx-auto mb-6">{error}</p>
        <button 
          on:click={loadHitData}
          class="px-6 py-2 rounded-lg bg-red-500/20 text-red-400 hover:bg-red-500/30 transition-colors"
        >
          Retry Analysis
        </button>
      </div>
    {:else if hitmapData}
      <!-- Navigation Tabs -->
      <div class="flex items-center gap-1 bg-ghost-card rounded-xl p-1 w-fit">
        {#each [
          { id: 'overview', label: 'Overview', icon: Activity },
          { id: 'heatmap', label: 'Heatmap', icon: BarChart3 },
          { id: 'rules', label: 'Rules', icon: Layers },
          { id: 'recommendations', label: 'Recommendations', icon: Target },
          { id: 'health', label: 'Health', icon: Shield }
        ] as tab}
          <button
            on:click={() => setActiveTab(tab.id)}
            class="flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-all {
              activeTab === tab.id 
                ? 'bg-ghost-surface text-ghost-text shadow-sm' 
                : 'text-ghost-muted hover:text-ghost-text'
            }"
          >
            <svelte:component this={tab.icon} class="w-4 h-4" />
            {tab.label}
          </button>
        {/each}
      </div>

      <!-- Tab Content -->
      {#if activeTab === 'overview'}
        <!-- Summary Cards -->
        <div class="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4" transition:fade>
          <div class="glass-card p-5">
            <div class="flex items-center justify-between mb-3">
              <p class="text-sm font-medium text-ghost-muted">Total Rules</p>
              <Layers class="w-5 h-5 text-neon-cyan" />
            </div>
            <p class="text-3xl font-bold text-ghost-text">{formatNumber(hitmapData?.summary?.total_rules ?? 0)}</p>
          </div>

          <div class="glass-card p-5">
            <div class="flex items-center justify-between mb-3">
              <p class="text-sm font-medium text-ghost-muted">Total Hits</p>
              <Zap class="w-5 h-5 text-yellow-400" />
            </div>
            <p class="text-3xl font-bold text-ghost-text">{formatNumber(hitmapData?.summary?.total_hits ?? 0)}</p>
          </div>

          <div class="glass-card p-5">
            <div class="flex items-center justify-between mb-3">
              <p class="text-sm font-medium text-ghost-muted">Active Rules</p>
              <Activity class="w-5 h-5 text-green-400" />
            </div>
            <p class="text-3xl font-bold text-green-400">{formatNumber(hitmapData?.summary?.active_rules ?? 0)}</p>
          </div>

          <div class="glass-card p-5">
            <div class="flex items-center justify-between mb-3">
              <p class="text-sm font-medium text-ghost-muted">Cold Rules</p>
              <TrendingDown class="w-5 h-5 text-yellow-500" />
            </div>
            <p class="text-3xl font-bold text-yellow-400">{formatNumber(hitmapData?.summary?.cold_rules_count ?? 0)}</p>
          </div>

          <div class="glass-card p-5">
            <div class="flex items-center justify-between mb-3">
              <p class="text-sm font-medium text-ghost-muted">Anomalies</p>
              <AlertTriangle class="w-5 h-5 text-orange-400" />
            </div>
            <p class="text-3xl font-bold text-orange-400">{formatNumber(hitmapData?.summary?.rules_with_anomalies ?? 0)}</p>
          </div>

          <div class="glass-card p-5">
            <div class="flex items-center justify-between mb-3">
              <p class="text-sm font-medium text-ghost-muted">Efficiency</p>
              <Target class="w-5 h-5 text-purple-400" />
            </div>
            <p class="text-3xl font-bold text-purple-400">{(hitmapData?.summary?.rule_efficiency_score ?? 0).toFixed(0)}%</p>
          </div>
        </div>

        <!-- Policy Health Summary -->
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
          <div class="lg:col-span-2 glass-card p-6">
            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
              <Shield class="w-5 h-5 text-neon-cyan" />
              Policy Health Score
            </h3>
            
            <div class="flex items-center gap-8 mb-6">
              <div class="relative w-32 h-32">
                <svg class="w-32 h-32 -rotate-90">
                  <circle cx="64" cy="64" r="56" fill="none" stroke="currentColor" class="text-ghost-surface" stroke-width="12" />
                  <circle 
                    cx="64" cy="64" r="56" fill="none" 
                    stroke="currentColor" 
                    class="{getHealthGradeColor(hitmapData.policy_health?.grade ?? 'Good')}" 
                    stroke-width="12"
                    stroke-dasharray="{((hitmapData.policy_health?.overall_score ?? 0) / 100) * 352} 352"
                    stroke-linecap="round"
                  />
                </svg>
                <div class="absolute inset-0 flex flex-col items-center justify-center">
                  <span class="text-3xl font-bold text-ghost-text">{(hitmapData.policy_health?.overall_score ?? 0).toFixed(0)}</span>
                  <span class="text-xs text-ghost-muted">out of 100</span>
                </div>
              </div>
              
              <div class="flex-1">
                <div class="flex items-center gap-3 mb-4">
                  <span class="px-3 py-1 rounded-full text-sm font-semibold {getHealthGradeBg(hitmapData.policy_health?.grade ?? 'Good')} {getHealthGradeColor(hitmapData.policy_health?.grade ?? 'Good')}">
                    {hitmapData.policy_health?.grade ?? 'Good'}
                  </span>
                  <span class="text-sm text-ghost-muted">
                    {(hitmapData.policy_health?.improvement_potential ?? 0).toFixed(0)}% improvement potential
                  </span>
                </div>
                
                <div class="space-y-3">
                  {#each Object.entries(hitmapData.policy_health?.dimensions ?? {}) as [key, value]}
                    <div>
                      <div class="flex justify-between text-sm mb-1">
                        <span class="text-ghost-muted capitalize">{key.replace(/_/g, ' ')}</span>
                        <span class="text-ghost-text font-medium">{value.toFixed(0)}%</span>
                      </div>
                      <div class="h-2 bg-ghost-surface rounded-full overflow-hidden">
                        <div 
                          class="h-full rounded-full transition-all duration-500 {
                            value >= 80 ? 'bg-green-500' : 
                            value >= 60 ? 'bg-yellow-500' : 
                            value >= 40 ? 'bg-orange-500' : 'bg-red-500'
                          }"
                          style="width: {value}%"
                        ></div>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>
            </div>

            <!-- Key Issues -->
            {#if hitmapData.policy_health?.key_issues && hitmapData.policy_health.key_issues.length > 0}
              <div class="mt-6 pt-6 border-t border-ghost-border">
                <h4 class="text-sm font-semibold text-ghost-muted mb-3">Key Issues</h4>
                <div class="space-y-2">
                  {#each hitmapData.policy_health.key_issues as issue}
                    {@const severityInfo = getSeverityIcon(issue.severity)}
                    <div class="flex items-start gap-3 p-3 bg-ghost-surface rounded-lg">
                      <svelte:component this={severityInfo.icon} class="w-5 h-5 {severityInfo.color} flex-shrink-0 mt-0.5" />
                      <div class="flex-1 min-w-0">
                        <p class="text-sm font-medium text-ghost-text">{issue.issue_type}</p>
                        <p class="text-xs text-ghost-muted mt-0.5">{issue.description}</p>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}
          </div>

          <!-- Top Rules -->
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
              <TrendingUp class="w-5 h-5 text-green-400" />
              Top Rules
            </h3>
            <div class="space-y-3">
              {#each hitmapData.top_rules.slice(0, 8) as rule, idx}
                <button 
                  on:click={() => loadRuleHistory(rule.rule_uuid)}
                  class="w-full flex items-center gap-3 p-3 bg-ghost-surface rounded-lg hover:bg-ghost-border/50 transition-colors text-left group"
                >
                  <span class="w-6 h-6 flex items-center justify-center rounded-full bg-ghost-card text-xs font-bold text-ghost-muted">
                    {idx + 1}
                  </span>
                  <div class="flex-1 min-w-0">
                    <p class="text-sm font-medium text-ghost-text truncate group-hover:text-neon-cyan transition-colors">
                      {rule.rule_name}
                    </p>
                    <p class="text-xs text-ghost-muted">
                      Position {rule.rule_position} • {rule.percent_of_total.toFixed(1)}% of traffic
                    </p>
                  </div>
                  <span class="text-sm font-semibold text-green-400">
                    {formatNumber(rule.hits)}
                  </span>
                </button>
              {/each}
            </div>
          </div>
        </div>

        <!-- Cold & Shadow Rules -->
        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
          <!-- Cold Rules -->
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
              <TrendingDown class="w-5 h-5 text-yellow-400" />
              Cold Rules
              <span class="ml-auto text-sm font-normal text-ghost-muted">
                {(hitmapData.cold_rules?.length ?? 0)} rules
              </span>
            </h3>
            {#if !hitmapData.cold_rules || hitmapData.cold_rules.length === 0}
              <div class="text-center py-8 text-ghost-muted">
                <CheckCircle class="w-12 h-12 mx-auto mb-3 text-green-400/50" />
                <p>No cold rules found - all rules are receiving traffic!</p>
              </div>
            {:else}
              <div class="space-y-2 max-h-80 overflow-y-auto">
                {#each hitmapData.cold_rules.slice(0, 15) as rule}
                  <button 
                    on:click={() => loadRuleHistory(rule.rule_uuid)}
                    class="w-full p-3 bg-ghost-surface rounded-lg hover:bg-ghost-border/50 transition-colors text-left group"
                  >
                    <div class="flex items-center justify-between">
                      <span class="text-sm font-medium text-ghost-text truncate group-hover:text-neon-cyan transition-colors">
                        {rule.rule_name}
                      </span>
                      <span class="text-xs text-yellow-400 font-medium ml-2 flex-shrink-0">
                        {rule.days_cold}d cold
                      </span>
                    </div>
                    <p class="text-xs text-ghost-muted mt-1">Position {rule.rule_position}</p>
                  </button>
                {/each}
              </div>
            {/if}
          </div>

          <!-- Shadow Rules -->
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
              <Eye class="w-5 h-5 text-purple-400" />
              Shadowed Rules
              <span class="ml-auto text-sm font-normal text-ghost-muted">
                {(hitmapData.shadow_rules?.length ?? 0)} detected
              </span>
            </h3>
            {#if !hitmapData.shadow_rules || hitmapData.shadow_rules.length === 0}
              <div class="text-center py-8 text-ghost-muted">
                <CheckCircle class="w-12 h-12 mx-auto mb-3 text-green-400/50" />
                <p>No shadowed rules detected</p>
              </div>
            {:else}
              <div class="space-y-3 max-h-80 overflow-y-auto">
                {#each hitmapData.shadow_rules as shadow}
                  <div class="p-3 bg-ghost-surface rounded-lg">
                    <div class="flex items-center gap-2 text-sm">
                      <span class="text-ghost-text font-medium truncate">{shadow.shadowed_rule_name}</span>
                      <span class="text-ghost-muted">→</span>
                      <span class="text-purple-400 truncate">{shadow.shadowing_rule_name}</span>
                    </div>
                    <div class="flex items-center gap-2 mt-2">
                      <span class="text-xs px-2 py-0.5 rounded-full bg-purple-500/20 text-purple-400">
                        {(shadow.shadow_confidence * 100).toFixed(0)}% confidence
                      </span>
                      <span class="text-xs text-ghost-muted">
                        Position {shadow.shadowed_rule_position} shadowed by {shadow.shadowing_rule_position}
                      </span>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>

      {:else if activeTab === 'heatmap'}
        <!-- Heatmap View -->
        <div class="glass-card p-6" transition:fade>
          <div class="flex items-center justify-between mb-6">
            <h3 class="text-lg font-semibold flex items-center gap-2">
              <BarChart3 class="w-5 h-5 text-neon-cyan" />
              Hit Counter Heatmap
            </h3>
            <div class="flex items-center gap-4">
              <!-- Legend Toggle -->
              <button 
                on:click={() => showHeatmapLegend = !showHeatmapLegend}
                class="text-sm text-ghost-muted hover:text-ghost-text flex items-center gap-1"
              >
                {#if showHeatmapLegend}
                  <EyeOff class="w-4 h-4" />
                {:else}
                  <Eye class="w-4 h-4" />
                {/if}
                Legend
              </button>
              
              <!-- Zoom Controls -->
              <div class="flex items-center gap-2">
                <button 
                  on:click={() => heatmapZoom = Math.max(0.5, heatmapZoom - 0.25)}
                  class="p-1.5 rounded bg-ghost-surface hover:bg-ghost-border text-ghost-muted hover:text-ghost-text transition-colors"
                >
                  <Minimize2 class="w-4 h-4" />
                </button>
                <span class="text-xs text-ghost-muted w-12 text-center">{(heatmapZoom * 100).toFixed(0)}%</span>
                <button 
                  on:click={() => heatmapZoom = Math.min(2, heatmapZoom + 0.25)}
                  class="p-1.5 rounded bg-ghost-surface hover:bg-ghost-border text-ghost-muted hover:text-ghost-text transition-colors"
                >
                  <Maximize2 class="w-4 h-4" />
                </button>
              </div>
            </div>
          </div>

          <!-- Legend -->
          {#if showHeatmapLegend}
            <div class="flex items-center justify-center gap-6 mb-6 text-xs" transition:slide>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded bg-slate-800/50"></div>
                <span class="text-ghost-muted">No hits</span>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded bg-blue-400/30"></div>
                <span class="text-ghost-muted">Low</span>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded bg-blue-500"></div>
                <span class="text-ghost-muted">Medium</span>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded bg-yellow-500"></div>
                <span class="text-ghost-muted">High</span>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded bg-orange-500"></div>
                <span class="text-ghost-muted">Very High</span>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded bg-red-500"></div>
                <span class="text-ghost-muted">Peak</span>
              </div>
            </div>
          {/if}

          <!-- Heatmap Grid -->
          <div class="overflow-x-auto">
            <div 
              class="inline-block min-w-full"
              style="transform: scale({heatmapZoom}); transform-origin: top left;"
            >
              {#if hitmapData.heatmap_data?.hit_matrix && hitmapData.heatmap_data.hit_matrix.length > 0}
                <div class="flex">
                  <div class="w-40 flex-shrink-0"></div>
                  <div class="flex-1 flex">
                    {#each (hitmapData.heatmap_data?.time_buckets || []) as bucket}
                      <div class="flex-1 text-xs text-ghost-muted text-center px-1 truncate">
                        {formatDateShort(bucket)}
                      </div>
                    {/each}
                  </div>
                </div>
                
                <div class="mt-2 space-y-1">
                  {#each (hitmapData.heatmap_data?.rule_positions || []) as rulePos, ruleIdx}
                    <div class="flex items-center">
                      <div class="w-40 flex-shrink-0 text-xs text-ghost-text px-2 truncate" title={hitmapData.heatmap_data?.rule_names?.[ruleIdx] || ''}>
                        {rulePos}. {hitmapData.heatmap_data?.rule_names?.[ruleIdx] || ''}
                      </div>
                      <div class="flex-1 flex gap-0.5">
                        {#each (hitmapData.heatmap_data?.hit_matrix || []) as timeRow, timeIdx}
                          {@const hits = timeRow?.[ruleIdx] || 0}
                          <button
                            class="flex-1 h-7 rounded cursor-pointer hover:ring-2 hover:ring-neon-cyan transition-all {getHeatmapColor(hits, hitmapData.heatmap_data?.max_hits || 0)}"
                            title="{hitmapData.heatmap_data?.rule_names?.[ruleIdx] || ''}: {formatNumber(hits)} hits on {formatDateShort(hitmapData.heatmap_data?.time_buckets?.[timeIdx] || '')}"
                            on:click={() => {
                              const rule = hitmapData?.rules?.find(r => r.rule_position === rulePos);
                              if (rule) loadRuleHistory(rule.rule_uuid);
                            }}
                          ></button>
                        {/each}
                      </div>
                    </div>
                  {/each}
                </div>
              {:else}
                <div class="text-center py-12 text-ghost-muted">
                  <BarChart3 class="w-12 h-12 mx-auto mb-3 opacity-50" />
                  <p>No heatmap data available</p>
                </div>
              {/if}
            </div>
          </div>
        </div>

      {:else if activeTab === 'rules'}
        <!-- Rules Table -->
        <div class="glass-card p-6" transition:fade>
          <!-- Toolbar -->
          <div class="flex items-center justify-between mb-6">
            <div class="flex items-center gap-4">
              <div class="relative">
                <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted" />
                <input
                  type="text"
                  bind:value={searchQuery}
                  placeholder="Search rules..."
                  class="bg-ghost-surface border border-ghost-border rounded-lg pl-10 pr-4 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan w-64"
                />
              </div>
              
              <button
                on:click={() => showFilters = !showFilters}
                class="flex items-center gap-2 px-3 py-2 rounded-lg border transition-colors {
                  showFilters || selectedTrends.length > 0 || selectedTags.length > 0
                    ? 'bg-neon-cyan/20 border-neon-cyan text-neon-cyan'
                    : 'bg-ghost-surface border-ghost-border text-ghost-muted hover:text-ghost-text'
                }"
              >
                <Filter class="w-4 h-4" />
                Filters
                {#if selectedTrends.length > 0 || selectedTags.length > 0}
                  <span class="text-xs bg-neon-cyan text-ghost-bg px-1.5 py-0.5 rounded-full">
                    {selectedTrends.length + selectedTags.length}
                  </span>
                {/if}
              </button>
            </div>

            <div class="text-sm text-ghost-muted">
              Showing {filteredRules.length} of {hitmapData.rules?.length ?? 0} rules
            </div>
          </div>

          <!-- Filters Panel -->
          {#if showFilters}
            <div class="mb-6 p-4 bg-ghost-surface rounded-lg" transition:slide>
              <div class="grid grid-cols-2 gap-6">
                <div>
                  <h4 class="text-sm font-medium text-ghost-text mb-2">Trend</h4>
                  <div class="flex flex-wrap gap-2">
                    {#each allTrends as trend}
                      <button
                        on:click={() => {
                          if (selectedTrends.includes(trend)) {
                            selectedTrends = selectedTrends.filter(t => t !== trend);
                          } else {
                            selectedTrends = [...selectedTrends, trend];
                          }
                        }}
                        class="px-2 py-1 text-xs rounded-full border transition-colors {
                          selectedTrends.includes(trend)
                            ? getTrendBadgeClass(trend)
                            : 'border-ghost-border text-ghost-muted hover:border-ghost-muted'
                        }"
                      >
                        {trend}
                      </button>
                    {/each}
                  </div>
                </div>
                
                <div>
                  <h4 class="text-sm font-medium text-ghost-text mb-2">Tags</h4>
                  <div class="flex flex-wrap gap-2">
                    {#each allTags as tag}
                      <button
                        on:click={() => {
                          if (selectedTags.includes(tag)) {
                            selectedTags = selectedTags.filter(t => t !== tag);
                          } else {
                            selectedTags = [...selectedTags, tag];
                          }
                        }}
                        class="px-2 py-1 text-xs rounded-full border transition-colors {
                          selectedTags.includes(tag)
                            ? 'bg-neon-cyan/20 border-neon-cyan text-neon-cyan'
                            : 'border-ghost-border text-ghost-muted hover:border-ghost-muted'
                        }"
                      >
                        {tag}
                      </button>
                    {/each}
                  </div>
                </div>
              </div>
              
              {#if selectedTrends.length > 0 || selectedTags.length > 0}
                <button
                  on:click={() => { selectedTrends = []; selectedTags = []; }}
                  class="mt-4 text-xs text-ghost-muted hover:text-ghost-text"
                >
                  Clear all filters
                </button>
              {/if}
            </div>
          {/if}

          <!-- Table -->
          <div class="overflow-x-auto">
            <table class="w-full">
              <thead>
                <tr class="border-b border-ghost-border">
                  <th class="text-left p-3">
                    <button 
                      on:click={() => toggleSort('rule_position')}
                      class="flex items-center gap-1 text-ghost-text font-semibold text-sm hover:text-neon-cyan"
                    >
                      Position
                      {#if sortField === 'rule_position'}
                        <ChevronDown class="w-4 h-4 {sortDirection === 'asc' ? 'rotate-180' : ''}" />
                      {/if}
                    </button>
                  </th>
                  <th class="text-left p-3 text-ghost-text font-semibold text-sm">Rule Name</th>
                  <th class="text-right p-3">
                    <button 
                      on:click={() => toggleSort('current_hits')}
                      class="flex items-center gap-1 text-ghost-text font-semibold text-sm hover:text-neon-cyan ml-auto"
                    >
                      Hits
                      {#if sortField === 'current_hits'}
                        <ChevronDown class="w-4 h-4 {sortDirection === 'asc' ? 'rotate-180' : ''}" />
                      {/if}
                    </button>
                  </th>
                  <th class="text-left p-3 text-ghost-text font-semibold text-sm">Trend</th>
                  <th class="text-right p-3">
                    <button 
                      on:click={() => toggleSort('health_score')}
                      class="flex items-center gap-1 text-ghost-text font-semibold text-sm hover:text-neon-cyan ml-auto"
                    >
                      Health
                      {#if sortField === 'health_score'}
                        <ChevronDown class="w-4 h-4 {sortDirection === 'asc' ? 'rotate-180' : ''}" />
                      {/if}
                    </button>
                  </th>
                  <th class="text-left p-3 text-ghost-text font-semibold text-sm">Tags</th>
                  <th class="p-3"></th>
                </tr>
              </thead>
              <tbody>
                {#each filteredRules as rule, index (`${rule.rule_uuid || 'unknown'}-${rule.rule_position || index}-${rule.rule_name || index}`)}
                  {@const trendInfo = getTrendIcon(rule.hit_trend)}
                  <tr 
                    class="border-b border-ghost-border/50 hover:bg-ghost-surface/50 transition-colors group"
                  >
                    <td class="p-3 font-mono text-sm text-ghost-muted">{rule.rule_position}</td>
                    <td class="p-3">
                      <button
                        on:click={() => loadRuleHistory(rule.rule_uuid)}
                        class="text-ghost-text hover:text-neon-cyan transition-colors text-left font-medium"
                      >
                        {rule.rule_name}
                      </button>
                    </td>
                    <td class="p-3 text-right">
                      <span class="font-semibold {rule.current_hits > 0 ? 'text-ghost-text' : 'text-ghost-muted'}">
                        {formatNumber(rule.current_hits)}
                      </span>
                    </td>
                    <td class="p-3">
                      <span class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs border {getTrendBadgeClass(rule.hit_trend)}">
                        <svelte:component this={trendInfo.icon} class="w-3 h-3" />
                        {rule.hit_trend}
                      </span>
                    </td>
                    <td class="p-3 text-right">
                      <span class="font-medium {
                        rule.health_score >= 80 ? 'text-green-400' :
                        rule.health_score >= 60 ? 'text-yellow-400' :
                        rule.health_score >= 40 ? 'text-orange-400' : 'text-red-400'
                      }">
                        {rule.health_score.toFixed(0)}
                      </span>
                    </td>
                    <td class="p-3">
                      <div class="flex flex-wrap gap-1">
                        {#each rule.tags as tag}
                          <span class="px-1.5 py-0.5 text-xs rounded bg-ghost-surface text-ghost-muted">
                            {tag}
                          </span>
                        {/each}
                      </div>
                    </td>
                    <td class="p-3">
                      <button
                        on:click={() => loadRuleHistory(rule.rule_uuid)}
                        class="p-1.5 rounded opacity-0 group-hover:opacity-100 hover:bg-ghost-border text-ghost-muted hover:text-ghost-text transition-all"
                      >
                        <ExternalLink class="w-4 h-4" />
                      </button>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        </div>

      {:else if activeTab === 'recommendations'}
        <!-- Recommendations -->
        <div class="space-y-4" transition:fade>
          {#if !hitmapData.optimization_recommendations || hitmapData.optimization_recommendations.length === 0}
            <div class="glass-card p-12 text-center">
              <CheckCircle class="w-16 h-16 mx-auto mb-4 text-green-400/50" />
              <h3 class="text-xl font-semibold text-ghost-text mb-2">No Recommendations</h3>
              <p class="text-ghost-muted">Your policy looks good! No optimization recommendations at this time.</p>
            </div>
          {:else}
            {#each hitmapData.optimization_recommendations as rec}
              <div class="glass-card overflow-hidden">
                <button
                  on:click={() => toggleRecommendation(rec.recommendation_id)}
                  class="w-full p-6 flex items-center gap-4 hover:bg-ghost-surface/50 transition-colors text-left"
                >
                  <div class="p-2 rounded-lg {
                    rec.priority === 'Critical' ? 'bg-red-500/20' :
                    rec.priority === 'High' ? 'bg-orange-500/20' :
                    rec.priority === 'Medium' ? 'bg-yellow-500/20' : 'bg-blue-500/20'
                  }">
                    <Target class="w-5 h-5 {
                      rec.priority === 'Critical' ? 'text-red-400' :
                      rec.priority === 'High' ? 'text-orange-400' :
                      rec.priority === 'Medium' ? 'text-yellow-400' : 'text-blue-400'
                    }" />
                  </div>
                  
                  <div class="flex-1 min-w-0">
                    <div class="flex items-center gap-2 mb-1">
                      <h4 class="font-semibold text-ghost-text">{rec.title}</h4>
                      <span class="px-2 py-0.5 text-xs rounded-full border {getPriorityBadgeClass(rec.priority)}">
                        {rec.priority}
                      </span>
                    </div>
                    <p class="text-sm text-ghost-muted">{rec.description}</p>
                  </div>
                  
                  <ChevronRight class="w-5 h-5 text-ghost-muted transition-transform {
                    expandedRecommendations.has(rec.recommendation_id) ? 'rotate-90' : ''
                  }" />
                </button>
                
                {#if expandedRecommendations.has(rec.recommendation_id)}
                  <div class="px-6 pb-6 border-t border-ghost-border" transition:slide>
                    <div class="mt-4 space-y-4">
                      <div>
                        <h5 class="text-sm font-medium text-ghost-text mb-2">Estimated Impact</h5>
                        <p class="text-sm text-ghost-muted">{rec.estimated_impact}</p>
                      </div>
                      
                      <div>
                        <h5 class="text-sm font-medium text-ghost-text mb-2">Implementation Steps</h5>
                        <ol class="space-y-2">
                          {#each rec.implementation_steps as step, idx}
                            <li class="flex items-start gap-2 text-sm text-ghost-muted">
                              <span class="w-5 h-5 flex items-center justify-center rounded-full bg-ghost-surface text-xs font-medium text-ghost-text flex-shrink-0">
                                {idx + 1}
                              </span>
                              {step}
                            </li>
                          {/each}
                        </ol>
                      </div>
                      
                      <div>
                        <h5 class="text-sm font-medium text-ghost-text mb-2">Affected Rules ({rec.affected_rules?.length ?? 0})</h5>
                        <div class="flex flex-wrap gap-2">
                          {#each rec.affected_rules.slice(0, 10) as ruleId}
                            {@const rule = hitmapData?.rules.find(r => r.rule_uuid === ruleId)}
                            {#if rule}
                              <button
                                on:click={() => loadRuleHistory(ruleId)}
                                class="px-2 py-1 text-xs bg-ghost-surface rounded hover:bg-ghost-border text-ghost-muted hover:text-ghost-text transition-colors"
                              >
                                {rule.rule_name}
                              </button>
                            {/if}
                          {/each}
                          {#if rec.affected_rules && rec.affected_rules.length > 10}
                            <span class="px-2 py-1 text-xs text-ghost-muted">
                              +{rec.affected_rules.length - 10} more
                            </span>
                          {/if}
                        </div>
                      </div>
                    </div>
                  </div>
                {/if}
              </div>
            {/each}
          {/if}
        </div>

      {:else if activeTab === 'health'}
        <!-- Detailed Health View -->
        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6" transition:fade>
          <!-- Overall Score -->
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold mb-6 flex items-center gap-2">
              <Shield class="w-5 h-5 text-neon-cyan" />
              Overall Policy Health
            </h3>
            
            <div class="flex items-center justify-center mb-8">
              <div class="relative w-48 h-48">
                <svg class="w-48 h-48 -rotate-90">
                  <circle cx="96" cy="96" r="88" fill="none" stroke="currentColor" class="text-ghost-surface" stroke-width="16" />
                  <circle 
                    cx="96" cy="96" r="88" fill="none" 
                    stroke="currentColor" 
                    class="{getHealthGradeColor(hitmapData.policy_health?.grade ?? 'Good')}" 
                    stroke-width="16"
                    stroke-dasharray="{((hitmapData.policy_health?.overall_score ?? 0) / 100) * 553} 553"
                    stroke-linecap="round"
                  />
                </svg>
                <div class="absolute inset-0 flex flex-col items-center justify-center">
                  <span class="text-5xl font-bold text-ghost-text">{(hitmapData.policy_health?.overall_score ?? 0).toFixed(0)}</span>
                  <span class="text-lg font-medium {getHealthGradeColor(hitmapData.policy_health?.grade ?? 'Good')}">{hitmapData.policy_health?.grade ?? 'Good'}</span>
                </div>
              </div>
            </div>
            
            <div class="text-center text-ghost-muted">
              <p>Your policy has <span class="text-ghost-text font-semibold">{(hitmapData.policy_health?.improvement_potential ?? 0).toFixed(0)}%</span> improvement potential</p>
            </div>
          </div>

          <!-- Dimension Breakdown -->
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold mb-6">Health Dimensions</h3>
            <div class="space-y-6">
              {#each [
                { key: 'coverage_score', label: 'Coverage', desc: 'Are rules receiving expected traffic?' },
                { key: 'efficiency_score', label: 'Efficiency', desc: 'Rule ordering and optimization' },
                { key: 'cleanliness_score', label: 'Cleanliness', desc: 'Cold/unused rule percentage' },
                { key: 'stability_score', label: 'Stability', desc: 'Trend consistency' },
                { key: 'security_score', label: 'Security', desc: 'Security rule effectiveness' }
              ] as dim}
                {@const value = getDimensionValue(dim.key)}
                <div>
                  <div class="flex justify-between items-center mb-2">
                    <div>
                      <p class="text-sm font-medium text-ghost-text">{dim.label}</p>
                      <p class="text-xs text-ghost-muted">{dim.desc}</p>
                    </div>
                    <span class="text-lg font-bold {
                      value >= 80 ? 'text-green-400' :
                      value >= 60 ? 'text-yellow-400' :
                      value >= 40 ? 'text-orange-400' : 'text-red-400'
                    }">
                      {value.toFixed(0)}%
                    </span>
                  </div>
                  <div class="h-3 bg-ghost-surface rounded-full overflow-hidden">
                    <div 
                      class="h-full rounded-full transition-all duration-700 {
                        value >= 80 ? 'bg-gradient-to-r from-green-600 to-green-400' :
                        value >= 60 ? 'bg-gradient-to-r from-yellow-600 to-yellow-400' :
                        value >= 40 ? 'bg-gradient-to-r from-orange-600 to-orange-400' : 'bg-gradient-to-r from-red-600 to-red-400'
                      }"
                      style="width: {value}%"
                    ></div>
                  </div>
                </div>
              {/each}
            </div>
          </div>

          <!-- Key Issues -->
          <div class="lg:col-span-2 glass-card p-6">
            <h3 class="text-lg font-semibold mb-4">Issues & Remediation</h3>
            {#if !hitmapData.policy_health?.key_issues || hitmapData.policy_health.key_issues.length === 0}
              <div class="text-center py-8">
                <CheckCircle class="w-12 h-12 mx-auto mb-3 text-green-400" />
                <p class="text-ghost-muted">No critical issues found</p>
              </div>
            {:else}
              <div class="space-y-4">
                {#each hitmapData.policy_health.key_issues as issue}
                  {@const severityInfo = getSeverityIcon(issue.severity)}
                  <div class="p-4 bg-ghost-surface rounded-lg">
                    <div class="flex items-start gap-3">
                      <div class="p-2 rounded-lg bg-ghost-card">
                        <svelte:component this={severityInfo.icon} class="w-5 h-5 {severityInfo.color}" />
                      </div>
                      <div class="flex-1">
                        <div class="flex items-center gap-2 mb-1">
                          <h4 class="font-medium text-ghost-text">{issue.issue_type}</h4>
                          <span class="px-2 py-0.5 text-xs rounded-full {getPriorityBadgeClass(issue.severity)}">
                            {issue.severity}
                          </span>
                        </div>
                        <p class="text-sm text-ghost-muted mb-2">{issue.description}</p>
                        <div class="flex gap-4 text-xs">
                          <span class="text-ghost-muted">
                            <strong class="text-ghost-text">Impact:</strong> {issue.impact}
                          </span>
                          <span class="text-ghost-muted">
                            <strong class="text-ghost-text">Fix:</strong> {issue.remediation}
                          </span>
                        </div>
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>
      {/if}
    {:else}
      <div class="glass-card p-12 text-center" transition:fade>
        <BarChart3 class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
        <h2 class="text-xl font-semibold mb-2 text-ghost-text">No Data Available</h2>
        <p class="text-ghost-muted">Select a device group and click Refresh to begin analysis.</p>
      </div>
    {/if}
  </main>

  <!-- Rule Detail Modal -->
  {#if showRuleModal && selectedRule}
    <div 
      class="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4"
      role="button"
      tabindex="0"
      aria-label="Close rule detail modal"
      on:click={() => showRuleModal = false}
      on:keydown={(e) => { if (e.key === 'Escape') { showRuleModal = false; } }}
      transition:fade={{ duration: 150 }}
    >
      <div 
        class="glass-card w-full max-w-3xl max-h-[90vh] overflow-hidden flex flex-col"
        on:click|stopPropagation
        role="presentation"
        tabindex="-1"
        transition:fly={{ y: 20, duration: 200 }}
      >
        <!-- Modal Header -->
        <div class="flex items-center justify-between p-6 border-b border-ghost-border">
          <div class="flex items-center gap-3">
            <div class="p-2 bg-neon-cyan/20 rounded-lg">
              <Activity class="w-5 h-5 text-neon-cyan" />
            </div>
            <div>
              <h3 class="text-lg font-semibold text-ghost-text">{selectedRule.rule_name}</h3>
              <p class="text-sm text-ghost-muted">Position {selectedRule.rule_position}</p>
            </div>
          </div>
          <div class="flex items-center gap-2">
            <button
              on:click={() => copyToClipboard(selectedRule?.rule_uuid || '')}
              class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
              title="Copy UUID"
            >
              <Copy class="w-4 h-4" />
            </button>
            <button
              on:click={() => showRuleModal = false}
              class="p-2 rounded-lg hover:bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
            >
              <X class="w-5 h-5" />
            </button>
          </div>
        </div>

        <!-- Modal Content -->
        <div class="flex-1 overflow-y-auto p-6 space-y-6">
          <!-- Key Metrics -->
          <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
            <div class="p-4 bg-ghost-surface rounded-lg">
              <p class="text-sm text-ghost-muted mb-1">Total Hits</p>
              <p class="text-2xl font-bold text-ghost-text">{formatNumber(selectedRule.total_hits)}</p>
            </div>
            <div class="p-4 bg-ghost-surface rounded-lg">
              <p class="text-sm text-ghost-muted mb-1">Daily Average</p>
              <p class="text-2xl font-bold text-ghost-text">{selectedRule.average_daily_hits.toFixed(0)}</p>
            </div>
            <div class="p-4 bg-ghost-surface rounded-lg">
              <p class="text-sm text-ghost-muted mb-1">Peak Hits</p>
              <p class="text-2xl font-bold text-ghost-text">{formatNumber(selectedRule.peak_hits)}</p>
            </div>
            <div class="p-4 bg-ghost-surface rounded-lg">
              <p class="text-sm text-ghost-muted mb-1">Trend</p>
              {#if selectedRule}
                {@const trendInfo = getTrendIcon(selectedRule.trend_analysis.trend)}
                <div class="flex items-center gap-2">
                  <svelte:component this={trendInfo.icon} class="w-5 h-5 {trendInfo.color}" />
                  <span class="text-xl font-bold {trendInfo.color}">{selectedRule.trend_analysis.trend}</span>
                </div>
              {/if}
            </div>
          </div>

          <!-- Comparisons -->
          <div class="p-4 bg-ghost-surface rounded-lg">
            <h4 class="text-sm font-semibold text-ghost-text mb-3">Relative Performance</h4>
            <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
              <div>
                <p class="text-ghost-muted">Rank by Hits</p>
                <p class="text-ghost-text font-semibold">#{selectedRule.comparisons.rank_by_hits}</p>
              </div>
              <div>
                <p class="text-ghost-muted">Percentile</p>
                <p class="text-ghost-text font-semibold">{selectedRule.comparisons.percentile.toFixed(0)}th</p>
              </div>
              <div>
                <p class="text-ghost-muted">vs Average</p>
                <p class="{selectedRule.comparisons.vs_average >= 0 ? 'text-green-400' : 'text-red-400'} font-semibold">
                  {selectedRule.comparisons.vs_average >= 0 ? '+' : ''}{selectedRule.comparisons.vs_average.toFixed(1)}%
                </p>
              </div>
              <div>
                <p class="text-ghost-muted">vs Median</p>
                <p class="{selectedRule.comparisons.vs_median >= 0 ? 'text-green-400' : 'text-red-400'} font-semibold">
                  {selectedRule.comparisons.vs_median >= 0 ? '+' : ''}{selectedRule.comparisons.vs_median.toFixed(1)}%
                </p>
              </div>
            </div>
          </div>

          <!-- Statistics -->
          <div class="p-4 bg-ghost-surface rounded-lg">
            <h4 class="text-sm font-semibold text-ghost-text mb-3">Statistics</h4>
            <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
              <div>
                <p class="text-ghost-muted">Mean</p>
                <p class="text-ghost-text font-semibold">{selectedRule.statistics.mean.toFixed(1)}</p>
              </div>
              <div>
                <p class="text-ghost-muted">Median</p>
                <p class="text-ghost-text font-semibold">{selectedRule.statistics.median.toFixed(1)}</p>
              </div>
              <div>
                <p class="text-ghost-muted">Std Dev</p>
                <p class="text-ghost-text font-semibold">{selectedRule.statistics.std_dev.toFixed(1)}</p>
              </div>
              <div>
                <p class="text-ghost-muted">95th Percentile</p>
                <p class="text-ghost-text font-semibold">{selectedRule.statistics.percentile_95.toFixed(1)}</p>
              </div>
            </div>
          </div>

          <!-- Anomalies -->
          {#if selectedRule.anomalies && selectedRule.anomalies.length > 0}
            <div>
              <h4 class="text-sm font-semibold text-ghost-text mb-3">Detected Anomalies</h4>
              <div class="space-y-2">
                {#each selectedRule.anomalies as anomaly}
                  {@const severityInfo = getSeverityIcon(anomaly.severity)}
                  <div class="p-3 bg-ghost-surface rounded-lg flex items-start gap-3">
                    <svelte:component this={severityInfo.icon} class="w-5 h-5 {severityInfo.color} flex-shrink-0" />
                    <div class="flex-1">
                      <p class="text-sm text-ghost-text">{anomaly.description}</p>
                      {#if anomaly.recommendation}
                        <p class="text-xs text-ghost-muted mt-1">{anomaly.recommendation}</p>
                      {/if}
                    </div>
                    <span class="text-xs text-ghost-muted">{formatDate(anomaly.detected_at)}</span>
                  </div>
                {/each}
              </div>
            </div>
          {/if}

          <!-- History Chart (Simplified) -->
          {#if selectedRule.history && selectedRule.history.length > 0}
            <div>
              <h4 class="text-sm font-semibold text-ghost-text mb-3">Hit History</h4>
              <div class="h-40 flex items-end gap-1">
                {#each selectedRule.history as point, idx}
                  {@const maxHits = Math.max(...selectedRule.history.map(p => p.hits), 1)}
                  {@const height = (point.hits / maxHits) * 100}
                  <div 
                    class="flex-1 bg-gradient-to-t from-cyan-600 to-cyan-400 rounded-t hover:from-cyan-500 hover:to-cyan-300 transition-colors cursor-pointer relative group"
                    style="height: {Math.max(height, 2)}%"
                  >
                    <div class="absolute bottom-full left-1/2 -translate-x-1/2 mb-2 px-2 py-1 bg-ghost-card rounded text-xs whitespace-nowrap opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none">
                      {formatNumber(point.hits)} hits<br/>
                      {formatDateShort(point.timestamp)}
                    </div>
                  </div>
                {/each}
              </div>
              <div class="flex justify-between mt-2 text-xs text-ghost-muted">
                <span>{formatDateShort(selectedRule.history[0]?.timestamp || '')}</span>
                <span>{formatDateShort(selectedRule.history[selectedRule.history.length - 1]?.timestamp || '')}</span>
              </div>
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .glass-card {
    @apply bg-ghost-card/80 backdrop-blur-sm border border-ghost-border rounded-xl;
  }
</style>
