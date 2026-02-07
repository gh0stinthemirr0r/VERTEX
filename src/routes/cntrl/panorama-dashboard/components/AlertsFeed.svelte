<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  ALERTS FEED v5.0 - Real-time Alert Notifications
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Live feed of fleet alerts with filtering, acknowledgment, and severity indicators.
  
  FEATURES:
  • Real-time alert streaming
  • Severity-based filtering
  • Alert acknowledgment
  • Auto-dismiss for info alerts
  • Sound notifications (optional)
  • Alert grouping by device
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, slide } from 'svelte/transition';
  import { quintOut, cubicOut } from 'svelte/easing';
  import { flip } from 'svelte/animate';
  import { createEventDispatcher, onMount, onDestroy } from 'svelte';
  import { 
    Bell, BellOff, AlertTriangle, AlertCircle, Info, XCircle,
    CheckCircle, X, Filter, Volume2, VolumeX, Clock, Server,
    Cpu, HardDrive, Wifi, WifiOff, Shield, Key, RefreshCw,
    ChevronDown, ChevronUp, MoreHorizontal
  } from 'lucide-svelte';

  const dispatch = createEventDispatcher();

  // ═══════════════════════════════════════════════════════════════════════════════
  // TYPES
  // ═══════════════════════════════════════════════════════════════════════════════

  interface Alert {
    id: string;
    severity: 'critical' | 'warning' | 'info';
    category: 'resource' | 'connectivity' | 'security' | 'certificate' | 'content' | 'system';
    title: string;
    message: string;
    device?: string;
    deviceIp?: string;
    timestamp: Date;
    acknowledged: boolean;
    autoExpire?: boolean;
  }

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let alerts: Alert[] = [];
  export let maxAlerts = 50;
  export let soundEnabled = false;
  export let autoAcknowledge = false;

  // ═══════════════════════════════════════════════════════════════════════════════
  // STATE
  // ═══════════════════════════════════════════════════════════════════════════════

  let filterSeverity: 'all' | 'critical' | 'warning' | 'info' = 'all';
  let filterCategory: string = 'all';
  let showAcknowledged = false;
  let expanded = true;
  let selectedAlert: Alert | null = null;

  // Sample alerts for demo
  let localAlerts: Alert[] = alerts.length > 0 ? alerts : [
    {
      id: '1',
      severity: 'critical',
      category: 'resource',
      title: 'High CPU Usage',
      message: 'CPU utilization exceeded 95% threshold',
      device: 'PA-FW-EDGE-01',
      deviceIp: '10.1.1.1',
      timestamp: new Date(Date.now() - 120000),
      acknowledged: false,
    },
    {
      id: '2',
      severity: 'warning',
      category: 'connectivity',
      title: 'Device Disconnected',
      message: 'Lost connection to managed firewall',
      device: 'PA-FW-DC-02',
      deviceIp: '10.1.2.1',
      timestamp: new Date(Date.now() - 300000),
      acknowledged: false,
    },
    {
      id: '3',
      severity: 'warning',
      category: 'certificate',
      title: 'Certificate Expiring',
      message: 'Device certificate expires in 14 days',
      device: 'PA-FW-BRANCH-03',
      deviceIp: '10.1.3.1',
      timestamp: new Date(Date.now() - 600000),
      acknowledged: true,
    },
    {
      id: '4',
      severity: 'info',
      category: 'content',
      title: 'Content Update Available',
      message: 'New threat signatures available (v8765-1234)',
      timestamp: new Date(Date.now() - 900000),
      acknowledged: false,
      autoExpire: true,
    },
  ];

  // ═══════════════════════════════════════════════════════════════════════════════
  // COMPUTED
  // ═══════════════════════════════════════════════════════════════════════════════

  $: filteredAlerts = localAlerts
    .filter(alert => {
      if (filterSeverity !== 'all' && alert.severity !== filterSeverity) return false;
      if (filterCategory !== 'all' && alert.category !== filterCategory) return false;
      if (!showAcknowledged && alert.acknowledged) return false;
      return true;
    })
    .sort((a, b) => {
      // Sort by severity first, then by timestamp
      const severityOrder = { critical: 0, warning: 1, info: 2 };
      if (severityOrder[a.severity] !== severityOrder[b.severity]) {
        return severityOrder[a.severity] - severityOrder[b.severity];
      }
      return b.timestamp.getTime() - a.timestamp.getTime();
    })
    .slice(0, maxAlerts);

  $: alertCounts = {
    total: localAlerts.filter(a => !a.acknowledged).length,
    critical: localAlerts.filter(a => a.severity === 'critical' && !a.acknowledged).length,
    warning: localAlerts.filter(a => a.severity === 'warning' && !a.acknowledged).length,
    info: localAlerts.filter(a => a.severity === 'info' && !a.acknowledged).length,
  };

  $: categories = [...new Set(localAlerts.map(a => a.category))];

  // ═══════════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function getSeverityConfig(severity: string) {
    switch (severity) {
      case 'critical':
        return { 
          icon: XCircle, 
          color: '#ef4444', 
          bg: 'rgba(239, 68, 68, 0.1)', 
          border: 'rgba(239, 68, 68, 0.3)',
          label: 'Critical'
        };
      case 'warning':
        return { 
          icon: AlertTriangle, 
          color: '#f59e0b', 
          bg: 'rgba(245, 158, 11, 0.1)', 
          border: 'rgba(245, 158, 11, 0.3)',
          label: 'Warning'
        };
      default:
        return { 
          icon: Info, 
          color: '#3b82f6', 
          bg: 'rgba(59, 130, 246, 0.1)', 
          border: 'rgba(59, 130, 246, 0.3)',
          label: 'Info'
        };
    }
  }

  function getCategoryIcon(category: string) {
    switch (category) {
      case 'resource': return Cpu;
      case 'connectivity': return Wifi;
      case 'security': return Shield;
      case 'certificate': return Key;
      case 'content': return RefreshCw;
      default: return AlertCircle;
    }
  }

  function formatTime(date: Date): string {
    const now = new Date();
    const diff = Math.floor((now.getTime() - date.getTime()) / 1000);
    
    if (diff < 60) return 'Just now';
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
    return date.toLocaleDateString();
  }

  // ═══════════════════════════════════════════════════════════════════════════════
  // HANDLERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function acknowledgeAlert(alertId: string) {
    localAlerts = localAlerts.map(alert => 
      alert.id === alertId ? { ...alert, acknowledged: true } : alert
    );
    dispatch('acknowledge', { alertId });
  }

  function dismissAlert(alertId: string) {
    localAlerts = localAlerts.filter(alert => alert.id !== alertId);
    dispatch('dismiss', { alertId });
  }

  function acknowledgeAll() {
    localAlerts = localAlerts.map(alert => ({ ...alert, acknowledged: true }));
    dispatch('acknowledgeAll');
  }

  function toggleSound() {
    soundEnabled = !soundEnabled;
  }

  function selectAlert(alert: Alert) {
    selectedAlert = selectedAlert?.id === alert.id ? null : alert;
  }
</script>

<div class="alerts-feed" in:fade={{ duration: 300 }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- HEADER -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="feed-header" in:fly={{ y: -10, duration: 400, easing: quintOut }}>
    <div class="header-left">
      <button class="toggle-btn" on:click={() => expanded = !expanded}>
        {#if expanded}
          <ChevronUp class="w-4 h-4" />
        {:else}
          <ChevronDown class="w-4 h-4" />
        {/if}
      </button>
      <div class="header-title">
        <Bell class="w-4 h-4" />
        <span>Alerts</span>
        {#if alertCounts.total > 0}
          <span class="alert-count">{alertCounts.total}</span>
        {/if}
      </div>
    </div>

    <div class="header-controls">
      <!-- Severity Pills -->
      <div class="severity-pills">
        {#if alertCounts.critical > 0}
          <button 
            class="severity-pill critical" 
            class:active={filterSeverity === 'critical'}
            on:click={() => filterSeverity = filterSeverity === 'critical' ? 'all' : 'critical'}
          >
            <XCircle class="w-3 h-3" />
            {alertCounts.critical}
          </button>
        {/if}
        {#if alertCounts.warning > 0}
          <button 
            class="severity-pill warning"
            class:active={filterSeverity === 'warning'}
            on:click={() => filterSeverity = filterSeverity === 'warning' ? 'all' : 'warning'}
          >
            <AlertTriangle class="w-3 h-3" />
            {alertCounts.warning}
          </button>
        {/if}
        {#if alertCounts.info > 0}
          <button 
            class="severity-pill info"
            class:active={filterSeverity === 'info'}
            on:click={() => filterSeverity = filterSeverity === 'info' ? 'all' : 'info'}
          >
            <Info class="w-3 h-3" />
            {alertCounts.info}
          </button>
        {/if}
      </div>

      <!-- Controls -->
      <button class="control-btn" on:click={toggleSound} title={soundEnabled ? 'Mute' : 'Unmute'}>
        {#if soundEnabled}
          <Volume2 class="w-4 h-4" />
        {:else}
          <VolumeX class="w-4 h-4" />
        {/if}
      </button>

      {#if alertCounts.total > 0}
        <button class="ack-all-btn" on:click={acknowledgeAll}>
          <CheckCircle class="w-3.5 h-3.5" />
          <span>Ack All</span>
        </button>
      {/if}
    </div>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- ALERTS LIST -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  {#if expanded}
    <div class="alerts-container" transition:slide={{ duration: 200, easing: cubicOut }}>
      {#if filteredAlerts.length > 0}
        <div class="alerts-list">
          {#each filteredAlerts as alert (alert.id)}
            {@const config = getSeverityConfig(alert.severity)}
            {@const CategoryIcon = getCategoryIcon(alert.category)}
            <div 
              class="alert-item"
              class:acknowledged={alert.acknowledged}
              class:selected={selectedAlert?.id === alert.id}
              style="--alert-color: {config.color}; --alert-bg: {config.bg}; --alert-border: {config.border}"
              animate:flip={{ duration: 200 }}
              in:fly={{ x: -20, duration: 300, easing: cubicOut }}
              out:fade={{ duration: 150 }}
            >
              <button class="alert-content" on:click={() => selectAlert(alert)}>
                <div class="alert-icon">
                  <svelte:component this={config.icon} class="w-4 h-4" />
                </div>

                <div class="alert-body">
                  <div class="alert-header">
                    <span class="alert-title">{alert.title}</span>
                    <span class="alert-time">
                      <Clock class="w-3 h-3" />
                      {formatTime(alert.timestamp)}
                    </span>
                  </div>
                  
                  {#if alert.device}
                    <div class="alert-device">
                      <Server class="w-3 h-3" />
                      <span>{alert.device}</span>
                      {#if alert.deviceIp}
                        <span class="device-ip">{alert.deviceIp}</span>
                      {/if}
                    </div>
                  {/if}

                  {#if selectedAlert?.id === alert.id}
                    <p class="alert-message" transition:slide={{ duration: 150 }}>
                      {alert.message}
                    </p>
                  {/if}
                </div>

                <div class="alert-category">
                  <svelte:component this={CategoryIcon} class="w-3.5 h-3.5" />
                </div>
              </button>

              <div class="alert-actions">
                {#if !alert.acknowledged}
                  <button 
                    class="action-btn ack" 
                    on:click|stopPropagation={() => acknowledgeAlert(alert.id)}
                    title="Acknowledge"
                  >
                    <CheckCircle class="w-3.5 h-3.5" />
                  </button>
                {/if}
                <button 
                  class="action-btn dismiss" 
                  on:click|stopPropagation={() => dismissAlert(alert.id)}
                  title="Dismiss"
                >
                  <X class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          {/each}
        </div>
      {:else}
        <div class="empty-state">
          <BellOff class="w-8 h-8" />
          <span>No alerts to display</span>
        </div>
      {/if}

      <!-- Show Acknowledged Toggle -->
      <div class="footer-controls">
        <label class="toggle-label">
          <input type="checkbox" bind:checked={showAcknowledged} />
          <span>Show acknowledged</span>
        </label>
      </div>
    </div>
  {/if}
</div>

<style>
  .alerts-feed {
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
    overflow: hidden;
  }

  /* Header */
  .feed-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.875rem 1rem;
    border-bottom: 1px solid rgba(71, 85, 105, 0.2);
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .toggle-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 1.75rem;
    height: 1.75rem;
    background: transparent;
    border: none;
    color: #64748b;
    cursor: pointer;
    border-radius: 0.375rem;
    transition: all 0.15s ease;
  }

  .toggle-btn:hover {
    background: rgba(71, 85, 105, 0.3);
    color: #f1f5f9;
  }

  .header-title {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.875rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  .header-title :global(svg) {
    color: #64748b;
  }

  .alert-count {
    padding: 0.125rem 0.5rem;
    font-size: 0.6875rem;
    font-weight: 600;
    color: #ef4444;
    background: rgba(239, 68, 68, 0.15);
    border-radius: 9999px;
  }

  .header-controls {
    display: flex;
    align-items: center;
    gap: 0.625rem;
  }

  .severity-pills {
    display: flex;
    gap: 0.375rem;
  }

  .severity-pill {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.25rem 0.5rem;
    font-size: 0.625rem;
    font-weight: 600;
    border-radius: 9999px;
    cursor: pointer;
    transition: all 0.15s ease;
    border: 1px solid transparent;
  }

  .severity-pill.critical {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.1);
  }

  .severity-pill.warning {
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.1);
  }

  .severity-pill.info {
    color: #3b82f6;
    background: rgba(59, 130, 246, 0.1);
  }

  .severity-pill.active {
    border-color: currentColor;
  }

  .control-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 2rem;
    height: 2rem;
    background: transparent;
    border: none;
    color: #64748b;
    cursor: pointer;
    border-radius: 0.375rem;
    transition: all 0.15s ease;
  }

  .control-btn:hover {
    background: rgba(71, 85, 105, 0.3);
    color: #f1f5f9;
  }

  .ack-all-btn {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.375rem 0.75rem;
    font-size: 0.6875rem;
    font-weight: 500;
    color: #10b981;
    background: rgba(16, 185, 129, 0.1);
    border: 1px solid rgba(16, 185, 129, 0.3);
    border-radius: 0.375rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .ack-all-btn:hover {
    background: rgba(16, 185, 129, 0.2);
  }

  /* Alerts Container */
  .alerts-container {
    max-height: 400px;
    overflow-y: auto;
  }

  .alerts-list {
    padding: 0.5rem;
  }

  .alert-item {
    display: flex;
    align-items: flex-start;
    margin-bottom: 0.5rem;
    background: var(--alert-bg);
    border: 1px solid var(--alert-border);
    border-radius: 0.625rem;
    overflow: hidden;
    transition: all 0.2s ease;
  }

  .alert-item:last-child {
    margin-bottom: 0;
  }

  .alert-item.acknowledged {
    opacity: 0.6;
  }

  .alert-item.selected {
    border-color: var(--alert-color);
  }

  .alert-content {
    flex: 1;
    display: flex;
    align-items: flex-start;
    gap: 0.75rem;
    padding: 0.75rem;
    background: transparent;
    border: none;
    cursor: pointer;
    text-align: left;
    min-width: 0;
  }

  .alert-icon {
    flex-shrink: 0;
    width: 1.75rem;
    height: 1.75rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--alert-bg);
    border: 1px solid var(--alert-border);
    border-radius: 0.375rem;
    color: var(--alert-color);
  }

  .alert-body {
    flex: 1;
    min-width: 0;
  }

  .alert-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    margin-bottom: 0.25rem;
  }

  .alert-title {
    font-size: 0.8125rem;
    font-weight: 600;
    color: #f1f5f9;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .alert-time {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.625rem;
    color: #64748b;
    flex-shrink: 0;
  }

  .alert-device {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.6875rem;
    color: #94a3b8;
  }

  .device-ip {
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.625rem;
    color: #64748b;
  }

  .alert-message {
    margin-top: 0.5rem;
    font-size: 0.75rem;
    color: #94a3b8;
    line-height: 1.5;
  }

  .alert-category {
    flex-shrink: 0;
    color: #64748b;
  }

  .alert-actions {
    display: flex;
    flex-direction: column;
    border-left: 1px solid var(--alert-border);
  }

  .action-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 2rem;
    height: 2rem;
    background: transparent;
    border: none;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .action-btn.ack {
    color: #10b981;
  }

  .action-btn.ack:hover {
    background: rgba(16, 185, 129, 0.2);
  }

  .action-btn.dismiss {
    color: #64748b;
  }

  .action-btn.dismiss:hover {
    background: rgba(239, 68, 68, 0.2);
    color: #ef4444;
  }

  /* Empty State */
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 3rem 2rem;
    color: #64748b;
    gap: 0.5rem;
  }

  .empty-state span {
    font-size: 0.875rem;
  }

  /* Footer */
  .footer-controls {
    display: flex;
    justify-content: center;
    padding: 0.75rem;
    border-top: 1px solid rgba(71, 85, 105, 0.2);
  }

  .toggle-label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.75rem;
    color: #64748b;
    cursor: pointer;
  }

  .toggle-label input {
    accent-color: #06b6d4;
  }

  /* Scrollbar */
  .alerts-container::-webkit-scrollbar {
    width: 6px;
  }

  .alerts-container::-webkit-scrollbar-track {
    background: transparent;
  }

  .alerts-container::-webkit-scrollbar-thumb {
    background: rgba(71, 85, 105, 0.5);
    border-radius: 3px;
  }

  .alerts-container::-webkit-scrollbar-thumb:hover {
    background: rgba(71, 85, 105, 0.7);
  }
</style>