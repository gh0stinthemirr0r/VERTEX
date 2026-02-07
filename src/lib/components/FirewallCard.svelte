<!--
  =============================================================================
  FirewallCard v4.0 - Premium Firewall Status Card
  =============================================================================
  
  Enterprise-grade firewall monitoring card with multiple view modes.
  
  Premium Features:
  - Three view modes: Grid, List, Compact
  - Glassmorphism card with backdrop blur
  - Animated status indicators with glow effects
  - Gradient progress bars for resource metrics
  - Health score visualization
  - Expandable details panel
  - Copy-to-clipboard actions
  - HA state badges
  - Responsive design
  
  @version 4.0.0
-->

<script lang="ts">
    import { open } from '@tauri-apps/plugin-shell';
    import { confirm } from '@tauri-apps/plugin-dialog';
    import { fade, slide, fly } from 'svelte/transition';
    import { cubicOut, backOut } from 'svelte/easing';
    import { 
      Wifi, WifiOff, Cpu, HardDrive, Server, Clock, Shield, Activity,
      ChevronDown, ExternalLink, AlertTriangle, CheckCircle, XCircle,
      Layers, Zap, Globe, Lock, Copy, Check, ChevronRight, 
      Gauge, Network, MonitorCheck
    } from 'lucide-svelte';
  
    // =========================================================================
    // Props
    // =========================================================================
  
    export let firewall: {
      device: {
        hostname: string;
        model: string;
        family: string;
        ip_address: string;
        connected: boolean;
        sw_version: string;
        uptime: string;
        serial: string;
        ha_state?: string;
        ha_peer?: string;
        ha_peer_serial?: string;
        cert_expiry?: string;
        app_version?: string;
        threat_version?: string;
        url_filtering_version?: string;
        gp_client_version?: string;
        operational_mode?: string;
        high_speed_mode?: boolean;
        multi_vsys?: boolean;
      };
      resources: {
        cpu_usage: number;
        memory_usage: number;
        memory_total: number;
        session_count: number;
        session_max: number;
        disk_usage?: number;
        dataplane_cpu?: number;
        management_cpu?: number;
        disk_total?: number;
        disk_free?: number;
        packet_rate?: number;
        flow_rate?: number;
      };
      status: string;
      last_updated: string;
    };
  
    export let viewMode: 'grid' | 'list' | 'compact' = 'grid';
  
    // =========================================================================
    // State
    // =========================================================================
  
    let expanded = false;
    let copiedField: string | null = null;
  
    // =========================================================================
    // Status Configuration
    // =========================================================================
  
    const statusConfigs = {
      healthy: { 
        icon: CheckCircle,
        label: 'Healthy',
        color: 'text-emerald-400',
        bg: 'bg-emerald-500/10',
        border: 'border-emerald-500/30',
        glow: 'shadow-emerald-500/20',
        gradient: 'from-emerald-500 to-emerald-400',
        dot: 'bg-emerald-400'
      },
      warning: { 
        icon: AlertTriangle,
        label: 'Warning',
        color: 'text-amber-400',
        bg: 'bg-amber-500/10',
        border: 'border-amber-500/30',
        glow: 'shadow-amber-500/20',
        gradient: 'from-amber-500 to-amber-400',
        dot: 'bg-amber-400'
      },
      critical: { 
        icon: XCircle,
        label: 'Critical',
        color: 'text-rose-400',
        bg: 'bg-rose-500/10',
        border: 'border-rose-500/30',
        glow: 'shadow-rose-500/20',
        gradient: 'from-rose-500 to-rose-400',
        dot: 'bg-rose-400'
      }
    };
  
    const haConfigs = {
      active: { 
        label: 'Active',
        color: 'text-emerald-400',
        bg: 'bg-emerald-500/15',
        border: 'border-emerald-500/30',
        dot: 'bg-emerald-400'
      },
      passive: { 
        label: 'Passive',
        color: 'text-slate-400',
        bg: 'bg-slate-500/15',
        border: 'border-slate-500/30',
        dot: 'bg-slate-400'
      }
    };
  
    // =========================================================================
    // Computed
    // =========================================================================
  
    $: statusConfig = statusConfigs[firewall.status as keyof typeof statusConfigs] || statusConfigs.healthy;
    $: haConfig = firewall.device.ha_state 
      ? haConfigs[firewall.device.ha_state.toLowerCase() as keyof typeof haConfigs] 
      : null;
    $: healthScore = calculateHealthScore();
    $: cpuValue = firewall.resources.dataplane_cpu ?? firewall.resources.cpu_usage ?? 0;
    $: sessionUtilization = firewall.resources.session_max > 0 
      ? (firewall.resources.session_count / firewall.resources.session_max) * 100 
      : 0;
  
    // =========================================================================
    // Helpers
    // =========================================================================
  
    function formatBytes(bytes: number): string {
      if (bytes === 0) return '0 B';
      const k = 1024;
      const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
      const i = Math.floor(Math.log(bytes) / Math.log(k));
      return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
    }
  
    function formatNumber(num: number): string {
      if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
      if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
      return num.toString();
    }
  
    function formatUptime(uptime: string): string {
      if (!uptime) return 'N/A';
      return uptime
        .replace(/ days?/, 'd')
        .replace(/ hours?/, 'h')
        .replace(/ minutes?/, 'm')
        .replace(/:(\d+):(\d+)/, (_, h, m) => `${h}h ${m}m`);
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
  
    function getProgressBg(percentage: number): string {
      if (percentage >= 90) return 'bg-rose-500/20';
      if (percentage >= 70) return 'bg-amber-500/20';
      return 'bg-emerald-500/20';
    }
  
    function calculateHealthScore(): number {
      const cpu = firewall.resources.dataplane_cpu ?? firewall.resources.cpu_usage ?? 0;
      const memory = firewall.resources.memory_usage ?? 0;
      const disk = firewall.resources.disk_usage ?? 0;
      const sessionUtil = firewall.resources.session_max > 0 
        ? (firewall.resources.session_count / firewall.resources.session_max) * 100 
        : 0;
      
      const avgUtilization = (cpu * 0.35) + (memory * 0.35) + (disk * 0.15) + (sessionUtil * 0.15);
      return Math.max(0, Math.min(100, 100 - avgUtilization));
    }
  
    function getHealthColor(score: number): string {
      if (score >= 80) return 'text-emerald-400';
      if (score >= 60) return 'text-amber-400';
      return 'text-rose-400';
    }
  
    async function handleIpClick(event?: MouseEvent) {
      if (event) {
        event.preventDefault();
        event.stopPropagation();
      }
      const ip = firewall.device.ip_address;
      if (!ip) return;
      
      const url = `https://${ip}`;
      
      // Check if running in Tauri environment
      const isTauri = typeof window !== 'undefined' && 
                     typeof (window as any).__TAURI__ !== 'undefined';
      
      if (isTauri) {
        // Use Tauri APIs for desktop app
        const confirmed = await confirm(
          `Open firewall management interface?\n\n${firewall.device.hostname}\n${url}`,
          { title: 'Launch Firewall', okLabel: 'Open', cancelLabel: 'Cancel' }
        );
        
        if (confirmed) {
          try {
            await open(url);
          } catch (error) {
            console.error('Failed to open URL:', error);
          }
        }
      } else {
        // Web mode - open directly without confirmation
        window.open(url, '_blank');
      }
    }
  
    async function copyToClipboard(text: string, field: string) {
      try {
        await navigator.clipboard.writeText(text);
        copiedField = field;
        setTimeout(() => copiedField = null, 2000);
      } catch (e) {
        console.error('Failed to copy:', e);
      }
    }
  </script>
  
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- GRID VIEW -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  {#if viewMode === 'grid'}
    <article 
      class="group relative bg-slate-900/60 backdrop-blur-xl border border-slate-700/50 rounded-2xl overflow-hidden transition-all duration-300 hover:border-slate-600/50 hover:shadow-xl hover:shadow-black/20 hover:-translate-y-1"
      class:opacity-60={!firewall.device.connected}
    >
      <!-- Status Accent Border -->
      <div class="absolute left-0 top-0 bottom-0 w-1 bg-gradient-to-b {statusConfig.gradient}"></div>
  
      <!-- Header -->
      <header class="p-5 pb-4 bg-gradient-to-b from-slate-800/30 to-transparent border-b border-slate-700/30">
        <div class="flex items-start justify-between gap-4 mb-3">
          <!-- Device Identity -->
          <div class="flex-1 min-w-0">
            <h3 class="text-lg font-semibold text-white truncate mb-1">{firewall.device.hostname}</h3>
            <div class="flex items-center gap-2 text-xs text-slate-400">
              <span class="font-medium">{firewall.device.model}</span>
              <span class="text-slate-600">•</span>
              <span>{firewall.device.family}</span>
            </div>
          </div>
          
          <!-- Status Badges -->
          <div class="flex items-center gap-2 flex-shrink-0">
            {#if haConfig}
              <span class="px-2 py-1 text-[10px] font-semibold uppercase tracking-wide rounded-full {haConfig.bg} {haConfig.color} {haConfig.border} border">
                {haConfig.label}
              </span>
            {/if}
            <div class="relative">
              <div class="absolute -inset-1 bg-gradient-to-r {statusConfig.gradient} rounded-xl blur opacity-40"></div>
              <div class="relative w-8 h-8 rounded-xl bg-gradient-to-br {statusConfig.gradient} flex items-center justify-center shadow-lg">
                <svelte:component this={statusConfig.icon} class="w-4 h-4 text-white" />
              </div>
            </div>
          </div>
        </div>
        
        <!-- IP Address -->
        <button 
          class="flex items-center gap-1.5 text-sm font-mono text-cyan-400 hover:text-cyan-300 transition-colors group/ip"
          on:click={handleIpClick}
          title="Open management interface"
        >
          {firewall.device.ip_address}
          <ExternalLink class="w-3 h-3 opacity-0 group-hover/ip:opacity-100 transition-opacity" />
        </button>
      </header>
  
      <!-- Connection & Health Row -->
      <div class="flex items-center justify-between px-5 py-3 bg-slate-800/20">
        <!-- Connection Status -->
        <div class="flex items-center gap-2">
          <div class="relative">
            {#if firewall.device.connected}
              <div class="absolute inset-0 bg-emerald-400 rounded-full animate-ping opacity-30"></div>
              <Wifi class="relative w-4 h-4 text-emerald-400" />
            {:else}
              <WifiOff class="w-4 h-4 text-rose-400" />
            {/if}
          </div>
          <span class="text-sm {firewall.device.connected ? 'text-emerald-400' : 'text-rose-400'}">
            {firewall.device.connected ? 'Connected' : 'Disconnected'}
          </span>
        </div>
        
        <!-- Health Score -->
        <div class="flex items-center gap-2">
          <Gauge class="w-4 h-4 text-slate-500" />
          <span class="text-lg font-bold {getHealthColor(healthScore)}">{healthScore.toFixed(0)}</span>
          <span class="text-xs text-slate-500">Health</span>
        </div>
      </div>
  
      <!-- Resource Metrics -->
      <div class="p-5 pt-4 grid grid-cols-2 gap-3">
        <!-- CPU -->
        <div class="p-3 bg-slate-800/30 rounded-xl border border-slate-700/30">
          <div class="flex items-center gap-2 mb-2">
            <div class="p-1.5 rounded-lg {getProgressBg(cpuValue)}">
              <Cpu class="w-3.5 h-3.5 {getProgressColor(cpuValue)}" />
            </div>
            <span class="text-xs text-slate-400">CPU</span>
            <span class="ml-auto text-sm font-bold {getProgressColor(cpuValue)}">{cpuValue.toFixed(1)}%</span>
          </div>
          <div class="h-1.5 bg-slate-700/50 rounded-full overflow-hidden">
            <div 
              class="h-full bg-gradient-to-r {getProgressGradient(cpuValue)} rounded-full transition-all duration-500"
              style="width: {Math.min(cpuValue, 100)}%"
            ></div>
          </div>
        </div>
  
        <!-- Memory -->
        <div class="p-3 bg-slate-800/30 rounded-xl border border-slate-700/30">
          <div class="flex items-center gap-2 mb-2">
            <div class="p-1.5 rounded-lg {getProgressBg(firewall.resources.memory_usage)}">
              <HardDrive class="w-3.5 h-3.5 {getProgressColor(firewall.resources.memory_usage)}" />
            </div>
            <span class="text-xs text-slate-400">Memory</span>
            <span class="ml-auto text-sm font-bold {getProgressColor(firewall.resources.memory_usage)}">{firewall.resources.memory_usage.toFixed(1)}%</span>
          </div>
          <div class="h-1.5 bg-slate-700/50 rounded-full overflow-hidden">
            <div 
              class="h-full bg-gradient-to-r {getProgressGradient(firewall.resources.memory_usage)} rounded-full transition-all duration-500"
              style="width: {Math.min(firewall.resources.memory_usage, 100)}%"
            ></div>
          </div>
          {#if firewall.resources.memory_total > 0}
            <div class="mt-1.5 text-[10px] text-slate-500">
              {formatBytes(firewall.resources.memory_usage * firewall.resources.memory_total / 100)} / {formatBytes(firewall.resources.memory_total)}
            </div>
          {/if}
        </div>
  
        <!-- Sessions -->
        <div class="p-3 bg-slate-800/30 rounded-xl border border-slate-700/30">
          <div class="flex items-center gap-2 mb-2">
            <div class="p-1.5 rounded-lg {getProgressBg(sessionUtilization)}">
              <Layers class="w-3.5 h-3.5 {getProgressColor(sessionUtilization)}" />
            </div>
            <span class="text-xs text-slate-400">Sessions</span>
            <span class="ml-auto text-sm font-bold {getProgressColor(sessionUtilization)}">{formatNumber(firewall.resources.session_count)}</span>
          </div>
          <div class="h-1.5 bg-slate-700/50 rounded-full overflow-hidden">
            <div 
              class="h-full bg-gradient-to-r {getProgressGradient(sessionUtilization)} rounded-full transition-all duration-500"
              style="width: {Math.min(sessionUtilization, 100)}%"
            ></div>
          </div>
          <div class="mt-1.5 text-[10px] text-slate-500">
            {sessionUtilization.toFixed(1)}% of {formatNumber(firewall.resources.session_max)}
          </div>
        </div>
  
        <!-- Disk (if available) -->
        {#if firewall.resources.disk_usage != null && firewall.resources.disk_usage > 0}
          <div class="p-3 bg-slate-800/30 rounded-xl border border-slate-700/30">
            <div class="flex items-center gap-2 mb-2">
              <div class="p-1.5 rounded-lg {getProgressBg(firewall.resources.disk_usage)}">
                <Server class="w-3.5 h-3.5 {getProgressColor(firewall.resources.disk_usage)}" />
              </div>
              <span class="text-xs text-slate-400">Disk</span>
              <span class="ml-auto text-sm font-bold {getProgressColor(firewall.resources.disk_usage)}">{firewall.resources.disk_usage.toFixed(1)}%</span>
            </div>
            <div class="h-1.5 bg-slate-700/50 rounded-full overflow-hidden">
              <div 
                class="h-full bg-gradient-to-r {getProgressGradient(firewall.resources.disk_usage)} rounded-full transition-all duration-500"
                style="width: {Math.min(firewall.resources.disk_usage, 100)}%"
              ></div>
            </div>
          </div>
        {/if}
      </div>
  
      <!-- Quick Info -->
      <div class="px-5 pb-4 grid grid-cols-2 gap-x-4 gap-y-2">
        <div class="flex items-center justify-between">
          <span class="text-xs text-slate-500">Version</span>
          <span class="text-xs font-medium text-slate-300">{firewall.device.sw_version}</span>
        </div>
        <div class="flex items-center justify-between">
          <span class="text-xs text-slate-500">Uptime</span>
          <span class="text-xs font-medium text-slate-300">{formatUptime(firewall.device.uptime)}</span>
        </div>
        {#if firewall.device.ha_state || firewall.device.ha_peer || firewall.device.ha_peer_serial}
          <div class="flex items-center justify-between">
            <span class="text-xs text-slate-500">HA State</span>
            <span class="text-xs font-medium {firewall.device.ha_state === 'Active' ? 'text-emerald-400' : firewall.device.ha_state === 'Passive' ? 'text-slate-400' : 'text-amber-400'}">
              {firewall.device.ha_state || (firewall.device.ha_peer || firewall.device.ha_peer_serial ? 'HA (Unknown)' : 'N/A')}
            </span>
          </div>
        {/if}
        {#if firewall.device.threat_version}
          <div class="flex items-center justify-between">
            <span class="text-xs text-slate-500">Threat DB</span>
            <span class="text-xs font-medium text-slate-300">{firewall.device.threat_version}</span>
          </div>
        {/if}
        <div class="flex items-center justify-between">
          <span class="text-xs text-slate-500">Serial</span>
          <span class="text-xs font-mono text-slate-300">{firewall.device.serial}</span>
        </div>
      </div>
  
      <!-- Expand Trigger -->
      <button 
        class="w-full flex items-center justify-center gap-2 py-3 text-xs text-slate-400 hover:text-white hover:bg-slate-800/30 border-t border-slate-700/30 transition-colors"
        on:click={() => expanded = !expanded}
      >
        <span>{expanded ? 'Hide Details' : 'Show Details'}</span>
        <ChevronDown class="w-4 h-4 transition-transform duration-200 {expanded ? 'rotate-180' : ''}" />
      </button>
  
      <!-- Expanded Details -->
      {#if expanded}
        <div 
          class="px-5 pb-5 bg-slate-800/20 border-t border-slate-700/30"
          transition:slide={{ duration: 200, easing: cubicOut }}
        >
          <div class="pt-4 grid grid-cols-2 gap-3">
            {#if firewall.device.ha_peer}
              <div class="text-xs">
                <span class="text-slate-500">HA Peer</span>
                <span class="block font-mono text-slate-300 mt-0.5">{firewall.device.ha_peer}</span>
              </div>
            {/if}
            {#if firewall.device.operational_mode}
              <div class="text-xs">
                <span class="text-slate-500">Op Mode</span>
                <span class="block text-slate-300 mt-0.5">{firewall.device.operational_mode}</span>
              </div>
            {/if}
            {#if firewall.device.app_version}
              <div class="text-xs">
                <span class="text-slate-500">App Version</span>
                <span class="block text-slate-300 mt-0.5">{firewall.device.app_version}</span>
              </div>
            {/if}
            {#if firewall.device.url_filtering_version}
              <div class="text-xs">
                <span class="text-slate-500">URL Filter</span>
                <span class="block text-slate-300 mt-0.5">{firewall.device.url_filtering_version}</span>
              </div>
            {/if}
            {#if firewall.device.gp_client_version}
              <div class="text-xs">
                <span class="text-slate-500">GP Client</span>
                <span class="block text-slate-300 mt-0.5">{firewall.device.gp_client_version}</span>
              </div>
            {/if}
            {#if firewall.device.cert_expiry}
              <div class="text-xs">
                <span class="text-slate-500">Cert Expiry</span>
                <span class="block text-slate-300 mt-0.5">{firewall.device.cert_expiry}</span>
              </div>
            {/if}
            {#if firewall.resources.dataplane_cpu != null}
              <div class="text-xs">
                <span class="text-slate-500">DP CPU</span>
                <span class="block text-slate-300 mt-0.5">{firewall.resources.dataplane_cpu.toFixed(1)}%</span>
              </div>
            {/if}
            {#if firewall.resources.management_cpu != null}
              <div class="text-xs">
                <span class="text-slate-500">Mgmt CPU</span>
                <span class="block text-slate-300 mt-0.5">{firewall.resources.management_cpu.toFixed(1)}%</span>
              </div>
            {/if}
          </div>
  
          <!-- Copy Actions -->
          <div class="flex items-center gap-2 mt-4 pt-4 border-t border-slate-700/30">
            <button 
              class="flex items-center gap-1.5 px-3 py-1.5 text-xs text-slate-400 hover:text-white bg-slate-700/30 hover:bg-slate-700/50 border border-slate-600/30 rounded-lg transition-colors"
              on:click={() => copyToClipboard(firewall.device.ip_address, 'ip')}
            >
              {#if copiedField === 'ip'}
                <Check class="w-3 h-3 text-emerald-400" />
              {:else}
                <Copy class="w-3 h-3" />
              {/if}
              IP
            </button>
            <button 
              class="flex items-center gap-1.5 px-3 py-1.5 text-xs text-slate-400 hover:text-white bg-slate-700/30 hover:bg-slate-700/50 border border-slate-600/30 rounded-lg transition-colors"
              on:click={() => copyToClipboard(firewall.device.serial, 'serial')}
            >
              {#if copiedField === 'serial'}
                <Check class="w-3 h-3 text-emerald-400" />
              {:else}
                <Copy class="w-3 h-3" />
              {/if}
              Serial
            </button>
            <button 
              class="flex items-center gap-1.5 px-3 py-1.5 text-xs text-slate-400 hover:text-white bg-slate-700/30 hover:bg-slate-700/50 border border-slate-600/30 rounded-lg transition-colors"
              on:click={() => copyToClipboard(firewall.device.hostname, 'hostname')}
            >
              {#if copiedField === 'hostname'}
                <Check class="w-3 h-3 text-emerald-400" />
              {:else}
                <Copy class="w-3 h-3" />
              {/if}
              Hostname
            </button>
          </div>
        </div>
      {/if}
  
      <!-- Footer -->
      <footer class="px-5 py-2.5 bg-slate-900/50 border-t border-slate-700/30">
        <span class="flex items-center gap-1.5 text-[10px] text-slate-500">
          <Clock class="w-3 h-3" />
          {new Date(firewall.last_updated).toLocaleTimeString()}
        </span>
      </footer>
    </article>
  
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- LIST VIEW -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  {:else if viewMode === 'list'}
    <article 
      class="group bg-slate-900/60 backdrop-blur-xl border border-slate-700/50 rounded-xl overflow-hidden transition-all duration-200 hover:border-slate-600/50"
      class:opacity-60={!firewall.device.connected}
    >
      <div class="flex items-center gap-4 p-4">
        <!-- Status & Connection -->
        <div class="flex items-center gap-3 flex-1 min-w-0">
          <div class="flex items-center gap-2">
            <div class="w-2 h-2 rounded-full {statusConfig.dot}"></div>
            <div class="w-1.5 h-1.5 rounded-full {firewall.device.connected ? 'bg-emerald-400' : 'bg-rose-400'}"></div>
          </div>
          <div class="min-w-0">
            <h3 class="text-sm font-semibold text-white truncate">{firewall.device.hostname}</h3>
            <span class="text-xs text-slate-400">{firewall.device.model} • {firewall.device.ip_address}</span>
          </div>
        </div>
  
        <!-- Mini Metrics -->
        <div class="flex items-center gap-4">
          <div class="flex items-center gap-1.5">
            <Cpu class="w-4 h-4 {getProgressColor(cpuValue)}" />
            <span class="text-sm font-medium text-slate-200">{cpuValue.toFixed(0)}%</span>
          </div>
          <div class="flex items-center gap-1.5">
            <HardDrive class="w-4 h-4 {getProgressColor(firewall.resources.memory_usage)}" />
            <span class="text-sm font-medium text-slate-200">{firewall.resources.memory_usage.toFixed(0)}%</span>
          </div>
          <div class="flex items-center gap-1.5">
            <Layers class="w-4 h-4 text-blue-400" />
            <span class="text-sm font-medium text-slate-200">{formatNumber(firewall.resources.session_count)}</span>
          </div>
        </div>
  
        <!-- Info -->
        <div class="flex items-center gap-3">
          {#if haConfig}
            <span class="px-2 py-0.5 text-[10px] font-semibold uppercase rounded-full {haConfig.bg} {haConfig.color} {haConfig.border} border">
              {haConfig.label}
            </span>
          {:else if firewall.device.ha_peer || firewall.device.ha_peer_serial}
            <span class="px-2 py-0.5 text-[10px] font-semibold uppercase rounded-full bg-amber-500/15 text-amber-400 border border-amber-500/30">
              HA
            </span>
          {/if}
          <span class="text-xs text-slate-400">{firewall.device.sw_version}</span>
          <span class="text-xs text-slate-500">{formatUptime(firewall.device.uptime)}</span>
        </div>
  
        <!-- Actions -->
        <div class="flex items-center gap-2">
          <button 
            class="w-8 h-8 flex items-center justify-center text-slate-400 hover:text-white bg-slate-800/50 hover:bg-slate-700/50 border border-slate-700/50 rounded-lg transition-colors"
            on:click={handleIpClick}
            title="Open management"
          >
            <ExternalLink class="w-4 h-4" />
          </button>
          <button 
            class="w-8 h-8 flex items-center justify-center text-slate-400 hover:text-white bg-slate-800/50 hover:bg-slate-700/50 border border-slate-700/50 rounded-lg transition-colors"
            on:click={() => expanded = !expanded}
            title="Details"
          >
            <ChevronDown class="w-4 h-4 transition-transform {expanded ? 'rotate-180' : ''}" />
          </button>
        </div>
      </div>
  
      {#if expanded}
        <div 
          class="px-4 py-3 bg-slate-800/30 border-t border-slate-700/30 flex flex-wrap gap-x-6 gap-y-2"
          transition:slide={{ duration: 150, easing: cubicOut }}
        >
          <span class="text-xs text-slate-400"><span class="text-slate-500">Serial:</span> <code class="px-1.5 py-0.5 bg-slate-700/50 rounded font-mono text-slate-300">{firewall.device.serial}</code></span>
          <span class="text-xs text-slate-400"><span class="text-slate-500">Family:</span> {firewall.device.family}</span>
          {#if firewall.device.ha_state || firewall.device.ha_peer || firewall.device.ha_peer_serial}
            <span class="text-xs text-slate-400">
              <span class="text-slate-500">HA State:</span> 
              <span class="{firewall.device.ha_state === 'Active' ? 'text-emerald-400' : firewall.device.ha_state === 'Passive' ? 'text-slate-400' : 'text-amber-400'}">
                {firewall.device.ha_state || (firewall.device.ha_peer || firewall.device.ha_peer_serial ? 'HA (Unknown)' : 'N/A')}
              </span>
            </span>
          {/if}
          {#if firewall.device.threat_version}
            <span class="text-xs text-slate-400"><span class="text-slate-500">Threat:</span> {firewall.device.threat_version}</span>
          {/if}
          <span class="text-xs text-slate-400"><span class="text-slate-500">Sessions:</span> {formatNumber(firewall.resources.session_count)} / {formatNumber(firewall.resources.session_max)}</span>
          {#if firewall.device.ha_peer || firewall.device.ha_peer_serial}
            <span class="text-xs text-slate-400">
              <span class="text-slate-500">HA Peer:</span> 
              <code class="px-1.5 py-0.5 bg-slate-700/50 rounded font-mono text-slate-300">
                {firewall.device.ha_peer || firewall.device.ha_peer_serial}
              </code>
            </span>
          {/if}
        </div>
      {/if}
    </article>
  
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- COMPACT VIEW -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  {:else if viewMode === 'compact'}
    <div 
      class="group p-3 bg-slate-900/60 backdrop-blur-xl border border-slate-700/50 rounded-xl cursor-pointer transition-all duration-200 hover:border-slate-600/50 hover:-translate-y-0.5"
      class:opacity-60={!firewall.device.connected}
      on:click={handleIpClick}
      on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); handleIpClick(); } }}
      role="button"
      tabindex="0"
    >
      <!-- Header -->
      <div class="flex items-center gap-2 mb-2">
        <div class="w-1.5 h-1.5 rounded-full {statusConfig.dot}"></div>
        <h3 class="flex-1 text-sm font-medium text-white truncate">{firewall.device.hostname}</h3>
        {#if haConfig}
          <div class="w-1.5 h-1.5 rounded-full {haConfig.dot}" title="{haConfig.label}"></div>
        {/if}
      </div>
      
      <!-- Meta -->
      <div class="text-[10px] text-slate-500 mb-2.5">
        {firewall.device.model} <span class="mx-1 opacity-50">•</span> {firewall.device.ip_address}
      </div>
      
      <!-- Mini Metrics -->
      <div class="flex gap-2">
        <div class="flex-1 flex items-center gap-1.5">
          <span class="text-[9px] font-semibold text-slate-500 w-2.5">C</span>
          <div class="flex-1 h-1 bg-slate-700/50 rounded-full overflow-hidden">
            <div class="h-full bg-gradient-to-r {getProgressGradient(cpuValue)} rounded-full" style="width: {cpuValue}%"></div>
          </div>
          <span class="text-[10px] text-slate-400 w-7 text-right">{cpuValue.toFixed(0)}%</span>
        </div>
        <div class="flex-1 flex items-center gap-1.5">
          <span class="text-[9px] font-semibold text-slate-500 w-2.5">M</span>
          <div class="flex-1 h-1 bg-slate-700/50 rounded-full overflow-hidden">
            <div class="h-full bg-gradient-to-r {getProgressGradient(firewall.resources.memory_usage)} rounded-full" style="width: {firewall.resources.memory_usage}%"></div>
          </div>
          <span class="text-[10px] text-slate-400 w-7 text-right">{firewall.resources.memory_usage.toFixed(0)}%</span>
        </div>
      </div>
    </div>
  {/if}
  
  <style>
    /* Focus styles */
    article:focus-visible, div[role="button"]:focus-visible, button:focus-visible {
      outline: 2px solid rgba(6, 182, 212, 0.5);
      outline-offset: 2px;
    }
  
    /* Connection pulse animation */
    @keyframes ping {
      75%, 100% {
        transform: scale(2);
        opacity: 0;
      }
    }
  
    .animate-ping {
      animation: ping 1.5s cubic-bezier(0, 0, 0.2, 1) infinite;
    }
  </style>