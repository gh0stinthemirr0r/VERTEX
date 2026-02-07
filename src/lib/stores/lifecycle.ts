import { writable, derived, get } from 'svelte/store';
import { apiCall, apiClient } from '$lib/api/client';
import { invoke } from '@tauri-apps/api/core';
import { isTauri } from '$lib/api/client';
import { listenToEvent } from '$lib/api/websocket';
import type {
  LifecycleInventory,
  LifecyclePlanRequest,
  LifecycleJobRecord,
  LifecycleJobEvent,
  PlanValidationResult,
  LifecycleDevice,
  LifecycleJobDevice,
  LifecycleStatistics
} from '$lib/types/core';

// ============================================================================
// TYPES
// ============================================================================

interface LifecycleState {
  inventory: LifecycleInventory | null;
  jobs: LifecycleJobRecord[];
  events: Record<string, LifecycleJobEvent[]>;
  statistics: LifecycleStatistics | null;
  loading: boolean;
  jobsLoading: boolean;
  eventsLoading: boolean;
  error: string | null;
  selectedJobId: string | null;
  pausedState: boolean;
  maintenanceDevices: Set<string>;
  lastRefresh: Date | null;
}

interface MaintenanceEntry {
  serial: string;
  reason: string;
  startedAt: Date;
  duration: number; // minutes
  expiresAt: Date;
}

interface DeviceHealthCheck {
  serial: string;
  hostname: string;
  checks: Array<{
    name: string;
    status: 'passed' | 'warning' | 'failed' | 'unknown';
    message?: string;
    value?: string | number;
  }>;
  overallStatus: 'healthy' | 'warning' | 'critical' | 'unknown';
  score: number;
  timestamp: Date;
}

interface RebootRequest {
  panoramaConnectionId: string;
  serial: string;
  force?: boolean;
  reason?: string;
}

interface HaOperationRequest {
  panoramaConnectionId: string;
  serial: string;
  operation: 'failover' | 'make_active' | 'suspend' | 'resume';
}

// ============================================================================
// INITIAL STATE
// ============================================================================

const initialState: LifecycleState = {
  inventory: null,
  jobs: [],
  events: {},
  statistics: null,
  loading: false,
  jobsLoading: false,
  eventsLoading: false,
  error: null,
  selectedJobId: null,
  pausedState: false,
  maintenanceDevices: new Set(),
  lastRefresh: null
};

// ============================================================================
// API HELPER
// ============================================================================

async function callApi<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) {
    return invoke<T>(command, { body: args });
  } else {
    const endpoint = `/api/pa/${command}`;
    
    if (args && Object.keys(args).length > 0) {
      const params = new URLSearchParams();
      Object.entries(args).forEach(([key, value]) => {
        if (value !== null && value !== undefined) {
          if (typeof value === 'object') {
            params.append(key, JSON.stringify(value));
          } else {
            params.append(key, String(value));
          }
        }
      });
      return apiCall<T>(`${endpoint}?${params.toString()}`);
    }
    return apiCall<T>(endpoint);
  }
}

// ============================================================================
// STORE CREATION
// ============================================================================

function createLifecycleStore() {
  const { subscribe, update, set } = writable<LifecycleState>(initialState);
  
  let lifecycleUnlisten: (() => void) | null = null;
  let healthCheckUnlisten: (() => void) | null = null;
  let initialized = false;
  let autoRefreshInterval: ReturnType<typeof setInterval> | null = null;
  
  // Maintenance mode tracking
  const maintenanceEntries = new Map<string, MaintenanceEntry>();

  // ============================================================================
  // EVENT LISTENERS
  // ============================================================================

  async function ensureListener() {
    if (initialized) return;
    initialized = true;
    
    // Listen for job progress events
    lifecycleUnlisten = listenToEvent('lifecycle_job_progress', async (payload) => {
      const data = payload as { jobId?: string; deviceSerial?: string; status?: string };
      const jobId = data?.jobId;
      if (jobId) {
        await refreshJob(jobId);
      } else {
        await listJobs();
      }
    });
    
    // Listen for device health events
    healthCheckUnlisten = listenToEvent('device_health_update', async (payload) => {
      const data = payload as { serial?: string };
      if (data?.serial) {
        // Optionally refresh specific device health
        console.log(`Health update for device ${data.serial}`);
      }
    });
  }

  // ============================================================================
  // INVENTORY OPERATIONS
  // ============================================================================

  async function loadInventory(): Promise<LifecycleInventory> {
    update((state) => ({ ...state, loading: true, error: null }));
    try {
      await ensureListener();
      const inventory = await callApi<LifecycleInventory>('get_lifecycle_inventory');
      update((state) => ({ 
        ...state, 
        inventory, 
        loading: false,
        lastRefresh: new Date()
      }));
      return inventory;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to load lifecycle inventory', error);
      update((state) => ({
        ...state,
        loading: false,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function refreshVersions(connectionId?: string): Promise<void> {
    try {
      await callApi('refresh_lifecycle_versions', { connectionId });
      await loadInventory();
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to refresh PanOS versions', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  // ============================================================================
  // JOB OPERATIONS
  // ============================================================================

  async function listJobs(): Promise<LifecycleJobRecord[]> {
    update((state) => ({ ...state, jobsLoading: true }));
    try {
      const jobs = await callApi<LifecycleJobRecord[]>('list_lifecycle_jobs');
      update((state) => ({
        ...state,
        jobs,
        jobsLoading: false,
        error: null
      }));
      return jobs;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to list lifecycle jobs', error);
      update((state) => ({
        ...state,
        jobsLoading: false,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function refreshJob(jobId: string): Promise<LifecycleJobRecord | null> {
    try {
      const job = await callApi<LifecycleJobRecord | null>('get_lifecycle_job', { jobId });
      if (!job) {
        await listJobs();
        return null;
      }
      update((state) => {
        const jobs = state.jobs.slice();
        const idx = jobs.findIndex((item) => item.id === job.id);
        if (idx >= 0) {
          jobs[idx] = job;
        } else {
          jobs.unshift(job);
        }
        return { ...state, jobs, error: null };
      });
      return job;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to refresh lifecycle job', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      return null;
    }
  }

  async function createJob(plan: LifecyclePlanRequest): Promise<LifecycleJobRecord> {
    try {
      await ensureListener();
      const job = await callApi<LifecycleJobRecord>('create_lifecycle_job', { plan });
      update((state) => ({
        ...state,
        jobs: [job, ...state.jobs.filter((existing) => existing.id !== job.id)],
        selectedJobId: job.id,
        error: null
      }));
      return job;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to create lifecycle job', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function startJob(jobId: string): Promise<LifecycleJobRecord> {
    try {
      await ensureListener();
      const job = await callApi<LifecycleJobRecord>('start_lifecycle_job', { jobId });
      await refreshJob(job.id);
      return job;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to start lifecycle job', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function cancelJob(jobId: string): Promise<void> {
    try {
      await callApi('cancel_lifecycle_job', { jobId });
      await refreshJob(jobId);
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to cancel lifecycle job', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function deleteJob(jobId: string): Promise<void> {
    try {
      await callApi('delete_lifecycle_job', { jobId });
      update((state) => ({
        ...state,
        jobs: state.jobs.filter((job) => job.id !== jobId),
        selectedJobId: state.selectedJobId === jobId ? null : state.selectedJobId,
        events: Object.fromEntries(
          Object.entries(state.events).filter(([key]) => key !== jobId)
        )
      }));
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to delete lifecycle job', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function restartFailedDevices(jobId: string): Promise<LifecycleJobRecord> {
    try {
      await ensureListener();
      const job = await callApi<LifecycleJobRecord>('restart_failed_devices', { jobId });
      await refreshJob(job.id);
      return job;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to restart failed devices', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  // ============================================================================
  // EVENTS
  // ============================================================================

  async function loadEvents(jobId: string, limit = 200): Promise<LifecycleJobEvent[]> {
    update((state) => ({ ...state, eventsLoading: true }));
    try {
      const events = await callApi<LifecycleJobEvent[]>('list_lifecycle_job_events', {
        jobId,
        limit
      });
      update((state) => ({
        ...state,
        events: { ...state.events, [jobId]: events },
        eventsLoading: false,
        selectedJobId: jobId
      }));
      return events;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to load lifecycle job events', error);
      update((state) => ({
        ...state,
        eventsLoading: false,
        error: errorMessage
      }));
      throw error;
    }
  }

  // ============================================================================
  // VALIDATION
  // ============================================================================

  async function validatePlan(plan: LifecyclePlanRequest): Promise<PlanValidationResult> {
    try {
      const validation = await callApi<PlanValidationResult>('validate_lifecycle_plan', { plan });
      return validation;
    } catch (error) {
      console.error('Failed to validate plan', error);
      throw error;
    }
  }

  // ============================================================================
  // PAUSE/RESUME
  // ============================================================================

  async function setPaused(paused: boolean): Promise<void> {
    try {
      await callApi('set_lifecycle_paused', { paused });
      update((state) => ({ ...state, pausedState: paused }));
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to set pause state', error);
      update((state) => ({
        ...state,
        error: errorMessage
      }));
      throw error;
    }
  }

  async function isPaused(): Promise<boolean> {
    try {
      const paused = await callApi<boolean>('is_lifecycle_paused');
      update((state) => ({ ...state, pausedState: paused }));
      return paused;
    } catch (error) {
      console.error('Failed to check pause state', error);
      return false;
    }
  }

  // ============================================================================
  // DEVICE OPERATIONS (NEW)
  // ============================================================================

  async function rebootDevice(request: RebootRequest): Promise<void> {
    try {
      await callApi('reboot_device', {
        panoramaConnectionId: request.panoramaConnectionId,
        serial: request.serial,
        force: request.force ?? false,
        reason: request.reason
      });
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to reboot device', error);
      throw new Error(errorMessage);
    }
  }

  async function triggerHaFailover(panoramaConnectionId: string, serial: string): Promise<void> {
    try {
      if (isTauri()) {
        await invoke('cntrl_ha_failover', {
          connectionId: panoramaConnectionId,
          deviceSerial: serial
        });
      } else {
        await apiClient.post('/api/pa/ha/failover', {
          panorama_connection_id: panoramaConnectionId,
          serial
        });
      }
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to trigger HA failover', error);
      throw new Error(errorMessage);
    }
  }

  async function makeFirewallActive(panoramaConnectionId: string, serial: string): Promise<void> {
    try {
      if (isTauri()) {
        await invoke('cntrl_ha_make_active', {
          connectionId: panoramaConnectionId,
          deviceSerial: serial
        });
      } else {
        await apiClient.post('/api/pa/ha/make-active', {
          panorama_connection_id: panoramaConnectionId,
          serial
        });
      }
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to make firewall active', error);
      throw new Error(errorMessage);
    }
  }

  async function suspendHaDevice(panoramaConnectionId: string, serial: string): Promise<void> {
    try {
      if (isTauri()) {
        await invoke('cntrl_ha_suspend', {
          connectionId: panoramaConnectionId,
          deviceSerial: serial
        });
      } else {
        await apiClient.post('/api/pa/ha/suspend', {
          panorama_connection_id: panoramaConnectionId,
          serial
        });
      }
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to suspend HA device', error);
      throw new Error(errorMessage);
    }
  }

  async function resumeHaDevice(panoramaConnectionId: string, serial: string): Promise<void> {
    try {
      if (isTauri()) {
        await invoke('cntrl_ha_resume', {
          connectionId: panoramaConnectionId,
          deviceSerial: serial
        });
      } else {
        await apiClient.post('/api/pa/ha/resume', {
          panorama_connection_id: panoramaConnectionId,
          serial
        });
      }
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to resume HA device', error);
      throw new Error(errorMessage);
    }
  }

  async function runPreflightChecks(panoramaConnectionId: string, serial: string): Promise<DeviceHealthCheck> {
    try {
      const result = await callApi<DeviceHealthCheck>('run_preflight_checks', {
        panoramaConnectionId,
        serial
      });
      return result;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.error('Failed to run preflight checks', error);
      throw new Error(errorMessage);
    }
  }

  // ============================================================================
  // MAINTENANCE MODE
  // ============================================================================

  function enterMaintenanceMode(serial: string, reason: string, durationMinutes: number): void {
    const now = new Date();
    const expiresAt = new Date(now.getTime() + durationMinutes * 60 * 1000);
    
    maintenanceEntries.set(serial, {
      serial,
      reason,
      startedAt: now,
      duration: durationMinutes,
      expiresAt
    });
    
    update((state) => {
      const maintenanceDevices = new Set(state.maintenanceDevices);
      maintenanceDevices.add(serial);
      return { ...state, maintenanceDevices };
    });
    
    // Schedule automatic exit
    setTimeout(() => {
      exitMaintenanceMode(serial);
    }, durationMinutes * 60 * 1000);
  }

  function exitMaintenanceMode(serial: string): void {
    maintenanceEntries.delete(serial);
    
    update((state) => {
      const maintenanceDevices = new Set(state.maintenanceDevices);
      maintenanceDevices.delete(serial);
      return { ...state, maintenanceDevices };
    });
  }

  function isInMaintenanceMode(serial: string): boolean {
    const entry = maintenanceEntries.get(serial);
    if (!entry) return false;
    
    // Check if expired
    if (new Date() > entry.expiresAt) {
      exitMaintenanceMode(serial);
      return false;
    }
    
    return true;
  }

  function getMaintenanceInfo(serial: string): MaintenanceEntry | null {
    return maintenanceEntries.get(serial) ?? null;
  }

  // ============================================================================
  // STATISTICS
  // ============================================================================

  async function loadStatistics(): Promise<LifecycleStatistics> {
    try {
      const statistics = await callApi<LifecycleStatistics>('get_lifecycle_statistics');
      update((state) => ({ ...state, statistics }));
      return statistics;
    } catch (error) {
      console.error('Failed to load lifecycle statistics', error);
      throw error;
    }
  }

  // ============================================================================
  // AUTO REFRESH
  // ============================================================================

  function startAutoRefresh(intervalMs = 30000): void {
    if (autoRefreshInterval) return;
    
    autoRefreshInterval = setInterval(async () => {
      const state = get({ subscribe });
      
      // Only auto-refresh if there are running jobs
      const hasRunningJobs = state.jobs.some(j => j.status === 'running');
      if (hasRunningJobs) {
        await listJobs();
      }
    }, intervalMs);
  }

  function stopAutoRefresh(): void {
    if (autoRefreshInterval) {
      clearInterval(autoRefreshInterval);
      autoRefreshInterval = null;
    }
  }

  // ============================================================================
  // CLEANUP
  // ============================================================================

  function reset(): void {
    if (lifecycleUnlisten) {
      lifecycleUnlisten();
      lifecycleUnlisten = null;
    }
    if (healthCheckUnlisten) {
      healthCheckUnlisten();
      healthCheckUnlisten = null;
    }
    stopAutoRefresh();
    initialized = false;
    maintenanceEntries.clear();
    set(initialState);
  }

  // ============================================================================
  // PUBLIC API
  // ============================================================================

  return {
    subscribe,
    
    // Inventory
    loadInventory,
    refreshVersions,
    
    // Jobs
    listJobs,
    refreshJob,
    createJob,
    startJob,
    cancelJob,
    deleteJob,
    restartFailedDevices,
    
    // Events
    loadEvents,
    
    // Validation
    validatePlan,
    
    // Pause/Resume
    setPaused,
    isPaused,
    
    // Device Operations
    rebootDevice,
    triggerHaFailover,
    makeFirewallActive,
    suspendHaDevice,
    resumeHaDevice,
    runPreflightChecks,
    
    // Maintenance Mode
    enterMaintenanceMode,
    exitMaintenanceMode,
    isInMaintenanceMode,
    getMaintenanceInfo,
    
    // Statistics
    loadStatistics,
    
    // Auto Refresh
    startAutoRefresh,
    stopAutoRefresh,
    
    // Cleanup
    reset
  };
}

// ============================================================================
// DERIVED STORES
// ============================================================================

export const lifecycleStore = createLifecycleStore();

// Derived store for running jobs
export const runningJobs = derived(lifecycleStore, ($store) => 
  $store.jobs.filter(j => j.status === 'running')
);

// Derived store for queued jobs
export const queuedJobs = derived(lifecycleStore, ($store) => 
  $store.jobs.filter(j => j.status === 'queued')
);

// Derived store for completed jobs (last 24 hours)
export const recentCompletedJobs = derived(lifecycleStore, ($store) => {
  const oneDayAgo = new Date(Date.now() - 24 * 60 * 60 * 1000);
  return $store.jobs.filter(j => 
    j.status === 'completed' && 
    j.completed_at && 
    new Date(j.completed_at) > oneDayAgo
  );
});

// Derived store for failed jobs
export const failedJobs = derived(lifecycleStore, ($store) => 
  $store.jobs.filter(j => j.status === 'failed')
);

// Derived store for devices by health status
export const devicesByHealth = derived(lifecycleStore, ($store) => {
  const devices = $store.inventory?.devices ?? [];
  return {
    healthy: devices.filter(d => !d.ha_state || d.ha_state.toLowerCase() !== 'suspended'),
    warning: devices.filter(d => d.recommended_version && d.current_version !== d.recommended_version),
    critical: devices.filter(d => d.ha_state?.toLowerCase() === 'suspended'),
    total: devices.length
  };
});

// Derived store for HA pair mapping
export const haPairMap = derived(lifecycleStore, ($store) => {
  const devices = $store.inventory?.devices ?? [];
  const pairs = new Map<string, { active: LifecycleDevice | null; passive: LifecycleDevice | null }>();
  
  devices.forEach(device => {
    if (!device.ha_peer_serial) return;
    
    const pairKey = [device.serial, device.ha_peer_serial].sort().join('-');
    
    if (!pairs.has(pairKey)) {
      pairs.set(pairKey, { active: null, passive: null });
    }
    
    const pair = pairs.get(pairKey)!;
    if (device.ha_state?.toLowerCase() === 'active') {
      pair.active = device;
    } else if (device.ha_state?.toLowerCase() === 'passive') {
      pair.passive = device;
    }
  });
  
  return pairs;
});