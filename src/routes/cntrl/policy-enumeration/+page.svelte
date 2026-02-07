<script lang="ts">
  /**
   * Policy Enumeration - Luxe Enterprise Edition
   * 
   * A stunning, heavily animated policy path analysis interface featuring
   * advanced glassmorphism, particle effects, staggered animations,
   * and a premium cyan/violet aesthetic.
   * 
   * @version 3.0.0
   */

  import { onMount, onDestroy, tick } from 'svelte';
  import { fade, fly, slide, scale, blur } from 'svelte/transition';
  import { quintOut, elasticOut, backOut, cubicOut, expoOut } from 'svelte/easing';
  import { tweened, spring } from 'svelte/motion';
  import { get } from 'svelte/store';
  import { 
    Search, Play, Copy, Clock, Network, Shield, ArrowRight, ArrowLeft,
    CheckCircle, XCircle, AlertTriangle, RotateCcw, Download, Info,
    Star, Trash2, Tag, Filter, Grid, List, BarChart3, Layers,
    ChevronDown, ChevronUp, ChevronRight, Settings, Zap, Database,
    FileText, Globe, Server, Activity, TrendingUp, AlertCircle,
    Bookmark, History, Sparkles, RefreshCw, Eye, EyeOff, Plus,
    Minus, X, Check, ExternalLink, Clipboard, Share2, MoreVertical,
    Terminal, Route, Lock, Unlock, HelpCircle, Cpu, Workflow,
    Fingerprint, Radio, Radar, CircuitBoard, Binary, Waves
  } from 'lucide-svelte';
  import { 
    natEnumerationService, 
    natEnumerationResult, 
    isEnumerating, 
    enumerationHistory,
    enumerationStatus,
    filteredHistory,
    favoriteEntries,
    statisticsSummary,
    activeFilters,
    selectedEntries,
    comparisonMode,
    viewMode,
    analytics,
    templates
  } from '$lib/stores/nat_enumeration';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import type { 
    PacketHint, 
    Proto, 
    NatEnumerationResult,
    EnumerationHistoryEntry,
    EnumerationFilter,
    ComparisonResult
  } from '$lib/types/nat_enumeration';
  import { apiCall, apiClient } from '$lib/api/client';
  import { getConnectionErrorMessage } from '$lib/utils/error-messages';
  import { searchAppIds, type AppId, CATEGORY_INFO, SUBCATEGORY_INFO } from '$lib/data/app-ids';
  import { searchServices, formatService, formatServiceDisplay, RISK_LEVELS, CATEGORY_METADATA, type Service, type RiskLevel } from '$lib/data/services';
  import { getApplications, getZones } from '$lib/api/overlap-analysis-api';

  // ============================================================================
  // ANIMATION STORES & STATE
  // ============================================================================

  // Animated values
  const headerProgress = tweened(0, { duration: 1200, easing: expoOut });
  const formProgress = tweened(0, { duration: 800, easing: cubicOut });
  const resultProgress = tweened(0, { duration: 600, easing: quintOut });
  const pulseIntensity = spring(0, { stiffness: 0.05, damping: 0.3 });
  const scanLineY = tweened(0, { duration: 3000, easing: cubicOut });

  // Particle system state
  let particles: Array<{
    id: number;
    x: number;
    y: number;
    vx: number;
    vy: number;
    size: number;
    opacity: number;
    hue: number;
    life: number;
  }> = [];
  let particleCanvas: HTMLCanvasElement;
  let particleCtx: CanvasRenderingContext2D | null = null;
  let animationFrame: number;
  let particleId = 0;

  // Orbital rings animation
  let orbitalAngle = 0;
  let orbitalFrame: number;

  // Typing animation for results
  let typingText = '';
  let typingIndex = 0;
  let typingInterval: ReturnType<typeof setInterval> | null = null;

  // View mode options
  const viewModeOptions = [
    { mode: 'list' as const, icon: List, label: 'List' },
    { mode: 'grid' as const, icon: Grid, label: 'Grid' }
  ];

  // Export format options
  const exportFormatOptions = [
    { format: 'json' as const, icon: FileText, label: 'Export as JSON', color: 'text-blue-400', bg: 'hover:bg-blue-500/10' },
    { format: 'csv' as const, icon: Database, label: 'Export as CSV', color: 'text-emerald-400', bg: 'hover:bg-emerald-500/10' },
    { format: 'markdown' as const, icon: FileText, label: 'Export as Markdown', color: 'text-violet-400', bg: 'hover:bg-violet-500/10' }
  ];

  // Staggered reveal tracking
  let revealedSections = new Set<string>();
  let sectionObserver: IntersectionObserver;

  // Mouse tracking for parallax
  let mouseX = 0;
  let mouseY = 0;
  let parallaxX = spring(0, { stiffness: 0.02, damping: 0.15 });
  let parallaxY = spring(0, { stiffness: 0.02, damping: 0.15 });

  // Ripple effects
  let ripples: Array<{ id: number; x: number; y: number; scale: number }> = [];
  let rippleId = 0;

  // Form state
  let packetHint: Partial<PacketHint> = {
    scope: 'pre',
    from_zone: '',
    to_zone: '',
    proto: 'Tcp',
    src_ip: '',
    dst_ip: '',
    dport: 443,
    vr_hint: 'default'
  };

  // UI state
  let validationErrors: string[] = [];
  let validationWarnings: string[] = [];
  let validationSuggestions: string[] = [];
  let showHistory = false;
  let showAnalytics = false;
  let showTemplates = false;
  let showFilters = false;
  let showAdvancedOptions = false;
  let showComparison = false;
  let showExportMenu = false;
  let showHelp = false;
  let activeTab: 'form' | 'history' | 'analytics' | 'templates' = 'form';
  let resultExpanded = {
    nat: true,
    routing: true,
    security: true,
    notes: true,
    flow: true
  };

  // Enhanced animation states
  let isPageLoaded = false;
  let showEnumerateGlow = false;
  let isHoveringForm = false;
  let activeInputField: string | null = null;
  let successPulse = false;
  let errorShake = false;

  // Data state
  let natRules: any[] = [];
  let loadingRules = false;
  let selectedDeviceGroup: string | null = null;
  let deviceGroups: string[] = [];
  let applicationsData: string[] = [];
  let loadingApplications = false;
  // Dynamic zones - loaded from Panorama API
  let zones: string[] = [];
  let loadingZones = false;
  let zonesError: string | null = null;

  // Static fallback zones (used if API fails)
  const fallbackZones: string[] = [
    'BE-BACKUP', 'BE-BUSINESS', 'BE-CLINICAL', 'BE-EPIC', 'BE-STORAGE', 'BE-TEST', 'BE-TEIR0',
    'ENTERPRISE-ZONE', 'EP-GENOMICS', 'EP-IM', 'EP-VENDOR',
    'FE-BUSINESS', 'FE-CITRIX', 'FE-CLINICAL', 'FE-EPIC', 'FE-INFOBLOX', 'FE-ISE', 'FE-LDAPS', 'FE-LOAD-BALANCER', 'FE-TEST',
    'GN-BE-TEST', 'GN-FE-TEST', 'GN-FE-WEB1', 'GN-HPC', 'GN-MD-APP1', 'GN-MD-TEST',
    'GM-MGMT-SVR-STORAGE', 'GM-MGMT-TEST',
    'IOT-BUSINESS', 'IOT-CLINICAL', 'IOT-SECURITY', 'IOT-TEST',
    'IT-HYPERVISOR', 'IT-MGMT-IT-TOOLS', 'IT-MGMT-SVR-STORAGE', 'IT-MGMT-TEST',
    'MD-BUSINESS', 'MD-CITRIX', 'MD-CITRIX-VDI', 'MD-CLINICAL', 'MD-EPIC', 'MD-TEST',
    'multicast'
  ].sort();
  let comparisonResult: ComparisonResult | null = null;
  
  // Application search state
  let appSearchQuery = '';
  let appSearchResults: string[] = [];
  let showAppDropdown = false;
  let selectedApp: string | null = null;
  
  // Service search state
  let serviceSearchQuery = '';
  let serviceSearchResults: Service[] = [];
  let showServiceDropdown = false;
  let selectedService: Service | null = null;

  // Animation state
  let isResultAnimating = false;

  // Keyboard shortcuts
  let keyboardShortcutsEnabled = true;

  // Protocol options with enhanced styling
  const protocols: Array<{ value: Proto; label: string; icon: typeof Network; gradient: string; description: string }> = [
    { value: 'Tcp', label: 'TCP', icon: Workflow, gradient: 'from-cyan-500 to-blue-500', description: 'Connection-oriented, reliable' },
    { value: 'Udp', label: 'UDP', icon: Radio, gradient: 'from-violet-500 to-purple-500', description: 'Connectionless, fast' },
    { value: 'Icmp', label: 'ICMP', icon: Radar, gradient: 'from-amber-500 to-orange-500', description: 'Diagnostics & control' }
  ];

  const scopes = [
    { value: 'pre', label: 'Pre-NAT', icon: ArrowRight, description: 'Before translation' },
    { value: 'post', label: 'Post-NAT', icon: ArrowLeft, description: 'After translation' }
  ];

  // ============================================================================
  // LIFECYCLE
  // ============================================================================

  import type { RouteParams } from './$types';
  
  export const params: RouteParams = {} as RouteParams;
  export let data: {
    prefilledHint?: Partial<PacketHint> | null;
    autoRun?: boolean;
    viewMode?: string;
  } = {};

  onMount(async () => {
    // Initialize particle system
    if (particleCanvas) {
      particleCtx = particleCanvas.getContext('2d');
      resizeCanvas();
      startParticleAnimation();
    }

    // Start orbital animation
    startOrbitalAnimation();

    // Initialize intersection observer for staggered reveals
    sectionObserver = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            revealedSections.add(entry.target.id);
            revealedSections = revealedSections;
          }
        });
      },
      { threshold: 0.1, rootMargin: '50px' }
    );

    // Trigger entrance animations
    await tick();
    isPageLoaded = true;
    headerProgress.set(1);
    setTimeout(() => formProgress.set(1), 300);

    // Start scan line animation loop
    animateScanLine();

    await connectionService.ensurePrimaryPanorama();

    if (data.prefilledHint) {
      packetHint = { ...packetHint, ...data.prefilledHint };
    }
    
    if (data.autoRun && data.prefilledHint) {
      setTimeout(() => validateAndEnumerate(), 500);
    }
    
    if (data.viewMode) {
      viewMode.set(data.viewMode as 'grid' | 'list' | 'timeline');
    }
    
    await loadDeviceGroups();
    
    if (typeof window !== 'undefined') {
      window.addEventListener('keydown', handleKeydown);
      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('resize', resizeCanvas);
    }
  });

  onDestroy(() => {
    if (typeof window !== 'undefined') {
      window.removeEventListener('keydown', handleKeydown);
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('resize', resizeCanvas);
    }
    if (animationFrame) cancelAnimationFrame(animationFrame);
    if (orbitalFrame) cancelAnimationFrame(orbitalFrame);
    if (typingInterval) clearInterval(typingInterval);
    sectionObserver?.disconnect();
  });

  // ============================================================================
  // PARTICLE SYSTEM
  // ============================================================================

  function resizeCanvas() {
    if (particleCanvas) {
      particleCanvas.width = window.innerWidth;
      particleCanvas.height = window.innerHeight;
    }
  }

  function spawnParticle(x?: number, y?: number, burst = false) {
    const count = burst ? 8 : 1;
    for (let i = 0; i < count; i++) {
      const angle = burst ? (Math.PI * 2 * i) / count : Math.random() * Math.PI * 2;
      const speed = burst ? 2 + Math.random() * 3 : 0.5 + Math.random();
      particles.push({
        id: particleId++,
        x: x ?? Math.random() * (particleCanvas?.width || window.innerWidth),
        y: y ?? Math.random() * (particleCanvas?.height || window.innerHeight),
        vx: Math.cos(angle) * speed,
        vy: Math.sin(angle) * speed,
        size: burst ? 2 + Math.random() * 3 : 1 + Math.random() * 2,
        opacity: burst ? 1 : 0.3 + Math.random() * 0.4,
        hue: 180 + Math.random() * 80, // Cyan to violet range
        life: burst ? 60 : 200 + Math.random() * 200
      });
    }
  }

  function startParticleAnimation() {
    // Spawn initial particles
    for (let i = 0; i < 50; i++) {
      spawnParticle();
    }

    function animate() {
      if (!particleCtx || !particleCanvas) {
        animationFrame = requestAnimationFrame(animate);
        return;
      }

      particleCtx.clearRect(0, 0, particleCanvas.width, particleCanvas.height);

      // Occasionally spawn new particles
      if (Math.random() < 0.1 && particles.length < 100) {
        spawnParticle();
      }

      // Update and draw particles
      particles = particles.filter((p) => {
        p.x += p.vx;
        p.y += p.vy;
        p.life--;
        p.opacity *= 0.995;

        // Wrap around edges
        if (p.x < 0) p.x = particleCanvas!.width;
        if (p.x > particleCanvas!.width) p.x = 0;
        if (p.y < 0) p.y = particleCanvas!.height;
        if (p.y > particleCanvas!.height) p.y = 0;

        // Draw particle with glow
        particleCtx!.beginPath();
        particleCtx!.arc(p.x, p.y, p.size, 0, Math.PI * 2);
        particleCtx!.fillStyle = `hsla(${p.hue}, 100%, 70%, ${p.opacity})`;
        particleCtx!.shadowColor = `hsla(${p.hue}, 100%, 70%, ${p.opacity})`;
        particleCtx!.shadowBlur = 10;
        particleCtx!.fill();

        return p.life > 0 && p.opacity > 0.01;
      });

      // Draw connections between nearby particles
      particleCtx.shadowBlur = 0;
      for (let i = 0; i < particles.length; i++) {
        for (let j = i + 1; j < particles.length; j++) {
          const dx = particles[i].x - particles[j].x;
          const dy = particles[i].y - particles[j].y;
          const dist = Math.sqrt(dx * dx + dy * dy);
          if (dist < 120) {
            const opacity = (1 - dist / 120) * 0.15 * Math.min(particles[i].opacity, particles[j].opacity);
            particleCtx.beginPath();
            particleCtx.moveTo(particles[i].x, particles[i].y);
            particleCtx.lineTo(particles[j].x, particles[j].y);
            particleCtx.strokeStyle = `hsla(200, 100%, 70%, ${opacity})`;
            particleCtx.lineWidth = 0.5;
            particleCtx.stroke();
          }
        }
      }

      animationFrame = requestAnimationFrame(animate);
    }

    animate();
  }

  // ============================================================================
  // ORBITAL ANIMATION
  // ============================================================================

  function startOrbitalAnimation() {
    function animate() {
      orbitalAngle += 0.005;
      orbitalFrame = requestAnimationFrame(animate);
    }
    animate();
  }

  // ============================================================================
  // SCAN LINE ANIMATION
  // ============================================================================

  async function animateScanLine() {
    while (true) {
      await scanLineY.set(100);
      scanLineY.set(0, { duration: 0 });
      await new Promise(r => setTimeout(r, 100));
    }
  }

  // ============================================================================
  // MOUSE & INTERACTION HANDLERS
  // ============================================================================

  function handleMouseMove(e: MouseEvent) {
    mouseX = e.clientX;
    mouseY = e.clientY;
    parallaxX.set((e.clientX - window.innerWidth / 2) / 50);
    parallaxY.set((e.clientY - window.innerHeight / 2) / 50);
  }

  function createRipple(e: MouseEvent) {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    ripples = [...ripples, {
      id: rippleId++,
      x: e.clientX - rect.left,
      y: e.clientY - rect.top,
      scale: 0
    }];
    
    setTimeout(() => {
      ripples = ripples.filter(r => r.id !== rippleId - 1);
    }, 600);
  }

  function triggerSuccessPulse() {
    successPulse = true;
    pulseIntensity.set(1);
    spawnParticle(window.innerWidth / 2, window.innerHeight / 2, true);
    setTimeout(() => {
      successPulse = false;
      pulseIntensity.set(0);
    }, 1000);
  }

  function triggerErrorShake() {
    errorShake = true;
    setTimeout(() => errorShake = false, 500);
  }

  // ============================================================================
  // DATA LOADING
  // ============================================================================

  async function loadDeviceGroups() {
    if (!$activeConnection) return;
    
    try {
      const { apiClient } = await import('$lib/api/client');
      deviceGroups = await apiClient.get<string[]>('/api/pa/device-groups');
      // Load applications and zones when device groups are loaded
      await Promise.all([loadApplications(), loadZones()]);
    } catch (err) {
      console.error('Failed to load device groups:', err);
    }
  }

  // Load applications using the same method as Overlap Analysis
  async function loadApplications() {
    if (!$activeConnection) return;
    
    try {
      loadingApplications = true;
      const dg = selectedDeviceGroup === 'Shared' || !selectedDeviceGroup ? 'shared' : selectedDeviceGroup;
      applicationsData = await getApplications(dg);
    } catch (err) {
      console.error('Failed to load applications:', err);
      applicationsData = [];
    } finally {
      loadingApplications = false;
    }
  }

  // Load zones from Panorama API
  async function loadZones() {
    if (!$activeConnection) return;

    try {
      loadingZones = true;
      zonesError = null;
      const dg = selectedDeviceGroup === 'Shared' || !selectedDeviceGroup ? 'shared' : selectedDeviceGroup;
      const fetchedZones = await getZones(dg);
      if (fetchedZones && fetchedZones.length > 0) {
        zones = fetchedZones;
      } else {
        // Fall back to static list if API returns empty
        zones = fallbackZones;
        zonesError = 'No zones returned from API, using fallback list';
      }
    } catch (err) {
      console.error('Failed to load zones:', err);
      zonesError = err instanceof Error ? err.message : 'Failed to load zones';
      // Use fallback zones on error
      zones = fallbackZones;
    } finally {
      loadingZones = false;
    }
  }

  // Load zones dynamically when device group changes
  $: if ($activeConnection && selectedDeviceGroup) {
    loadZones();
  }
  
  // Application search handlers - now using dynamically loaded applications
  function handleAppSearch(query: string) {
    appSearchQuery = query;
    if (query.trim().length > 0) {
      const queryLower = query.toLowerCase();
      appSearchResults = applicationsData.filter(app => 
        app.toLowerCase().includes(queryLower)
      ).slice(0, 20); // Limit to 20 results
      showAppDropdown = appSearchResults.length > 0;
    } else {
      appSearchResults = [];
      showAppDropdown = false;
    }
  }
  
  function selectApp(app: string) {
    packetHint.app = app;
    selectedApp = app;
    appSearchQuery = app;
    showAppDropdown = false;
  }
  
  // Service search handlers
  function handleServiceSearch(query: string) {
    serviceSearchQuery = query;
    if (query.trim().length > 0) {
      serviceSearchResults = searchServices(query);
      showServiceDropdown = serviceSearchResults.length > 0;
    } else {
      serviceSearchResults = [];
      showServiceDropdown = false;
    }
  }
  
  function selectService(service: Service) {
    packetHint.service = formatService(service);
    selectedService = service;
    serviceSearchQuery = formatService(service);
    showServiceDropdown = false;
  }

  async function loadNatRules() {
    if (!$activeConnection) return;
    
    loadingRules = true;
    try {
      const params = new URLSearchParams();
      if (selectedDeviceGroup && selectedDeviceGroup !== 'Shared') {
        params.append('deviceGroup', selectedDeviceGroup);
      }
      const rules = await apiClient.get<any[]>(`/api/pa/nat-rules?${params.toString()}`);
      natRules = rules;
    } catch (err) {
      console.error('Failed to load NAT rules:', err);
      natRules = [];
    } finally {
      loadingRules = false;
    }
  }

  // ============================================================================
  // REACTIVE STATEMENTS
  // ============================================================================

  $: if ($activeConnection && (!packetHint.device_id || packetHint.device_id <= 0)) {
    packetHint.device_id = 1;
  }

  // Reload applications when device group changes
  $: if (selectedDeviceGroup && $activeConnection) {
    loadApplications();
  }

  $: {
    const validation = natEnumerationService.validatePacketHint(packetHint);
    validationErrors = validation.errors;
    validationWarnings = validation.warnings;
    validationSuggestions = validation.suggestions;
  }

  $: if ($enumerationHistory.length > 0) {
    natEnumerationService.refreshAnalytics();
  }

  // ============================================================================
  // EVENT HANDLERS
  // ============================================================================

  function handleKeydown(e: KeyboardEvent) {
    if (!keyboardShortcutsEnabled) return;
    
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
      e.preventDefault();
      validateAndEnumerate();
    }
    
    if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
      e.preventDefault();
      document.getElementById('search-input')?.focus();
    }
    
    if (e.key === 'Escape') {
      showHistory = false;
      showAnalytics = false;
      showExportMenu = false;
      showHelp = false;
    }
    
    if (e.key === '1' && e.altKey) activeTab = 'form';
    if (e.key === '2' && e.altKey) activeTab = 'history';
    if (e.key === '3' && e.altKey) activeTab = 'analytics';
  }

  async function validateAndEnumerate() {
    if (!$activeConnection) {
      validationErrors = ['No active connection. Please connect to a device first.'];
      triggerErrorShake();
      return;
    }
    
    if (!packetHint.device_id || packetHint.device_id <= 0) {
      try {
        const devices = await apiClient.get<any[]>('/api/pa/managed-devices');
        if (devices && devices.length > 0) {
          const firstDevice = devices[0];
          packetHint.device_id = firstDevice?.id || 
                                 firstDevice?.device_id || 
                                 (firstDevice?.serial ? parseInt(firstDevice.serial.slice(-4), 16) % 10000 : null) ||
                                 1;
        } else {
          packetHint.device_id = 1;
        }
      } catch (err) {
        console.warn('Could not fetch devices, using default device_id:', err);
        packetHint.device_id = 1;
      }
    }

    const validation = natEnumerationService.validatePacketHint(packetHint);
    validationErrors = validation.errors;
    validationWarnings = validation.warnings;
    validationSuggestions = validation.suggestions;
    
    if (!validation.valid) {
      triggerErrorShake();
      return;
    }
    
    try {
      const cleanHint: PacketHint = {
        device_id: packetHint.device_id!,
        scope: String(packetHint.scope || 'pre').trim(),
        from_zone: String(packetHint.from_zone || '').trim(),
        to_zone: String(packetHint.to_zone || '').trim(),
        src_ip: String(packetHint.src_ip || '').trim(),
        dst_ip: String(packetHint.dst_ip || '').trim(),
        proto: packetHint.proto || 'Tcp',
        dport: packetHint.dport || undefined,
        vr_hint: packetHint.vr_hint || 'default',
        app: packetHint.app || undefined,
        service: packetHint.service || undefined
      };
      
      isResultAnimating = true;
      showEnumerateGlow = true;
      
      await natEnumerationService.enumerateNatPath(cleanHint, {
        deviceGroup: selectedDeviceGroup || undefined
      });
      
      triggerSuccessPulse();
      resultProgress.set(1);
      
      setTimeout(() => {
        isResultAnimating = false;
        showEnumerateGlow = false;
      }, 500);
    } catch (error: any) {
      console.error('Enumeration error:', error);
      const errorMsg = error?.message || error?.toString() || 'Failed to enumerate NAT path';
      validationErrors = [errorMsg];
      triggerErrorShake();
      showEnumerateGlow = false;
    }
  }

  function loadFromHistory(entry: EnumerationHistoryEntry) {
    packetHint = { ...entry.hint };
    validationErrors = [];
    activeTab = 'form';
  }

  function copyMarkdown() {
    if ($natEnumerationResult && packetHint.device_id) {
      natEnumerationService.copyMarkdownToClipboard(packetHint as PacketHint, $natEnumerationResult);
      // Show copy feedback
    }
  }

  function resetForm() {
    packetHint = {
      scope: 'pre',
      from_zone: '',
      to_zone: '',
      proto: 'Tcp',
      src_ip: '',
      dst_ip: '',
      dport: 443,
      vr_hint: 'default'
    };
    validationErrors = [];
    validationWarnings = [];
    validationSuggestions = [];
    natEnumerationResult.set(null);
    resultProgress.set(0);
  }

  function toggleEntrySelection(entryId: string) {
    selectedEntries.update(selected => {
      const newSet = new Set(selected);
      if (newSet.has(entryId)) {
        newSet.delete(entryId);
      } else {
        newSet.add(entryId);
      }
      return newSet;
    });
  }

  function compareSelected() {
    const ids = Array.from($selectedEntries);
    if (ids.length >= 2) {
      comparisonResult = natEnumerationService.compareEnumerations(ids);
      showComparison = true;
    }
  }

  function exportResults(format: 'json' | 'csv' | 'markdown') {
    natEnumerationService.exportHistory({ format });
    showExportMenu = false;
  }

  function toggleSection(section: keyof typeof resultExpanded) {
    resultExpanded[section] = !resultExpanded[section];
  }

  function formatRelativeTime(timestamp: string): string {
    const now = new Date();
    const then = new Date(timestamp);
    const diffMs = now.getTime() - then.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);
    const diffDays = Math.floor(diffMs / 86400000);
    
    if (diffMins < 1) return 'Just now';
    if (diffMins < 60) return `${diffMins}m ago`;
    if (diffHours < 24) return `${diffHours}h ago`;
    if (diffDays < 7) return `${diffDays}d ago`;
    return then.toLocaleDateString();
  }

  // Custom transition for staggered reveals
  function staggerFly(node: Element, { delay = 0, duration = 400, y = 20 }) {
    return {
      delay,
      duration,
      css: (t: number) => {
        const eased = quintOut(t);
        return `
          opacity: ${eased};
          transform: translateY(${(1 - eased) * y}px);
        `;
      }
    };
  }
</script>

<svelte:head>
  <title>Policy Enumeration - PA CNTRL</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous">
  <link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&family=Plus+Jakarta+Sans:wght@400;500;600;700&display=swap" rel="stylesheet">
</svelte:head>

<!-- Particle Canvas Background -->
<canvas 
  bind:this={particleCanvas}
  class="fixed inset-0 pointer-events-none z-0"
  style="opacity: 0.6;"
></canvas>

<!-- Main Container -->
<div class="min-h-screen relative overflow-hidden">
  <!-- Animated Gradient Background -->
  <div 
    class="fixed inset-0 z-0 transition-all duration-1000"
    style="
      background: 
        radial-gradient(ellipse at {50 + $parallaxX * 0.5}% {30 + $parallaxY * 0.5}%, rgba(6, 182, 212, 0.15) 0%, transparent 50%),
        radial-gradient(ellipse at {70 - $parallaxX * 0.3}% {70 - $parallaxY * 0.3}%, rgba(139, 92, 246, 0.12) 0%, transparent 50%),
        radial-gradient(ellipse at 20% 80%, rgba(6, 182, 212, 0.08) 0%, transparent 40%),
        linear-gradient(180deg, rgb(3, 7, 18) 0%, rgb(7, 15, 30) 50%, rgb(3, 7, 18) 100%);
    "
  ></div>

  <!-- Animated Grid Pattern -->
  <div 
    class="fixed inset-0 z-0 opacity-[0.03]"
    style="
      background-image: 
        linear-gradient(rgba(6, 182, 212, 0.5) 1px, transparent 1px),
        linear-gradient(90deg, rgba(6, 182, 212, 0.5) 1px, transparent 1px);
      background-size: 60px 60px;
      transform: translate({$parallaxX * 0.2}px, {$parallaxY * 0.2}px);
    "
  ></div>

  <!-- Scan Line Effect -->
  <div 
    class="fixed left-0 right-0 h-[2px] bg-gradient-to-r from-transparent via-cyan-400/30 to-transparent z-10 pointer-events-none"
    style="top: {$scanLineY}%; filter: blur(1px);"
  ></div>

  <!-- Orbital Rings (Decorative) -->
  <div class="fixed top-1/4 -right-48 w-96 h-96 pointer-events-none z-0 opacity-20">
    <div 
      class="absolute inset-0 border border-cyan-500/30 rounded-full"
      style="transform: rotateX(70deg) rotateZ({orbitalAngle * 30}deg);"
    ></div>
    <div 
      class="absolute inset-8 border border-violet-500/20 rounded-full"
      style="transform: rotateX(70deg) rotateZ({-orbitalAngle * 20}deg);"
    ></div>
    <div 
      class="absolute inset-16 border border-cyan-500/10 rounded-full"
      style="transform: rotateX(70deg) rotateZ({orbitalAngle * 40}deg);"
    ></div>
  </div>

  <!-- Success Pulse Overlay -->
  {#if successPulse}
    <div 
      class="fixed inset-0 z-50 pointer-events-none"
      transition:fade={{ duration: 500 }}
    >
      <div 
        class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[200vmax] h-[200vmax] rounded-full"
        style="
          background: radial-gradient(circle, rgba(6, 182, 212, 0.2) 0%, transparent 50%);
          animation: pulse-expand 1s ease-out forwards;
        "
      ></div>
    </div>
  {/if}

  <div class="relative z-10 p-4 md:p-6 lg:p-8 space-y-6 max-w-[1900px] mx-auto">
    
    <!-- Header Section with Staggered Reveal -->
    {#if isPageLoaded}
      <header 
        class="relative"
        style="opacity: {$headerProgress}; transform: translateY({(1 - $headerProgress) * -30}px);"
      >
        <div class="flex flex-col xl:flex-row xl:items-center xl:justify-between gap-6">
          <!-- Logo & Title -->
          <div class="flex items-start gap-5">
            <!-- Animated Icon Container -->
            <div class="relative group">
              <!-- Glow effect -->
              <div class="absolute -inset-2 bg-gradient-to-r from-cyan-500 to-violet-500 rounded-2xl blur-lg opacity-40 group-hover:opacity-60 transition-opacity duration-500"></div>
              
              <!-- Main icon box -->
              <div class="relative p-4 bg-gradient-to-br from-slate-900/90 to-slate-800/90 rounded-2xl border border-white/10 backdrop-blur-xl overflow-hidden">
                <!-- Inner glow -->
                <div class="absolute inset-0 bg-gradient-to-br from-cyan-500/10 to-violet-500/10"></div>
                
                <!-- Circuit pattern -->
                <div class="absolute inset-0 opacity-20">
                  <CircuitBoard class="w-full h-full text-cyan-400" />
                </div>
                
                <!-- Main icon -->
                <Route class="relative w-10 h-10 text-cyan-400 drop-shadow-[0_0_10px_rgba(6,182,212,0.5)]" />
                
                <!-- Animated corner accents -->
                <div class="absolute top-0 left-0 w-3 h-3 border-l-2 border-t-2 border-cyan-400/50 rounded-tl"></div>
                <div class="absolute bottom-0 right-0 w-3 h-3 border-r-2 border-b-2 border-violet-400/50 rounded-br"></div>
              </div>
              
              <!-- Orbiting dot -->
              <div 
                class="absolute w-2 h-2 bg-cyan-400 rounded-full shadow-[0_0_10px_rgba(6,182,212,0.8)]"
                style="
                  top: 50%;
                  left: 50%;
                  transform: rotate({orbitalAngle * 60}deg) translateX(35px) translateY(-50%);
                "
              ></div>
            </div>
            
            <div class="space-y-2">
              <h1 class="text-4xl md:text-5xl font-bold tracking-tight">
                <span class="bg-gradient-to-r from-white via-cyan-200 to-white bg-clip-text text-transparent drop-shadow-[0_0_30px_rgba(6,182,212,0.3)]">
                  Policy
                </span>
                <span class="bg-gradient-to-r from-cyan-400 via-violet-400 to-cyan-400 bg-clip-text text-transparent bg-[length:200%_auto] animate-gradient-x">
                  {' '}Enumeration
                </span>
              </h1>
              <p class="text-slate-400 text-base md:text-lg font-medium tracking-wide">
                <span class="text-cyan-400/80">⟨</span>
                Deterministic policy path analysis & security rule matching
                <span class="text-violet-400/80">⟩</span>
              </p>
            </div>
          </div>
          
          <!-- Header Actions -->
          <div 
            class="flex flex-wrap items-center gap-3"
            style="opacity: {$headerProgress}; transform: translateX({(1 - $headerProgress) * 30}px);"
          >
            <!-- View Mode Toggle -->
            <div class="flex items-center glass-panel rounded-xl p-1 gap-1">
              {#each viewModeOptions as item, i}
                <button 
                  on:click={() => viewMode.set(item.mode)}
                  class="relative p-2.5 rounded-lg transition-all duration-300 group"
                  class:text-cyan-400={$viewMode === item.mode}
                  class:text-slate-500={$viewMode !== item.mode}
                  title="{item.label} View"
                >
                  {#if $viewMode === item.mode}
                    <div 
                      class="absolute inset-0 bg-gradient-to-r from-cyan-500/20 to-violet-500/20 rounded-lg"
                      transition:scale={{ duration: 200, easing: backOut }}
                    ></div>
                  {/if}
                  <svelte:component this={item.icon} class="relative w-4 h-4 transition-transform group-hover:scale-110" />
                </button>
              {/each}
            </div>

            <!-- Export Menu -->
            <div class="relative">
              <button 
                on:click={() => showExportMenu = !showExportMenu}
                class="btn-glass px-4 py-2.5 flex items-center gap-2 group"
              >
                <Download class="w-4 h-4 transition-transform group-hover:-translate-y-0.5" />
                <span class="hidden sm:inline font-medium">Export</span>
                <ChevronDown class="w-3 h-3 transition-transform {showExportMenu ? 'rotate-180' : ''}" />
              </button>
              
              {#if showExportMenu}
                <div 
                  class="absolute right-0 mt-3 w-56 glass-panel rounded-2xl shadow-2xl shadow-black/50 overflow-hidden z-50"
                  transition:fly={{ y: -10, duration: 250, easing: backOut }}
                >
                  <div class="p-2">
                    {#each exportFormatOptions as item, i}
                      <button 
                        on:click={() => exportResults(item.format)}
                        class="w-full px-4 py-3 text-left text-sm rounded-xl flex items-center gap-3 transition-all {item.bg}"
                        style="animation-delay: {i * 50}ms"
                      >
                        <svelte:component this={item.icon} class="w-4 h-4 {item.color}" />
                        <span class="text-slate-300">{item.label}</span>
                      </button>
                    {/each}
                  </div>
                </div>
              {/if}
            </div>

            <!-- Tab Buttons -->
            <button 
              on:click={() => activeTab = activeTab === 'history' ? 'form' : 'history'}
              class="btn-glass px-4 py-2.5 flex items-center gap-2 group relative overflow-hidden"
              class:btn-active={activeTab === 'history'}
            >
              <History class="w-4 h-4 transition-transform group-hover:rotate-[-20deg]" />
              <span class="hidden sm:inline font-medium">History</span>
              <span class="px-2 py-0.5 text-xs bg-slate-800 rounded-md font-mono">{$enumerationHistory.length}</span>
              {#if activeTab === 'history'}
                <div class="absolute bottom-0 left-0 right-0 h-0.5 bg-gradient-to-r from-cyan-400 to-violet-400"></div>
              {/if}
            </button>

            <button 
              on:click={() => activeTab = activeTab === 'analytics' ? 'form' : 'analytics'}
              class="btn-glass px-4 py-2.5 flex items-center gap-2 group relative overflow-hidden"
              class:btn-active={activeTab === 'analytics'}
            >
              <BarChart3 class="w-4 h-4 transition-transform group-hover:scale-110" />
              <span class="hidden sm:inline font-medium">Analytics</span>
              {#if activeTab === 'analytics'}
                <div class="absolute bottom-0 left-0 right-0 h-0.5 bg-gradient-to-r from-violet-400 to-cyan-400"></div>
              {/if}
            </button>

            <!-- Reset Button -->
            <button 
              on:click={resetForm}
              class="btn-glass px-4 py-2.5 flex items-center gap-2 group hover:border-red-500/30"
              title="Reset Form"
            >
              <RotateCcw class="w-4 h-4 transition-transform group-hover:rotate-[-180deg] duration-500" />
              <span class="hidden sm:inline font-medium group-hover:text-red-400 transition-colors">Reset</span>
            </button>

            <!-- Help Button -->
            <button 
              on:click={() => showHelp = !showHelp}
              class="btn-glass p-2.5 group"
              title="Help & Shortcuts"
            >
              <HelpCircle class="w-4 h-4 transition-transform group-hover:rotate-12" />
            </button>
          </div>
        </div>
      </header>
    {/if}

    <!-- Connection Warning -->
    {#if !$activeConnection}
      {@const errorMsg = getConnectionErrorMessage('pa_cntrl')}
      <div 
        class="glass-panel p-10 text-center border-2 border-dashed border-amber-500/30 relative overflow-hidden"
        in:fly={{ y: 30, duration: 500, easing: quintOut }}
      >
        <!-- Warning pulse animation -->
        <div class="absolute inset-0 bg-gradient-to-r from-amber-500/5 via-amber-500/10 to-amber-500/5 animate-pulse"></div>
        
        <div class="relative">
          <div class="mx-auto w-24 h-24 bg-gradient-to-br from-amber-500/20 to-orange-500/20 rounded-3xl flex items-center justify-center mb-6 relative">
            <div class="absolute inset-0 bg-amber-500/20 rounded-3xl animate-ping"></div>
            <AlertCircle class="w-12 h-12 text-amber-400 drop-shadow-[0_0_15px_rgba(251,191,36,0.5)]" />
          </div>
          <h2 class="text-2xl font-bold mb-3 text-white">{errorMsg.title}</h2>
          <p class="text-slate-400 max-w-xl mx-auto mb-6">{errorMsg.message}</p>
          <a 
            href="/connections" 
            class="inline-flex items-center gap-3 px-8 py-4 bg-gradient-to-r from-cyan-500/20 to-violet-500/20 text-cyan-400 rounded-2xl hover:from-cyan-500/30 hover:to-violet-500/30 transition-all duration-300 border border-cyan-500/30 hover:border-cyan-400/50 group"
          >
            <Server class="w-5 h-5 transition-transform group-hover:scale-110" />
            <span class="font-semibold">Configure Connection</span>
            <ArrowRight class="w-4 h-4 transition-transform group-hover:translate-x-1" />
          </a>
        </div>
      </div>
    {:else}
      <!-- Statistics Bar with Staggered Animation -->
      {#if $statisticsSummary.total > 0}
        <div 
          class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3"
          in:fly={{ y: 20, duration: 400, delay: 200 }}
        >
          {#each [
            { label: 'Total Queries', value: $statisticsSummary.total, icon: Activity, color: 'cyan', gradient: 'from-cyan-500 to-blue-500' },
            { label: 'NAT Match Rate', value: `${$statisticsSummary.natMatchRate.toFixed(1)}%`, icon: Network, color: 'emerald', gradient: 'from-emerald-500 to-green-500' },
            { label: 'Success Rate', value: `${$statisticsSummary.successRate.toFixed(1)}%`, icon: CheckCircle, color: 'green', gradient: 'from-green-500 to-emerald-500' },
            { label: 'Errors', value: $statisticsSummary.errors, icon: XCircle, color: 'red', gradient: 'from-red-500 to-rose-500' },
            { label: 'Favorites', value: $favoriteEntries.length, icon: Star, color: 'amber', gradient: 'from-amber-500 to-yellow-500' },
            { label: 'Avg Time', value: `${($statisticsSummary.avgDuration || 0).toFixed(2)}ms`, icon: Clock, color: 'violet', gradient: 'from-violet-500 to-purple-500' }
          ] as stat, i}
            <div 
              class="stat-card group"
              style="animation-delay: {i * 75}ms"
            >
              <div class="flex items-center gap-3">
                <div class="p-2.5 rounded-xl bg-gradient-to-br {stat.gradient} opacity-20 group-hover:opacity-30 transition-opacity">
                  <svelte:component this={stat.icon} class="w-5 h-5 text-{stat.color}-400" />
                </div>
                <div>
                  <div class="text-2xl font-bold text-white tabular-nums">{stat.value}</div>
                  <div class="text-xs text-slate-500 font-medium">{stat.label}</div>
                </div>
              </div>
            </div>
          {/each}
        </div>
      {/if}

      <!-- Main Content Area -->
      {#if activeTab === 'form'}
        <div 
          class="grid grid-cols-1 xl:grid-cols-2 gap-6"
          style="opacity: {$formProgress}; transform: translateY({(1 - $formProgress) * 20}px);"
        >
          <!-- Form Panel -->
          <div 
            class="glass-panel relative overflow-hidden group"
            class:animate-shake={errorShake}
            on:mouseenter={() => isHoveringForm = true}
            on:mouseleave={() => isHoveringForm = false}
            role="region"
            aria-label="Enumeration form"
          >
            <!-- Animated border glow on hover -->
            <div 
              class="absolute inset-0 rounded-3xl opacity-0 group-hover:opacity-100 transition-opacity duration-500 pointer-events-none"
              style="
                background: linear-gradient(90deg, transparent, rgba(6, 182, 212, 0.1), transparent);
                animation: border-shimmer 3s linear infinite;
              "
            ></div>

            <!-- Header -->
            <div class="p-6 border-b border-white/5">
              <div class="flex items-center justify-between">
                <div class="flex items-center gap-3">
                  <div class="relative">
                    <div class="w-10 h-10 rounded-xl bg-gradient-to-br from-cyan-500/20 to-violet-500/20 flex items-center justify-center">
                      <Fingerprint class="w-5 h-5 text-cyan-400" />
                    </div>
                    {#if $isEnumerating}
                      <div class="absolute -top-1 -right-1 w-3 h-3 bg-cyan-400 rounded-full animate-ping"></div>
                    {/if}
                  </div>
                  <div>
                    <h2 class="text-lg font-bold text-white">Packet Definition</h2>
                    <p class="text-xs text-slate-500">Define traffic characteristics for analysis</p>
                  </div>
                </div>
                <button 
                  on:click={() => showAdvancedOptions = !showAdvancedOptions}
                  class="flex items-center gap-2 px-3 py-1.5 text-xs text-slate-400 hover:text-cyan-400 transition-colors rounded-lg hover:bg-white/5"
                >
                  <Settings class="w-3.5 h-3.5 transition-transform {showAdvancedOptions ? 'rotate-90' : ''}" />
                  <span>{showAdvancedOptions ? 'Hide' : 'Show'} Advanced</span>
                  <ChevronDown class="w-3 h-3 transition-transform {showAdvancedOptions ? 'rotate-180' : ''}" />
                </button>
              </div>
            </div>

            <div class="p-6 space-y-6">
              <!-- Scope Selection -->
              <div class="space-y-3">
                <label class="block text-sm font-semibold text-slate-300">
                  Evaluation Scope <span class="text-red-400">*</span>
                </label>
                <div class="grid grid-cols-2 gap-3">
                  {#each scopes as scope, i}
                    <button
                      type="button"
                      on:click={() => packetHint.scope = scope.value}
                      class="scope-btn group"
                      class:scope-btn-active={packetHint.scope === scope.value}
                    >
                      <div class="flex items-center gap-3">
                        <div class="p-2 rounded-lg transition-colors {packetHint.scope === scope.value ? 'bg-cyan-500/20' : 'bg-slate-800/50 group-hover:bg-slate-700/50'}">
                          <svelte:component this={scope.icon} class="w-4 h-4 {packetHint.scope === scope.value ? 'text-cyan-400' : 'text-slate-500 group-hover:text-slate-400'}" />
                        </div>
                        <div class="text-left">
                          <div class="font-semibold {packetHint.scope === scope.value ? 'text-white' : 'text-slate-400'}">{scope.label}</div>
                          <div class="text-xs {packetHint.scope === scope.value ? 'text-cyan-400/70' : 'text-slate-600'}">{scope.description}</div>
                        </div>
                      </div>
                      {#if packetHint.scope === scope.value}
                        <div class="absolute top-2 right-2">
                          <Check class="w-4 h-4 text-cyan-400" />
                        </div>
                      {/if}
                    </button>
                  {/each}
                </div>
              </div>

              <!-- Zone Selection -->
              <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <!-- Source Zone -->
                <div class="space-y-2">
                  <label for="from-zone" class="block text-sm font-semibold text-slate-300">
                    Source Zone <span class="text-red-400">*</span>
                  </label>
                  <div class="relative group">
                    <select 
                      id="from-zone" 
                      bind:value={packetHint.from_zone} 
                      class="input-field pr-12"
                      on:focus={() => activeInputField = 'fromzone'}
                      on:blur={() => activeInputField = null}
                    >
                      <option value="">Select a zone</option>
                      {#each zones as zone}
                        <option value={zone}>{zone}</option>
                      {/each}
                    </select>
                    <Globe class="absolute right-4 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500 pointer-events-none transition-colors group-hover:text-cyan-400" />
                    {#if activeInputField === 'fromzone'}
                      <div class="absolute inset-0 rounded-xl border-2 border-cyan-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                  </div>
                </div>

                <!-- Destination Zone -->
                <div class="space-y-2">
                  <label for="to-zone" class="block text-sm font-semibold text-slate-300">
                    Destination Zone <span class="text-red-400">*</span>
                  </label>
                  <div class="relative group">
                    <select 
                      id="to-zone" 
                      bind:value={packetHint.to_zone} 
                      class="input-field pr-12"
                      on:focus={() => activeInputField = 'tozone'}
                      on:blur={() => activeInputField = null}
                    >
                      <option value="">Select a zone</option>
                      {#each zones as zone}
                        <option value={zone}>{zone}</option>
                      {/each}
                    </select>
                    <Globe class="absolute right-4 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500 pointer-events-none transition-colors group-hover:text-violet-400" />
                    {#if activeInputField === 'tozone'}
                      <div class="absolute inset-0 rounded-xl border-2 border-violet-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                  </div>
                </div>
              </div>

              <!-- IP Addresses -->
              <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <!-- Source IP -->
                <div class="space-y-2">
                  <label for="src-ip" class="block text-sm font-semibold text-slate-300">
                    Source IP <span class="text-red-400">*</span>
                  </label>
                  <div class="relative group">
                    <input 
                      id="src-ip" 
                      type="text" 
                      bind:value={packetHint.src_ip} 
                      class="input-field pr-12 font-mono" 
                      placeholder="e.g., 10.1.1.100"
                      on:focus={() => activeInputField = 'srcip'}
                      on:blur={() => activeInputField = null}
                    />
                    <Server class="absolute right-4 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500 pointer-events-none transition-colors group-hover:text-cyan-400" />
                    {#if activeInputField === 'srcip'}
                      <div class="absolute inset-0 rounded-xl border-2 border-cyan-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                  </div>
                </div>

                <!-- Destination IP -->
                <div class="space-y-2">
                  <label for="dst-ip" class="block text-sm font-semibold text-slate-300">
                    Destination IP <span class="text-red-400">*</span>
                  </label>
                  <div class="relative group">
                    <input 
                      id="dst-ip" 
                      type="text" 
                      bind:value={packetHint.dst_ip} 
                      class="input-field pr-12 font-mono" 
                      placeholder="e.g., 203.0.113.10"
                      on:focus={() => activeInputField = 'dstip'}
                      on:blur={() => activeInputField = null}
                    />
                    <Globe class="absolute right-4 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500 pointer-events-none transition-colors group-hover:text-violet-400" />
                    {#if activeInputField === 'dstip'}
                      <div class="absolute inset-0 rounded-xl border-2 border-violet-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                  </div>
                </div>
              </div>

              <!-- Protocol Selection -->
              <div class="space-y-3">
                <label class="block text-sm font-semibold text-slate-300">
                  Protocol <span class="text-red-400">*</span>
                </label>
                <div class="grid grid-cols-3 gap-3">
                  {#each protocols as protocol, i}
                    <button
                      type="button"
                      on:click={() => packetHint.proto = protocol.value}
                      class="protocol-btn group"
                      class:protocol-btn-active={packetHint.proto === protocol.value}
                      title={protocol.description}
                    >
                      <!-- Gradient background on active -->
                      {#if packetHint.proto === protocol.value}
                        <div 
                          class="absolute inset-0 bg-gradient-to-br {protocol.gradient} opacity-20 rounded-xl"
                          transition:fade={{ duration: 200 }}
                        ></div>
                      {/if}
                      
                      <div class="relative flex flex-col items-center gap-2 py-1">
                        <div class="p-2 rounded-lg transition-all {packetHint.proto === protocol.value ? 'bg-white/10' : 'bg-slate-800/50 group-hover:bg-slate-700/50'}">
                          <svelte:component 
                            this={protocol.icon} 
                            class="w-5 h-5 transition-all {packetHint.proto === protocol.value ? 'text-white drop-shadow-[0_0_8px_rgba(255,255,255,0.5)]' : 'text-slate-500 group-hover:text-slate-400'}"
                          />
                        </div>
                        <span class="text-sm font-bold {packetHint.proto === protocol.value ? 'text-white' : 'text-slate-500'}">{protocol.label}</span>
                      </div>
                    </button>
                  {/each}
                </div>
              </div>

              <!-- Port -->
              {#if packetHint.proto === 'Tcp' || packetHint.proto === 'Udp'}
                <div class="space-y-2" transition:slide={{ duration: 250, easing: quintOut }}>
                  <label for="dport" class="block text-sm font-semibold text-slate-300">
                    Destination Port
                  </label>
                  <div class="relative group">
                    <input 
                      id="dport" 
                      type="number" 
                      min="1" 
                      max="65535" 
                      bind:value={packetHint.dport} 
                      class="input-field pr-20 font-mono" 
                      placeholder="443"
                      on:focus={() => activeInputField = 'port'}
                      on:blur={() => activeInputField = null}
                    />
                    <span class="absolute right-4 top-1/2 -translate-y-1/2 text-xs text-slate-600 font-mono">1-65535</span>
                    {#if activeInputField === 'port'}
                      <div class="absolute inset-0 rounded-xl border-2 border-cyan-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                  </div>
                </div>
              {/if}

              <!-- Application & Services -->
              <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <!-- Application Search -->
                <div class="space-y-2">
                  <label for="app" class="block text-sm font-semibold text-slate-300">
                    Application
                  </label>
                  <div class="relative">
                    <input 
                      id="app" 
                      type="text" 
                      bind:value={appSearchQuery}
                      on:input={(e) => handleAppSearch(e.currentTarget.value)}
                      on:focus={() => { if (appSearchQuery) showAppDropdown = true; activeInputField = 'app'; }}
                      on:blur={() => { setTimeout(() => showAppDropdown = false, 200); activeInputField = null; }}
                      class="input-field pr-12" 
                      placeholder="Search APP-ID..."
                    />
                    <Search class="absolute right-4 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500" />
                    {#if activeInputField === 'app'}
                      <div class="absolute inset-0 rounded-xl border-2 border-cyan-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                    
                    {#if showAppDropdown && appSearchResults.length > 0}
                      <div 
                        class="absolute z-50 w-full mt-2 glass-panel rounded-xl shadow-2xl shadow-black/50 max-h-64 overflow-y-auto"
                        transition:fly={{ y: -10, duration: 200 }}
                      >
                        {#each appSearchResults.slice(0, 20) as app, i}
                          <button
                            type="button"
                            on:click={() => selectApp(app)}
                            class="w-full text-left px-4 py-3 hover:bg-white/5 transition-colors border-b border-white/5 last:border-0"
                          >
                            <div class="font-medium text-white">{app}</div>
                          </button>
                        {/each}
                      </div>
                    {/if}
                  </div>
                </div>

                <!-- Service Search -->
                <div class="space-y-2">
                  <label for="service" class="block text-sm font-semibold text-slate-300">
                    Service
                  </label>
                  <div class="relative">
                    <input 
                      id="service" 
                      type="text" 
                      bind:value={serviceSearchQuery}
                      on:input={(e) => handleServiceSearch(e.currentTarget.value)}
                      on:focus={() => { if (serviceSearchQuery) showServiceDropdown = true; activeInputField = 'service'; }}
                      on:blur={() => { setTimeout(() => showServiceDropdown = false, 200); activeInputField = null; }}
                      class="input-field pr-12 font-mono" 
                      placeholder="Search service..."
                    />
                    <Search class="absolute right-4 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500" />
                    {#if activeInputField === 'service'}
                      <div class="absolute inset-0 rounded-xl border-2 border-violet-500/50 pointer-events-none" transition:scale={{ duration: 150 }}></div>
                    {/if}
                    
                    {#if showServiceDropdown && serviceSearchResults.length > 0}
                      <div 
                        class="absolute z-50 w-full mt-2 glass-panel rounded-xl shadow-2xl shadow-black/50 max-h-64 overflow-y-auto"
                        transition:fly={{ y: -10, duration: 200 }}
                      >
                        {#each serviceSearchResults.slice(0, 8) as service, i}
                          {@const riskInfo = service.riskLevel ? RISK_LEVELS[service.riskLevel] : null}
                          {@const categoryInfo = CATEGORY_METADATA[service.category]}
                          <button
                            type="button"
                            on:click={() => selectService(service)}
                            class="w-full text-left px-4 py-3 hover:bg-white/5 transition-colors border-b border-white/5 last:border-0"
                          >
                            <div class="flex items-start justify-between gap-2">
                              <div class="flex-1 min-w-0">
                                <div class="font-mono font-medium text-white truncate">{formatService(service)}</div>
                                <div class="text-xs text-slate-400 mt-1 truncate">{service.name}</div>
                                {#if service.description}
                                  <div class="text-xs text-slate-500 mt-1 line-clamp-1">{service.description}</div>
                                {/if}
                                <div class="flex items-center gap-2 mt-2 flex-wrap">
                                  {#if riskInfo}
                                    <span 
                                      class="text-[10px] px-1.5 py-0.5 rounded font-medium"
                                      style="background-color: {riskInfo.color}20; color: {riskInfo.color}; border: 1px solid {riskInfo.color}40;"
                                    >
                                      {riskInfo.label}
                                    </span>
                                  {/if}
                                  {#if service.encryption === 'encrypted'}
                                    <span class="text-[10px] px-1.5 py-0.5 rounded bg-green-500/20 text-green-400 border border-green-500/30">
                                      Encrypted
                                    </span>
                                  {:else if service.encryption === 'unencrypted'}
                                    <span class="text-[10px] px-1.5 py-0.5 rounded bg-red-500/20 text-red-400 border border-red-500/30">
                                      Unencrypted
                                    </span>
                                  {/if}
                                  {#if service.deprecated}
                                    <span class="text-[10px] px-1.5 py-0.5 rounded bg-amber-500/20 text-amber-400 border border-amber-500/30">
                                      Deprecated
                                    </span>
                                  {/if}
                                  {#if service.healthcareCritical}
                                    <span class="text-[10px] px-1.5 py-0.5 rounded bg-violet-500/20 text-violet-400 border border-violet-500/30">
                                      Healthcare Critical
                                    </span>
                                  {/if}
                                  <span class="text-[10px] text-slate-500">
                                    {categoryInfo?.description || service.category}
                                  </span>
                                </div>
                                {#if service.compliance && service.compliance.length > 0}
                                  <div class="flex items-center gap-1 mt-1.5">
                                    <span class="text-[10px] text-slate-500">Compliance:</span>
                                    {#each service.compliance as framework}
                                      <span class="text-[10px] px-1.5 py-0.5 rounded bg-blue-500/20 text-blue-400 border border-blue-500/30">
                                        {framework}
                                      </span>
                                    {/each}
                                  </div>
                                {/if}
                              </div>
                            </div>
                          </button>
                        {/each}
                      </div>
                    {/if}
                  </div>
                </div>
              </div>

              <!-- Advanced Options -->
              {#if showAdvancedOptions}
                <div 
                  class="space-y-4 pt-6 border-t border-white/5"
                  transition:slide={{ duration: 300, easing: quintOut }}
                >
                  <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="space-y-2">
                      <label for="vr-hint" class="block text-sm font-semibold text-slate-300">
                        Virtual Router
                      </label>
                      <input 
                        id="vr-hint" 
                        type="text" 
                        bind:value={packetHint.vr_hint} 
                        class="input-field font-mono" 
                        placeholder="default"
                      />
                    </div>
                  </div>
                </div>
              {/if}

              <!-- Validation Messages -->
              {#if validationErrors.length > 0}
                <div 
                  class="p-5 bg-red-500/10 border border-red-500/30 rounded-2xl backdrop-blur-sm"
                  transition:fly={{ y: 10, duration: 300 }}
                >
                  <div class="flex items-center gap-3 mb-3">
                    <div class="p-2 bg-red-500/20 rounded-lg">
                      <XCircle class="w-4 h-4 text-red-400" />
                    </div>
                    <span class="font-semibold text-red-400">Validation Errors</span>
                  </div>
                  <ul class="space-y-2">
                    {#each validationErrors as error, i}
                      <li 
                        class="flex items-start gap-2 text-sm text-red-300/90"
                        style="animation-delay: {i * 50}ms"
                      >
                        <ChevronRight class="w-4 h-4 mt-0.5 flex-shrink-0 text-red-500" />
                        {error}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}

              {#if validationWarnings.length > 0}
                <div 
                  class="p-5 bg-amber-500/10 border border-amber-500/30 rounded-2xl backdrop-blur-sm"
                  transition:fly={{ y: 10, duration: 300 }}
                >
                  <div class="flex items-center gap-3 mb-3">
                    <div class="p-2 bg-amber-500/20 rounded-lg">
                      <AlertTriangle class="w-4 h-4 text-amber-400" />
                    </div>
                    <span class="font-semibold text-amber-400">Warnings</span>
                  </div>
                  <ul class="space-y-2">
                    {#each validationWarnings as warning}
                      <li class="flex items-start gap-2 text-sm text-amber-300/90">
                        <ChevronRight class="w-4 h-4 mt-0.5 flex-shrink-0 text-amber-500" />
                        {warning}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}

              {#if validationSuggestions.length > 0 && validationErrors.length === 0}
                <div 
                  class="p-5 bg-blue-500/10 border border-blue-500/30 rounded-2xl backdrop-blur-sm"
                  transition:fly={{ y: 10, duration: 300 }}
                >
                  <div class="flex items-center gap-3 mb-3">
                    <div class="p-2 bg-blue-500/20 rounded-lg">
                      <Sparkles class="w-4 h-4 text-blue-400" />
                    </div>
                    <span class="font-semibold text-blue-400">Suggestions</span>
                  </div>
                  <ul class="space-y-2">
                    {#each validationSuggestions as suggestion}
                      <li class="flex items-start gap-2 text-sm text-blue-300/90">
                        <ChevronRight class="w-4 h-4 mt-0.5 flex-shrink-0 text-blue-500" />
                        {suggestion}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}

              <!-- Execute Button -->
              <button
                on:click={validateAndEnumerate}
                disabled={$isEnumerating}
                class="execute-btn group relative w-full overflow-hidden"
                on:click={createRipple}
              >
                <!-- Animated background -->
                <div class="absolute inset-0 bg-gradient-to-r from-cyan-600 via-violet-600 to-cyan-600 bg-[length:200%_100%] animate-gradient-x"></div>
                
                <!-- Shine effect -->
                <div class="absolute inset-0 opacity-0 group-hover:opacity-100 transition-opacity duration-500">
                  <div class="absolute inset-0 bg-gradient-to-r from-transparent via-white/20 to-transparent -translate-x-full group-hover:translate-x-full transition-transform duration-1000"></div>
                </div>
                
                <!-- Glow on active enumeration -->
                {#if showEnumerateGlow}
                  <div class="absolute inset-0 animate-pulse">
                    <div class="absolute inset-0 bg-cyan-500/30 blur-xl"></div>
                  </div>
                {/if}
                
                <!-- Button content -->
                <div class="relative flex items-center justify-center gap-3">
                  {#if $isEnumerating}
                    <div class="relative w-5 h-5">
                      <div class="absolute inset-0 border-2 border-white/30 border-t-white rounded-full animate-spin"></div>
                    </div>
                    <span class="font-bold tracking-wide">ANALYZING PATH...</span>
                  {:else}
                    <Play class="w-5 h-5 transition-transform group-hover:scale-110" />
                    <span class="font-bold tracking-wide">ENUMERATE PATH</span>
                    <div class="flex items-center gap-1 px-2 py-0.5 bg-white/10 rounded-md text-xs font-mono">
                      <span>⌘</span>
                      <span>↵</span>
                    </div>
                  {/if}
                </div>
                
                <!-- Ripple container -->
                {#each ripples as ripple (ripple.id)}
                  <div 
                    class="absolute w-4 h-4 bg-white/30 rounded-full pointer-events-none animate-ripple"
                    style="left: {ripple.x}px; top: {ripple.y}px; transform: translate(-50%, -50%);"
                  ></div>
                {/each}
              </button>
            </div>
          </div>

          <!-- Results Panel -->
          <div class="space-y-4">
            {#if $natEnumerationResult}
              <div 
                class="space-y-4"
                in:fly={{ x: 30, duration: 500, easing: quintOut }}
              >
                <!-- Result Header -->
                <div class="glass-panel p-5">
                  <div class="flex items-center justify-between">
                    <div class="flex items-center gap-4">
                      <div class="relative">
                        <div class="w-14 h-14 rounded-2xl bg-gradient-to-br {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'from-emerald-500/20 to-green-500/20' : 'from-red-500/20 to-rose-500/20'} flex items-center justify-center">
                          {#if $natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow'}
                            <CheckCircle class="w-7 h-7 text-emerald-400 drop-shadow-[0_0_10px_rgba(52,211,153,0.5)]" />
                          {:else}
                            <XCircle class="w-7 h-7 text-red-400 drop-shadow-[0_0_10px_rgba(248,113,113,0.5)]" />
                          {/if}
                        </div>
                        {#if successPulse}
                          <div class="absolute inset-0 rounded-2xl bg-emerald-400/30 animate-ping"></div>
                        {/if}
                      </div>
                      <div>
                        <h3 class="text-xl font-bold text-white">
                          {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'Traffic Allowed' : 'Traffic Denied'}
                        </h3>
                        <p class="text-sm text-slate-500">
                          {$natEnumerationResult.sec.matched ? `Rule: ${$natEnumerationResult.sec.rule_name}` : 'Implicit deny - no matching rule'}
                        </p>
                      </div>
                    </div>
                    
                    <div class="flex items-center gap-2">
                      <button 
                        on:click={copyMarkdown}
                        class="btn-glass p-2.5 group"
                        title="Copy as Markdown"
                      >
                        <Copy class="w-4 h-4 transition-transform group-hover:scale-110" />
                      </button>
                      <button 
                        on:click={() => {
                          const history = get(enumerationHistory);
                          const entry = history.find(e => 
                            e.hint.src_ip === packetHint.src_ip &&
                            e.hint.dst_ip === packetHint.dst_ip &&
                            e.hint.dport === packetHint.dport &&
                            e.hint.proto === packetHint.proto &&
                            e.hint.from_zone === packetHint.from_zone
                          );
                          if (entry) {
                            natEnumerationService.toggleFavorite(entry.id);
                          }
                        }}
                        class="btn-glass p-2.5 group"
                        title="Add to Favorites"
                      >
                        <Star class="w-4 h-4 transition-transform group-hover:scale-110 group-hover:text-amber-400" />
                      </button>
                    </div>
                  </div>
                </div>

                <!-- NAT Decision -->
                <div class="result-card">
                  <button 
                    on:click={() => toggleSection('nat')}
                    class="w-full p-5 flex items-center justify-between"
                  >
                    <div class="flex items-center gap-4">
                      <div class="p-3 rounded-xl bg-cyan-500/10">
                        <Network class="w-5 h-5 text-cyan-400" />
                      </div>
                      <div class="text-left">
                        <h3 class="font-bold text-white">NAT Decision</h3>
                        <p class="text-xs text-slate-500">Network Address Translation</p>
                      </div>
                      {#if $natEnumerationResult.nat.matched}
                        <span class="px-3 py-1 text-xs font-bold bg-emerald-500/20 text-emerald-400 rounded-full">MATCHED</span>
                        {#if $natEnumerationResult.nat.device_group}
                          <span class="px-3 py-1 text-xs font-medium bg-violet-500/20 text-violet-400 rounded-full">
                            {$natEnumerationResult.nat.device_group}
                          </span>
                        {/if}
                      {:else}
                        <span class="px-3 py-1 text-xs font-bold bg-amber-500/20 text-amber-400 rounded-full">NO MATCH</span>
                      {/if}
                    </div>
                    <ChevronDown class="w-5 h-5 text-slate-500 transition-transform {resultExpanded.nat ? 'rotate-180' : ''}" />
                  </button>
                  
                  {#if resultExpanded.nat}
                    <div class="px-5 pb-5 space-y-4 border-t border-white/5 pt-4" transition:slide={{ duration: 250 }}>
                      {#if $natEnumerationResult.nat.matched}
                        <div class="flex items-center gap-3">
                          <CheckCircle class="w-5 h-5 text-emerald-400" />
                          <span class="font-mono text-lg text-white">{$natEnumerationResult.nat.rule_name}</span>
                          <div class="flex flex-wrap gap-2">
                            <span class="text-xs text-slate-500 bg-slate-800 px-2 py-1 rounded">
                              pos {$natEnumerationResult.nat.rule_pos} • {$natEnumerationResult.nat.rule_scope}
                            </span>
                            {#if $natEnumerationResult.nat.device_group}
                              <span class="text-xs text-violet-400 bg-violet-500/20 px-2 py-1 rounded border border-violet-500/30">
                                <Layers class="w-3 h-3 inline mr-1" />
                                {$natEnumerationResult.nat.device_group}
                              </span>
                            {/if}
                          </div>
                        </div>
                        
                        <div class="grid grid-cols-2 gap-3">
                          {#if $natEnumerationResult.nat.snat}
                            <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                              <div class="text-xs text-slate-500 mb-1 font-medium">Source NAT</div>
                              <div class="font-mono text-cyan-400">{$natEnumerationResult.nat.snat}</div>
                            </div>
                          {/if}
                          {#if $natEnumerationResult.nat.dnat}
                            <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                              <div class="text-xs text-slate-500 mb-1 font-medium">Destination NAT</div>
                              <div class="font-mono text-violet-400">{$natEnumerationResult.nat.dnat}</div>
                            </div>
                          {/if}
                          {#if $natEnumerationResult.nat.svc_xlate}
                            <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                              <div class="text-xs text-slate-500 mb-1 font-medium">Port Translation</div>
                              <div class="font-mono text-white">{$natEnumerationResult.nat.svc_xlate}</div>
                            </div>
                          {/if}
                          {#if $natEnumerationResult.nat.to_interface}
                            <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                              <div class="text-xs text-slate-500 mb-1 font-medium">Egress Interface</div>
                              <div class="font-mono text-white">{$natEnumerationResult.nat.to_interface}</div>
                            </div>
                          {/if}
                        </div>
                      {:else}
                        <div class="flex items-center gap-3 text-amber-400">
                          <AlertTriangle class="w-5 h-5" />
                          <span>No NAT rule matched - traffic passes unchanged</span>
                        </div>
                      {/if}
                      
                      <div class="pt-4 border-t border-white/5">
                        <h4 class="text-sm font-semibold text-slate-400 mb-3">Match Analysis</h4>
                        <ul class="space-y-2">
                          {#each $natEnumerationResult.nat.why as reason, i}
                            <li 
                              class="text-sm text-slate-400 flex items-start gap-2"
                              style="animation-delay: {i * 30}ms"
                            >
                              <ChevronRight class="w-4 h-4 mt-0.5 flex-shrink-0 text-cyan-500/50" />
                              {reason}
                            </li>
                          {/each}
                        </ul>
                      </div>
                    </div>
                  {/if}
                </div>

                <!-- Enumeration Results -->
                {#if $natEnumerationResult.post}
                  <div class="result-card" transition:fly={{ y: 20, delay: 100 }}>
                    <button 
                      on:click={() => toggleSection('routing')}
                      class="w-full p-5 flex items-center justify-between"
                    >
                      <div class="flex items-center gap-4">
                        <div class="p-3 rounded-xl bg-violet-500/10">
                          <Route class="w-5 h-5 text-violet-400" />
                        </div>
                        <div class="text-left">
                          <h3 class="font-bold text-white">Enumeration Results</h3>
                          <p class="text-xs text-slate-500">Final packet attributes</p>
                        </div>
                      </div>
                      <ChevronDown class="w-5 h-5 text-slate-500 transition-transform {resultExpanded.routing ? 'rotate-180' : ''}" />
                    </button>
                    
                    {#if resultExpanded.routing}
                      <div class="px-5 pb-5 space-y-4 border-t border-white/5 pt-4" transition:slide={{ duration: 250 }}>
                        <div class="grid grid-cols-2 gap-3">
                          <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                            <div class="text-xs text-slate-500 mb-2 font-medium">Zone Path</div>
                            <div class="flex items-center gap-2 font-medium">
                              <span class="text-cyan-400">{$natEnumerationResult.post.from_zone}</span>
                              <ArrowRight class="w-4 h-4 text-slate-600" />
                              <span class="text-violet-400">{$natEnumerationResult.post.to_zone}</span>
                            </div>
                          </div>
                          <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                            <div class="text-xs text-slate-500 mb-2 font-medium">Virtual Router</div>
                            <div class="font-mono text-white">{$natEnumerationResult.post.vr}</div>
                          </div>
                          <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                            <div class="text-xs text-slate-500 mb-2 font-medium">Final Source</div>
                            <div class="font-mono text-cyan-400">{$natEnumerationResult.post.src_ip}</div>
                          </div>
                          <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                            <div class="text-xs text-slate-500 mb-2 font-medium">Final Destination</div>
                            <div class="font-mono text-violet-400">
                              {$natEnumerationResult.post.dst_ip}{$natEnumerationResult.post.dport ? `:${$natEnumerationResult.post.dport}` : ''}
                            </div>
                          </div>
                          <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                            <div class="text-xs text-slate-500 mb-2 font-medium">Egress Interface</div>
                            <div class="font-mono text-white">{$natEnumerationResult.post.egress_iface}</div>
                          </div>
                          {#if $natEnumerationResult.post.device_group}
                            <div class="p-4 bg-slate-800/50 rounded-xl border border-slate-700/50">
                              <div class="text-xs text-slate-500 mb-2 font-medium">Device Group</div>
                              <div class="font-mono text-emerald-400">{$natEnumerationResult.post.device_group}</div>
                            </div>
                          {/if}
                        </div>
                      </div>
                    {/if}
                  </div>
                {/if}

                <!-- Security Decision -->
                <div class="result-card" transition:fly={{ y: 20, delay: 150 }}>
                  <button 
                    on:click={() => toggleSection('security')}
                    class="w-full p-5 flex items-center justify-between"
                  >
                    <div class="flex items-center gap-4">
                      <div class="p-3 rounded-xl {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'bg-emerald-500/10' : 'bg-red-500/10'}">
                        <Shield class="w-5 h-5 {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'text-emerald-400' : 'text-red-400'}" />
                      </div>
                      <div class="text-left">
                        <h3 class="font-bold text-white">Security Policy</h3>
                        <p class="text-xs text-slate-500">Firewall rule evaluation</p>
                      </div>
                      {#if $natEnumerationResult.sec.matched}
                        <span class="px-3 py-1 text-xs font-bold rounded-full {$natEnumerationResult.sec.action === 'allow' ? 'bg-emerald-500/20 text-emerald-400' : 'bg-red-500/20 text-red-400'}">
                          {$natEnumerationResult.sec.action?.toUpperCase()}
                        </span>
                        {#if $natEnumerationResult.sec.device_group}
                          <span class="px-3 py-1 text-xs font-medium bg-violet-500/20 text-violet-400 rounded-full">
                            {$natEnumerationResult.sec.device_group}
                          </span>
                        {/if}
                      {:else}
                        <span class="px-3 py-1 text-xs font-bold bg-red-500/20 text-red-400 rounded-full">IMPLICIT DENY</span>
                      {/if}
                    </div>
                    <ChevronDown class="w-5 h-5 text-slate-500 transition-transform {resultExpanded.security ? 'rotate-180' : ''}" />
                  </button>
                  
                  {#if resultExpanded.security}
                    <div class="px-5 pb-5 space-y-4 border-t border-white/5 pt-4" transition:slide={{ duration: 250 }}>
                      {#if $natEnumerationResult.sec.matched}
                        <div class="flex flex-wrap items-center gap-3">
                          <CheckCircle class="w-5 h-5 text-emerald-400 flex-shrink-0" />
                          <span class="font-mono text-lg text-white">{$natEnumerationResult.sec.rule_name}</span>
                          <div class="flex flex-wrap gap-2">
                            <span class="text-xs text-slate-500 bg-slate-800 px-2 py-1 rounded">pos {$natEnumerationResult.sec.rule_pos}</span>
                            {#if $natEnumerationResult.sec.device_group}
                              <span class="text-xs text-violet-400 bg-violet-500/20 px-2 py-1 rounded border border-violet-500/30">
                                <Layers class="w-3 h-3 inline mr-1" />
                                {$natEnumerationResult.sec.device_group}
                              </span>
                            {/if}
                          </div>
                        </div>
                      {:else}
                        <div class="flex items-center gap-3 text-red-400">
                          <XCircle class="w-5 h-5" />
                          <span>No security rule matched - implicit deny applies</span>
                        </div>
                      {/if}
                      
                      <div class="pt-4 border-t border-white/5">
                        <h4 class="text-sm font-semibold text-slate-400 mb-3">Match Analysis</h4>
                        <ul class="space-y-2">
                          {#each $natEnumerationResult.sec.why as reason, i}
                            <li class="text-sm text-slate-400 flex items-start gap-2">
                              <ChevronRight class="w-4 h-4 mt-0.5 flex-shrink-0 text-slate-600" />
                              {reason}
                            </li>
                          {/each}
                        </ul>
                      </div>
                    </div>
                  {/if}
                </div>

                <!-- Visual Flow Diagram -->
                {#if $natEnumerationResult.post}
                  <div class="result-card" transition:fly={{ y: 20, delay: 200 }}>
                    <button 
                      on:click={() => toggleSection('flow')}
                      class="w-full p-5 flex items-center justify-between"
                    >
                      <div class="flex items-center gap-4">
                        <div class="p-3 rounded-xl bg-amber-500/10">
                          <Workflow class="w-5 h-5 text-amber-400" />
                        </div>
                        <div class="text-left">
                          <h3 class="font-bold text-white">Traffic Flow</h3>
                          <p class="text-xs text-slate-500">Visual path representation</p>
                        </div>
                      </div>
                      <ChevronDown class="w-5 h-5 text-slate-500 transition-transform {resultExpanded.flow ? 'rotate-180' : ''}" />
                    </button>
                    
                    {#if resultExpanded.flow}
                      <div class="px-5 pb-5 border-t border-white/5 pt-4" transition:slide={{ duration: 250 }}>
                        <div class="relative p-6 bg-slate-900/50 rounded-2xl border border-slate-700/50 overflow-x-auto">
                          <!-- Animated connection line -->
                          <div class="absolute top-1/2 left-[10%] right-[10%] h-0.5 bg-gradient-to-r from-cyan-500 via-violet-500 to-emerald-500 -translate-y-1/2 opacity-30"></div>
                          <div 
                            class="absolute top-1/2 left-[10%] h-0.5 bg-gradient-to-r from-cyan-400 to-violet-400 -translate-y-1/2"
                            style="width: {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? '80%' : '60%'}; animation: flow-pulse 2s ease-in-out infinite;"
                          ></div>
                          
                          <div class="relative flex items-center justify-between min-w-[500px]">
                            <!-- Source -->
                            <div class="text-center z-10">
                              <div class="w-16 h-16 mx-auto bg-gradient-to-br from-cyan-500/20 to-cyan-500/5 rounded-2xl flex items-center justify-center mb-3 border border-cyan-500/30 shadow-lg shadow-cyan-500/10">
                                <Server class="w-7 h-7 text-cyan-400" />
                              </div>
                              <div class="font-mono text-xs text-white mb-1">{packetHint.src_ip}</div>
                              <div class="text-xs text-cyan-400/70 font-medium">{packetHint.from_zone}</div>
                            </div>
                            
                            <!-- NAT Box -->
                            {#if $natEnumerationResult.nat.matched}
                              <div class="text-center z-10 px-4">
                                <div class="p-4 bg-gradient-to-br from-cyan-500/10 to-violet-500/10 rounded-2xl border border-cyan-500/20">
                                  <Network class="w-6 h-6 text-cyan-400 mx-auto mb-2" />
                                  <div class="text-xs text-white font-bold mb-1">NAT</div>
                                  <div class="text-[10px] text-slate-500 space-y-0.5">
                                    {#if $natEnumerationResult.nat.snat}<div class="text-cyan-400/70">SNAT</div>{/if}
                                    {#if $natEnumerationResult.nat.dnat}<div class="text-violet-400/70">DNAT</div>{/if}
                                  </div>
                                </div>
                              </div>
                            {/if}
                            
                            <!-- Firewall -->
                            <div class="text-center z-10 px-4">
                              <div class="p-4 rounded-2xl border {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'bg-gradient-to-br from-emerald-500/10 to-green-500/5 border-emerald-500/30' : 'bg-gradient-to-br from-red-500/10 to-rose-500/5 border-red-500/30'}">
                                <Shield class="w-6 h-6 mx-auto mb-2 {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'text-emerald-400' : 'text-red-400'}" />
                                <div class="text-xs font-bold {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'text-emerald-400' : 'text-red-400'}">
                                  {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'ALLOW' : 'DENY'}
                                </div>
                              </div>
                            </div>
                            
                            <!-- Destination -->
                            <div class="text-center z-10">
                              <div class="w-16 h-16 mx-auto rounded-2xl flex items-center justify-center mb-3 border shadow-lg {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'bg-gradient-to-br from-violet-500/20 to-violet-500/5 border-violet-500/30 shadow-violet-500/10' : 'bg-gradient-to-br from-red-500/20 to-red-500/5 border-red-500/30 shadow-red-500/10'}">
                                <Globe class="w-7 h-7 {$natEnumerationResult.sec.matched && $natEnumerationResult.sec.action === 'allow' ? 'text-violet-400' : 'text-red-400'}" />
                              </div>
                              <div class="font-mono text-xs text-white mb-1">{$natEnumerationResult.post.dst_ip}</div>
                              <div class="text-xs text-violet-400/70 font-medium">{$natEnumerationResult.post.to_zone}</div>
                            </div>
                          </div>
                        </div>
                      </div>
                    {/if}
                  </div>
                {/if}

                <!-- Notes -->
                {#if $natEnumerationResult.notes && $natEnumerationResult.notes.length > 0}
                  <div class="result-card" transition:fly={{ y: 20, delay: 250 }}>
                    <button 
                      on:click={() => toggleSection('notes')}
                      class="w-full p-5 flex items-center justify-between"
                    >
                      <div class="flex items-center gap-4">
                        <div class="p-3 rounded-xl bg-blue-500/10">
                          <Info class="w-5 h-5 text-blue-400" />
                        </div>
                        <div class="text-left">
                          <h3 class="font-bold text-white">Additional Notes</h3>
                          <p class="text-xs text-slate-500">{$natEnumerationResult.notes.length} note{$natEnumerationResult.notes.length > 1 ? 's' : ''}</p>
                        </div>
                      </div>
                      <ChevronDown class="w-5 h-5 text-slate-500 transition-transform {resultExpanded.notes ? 'rotate-180' : ''}" />
                    </button>
                    
                    {#if resultExpanded.notes}
                      <div class="px-5 pb-5 border-t border-white/5 pt-4" transition:slide={{ duration: 250 }}>
                        <ul class="space-y-2">
                          {#each $natEnumerationResult.notes as note, i}
                            <li class="p-3 bg-slate-800/50 rounded-xl text-sm text-slate-300 border border-slate-700/50">
                              {note}
                            </li>
                          {/each}
                        </ul>
                      </div>
                    {/if}
                  </div>
                {/if}
              </div>
            {:else}
              <!-- Empty State -->
              <div 
                class="glass-panel p-12 text-center"
                in:fade={{ duration: 300 }}
              >
                <div class="relative w-24 h-24 mx-auto mb-6">
                  <!-- Animated rings -->
                  <div class="absolute inset-0 border-2 border-dashed border-slate-700 rounded-full animate-spin-slow"></div>
                  <div class="absolute inset-2 border border-slate-700/50 rounded-full animate-spin-reverse"></div>
                  <div class="absolute inset-4 border border-cyan-500/20 rounded-full"></div>
                  <div class="absolute inset-0 flex items-center justify-center">
                    <Radar class="w-10 h-10 text-slate-600" />
                  </div>
                </div>
                <h3 class="text-xl font-bold text-white mb-2">Ready to Analyze</h3>
                <p class="text-slate-500 max-w-sm mx-auto">
                  Define your packet parameters and execute the enumeration to see the policy path analysis results
                </p>
              </div>
            {/if}
          </div>
        </div>

      {:else if activeTab === 'history'}
        <!-- History Panel -->
        <div 
          class="space-y-4"
          in:fly={{ x: 20, duration: 400, easing: quintOut }}
        >
          <div class="glass-panel">
            <div class="p-5 border-b border-white/5 flex items-center justify-between">
              <div class="flex items-center gap-3">
                <History class="w-5 h-5 text-cyan-400" />
                <h2 class="text-lg font-bold text-white">Enumeration History</h2>
                <span class="px-2 py-0.5 text-xs bg-slate-800 rounded-md font-mono text-slate-400">{$enumerationHistory.length} entries</span>
              </div>
              
              {#if $selectedEntries.size >= 2}
                <button 
                  on:click={compareSelected}
                  class="btn-glass px-4 py-2 flex items-center gap-2 text-sm"
                >
                  <Layers class="w-4 h-4" />
                  Compare ({$selectedEntries.size})
                </button>
              {/if}
            </div>
            
            {#if $enumerationHistory.length === 0}
              <div class="p-12 text-center">
                <History class="w-12 h-12 text-slate-700 mx-auto mb-4" />
                <p class="text-slate-500">No enumeration history yet</p>
                <p class="text-sm text-slate-600 mt-1">Your analysis results will appear here</p>
              </div>
            {:else}
              <div class="divide-y divide-white/5">
                {#each $filteredHistory as entry, i (entry.id)}
                  <div 
                    class="p-4 hover:bg-white/[0.02] transition-colors cursor-pointer group flex items-center gap-4"
                    on:click={() => loadFromHistory(entry)}
                    on:keypress={(e) => e.key === 'Enter' && loadFromHistory(entry)}
                    role="button"
                    tabindex="0"
                    style="animation-delay: {i * 30}ms"
                    in:fly={{ x: -20, duration: 300, delay: i * 30 }}
                  >
                    <!-- Selection checkbox -->
                    <button
                      on:click|stopPropagation={() => toggleEntrySelection(entry.id)}
                      class="p-1 rounded-lg hover:bg-white/5 transition-colors"
                    >
                      <div class="w-5 h-5 rounded border-2 flex items-center justify-center transition-colors {$selectedEntries.has(entry.id) ? 'border-cyan-400 bg-cyan-400/20' : 'border-slate-600'}">
                        {#if $selectedEntries.has(entry.id)}
                          <Check class="w-3 h-3 text-cyan-400" />
                        {/if}
                      </div>
                    </button>
                    
                    <!-- Status indicator -->
                    <div class="w-10 h-10 rounded-xl flex items-center justify-center flex-shrink-0 {entry.result.sec.matched && entry.result.sec.action === 'allow' ? 'bg-emerald-500/10' : 'bg-red-500/10'}">
                      {#if entry.result.sec.matched && entry.result.sec.action === 'allow'}
                        <CheckCircle class="w-5 h-5 text-emerald-400" />
                      {:else}
                        <XCircle class="w-5 h-5 text-red-400" />
                      {/if}
                    </div>
                    
                    <!-- Content -->
                    <div class="flex-1 min-w-0">
                      <div class="flex items-center gap-2 mb-1">
                        <span class="font-mono text-sm text-white">{entry.hint.src_ip}</span>
                        <ArrowRight class="w-3 h-3 text-slate-600" />
                        <span class="font-mono text-sm text-white">{entry.hint.dst_ip}</span>
                        {#if entry.hint.dport}
                          <span class="text-xs text-slate-500">:{entry.hint.dport}</span>
                        {/if}
                      </div>
                      <div class="flex items-center gap-2 text-xs text-slate-500">
                        <span>{entry.hint.proto}</span>
                        {#if entry.result.post}
                          <span>•</span>
                          <span class="text-cyan-400/70">{entry.result.post.from_zone}</span>
                          <ArrowRight class="w-3 h-3" />
                          <span class="text-violet-400/70">{entry.result.post.to_zone}</span>
                        {/if}
                        <span>•</span>
                        <span>{formatRelativeTime(entry.timestamp)}</span>
                        <span>•</span>
                        <span class="font-mono">{entry.duration}ms</span>
                      </div>
                      {#if entry.result.nat.matched}
                        <div class="mt-1 text-xs text-cyan-400/70">
                          NAT: {entry.result.nat.rule_name}
                        </div>
                      {/if}
                    </div>
                    
                    <!-- Actions -->
                    <div class="flex items-center gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                      <button 
                        on:click|stopPropagation={() => natEnumerationService.toggleFavorite(entry.id)}
                        class="p-2 hover:bg-white/5 rounded-lg transition-colors"
                        title="Toggle Favorite"
                      >
                        <Star class="w-4 h-4 {entry.isFavorite ? 'text-amber-400 fill-amber-400' : 'text-slate-500'}" />
                      </button>
                      <button 
                        on:click|stopPropagation={() => natEnumerationService.deleteEntry(entry.id)}
                        class="p-2 hover:bg-red-500/10 text-slate-500 hover:text-red-400 rounded-lg transition-colors"
                        title="Delete Entry"
                      >
                        <Trash2 class="w-4 h-4" />
                      </button>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>

      {:else if activeTab === 'analytics'}
        <!-- Analytics Panel -->
        <div 
          class="space-y-6"
          in:fly={{ x: 20, duration: 400, easing: quintOut }}
        >
          {#if $analytics}
            <div class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-6">
              <!-- Top Protocols -->
              <div class="glass-panel p-6">
                <h3 class="text-lg font-bold text-white mb-4 flex items-center gap-2">
                  <Activity class="w-5 h-5 text-cyan-400" />
                  Top Protocols
                </h3>
                <div class="space-y-4">
                  {#each $analytics.topProtocols as proto, i}
                    <div class="space-y-2" style="animation-delay: {i * 100}ms">
                      <div class="flex items-center justify-between">
                        <span class="text-sm text-white font-medium">{proto.proto}</span>
                        <span class="text-xs text-slate-500 font-mono">{proto.count}</span>
                      </div>
                      <div class="h-2 bg-slate-800 rounded-full overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-cyan-500 to-cyan-400 rounded-full transition-all duration-1000"
                          style="width: {(proto.count / $analytics.totalEnumerations) * 100}%"
                        ></div>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>

              <!-- Top Ports -->
              <div class="glass-panel p-6">
                <h3 class="text-lg font-bold text-white mb-4 flex items-center gap-2">
                  <Server class="w-5 h-5 text-violet-400" />
                  Top Ports
                </h3>
                <div class="space-y-4">
                  {#each $analytics.topPorts.slice(0, 5) as port, i}
                    <div class="space-y-2" style="animation-delay: {i * 100}ms">
                      <div class="flex items-center justify-between">
                        <span class="text-sm text-white font-mono">{port.port}</span>
                        <span class="text-xs text-slate-500 font-mono">{port.count}</span>
                      </div>
                      <div class="h-2 bg-slate-800 rounded-full overflow-hidden">
                        <div 
                          class="h-full bg-gradient-to-r from-violet-500 to-violet-400 rounded-full transition-all duration-1000"
                          style="width: {(port.count / $analytics.totalEnumerations) * 100}%"
                        ></div>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>

              <!-- Match Rates -->
              <div class="glass-panel p-6">
                <h3 class="text-lg font-bold text-white mb-4 flex items-center gap-2">
                  <TrendingUp class="w-5 h-5 text-emerald-400" />
                  Match Rates
                </h3>
                <div class="space-y-6">
                  <div class="space-y-2">
                    <div class="flex items-center justify-between">
                      <span class="text-sm text-slate-400">NAT Match Rate</span>
                      <span class="text-sm text-cyan-400 font-bold">{$analytics.matchRates.nat.toFixed(1)}%</span>
                    </div>
                    <div class="h-3 bg-slate-800 rounded-full overflow-hidden">
                      <div 
                        class="h-full bg-gradient-to-r from-cyan-600 to-cyan-400 rounded-full transition-all duration-1000"
                        style="width: {$analytics.matchRates.nat}%"
                      ></div>
                    </div>
                  </div>
                  <div class="space-y-2">
                    <div class="flex items-center justify-between">
                      <span class="text-sm text-slate-400">Security Match Rate</span>
                      <span class="text-sm text-violet-400 font-bold">{$analytics.matchRates.security.toFixed(1)}%</span>
                    </div>
                    <div class="h-3 bg-slate-800 rounded-full overflow-hidden">
                      <div 
                        class="h-full bg-gradient-to-r from-violet-600 to-violet-400 rounded-full transition-all duration-1000"
                        style="width: {$analytics.matchRates.security}%"
                      ></div>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- Activity Chart -->
            <div class="glass-panel p-6">
              <h3 class="text-lg font-bold text-white mb-6 flex items-center gap-2">
                <BarChart3 class="w-5 h-5 text-amber-400" />
                Activity Over Time (Last 7 Days)
              </h3>
              <div class="h-48 flex items-end justify-between gap-2">
                {#each $analytics.timeSeriesData as day, i}
                  <div class="flex-1 flex flex-col items-center gap-2">
                    <div 
                      class="w-full bg-gradient-to-t from-cyan-600 to-violet-500 rounded-t-lg transition-all duration-500 hover:opacity-80 cursor-pointer relative group"
                      style="height: {Math.max(day.count * 10, 4)}px; animation-delay: {i * 100}ms"
                    >
                      <!-- Tooltip -->
                      <div class="absolute bottom-full left-1/2 -translate-x-1/2 mb-2 px-2 py-1 bg-slate-800 rounded text-xs text-white opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap">
                        {day.count} enumerations
                      </div>
                    </div>
                    <span class="text-xs text-slate-500">
                      {new Date(day.date).toLocaleDateString('en', { weekday: 'short' })}
                    </span>
                  </div>
                {/each}
              </div>
            </div>
          {:else}
            <div class="glass-panel p-12 text-center">
              <BarChart3 class="w-12 h-12 text-slate-700 mx-auto mb-4" />
              <p class="text-slate-500">No analytics data available yet</p>
              <p class="text-sm text-slate-600 mt-1">Run some enumerations to see analytics</p>
            </div>
          {/if}
        </div>
      {/if}
    {/if}
  </div>
</div>

<!-- Help Modal -->
{#if showHelp}
  <div 
    class="fixed inset-0 bg-black/80 backdrop-blur-sm z-50 flex items-center justify-center p-4"
    on:click={() => showHelp = false}
    on:keypress={(e) => e.key === 'Escape' && (showHelp = false)}
    role="dialog"
    aria-modal="true"
    transition:fade={{ duration: 200 }}
  >
    <div 
      class="glass-panel max-w-lg w-full max-h-[80vh] overflow-hidden"
      on:click|stopPropagation
      on:keypress|stopPropagation
      role="presentation"
      transition:fly={{ y: 30, duration: 400, easing: backOut }}
    >
      <div class="p-6 border-b border-white/5 flex items-center justify-between">
        <h2 class="text-xl font-bold text-white flex items-center gap-2">
          <HelpCircle class="w-5 h-5 text-cyan-400" />
          Help & Shortcuts
        </h2>
        <button 
          on:click={() => showHelp = false}
          class="p-2 hover:bg-white/5 rounded-lg transition-colors"
        >
          <X class="w-5 h-5" />
        </button>
      </div>
      
      <div class="p-6 space-y-6 overflow-y-auto max-h-[60vh]">
        <div>
          <h3 class="font-semibold text-white mb-4">Keyboard Shortcuts</h3>
          <div class="space-y-2">
            {#each [
              { label: 'Run Enumeration', keys: ['⌘', '↵'] },
              { label: 'Focus Search', keys: ['⌘', 'K'] },
              { label: 'Close Modals', keys: ['Esc'] },
              { label: 'Switch to Form', keys: ['Alt', '1'] },
              { label: 'Switch to History', keys: ['Alt', '2'] },
              { label: 'Switch to Analytics', keys: ['Alt', '3'] }
            ] as shortcut, i}
              <div 
                class="flex items-center justify-between p-3 bg-slate-800/50 rounded-xl"
                style="animation-delay: {i * 50}ms"
              >
                <span class="text-sm text-slate-300">{shortcut.label}</span>
                <div class="flex gap-1">
                  {#each shortcut.keys as key}
                    <kbd class="px-2 py-1 text-xs bg-slate-700 rounded font-mono text-slate-300">{key}</kbd>
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        </div>
        
        <div>
          <h3 class="font-semibold text-white mb-4">Quick Tips</h3>
          <ul class="space-y-3 text-sm text-slate-400">
            {#each [
              'Use the Application and Services fields to search for common traffic patterns',
              'Click on history entries to re-run with the same parameters',
              'Select multiple history entries to compare results side-by-side',
              'Export results as JSON, CSV, or Markdown for documentation',
              'Star important enumerations to easily find them later'
            ] as tip, i}
              <li class="flex items-start gap-3">
                <CheckCircle class="w-4 h-4 text-emerald-400 mt-0.5 flex-shrink-0" />
                <span>{tip}</span>
              </li>
            {/each}
          </ul>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  /* Font imports */
  :global(body) {
    font-family: 'Plus Jakarta Sans', system-ui, sans-serif;
  }

  /* Custom scrollbar */
  :global(::-webkit-scrollbar) {
    width: 8px;
    height: 8px;
  }
  
  :global(::-webkit-scrollbar-track) {
    background: transparent;
  }
  
  :global(::-webkit-scrollbar-thumb) {
    background: rgba(100, 116, 139, 0.3);
    border-radius: 4px;
  }
  
  :global(::-webkit-scrollbar-thumb:hover) {
    background: rgba(100, 116, 139, 0.5);
  }

  /* Glass panel base */
  .glass-panel {
    background: linear-gradient(135deg, rgba(15, 23, 42, 0.9) 0%, rgba(15, 23, 42, 0.7) 100%);
    backdrop-filter: blur(20px);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: 1.5rem;
    box-shadow: 
      0 4px 6px -1px rgba(0, 0, 0, 0.3),
      0 2px 4px -1px rgba(0, 0, 0, 0.2),
      inset 0 1px 0 rgba(255, 255, 255, 0.05);
  }

  /* Stat card */
  .stat-card {
    @apply glass-panel p-4 transition-all duration-300;
    animation: fade-slide-up 0.5s ease-out forwards;
    opacity: 0;
  }

  .stat-card:hover {
    transform: translateY(-2px);
    box-shadow: 
      0 8px 16px -4px rgba(0, 0, 0, 0.4),
      0 4px 8px -2px rgba(0, 0, 0, 0.3),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
  }

  /* Result card */
  .result-card {
    @apply glass-panel overflow-hidden;
    animation: fade-slide-up 0.4s ease-out forwards;
  }

  /* Button base - glass */
  .btn-glass {
    @apply relative rounded-xl text-slate-300 transition-all duration-300;
    background: rgba(30, 41, 59, 0.5);
    border: 1px solid rgba(255, 255, 255, 0.05);
    backdrop-filter: blur(10px);
  }

  .btn-glass:hover {
    background: rgba(30, 41, 59, 0.8);
    border-color: rgba(6, 182, 212, 0.3);
    color: white;
  }

  .btn-active {
    background: rgba(6, 182, 212, 0.1);
    border-color: rgba(6, 182, 212, 0.3);
    color: rgb(6, 182, 212);
  }

  /* Input field */
  .input-field {
    @apply w-full px-4 py-3 rounded-xl text-white transition-all duration-300;
    background: rgba(15, 23, 42, 0.6);
    border: 1px solid rgba(255, 255, 255, 0.05);
  }

  .input-field:hover {
    border-color: rgba(255, 255, 255, 0.1);
  }

  .input-field:focus {
    outline: none;
    border-color: rgba(6, 182, 212, 0.5);
    box-shadow: 0 0 0 3px rgba(6, 182, 212, 0.1);
  }

  .input-field::placeholder {
    color: rgba(100, 116, 139, 0.6);
  }

  /* Select dropdown */
  select.input-field {
    appearance: none;
    cursor: pointer;
  }

  select.input-field option {
    background: rgb(15, 23, 42);
    color: white;
    padding: 0.5rem;
  }

  /* Scope button */
  .scope-btn {
    @apply relative p-4 rounded-xl transition-all duration-300 border;
    background: rgba(15, 23, 42, 0.4);
    border-color: rgba(255, 255, 255, 0.05);
  }

  .scope-btn:hover:not(.scope-btn-active) {
    background: rgba(15, 23, 42, 0.6);
    border-color: rgba(255, 255, 255, 0.1);
  }

  .scope-btn-active {
    background: rgba(6, 182, 212, 0.1);
    border-color: rgba(6, 182, 212, 0.3);
  }

  /* Protocol button */
  .protocol-btn {
    @apply relative p-4 rounded-xl transition-all duration-300 border overflow-hidden;
    background: rgba(15, 23, 42, 0.4);
    border-color: rgba(255, 255, 255, 0.05);
  }

  .protocol-btn:hover:not(.protocol-btn-active) {
    background: rgba(15, 23, 42, 0.6);
    border-color: rgba(255, 255, 255, 0.1);
  }

  .protocol-btn-active {
    border-color: rgba(255, 255, 255, 0.2);
  }

  /* Execute button */
  .execute-btn {
    @apply py-4 px-6 rounded-xl text-white font-bold transition-all duration-300;
    box-shadow: 
      0 4px 15px rgba(6, 182, 212, 0.3),
      0 0 30px rgba(6, 182, 212, 0.1);
  }

  .execute-btn:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 
      0 8px 25px rgba(6, 182, 212, 0.4),
      0 0 50px rgba(6, 182, 212, 0.2);
  }

  .execute-btn:active:not(:disabled) {
    transform: translateY(0);
  }

  .execute-btn:disabled {
    opacity: 0.7;
    cursor: not-allowed;
  }

  /* Animations */
  @keyframes fade-slide-up {
    from {
      opacity: 0;
      transform: translateY(20px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @keyframes gradient-x {
    0%, 100% {
      background-position: 0% 50%;
    }
    50% {
      background-position: 100% 50%;
    }
  }

  .animate-gradient-x {
    animation: gradient-x 3s ease infinite;
  }

  @keyframes spin-slow {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  .animate-spin-slow {
    animation: spin-slow 20s linear infinite;
  }

  @keyframes spin-reverse {
    from {
      transform: rotate(360deg);
    }
    to {
      transform: rotate(0deg);
    }
  }

  .animate-spin-reverse {
    animation: spin-reverse 15s linear infinite;
  }

  @keyframes ripple {
    0% {
      transform: translate(-50%, -50%) scale(0);
      opacity: 1;
    }
    100% {
      transform: translate(-50%, -50%) scale(40);
      opacity: 0;
    }
  }

  .animate-ripple {
    animation: ripple 0.6s ease-out forwards;
  }

  @keyframes shake {
    0%, 100% { transform: translateX(0); }
    10%, 30%, 50%, 70%, 90% { transform: translateX(-4px); }
    20%, 40%, 60%, 80% { transform: translateX(4px); }
  }

  .animate-shake {
    animation: shake 0.5s ease-in-out;
  }

  @keyframes pulse-expand {
    0% {
      transform: translate(-50%, -50%) scale(0);
      opacity: 1;
    }
    100% {
      transform: translate(-50%, -50%) scale(1);
      opacity: 0;
    }
  }

  @keyframes flow-pulse {
    0%, 100% {
      opacity: 1;
    }
    50% {
      opacity: 0.5;
    }
  }

  @keyframes border-shimmer {
    0% {
      transform: translateX(-100%);
    }
    100% {
      transform: translateX(100%);
    }
  }
</style>