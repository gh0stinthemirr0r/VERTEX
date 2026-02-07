<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { apiClient } from '$lib/api/client';

    // ========================================================================
    // TYPES
    // ========================================================================

    interface RuleResponse {
        id: number;
        rule_number: number;
        rule_name: string;
        src_zone: string;
        src_addresses: string[];
        src_hostnames: string[];
        src_zone_category: string;
        src_datacenter: string;
        dst_zone: string;
        dst_addresses: string[];
        dst_hostnames: string[];
        dst_zone_category: string;
        dst_datacenter: string;
        application: string;
        app_id: string | null;
        service: string;
        protocol: string;
        ports: number[];
        port_display: string;
        action: string;
        sessions: number;
        session_display: string;
        bytes_total: number;
        byte_display: string;
        first_seen: string | null;
        last_seen: string | null;
        first_seen_display: string;
        last_seen_display: string;
        confidence_score: number;
        risk_level: string;
        matched_rule: string | null;
        is_catchall: boolean;
        is_whitenoise: boolean;
        comment: string;
        consolidation_candidates: string[];
        source_rule_ids: number[];
        is_consolidated: boolean;
        src_zone_color?: string | null;
        dst_zone_color?: string | null;
    }

    interface FlowResponse {
    flow_id: string;
    src_ip: string;
    src_hostname: string | null;
    src_zone: string;
    src_zone_category: string;
    src_datacenter: string;
    dst_ip: string;
    dst_hostname: string | null;
    dst_zone: string;
    dst_zone_category: string;
    dst_datacenter: string;
    application: string;
        app_id: string | null;
    protocol: string;
        ports: number[];
        port_display: string;
        service_display: string;
    session_count: number;
        session_display: string;
    total_bytes: number;
        byte_display: string;
    total_packets: number;
        packet_display: string;
    first_seen: string;
    last_seen: string;
        first_seen_display: string;
        last_seen_display: string;
        duration_display: string;
    matched_rule: string;
    is_catchall_hit: boolean;
        is_cross_datacenter: boolean;
        is_whitenoise: boolean;
    risk_score: number;
        risk_level: string;
    anomaly_flags: string[];
    src_zone_color?: string | null;
    dst_zone_color?: string | null;
    }

    interface AnalysisConfig {
        devices: string[]; // Keep for backend compatibility but always empty
        device_group: string[]; // Changed to array
        monitored_ips?: string[];
        start_time?: string;
        end_time?: string;
        mode: string;
        target_policy?: string[]; // Changed to array
        ip_rule_operator?: 'AND' | 'OR' | 'RULE_ONLY' | 'IP_ONLY'; // How to combine/use IPs and rules
        catchall_only: boolean;
        resolve_hostnames: boolean;
        include_whitenoise: boolean;
        min_sessions: number;
        consolidate: boolean;
        consolidate_flows: boolean;
        max_logs: number;
    }

    interface AnalysisResult {
        success: boolean;
        analysis_id: string;
        message: string;
        stats: AnalysisStats;
        duration_ms: number;
    }

    interface AnalysisStats {
        logs_processed: number;
        flows_aggregated: number;
        rules_generated: number;
        rules_after_consolidation: number;
        unique_applications: number;
        unique_zone_pairs: number;
        total_sessions: number;
        total_bytes: number;
        catchall_hits: number;
        whitenoise_filtered: number;
        consolidation_reduction_percent: number;
    }

    interface LiveUpdate {
        status: string;
        progress: number;
        current_step: string;
        logs_processed: number;
        flows_aggregated: number;
        rules_generated: number;
        elapsed_ms: number;
        estimated_remaining_ms: number | null;
    }

    interface AnalysisHistoryEntry {
    id: number;
        analysis_id: string;
        device: string;
        mode: string;
        started_at: string;
        completed_at: string | null;
        logs_processed: number;
        flows_generated: number;
        rules_generated: number;
        status: string;
    }

    interface LiveLogEntry {
    id: string;
    timestamp: string;
    src_ip: string;
        src_port: number;
    dst_ip: string;
        dst_port: number;
        src_zone: string;
    dst_zone: string;
    application: string;
    protocol: string;
    action: string;
    rule_name: string;
        bytes_sent: number;
        bytes_received: number;
        session_id: string;
    }

    // ========================================================================
    // PALO ALTO TIME RANGE OPTIONS
    // ========================================================================

    const PA_TIME_RANGES = [
        { value: '15m', label: 'Last 15 Minutes', minutes: 15 },
        { value: '1h', label: 'Last Hour', minutes: 60 },
        { value: '6h', label: 'Last 6 Hours', minutes: 360 },
        { value: '12h', label: 'Last 12 Hours', minutes: 720 },
        { value: '24h', label: 'Last 24 Hours', minutes: 1440 },
        { value: '7d', label: 'Last 7 Days', minutes: 10080 },
        { value: '30d', label: 'Last 30 Days', minutes: 43200 },
        { value: 'custom', label: 'Custom Range', minutes: 0 },
    ];

    // ========================================================================
    // STATE
    // ========================================================================

    let activeTab: 'rules' | 'flows' | 'live' | 'history' = 'rules';
    let rules: RuleResponse[] = [];
    let flows: FlowResponse[] = [];
    let history: AnalysisHistoryEntry[] = [];
    let liveLogs: LiveLogEntry[] = [];
    let liveUpdate: LiveUpdate | null = null;

    let isLoading = false;
    let isAnalyzing = false;
    let liveLogsRunning = false;
    let liveLogsInterval: ReturnType<typeof setInterval> | null = null;
    let loadingMessage = '';
    let errorMessage = '';
    let successMessage = '';

    let analysisResult: AnalysisResult | null = null;

    // Analysis config with defaults
  let config: AnalysisConfig = {
        devices: [],
        device_group: [],
        mode: 'allowed',
        target_policy: undefined,
        ip_rule_operator: 'OR',
    catchall_only: false,
    resolve_hostnames: true,
    include_whitenoise: false,
        min_sessions: 1,
        consolidate: true,
        consolidate_flows: true,
        max_logs: 5000
    };

    // Monitored IPs/hostnames input
    let monitoredIpInput = '';
    let monitoredIps: string[] = [];
    
    // Target policies/rules input
    let targetPolicyInput = '';
    let targetPolicies: string[] = [];
    
    // Device groups input
    let deviceGroupInput = '';
    let deviceGroups: string[] = [];

    // Date range (PA defaults)
    let dateRangePreset = '24h';
    let customStartDate = '';
    let customStartTime = '';
    let customEndDate = '';
    let customEndTime = '';

    // Filtering & pagination
    let searchQuery = '';
    let currentPage = 1;
    let pageSize = 25;
    let sortColumn = 'rule_number';
    let sortDirection: 'asc' | 'desc' = 'asc';

    // Live monitoring
    let liveMonitoringEnabled = false;
    let liveInterval: ReturnType<typeof setInterval> | null = null;

    // Purge confirmation
    let showPurgeConfirm = false;

    // Export format
    let showExportMenu = false;

    // ========================================================================
    // COMPUTED
    // ========================================================================

    $: filteredRules = rules
        .filter(rule => {
            if (searchQuery) {
                const q = searchQuery.toLowerCase();
                const searchFields = [
                    rule.rule_name,
                    rule.src_zone,
                    rule.dst_zone,
                    ...rule.src_addresses,
                    ...rule.dst_addresses,
                    ...rule.src_hostnames,
                    ...rule.dst_hostnames,
                    rule.application,
                    rule.service,
                    rule.port_display
                ].map(s => (s || '').toLowerCase());
                if (!searchFields.some(f => f.includes(q))) return false;
            }
      return true;
    })
    .sort((a, b) => {
            let aVal: any = a[sortColumn as keyof RuleResponse];
            let bVal: any = b[sortColumn as keyof RuleResponse];
            if (typeof aVal === 'string') aVal = aVal.toLowerCase();
            if (typeof bVal === 'string') bVal = bVal.toLowerCase();
            if (aVal < bVal) return sortDirection === 'asc' ? -1 : 1;
            if (aVal > bVal) return sortDirection === 'asc' ? 1 : -1;
            return 0;
        });

    $: filteredFlows = flows
        .filter(flow => {
            if (searchQuery) {
                const q = searchQuery.toLowerCase();
                const searchFields = [
                    flow.flow_id,
                    flow.src_ip,
                    flow.dst_ip,
                    flow.src_hostname,
                    flow.dst_hostname,
                    flow.src_zone,
                    flow.dst_zone,
                    flow.application,
                    flow.matched_rule,
                    flow.service_display
                ].map(s => (s || '').toLowerCase());
                if (!searchFields.some(f => f.includes(q))) return false;
            }
      return true;
    })
    .sort((a, b) => {
            let aVal: any = a[sortColumn as keyof FlowResponse];
            let bVal: any = b[sortColumn as keyof FlowResponse];
            if (typeof aVal === 'string') aVal = aVal.toLowerCase();
            if (typeof bVal === 'string') bVal = bVal.toLowerCase();
            if (aVal < bVal) return sortDirection === 'asc' ? -1 : 1;
            if (aVal > bVal) return sortDirection === 'asc' ? 1 : -1;
            return 0;
        });

    $: totalRulesPages = Math.ceil(filteredRules.length / pageSize);
    $: totalFlowsPages = Math.ceil(filteredFlows.length / pageSize);
    $: paginatedRules = filteredRules.slice((currentPage - 1) * pageSize, currentPage * pageSize);
    $: paginatedFlows = filteredFlows.slice((currentPage - 1) * pageSize, currentPage * pageSize);

    // ========================================================================
    // LIFECYCLE
    // ========================================================================

    onMount(async () => {
        // Load persisted monitored IPs from localStorage
        if (typeof window !== 'undefined') {
            const savedMonitoredIps = localStorage.getItem('logr_monitored_ips');
            if (savedMonitoredIps) {
                try {
                    monitoredIps = JSON.parse(savedMonitoredIps);
                } catch (e) {
                    console.error('Failed to parse saved monitored IPs:', e);
                }
            }
        }
        // Only load history on mount - rules/flows will load after analysis is run
        await loadHistory();
    });

    onDestroy(() => {
        if (liveInterval) clearInterval(liveInterval);
        if (liveLogsInterval) clearInterval(liveLogsInterval);
    });

    // ========================================================================
    // MONITORED IPs/HOSTNAMES MANAGEMENT
    // ========================================================================

    function addMonitoredIp() {
        const trimmed = monitoredIpInput.trim();
        if (trimmed && !monitoredIps.includes(trimmed)) {
            monitoredIps = [...monitoredIps, trimmed];
            monitoredIpInput = '';
            // Persist to localStorage
            if (typeof window !== 'undefined') {
                localStorage.setItem('healthwatch_monitored_ips', JSON.stringify(monitoredIps));
            }
        }
    }

    function removeMonitoredIp(ip: string) {
        monitoredIps = monitoredIps.filter(i => i !== ip);
        // Persist to localStorage
        if (typeof window !== 'undefined') {
            localStorage.setItem('healthwatch_monitored_ips', JSON.stringify(monitoredIps));
        }
    }

    function handleMonitoredIpKeydown(event: KeyboardEvent) {
        if (event.key === 'Enter' || event.key === ',') {
            event.preventDefault();
            addMonitoredIp();
        } else if (event.key === 'Backspace' && !monitoredIpInput && monitoredIps.length > 0) {
            monitoredIps = monitoredIps.slice(0, -1);
        }
    }

    // ========================================================================
    // TARGET POLICIES/RULES MANAGEMENT
    // ========================================================================

    function addTargetPolicy() {
        const trimmed = targetPolicyInput.trim();
        if (trimmed && !targetPolicies.includes(trimmed)) {
            targetPolicies = [...targetPolicies, trimmed];
            targetPolicyInput = '';
        }
    }

    function removeTargetPolicy(policy: string) {
        targetPolicies = targetPolicies.filter(p => p !== policy);
    }

    function handleTargetPolicyKeydown(event: KeyboardEvent) {
        if (event.key === 'Enter' || event.key === ',') {
            event.preventDefault();
            addTargetPolicy();
        } else if (event.key === 'Backspace' && !targetPolicyInput && targetPolicies.length > 0) {
            targetPolicies = targetPolicies.slice(0, -1);
        }
    }

    // ========================================================================
    // DEVICE GROUPS MANAGEMENT
    // ========================================================================

    function addDeviceGroup() {
        const trimmed = deviceGroupInput.trim();
        if (trimmed && !deviceGroups.includes(trimmed)) {
            deviceGroups = [...deviceGroups, trimmed];
            deviceGroupInput = '';
        }
    }

    function removeDeviceGroup(group: string) {
        deviceGroups = deviceGroups.filter(g => g !== group);
    }

    function handleDeviceGroupKeydown(event: KeyboardEvent) {
        if (event.key === 'Enter' || event.key === ',') {
            event.preventDefault();
            addDeviceGroup();
        } else if (event.key === 'Backspace' && !deviceGroupInput && deviceGroups.length > 0) {
            deviceGroups = deviceGroups.slice(0, -1);
        }
    }

    // ========================================================================
    // DATA LOADING
    // ========================================================================

    async function loadHistory() {
        try {
            const historyRes = await apiClient.get<AnalysisHistoryEntry[]>('/api/logr/analysis/history');
            history = historyRes || [];
        } catch (err: any) {
            // Silently fail for history - not critical on page load
            console.warn('Failed to load history:', err);
            history = [];
        }
    }

    async function loadData() {
        isLoading = true;
        loadingMessage = 'Loading data...';
        errorMessage = '';

        try {
            const [rulesRes, flowsRes, historyRes] = await Promise.all([
                apiClient.get<RuleResponse[]>('/api/logr/rules'),
                apiClient.get<FlowResponse[]>('/api/logr/flows'),
                apiClient.get<AnalysisHistoryEntry[]>('/api/logr/analysis/history')
            ]);

            rules = rulesRes || [];
            flows = flowsRes || [];
            history = historyRes || [];
        } catch (err: any) {
            errorMessage = `Failed to load data: ${err.message}`;
        } finally {
            isLoading = false;
            loadingMessage = '';
        }
    }

    async function runAnalysis() {
        if (!deviceGroups || deviceGroups.length === 0) {
            errorMessage = 'Please specify at least one device group';
            return;
        }

        isAnalyzing = true;
        errorMessage = '';
        successMessage = '';
        liveMonitoringEnabled = true;

        // Start live monitoring
        if (!liveInterval) {
            fetchLiveUpdate();
            liveInterval = setInterval(fetchLiveUpdate, 3000);
        }

        // Set date range based on preset
        const now = new Date();
        if (dateRangePreset === 'custom') {
            if (customStartDate && customStartTime) {
                const startDateTime = new Date(`${customStartDate}T${customStartTime}`);
                config.start_time = startDateTime.toISOString();
            }
            if (customEndDate && customEndTime) {
                const endDateTime = new Date(`${customEndDate}T${customEndTime}`);
                config.end_time = endDateTime.toISOString();
            }
        } else {
            const selectedRange = PA_TIME_RANGES.find(r => r.value === dateRangePreset);
            const minutes = selectedRange?.minutes || 1440;
            config.start_time = new Date(now.getTime() - minutes * 60 * 1000).toISOString();
            config.end_time = now.toISOString();
        }

        // Set devices to empty array (not used anymore)
        config.devices = [];

        // Set monitored IPs
        config.monitored_ips = monitoredIps;
        
        // Set device groups and target policies from UI arrays
        config.device_group = deviceGroups;
        config.target_policy = targetPolicies.length > 0 ? targetPolicies : undefined;

        try {
            const result = await apiClient.post<AnalysisResult>('/api/logr/analysis/run', config);
            analysisResult = result;
            successMessage = result.message;
            await loadData();
        } catch (err: any) {
            errorMessage = `Analysis failed: ${err.message}`;
    } finally {
            isAnalyzing = false;
            // Keep live monitoring running for a bit after completion
            setTimeout(() => {
                if (!isAnalyzing) {
                    stopLiveMonitoring();
                }
            }, 5000);
        }
    }

    async function purgeRules() {
        showPurgeConfirm = false;
        isLoading = true;
        loadingMessage = 'Purging rules and flows...';
        errorMessage = '';

        try {
            const result = await apiClient.post<{ success: boolean; message: string }>('/api/logr/rules/purge', {});
            successMessage = result.message;
            rules = [];
            flows = [];
            analysisResult = null;
        } catch (err: any) {
            errorMessage = `Purge failed: ${err.message}`;
    } finally {
            isLoading = false;
            loadingMessage = '';
        }
    }

    let showPurgeHistoryConfirm = false;

    async function purgeHistory() {
        showPurgeHistoryConfirm = false;
        isLoading = true;
        loadingMessage = 'Purging history...';
        errorMessage = '';

        try {
            const result = await apiClient.post<{ success: boolean; message: string; deleted_count: number }>('/api/logr/analysis/history/purge', {});
            successMessage = result.message;
            history = [];
            await loadHistory(); // Reload history
        } catch (err: any) {
            errorMessage = `Purge failed: ${err.message}`;
        } finally {
            isLoading = false;
            loadingMessage = '';
        }
    }

    // ========================================================================
    // LIVE MONITORING
    // ========================================================================

    function toggleLiveMonitoring() {
        if (liveMonitoringEnabled) {
            stopLiveMonitoring();
        } else {
            startLiveMonitoring();
        }
    }

    function startLiveMonitoring() {
        liveMonitoringEnabled = true;
        fetchLiveUpdate();
        liveInterval = setInterval(fetchLiveUpdate, 3000);
  }

  function stopLiveMonitoring() {
        liveMonitoringEnabled = false;
        if (liveInterval) {
            clearInterval(liveInterval);
            liveInterval = null;
        }
    }

    async function fetchLiveUpdate() {
        try {
            liveUpdate = await apiClient.get<LiveUpdate>('/api/logr/analysis/live');
        } catch (err) {
            console.error('Failed to fetch live update:', err);
        }
    }

    // ========================================================================
    // LIVE LOGS
    // ========================================================================

    function toggleLiveLogs() {
        if (liveLogsRunning) {
            stopLiveLogs();
        } else {
            startLiveLogs();
        }
    }

    function startLiveLogs() {
        liveLogsRunning = true;
    liveLogs = [];
        activeTab = 'live';
        fetchLiveLogs();
        liveLogsInterval = setInterval(fetchLiveLogs, 5000);
    }

    function stopLiveLogs() {
        liveLogsRunning = false;
        if (liveLogsInterval) {
            clearInterval(liveLogsInterval);
            liveLogsInterval = null;
        }
    }

    async function fetchLiveLogs() {
        try {
            // Build query params - for live logs, we want to see all recent traffic
            // Don't filter by device_group or rule to get maximum visibility
            const params = new URLSearchParams();
            // Optionally include device_group if user wants to filter
            // if (config.device_group) params.append('device_group', config.device_group);
            // if (devices.length > 0) params.append('devices', devices.join(','));
            // Don't filter by rule for live logs - we want to see all traffic
            params.append('limit', '500'); // Request more logs for live monitoring

            const newLogs = await apiClient.get<LiveLogEntry[]>(`/api/logr/logs/live?${params.toString()}`);
            
            if (newLogs && newLogs.length > 0) {
                // Prepend new logs and keep max 500
                liveLogs = [...newLogs, ...liveLogs].slice(0, 500);
            } else {
                // Log when no logs are returned for debugging
                console.log('[fetchLiveLogs] No new logs received');
            }
        } catch (err) {
            console.error('Failed to fetch live logs:', err);
        }
    }

    function clearLiveLogs() {
    liveLogs = [];
    }

    function getActionClass(action: string): string {
        switch (action.toLowerCase()) {
            case 'allow': return 'bg-emerald-500/20 text-emerald-400 border-emerald-500/30';
            case 'deny': return 'bg-red-500/20 text-red-400 border-red-500/30';
            case 'drop': return 'bg-orange-500/20 text-orange-400 border-orange-500/30';
            default: return 'bg-slate-500/20 text-slate-400 border-slate-500/30';
        }
    }

    function formatBytes(bytes: number): string {
        if (bytes === 0) return '0 B';
        const k = 1024;
        const sizes = ['B', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
    }

    // ========================================================================
    // EXPORT FUNCTIONALITY
    // ========================================================================

    async function exportRules(format: 'csv' | 'json' | 'xlsx') {
        showExportMenu = false;
        
        const dataToExport = filteredRules.length > 0 ? filteredRules : rules;
        
        if (dataToExport.length === 0) {
            errorMessage = 'No rules to export';
            return;
        }

        if (format === 'xlsx') {
            try {
                const XLSX = await import('xlsx');
                const workbook = XLSX.utils.book_new();
                
                // Prepare data for Excel
                const excelData = dataToExport.map(rule => ({
                    'Rule Number': rule.rule_number,
                    'Rule Name': rule.rule_name,
                    'Source Zone': rule.src_zone,
                    'Source Addresses': rule.src_addresses.join('; '),
                    'Source Hostnames': rule.src_hostnames.join('; '),
                    'Destination Zone': rule.dst_zone,
                    'Destination Addresses': rule.dst_addresses.join('; '),
                    'Destination Hostnames': rule.dst_hostnames.join('; '),
                    'Application': rule.application,
                    'App ID': rule.app_id || '',
                    'Service': rule.service,
                    'Ports': rule.port_display,
                    'Protocol': rule.protocol || '',
                    'Action': rule.action,
                    'Sessions': rule.sessions,
                    'Bytes': rule.bytes_total,
                    'First Seen': rule.first_seen_display,
                    'Last Seen': rule.last_seen_display,
                    'Confidence': rule.confidence_score,
                    'Risk Level': rule.risk_level,
                    'Is Catchall': rule.is_catchall,
                    'Is Whitenoise': rule.is_whitenoise
                }));
                
                const worksheet = XLSX.utils.json_to_sheet(excelData);
                
                // Auto-size columns
                const maxWidth = 50;
                const colWidths: any[] = [];
                const range = XLSX.utils.decode_range(worksheet['!ref'] || 'A1');
                
                for (let C = range.s.c; C <= range.e.c; ++C) {
                    let maxLen = 10;
                    for (let R = range.s.r; R <= range.e.r; ++R) {
                        const cellAddress = XLSX.utils.encode_cell({ r: R, c: C });
                        const cell = worksheet[cellAddress];
                        if (cell && cell.v) {
                            const cellValue = String(cell.v);
                            maxLen = Math.max(maxLen, Math.min(cellValue.length, maxWidth));
                        }
                    }
                    colWidths.push({ wch: maxLen });
                }
                worksheet['!cols'] = colWidths;
                
                XLSX.utils.book_append_sheet(workbook, worksheet, 'Rules');
                XLSX.writeFile(workbook, `logr_rules_${new Date().toISOString().split('T')[0]}.xlsx`);
                
                successMessage = `Exported ${dataToExport.length} rules as XLSX`;
            } catch (err) {
                console.error('Failed to export XLSX:', err);
                errorMessage = 'Failed to export XLSX file';
            }
            return;
        }

        let content: string;
        let filename: string;
        let mimeType: string;

        if (format === 'json') {
            content = JSON.stringify(dataToExport, null, 2);
            filename = `logr_rules_${new Date().toISOString().split('T')[0]}.json`;
            mimeType = 'application/json';
    } else {
            // CSV export
            const headers = [
                'Rule Number', 'Rule Name', 'Source Zone', 'Source Addresses', 'Source Hostnames',
                'Destination Zone', 'Destination Addresses', 'Destination Hostnames',
                'Application', 'Service', 'Ports', 'Action', 'Sessions', 'Bytes',
                'First Seen', 'Last Seen', 'Confidence', 'Risk Level'
            ];
            
            const rows = dataToExport.map(rule => [
                rule.rule_number,
                `"${rule.rule_name}"`,
                rule.src_zone,
                `"${rule.src_addresses.join('; ')}"`,
                `"${rule.src_hostnames.join('; ')}"`,
                rule.dst_zone,
                `"${rule.dst_addresses.join('; ')}"`,
                `"${rule.dst_hostnames.join('; ')}"`,
                rule.application,
                rule.service,
                `"${rule.port_display}"`,
                rule.action,
                rule.sessions,
                rule.bytes_total,
                rule.first_seen_display,
                rule.last_seen_display,
                rule.confidence_score,
                rule.risk_level
            ]);

            content = [headers.join(','), ...rows.map(r => r.join(','))].join('\n');
            filename = `logr_rules_${new Date().toISOString().split('T')[0]}.csv`;
            mimeType = 'text/csv';
        }

        // Download file
        const blob = new Blob([content], { type: mimeType });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = filename;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);

        successMessage = `Exported ${dataToExport.length} rules as ${format.toUpperCase()}`;
    }

    async function exportFlows(format: 'csv' | 'json' | 'xlsx') {
        const dataToExport = filteredFlows.length > 0 ? filteredFlows : flows;
        
        if (dataToExport.length === 0) {
            errorMessage = 'No flows to export';
            return;
        }

        if (format === 'xlsx') {
            try {
                const XLSX = await import('xlsx');
                const workbook = XLSX.utils.book_new();
                
                // Prepare data for Excel
                const excelData = dataToExport.map(flow => ({
                    'Flow ID': flow.flow_id,
                    'Source IP': flow.src_ip,
                    'Source Hostname': flow.src_hostname || '',
                    'Source Zone': flow.src_zone,
                    'Source Zone Category': flow.src_zone_category || '',
                    'Source Datacenter': flow.src_datacenter || '',
                    'Destination IP': flow.dst_ip,
                    'Destination Hostname': flow.dst_hostname || '',
                    'Destination Zone': flow.dst_zone,
                    'Destination Zone Category': flow.dst_zone_category || '',
                    'Destination Datacenter': flow.dst_datacenter || '',
                    'Application': flow.application,
                    'App ID': flow.app_id || '',
                    'Service': flow.service_display,
                    'Ports': flow.port_display,
                    'Protocol': flow.protocol || '',
                    'Sessions': flow.session_count,
                    'Bytes': flow.total_bytes,
                    'Packets': flow.total_packets,
                    'First Seen': flow.first_seen_display,
                    'Last Seen': flow.last_seen_display,
                    'Duration': flow.duration_display || '',
                    'Matched Rule': flow.matched_rule,
                    'Risk Level': flow.risk_level,
                    'Risk Score': flow.risk_score,
                    'Is Catchall Hit': flow.is_catchall_hit,
                    'Is Cross Datacenter': flow.is_cross_datacenter,
                    'Is Whitenoise': flow.is_whitenoise
                }));
                
                const worksheet = XLSX.utils.json_to_sheet(excelData);
                
                // Auto-size columns
                const maxWidth = 50;
                const colWidths: any[] = [];
                const range = XLSX.utils.decode_range(worksheet['!ref'] || 'A1');
                
                for (let C = range.s.c; C <= range.e.c; ++C) {
                    let maxLen = 10;
                    for (let R = range.s.r; R <= range.e.r; ++R) {
                        const cellAddress = XLSX.utils.encode_cell({ r: R, c: C });
                        const cell = worksheet[cellAddress];
                        if (cell && cell.v) {
                            const cellValue = String(cell.v);
                            maxLen = Math.max(maxLen, Math.min(cellValue.length, maxWidth));
                        }
                    }
                    colWidths.push({ wch: maxLen });
                }
                worksheet['!cols'] = colWidths;
                
                XLSX.utils.book_append_sheet(workbook, worksheet, 'Flows');
                XLSX.writeFile(workbook, `logr_flows_${new Date().toISOString().split('T')[0]}.xlsx`);
                
                successMessage = `Exported ${dataToExport.length} flows as XLSX`;
            } catch (err) {
                console.error('Failed to export XLSX:', err);
                errorMessage = 'Failed to export XLSX file';
            }
            return;
        }

        let content: string;
        let filename: string;
        let mimeType: string;

        if (format === 'json') {
            content = JSON.stringify(dataToExport, null, 2);
            filename = `logr_flows_${new Date().toISOString().split('T')[0]}.json`;
            mimeType = 'application/json';
    } else {
            const headers = [
                'Flow ID', 'Source IP', 'Source Hostname', 'Source Zone',
                'Destination IP', 'Destination Hostname', 'Destination Zone',
                'Application', 'Service', 'Sessions', 'Bytes', 'Packets',
                'First Seen', 'Last Seen', 'Matched Rule', 'Risk Level'
            ];
            
            const rows = dataToExport.map(flow => [
                flow.flow_id,
                flow.src_ip,
                flow.src_hostname || '',
                flow.src_zone,
                flow.dst_ip,
                flow.dst_hostname || '',
                flow.dst_zone,
                flow.application,
                flow.service_display,
                flow.session_count,
                flow.total_bytes,
                flow.total_packets,
                flow.first_seen_display,
                flow.last_seen_display,
                `"${flow.matched_rule}"`,
                flow.risk_level
            ]);

            content = [headers.join(','), ...rows.map(r => r.join(','))].join('\n');
            filename = `logr_flows_${new Date().toISOString().split('T')[0]}.csv`;
            mimeType = 'text/csv';
        }

        const blob = new Blob([content], { type: mimeType });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = filename;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);

        successMessage = `Exported ${dataToExport.length} flows as ${format.toUpperCase()}`;
    }

    // ========================================================================
    // SORTING
    // ========================================================================

    function sortBy(column: string) {
        if (sortColumn === column) {
            sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
    } else {
            sortColumn = column;
            sortDirection = 'asc';
        }
        currentPage = 1;
    }

    // ========================================================================
    // HELPERS
    // ========================================================================

    function getRiskBadgeClass(level: string): string {
        switch (level) {
            case 'critical': return 'bg-red-500/20 text-red-400 border-red-500/30';
            case 'high': return 'bg-orange-500/20 text-orange-400 border-orange-500/30';
            case 'medium': return 'bg-yellow-500/20 text-yellow-400 border-yellow-500/30';
            case 'low': return 'bg-emerald-500/20 text-emerald-400 border-emerald-500/30';
            default: return 'bg-slate-500/20 text-slate-400 border-slate-500/30';
        }
    }

    function getConfidenceColor(score: number): string {
        if (score >= 90) return 'text-emerald-400';
        if (score >= 70) return 'text-yellow-400';
        if (score >= 50) return 'text-orange-400';
        return 'text-red-400';
    }

    function formatAddresses(addresses: string[], hostnames: string[]): string {
        if (addresses.length === 0) return 'any';
        return addresses.map((addr, i) => {
            const hostname = hostnames[i];
            return hostname ? `${addr} (${hostname})` : addr;
        }).join(', ');
    }

    function dismissError() {
        errorMessage = '';
    }

    function dismissSuccess() {
        successMessage = '';
    }

    function clickOutsideExport(event: MouseEvent) {
        if (showExportMenu) {
            showExportMenu = false;
        }
    }
</script>

<svelte:head>
    <title>Logr - Traffic Analysis</title>
</svelte:head>

<svelte:window on:click={clickOutsideExport} />

<div class="min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950 text-white p-6">
    <div class="max-w-[1900px] mx-auto">
        
  <!-- Header -->
        <div class="flex items-center justify-between mb-6">
            <div>
                <h1 class="text-3xl font-bold bg-gradient-to-r from-cyan-400 to-violet-400 bg-clip-text text-transparent">
                    Logr
                </h1>
                <p class="text-slate-400 mt-1">Traffic Analysis & Rule Generation</p>
    </div>
    
            <div class="flex items-center gap-3">
                <!-- Purge button -->
        <button 
                    on:click={() => showPurgeConfirm = true}
                    disabled={rules.length === 0 && flows.length === 0}
                    class="px-4 py-2 rounded-lg bg-red-500/10 text-red-400 border border-red-500/30 hover:bg-red-500/20 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                >
                    Purge All
      </button>
            </div>
          </div>
          
        <!-- Messages -->
        {#if errorMessage}
            <div class="mb-4 p-4 rounded-xl bg-red-500/10 border border-red-500/30 flex items-center justify-between">
                <span class="text-red-400">{errorMessage}</span>
                <button on:click={dismissError} class="text-red-400 hover:text-red-300 text-xl leading-none">&times;</button>
            </div>
        {/if}

        {#if successMessage}
            <div class="mb-4 p-4 rounded-xl bg-emerald-500/10 border border-emerald-500/30 flex items-center justify-between">
                <span class="text-emerald-400">{successMessage}</span>
                <button on:click={dismissSuccess} class="text-emerald-400 hover:text-emerald-300 text-xl leading-none">&times;</button>
            </div>
        {/if}

        <!-- Analysis Configuration Panel -->
        <div class="mb-6 p-6 rounded-2xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
            <div class="flex items-center justify-between mb-4">
                <h2 class="text-lg font-semibold text-white">Analysis Configuration</h2>
                
                <!-- Live Status Indicator (moved here) -->
                {#if liveUpdate && liveMonitoringEnabled}
                    <div class="flex items-center gap-3 px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50">
                        <span class="w-2 h-2 rounded-full bg-cyan-400 animate-pulse"></span>
                        <span class="text-sm text-slate-300">{liveUpdate.current_step}</span>
                        <span class="text-sm text-cyan-400">{(liveUpdate.progress * 100).toFixed(0)}%</span>
            </div>
                {/if}
          </div>
          
            <div class="grid grid-cols-1 lg:grid-cols-2 xl:grid-cols-4 gap-4 mb-4">
                <!-- Device Groups -->
                <div>
                    <label for="device-group-input" class="block text-sm text-slate-400 mb-1">Device Groups</label>
                    <div class="flex flex-wrap gap-2 p-2 min-h-[42px] rounded-lg bg-slate-800/50 border border-slate-700/50 focus-within:border-cyan-500/50 focus-within:ring-1 focus-within:ring-cyan-500/30">
                        {#each deviceGroups as group}
                            <span class="flex items-center gap-1 px-2 py-1 rounded bg-cyan-500/20 text-cyan-400 text-sm border border-cyan-500/30">
                                {group}
                                <button
                                    on:click={() => removeDeviceGroup(group)}
                                    class="hover:text-cyan-200 ml-1"
                                >&times;</button>
                            </span>
                        {/each}
                        <input
                            id="device-group-input"
                            type="text"
                            bind:value={deviceGroupInput}
                            on:keydown={handleDeviceGroupKeydown}
                            on:blur={addDeviceGroup}
                            placeholder={deviceGroups.length === 0 ? "Enter device group..." : "Add another..."}
                            class="flex-1 min-w-[150px] bg-transparent text-white placeholder-slate-500 focus:outline-none"
                        />
                    </div>
                    <p class="text-xs text-slate-500 mt-1">Enter device group(s) to query</p>
                </div>

                <!-- Monitored IPs/Hostnames Input -->
                <div class="xl:col-span-2">
                    <label for="monitored-ips-input" class="block text-sm text-slate-400 mb-1">
                        Monitored IPs/Hostnames
                        <span class="text-xs text-slate-500 ml-2" title="Enter IP addresses or hostnames of servers/workstations you want to monitor traffic for (bidirectional - all traffic to/from these IPs)">
                            <svg class="inline w-3 h-3" fill="currentColor" viewBox="0 0 20 20">
                                <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-8-3a1 1 0 00-.867.5 1 1 0 11-1.731-1A3 3 0 0113 8a3.001 3.001 0 01-2 2.83V11a1 1 0 11-2 0v-1a1 1 0 011-1 1 1 0 100-2zm0 8a1 1 0 100-2 1 1 0 000 2z" clip-rule="evenodd"/>
                            </svg>
                        </span>
                    </label>
                    <div class="flex flex-wrap gap-2 p-2 min-h-[42px] rounded-lg bg-slate-800/50 border border-slate-700/50 focus-within:border-purple-500/50 focus-within:ring-1 focus-within:ring-purple-500/30">
                        {#each monitoredIps as ip}
                            <span class="flex items-center gap-1 px-2 py-1 rounded bg-purple-500/20 text-purple-400 text-sm border border-purple-500/30">
                                {ip}
                                <button 
                                    on:click={() => removeMonitoredIp(ip)}
                                    class="hover:text-purple-200 ml-1"
                                >&times;</button>
                            </span>
                {/each}
                        <input
                            id="monitored-ips-input"
                            type="text"
                            bind:value={monitoredIpInput}
                            on:keydown={handleMonitoredIpKeydown}
                            on:blur={addMonitoredIp}
                            placeholder={monitoredIps.length === 0 ? "Enter IP address or hostname..." : "Add another..."}
                            class="flex-1 min-w-[200px] bg-transparent text-white placeholder-slate-500 focus:outline-none"
                        />
              </div>
                    <p class="text-xs text-slate-500 mt-1">Enter IP addresses or hostnames to monitor traffic for (bidirectional). Hostnames will be resolved to IPs automatically.</p>
          </div>

                <!-- Time Range (PA defaults) -->
                <div>
                    <label for="time-range" class="block text-sm text-slate-400 mb-1">Time Range</label>
                    <select
                        id="time-range"
                        bind:value={dateRangePreset}
                        class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                    >
                        {#each PA_TIME_RANGES as range}
                            <option value={range.value}>{range.label}</option>
                  {/each}
                    </select>
            </div>
          </div>

            <!-- Custom date range (shown only when custom is selected) -->
            {#if dateRangePreset === 'custom'}
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
                    <div>
                        <label for="start-date" class="block text-sm text-slate-400 mb-1">Start Date</label>
                        <input
                            id="start-date"
                            type="date"
                            bind:value={customStartDate}
                            class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none mb-2"
                        />
                        <label for="start-time" class="block text-sm text-slate-400 mb-1">Start Time</label>
                        <input
                            id="start-time"
                            type="time"
                            bind:value={customStartTime}
                            class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                        />
                    </div>
                    <div>
                        <label for="end-date" class="block text-sm text-slate-400 mb-1">End Date</label>
                        <input
                            id="end-date"
                            type="date"
                            bind:value={customEndDate}
                            class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none mb-2"
                        />
                        <label for="end-time" class="block text-sm text-slate-400 mb-1">End Time</label>
                        <input
                            id="end-time"
                            type="time"
                            bind:value={customEndTime}
                            class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                        />
                    </div>
                </div>
            {/if}

            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 mb-4">
                <!-- Target Policies/Rules -->
                <div class="lg:col-span-2">
                    <label for="target-policy-input" class="block text-sm text-slate-400 mb-1">
                        Target Policies/Rules
                        <span class="text-xs text-slate-500 ml-2" title="Enter policy/rule names to filter traffic. Multiple rules are combined with OR logic.">
                            <svg class="inline w-3 h-3" fill="currentColor" viewBox="0 0 20 20">
                                <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-8-3a1 1 0 00-.867.5 1 1 0 11-1.731-1A3 3 0 0113 8a3.001 3.001 0 01-2 2.83V11a1 1 0 11-2 0v-1a1 1 0 011-1 1 1 0 100-2zm0 8a1 1 0 100-2 1 1 0 000 2z" clip-rule="evenodd"/>
                            </svg>
                        </span>
                    </label>
                    <div class="flex flex-wrap gap-2 p-2 min-h-[60px] rounded-lg bg-slate-800/50 border border-slate-700/50 focus-within:border-amber-500/50 focus-within:ring-1 focus-within:ring-amber-500/30">
                        {#each targetPolicies as policy}
                            <span class="flex items-center gap-1 px-2 py-1 rounded bg-amber-500/20 text-amber-400 text-sm border border-amber-500/30">
                                {policy}
                                <button
                                    on:click={() => removeTargetPolicy(policy)}
                                    class="hover:text-amber-200 ml-1"
                                >&times;</button>
                            </span>
                        {/each}
                        <input
                            id="target-policy-input"
                            type="text"
                            bind:value={targetPolicyInput}
                            on:keydown={handleTargetPolicyKeydown}
                            on:blur={addTargetPolicy}
                            placeholder={targetPolicies.length === 0 ? "Enter policy/rule name..." : "Add another rule..."}
                            class="flex-1 min-w-[200px] bg-transparent text-white placeholder-slate-500 focus:outline-none"
                        />
                    </div>
                    <p class="text-xs text-slate-500 mt-1">Multiple rules are combined with OR. Rules are OR'd with each other.</p>
                </div>
                
                <!-- IP/Rule Operator Toggle -->
                <div>
                    <label for="ip-rule-operator" class="block text-sm text-slate-400 mb-1">
                        IP & Rule Logic
                        <span class="text-xs text-slate-500 ml-2" title="How to combine monitored IPs with target rules">
                            <svg class="inline w-3 h-3" fill="currentColor" viewBox="0 0 20 20">
                                <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-8-3a1 1 0 00-.867.5 1 1 0 11-1.731-1A3 3 0 0113 8a3.001 3.001 0 01-2 2.83V11a1 1 0 11-2 0v-1a1 1 0 011-1 1 1 0 100-2zm0 8a1 1 0 100-2 1 1 0 000 2z" clip-rule="evenodd"/>
                            </svg>
                        </span>
                    </label>
                    <select
                        id="ip-rule-operator"
                        bind:value={config.ip_rule_operator}
                        class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                    >
                        <option value="OR">OR (either IPs or Rules)</option>
                        <option value="AND">AND (both IPs and Rules)</option>
                        <option value="RULE_ONLY">Rule Only (ignore IPs)</option>
                        <option value="IP_ONLY">IP Only (ignore Rules)</option>
                    </select>
                    <p class="text-xs text-slate-500 mt-1">How to combine or use IPs with rules</p>
                </div>

                <!-- Mode -->
                <div>
                    <label for="analysis-mode" class="block text-sm text-slate-400 mb-1">
                        Analysis Mode
                        <span class="text-xs text-slate-500 ml-2" title="Select which type of traffic to analyze">
                            <svg class="inline w-3 h-3" fill="currentColor" viewBox="0 0 20 20">
                                <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-8-3a1 1 0 00-.867.5 1 1 0 11-1.731-1A3 3 0 0113 8a3.001 3.001 0 01-2 2.83V11a1 1 0 11-2 0v-1a1 1 0 011-1 1 1 0 100-2zm0 8a1 1 0 100-2 1 1 0 000 2z" clip-rule="evenodd"/>
                            </svg>
                        </span>
              </label>
                    <select
                        id="analysis-mode"
                        bind:value={config.mode}
                        class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                    >
                        <option value="catchall">Catch-All Rules</option>
                        <option value="allowed">Allowed Traffic</option>
                        <option value="all">All Traffic</option>
                        <option value="denied">Denied Traffic</option>
                    </select>
                    <div class="mt-1 text-xs text-slate-500">
                        {#if config.mode === 'catchall'}
                            Only includes traffic that hit catch-all rules (ANY, CATCH, DEFAULT, INTERZONE)
                        {:else if config.mode === 'allowed'}
                            Shows allowed traffic passing through your specified rule(s) and traffic to/from monitored IPs (inbound and outbound). This is the recommended mode for seeing what traffic is actually flowing.
                        {:else if config.mode === 'all'}
                            Includes all traffic (allowed, denied, dropped) regardless of action type
                        {:else if config.mode === 'denied'}
                            Only includes traffic that was denied or dropped
                        {/if}
                    </div>
            </div>

                <!-- Min Sessions -->
                <div>
                    <label for="min-sessions" class="block text-sm text-slate-400 mb-1">Min Sessions</label>
              <input 
                id="min-sessions"
                type="number" 
                        bind:value={config.min_sessions}
                min="1"
                        class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
              />
            </div>

                <!-- Max Logs -->
                <div>
                    <label for="max-logs" class="block text-sm text-slate-400 mb-1">Max Logs</label>
                    <input
                        id="max-logs"
                        type="number"
                        bind:value={config.max_logs}
                        min="1000"
                        max="5000"
                        step="1000"
                        placeholder="5000"
                        class="w-full px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                    />
                    <div class="mt-1 text-xs text-slate-500">Palo Alto API limit: 5000 logs per query</div>
            </div>
          </div>

            <!-- Options -->
            <div class="flex flex-wrap gap-6 mb-5">
                <label class="flex items-center gap-2 cursor-pointer group" title="When enabled, only analyze traffic that hit catch-all rules (ANY, CATCH, DEFAULT, INTERZONE). This is an additional filter on top of the Analysis Mode selection.">
                    <input type="checkbox" bind:checked={config.catchall_only} class="form-checkbox" />
                    <span class="text-slate-300 group-hover:text-white transition-colors">
                        Catch-All Only
                        <span class="text-xs text-slate-500 ml-1">(additional filter)</span>
                    </span>
                </label>
                <label class="flex items-center gap-2 cursor-pointer group">
                    <input type="checkbox" bind:checked={config.resolve_hostnames} class="form-checkbox" />
                    <span class="text-slate-300 group-hover:text-white transition-colors">Resolve Hostnames</span>
                </label>
                <label class="flex items-center gap-2 cursor-pointer group">
                    <input type="checkbox" bind:checked={config.include_whitenoise} class="form-checkbox" />
                    <span class="text-slate-300 group-hover:text-white transition-colors">Include Whitenoise (DNS/NTP)</span>
                </label>
                <label class="flex items-center gap-2 cursor-pointer group">
                    <input type="checkbox" bind:checked={config.consolidate} class="form-checkbox" />
                    <span class="text-slate-300 group-hover:text-white transition-colors">Consolidate Rules</span>
                </label>
                <label class="flex items-center gap-2 cursor-pointer group">
                    <input type="checkbox" bind:checked={config.consolidate_flows} class="form-checkbox" />
                    <span class="text-slate-300 group-hover:text-white transition-colors">Consolidate Flows</span>
                </label>
            </div>

            <!-- Run Buttons -->
            <div class="flex items-center gap-4">
                <button
                    on:click={runAnalysis}
                    disabled={isAnalyzing}
                    class="px-6 py-2.5 rounded-lg bg-gradient-to-r from-cyan-500 to-violet-500 text-white font-medium hover:from-cyan-400 hover:to-violet-400 transition-all disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2 shadow-lg shadow-cyan-500/20"
                >
                    {#if isAnalyzing}
                        <svg class="animate-spin h-4 w-4" viewBox="0 0 24 24">
                            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" fill="none"/>
                            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"/>
                        </svg>
                        Running Analysis...
                    {:else}
                        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z" />
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                        </svg>
                        Run Analysis
            {/if}
                </button>

                <button
                    on:click={toggleLiveLogs}
                    class="px-6 py-2.5 rounded-lg font-medium flex items-center gap-2 transition-all {liveLogsRunning ? 'bg-red-500/20 text-red-400 border border-red-500/30 hover:bg-red-500/30' : 'bg-emerald-500/20 text-emerald-400 border border-emerald-500/30 hover:bg-emerald-500/30'}"
                >
                    {#if liveLogsRunning}
                        <span class="w-2 h-2 rounded-full bg-red-400 animate-pulse"></span>
                        Stop Live Logs
                  {:else}
                        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" />
                        </svg>
                        Run Live Logs
                  {/if}
                </button>

                {#if isAnalyzing && liveUpdate}
                    <div class="flex-1 max-w-md">
                        <div class="h-2 bg-slate-800 rounded-full overflow-hidden">
                            <div 
                                class="h-full bg-gradient-to-r from-cyan-500 to-violet-500 transition-all duration-300"
                                style="width: {liveUpdate.progress * 100}%"
                            ></div>
                  </div>
                            </div>
                {/if}
              </div>
            </div>

        <!-- Analysis Results Stats -->
        {#if analysisResult}
            <div class="mb-6 grid grid-cols-2 md:grid-cols-4 lg:grid-cols-7 gap-3">
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-cyan-400">{analysisResult.stats.logs_processed.toLocaleString()}</div>
                    <div class="text-sm text-slate-400">Logs Processed</div>
              </div>
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-violet-400">{analysisResult.stats.flows_aggregated.toLocaleString()}</div>
                    <div class="text-sm text-slate-400">Flows</div>
                </div>
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-emerald-400">{analysisResult.stats.rules_after_consolidation}</div>
                    <div class="text-sm text-slate-400">Rules Generated</div>
                </div>
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-amber-400">{analysisResult.stats.unique_applications}</div>
                    <div class="text-sm text-slate-400">Applications</div>
                </div>
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-rose-400">{analysisResult.stats.unique_zone_pairs}</div>
                    <div class="text-sm text-slate-400">Zone Pairs</div>
                </div>
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-sky-400">{analysisResult.stats.consolidation_reduction_percent.toFixed(1)}%</div>
                    <div class="text-sm text-slate-400">Reduction</div>
              </div>
                <div class="p-4 rounded-xl bg-slate-900/50 backdrop-blur-xl border border-white/5">
                    <div class="text-2xl font-bold text-slate-300">{(analysisResult.duration_ms / 1000).toFixed(1)}s</div>
                    <div class="text-sm text-slate-400">Duration</div>
            </div>
              </div>
        {/if}

        <!-- Tabs -->
        <div class="flex items-center justify-between mb-4">
            <div class="flex gap-2">
                <button
                    on:click={() => { activeTab = 'rules'; currentPage = 1; }}
                    class="px-5 py-2 rounded-lg font-medium transition-all {activeTab === 'rules' ? 'bg-gradient-to-r from-cyan-500/20 to-violet-500/20 text-white border border-cyan-500/30' : 'bg-slate-800/30 text-slate-400 border border-slate-700/30 hover:bg-slate-700/30'}"
                >
                    Rules ({rules.length})
                </button>
                <button
                    on:click={() => { activeTab = 'flows'; currentPage = 1; }}
                    class="px-5 py-2 rounded-lg font-medium transition-all {activeTab === 'flows' ? 'bg-gradient-to-r from-cyan-500/20 to-violet-500/20 text-white border border-cyan-500/30' : 'bg-slate-800/30 text-slate-400 border border-slate-700/30 hover:bg-slate-700/30'}"
                >
                    Aggregated Flows ({flows.length})
                </button>
                <button
                    on:click={() => { activeTab = 'live'; }}
                    class="px-5 py-2 rounded-lg font-medium transition-all flex items-center gap-2 {activeTab === 'live' ? 'bg-gradient-to-r from-cyan-500/20 to-violet-500/20 text-white border border-cyan-500/30' : 'bg-slate-800/30 text-slate-400 border border-slate-700/30 hover:bg-slate-700/30'}"
                >
                    {#if liveLogsRunning}
                        <span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></span>
                    {/if}
                    Live ({liveLogs.length})
                </button>
                <button
                    on:click={() => { activeTab = 'history'; }}
                    class="px-5 py-2 rounded-lg font-medium transition-all {activeTab === 'history' ? 'bg-gradient-to-r from-cyan-500/20 to-violet-500/20 text-white border border-cyan-500/30' : 'bg-slate-800/30 text-slate-400 border border-slate-700/30 hover:bg-slate-700/30'}"
                >
                    History ({history.length})
                </button>
              </div>

            <!-- Export Button (for Rules/Flows tabs) -->
            {#if activeTab === 'rules' || activeTab === 'flows'}
                <div class="relative">
                    <button
                        on:click|stopPropagation={() => showExportMenu = !showExportMenu}
                        disabled={(activeTab === 'rules' && rules.length === 0) || (activeTab === 'flows' && flows.length === 0)}
                        class="flex items-center gap-2 px-4 py-2 rounded-lg bg-slate-800/50 text-slate-300 border border-slate-700/50 hover:bg-slate-700/50 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
                        </svg>
                        Export
                        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
                        </svg>
                    </button>

                    {#if showExportMenu}
                        <div class="absolute right-0 mt-2 w-48 rounded-lg bg-slate-800 border border-slate-700 shadow-xl z-50">
                            <button
                                on:click={() => activeTab === 'rules' ? exportRules('xlsx') : exportFlows('xlsx')}
                                class="w-full px-4 py-2 text-left text-slate-300 hover:bg-slate-700/50 hover:text-white transition-colors rounded-t-lg"
                            >
                                Export as XLSX
              </button>
                            <button
                                on:click={() => activeTab === 'rules' ? exportRules('csv') : exportFlows('csv')}
                                class="w-full px-4 py-2 text-left text-slate-300 hover:bg-slate-700/50 hover:text-white transition-colors"
                            >
                                Export as CSV
                            </button>
                            <button
                                on:click={() => activeTab === 'rules' ? exportRules('json') : exportFlows('json')}
                                class="w-full px-4 py-2 text-left text-slate-300 hover:bg-slate-700/50 hover:text-white transition-colors rounded-b-lg"
                            >
                                Export as JSON
            </button>
          </div>
                    {/if}
                </div>
            {/if}
        </div>

        <!-- Filters -->
        {#if activeTab === 'rules' || activeTab === 'flows'}
            <div class="flex flex-wrap gap-4 mb-4">
            <input 
              type="text" 
                    bind:value={searchQuery}
                    placeholder="Search..."
                    class="flex-1 min-w-[200px] px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white placeholder-slate-500 focus:border-cyan-500/50 focus:outline-none"
                />
                <select
                    bind:value={pageSize}
                    on:change={() => currentPage = 1}
                    class="px-4 py-2 rounded-lg bg-slate-800/50 border border-slate-700/50 text-white focus:border-cyan-500/50 focus:outline-none"
                >
                    <option value={10}>10 per page</option>
                    <option value={25}>25 per page</option>
                    <option value={50}>50 per page</option>
                    <option value={100}>100 per page</option>
                </select>
        </div>
        {/if}

        <!-- Content -->
        {#if isLoading}
            <div class="flex items-center justify-center py-20">
                <div class="text-center">
                    <svg class="animate-spin h-10 w-10 mx-auto text-cyan-400 mb-4" viewBox="0 0 24 24">
                        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" fill="none"/>
                        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"/>
                    </svg>
                    <p class="text-slate-400">{loadingMessage}</p>
            </div>
            </div>
        {:else if activeTab === 'rules'}
            <!-- Rules Table -->
            {#if paginatedRules.length === 0}
                <div class="text-center py-20 text-slate-400">
                    <svg class="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                    </svg>
                    <p class="text-lg mb-2">No rules generated yet</p>
                    <p class="text-sm">Configure the analysis parameters above and click "Run Analysis" to generate firewall rules.</p>
            </div>
          {:else}
                <div class="overflow-x-auto rounded-xl border border-white/5">
                    <table class="w-full">
              <thead>
                            <tr class="bg-slate-800/50 text-left text-sm text-slate-400">
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('rule_number')}># {sortColumn === 'rule_number' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('rule_name')}>Rule Name {sortColumn === 'rule_name' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                                <th class="p-3 whitespace-nowrap" title="Existing policy that matched this traffic">Policy</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('action')}>Action {sortColumn === 'action' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                                <th class="p-3 whitespace-nowrap">Source</th>
                                <th class="p-3 whitespace-nowrap">Destination</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('application')}>App-ID {sortColumn === 'application' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                                <th class="p-3 whitespace-nowrap">Service</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('sessions')}>Sessions {sortColumn === 'sessions' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('bytes_total')}>Traffic {sortColumn === 'bytes_total' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                                <th class="p-3 whitespace-nowrap">First Seen</th>
                                <th class="p-3 whitespace-nowrap">Last Seen</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('confidence_score')}>Conf {sortColumn === 'confidence_score' ? (sortDirection === 'asc' ? '↑' : '↓') : ''}</th>
                </tr>
              </thead>
              <tbody>
                            {#each paginatedRules as rule}
                                <tr class="border-t border-white/5 hover:bg-slate-800/30 transition-colors">
                                    <td class="p-3 text-slate-300">{rule.rule_number}</td>
                                    <td class="p-3 text-white font-medium max-w-[200px] truncate" title={rule.rule_name}>{rule.rule_name}</td>
                                    <td class="p-3 text-slate-300 max-w-[180px] truncate" title={rule.matched_rule || 'No matching policy'}>{rule.matched_rule || '-'}</td>
                                    <td class="p-3">
                                        <span class="px-2 py-1 rounded text-xs border {
                                            rule.action.toLowerCase() === 'allow' ? 'border-green-500/50 text-green-400 bg-green-500/10' :
                                            rule.action.toLowerCase() === 'deny' ? 'border-red-500/50 text-red-400 bg-red-500/10' :
                                            rule.action.toLowerCase() === 'drop' ? 'border-orange-500/50 text-orange-400 bg-orange-500/10' :
                                            'border-slate-500/50 text-slate-400 bg-slate-500/10'
                                        }">
                                            {rule.action}
                                        </span>
                                    </td>
                                    <td class="p-3">
                                        <div 
                                            class="text-xs font-medium" 
                                            style={rule.src_zone_color ? `color: ${rule.src_zone_color}` : 'color: rgb(34 211 238)'}
                                        >{rule.src_zone}</div>
                                        <div class="text-sm text-slate-300 truncate max-w-[180px]" title={formatAddresses(rule.src_addresses, rule.src_hostnames)}>
                                            {formatAddresses(rule.src_addresses, rule.src_hostnames)}
                      </div>
                    </td>
                                    <td class="p-3">
                                        <div 
                                            class="text-xs font-medium" 
                                            style={rule.dst_zone_color ? `color: ${rule.dst_zone_color}` : 'color: rgb(196 181 253)'}
                                        >{rule.dst_zone}</div>
                                        <div class="text-sm text-slate-300 truncate max-w-[180px]" title={formatAddresses(rule.dst_addresses, rule.dst_hostnames)}>
                                            {formatAddresses(rule.dst_addresses, rule.dst_hostnames)}
                      </div>
                    </td>
                                    <td class="p-3 text-amber-400">{rule.application}</td>
                                    <td class="p-3">
                                        <div class="text-sm text-slate-300">{rule.service}</div>
                                        <div class="text-xs text-slate-500">{rule.port_display}</div>
                    </td>
                                    <td class="p-3 text-slate-300">{rule.session_display}</td>
                                    <td class="p-3 text-slate-300">{rule.byte_display}</td>
                                    <td class="p-3 text-slate-400 text-sm whitespace-nowrap">{rule.first_seen_display}</td>
                                    <td class="p-3 text-slate-400 text-sm whitespace-nowrap">{rule.last_seen_display}</td>
                                    <td class="p-3 {getConfidenceColor(rule.confidence_score)}">{rule.confidence_score}%</td>
                  </tr>
                {/each}
              </tbody>
            </table>
        </div>

                <!-- Pagination -->
                <div class="flex items-center justify-between mt-4">
                    <div class="text-sm text-slate-400">
                        Showing {((currentPage - 1) * pageSize) + 1} - {Math.min(currentPage * pageSize, filteredRules.length)} of {filteredRules.length}
          </div>
                    <div class="flex gap-2">
                        <button on:click={() => currentPage = 1} disabled={currentPage === 1} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">First</button>
                        <button on:click={() => currentPage--} disabled={currentPage === 1} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">Prev</button>
                        <span class="px-3 py-1 text-slate-300">{currentPage} / {totalRulesPages || 1}</span>
                        <button on:click={() => currentPage++} disabled={currentPage >= totalRulesPages} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">Next</button>
                        <button on:click={() => currentPage = totalRulesPages} disabled={currentPage >= totalRulesPages} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">Last</button>
          </div>
        </div>
            {/if}

        {:else if activeTab === 'flows'}
            <!-- Flows Table -->
            {#if paginatedFlows.length === 0}
                <div class="text-center py-20 text-slate-400">
                    <svg class="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M13 10V3L4 14h7v7l9-11h-7z" />
                    </svg>
                    <p class="text-lg mb-2">No aggregated flows available</p>
                    <p class="text-sm">Run an analysis to generate aggregated traffic flows.</p>
            </div>
          {:else}
                <div class="overflow-x-auto rounded-xl border border-white/5">
                    <table class="w-full">
              <thead>
                            <tr class="bg-slate-800/50 text-left text-sm text-slate-400">
                                <th class="p-3 whitespace-nowrap">Flow ID</th>
                                <th class="p-3 whitespace-nowrap">Source</th>
                                <th class="p-3 whitespace-nowrap">Destination</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('application')}>Application</th>
                                <th class="p-3 whitespace-nowrap">Service</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('session_count')}>Sessions</th>
                                <th class="p-3 cursor-pointer hover:text-white whitespace-nowrap" on:click={() => sortBy('total_bytes')}>Traffic</th>
                                <th class="p-3 whitespace-nowrap">First Seen</th>
                                <th class="p-3 whitespace-nowrap">Last Seen</th>
                                <th class="p-3 whitespace-nowrap">Matched Rule</th>
                </tr>
              </thead>
              <tbody>
                            {#each paginatedFlows as flow}
                                <tr class="border-t border-white/5 hover:bg-slate-800/30 transition-colors">
                                    <td class="p-3 text-slate-500 font-mono text-xs">{flow.flow_id.slice(0, 8)}</td>
                                    <td class="p-3">
                                        <div 
                                            class="text-xs font-medium" 
                                            style={flow.src_zone_color ? `color: ${flow.src_zone_color}` : 'color: rgb(34 211 238)'}
                                        >{flow.src_zone}</div>
                                        <div class="text-sm text-slate-300">{flow.src_ip}</div>
                                        {#if flow.src_hostname}
                                            <div class="text-xs text-slate-500">{flow.src_hostname}</div>
                                        {/if}
                    </td>
                                    <td class="p-3">
                                        <div 
                                            class="text-xs font-medium" 
                                            style={flow.dst_zone_color ? `color: ${flow.dst_zone_color}` : 'color: rgb(196 181 253)'}
                                        >{flow.dst_zone}</div>
                                        <div class="text-sm text-slate-300">{flow.dst_ip}</div>
                                        {#if flow.dst_hostname}
                                            <div class="text-xs text-slate-500">{flow.dst_hostname}</div>
                                        {/if}
                    </td>
                                    <td class="p-3 text-amber-400">{flow.application}</td>
                                    <td class="p-3">
                                        <div class="text-sm text-slate-300">{flow.service_display}</div>
                                        <div class="text-xs text-slate-500">{flow.port_display}</div>
                    </td>
                                    <td class="p-3 text-slate-300">{flow.session_display}</td>
                                    <td class="p-3">
                                        <div class="text-sm text-slate-300">{flow.byte_display}</div>
                                        <div class="text-xs text-slate-500">{flow.packet_display} pkts</div>
                                    </td>
                                    <td class="p-3 text-slate-400 text-sm whitespace-nowrap">{flow.first_seen_display}</td>
                                    <td class="p-3 text-slate-400 text-sm whitespace-nowrap">{flow.last_seen_display}</td>
                                    <td class="p-3 text-slate-300 text-sm max-w-[150px] truncate" title={flow.matched_rule}>{flow.matched_rule}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
        </div>

                <!-- Pagination -->
                <div class="flex items-center justify-between mt-4">
                    <div class="text-sm text-slate-400">
                        Showing {((currentPage - 1) * pageSize) + 1} - {Math.min(currentPage * pageSize, filteredFlows.length)} of {filteredFlows.length}
          </div>
                    <div class="flex gap-2">
                        <button on:click={() => currentPage = 1} disabled={currentPage === 1} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">First</button>
                        <button on:click={() => currentPage--} disabled={currentPage === 1} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">Prev</button>
                        <span class="px-3 py-1 text-slate-300">{currentPage} / {totalFlowsPages || 1}</span>
                        <button on:click={() => currentPage++} disabled={currentPage >= totalFlowsPages} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">Next</button>
                        <button on:click={() => currentPage = totalFlowsPages} disabled={currentPage >= totalFlowsPages} class="px-3 py-1 rounded bg-slate-800/50 text-slate-400 disabled:opacity-50 hover:bg-slate-700/50">Last</button>
                </div>
                </div>
            {/if}

        {:else if activeTab === 'live'}
            <!-- Live Logs -->
            <div class="mb-4 flex items-center justify-between">
                <div class="flex items-center gap-4">
                    {#if liveLogsRunning}
                        <div class="flex items-center gap-2 text-emerald-400">
                            <span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></span>
                            <span class="text-sm">Streaming live traffic logs...</span>
                </div>
                    {:else}
                        <span class="text-slate-400 text-sm">Live logging stopped</span>
                    {/if}
                </div>
                <div class="flex items-center gap-2">
                    <button
                        on:click={clearLiveLogs}
                        disabled={liveLogs.length === 0}
                        class="px-3 py-1.5 rounded-lg bg-slate-800/50 text-slate-400 border border-slate-700/50 hover:bg-slate-700/50 transition-all disabled:opacity-50 disabled:cursor-not-allowed text-sm"
                    >
                        Clear Logs
                </button>
                    <button
                        on:click={toggleLiveLogs}
                        class="px-3 py-1.5 rounded-lg text-sm font-medium transition-all {liveLogsRunning ? 'bg-red-500/20 text-red-400 border border-red-500/30 hover:bg-red-500/30' : 'bg-emerald-500/20 text-emerald-400 border border-emerald-500/30 hover:bg-emerald-500/30'}"
                    >
                        {liveLogsRunning ? 'Stop' : 'Start'}
                </button>
              </div>
            </div>

            {#if liveLogs.length === 0}
                <div class="text-center py-20 text-slate-400">
                    <svg class="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M13 10V3L4 14h7v7l9-11h-7z" />
                    </svg>
                    <p class="text-lg mb-2">No live logs</p>
                    <p class="text-sm">Click "Run Live Logs" to start streaming traffic logs in real-time.</p>
              </div>
            {:else}
                <div class="overflow-x-auto rounded-xl border border-white/5 max-h-[600px] overflow-y-auto">
                    <table class="w-full">
                        <thead class="sticky top-0 z-10">
                            <tr class="bg-slate-800 text-left text-sm text-slate-400">
                                <th class="p-3 whitespace-nowrap">Timestamp</th>
                                <th class="p-3 whitespace-nowrap">Source</th>
                                <th class="p-3 whitespace-nowrap">Destination</th>
                                <th class="p-3 whitespace-nowrap">Application</th>
                                <th class="p-3 whitespace-nowrap">Rule</th>
                                <th class="p-3 whitespace-nowrap">Action</th>
                                <th class="p-3 whitespace-nowrap">Bytes</th>
                            </tr>
                        </thead>
                        <tbody>
                            {#each liveLogs as log}
                                <tr class="border-t border-white/5 hover:bg-slate-800/30 transition-colors text-sm">
                                    <td class="p-3 text-slate-400 font-mono text-xs whitespace-nowrap">{new Date(log.timestamp).toLocaleString()}</td>
                                    <td class="p-3">
                                        <div class="text-xs text-cyan-400">{log.src_zone}</div>
                                        <div class="text-slate-300">{log.src_ip}:{log.src_port}</div>
                                    </td>
                                    <td class="p-3">
                                        <div class="text-xs text-violet-400">{log.dst_zone}</div>
                                        <div class="text-slate-300">{log.dst_ip}:{log.dst_port}</div>
                                    </td>
                                    <td class="p-3 text-amber-400">{log.application}</td>
                                    <td class="p-3 text-slate-300 max-w-[200px] truncate" title={log.rule_name}>{log.rule_name}</td>
                                    <td class="p-3">
                                        <span class="px-2 py-1 rounded text-xs border {getActionClass(log.action)}">
                                            {log.action}
                                        </span>
                                    </td>
                                    <td class="p-3 text-slate-400 text-xs">
                                        <div>↑ {formatBytes(log.bytes_sent)}</div>
                                        <div>↓ {formatBytes(log.bytes_received)}</div>
                                    </td>
                                </tr>
            {/each}
                        </tbody>
                    </table>
          </div>
                <div class="mt-2 text-sm text-slate-500">
                    Showing {liveLogs.length} log entries (max 500)
        </div>
            {/if}

        {:else if activeTab === 'history'}
            <!-- Analysis History -->
            {#if history.length === 0}
                <div class="text-center py-20 text-slate-400">
                    <svg class="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                    </svg>
                    <p class="text-lg mb-2">No analysis history</p>
                    <p class="text-sm">Past analyses will appear here after running your first analysis.</p>
          </div>
            {:else}
                <div class="mb-4 flex justify-end">
                    <button
                        on:click={() => showPurgeHistoryConfirm = true}
                        class="px-4 py-2 rounded-lg bg-red-500/20 text-red-400 border border-red-500/30 hover:bg-red-500/30 transition-colors flex items-center gap-2"
                    >
                        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                        </svg>
                        Purge History
                    </button>
                </div>
                <div class="overflow-x-auto rounded-xl border border-white/5">
                    <table class="w-full">
                        <thead>
                            <tr class="bg-slate-800/50 text-left text-sm text-slate-400">
                                <th class="p-3">Analysis ID</th>
                                <th class="p-3">Device</th>
                                <th class="p-3">Mode</th>
                                <th class="p-3">Started</th>
                                <th class="p-3">Completed</th>
                                <th class="p-3">Logs</th>
                                <th class="p-3">Flows</th>
                                <th class="p-3">Rules</th>
                                <th class="p-3">Status</th>
                            </tr>
                        </thead>
                        <tbody>
                            {#each history as entry}
                                <tr class="border-t border-white/5 hover:bg-slate-800/30 transition-colors">
                                    <td class="p-3 text-slate-500 font-mono text-xs">{entry.analysis_id ? entry.analysis_id.slice(0, 8) : 'N/A'}</td>
                                    <td class="p-3 text-slate-300">{entry.device || 'N/A'}</td>
                                    <td class="p-3 text-slate-400">{entry.mode || 'N/A'}</td>
                                    <td class="p-3 text-slate-400 text-sm">{entry.started_at ? new Date(entry.started_at).toLocaleString() : '-'}</td>
                                    <td class="p-3 text-slate-400 text-sm">{entry.completed_at ? new Date(entry.completed_at).toLocaleString() : '-'}</td>
                                    <td class="p-3 text-slate-300">{(entry.logs_processed || 0).toLocaleString()}</td>
                                    <td class="p-3 text-slate-300">{(entry.flows_generated || 0).toLocaleString()}</td>
                                    <td class="p-3 text-slate-300">{entry.rules_generated || 0}</td>
                                    <td class="p-3">
                                        <span class="px-2 py-1 rounded text-xs border {entry.status === 'completed' ? 'bg-emerald-500/20 text-emerald-400 border-emerald-500/30' : entry.status === 'running' ? 'bg-cyan-500/20 text-cyan-400 border-cyan-500/30' : 'bg-red-500/20 text-red-400 border-red-500/30'}">
                                            {entry.status}
                                        </span>
                                    </td>
                                </tr>
                            {/each}
                        </tbody>
                    </table>
      </div>
    {/if}
        {/if}
    </div>

    <!-- Purge Confirmation Modal -->
    {#if showPurgeConfirm}
        <div class="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-50">
            <div class="bg-slate-900 rounded-2xl p-6 max-w-md w-full mx-4 border border-white/10">
                <h3 class="text-xl font-semibold text-white mb-4">Confirm Purge</h3>
                <p class="text-slate-400 mb-6">
                    This will permanently delete all <span class="text-white font-medium">{rules.length}</span> rules and <span class="text-white font-medium">{flows.length}</span> flows. This action cannot be undone.
                </p>
                <div class="flex justify-end gap-4">
                    <button
                        on:click={() => showPurgeConfirm = false}
                        class="px-4 py-2 rounded-lg bg-slate-800 text-slate-300 hover:bg-slate-700 transition-colors"
                    >Cancel</button>
                    <button
                        on:click={purgeRules}
                        class="px-4 py-2 rounded-lg bg-red-500/20 text-red-400 border border-red-500/30 hover:bg-red-500/30 transition-colors"
                    >Purge All</button>
        </div>
          </div>
          </div>
  {/if}

    <!-- Purge History Confirmation Modal -->
    {#if showPurgeHistoryConfirm}
        <div class="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-50">
            <div class="bg-slate-900 rounded-2xl p-6 max-w-md w-full mx-4 border border-white/10">
                <h3 class="text-xl font-semibold text-white mb-4">Confirm Purge History</h3>
                <p class="text-slate-400 mb-6">
                    This will permanently delete all <span class="text-white font-medium">{history.length}</span> history entries. This action cannot be undone.
                </p>
                <div class="flex justify-end gap-4">
                    <button
                        on:click={() => showPurgeHistoryConfirm = false}
                        class="px-4 py-2 rounded-lg bg-slate-800 text-slate-300 hover:bg-slate-700 transition-colors"
                    >Cancel</button>
                    <button
                        on:click={purgeHistory}
                        class="px-4 py-2 rounded-lg bg-red-500/20 text-red-400 border border-red-500/30 hover:bg-red-500/30 transition-colors"
                    >Purge History</button>
        </div>
          </div>
          </div>
  {/if}
</div>

<style>
    /* Custom scrollbar */
    :global(::-webkit-scrollbar) {
    width: 8px;
    height: 8px;
    }
    :global(::-webkit-scrollbar-track) {
        background: rgba(15, 23, 42, 0.5);
    }
    :global(::-webkit-scrollbar-thumb) {
        background: rgba(100, 116, 139, 0.5);
    border-radius: 4px;
    }
    :global(::-webkit-scrollbar-thumb:hover) {
        background: rgba(100, 116, 139, 0.7);
    }

    /* Checkbox styling */
    .form-checkbox {
        appearance: none;
        width: 1.125rem;
        height: 1.125rem;
        border-radius: 0.25rem;
        border: 1px solid rgb(71, 85, 105);
    background: rgba(30, 41, 59, 0.5);
    cursor: pointer;
        transition: all 0.15s ease;
    }
    .form-checkbox:hover {
        border-color: rgb(100, 116, 139);
    }
    .form-checkbox:checked {
        background-image: url("data:image/svg+xml,%3csvg viewBox='0 0 16 16' fill='white' xmlns='http://www.w3.org/2000/svg'%3e%3cpath d='M12.207 4.793a1 1 0 010 1.414l-5 5a1 1 0 01-1.414 0l-2-2a1 1 0 011.414-1.414L6.5 9.086l4.293-4.293a1 1 0 011.414 0z'/%3e%3c/svg%3e");
        background-size: 100% 100%;
        background-position: center;
        background-repeat: no-repeat;
        background-color: rgb(6, 182, 212);
        border-color: rgb(6, 182, 212);
    }
    .form-checkbox:focus {
        outline: none;
        box-shadow: 0 0 0 2px rgba(6, 182, 212, 0.3);
  }
</style>
