<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  QUICK ACTIONS v5.0 - Operational Control Panel
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Action buttons panel for common operational tasks with confirmation dialogs.
  
  FEATURES:
  • Common operational actions
  • Permission-based visibility
  • Confirmation dialogs
  • Loading states
  • Action history
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, scale } from 'svelte/transition';
  import { quintOut, cubicOut } from 'svelte/easing';
  import { createEventDispatcher } from 'svelte';
  import { 
    RefreshCw, Download, Upload, Settings, Shield, Server,
    GitCommit, Play, Pause, RotateCcw, FileText, Database,
    Lock, Unlock, AlertTriangle, CheckCircle, Loader2,
    ChevronRight, Clock, Zap, Terminal, Eye, Send
  } from 'lucide-svelte';

  const dispatch = createEventDispatcher();

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let permissions = {
    canRefreshData: true,
    canTriggerActions: false,
    canExportData: true,
    canModifySettings: false,
  };

  export let pendingChanges = false;
  export let autoRefreshEnabled = true;

  // ═══════════════════════════════════════════════════════════════════════════════
  // STATE
  // ═══════════════════════════════════════════════════════════════════════════════

  let activeAction: string | null = null;
  let showConfirmDialog = false;
  let pendingAction: { id: string; label: string; action: () => void } | null = null;
  let recentActions: Array<{ id: string; label: string; timestamp: Date; status: 'success' | 'failed' }> = [];

  // ═══════════════════════════════════════════════════════════════════════════════
  // ACTIONS CONFIGURATION
  // ═══════════════════════════════════════════════════════════════════════════════

  interface ActionConfig {
    id: string;
    label: string;
    description: string;
    icon: any;
    color: string;
    bgColor: string;
    borderColor: string;
    requiresConfirm: boolean;
    permission: keyof typeof permissions;
    dangerous?: boolean;
  }

  const primaryActions: ActionConfig[] = [
    {
      id: 'refresh',
      label: 'Refresh Data',
      description: 'Reload all fleet data from Panorama',
      icon: RefreshCw,
      color: '#06b6d4',
      bgColor: 'rgba(6, 182, 212, 0.1)',
      borderColor: 'rgba(6, 182, 212, 0.3)',
      requiresConfirm: false,
      permission: 'canRefreshData',
    },
    {
      id: 'export',
      label: 'Export Report',
      description: 'Download fleet health report',
      icon: Download,
      color: '#8b5cf6',
      bgColor: 'rgba(139, 92, 246, 0.1)',
      borderColor: 'rgba(139, 92, 246, 0.3)',
      requiresConfirm: false,
      permission: 'canExportData',
    },
    {
      id: 'commit',
      label: 'Push Config',
      description: 'Commit pending configuration changes',
      icon: GitCommit,
      color: '#10b981',
      bgColor: 'rgba(16, 185, 129, 0.1)',
      borderColor: 'rgba(16, 185, 129, 0.3)',
      requiresConfirm: true,
      permission: 'canTriggerActions',
    },
  ];

  const secondaryActions: ActionConfig[] = [
    {
      id: 'content-update',
      label: 'Update Content',
      description: 'Trigger content update on managed devices',
      icon: Database,
      color: '#3b82f6',
      bgColor: 'rgba(59, 130, 246, 0.1)',
      borderColor: 'rgba(59, 130, 246, 0.3)',
      requiresConfirm: true,
      permission: 'canTriggerActions',
    },
    {
      id: 'validate',
      label: 'Validate Config',
      description: 'Validate pending configuration',
      icon: CheckCircle,
      color: '#22c55e',
      bgColor: 'rgba(34, 197, 94, 0.1)',
      borderColor: 'rgba(34, 197, 94, 0.3)',
      requiresConfirm: false,
      permission: 'canTriggerActions',
    },
    {
      id: 'lock',
      label: 'Lock Config',
      description: 'Acquire configuration lock',
      icon: Lock,
      color: '#f59e0b',
      bgColor: 'rgba(245, 158, 11, 0.1)',
      borderColor: 'rgba(245, 158, 11, 0.3)',
      requiresConfirm: false,
      permission: 'canTriggerActions',
    },
    {
      id: 'revert',
      label: 'Revert Changes',
      description: 'Revert to last committed configuration',
      icon: RotateCcw,
      color: '#ef4444',
      bgColor: 'rgba(239, 68, 68, 0.1)',
      borderColor: 'rgba(239, 68, 68, 0.3)',
      requiresConfirm: true,
      permission: 'canTriggerActions',
      dangerous: true,
    },
  ];

  // ═══════════════════════════════════════════════════════════════════════════════
  // HANDLERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function handleAction(action: ActionConfig) {
    if (!permissions[action.permission]) return;

    if (action.requiresConfirm) {
      pendingAction = {
        id: action.id,
        label: action.label,
        action: () => executeAction(action)
      };
      showConfirmDialog = true;
    } else {
      executeAction(action);
    }
  }

  async function executeAction(action: ActionConfig) {
    activeAction = action.id;
    showConfirmDialog = false;
    pendingAction = null;

    try {
      // Dispatch the action event
      dispatch('action', { actionId: action.id });

      // Simulate action execution
      await new Promise(resolve => setTimeout(resolve, 1500));

      // Add to recent actions
      recentActions = [
        { id: action.id, label: action.label, timestamp: new Date(), status: 'success' },
        ...recentActions.slice(0, 4)
      ];

    } catch (error) {
      recentActions = [
        { id: action.id, label: action.label, timestamp: new Date(), status: 'failed' },
        ...recentActions.slice(0, 4)
      ];
    } finally {
      activeAction = null;
    }
  }

  function cancelConfirm() {
    showConfirmDialog = false;
    pendingAction = null;
  }

  function confirmAction() {
    if (pendingAction) {
      pendingAction.action();
    }
  }

  function formatTime(date: Date): string {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
</script>

<div class="quick-actions" in:fade={{ duration: 300 }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- PRIMARY ACTIONS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel primary-panel" in:fly={{ y: 20, duration: 400, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Zap class="w-4 h-4" />
        <span>Quick Actions</span>
      </div>
      {#if pendingChanges}
        <div class="pending-badge">
          <AlertTriangle class="w-3.5 h-3.5" />
          <span>Pending Changes</span>
        </div>
      {/if}
    </div>

    <div class="actions-grid primary">
      {#each primaryActions as action, i}
        {@const isAllowed = permissions[action.permission]}
        {@const isActive = activeAction === action.id}
        <button
          class="action-card"
          class:disabled={!isAllowed}
          class:active={isActive}
          style="--action-color: {action.color}; --action-bg: {action.bgColor}; --action-border: {action.borderColor}"
          on:click={() => handleAction(action)}
          disabled={!isAllowed || isActive}
          in:fly={{ y: 10, duration: 300, delay: 100 + i * 50, easing: cubicOut }}
        >
          <div class="action-icon">
            {#if isActive}
              <Loader2 class="w-5 h-5 spinning" />
            {:else}
              <svelte:component this={action.icon} class="w-5 h-5" />
            {/if}
          </div>
          <span class="action-label">{action.label}</span>
          <span class="action-desc">{action.description}</span>
          {#if !isAllowed}
            <Lock class="lock-icon w-3.5 h-3.5" />
          {/if}
        </button>
      {/each}
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- SECONDARY ACTIONS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel secondary-panel" in:fly={{ y: 20, duration: 400, delay: 100, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Terminal class="w-4 h-4" />
        <span>Operations</span>
      </div>
    </div>

    <div class="actions-list">
      {#each secondaryActions as action, i}
        {@const isAllowed = permissions[action.permission]}
        {@const isActive = activeAction === action.id}
        <button
          class="action-item"
          class:disabled={!isAllowed}
          class:active={isActive}
          class:dangerous={action.dangerous}
          on:click={() => handleAction(action)}
          disabled={!isAllowed || isActive}
          in:fly={{ x: -10, duration: 300, delay: 150 + i * 40, easing: cubicOut }}
        >
          <div class="item-icon" style="color: {action.color}; background: {action.bgColor}">
            {#if isActive}
              <Loader2 class="w-4 h-4 spinning" />
            {:else}
              <svelte:component this={action.icon} class="w-4 h-4" />
            {/if}
          </div>
          <div class="item-info">
            <span class="item-label">{action.label}</span>
            <span class="item-desc">{action.description}</span>
          </div>
          <ChevronRight class="w-4 h-4 item-arrow" />
          {#if !isAllowed}
            <Lock class="lock-icon w-3 h-3" />
          {/if}
        </button>
      {/each}
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- RECENT ACTIONS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  {#if recentActions.length > 0}
    <section class="panel history-panel" in:fly={{ y: 20, duration: 400, delay: 200, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Clock class="w-4 h-4" />
          <span>Recent Actions</span>
        </div>
      </div>

      <div class="history-list">
        {#each recentActions as action, i}
          <div 
            class="history-item"
            in:fly={{ x: -10, duration: 200, delay: i * 30 }}
          >
            <div class="history-status" class:success={action.status === 'success'} class:failed={action.status === 'failed'}>
              {#if action.status === 'success'}
                <CheckCircle class="w-3.5 h-3.5" />
              {:else}
                <AlertTriangle class="w-3.5 h-3.5" />
              {/if}
            </div>
            <span class="history-label">{action.label}</span>
            <span class="history-time">{formatTime(action.timestamp)}</span>
          </div>
        {/each}
      </div>
    </section>
  {/if}
</div>

<!-- ═══════════════════════════════════════════════════════════════════════════ -->
<!-- CONFIRMATION DIALOG -->
<!-- ═══════════════════════════════════════════════════════════════════════════ -->
{#if showConfirmDialog && pendingAction}
  <div class="dialog-overlay" transition:fade={{ duration: 200 }}>
    <div class="dialog-content" in:scale={{ duration: 200, easing: cubicOut }}>
      <div class="dialog-header">
        <AlertTriangle class="w-6 h-6 text-amber-500" />
        <h3>Confirm Action</h3>
      </div>
      <p class="dialog-message">
        Are you sure you want to <strong>{pendingAction.label.toLowerCase()}</strong>?
        This action may affect managed devices.
      </p>
      <div class="dialog-actions">
        <button class="btn-cancel" on:click={cancelConfirm}>Cancel</button>
        <button class="btn-confirm" on:click={confirmAction}>Confirm</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .quick-actions {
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

  .pending-badge {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.375rem 0.75rem;
    font-size: 0.6875rem;
    font-weight: 500;
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.1);
    border: 1px solid rgba(245, 158, 11, 0.3);
    border-radius: 9999px;
  }

  /* Primary Actions Grid */
  .actions-grid.primary {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
    padding: 1.25rem;
  }

  .action-card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.75rem;
    padding: 1.5rem 1rem;
    background: var(--action-bg);
    border: 1px solid var(--action-border);
    border-radius: 0.75rem;
    cursor: pointer;
    transition: all 0.2s ease;
    text-align: center;
  }

  .action-card:hover:not(.disabled) {
    transform: translateY(-2px);
    border-color: var(--action-color);
    box-shadow: 0 8px 25px -5px var(--action-bg);
  }

  .action-card.disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .action-card.active {
    border-color: var(--action-color);
  }

  .action-icon {
    width: 3rem;
    height: 3rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--action-bg);
    border: 1px solid var(--action-border);
    border-radius: 0.75rem;
    color: var(--action-color);
  }

  .action-label {
    font-size: 0.875rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  .action-desc {
    font-size: 0.6875rem;
    color: #64748b;
    line-height: 1.4;
  }

  .lock-icon {
    position: absolute;
    top: 0.75rem;
    right: 0.75rem;
    color: #64748b;
  }

  /* Secondary Actions List */
  .actions-list {
    padding: 0.75rem;
  }

  .action-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    width: 100%;
    padding: 0.75rem 1rem;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 0.5rem;
    cursor: pointer;
    transition: all 0.15s ease;
    text-align: left;
  }

  .action-item:hover:not(.disabled) {
    background: rgba(30, 41, 59, 0.5);
    border-color: rgba(71, 85, 105, 0.3);
  }

  .action-item.disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .action-item.dangerous:hover:not(.disabled) {
    background: rgba(239, 68, 68, 0.1);
    border-color: rgba(239, 68, 68, 0.3);
  }

  .item-icon {
    width: 2rem;
    height: 2rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.5rem;
    flex-shrink: 0;
  }

  .item-info {
    flex: 1;
    min-width: 0;
  }

  .item-label {
    display: block;
    font-size: 0.8125rem;
    font-weight: 500;
    color: #e2e8f0;
  }

  .item-desc {
    display: block;
    font-size: 0.6875rem;
    color: #64748b;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .item-arrow {
    color: #475569;
    flex-shrink: 0;
  }

  /* History Panel */
  .history-list {
    padding: 0.75rem 1.25rem 1.25rem;
  }

  .history-item {
    display: flex;
    align-items: center;
    gap: 0.625rem;
    padding: 0.5rem 0;
    border-bottom: 1px solid rgba(71, 85, 105, 0.1);
  }

  .history-item:last-child {
    border-bottom: none;
  }

  .history-status {
    width: 1.5rem;
    height: 1.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
  }

  .history-status.success {
    color: #10b981;
    background: rgba(16, 185, 129, 0.15);
  }

  .history-status.failed {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.15);
  }

  .history-label {
    flex: 1;
    font-size: 0.8125rem;
    color: #e2e8f0;
  }

  .history-time {
    font-size: 0.6875rem;
    color: #64748b;
  }

  /* Dialog */
  .dialog-overlay {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(4px);
    z-index: 100;
  }

  .dialog-content {
    width: 100%;
    max-width: 24rem;
    padding: 1.5rem;
    background: #1e293b;
    border: 1px solid rgba(71, 85, 105, 0.5);
    border-radius: 1rem;
    box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
  }

  .dialog-header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 1rem;
  }

  .dialog-header h3 {
    font-size: 1.125rem;
    font-weight: 600;
    color: #f1f5f9;
    margin: 0;
  }

  .dialog-message {
    font-size: 0.875rem;
    color: #94a3b8;
    line-height: 1.6;
    margin-bottom: 1.5rem;
  }

  .dialog-message strong {
    color: #f1f5f9;
  }

  .dialog-actions {
    display: flex;
    gap: 0.75rem;
    justify-content: flex-end;
  }

  .btn-cancel,
  .btn-confirm {
    padding: 0.625rem 1.25rem;
    font-size: 0.875rem;
    font-weight: 500;
    border-radius: 0.5rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .btn-cancel {
    color: #94a3b8;
    background: rgba(71, 85, 105, 0.3);
    border: 1px solid rgba(71, 85, 105, 0.5);
  }

  .btn-cancel:hover {
    background: rgba(71, 85, 105, 0.5);
  }

  .btn-confirm {
    color: white;
    background: #06b6d4;
    border: 1px solid #06b6d4;
  }

  .btn-confirm:hover {
    background: #0891b2;
  }

  /* Animations */
  .spinning {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  .text-amber-500 {
    color: #f59e0b;
  }

  /* Responsive */
  @media (max-width: 768px) {
    .actions-grid.primary {
      grid-template-columns: 1fr;
    }
  }
</style>