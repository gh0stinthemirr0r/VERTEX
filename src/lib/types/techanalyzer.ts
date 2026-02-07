// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer TypeScript Types
// CNTRL Platform - Tech Support File Analysis
// ═══════════════════════════════════════════════════════════════════════════════

// ─────────────────────────────────────────────────────────────────────────────
// Enums and Constants
// ─────────────────────────────────────────────────────────────────────────────

export type Severity = 'critical' | 'high' | 'medium' | 'low' | 'info';

export type HealthGrade = 'A' | 'B' | 'C' | 'D' | 'F';

export type AnalysisStatus = 'pending' | 'extracting' | 'parsing' | 'analyzing' | 'scoring' | 'completed' | 'failed';

export type ExtractionStatus = 'pending' | 'extracting' | 'scanning' | 'completed' | 'failed';

export type ReportFormat = 'html' | 'csv' | 'xlsx' | 'pdf';

export type DiffType = 'added' | 'removed' | 'modified';

export type AnalysisCategory =
    | 'system_configuration'
    | 'security_policies'
    | 'nat_policies'
    | 'zone_configuration'
    | 'interface_configuration'
    | 'routing_configuration'
    | 'threat_prevention'
    | 'url_filtering'
    | 'wildfire_status'
    | 'ssl_decryption'
    | 'certificates'
    | 'resource_utilization'
    | 'session_statistics'
    | 'packet_buffers'
    | 'dataplane_health'
    | 'system_logs'
    | 'control_plane_logs'
    | 'data_plane_logs'
    | 'audit_logs'
    | 'ha_configuration'
    | 'ha_synchronization'
    | 'global_protect'
    | 'ipsec_vpn'
    | 'ike_gateways'
    | 'user_id_mapping'
    | 'authentication_servers'
    | 'content_versions'
    | 'license_status';

export type FindingType =
    | 'configuration_anomaly'
    | 'missing_configuration'
    | 'suboptimal_configuration'
    | 'security_weakness'
    | 'overly_permissive_rule'
    | 'shadowed_rule'
    | 'unused_rule'
    | 'logging_disabled'
    | 'missing_threat_profile'
    | 'high_cpu_utilization'
    | 'high_memory_utilization'
    | 'session_table_pressure'
    | 'packet_buffer_pressure'
    | 'descriptor_exhaustion'
    | 'crash_detected'
    | 'error_pattern'
    | 'warning_pattern'
    | 'authentication_failure'
    | 'commit_failure'
    | 'expired_certificate'
    | 'expiring_certificate'
    | 'weak_certificate'
    | 'self_signed_certificate'
    | 'ha_sync_failure'
    | 'ha_state_anomaly'
    | 'ha_config_mismatch'
    | 'tunnel_down'
    | 'authentication_issue'
    | 'crypto_failure'
    | 'license_expiring'
    | 'license_expired'
    | 'feature_unlicensed'
    | 'outdated_content'
    | 'update_failure'
    | 'informational_note';

// ─────────────────────────────────────────────────────────────────────────────
// Core Types
// ─────────────────────────────────────────────────────────────────────────────

export interface FirewallInfo {
    hostname: string;
    serial: string;
    model: string;
    sw_version: string;
    app_version?: string;
    threat_version?: string;
    wildfire_version?: string;
    url_filtering_version?: string;
    uptime: string;
    system_mode: string;
    multi_vsys: boolean;
    ha_enabled: boolean;
    ha_state?: string;
}

export interface TechSupportFile {
    id: string;
    filename: string;
    file_path: string;
    extracted_path?: string;
    file_size_bytes: number;
    extracted_size_bytes: number;
    file_count: number;
    capture_timestamp?: string;
    firewall_info?: FirewallInfo;
    extraction_status: ExtractionStatus;
}

export interface TechFinding {
    id: string;
    timestamp: string;
    category: AnalysisCategory;
    severity: Severity;
    finding_type: FindingType;
    title: string;
    description: string;
    evidence?: string | null;       // Optional - may be null from backend
    source_file?: string;
    recommendation?: string | null; // Optional - may be null from backend
    kb_articles: string[];
    impact?: string;
}

export interface AnalysisMetric {
    name: string;
    value: number;
    unit: string;
    status: 'healthy' | 'warning' | 'critical' | 'unknown';
    threshold_warning?: number;
    threshold_critical?: number;
}

export interface CategoryAnalysis {
    category: AnalysisCategory;
    status: AnalysisStatus;
    files_analyzed: string[];
    findings: TechFinding[];
    metrics: AnalysisMetric[];
    duration_ms: number;
}

export interface ScoreFactor {
    factor: string;
    impact: number;
    description: string;
    category: AnalysisCategory;
}

export interface TechAnalysisScore {
    overall: number;
    grade: HealthGrade;
    health_score: number;
    security_score: number;
    compliance_score: number;
    utilization_score: number;
    category_breakdown: Record<AnalysisCategory, number>;
    contributing_factors: ScoreFactor[];
    calculated_at: string;
}

export interface SessionSummary {
    id: string;
    filename: string;
    status: AnalysisStatus;
    firewall_hostname?: string;
    created_at: string;
    score?: number;
}

export interface FindingsSummary {
    critical: number;
    high: number;
    medium: number;
    low: number;
    info: number;
}

export interface ResourceMetrics {
    cpu_mp_percent: number;
    cpu_dp_percent: number[];
    memory_used_percent: number;
    memory_total_mb: number;
    memory_used_mb: number;
    sessions_active: number;
    sessions_max: number;
    sessions_utilization: number;
    packet_buffers_used: number;
    packet_buffers_max: number;
    packet_buffers_utilization: number;
}

// CLI Parsed Data Types
export interface CliSystemInfo {
    hostname: string;
    mgmt_ip: string;
    model: string;
    serial: string;
    sw_version: string;
    family: string;
    uptime: string;
    uptime_days: number;
    app_version?: string;
    threat_version?: string;
    av_version?: string;
    wildfire_version?: string;
    url_version?: string;
    gp_client_version?: string;
    multi_vsys: boolean;
    operational_mode: string;
}

export interface CliResourceMetrics {
    cpu_avg_percent: number;
    cpu_max_percent: number;
    cpu_core_count: number;
    memory_used_percent: number;
    session_util_avg: number;
    session_util_max: number;
    packet_buffer_avg: number;
    packet_buffer_max: number;
}

export interface CliSessionStats {
    active_sessions: number;
    max_sessions: number;
    tcp_sessions: number;
    udp_sessions: number;
    icmp_sessions: number;
    connections_per_second: number;
    throughput_kbps: number;
    utilization_percent: number;
}

export interface CliHaStatus {
    enabled: boolean;
    mode: string;
    local_state: string;
    peer_state: string;
    state_duration_days: number;
    config_synced: boolean;
    state_sync_complete: boolean;
    peer_connected: boolean;
    ha1_link_up: boolean;
    ha2_link_up: boolean;
}

export interface CliPolicyStats {
    total_rules: number;
    allow_rules: number;
    deny_rules: number;
    disabled_rules: number;
}

export interface CliEnvironmentals {
    avg_temperature: number;
    max_temperature: number;
    fans_ok: number;
    fans_failed: number;
    power_supplies_ok: number;
    power_supplies_failed: number;
}

export interface CliTrafficStats {
    packets_received: number;
    packets_sent: number;
    bytes_received: number;
    bytes_sent: number;
    sessions_created: number;
    sessions_closed: number;
    packets_dropped: number;
    threats_detected: number;
}

export interface CliInterface {
    name: string;
    status: string;
    speed?: string;
    zone?: string;
}

export interface CliGlobalProtectStats {
    current_users: number;
    total_users: number;
}

export interface CliSystemIssue {
    severity: 'critical' | 'high' | 'medium' | 'low' | 'info';
    category: string;  // "user_id", "authentication", "ssl", "iot", "commit", "ha", "vpn", "system"
    title: string;
    description: string;
    count: number;
    first_seen?: string;
    last_seen?: string;
    source: string;
}

export interface TrafficLogEntry {
    timestamp: string;
    source_ip: string;
    source_port: number;
    dest_ip: string;
    dest_port: number;
    application: string;
    action: string;
    rule: string;
    bytes: number;
}

export interface AccItem {
    name: string;
    sessions: number;
    bytes: number;
}

export interface AccData {
    top_applications: AccItem[];
    top_users: AccItem[];
    top_destinations: AccItem[];
    top_sources: AccItem[];
    top_rules: AccItem[];
}

export interface VsysPolicyStats {
    vsys_name: string;
    total_rules: number;
    allow_rules: number;
    deny_rules: number;
    disabled_rules: number;
    rules_without_logging: number;
    rules_without_profiles: number;
    overly_permissive_rules: number;
}

export interface CertificateChainIssue {
    certificate_name: string;
    issue_type: string;
    severity: string;
    description: string;
    affected_services: string[];
    recommendation: string;
}

export interface CliParsedData {
    system_info: CliSystemInfo;
    resource_metrics: CliResourceMetrics;
    session_stats: CliSessionStats;
    ha_status: CliHaStatus;
    policy_stats: CliPolicyStats;
    environmentals: CliEnvironmentals;
    traffic_stats: CliTrafficStats;
    interfaces: CliInterface[];
    admin_users: string[];
    gp_stats: CliGlobalProtectStats;
    system_issues: CliSystemIssue[];
    traffic_logs: TrafficLogEntry[];
    acc_data: AccData;
    vsys_policy_stats: VsysPolicyStats[];
    certificate_chain_analysis: CertificateChainIssue[];
}

export interface TechAnalysisSession {
    session_id: string;
    filename: string;
    status: string;
    created_at: string;
    firewall_hostname?: string;
    score?: number;
    findings_summary: FindingsSummary;
    results?: {
        tech_file: TechSupportFile;
        firewall_info?: FirewallInfo;
        score?: TechAnalysisScore;
        completed_at?: string;
        resource_metrics?: ResourceMetrics;
        cli_data?: CliParsedData;
    };
}

// ─────────────────────────────────────────────────────────────────────────────
// Comparison Types
// ─────────────────────────────────────────────────────────────────────────────

export interface ConfigDifference {
    path: string;
    diff_type: DiffType;
    category: AnalysisCategory;
    old_value?: string;
    new_value?: string;
    description: string;
}

export interface PolicyChange {
    change_type: DiffType;
    policy_type: string;
    policy_name: string;
    details: string;
}

export interface ScoreDelta {
    overall_delta: number;
    health_delta: number;
    security_delta: number;
    compliance_delta: number;
    utilization_delta: number;
}

export interface ComparisonSummary {
    total_differences: number;
    critical_changes: number;
    new_issues_count: number;
    resolved_issues_count: number;
    recommendation: string;
    risk_assessment: string;
}

export interface ComparisonResult {
    baseline_id: string;
    comparison_id: string;
    baseline_hostname?: string;
    comparison_hostname?: string;
    baseline_timestamp: string;
    comparison_timestamp: string;
    config_differences: ConfigDifference[];
    policy_changes: PolicyChange[];
    new_findings: TechFinding[];
    resolved_findings: TechFinding[];
    score_delta: ScoreDelta;
    summary: ComparisonSummary;
}

// ─────────────────────────────────────────────────────────────────────────────
// Analysis Events (for WebSocket)
// ─────────────────────────────────────────────────────────────────────────────

export type AnalysisEvent =
    | { type: 'StateChanged'; from: AnalysisStatus; to: AnalysisStatus }
    | { type: 'ExtractionProgress'; percent: number; files_extracted: number; current_file: string }
    | { type: 'ExtractionCompleted'; file_count: number; total_size: number }
    | { type: 'ParsingProgress'; percent: number; current_category: AnalysisCategory }
    | { type: 'CategoryAnalysisStarted'; category: AnalysisCategory }
    | { type: 'CategoryAnalysisCompleted'; category: AnalysisCategory; findings_count: number }
    | { type: 'FindingDetected'; finding: TechFinding }
    | { type: 'ScoringStarted' }
    | { type: 'AnalysisCompleted'; score: TechAnalysisScore }
    | { type: 'Error'; message: string; recoverable: boolean };

// ─────────────────────────────────────────────────────────────────────────────
// API Response Types
// ─────────────────────────────────────────────────────────────────────────────

export interface AnalysisStartResponse {
    session_id: string;
    status: string;
    message: string;
}

export interface SessionListResponse {
    sessions: SessionSummary[];
    total: number;
}

export interface FindingsResponse {
    session_id: string;
    findings: TechFinding[];
    total: number;
}

export interface CompareResponse {
    comparison: ComparisonResult;
}

// ─────────────────────────────────────────────────────────────────────────────
// Helper Functions
// ─────────────────────────────────────────────────────────────────────────────

export const severityColor: Record<Severity, string> = {
    critical: '#ff0040',
    high: '#ff6b00',
    medium: '#ffcc00',
    low: '#00d4ff',
    info: '#00ff88',
};

export const gradeColor: Record<HealthGrade, string> = {
    A: '#00ff88',
    B: '#00d4ff',
    C: '#ffcc00',
    D: '#ff6b00',
    F: '#ff0040',
};

export const categoryDisplayName: Record<AnalysisCategory, string> = {
    system_configuration: 'System Configuration',
    security_policies: 'Security Policies',
    nat_policies: 'NAT Policies',
    zone_configuration: 'Zone Configuration',
    interface_configuration: 'Interface Configuration',
    routing_configuration: 'Routing Configuration',
    threat_prevention: 'Threat Prevention',
    url_filtering: 'URL Filtering',
    wildfire_status: 'WildFire Status',
    ssl_decryption: 'SSL Decryption',
    certificates: 'Certificates',
    resource_utilization: 'Resource Utilization',
    session_statistics: 'Session Statistics',
    packet_buffers: 'Packet Buffers',
    dataplane_health: 'Dataplane Health',
    system_logs: 'System Logs',
    control_plane_logs: 'Control Plane Logs',
    data_plane_logs: 'Data Plane Logs',
    audit_logs: 'Audit Logs',
    ha_configuration: 'HA Configuration',
    ha_synchronization: 'HA Synchronization',
    global_protect: 'GlobalProtect',
    ipsec_vpn: 'IPSec VPN',
    ike_gateways: 'IKE Gateways',
    user_id_mapping: 'User-ID Mapping',
    authentication_servers: 'Authentication Servers',
    content_versions: 'Content Versions',
    license_status: 'License Status',
};

export const categoryIcon: Record<AnalysisCategory, string> = {
    system_configuration: 'settings',
    security_policies: 'shield',
    nat_policies: 'shuffle',
    zone_configuration: 'layers',
    interface_configuration: 'network',
    routing_configuration: 'git-branch',
    threat_prevention: 'alert-triangle',
    url_filtering: 'link',
    wildfire_status: 'flame',
    ssl_decryption: 'lock',
    certificates: 'file-check',
    resource_utilization: 'activity',
    session_statistics: 'bar-chart-2',
    packet_buffers: 'database',
    dataplane_health: 'cpu',
    system_logs: 'file-text',
    control_plane_logs: 'terminal',
    data_plane_logs: 'hard-drive',
    audit_logs: 'clipboard-list',
    ha_configuration: 'copy',
    ha_synchronization: 'refresh-cw',
    global_protect: 'globe',
    ipsec_vpn: 'key',
    ike_gateways: 'unlock',
    user_id_mapping: 'user',
    authentication_servers: 'users',
    content_versions: 'download',
    license_status: 'award',
};
