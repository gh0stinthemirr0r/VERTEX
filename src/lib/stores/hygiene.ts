import { writable, get } from 'svelte/store';
import { apiCall } from '$lib/api/client';
import { invoke } from '@tauri-apps/api/core';
import { isTauri } from '$lib/api/client';
import { listenToEvent } from '$lib/api/websocket';
import type { 
  HygieneSummary, 
  HygieneRun, 
  HygieneKind, 
  OverlapReport, 
  UnusedReport, 
  LintReport,
  LifecycleReport,
  ColdPolicy,
  LintConfig
} from '$lib/types/core';
import { notificationService } from './notifications';

// Stores for hygiene data and state
export const hygieneSummary = writable<HygieneSummary | null>(null);
export const hygieneReports = writable<{
  overlap: OverlapReport[];
  unused: UnusedReport[];
  lint: LintReport[];
  lifecycle: LifecycleReport[];
  compliance: any[];
  density: any[];
}>({
  overlap: [],
  unused: [],
  lint: [],
  lifecycle: [],
  compliance: [],
  density: []
});

// Unique Tags catalog from hygiene analysis
export const uniqueTags = writable<any[]>([]);

export const hygieneProgress = writable<{
  scope: string;
  device_group: string;
  step: string;
  pct: number;
} | null>(null);

export const isComputingHygiene = writable<boolean>(false);
let computingLock = false;

// Track current analysis context to filter out stale events
let currentScope: string | null = null;
let currentDeviceGroup: string | null = null;
let currentAnalysisId: string | null = null; // Unique ID for each analysis to prevent stale events

// Helper to use apiCall in web mode, invoke in Tauri mode
async function callApi<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) {
    return invoke<T>(command, args);
  } else {
    // Use apiCall which handles the endpoint mapping
    return apiCall<T>(command, args);
  }
}

// Track if listeners are initialized to prevent duplicate registration
let hygieneListenersInitialized = false;

export const hygieneService = {
  // Initialize event listeners for hygiene progress
  initializeListeners: async () => {
    if (hygieneListenersInitialized) {
      console.log('[hygiene] Listeners already initialized, skipping...');
      return;
    }
    
    console.log('[hygiene] Initializing listeners...');
    
    // Ensure WebSocket is connected before registering listeners
    if (!isTauri()) {
      const { wsManager } = await import('$lib/api/websocket');
      try {
        await wsManager.ensureConnected();
        console.log('[hygiene] WebSocket connected for listeners');
      } catch (err) {
        console.warn('[hygiene] WebSocket connection failed during listener init:', err);
      }
    }
    
    listenToEvent('hygiene_progress', (payload) => {
      console.log('[hygiene] Progress event received:', payload);
      const progress = payload as { scope: string; device_group: string; step: string; pct: number };
      // Treat device_group as-is (including "Shared" as a regular device group)
      const deviceGroup = progress.device_group;
      
      // Update current scope and device_group when new analysis starts
      currentScope = progress.scope;
      currentDeviceGroup = deviceGroup;
      
      console.log('[hygiene] Progress event processed:', { 
        scope: currentScope, 
        device_group: currentDeviceGroup,
        step: progress.step,
        pct: progress.pct
      });
      
      hygieneProgress.set(progress);
      isComputingHygiene.set(true);
    });
    
    hygieneListenersInitialized = true;

    listenToEvent('hygiene_done', (payload) => {
      const result = payload as { scope: string; device_group: string; counts: { overlap: number; unused: number; lint: number; lifecycle: number; total_rules?: number } };
      // Treat device_group as-is (including "Shared" as a regular device group)
      const eventDeviceGroup = result.device_group;
      
      console.log('[hygiene] Done event received:', { 
        eventScope: result.scope, 
        eventDeviceGroup: eventDeviceGroup,
        currentScope, 
        currentDeviceGroup,
        currentAnalysisId,
        counts: result.counts
      });
      
      // Only update if this matches BOTH current scope AND device_group (strict matching)
      // Also verify we have a current analysis ID to ensure this is from an active analysis
      const scopeMatches = result.scope === currentScope;
      const deviceGroupMatches = currentDeviceGroup === eventDeviceGroup;
      const hasActiveAnalysis = currentAnalysisId !== null;
      
      if (hasActiveAnalysis && scopeMatches && deviceGroupMatches) {
        console.log('[hygiene] Accepting hygiene_done event - matches current context');
        console.log('[hygiene] Setting summary with counts:', {
          overlap: result.counts.overlap,
          unused: result.counts.unused,
          lint: result.counts.lint,
          lifecycle: result.counts.lifecycle,
          total_rules: result.counts.total_rules,
          device_group: eventDeviceGroup,
          scope: result.scope,
          analysisId: currentAnalysisId
        });
        hygieneSummary.set({
          overlap_count: result.counts.overlap,
          unused_count: result.counts.unused,
          lint_count: result.counts.lint,
          lifecycle_count: result.counts.lifecycle,
          compliance_count: (result.counts as any).compliance || 0,
          density_count: (result.counts as any).density || 0,
          total_rule_count: result.counts.total_rules || 0,
          generated_at: new Date().toISOString()
        });
        
        // Log what was actually set
        const setSummary = get(hygieneSummary);
        console.log('[hygiene] Summary after setting:', setSummary);
        
        hygieneProgress.set(null);
        isComputingHygiene.set(false);
        currentAnalysisId = null; // Clear analysis ID after accepting results
        
        // Clear reports if no issues found to ensure clean state
        if (result.counts.overlap === 0 && result.counts.unused === 0 && result.counts.lint === 0 && result.counts.lifecycle === 0) {
          console.log('[hygiene] All counts are 0, clearing reports');
          hygieneReports.set({
            overlap: [],
            unused: [],
            lint: [],
            lifecycle: [],
            compliance: [],
            density: []
          });
        } else {
          // Don't clear reports here - they should already be set by the individual report events
          // Just log what we have
          const currentReports = get(hygieneReports);
          console.log('[hygiene] hygiene_done: Current reports state:', {
            overlap: currentReports.overlap.length,
            unused: currentReports.unused.length,
            lint: currentReports.lint.length,
            lifecycle: currentReports.lifecycle.length,
            expectedOverlap: result.counts.overlap,
            expectedUnused: result.counts.unused,
            expectedLint: result.counts.lint,
            expectedLifecycle: result.counts.lifecycle
          });
        }
        
        notificationService.success(
          `Hygiene Analysis Complete: Found ${result.counts.overlap} overlaps, ${result.counts.unused} unused rules, ${result.counts.lint} lint issues, ${result.counts.lifecycle} lifecycle issues`
        );
      } else {
        console.warn('[hygiene] Ignoring stale hygiene_done event:', {
          eventScope: result.scope,
          eventDeviceGroup: eventDeviceGroup,
          currentScope,
          currentDeviceGroup,
          currentAnalysisId,
          scopeMatches,
          deviceGroupMatches,
          hasActiveAnalysis,
          reason: !hasActiveAnalysis 
            ? 'no active analysis' 
            : !scopeMatches || !deviceGroupMatches
            ? 'context mismatch'
            : 'unknown'
        });
      }
    });

    listenToEvent('hygiene_overlap_reports', (payload) => {
      const data = payload as { 
        scope: string; 
        device_group: string; 
        reports: OverlapReport[];
        batch_index?: number;
        total_batches?: number;
        is_final?: boolean;
      };
      const eventDeviceGroup = data.device_group;
      
      console.log('[hygiene] Received overlap_reports event:', {
        eventScope: data.scope,
        eventDeviceGroup: eventDeviceGroup,
        reportCount: data.reports.length,
        batch_index: data.batch_index,
        total_batches: data.total_batches,
        is_final: data.is_final,
        currentScope,
        currentDeviceGroup,
        scopeMatches: data.scope === currentScope,
        deviceGroupMatches: currentDeviceGroup === eventDeviceGroup,
        hasContext: currentScope !== null && currentDeviceGroup !== null
      });
      
      // Only update if this matches BOTH current scope AND device_group (strict matching)
      const scopeMatches = data.scope === currentScope;
      const deviceGroupMatches = currentDeviceGroup === eventDeviceGroup;
      
      if (currentScope !== null && currentDeviceGroup !== null && scopeMatches && deviceGroupMatches) {
        console.log('[hygiene] Accepting overlap reports batch:', data.reports.length, 'reports (batch', data.batch_index, 'of', data.total_batches, ')');
        
        hygieneReports.update(reports => {
          // If this is the first batch, replace; otherwise append
          const existingOverlap = (data.batch_index === 0 || data.batch_index === undefined) ? [] : reports.overlap;
          return {
            ...reports,
            overlap: [...existingOverlap, ...data.reports]
          };
        });
        
        console.log('[hygiene] Updated overlap reports, total now:', get(hygieneReports).overlap.length);
      } else {
        console.warn('[hygiene] Ignoring overlap reports - mismatch:', {
          eventScope: data.scope,
          eventDeviceGroup: eventDeviceGroup,
          currentScope,
          currentDeviceGroup,
          scopeMatches,
          deviceGroupMatches,
          hasContext: currentScope !== null && currentDeviceGroup !== null
        });
      }
    });

    listenToEvent('hygiene_unused_reports', (payload) => {
      const data = payload as { 
        scope: string; 
        device_group: string; 
        reports: UnusedReport[];
        batch_index?: number;
        total_batches?: number;
        is_final?: boolean;
      };
      const eventDeviceGroup = data.device_group;
      
      console.log('[hygiene] Received unused_reports event:', {
        eventScope: data.scope,
        eventDeviceGroup: eventDeviceGroup,
        reportCount: data.reports.length,
        batch_index: data.batch_index,
        total_batches: data.total_batches,
        is_final: data.is_final,
        currentScope,
        currentDeviceGroup,
        scopeMatches: data.scope === currentScope,
        deviceGroupMatches: currentDeviceGroup === eventDeviceGroup,
        hasContext: currentScope !== null && currentDeviceGroup !== null
      });
      
      // Only update if this matches BOTH current scope AND device_group (strict matching)
      const scopeMatches = data.scope === currentScope;
      const deviceGroupMatches = currentDeviceGroup === eventDeviceGroup;
      
      if (currentScope !== null && currentDeviceGroup !== null && scopeMatches && deviceGroupMatches) {
        console.log('[hygiene] Accepting unused reports batch:', data.reports.length, 'reports (batch', data.batch_index, 'of', data.total_batches, ')');
        
        hygieneReports.update(reports => {
          // If this is the first batch, replace; otherwise append
          const existingUnused = (data.batch_index === 0 || data.batch_index === undefined) ? [] : reports.unused;
          return {
            ...reports,
            unused: [...existingUnused, ...data.reports]
          };
        });
        
        console.log('[hygiene] Updated unused reports, total now:', get(hygieneReports).unused.length);
      } else {
        console.warn('[hygiene] Ignoring unused reports - mismatch:', {
          eventScope: data.scope,
          eventDeviceGroup: eventDeviceGroup,
          currentScope,
          currentDeviceGroup,
          scopeMatches,
          deviceGroupMatches,
          hasContext: currentScope !== null && currentDeviceGroup !== null
        });
      }
    });

    listenToEvent('hygiene_lint_reports', (payload) => {
      const data = payload as { 
        scope: string; 
        device_group: string; 
        reports: LintReport[];
        batch_index?: number;
        total_batches?: number;
        is_final?: boolean;
      };
      const eventDeviceGroup = data.device_group;
      
      console.log('[hygiene] Received lint_reports event:', {
        eventScope: data.scope,
        eventDeviceGroup: eventDeviceGroup,
        reportCount: data.reports.length,
        batch_index: data.batch_index,
        total_batches: data.total_batches,
        is_final: data.is_final,
        currentScope,
        currentDeviceGroup,
        scopeMatches: data.scope === currentScope,
        deviceGroupMatches: currentDeviceGroup === eventDeviceGroup,
        hasContext: currentScope !== null && currentDeviceGroup !== null
      });
      
      // Only update if this matches BOTH current scope AND device_group (strict matching)
      const scopeMatches = data.scope === currentScope;
      const deviceGroupMatches = currentDeviceGroup === eventDeviceGroup;
      
      if (currentScope !== null && currentDeviceGroup !== null && scopeMatches && deviceGroupMatches) {
        console.log('[hygiene] Accepting lint reports batch:', data.reports.length, 'reports (batch', data.batch_index, 'of', data.total_batches, ')');
        
        hygieneReports.update(reports => {
          // If this is the first batch, replace; otherwise append
          const existingLint = (data.batch_index === 0 || data.batch_index === undefined) ? [] : reports.lint;
          return {
            ...reports,
            lint: [...existingLint, ...data.reports]
          };
        });
        
        console.log('[hygiene] Updated lint reports, total now:', get(hygieneReports).lint.length);
      } else {
        console.warn('[hygiene] Ignoring lint reports - mismatch:', {
          eventScope: data.scope,
          eventDeviceGroup: eventDeviceGroup,
          currentScope,
          currentDeviceGroup,
          scopeMatches,
          deviceGroupMatches,
          hasContext: currentScope !== null && currentDeviceGroup !== null
        });
      }
    });

    listenToEvent('hygiene_lifecycle_reports', (payload) => {
      const data = payload as { 
        scope: string; 
        device_group: string; 
        reports: LifecycleReport[];
        batch_index?: number;
        total_batches?: number;
        is_final?: boolean;
      };
      const eventDeviceGroup = data.device_group;
      
      console.log('[hygiene] Received lifecycle_reports event:', {
        eventScope: data.scope,
        eventDeviceGroup: eventDeviceGroup,
        reportCount: data.reports.length,
        batch_index: data.batch_index,
        total_batches: data.total_batches,
        is_final: data.is_final,
        currentScope,
        currentDeviceGroup,
        scopeMatches: data.scope === currentScope,
        deviceGroupMatches: currentDeviceGroup === eventDeviceGroup,
        hasContext: currentScope !== null && currentDeviceGroup !== null
      });
      
      // Only update if this matches BOTH current scope AND device_group (strict matching)
      const scopeMatches = data.scope === currentScope;
      const deviceGroupMatches = currentDeviceGroup === eventDeviceGroup;
      
      if (currentScope !== null && currentDeviceGroup !== null && scopeMatches && deviceGroupMatches) {
        console.log('[hygiene] Accepting lifecycle reports batch:', data.reports.length, 'reports (batch', data.batch_index, 'of', data.total_batches, ')');
        
        hygieneReports.update(reports => {
          // If this is the first batch, replace; otherwise append
          const existingLifecycle = (data.batch_index === 0 || data.batch_index === undefined) ? [] : reports.lifecycle;
          return {
            ...reports,
            lifecycle: [...existingLifecycle, ...data.reports]
          };
        });
        
        console.log('[hygiene] Updated lifecycle reports, total now:', get(hygieneReports).lifecycle.length);
      } else {
        console.warn('[hygiene] Ignoring lifecycle reports - mismatch:', {
          eventScope: data.scope,
          eventDeviceGroup: eventDeviceGroup,
          currentScope,
          currentDeviceGroup,
          scopeMatches,
          deviceGroupMatches,
          hasContext: currentScope !== null && currentDeviceGroup !== null
        });
      }
    });

    listenToEvent('hygiene_error', (payload) => {
      const error = payload as { scope?: string; device_group?: string; message?: string } | string;
      const errorMsg = typeof error === 'string' ? error : (error?.message || 'Unknown error');
      hygieneProgress.set(null);
      isComputingHygiene.set(false);
      notificationService.error(`Hygiene Analysis Failed: ${errorMsg}`);
    });
  },

  // Reset analysis context to ignore stale events
  resetAnalysisContext: () => {
    console.log('[hygiene] Resetting analysis context to ignore stale events');
    currentScope = null;
    currentDeviceGroup = null;
    currentAnalysisId = null;
  },

  // Start hygiene analysis
  computeHygiene: async (deviceGroup: string | null, scope: string): Promise<HygieneSummary> => {
    // CRITICAL: Convert null/empty to empty string, then validate
    // Tauri serializes null/undefined as None, but we need Some(String)
    const deviceGroupStr = deviceGroup ? String(deviceGroup).trim() : '';
    
    // Validate deviceGroup is not empty
    if (!deviceGroupStr || deviceGroupStr === '') {
      console.error('[hygiene] computeHygiene called with empty deviceGroup:', deviceGroup);
      const emptySummary: HygieneSummary = {
        overlap_count: 0,
        unused_count: 0,
        lint_count: 0,
        lifecycle_count: 0,
        compliance_count: 0,
        density_count: 0,
        total_rule_count: 0,
        generated_at: new Date().toISOString()
      };
      hygieneSummary.set(emptySummary);
      return emptySummary;
    }
    
    console.log('[hygiene] computeHygiene called with deviceGroup:', deviceGroup, '-> normalized:', deviceGroupStr);
    
    // Prevent duplicate calls
    if (computingLock) {
      console.warn('[hygiene] Analysis already in progress, ignoring duplicate call');
      const currentSummary = get(hygieneSummary);
      return currentSummary || {
        overlap_count: 0,
        unused_count: 0,
        lint_count: 0,
        lifecycle_count: 0,
        compliance_count: 0,
        density_count: 0,
        total_rule_count: 0,
        generated_at: new Date().toISOString()
      };
    }
    
    computingLock = true;
    isComputingHygiene.set(true);
    
    // CRITICAL: Reset tracking context BEFORE starting new analysis
    // This ensures we only accept events from THIS analysis
    // Clear any previous analysis ID first
    currentAnalysisId = null;
    currentScope = null;
    currentDeviceGroup = null;
    
    // Now set new context - use the normalized string
    currentScope = scope;
    currentDeviceGroup = deviceGroupStr; // Use normalized string
    currentAnalysisId = `${scope}-${deviceGroupStr}-${Date.now()}`; // Unique ID for this analysis
    
    console.log('[hygiene] Starting new analysis:', { 
      scope, 
      deviceGroup: deviceGroupStr,
      originalDeviceGroup: deviceGroup,
      analysisId: currentAnalysisId
    });
    console.log('[hygiene] Tracking context set:', { 
      currentScope, 
      currentDeviceGroup: currentDeviceGroup,
      currentAnalysisId
    });
    
      // Clear previous reports and summary before starting new analysis
    hygieneReports.set({
      overlap: [],
      unused: [],
      lint: [],
      lifecycle: [],
      compliance: [],
      density: []
    });
    hygieneSummary.set(null);
    uniqueTags.set([]); // Clear unique tags when starting new analysis
    
    // Set initial progress state immediately
    hygieneProgress.set({
      scope: scope,
      device_group: deviceGroupStr,
      step: 'Initializing analysis...',
      pct: 0
    });
    
    console.log('[hygiene] Cleared previous data, summary is now:', get(hygieneSummary));
    console.log('[hygiene] Set initial progress state');
    
    try {
      // CRITICAL: Pass deviceGroupStr as a string to Tauri
      // Tauri will serialize this as Some(String) in Rust, not None
      console.log('[hygiene] Calling backend compute_hygiene with:', { 
        deviceGroup: deviceGroupStr, 
        deviceGroupType: typeof deviceGroupStr,
        deviceGroupValue: `"${deviceGroupStr}"`,
        deviceGroupLength: deviceGroupStr.length,
        scope 
      });
      
      // CRITICAL: Ensure we're passing a non-null, non-undefined value
      // Tauri serializes null/undefined as None, but strings as Some(String)
      // Double-check the value before passing
      if (deviceGroupStr === null || deviceGroupStr === undefined) {
        console.error('[hygiene] ERROR: deviceGroupStr is null/undefined before invoke!');
        throw new Error('Device group cannot be null or undefined');
      }
      
      // CRITICAL: Create the invoke params object explicitly
      // Use camelCase to match Policy Browser's pattern (Tauri converts automatically)
      const invokeParams = {
        deviceGroup: deviceGroupStr as string, // Use camelCase like Policy Browser
        scope: scope as string
      };
      
      // Log the exact object we're passing
      console.log('[hygiene] Invoke params object:', invokeParams);
      console.log('[hygiene] Invoke params JSON:', JSON.stringify(invokeParams));
      console.log('[hygiene] deviceGroup value check:', {
        value: invokeParams.deviceGroup,
        type: typeof invokeParams.deviceGroup,
        isNull: invokeParams.deviceGroup === null,
        isUndefined: invokeParams.deviceGroup === undefined,
        length: invokeParams.deviceGroup?.length
      });
      
      // Ensure WebSocket is connected before making API call
      if (!isTauri()) {
        const { wsManager } = await import('$lib/api/websocket');
        console.log('[hygiene] Ensuring WebSocket connection...');
        try {
          await wsManager.ensureConnected();
          console.log('[hygiene] WebSocket connection ready');
        } catch (err) {
          console.warn('[hygiene] WebSocket connection failed, continuing anyway:', err);
        }
      }
      
      console.log('[hygiene] Calling backend compute_hygiene endpoint...');
      const response = await callApi<any>('compute_hygiene', invokeParams);
      
      console.log('[hygiene] Backend returned response:', response);
      console.log('[hygiene] Response keys:', Object.keys(response));
      console.log('[hygiene] Response structure:', {
        hasSummary: !!response.summary,
        hasReports: !!response.reports,
        hasOverlapCount: 'overlap_count' in response,
        hasUniqueTags: 'unique_tags' in response,
        reportsType: typeof response.reports,
        reportsValue: response.reports
      });
      
      // Handle response format: summary fields at top level + reports object + unique_tags
      let summary: HygieneSummary;
      let reports: { overlap: OverlapReport[]; unused: UnusedReport[]; lint: LintReport[]; lifecycle?: LifecycleReport[] } | null = null;
      let uniqueTagsData: any[] | null = null;
      
      if (response.summary) {
        // Format: { summary: {...}, reports: {...}, unique_tags: [...] }
        summary = response.summary as HygieneSummary;
        reports = response.reports as { overlap: OverlapReport[]; unused: UnusedReport[]; lint: LintReport[]; lifecycle?: LifecycleReport[] };
        uniqueTagsData = response.unique_tags as any[] | null;
        console.log('[hygiene] Received new format with reports:', {
          summary,
          overlapCount: reports.overlap?.length || 0,
          unusedCount: reports.unused?.length || 0,
          lintCount: reports.lint?.length || 0,
          lifecycleCount: reports.lifecycle?.length || 0,
          uniqueTagsCount: uniqueTagsData?.length || 0
        });
      } else {
        // Format: summary fields at top level + reports + unique_tags
        summary = {
          overlap_count: response.overlap_count || 0,
          unused_count: response.unused_count || 0,
          lint_count: response.lint_count || 0,
          lifecycle_count: response.lifecycle_count || 0,
          compliance_count: response.compliance_count || 0,
          density_count: response.density_count || 0,
          total_rule_count: response.total_rule_count || 0,
          generated_at: response.generated_at || new Date().toISOString()
        };
        // CRITICAL: Extract reports from response.reports - it should always be present
        reports = (response.reports || null) as { overlap: OverlapReport[]; unused: UnusedReport[]; lint: LintReport[]; lifecycle?: LifecycleReport[] } | null;
        uniqueTagsData = (response.unique_tags || null) as any[] | null;
        
        console.log('[hygiene] Received format with inline reports:', {
          summary,
          reportsCount: reports ? Object.keys(reports).length : 0,
          uniqueTagsCount: uniqueTagsData?.length || 0,
          reportsObject: reports,
          overlapLength: reports?.overlap?.length || 0,
          unusedLength: reports?.unused?.length || 0,
          lintLength: reports?.lint?.length || 0,
          lifecycleLength: reports?.lifecycle?.length || 0,
          responseKeys: Object.keys(response),
          hasReports: !!response.reports,
          reportsType: typeof response.reports,
          responseReports: response.reports,
          responseOverlapCount: response.overlap_count,
          responseLintCount: response.lint_count,
          summaryOverlapCount: summary.overlap_count,
          summaryLintCount: summary.lint_count
        });
        
        // CRITICAL: If reports is null but we have counts, try to extract reports differently
        if (!reports && response.reports) {
          console.warn('[hygiene] Reports was null but response.reports exists, attempting direct extraction');
          reports = response.reports as any;
        }
      }
      
      // In web mode, set the summary and reports directly from the response since events might not work reliably
      // In Tauri mode, events will handle this, but we set it here as a fallback
      if (summary) {
        console.log('[hygiene] Setting summary directly from response:', {
          overlap_count: summary.overlap_count,
          unused_count: summary.unused_count,
          lint_count: summary.lint_count,
          lifecycle_count: summary.lifecycle_count,
          compliance_count: (summary as any).compliance_count || 0,
          density_count: (summary as any).density_count || 0,
          total_rule_count: summary.total_rule_count,
          device_group: currentDeviceGroup,
          scope: currentScope
        });
        
        // Verify this matches the current analysis context
        if (currentDeviceGroup && currentScope) {
          // Add compliance and density counts to summary
          const extendedSummary = {
            ...summary,
            compliance_count: (summary as any).compliance_count || response.compliance_count || 0,
            density_count: (summary as any).density_count || response.density_count || 0
          };
          hygieneSummary.set(extendedSummary);
          
          // If reports are included in response, set them directly
          // ALWAYS set reports, even if empty arrays, to ensure UI updates
          const reportsToSet = reports || {
            overlap: [],
            unused: [],
            lint: [],
            lifecycle: [],
            compliance: [],
            density: []
          };
          
          console.log('[hygiene] Setting reports directly from response:', {
            overlap: reportsToSet.overlap?.length || 0,
            unused: reportsToSet.unused?.length || 0,
            lint: reportsToSet.lint?.length || 0,
            lifecycle: reportsToSet.lifecycle?.length || 0,
            compliance: (reportsToSet as any).compliance?.length || 0,
            density: (reportsToSet as any).density?.length || 0,
            reportsWasNull: !reports,
            reportsToSetKeys: Object.keys(reportsToSet)
          });
          
          hygieneReports.set({
            overlap: Array.isArray(reportsToSet.overlap) ? reportsToSet.overlap : [],
            unused: Array.isArray(reportsToSet.unused) ? reportsToSet.unused : [],
            lint: Array.isArray(reportsToSet.lint) ? reportsToSet.lint : [],
            lifecycle: Array.isArray(reportsToSet.lifecycle) ? reportsToSet.lifecycle : [],
            compliance: Array.isArray((reportsToSet as any).compliance) ? (reportsToSet as any).compliance : [],
            density: Array.isArray((reportsToSet as any).density) ? (reportsToSet as any).density : []
          });
          
          const storeReports = get(hygieneReports);
          console.log('[hygiene] Reports set, verifying store state:', {
            overlapCount: storeReports.overlap.length,
            unusedCount: storeReports.unused.length,
            lintCount: storeReports.lint.length,
            lifecycleCount: storeReports.lifecycle.length,
            complianceCount: storeReports.compliance.length,
            densityCount: storeReports.density.length,
            overlapIsArray: Array.isArray(storeReports.overlap),
            lintIsArray: Array.isArray(storeReports.lint),
            firstOverlapItem: storeReports.overlap[0] || null,
            firstLintItem: storeReports.lint[0] || null
          });
          
          // Store unique tags from response
          if (uniqueTagsData && uniqueTagsData.length > 0) {
            console.log('[hygiene] Received unique tags:', uniqueTagsData.length);
            // Set unique tags store (same file, no import needed)
            uniqueTags.set(uniqueTagsData);
          }
          
          isComputingHygiene.set(false);
          hygieneProgress.set(null);
          console.log('[hygiene] Summary and reports set successfully from direct response');
        } else {
          console.warn('[hygiene] Cannot set summary - missing context:', {
            currentDeviceGroup,
            currentScope
          });
        }
      }
      
      return summary;
    } catch (error: any) {
      // Tauri errors come as objects with different structures
      let errorMsg = 'Unknown error';
      if (typeof error === 'string') {
        errorMsg = error;
      } else if (error instanceof Error) {
        errorMsg = error.message;
      } else if (error && typeof error === 'object') {
        // Try common error object formats (Tauri typically uses { message: string })
        errorMsg = error.message || error.error || JSON.stringify(error);
      }
      
      console.error('Hygiene analysis error:', error);
      notificationService.error(`Hygiene Analysis Failed: ${errorMsg}`);
      
      // Reset context on error
      currentScope = null;
      currentDeviceGroup = null;
      currentAnalysisId = null;
      
      throw error;
    } finally {
      computingLock = false;
      // In web mode, we've already set isComputingHygiene to false above
      // In Tauri mode, the hygiene_done event will handle it
      // But set it here as a fallback if events don't fire
      if (!isTauri()) {
        // Web mode - ensure state is cleared
        setTimeout(() => {
          if (get(isComputingHygiene)) {
            console.warn('[hygiene] Force clearing isComputingHygiene after timeout');
            isComputingHygiene.set(false);
            hygieneProgress.set(null);
          }
        }, 1000);
      }
    }
  },

  // Get hygiene report data
  getHygieneReport: async (
    deviceId: number, 
    scope: string, 
    kind: HygieneKind, 
    page: number = 1, 
    pageSize: number = 100,
    filters?: any
  ): Promise<{ rows: any[]; total: number; generated_at: string }> => {
    return await callApi('get_hygiene_report', {
      deviceId,
      scope,
      kind,
      page,
      pageSize,
      filters
    });
  },

  // Load all hygiene reports for a device/scope
  loadAllReports: async (deviceId: number, scope: string) => {
    try {
      const [overlapData, unusedData, lintData, lifecycleData] = await Promise.all([
        hygieneService.getHygieneReport(deviceId, scope, 'overlap'),
        hygieneService.getHygieneReport(deviceId, scope, 'unused'),
        hygieneService.getHygieneReport(deviceId, scope, 'lint'),
        hygieneService.getHygieneReport(deviceId, scope, 'lifecycle')
      ]);

      hygieneReports.set({
        overlap: overlapData.rows as OverlapReport[],
        unused: unusedData.rows as UnusedReport[],
        lint: lintData.rows as LintReport[],
        lifecycle: lifecycleData.rows as LifecycleReport[],
        compliance: [],
        density: []
      });

      // Update summary with latest counts
      if (overlapData.generated_at) {
        hygieneSummary.set({
          overlap_count: overlapData.total,
          unused_count: unusedData.total,
          lint_count: lintData.total,
          lifecycle_count: lifecycleData.total,
          compliance_count: 0,
          density_count: 0,
          total_rule_count: 0, // TODO: Calculate actual total rule count
          generated_at: overlapData.generated_at
        });
      }
    } catch (error) {
      console.error('Failed to load hygiene reports:', error);
      notificationService.error('Load Failed: Could not load hygiene reports');
    }
  },

  // Get hygiene settings
  getSettings: async (): Promise<{ cold_policy: ColdPolicy; lint_config: LintConfig }> => {
    return await callApi('get_hygiene_settings');
  },

  // Update hygiene settings
  updateSettings: async (coldPolicy: ColdPolicy, lintConfig: LintConfig): Promise<void> => {
    await callApi('update_hygiene_settings', { coldPolicy, lintConfig });
    notificationService.success('Settings Updated: Hygiene analysis settings have been saved');
  },

  // Export data as JSON
  exportAsJson: (filename: string, data: any[]) => {
    const json = JSON.stringify(data, null, 2);
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${filename}.json`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    notificationService.info(`Export Complete: Exported ${filename}.json`);
  },

  // Export data as CSV with proper formatting for hygiene reports
  // For multi-tab CSV, exports separate files for each report type
  exportAsCsv: (filename: string, data: any[], multiTab: boolean = false, allReports?: { overlap: any[]; unused: any[]; lint: any[]; lifecycle?: any[] }) => {
    // Flatten nested objects and arrays for CSV
    const flattenValue = (value: any): string => {
      if (value === null || value === undefined) {
        return '';
      }
      if (Array.isArray(value)) {
        return value.map((v: any) => String(v)).join('; ');
      }
      if (typeof value === 'object') {
        // For objects, try to extract meaningful fields
        if (value.shadowed_rule) {
          return `Shadowed: ${value.shadowed_rule} by ${value.by_rule || 'N/A'}`;
        }
        return JSON.stringify(value);
      }
      return String(value).replace(/"/g, '""');
    };

    // Helper to create CSV from data
    const createCsv = (dataArray: any[], sheetName: string): string => {
      if (dataArray.length === 0) {
        return '';
      }

      // Get headers from first row, handling nested structures
      const headers: string[] = [];
      const seenHeaders = new Set<string>();
      
      dataArray.forEach(row => {
        Object.keys(row).forEach(key => {
          if (!seenHeaders.has(key)) {
            seenHeaders.add(key);
            headers.push(key);
          }
        });
      });

      // Build CSV rows
      const csvRows = [
        headers.map(h => `"${h.replace(/"/g, '""')}"`).join(','),
        ...dataArray.map(row => 
          headers.map(header => {
            const value = row[header];
            const flattened = flattenValue(value);
            return `"${flattened}"`;
          }).join(',')
        )
      ];
      
      return csvRows.join('\n');
    };

    // Multi-tab CSV: Export separate files for each report type
    if (multiTab && allReports) {
      const baseFilename = filename.replace(/-\w+$/, ''); // Remove last segment (e.g., "-overlap")
      let exportedCount = 0;

      // Export overlap reports
      if (allReports.overlap.length > 0) {
        const csvContent = createCsv(allReports.overlap, 'Shadowed Rules');
        if (csvContent) {
          const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = `${baseFilename}-shadowed-rules.csv`;
          document.body.appendChild(a);
          a.click();
          document.body.removeChild(a);
          URL.revokeObjectURL(url);
          exportedCount++;
        }
      }

      // Export unused reports
      if (allReports.unused.length > 0) {
        const csvContent = createCsv(allReports.unused, 'Unused Rules');
        if (csvContent) {
          const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = `${baseFilename}-unused-rules.csv`;
          document.body.appendChild(a);
          a.click();
          document.body.removeChild(a);
          URL.revokeObjectURL(url);
          exportedCount++;
        }
      }

      // Export lint reports
      if (allReports.lint.length > 0) {
        const csvContent = createCsv(allReports.lint, 'Lint Issues');
        if (csvContent) {
          const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = `${baseFilename}-lint-issues.csv`;
          document.body.appendChild(a);
          a.click();
          document.body.removeChild(a);
          URL.revokeObjectURL(url);
          exportedCount++;
        }
      }

      // Export lifecycle reports
      if (allReports.lifecycle && allReports.lifecycle.length > 0) {
        const csvContent = createCsv(allReports.lifecycle, 'Policy Lifecycle');
        if (csvContent) {
          const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = `${baseFilename}-policy-lifecycle.csv`;
          document.body.appendChild(a);
          a.click();
          document.body.removeChild(a);
          URL.revokeObjectURL(url);
          exportedCount++;
        }
      }

      if (exportedCount > 0) {
        notificationService.info(`Export Complete: Exported ${exportedCount} CSV file(s) with multiple tabs`);
      } else {
        notificationService.warning('Export Failed: No data to export.');
      }
      return;
    }

    // Single CSV export (original behavior)
    if (data.length === 0) {
      notificationService.warning('Export Failed: No data to export.');
      return;
    }

    const csvString = createCsv(data, '');
    const blob = new Blob([csvString], { type: 'text/csv;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${filename}.csv`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    notificationService.info(`Export Complete: Exported ${data.length} records to ${filename}.csv`);
  },

  // Export data as XLSX with multiple sheets (one per report type)
  exportAsXlsx: (filename: string, allReports: { overlap: any[]; unused: any[]; lint: any[]; lifecycle?: any[] }) => {
    // Dynamic import of xlsx to avoid SSR issues
    import('xlsx').then((XLSX: any) => {
      const workbook = XLSX.utils.book_new();
      let hasData = false;

      // Helper to create worksheet from data
      const createWorksheet = (dataArray: any[], sheetName: string): any => {
        if (dataArray.length === 0) {
          return null;
        }

        // Flatten nested objects and arrays for Excel
        const flattenRow = (row: any): any => {
          const flattened: any = {};
          Object.keys(row).forEach(key => {
            const value = row[key];
            if (value === null || value === undefined) {
              flattened[key] = '';
            } else if (Array.isArray(value)) {
              flattened[key] = value.map((v: any) => String(v)).join('; ');
            } else if (typeof value === 'object') {
              // For objects, try to extract meaningful fields
              if (value.shadowed_rule) {
                flattened[key] = `Shadowed: ${value.shadowed_rule} by ${value.by_rule || 'N/A'}`;
              } else {
                flattened[key] = JSON.stringify(value);
              }
            } else {
              flattened[key] = String(value);
            }
          });
          return flattened;
        };

        const flattenedData = dataArray.map(flattenRow);
        return XLSX.utils.json_to_sheet(flattenedData);
      };

      // Add Shadowed Rules sheet
      const overlapSheet = createWorksheet(allReports.overlap, 'Shadowed Rules');
      if (overlapSheet) {
        XLSX.utils.book_append_sheet(workbook, overlapSheet, 'Shadowed Rules');
        hasData = true;
      }

      // Add Unused Rules sheet
      const unusedSheet = createWorksheet(allReports.unused, 'Unused Rules');
      if (unusedSheet) {
        XLSX.utils.book_append_sheet(workbook, unusedSheet, 'Unused Rules');
        hasData = true;
      }

      // Add Lint Issues sheet
      const lintSheet = createWorksheet(allReports.lint, 'Lint Issues');
      if (lintSheet) {
        XLSX.utils.book_append_sheet(workbook, lintSheet, 'Lint Issues');
        hasData = true;
      }

      // Add Policy Lifecycle sheet
      if (allReports.lifecycle && allReports.lifecycle.length > 0) {
        const lifecycleSheet = createWorksheet(allReports.lifecycle, 'Policy Lifecycle');
        if (lifecycleSheet) {
          XLSX.utils.book_append_sheet(workbook, lifecycleSheet, 'Policy Lifecycle');
          hasData = true;
        }
      }

      if (!hasData) {
        notificationService.warning('Export Failed: No data to export.');
        return;
      }

      // Write file
      XLSX.writeFile(workbook, `${filename}.xlsx`);
      notificationService.info(`Export Complete: Exported to ${filename}.xlsx with multiple sheets`);
    }).catch((error) => {
      console.error('Failed to load xlsx library:', error);
      notificationService.error('Export Failed: Failed to load Excel export library');
    });
  },

  // Format various data for display
  formatSeverity: (severity: string): { class: string; label: string } => {
    switch (severity.toLowerCase()) {
      case 'high':
        return { class: 'text-red-400 bg-red-500/10', label: 'High' };
      case 'medium':
      case 'med':
        return { class: 'text-orange-400 bg-orange-500/10', label: 'Medium' };
      case 'low':
        return { class: 'text-yellow-400 bg-yellow-500/10', label: 'Low' };
      case 'info':
        return { class: 'text-blue-400 bg-blue-500/10', label: 'Info' };
      default:
        return { class: 'text-ghost-muted bg-ghost-surface', label: severity };
    }
  },

  formatSuggestion: (suggest: string): { class: string; label: string } => {
    switch (suggest.toLowerCase()) {
      case 'delete':
        return { class: 'text-red-400 bg-red-500/10', label: 'Delete' };
      case 'disable':
        return { class: 'text-orange-400 bg-orange-500/10', label: 'Disable' };
      case 'monitor':
        return { class: 'text-blue-400 bg-blue-500/10', label: 'Monitor' };
      default:
        return { class: 'text-ghost-muted bg-ghost-surface', label: suggest };
    }
  },

  formatDaysCold: (days: number): string => {
    if (days >= 365) {
      return `${Math.floor(days / 365)}y`;
    } else if (days >= 30) {
      return `${Math.floor(days / 30)}mo`;
    } else {
      return `${days}d`;
    }
  }
};