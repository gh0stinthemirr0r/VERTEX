<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { 
    History, 
    Clock,
    RefreshCw,
    Play,
    Camera,
    GitCompare,
    Calendar,
    Filter,
    Download,
    Upload,
    ChevronLeft,
    ChevronRight,
    X,
    Eye,
    EyeOff,
    Layers,
    Shield,
    Network,
    AlertTriangle,
    AlertCircle,
    CheckCircle,
    XCircle,
    Info,
    Settings,
    Search,
    Tag,
    Bookmark,
    BookmarkCheck,
    RotateCcw,
    GitBranch,
    GitMerge,
    FileText,
    BarChart3,
    TrendingUp,
    TrendingDown,
    Minus,
    Plus,
    ZoomIn,
    ZoomOut,
    Maximize2,
    Minimize2,
    Copy,
    ExternalLink,
    Lock,
    Unlock,
    Timer,
    Bell,
    BellOff,
    Trash2,
    MoreVertical,
    ChevronDown,
    ChevronUp,
    ArrowUpDown,
    Gauge,
    Activity,
    Cpu,
    HardDrive,
    Wifi,
    WifiOff,
    Server,
    Database,
    FolderTree,
    List,
    LayoutGrid,
    CalendarClock,
    ClipboardCheck,
    FileCode,
    Diff,
    SplitSquareHorizontal,
    ArrowLeftRight,
    Target,
    Crosshair,
    Milestone,
    Flag,
    Zap
  } from 'lucide-svelte';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import { apiCall, apiClient } from '$lib/api/client';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import { fade, slide, fly, scale } from 'svelte/transition';
  import { quintOut, elasticOut } from 'svelte/easing';
  import { flip } from 'svelte/animate';

  // ============================================================================
  // TYPES
  // ============================================================================
  
  let selectedDeviceGroup = 'Shared';

  interface Snapshot {
    id: string;
    timestamp: string;
    connection_id: string;
    snapshot_type: 'full' | 'incremental' | 'commit' | 'scheduled' | 'manual' | 'prechange' | 'postchange' | 'baseline' | 'emergency';
    device_group: string | null;
    config_data: any;
    health_metrics: HealthMetrics | null;
    metadata: SnapshotMetadata;
    size_bytes: number;
    compressed: boolean;
    tags: string[];
    annotations: Annotation[];
    locked: boolean;
    baseline_reference: string | null;
  }

  interface SnapshotMetadata {
    created_by: string | null;
    commit_id: string | null;
    change_description: string | null;
    labels: string[];
  }

  interface HealthMetrics {
    overall_health_score: number;
    critical_issues: number;
    warning_issues: number;
    devices: DeviceHealth[];
  }

  interface DeviceHealth {
    serial: string;
    hostname: string;
    health_score: number;
    status: string;
    cpu_usage: number;
    memory_usage: number;
    session_count: number;
    ha_state: string | null;
  }

  interface Annotation {
    id: string;
    author: string;
    timestamp: string;
    content: string;
    type: 'note' | 'warning' | 'approval' | 'rejection';
  }

  interface DiffResult {
    summary: DiffSummary;
    rule_changes: RuleChanges;
    object_changes: any;
    health_diff: HealthDiff | null;
    impact_analysis: ImpactAnalysis;
  }

  interface DiffSummary {
    total_changes: number;
    additions: number;
    modifications: number;
    deletions: number;
    critical_changes: number;
    high_impact_changes: number;
    affected_device_groups: string[];
  }

  interface RuleChanges {
    added_rules: any[];
    removed_rules: any[];
    modified_rules: RuleDiff[];
    reordered_rules: any[];
    enabled_rules: any[];
    disabled_rules: any[];
  }

  interface RuleDiff {
    rule: any;
    previous_rule: any;
    changes: FieldChange[];
    impact_score: number;
    impact_description: string;
  }

  interface FieldChange {
    field: string;
    old_value: any;
    new_value: any;
    impact: 'critical' | 'high' | 'medium' | 'low' | 'informational';
  }

  interface HealthDiff {
    health_score_change: number;
    device_status_changes: any[];
    new_alerts: any[];
    resolved_alerts: any[];
  }

  interface ImpactAnalysis {
    overall_risk_score: number;
    risk_level: 'critical' | 'high' | 'medium' | 'low' | 'minimal';
    traffic_impact: {
      may_block_traffic: boolean;
      may_allow_new_traffic: boolean;
    };
    rollback_complexity: {
      complexity_score: number;
      estimated_time_minutes: number;
    };
    recommendations: Recommendation[];
  }

  interface Recommendation {
    severity: string;
    category: string;
    title: string;
    description: string;
  }

  interface DriftReport {
    drift_score: number;
    drift_level: 'none' | 'minimal' | 'moderate' | 'significant' | 'critical';
    drifts: DriftItem[];
    summary: DriftSummary;
  }

  interface DriftItem {
    id: string;
    category: string;
    item_type: string;
    item_name: string;
    drift_type: 'added' | 'removed' | 'modified';
    severity: string;
    description: string;
    acknowledged: boolean;
  }

  interface DriftSummary {
    total_drifts: number;
    critical_drifts: number;
    high_drifts: number;
    medium_drifts: number;
    low_drifts: number;
  }

  interface RollbackPlan {
    id: string;
    name: string;
    target_snapshot_id: string;
    status: 'draft' | 'pending_approval' | 'approved' | 'in_progress' | 'completed' | 'failed';
    strategy: 'full' | 'selective' | 'incremental';
    steps: RollbackStep[];
    estimated_duration_minutes: number;
    risk_assessment: {
      overall_risk: string;
      factors: any[];
    };
  }

  interface RollbackStep {
    order: number;
    name: string;
    description: string;
    step_type: string;
    status: 'pending' | 'in_progress' | 'completed' | 'failed' | 'skipped';
  }

  interface Schedule {
    id: string;
    name: string;
    enabled: boolean;
    schedule_type: 'cron' | 'interval' | 'commit_triggered';
    next_run: string | null;
    last_run: string | null;
  }

  type ViewMode = 'timeline' | 'snapshots' | 'diff' | 'health' | 'drift' | 'rollback' | 'compliance' | 'schedules';
  type LayoutMode = 'list' | 'grid' | 'compact';

  // ============================================================================
  // STATE
  // ============================================================================

  let snapshots: Snapshot[] = [];
  let selectedSnapshot: Snapshot | null = null;
  let comparisonSnapshot: Snapshot | null = null;
  let currentConfig: any = null;
  let replayState: any = null;
  let loading = false;
  let creatingSnapshot = false;
  let activeView: ViewMode = 'timeline';
  let layoutMode: LayoutMode = 'list';

  // Helper function to set layout mode
  function setLayoutMode(mode: string) {
    layoutMode = mode as LayoutMode;
  }

  let selectedTimestamp: Date | null = null;
  let timeRangeStart: string | null = null;
  let timeRangeEnd: string | null = null;
  let snapshotTypeFilter: string = 'all';
  let deviceGroupFilter: string = 'all';
  let searchQuery: string = '';
  let sortBy: 'timestamp' | 'size' | 'type' = 'timestamp';
  let sortOrder: 'asc' | 'desc' = 'desc';
  let diffSnapshot1: Snapshot | null = null;
  let diffSnapshot2: Snapshot | null = null;
  let diffResult: DiffResult | null = null;
  let diffViewMode: 'unified' | 'split' | 'summary' = 'summary';

  // Helper function to set diff view mode
  function setDiffViewMode(mode: string) {
    diffViewMode = mode as 'unified' | 'split' | 'summary';
  }

  // Navigation tabs configuration
  const viewTabs = [
    { id: 'timeline', label: 'Timeline', icon: Clock, shortcut: '1' },
    { id: 'snapshots', label: 'Snapshots', icon: History, shortcut: '2' },
    { id: 'diff', label: 'Compare', icon: GitCompare, shortcut: '3' },
    { id: 'health', label: 'Health', icon: Activity, shortcut: '4' },
    { id: 'drift', label: 'Drift', icon: GitBranch, shortcut: '5' },
    { id: 'rollback', label: 'Rollback', icon: RotateCcw, shortcut: '6' },
    { id: 'compliance', label: 'Compliance', icon: ClipboardCheck, shortcut: '7' },
    { id: 'schedules', label: 'Schedules', icon: CalendarClock, shortcut: '8' }
  ] as const;
  let showOnlyChanges: boolean = true;
  let driftReport: DriftReport | null = null;
  let baselineSnapshot: Snapshot | null = null;
  let rollbackPlan: RollbackPlan | null = null;
  let schedules: Schedule[] = [];
  let showScheduleModal: boolean = false;
  let showExportModal: boolean = false;
  let showAnnotationModal: boolean = false;
  let annotationText: string = '';
  let annotationType: 'note' | 'warning' | 'approval' | 'rejection' = 'note';
  let timelineZoom: number = 1;
  let timelineOffset: number = 0;
  let healthTrendData: { timestamp: string; score: number }[] = [];
  let showNotifications: boolean = true;
  let recentNotifications: { id: string; message: string; type: string; timestamp: string }[] = [];
  let isFullscreen: boolean = false;
  let selectedTags: string[] = [];
  let availableTags: string[] = [];
  let showTagManager: boolean = false;
  let pollingInterval: number | null = null;
  let autoRefresh: boolean = false;
  let autoRefreshInterval: number = 60; // seconds

  // ============================================================================
  // LIFECYCLE
  // ============================================================================

  onMount(async () => {
    await connectionService.ensurePrimaryPanorama();
    await Promise.all([
      loadSnapshots(),
      loadCurrentConfig(),
      loadSchedules(),
      loadHealthTrend()
    ]);
    
    // Extract available tags
    availableTags = [...new Set(snapshots.flatMap(s => s.tags || []))];
    
    // Set up keyboard shortcuts
    window.addEventListener('keydown', handleKeydown);
    
    // Start auto-refresh if enabled
    if (autoRefresh) {
      startAutoRefresh();
    }
  });

  onDestroy(() => {
    if (typeof window !== 'undefined') {
      window.removeEventListener('keydown', handleKeydown);
    }
    stopAutoRefresh();
  });

  // ============================================================================
  // KEYBOARD SHORTCUTS
  // ============================================================================

  function handleKeydown(e: KeyboardEvent) {
    // Ignore if user is typing in an input
    if (['INPUT', 'TEXTAREA', 'SELECT'].includes((e.target as HTMLElement)?.tagName)) {
      return;
    }
    
    const key = e.key.toLowerCase();
    const ctrl = e.ctrlKey || e.metaKey;
    
    if (ctrl && key === 's') {
      e.preventDefault();
      createSnapshot('manual');
    } else if (ctrl && key === 'f') {
      e.preventDefault();
      document.querySelector<HTMLInputElement>('#snapshot-search')?.focus();
    } else if (key === '1') {
      activeView = 'timeline';
    } else if (key === '2') {
      activeView = 'snapshots';
    } else if (key === '3') {
      activeView = 'diff';
    } else if (key === '4') {
      activeView = 'health';
    } else if (key === '5') {
      activeView = 'drift';
    } else if (key === '6') {
      activeView = 'rollback';
    } else if (key === 'r' && !ctrl) {
      loadSnapshots();
    } else if (key === 'escape') {
      selectedSnapshot = null;
      diffResult = null;
    }
  }

  // ============================================================================
  // AUTO-REFRESH
  // ============================================================================

  function startAutoRefresh() {
    stopAutoRefresh();
    pollingInterval = window.setInterval(() => {
      loadSnapshots();
    }, autoRefreshInterval * 1000);
  }

  function stopAutoRefresh() {
    if (pollingInterval) {
      clearInterval(pollingInterval);
      pollingInterval = null;
    }
  }

  function toggleAutoRefresh() {
    autoRefresh = !autoRefresh;
    if (autoRefresh) {
      startAutoRefresh();
    } else {
      stopAutoRefresh();
    }
  }

  // ============================================================================
  // API FUNCTIONS
  // ============================================================================

  async function loadSnapshots() {
    if (!$activeConnection) return;
    
    loading = true;
    try {
      const params = new URLSearchParams();
      if (timeRangeStart) params.append('from', timeRangeStart);
      if (timeRangeEnd) params.append('to', timeRangeEnd);
      if (deviceGroupFilter !== 'all') params.append('device_group', deviceGroupFilter);
      if (selectedTags.length > 0) params.append('tags', selectedTags.join(','));
      
      const { apiClient } = await import('$lib/api/client');
      const response = await apiClient.get<any>(`/api/pa/timewarp/snapshots?${params.toString()}`);
      snapshots = response.snapshots || [];
      applySorting();
      
      // Update available tags
      availableTags = [...new Set(snapshots.flatMap(s => s.tags || []))];
    } catch (err) {
      console.error('Failed to load snapshots:', err);
      addNotification('Failed to load snapshots', 'error');
      snapshots = [];
    } finally {
      loading = false;
    }
  }

  async function loadCurrentConfig() {
    if (!$activeConnection) return;
    
    try {
      const { apiClient } = await import('$lib/api/client');
      const [deviceGroups, rulesResponse, health] = await Promise.all([
        apiClient.get<string[]>('/api/pa/device-groups'),
        apiClient.post<any[]>('/api/policy/rules-with-groups', { deviceGroup: null }),
        apiClient.get<any>('/api/pa/health/overview').catch(() => null)
      ]);
      const [rules] = Array.isArray(rulesResponse) ? rulesResponse : [rulesResponse[0], rulesResponse[1]];
      
      currentConfig = {
        timestamp: new Date().toISOString(),
        device_groups: deviceGroups,
        rules: rules,
        health: health
      };
    } catch (err) {
      console.error('Failed to load current config:', err);
    }
  }

  async function loadSchedules() {
    if (!$activeConnection) return;
    
    try {
      const params = new URLSearchParams();
      if (selectedDeviceGroup && selectedDeviceGroup !== 'Shared') {
        params.append('deviceGroup', selectedDeviceGroup);
      }
      const response = await apiClient.get<any>(`/api/pa/timewarp/schedules?${params.toString()}`);
      schedules = response.schedules || [];
    } catch (err) {
      console.error('Failed to load schedules:', err);
      schedules = [];
    }
  }

  async function loadHealthTrend() {
    if (!$activeConnection) return;
    
    try {
      const response = await apiClient.get<any>('/api/pa/timewarp/health-trend?days=30');
      healthTrendData = response.trend || [];
    } catch (err) {
      console.error('Failed to load health trend:', err);
      healthTrendData = [];
    }
  }

  async function createSnapshot(type: string = 'manual', description?: string, tags?: string[]) {
    if (!$activeConnection) return;
    
    creatingSnapshot = true;
    try {
      const response = await apiClient.post<any>('/api/pa/timewarp/snapshots/create', {
        method: 'POST',
        body: JSON.stringify({
          type,
          description,
          tags: tags || [],
          include_health: true
        }),
        headers: {
          'Content-Type': 'application/json'
        }
      });
      
      await loadSnapshots();
      addNotification(`Snapshot created successfully`, 'success');
      return response;
    } catch (err) {
      console.error('Failed to create snapshot:', err);
      addNotification('Failed to create snapshot', 'error');
      throw err;
    } finally {
      creatingSnapshot = false;
    }
  }

  async function deleteSnapshot(snapshotId: string) {
    if (!confirm('Are you sure you want to delete this snapshot? This action cannot be undone.')) {
      return;
    }
    
    try {
      await apiClient.delete(`/api/pa/timewarp/snapshots/${snapshotId}`);
      
      await loadSnapshots();
      if (selectedSnapshot?.id === snapshotId) {
        selectedSnapshot = null;
      }
      addNotification('Snapshot deleted successfully', 'success');
    } catch (err) {
      console.error('Failed to delete snapshot:', err);
      addNotification('Failed to delete snapshot', 'error');
    }
  }

  async function lockSnapshot(snapshotId: string, lock: boolean) {
    try {
      await apiCall<any>(`/api/pa/timewarp/snapshots/${snapshotId}/lock`, {
        method: 'PUT',
        body: JSON.stringify({ locked: lock }),
        headers: { 'Content-Type': 'application/json' }
      });
      
      await loadSnapshots();
      addNotification(`Snapshot ${lock ? 'locked' : 'unlocked'} successfully`, 'success');
    } catch (err) {
      console.error('Failed to toggle lock:', err);
      addNotification('Failed to toggle lock', 'error');
    }
  }

  async function setBaseline(snapshotId: string) {
    try {
      await apiClient.post(`/api/pa/timewarp/snapshots/${snapshotId}/set-baseline`, {
        method: 'PUT'
      });
      
      await loadSnapshots();
      addNotification('Baseline set successfully', 'success');
    } catch (err) {
      console.error('Failed to set baseline:', err);
      addNotification('Failed to set baseline', 'error');
    }
  }

  async function addAnnotation(snapshotId: string) {
    if (!annotationText.trim()) return;
    
    try {
      await apiClient.post(`/api/pa/timewarp/snapshots/${snapshotId}/annotations`, {
        method: 'POST',
        body: JSON.stringify({
          content: annotationText,
          type: annotationType
        }),
        headers: { 'Content-Type': 'application/json' }
      });
      
      await loadSnapshots();
      showAnnotationModal = false;
      annotationText = '';
      addNotification('Annotation added successfully', 'success');
    } catch (err) {
      console.error('Failed to add annotation:', err);
      addNotification('Failed to add annotation', 'error');
    }
  }

  async function replayToTimestamp(timestamp: string) {
    if (!$activeConnection) return;
    
    loading = true;
    try {
      const response = await apiClient.post<any>('/api/pa/timewarp/replay', {
        method: 'POST',
        body: JSON.stringify({ timestamp }),
        headers: { 'Content-Type': 'application/json' }
      });
      replayState = response;
      selectedSnapshot = snapshots.find(s => s.id === response.snapshot_id) || null;
      activeView = 'snapshots';
      addNotification('Configuration replayed successfully', 'success');
    } catch (err) {
      console.error('Failed to replay:', err);
      addNotification('Failed to replay configuration', 'error');
    } finally {
      loading = false;
    }
  }

  async function compareSnapshots() {
    if (!$activeConnection || !diffSnapshot1 || !diffSnapshot2) return;
    
    loading = true;
    try {
      const response = await apiClient.get<any>(`/api/pa/timewarp/compare/${diffSnapshot1.id}/${diffSnapshot2.id}`);
      diffResult = response.diff;
      activeView = 'diff';
    } catch (err) {
      console.error('Failed to compare snapshots:', err);
      addNotification('Failed to compare snapshots', 'error');
    } finally {
      loading = false;
    }
  }

  async function detectDrift() {
    if (!$activeConnection || !baselineSnapshot) return;
    
    loading = true;
    try {
      const params = new URLSearchParams();
      if (selectedDeviceGroup && selectedDeviceGroup !== 'Shared') {
        params.append('deviceGroup', selectedDeviceGroup);
      }
      const response = await apiClient.get<any>(`/api/pa/timewarp/drift/${baselineSnapshot.id}?${params.toString()}`);
      driftReport = response.drift;
      activeView = 'drift';
    } catch (err) {
      console.error('Failed to detect drift:', err);
      addNotification('Failed to detect drift', 'error');
    } finally {
      loading = false;
    }
  }

  async function generateRollbackPlan(targetSnapshotId: string, strategy: 'full' | 'selective' | 'incremental' = 'selective') {
    if (!$activeConnection) return;
    
    loading = true;
    try {
      const response = await apiCall<any>('/api/pa/timewarp/rollback/plan', {
        method: 'POST',
        body: JSON.stringify({
          target_snapshot_id: targetSnapshotId,
          strategy
        }),
        headers: { 'Content-Type': 'application/json' }
      });
      rollbackPlan = response.plan;
      activeView = 'rollback';
    } catch (err) {
      console.error('Failed to generate rollback plan:', err);
      addNotification('Failed to generate rollback plan', 'error');
    } finally {
      loading = false;
    }
  }

  async function executeRollback() {
    if (!rollbackPlan) return;
    
    if (!confirm('Are you sure you want to execute this rollback? This will modify your Panorama configuration.')) {
      return;
    }
    
    loading = true;
    try {
      await apiClient.post(`/api/pa/timewarp/rollback/${rollbackPlan.id}/execute`, {
        method: 'POST'
      });
      
      addNotification('Rollback started', 'success');
      // Poll for status updates
      await pollRollbackStatus();
    } catch (err) {
      console.error('Failed to execute rollback:', err);
      addNotification('Failed to execute rollback', 'error');
    } finally {
      loading = false;
    }
  }

  async function pollRollbackStatus() {
    if (!rollbackPlan) return;
    
    const poll = async () => {
      const params = new URLSearchParams();
      if (rollbackPlan) {
        params.append('planId', rollbackPlan.id);
      }
      const response = await apiClient.get<any>(`/api/pa/timewarp/rollback/${rollbackPlan!.id}/status?${params.toString()}`);
      rollbackPlan = response.plan;
      
      if (rollbackPlan && !['completed', 'failed'].includes(rollbackPlan.status)) {
        setTimeout(poll, 2000);
      } else if (rollbackPlan?.status === 'completed') {
        addNotification('Rollback completed successfully', 'success');
        await loadSnapshots();
      } else if (rollbackPlan?.status === 'failed') {
        addNotification('Rollback failed', 'error');
      }
    };
    
    await poll();
  }

  async function exportSnapshot(snapshot: Snapshot, format: 'json' | 'yaml' | 'xml' = 'json') {
    try {
      const response = await apiCall<Blob>(`/api/pa/timewarp/snapshots/${snapshot.id}/export?format=${format}`, {
        method: 'GET',
        responseType: 'blob'
      });
      
      const url = URL.createObjectURL(response);
      const a = document.createElement('a');
      a.href = url;
      a.download = `snapshot_${snapshot.id}_${new Date().toISOString().split('T')[0]}.${format}`;
      a.click();
      URL.revokeObjectURL(url);
      
      addNotification('Snapshot exported successfully', 'success');
    } catch (err) {
      console.error('Failed to export snapshot:', err);
      addNotification('Failed to export snapshot', 'error');
    }
  }

  // ============================================================================
  // HELPER FUNCTIONS
  // ============================================================================

  function addNotification(message: string, type: 'success' | 'error' | 'warning' | 'info') {
    if (!showNotifications) return;
    
    const notification = {
      id: crypto.randomUUID(),
      message,
      type,
      timestamp: new Date().toISOString()
    };
    
    recentNotifications = [notification, ...recentNotifications.slice(0, 4)];
    
    // Auto-dismiss after 5 seconds
    setTimeout(() => {
      recentNotifications = recentNotifications.filter(n => n.id !== notification.id);
    }, 5000);
  }

  function formatDate(dateStr: string): string {
    try {
      const date = new Date(dateStr);
      return date.toLocaleString('en-US', { 
        month: 'short', 
        day: 'numeric', 
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit'
      });
    } catch {
      return dateStr;
    }
  }

  function formatRelativeTime(dateStr: string): string {
    const date = new Date(dateStr);
    const now = new Date();
    const diff = now.getTime() - date.getTime();
    
    if (diff < 60000) return 'just now';
    if (diff < 3600000) return `${Math.floor(diff / 60000)}m ago`;
    if (diff < 86400000) return `${Math.floor(diff / 3600000)}h ago`;
    if (diff < 604800000) return `${Math.floor(diff / 86400000)}d ago`;
    return formatDate(dateStr);
  }

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1048576) return `${(bytes / 1024).toFixed(2)} KB`;
    return `${(bytes / 1048576).toFixed(2)} MB`;
  }

  function getSnapshotTypeIcon(type: string) {
    switch (type) {
      case 'full': return Database;
      case 'commit': return GitMerge;
      case 'scheduled': return Clock;
      case 'manual': return Camera;
      case 'baseline': return Flag;
      case 'emergency': return AlertTriangle;
      case 'prechange': return Milestone;
      case 'postchange': return CheckCircle;
      default: return History;
    }
  }

  function getSnapshotTypeColor(type: string): string {
    switch (type) {
      case 'full': return 'bg-blue-500/20 text-blue-400 border-blue-500/30';
      case 'commit': return 'bg-green-500/20 text-green-400 border-green-500/30';
      case 'scheduled': return 'bg-purple-500/20 text-purple-400 border-purple-500/30';
      case 'manual': return 'bg-yellow-500/20 text-yellow-400 border-yellow-500/30';
      case 'baseline': return 'bg-cyan-500/20 text-cyan-400 border-cyan-500/30';
      case 'emergency': return 'bg-red-500/20 text-red-400 border-red-500/30';
      case 'prechange': return 'bg-orange-500/20 text-orange-400 border-orange-500/30';
      case 'postchange': return 'bg-emerald-500/20 text-emerald-400 border-emerald-500/30';
      default: return 'bg-ghost-surface text-ghost-muted border-ghost-border';
    }
  }

  function getSeverityColor(severity: string): string {
    switch (severity) {
      case 'critical': return 'text-red-500';
      case 'high': return 'text-orange-500';
      case 'medium': return 'text-yellow-500';
      case 'low': return 'text-blue-500';
      default: return 'text-ghost-muted';
    }
  }

  function getHealthScoreColor(score: number): string {
    if (score >= 80) return 'text-neon-green';
    if (score >= 60) return 'text-yellow-400';
    if (score >= 40) return 'text-orange-400';
    return 'text-red-400';
  }

  function getHealthScoreGradient(score: number): string {
    if (score >= 80) return 'from-green-500 to-emerald-400';
    if (score >= 60) return 'from-yellow-500 to-amber-400';
    if (score >= 40) return 'from-orange-500 to-red-400';
    return 'from-red-500 to-rose-600';
  }

  function getDriftLevelColor(level: string): string {
    switch (level) {
      case 'none': return 'text-green-400';
      case 'minimal': return 'text-blue-400';
      case 'moderate': return 'text-yellow-400';
      case 'significant': return 'text-orange-400';
      case 'critical': return 'text-red-400';
      default: return 'text-ghost-muted';
    }
  }

  function applySorting() {
    snapshots = [...snapshots].sort((a, b) => {
      let comparison = 0;
      
      switch (sortBy) {
        case 'timestamp':
          comparison = new Date(a.timestamp).getTime() - new Date(b.timestamp).getTime();
          break;
        case 'size':
          comparison = a.size_bytes - b.size_bytes;
          break;
        case 'type':
          comparison = a.snapshot_type.localeCompare(b.snapshot_type);
          break;
      }
      
      return sortOrder === 'desc' ? -comparison : comparison;
    });
  }

  // Reactive filtering and sorting
  $: filteredSnapshots = snapshots
    .filter(s => {
      if (snapshotTypeFilter !== 'all' && s.snapshot_type !== snapshotTypeFilter) return false;
      if (deviceGroupFilter !== 'all' && s.device_group !== deviceGroupFilter) return false;
      if (searchQuery) {
        const query = searchQuery.toLowerCase();
        const matchesId = s.id.toLowerCase().includes(query);
        const matchesDescription = s.metadata?.change_description?.toLowerCase().includes(query);
        const matchesTags = s.tags?.some(t => t.toLowerCase().includes(query));
        if (!matchesId && !matchesDescription && !matchesTags) return false;
      }
      if (selectedTags.length > 0 && !selectedTags.some(t => s.tags?.includes(t))) return false;
      return true;
    });

  $: deviceGroups = [...new Set(snapshots.map(s => s.device_group).filter(Boolean))];
  $: minTimestamp = snapshots.length > 0 ? Math.min(...snapshots.map(s => new Date(s.timestamp).getTime())) : Date.now() - (90 * 24 * 60 * 60 * 1000);
  $: maxTimestamp = snapshots.length > 0 ? Math.max(...snapshots.map(s => new Date(s.timestamp).getTime())) : Date.now();
  $: sliderValue = selectedTimestamp ? selectedTimestamp.getTime() : maxTimestamp;
  $: baselineSnapshots = snapshots.filter(s => s.snapshot_type === 'baseline');
</script>

<svelte:head>
  <title>Panorama Timewarp - PA \ CNTRL</title>
</svelte:head>

<!-- Notifications Toast Container -->
{#if recentNotifications.length > 0}
  <div class="fixed top-4 right-4 z-50 space-y-2">
    {#each recentNotifications as notification (notification.id)}
      <div
        in:fly={{ x: 100, duration: 300 }}
        out:fade={{ duration: 200 }}
        class="flex items-center gap-3 px-4 py-3 rounded-lg shadow-lg backdrop-blur-sm border
          {notification.type === 'success' ? 'bg-green-500/20 border-green-500/30 text-green-400' : ''}
          {notification.type === 'error' ? 'bg-red-500/20 border-red-500/30 text-red-400' : ''}
          {notification.type === 'warning' ? 'bg-yellow-500/20 border-yellow-500/30 text-yellow-400' : ''}
          {notification.type === 'info' ? 'bg-blue-500/20 border-blue-500/30 text-blue-400' : ''}"
      >
        {#if notification.type === 'success'}
          <CheckCircle class="w-5 h-5" />
        {:else if notification.type === 'error'}
          <XCircle class="w-5 h-5" />
        {:else if notification.type === 'warning'}
          <AlertTriangle class="w-5 h-5" />
        {:else}
          <Info class="w-5 h-5" />
        {/if}
        <span class="text-sm font-medium">{notification.message}</span>
        <button
          on:click={() => recentNotifications = recentNotifications.filter(n => n.id !== notification.id)}
          class="ml-2 opacity-60 hover:opacity-100"
        >
          <X class="w-4 h-4" />
        </button>
      </div>
    {/each}
  </div>
{/if}

<div class="space-y-6 {isFullscreen ? 'fixed inset-0 z-40 bg-ghost-background p-6 overflow-auto' : ''}">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div class="flex items-center gap-4">
      <div class="w-12 h-12 rounded-xl bg-gradient-to-br from-neon-cyan/20 to-neon-purple/20 flex items-center justify-center border border-neon-cyan/30">
        <History class="w-6 h-6 text-neon-cyan" />
      </div>
      <div>
        <h1 class="text-3xl font-bold bg-gradient-to-r from-neon-cyan to-neon-purple bg-clip-text text-transparent">
          Panorama Timewarp
        </h1>
        <p class="text-ghost-muted flex items-center gap-2">
          <span>Historical configuration & health replay</span>
          {#if autoRefresh}
            <span class="flex items-center gap-1 text-xs text-neon-cyan">
              <Activity class="w-3 h-3 animate-pulse" />
              Auto-refresh on
            </span>
          {/if}
        </p>
      </div>
    </div>
    
    <div class="flex items-center gap-3">
      <!-- Quick Stats -->
      {#if snapshots.length > 0}
        <div class="hidden lg:flex items-center gap-4 px-4 py-2 bg-ghost-surface/50 rounded-lg border border-ghost-border">
          <div class="text-center">
            <p class="text-lg font-bold text-ghost-text">{snapshots.length}</p>
            <p class="text-xs text-ghost-muted">Snapshots</p>
          </div>
          <div class="w-px h-8 bg-ghost-border" />
          <div class="text-center">
            <p class="text-lg font-bold text-ghost-text">{baselineSnapshots.length}</p>
            <p class="text-xs text-ghost-muted">Baselines</p>
          </div>
          <div class="w-px h-8 bg-ghost-border" />
          <div class="text-center">
            <p class="text-lg font-bold text-ghost-text">{formatBytes(snapshots.reduce((acc, s) => acc + s.size_bytes, 0))}</p>
            <p class="text-xs text-ghost-muted">Total Size</p>
          </div>
        </div>
      {/if}
      
      <!-- Action Buttons -->
      <button
        on:click={toggleAutoRefresh}
        class="p-2 rounded-lg transition-colors {autoRefresh ? 'bg-neon-cyan/20 text-neon-cyan' : 'bg-ghost-surface text-ghost-muted hover:text-ghost-text'}"
        title="Toggle auto-refresh"
      >
        <Timer class="w-5 h-5" />
      </button>
      
      <button
        on:click={() => showNotifications = !showNotifications}
        class="p-2 rounded-lg bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
        title="Toggle notifications"
      >
        {#if showNotifications}
          <Bell class="w-5 h-5" />
        {:else}
          <BellOff class="w-5 h-5" />
        {/if}
      </button>
      
      <button
        on:click={() => isFullscreen = !isFullscreen}
        class="p-2 rounded-lg bg-ghost-surface text-ghost-muted hover:text-ghost-text transition-colors"
        title="Toggle fullscreen"
      >
        {#if isFullscreen}
          <Minimize2 class="w-5 h-5" />
        {:else}
          <Maximize2 class="w-5 h-5" />
        {/if}
      </button>
      
      <button 
        on:click={loadSnapshots}
        disabled={loading}
        class="flex items-center gap-2 px-4 py-2 bg-ghost-surface border border-ghost-border rounded-lg hover:border-neon-cyan/50 transition-colors disabled:opacity-50"
      >
        {#if loading}
          <RefreshCw class="w-4 h-4 animate-spin" />
        {:else}
          <RefreshCw class="w-4 h-4" />
        {/if}
        <span class="hidden sm:inline">Refresh</span>
      </button>
      
      <button
        on:click={() => createSnapshot('manual')}
        disabled={creatingSnapshot || !$activeConnection}
        class="neon-button flex items-center gap-2"
      >
        {#if creatingSnapshot}
          <RefreshCw class="w-4 h-4 animate-spin" />
        {:else}
          <Camera class="w-4 h-4" />
        {/if}
        <span>Create Snapshot</span>
      </button>
    </div>
  </div>

  {#if !$activeConnection}
    {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
    <div class="glass-card p-12 text-center" in:fade>
      <div class="mx-auto w-20 h-20 bg-gradient-to-br from-ghost-surface to-ghost-border rounded-full flex items-center justify-center mb-6">
        <History class="w-10 h-10 text-ghost-muted" />
      </div>
      <h2 class="text-2xl font-semibold mb-4">{errorMsg.title}</h2>
      <p class="text-ghost-muted max-w-2xl mx-auto mb-6">
        {errorMsg.message}
      </p>
      <a href="/connections" class="neon-button inline-flex items-center gap-2">
        <Network class="w-4 h-4" />
        Configure Connections
      </a>
    </div>
  {:else}
    <!-- Navigation Tabs -->
    <div class="flex items-center gap-1 p-1 bg-ghost-surface/30 rounded-xl border border-ghost-border overflow-x-auto">
      {#each viewTabs as tab}
        <button
          on:click={() => activeView = tab.id}
          class="flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm font-medium transition-all whitespace-nowrap
            {activeView === tab.id 
              ? 'bg-neon-cyan/10 text-neon-cyan shadow-lg shadow-neon-cyan/10' 
              : 'text-ghost-muted hover:text-ghost-text hover:bg-ghost-surface'}"
        >
          <svelte:component this={tab.icon} class="w-4 h-4" />
          <span>{tab.label}</span>
          <kbd class="hidden xl:inline-block px-1.5 py-0.5 text-[10px] bg-ghost-surface rounded border border-ghost-border">
            {tab.shortcut}
          </kbd>
        </button>
      {/each}
    </div>

    <!-- Search and Filters Bar -->
    <div class="flex flex-wrap items-center gap-4">
      <!-- Search -->
      <div class="relative flex-1 min-w-64">
        <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted" />
        <input
          id="snapshot-search"
          type="text"
          bind:value={searchQuery}
          placeholder="Search snapshots... (Ctrl+F)"
          class="w-full pl-10 pr-4 py-2.5 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text placeholder:text-ghost-muted focus:border-neon-cyan/50 focus:ring-1 focus:ring-neon-cyan/20 transition-all"
        />
      </div>
      
      <!-- Filters -->
      <div class="flex items-center gap-2">
        <select
          bind:value={snapshotTypeFilter}
          on:change={loadSnapshots}
          class="px-3 py-2.5 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text text-sm focus:border-neon-cyan/50"
        >
          <option value="all">All Types</option>
          <option value="full">Full</option>
          <option value="commit">Commit</option>
          <option value="scheduled">Scheduled</option>
          <option value="manual">Manual</option>
          <option value="baseline">Baseline</option>
          <option value="emergency">Emergency</option>
        </select>
        
        <select
          bind:value={deviceGroupFilter}
          on:change={loadSnapshots}
          class="px-3 py-2.5 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text text-sm focus:border-neon-cyan/50"
        >
          <option value="all">All Device Groups</option>
          {#each deviceGroups as dg}
            <option value={dg}>{dg}</option>
          {/each}
        </select>
        
        <!-- Date Range -->
        <div class="flex items-center gap-2 px-3 py-2 bg-ghost-surface border border-ghost-border rounded-lg">
          <Calendar class="w-4 h-4 text-ghost-muted" />
          <input
            type="date"
            bind:value={timeRangeStart}
            on:change={loadSnapshots}
            class="bg-transparent text-ghost-text text-sm border-none focus:ring-0 w-32"
          />
          <span class="text-ghost-muted">to</span>
          <input
            type="date"
            bind:value={timeRangeEnd}
            on:change={loadSnapshots}
            class="bg-transparent text-ghost-text text-sm border-none focus:ring-0 w-32"
          />
        </div>
        
        <!-- Sort -->
        <div class="flex items-center">
          <select
            bind:value={sortBy}
            on:change={applySorting}
            class="px-3 py-2.5 bg-ghost-surface border border-ghost-border rounded-l-lg text-ghost-text text-sm focus:border-neon-cyan/50"
          >
            <option value="timestamp">Date</option>
            <option value="size">Size</option>
            <option value="type">Type</option>
          </select>
          <button
            on:click={() => { sortOrder = sortOrder === 'asc' ? 'desc' : 'asc'; applySorting(); }}
            class="px-3 py-2.5 bg-ghost-surface border border-ghost-border border-l-0 rounded-r-lg text-ghost-muted hover:text-ghost-text"
          >
            <ArrowUpDown class="w-4 h-4" />
          </button>
        </div>
        
        <!-- Layout Toggle -->
        <div class="flex items-center border border-ghost-border rounded-lg overflow-hidden">
            {#each ['list', 'grid', 'compact'] as mode}
              <button
                on:click={() => setLayoutMode(mode)}
              class="p-2.5 transition-colors {layoutMode === mode ? 'bg-neon-cyan/10 text-neon-cyan' : 'bg-ghost-surface text-ghost-muted hover:text-ghost-text'}"
            >
              {#if mode === 'list'}
                <List class="w-4 h-4" />
              {:else if mode === 'grid'}
                <LayoutGrid class="w-4 h-4" />
              {:else}
                <Layers class="w-4 h-4" />
              {/if}
            </button>
          {/each}
        </div>
      </div>
    </div>

    <!-- Tags Filter -->
    {#if availableTags.length > 0}
      <div class="flex items-center gap-2 flex-wrap">
        <Tag class="w-4 h-4 text-ghost-muted" />
        {#each availableTags as tag}
          <button
            on:click={() => {
              if (selectedTags.includes(tag)) {
                selectedTags = selectedTags.filter(t => t !== tag);
              } else {
                selectedTags = [...selectedTags, tag];
              }
            }}
            class="px-2 py-1 text-xs rounded-full border transition-colors
              {selectedTags.includes(tag) 
                ? 'bg-neon-cyan/20 text-neon-cyan border-neon-cyan/30' 
                : 'bg-ghost-surface text-ghost-muted border-ghost-border hover:border-ghost-muted'}"
          >
            {tag}
          </button>
        {/each}
        {#if selectedTags.length > 0}
          <button
            on:click={() => selectedTags = []}
            class="text-xs text-ghost-muted hover:text-ghost-text"
          >
            Clear all
          </button>
        {/if}
      </div>
    {/if}

    <!-- Main Content Area -->
    <div class="min-h-[600px]">
      <!-- Timeline View -->
      {#if activeView === 'timeline'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <div class="flex items-center justify-between mb-6">
              <h2 class="text-xl font-semibold flex items-center gap-3">
                <Clock class="w-5 h-5 text-neon-cyan" />
                Time Travel
              </h2>
              <div class="flex items-center gap-2">
                <button
                  on:click={() => timelineZoom = Math.max(0.5, timelineZoom - 0.25)}
                  class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                >
                  <ZoomOut class="w-4 h-4" />
                </button>
                <span class="text-sm text-ghost-muted w-16 text-center">{(timelineZoom * 100).toFixed(0)}%</span>
                <button
                  on:click={() => timelineZoom = Math.min(3, timelineZoom + 0.25)}
                  class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                >
                  <ZoomIn class="w-4 h-4" />
                </button>
              </div>
            </div>
            
            {#if snapshots.length === 0}
              <div class="text-center py-16">
                <div class="w-20 h-20 mx-auto mb-6 bg-ghost-surface rounded-full flex items-center justify-center">
                  <History class="w-10 h-10 text-ghost-muted" />
                </div>
                <h3 class="text-xl font-semibold mb-2">No snapshots yet</h3>
                <p class="text-ghost-muted mb-6">Create your first snapshot to start tracking configuration changes</p>
                <button
                  on:click={() => createSnapshot('manual')}
                  disabled={creatingSnapshot}
                  class="neon-button"
                >
                  <Camera class="w-4 h-4" />
                  Create First Snapshot
                </button>
              </div>
            {:else}
              <!-- Time Slider -->
              <div class="mb-8">
                <div class="flex items-center justify-between mb-3">
                  <label for="time-slider-input" class="text-sm text-ghost-muted">
                    Select Point in Time
                  </label>
                  {#if selectedTimestamp}
                    <span class="text-sm font-medium text-neon-cyan">
                      {formatDate(selectedTimestamp.toISOString())}
                    </span>
                  {/if}
                </div>
                <div class="relative">
                  <input
                    id="time-slider-input"
                    type="range"
                    min={minTimestamp}
                    max={maxTimestamp}
                    value={sliderValue}
                    on:input={(e) => {
                      const time = parseInt(e.currentTarget.value);
                      selectedTimestamp = new Date(time);
                    }}
                    class="w-full h-3 bg-ghost-surface rounded-lg appearance-none cursor-pointer accent-neon-cyan"
                  />
                  <div class="absolute left-0 right-0 top-6 flex justify-between text-xs text-ghost-muted">
                    <span>{formatDate(new Date(minTimestamp).toISOString())}</span>
                    <span>{formatDate(new Date(maxTimestamp).toISOString())}</span>
                  </div>
                </div>
                
                {#if selectedTimestamp}
                  <div class="mt-8 flex items-center gap-4">
                    <button
                      on:click={() => replayToTimestamp(selectedTimestamp?.toISOString() || '')}
                      disabled={loading}
                      class="neon-button flex items-center gap-2"
                    >
                      <Play class="w-4 h-4" />
                      Replay to This Time
                    </button>
                    <button
                      on:click={() => {
                        const nearestSnapshot = snapshots.reduce((prev, curr) => {
                          const prevDiff = Math.abs(new Date(prev.timestamp).getTime() - (selectedTimestamp?.getTime() || 0));
                          const currDiff = Math.abs(new Date(curr.timestamp).getTime() - (selectedTimestamp?.getTime() || 0));
                          return currDiff < prevDiff ? curr : prev;
                        });
                        selectedSnapshot = nearestSnapshot;
                        activeView = 'snapshots';
                      }}
                      class="ghost-button flex items-center gap-2"
                    >
                      <Eye class="w-4 h-4" />
                      View Nearest Snapshot
                    </button>
                    <button
                      on:click={() => {
                        const nearestSnapshot = snapshots.reduce((prev, curr) => {
                          const prevDiff = Math.abs(new Date(prev.timestamp).getTime() - (selectedTimestamp?.getTime() || 0));
                          const currDiff = Math.abs(new Date(curr.timestamp).getTime() - (selectedTimestamp?.getTime() || 0));
                          return currDiff < prevDiff ? curr : prev;
                        });
                        diffSnapshot1 = nearestSnapshot;
                        diffSnapshot2 = snapshots[0]; // Latest
                        compareSnapshots();
                      }}
                      class="ghost-button flex items-center gap-2"
                    >
                      <GitCompare class="w-4 h-4" />
                      Compare with Current
                    </button>
                  </div>
                {/if}
              </div>

              <!-- Timeline Visualization -->
              <div class="border border-ghost-border rounded-xl p-6 bg-ghost-surface/30">
                <div class="flex items-center justify-between mb-4">
                  <h3 class="font-semibold flex items-center gap-2">
                    <Activity class="w-4 h-4 text-neon-cyan" />
                    Snapshot Timeline
                  </h3>
                  <span class="text-sm text-ghost-muted">
                    {filteredSnapshots.length} snapshot{filteredSnapshots.length !== 1 ? 's' : ''}
                  </span>
                </div>
                
                <div class="relative h-48 overflow-x-auto" style="transform: scaleX({timelineZoom}); transform-origin: left;">
                  <!-- Timeline Line -->
                  <div class="absolute top-1/2 left-0 right-0 h-1 bg-gradient-to-r from-neon-cyan/20 via-neon-purple/20 to-neon-cyan/20 rounded-full" />
                  
                  <!-- Snapshot Markers -->
                  {#each filteredSnapshots.slice(0, 100) as snapshot, i}
                    {@const snapTime = new Date(snapshot.timestamp).getTime()}
                    {@const position = ((snapTime - minTimestamp) / (maxTimestamp - minTimestamp)) * 100}
                    <div
                      class="absolute top-1/2 -translate-y-1/2 cursor-pointer group"
                      style="left: {position}%"
                      on:click={() => {
                        selectedSnapshot = snapshot;
                        activeView = 'snapshots';
                      }}
                      on:keydown={(e) => e.key === 'Enter' && (selectedSnapshot = snapshot, activeView = 'snapshots')}
                      role="button"
                      tabindex="0"
                    >
                      <!-- Marker -->
                      <div class="relative">
                        <div class="w-4 h-4 rounded-full border-2 transition-all group-hover:scale-125
                          {snapshot.snapshot_type === 'baseline' ? 'bg-cyan-400 border-cyan-400' : ''}
                          {snapshot.snapshot_type === 'commit' ? 'bg-green-400 border-green-400' : ''}
                          {snapshot.snapshot_type === 'emergency' ? 'bg-red-400 border-red-400' : ''}
                          {!['baseline', 'commit', 'emergency'].includes(snapshot.snapshot_type) ? 'bg-neon-cyan border-neon-cyan' : ''}"
                        />
                        
                        <!-- Tooltip -->
                        <div class="absolute bottom-full left-1/2 -translate-x-1/2 mb-2 opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none z-10">
                          <div class="bg-ghost-background border border-ghost-border rounded-lg p-3 shadow-xl whitespace-nowrap">
                            <p class="font-semibold text-sm">{formatDate(snapshot.timestamp)}</p>
                            <p class="text-xs text-ghost-muted capitalize">{snapshot.snapshot_type}</p>
                            {#if snapshot.metadata?.change_description}
                              <p class="text-xs text-ghost-muted mt-1 max-w-48 truncate">
                                {snapshot.metadata.change_description}
                              </p>
                            {/if}
                          </div>
                        </div>
                      </div>
                      
                      <!-- Vertical Line -->
                      <div class="absolute top-full left-1/2 -translate-x-1/2 w-px h-8 bg-ghost-border opacity-0 group-hover:opacity-100 transition-opacity" />
                    </div>
                  {/each}
                  
                  <!-- Selected Time Indicator -->
                  {#if selectedTimestamp}
                    {@const selectedPosition = ((selectedTimestamp.getTime() - minTimestamp) / (maxTimestamp - minTimestamp)) * 100}
                    <div
                      class="absolute top-0 bottom-0 w-0.5 bg-yellow-400 pointer-events-none"
                      style="left: {selectedPosition}%"
                      in:fade
                    >
                      <div class="absolute top-0 left-1/2 -translate-x-1/2 w-3 h-3 bg-yellow-400 rounded-full" />
                      <div class="absolute bottom-0 left-1/2 -translate-x-1/2 w-3 h-3 bg-yellow-400 rounded-full" />
                    </div>
                  {/if}
                </div>
              </div>
            {/if}
          </div>

          <!-- Recent Activity -->
          <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <div class="glass-card p-6">
              <h3 class="font-semibold mb-4 flex items-center gap-2">
                <Clock class="w-4 h-4 text-neon-cyan" />
                Recent Snapshots
              </h3>
              <div class="space-y-3 max-h-80 overflow-y-auto">
                {#each filteredSnapshots.slice(0, 10) as snapshot}
                  <div
                    class="flex items-center justify-between p-3 bg-ghost-surface/50 rounded-lg hover:bg-ghost-surface cursor-pointer transition-colors"
                    on:click={() => { selectedSnapshot = snapshot; activeView = 'snapshots'; }}
                    on:keydown={(e) => e.key === 'Enter' && (selectedSnapshot = snapshot, activeView = 'snapshots')}
                    role="button"
                    tabindex="0"
                  >
                    <div class="flex items-center gap-3">
                      <div class="w-8 h-8 rounded-lg {getSnapshotTypeColor(snapshot.snapshot_type)} flex items-center justify-center">
                        <svelte:component this={getSnapshotTypeIcon(snapshot.snapshot_type)} class="w-4 h-4" />
                      </div>
                      <div>
                        <p class="font-medium text-sm">{formatRelativeTime(snapshot.timestamp)}</p>
                        <p class="text-xs text-ghost-muted capitalize">{snapshot.snapshot_type}</p>
                      </div>
                    </div>
                    <div class="text-right">
                      <p class="text-xs text-ghost-muted">{formatBytes(snapshot.size_bytes)}</p>
                      {#if snapshot.locked}
                        <Lock class="w-3 h-3 text-yellow-400 ml-auto" />
                      {/if}
                    </div>
                  </div>
                {/each}
              </div>
            </div>

            <!-- Health Trend Mini Chart -->
            <div class="glass-card p-6">
              <h3 class="font-semibold mb-4 flex items-center gap-2">
                <TrendingUp class="w-4 h-4 text-neon-green" />
                Health Trend (30 Days)
              </h3>
              {#if healthTrendData.length > 0}
                <div class="h-48 flex items-end gap-1">
                  {#each healthTrendData as point, i}
                    <div
                      class="flex-1 bg-gradient-to-t {getHealthScoreGradient(point.score)} rounded-t transition-all hover:opacity-80"
                      style="height: {point.score}%"
                      title="{formatDate(point.timestamp)}: {point.score.toFixed(1)}%"
                    />
                  {/each}
                </div>
                <div class="flex justify-between mt-2 text-xs text-ghost-muted">
                  <span>30 days ago</span>
                  <span>Today</span>
                </div>
              {:else}
                <div class="h-48 flex items-center justify-center text-ghost-muted">
                  <p>No health data available</p>
                </div>
              {/if}
            </div>
          </div>
        </div>
      {/if}

      <!-- Snapshots List View -->
      {#if activeView === 'snapshots'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <!-- Selected Snapshot Detail -->
          {#if selectedSnapshot}
            <div class="glass-card p-6" in:slide={{ duration: 300 }}>
              <div class="flex items-start justify-between mb-6">
                <div class="flex items-center gap-4">
                  <div class="w-14 h-14 rounded-xl {getSnapshotTypeColor(selectedSnapshot.snapshot_type)} flex items-center justify-center">
                    <svelte:component this={getSnapshotTypeIcon(selectedSnapshot.snapshot_type)} class="w-7 h-7" />
                  </div>
                  <div>
                    <h2 class="text-xl font-semibold">{formatDate(selectedSnapshot.timestamp)}</h2>
                    <p class="text-ghost-muted capitalize flex items-center gap-2">
                      <span>{selectedSnapshot.snapshot_type} Snapshot</span>
                      {#if selectedSnapshot.locked}
                        <span class="flex items-center gap-1 text-yellow-400">
                          <Lock class="w-3 h-3" />
                          Locked
                        </span>
                      {/if}
                      {#if selectedSnapshot.snapshot_type === 'baseline'}
                        <span class="flex items-center gap-1 text-cyan-400">
                          <Flag class="w-3 h-3" />
                          Baseline
                        </span>
                      {/if}
                    </p>
                  </div>
                </div>
                <div class="flex items-center gap-2">
                  <button
                    on:click={() => showAnnotationModal = true}
                    class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                    title="Add annotation"
                  >
                    <FileText class="w-4 h-4" />
                  </button>
                  <button
                    on:click={() => selectedSnapshot && lockSnapshot(selectedSnapshot.id, !selectedSnapshot.locked)}
                    class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                    title="{selectedSnapshot.locked ? 'Unlock' : 'Lock'} snapshot"
                  >
                    {#if selectedSnapshot.locked}
                      <Unlock class="w-4 h-4" />
                    {:else}
                      <Lock class="w-4 h-4" />
                    {/if}
                  </button>
                  <button
                    on:click={() => selectedSnapshot && setBaseline(selectedSnapshot.id)}
                    class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                    title="Set as baseline"
                    disabled={selectedSnapshot.snapshot_type === 'baseline'}
                  >
                    <Flag class="w-4 h-4" />
                  </button>
                  <button
                    on:click={() => selectedSnapshot && exportSnapshot(selectedSnapshot, 'json')}
                    class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                    title="Export snapshot"
                  >
                    <Download class="w-4 h-4" />
                  </button>
                  <button
                    on:click={() => selectedSnapshot && deleteSnapshot(selectedSnapshot.id)}
                    class="p-2 bg-ghost-surface rounded-lg hover:bg-red-500/20 hover:text-red-400 transition-colors"
                    title="Delete snapshot"
                    disabled={selectedSnapshot.locked}
                  >
                    <Trash2 class="w-4 h-4" />
                  </button>
                  <button
                    on:click={() => selectedSnapshot = null}
                    class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors"
                  >
                    <X class="w-4 h-4" />
                  </button>
                </div>
              </div>
              
              <!-- Metadata Grid -->
              <div class="grid grid-cols-2 md:grid-cols-4 gap-4 mb-6">
                <div class="bg-ghost-surface/50 rounded-lg p-4">
                  <p class="text-xs text-ghost-muted mb-1">Size</p>
                  <p class="font-semibold">{formatBytes(selectedSnapshot.size_bytes)}</p>
                </div>
                <div class="bg-ghost-surface/50 rounded-lg p-4">
                  <p class="text-xs text-ghost-muted mb-1">Device Group</p>
                  <p class="font-semibold">{selectedSnapshot.device_group || 'All'}</p>
                </div>
                <div class="bg-ghost-surface/50 rounded-lg p-4">
                  <p class="text-xs text-ghost-muted mb-1">Created By</p>
                  <p class="font-semibold">{selectedSnapshot.metadata?.created_by || 'System'}</p>
                </div>
                <div class="bg-ghost-surface/50 rounded-lg p-4">
                  <p class="text-xs text-ghost-muted mb-1">Compressed</p>
                  <p class="font-semibold">{selectedSnapshot.compressed ? 'Yes' : 'No'}</p>
                </div>
              </div>

              <!-- Tags -->
              {#if selectedSnapshot.tags && selectedSnapshot.tags.length > 0}
                <div class="flex items-center gap-2 mb-6">
                  <Tag class="w-4 h-4 text-ghost-muted" />
                  {#each selectedSnapshot.tags as tag}
                    <span class="px-2 py-1 text-xs bg-ghost-surface rounded-full border border-ghost-border">
                      {tag}
                    </span>
                  {/each}
                </div>
              {/if}

              <!-- Description -->
              {#if selectedSnapshot.metadata?.change_description}
                <div class="bg-ghost-surface/50 rounded-lg p-4 mb-6">
                  <p class="text-xs text-ghost-muted mb-1">Description</p>
                  <p class="text-sm">{selectedSnapshot.metadata.change_description}</p>
                </div>
              {/if}

              <!-- Annotations -->
              {#if selectedSnapshot.annotations && selectedSnapshot.annotations.length > 0}
                <div class="border-t border-ghost-border pt-4 mb-6">
                  <h4 class="font-semibold mb-3 flex items-center gap-2">
                    <FileText class="w-4 h-4" />
                    Annotations
                  </h4>
                  <div class="space-y-2">
                    {#each selectedSnapshot.annotations as annotation}
                      <div class="bg-ghost-surface/50 rounded-lg p-3 flex items-start gap-3">
                        <div class="w-8 h-8 rounded-full bg-ghost-surface flex items-center justify-center text-xs font-semibold">
                          {annotation.author.charAt(0).toUpperCase()}
                        </div>
                        <div class="flex-1">
                          <div class="flex items-center gap-2 mb-1">
                            <span class="font-medium text-sm">{annotation.author}</span>
                            <span class="text-xs text-ghost-muted">{formatRelativeTime(annotation.timestamp)}</span>
                            <span class="px-1.5 py-0.5 text-xs rounded capitalize
                              {annotation.type === 'approval' ? 'bg-green-500/20 text-green-400' : ''}
                              {annotation.type === 'rejection' ? 'bg-red-500/20 text-red-400' : ''}
                              {annotation.type === 'warning' ? 'bg-yellow-500/20 text-yellow-400' : ''}
                              {annotation.type === 'note' ? 'bg-blue-500/20 text-blue-400' : ''}"
                            >
                              {annotation.type}
                            </span>
                          </div>
                          <p class="text-sm text-ghost-muted">{annotation.content}</p>
                        </div>
                      </div>
                    {/each}
                  </div>
                </div>
              {/if}

              <!-- Health Metrics -->
              {#if selectedSnapshot.health_metrics}
                <div class="border-t border-ghost-border pt-4 mb-6">
                  <h4 class="font-semibold mb-3 flex items-center gap-2">
                    <Activity class="w-4 h-4" />
                    Health at Snapshot Time
                  </h4>
                  <div class="grid grid-cols-3 gap-4">
                    <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                      <p class="text-3xl font-bold {getHealthScoreColor(selectedSnapshot.health_metrics.overall_health_score)}">
                        {selectedSnapshot.health_metrics.overall_health_score.toFixed(0)}
                      </p>
                      <p class="text-xs text-ghost-muted">Health Score</p>
                    </div>
                    <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                      <p class="text-3xl font-bold text-red-400">{selectedSnapshot.health_metrics.critical_issues}</p>
                      <p class="text-xs text-ghost-muted">Critical Issues</p>
                    </div>
                    <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                      <p class="text-3xl font-bold text-yellow-400">{selectedSnapshot.health_metrics.warning_issues}</p>
                      <p class="text-xs text-ghost-muted">Warnings</p>
                    </div>
                  </div>
                </div>
              {/if}

              <!-- Actions -->
              <div class="flex items-center gap-3 pt-4 border-t border-ghost-border">
                <button
                  on:click={() => selectedSnapshot && replayToTimestamp(selectedSnapshot.timestamp)}
                  disabled={loading}
                  class="neon-button flex items-center gap-2"
                >
                  <Play class="w-4 h-4" />
                  Replay This State
                </button>
                <button
                  on:click={() => { diffSnapshot1 = selectedSnapshot; diffSnapshot2 = snapshots[0]; compareSnapshots(); }}
                  class="ghost-button flex items-center gap-2"
                >
                  <GitCompare class="w-4 h-4" />
                  Compare with Latest
                </button>
                <button
                  on:click={() => selectedSnapshot && generateRollbackPlan(selectedSnapshot.id)}
                  class="ghost-button flex items-center gap-2"
                >
                  <RotateCcw class="w-4 h-4" />
                  Create Rollback Plan
                </button>
              </div>
            </div>
          {/if}

          <!-- Snapshots List -->
          <div class="glass-card p-6">
            <div class="flex items-center justify-between mb-4">
              <h2 class="text-lg font-semibold flex items-center gap-2">
                <History class="w-5 h-5 text-neon-cyan" />
                All Snapshots
              </h2>
              <span class="text-sm text-ghost-muted">{filteredSnapshots.length} results</span>
            </div>

            {#if layoutMode === 'list'}
              <div class="space-y-2">
                {#each filteredSnapshots as snapshot (snapshot.id)}
                  <div
                    animate:flip={{ duration: 300 }}
                    class="flex items-center justify-between p-4 bg-ghost-surface/30 hover:bg-ghost-surface rounded-lg cursor-pointer transition-all border border-transparent hover:border-neon-cyan/30
                      {selectedSnapshot?.id === snapshot.id ? 'border-neon-cyan bg-neon-cyan/5' : ''}"
                    on:click={() => selectedSnapshot = snapshot}
                    on:keydown={(e) => e.key === 'Enter' && (selectedSnapshot = snapshot)}
                    role="button"
                    tabindex="0"
                  >
                    <div class="flex items-center gap-4">
                      <div class="w-10 h-10 rounded-lg {getSnapshotTypeColor(snapshot.snapshot_type)} flex items-center justify-center">
                        <svelte:component this={getSnapshotTypeIcon(snapshot.snapshot_type)} class="w-5 h-5" />
                      </div>
                      <div>
                        <div class="flex items-center gap-2">
                          <p class="font-semibold">{formatDate(snapshot.timestamp)}</p>
                          {#if snapshot.locked}
                            <Lock class="w-3 h-3 text-yellow-400" />
                          {/if}
                          {#if snapshot.snapshot_type === 'baseline'}
                            <Flag class="w-3 h-3 text-cyan-400" />
                          {/if}
                        </div>
                        <p class="text-sm text-ghost-muted">
                          {snapshot.device_group || 'All Device Groups'} • {formatBytes(snapshot.size_bytes)}
                        </p>
                      </div>
                    </div>
                    <div class="flex items-center gap-4">
                      {#if snapshot.tags && snapshot.tags.length > 0}
                        <div class="hidden md:flex items-center gap-1">
                          {#each snapshot.tags.slice(0, 3) as tag}
                            <span class="px-2 py-0.5 text-xs bg-ghost-surface rounded-full">{tag}</span>
                          {/each}
                          {#if snapshot.tags.length > 3}
                            <span class="text-xs text-ghost-muted">+{snapshot.tags.length - 3}</span>
                          {/if}
                        </div>
                      {/if}
                      <span class="px-2 py-1 rounded text-xs border {getSnapshotTypeColor(snapshot.snapshot_type)} capitalize">
                        {snapshot.snapshot_type}
                      </span>
                      <button
                        on:click|stopPropagation={() => { diffSnapshot1 = snapshot; activeView = 'diff'; }}
                        class="p-2 text-ghost-muted hover:text-neon-cyan transition-colors"
                        title="Compare"
                      >
                        <GitCompare class="w-4 h-4" />
                      </button>
                    </div>
                  </div>
                {/each}
              </div>
            {:else if layoutMode === 'grid'}
              <div class="grid grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
                {#each filteredSnapshots as snapshot (snapshot.id)}
                  <div
                    animate:flip={{ duration: 300 }}
                    class="p-4 bg-ghost-surface/30 hover:bg-ghost-surface rounded-xl cursor-pointer transition-all border border-transparent hover:border-neon-cyan/30
                      {selectedSnapshot?.id === snapshot.id ? 'border-neon-cyan bg-neon-cyan/5' : ''}"
                    on:click={() => selectedSnapshot = snapshot}
                    on:keydown={(e) => e.key === 'Enter' && (selectedSnapshot = snapshot)}
                    role="button"
                    tabindex="0"
                  >
                    <div class="flex items-center justify-between mb-3">
                      <div class="w-10 h-10 rounded-lg {getSnapshotTypeColor(snapshot.snapshot_type)} flex items-center justify-center">
                        <svelte:component this={getSnapshotTypeIcon(snapshot.snapshot_type)} class="w-5 h-5" />
                      </div>
                      <div class="flex items-center gap-1">
                        {#if snapshot.locked}<Lock class="w-3 h-3 text-yellow-400" />{/if}
                        {#if snapshot.snapshot_type === 'baseline'}<Flag class="w-3 h-3 text-cyan-400" />{/if}
                      </div>
                    </div>
                    <p class="font-semibold text-sm mb-1">{formatRelativeTime(snapshot.timestamp)}</p>
                    <p class="text-xs text-ghost-muted capitalize mb-2">{snapshot.snapshot_type}</p>
                    <div class="flex items-center justify-between text-xs">
                      <span class="text-ghost-muted">{formatBytes(snapshot.size_bytes)}</span>
                      {#if snapshot.health_metrics}
                        <span class={getHealthScoreColor(snapshot.health_metrics.overall_health_score)}>
                          {snapshot.health_metrics.overall_health_score.toFixed(0)}%
                        </span>
                      {/if}
                    </div>
                  </div>
                {/each}
              </div>
            {:else}
              <!-- Compact View -->
              <div class="overflow-x-auto">
                <table class="w-full text-sm">
                  <thead>
                    <tr class="border-b border-ghost-border text-left">
                      <th class="pb-2 font-medium text-ghost-muted">Timestamp</th>
                      <th class="pb-2 font-medium text-ghost-muted">Type</th>
                      <th class="pb-2 font-medium text-ghost-muted">Device Group</th>
                      <th class="pb-2 font-medium text-ghost-muted">Size</th>
                      <th class="pb-2 font-medium text-ghost-muted">Health</th>
                      <th class="pb-2 font-medium text-ghost-muted">Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each filteredSnapshots as snapshot (snapshot.id)}
                      <tr
                        class="border-b border-ghost-border/50 hover:bg-ghost-surface/30 cursor-pointer transition-colors
                          {selectedSnapshot?.id === snapshot.id ? 'bg-neon-cyan/5' : ''}"
                        on:click={() => selectedSnapshot = snapshot}
                      >
                        <td class="py-3">{formatDate(snapshot.timestamp)}</td>
                        <td class="py-3">
                          <span class="px-2 py-0.5 rounded text-xs capitalize {getSnapshotTypeColor(snapshot.snapshot_type)}">
                            {snapshot.snapshot_type}
                          </span>
                        </td>
                        <td class="py-3 text-ghost-muted">{snapshot.device_group || 'All'}</td>
                        <td class="py-3 text-ghost-muted">{formatBytes(snapshot.size_bytes)}</td>
                        <td class="py-3">
                          {#if snapshot.health_metrics}
                            <span class={getHealthScoreColor(snapshot.health_metrics.overall_health_score)}>
                              {snapshot.health_metrics.overall_health_score.toFixed(0)}%
                            </span>
                          {:else}
                            <span class="text-ghost-muted">—</span>
                          {/if}
                        </td>
                        <td class="py-3">
                          <div class="flex items-center gap-1">
                            {#if snapshot.locked}<Lock class="w-3 h-3 text-yellow-400" />{/if}
                            <button
                              on:click|stopPropagation={() => { diffSnapshot1 = snapshot; activeView = 'diff'; }}
                              class="p-1 text-ghost-muted hover:text-neon-cyan"
                            >
                              <GitCompare class="w-4 h-4" />
                            </button>
                          </div>
                        </td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Diff/Compare View -->
      {#if activeView === 'diff'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <div class="flex items-center justify-between mb-6">
              <h2 class="text-xl font-semibold flex items-center gap-3">
                <GitCompare class="w-5 h-5 text-neon-cyan" />
                Configuration Comparison
              </h2>
              <div class="flex items-center gap-2">
                {#each ['summary', 'unified', 'split'] as mode}
                  <button
                    on:click={() => setDiffViewMode(mode)}
                    class="px-3 py-1.5 text-sm rounded-lg transition-colors
                      {diffViewMode === mode 
                        ? 'bg-neon-cyan/10 text-neon-cyan' 
                        : 'bg-ghost-surface text-ghost-muted hover:text-ghost-text'}"
                  >
                    {mode.charAt(0).toUpperCase() + mode.slice(1)}
                  </button>
                {/each}
              </div>
            </div>

            <!-- Snapshot Selection -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
              <div>
                <label for="snapshot-1-select" class="block text-sm text-ghost-muted mb-2">Snapshot 1 (Older)</label>
                <select
                  id="snapshot-1-select"
                  bind:value={diffSnapshot1}
                  class="w-full px-4 py-3 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text focus:border-neon-cyan/50"
                >
                  <option value={null}>Select snapshot...</option>
                  {#each snapshots as snapshot}
                    <option value={snapshot}>{formatDate(snapshot.timestamp)} - {snapshot.snapshot_type}</option>
                  {/each}
                </select>
              </div>
              <div>
                <label for="snapshot-2-select" class="block text-sm text-ghost-muted mb-2">Snapshot 2 (Newer)</label>
                <select
                  id="snapshot-2-select"
                  bind:value={diffSnapshot2}
                  class="w-full px-4 py-3 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text focus:border-neon-cyan/50"
                >
                  <option value={null}>Select snapshot...</option>
                  {#each snapshots as snapshot}
                    <option value={snapshot}>{formatDate(snapshot.timestamp)} - {snapshot.snapshot_type}</option>
                  {/each}
                </select>
              </div>
            </div>

            <div class="flex items-center gap-4 mb-6">
              <button
                on:click={compareSnapshots}
                disabled={!diffSnapshot1 || !diffSnapshot2 || loading}
                class="neon-button flex items-center gap-2"
              >
                {#if loading}
                  <RefreshCw class="w-4 h-4 animate-spin" />
                {:else}
                  <GitCompare class="w-4 h-4" />
                {/if}
                Compare Snapshots
              </button>
              <label class="flex items-center gap-2 text-sm text-ghost-muted cursor-pointer">
                <input type="checkbox" bind:checked={showOnlyChanges} class="rounded" />
                Show only changes
              </label>
            </div>

            <!-- Diff Results -->
            {#if diffResult}
              <div class="space-y-6" in:fade>
                <!-- Summary Cards -->
                <div class="grid grid-cols-2 md:grid-cols-5 gap-4">
                  <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold">{diffResult.summary.total_changes}</p>
                    <p class="text-xs text-ghost-muted">Total Changes</p>
                  </div>
                  <div class="bg-green-500/10 border border-green-500/20 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold text-green-400">{diffResult.summary.additions}</p>
                    <p class="text-xs text-ghost-muted">Additions</p>
                  </div>
                  <div class="bg-yellow-500/10 border border-yellow-500/20 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold text-yellow-400">{diffResult.summary.modifications}</p>
                    <p class="text-xs text-ghost-muted">Modifications</p>
                  </div>
                  <div class="bg-red-500/10 border border-red-500/20 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold text-red-400">{diffResult.summary.deletions}</p>
                    <p class="text-xs text-ghost-muted">Deletions</p>
                  </div>
                  <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold {getSeverityColor(diffResult.impact_analysis.risk_level)}">
                      {diffResult.impact_analysis.risk_level.toUpperCase()}
                    </p>
                    <p class="text-xs text-ghost-muted">Risk Level</p>
                  </div>
                </div>

                <!-- Impact Analysis -->
                {#if diffResult.impact_analysis}
                  <div class="bg-ghost-surface/30 rounded-lg p-4 border border-ghost-border">
                    <h4 class="font-semibold mb-3 flex items-center gap-2">
                      <AlertTriangle class="w-4 h-4 text-yellow-400" />
                      Impact Analysis
                    </h4>
                    <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
                      <div>
                        <p class="text-ghost-muted">Risk Score</p>
                        <p class="font-semibold">{diffResult.impact_analysis.overall_risk_score.toFixed(2)}</p>
                      </div>
                      <div>
                        <p class="text-ghost-muted">May Block Traffic</p>
                        <p class="font-semibold {diffResult.impact_analysis.traffic_impact.may_block_traffic ? 'text-red-400' : 'text-green-400'}">
                          {diffResult.impact_analysis.traffic_impact.may_block_traffic ? 'Yes' : 'No'}
                        </p>
                      </div>
                      <div>
                        <p class="text-ghost-muted">Rollback Time</p>
                        <p class="font-semibold">{diffResult.impact_analysis.rollback_complexity.estimated_time_minutes} min</p>
                      </div>
                      <div>
                        <p class="text-ghost-muted">Affected Device Groups</p>
                        <p class="font-semibold">{diffResult.summary.affected_device_groups.length}</p>
                      </div>
                    </div>
                  </div>
                {/if}

                <!-- Rule Changes -->
                {#if diffResult.rule_changes}
                  {#if diffResult.rule_changes.added_rules.length > 0}
                    <div>
                      <h4 class="font-semibold mb-3 flex items-center gap-2 text-green-400">
                        <Plus class="w-4 h-4" />
                        Added Rules ({diffResult.rule_changes.added_rules.length})
                      </h4>
                      <div class="space-y-2 max-h-64 overflow-y-auto">
                        {#each diffResult.rule_changes.added_rules as rule}
                          <div class="bg-green-500/10 border border-green-500/20 rounded-lg p-3">
                            <div class="flex items-center justify-between">
                              <div>
                                <p class="font-mono font-semibold">{rule.name}</p>
                                <p class="text-xs text-ghost-muted">
                                  {rule.device_group} • Position {rule.position} • {rule.action}
                                </p>
                              </div>
                              <span class="px-2 py-1 text-xs bg-green-500/20 rounded">{rule.action}</span>
                            </div>
                          </div>
                        {/each}
                      </div>
                    </div>
                  {/if}

                  {#if diffResult.rule_changes.removed_rules.length > 0}
                    <div>
                      <h4 class="font-semibold mb-3 flex items-center gap-2 text-red-400">
                        <Minus class="w-4 h-4" />
                        Removed Rules ({diffResult.rule_changes.removed_rules.length})
                      </h4>
                      <div class="space-y-2 max-h-64 overflow-y-auto">
                        {#each diffResult.rule_changes.removed_rules as rule}
                          <div class="bg-red-500/10 border border-red-500/20 rounded-lg p-3">
                            <div class="flex items-center justify-between">
                              <div>
                                <p class="font-mono font-semibold">{rule.name}</p>
                                <p class="text-xs text-ghost-muted">
                                  {rule.device_group} • Position {rule.position} • {rule.action}
                                </p>
                              </div>
                              <span class="px-2 py-1 text-xs bg-red-500/20 rounded">{rule.action}</span>
                            </div>
                          </div>
                        {/each}
                      </div>
                    </div>
                  {/if}

                  {#if diffResult.rule_changes.modified_rules.length > 0}
                    <div>
                      <h4 class="font-semibold mb-3 flex items-center gap-2 text-yellow-400">
                        <ArrowLeftRight class="w-4 h-4" />
                        Modified Rules ({diffResult.rule_changes.modified_rules.length})
                      </h4>
                      <div class="space-y-4 max-h-96 overflow-y-auto">
                        {#each diffResult.rule_changes.modified_rules as ruleDiff}
                          <div class="bg-yellow-500/10 border border-yellow-500/20 rounded-lg p-4">
                            <div class="flex items-center justify-between mb-3">
                              <p class="font-mono font-semibold">{ruleDiff.rule.name}</p>
                              <span class="px-2 py-1 text-xs rounded {getSeverityColor(ruleDiff.impact_score > 0.7 ? 'high' : 'medium')}">
                                Impact: {(ruleDiff.impact_score * 100).toFixed(0)}%
                              </span>
                            </div>
                            <div class="space-y-2">
                              {#each ruleDiff.changes as change}
                                <div class="text-sm">
                                  <span class="text-ghost-muted">{change.field}:</span>
                                  <div class="flex items-center gap-2 mt-1">
                                    <span class="px-2 py-1 bg-red-500/10 text-red-400 rounded text-xs font-mono line-through">
                                      {JSON.stringify(change.old_value)}
                                    </span>
                                    <ArrowLeftRight class="w-3 h-3 text-ghost-muted" />
                                    <span class="px-2 py-1 bg-green-500/10 text-green-400 rounded text-xs font-mono">
                                      {JSON.stringify(change.new_value)}
                                    </span>
                                  </div>
                                </div>
                              {/each}
                            </div>
                          </div>
                        {/each}
                      </div>
                    </div>
                  {/if}
                {/if}
              </div>
            {:else}
              <div class="text-center py-16">
                <GitCompare class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
                <p class="text-ghost-muted">Select two snapshots to compare</p>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Health History View -->
      {#if activeView === 'health'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <h2 class="text-xl font-semibold mb-6 flex items-center gap-3">
              <Activity class="w-5 h-5 text-neon-green" />
              Historical Health Metrics
            </h2>

            {#if selectedSnapshot?.health_metrics}
              {@const health = selectedSnapshot.health_metrics}
              <div class="grid grid-cols-1 md:grid-cols-4 gap-4 mb-6">
                <div class="bg-gradient-to-br {getHealthScoreGradient(health.overall_health_score)} rounded-xl p-6 text-center text-white">
                  <Gauge class="w-8 h-8 mx-auto mb-2 opacity-80" />
                  <p class="text-4xl font-bold">{health.overall_health_score.toFixed(0)}</p>
                  <p class="text-sm opacity-80">Health Score</p>
                </div>
                <div class="bg-ghost-surface/50 rounded-xl p-6 text-center">
                  <Server class="w-8 h-8 mx-auto mb-2 text-ghost-muted" />
                  <p class="text-4xl font-bold">{health.devices.length}</p>
                  <p class="text-sm text-ghost-muted">Devices</p>
                </div>
                <div class="bg-red-500/10 border border-red-500/20 rounded-xl p-6 text-center">
                  <AlertCircle class="w-8 h-8 mx-auto mb-2 text-red-400" />
                  <p class="text-4xl font-bold text-red-400">{health.critical_issues}</p>
                  <p class="text-sm text-ghost-muted">Critical</p>
                </div>
                <div class="bg-yellow-500/10 border border-yellow-500/20 rounded-xl p-6 text-center">
                  <AlertTriangle class="w-8 h-8 mx-auto mb-2 text-yellow-400" />
                  <p class="text-4xl font-bold text-yellow-400">{health.warning_issues}</p>
                  <p class="text-sm text-ghost-muted">Warnings</p>
                </div>
              </div>

              {#if health.devices.length > 0}
                <div class="border border-ghost-border rounded-xl overflow-hidden">
                  <table class="w-full">
                    <thead class="bg-ghost-surface/50">
                      <tr>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">Device</th>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">Status</th>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">Health</th>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">CPU</th>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">Memory</th>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">Sessions</th>
                        <th class="px-4 py-3 text-left text-sm font-medium text-ghost-muted">HA</th>
                      </tr>
                    </thead>
                    <tbody>
                      {#each health.devices as device}
                        <tr class="border-t border-ghost-border/50">
                          <td class="px-4 py-3">
                            <p class="font-medium">{device.hostname}</p>
                            <p class="text-xs text-ghost-muted">{device.serial}</p>
                          </td>
                          <td class="px-4 py-3">
                            <span class="flex items-center gap-2">
                              {#if device.status === 'connected'}
                                <Wifi class="w-4 h-4 text-green-400" />
                              {:else}
                                <WifiOff class="w-4 h-4 text-red-400" />
                              {/if}
                              <span class="capitalize text-sm">{device.status}</span>
                            </span>
                          </td>
                          <td class="px-4 py-3">
                            <div class="flex items-center gap-2">
                              <div class="w-16 h-2 bg-ghost-surface rounded-full overflow-hidden">
                                <div 
                                  class="h-full bg-gradient-to-r {getHealthScoreGradient(device.health_score)}"
                                  style="width: {device.health_score}%"
                                />
                              </div>
                              <span class="text-sm {getHealthScoreColor(device.health_score)}">{device.health_score.toFixed(0)}</span>
                            </div>
                          </td>
                          <td class="px-4 py-3">
                            <span class="{device.cpu_usage > 80 ? 'text-red-400' : device.cpu_usage > 60 ? 'text-yellow-400' : 'text-ghost-text'}">
                              {device.cpu_usage.toFixed(1)}%
                            </span>
                          </td>
                          <td class="px-4 py-3">
                            <span class="{device.memory_usage > 80 ? 'text-red-400' : device.memory_usage > 60 ? 'text-yellow-400' : 'text-ghost-text'}">
                              {device.memory_usage.toFixed(1)}%
                            </span>
                          </td>
                          <td class="px-4 py-3 text-ghost-muted">{device.session_count.toLocaleString()}</td>
                          <td class="px-4 py-3">
                            {#if device.ha_state}
                              <span class="px-2 py-1 text-xs rounded capitalize
                                {device.ha_state === 'active' ? 'bg-green-500/20 text-green-400' : 'bg-blue-500/20 text-blue-400'}">
                                {device.ha_state}
                              </span>
                            {:else}
                              <span class="text-ghost-muted">—</span>
                            {/if}
                          </td>
                        </tr>
                      {/each}
                    </tbody>
                  </table>
                </div>
              {/if}
            {:else}
              <div class="text-center py-16">
                <Activity class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
                <p class="text-ghost-muted mb-4">Select a snapshot to view historical health metrics</p>
                <button
                  on:click={() => activeView = 'snapshots'}
                  class="ghost-button"
                >
                  Browse Snapshots
                </button>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Drift Detection View -->
      {#if activeView === 'drift'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <div class="flex items-center justify-between mb-6">
              <h2 class="text-xl font-semibold flex items-center gap-3">
                <GitBranch class="w-5 h-5 text-orange-400" />
                Configuration Drift Detection
              </h2>
            </div>

            <!-- Baseline Selection -->
            <div class="mb-6">
              <label for="baseline-select" class="block text-sm text-ghost-muted mb-2">Select Baseline for Comparison</label>
              <select
                id="baseline-select"
                bind:value={baselineSnapshot}
                class="w-full max-w-md px-4 py-3 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text focus:border-neon-cyan/50"
              >
                <option value={null}>Select baseline snapshot...</option>
                {#each baselineSnapshots as snapshot}
                  <option value={snapshot}>{formatDate(snapshot.timestamp)} - Baseline</option>
                {/each}
                <option disabled>──────────</option>
                {#each snapshots.filter(s => s.snapshot_type !== 'baseline').slice(0, 10) as snapshot}
                  <option value={snapshot}>{formatDate(snapshot.timestamp)} - {snapshot.snapshot_type}</option>
                {/each}
              </select>
              <button
                on:click={detectDrift}
                disabled={!baselineSnapshot || loading}
                class="mt-4 neon-button flex items-center gap-2"
              >
                {#if loading}
                  <RefreshCw class="w-4 h-4 animate-spin" />
                {:else}
                  <Crosshair class="w-4 h-4" />
                {/if}
                Detect Drift
              </button>
            </div>

            {#if driftReport}
              <div class="space-y-6" in:fade>
                <!-- Drift Summary -->
                <div class="grid grid-cols-2 md:grid-cols-5 gap-4">
                  <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold {getDriftLevelColor(driftReport.drift_level)}">
                      {(driftReport.drift_score * 100).toFixed(1)}%
                    </p>
                    <p class="text-xs text-ghost-muted">Drift Score</p>
                  </div>
                  <div class="bg-ghost-surface/50 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold">{driftReport.summary.total_drifts}</p>
                    <p class="text-xs text-ghost-muted">Total Drifts</p>
                  </div>
                  <div class="bg-red-500/10 border border-red-500/20 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold text-red-400">{driftReport.summary.critical_drifts}</p>
                    <p class="text-xs text-ghost-muted">Critical</p>
                  </div>
                  <div class="bg-orange-500/10 border border-orange-500/20 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold text-orange-400">{driftReport.summary.high_drifts}</p>
                    <p class="text-xs text-ghost-muted">High</p>
                  </div>
                  <div class="bg-yellow-500/10 border border-yellow-500/20 rounded-lg p-4 text-center">
                    <p class="text-2xl font-bold text-yellow-400">{driftReport.summary.medium_drifts}</p>
                    <p class="text-xs text-ghost-muted">Medium</p>
                  </div>
                </div>

                <!-- Drift Items -->
                <div class="space-y-2">
                  {#each driftReport.drifts as drift}
                    <div class="bg-ghost-surface/30 border border-ghost-border rounded-lg p-4 hover:border-ghost-muted transition-colors">
                      <div class="flex items-center justify-between">
                        <div class="flex items-center gap-3">
                          <span class="p-2 rounded-lg
                            {drift.drift_type === 'added' ? 'bg-green-500/20 text-green-400' : ''}
                            {drift.drift_type === 'removed' ? 'bg-red-500/20 text-red-400' : ''}
                            {drift.drift_type === 'modified' ? 'bg-yellow-500/20 text-yellow-400' : ''}"
                          >
                            {#if drift.drift_type === 'added'}
                              <Plus class="w-4 h-4" />
                            {:else if drift.drift_type === 'removed'}
                              <Minus class="w-4 h-4" />
                            {:else}
                              <ArrowLeftRight class="w-4 h-4" />
                            {/if}
                          </span>
                          <div>
                            <p class="font-semibold">{drift.item_name}</p>
                            <p class="text-sm text-ghost-muted">{drift.category} • {drift.item_type}</p>
                          </div>
                        </div>
                        <div class="flex items-center gap-3">
                          <span class="px-2 py-1 text-xs rounded capitalize {getSeverityColor(drift.severity)}">
                            {drift.severity}
                          </span>
                          {#if drift.acknowledged}
                            <CheckCircle class="w-4 h-4 text-green-400" />
                          {/if}
                        </div>
                      </div>
                      <p class="text-sm text-ghost-muted mt-2">{drift.description}</p>
                    </div>
                  {/each}
                </div>
              </div>
            {:else}
              <div class="text-center py-16">
                <GitBranch class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
                <p class="text-ghost-muted">Select a baseline to detect configuration drift</p>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Rollback View -->
      {#if activeView === 'rollback'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <h2 class="text-xl font-semibold mb-6 flex items-center gap-3">
              <RotateCcw class="w-5 h-5 text-purple-400" />
              Rollback Planning
            </h2>

            {#if rollbackPlan}
              <div class="space-y-6" in:fade>
                <!-- Plan Header -->
                <div class="bg-ghost-surface/30 rounded-lg p-4 border border-ghost-border">
                  <div class="flex items-center justify-between mb-4">
                    <div>
                      <h3 class="font-semibold">{rollbackPlan.name}</h3>
                      <p class="text-sm text-ghost-muted">Strategy: {rollbackPlan.strategy}</p>
                    </div>
                    <span class="px-3 py-1.5 rounded-full text-sm capitalize
                      {rollbackPlan.status === 'completed' ? 'bg-green-500/20 text-green-400' : ''}
                      {rollbackPlan.status === 'failed' ? 'bg-red-500/20 text-red-400' : ''}
                      {rollbackPlan.status === 'in_progress' ? 'bg-blue-500/20 text-blue-400' : ''}
                      {!['completed', 'failed', 'in_progress'].includes(rollbackPlan.status) ? 'bg-ghost-surface text-ghost-muted' : ''}"
                    >
                      {rollbackPlan.status.replace('_', ' ')}
                    </span>
                  </div>
                  <div class="grid grid-cols-3 gap-4 text-sm">
                    <div>
                      <p class="text-ghost-muted">Estimated Time</p>
                      <p class="font-semibold">{rollbackPlan.estimated_duration_minutes} minutes</p>
                    </div>
                    <div>
                      <p class="text-ghost-muted">Steps</p>
                      <p class="font-semibold">{rollbackPlan.steps.length}</p>
                    </div>
                    <div>
                      <p class="text-ghost-muted">Risk Level</p>
                      <p class="font-semibold capitalize {getSeverityColor(rollbackPlan.risk_assessment.overall_risk)}">
                        {rollbackPlan.risk_assessment.overall_risk}
                      </p>
                    </div>
                  </div>
                </div>

                <!-- Rollback Steps -->
                <div>
                  <h4 class="font-semibold mb-3">Rollback Steps</h4>
                  <div class="space-y-2">
                    {#each rollbackPlan.steps as step}
                      <div class="flex items-center gap-4 p-3 bg-ghost-surface/30 rounded-lg">
                        <span class="w-8 h-8 rounded-full flex items-center justify-center text-sm font-semibold
                          {step.status === 'completed' ? 'bg-green-500/20 text-green-400' : ''}
                          {step.status === 'failed' ? 'bg-red-500/20 text-red-400' : ''}
                          {step.status === 'in_progress' ? 'bg-blue-500/20 text-blue-400' : ''}
                          {step.status === 'pending' ? 'bg-ghost-surface text-ghost-muted' : ''}"
                        >
                          {#if step.status === 'completed'}
                            <CheckCircle class="w-4 h-4" />
                          {:else if step.status === 'failed'}
                            <XCircle class="w-4 h-4" />
                          {:else if step.status === 'in_progress'}
                            <RefreshCw class="w-4 h-4 animate-spin" />
                          {:else}
                            {step.order}
                          {/if}
                        </span>
                        <div class="flex-1">
                          <p class="font-medium">{step.name}</p>
                          <p class="text-sm text-ghost-muted">{step.description}</p>
                        </div>
                        <span class="px-2 py-1 text-xs rounded capitalize bg-ghost-surface">{step.step_type}</span>
                      </div>
                    {/each}
                  </div>
                </div>

                <!-- Actions -->
                {#if rollbackPlan.status === 'draft' || rollbackPlan.status === 'approved'}
                  <div class="flex items-center gap-4 pt-4 border-t border-ghost-border">
                    <button
                      on:click={executeRollback}
                      disabled={loading}
                      class="neon-button flex items-center gap-2"
                    >
                      {#if loading}
                        <RefreshCw class="w-4 h-4 animate-spin" />
                      {:else}
                        <Play class="w-4 h-4" />
                      {/if}
                      Execute Rollback
                    </button>
                    <button
                      on:click={() => rollbackPlan = null}
                      class="ghost-button"
                    >
                      Cancel
                    </button>
                  </div>
                {/if}
              </div>
            {:else}
              <div class="text-center py-16">
                <RotateCcw class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
                <p class="text-ghost-muted mb-4">Select a snapshot to create a rollback plan</p>
                <button
                  on:click={() => activeView = 'snapshots'}
                  class="ghost-button"
                >
                  Browse Snapshots
                </button>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Compliance View -->
      {#if activeView === 'compliance'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <h2 class="text-xl font-semibold mb-6 flex items-center gap-3">
              <ClipboardCheck class="w-5 h-5 text-cyan-400" />
              Compliance Monitoring
            </h2>
            <div class="text-center py-16">
              <ClipboardCheck class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
              <p class="text-ghost-muted mb-4">Configure compliance baselines and rules</p>
              <p class="text-sm text-ghost-muted">Coming soon: PCI-DSS, SOC2, HIPAA compliance checks</p>
            </div>
          </div>
        </div>
      {/if}

      <!-- Schedules View -->
      {#if activeView === 'schedules'}
        <div class="space-y-6" in:fade={{ duration: 200 }}>
          <div class="glass-card p-6">
            <div class="flex items-center justify-between mb-6">
              <h2 class="text-xl font-semibold flex items-center gap-3">
                <CalendarClock class="w-5 h-5 text-blue-400" />
                Snapshot Schedules
              </h2>
              <button
                on:click={() => showScheduleModal = true}
                class="neon-button flex items-center gap-2"
              >
                <Plus class="w-4 h-4" />
                Create Schedule
              </button>
            </div>

            {#if schedules.length > 0}
              <div class="space-y-3">
                {#each schedules as schedule}
                  <div class="flex items-center justify-between p-4 bg-ghost-surface/30 rounded-lg border border-ghost-border">
                    <div class="flex items-center gap-4">
                      <div class="w-10 h-10 rounded-lg flex items-center justify-center
                        {schedule.enabled ? 'bg-green-500/20 text-green-400' : 'bg-ghost-surface text-ghost-muted'}"
                      >
                        <Clock class="w-5 h-5" />
                      </div>
                      <div>
                        <p class="font-semibold">{schedule.name}</p>
                        <p class="text-sm text-ghost-muted capitalize">{schedule.schedule_type.replace('_', ' ')}</p>
                      </div>
                    </div>
                    <div class="flex items-center gap-4">
                      {#if schedule.next_run}
                        <div class="text-right">
                          <p class="text-xs text-ghost-muted">Next Run</p>
                          <p class="text-sm">{formatDate(schedule.next_run)}</p>
                        </div>
                      {/if}
                      <button class="p-2 bg-ghost-surface rounded-lg hover:bg-ghost-border transition-colors">
                        <Settings class="w-4 h-4" />
                      </button>
                    </div>
                  </div>
                {/each}
              </div>
            {:else}
              <div class="text-center py-16">
                <CalendarClock class="w-16 h-16 mx-auto mb-4 text-ghost-muted" />
                <p class="text-ghost-muted mb-4">No schedules configured</p>
                <button
                  on:click={() => showScheduleModal = true}
                  class="neon-button"
                >
                  Create First Schedule
                </button>
              </div>
            {/if}
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>

<!-- Annotation Modal -->
{#if showAnnotationModal}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm"
    on:click={() => showAnnotationModal = false}
    on:keydown={(e) => e.key === 'Escape' && (showAnnotationModal = false)}
    role="dialog"
    aria-modal="true"
  >
    <div
      class="bg-ghost-background border border-ghost-border rounded-xl p-6 w-full max-w-md shadow-2xl"
      on:click|stopPropagation
      role="presentation"
      tabindex="-1"
      in:scale={{ duration: 200, easing: quintOut }}
    >
      <h3 class="text-lg font-semibold mb-4">Add Annotation</h3>
      <div class="space-y-4">
        <div>
          <label for="annotation-type-select" class="block text-sm text-ghost-muted mb-2">Type</label>
          <select
            id="annotation-type-select"
            bind:value={annotationType}
            class="w-full px-3 py-2 bg-ghost-surface border border-ghost-border rounded-lg"
          >
            <option value="note">Note</option>
            <option value="warning">Warning</option>
            <option value="approval">Approval</option>
            <option value="rejection">Rejection</option>
          </select>
        </div>
        <div>
          <label for="annotation-text-textarea" class="block text-sm text-ghost-muted mb-2">Content</label>
          <textarea
            id="annotation-text-textarea"
            bind:value={annotationText}
            rows="4"
            class="w-full px-3 py-2 bg-ghost-surface border border-ghost-border rounded-lg resize-none"
            placeholder="Enter your annotation..."
          />
        </div>
        <div class="flex items-center justify-end gap-3">
          <button
            on:click={() => showAnnotationModal = false}
            class="ghost-button"
          >
            Cancel
          </button>
          <button
            on:click={() => selectedSnapshot && addAnnotation(selectedSnapshot.id)}
            disabled={!annotationText.trim()}
            class="neon-button"
          >
            Add Annotation
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  :global(.neon-button) {
    @apply px-4 py-2 bg-neon-cyan/10 text-neon-cyan border border-neon-cyan/30 rounded-lg font-medium transition-all;
    @apply hover:bg-neon-cyan/20 hover:border-neon-cyan/50 hover:shadow-lg hover:shadow-neon-cyan/10;
    @apply disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:bg-neon-cyan/10;
  }
  
  :global(.ghost-button) {
    @apply px-4 py-2 bg-ghost-surface text-ghost-text border border-ghost-border rounded-lg font-medium transition-all;
    @apply hover:bg-ghost-border hover:border-ghost-muted;
    @apply disabled:opacity-50 disabled:cursor-not-allowed;
  }
  
  :global(.glass-card) {
    @apply bg-ghost-surface/30 backdrop-blur-sm border border-ghost-border rounded-xl;
  }
  
  input[type="range"] {
    -webkit-appearance: none;
    appearance: none;
    background: transparent;
  }
  
  input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    height: 20px;
    width: 20px;
    border-radius: 50%;
    background: var(--neon-cyan, #00f0ff);
    cursor: pointer;
    margin-top: -8px;
    box-shadow: 0 0 10px rgba(0, 240, 255, 0.5);
  }
  
  input[type="range"]::-webkit-slider-runnable-track {
    width: 100%;
    height: 4px;
    background: linear-gradient(to right, rgba(0, 240, 255, 0.3), rgba(168, 85, 247, 0.3));
    border-radius: 2px;
  }
</style>