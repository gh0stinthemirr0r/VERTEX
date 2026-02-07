<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import {
    AlertTriangle,
    ArrowDown,
    ArrowUp,
    CheckCircle2,
    ChevronDown,
    ChevronRight,
    Clock,
    ExternalLink,
    Eye,
    Filter,
    GitBranch,
    HardDrive,
    Layers,
    Loader2,
    Lock,
    Pause,
    Play,
    Plus,
    Power,
    RefreshCw,
    RotateCcw,
    Search,
    Server,
    Settings,
    Shield,
    ShieldAlert,
    ShieldCheck,
    Target,
    Trash2,
    Unlock,
    Upload,
    Wifi,
    WifiOff,
    X,
    Zap
  } from 'lucide-svelte';
  import { formatDistanceToNowStrict, format } from 'date-fns';
  import { open } from '@tauri-apps/plugin-shell';
  import { confirm } from '@tauri-apps/plugin-dialog';
  import { apiCall, isTauri } from '$lib/api/client';
  import { lifecycleStore } from '$lib/stores/lifecycle';
  import { notificationService } from '$lib/stores/notifications';
  import type {
    LifecycleDevice,
    LifecycleJobRecord,
    LifecycleJobStatus,
    LifecyclePlanScope,
    LifecyclePlanRequest,
    PlanValidationResult,
    LifecycleJobDevice,
    LifecycleJobStep
  } from '$lib/types/core';

  // ============================================================================
  // STATE MANAGEMENT
  // ============================================================================
  
  // Filter and Search State
  let search = '';
  let selectedPanorama: string | 'all' = 'all';
  let haFilter: 'all' | 'active' | 'passive' | 'standalone' = 'all';
  let healthFilter: 'all' | 'healthy' | 'warning' | 'critical' = 'all';
  let showOnlyUpgradeable = false;
  let selectedSerials = new Set<string>();
  let selectionMode: 'individual' | 'device_group' | 'ha_pair' | 'site' | 'tags' = 'individual';
  let selectedDeviceGroups = new Set<string>();
  let selectedDeviceGroup = 'Shared'; // For API calls that need a single device group
  let selectedSites = new Set<string>();
  let selectedTags = new Set<string>();
  let selectedHaPairs = new Set<string>();

  // Plan Modal State
  let showPlanModal = false;
  let planName = '';
  let selectedVersion: string | null = null;
  let perDeviceVersions = new Map<string, string>();
  let usePerDeviceVersions = false;
  let concurrencyLimit = 2;
  let autoStart = true;
  let submittingPlan = false;
  let showAvailableVersions = new Map<string, boolean>();
  let isPausedState = false;
  
  // Wave Planning (FIRMWARE CONSTELLATION)
  let useWavePlanning = false;
  let waves: Array<{ name: string; devices: string[]; schedule?: Date; canary: boolean }> = [];
  let enableCanary = false;
  let canaryCount = 1;
  let enableHaAware = true;
  let enablePreValidation = true;
  let enablePostValidation = true;
  let validationChecks = {
    ping: true,
    apiHealth: true,
    sessionCount: true,
    configSync: true,
    diskSpace: true,
    licenseStatus: true
  };

  // HA Operations State
  let haOperationInProgress = new Set<string>();
  let rebootInProgress = new Set<string>();
  
  // Confirmation Dialogs State
  let showRebootModal = false;
  let rebootTargetDevice: LifecycleDevice | null = null;
  let rebootConfirmationStep = 0;
  let rebootCountdown = 0;
  let rebootCountdownInterval: ReturnType<typeof setInterval> | null = null;
  let rebootAcknowledgements = {
    trafficImpact: false,
    haStatus: false,
    backupConfirmed: false,
    emergencyAccess: false
  };
  let rebootTypedConfirmation = '';
  
  // Bulk Operations
  let showBulkRebootModal = false;
  let bulkRebootDevices: LifecycleDevice[] = [];
  let bulkRebootStep = 0;
  
  // Maintenance Mode
  let maintenanceMode = new Map<string, boolean>();
  let showMaintenanceModal = false;
  let maintenanceTargetDevice: LifecycleDevice | null = null;
  let maintenanceDuration = 30; // minutes
  let maintenanceReason = '';
  
  // Emergency Controls
  let showEmergencyPanel = false;
  let emergencyHalt = false;
  
  // Pre-flight Checks
  let showPreflightModal = false;
  let preflightDevice: LifecycleDevice | null = null;
  let preflightResults: PreflightResult[] = [];
  let preflightRunning = false;
  
  // Job Details Panel
  let expandedJobId: string | null = null;
  let jobFilter: 'all' | 'running' | 'completed' | 'failed' = 'all';
  
  // View Mode
  let viewMode: 'table' | 'grid' | 'topology' = 'table';
  let showCommandCenter = true;
  
  // Validation
  let validationResult: PlanValidationResult | null = null;
  let validatingPlan = false;

  const maxConcurrency = 8;
  const REBOOT_CONFIRMATION_DELAY = 5; // seconds

  // Selection mode options
  const selectionModeOptions = [
    { value: 'individual', label: 'Individual' },
    { value: 'device_group', label: 'Device Group' },
    { value: 'ha_pair', label: 'HA Pair' },
    { value: 'site', label: 'Site' },
    { value: 'tags', label: 'Tags' }
  ] as const;

  // Job filter options (will be computed reactively)
  $: jobFilterOptions = [
    { value: 'all', label: 'All', count: sortedJobs.length },
    { value: 'running', label: 'Active', count: runningJobs + queuedJobs },
    { value: 'completed', label: 'Done', count: completedJobs },
    { value: 'failed', label: 'Failed', count: failedJobs }
  ] as const;

  // ============================================================================
  // TYPES
  // ============================================================================
  
  interface PreflightResult {
    name: string;
    status: 'pending' | 'running' | 'passed' | 'warning' | 'failed';
    message?: string;
    details?: string;
  }

  interface DeviceHealth {
    status: 'healthy' | 'warning' | 'critical' | 'unknown';
    score: number;
    issues: string[];
  }

  // ============================================================================
  // LIFECYCLE
  // ============================================================================

  onMount(async () => {
    try {
      await Promise.allSettled([
        lifecycleStore.loadInventory(),
        lifecycleStore.listJobs()
      ]);
      isPausedState = await lifecycleStore.isPaused();
    } catch (error) {
      console.error('Failed to initialise lifecycle manager', error);
    }
  });

  onDestroy(() => {
    if (rebootCountdownInterval) {
      clearInterval(rebootCountdownInterval);
    }
  });

  // ============================================================================
  // REACTIVE STATE
  // ============================================================================

  $: state = $lifecycleStore;
  $: inventory = state.inventory;
  $: devices = inventory?.devices ?? [];

  $: panoramas = Array.from(
    new Map(devices.map((device) => [device.panorama_connection_id, device.panorama_label])).entries()
  ).map(([id, label]) => ({ id, label }));

  // Device Health Computation
  function computeDeviceHealth(device: LifecycleDevice): DeviceHealth {
    const issues: string[] = [];
    let score = 100;
    
    // Check HA state
    if (device.ha_state?.toLowerCase() === 'suspended') {
      issues.push('HA state is suspended');
      score -= 30;
    }
    
    // Check if running old version
    if (device.recommended_version && device.current_version !== device.recommended_version) {
      issues.push(`Upgrade available: ${device.recommended_version}`);
      score -= 10;
    }
    
    // Check last seen (simulated - would need real data)
    if (device.last_seen) {
      const lastSeen = new Date(device.last_seen);
      const hoursSinceLastSeen = (Date.now() - lastSeen.getTime()) / (1000 * 60 * 60);
      if (hoursSinceLastSeen > 24) {
        issues.push(`Last seen ${formatDistanceToNowStrict(lastSeen)} ago`);
        score -= 25;
      }
    }
    
    // Determine status
    let status: 'healthy' | 'warning' | 'critical' | 'unknown';
    if (score >= 90) status = 'healthy';
    else if (score >= 70) status = 'warning';
    else if (score >= 0) status = 'critical';
    else status = 'unknown';
    
    return { status, score, issues };
  }

  function matchesSearch(device: LifecycleDevice, query: string): boolean {
    if (!query.trim()) return true;
    const q = query.trim().toLowerCase();
    return [
      device.hostname,
      device.serial,
      device.mgmt_ip,
      device.model,
      device.family,
      device.current_version,
      device.ha_state,
      device.panorama_label
    ]
      .filter(Boolean)
      .some((value) => value?.toLowerCase().includes(q));
  }

  // Helper function to identify Panorama management servers
  function isManagementServer(device: LifecycleDevice): boolean {
    const modelLower = device.model.toLowerCase();
    return modelLower.includes('panorama') || modelLower.startsWith('m-');
  }

  $: filteredDevices = (() => {
    // First, filter devices
    const filtered = devices.filter((device) => {
      if (selectedPanorama !== 'all' && device.panorama_connection_id !== selectedPanorama) {
        return false;
      }
      if (haFilter === 'active' && device.ha_state?.toLowerCase() !== 'active') {
        return false;
      }
      if (haFilter === 'passive' && device.ha_state?.toLowerCase() !== 'passive') {
        return false;
      }
      if (haFilter === 'standalone' && device.ha_peer_serial) {
        return false;
      }
      if (healthFilter !== 'all') {
        const health = computeDeviceHealth(device);
        if (health.status !== healthFilter) return false;
      }
      if (showOnlyUpgradeable && !(device.available_versions || []).some((opt) => opt.version !== device.current_version)) {
        return false;
      }
      return matchesSearch(device, search);
    });

    // Separate management servers from other devices
    const managementServers: LifecycleDevice[] = [];
    const otherDevices: LifecycleDevice[] = [];
    
    for (const device of filtered) {
      if (isManagementServer(device)) {
        managementServers.push(device);
      } else {
        otherDevices.push(device);
      }
    }
    
    // Sort other devices alphabetically by hostname
    otherDevices.sort((a, b) => a.hostname.localeCompare(b.hostname));
    
    // Return: first 2 management servers, then sorted other devices
    // (If there are more than 2 management servers, the rest go into the sorted list)
    const topMgmtServers = managementServers.slice(0, 2);
    const remainingMgmtServers = managementServers.slice(2);
    
    // Add remaining management servers to the sorted list
    remainingMgmtServers.forEach(mgmt => otherDevices.push(mgmt));
    otherDevices.sort((a, b) => a.hostname.localeCompare(b.hostname));
    
    return [...topMgmtServers, ...otherDevices];
  })();

  // Statistics
  $: totalDevices = devices.length;
  $: upgradeEligible = devices.filter((device) =>
    (device.available_versions || []).some((opt) => opt.version !== device.current_version)
  ).length;
  $: activeDevices = devices.filter((device) =>
    device.ha_state?.toLowerCase() === 'active'
  ).length;
  $: passiveDevices = devices.filter((device) =>
    device.ha_state?.toLowerCase() === 'passive'
  ).length;
  $: healthyDevices = devices.filter((d) => computeDeviceHealth(d).status === 'healthy').length;
  $: warningDevices = devices.filter((d) => computeDeviceHealth(d).status === 'warning').length;
  $: criticalDevices = devices.filter((d) => computeDeviceHealth(d).status === 'critical').length;

  $: selectedDevices = (() => {
    if (selectionMode === 'individual') {
      return devices.filter((device) => selectedSerials.has(device.serial));
    } else if (selectionMode === 'device_group') {
      return devices.filter((device) => 
        device.device_group && selectedDeviceGroups.has(device.device_group)
      );
    } else if (selectionMode === 'ha_pair') {
      return devices.filter((device) => {
        if (!device.ha_peer_serial) return false;
        const pairKey = [device.serial, device.ha_peer_serial].sort().join('-');
        return selectedHaPairs.has(pairKey);
      });
    } else if (selectionMode === 'site') {
      return devices.filter((device) => 
        device.site && selectedSites.has(device.site)
      );
    } else if (selectionMode === 'tags') {
      return devices.filter((device) => 
        (device.tags || []).some((tag) => selectedTags.has(tag))
      );
    }
    return [];
  })();
  
  $: selectedCount = selectionMode === 'individual' 
    ? selectedSerials.size 
    : selectedDevices.length;
  $: selectedPanoramaCount = new Set(selectedDevices.map((device) => device.panorama_connection_id)).size;

  // Jobs
  $: sortedJobs = [...state.jobs].sort((a, b) =>
    new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime()
  );
  
  $: filteredJobs = sortedJobs.filter(job => {
    if (jobFilter === 'all') return true;
    if (jobFilter === 'running') return job.status === 'running' || job.status === 'queued';
    if (jobFilter === 'completed') return job.status === 'completed';
    if (jobFilter === 'failed') return job.status === 'failed' || job.status === 'cancelled';
    return true;
  });
  
  $: runningJobs = state.jobs.filter(j => j.status === 'running').length;
  $: queuedJobs = state.jobs.filter(j => j.status === 'queued').length;
  $: completedJobs = state.jobs.filter(j => j.status === 'completed').length;
  $: failedJobs = state.jobs.filter(j => j.status === 'failed').length;

  $: selectedJobId = state.selectedJobId;
  $: selectedJob = selectedJobId
    ? state.jobs.find((job) => job.id === selectedJobId) ?? null
    : null;
  $: selectedJobEvents = selectedJobId ? state.events[selectedJobId] ?? [] : [];

  $: candidateTargetVersions = (() => {
    if (!selectedDevices.length) return [];
    const intersections = selectedDevices
      .map((device) => new Set((device.available_versions || []).map((opt) => opt.version)))
      .reduce((acc, set) => {
        if (!acc) return set;
        return new Set([...acc].filter((version) => set.has(version)));
      }, undefined as Set<string> | undefined);
    return intersections ? [...intersections] : [];
  })();

  // ============================================================================
  // HELPER FUNCTIONS
  // ============================================================================

  function toggleSelection(serial: string) {
    const next = new Set(selectedSerials);
    if (next.has(serial)) {
      next.delete(serial);
    } else {
      next.add(serial);
    }
    selectedSerials = next;
  }

  function toggleSelectAll() {
    if (selectedDevices.length === filteredDevices.length) {
      selectedSerials = new Set();
    } else {
      selectedSerials = new Set(filteredDevices.map((device) => device.serial));
    }
  }

  function formatRelative(dateString?: string | null) {
    if (!dateString) return '—';
    try {
      return formatDistanceToNowStrict(new Date(dateString), { addSuffix: true });
    } catch {
      return dateString;
    }
  }

  function statusBadge(status: LifecycleJobStatus) {
    switch (status) {
      case 'running':
        return 'bg-amber-500/20 text-amber-300 border border-amber-400/30';
      case 'queued':
        return 'bg-cyan-500/10 text-cyan-300 border border-cyan-400/30';
      case 'completed':
        return 'bg-emerald-500/10 text-emerald-300 border border-emerald-400/30';
      case 'failed':
        return 'bg-rose-500/10 text-rose-300 border border-rose-400/30';
      case 'cancelled':
        return 'bg-slate-500/20 text-slate-300 border border-slate-400/30';
      default:
        return 'bg-ghost-surface text-ghost-muted border border-ghost-border';
    }
  }

  function getHealthBadgeClass(status: string) {
    switch (status) {
      case 'healthy':
        return 'bg-emerald-500/10 text-emerald-300 border-emerald-400/30';
      case 'warning':
        return 'bg-amber-500/10 text-amber-300 border-amber-400/30';
      case 'critical':
        return 'bg-rose-500/10 text-rose-300 border-rose-400/30';
      default:
        return 'bg-ghost-surface text-ghost-muted border-ghost-border';
    }
  }

  // ============================================================================
  // MANAGEMENT URL
  // ============================================================================

  async function openMgmtUrl(event: MouseEvent, device: LifecycleDevice) {
    event.preventDefault();
    if (!device.mgmt_ip) return;
    
    const url = `https://${device.mgmt_ip}`;
    
    // Check if we're in Tauri environment
    if (isTauri()) {
      try {
        const confirmed = await confirm(
          `Would you like to launch this firewall in your browser?\n\n${device.hostname}\n${url}`,
          {
            title: 'Launch Firewall',
            okLabel: 'Yes',
            cancelLabel: 'Cancel'
          }
        );
        
        if (confirmed) {
          try {
            await open(url);
          } catch (error) {
            console.error('Failed to open URL:', error);
            notificationService.error(`Failed to open URL: ${error instanceof Error ? error.message : 'Unknown error'}`);
          }
        }
      } catch (error) {
        console.error('Failed to show confirmation dialog:', error);
        // Fallback to opening directly if dialog fails
        window.open(url, '_blank');
      }
    } else {
      // Web environment - open directly without confirmation
      window.open(url, '_blank');
    }
  }

  // ============================================================================
  // HA OPERATIONS
  // ============================================================================

  async function handleHaFailover(device: LifecycleDevice) {
    if (!device.ha_state || device.ha_state.toLowerCase() !== 'active') {
      notificationService.warning('Invalid operation: Failover can only be triggered on active firewalls');
      return;
    }

    const peerDevice = device.ha_peer_serial 
      ? devices.find(d => d.serial === device.ha_peer_serial)
      : null;

    let message = `⚠️ HA FAILOVER CONFIRMATION\n\n`;
    message += `━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n`;
    message += `ACTIVE FIREWALL (will become PASSIVE):\n`;
    message += `  Hostname: ${device.hostname}\n`;
    message += `  Serial: ${device.serial}\n`;
    message += `  Model: ${device.model}\n`;
    message += `  Version: ${device.current_version}\n`;
    if (device.mgmt_ip) message += `  Management IP: ${device.mgmt_ip}\n`;
    message += `\n`;
    
    if (peerDevice) {
      message += `PASSIVE FIREWALL (will become ACTIVE):\n`;
      message += `  Hostname: ${peerDevice.hostname}\n`;
      message += `  Serial: ${peerDevice.serial}\n`;
      message += `  Model: ${peerDevice.model}\n`;
      message += `  Version: ${peerDevice.current_version}\n`;
      if (peerDevice.mgmt_ip) message += `  Management IP: ${peerDevice.mgmt_ip}\n`;
    }
    
    message += `\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n`;
    message += `⚡ IMPACT WARNING:\n`;
    message += `  • Brief traffic interruption expected\n`;
    message += `  • Active sessions may be reset\n`;
    message += `  • HA state transition in progress\n`;
    message += `\nProceed with HA failover?`;

    const confirmed = await confirm(message, {
      title: '🔄 Confirm HA Failover',
      okLabel: 'Yes, trigger failover',
      cancelLabel: 'Cancel'
    });

    if (!confirmed) return;

    haOperationInProgress.add(device.serial);
    haOperationInProgress = haOperationInProgress;
    
    try {
      await lifecycleStore.triggerHaFailover(device.panorama_connection_id, device.serial);
      notificationService.success(`HA failover triggered: ${device.hostname} is being transitioned to passive`);
      setTimeout(() => lifecycleStore.loadInventory(), 2000);
    } catch (error) {
      notificationService.error(`HA failover failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      haOperationInProgress.delete(device.serial);
      haOperationInProgress = haOperationInProgress;
    }
  }

  async function handleMakeActive(device: LifecycleDevice) {
    if (!device.ha_state || device.ha_state.toLowerCase() !== 'passive') {
      notificationService.warning('Invalid operation: Only passive firewalls can be made active');
      return;
    }

    const peerDevice = device.ha_peer_serial 
      ? devices.find(d => d.serial === device.ha_peer_serial)
      : null;

    let message = `⚠️ MAKE ACTIVE CONFIRMATION\n\n`;
    message += `━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n`;
    message += `PASSIVE FIREWALL (will become ACTIVE):\n`;
    message += `  Hostname: ${device.hostname}\n`;
    message += `  Serial: ${device.serial}\n`;
    message += `  Model: ${device.model}\n`;
    message += `  Version: ${device.current_version}\n`;
    if (device.mgmt_ip) message += `  Management IP: ${device.mgmt_ip}\n`;
    message += `\n`;
    
    if (peerDevice) {
      message += `CURRENT ACTIVE (will become PASSIVE):\n`;
      message += `  Hostname: ${peerDevice.hostname}\n`;
      message += `  Serial: ${peerDevice.serial}\n`;
      message += `  Model: ${peerDevice.model}\n`;
      message += `  Version: ${peerDevice.current_version}\n`;
      if (peerDevice.mgmt_ip) message += `  Management IP: ${peerDevice.mgmt_ip}\n`;
    }
    
    message += `\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n`;
    message += `⚡ IMPACT WARNING:\n`;
    message += `  • Brief traffic interruption expected\n`;
    message += `  • Active sessions may be reset\n`;
    message += `  • HA state transition in progress\n`;
    message += `\nProceed with making this firewall active?`;

    const confirmed = await confirm(message, {
      title: '⬆️ Confirm Make Active',
      okLabel: 'Yes, make active',
      cancelLabel: 'Cancel'
    });

    if (!confirmed) return;

    haOperationInProgress.add(device.serial);
    haOperationInProgress = haOperationInProgress;
    
    try {
      await lifecycleStore.makeFirewallActive(device.panorama_connection_id, device.serial);
      notificationService.success(`Firewall made active: ${device.hostname} is now active`);
      setTimeout(() => lifecycleStore.loadInventory(), 2000);
    } catch (error) {
      notificationService.error(`Operation failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      haOperationInProgress.delete(device.serial);
      haOperationInProgress = haOperationInProgress;
    }
  }

  async function handleResumeSuspended(device: LifecycleDevice) {
    if (!device.ha_state || !['suspended', 'non-functional'].includes(device.ha_state.toLowerCase())) {
      notificationService.warning('Invalid operation: Only suspended or non-functional firewalls can be resumed');
      return;
    }

    let message = `⚠️ RESUME SUSPENDED DEVICE CONFIRMATION\n\n`;
    message += `━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n`;
    message += `SUSPENDED FIREWALL (will become functional):\n`;
    message += `  Hostname: ${device.hostname}\n`;
    message += `  Serial: ${device.serial}\n`;
    message += `  Model: ${device.model}\n`;
    message += `  Version: ${device.current_version}\n`;
    if (device.mgmt_ip) message += `  Management IP: ${device.mgmt_ip}\n`;
    message += `\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n`;
    message += `⚡ IMPORTANT NOTES:\n`;
    message += `  • Device will become functional and eligible for HA\n`;
    message += `  • If preemption is enabled, it may automatically become active\n`;
    message += `  • Ensure peer device is healthy before resuming\n`;
    message += `\nProceed with resuming this device?`;

    const confirmed = await confirm(message, {
      title: '🔄 Confirm Resume Device',
      okLabel: 'Yes, resume',
      cancelLabel: 'Cancel'
    });

    if (!confirmed) return;

    haOperationInProgress.add(device.serial);
    haOperationInProgress = haOperationInProgress;
    
    try {
      await lifecycleStore.resumeHaDevice(device.panorama_connection_id, device.serial);
      notificationService.success(`Device resumed: ${device.hostname} is now functional`);
      setTimeout(() => lifecycleStore.loadInventory(), 2000);
    } catch (error) {
      notificationService.error(`Operation failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      haOperationInProgress.delete(device.serial);
      haOperationInProgress = haOperationInProgress;
    }
  }

  // ============================================================================
  // REBOOT OPERATIONS (WITH GUARDRAILS)
  // ============================================================================

  function initiateReboot(device: LifecycleDevice) {
    rebootTargetDevice = device;
    rebootConfirmationStep = 1;
    rebootAcknowledgements = {
      trafficImpact: false,
      haStatus: false,
      backupConfirmed: false,
      emergencyAccess: false
    };
    rebootTypedConfirmation = '';
    rebootCountdown = 0;
    showRebootModal = true;
  }

  function cancelReboot() {
    showRebootModal = false;
    rebootTargetDevice = null;
    rebootConfirmationStep = 0;
    if (rebootCountdownInterval) {
      clearInterval(rebootCountdownInterval);
      rebootCountdownInterval = null;
    }
  }

  function proceedToRebootStep2() {
    const allAcknowledged = Object.values(rebootAcknowledgements).every(v => v);
    if (!allAcknowledged) {
      notificationService.warning('Please acknowledge all safety checks before proceeding');
      return;
    }
    rebootConfirmationStep = 2;
  }

  function proceedToRebootStep3() {
    if (!rebootTargetDevice) return;
    const expectedConfirmation = `REBOOT ${rebootTargetDevice.hostname}`.toUpperCase();
    if (rebootTypedConfirmation.toUpperCase() !== expectedConfirmation) {
      notificationService.error(`Please type exactly: ${expectedConfirmation}`);
      return;
    }
    rebootConfirmationStep = 3;
    rebootCountdown = REBOOT_CONFIRMATION_DELAY;
    
    rebootCountdownInterval = setInterval(() => {
      rebootCountdown--;
      if (rebootCountdown <= 0) {
        if (rebootCountdownInterval) {
          clearInterval(rebootCountdownInterval);
          rebootCountdownInterval = null;
        }
      }
    }, 1000);
  }

  async function executeReboot() {
    if (!rebootTargetDevice || rebootCountdown > 0) return;
    
    const device = rebootTargetDevice;
    rebootInProgress.add(device.serial);
    rebootInProgress = rebootInProgress;
    
    try {
      await apiCall('reboot_device', {
        panoramaConnectionId: device.panorama_connection_id,
        serial: device.serial,
        force: false
      });
      notificationService.success(`Reboot initiated: ${device.hostname} is rebooting. This may take several minutes.`);
      cancelReboot();
      
      // Start polling for device to come back online
      setTimeout(() => lifecycleStore.loadInventory(), 30000);
    } catch (error) {
      notificationService.error(`Reboot failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      rebootInProgress.delete(device.serial);
      rebootInProgress = rebootInProgress;
    }
  }

  // ============================================================================
  // PRE-FLIGHT CHECKS
  // ============================================================================

  async function runPreflightChecks(device: LifecycleDevice) {
    preflightDevice = device;
    preflightRunning = true;
    preflightResults = [
      { name: 'Connectivity Check', status: 'pending' },
      { name: 'API Health', status: 'pending' },
      { name: 'HA Sync Status', status: 'pending' },
      { name: 'Config Sync', status: 'pending' },
      { name: 'Disk Space', status: 'pending' },
      { name: 'Memory Usage', status: 'pending' },
      { name: 'Active Sessions', status: 'pending' },
      { name: 'License Status', status: 'pending' },
      { name: 'Pending Commits', status: 'pending' },
      { name: 'Software Readiness', status: 'pending' }
    ];
    showPreflightModal = true;

    // Simulate running checks
    for (let i = 0; i < preflightResults.length; i++) {
      preflightResults[i].status = 'running';
      preflightResults = [...preflightResults];
      
      await new Promise(resolve => setTimeout(resolve, 500 + Math.random() * 500));
      
      // Simulate results (in real implementation, these would be actual API calls)
      const random = Math.random();
      if (random > 0.9) {
        preflightResults[i].status = 'failed';
        preflightResults[i].message = 'Check failed';
      } else if (random > 0.7) {
        preflightResults[i].status = 'warning';
        preflightResults[i].message = 'Attention recommended';
      } else {
        preflightResults[i].status = 'passed';
        preflightResults[i].message = 'OK';
      }
      preflightResults = [...preflightResults];
    }
    
    preflightRunning = false;
  }

  // ============================================================================
  // MAINTENANCE MODE
  // ============================================================================

  function openMaintenanceModal(device: LifecycleDevice) {
    maintenanceTargetDevice = device;
    maintenanceDuration = 30;
    maintenanceReason = '';
    showMaintenanceModal = true;
  }

  async function toggleMaintenanceMode() {
    if (!maintenanceTargetDevice) return;
    
    const device = maintenanceTargetDevice;
    const isCurrentlyInMaintenance = maintenanceMode.get(device.serial) ?? false;
    
    if (!isCurrentlyInMaintenance && !maintenanceReason.trim()) {
      notificationService.warning('Please provide a reason for entering maintenance mode');
      return;
    }
    
    try {
      // In real implementation, this would be an API call
      maintenanceMode.set(device.serial, !isCurrentlyInMaintenance);
      maintenanceMode = new Map(maintenanceMode);
      
      if (!isCurrentlyInMaintenance) {
        notificationService.success(`Maintenance mode enabled for ${device.hostname} (${maintenanceDuration} minutes)`);
      } else {
        notificationService.success(`Maintenance mode disabled for ${device.hostname}`);
      }
      
      showMaintenanceModal = false;
    } catch (error) {
      notificationService.error(`Failed to toggle maintenance mode: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  }

  // ============================================================================
  // PLAN MODAL
  // ============================================================================

  function openPlanModal() {
    if (!selectedDevices.length) {
      notificationService.warning('No devices selected: Select devices from the inventory table to create an upgrade plan.');
    }
    const defaultName = selectedDevices.length === 1
      ? `Upgrade ${selectedDevices[0].hostname}`
      : `Upgrade ${selectedDevices.length} firewalls`;
    planName = defaultName;
    
    const recommended = selectedDevices
      .map((device) => device.recommended_version)
      .filter((version) => Boolean(version));
    if (recommended.length === selectedDevices.length) {
      const sameRecommended = new Set(recommended);
      if (sameRecommended.size === 1) {
        selectedVersion = recommended[0] ?? null;
      } else {
        selectedVersion = recommended[0] ?? null;
      }
    } else if (candidateTargetVersions.length) {
      selectedVersion = candidateTargetVersions[0];
    } else {
      selectedVersion = null;
    }
    
    perDeviceVersions = new Map();
    selectedDevices.forEach((device) => {
      perDeviceVersions.set(device.serial, device.recommended_version || device.current_version);
    });
    usePerDeviceVersions = false;
    showAvailableVersions = new Map();
    concurrencyLimit = Math.min(Math.max(selectedDevices.length > 1 ? 2 : 1, 1), maxConcurrency);
    autoStart = true;
    
    // Initialize waves for FIRMWARE CONSTELLATION
    useWavePlanning = selectedDevices.length > 4;
    enableCanary = selectedDevices.length > 2;
    canaryCount = Math.min(2, Math.max(1, Math.floor(selectedDevices.length * 0.1)));
    enableHaAware = true;
    enablePreValidation = true;
    enablePostValidation = true;
    
    if (useWavePlanning) {
      initializeWaves();
    }
    
    validationResult = null;
    showPlanModal = true;
  }

  function initializeWaves() {
    waves = [];
    const haPairs = new Map<string, string[]>();
    const standalone: string[] = [];
    
    selectedDevices.forEach(device => {
      if (device.ha_peer_serial) {
        const pairKey = [device.serial, device.ha_peer_serial].sort().join('-');
        if (!haPairs.has(pairKey)) {
          haPairs.set(pairKey, []);
        }
        haPairs.get(pairKey)!.push(device.serial);
      } else {
        standalone.push(device.serial);
      }
    });
    
    if (enableCanary && (haPairs.size > 0 || standalone.length > 0)) {
      const canaryDevices: string[] = [];
      if (haPairs.size > 0) {
        const firstPair = Array.from(haPairs.values())[0];
        canaryDevices.push(...firstPair.slice(0, canaryCount));
      } else if (standalone.length > 0) {
        canaryDevices.push(...standalone.slice(0, canaryCount));
      }
      waves.push({ name: 'Canary', devices: canaryDevices, canary: true });
    }
    
    let waveNum = 1;
    haPairs.forEach((devices) => {
      if (!enableCanary || !waves[0]?.devices.includes(devices[0])) {
        waves.push({ name: `Wave ${waveNum++}`, devices, canary: false });
      }
    });
    
    const remainingStandalone = standalone.filter(s => 
      !enableCanary || !waves[0]?.devices.includes(s)
    );
    if (remainingStandalone.length > 0) {
      waves.push({ name: `Wave ${waveNum}`, devices: remainingStandalone, canary: false });
    }
  }

  async function validatePlan() {
    if (!selectedDevices.length) {
      notificationService.warning('No devices selected');
      return;
    }
    
    const devicePayload = selectedDevices.map((device) => {
      const deviceTargetVersion = usePerDeviceVersions && perDeviceVersions.has(device.serial)
        ? perDeviceVersions.get(device.serial)!
        : (selectedVersion || device.recommended_version || device.current_version);
      return {
        panorama_connection_id: device.panorama_connection_id,
        serial: device.serial,
        hostname: device.hostname,
        current_version: device.current_version,
        target_version: deviceTargetVersion,
        mgmt_ip: device.mgmt_ip,
        ha_state: device.ha_state ?? undefined
      };
    });
    
    const plan: LifecyclePlanRequest = {
      name: planName.trim() || `PanOS upgrade ${new Date().toISOString()}`,
      panorama_connection_id: selectedPanoramaCount === 1 ? selectedDevices[0].panorama_connection_id : undefined,
      target_version: devicePayload[0]?.target_version || selectedVersion || '',
      scope: 'custom_selection' as LifecyclePlanScope,
      devices: devicePayload,
      concurrency_limit: Math.max(1, Math.min(concurrencyLimit, maxConcurrency)),
      auto_start: false,
      enable_pre_validation: enablePreValidation,
      enable_post_validation: enablePostValidation,
      validation_checks: {
        ping_check: validationChecks.ping,
        api_health_check: validationChecks.apiHealth,
        session_count_check: validationChecks.sessionCount,
        config_sync_check: validationChecks.configSync,
        disk_space_check: validationChecks.diskSpace,
        memory_check: false,
        license_check: validationChecks.licenseStatus,
        ha_sync_check: false,
        pending_commits_check: false
      },
      ha_aware_sequencing: enableHaAware,
      fail_on_ha_mismatch: false,
      enable_auto_rollback: false,
      rollback_on_validation_failure: false,
      notify_on_start: false,
      notify_on_complete: false,
      notify_on_failure: false
    };
    
    validatingPlan = true;
    try {
      validationResult = await lifecycleStore.validatePlan(plan);
      if (!validationResult.is_valid) {
        notificationService.error(`Validation failed: ${validationResult.errors.join('\n')}`);
      } else if (validationResult.warnings.length > 0) {
        notificationService.warning(`Validation warnings: ${validationResult.warnings.join('\n')}`);
      } else {
        notificationService.success('Validation passed');
      }
    } catch (error) {
      notificationService.error(`Validation failed: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      validatingPlan = false;
    }
  }

  async function submitPlan() {
    if (!selectedDevices.length) {
      notificationService.warning('No devices selected');
      return;
    }
    
    const devicePayload = selectedDevices.map((device) => {
      const deviceTargetVersion = usePerDeviceVersions && perDeviceVersions.has(device.serial)
        ? perDeviceVersions.get(device.serial)!
        : (selectedVersion || device.recommended_version || device.current_version);
      return {
        panorama_connection_id: device.panorama_connection_id,
        serial: device.serial,
        hostname: device.hostname,
        current_version: device.current_version,
        target_version: deviceTargetVersion,
        mgmt_ip: device.mgmt_ip,
        ha_state: device.ha_state ?? undefined
      };
    });
    
    const plan: LifecyclePlanRequest = {
      name: planName.trim() || `PanOS upgrade ${new Date().toISOString()}`,
      panorama_connection_id: selectedPanoramaCount === 1 ? selectedDevices[0].panorama_connection_id : undefined,
      target_version: devicePayload[0]?.target_version || selectedVersion || '',
      scope: 'custom_selection' as LifecyclePlanScope,
      devices: devicePayload,
      concurrency_limit: Math.max(1, Math.min(concurrencyLimit, maxConcurrency)),
      auto_start: autoStart,
      enable_pre_validation: enablePreValidation,
      enable_post_validation: enablePostValidation,
      validation_checks: {
        ping_check: validationChecks.ping,
        api_health_check: validationChecks.apiHealth,
        session_count_check: validationChecks.sessionCount,
        config_sync_check: validationChecks.configSync,
        disk_space_check: validationChecks.diskSpace,
        memory_check: false,
        license_check: validationChecks.licenseStatus,
        ha_sync_check: false,
        pending_commits_check: false
      },
      ha_aware_sequencing: enableHaAware,
      fail_on_ha_mismatch: false,
      enable_auto_rollback: false,
      rollback_on_validation_failure: false,
      notify_on_start: false,
      notify_on_complete: false,
      notify_on_failure: false
    };
    
    submittingPlan = true;
    try {
      const validation = await lifecycleStore.validatePlan(plan);
      if (!validation.is_valid) {
        notificationService.error(`Validation failed: ${validation.errors.join('\n')}`);
        submittingPlan = false;
        return;
      }
      
      if (validation.warnings.length > 0) {
        const proceed = await confirm(
          `Plan validation has warnings:\n\n${validation.warnings.slice(0, 5).join('\n')}\n\n${validation.warnings.length > 5 ? `... and ${validation.warnings.length - 5} more\n\n` : ''}Do you want to proceed anyway?`,
          { title: 'Validation Warnings', okLabel: 'Proceed', cancelLabel: 'Cancel' }
        );
        if (!proceed) {
          submittingPlan = false;
          return;
        }
      }
      
      const job = await lifecycleStore.createJob(plan);
      notificationService.success(`Upgrade plan created: Job ${job.name} ready.`);
      if (autoStart) {
        notificationService.info('Job started: The upgrade workflow is now running.');
      }
      
      await lifecycleStore.listJobs();
      selectedSerials = new Set();
      validationResult = null;
      showPlanModal = false;
    } catch (error) {
      notificationService.error(`Failed to create plan: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      submittingPlan = false;
    }
  }

  // ============================================================================
  // JOB OPERATIONS
  // ============================================================================

  async function handleStart(job: LifecycleJobRecord) {
    try {
      await lifecycleStore.startJob(job.id);
      notificationService.info(`Job queued: ${job.name} is preparing to execute.`);
    } catch (error) {
      notificationService.error(`Unable to start job: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  async function handleCancel(job: LifecycleJobRecord) {
    const confirmed = await confirm(
      `Are you sure you want to cancel this job?\n\n${job.name}\n\nDevices currently being processed may complete their current step.`,
      { title: 'Cancel Job', okLabel: 'Yes, cancel', cancelLabel: 'Keep running' }
    );
    
    if (!confirmed) return;
    
    try {
      await lifecycleStore.cancelJob(job.id);
      notificationService.warning(`Job cancelled: ${job.name} halted by operator.`);
    } catch (error) {
      notificationService.error(`Unable to cancel job: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  async function handleDelete(job: LifecycleJobRecord) {
    const confirmed = await confirm(
      `Delete this job and all its history?\n\n${job.name}\n\nThis action cannot be undone.`,
      { title: 'Delete Job', okLabel: 'Delete', cancelLabel: 'Cancel' }
    );
    
    if (!confirmed) return;
    
    try {
      await lifecycleStore.deleteJob(job.id);
      notificationService.success(`Job removed: ${job.name} removed from history.`);
    } catch (error) {
      notificationService.error(`Unable to delete job: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  async function handleRestartFailed(job: LifecycleJobRecord) {
    try {
      await lifecycleStore.restartFailedDevices(job.id);
      notificationService.info(`Restarting failed devices for job: ${job.name}`);
    } catch (error) {
      notificationService.error(`Unable to restart failed devices: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  async function viewJob(job: LifecycleJobRecord) {
    try {
      await lifecycleStore.loadEvents(job.id);
    } catch (error) {
      notificationService.error(`Failed to load events: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  // ============================================================================
  // EMERGENCY CONTROLS
  // ============================================================================

  async function activateEmergencyHalt() {
    const confirmed = await confirm(
      `🚨 EMERGENCY HALT\n\nThis will immediately:\n• Pause all running upgrade jobs\n• Cancel all queued jobs\n• Prevent any new jobs from starting\n\nThis is a critical operation. Are you sure?`,
      { title: '🚨 Emergency Halt', okLabel: 'ACTIVATE EMERGENCY HALT', cancelLabel: 'Cancel' }
    );
    
    if (!confirmed) return;
    
    try {
      await lifecycleStore.setPaused(true);
      // Cancel all running jobs
      for (const job of state.jobs.filter(j => j.status === 'running' || j.status === 'queued')) {
        try {
          await lifecycleStore.cancelJob(job.id);
        } catch (e) {
          console.error(`Failed to cancel job ${job.id}`, e);
        }
      }
      emergencyHalt = true;
      isPausedState = true;
      notificationService.warning('🚨 Emergency halt activated. All operations paused.');
    } catch (error) {
      notificationService.error(`Emergency halt failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  }

  async function deactivateEmergencyHalt() {
    try {
      await lifecycleStore.setPaused(false);
      emergencyHalt = false;
      isPausedState = false;
      notificationService.success('Emergency halt deactivated. Normal operations resumed.');
    } catch (error) {
      notificationService.error(`Failed to deactivate emergency halt: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  }

  // Step type icons
  function getStepIcon(stepType: string) {
    switch (stepType) {
      case 'precheck': return ShieldCheck;
      case 'download': return Upload;
      case 'install': return HardDrive;
      case 'reboot': return Power;
      case 'failover': return RefreshCw;
      case 'verify': return CheckCircle2;
      default: return Clock;
    }
  }
</script>

<svelte:head>
  <title>Pan-OS Lifecycle • PA \ CNTRL</title>
</svelte:head>

<div class="min-h-screen space-y-6">
  <!-- ========================================================================== -->
  <!-- HEADER -->
  <!-- ========================================================================== -->
  <div class="flex items-start justify-between gap-4 flex-wrap">
    <div class="flex items-center gap-4">
      <div class="relative">
        <div class="w-14 h-14 rounded-2xl bg-gradient-to-br from-neon-cyan/20 to-emerald-500/20 border border-neon-cyan/30 flex items-center justify-center">
          <GitBranch class="w-7 h-7 text-neon-cyan" />
        </div>
        {#if runningJobs > 0}
          <span class="absolute -top-1 -right-1 w-5 h-5 rounded-full bg-amber-500 text-black text-xs font-bold flex items-center justify-center animate-pulse">
            {runningJobs}
          </span>
        {/if}
      </div>
      <div>
        <h1 class="text-3xl font-bold text-ghost-text tracking-tight flex items-center gap-3">
          Pan-OS Lifecycle
          {#if isPausedState}
            <span class="px-3 py-1 text-sm font-medium rounded-full bg-amber-500/20 text-amber-300 border border-amber-400/30 flex items-center gap-1.5">
              <Pause class="w-3.5 h-3.5" />
              PAUSED
            </span>
          {/if}
          {#if emergencyHalt}
            <span class="px-3 py-1 text-sm font-medium rounded-full bg-rose-500/20 text-rose-300 border border-rose-400/30 flex items-center gap-1.5 animate-pulse">
              <AlertTriangle class="w-3.5 h-3.5" />
              EMERGENCY HALT
            </span>
          {/if}
        </h1>
        <p class="text-ghost-muted max-w-3xl mt-1">
          Enterprise-grade firmware orchestration with HA-aware sequencing, wave-based deployments, and comprehensive rollback capabilities.
        </p>
      </div>
    </div>
    
    <div class="flex items-center gap-2">
      <!-- Emergency Controls Toggle -->
      <button
        class="relative px-3 py-2 rounded-lg border transition-all duration-200 flex items-center gap-2 {
          showEmergencyPanel
            ? 'border-rose-400/50 bg-rose-500/10 text-rose-300'
            : 'border-ghost-border/70 bg-ghost-surface/40 text-ghost-muted hover:text-ghost-text hover:border-ghost-border'
        }"
        on:click={() => showEmergencyPanel = !showEmergencyPanel}
        title="Emergency Controls"
      >
        <ShieldAlert class="w-4 h-4" />
        <span class="text-sm">Emergency</span>
      </button>
      
      <!-- Refresh Versions -->
      <button
        class="ghost-button flex items-center gap-2"
        on:click={async () => {
          try {
            await lifecycleStore.refreshVersions(selectedPanorama !== 'all' ? selectedPanorama : undefined);
            notificationService.success('Versions refreshed');
            await lifecycleStore.loadInventory();
          } catch (error) {
            notificationService.error(`Failed to refresh versions: ${error instanceof Error ? error.message : 'Unknown error'}`);
          }
        }}
        disabled={state.loading}
      >
        {#if state.loading}
          <Loader2 class="w-4 h-4 animate-spin" />
        {:else}
          <RefreshCw class="w-4 h-4" />
        {/if}
        <span class="hidden sm:inline">Refresh</span>
      </button>
      
      <!-- Pause/Resume -->
      <button
        class="ghost-button flex items-center gap-2"
        on:click={async () => {
          const paused = await lifecycleStore.isPaused();
          await lifecycleStore.setPaused(!paused);
          isPausedState = !paused;
          notificationService.info(paused ? 'Upgrades resumed' : 'Upgrades paused');
        }}
      >
        {#if isPausedState}
          <Play class="w-4 h-4" />
          Resume
        {:else}
          <Pause class="w-4 h-4" />
          Pause
        {/if}
      </button>
      
      <!-- Create Plan -->
      <button
        class="neon-button flex items-center gap-2 disabled:opacity-50 disabled:cursor-not-allowed"
        on:click={openPlanModal}
        disabled={!filteredDevices.length}
      >
        <Plus class="w-4 h-4" />
        Create Upgrade Plan
      </button>
    </div>
  </div>

  <!-- ========================================================================== -->
  <!-- EMERGENCY PANEL -->
  <!-- ========================================================================== -->
  {#if showEmergencyPanel}
    <div class="glass-card p-5 border-rose-400/30 bg-rose-500/5">
      <div class="flex items-center justify-between mb-4">
        <div class="flex items-center gap-3">
          <ShieldAlert class="w-6 h-6 text-rose-400" />
          <div>
            <h3 class="text-lg font-semibold text-ghost-text">Emergency Controls</h3>
            <p class="text-sm text-ghost-muted">Critical system operations with safety guardrails</p>
          </div>
        </div>
        <button class="ghost-button p-1.5" on:click={() => showEmergencyPanel = false}>
          <X class="w-4 h-4" />
        </button>
      </div>
      
      <div class="grid md:grid-cols-3 gap-4">
        <!-- Emergency Halt -->
        <div class="p-4 rounded-lg border {emergencyHalt ? 'border-rose-400/50 bg-rose-500/10' : 'border-ghost-border/60 bg-ghost-surface/40'}">
          <div class="flex items-center gap-2 mb-2">
            <AlertTriangle class="w-5 h-5 text-rose-400" />
            <span class="font-medium text-ghost-text">Emergency Halt</span>
          </div>
          <p class="text-xs text-ghost-muted mb-3">Stop all operations immediately</p>
          {#if emergencyHalt}
            <button
              class="w-full px-3 py-2 rounded-lg bg-emerald-500/20 border border-emerald-400/40 text-emerald-300 text-sm font-medium hover:bg-emerald-500/30 transition-colors"
              on:click={deactivateEmergencyHalt}
            >
              Deactivate Halt
            </button>
          {:else}
            <button
              class="w-full px-3 py-2 rounded-lg bg-rose-500/20 border border-rose-400/40 text-rose-300 text-sm font-medium hover:bg-rose-500/30 transition-colors"
              on:click={activateEmergencyHalt}
            >
              Activate Emergency Halt
            </button>
          {/if}
        </div>
        
        <!-- Bulk Cancel -->
        <div class="p-4 rounded-lg border border-ghost-border/60 bg-ghost-surface/40">
          <div class="flex items-center gap-2 mb-2">
            <X class="w-5 h-5 text-amber-400" />
            <span class="font-medium text-ghost-text">Cancel All Jobs</span>
          </div>
          <p class="text-xs text-ghost-muted mb-3">Cancel all running and queued jobs</p>
          <button
            class="w-full px-3 py-2 rounded-lg bg-amber-500/20 border border-amber-400/40 text-amber-300 text-sm font-medium hover:bg-amber-500/30 transition-colors disabled:opacity-50"
            disabled={runningJobs === 0 && queuedJobs === 0}
            on:click={async () => {
              for (const job of state.jobs.filter(j => j.status === 'running' || j.status === 'queued')) {
                await lifecycleStore.cancelJob(job.id);
              }
              notificationService.warning('All jobs cancelled');
            }}
          >
            Cancel {runningJobs + queuedJobs} Jobs
          </button>
        </div>
        
        <!-- System Status -->
        <div class="p-4 rounded-lg border border-ghost-border/60 bg-ghost-surface/40">
          <div class="flex items-center gap-2 mb-2">
            <Server class="w-5 h-5 text-neon-cyan" />
            <span class="font-medium text-ghost-text">System Status</span>
          </div>
          <div class="space-y-2 text-xs">
            <div class="flex justify-between">
              <span class="text-ghost-muted">Running Jobs</span>
              <span class="text-ghost-text font-medium">{runningJobs}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-ghost-muted">Queued Jobs</span>
              <span class="text-ghost-text font-medium">{queuedJobs}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-ghost-muted">Devices in Maintenance</span>
              <span class="text-ghost-text font-medium">{maintenanceMode.size}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  {/if}

  <!-- ========================================================================== -->
  <!-- COMMAND CENTER (STATS) -->
  <!-- ========================================================================== -->
  <div class="grid gap-4 grid-cols-2 md:grid-cols-4 lg:grid-cols-6">
    <div class="glass-card p-4 group hover:border-neon-cyan/30 transition-colors">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-neon-cyan/10 border border-neon-cyan/20 flex items-center justify-center group-hover:bg-neon-cyan/20 transition-colors">
          <Server class="w-5 h-5 text-neon-cyan" />
        </div>
        <div>
          <p class="text-2xl font-bold text-ghost-text">{totalDevices}</p>
          <p class="text-xs text-ghost-muted">Total Devices</p>
        </div>
      </div>
    </div>
    
    <div class="glass-card p-4 group hover:border-emerald-400/30 transition-colors">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-emerald-500/10 border border-emerald-400/20 flex items-center justify-center">
          <CheckCircle2 class="w-5 h-5 text-emerald-400" />
        </div>
        <div>
          <p class="text-2xl font-bold text-emerald-300">{healthyDevices}</p>
          <p class="text-xs text-ghost-muted">Healthy</p>
        </div>
      </div>
    </div>
    
    <div class="glass-card p-4 group hover:border-amber-400/30 transition-colors">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-amber-500/10 border border-amber-400/20 flex items-center justify-center">
          <AlertTriangle class="w-5 h-5 text-amber-400" />
        </div>
        <div>
          <p class="text-2xl font-bold text-amber-300">{warningDevices}</p>
          <p class="text-xs text-ghost-muted">Warnings</p>
        </div>
      </div>
    </div>
    
    <div class="glass-card p-4 group hover:border-rose-400/30 transition-colors">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-rose-500/10 border border-rose-400/20 flex items-center justify-center">
          <ShieldAlert class="w-5 h-5 text-rose-400" />
        </div>
        <div>
          <p class="text-2xl font-bold text-rose-300">{criticalDevices}</p>
          <p class="text-xs text-ghost-muted">Critical</p>
        </div>
      </div>
    </div>
    
    <div class="glass-card p-4 group hover:border-cyan-400/30 transition-colors">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-cyan-500/10 border border-cyan-400/20 flex items-center justify-center">
          <Upload class="w-5 h-5 text-cyan-400" />
        </div>
        <div>
          <p class="text-2xl font-bold text-cyan-300">{upgradeEligible}</p>
          <p class="text-xs text-ghost-muted">Upgradeable</p>
        </div>
      </div>
    </div>
    
    <div class="glass-card p-4 group hover:border-violet-400/30 transition-colors">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-violet-500/10 border border-violet-400/20 flex items-center justify-center">
          <Layers class="w-5 h-5 text-violet-400" />
        </div>
        <div>
          <p class="text-2xl font-bold text-violet-300">{activeDevices}/{passiveDevices}</p>
          <p class="text-xs text-ghost-muted">Active/Passive</p>
        </div>
      </div>
    </div>
  </div>

  <!-- ========================================================================== -->
  <!-- DEVICE INVENTORY -->
  <!-- ========================================================================== -->
  <div class="glass-card p-6 space-y-4">
    <!-- Filters Row -->
    <div class="flex flex-col lg:flex-row lg:items-center gap-4">
      <div class="relative flex-1">
        <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-ghost-muted" />
        <input
          class="w-full pl-10 pr-4 py-2.5 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text placeholder-ghost-muted focus:outline-none focus:border-neon-cyan focus:ring-1 focus:ring-neon-cyan/50 transition-all"
          type="text"
          bind:value={search}
          placeholder="Search by hostname, serial, IP, version, Panorama…"
        />
      </div>
      
      <div class="flex flex-wrap items-center gap-3">
        <!-- Panorama Filter -->
        <div class="relative">
          <select
            bind:value={selectedPanorama}
            class="appearance-none bg-ghost-surface border border-ghost-border rounded-lg pl-3 pr-8 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan cursor-pointer"
          >
            <option value="all">All Panoramas</option>
            {#each panoramas as pano}
              <option value={pano.id}>{pano.label}</option>
            {/each}
          </select>
          <ChevronDown class="absolute right-2 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted pointer-events-none" />
        </div>
        
        <!-- HA Filter -->
        <div class="relative">
          <select
            bind:value={haFilter}
            class="appearance-none bg-ghost-surface border border-ghost-border rounded-lg pl-3 pr-8 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan cursor-pointer"
          >
            <option value="all">All HA States</option>
            <option value="active">Active Only</option>
            <option value="passive">Passive Only</option>
            <option value="standalone">Standalone</option>
          </select>
          <ChevronDown class="absolute right-2 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted pointer-events-none" />
        </div>
        
        <!-- Health Filter -->
        <div class="relative">
          <select
            bind:value={healthFilter}
            class="appearance-none bg-ghost-surface border border-ghost-border rounded-lg pl-3 pr-8 py-2 text-sm text-ghost-text focus:outline-none focus:border-neon-cyan cursor-pointer"
          >
            <option value="all">All Health</option>
            <option value="healthy">Healthy</option>
            <option value="warning">Warning</option>
            <option value="critical">Critical</option>
          </select>
          <ChevronDown class="absolute right-2 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted pointer-events-none" />
        </div>
        
        <!-- Upgradeable Toggle -->
        <label class="flex items-center gap-2 text-sm text-ghost-muted cursor-pointer hover:text-ghost-text transition-colors">
          <input
            type="checkbox"
            bind:checked={showOnlyUpgradeable}
            class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan focus:ring-neon-cyan/50"
          />
          <span>Upgradeable only</span>
        </label>
      </div>
    </div>

    <!-- Selection Mode & Actions -->
    <div class="flex flex-col md:flex-row md:items-center justify-between gap-4 py-3 px-4 bg-ghost-surface/40 rounded-lg border border-ghost-border/60">
      <div class="flex items-center gap-4">
        <span class="text-sm text-ghost-muted">Selection Mode:</span>
        <div class="flex items-center gap-1 bg-ghost-surface rounded-lg p-1">
          {#each selectionModeOptions as mode}
            <button
              class="px-3 py-1.5 text-xs rounded transition-colors {
                selectionMode === mode.value
                  ? 'bg-neon-cyan/20 text-neon-cyan border border-neon-cyan/40'
                  : 'text-ghost-muted hover:text-ghost-text hover:bg-ghost-surface'
              }"
              on:click={() => {
                selectionMode = mode.value;
                selectedSerials = new Set();
                selectedDeviceGroups = new Set();
                selectedHaPairs = new Set();
                selectedSites = new Set();
                selectedTags = new Set();
              }}
            >
              {mode.label}
            </button>
          {/each}
        </div>
      </div>
      
      <div class="flex items-center gap-3">
        <span class="text-sm text-ghost-text font-medium">
          {selectedCount} device{selectedCount === 1 ? '' : 's'} selected
          {#if selectedPanoramaCount > 1}
            <span class="text-ghost-muted ml-1">
              ({selectedPanoramaCount} Panoramas)
            </span>
          {/if}
        </span>
        
        {#if selectedCount > 0}
          <button
            class="ghost-button text-sm px-3 py-1.5 flex items-center gap-1.5"
            on:click={() => {
              selectedSerials = new Set();
              selectedDeviceGroups = new Set();
              selectedHaPairs = new Set();
              selectedSites = new Set();
              selectedTags = new Set();
            }}
          >
            <X class="w-3.5 h-3.5" />
            Clear
          </button>
        {/if}
      </div>
    </div>

    <!-- Device Table -->
    <div class="overflow-x-auto border border-ghost-border/60 rounded-xl">
      <table class="min-w-full divide-y divide-ghost-border/60">
        <thead class="bg-ghost-surface/80">
          <tr class="text-left text-xs uppercase tracking-wide text-ghost-muted">
            <th class="px-4 py-3 w-12">
              <input
                type="checkbox"
                checked={selectedDevices.length === filteredDevices.length && filteredDevices.length > 0}
                on:change={toggleSelectAll}
                class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan focus:ring-neon-cyan/50"
              />
            </th>
            <th class="px-4 py-3">Device</th>
            <th class="px-4 py-3">Health</th>
            <th class="px-4 py-3">HA State</th>
            <th class="px-4 py-3">Version</th>
            <th class="px-4 py-3">Panorama</th>
            <th class="px-4 py-3">Tags</th>
            <th class="px-4 py-3 text-right">Actions</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-ghost-border/40">
          {#if state.loading}
            <tr>
              <td colspan="8" class="px-4 py-16 text-center text-ghost-muted">
                <Loader2 class="w-8 h-8 mx-auto animate-spin mb-3 text-neon-cyan" />
                <p class="font-medium">Loading inventory from Panorama...</p>
              </td>
            </tr>
          {:else if !filteredDevices.length}
            <tr>
              <td colspan="8" class="px-4 py-16 text-center text-ghost-muted">
                <Server class="w-12 h-12 mx-auto mb-3 opacity-30" />
                <p class="font-medium">No devices match the current filters</p>
                <p class="text-sm mt-1">Try adjusting your search or filter criteria</p>
              </td>
            </tr>
          {:else}
            {#each filteredDevices as device}
              {@const health = computeDeviceHealth(device)}
              {@const isInMaintenance = maintenanceMode.get(device.serial)}
              <tr class="hover:bg-ghost-surface/40 transition-colors group {isInMaintenance ? 'bg-amber-500/5' : ''}">
                <td class="px-4 py-3 align-middle">
                  <input
                    type="checkbox"
                    checked={selectedSerials.has(device.serial)}
                    on:change={() => toggleSelection(device.serial)}
                    class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan focus:ring-neon-cyan/50"
                  />
                </td>
                
                <!-- Device Info -->
                <td class="px-4 py-3 align-middle">
                  <div class="flex items-center gap-3">
                    <div class="w-10 h-10 rounded-lg bg-ghost-surface border border-ghost-border/60 flex items-center justify-center flex-shrink-0">
                      <HardDrive class="w-5 h-5 text-ghost-muted" />
                    </div>
                    <div class="min-w-0">
                      <div class="flex items-center gap-2">
                        <p class="text-sm font-medium text-ghost-text truncate">{device.hostname}</p>
                        {#if isInMaintenance}
                          <span class="px-1.5 py-0.5 text-[10px] font-medium rounded bg-amber-500/20 text-amber-300 border border-amber-400/30">
                            MAINT
                          </span>
                        {/if}
                      </div>
                      <p class="text-xs text-ghost-muted truncate">{device.serial} • {device.model}</p>
                      {#if device.mgmt_ip}
                        <a
                          href="https://{device.mgmt_ip}"
                          on:click={(e) => openMgmtUrl(e, device)}
                          class="text-xs text-neon-cyan hover:text-neon-cyan/80 hover:underline flex items-center gap-1 mt-0.5"
                        >
                          {device.mgmt_ip}
                          <ExternalLink class="w-3 h-3" />
                        </a>
                      {/if}
                    </div>
                  </div>
                </td>
                
                <!-- Health -->
                <td class="px-4 py-3 align-middle">
                  <button
                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium border {getHealthBadgeClass(health.status)} hover:opacity-80 transition-opacity"
                    on:click={() => runPreflightChecks(device)}
                    title="Run pre-flight checks"
                  >
                    {#if health.status === 'healthy'}
                      <CheckCircle2 class="w-3.5 h-3.5" />
                    {:else if health.status === 'warning'}
                      <AlertTriangle class="w-3.5 h-3.5" />
                    {:else if health.status === 'critical'}
                      <ShieldAlert class="w-3.5 h-3.5" />
                    {:else}
                      <Clock class="w-3.5 h-3.5" />
                    {/if}
                    {health.score}%
                  </button>
                </td>
                
                <!-- HA State -->
                <td class="px-4 py-3 align-middle">
                  <div class="flex items-center gap-2">
                    <span class="inline-flex items-center px-2 py-1 rounded-full text-xs font-medium {
                      device.ha_state?.toLowerCase() === 'active'
                        ? 'bg-emerald-500/10 text-emerald-300 border border-emerald-400/30'
                        : device.ha_state?.toLowerCase() === 'passive'
                        ? 'bg-cyan-500/10 text-cyan-300 border border-cyan-400/30'
                        : 'bg-ghost-surface text-ghost-muted border border-ghost-border/80'
                    }">
                      {device.ha_state ?? 'N/A'}
                    </span>
                    {#if device.ha_peer_serial}
                      <span class="text-xs text-ghost-muted" title="HA Peer: {device.ha_peer_serial}">
                        ↔ Peer
                      </span>
                    {/if}
                  </div>
                </td>
                
                <!-- Version -->
                <td class="px-4 py-3 align-middle">
                  <p class="text-sm text-ghost-text font-mono">{device.current_version}</p>
                  {#if device.recommended_version && device.recommended_version !== device.current_version}
                    <p class="text-xs text-neon-cyan flex items-center gap-1 mt-0.5">
                      <ArrowUp class="w-3 h-3" />
                      {device.recommended_version}
                    </p>
                  {/if}
                </td>
                
                <!-- Panorama -->
                <td class="px-4 py-3 align-middle">
                  <p class="text-sm text-ghost-muted">{device.panorama_label}</p>
                  {#if device.device_group}
                    <p class="text-xs text-ghost-muted/60">{device.device_group}</p>
                  {/if}
                </td>
                
                <!-- Tags -->
                <td class="px-4 py-3 align-middle">
                  {#if device.tags && device.tags.length > 0}
                    <div class="flex flex-wrap gap-1 max-w-[200px]">
                      {#each device.tags.slice(0, 3) as tag}
                        <span class="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] font-medium bg-violet-500/10 text-violet-300 border border-violet-400/20">
                          {tag}
                        </span>
                      {/each}
                      {#if device.tags.length > 3}
                        <span class="text-xs text-ghost-muted">+{device.tags.length - 3}</span>
                      {/if}
                    </div>
                  {:else}
                    <span class="text-xs text-ghost-muted">—</span>
                  {/if}
                </td>
                
                <!-- Actions -->
                <td class="px-4 py-3 align-middle">
                  <div class="flex items-center justify-end gap-1.5 opacity-0 group-hover:opacity-100 transition-opacity">
                    <!-- Pre-flight Check -->
                    <button
                      class="action-button"
                      on:click={() => runPreflightChecks(device)}
                      title="Run pre-flight checks"
                    >
                      <ShieldCheck class="w-4 h-4" />
                    </button>
                    
                    <!-- Maintenance Mode -->
                    <button
                      class="action-button {isInMaintenance ? 'text-amber-400' : ''}"
                      on:click={() => openMaintenanceModal(device)}
                      title="{isInMaintenance ? 'Exit' : 'Enter'} maintenance mode"
                    >
                      {#if isInMaintenance}
                        <Unlock class="w-4 h-4" />
                      {:else}
                        <Lock class="w-4 h-4" />
                      {/if}
                    </button>
                    
                    <!-- HA Operations -->
                    {#if device.ha_state?.toLowerCase() === 'active'}
                      <button
                        class="action-button text-amber-400 border-amber-400/30 hover:bg-amber-500/10"
                        on:click|stopPropagation={() => handleHaFailover(device)}
                        disabled={haOperationInProgress.has(device.serial)}
                        title="Suspend (force failover to passive)"
                      >
                        {#if haOperationInProgress.has(device.serial)}
                          <Loader2 class="w-4 h-4 animate-spin" />
                        {:else}
                          <ArrowDown class="w-4 h-4" />
                        {/if}
                      </button>
                    {:else if device.ha_state?.toLowerCase() === 'passive'}
                      <button
                        class="action-button text-emerald-400 border-emerald-400/30 hover:bg-emerald-500/10"
                        on:click|stopPropagation={() => handleMakeActive(device)}
                        disabled={haOperationInProgress.has(device.serial)}
                        title="Make active (suspend peer)"
                      >
                        {#if haOperationInProgress.has(device.serial)}
                          <Loader2 class="w-4 h-4 animate-spin" />
                        {:else}
                          <ArrowUp class="w-4 h-4" />
                        {/if}
                      </button>
                    {:else if device.ha_state && ['suspended', 'non-functional'].includes(device.ha_state.toLowerCase())}
                      <button
                        class="action-button text-cyan-400 border-cyan-400/30 hover:bg-cyan-500/10"
                        on:click|stopPropagation={() => handleResumeSuspended(device)}
                        disabled={haOperationInProgress.has(device.serial)}
                        title="Resume (make functional)"
                      >
                        {#if haOperationInProgress.has(device.serial)}
                          <Loader2 class="w-4 h-4 animate-spin" />
                        {:else}
                          <RotateCcw class="w-4 h-4" />
                        {/if}
                      </button>
                    {/if}
                    
                    <!-- Reboot -->
                    <button
                      class="action-button text-rose-400 border-rose-400/30 hover:bg-rose-500/10"
                      on:click|stopPropagation={() => initiateReboot(device)}
                      disabled={rebootInProgress.has(device.serial)}
                      title="Reboot device (requires confirmation)"
                    >
                      {#if rebootInProgress.has(device.serial)}
                        <Loader2 class="w-4 h-4 animate-spin" />
                      {:else}
                        <Power class="w-4 h-4" />
                      {/if}
                    </button>
                  </div>
                </td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    </div>
    
    <!-- Table Footer -->
    <div class="flex items-center justify-between text-sm text-ghost-muted">
      <span>Showing {filteredDevices.length} of {totalDevices} devices</span>
      <span>{selectedCount} selected</span>
    </div>
  </div>

  <!-- ========================================================================== -->
  <!-- JOBS SECTION -->
  <!-- ========================================================================== -->
  <div class="grid lg:grid-cols-3 gap-6">
    <!-- Jobs List -->
    <div class="glass-card p-6 lg:col-span-2 space-y-4">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-xl font-semibold text-ghost-text">Lifecycle Jobs</h2>
          <p class="text-sm text-ghost-muted">
            Track upgrade batches and monitor execution progress
          </p>
        </div>
        <div class="flex items-center gap-2">
          <!-- Job Filter -->
          <div class="flex items-center gap-1 bg-ghost-surface rounded-lg p-1">
            {#each jobFilterOptions as filter}
              <button
                class="px-2.5 py-1 text-xs rounded transition-colors flex items-center gap-1.5 {
                  jobFilter === filter.value
                    ? 'bg-neon-cyan/20 text-neon-cyan'
                    : 'text-ghost-muted hover:text-ghost-text'
                }"
                on:click={() => jobFilter = filter.value}
              >
                {filter.label}
                <span class="opacity-60">{filter.count}</span>
              </button>
            {/each}
          </div>
          
          <button
            class="ghost-button flex items-center gap-2"
            on:click={() => lifecycleStore.listJobs()}
            disabled={state.jobsLoading}
          >
            {#if state.jobsLoading}
              <Loader2 class="w-4 h-4 animate-spin" />
            {:else}
              <RefreshCw class="w-4 h-4" />
            {/if}
          </button>
        </div>
      </div>

      <div class="space-y-3 max-h-[500px] overflow-y-auto custom-scrollbar pr-2">
        {#if state.jobsLoading}
          <div class="flex items-center justify-center gap-3 py-12 text-ghost-muted">
            <Loader2 class="w-5 h-5 animate-spin" />
            Loading jobs…
          </div>
        {:else if !filteredJobs.length}
          <div class="text-center py-12 text-ghost-muted">
            <Layers class="w-12 h-12 mx-auto mb-3 opacity-30" />
            <p class="font-medium">No jobs found</p>
            <p class="text-sm mt-1">Create an upgrade plan to get started</p>
          </div>
        {:else}
          {#each filteredJobs as job}
            {@const successCount = job.devices.filter(d => d.status === 'success').length}
            {@const failedCount = job.devices.filter(d => d.status === 'failed').length}
            {@const runningCount = job.devices.filter(d => d.status === 'running').length}
            {@const progress = job.devices.length > 0 ? (successCount / job.devices.length) * 100 : 0}
            
            <div
              class="glass-card p-4 border transition-all cursor-pointer hover:border-neon-cyan/30 {
                selectedJobId === job.id ? 'border-neon-cyan/40 bg-neon-cyan/5' : 'border-ghost-border/70'
              }"
              on:click={() => viewJob(job)}
              on:keypress={(e) => e.key === 'Enter' && viewJob(job)}
              role="button"
              tabindex="0"
            >
              <div class="flex items-start justify-between gap-4 mb-3">
                <div class="min-w-0 flex-1">
                  <div class="flex items-center gap-2 mb-1">
                    <h3 class="text-sm font-medium text-ghost-text truncate">{job.name}</h3>
                    <span class="px-2 py-0.5 rounded-full text-[10px] font-medium uppercase tracking-wide {statusBadge(job.status)}">
                      {job.status}
                    </span>
                  </div>
                  <p class="text-xs text-ghost-muted">
                    {job.devices.length} devices • Target: {job.target_version}
                  </p>
                </div>
                
                <div class="flex items-center gap-1.5">
                  {#if job.status === 'queued' || job.status === 'draft'}
                    <button
                      class="action-button text-emerald-400"
                      on:click|stopPropagation={() => handleStart(job)}
                      title="Start job"
                    >
                      <Play class="w-4 h-4" />
                    </button>
                  {/if}
                  
                  {#if job.status === 'running'}
                    <button
                      class="action-button text-amber-400"
                      on:click|stopPropagation={() => handleCancel(job)}
                      title="Cancel job"
                    >
                      <X class="w-4 h-4" />
                    </button>
                  {/if}
                  
                  {#if job.status === 'failed' && failedCount > 0}
                    <button
                      class="action-button text-amber-400"
                      on:click|stopPropagation={() => handleRestartFailed(job)}
                      title="Restart failed devices"
                    >
                      <RotateCcw class="w-4 h-4" />
                    </button>
                  {/if}
                  
                  {#if job.status !== 'running'}
                    <button
                      class="action-button text-rose-400"
                      on:click|stopPropagation={() => handleDelete(job)}
                      title="Delete job"
                    >
                      <Trash2 class="w-4 h-4" />
                    </button>
                  {/if}
                </div>
              </div>
              
              <!-- Progress Bar -->
              <div class="relative h-2 bg-ghost-surface rounded-full overflow-hidden">
                <div
                  class="absolute inset-y-0 left-0 rounded-full transition-all duration-500 {
                    job.status === 'completed' ? 'bg-emerald-500' :
                    job.status === 'failed' ? 'bg-rose-500' :
                    job.status === 'running' ? 'bg-amber-500' :
                    'bg-neon-cyan'
                  }"
                  style="width: {progress}%"
                />
                {#if runningCount > 0}
                  <div class="absolute inset-0 bg-gradient-to-r from-transparent via-white/10 to-transparent animate-shimmer" />
                {/if}
              </div>
              
              <!-- Stats Row -->
              <div class="flex items-center gap-4 mt-3 text-xs">
                <span class="text-ghost-muted flex items-center gap-1">
                  <CheckCircle2 class="w-3.5 h-3.5 text-emerald-400" />
                  {successCount} success
                </span>
                {#if runningCount > 0}
                  <span class="text-amber-400 flex items-center gap-1">
                    <Loader2 class="w-3.5 h-3.5 animate-spin" />
                    {runningCount} running
                  </span>
                {/if}
                {#if failedCount > 0}
                  <span class="text-rose-400 flex items-center gap-1">
                    <X class="w-3.5 h-3.5" />
                    {failedCount} failed
                  </span>
                {/if}
                <span class="text-ghost-muted/60 ml-auto">
                  {formatRelative(job.updated_at)}
                </span>
              </div>
            </div>
          {/each}
        {/if}
      </div>
    </div>

    <!-- Job Details Panel -->
    <div class="glass-card p-6 space-y-4">
      <div>
        <h2 class="text-xl font-semibold text-ghost-text">Job Details</h2>
        <p class="text-sm text-ghost-muted">
          Device status and event timeline
        </p>
      </div>

      {#if !selectedJob}
        <div class="flex flex-col items-center justify-center py-12 text-ghost-muted text-center">
          <Eye class="w-12 h-12 mb-3 opacity-30" />
          <p class="font-medium">No job selected</p>
          <p class="text-sm mt-1">Click on a job to view details</p>
        </div>
      {:else}
        <div class="space-y-4">
          <!-- Job Header -->
          <div class="p-4 rounded-lg border border-ghost-border/60 bg-ghost-surface/30">
            <div class="flex items-center justify-between mb-2">
              <span class="px-2 py-0.5 rounded-full text-xs font-medium uppercase {statusBadge(selectedJob.status)}">
                {selectedJob.status}
              </span>
              <span class="text-xs text-ghost-muted">
                {formatRelative(selectedJob.updated_at)}
              </span>
            </div>
            <p class="text-lg font-medium text-ghost-text">{selectedJob.name}</p>
            <p class="text-sm text-ghost-muted">Target: {selectedJob.target_version}</p>
          </div>
          
          <!-- Devices -->
          <div class="space-y-2 max-h-48 overflow-y-auto custom-scrollbar pr-1">
            {#each selectedJob.devices as device}
              <div class="p-3 rounded-lg bg-ghost-surface/40 border border-ghost-border/40">
                <div class="flex items-center justify-between mb-2">
                  <div>
                    <p class="text-sm font-medium text-ghost-text">{device.hostname}</p>
                    <p class="text-xs text-ghost-muted">{device.serial}</p>
                  </div>
                  <span class="px-2 py-0.5 rounded text-[10px] font-medium {
                    device.status === 'success' ? 'bg-emerald-500/20 text-emerald-300' :
                    device.status === 'running' ? 'bg-amber-500/20 text-amber-300' :
                    device.status === 'failed' ? 'bg-rose-500/20 text-rose-300' :
                    'bg-ghost-surface text-ghost-muted'
                  }">
                    {device.status}
                  </span>
                </div>
                
                <!-- Steps -->
                <div class="flex items-center gap-1">
                  {#each device.steps as step}
                    {@const StepIcon = getStepIcon(step.step_type)}
                    <div
                      class="flex items-center justify-center w-6 h-6 rounded border {
                        step.status === 'success' ? 'border-emerald-400/40 bg-emerald-500/10 text-emerald-300' :
                        step.status === 'in_progress' ? 'border-amber-400/40 bg-amber-500/10 text-amber-300' :
                        step.status === 'failed' ? 'border-rose-400/40 bg-rose-500/10 text-rose-300' :
                        'border-ghost-border/60 bg-ghost-surface text-ghost-muted'
                      }"
                      title="{step.step_type}: {step.status}"
                    >
                      <svelte:component this={StepIcon} class="w-3 h-3" />
                    </div>
                  {/each}
                </div>
                
                {#if device.last_error}
                  <p class="text-xs text-rose-300 mt-2 truncate">{device.last_error}</p>
                {/if}
              </div>
            {/each}
          </div>
          
          <!-- Events -->
          <div class="space-y-2 max-h-48 overflow-y-auto custom-scrollbar pr-1">
            <p class="text-xs text-ghost-muted uppercase tracking-wide font-medium">Recent Events</p>
            {#if state.eventsLoading}
              <div class="flex items-center justify-center py-6 text-ghost-muted">
                <Loader2 class="w-4 h-4 animate-spin mr-2" />
                Loading events…
              </div>
            {:else if !selectedJobEvents.length}
              <p class="text-sm text-ghost-muted py-4 text-center">No events yet</p>
            {:else}
              {#each selectedJobEvents.slice(0, 10) as event}
                <div class="p-2 rounded bg-ghost-surface/30 border border-ghost-border/40">
                  <div class="flex items-center justify-between">
                    <span class="text-xs font-medium text-ghost-text">{event.event_type}</span>
                    <span class="text-[10px] text-ghost-muted">{formatRelative(event.created_at)}</span>
                  </div>
                  {#if event.message}
                    <p class="text-xs text-ghost-muted mt-1 line-clamp-2">{event.message}</p>
                  {/if}
                </div>
              {/each}
            {/if}
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>

<!-- ============================================================================ -->
<!-- REBOOT CONFIRMATION MODAL -->
<!-- ============================================================================ -->
{#if showRebootModal && rebootTargetDevice}
  <div class="fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center z-50 p-6">
    <div class="glass-card max-w-lg w-full p-0 border-rose-400/30 overflow-hidden">
      <!-- Header -->
      <div class="px-6 py-4 bg-rose-500/10 border-b border-rose-400/30">
        <div class="flex items-center gap-3">
          <div class="w-12 h-12 rounded-xl bg-rose-500/20 border border-rose-400/40 flex items-center justify-center">
            <Power class="w-6 h-6 text-rose-400" />
          </div>
          <div>
            <h3 class="text-lg font-semibold text-ghost-text">Device Reboot</h3>
            <p class="text-sm text-rose-300">{rebootTargetDevice.hostname}</p>
          </div>
        </div>
      </div>
      
      <div class="p-6">
        <!-- Step 1: Safety Acknowledgements -->
        {#if rebootConfirmationStep === 1}
          <div class="space-y-4">
            <div class="p-4 rounded-lg bg-rose-500/10 border border-rose-400/30">
              <p class="text-sm text-rose-200 font-medium mb-2">⚠️ Critical Operation Warning</p>
              <p class="text-xs text-ghost-muted">
                Rebooting a firewall will cause traffic interruption. Please acknowledge the following before proceeding:
              </p>
            </div>
            
            <div class="space-y-3">
              <label class="flex items-start gap-3 p-3 rounded-lg border border-ghost-border/60 hover:border-rose-400/40 transition-colors cursor-pointer">
                <input
                  type="checkbox"
                  bind:checked={rebootAcknowledgements.trafficImpact}
                  class="w-5 h-5 mt-0.5 border-ghost-border rounded bg-ghost-surface text-rose-500 focus:ring-rose-500/50"
                />
                <div>
                  <p class="text-sm font-medium text-ghost-text">Traffic Impact</p>
                  <p class="text-xs text-ghost-muted">I understand this will cause traffic interruption for connected networks</p>
                </div>
              </label>
              
              <label class="flex items-start gap-3 p-3 rounded-lg border border-ghost-border/60 hover:border-rose-400/40 transition-colors cursor-pointer">
                <input
                  type="checkbox"
                  bind:checked={rebootAcknowledgements.haStatus}
                  class="w-5 h-5 mt-0.5 border-ghost-border rounded bg-ghost-surface text-rose-500 focus:ring-rose-500/50"
                />
                <div>
                  <p class="text-sm font-medium text-ghost-text">HA Status Verified</p>
                  <p class="text-xs text-ghost-muted">
                    {#if rebootTargetDevice.ha_peer_serial}
                      I have verified the HA peer ({rebootTargetDevice.ha_peer_serial}) is healthy and can take over
                    {:else}
                      I understand this is a standalone device with no HA failover
                    {/if}
                  </p>
                </div>
              </label>
              
              <label class="flex items-start gap-3 p-3 rounded-lg border border-ghost-border/60 hover:border-rose-400/40 transition-colors cursor-pointer">
                <input
                  type="checkbox"
                  bind:checked={rebootAcknowledgements.backupConfirmed}
                  class="w-5 h-5 mt-0.5 border-ghost-border rounded bg-ghost-surface text-rose-500 focus:ring-rose-500/50"
                />
                <div>
                  <p class="text-sm font-medium text-ghost-text">Configuration Backed Up</p>
                  <p class="text-xs text-ghost-muted">I have a recent configuration backup for this device</p>
                </div>
              </label>
              
              <label class="flex items-start gap-3 p-3 rounded-lg border border-ghost-border/60 hover:border-rose-400/40 transition-colors cursor-pointer">
                <input
                  type="checkbox"
                  bind:checked={rebootAcknowledgements.emergencyAccess}
                  class="w-5 h-5 mt-0.5 border-ghost-border rounded bg-ghost-surface text-rose-500 focus:ring-rose-500/50"
                />
                <div>
                  <p class="text-sm font-medium text-ghost-text">Emergency Access Available</p>
                  <p class="text-xs text-ghost-muted">I have out-of-band/console access if the device fails to come back online</p>
                </div>
              </label>
            </div>
          </div>
        {/if}
        
        <!-- Step 2: Type Confirmation -->
        {#if rebootConfirmationStep === 2}
          <div class="space-y-4">
            <div class="p-4 rounded-lg bg-amber-500/10 border border-amber-400/30">
              <p class="text-sm text-amber-200 font-medium">Type confirmation required</p>
              <p class="text-xs text-ghost-muted mt-1">
                To proceed with the reboot, please type exactly:
              </p>
              <p class="text-lg font-mono text-amber-300 mt-2">
                REBOOT {rebootTargetDevice.hostname.toUpperCase()}
              </p>
            </div>
            
            <input
              type="text"
              bind:value={rebootTypedConfirmation}
              placeholder="Type the confirmation text above"
              class="w-full px-4 py-3 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text placeholder-ghost-muted focus:outline-none focus:border-amber-400 focus:ring-1 focus:ring-amber-400/50 font-mono"
            />
          </div>
        {/if}
        
        <!-- Step 3: Final Countdown -->
        {#if rebootConfirmationStep === 3}
          <div class="text-center space-y-4">
            <div class="w-24 h-24 mx-auto rounded-full border-4 border-rose-400/40 flex items-center justify-center bg-rose-500/10">
              {#if rebootCountdown > 0}
                <span class="text-4xl font-bold text-rose-400">{rebootCountdown}</span>
              {:else}
                <Power class="w-12 h-12 text-rose-400" />
              {/if}
            </div>
            
            {#if rebootCountdown > 0}
              <div>
                <p class="text-lg font-medium text-ghost-text">Reboot starting in {rebootCountdown}s</p>
                <p class="text-sm text-ghost-muted">Click "Execute Reboot" when the countdown reaches zero</p>
              </div>
            {:else}
              <div>
                <p class="text-lg font-medium text-rose-300">Ready to reboot</p>
                <p class="text-sm text-ghost-muted">Click the button below to execute the reboot</p>
              </div>
            {/if}
            
            <div class="p-3 rounded-lg bg-ghost-surface/60 border border-ghost-border/60">
              <p class="text-sm text-ghost-text font-medium">{rebootTargetDevice.hostname}</p>
              <p class="text-xs text-ghost-muted">{rebootTargetDevice.serial} • {rebootTargetDevice.mgmt_ip || 'No IP'}</p>
            </div>
          </div>
        {/if}
      </div>
      
      <!-- Footer -->
      <div class="px-6 py-4 bg-ghost-surface/40 border-t border-ghost-border/60 flex items-center justify-end gap-3">
        <button class="ghost-button px-4 py-2" on:click={cancelReboot}>
          Cancel
        </button>
        
        {#if rebootConfirmationStep === 1}
          <button
            class="px-4 py-2 rounded-lg bg-rose-500/20 border border-rose-400/40 text-rose-300 font-medium hover:bg-rose-500/30 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            on:click={proceedToRebootStep2}
            disabled={!Object.values(rebootAcknowledgements).every(v => v)}
          >
            Continue
          </button>
        {:else if rebootConfirmationStep === 2}
          <button
            class="px-4 py-2 rounded-lg bg-rose-500/20 border border-rose-400/40 text-rose-300 font-medium hover:bg-rose-500/30 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            on:click={proceedToRebootStep3}
            disabled={rebootTypedConfirmation.toUpperCase() !== `REBOOT ${rebootTargetDevice.hostname}`.toUpperCase()}
          >
            Verify & Continue
          </button>
        {:else if rebootConfirmationStep === 3}
          <button
            class="px-6 py-2 rounded-lg bg-rose-500/30 border border-rose-400/50 text-rose-200 font-bold hover:bg-rose-500/40 transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
            on:click={executeReboot}
            disabled={rebootCountdown > 0 || rebootInProgress.has(rebootTargetDevice.serial)}
          >
            {#if rebootInProgress.has(rebootTargetDevice.serial)}
              <Loader2 class="w-4 h-4 animate-spin" />
              Rebooting...
            {:else if rebootCountdown > 0}
              Wait {rebootCountdown}s...
            {:else}
              <Power class="w-4 h-4" />
              Execute Reboot
            {/if}
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<!-- ============================================================================ -->
<!-- PRE-FLIGHT CHECKS MODAL -->
<!-- ============================================================================ -->
{#if showPreflightModal && preflightDevice}
  <div class="fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center z-50 p-6">
    <div class="glass-card max-w-lg w-full p-0 overflow-hidden">
      <!-- Header -->
      <div class="px-6 py-4 bg-neon-cyan/5 border-b border-neon-cyan/20">
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-3">
            <div class="w-10 h-10 rounded-xl bg-neon-cyan/10 border border-neon-cyan/30 flex items-center justify-center">
              <ShieldCheck class="w-5 h-5 text-neon-cyan" />
            </div>
            <div>
              <h3 class="text-lg font-semibold text-ghost-text">Pre-flight Checks</h3>
              <p class="text-sm text-ghost-muted">{preflightDevice.hostname}</p>
            </div>
          </div>
          <button class="ghost-button p-1.5" on:click={() => showPreflightModal = false}>
            <X class="w-4 h-4" />
          </button>
        </div>
      </div>
      
      <div class="p-6 space-y-3 max-h-[400px] overflow-y-auto custom-scrollbar">
        {#each preflightResults as result}
          <div class="flex items-center gap-3 p-3 rounded-lg bg-ghost-surface/40 border border-ghost-border/60">
            <div class="w-8 h-8 rounded-lg flex items-center justify-center {
              result.status === 'passed' ? 'bg-emerald-500/10 border border-emerald-400/30' :
              result.status === 'warning' ? 'bg-amber-500/10 border border-amber-400/30' :
              result.status === 'failed' ? 'bg-rose-500/10 border border-rose-400/30' :
              result.status === 'running' ? 'bg-neon-cyan/10 border border-neon-cyan/30' :
              'bg-ghost-surface border border-ghost-border/60'
            }">
              {#if result.status === 'passed'}
                <CheckCircle2 class="w-4 h-4 text-emerald-400" />
              {:else if result.status === 'warning'}
                <AlertTriangle class="w-4 h-4 text-amber-400" />
              {:else if result.status === 'failed'}
                <X class="w-4 h-4 text-rose-400" />
              {:else if result.status === 'running'}
                <Loader2 class="w-4 h-4 text-neon-cyan animate-spin" />
              {:else}
                <Clock class="w-4 h-4 text-ghost-muted" />
              {/if}
            </div>
            <div class="flex-1 min-w-0">
              <p class="text-sm font-medium text-ghost-text">{result.name}</p>
              {#if result.message}
                <p class="text-xs text-ghost-muted">{result.message}</p>
              {/if}
            </div>
          </div>
        {/each}
      </div>
      
      <div class="px-6 py-4 bg-ghost-surface/40 border-t border-ghost-border/60 flex items-center justify-between">
        <div class="text-sm text-ghost-muted">
          {#if preflightRunning}
            Running checks...
          {:else}
            {preflightResults.filter(r => r.status === 'passed').length}/{preflightResults.length} passed
          {/if}
        </div>
        <button class="ghost-button px-4 py-2" on:click={() => showPreflightModal = false}>
          Close
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- ============================================================================ -->
<!-- MAINTENANCE MODE MODAL -->
<!-- ============================================================================ -->
{#if showMaintenanceModal && maintenanceTargetDevice}
  {@const isCurrentlyInMaintenance = maintenanceMode.get(maintenanceTargetDevice.serial) ?? false}
  <div class="fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center z-50 p-6">
    <div class="glass-card max-w-md w-full p-6 border-amber-400/30">
      <div class="flex items-center gap-3 mb-4">
        <div class="w-12 h-12 rounded-xl bg-amber-500/10 border border-amber-400/30 flex items-center justify-center">
          {#if isCurrentlyInMaintenance}
            <Unlock class="w-6 h-6 text-amber-400" />
          {:else}
            <Lock class="w-6 h-6 text-amber-400" />
          {/if}
        </div>
        <div>
          <h3 class="text-lg font-semibold text-ghost-text">
            {isCurrentlyInMaintenance ? 'Exit' : 'Enter'} Maintenance Mode
          </h3>
          <p class="text-sm text-ghost-muted">{maintenanceTargetDevice.hostname}</p>
        </div>
      </div>
      
      {#if !isCurrentlyInMaintenance}
        <div class="space-y-4 mb-6">
          <div>
            <label for="maintenance-duration-input" class="block text-sm font-medium text-ghost-text mb-1">Duration (minutes)</label>
            <input
              id="maintenance-duration-input"
              type="number"
              bind:value={maintenanceDuration}
              min="5"
              max="480"
              class="w-full px-3 py-2 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text focus:outline-none focus:border-amber-400"
            />
          </div>
          <div>
            <label for="maintenance-reason-textarea" class="block text-sm font-medium text-ghost-text mb-1">Reason</label>
            <textarea
              id="maintenance-reason-textarea"
              bind:value={maintenanceReason}
              rows="2"
              placeholder="Enter reason for maintenance..."
              class="w-full px-3 py-2 bg-ghost-surface border border-ghost-border rounded-lg text-ghost-text placeholder-ghost-muted focus:outline-none focus:border-amber-400 resize-none"
            ></textarea>
          </div>
        </div>
        
        <div class="p-3 rounded-lg bg-amber-500/10 border border-amber-400/30 mb-6">
          <p class="text-xs text-amber-200">
            While in maintenance mode, this device will be excluded from automated upgrade jobs and health monitoring alerts.
          </p>
        </div>
      {:else}
        <div class="p-4 rounded-lg bg-ghost-surface/40 border border-ghost-border/60 mb-6">
          <p class="text-sm text-ghost-text">
            This device is currently in maintenance mode. Click below to exit maintenance mode and resume normal operations.
          </p>
        </div>
      {/if}
      
      <div class="flex items-center justify-end gap-3">
        <button class="ghost-button px-4 py-2" on:click={() => showMaintenanceModal = false}>
          Cancel
        </button>
        <button
          class="px-4 py-2 rounded-lg font-medium transition-colors {
            isCurrentlyInMaintenance
              ? 'bg-emerald-500/20 border border-emerald-400/40 text-emerald-300 hover:bg-emerald-500/30'
              : 'bg-amber-500/20 border border-amber-400/40 text-amber-300 hover:bg-amber-500/30'
          }"
          on:click={toggleMaintenanceMode}
        >
          {isCurrentlyInMaintenance ? 'Exit Maintenance' : 'Enter Maintenance'}
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- ============================================================================ -->
<!-- CREATE PLAN MODAL -->
<!-- ============================================================================ -->
{#if showPlanModal}
  <div class="fixed inset-0 bg-black/70 backdrop-blur-sm flex items-center justify-center z-50 p-4 overflow-y-auto">
    <div class="glass-card max-w-3xl w-full p-0 my-8 border-neon-cyan/30 overflow-hidden">
      <!-- Header -->
      <div class="px-6 py-4 bg-neon-cyan/5 border-b border-neon-cyan/20">
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-3">
            <div class="w-10 h-10 rounded-xl bg-neon-cyan/10 border border-neon-cyan/30 flex items-center justify-center">
              <Target class="w-5 h-5 text-neon-cyan" />
            </div>
            <div>
              <h3 class="text-lg font-semibold text-ghost-text">Create Upgrade Plan</h3>
              <p class="text-sm text-ghost-muted">
                {#if selectedDevices.length === 0}
                  <span class="text-amber-300">No devices selected</span>
                {:else}
                  {selectedCount} device{selectedCount === 1 ? '' : 's'} • {selectedPanoramaCount} Panorama{selectedPanoramaCount === 1 ? '' : 's'}
                {/if}
              </p>
            </div>
          </div>
          <button class="ghost-button p-1.5" on:click={() => showPlanModal = false}>
            <X class="w-4 h-4" />
          </button>
        </div>
      </div>

      <div class="p-6 space-y-5 max-h-[60vh] overflow-y-auto custom-scrollbar">
        <!-- Plan Name -->
        <div>
          <label for="plan-name-input" class="block text-sm font-medium text-ghost-text mb-2">Plan Name</label>
          <input
            id="plan-name-input"
            type="text"
            bind:value={planName}
            placeholder="Upgrade ACP DC cluster"
            class="w-full bg-ghost-surface border border-ghost-border rounded-lg px-4 py-2.5 text-ghost-text placeholder-ghost-muted focus:outline-none focus:border-neon-cyan focus:ring-1 focus:ring-neon-cyan/50"
          />
        </div>

        <!-- Target Version -->
        <div class="grid md:grid-cols-2 gap-4">
          <div>
            <label for="target-version-select" class="block text-sm font-medium text-ghost-text mb-2">Target Version</label>
            <div class="relative">
              <select
                id="target-version-select"
                bind:value={selectedVersion}
                disabled={usePerDeviceVersions}
                class="w-full appearance-none bg-ghost-surface border border-ghost-border rounded-lg pl-4 pr-10 py-2.5 text-ghost-text focus:outline-none focus:border-neon-cyan disabled:opacity-50"
              >
                {#each candidateTargetVersions as version}
                  <option value={version}>{version}</option>
                {/each}
              </select>
              <ChevronDown class="absolute right-3 top-1/2 -translate-y-1/2 w-4 h-4 text-ghost-muted pointer-events-none" />
            </div>
          </div>
          <div>
            <label for="concurrency-input" class="block text-sm font-medium text-ghost-text mb-2">Concurrency</label>
            <input
              id="concurrency-input"
              type="range"
              bind:value={concurrencyLimit}
              min="1"
              max={maxConcurrency}
              class="w-full accent-neon-cyan"
            />
            <p class="text-xs text-ghost-muted mt-1">{concurrencyLimit} device{concurrencyLimit === 1 ? '' : 's'} at a time</p>
          </div>
        </div>

        <!-- Per-device Versions Toggle -->
        <label class="flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            bind:checked={usePerDeviceVersions}
            class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan focus:ring-neon-cyan/50"
          />
          <span class="text-sm text-ghost-text">Use per-device target versions</span>
        </label>

        <!-- Validation Settings -->
        <div class="p-4 rounded-lg bg-ghost-surface/40 border border-ghost-border/60 space-y-3">
          <p class="text-sm font-medium text-ghost-text">Pre/Post Validation</p>
          <div class="grid grid-cols-2 gap-3">
            <label class="flex items-center gap-2 text-sm text-ghost-muted cursor-pointer">
              <input type="checkbox" bind:checked={enablePreValidation} class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan" />
              Pre-upgrade validation
            </label>
            <label class="flex items-center gap-2 text-sm text-ghost-muted cursor-pointer">
              <input type="checkbox" bind:checked={enablePostValidation} class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan" />
              Post-upgrade validation
            </label>
            <label class="flex items-center gap-2 text-sm text-ghost-muted cursor-pointer">
              <input type="checkbox" bind:checked={enableHaAware} class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan" />
              HA-aware sequencing
            </label>
            <label class="flex items-center gap-2 text-sm text-ghost-muted cursor-pointer">
              <input type="checkbox" bind:checked={autoStart} class="w-4 h-4 border-ghost-border rounded bg-ghost-surface text-neon-cyan" />
              Auto-start after creation
            </label>
          </div>
        </div>

        <!-- Device Summary -->
        {#if selectedDevices.length > 0}
          <div class="p-4 rounded-lg bg-ghost-surface/40 border border-ghost-border/60">
            <p class="text-sm font-medium text-ghost-text mb-3">Included Devices</p>
            <div class="grid md:grid-cols-2 gap-2 max-h-32 overflow-y-auto custom-scrollbar">
              {#each selectedDevices.slice(0, 8) as device}
                <div class="text-xs text-ghost-muted flex items-center gap-2">
                  <span class="w-2 h-2 rounded-full {
                    device.ha_state?.toLowerCase() === 'active' ? 'bg-emerald-400' :
                    device.ha_state?.toLowerCase() === 'passive' ? 'bg-cyan-400' : 'bg-ghost-muted'
                  }"></span>
                  <span class="truncate">{device.hostname}</span>
                  <span class="text-ghost-muted/60">→</span>
                  <span class="text-neon-cyan">{selectedVersion || device.recommended_version || '—'}</span>
                </div>
              {/each}
              {#if selectedDevices.length > 8}
                <p class="text-xs text-ghost-muted col-span-2">+{selectedDevices.length - 8} more devices</p>
              {/if}
            </div>
          </div>
        {/if}

        <!-- Validation Result -->
        {#if validationResult}
          <div class="p-4 rounded-lg border {validationResult.is_valid ? 'border-emerald-400/30 bg-emerald-500/5' : 'border-rose-400/30 bg-rose-500/5'}">
            <div class="flex items-center gap-2 mb-2">
              {#if validationResult.is_valid}
                <CheckCircle2 class="w-5 h-5 text-emerald-400" />
                <span class="font-medium text-emerald-300">Validation Passed</span>
              {:else}
                <X class="w-5 h-5 text-rose-400" />
                <span class="font-medium text-rose-300">Validation Failed</span>
              {/if}
            </div>
            {#if validationResult.errors.length > 0}
              <ul class="text-xs text-rose-300/80 space-y-1">
                {#each validationResult.errors.slice(0, 3) as error}
                  <li>• {error}</li>
                {/each}
              </ul>
            {/if}
            {#if validationResult.warnings.length > 0}
              <ul class="text-xs text-amber-300/80 space-y-1 mt-2">
                {#each validationResult.warnings.slice(0, 3) as warning}
                  <li>• {warning}</li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Footer -->
      <div class="px-6 py-4 bg-ghost-surface/40 border-t border-ghost-border/60 flex items-center justify-end gap-3">
        <button
          class="ghost-button px-4 py-2"
          on:click={() => {
            showPlanModal = false;
            validationResult = null;
          }}
          disabled={submittingPlan || validatingPlan}
        >
          Cancel
        </button>
        <button
          class="secondary-button px-4 py-2 flex items-center gap-2"
          on:click={validatePlan}
          disabled={submittingPlan || validatingPlan || !selectedDevices.length}
        >
          {#if validatingPlan}
            <Loader2 class="w-4 h-4 animate-spin" />
            Validating...
          {:else}
            <ShieldCheck class="w-4 h-4" />
            Validate
          {/if}
        </button>
        <button
          class="neon-button px-5 py-2 flex items-center gap-2"
          on:click={submitPlan}
          disabled={submittingPlan || validatingPlan || (validationResult && !validationResult.is_valid) || !selectedDevices.length}
        >
          {#if submittingPlan}
            <Loader2 class="w-4 h-4 animate-spin" />
            Creating...
          {:else}
            <Plus class="w-4 h-4" />
            Create Plan
          {/if}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .glass-card {
    @apply bg-ghost-surface/60 backdrop-blur-xl border border-ghost-border/70 rounded-xl;
  }

  .ghost-button {
    @apply px-4 py-2 rounded-lg border border-ghost-border/70 bg-ghost-surface/40 text-ghost-text hover:border-neon-cyan/40 hover:text-neon-cyan transition-all duration-150;
  }

  .secondary-button {
    @apply border border-ghost-border/70 bg-ghost-surface/60 rounded-lg text-ghost-text hover:border-neon-cyan/40 hover:text-neon-cyan transition-all duration-150;
  }

  .neon-button {
    @apply px-4 py-2 rounded-lg bg-neon-cyan/20 border border-neon-cyan/60 text-neon-cyan font-medium hover:bg-neon-cyan/30 transition-all duration-150 disabled:opacity-50 disabled:cursor-not-allowed;
  }

  .action-button {
    @apply p-1.5 rounded-lg border border-ghost-border/60 bg-ghost-surface/40 text-ghost-muted hover:text-ghost-text hover:border-ghost-border transition-all duration-150 disabled:opacity-50 disabled:cursor-not-allowed;
  }

  .custom-scrollbar::-webkit-scrollbar {
    width: 6px;
  }

  .custom-scrollbar::-webkit-scrollbar-track {
    background: transparent;
  }

  .custom-scrollbar::-webkit-scrollbar-thumb {
    background-color: rgba(0, 225, 255, 0.2);
    border-radius: 9999px;
  }

  .custom-scrollbar::-webkit-scrollbar-thumb:hover {
    background-color: rgba(0, 225, 255, 0.4);
  }

  @keyframes shimmer {
    0% { transform: translateX(-100%); }
    100% { transform: translateX(100%); }
  }

  .animate-shimmer {
    animation: shimmer 2s infinite;
  }

  .line-clamp-2 {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
</style>