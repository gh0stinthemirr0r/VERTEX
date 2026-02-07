<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  COMMIT TIMELINE v5.0 - Configuration Change History
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Interactive timeline visualization for Panorama commit history.
  
  FEATURES:
  • Timeline visualization with status indicators
  • Commit details with expandable views
  • Pending changes warning
  • Filter by status/type
  • Quick commit statistics
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, slide, scale } from 'svelte/transition';
  import { quintOut, cubicOut } from 'svelte/easing';
  import { 
    GitCommit, GitBranch, CheckCircle, XCircle, Clock, 
    AlertTriangle, User, Calendar, ChevronDown, Filter,
    RefreshCw, AlertCircle, Loader2, FileText, Settings
  } from 'lucide-svelte';

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let commits: any[] = [];
  export let pendingChanges = false;
  export let lastCommitTime: string | null = null;

  // ═══════════════════════════════════════════════════════════════════════════════
  // STATE
  // ═══════════════════════════════════════════════════════════════════════════════

  let expandedCommit: string | null = null;
  let statusFilter: 'all' | 'success' | 'failed' | 'pending' = 'all';

  // ═══════════════════════════════════════════════════════════════════════════════
  // COMPUTED
  // ═══════════════════════════════════════════════════════════════════════════════

  $: filteredCommits = commits.filter(commit => {
    if (statusFilter === 'all') return true;
    return commit.status === statusFilter;
  });

  $: commitStats = {
    total: commits.length,
    success: commits.filter(c => c.status === 'success').length,
    failed: commits.filter(c => c.status === 'failed').length,
    pending: commits.filter(c => c.status === 'pending').length
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // HELPERS
  // ═══════════════════════════════════════════════════════════════════════════════

  function formatCommitTime(timeStr: string | null): string {
    if (!timeStr) return 'Unknown';
    try {
      const date = new Date(timeStr);
      if (!isNaN(date.getTime())) {
        return date.toLocaleString();
      }
    } catch {
      // ignore
    }
    return timeStr;
  }

  function formatRelativeTime(timeStr: string): string {
    try {
      const date = new Date(timeStr);
      const now = new Date();
      const diff = Math.floor((now.getTime() - date.getTime()) / 1000);
      
      if (diff < 60) return 'Just now';
      if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
      if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
      if (diff < 604800) return `${Math.floor(diff / 86400)}d ago`;
      return date.toLocaleDateString();
    } catch {
      return timeStr;
    }
  }

  function getStatusConfig(status: string) {
    switch (status) {
      case 'success':
        return { icon: CheckCircle, color: '#10b981', bg: 'rgba(16, 185, 129, 0.15)', label: 'Success' };
      case 'failed':
        return { icon: XCircle, color: '#ef4444', bg: 'rgba(239, 68, 68, 0.15)', label: 'Failed' };
      case 'pending':
        return { icon: Loader2, color: '#f59e0b', bg: 'rgba(245, 158, 11, 0.15)', label: 'Pending' };
      default:
        return { icon: GitCommit, color: '#64748b', bg: 'rgba(100, 116, 139, 0.15)', label: 'Unknown' };
    }
  }

  function toggleExpand(id: string) {
    expandedCommit = expandedCommit === id ? null : id;
  }
</script>

<div class="commit-timeline" in:fade={{ duration: 300 }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- HEADER -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="timeline-header" in:fly={{ y: -10, duration: 400, easing: quintOut }}>
    <div class="header-info">
      <div class="header-title">
        <GitBranch class="w-5 h-5" />
        <h2>Commit History</h2>
      </div>
      {#if lastCommitTime}
        <span class="last-commit">
          <Clock class="w-3.5 h-3.5" />
          Last commit: {formatCommitTime(lastCommitTime)}
        </span>
      {/if}
    </div>

    <!-- Pending Changes Warning -->
    {#if pendingChanges}
      <div class="pending-warning" in:fly={{ x: 10, duration: 300 }}>
        <AlertTriangle class="w-4 h-4" />
        <span>Uncommitted changes detected</span>
      </div>
    {/if}
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- STATS BAR -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="stats-bar" in:fly={{ y: 10, duration: 400, delay: 100, easing: quintOut }}>
    <div class="stat-item total">
      <GitCommit class="w-4 h-4" />
      <span class="stat-value">{commitStats.total}</span>
      <span class="stat-label">Total</span>
    </div>
    <div class="stat-item success">
      <CheckCircle class="w-4 h-4" />
      <span class="stat-value">{commitStats.success}</span>
      <span class="stat-label">Success</span>
    </div>
    <div class="stat-item failed">
      <XCircle class="w-4 h-4" />
      <span class="stat-value">{commitStats.failed}</span>
      <span class="stat-label">Failed</span>
    </div>
    <div class="stat-item pending">
      <Loader2 class="w-4 h-4" />
      <span class="stat-value">{commitStats.pending}</span>
      <span class="stat-label">Pending</span>
    </div>

    <div class="filter-group">
      <Filter class="w-4 h-4" />
      <select bind:value={statusFilter} class="filter-select">
        <option value="all">All Status</option>
        <option value="success">Success</option>
        <option value="failed">Failed</option>
        <option value="pending">Pending</option>
      </select>
    </div>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- TIMELINE -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  {#if filteredCommits.length > 0}
    <div class="timeline-container">
      <div class="timeline-line"></div>
      
      {#each filteredCommits as commit, i (commit.id || i)}
        {@const config = getStatusConfig(commit.status)}
        <div 
          class="commit-entry"
          in:fly={{ x: -20, duration: 400, delay: 150 + i * 50, easing: cubicOut }}
        >
          <div class="commit-marker" style="--marker-color: {config.color}; --marker-bg: {config.bg}">
            <svelte:component this={config.icon} class="w-4 h-4" />
          </div>

          <div class="commit-card" class:expanded={expandedCommit === commit.id}>
            <button class="commit-header" on:click={() => toggleExpand(commit.id)}>
              <div class="commit-info">
                <span class="commit-type">{commit.type || 'Configuration'} Commit</span>
                <span class="commit-time">{formatRelativeTime(commit.timestamp)}</span>
              </div>
              <div class="commit-meta">
                {#if commit.admin}
                  <span class="commit-admin">
                    <User class="w-3.5 h-3.5" />
                    {commit.admin}
                  </span>
                {/if}
                <span class="commit-status" style="color: {config.color}">
                  {config.label}
                </span>
              </div>
              <ChevronDown class="expand-icon w-4 h-4 {expandedCommit === commit.id ? 'rotated' : ''}" />
            </button>

            {#if expandedCommit === commit.id}
              <div class="commit-details" transition:slide={{ duration: 200, easing: cubicOut }}>
                <div class="detail-row">
                  <span class="detail-label">Commit ID</span>
                  <code class="detail-value">{commit.id || 'N/A'}</code>
                </div>
                <div class="detail-row">
                  <span class="detail-label">Timestamp</span>
                  <span class="detail-value">{formatCommitTime(commit.timestamp)}</span>
                </div>
                {#if commit.description}
                  <div class="detail-row">
                    <span class="detail-label">Description</span>
                    <span class="detail-value">{commit.description}</span>
                  </div>
                {/if}
                {#if commit.changes}
                  <div class="detail-row">
                    <span class="detail-label">Changes</span>
                    <span class="detail-value">{commit.changes} modifications</span>
                  </div>
                {/if}
                {#if commit.error}
                  <div class="detail-row error">
                    <span class="detail-label">Error</span>
                    <span class="detail-value">{commit.error}</span>
                  </div>
                {/if}
              </div>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty-state" in:scale={{ duration: 300 }}>
      <GitCommit class="w-12 h-12" />
      <h3>No Commits Found</h3>
      <p>
        {#if statusFilter !== 'all'}
          No commits match the selected filter. Try changing your filter.
        {:else}
          No commit history available.
        {/if}
      </p>
    </div>
  {/if}
</div>

<style>
  .commit-timeline {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  /* Header */
  .timeline-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.25rem;
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
  }

  .header-info {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }

  .header-title {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: #f1f5f9;
  }

  .header-title h2 {
    font-size: 1.125rem;
    font-weight: 600;
    margin: 0;
  }

  .header-title :global(svg) {
    color: #06b6d4;
  }

  .last-commit {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.75rem;
    color: #64748b;
  }

  .pending-warning {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.625rem 1rem;
    font-size: 0.8125rem;
    font-weight: 500;
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.1);
    border: 1px solid rgba(245, 158, 11, 0.3);
    border-radius: 0.5rem;
  }

  /* Stats Bar */
  .stats-bar {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1rem 1.25rem;
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
  }

  .stat-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0.875rem;
    background: rgba(30, 41, 59, 0.5);
    border-radius: 0.5rem;
  }

  .stat-item.total { color: #94a3b8; }
  .stat-item.success { color: #10b981; }
  .stat-item.failed { color: #ef4444; }
  .stat-item.pending { color: #f59e0b; }

  .stat-value {
    font-size: 1rem;
    font-weight: 700;
  }

  .stat-label {
    font-size: 0.625rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    opacity: 0.7;
  }

  .filter-group {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-left: auto;
    color: #64748b;
  }

  .filter-select {
    padding: 0.5rem 0.75rem;
    font-size: 0.8125rem;
    color: #94a3b8;
    background: rgba(30, 41, 59, 0.5);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 0.5rem;
    cursor: pointer;
  }

  .filter-select:focus {
    outline: none;
    border-color: #06b6d4;
  }

  /* Timeline */
  .timeline-container {
    position: relative;
    padding-left: 2rem;
  }

  .timeline-line {
    position: absolute;
    left: 0.625rem;
    top: 0;
    bottom: 0;
    width: 2px;
    background: linear-gradient(180deg, rgba(6, 182, 212, 0.5) 0%, rgba(71, 85, 105, 0.3) 100%);
  }

  .commit-entry {
    position: relative;
    padding-bottom: 1.25rem;
  }

  .commit-entry:last-child {
    padding-bottom: 0;
  }

  .commit-marker {
    position: absolute;
    left: -1.625rem;
    top: 0.75rem;
    width: 1.75rem;
    height: 1.75rem;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--marker-bg);
    border: 2px solid var(--marker-color);
    border-radius: 50%;
    color: var(--marker-color);
    z-index: 1;
  }

  .commit-card {
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 0.75rem;
    overflow: hidden;
    transition: border-color 0.2s ease;
  }

  .commit-card:hover {
    border-color: rgba(71, 85, 105, 0.5);
  }

  .commit-card.expanded {
    border-color: rgba(6, 182, 212, 0.3);
  }

  .commit-header {
    display: flex;
    align-items: center;
    gap: 1rem;
    width: 100%;
    padding: 1rem 1.25rem;
    background: transparent;
    border: none;
    cursor: pointer;
    text-align: left;
  }

  .commit-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .commit-type {
    font-size: 0.875rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  .commit-time {
    font-size: 0.6875rem;
    color: #64748b;
  }

  .commit-meta {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .commit-admin {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.75rem;
    color: #94a3b8;
  }

  .commit-status {
    font-size: 0.75rem;
    font-weight: 600;
  }

  .expand-icon {
    color: #64748b;
    transition: transform 0.2s ease;
  }

  .expand-icon.rotated {
    transform: rotate(180deg);
  }

  .commit-details {
    padding: 1rem 1.25rem;
    background: rgba(30, 41, 59, 0.3);
    border-top: 1px solid rgba(71, 85, 105, 0.2);
  }

  .detail-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.375rem 0;
  }

  .detail-row.error {
    color: #ef4444;
  }

  .detail-label {
    font-size: 0.75rem;
    color: #64748b;
  }

  .detail-value {
    font-size: 0.75rem;
    color: #e2e8f0;
  }

  .detail-value code {
    padding: 0.125rem 0.375rem;
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.6875rem;
    background: rgba(71, 85, 105, 0.3);
    border-radius: 0.25rem;
  }

  /* Empty State */
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 4rem 2rem;
    text-align: center;
    background: rgba(15, 17, 23, 0.7);
    border: 1px dashed rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
    color: #64748b;
  }

  .empty-state :global(svg) {
    margin-bottom: 1rem;
    opacity: 0.5;
  }

  .empty-state h3 {
    font-size: 1.125rem;
    font-weight: 600;
    color: #94a3b8;
    margin-bottom: 0.25rem;
  }

  .empty-state p {
    font-size: 0.875rem;
  }

  /* Responsive */
  @media (max-width: 768px) {
    .timeline-header {
      flex-direction: column;
      align-items: flex-start;
      gap: 1rem;
    }

    .stats-bar {
      flex-wrap: wrap;
    }

    .filter-group {
      width: 100%;
      margin-left: 0;
      margin-top: 0.5rem;
    }

    .commit-meta {
      flex-direction: column;
      align-items: flex-end;
      gap: 0.25rem;
    }
  }
</style>
