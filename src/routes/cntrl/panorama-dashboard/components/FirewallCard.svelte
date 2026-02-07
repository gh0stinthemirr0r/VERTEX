<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  FIREWALL CARD v5.0 - Premium Enterprise Firewall Status Card
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Enterprise-grade firewall monitoring card with multiple view modes.
  
  FEATURES:
  • Three view modes: Grid, List, Compact
  • Glassmorphism design with animated status indicators
  • Health score visualization with radial progress
  • Expandable details panel with copy-to-clipboard
  • HA state badges with visual hierarchy
  • Resource meters with threshold-based coloring
  • Responsive design with smooth transitions
  
  @version 5.0.0
-->

<script lang="ts">
  import { open } from '@tauri-apps/plugin-shell';
  import { confirm } from '@tauri-apps/plugin-dialog';
  import { fade, slide, fly, scale } from 'svelte/transition';
  import { cubicOut, backOut } from 'svelte/easing';
  import { 
    Wifi, WifiOff, Cpu, HardDrive, Server, Clock, Shield, Activity,
    ChevronDown, ExternalLink, AlertTriangle, CheckCircle, XCircle,
    Layers, Zap, Globe, Copy, Check, ChevronRight, Network, Gauge
  } from 'lucide-svelte';

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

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
  
  export let thresholds = {
    cpuWarning: 70,
    cpuCritical: 90,
    memoryWarning: 75,
    memoryCritical: 90,
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // STATE
  // ═══════════════════════════════════════════════════════════════════════════════

  let expanded = false;
  let copiedField: string | null = null;

  // ═══════════════════════════════════════════════════════════════════════════════
  // STATUS CONFIGURATION
  // ═══════════════════════════════════════════════════════════════════════════════

  const statusConfigs = {
    healthy: { 
      icon: CheckCircle,
      label: 'Healthy',
      color: '#10b981',
      gradient: 'from-emerald-500 to-emerald-400',
      glow: 'rgba(16, 185, 129, 0.3)'
    },
    warning: { 
      icon: AlertTriangle,
      label: 'Warning',
      color: '#f59e0b',
      gradient: 'from-amber-500 to-amber-400',
      glow: 'rgba(245, 158, 11, 0.3)'
    },
    critical: { 
      icon: XCircle,
      label: 'Critical',
      color: '#ef4444',
      gradient: 'from-rose-500 to-rose-400',
      glow: 'rgba(239, 68, 68, 0.3)'
    }
  };

  const haConfigs = {
    active: { 
      label: 'Active',
      color: '#10b981',
      bg: 'rgba(16, 185, 129, 0.15)'
    },
    passive: { 
      label: 'Passive',
      color: '#94a3b8',
      bg: 'rgba(148, 163, 184, 0.15)'
    }
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // COMPUTED
  // ═══════════════════════════════════════════════════════════════════════════════

  $: statusConfig = statusConfigs[firewall.status as keyof typeof statusConfigs] || statusConfigs.healthy;
  $: haConfig = firewall.device.ha_state 
    ? haConfigs[firewall.device.ha_state.toLowerCase() as keyof typeof haConfigs] 
    : null;
  $: healthScore = calculateHealthScore();
  $: cpuValue = firewall.resources.dataplane_cpu ?? firewall.resources.cpu_usage ?? 0;
  $: memoryValue = firewall.resources.memory_usage ?? 0;
  $: sessionUtilization = firewall.resources.session_max > 0 
    ? (firewall.resources.session_count / firewall.resources.session_max) * 100 
    : 0;

  // ═══════════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function calculateHealthScore(): number {
    let score = 100;
    
    // CPU impact
    if (cpuValue > thresholds.cpuCritical) score -= 30;
    else if (cpuValue > thresholds.cpuWarning) score -= 15;
    
    // Memory impact
    if (memoryValue > thresholds.memoryCritical) score -= 30;
    else if (memoryValue > thresholds.memoryWarning) score -= 15;
    
    // Session impact
    if (sessionUtilization > 90) score -= 20;
    else if (sessionUtilization > 70) score -= 10;
    
    // Connection status
    if (!firewall.device.connected) score -= 40;
    
    return Math.max(0, Math.min(100, score));
  }

  function getResourceStatus(value: number, warning: number, critical: number): 'healthy' | 'warning' | 'critical' {
    if (value >= critical) return 'critical';
    if (value >= warning) return 'warning';
    return 'healthy';
  }

  function getStatusColor(status: 'healthy' | 'warning' | 'critical'): string {
    switch (status) {
      case 'critical': return '#ef4444';
      case 'warning': return '#f59e0b';
      default: return '#10b981';
    }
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

  async function handleIpClick() {
    const url = `https://${firewall.device.ip_address}`;
    const confirmed = await confirm(
      `Open firewall management interface?\n\n${firewall.device.hostname}\n${url}`,
      { title: 'Launch Firewall', okLabel: 'Open', cancelLabel: 'Cancel' }
    );
    if (confirmed) {
      try { await open(url); } catch (e) { console.error('Failed to open URL:', e); }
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

<!-- ═══════════════════════════════════════════════════════════════════════════════ -->
<!-- GRID VIEW -->
<!-- ═══════════════════════════════════════════════════════════════════════════════ -->
{#if viewMode === 'grid'}
  <article 
    class="card grid-view"
    class:disconnected={!firewall.device.connected}
    style="--status-color: {statusConfig.color}; --status-glow: {statusConfig.glow}"
  >
    <!-- Header -->
    <header class="card-header">
      <div class="status-indicator">
        <div class="status-dot"></div>
        <div class="status-ring"></div>
      </div>
      
      <div class="device-identity">
        <h3 class="hostname">{firewall.device.hostname}</h3>
        <span class="model">{firewall.device.model}</span>
      </div>

      <div class="badges">
        {#if haConfig}
          <span class="badge ha" style="--ha-color: {haConfig.color}; --ha-bg: {haConfig.bg}">
            {haConfig.label}
          </span>
        {/if}
        <span class="badge status" style="background: {statusConfig.glow}; color: {statusConfig.color}">
          {statusConfig.label}
        </span>
      </div>
    </header>

    <!-- Health Score -->
    <div class="health-score">
      <svg class="score-ring" viewBox="0 0 80 80">
        <circle 
          cx="40" cy="40" r="34" 
          fill="none" 
          stroke="rgba(71, 85, 105, 0.2)" 
          stroke-width="6"
        />
        <circle 
          cx="40" cy="40" r="34" 
          fill="none" 
          stroke={statusConfig.color}
          stroke-width="6"
          stroke-linecap="round"
          stroke-dasharray="{healthScore * 2.136} 214"
          transform="rotate(-90 40 40)"
          style="transition: stroke-dasharray 0.5s ease"
        />
      </svg>
      <div class="score-value">
        <span class="score-number" style="color: {statusConfig.color}">{healthScore}</span>
        <span class="score-label">Score</span>
      </div>
    </div>

    <!-- Resource Meters -->
    <div class="resource-meters">
      {#if true}
        {@const cpuStatus = getResourceStatus(cpuValue, thresholds.cpuWarning, thresholds.cpuCritical)}
        {@const memStatus = getResourceStatus(memoryValue, thresholds.memoryWarning, thresholds.memoryCritical)}
        
        <div class="meter">
          <div class="meter-header">
            <span class="meter-icon"><Cpu class="w-3.5 h-3.5" /></span>
            <span class="meter-label">CPU</span>
            <span class="meter-value" style="color: {getStatusColor(cpuStatus)}">{cpuValue.toFixed(0)}%</span>
          </div>
          <div class="meter-track">
            <div class="meter-fill" style="width: {Math.min(cpuValue, 100)}%; background: {getStatusColor(cpuStatus)}"></div>
          </div>
        </div>

        <div class="meter">
          <div class="meter-header">
            <span class="meter-icon"><HardDrive class="w-3.5 h-3.5" /></span>
            <span class="meter-label">Memory</span>
            <span class="meter-value" style="color: {getStatusColor(memStatus)}">{memoryValue.toFixed(0)}%</span>
          </div>
          <div class="meter-track">
            <div class="meter-fill" style="width: {Math.min(memoryValue, 100)}%; background: {getStatusColor(memStatus)}"></div>
          </div>
        </div>
      {/if}

      <div class="meter">
        <div class="meter-header">
          <span class="meter-icon"><Layers class="w-3.5 h-3.5" /></span>
          <span class="meter-label">Sessions</span>
          <span class="meter-value">{formatNumber(firewall.resources.session_count)}</span>
        </div>
        <div class="meter-track">
          <div class="meter-fill sessions" style="width: {Math.min(sessionUtilization, 100)}%"></div>
        </div>
        <span class="meter-sub">{sessionUtilization.toFixed(0)}% of {formatNumber(firewall.resources.session_max)}</span>
      </div>
    </div>

    <!-- Quick Info -->
    <div class="quick-info">
      <div class="info-item">
        <Globe class="w-3.5 h-3.5" />
        <span>{firewall.device.ip_address}</span>
      </div>
      <div class="info-item">
        <Shield class="w-3.5 h-3.5" />
        <span>{firewall.device.sw_version}</span>
      </div>
      <div class="info-item">
        <Clock class="w-3.5 h-3.5" />
        <span>{formatUptime(firewall.device.uptime)}</span>
      </div>
    </div>

    <!-- Expandable Details -->
    <button class="expand-btn" on:click={() => expanded = !expanded}>
      <span>Details</span>
      <ChevronDown class="w-4 h-4 {expanded ? 'rotate' : ''}" />
    </button>

    {#if expanded}
      <div class="details-panel" transition:slide={{ duration: 200, easing: cubicOut }}>
        <div class="detail-row">
          <span class="detail-label">Serial</span>
          <code class="detail-value">{firewall.device.serial}</code>
        </div>
        <div class="detail-row">
          <span class="detail-label">Family</span>
          <span class="detail-value">{firewall.device.family}</span>
        </div>
        {#if firewall.device.threat_version}
          <div class="detail-row">
            <span class="detail-label">Threat DB</span>
            <span class="detail-value">{firewall.device.threat_version}</span>
          </div>
        {/if}
        {#if firewall.device.ha_peer}
          <div class="detail-row">
            <span class="detail-label">HA Peer</span>
            <code class="detail-value">{firewall.device.ha_peer}</code>
          </div>
        {/if}

        <div class="detail-actions">
          <button class="copy-btn" on:click={() => copyToClipboard(firewall.device.ip_address, 'ip')}>
            {#if copiedField === 'ip'}
              <Check class="w-3.5 h-3.5" />
            {:else}
              <Copy class="w-3.5 h-3.5" />
            {/if}
            IP
          </button>
          <button class="copy-btn" on:click={() => copyToClipboard(firewall.device.serial, 'serial')}>
            {#if copiedField === 'serial'}
              <Check class="w-3.5 h-3.5" />
            {:else}
              <Copy class="w-3.5 h-3.5" />
            {/if}
            Serial
          </button>
          <button class="launch-btn" on:click={handleIpClick}>
            <ExternalLink class="w-3.5 h-3.5" />
            Open
          </button>
        </div>
      </div>
    {/if}

    <!-- Footer -->
    <footer class="card-footer">
      <div class="connection-status" class:online={firewall.device.connected}>
        {#if firewall.device.connected}
          <Wifi class="w-3.5 h-3.5" />
          <span>Connected</span>
        {:else}
          <WifiOff class="w-3.5 h-3.5" />
          <span>Offline</span>
        {/if}
      </div>
      <span class="timestamp">
        <Clock class="w-3 h-3" />
        {new Date(firewall.last_updated).toLocaleTimeString()}
      </span>
    </footer>
  </article>

<!-- ═══════════════════════════════════════════════════════════════════════════════ -->
<!-- LIST VIEW -->
<!-- ═══════════════════════════════════════════════════════════════════════════════ -->
{:else if viewMode === 'list'}
  <article 
    class="card list-view"
    class:disconnected={!firewall.device.connected}
    style="--status-color: {statusConfig.color}"
  >
    <div class="list-content">
      <div class="list-status">
        <div class="status-dot"></div>
        <div class="connection-dot" class:online={firewall.device.connected}></div>
      </div>

      <div class="list-identity">
        <h3 class="hostname">{firewall.device.hostname}</h3>
        <span class="meta">{firewall.device.model} • {firewall.device.ip_address}</span>
      </div>

      <div class="list-metrics">
        <div class="metric">
          <Cpu class="w-4 h-4" style="color: {getStatusColor(getResourceStatus(cpuValue, thresholds.cpuWarning, thresholds.cpuCritical))}" />
          <span style="color: {getStatusColor(getResourceStatus(cpuValue, thresholds.cpuWarning, thresholds.cpuCritical))}">{cpuValue.toFixed(0)}%</span>
        </div>
        <div class="metric">
          <HardDrive class="w-4 h-4" style="color: {getStatusColor(getResourceStatus(memoryValue, thresholds.memoryWarning, thresholds.memoryCritical))}" />
          <span style="color: {getStatusColor(getResourceStatus(memoryValue, thresholds.memoryWarning, thresholds.memoryCritical))}">{memoryValue.toFixed(0)}%</span>
        </div>
        <div class="metric">
          <Layers class="w-4 h-4" />
          <span>{formatNumber(firewall.resources.session_count)}</span>
        </div>
      </div>

      <div class="list-info">
        {#if haConfig}
          <span class="badge ha" style="--ha-color: {haConfig.color}; --ha-bg: {haConfig.bg}">
            {haConfig.label}
          </span>
        {/if}
        <span class="version">{firewall.device.sw_version}</span>
        <span class="uptime">{formatUptime(firewall.device.uptime)}</span>
      </div>

      <div class="list-actions">
        <button class="action-btn" on:click={handleIpClick} title="Open management">
          <ExternalLink class="w-4 h-4" />
        </button>
        <button class="action-btn" on:click={() => expanded = !expanded} title="Details">
          <ChevronDown class="w-4 h-4 {expanded ? 'rotate' : ''}" />
        </button>
      </div>
    </div>

    {#if expanded}
      <div class="list-details" transition:slide={{ duration: 200, easing: cubicOut }}>
        <span><strong>Serial:</strong> <code>{firewall.device.serial}</code></span>
        <span><strong>Family:</strong> {firewall.device.family}</span>
        {#if firewall.device.threat_version}
          <span><strong>Threat:</strong> {firewall.device.threat_version}</span>
        {/if}
        <span><strong>Sessions:</strong> {formatNumber(firewall.resources.session_count)} / {formatNumber(firewall.resources.session_max)}</span>
        {#if firewall.device.ha_peer}
          <span><strong>HA Peer:</strong> <code>{firewall.device.ha_peer}</code></span>
        {/if}
      </div>
    {/if}
  </article>

<!-- ═══════════════════════════════════════════════════════════════════════════════ -->
<!-- COMPACT VIEW -->
<!-- ═══════════════════════════════════════════════════════════════════════════════ -->
{:else if viewMode === 'compact'}
  <div 
    class="card compact-view"
    class:disconnected={!firewall.device.connected}
    style="--status-color: {statusConfig.color}"
    on:click={handleIpClick}
    on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); handleIpClick(); } }}
    role="button"
    tabindex="0"
  >
    <div class="compact-header">
      <div class="status-dot"></div>
      <h3 class="hostname">{firewall.device.hostname}</h3>
      {#if haConfig}
        <div class="ha-dot" style="background: {haConfig.color}" title="{haConfig.label}"></div>
      {/if}
    </div>
    
    <div class="compact-meta">
      {firewall.device.model} • {firewall.device.ip_address}
    </div>
    
    <div class="compact-meters">
      <div class="mini-meter">
        <span class="mini-label">C</span>
        <div class="mini-track">
          <div class="mini-fill" style="width: {cpuValue}%; background: {getStatusColor(getResourceStatus(cpuValue, thresholds.cpuWarning, thresholds.cpuCritical))}"></div>
        </div>
        <span class="mini-value">{cpuValue.toFixed(0)}%</span>
      </div>
      <div class="mini-meter">
        <span class="mini-label">M</span>
        <div class="mini-track">
          <div class="mini-fill" style="width: {memoryValue}%; background: {getStatusColor(getResourceStatus(memoryValue, thresholds.memoryWarning, thresholds.memoryCritical))}"></div>
        </div>
        <span class="mini-value">{memoryValue.toFixed(0)}%</span>
      </div>
    </div>
  </div>
{/if}

<style>
  /* ═══════════════════════════════════════════════════════════════════════════════ */
  /* BASE CARD STYLES */
  /* ═══════════════════════════════════════════════════════════════════════════════ */
  .card {
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
    overflow: hidden;
    transition: all 0.2s ease;
  }

  .card:hover {
    border-color: rgba(71, 85, 105, 0.5);
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.3);
  }

  .card.disconnected {
    opacity: 0.6;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════ */
  /* GRID VIEW */
  /* ═══════════════════════════════════════════════════════════════════════════════ */
  .grid-view {
    display: flex;
    flex-direction: column;
  }

  .card-header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 1rem 1.25rem;
    border-bottom: 1px solid rgba(71, 85, 105, 0.2);
  }

  .status-indicator {
    position: relative;
    width: 0.75rem;
    height: 0.75rem;
  }

  .status-dot {
    position: absolute;
    inset: 0;
    background: var(--status-color);
    border-radius: 50%;
  }

  .status-ring {
    position: absolute;
    inset: -4px;
    border: 2px solid var(--status-color);
    border-radius: 50%;
    opacity: 0.3;
    animation: pulse-ring 2s ease-out infinite;
  }

  @keyframes pulse-ring {
    0% { transform: scale(1); opacity: 0.3; }
    100% { transform: scale(1.5); opacity: 0; }
  }

  .device-identity {
    flex: 1;
    min-width: 0;
  }

  .hostname {
    font-size: 0.9375rem;
    font-weight: 600;
    color: #f1f5f9;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin: 0;
  }

  .model {
    font-size: 0.6875rem;
    color: #64748b;
  }

  .badges {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .badge {
    display: inline-flex;
    align-items: center;
    padding: 0.25rem 0.5rem;
    font-size: 0.5625rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    border-radius: 0.375rem;
  }

  .badge.ha {
    background: var(--ha-bg);
    color: var(--ha-color);
    border: 1px solid var(--ha-color);
    border-opacity: 0.3;
  }

  .badge.status {
    border: 1px solid currentColor;
    border-opacity: 0.3;
  }

  /* Health Score */
  .health-score {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1.25rem;
    position: relative;
  }

  .score-ring {
    width: 80px;
    height: 80px;
  }

  .score-value {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .score-number {
    font-size: 1.5rem;
    font-weight: 700;
    line-height: 1;
  }

  .score-label {
    font-size: 0.5625rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  /* Resource Meters */
  .resource-meters {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 0 1.25rem;
  }

  .meter {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .meter-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .meter-icon {
    color: #64748b;
  }

  .meter-label {
    flex: 1;
    font-size: 0.6875rem;
    color: #94a3b8;
  }

  .meter-value {
    font-size: 0.75rem;
    font-weight: 600;
  }

  .meter-track {
    height: 0.375rem;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 9999px;
    overflow: hidden;
  }

  .meter-fill {
    height: 100%;
    border-radius: 9999px;
    transition: width 0.5s ease;
  }

  .meter-fill.sessions {
    background: #3b82f6;
  }

  .meter-sub {
    font-size: 0.5625rem;
    color: #64748b;
  }

  /* Quick Info */
  .quick-info {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    padding: 1rem 1.25rem;
    border-top: 1px solid rgba(71, 85, 105, 0.2);
    margin-top: 1rem;
  }

  .info-item {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.6875rem;
    color: #94a3b8;
  }

  .info-item :global(svg) {
    color: #64748b;
  }

  /* Expand Button */
  .expand-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.375rem;
    width: 100%;
    padding: 0.625rem;
    font-size: 0.6875rem;
    font-weight: 500;
    color: #94a3b8;
    background: transparent;
    border: none;
    border-top: 1px solid rgba(71, 85, 105, 0.2);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .expand-btn:hover {
    background: rgba(71, 85, 105, 0.1);
    color: #f1f5f9;
  }

  .expand-btn :global(svg.rotate) {
    transform: rotate(180deg);
  }

  /* Details Panel */
  .details-panel {
    padding: 1rem 1.25rem;
    background: rgba(30, 41, 59, 0.5);
    border-top: 1px solid rgba(71, 85, 105, 0.2);
  }

  .detail-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.375rem 0;
  }

  .detail-label {
    font-size: 0.6875rem;
    color: #64748b;
  }

  .detail-value {
    font-size: 0.6875rem;
    color: #94a3b8;
  }

  .detail-value code, code {
    padding: 0.125rem 0.375rem;
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.625rem;
    background: rgba(71, 85, 105, 0.3);
    border-radius: 0.25rem;
  }

  .detail-actions {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.75rem;
    padding-top: 0.75rem;
    border-top: 1px solid rgba(71, 85, 105, 0.2);
  }

  .copy-btn, .launch-btn {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.5rem 0.75rem;
    font-size: 0.625rem;
    font-weight: 500;
    color: #94a3b8;
    background: rgba(71, 85, 105, 0.2);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 0.5rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .copy-btn:hover, .launch-btn:hover {
    background: rgba(71, 85, 105, 0.3);
    color: #f1f5f9;
  }

  .launch-btn {
    color: #06b6d4;
    border-color: rgba(6, 182, 212, 0.3);
    background: rgba(6, 182, 212, 0.1);
  }

  .launch-btn:hover {
    background: rgba(6, 182, 212, 0.2);
    color: #22d3ee;
  }

  /* Footer */
  .card-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.625rem 1.25rem;
    background: rgba(15, 23, 42, 0.5);
    border-top: 1px solid rgba(71, 85, 105, 0.2);
  }

  .connection-status {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.625rem;
    color: #ef4444;
  }

  .connection-status.online {
    color: #10b981;
  }

  .timestamp {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.5625rem;
    color: #64748b;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════ */
  /* LIST VIEW */
  /* ═══════════════════════════════════════════════════════════════════════════════ */
  .list-view .list-content {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.875rem 1.25rem;
  }

  .list-status {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .list-status .status-dot {
    width: 0.5rem;
    height: 0.5rem;
    background: var(--status-color);
    border-radius: 50%;
  }

  .connection-dot {
    width: 0.375rem;
    height: 0.375rem;
    background: #ef4444;
    border-radius: 50%;
  }

  .connection-dot.online {
    background: #10b981;
  }

  .list-identity {
    flex: 1;
    min-width: 0;
  }

  .list-identity .hostname {
    font-size: 0.875rem;
  }

  .list-identity .meta {
    font-size: 0.6875rem;
    color: #64748b;
  }

  .list-metrics {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .list-metrics .metric {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.8125rem;
    font-weight: 500;
    color: #94a3b8;
  }

  .list-info {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .list-info .version {
    font-size: 0.6875rem;
    color: #64748b;
  }

  .list-info .uptime {
    font-size: 0.6875rem;
    color: #64748b;
  }

  .list-actions {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .action-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 2rem;
    height: 2rem;
    color: #64748b;
    background: rgba(71, 85, 105, 0.2);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 0.5rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .action-btn:hover {
    background: rgba(71, 85, 105, 0.3);
    color: #f1f5f9;
  }

  .action-btn :global(svg.rotate) {
    transform: rotate(180deg);
  }

  .list-details {
    display: flex;
    flex-wrap: wrap;
    gap: 1.5rem;
    padding: 0.75rem 1.25rem;
    background: rgba(30, 41, 59, 0.5);
    border-top: 1px solid rgba(71, 85, 105, 0.2);
    font-size: 0.6875rem;
    color: #94a3b8;
  }

  .list-details strong {
    color: #64748b;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════ */
  /* COMPACT VIEW */
  /* ═══════════════════════════════════════════════════════════════════════════════ */
  .compact-view {
    padding: 0.875rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .compact-view:hover {
    transform: translateY(-2px);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.3);
  }

  .compact-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.375rem;
  }

  .compact-header .status-dot {
    width: 0.375rem;
    height: 0.375rem;
    background: var(--status-color);
    border-radius: 50%;
  }

  .compact-header .hostname {
    flex: 1;
    font-size: 0.8125rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ha-dot {
    width: 0.375rem;
    height: 0.375rem;
    border-radius: 50%;
  }

  .compact-meta {
    font-size: 0.5625rem;
    color: #64748b;
    margin-bottom: 0.75rem;
  }

  .compact-meters {
    display: flex;
    gap: 0.5rem;
  }

  .mini-meter {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .mini-label {
    font-size: 0.5625rem;
    font-weight: 600;
    color: #64748b;
    width: 0.625rem;
  }

  .mini-track {
    flex: 1;
    height: 0.25rem;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 9999px;
    overflow: hidden;
  }

  .mini-fill {
    height: 100%;
    border-radius: 9999px;
    transition: width 0.3s ease;
  }

  .mini-value {
    font-size: 0.5625rem;
    color: #94a3b8;
    width: 1.75rem;
    text-align: right;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════ */
  /* FOCUS STYLES */
  /* ═══════════════════════════════════════════════════════════════════════════════ */
  .card:focus-visible,
  button:focus-visible,
  .compact-view:focus-visible {
    outline: 2px solid rgba(6, 182, 212, 0.5);
    outline-offset: 2px;
  }
</style>
