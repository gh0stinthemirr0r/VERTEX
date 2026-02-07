<script lang="ts">
  import { 
    Shield, CheckCircle, AlertTriangle, XCircle, Wifi, WifiOff,
    Cpu, HardDrive, Layers, TrendingUp, Activity, Server
  } from 'lucide-svelte';
  import { fade, fly } from 'svelte/transition';
  import { quintOut } from 'svelte/easing';

  // ═══════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════

  export let healthData: {
    total_devices: number;
    healthy_devices: number;
    warning_devices: number;
    critical_devices: number;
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
    versionDistribution: Record<string, number>;
    modelDistribution: Record<string, number>;
  } | null = null;

  // ═══════════════════════════════════════════════════════════════════════════
  // COMPUTED
  // ═══════════════════════════════════════════════════════════════════════════

  $: healthPercentage = healthData.total_devices > 0 
    ? (healthData.healthy_devices / healthData.total_devices) * 100 
    : 0;

  $: connectedPercentage = fleetMetrics 
    ? (fleetMetrics.connected / fleetMetrics.total) * 100 
    : 0;

  function getHealthGrade(percentage: number): { grade: string; color: string } {
    if (percentage >= 90) return { grade: 'A', color: '#10b981' };
    if (percentage >= 75) return { grade: 'B', color: '#22c55e' };
    if (percentage >= 60) return { grade: 'C', color: '#f59e0b' };
    if (percentage >= 40) return { grade: 'D', color: '#f97316' };
    return { grade: 'F', color: '#ef4444' };
  }

  $: healthGrade = getHealthGrade(healthPercentage);

  function formatNumber(num: number): string {
    if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
    if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
    return num.toString();
  }

  function getProgressColor(percentage: number): string {
    if (percentage >= 90) return '#ef4444';
    if (percentage >= 70) return '#f59e0b';
    return '#10b981';
  }

  const summaryCards = [
    {
      key: 'total',
      label: 'Total Devices',
      getValue: () => healthData.total_devices,
      icon: Shield,
      gradient: 'linear-gradient(135deg, #06b6d4 0%, #0891b2 100%)',
      bgColor: 'rgba(6, 182, 212, 0.1)'
    },
    {
      key: 'healthy',
      label: 'Healthy',
      getValue: () => healthData.healthy_devices,
      icon: CheckCircle,
      gradient: 'linear-gradient(135deg, #10b981 0%, #059669 100%)',
      bgColor: 'rgba(16, 185, 129, 0.1)'
    },
    {
      key: 'warning',
      label: 'Warning',
      getValue: () => healthData.warning_devices,
      icon: AlertTriangle,
      gradient: 'linear-gradient(135deg, #f59e0b 0%, #d97706 100%)',
      bgColor: 'rgba(245, 158, 11, 0.1)'
    },
    {
      key: 'critical',
      label: 'Critical',
      getValue: () => healthData.critical_devices,
      icon: XCircle,
      gradient: 'linear-gradient(135deg, #ef4444 0%, #dc2626 100%)',
      bgColor: 'rgba(239, 68, 68, 0.1)'
    }
  ];
</script>

<div class="health-summary">
  <!-- ═══════════════════════════════════════════════════════════════════════ -->
  <!-- PRIMARY METRICS ROW -->
  <!-- ═══════════════════════════════════════════════════════════════════════ -->
  <div class="primary-row">
    <!-- Health Score Card -->
    <div class="health-score-card" in:fly={{ y: 20, duration: 400, easing: quintOut }}>
      <div class="score-visual">
        <svg class="score-ring" viewBox="0 0 120 120">
          <circle 
            class="ring-bg" 
            cx="60" cy="60" r="52" 
            fill="none" 
            stroke="rgba(71, 85, 105, 0.3)" 
            stroke-width="8"
          />
          <circle 
            class="ring-progress" 
            cx="60" cy="60" r="52" 
            fill="none" 
            stroke={healthGrade.color}
            stroke-width="8"
            stroke-linecap="round"
            stroke-dasharray={`${healthPercentage * 3.27} 327`}
            transform="rotate(-90 60 60)"
          />
        </svg>
        <div class="score-content">
          <span class="grade" style="color: {healthGrade.color}">{healthGrade.grade}</span>
          <span class="percentage">{healthPercentage.toFixed(0)}%</span>
        </div>
      </div>
      <div class="score-details">
        <h3>Fleet Health</h3>
        <p>Overall health status based on device metrics</p>
        <div class="score-breakdown">
          <div class="breakdown-item healthy">
            <CheckCircle class="w-4 h-4" />
            <span>{healthData.healthy_devices}</span>
          </div>
          <div class="breakdown-item warning">
            <AlertTriangle class="w-4 h-4" />
            <span>{healthData.warning_devices}</span>
          </div>
          <div class="breakdown-item critical">
            <XCircle class="w-4 h-4" />
            <span>{healthData.critical_devices}</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Summary Cards -->
    <div class="summary-cards">
      {#each summaryCards as card, index}
        <div 
          class="summary-card"
          style="--card-gradient: {card.gradient}; --card-bg: {card.bgColor}"
          in:fly={{ y: 20, duration: 400, delay: 100 + (index * 50), easing: quintOut }}
        >
          <div class="card-icon">
            <svelte:component this={card.icon} class="w-5 h-5" />
          </div>
          <div class="card-content">
            <span class="card-value">{card.getValue()}</span>
            <span class="card-label">{card.label}</span>
          </div>
        </div>
      {/each}
    </div>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════ -->
  <!-- FLEET METRICS ROW -->
  <!-- ═══════════════════════════════════════════════════════════════════════ -->
  {#if fleetMetrics}
    <div class="metrics-row" in:fly={{ y: 20, duration: 400, delay: 300, easing: quintOut }}>
      <!-- Connection Status -->
      <div class="metric-panel connection-panel">
        <div class="panel-header">
          <Wifi class="w-4 h-4" />
          <span>Connectivity</span>
        </div>
        <div class="connection-visual">
          <div class="connection-bar">
            <div 
              class="bar-connected" 
              style="width: {connectedPercentage}%"
            ></div>
          </div>
          <div class="connection-stats">
            <div class="stat connected">
              <span class="stat-value">{fleetMetrics.connected}</span>
              <span class="stat-label">Online</span>
            </div>
            <div class="stat disconnected">
              <span class="stat-value">{fleetMetrics.disconnected}</span>
              <span class="stat-label">Offline</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Resource Utilization -->
      <div class="metric-panel resource-panel">
        <div class="panel-header">
          <Activity class="w-4 h-4" />
          <span>Fleet Utilization</span>
        </div>
        <div class="resource-grid">
          <div class="resource-item">
            <div class="resource-header">
              <Cpu class="w-4 h-4" />
              <span>Avg CPU</span>
            </div>
            <div class="resource-value" style="color: {getProgressColor(fleetMetrics.avgCpu)}">
              {fleetMetrics.avgCpu.toFixed(1)}%
            </div>
            <div class="resource-bar">
              <div 
                class="bar-fill" 
                style="width: {fleetMetrics.avgCpu}%; background: {getProgressColor(fleetMetrics.avgCpu)}"
              ></div>
            </div>
          </div>

          <div class="resource-item">
            <div class="resource-header">
              <HardDrive class="w-4 h-4" />
              <span>Avg Memory</span>
            </div>
            <div class="resource-value" style="color: {getProgressColor(fleetMetrics.avgMemory)}">
              {fleetMetrics.avgMemory.toFixed(1)}%
            </div>
            <div class="resource-bar">
              <div 
                class="bar-fill" 
                style="width: {fleetMetrics.avgMemory}%; background: {getProgressColor(fleetMetrics.avgMemory)}"
              ></div>
            </div>
          </div>

          <div class="resource-item">
            <div class="resource-header">
              <Layers class="w-4 h-4" />
              <span>Sessions</span>
            </div>
            <div class="resource-value" style="color: {getProgressColor(fleetMetrics.sessionUtilization)}">
              {formatNumber(fleetMetrics.totalSessions)}
            </div>
            <div class="resource-bar">
              <div 
                class="bar-fill" 
                style="width: {fleetMetrics.sessionUtilization}%; background: {getProgressColor(fleetMetrics.sessionUtilization)}"
              ></div>
            </div>
            <span class="resource-sub">{fleetMetrics.sessionUtilization.toFixed(1)}% of {formatNumber(fleetMetrics.maxSessions)}</span>
          </div>
        </div>
      </div>

      <!-- HA Distribution -->
      <div class="metric-panel ha-panel">
        <div class="panel-header">
          <Server class="w-4 h-4" />
          <span>HA Distribution</span>
        </div>
        <div class="ha-visual">
          <div class="ha-chart">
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
      </div>
    </div>
  {/if}
</div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* BASE */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .health-summary {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* PRIMARY ROW */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .primary-row {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 1.5rem;
  }

  /* Health Score Card */
  .health-score-card {
    display: flex;
    align-items: center;
    gap: 1.5rem;
    padding: 1.5rem;
    background: rgba(17, 24, 39, 0.7);
    border: 1px solid rgba(75, 85, 99, 0.4);
    border-radius: 1.25rem;
  }

  .score-visual {
    position: relative;
    width: 120px;
    height: 120px;
    flex-shrink: 0;
  }

  .score-ring {
    width: 100%;
    height: 100%;
    transform: scaleX(-1);
  }

  .ring-progress {
    transition: stroke-dasharray 0.5s ease;
  }

  .score-content {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    text-align: center;
  }

  .grade {
    display: block;
    font-size: 2.5rem;
    font-weight: 700;
    line-height: 1;
  }

  .percentage {
    display: block;
    font-size: 0.75rem;
    color: #94a3b8;
    margin-top: 0.25rem;
  }

  .score-details h3 {
    font-size: 1rem;
    font-weight: 600;
    color: white;
    margin: 0 0 0.25rem;
  }

  .score-details p {
    font-size: 0.75rem;
    color: #64748b;
    margin: 0 0 1rem;
  }

  .score-breakdown {
    display: flex;
    gap: 1rem;
  }

  .breakdown-item {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.875rem;
    font-weight: 600;
  }

  .breakdown-item.healthy { color: #10b981; }
  .breakdown-item.warning { color: #f59e0b; }
  .breakdown-item.critical { color: #ef4444; }

  /* Summary Cards */
  .summary-cards {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1rem;
  }

  .summary-card {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1.25rem;
    background: rgba(17, 24, 39, 0.7);
    border: 1px solid rgba(75, 85, 99, 0.4);
    border-radius: 1rem;
    transition: all 0.2s ease;
  }

  .summary-card:hover {
    transform: translateY(-2px);
    border-color: rgba(100, 116, 139, 0.6);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
  }

  .card-icon {
    width: 3rem;
    height: 3rem;
    border-radius: 0.75rem;
    display: flex;
    align-items: center;
    justify-content: center;
    color: white;
    background: var(--card-gradient);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
  }

  .card-content {
    display: flex;
    flex-direction: column;
  }

  .card-value {
    font-size: 1.75rem;
    font-weight: 700;
    color: white;
    line-height: 1;
  }

  .card-label {
    font-size: 0.75rem;
    color: #94a3b8;
    margin-top: 0.25rem;
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* METRICS ROW */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  .metrics-row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
  }

  .metric-panel {
    padding: 1.25rem;
    background: rgba(17, 24, 39, 0.7);
    border: 1px solid rgba(75, 85, 99, 0.4);
    border-radius: 1rem;
  }

  .panel-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.75rem;
    font-weight: 600;
    color: #94a3b8;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-bottom: 1rem;
  }

  /* Connection Panel */
  .connection-visual {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .connection-bar {
    height: 8px;
    background: rgba(239, 68, 68, 0.3);
    border-radius: 4px;
    overflow: hidden;
  }

  .bar-connected {
    height: 100%;
    background: linear-gradient(90deg, #10b981 0%, #059669 100%);
    border-radius: 4px;
    transition: width 0.5s ease;
  }

  .connection-stats {
    display: flex;
    justify-content: space-between;
  }

  .stat {
    display: flex;
    flex-direction: column;
  }

  .stat-value {
    font-size: 1.25rem;
    font-weight: 700;
    line-height: 1;
  }

  .stat.connected .stat-value { color: #10b981; }
  .stat.disconnected .stat-value { color: #ef4444; }

  .stat-label {
    font-size: 0.625rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-top: 0.25rem;
  }

  /* Resource Panel */
  .resource-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
  }

  .resource-item {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }

  .resource-header {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.625rem;
    color: #94a3b8;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .resource-value {
    font-size: 1.25rem;
    font-weight: 700;
    line-height: 1;
  }

  .resource-bar {
    height: 4px;
    background: rgba(71, 85, 105, 0.3);
    border-radius: 2px;
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 2px;
    transition: width 0.5s ease;
  }

  .resource-sub {
    font-size: 0.625rem;
    color: #64748b;
  }

  /* HA Panel */
  .ha-visual {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .ha-chart {
    display: flex;
    height: 8px;
    border-radius: 4px;
    overflow: hidden;
    gap: 2px;
  }

  .ha-segment {
    transition: flex 0.5s ease;
  }

  .ha-segment.active {
    background: linear-gradient(90deg, #10b981 0%, #059669 100%);
  }

  .ha-segment.passive {
    background: linear-gradient(90deg, #94a3b8 0%, #64748b 100%);
  }

  .ha-segment.standalone {
    background: linear-gradient(90deg, #3b82f6 0%, #2563eb 100%);
  }

  .ha-legend {
    display: flex;
    justify-content: space-between;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .legend-dot {
    width: 8px;
    height: 8px;
    border-radius: 2px;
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
    color: #e2e8f0;
  }

  /* ═══════════════════════════════════════════════════════════════════════════ */
  /* RESPONSIVE */
  /* ═══════════════════════════════════════════════════════════════════════════ */

  @media (max-width: 1200px) {
    .primary-row {
      grid-template-columns: 1fr;
    }

    .summary-cards {
      grid-template-columns: repeat(2, 1fr);
    }

    .metrics-row {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 768px) {
    .health-score-card {
      flex-direction: column;
      text-align: center;
    }

    .score-breakdown {
      justify-content: center;
    }

    .summary-cards {
      grid-template-columns: 1fr;
    }

    .resource-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
