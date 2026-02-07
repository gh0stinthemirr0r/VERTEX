<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  HEALTH SUMMARY v5.0 - Fleet Health Overview
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Visual summary of fleet health status with ring chart, connectivity bar,
  resource utilization grid, and HA distribution.
  
  FEATURES:
  • Interactive health ring with animated segments
  • Connectivity status bar
  • Resource utilization metrics
  • HA distribution visualization
  • Trend indicators
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, scale } from 'svelte/transition';
  import { quintOut, cubicOut, backOut } from 'svelte/easing';
  import { tweened } from 'svelte/motion';
  import { 
    Activity, Shield, Wifi, WifiOff, Server, Cpu, HardDrive,
    Layers, TrendingUp, TrendingDown, Minus, CheckCircle,
    AlertTriangle, XCircle, Zap, Clock
  } from 'lucide-svelte';

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let healthData: {
    total: number;
    healthy: number;
    warning: number;
    critical: number;
  };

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
  };

  export let thresholds = {
    cpuWarning: 70,
    cpuCritical: 90,
    memoryWarning: 75,
    memoryCritical: 90,
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // COMPUTED
  // ═══════════════════════════════════════════════════════════════════════════════

  $: healthPercentage = healthData.total > 0 
    ? Math.round((healthData.healthy / healthData.total) * 100) 
    : 100;

  $: overallStatus = healthData.critical > 0 
    ? 'critical' 
    : healthData.warning > 0 
      ? 'warning' 
      : 'healthy';

  $: connectivityPercentage = fleetMetrics.total > 0
    ? Math.round((fleetMetrics.connected / fleetMetrics.total) * 100)
    : 100;

  // Animated values
  const animatedHealth = tweened(0, { duration: 800, easing: cubicOut });
  $: animatedHealth.set(healthPercentage);

  // Ring calculations
  $: ringSegments = calculateRingSegments();

  function calculateRingSegments() {
    const total = healthData.total || 1;
    const circumference = 2 * Math.PI * 85; // radius = 85
    
    const healthyPct = healthData.healthy / total;
    const warningPct = healthData.warning / total;
    const criticalPct = healthData.critical / total;
    
    let offset = 0;
    const segments = [];
    
    if (healthData.healthy > 0) {
      segments.push({
        color: '#10b981',
        dasharray: `${healthyPct * circumference} ${circumference}`,
        offset: offset,
        label: 'Healthy',
        count: healthData.healthy,
        pct: healthyPct
      });
      offset -= healthyPct * circumference;
    }
    
    if (healthData.warning > 0) {
      segments.push({
        color: '#f59e0b',
        dasharray: `${warningPct * circumference} ${circumference}`,
        offset: offset,
        label: 'Warning',
        count: healthData.warning,
        pct: warningPct
      });
      offset -= warningPct * circumference;
    }
    
    if (healthData.critical > 0) {
      segments.push({
        color: '#ef4444',
        dasharray: `${criticalPct * circumference} ${circumference}`,
        offset: offset,
        label: 'Critical',
        count: healthData.critical,
        pct: criticalPct
      });
    }
    
    return segments;
  }

  // ═══════════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function getResourceStatus(value: number, warningThreshold: number, criticalThreshold: number): 'healthy' | 'warning' | 'critical' {
    if (value >= criticalThreshold) return 'critical';
    if (value >= warningThreshold) return 'warning';
    return 'healthy';
  }

  function getStatusColor(status: string): string {
    switch (status) {
      case 'healthy': return '#10b981';
      case 'warning': return '#f59e0b';
      case 'critical': return '#ef4444';
      default: return '#64748b';
    }
  }

  function formatNumber(num: number): string {
    if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
    if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
    return num.toString();
  }
</script>

<div class="health-summary" in:fade={{ duration: 300 }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- FLEET HEALTH RING -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel ring-panel" in:fly={{ y: 20, duration: 400, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Shield class="w-4 h-4" />
        <span>Fleet Health</span>
      </div>
      <div class="status-badge {overallStatus}">
        {#if overallStatus === 'healthy'}
          <CheckCircle class="w-3.5 h-3.5" />
        {:else if overallStatus === 'warning'}
          <AlertTriangle class="w-3.5 h-3.5" />
        {:else}
          <XCircle class="w-3.5 h-3.5" />
        {/if}
        <span>{overallStatus === 'healthy' ? 'All Systems Normal' : overallStatus === 'warning' ? 'Warnings Detected' : 'Critical Issues'}</span>
      </div>
    </div>

    <div class="ring-content">
      <div class="ring-visual">
        <svg class="health-ring" viewBox="0 0 200 200">
          <!-- Background ring -->
          <circle 
            cx="100" cy="100" r="85" 
            fill="none" 
            stroke="rgba(71, 85, 105, 0.2)" 
            stroke-width="14"
          />
          
          <!-- Health segments -->
          {#each ringSegments as segment, i}
            <circle 
              cx="100" cy="100" r="85" 
              fill="none" 
              stroke={segment.color}
              stroke-width="14"
              stroke-linecap="round"
              stroke-dasharray={segment.dasharray}
              stroke-dashoffset={segment.offset}
              transform="rotate(-90 100 100)"
              class="ring-segment"
              style="--delay: {i * 100}ms"
            />
          {/each}

          <!-- Inner glow effect -->
          <circle 
            cx="100" cy="100" r="70" 
            fill="url(#healthGradient)"
            opacity="0.1"
          />

          <defs>
            <radialGradient id="healthGradient" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color={getStatusColor(overallStatus)} />
              <stop offset="100%" stop-color="transparent" />
            </radialGradient>
          </defs>
        </svg>

        <div class="ring-center">
          <span class="health-percentage" style="color: {getStatusColor(overallStatus)}">{$animatedHealth.toFixed(0)}%</span>
          <span class="health-label">Healthy</span>
          <span class="device-count">{healthData.total} devices</span>
        </div>
      </div>

      <div class="ring-legend">
        <div class="legend-item healthy">
          <span class="legend-dot"></span>
          <span class="legend-label">Healthy</span>
          <span class="legend-value">{healthData.healthy}</span>
        </div>
        <div class="legend-item warning">
          <span class="legend-dot"></span>
          <span class="legend-label">Warning</span>
          <span class="legend-value">{healthData.warning}</span>
        </div>
        <div class="legend-item critical">
          <span class="legend-dot"></span>
          <span class="legend-label">Critical</span>
          <span class="legend-value">{healthData.critical}</span>
        </div>
      </div>
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- CONNECTIVITY STATUS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel connectivity-panel" in:fly={{ y: 20, duration: 400, delay: 100, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Wifi class="w-4 h-4" />
        <span>Connectivity</span>
      </div>
      <span class="connectivity-pct">{connectivityPercentage}% Online</span>
    </div>

    <div class="connectivity-content">
      <div class="connectivity-bar">
        <div 
          class="bar-fill connected" 
          style="width: {(fleetMetrics.connected / Math.max(fleetMetrics.total, 1)) * 100}%"
        ></div>
        <div 
          class="bar-fill disconnected" 
          style="width: {(fleetMetrics.disconnected / Math.max(fleetMetrics.total, 1)) * 100}%"
        ></div>
      </div>

      <div class="connectivity-stats">
        <div class="stat connected">
          <Wifi class="w-4 h-4" />
          <span class="stat-value">{fleetMetrics.connected}</span>
          <span class="stat-label">Connected</span>
        </div>
        <div class="stat disconnected">
          <WifiOff class="w-4 h-4" />
          <span class="stat-value">{fleetMetrics.disconnected}</span>
          <span class="stat-label">Disconnected</span>
        </div>
      </div>
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- RESOURCE UTILIZATION -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel resources-panel" in:fly={{ y: 20, duration: 400, delay: 200, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Activity class="w-4 h-4" />
        <span>Resource Utilization</span>
      </div>
    </div>

    <div class="resources-grid">
      <!-- CPU -->
      {#if true}
        {@const cpuStatus = getResourceStatus(fleetMetrics.avgCpu, thresholds.cpuWarning, thresholds.cpuCritical)}
        <div class="resource-card" in:scale={{ duration: 300, delay: 250, easing: backOut }}>
        <div class="resource-icon cpu">
          <Cpu class="w-5 h-5" />
        </div>
        <div class="resource-info">
          <span class="resource-label">Avg CPU</span>
          <span class="resource-value" style="color: {getStatusColor(cpuStatus)}">{fleetMetrics.avgCpu.toFixed(1)}%</span>
        </div>
        <div class="resource-meter">
          <div 
            class="meter-fill" 
            style="width: {fleetMetrics.avgCpu}%; background: {getStatusColor(cpuStatus)}"
          ></div>
        </div>
      </div>
      {/if}

      <!-- Memory -->
      {#if true}
        {@const memStatus = getResourceStatus(fleetMetrics.avgMemory, thresholds.memoryWarning, thresholds.memoryCritical)}
        <div class="resource-card" in:scale={{ duration: 300, delay: 300, easing: backOut }}>
        <div class="resource-icon memory">
          <HardDrive class="w-5 h-5" />
        </div>
        <div class="resource-info">
          <span class="resource-label">Avg Memory</span>
          <span class="resource-value" style="color: {getStatusColor(memStatus)}">{fleetMetrics.avgMemory.toFixed(1)}%</span>
        </div>
        <div class="resource-meter">
          <div 
            class="meter-fill" 
            style="width: {fleetMetrics.avgMemory}%; background: {getStatusColor(memStatus)}"
          ></div>
        </div>
      </div>
      {/if}

      <!-- Sessions -->
      {#if true}
        {@const sessionStatus = getResourceStatus(fleetMetrics.sessionUtilization, 70, 85)}
        <div class="resource-card" in:scale={{ duration: 300, delay: 350, easing: backOut }}>
        <div class="resource-icon sessions">
          <Layers class="w-5 h-5" />
        </div>
        <div class="resource-info">
          <span class="resource-label">Sessions</span>
          <span class="resource-value" style="color: {getStatusColor(sessionStatus)}">{formatNumber(fleetMetrics.totalSessions)}</span>
        </div>
        <div class="resource-meter">
          <div 
            class="meter-fill" 
            style="width: {fleetMetrics.sessionUtilization}%; background: {getStatusColor(sessionStatus)}"
          ></div>
        </div>
        <span class="resource-sub">{fleetMetrics.sessionUtilization.toFixed(0)}% utilized</span>
      </div>
      {/if}
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- HA DISTRIBUTION -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel ha-panel" in:fly={{ y: 20, duration: 400, delay: 300, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Server class="w-4 h-4" />
        <span>HA Distribution</span>
      </div>
    </div>

    <div class="ha-content">
      <div class="ha-bar-container">
        <div class="ha-bar">
          {#if fleetMetrics.haActive > 0}
            <div 
              class="ha-segment active"
              style="flex: {fleetMetrics.haActive}"
              title="{fleetMetrics.haActive} Active"
            >
              <span class="segment-label">{fleetMetrics.haActive}</span>
            </div>
          {/if}
          {#if fleetMetrics.haPassive > 0}
            <div 
              class="ha-segment passive"
              style="flex: {fleetMetrics.haPassive}"
              title="{fleetMetrics.haPassive} Passive"
            >
              <span class="segment-label">{fleetMetrics.haPassive}</span>
            </div>
          {/if}
          {#if fleetMetrics.standalone > 0}
            <div 
              class="ha-segment standalone"
              style="flex: {fleetMetrics.standalone}"
              title="{fleetMetrics.standalone} Standalone"
            >
              <span class="segment-label">{fleetMetrics.standalone}</span>
            </div>
          {/if}
        </div>
      </div>

      <div class="ha-legend">
        <div class="ha-legend-item">
          <span class="ha-dot active"></span>
          <span class="ha-name">Active</span>
          <span class="ha-value">{fleetMetrics.haActive}</span>
        </div>
        <div class="ha-legend-item">
          <span class="ha-dot passive"></span>
          <span class="ha-name">Passive</span>
          <span class="ha-value">{fleetMetrics.haPassive}</span>
        </div>
        <div class="ha-legend-item">
          <span class="ha-dot standalone"></span>
          <span class="ha-name">Standalone</span>
          <span class="ha-value">{fleetMetrics.standalone}</span>
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .health-summary {
    display: grid;
    grid-template-columns: 1fr 1fr;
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

  /* Status Badge */
  .status-badge {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.375rem 0.75rem;
    font-size: 0.6875rem;
    font-weight: 500;
    border-radius: 9999px;
  }

  .status-badge.healthy {
    color: #10b981;
    background: rgba(16, 185, 129, 0.15);
    border: 1px solid rgba(16, 185, 129, 0.3);
  }

  .status-badge.warning {
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.15);
    border: 1px solid rgba(245, 158, 11, 0.3);
  }

  .status-badge.critical {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.15);
    border: 1px solid rgba(239, 68, 68, 0.3);
  }

  /* Ring Panel */
  .ring-panel {
    grid-column: span 2;
  }

  .ring-content {
    display: flex;
    align-items: center;
    gap: 3rem;
    padding: 2rem;
  }

  .ring-visual {
    position: relative;
    flex-shrink: 0;
  }

  .health-ring {
    width: 200px;
    height: 200px;
  }

  .ring-segment {
    animation: ringFadeIn 0.8s ease forwards;
    animation-delay: var(--delay);
    opacity: 0;
  }

  @keyframes ringFadeIn {
    from { opacity: 0; stroke-dashoffset: 534; }
    to { opacity: 1; }
  }

  .ring-center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }

  .health-percentage {
    font-size: 2.5rem;
    font-weight: 800;
    line-height: 1;
  }

  .health-label {
    font-size: 0.75rem;
    color: #94a3b8;
    margin-top: 0.25rem;
  }

  .device-count {
    font-size: 0.625rem;
    color: #64748b;
    margin-top: 0.125rem;
  }

  .ring-legend {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    background: rgba(30, 41, 59, 0.5);
    border-radius: 0.5rem;
  }

  .legend-dot {
    width: 0.75rem;
    height: 0.75rem;
    border-radius: 0.25rem;
  }

  .legend-item.healthy .legend-dot { background: #10b981; }
  .legend-item.warning .legend-dot { background: #f59e0b; }
  .legend-item.critical .legend-dot { background: #ef4444; }

  .legend-label {
    flex: 1;
    font-size: 0.875rem;
    color: #e2e8f0;
  }

  .legend-value {
    font-size: 1.25rem;
    font-weight: 700;
    color: #f1f5f9;
  }

  /* Connectivity Panel */
  .connectivity-pct {
    font-size: 0.75rem;
    font-weight: 600;
    color: #10b981;
  }

  .connectivity-content {
    padding: 1.25rem;
  }

  .connectivity-bar {
    display: flex;
    height: 0.75rem;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 9999px;
    overflow: hidden;
    margin-bottom: 1rem;
  }

  .bar-fill {
    transition: width 0.5s ease;
  }

  .bar-fill.connected {
    background: linear-gradient(90deg, #10b981, #34d399);
  }

  .bar-fill.disconnected {
    background: linear-gradient(90deg, #ef4444, #f87171);
  }

  .connectivity-stats {
    display: flex;
    gap: 1.5rem;
  }

  .stat {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .stat.connected { color: #10b981; }
  .stat.disconnected { color: #ef4444; }

  .stat-value {
    font-size: 1.25rem;
    font-weight: 700;
    color: #f1f5f9;
  }

  .stat-label {
    font-size: 0.6875rem;
    color: #64748b;
  }

  /* Resources Panel */
  .resources-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
    padding: 1.25rem;
  }

  .resource-card {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 1rem;
    background: rgba(30, 41, 59, 0.5);
    border-radius: 0.75rem;
  }

  .resource-icon {
    width: 2.5rem;
    height: 2.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.625rem;
  }

  .resource-icon.cpu { background: rgba(6, 182, 212, 0.15); color: #06b6d4; }
  .resource-icon.memory { background: rgba(139, 92, 246, 0.15); color: #8b5cf6; }
  .resource-icon.sessions { background: rgba(59, 130, 246, 0.15); color: #3b82f6; }

  .resource-info {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }

  .resource-label {
    font-size: 0.6875rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .resource-value {
    font-size: 1.25rem;
    font-weight: 700;
  }

  .resource-meter {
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

  .resource-sub {
    font-size: 0.5625rem;
    color: #64748b;
    text-align: right;
  }

  /* HA Panel */
  .ha-content {
    padding: 1.25rem;
  }

  .ha-bar-container {
    margin-bottom: 1rem;
  }

  .ha-bar {
    display: flex;
    height: 2.5rem;
    border-radius: 0.5rem;
    overflow: hidden;
    gap: 2px;
  }

  .ha-segment {
    display: flex;
    align-items: center;
    justify-content: center;
    transition: flex 0.5s ease;
  }

  .ha-segment.active { background: linear-gradient(135deg, #10b981, #34d399); }
  .ha-segment.passive { background: linear-gradient(135deg, #94a3b8, #cbd5e1); }
  .ha-segment.standalone { background: linear-gradient(135deg, #3b82f6, #60a5fa); }

  .segment-label {
    font-size: 0.8125rem;
    font-weight: 700;
    color: white;
    text-shadow: 0 1px 2px rgba(0, 0, 0, 0.2);
  }

  .ha-legend {
    display: flex;
    justify-content: center;
    gap: 2rem;
  }

  .ha-legend-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .ha-dot {
    width: 0.625rem;
    height: 0.625rem;
    border-radius: 0.125rem;
  }

  .ha-dot.active { background: #10b981; }
  .ha-dot.passive { background: #94a3b8; }
  .ha-dot.standalone { background: #3b82f6; }

  .ha-name {
    font-size: 0.75rem;
    color: #94a3b8;
  }

  .ha-value {
    font-size: 0.875rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  /* Responsive */
  @media (max-width: 1024px) {
    .health-summary {
      grid-template-columns: 1fr;
    }

    .ring-panel {
      grid-column: span 1;
    }

    .ring-content {
      flex-direction: column;
      gap: 2rem;
    }

    .ring-legend {
      width: 100%;
    }

    .resources-grid {
      grid-template-columns: 1fr;
    }
  }
</style>