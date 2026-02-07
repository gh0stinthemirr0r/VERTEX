<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  FLEET ANALYTICS v5.0 - Enterprise Fleet Analytics Dashboard
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Comprehensive analytics dashboard with rich visualizations for fleet monitoring.
  
  FEATURES:
  • Alert summary with severity indicators
  • Resource distribution charts
  • Top consumers leaderboards
  • Version/Model analysis
  • Uptime statistics
  • HA distribution visualization
  • Export capabilities
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, scale } from 'svelte/transition';
  import { quintOut, cubicOut, backOut } from 'svelte/easing';
  import { 
    BarChart3, PieChart, TrendingUp, AlertTriangle, CheckCircle,
    XCircle, Cpu, HardDrive, Layers, Server, Clock, Shield,
    Activity, Zap, AlertCircle, Wifi, WifiOff, Crown, Medal,
    Award, ChevronRight, Sparkles, Download, Filter, ArrowUpRight,
    ArrowDownRight, Minus
  } from 'lucide-svelte';

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let fleetMetrics: {
    total: number;
    connected: number;
    disconnected: number;
    avgCpu: number;
    avgMemory: number;
    totalSessions: number;
    maxSessions: number;
    sessionUtilization: number;
    haActive: number;
    haPassive: number;
    standalone: number;
    versionDistribution: Record<string, number>;
    modelDistribution: Record<string, number>;
  };

  export let firewalls: any[] = [];
  
  export let thresholds = {
    cpuWarning: 70,
    cpuCritical: 90,
    memoryWarning: 75,
    memoryCritical: 90,
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // COMPUTED ANALYTICS
  // ═══════════════════════════════════════════════════════════════════════════════

  // Resource Distribution Analysis
  $: cpuDistribution = calculateDistribution(firewalls, fw => 
    fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0
  );

  $: memoryDistribution = calculateDistribution(firewalls, fw => 
    fw.resources?.memory_usage ?? 0
  );

  function calculateDistribution(items: any[], getValue: (item: any) => number) {
    const ranges = [
      { label: '0-25%', min: 0, max: 25, color: '#10b981', count: 0 },
      { label: '25-50%', min: 25, max: 50, color: '#22c55e', count: 0 },
      { label: '50-75%', min: 50, max: 75, color: '#f59e0b', count: 0 },
      { label: '75-90%', min: 75, max: 90, color: '#f97316', count: 0 },
      { label: '90-100%', min: 90, max: 101, color: '#ef4444', count: 0 }
    ];

    items.forEach(item => {
      const value = getValue(item);
      for (const range of ranges) {
        if (value >= range.min && value < range.max) {
          range.count++;
          break;
        }
      }
    });

    return ranges;
  }

  // Top Resource Consumers
  $: topCpuConsumers = [...firewalls]
    .sort((a, b) => {
      const aVal = a.resources?.dataplane_cpu ?? a.resources?.cpu_usage ?? 0;
      const bVal = b.resources?.dataplane_cpu ?? b.resources?.cpu_usage ?? 0;
      return bVal - aVal;
    })
    .slice(0, 5);

  $: topMemoryConsumers = [...firewalls]
    .sort((a, b) => (b.resources?.memory_usage ?? 0) - (a.resources?.memory_usage ?? 0))
    .slice(0, 5);

  $: topSessionConsumers = [...firewalls]
    .sort((a, b) => (b.resources?.session_count ?? 0) - (a.resources?.session_count ?? 0))
    .slice(0, 5);

  // Version Analysis
  $: versionData = Object.entries(fleetMetrics.versionDistribution)
    .map(([version, count]) => ({ version, count }))
    .sort((a, b) => b.count - a.count);

  $: primaryVersion = versionData[0];
  $: versionDiversity = versionData.length;

  // Model Analysis
  $: modelData = Object.entries(fleetMetrics.modelDistribution)
    .map(([model, count]) => ({ model, count }))
    .sort((a, b) => b.count - a.count);

  // Uptime Analysis
  $: uptimeStats = calculateUptimeStats();

  function calculateUptimeStats() {
    const uptimes = firewalls
      .map(fw => parseUptime(fw.device?.uptime || ''))
      .filter(u => u > 0);
    
    if (uptimes.length === 0) return { avg: 0, max: 0, min: 0, recent: 0 };
    
    const avg = uptimes.reduce((a, b) => a + b, 0) / uptimes.length;
    const max = Math.max(...uptimes);
    const min = Math.min(...uptimes);
    const recent = uptimes.filter(u => u < 1440).length; // Rebooted in last 24h
    
    return { avg, max, min, recent };
  }

  function parseUptime(uptime: string): number {
    if (!uptime) return 0;
    const days = uptime.match(/(\d+)\s*days?/i);
    const hours = uptime.match(/(\d+)\s*hours?/i);
    const minutes = uptime.match(/(\d+)\s*min/i);
    return (parseInt(days?.[1] || '0') * 24 * 60) + 
           (parseInt(hours?.[1] || '0') * 60) + 
           parseInt(minutes?.[1] || '0');
  }

  function formatMinutes(minutes: number): string {
    if (minutes < 60) return `${Math.round(minutes)}m`;
    if (minutes < 1440) return `${Math.round(minutes / 60)}h`;
    return `${Math.round(minutes / 1440)}d`;
  }

  // Alert Analysis
  $: alertSummary = {
    highCpu: firewalls.filter(fw => 
      (fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0) > thresholds.cpuCritical
    ).length,
    highMemory: firewalls.filter(fw => 
      (fw.resources?.memory_usage ?? 0) > thresholds.memoryCritical
    ).length,
    highSessions: firewalls.filter(fw => {
      const util = fw.resources?.session_max > 0 
        ? (fw.resources?.session_count / fw.resources?.session_max) * 100 
        : 0;
      return util > 85;
    }).length,
    disconnected: fleetMetrics.disconnected,
    critical: firewalls.filter(fw => fw.status === 'critical').length
  };

  $: totalAlerts = alertSummary.highCpu + alertSummary.highMemory + 
    alertSummary.highSessions + alertSummary.disconnected;

  // ═══════════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function formatNumber(num: number): string {
    if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
    if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
    return num.toString();
  }

  function getBarWidth(count: number, total: number): number {
    return total > 0 ? (count / total) * 100 : 0;
  }

  function getResourceColor(value: number): string {
    if (value >= 90) return '#ef4444';
    if (value >= 70) return '#f59e0b';
    return '#10b981';
  }

  function getRankIcon(index: number) {
    if (index === 0) return Crown;
    if (index === 1) return Medal;
    if (index === 2) return Award;
    return null;
  }

  function getRankColor(index: number): string {
    if (index === 0) return 'text-amber-400';
    if (index === 1) return 'text-slate-300';
    if (index === 2) return 'text-orange-400';
    return 'text-slate-500';
  }
</script>

<div class="analytics-dashboard" in:fade={{ duration: 300 }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- ALERT SUMMARY -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel alert-panel" in:fly={{ y: 20, duration: 400, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <AlertCircle class="w-4 h-4" />
        <span>Alert Summary</span>
      </div>
      <div class="alert-badge" class:warning={totalAlerts > 0} class:critical={totalAlerts > 3}>
        {totalAlerts} Active
      </div>
    </div>
    
    <div class="alert-grid">
      <div class="alert-card" class:active={alertSummary.highCpu > 0}>
        <div class="alert-icon cpu">
          <Cpu class="w-5 h-5" />
        </div>
        <div class="alert-content">
          <span class="alert-value">{alertSummary.highCpu}</span>
          <span class="alert-label">High CPU</span>
        </div>
        <span class="alert-threshold">&gt;{thresholds.cpuCritical}%</span>
      </div>

      <div class="alert-card" class:active={alertSummary.highMemory > 0}>
        <div class="alert-icon memory">
          <HardDrive class="w-5 h-5" />
        </div>
        <div class="alert-content">
          <span class="alert-value">{alertSummary.highMemory}</span>
          <span class="alert-label">High Memory</span>
        </div>
        <span class="alert-threshold">&gt;{thresholds.memoryCritical}%</span>
      </div>

      <div class="alert-card" class:active={alertSummary.highSessions > 0}>
        <div class="alert-icon sessions">
          <Layers class="w-5 h-5" />
        </div>
        <div class="alert-content">
          <span class="alert-value">{alertSummary.highSessions}</span>
          <span class="alert-label">High Sessions</span>
        </div>
        <span class="alert-threshold">&gt;85%</span>
      </div>

      <div class="alert-card" class:active={alertSummary.disconnected > 0}>
        <div class="alert-icon offline">
          <WifiOff class="w-5 h-5" />
        </div>
        <div class="alert-content">
          <span class="alert-value">{alertSummary.disconnected}</span>
          <span class="alert-label">Offline</span>
        </div>
        <span class="alert-threshold">Disconnected</span>
      </div>
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- RESOURCE DISTRIBUTION -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="distribution-row">
    <!-- CPU Distribution -->
    <section class="panel distribution-panel" in:fly={{ y: 20, duration: 400, delay: 100, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Cpu class="w-4 h-4" />
          <span>CPU Distribution</span>
        </div>
      </div>
      <div class="distribution-chart">
        {#each cpuDistribution as range, i}
          <div 
            class="distribution-bar"
            style="--bar-color: {range.color}; --bar-height: {getBarWidth(range.count, fleetMetrics.total)}%"
            in:scale={{ duration: 400, delay: 150 + i * 50, easing: backOut }}
          >
            <div class="bar-fill"></div>
            <span class="bar-label">{range.label}</span>
            <span class="bar-count">{range.count}</span>
          </div>
        {/each}
      </div>
    </section>

    <!-- Memory Distribution -->
    <section class="panel distribution-panel" in:fly={{ y: 20, duration: 400, delay: 150, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <HardDrive class="w-4 h-4" />
          <span>Memory Distribution</span>
        </div>
      </div>
      <div class="distribution-chart">
        {#each memoryDistribution as range, i}
          <div 
            class="distribution-bar"
            style="--bar-color: {range.color}; --bar-height: {getBarWidth(range.count, fleetMetrics.total)}%"
            in:scale={{ duration: 400, delay: 200 + i * 50, easing: backOut }}
          >
            <div class="bar-fill"></div>
            <span class="bar-label">{range.label}</span>
            <span class="bar-count">{range.count}</span>
          </div>
        {/each}
      </div>
    </section>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- TOP CONSUMERS LEADERBOARD -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="leaderboard-row">
    <!-- Top CPU -->
    <section class="panel leaderboard-panel" in:fly={{ y: 20, duration: 400, delay: 200, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Zap class="w-4 h-4" />
          <span>Top CPU</span>
        </div>
      </div>
      <div class="leaderboard">
        {#each topCpuConsumers as fw, i}
          {@const cpuVal = fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0}
          {@const RankIcon = getRankIcon(i)}
          <div 
            class="leaderboard-item"
            in:fly={{ x: -10, duration: 300, delay: 250 + i * 40, easing: cubicOut }}
          >
            <div class="rank">
              {#if RankIcon}
                <svelte:component this={RankIcon} class="w-4 h-4 {getRankColor(i)}" />
              {:else}
                <span class="rank-number">#{i + 1}</span>
              {/if}
            </div>
            <span class="item-name">{fw.device?.hostname || 'Unknown'}</span>
            <span class="item-value" style="color: {getResourceColor(cpuVal)}">{cpuVal.toFixed(0)}%</span>
          </div>
        {/each}
      </div>
    </section>

    <!-- Top Memory -->
    <section class="panel leaderboard-panel" in:fly={{ y: 20, duration: 400, delay: 250, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Activity class="w-4 h-4" />
          <span>Top Memory</span>
        </div>
      </div>
      <div class="leaderboard">
        {#each topMemoryConsumers as fw, i}
          {@const memVal = fw.resources?.memory_usage ?? 0}
          {@const RankIcon = getRankIcon(i)}
          <div 
            class="leaderboard-item"
            in:fly={{ x: -10, duration: 300, delay: 300 + i * 40, easing: cubicOut }}
          >
            <div class="rank">
              {#if RankIcon}
                <svelte:component this={RankIcon} class="w-4 h-4 {getRankColor(i)}" />
              {:else}
                <span class="rank-number">#{i + 1}</span>
              {/if}
            </div>
            <span class="item-name">{fw.device?.hostname || 'Unknown'}</span>
            <span class="item-value" style="color: {getResourceColor(memVal)}">{memVal.toFixed(0)}%</span>
          </div>
        {/each}
      </div>
    </section>

    <!-- Top Sessions -->
    <section class="panel leaderboard-panel" in:fly={{ y: 20, duration: 400, delay: 300, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Layers class="w-4 h-4" />
          <span>Top Sessions</span>
        </div>
      </div>
      <div class="leaderboard">
        {#each topSessionConsumers as fw, i}
          {@const sessions = fw.resources?.session_count ?? 0}
          {@const RankIcon = getRankIcon(i)}
          <div 
            class="leaderboard-item"
            in:fly={{ x: -10, duration: 300, delay: 350 + i * 40, easing: cubicOut }}
          >
            <div class="rank">
              {#if RankIcon}
                <svelte:component this={RankIcon} class="w-4 h-4 {getRankColor(i)}" />
              {:else}
                <span class="rank-number">#{i + 1}</span>
              {/if}
            </div>
            <span class="item-name">{fw.device?.hostname || 'Unknown'}</span>
            <span class="item-value session">{formatNumber(sessions)}</span>
          </div>
        {/each}
      </div>
    </section>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- VERSION & MODEL ANALYSIS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="analysis-row">
    <!-- Version Distribution -->
    <section class="panel analysis-panel" in:fly={{ y: 20, duration: 400, delay: 350, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Shield class="w-4 h-4" />
          <span>Version Distribution</span>
        </div>
        <span class="diversity-badge">{versionDiversity} versions</span>
      </div>
      <div class="analysis-list">
        {#each versionData.slice(0, 6) as item, i}
          <div 
            class="analysis-item"
            in:fly={{ x: -10, duration: 300, delay: 400 + i * 40, easing: cubicOut }}
          >
            <div class="item-info">
              <span class="item-label mono">{item.version}</span>
              {#if item === primaryVersion}
                <span class="primary-badge">Primary</span>
              {/if}
            </div>
            <div class="item-bar">
              <div 
                class="bar-fill version" 
                style="width: {getBarWidth(item.count, fleetMetrics.total)}%"
              ></div>
            </div>
            <span class="item-count">{item.count}</span>
          </div>
        {/each}
        {#if versionData.length > 6}
          <div class="more-indicator">+{versionData.length - 6} more versions</div>
        {/if}
      </div>
    </section>

    <!-- Model Distribution -->
    <section class="panel analysis-panel" in:fly={{ y: 20, duration: 400, delay: 400, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Server class="w-4 h-4" />
          <span>Model Distribution</span>
        </div>
      </div>
      <div class="analysis-list">
        {#each modelData.slice(0, 6) as item, i}
          <div 
            class="analysis-item"
            in:fly={{ x: -10, duration: 300, delay: 450 + i * 40, easing: cubicOut }}
          >
            <span class="item-label">{item.model}</span>
            <div class="item-bar">
              <div 
                class="bar-fill model" 
                style="width: {getBarWidth(item.count, fleetMetrics.total)}%"
              ></div>
            </div>
            <span class="item-count">{item.count}</span>
          </div>
        {/each}
        {#if modelData.length > 6}
          <div class="more-indicator">+{modelData.length - 6} more models</div>
        {/if}
      </div>
    </section>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- UPTIME & HA ANALYSIS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="stats-row">
    <!-- Uptime Stats -->
    <section class="panel stats-panel" in:fly={{ y: 20, duration: 400, delay: 450, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Clock class="w-4 h-4" />
          <span>Uptime Analysis</span>
        </div>
      </div>
      <div class="stats-grid">
        <div class="stat-card" in:scale={{ duration: 300, delay: 500, easing: backOut }}>
          <span class="stat-value">{formatMinutes(uptimeStats.avg)}</span>
          <span class="stat-label">Average</span>
        </div>
        <div class="stat-card" in:scale={{ duration: 300, delay: 550, easing: backOut }}>
          <span class="stat-value emerald">{formatMinutes(uptimeStats.max)}</span>
          <span class="stat-label">Longest</span>
        </div>
        <div class="stat-card" in:scale={{ duration: 300, delay: 600, easing: backOut }}>
          <span class="stat-value">{formatMinutes(uptimeStats.min)}</span>
          <span class="stat-label">Shortest</span>
        </div>
        <div class="stat-card" in:scale={{ duration: 300, delay: 650, easing: backOut }}>
          <span class="stat-value" class:amber={uptimeStats.recent > 0}>{uptimeStats.recent}</span>
          <span class="stat-label">Rebooted &lt;24h</span>
        </div>
      </div>
    </section>

    <!-- HA Distribution -->
    <section class="panel stats-panel" in:fly={{ y: 20, duration: 400, delay: 500, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Server class="w-4 h-4" />
          <span>HA Distribution</span>
        </div>
      </div>
      <div class="ha-visual">
        <div class="ha-bar">
          {#if fleetMetrics.haActive > 0}
            <div 
              class="ha-segment active" 
              style="flex: {fleetMetrics.haActive}"
              title="{fleetMetrics.haActive} Active"
            ></div>
          {/if}
          {#if fleetMetrics.haPassive > 0}
            <div 
              class="ha-segment passive" 
              style="flex: {fleetMetrics.haPassive}"
              title="{fleetMetrics.haPassive} Passive"
            ></div>
          {/if}
          {#if fleetMetrics.standalone > 0}
            <div 
              class="ha-segment standalone" 
              style="flex: {fleetMetrics.standalone}"
              title="{fleetMetrics.standalone} Standalone"
            ></div>
          {/if}
        </div>
        <div class="ha-legend">
          <div class="legend-item">
            <span class="legend-dot active"></span>
            <span class="legend-label">Active</span>
            <span class="legend-value">{fleetMetrics.haActive}</span>
          </div>
          <div class="legend-item">
            <span class="legend-dot passive"></span>
            <span class="legend-label">Passive</span>
            <span class="legend-value">{fleetMetrics.haPassive}</span>
          </div>
          <div class="legend-item">
            <span class="legend-dot standalone"></span>
            <span class="legend-label">Standalone</span>
            <span class="legend-value">{fleetMetrics.standalone}</span>
          </div>
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .analytics-dashboard {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  /* Panel Base */
  .panel {
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
    overflow: hidden;
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1rem 1.25rem;
    border-bottom: 1px solid rgba(71, 85, 105, 0.2);
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.8125rem;
    font-weight: 600;
    color: #f1f5f9;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .panel-title :global(svg) {
    color: #64748b;
  }

  /* Alert Panel */
  .alert-badge {
    padding: 0.25rem 0.625rem;
    font-size: 0.625rem;
    font-weight: 600;
    color: #10b981;
    background: rgba(16, 185, 129, 0.15);
    border: 1px solid rgba(16, 185, 129, 0.3);
    border-radius: 9999px;
  }

  .alert-badge.warning {
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.15);
    border-color: rgba(245, 158, 11, 0.3);
  }

  .alert-badge.critical {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.15);
    border-color: rgba(239, 68, 68, 0.3);
  }

  .alert-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1rem;
    padding: 1.25rem;
  }

  .alert-card {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 1rem;
    background: rgba(30, 41, 59, 0.5);
    border: 1px solid rgba(71, 85, 105, 0.2);
    border-radius: 0.75rem;
    transition: all 0.2s ease;
  }

  .alert-card.active {
    border-color: rgba(239, 68, 68, 0.5);
    background: rgba(239, 68, 68, 0.1);
  }

  .alert-icon {
    width: 2.5rem;
    height: 2.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.625rem;
  }

  .alert-icon.cpu { background: rgba(6, 182, 212, 0.15); color: #06b6d4; }
  .alert-icon.memory { background: rgba(139, 92, 246, 0.15); color: #8b5cf6; }
  .alert-icon.sessions { background: rgba(59, 130, 246, 0.15); color: #3b82f6; }
  .alert-icon.offline { background: rgba(239, 68, 68, 0.15); color: #ef4444; }

  .alert-content {
    flex: 1;
  }

  .alert-value {
    display: block;
    font-size: 1.5rem;
    font-weight: 700;
    color: #f1f5f9;
    line-height: 1;
  }

  .alert-label {
    font-size: 0.6875rem;
    color: #94a3b8;
  }

  .alert-threshold {
    font-size: 0.5625rem;
    color: #64748b;
  }

  /* Distribution Panel */
  .distribution-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1.5rem;
  }

  .distribution-chart {
    display: flex;
    align-items: flex-end;
    justify-content: space-around;
    height: 180px;
    padding: 1.25rem 1.5rem;
  }

  .distribution-bar {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    flex: 1;
    max-width: 60px;
  }

  .distribution-bar .bar-fill {
    width: 100%;
    height: var(--bar-height);
    min-height: 4px;
    background: var(--bar-color);
    border-radius: 0.25rem 0.25rem 0 0;
    transition: height 0.5s ease;
  }

  .distribution-bar .bar-label {
    font-size: 0.5625rem;
    color: #64748b;
  }

  .distribution-bar .bar-count {
    font-size: 0.75rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  /* Leaderboard Panel */
  .leaderboard-row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1.5rem;
  }

  .leaderboard {
    padding: 0.75rem 1.25rem 1.25rem;
  }

  .leaderboard-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.625rem 0.75rem;
    background: rgba(30, 41, 59, 0.3);
    border-radius: 0.5rem;
    margin-bottom: 0.375rem;
    transition: background 0.15s ease;
  }

  .leaderboard-item:hover {
    background: rgba(30, 41, 59, 0.5);
  }

  .leaderboard-item:last-child {
    margin-bottom: 0;
  }

  .rank {
    width: 1.5rem;
    display: flex;
    justify-content: center;
  }

  .rank-number {
    font-size: 0.625rem;
    color: #64748b;
  }

  .item-name {
    flex: 1;
    font-size: 0.8125rem;
    color: #e2e8f0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .item-value {
    font-size: 0.8125rem;
    font-weight: 600;
  }

  .item-value.session {
    color: #3b82f6;
  }

  /* Analysis Panel */
  .analysis-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1.5rem;
  }

  .diversity-badge {
    padding: 0.25rem 0.5rem;
    font-size: 0.5625rem;
    font-weight: 500;
    color: #06b6d4;
    background: rgba(6, 182, 212, 0.1);
    border: 1px solid rgba(6, 182, 212, 0.3);
    border-radius: 9999px;
  }

  .analysis-list {
    padding: 0.75rem 1.25rem 1.25rem;
  }

  .analysis-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0;
  }

  .item-info {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 7rem;
    flex-shrink: 0;
  }

  .item-label {
    font-size: 0.75rem;
    color: #e2e8f0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .item-label.mono {
    font-family: 'JetBrains Mono', monospace;
  }

  .primary-badge {
    padding: 0.125rem 0.375rem;
    font-size: 0.5rem;
    font-weight: 600;
    color: #10b981;
    background: rgba(16, 185, 129, 0.15);
    border: 1px solid rgba(16, 185, 129, 0.3);
    border-radius: 0.25rem;
    text-transform: uppercase;
  }

  .item-bar {
    flex: 1;
    height: 0.375rem;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 9999px;
    overflow: hidden;
  }

  .item-bar .bar-fill {
    height: 100%;
    border-radius: 9999px;
    transition: width 0.5s ease;
  }

  .bar-fill.version {
    background: linear-gradient(90deg, #06b6d4, #22d3ee);
  }

  .bar-fill.model {
    background: linear-gradient(90deg, #8b5cf6, #a78bfa);
  }

  .item-count {
    font-size: 0.8125rem;
    font-weight: 600;
    color: #f1f5f9;
    width: 2rem;
    text-align: right;
  }

  .more-indicator {
    padding: 0.75rem 0 0;
    font-size: 0.6875rem;
    color: #06b6d4;
    text-align: center;
    border-top: 1px solid rgba(71, 85, 105, 0.2);
    margin-top: 0.5rem;
  }

  /* Stats Panel */
  .stats-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1.5rem;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1rem;
    padding: 1.25rem;
  }

  .stat-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 1rem;
    background: rgba(30, 41, 59, 0.5);
    border-radius: 0.75rem;
  }

  .stat-value {
    font-size: 1.75rem;
    font-weight: 700;
    color: #f1f5f9;
    line-height: 1;
  }

  .stat-value.emerald { color: #10b981; }
  .stat-value.amber { color: #f59e0b; }

  .stat-label {
    font-size: 0.5625rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-top: 0.375rem;
  }

  /* HA Visual */
  .ha-visual {
    padding: 1.25rem;
  }

  .ha-bar {
    display: flex;
    height: 0.625rem;
    border-radius: 9999px;
    overflow: hidden;
    gap: 2px;
    margin-bottom: 1rem;
  }

  .ha-segment {
    transition: flex 0.5s ease;
  }

  .ha-segment.active { background: linear-gradient(90deg, #10b981, #34d399); }
  .ha-segment.passive { background: linear-gradient(90deg, #94a3b8, #cbd5e1); }
  .ha-segment.standalone { background: linear-gradient(90deg, #3b82f6, #60a5fa); }

  .ha-legend {
    display: flex;
    justify-content: space-around;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .legend-dot {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 0.125rem;
  }

  .legend-dot.active { background: #10b981; }
  .legend-dot.passive { background: #94a3b8; }
  .legend-dot.standalone { background: #3b82f6; }

  .legend-label {
    font-size: 0.625rem;
    color: #94a3b8;
  }

  .legend-value {
    font-size: 0.75rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  /* Utility Classes */
  .text-amber-400 { color: #f59e0b; }
  .text-slate-300 { color: #cbd5e1; }
  .text-orange-400 { color: #fb923c; }
  .text-slate-500 { color: #64748b; }

  /* Responsive */
  @media (max-width: 1200px) {
    .alert-grid {
      grid-template-columns: repeat(2, 1fr);
    }
    
    .distribution-row,
    .leaderboard-row,
    .analysis-row,
    .stats-row {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 768px) {
    .alert-grid {
      grid-template-columns: 1fr;
    }

    .stats-grid {
      grid-template-columns: repeat(2, 1fr);
    }
  }
</style>
