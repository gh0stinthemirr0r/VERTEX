/**
 * Policy Enumeration Service - Enterprise Edition
 * 
 * A comprehensive, production-grade policy path analysis service with advanced
 * features including batch processing, comparison analysis, export capabilities,
 * caching, real-time updates, and comprehensive analytics.
 * 
 * @version 2.0.0
 * @author PA CNTRL Engineering
 */

import { writable, derived, get } from 'svelte/store';
import { apiCall, apiClient, isTauri } from '$lib/api/client';
import { invoke } from '@tauri-apps/api/core';
import type { 
  PacketHint, 
  NatEnumerationResult, 
  NatPreset,
  Proto,
  ExtendedPacketHint,
  EnumerationHistoryEntry,
  BatchEnumerationRequest,
  ComparisonResult,
  ComparisonDifference,
  ComparisonSummary,
  EnumerationAnalytics,
  EnumerationTemplate,
  EnumerationFilter,
  ExportConfig,
  EnumerationStatus,
  EnumerationProgressStatus
} from '$lib/types/nat_enumeration';
import { notificationService } from './notifications';
import { filterHistory, calculateStatistics } from '$lib/utils/nat_enumeration';

// ============================================================================
// STORES
// ============================================================================

// Core state stores
export const natEnumerationResult = writable<NatEnumerationResult | null>(null);
export const isEnumerating = writable<boolean>(false);
export const enumerationHistory = writable<EnumerationHistoryEntry[]>([]);

// Advanced feature stores
export const enumerationStatus = writable<EnumerationProgressStatus>({
  isActive: false,
  stage: 'idle',
  stageProgress: 0
});
export const batchRequests = writable<BatchEnumerationRequest[]>([]);
export const comparisonResults = writable<ComparisonResult[]>([]);
export const templates = writable<EnumerationTemplate[]>([]);
export const analytics = writable<EnumerationAnalytics | null>(null);
export const activeFilters = writable<EnumerationFilter>({});
export const selectedEntries = writable<Set<string>>(new Set());
export const comparisonMode = writable<boolean>(false);
export const viewMode = writable<'grid' | 'list' | 'timeline'>('list');

// Derived stores
export const filteredHistory = derived(
  [enumerationHistory, activeFilters],
  ([$history, $filters]) => filterHistory($history, $filters)
);

export const favoriteEntries = derived(
  enumerationHistory,
  ($history) => $history.filter(e => e.isFavorite)
);

export const recentErrors = derived(
  enumerationHistory,
  ($history) => $history.filter(e => e.status === 'error').slice(0, 10)
);

export const statisticsSummary = derived(
  enumerationHistory,
  ($history) => calculateStatistics($history)
);

// ============================================================================
// CACHE MANAGEMENT
// ============================================================================

class EnumerationCache {
  private cache = new Map<string, { result: NatEnumerationResult; timestamp: number }>();
  private maxSize = 100;
  private ttlMs = 5 * 60 * 1000; // 5 minutes

  private generateKey(hint: PacketHint): string {
    return JSON.stringify({
      device_id: hint.device_id,
      scope: hint.scope,
      from_zone: hint.from_zone,
      to_zone: hint.to_zone,
      src_ip: hint.src_ip,
      dst_ip: hint.dst_ip,
      proto: hint.proto,
      dport: hint.dport,
      vr_hint: hint.vr_hint,
      app: hint.app
    });
  }

  get(hint: PacketHint): NatEnumerationResult | null {
    const key = this.generateKey(hint);
    const cached = this.cache.get(key);
    
    if (!cached) return null;
    
    if (Date.now() - cached.timestamp > this.ttlMs) {
      this.cache.delete(key);
      return null;
    }
    
    return cached.result;
  }

  set(hint: PacketHint, result: NatEnumerationResult): void {
    const key = this.generateKey(hint);
    
    // Evict oldest entries if cache is full
    if (this.cache.size >= this.maxSize) {
      const oldestKey = this.cache.keys().next().value;
      if (oldestKey) this.cache.delete(oldestKey);
    }
    
    this.cache.set(key, { result, timestamp: Date.now() });
  }

  invalidate(hint?: PacketHint): void {
    if (hint) {
      this.cache.delete(this.generateKey(hint));
    } else {
      this.cache.clear();
    }
  }

  getStats(): { size: number; hitRate: number } {
    return {
      size: this.cache.size,
      hitRate: 0 // Would track hits/misses in production
    };
  }
}

const enumerationCache = new EnumerationCache();

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

function generateId(): string {
  return `enum-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

async function callApi<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) {
    return invoke<T>(command, args);
  } else {
    if (command === 'enumerate_nat_path') {
      const restEndpoint = '/api/pa/nat-enumeration/enumerate';
      // Extract deviceGroup from args and add as query parameter
      const deviceGroup = args?.deviceGroup as string | undefined;
      const body = { ...args };
      delete body.deviceGroup;
      
      if (deviceGroup) {
        const url = `${restEndpoint}?deviceGroup=${encodeURIComponent(deviceGroup)}`;
        return apiClient.post<T>(url, body);
      }
      return apiClient.post<T>(restEndpoint, body);
    }
    return apiCall<T>(command, args);
  }
}

// ============================================================================
// MAIN SERVICE
// ============================================================================

export const natEnumerationService = {
  // -------------------------------------------------------------------------
  // Core Enumeration
  // -------------------------------------------------------------------------
  
  /**
   * Enumerate NAT path for a given packet hint
   */
  async enumerateNatPath(
    hint: PacketHint,
    options: { useCache?: boolean; silent?: boolean; deviceGroup?: string } = {}
  ): Promise<NatEnumerationResult> {
    const { useCache = true, silent = false, deviceGroup } = options;
    const startTime = Date.now();
    
    // Check cache first
    if (useCache) {
      const cached = enumerationCache.get(hint);
      if (cached) {
        if (!silent) {
          notificationService.info('Result from cache - Using cached enumeration result');
        }
        natEnumerationResult.set(cached);
        return cached;
      }
    }
    
    isEnumerating.set(true);
    enumerationStatus.set({
      isActive: true,
      currentHint: hint,
      stage: 'validating',
      stageProgress: 0,
      startTime
    });
    
    try {
      // Simulate stage progression for better UX
      await this.updateStage('nat-lookup', 25);
      
      // Build request with deviceGroup if provided
      const requestBody: any = { ...hint };
      if (deviceGroup) {
        requestBody.deviceGroup = deviceGroup;
      }
      const result = await callApi<NatEnumerationResult>('enumerate_nat_path', requestBody);
      
      await this.updateStage('routing', 50);
      await this.updateStage('security-check', 75);
      await this.updateStage('complete', 100);
      
      // Cache the result
      enumerationCache.set(hint, result);
      
      // Update stores
      natEnumerationResult.set(result);
      
      // Add to history
      const historyEntry: EnumerationHistoryEntry = {
        id: generateId(),
        hint: hint as ExtendedPacketHint,
        result,
        timestamp: new Date().toISOString(),
        duration: result.duration_ms,
        status: result.sec.matched && result.sec.action === 'allow' ? 'success' : 
                result.notes.length > 0 ? 'warning' : 'success'
      };
      
      enumerationHistory.update(history => [historyEntry, ...history.slice(0, 99)]);
      
      if (!silent) {
        const statusIcon = historyEntry.status === 'success' ? '✓' : '⚠';
        notificationService.success(
          `Policy Enumeration Complete ${statusIcon} - Analysis completed in ${this.formatDuration(result.duration_ms)}`
        );
      }
      
      return result;
    } catch (error) {
      const errorMsg = error instanceof Error ? error.message : 'Unknown error';
      
      // Add error entry to history
      const errorEntry: EnumerationHistoryEntry = {
        id: generateId(),
        hint: hint as ExtendedPacketHint,
        result: this.createEmptyResult(errorMsg),
        timestamp: new Date().toISOString(),
        duration: Date.now() - startTime,
        status: 'error',
        notes: errorMsg
      };
      
      enumerationHistory.update(history => [errorEntry, ...history.slice(0, 99)]);
      
      if (!silent) {
        notificationService.error(`Policy Enumeration Failed - ${errorMsg}`);
      }
      
      throw error;
    } finally {
      isEnumerating.set(false);
      enumerationStatus.set({
        isActive: false,
        stage: 'idle',
        stageProgress: 0
      });
    }
  },

  /**
   * Update enumeration stage for progress indication
   */
  async updateStage(
    stage: EnumerationProgressStatus['stage'],
    progress: number
  ): Promise<void> {
    enumerationStatus.update(s => ({
      ...s,
      stage,
      stageProgress: progress
    }));
    // Small delay for visual feedback
    await new Promise(resolve => setTimeout(resolve, 50));
  },

  /**
   * Create empty result for error cases
   */
  createEmptyResult(errorMessage: string): NatEnumerationResult {
    return {
      nat: {
        matched: false,
        rule_scope: '',
        why: [errorMessage]
      },
      sec: {
        matched: false,
        why: [errorMessage]
      },
      notes: [errorMessage],
      duration_ms: 0
    };
  },

  // -------------------------------------------------------------------------
  // Batch Enumeration
  // -------------------------------------------------------------------------

  /**
   * Enumerate multiple packets in batch
   */
  async enumerateBatch(
    hints: ExtendedPacketHint[],
    options: { concurrency?: number; stopOnError?: boolean } = {}
  ): Promise<BatchEnumerationRequest> {
    const { concurrency = 3, stopOnError = false } = options;
    
    const batchRequest: BatchEnumerationRequest = {
      id: generateId(),
      hints,
      status: 'pending',
      progress: 0,
      results: new Map(),
      errors: new Map()
    };
    
    batchRequests.update(requests => [...requests, batchRequest]);
    
    try {
      batchRequest.status = 'running';
      batchRequest.startedAt = new Date().toISOString();
      this.updateBatchRequest(batchRequest);
      
      // Process in chunks for controlled concurrency
      const chunks: ExtendedPacketHint[][] = [];
      for (let i = 0; i < hints.length; i += concurrency) {
        chunks.push(hints.slice(i, i + concurrency));
      }
      
      let processed = 0;
      
      for (const chunk of chunks) {
        const currentStatus = get(batchRequests).find(b => b.id === batchRequest.id)?.status;
        if (currentStatus === 'cancelled') break;
        
        const promises = chunk.map(async (hint, idx) => {
          const hintKey = `${hints.indexOf(hint)}`;
          try {
            const result = await this.enumerateNatPath(hint as PacketHint, { silent: true });
            batchRequest.results.set(hintKey, result);
          } catch (error) {
            const errorMsg = error instanceof Error ? error.message : 'Unknown error';
            batchRequest.errors.set(hintKey, errorMsg);
            if (stopOnError) throw error;
          }
        });
        
        await Promise.all(promises);
        processed += chunk.length;
        batchRequest.progress = (processed / hints.length) * 100;
        this.updateBatchRequest(batchRequest);
      }
      
      batchRequest.status = batchRequest.errors.size > 0 ? 'completed' : 'completed';
      batchRequest.completedAt = new Date().toISOString();
      
      notificationService.success(
        `Batch Enumeration Complete - Processed ${hints.length} packets. ${batchRequest.errors.size} errors.`
      );
    } catch (error) {
      batchRequest.status = 'failed';
      batchRequest.completedAt = new Date().toISOString();
      
      notificationService.error(
        `Batch Enumeration Failed - ${error instanceof Error ? error.message : 'Unknown error'}`
      );
    }
    
    this.updateBatchRequest(batchRequest);
    return batchRequest;
  },

  /**
   * Cancel a running batch request
   */
  cancelBatch(batchId: string): void {
    batchRequests.update(requests => 
      requests.map(r => 
        r.id === batchId ? { ...r, status: 'cancelled' as const } : r
      )
    );
  },

  /**
   * Update batch request in store
   */
  updateBatchRequest(request: BatchEnumerationRequest): void {
    batchRequests.update(requests =>
      requests.map(r => r.id === request.id ? { ...request } : r)
    );
  },

  // -------------------------------------------------------------------------
  // Comparison Analysis
  // -------------------------------------------------------------------------

  /**
   * Compare multiple enumeration results
   */
  compareEnumerations(entryIds: string[]): ComparisonResult | null {
    const history = get(enumerationHistory);
    const entries = entryIds
      .map(id => history.find(e => e.id === id))
      .filter((e): e is EnumerationHistoryEntry => e !== undefined);
    
    if (entries.length < 2) {
      notificationService.warning(
        'Comparison Failed - At least 2 entries are required for comparison'
      );
      return null;
    }
    
    const differences: ComparisonDifference[] = [];
    
    // Compare each pair
    for (let i = 0; i < entries.length - 1; i++) {
      for (let j = i + 1; j < entries.length; j++) {
        differences.push(...this.findDifferences(entries[i], entries[j], i, j));
      }
    }
    
    const summary: ComparisonSummary = {
      totalDifferences: differences.length,
      criticalDifferences: differences.filter(d => d.severity === 'critical').length,
      warningDifferences: differences.filter(d => d.severity === 'warning').length,
      infoDifferences: differences.filter(d => d.severity === 'info').length,
      natMatchDifferences: differences.filter(d => d.path.includes('nat')).length,
      securityMatchDifferences: differences.filter(d => d.path.includes('sec')).length,
      routingDifferences: differences.filter(d => d.path.includes('post') || d.path.includes('routing')).length
    };
    
    const result: ComparisonResult = {
      id: generateId(),
      timestamp: new Date().toISOString(),
      entries,
      differences,
      summary
    };
    
    comparisonResults.update(results => [result, ...results.slice(0, 19)]);
    
    return result;
  },

  /**
   * Find differences between two entries
   */
  findDifferences(
    entry1: EnumerationHistoryEntry,
    entry2: EnumerationHistoryEntry,
    idx1: number,
    idx2: number
  ): ComparisonDifference[] {
    const differences: ComparisonDifference[] = [];
    
    // NAT match difference
    if (entry1.result.nat.matched !== entry2.result.nat.matched) {
      differences.push({
        field: 'NAT Match',
        path: 'nat.matched',
        entryIndex1: idx1,
        entryIndex2: idx2,
        value1: entry1.result.nat.matched,
        value2: entry2.result.nat.matched,
        severity: 'critical',
        description: `NAT match status differs: ${entry1.result.nat.matched ? 'Matched' : 'No Match'} vs ${entry2.result.nat.matched ? 'Matched' : 'No Match'}`
      });
    }
    
    // NAT rule difference
    if (entry1.result.nat.rule_name !== entry2.result.nat.rule_name) {
      differences.push({
        field: 'NAT Rule',
        path: 'nat.rule_name',
        entryIndex1: idx1,
        entryIndex2: idx2,
        value1: entry1.result.nat.rule_name,
        value2: entry2.result.nat.rule_name,
        severity: 'warning',
        description: `Different NAT rules: ${entry1.result.nat.rule_name || 'None'} vs ${entry2.result.nat.rule_name || 'None'}`
      });
    }
    
    // Security match difference
    if (entry1.result.sec.matched !== entry2.result.sec.matched) {
      differences.push({
        field: 'Security Match',
        path: 'sec.matched',
        entryIndex1: idx1,
        entryIndex2: idx2,
        value1: entry1.result.sec.matched,
        value2: entry2.result.sec.matched,
        severity: 'critical',
        description: `Security match status differs`
      });
    }
    
    // Security action difference
    if (entry1.result.sec.action !== entry2.result.sec.action) {
      differences.push({
        field: 'Security Action',
        path: 'sec.action',
        entryIndex1: idx1,
        entryIndex2: idx2,
        value1: entry1.result.sec.action,
        value2: entry2.result.sec.action,
        severity: 'critical',
        description: `Different security actions: ${entry1.result.sec.action?.toUpperCase() || 'DENY'} vs ${entry2.result.sec.action?.toUpperCase() || 'DENY'}`
      });
    }
    
    // Post-NAT routing differences
    if (entry1.result.post && entry2.result.post) {
      if (entry1.result.post.to_zone !== entry2.result.post.to_zone) {
        differences.push({
          field: 'Destination Zone',
          path: 'post.to_zone',
          entryIndex1: idx1,
          entryIndex2: idx2,
          value1: entry1.result.post.to_zone,
          value2: entry2.result.post.to_zone,
          severity: 'warning',
          description: `Different destination zones`
        });
      }
      
      if (entry1.result.post.egress_iface !== entry2.result.post.egress_iface) {
        differences.push({
          field: 'Egress Interface',
          path: 'post.egress_iface',
          entryIndex1: idx1,
          entryIndex2: idx2,
          value1: entry1.result.post.egress_iface,
          value2: entry2.result.post.egress_iface,
          severity: 'info',
          description: `Different egress interfaces`
        });
      }
    }
    
    return differences;
  },

  // -------------------------------------------------------------------------
  // Templates & Presets
  // -------------------------------------------------------------------------

  /**
   * Get available NAT presets (enhanced with categories)
   */
  async getNatPresets(): Promise<NatPreset[]> {
    try {
      const presets = await callApi<NatPreset[]>('get_nat_presets');
      if (presets && presets.length > 0) return presets;
    } catch (error) {
      console.warn('Failed to load presets from backend, using defaults:', error);
    }
    
    return this.getDefaultPresets();
  },

  /**
   * Get default presets organized by category
   */
  getDefaultPresets(): NatPreset[] {
    return [
      // Web & Internet
      { name: 'HTTPS Web Traffic', proto: 'Tcp', dport: 443, description: 'Standard HTTPS web traffic (port 443)' },
      { name: 'HTTP Web Traffic', proto: 'Tcp', dport: 80, description: 'Standard HTTP web traffic (port 80)' },
      
      // DNS & Network Services
      { name: 'DNS Query', proto: 'Udp', dport: 53, description: 'DNS queries (UDP port 53)' },
      { name: 'NTP Time Sync', proto: 'Udp', dport: 123, description: 'NTP time synchronization (port 123)' },
      { name: 'Ping', proto: 'Icmp', dport: undefined, description: 'ICMP ping/echo requests' },
      { name: 'Traceroute', proto: 'Icmp', dport: undefined, description: 'ICMP traceroute path discovery' },
      { name: 'ICMP Ping', proto: 'Icmp', dport: undefined, description: 'ICMP ping/echo requests' },
      
      // Remote Access
      { name: 'SSH Remote Access', proto: 'Tcp', dport: 22, description: 'SSH remote access (port 22)' },
      { name: 'RDP Remote Desktop', proto: 'Tcp', dport: 3389, description: 'Remote Desktop Protocol (port 3389)' },
      { name: 'VNC Remote Desktop', proto: 'Tcp', dport: 5900, description: 'VNC remote desktop (port 5900)' },
      { name: 'Citrix ICA', proto: 'Tcp', dport: 1494, description: 'Citrix ICA protocol (port 1494)' },
      
      // File & Directory Services
      { name: 'SMB File Share', proto: 'Tcp', dport: 445, description: 'SMB file sharing (port 445)' },
      { name: 'LDAP Directory', proto: 'Tcp', dport: 389, description: 'LDAP directory services (port 389)' },
      { name: 'LDAPS Secure LDAP', proto: 'Tcp', dport: 636, description: 'LDAP over SSL (port 636)' },
      
      // Email
      { name: 'SMTP Email', proto: 'Tcp', dport: 25, description: 'SMTP email (port 25)' },
      { name: 'SMTPS Secure Email', proto: 'Tcp', dport: 465, description: 'SMTP over SSL (port 465)' },
      { name: 'IMAP Email', proto: 'Tcp', dport: 143, description: 'IMAP email retrieval (port 143)' },
      { name: 'IMAPS Secure IMAP', proto: 'Tcp', dport: 993, description: 'IMAP over SSL (port 993)' },
      
      // Authentication
      { name: 'Active Directory', proto: 'Tcp', dport: 389, description: 'Active Directory LDAP (port 389)' },
      { name: 'Kerberos', proto: 'Udp', dport: 88, description: 'Kerberos authentication (port 88)' },
      { name: 'RADIUS Authentication', proto: 'Udp', dport: 1812, description: 'RADIUS authentication (port 1812)' },
      
      // Databases
      { name: 'SQL Server', proto: 'Tcp', dport: 1433, description: 'Microsoft SQL Server (port 1433)' },
      { name: 'MySQL Database', proto: 'Tcp', dport: 3306, description: 'MySQL database (port 3306)' },
      { name: 'PostgreSQL Database', proto: 'Tcp', dport: 5432, description: 'PostgreSQL database (port 5432)' },
      { name: 'Oracle Database', proto: 'Tcp', dport: 1521, description: 'Oracle Database (port 1521)' },
      { name: 'MongoDB', proto: 'Tcp', dport: 27017, description: 'MongoDB database (port 27017)' },
      { name: 'Redis Cache', proto: 'Tcp', dport: 6379, description: 'Redis cache (port 6379)' },
      
      // Healthcare
      { name: 'DICOM', proto: 'Tcp', dport: 104, description: 'DICOM medical imaging (port 104)' },
      { name: 'HL7 MLLP', proto: 'Tcp', dport: 2575, description: 'HL7 MLLP healthcare messaging (port 2575)' },
      { name: 'PACS DICOM', proto: 'Tcp', dport: 11112, description: 'PACS DICOM storage (port 11112)' },
      { name: 'FHIR REST API', proto: 'Tcp', dport: 443, description: 'FHIR REST API over HTTPS (port 443)' },
      
      // Monitoring & Logging
      { name: 'SNMP Monitoring', proto: 'Udp', dport: 161, description: 'SNMP network monitoring (port 161)' },
      { name: 'Syslog', proto: 'Udp', dport: 514, description: 'Syslog logging (port 514)' },
      { name: 'Syslog TLS', proto: 'Tcp', dport: 6514, description: 'Syslog over TLS (port 6514)' },
      
      // Container & Orchestration
      { name: 'Kubernetes API', proto: 'Tcp', dport: 6443, description: 'Kubernetes API server (port 6443)' },
      { name: 'Docker Registry', proto: 'Tcp', dport: 5000, description: 'Docker Registry (port 5000)' },
      { name: 'etcd', proto: 'Tcp', dport: 2379, description: 'etcd key-value store (port 2379)' }
    ];
  },

  /**
   * Save a custom template
   */
  saveTemplate(template: Omit<EnumerationTemplate, 'id' | 'createdAt' | 'updatedAt'>): EnumerationTemplate {
    const now = new Date().toISOString();
    const newTemplate: EnumerationTemplate = {
      ...template,
      id: generateId(),
      createdAt: now,
      updatedAt: now
    };
    
    templates.update(t => [...t, newTemplate]);
    this.persistTemplates();
    
    notificationService.success(`Template Saved - Template "${template.name}" has been saved`);
    
    return newTemplate;
  },

  /**
   * Delete a template
   */
  deleteTemplate(templateId: string): void {
    templates.update(t => t.filter(template => template.id !== templateId));
    this.persistTemplates();
    notificationService.info('Template Deleted - The template has been removed');
  },

  /**
   * Persist templates to localStorage
   */
  persistTemplates(): void {
    if (typeof window !== 'undefined') {
      const currentTemplates = get(templates);
      localStorage.setItem('nat_enumeration_templates', JSON.stringify(currentTemplates));
    }
  },

  /**
   * Load templates from localStorage
   */
  loadTemplates(): void {
    if (typeof window !== 'undefined') {
      const stored = localStorage.getItem('nat_enumeration_templates');
      if (stored) {
        try {
          templates.set(JSON.parse(stored));
        } catch (e) {
          console.warn('Failed to parse stored templates:', e);
        }
      }
    }
  },

  /**
   * Apply a preset to a packet hint
   */
  applyPreset(preset: NatPreset, hint: Partial<PacketHint>): Partial<PacketHint> {
    return {
      ...hint,
      proto: preset.proto,
      dport: preset.dport
    };
  },

  // -------------------------------------------------------------------------
  // Validation
  // -------------------------------------------------------------------------

  /**
   * Validate packet hint with detailed feedback
   */
  validatePacketHint(hint: Partial<PacketHint>): { 
    valid: boolean; 
    errors: string[]; 
    warnings: string[];
    suggestions: string[];
  } {
    const errors: string[] = [];
    const warnings: string[] = [];
    const suggestions: string[] = [];

    // Required field validation
    if (!hint.device_id || hint.device_id <= 0) {
      errors.push('Device is required');
    }

    if (!hint.scope || (typeof hint.scope === 'string' && hint.scope.trim() === '')) {
      errors.push('Scope is required');
    }

    if (!hint.from_zone || (typeof hint.from_zone === 'string' && hint.from_zone.trim() === '')) {
      errors.push('From zone is required');
    }

    if (!hint.src_ip || (typeof hint.src_ip === 'string' && hint.src_ip.trim() === '')) {
      errors.push('Source IP is required');
    } else if (typeof hint.src_ip === 'string') {
      if (!this.isValidIP(hint.src_ip)) {
        errors.push('Source IP format is invalid');
      } else if (this.isPrivateIP(hint.src_ip) && hint.scope === 'post') {
        warnings.push('Using private source IP with post-NAT scope may not yield expected results');
      }
    }

    if (!hint.dst_ip || (typeof hint.dst_ip === 'string' && hint.dst_ip.trim() === '')) {
      errors.push('Destination IP is required');
    } else if (typeof hint.dst_ip === 'string') {
      if (!this.isValidIP(hint.dst_ip)) {
        errors.push('Destination IP format is invalid');
      }
    }

    if (!hint.proto) {
      errors.push('Protocol is required');
    }

    // Port validation
    if (hint.proto === 'Tcp' || hint.proto === 'Udp') {
      if (hint.dport !== undefined && hint.dport !== null) {
        if (hint.dport < 1 || hint.dport > 65535) {
          errors.push('Port must be between 1 and 65535');
        } else if (hint.dport < 1024) {
          suggestions.push(`Port ${hint.dport} is a well-known port. Ensure this is intended.`);
        }
      } else {
        suggestions.push('Consider specifying a destination port for more accurate analysis');
      }
    }

    // ICMP-specific validation
    if (hint.proto === 'Icmp' && hint.dport) {
      warnings.push('Destination port is not applicable for ICMP protocol');
    }

    return { 
      valid: errors.length === 0, 
      errors,
      warnings,
      suggestions
    };
  },

  /**
   * Validate IP address format (IPv4 and IPv6)
   */
  isValidIP(ip: string): boolean {
    // IPv4
    const ipv4Regex = /^((25[0-5]|(2[0-4]|1\d|[1-9]|)\d)\.?\b){4}$/;
    // IPv6 (simplified)
    const ipv6Regex = /^(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))$/;
    
    return ipv4Regex.test(ip) || ipv6Regex.test(ip);
  },

  /**
   * Check if IP is in private range
   */
  isPrivateIP(ip: string): boolean {
    const parts = ip.split('.').map(Number);
    if (parts.length !== 4) return false;
    
    // 10.0.0.0/8
    if (parts[0] === 10) return true;
    // 172.16.0.0/12
    if (parts[0] === 172 && parts[1] >= 16 && parts[1] <= 31) return true;
    // 192.168.0.0/16
    if (parts[0] === 192 && parts[1] === 168) return true;
    
    return false;
  },

  // -------------------------------------------------------------------------
  // Formatting & Display
  // -------------------------------------------------------------------------

  /**
   * Format protocol for display
   */
  formatProtocol(proto: Proto): string {
    if (typeof proto === 'string') {
      return proto.toUpperCase();
    }
    return `OTHER(${proto.Other})`;
  },

  /**
   * Format duration for display
   */
  formatDuration(ms: number): string {
    if (ms < 1000) return `${ms}ms`;
    if (ms < 60000) return `${(ms / 1000).toFixed(2)}s`;
    return `${Math.floor(ms / 60000)}m ${((ms % 60000) / 1000).toFixed(0)}s`;
  },

  /**
   * Get severity color class
   */
  getSeverityColor(severity: 'info' | 'warning' | 'critical' | 'success' | 'error'): string {
    const colors = {
      info: 'text-blue-400',
      warning: 'text-amber-400',
      critical: 'text-red-500',
      success: 'text-green-400',
      error: 'text-red-400'
    };
    return colors[severity] || 'text-ghost-muted';
  },

  /**
   * Get status badge configuration
   */
  getStatusBadge(status: 'success' | 'error' | 'warning'): { 
    color: string; 
    bgColor: string; 
    icon: string; 
    label: string 
  } {
    const badges = {
      success: { color: 'text-green-400', bgColor: 'bg-green-500/10', icon: 'CheckCircle', label: 'Success' },
      error: { color: 'text-red-400', bgColor: 'bg-red-500/10', icon: 'XCircle', label: 'Error' },
      warning: { color: 'text-amber-400', bgColor: 'bg-amber-500/10', icon: 'AlertTriangle', label: 'Warning' }
    };
    return badges[status];
  },

  // -------------------------------------------------------------------------
  // Export & Reporting
  // -------------------------------------------------------------------------

  /**
   * Generate comprehensive markdown report
   */
  generateMarkdownReport(hint: PacketHint, result: NatEnumerationResult): string {
    const timestamp = new Date().toLocaleString();
    const protocol = this.formatProtocol(hint.proto);
    const port = hint.dport ? `:${hint.dport}` : '';
    
    let markdown = `# Policy Enumeration Report\n\n`;
    markdown += `> Generated: ${timestamp}  \n`;
    markdown += `> Duration: ${this.formatDuration(result.duration_ms)}  \n`;
    markdown += `> Status: ${result.sec.matched && result.sec.action === 'allow' ? '✅ Allowed' : '❌ Denied'}\n\n`;
    markdown += `---\n\n`;

    // Executive Summary
    markdown += `## Executive Summary\n\n`;
    markdown += `| Aspect | Result |\n`;
    markdown += `|--------|--------|\n`;
    markdown += `| NAT Match | ${result.nat.matched ? `✅ ${result.nat.rule_name}` : '❌ No Match'} |\n`;
    markdown += `| Security Match | ${result.sec.matched ? `✅ ${result.sec.rule_name}` : '❌ No Match'} |\n`;
    markdown += `| Final Action | ${result.sec.action?.toUpperCase() || 'IMPLICIT DENY'} |\n`;
    if (result.post) {
      markdown += `| Egress Zone | ${result.post.to_zone} |\n`;
      markdown += `| Egress Interface | ${result.post.egress_iface} |\n`;
    }
    markdown += `\n`;

    // Input Packet Details
    markdown += `## Input Packet\n\n`;
    markdown += `| Field | Value |\n`;
    markdown += `|-------|-------|\n`;
    markdown += `| From Zone | \`${hint.from_zone}\` |\n`;
    if (hint.to_zone) markdown += `| To Zone (Hint) | \`${hint.to_zone}\` |\n`;
    markdown += `| Source IP | \`${hint.src_ip}\` |\n`;
    markdown += `| Destination | \`${hint.dst_ip}${port}\` |\n`;
    markdown += `| Protocol | ${protocol} |\n`;
    markdown += `| Scope | ${hint.scope.toUpperCase()} |\n`;
    if (hint.vr_hint) markdown += `| VR Hint | \`${hint.vr_hint}\` |\n`;
    if (hint.app) markdown += `| Application | \`${hint.app}\` |\n`;
    markdown += `\n`;

    // NAT Decision Section
    markdown += `## NAT Decision\n\n`;
    if (result.nat.matched) {
      markdown += `### ✅ Matched: \`${result.nat.rule_name}\`\n\n`;
      markdown += `- **Position:** ${result.nat.rule_pos}\n`;
      markdown += `- **Scope:** ${result.nat.rule_scope}\n`;
      if (result.nat.snat) markdown += `- **SNAT:** \`${result.nat.snat}\`\n`;
      if (result.nat.dnat) markdown += `- **DNAT:** \`${result.nat.dnat}\`\n`;
      if (result.nat.svc_xlate) markdown += `- **Service Translation:** port ${result.nat.svc_xlate}\n`;
      if (result.nat.to_interface) markdown += `- **To Interface:** \`${result.nat.to_interface}\`\n`;
    } else {
      markdown += `### ❌ No NAT Match\n\n`;
      markdown += `Traffic passes through unchanged.\n`;
    }
    markdown += `\n**Match Analysis:**\n`;
    result.nat.why.forEach(reason => {
      markdown += `- ${reason}\n`;
    });
    markdown += `\n`;

    // Post-NAT & Routing
    if (result.post) {
      markdown += `## Post-NAT Packet & Routing\n\n`;
      markdown += `| Field | Value |\n`;
      markdown += `|-------|-------|\n`;
      markdown += `| Path | \`${result.post.from_zone}\` → \`${result.post.to_zone}\` |\n`;
      markdown += `| Virtual Router | \`${result.post.vr}\` |\n`;
      markdown += `| Final Source | \`${result.post.src_ip}\` |\n`;
      markdown += `| Final Destination | \`${result.post.dst_ip}${result.post.dport ? `:${result.post.dport}` : ''}\` |\n`;
      markdown += `| Egress Interface | \`${result.post.egress_iface}\` |\n`;
      markdown += `\n`;
    }

    // Security Decision
    markdown += `## Security Policy\n\n`;
    if (result.sec.matched) {
      const actionEmoji = result.sec.action === 'allow' ? '✅' : '❌';
      markdown += `### ${actionEmoji} Matched: \`${result.sec.rule_name}\`\n\n`;
      markdown += `- **Position:** ${result.sec.rule_pos}\n`;
      markdown += `- **Action:** \`${result.sec.action?.toUpperCase()}\`\n`;
    } else {
      markdown += `### ❌ No Security Rule Match\n\n`;
      markdown += `Traffic is subject to implicit ${result.sec.action?.toUpperCase() || 'DENY'}.\n`;
    }
    markdown += `\n**Match Analysis:**\n`;
    result.sec.why.forEach(reason => {
      markdown += `- ${reason}\n`;
    });
    markdown += `\n`;

    // Notes & Warnings
    if (result.notes.length > 0) {
      markdown += `## ⚠️ Notes & Warnings\n\n`;
      result.notes.forEach(note => {
        markdown += `> ${note}\n\n`;
      });
    }

    markdown += `---\n\n`;
    markdown += `*Generated by PA CNTRL Policy Enumeration Engine v2.0*\n`;
    
    return markdown;
  },

  /**
   * Generate JSON export
   */
  generateJsonExport(entries: EnumerationHistoryEntry[]): string {
    return JSON.stringify({
      exportedAt: new Date().toISOString(),
      version: '2.0.0',
      totalEntries: entries.length,
      entries: entries.map(e => ({
        id: e.id,
        timestamp: e.timestamp,
        duration: e.duration,
        status: e.status,
        hint: e.hint,
        result: e.result,
        notes: e.notes,
        tags: e.tags
      }))
    }, null, 2);
  },

  /**
   * Generate CSV export
   */
  generateCsvExport(entries: EnumerationHistoryEntry[]): string {
    const headers = [
      'Timestamp',
      'Status',
      'Duration (ms)',
      'Source IP',
      'Destination IP',
      'Protocol',
      'Port',
      'From Zone',
      'NAT Matched',
      'NAT Rule',
      'SNAT',
      'DNAT',
      'Security Matched',
      'Security Rule',
      'Action',
      'To Zone',
      'Egress Interface',
      'Notes'
    ];
    
    const rows = entries.map(e => [
      e.timestamp,
      e.status,
      e.duration,
      e.hint.src_ip,
      e.hint.dst_ip,
      this.formatProtocol(e.hint.proto),
      e.hint.dport || '',
      e.hint.from_zone,
      e.result.nat.matched ? 'Yes' : 'No',
      e.result.nat.rule_name || '',
      e.result.nat.snat || '',
      e.result.nat.dnat || '',
      e.result.sec.matched ? 'Yes' : 'No',
      e.result.sec.rule_name || '',
      e.result.sec.action || 'deny',
      e.result.post?.to_zone || '',
      e.result.post?.egress_iface || '',
      e.result.notes.join('; ')
    ]);
    
    const csvContent = [
      headers.join(','),
      ...rows.map(row => row.map(cell => `"${String(cell).replace(/"/g, '""')}"`).join(','))
    ].join('\n');
    
    return csvContent;
  },

  /**
   * Copy markdown to clipboard
   */
  async copyMarkdownToClipboard(hint: PacketHint, result: NatEnumerationResult): Promise<void> {
    const markdown = this.generateMarkdownReport(hint, result);
    
    try {
      await navigator.clipboard.writeText(markdown);
      notificationService.success('Copied to Clipboard - Markdown report copied successfully');
    } catch (error) {
      console.error('Failed to copy to clipboard:', error);
      notificationService.error('Copy Failed - Could not copy to clipboard');
    }
  },

  /**
   * Download export file
   */
  downloadExport(content: string, filename: string, mimeType: string): void {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
    
    notificationService.success(`Export Complete - Downloaded ${filename}`);
  },

  /**
   * Export history entries
   */
  exportHistory(config: ExportConfig): void {
    const entries = config.entries || get(enumerationHistory);
    const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
    
    switch (config.format) {
      case 'json':
        this.downloadExport(
          this.generateJsonExport(entries),
          `nat-enumeration-${timestamp}.json`,
          'application/json'
        );
        break;
      case 'csv':
        this.downloadExport(
          this.generateCsvExport(entries),
          `nat-enumeration-${timestamp}.csv`,
          'text/csv'
        );
        break;
      case 'markdown':
        const markdown = entries.map(e => 
          this.generateMarkdownReport(e.hint as PacketHint, e.result)
        ).join('\n\n---\n\n');
        this.downloadExport(markdown, `nat-enumeration-${timestamp}.md`, 'text/markdown');
        break;
    }
  },

  // -------------------------------------------------------------------------
  // History Management
  // -------------------------------------------------------------------------

  /**
   * Toggle favorite status
   */
  toggleFavorite(entryId: string): void {
    enumerationHistory.update(history =>
      history.map(e => 
        e.id === entryId ? { ...e, isFavorite: !e.isFavorite } : e
      )
    );
  },

  /**
   * Add tags to entry
   */
  addTags(entryId: string, tags: string[]): void {
    enumerationHistory.update(history =>
      history.map(e => 
        e.id === entryId 
          ? { ...e, tags: [...new Set([...(e.tags || []), ...tags])] }
          : e
      )
    );
  },

  /**
   * Remove tag from entry
   */
  removeTag(entryId: string, tag: string): void {
    enumerationHistory.update(history =>
      history.map(e => 
        e.id === entryId 
          ? { ...e, tags: (e.tags || []).filter(t => t !== tag) }
          : e
      )
    );
  },

  /**
   * Add note to entry
   */
  addNote(entryId: string, note: string): void {
    enumerationHistory.update(history =>
      history.map(e => 
        e.id === entryId ? { ...e, notes: note } : e
      )
    );
  },

  /**
   * Delete history entry
   */
  deleteEntry(entryId: string): void {
    enumerationHistory.update(history => history.filter(e => e.id !== entryId));
    notificationService.info('Entry Deleted - History entry has been removed');
  },

  /**
   * Clear all history
   */
  clearHistory(): void {
    enumerationHistory.set([]);
    notificationService.info('History Cleared - Policy enumeration history has been cleared');
  },

  /**
   * Persist history to localStorage
   */
  persistHistory(): void {
    if (typeof window !== 'undefined') {
      const history = get(enumerationHistory);
      localStorage.setItem('nat_enumeration_history', JSON.stringify(history.slice(0, 100)));
    }
  },

  /**
   * Load history from localStorage
   */
  loadHistory(): void {
    if (typeof window !== 'undefined') {
      const stored = localStorage.getItem('nat_enumeration_history');
      if (stored) {
        try {
          enumerationHistory.set(JSON.parse(stored));
        } catch (e) {
          console.warn('Failed to parse stored history:', e);
        }
      }
    }
  },

  // -------------------------------------------------------------------------
  // Analytics
  // -------------------------------------------------------------------------

  /**
   * Calculate analytics from history
   */
  calculateAnalytics(): EnumerationAnalytics {
    const history = get(enumerationHistory);
    
    if (history.length === 0) {
      return {
        totalEnumerations: 0,
        successRate: 0,
        averageDuration: 0,
        topProtocols: [],
        topPorts: [],
        topZones: [],
        matchRates: { nat: 0, security: 0 },
        timeSeriesData: [],
        recentErrors: []
      };
    }
    
    // Calculate protocol distribution
    const protocolCounts = new Map<string, number>();
    const portCounts = new Map<number, number>();
    const zoneCounts = new Map<string, number>();
    
    history.forEach(e => {
      const proto = this.formatProtocol(e.hint.proto);
      protocolCounts.set(proto, (protocolCounts.get(proto) || 0) + 1);
      
      if (e.hint.dport) {
        portCounts.set(e.hint.dport, (portCounts.get(e.hint.dport) || 0) + 1);
      }
      
      zoneCounts.set(e.hint.from_zone, (zoneCounts.get(e.hint.from_zone) || 0) + 1);
    });
    
    const topProtocols = Array.from(protocolCounts.entries())
      .map(([proto, count]) => ({ proto, count }))
      .sort((a, b) => b.count - a.count)
      .slice(0, 5);
    
    const topPorts = Array.from(portCounts.entries())
      .map(([port, count]) => ({ port, count }))
      .sort((a, b) => b.count - a.count)
      .slice(0, 10);
    
    const topZones = Array.from(zoneCounts.entries())
      .map(([zone, count]) => ({ zone, count }))
      .sort((a, b) => b.count - a.count)
      .slice(0, 5);
    
    // Calculate time series (last 7 days)
    const timeSeriesData: EnumerationAnalytics['timeSeriesData'] = [];
    const now = new Date();
    for (let i = 6; i >= 0; i--) {
      const date = new Date(now);
      date.setDate(date.getDate() - i);
      const dateStr = date.toISOString().split('T')[0];
      
      const dayEntries = history.filter(e => e.timestamp.startsWith(dateStr));
      timeSeriesData.push({
        date: dateStr,
        count: dayEntries.length,
        avgDuration: dayEntries.length > 0
          ? dayEntries.reduce((sum, e) => sum + e.duration, 0) / dayEntries.length
          : 0
      });
    }
    
    const successful = history.filter(e => e.status === 'success').length;
    const natMatches = history.filter(e => e.result.nat.matched).length;
    const secMatches = history.filter(e => e.result.sec.matched).length;
    
    return {
      totalEnumerations: history.length,
      successRate: (successful / history.length) * 100,
      averageDuration: history.reduce((sum, e) => sum + e.duration, 0) / history.length,
      topProtocols,
      topPorts,
      topZones,
      matchRates: {
        nat: (natMatches / history.length) * 100,
        security: (secMatches / history.length) * 100
      },
      timeSeriesData,
      recentErrors: history
        .filter(e => e.status === 'error')
        .slice(0, 5)
        .map(e => ({
          timestamp: e.timestamp,
          error: e.notes || 'Unknown error',
          hint: e.hint as PacketHint
        }))
    };
  },

  /**
   * Refresh analytics
   */
  refreshAnalytics(): void {
    analytics.set(this.calculateAnalytics());
  },

  // -------------------------------------------------------------------------
  // Initialization
  // -------------------------------------------------------------------------

  /**
   * Initialize service
   */
  init(): void {
    this.loadHistory();
    this.loadTemplates();
    this.refreshAnalytics();
    
    // Auto-persist on history changes
    enumerationHistory.subscribe(() => {
      this.persistHistory();
      this.refreshAnalytics();
    });
    
    templates.subscribe(() => {
      this.persistTemplates();
    });
  }
};

// Auto-initialize when module loads
if (typeof window !== 'undefined') {
  natEnumerationService.init();
}
