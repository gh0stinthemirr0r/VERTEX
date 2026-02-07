<!--
  =============================================================================
  AnalyticsDashboard v4.0 - Premium Fleet Analytics Hub
  =============================================================================
  
  Enterprise-grade analytics dashboard with rich visualizations.
  
  Premium Features:
  - Glassmorphism cards with backdrop blur
  - Animated gradient progress bars
  - Color-coded alert severity system
  - Top consumer leaderboards with rankings
  - Distribution charts with gradient fills
  - Version/model analysis with primary badges
  - Uptime statistics grid
  - Staggered entrance animations
  - Responsive grid layouts
  
  @version 4.0.0
-->

<script lang="ts">
    import { 
      BarChart3, PieChart, TrendingUp, AlertTriangle, CheckCircle,
      XCircle, Cpu, HardDrive, Layers, Server, Clock, Shield,
      Activity, Zap, AlertCircle, Wifi, WifiOff, Crown, Medal,
      Award, ChevronRight, Sparkles
    } from 'lucide-svelte';
    import { fade, fly, scale } from 'svelte/transition';
    import { quintOut, backOut, cubicOut } from 'svelte/easing';
  
    // =========================================================================
    // Props
    // =========================================================================
  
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
  
    // =========================================================================
    // Computed Analytics
    // =========================================================================
  
    // Resource Distribution Analysis
    $: cpuDistribution = calculateDistribution(firewalls, fw => 
      fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0
    );
  
    $: memoryDistribution = calculateDistribution(firewalls, fw => 
      fw.resources?.memory_usage ?? 0
    );
  
    function calculateDistribution(items: any[], getValue: (item: any) => number) {
      const ranges = [
        { label: '0-25%', min: 0, max: 25, gradient: 'from-emerald-500 to-emerald-400', color: 'text-emerald-400', count: 0 },
        { label: '25-50%', min: 25, max: 50, gradient: 'from-green-500 to-green-400', color: 'text-green-400', count: 0 },
        { label: '50-75%', min: 50, max: 75, gradient: 'from-amber-500 to-amber-400', color: 'text-amber-400', count: 0 },
        { label: '75-90%', min: 75, max: 90, gradient: 'from-orange-500 to-orange-400', color: 'text-orange-400', count: 0 },
        { label: '90-100%', min: 90, max: 100, gradient: 'from-rose-500 to-rose-400', color: 'text-rose-400', count: 0 }
      ];
  
      items.forEach(item => {
        const value = getValue(item);
        for (const range of ranges) {
          if (value >= range.min && value < range.max) {
            range.count++;
            break;
          }
          if (value >= 90) {
            ranges[4].count++;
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
      const recent = uptimes.filter(u => u < 1440).length;
      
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
      if (minutes < 60) return `${minutes}m`;
      if (minutes < 1440) return `${Math.floor(minutes / 60)}h`;
      return `${Math.floor(minutes / 1440)}d`;
    }
  
    // Alert Analysis
    $: alertSummary = {
      highCpu: firewalls.filter(fw => 
        (fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0) > 80
      ).length,
      highMemory: firewalls.filter(fw => 
        (fw.resources?.memory_usage ?? 0) > 80
      ).length,
      highSessions: firewalls.filter(fw => {
        const util = fw.resources?.session_max > 0 
          ? (fw.resources?.session_count / fw.resources?.session_max) * 100 
          : 0;
        return util > 80;
      }).length,
      disconnected: fleetMetrics.disconnected,
      critical: firewalls.filter(fw => fw.status === 'critical').length
    };
  
    $: totalAlerts = alertSummary.highCpu + alertSummary.highMemory + 
      alertSummary.highSessions + alertSummary.disconnected + alertSummary.critical;
  
    // =========================================================================
    // Helpers
    // =========================================================================
  
    function formatNumber(num: number): string {
      if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
      if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
      return num.toString();
    }
  
    function getBarWidth(count: number, total: number): number {
      return total > 0 ? (count / total) * 100 : 0;
    }
  
    function getProgressColor(percentage: number): string {
      if (percentage >= 90) return 'text-rose-400';
      if (percentage >= 70) return 'text-amber-400';
      return 'text-emerald-400';
    }
  
    function getProgressGradient(percentage: number): string {
      if (percentage >= 90) return 'from-rose-500 to-rose-400';
      if (percentage >= 70) return 'from-amber-500 to-amber-400';
      return 'from-emerald-500 to-emerald-400';
    }
  
    function getRankIcon(rank: number) {
      if (rank === 0) return Crown;
      if (rank === 1) return Medal;
      if (rank === 2) return Award;
      return null;
    }
  
    function getRankColor(rank: number): string {
      if (rank === 0) return 'text-amber-400';
      if (rank === 1) return 'text-slate-300';
      if (rank === 2) return 'text-orange-400';
      return 'text-slate-500';
    }
  </script>
  
  <div class="space-y-4">
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- ALERTS SUMMARY -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <section 
      class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
      in:fly={{ y: 20, duration: 400, easing: cubicOut }}
    >
      <div class="flex items-center gap-3 mb-4">
        <div class="p-2 bg-rose-500/10 rounded-xl border border-rose-500/20">
          <AlertTriangle class="w-4 h-4 text-rose-400" />
        </div>
        <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Active Alerts</h3>
        {#if totalAlerts > 0}
          <span class="ml-auto px-2.5 py-1 bg-rose-500 text-white text-xs font-bold rounded-full animate-pulse">
            {totalAlerts}
          </span>
        {:else}
          <span class="ml-auto flex items-center gap-1.5 px-2.5 py-1 bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-medium rounded-full">
            <CheckCircle class="w-3 h-3" />
            All Clear
          </span>
        {/if}
      </div>
      
      <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-3">
        <!-- Critical Status -->
        <div class="relative p-4 rounded-xl border transition-all duration-200 {alertSummary.critical > 0 ? 'bg-rose-500/10 border-rose-500/30' : 'bg-slate-800/30 border-slate-700/30 hover:border-slate-600/50'}">
          {#if alertSummary.critical > 0}
            <div class="absolute inset-0 bg-rose-500/5 rounded-xl animate-pulse"></div>
          {/if}
          <div class="relative flex items-center gap-3">
            <XCircle class="w-5 h-5 text-rose-400" />
            <div>
              <span class="block text-xl font-bold text-white">{alertSummary.critical}</span>
              <span class="text-[10px] text-slate-400 uppercase tracking-wide">Critical</span>
            </div>
          </div>
        </div>
        
        <!-- Disconnected -->
        <div class="relative p-4 rounded-xl border transition-all duration-200 {alertSummary.disconnected > 0 ? 'bg-orange-500/10 border-orange-500/30' : 'bg-slate-800/30 border-slate-700/30 hover:border-slate-600/50'}">
          <div class="flex items-center gap-3">
            <WifiOff class="w-5 h-5 text-orange-400" />
            <div>
              <span class="block text-xl font-bold text-white">{alertSummary.disconnected}</span>
              <span class="text-[10px] text-slate-400 uppercase tracking-wide">Disconnected</span>
            </div>
          </div>
        </div>
        
        <!-- High CPU -->
        <div class="relative p-4 rounded-xl border transition-all duration-200 {alertSummary.highCpu > 0 ? 'bg-amber-500/10 border-amber-500/30' : 'bg-slate-800/30 border-slate-700/30 hover:border-slate-600/50'}">
          <div class="flex items-center gap-3">
            <Cpu class="w-5 h-5 text-amber-400" />
            <div>
              <span class="block text-xl font-bold text-white">{alertSummary.highCpu}</span>
              <span class="text-[10px] text-slate-400 uppercase tracking-wide">High CPU</span>
            </div>
          </div>
        </div>
        
        <!-- High Memory -->
        <div class="relative p-4 rounded-xl border transition-all duration-200 {alertSummary.highMemory > 0 ? 'bg-amber-500/10 border-amber-500/30' : 'bg-slate-800/30 border-slate-700/30 hover:border-slate-600/50'}">
          <div class="flex items-center gap-3">
            <HardDrive class="w-5 h-5 text-amber-400" />
            <div>
              <span class="block text-xl font-bold text-white">{alertSummary.highMemory}</span>
              <span class="text-[10px] text-slate-400 uppercase tracking-wide">High Memory</span>
            </div>
          </div>
        </div>
        
        <!-- High Sessions -->
        <div class="relative p-4 rounded-xl border transition-all duration-200 {alertSummary.highSessions > 0 ? 'bg-amber-500/10 border-amber-500/30' : 'bg-slate-800/30 border-slate-700/30 hover:border-slate-600/50'}">
          <div class="flex items-center gap-3">
            <Layers class="w-5 h-5 text-amber-400" />
            <div>
              <span class="block text-xl font-bold text-white">{alertSummary.highSessions}</span>
              <span class="text-[10px] text-slate-400 uppercase tracking-wide">High Sessions</span>
            </div>
          </div>
        </div>
      </div>
    </section>
  
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- RESOURCE DISTRIBUTION -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
      <!-- CPU Distribution -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 100, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-cyan-500/10 rounded-xl border border-cyan-500/20">
            <Cpu class="w-4 h-4 text-cyan-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">CPU Distribution</h3>
        </div>
        <div class="space-y-3">
          {#each cpuDistribution as range, i}
            <div 
              class="flex items-center gap-3 group"
              in:fly={{ x: -10, duration: 300, delay: 150 + i * 50, easing: cubicOut }}
            >
              <span class="text-xs text-slate-400 w-14 flex-shrink-0">{range.label}</span>
              <div class="flex-1 h-2 bg-slate-800/50 rounded-full overflow-hidden">
                <div 
                  class="h-full bg-gradient-to-r {range.gradient} rounded-full transition-all duration-700 ease-out"
                  style="width: {getBarWidth(range.count, fleetMetrics.total)}%"
                ></div>
              </div>
              <span class="text-sm font-semibold {range.color} w-8 text-right">{range.count}</span>
            </div>
          {/each}
        </div>
      </section>
  
      <!-- Memory Distribution -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 150, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-violet-500/10 rounded-xl border border-violet-500/20">
            <HardDrive class="w-4 h-4 text-violet-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Memory Distribution</h3>
        </div>
        <div class="space-y-3">
          {#each memoryDistribution as range, i}
            <div 
              class="flex items-center gap-3 group"
              in:fly={{ x: -10, duration: 300, delay: 200 + i * 50, easing: cubicOut }}
            >
              <span class="text-xs text-slate-400 w-14 flex-shrink-0">{range.label}</span>
              <div class="flex-1 h-2 bg-slate-800/50 rounded-full overflow-hidden">
                <div 
                  class="h-full bg-gradient-to-r {range.gradient} rounded-full transition-all duration-700 ease-out"
                  style="width: {getBarWidth(range.count, fleetMetrics.total)}%"
                ></div>
              </div>
              <span class="text-sm font-semibold {range.color} w-8 text-right">{range.count}</span>
            </div>
          {/each}
        </div>
      </section>
    </div>
  
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- TOP CONSUMERS -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <div class="grid grid-cols-1 lg:grid-cols-3 gap-4">
      <!-- Top CPU -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 200, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-rose-500/10 rounded-xl border border-rose-500/20">
            <TrendingUp class="w-4 h-4 text-rose-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Top CPU Usage</h3>
        </div>
        <div class="space-y-2">
          {#each topCpuConsumers as fw, i}
            {@const cpu = fw.resources?.dataplane_cpu ?? fw.resources?.cpu_usage ?? 0}
            {@const RankIcon = getRankIcon(i)}
            <div 
              class="flex items-center gap-3 p-2.5 bg-slate-800/30 hover:bg-slate-800/50 rounded-xl transition-colors group"
              in:fly={{ x: -10, duration: 300, delay: 250 + i * 40, easing: cubicOut }}
            >
              <div class="w-6 h-6 flex items-center justify-center flex-shrink-0">
                {#if RankIcon}
                  <RankIcon class="w-4 h-4 {getRankColor(i)}" />
                {:else}
                  <span class="text-xs font-medium text-slate-500">#{i + 1}</span>
                {/if}
              </div>
              <span class="flex-1 text-sm text-slate-200 truncate group-hover:text-white transition-colors">
                {fw.device?.hostname || 'Unknown'}
              </span>
              <span class="text-sm font-bold {getProgressColor(cpu)}">
                {cpu.toFixed(1)}%
              </span>
            </div>
          {/each}
        </div>
      </section>
  
      <!-- Top Memory -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 250, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-violet-500/10 rounded-xl border border-violet-500/20">
            <TrendingUp class="w-4 h-4 text-violet-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Top Memory Usage</h3>
        </div>
        <div class="space-y-2">
          {#each topMemoryConsumers as fw, i}
            {@const mem = fw.resources?.memory_usage ?? 0}
            {@const RankIcon = getRankIcon(i)}
            <div 
              class="flex items-center gap-3 p-2.5 bg-slate-800/30 hover:bg-slate-800/50 rounded-xl transition-colors group"
              in:fly={{ x: -10, duration: 300, delay: 300 + i * 40, easing: cubicOut }}
            >
              <div class="w-6 h-6 flex items-center justify-center flex-shrink-0">
                {#if RankIcon}
                  <RankIcon class="w-4 h-4 {getRankColor(i)}" />
                {:else}
                  <span class="text-xs font-medium text-slate-500">#{i + 1}</span>
                {/if}
              </div>
              <span class="flex-1 text-sm text-slate-200 truncate group-hover:text-white transition-colors">
                {fw.device?.hostname || 'Unknown'}
              </span>
              <span class="text-sm font-bold {getProgressColor(mem)}">
                {mem.toFixed(1)}%
              </span>
            </div>
          {/each}
        </div>
      </section>
  
      <!-- Top Sessions -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 300, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-blue-500/10 rounded-xl border border-blue-500/20">
            <TrendingUp class="w-4 h-4 text-blue-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Top Session Count</h3>
        </div>
        <div class="space-y-2">
          {#each topSessionConsumers as fw, i}
            {@const sessions = fw.resources?.session_count ?? 0}
            {@const RankIcon = getRankIcon(i)}
            <div 
              class="flex items-center gap-3 p-2.5 bg-slate-800/30 hover:bg-slate-800/50 rounded-xl transition-colors group"
              in:fly={{ x: -10, duration: 300, delay: 350 + i * 40, easing: cubicOut }}
            >
              <div class="w-6 h-6 flex items-center justify-center flex-shrink-0">
                {#if RankIcon}
                  <RankIcon class="w-4 h-4 {getRankColor(i)}" />
                {:else}
                  <span class="text-xs font-medium text-slate-500">#{i + 1}</span>
                {/if}
              </div>
              <span class="flex-1 text-sm text-slate-200 truncate group-hover:text-white transition-colors">
                {fw.device?.hostname || 'Unknown'}
              </span>
              <span class="text-sm font-bold text-blue-400">
                {formatNumber(sessions)}
              </span>
            </div>
          {/each}
        </div>
      </section>
    </div>
  
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- VERSION & MODEL ANALYSIS -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
      <!-- Version Distribution -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 350, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-cyan-500/10 rounded-xl border border-cyan-500/20">
            <Shield class="w-4 h-4 text-cyan-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Version Distribution</h3>
          <span class="ml-auto px-2 py-0.5 bg-cyan-500/10 border border-cyan-500/30 text-cyan-400 text-xs rounded-full">
            {versionDiversity} versions
          </span>
        </div>
        <div class="space-y-2.5">
          {#each versionData.slice(0, 6) as item, i}
            <div 
              class="flex items-center gap-3"
              in:fly={{ x: -10, duration: 300, delay: 400 + i * 40, easing: cubicOut }}
            >
              <div class="flex items-center gap-2 w-28 flex-shrink-0">
                <span class="text-xs font-mono text-slate-200 truncate">{item.version}</span>
                {#if item === primaryVersion}
                  <span class="px-1.5 py-0.5 bg-emerald-500/20 border border-emerald-500/30 text-emerald-400 text-[9px] font-semibold rounded uppercase">
                    Primary
                  </span>
                {/if}
              </div>
              <div class="flex-1 h-1.5 bg-slate-800/50 rounded-full overflow-hidden">
                <div 
                  class="h-full bg-gradient-to-r from-cyan-500 to-cyan-400 rounded-full transition-all duration-700 ease-out"
                  style="width: {getBarWidth(item.count, fleetMetrics.total)}%"
                ></div>
              </div>
              <span class="text-sm font-semibold text-slate-200 w-8 text-right">{item.count}</span>
            </div>
          {/each}
          {#if versionData.length > 6}
            <div class="pt-2 mt-2 border-t border-slate-700/50 text-center">
              <span class="text-xs text-slate-500">+{versionData.length - 6} more versions</span>
            </div>
          {/if}
        </div>
      </section>
  
      <!-- Model Distribution -->
      <section 
        class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
        in:fly={{ y: 20, duration: 400, delay: 400, easing: cubicOut }}
      >
        <div class="flex items-center gap-3 mb-4">
          <div class="p-2 bg-violet-500/10 rounded-xl border border-violet-500/20">
            <Server class="w-4 h-4 text-violet-400" />
          </div>
          <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Model Distribution</h3>
        </div>
        <div class="space-y-2.5">
          {#each modelData.slice(0, 6) as item, i}
            <div 
              class="flex items-center gap-3"
              in:fly={{ x: -10, duration: 300, delay: 450 + i * 40, easing: cubicOut }}
            >
              <span class="text-xs text-slate-300 w-20 flex-shrink-0 truncate">{item.model}</span>
              <div class="flex-1 h-1.5 bg-slate-800/50 rounded-full overflow-hidden">
                <div 
                  class="h-full bg-gradient-to-r from-violet-500 to-violet-400 rounded-full transition-all duration-700 ease-out"
                  style="width: {getBarWidth(item.count, fleetMetrics.total)}%"
                ></div>
              </div>
              <span class="text-sm font-semibold text-slate-200 w-8 text-right">{item.count}</span>
            </div>
          {/each}
          {#if modelData.length > 6}
            <div class="pt-2 mt-2 border-t border-slate-700/50 text-center">
              <span class="text-xs text-slate-500">+{modelData.length - 6} more models</span>
            </div>
          {/if}
        </div>
      </section>
    </div>
  
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <!-- UPTIME ANALYSIS -->
    <!-- ═══════════════════════════════════════════════════════════════════════ -->
    <section 
      class="p-5 bg-slate-900/40 backdrop-blur-xl border border-slate-700/50 rounded-2xl"
      in:fly={{ y: 20, duration: 400, delay: 450, easing: cubicOut }}
    >
      <div class="flex items-center gap-3 mb-4">
        <div class="p-2 bg-emerald-500/10 rounded-xl border border-emerald-500/20">
          <Clock class="w-4 h-4 text-emerald-400" />
        </div>
        <h3 class="text-sm font-semibold text-white uppercase tracking-wide">Uptime Analysis</h3>
      </div>
      <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
        <!-- Average Uptime -->
        <div 
          class="text-center p-4 bg-slate-800/30 rounded-xl border border-slate-700/30"
          in:scale={{ duration: 300, delay: 500, easing: backOut }}
        >
          <span class="block text-3xl font-bold text-white">{formatMinutes(uptimeStats.avg)}</span>
          <span class="text-[10px] text-slate-500 uppercase tracking-wider mt-1 block">Average Uptime</span>
        </div>
        
        <!-- Longest Uptime -->
        <div 
          class="text-center p-4 bg-slate-800/30 rounded-xl border border-slate-700/30"
          in:scale={{ duration: 300, delay: 550, easing: backOut }}
        >
          <span class="block text-3xl font-bold text-emerald-400">{formatMinutes(uptimeStats.max)}</span>
          <span class="text-[10px] text-slate-500 uppercase tracking-wider mt-1 block">Longest Uptime</span>
        </div>
        
        <!-- Shortest Uptime -->
        <div 
          class="text-center p-4 bg-slate-800/30 rounded-xl border border-slate-700/30"
          in:scale={{ duration: 300, delay: 600, easing: backOut }}
        >
          <span class="block text-3xl font-bold text-slate-300">{formatMinutes(uptimeStats.min)}</span>
          <span class="text-[10px] text-slate-500 uppercase tracking-wider mt-1 block">Shortest Uptime</span>
        </div>
        
        <!-- Recent Reboots -->
        <div 
          class="text-center p-4 bg-slate-800/30 rounded-xl border border-slate-700/30"
          in:scale={{ duration: 300, delay: 650, easing: backOut }}
        >
          <span class="block text-3xl font-bold {uptimeStats.recent > 0 ? 'text-amber-400' : 'text-slate-300'}">
            {uptimeStats.recent}
          </span>
          <span class="text-[10px] text-slate-500 uppercase tracking-wider mt-1 block">Rebooted &lt;24h</span>
        </div>
      </div>
    </section>
  </div>
  
  <style>
    /* Custom animations */
    @keyframes pulse-alert {
      0%, 100% { opacity: 1; }
      50% { opacity: 0.7; }
    }
  
    .animate-pulse {
      animation: pulse-alert 2s ease-in-out infinite;
    }
  
    /* Focus styles */
    section:focus-visible {
      outline: 2px solid rgba(6, 182, 212, 0.5);
      outline-offset: 2px;
    }
  
    /* Smooth transitions */
    section {
      transition: border-color 0.2s ease, box-shadow 0.2s ease;
    }
  
    section:hover {
      border-color: rgba(100, 116, 139, 0.5);
    }
  </style>
